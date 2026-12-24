//! The in-game interface, laid out on a 941-line screen like the reference.

use crate::actors::snake;
use crate::boss_show;
use crate::session::{Frame, Session, rarity_color};
use glam::{Vec2, Vec3};
use pa_render::Gpu;
use pa_render::ui::{Align, Face, Rect, UiAtlas, UiBatch};
use pa_sim::events::Side;
use pa_sim::items;
use pa_sim::legacy::Growth;
use pa_sim::math::{angle_delta, yaw_of};
use pa_sim::sites::ObjectiveTask;
use pa_sim::{CharacterId, Skill};
use pa_world::{RegionId, SiteKind};

pub const INK: [f32; 4] = [0.094, 0.102, 0.173, 1.0];
pub const CREAM: [f32; 4] = [0.953, 0.890, 0.765, 1.0];
pub const RED: [f32; 4] = [0.84, 0.30, 0.24, 1.0];
pub const GOLD: [f32; 4] = [0.93, 0.68, 0.26, 1.0];
pub const DIM: [f32; 4] = [0.60, 0.57, 0.54, 1.0];
pub const WHITE: [f32; 4] = [1.0; 4];

pub fn fade(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// Drawing surface in layout units.
pub struct Pen<'a> {
    pub ui: &'a mut UiBatch,
    pub gpu: &'a Gpu,
    pub atlas: &'a mut UiAtlas,
    /// Pixels per unit, and the screen in units.
    pub k: f32,
    pub w: f32,
    pub h: f32,
    /// Text over the world sits on a solid plate (high contrast).
    pub plated: bool,
}

impl<'a> Pen<'a> {
    pub fn new(
        ui: &'a mut UiBatch,
        gpu: &'a Gpu,
        atlas: &'a mut UiAtlas,
        size: (u32, u32),
        scale: f32,
    ) -> Self {
        // Narrow screens shrink the layout so that both corners and the centre still fit.
        let k = (size.1 as f32 / 941.0).min(size.0 as f32 / 1180.0) * scale;
        Pen {
            ui,
            gpu,
            atlas,
            k,
            w: size.0 as f32 / k,
            h: size.1 as f32 / k,
            plated: false,
        }
    }

    fn px(&self, r: Rect) -> Rect {
        Rect::new(r.x * self.k, r.y * self.k, r.w * self.k, r.h * self.k)
    }

    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) {
        let r = self.px(Rect::new(x, y, w, h));
        self.ui.fill(r, c);
    }

    pub fn image(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) {
        let r = self.px(Rect::new(x, y, w, h));
        self.ui.image(self.atlas, name, r, c);
    }

    pub fn turned(&mut self, name: &str, cx: f32, cy: f32, s: f32, angle: f32, c: [f32; 4]) {
        let r = self.px(Rect::new(cx - s / 2.0, cy - s / 2.0, s, s));
        self.ui.image_rotated(self.atlas, name, r, c, angle);
    }

    /// Framed plate; `corner` is the drawn size of its corners.
    pub fn plate(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, corner: f32, c: [f32; 4]) {
        let r = self.px(Rect::new(x, y, w, h));
        let size = self.atlas.image_size(name).map_or(192.0, |s| s[0]);
        let border = size * 0.2;
        self.ui
            .panel(self.atlas, name, r, border, corner * self.k / border, c);
    }

    /// `y` is the top of the line.
    pub fn text(
        &mut self,
        face: Face,
        px: f32,
        x: f32,
        y: f32,
        a: Align,
        c: [f32; 4],
        t: &str,
    ) -> f32 {
        self.ui.text(
            self.gpu,
            self.atlas,
            face,
            px * self.k,
            x * self.k,
            (y + px * 0.80) * self.k,
            a,
            c,
            t,
        ) / self.k
    }

    /// Text with a dark edge for reading over the world.
    pub fn outlined(
        &mut self,
        face: Face,
        px: f32,
        x: f32,
        y: f32,
        a: Align,
        c: [f32; 4],
        t: &str,
    ) {
        if self.plated {
            let tw = self.width(face, px, t);
            let x0 = match a {
                Align::Left => x,
                Align::Center => x - tw / 2.0,
                Align::Right => x - tw,
            };
            self.fill(
                x0 - 6.0,
                y - 2.0,
                tw + 12.0,
                px * 1.15,
                fade(INK, 0.92 * c[3]),
            );
        }
        let d = (px * 0.07).max(1.2);
        for (ox, oy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d), (d * 0.7, d * 0.9)] {
            self.text(face, px, x + ox, y + oy, a, fade(INK, c[3]), t);
        }
        self.text(face, px, x, y, a, c, t);
    }

    pub fn width(&self, face: Face, px: f32, t: &str) -> f32 {
        self.atlas.measure(face, px * self.k, t) / self.k
    }

    pub fn wrap(&self, face: Face, px: f32, w: f32, t: &str) -> Vec<String> {
        self.atlas.wrap(face, px * self.k, w * self.k, t)
    }

    pub fn bar(&mut self, fill: &str, x: f32, y: f32, w: f32, h: f32, t: f32) {
        let r = self.px(Rect::new(x, y, w, h));
        self.ui
            .image_part(self.atlas, fill, r, t.clamp(0.0, 1.0), WHITE);
    }

    pub fn item(&mut self, id: items::ItemId, x: f32, y: f32, s: f32, a: f32) {
        let name = format!("item_{}", snake(items::def(id).name));
        let name = if self.atlas.image_size(&name).is_some() {
            name
        } else {
            "emblem_leaf".into()
        };
        self.image(&name, x, y, s, s, [1.0, 1.0, 1.0, a]);
    }
}

/// Labels of the current bindings, shown on key caps.
#[derive(Clone)]
pub struct KeyNames {
    pub primary: String,
    pub secondary: String,
    pub abilities: [String; 4],
    pub interact: String,
}

impl Default for KeyNames {
    fn default() -> Self {
        KeyNames {
            primary: "LMB".into(),
            secondary: "RMB".into(),
            abilities: ["Q", "E", "SHIFT", "R"].map(String::from),
            interact: "F".into(),
        }
    }
}

/// Icon of the ammunition each character carries.
fn ammo_icon(s: &Session) -> &'static str {
    match s.sim.state.config.character {
        CharacterId::OrchardWitch => "ammo_seed",
        CharacterId::Reaper => "ammo_scythe",
        CharacterId::Huntsman => "ammo_arrow",
        CharacterId::Scarecrow => "ammo_crow",
    }
}

fn region_art(r: RegionId) -> (&'static str, &'static str) {
    match r {
        RegionId::CiderHill => ("sun", "Wake the mill"),
        RegionId::Bellweather => ("emblem_bell", "Ring the village bells"),
        RegionId::Amberwood => ("emblem_leaf", "Kindle the shrines"),
        RegionId::HighAbbey => ("emblem_peak", "Set the seasonal dials"),
        RegionId::LastOrchard => ("emblem_moon", "Free the root hearts"),
    }
}

/// Text in ordinary words for the site in reach.
fn prompt(s: &Session) -> Option<(String, bool, f32)> {
    let i = s.sim.interaction()?;
    let price = if i.price > 0 {
        format!("  {} coins", i.price)
    } else {
        String::new()
    };
    let verb = match i.kind {
        SiteKind::Objective => match i.task {
            Some(ObjectiveTask::Hold { .. }) => "Hold to work",
            _ => "Start",
        },
        SiteKind::Chest | SiteKind::LargeChest | SiteKind::Secret => "Open",
        SiteKind::Merchant => "Trade at",
        SiteKind::SacrificeShrine => "Give blood at",
        SiteKind::ChallengeShrine => "Challenge",
        SiteKind::Recycler => "Use",
        SiteKind::ItemChoice => "Choose from",
        SiteKind::Breakable => "Break",
        SiteKind::BossGate => "Ring",
        SiteKind::Exit => "Take",
        SiteKind::Heirloom => match s.sim.plot(i.site as usize).map(|p| p.growth) {
            Some(Growth::Empty) => "Plant",
            _ => "Pick from",
        },
        SiteKind::Cask if s.sim.cask_pays() => "Draw from",
        SiteKind::Cask => "Lay coins in",
        SiteKind::Grave => "Take back from",
    };
    let label = s.sim.site_label(i.site as usize);
    let name = label
        .chars()
        .next()
        .map(|c| c.to_lowercase().collect::<String>() + &label[c.len_utf8()..])
        .unwrap_or_default();
    Some((
        format!("{verb} the {name}{price}"),
        i.denied.is_some(),
        s.sim.state.sites[i.site as usize].progress,
    ))
}

pub fn draw(p: &mut Pen, s: &Session, f: &Frame, keys: &KeyNames, alpha: f32) {
    let st = &s.sim.state;
    let me = &st.player;
    let (w, h) = (p.w, p.h);
    let size = Vec2::new(w, h);

    boss_show::exposure(p, &s.sim);
    boss_show::fog(p, s.cues.fog);
    // Bars and numbers in the world.
    for (id, e) in st.enemies.iter() {
        if e.health >= e.max_health && e.elite.is_none() && e.shield <= 0.0
            || st.boss.as_ref().is_some_and(|b| b.enemy == id)
        {
            continue;
        }
        let Some(q) = s.enemy_position(id, alpha) else {
            continue;
        };
        let Some((c, d)) = Session::project(&f.camera, size, q + Vec3::Y * (e.def().height + 0.35))
        else {
            continue;
        };
        if d > 45.0 {
            continue;
        }
        let bw = (980.0 / d).clamp(44.0, 118.0);
        let bh = (bw * 0.10).max(6.0);
        p.fill(c.x - bw / 2.0 - 2.5, c.y - 2.5, bw + 5.0, bh + 5.0, INK);
        p.fill(c.x - bw / 2.0, c.y, bw, bh, [0.30, 0.16, 0.20, 1.0]);
        p.bar(
            "fill_health",
            c.x - bw / 2.0,
            c.y,
            bw,
            bh,
            e.health / e.max_health,
        );
        if e.shield > 0.0 {
            p.bar(
                "fill_shield",
                c.x - bw / 2.0,
                c.y,
                bw,
                bh * 0.4,
                e.shield / e.max_health,
            );
        }
        if let Some(k) = e.elite {
            p.outlined(
                Face::Body,
                15.0,
                c.x,
                c.y - 21.0,
                Align::Center,
                GOLD,
                k.def().name,
            );
        }
    }
    for n in &s.fx.numbers {
        if let Some((c, d)) = Session::project(&f.camera, size, n.pos)
            && d < 60.0
        {
            let pop = 1.0 + (0.12 - n.age).max(0.0) * 5.0;
            p.outlined(
                Face::Title,
                21.0 * n.size * pop * (12.0 / d.max(6.0)).clamp(0.7, 1.15),
                c.x,
                c.y,
                Align::Center,
                fade(n.color, ((0.9 - n.age) * 3.0).min(1.0)),
                &n.text,
            );
        }
    }

    // Place and task.
    let (emblem, task) = region_art(st.region);
    let gate = st.objective.complete();
    let gifts = st.exit_open && !st.choices.is_empty();
    let task = if gifts {
        "Choose your reward"
    } else if st.exit_open {
        "Take the road onward"
    } else if let Some(b) = &st.boss {
        b.boss.def().title
    } else if gate {
        boss_show::gate_task(st.region)
    } else {
        task
    };
    // Both plates grow with what is written on them.
    let count = !gate && st.boss.is_none() && !st.exit_open;
    let name = p.width(Face::Title, 28.0, st.region.name());
    let sprig = name < 150.0;
    let top = 38.0 + name + if sprig { 50.0 } else { 22.0 };
    let below = 59.0 + p.width(Face::Body, 19.0, task) + if count { 56.0 } else { 20.0 };
    let below = below.max(252.0);
    p.plate("plate", 60.0, 11.0, top.max(236.0), 48.0, 13.0, WHITE);
    p.plate("plate", 60.0, 54.0, below, 42.0, 13.0, WHITE);
    p.image(emblem, 6.0, 8.0, 88.0, 88.0, WHITE);
    p.text(
        Face::Title,
        28.0,
        98.0,
        18.0,
        Align::Left,
        CREAM,
        st.region.name(),
    );
    if sprig {
        p.image("leaf_sprig", 104.0 + name, 16.0, 40.0, 40.0, WHITE);
    }
    p.image("diamond", 94.0, 65.0, 19.0, 19.0, WHITE);
    p.text(Face::Body, 19.0, 119.0, 64.0, Align::Left, CREAM, task);
    if count {
        p.text(
            Face::Body,
            19.0,
            46.0 + below,
            64.0,
            Align::Right,
            CREAM,
            &format!("{}/{}", st.objective.done, st.objective.total),
        );
    }

    if let Some(hint) = s.sim.boss_hint() {
        let lines = p.wrap(Face::Body, 17.0, 290.0, hint);
        let tall = 16.0 + lines.len() as f32 * 21.0;
        p.plate("plate", 60.0, 98.0, 318.0, tall, 13.0, WHITE);
        for (i, l) in lines.iter().enumerate() {
            let y = 105.0 + i as f32 * 21.0;
            p.text(Face::Body, 17.0, 76.0, y, Align::Left, CREAM, l);
        }
    }
    if let Some(at) = s.sim.weak_point()
        && let Some((q, _)) = Session::project(&f.camera, size, at)
    {
        // Four marks that close on the open weak point.
        let r = 26.0 + 5.0 * (s.time * 9.0).sin();
        for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            p.turned("diamond", q.x + x * r, q.y + y * r, 15.0, 0.0, GOLD);
        }
    }

    items_row(p, s);
    corner_map(p, s, f);

    // Time and coins.
    let x = w - 285.0;
    let secs = st.tick / 60;
    p.plate("plate", x, 14.0, 110.0, 43.0, 11.0, WHITE);
    p.image("hourglass", x + 9.0, 22.0, 26.0, 26.0, WHITE);
    p.text(
        Face::Body,
        22.0,
        x + 98.0,
        23.0,
        Align::Right,
        CREAM,
        &format!("{:02}:{:02}", secs / 60, secs % 60),
    );
    p.plate("plate", x, 55.0, 102.0, 42.0, 11.0, WHITE);
    let pop = s.cues.coins * 5.0;
    p.image(
        "coin",
        x + 11.0 - pop / 2.0,
        64.0 - pop / 2.0,
        24.0 + pop,
        24.0 + pop,
        WHITE,
    );
    p.text(
        Face::Body,
        22.0,
        x + 88.0,
        64.0,
        Align::Right,
        CREAM,
        &me.coins.to_string(),
    );

    if st.legacy.seeds > 0 {
        p.plate("plate", x, 98.0, 102.0, 42.0, 11.0, WHITE);
        p.image("seedling", x + 8.0, 99.0, 36.0, 36.0, WHITE);
        p.text(
            Face::Body,
            22.0,
            x + 88.0,
            107.0,
            Align::Right,
            CREAM,
            &st.legacy.seeds.to_string(),
        );
    }

    vitals(p, s, h);
    abilities(p, s, keys);
    second(p, s, keys);
    if s.cues.explain || s.cues.cards > 0.0 {
        cards(p, s, keys);
    } else {
        lesson(p, s);
    }

    // Weapon.
    p.plate("plate", w - 190.0, h - 80.0, 164.0, 60.0, 15.0, WHITE);
    p.image(ammo_icon(s), w - 184.0, h - 80.0, 58.0, 58.0, WHITE);
    let low = me.ammo == 0 || s.cues.denied[4] > 0.0;
    p.text(
        Face::Body,
        28.0,
        w - 60.0,
        h - 66.0,
        Align::Right,
        if low { RED } else { CREAM },
        &format!("{} / {}", me.ammo, me.max_ammo()),
    );
    p.image("laurel", w - 58.0, h - 88.0, 56.0, 68.0, WHITE);

    // Aim and hits.
    let c = size / 2.0;
    p.turned("crosshair", c.x, c.y, 42.0, 0.0, WHITE);
    s.chain.draw(p, me, c, s.time, s.comfort());
    let hit = s.cues.hit.max(s.cues.kill);
    if hit > 0.0 {
        let color = if s.cues.kill > 0.0 {
            RED
        } else if s.cues.crit {
            GOLD
        } else {
            WHITE
        };
        p.turned(
            "hitmark",
            c.x,
            c.y,
            46.0 + (1.0 - hit) * 14.0,
            0.0,
            fade(color, hit),
        );
    }
    for (dir, age) in &s.cues.hurt_from {
        let a = angle_delta(f.camera.yaw, yaw_of(-*dir));
        let (sx, cx) = (-a).sin_cos();
        p.turned(
            "map_player",
            c.x + sx * 150.0,
            c.y - cx * 150.0,
            44.0,
            -a + std::f32::consts::PI,
            fade(RED, 1.0 - age / 1.2),
        );
    }
    if let Some((text, denied, progress)) = prompt(s) {
        let tw = p.width(Face::Body, 22.0, &text);
        let x = c.x - tw / 2.0;
        let y = h * 0.62;
        p.plate("plate", x - 58.0, y - 12.0, tw + 82.0, 48.0, 13.0, WHITE);
        keycap(p, x - 30.0, y + 12.0, &keys.interact, 1.0);
        p.text(
            Face::Body,
            22.0,
            x,
            y,
            Align::Left,
            if denied { DIM } else { CREAM },
            &text,
        );
        if progress > 0.0 {
            p.fill(x - 40.0, y + 40.0, tw + 46.0, 10.0, INK);
            p.bar(
                "fill_resource",
                x - 38.0,
                y + 42.0,
                tw + 42.0,
                6.0,
                progress,
            );
        }
    }
    if let Some((title, sub, age)) = &s.cues.banner {
        let a = (age * 3.0).min(1.0) * ((3.6 - age) * 2.0).clamp(0.0, 1.0);
        p.outlined(
            Face::Title,
            58.0,
            c.x,
            h * 0.21,
            Align::Center,
            fade(CREAM, a),
            title,
        );
        p.outlined(
            Face::Body,
            24.0,
            c.x,
            h * 0.21 + 70.0,
            Align::Center,
            fade(GOLD, a),
            sub,
        );
    }
    if let Some((text, age)) = &s.cues.note {
        p.outlined(
            Face::Body,
            24.0,
            c.x,
            h * 0.70,
            Align::Center,
            fade(CREAM, ((2.6 - age) * 2.0).min(1.0)),
            text,
        );
    }
    boss_show::bar(p, &s.sim, c.x);
    let mut y = h * 0.34;
    for (id, age) in s.cues.gained.iter().rev().take(3) {
        let d = items::def(*id);
        let a = ((5.0 - age) * 2.0).min(1.0);
        let lines = p.wrap(Face::Body, 16.0, 250.0, d.description);
        let ph = 50.0 + lines.len() as f32 * 20.0;
        let x = w - 350.0 * (age * 5.0).min(1.0);
        p.plate("panel", x, y, 336.0, ph, 12.0, fade(WHITE, a));
        p.item(*id, x + 10.0, y + 12.0, 52.0, a);
        p.text(
            Face::Title,
            20.0,
            x + 72.0,
            y + 11.0,
            Align::Left,
            fade(rarity_color(d.rarity), a),
            d.name,
        );
        for (i, l) in lines.iter().enumerate() {
            p.text(
                Face::Body,
                16.0,
                x + 72.0,
                y + 36.0 + i as f32 * 20.0,
                Align::Left,
                fade(CREAM, a),
                l,
            );
        }
        y += ph + 8.0;
    }
}

fn items_row(p: &mut Pen, s: &Session) {
    let held = &s.sim.state.player.items;
    // Up to nine large plates; beyond that they shrink into two rows.
    let (size, per_row) = if held.len() <= 8 {
        (78.0, 8)
    } else {
        (50.0, 13)
    };
    // The bar of a boss takes the place of the third row.
    let rows = if s.sim.state.boss.is_some() { 2 } else { 3 };
    for (i, it) in held.iter().take(per_row * rows).enumerate() {
        let n = held.len().min(per_row);
        let x = p.w / 2.0 - n as f32 * (size + 5.0) / 2.0 + (i % per_row) as f32 * (size + 5.0);
        let y = 7.0 + (i / per_row) as f32 * (size + 4.0);
        p.plate("plate", x, y, size, size * 0.92, size * 0.17, WHITE);
        p.item(it.id, x + size * 0.17, y + size * 0.08, size * 0.66, 1.0);
        p.outlined(
            Face::Body,
            size * 0.25,
            x + size * 0.92,
            y + size * 0.60,
            Align::Right,
            CREAM,
            &format!("×{}", it.count),
        );
    }
}

fn corner_map(p: &mut Pen, s: &Session, f: &Frame) {
    let (r, cx, cy) = (88.0, p.w - 92.0, 101.0);
    let at = f.camera.eye;
    let span = 62.0;
    let c = s.chart.uv(at.x, at.z);
    let d = span / s.chart.extent;
    let rect = p.px(Rect::new(
        cx - r + 6.0,
        cy - r + 6.0,
        (r - 6.0) * 2.0,
        (r - 6.0) * 2.0,
    ));
    p.ui.map(rect, [c.x - d, c.y - d, c.x + d, c.y + d], WHITE);
    let st = &s.sim.state;
    for (n, (site, state)) in s.sim.level().sites.iter().zip(&st.sites).enumerate() {
        let open = state.uses > 0;
        let icon = match site.kind {
            SiteKind::Objective if state.progress < 1.0 => "map_objective",
            SiteKind::Chest | SiteKind::LargeChest if open => "map_chest",
            SiteKind::Secret if open && state.discovered => "map_chest",
            SiteKind::Merchant => "map_merchant",
            SiteKind::Heirloom if s.sim.legacy_open(n) => "map_shrine",
            SiteKind::Cask => "map_chest",
            SiteKind::Grave if open => "map_objective",
            SiteKind::SacrificeShrine
            | SiteKind::ChallengeShrine
            | SiteKind::ItemChoice
            | SiteKind::Recycler
                if open =>
            {
                "map_shrine"
            }
            SiteKind::BossGate if st.boss.is_none() => "map_boss",
            SiteKind::Exit if st.exit_open => "map_exit",
            _ => continue,
        };
        let mut v = Vec2::new(site.position.x - at.x, site.position.z - at.z) / span * (r - 6.0);
        let goal = match site.kind {
            SiteKind::Objective | SiteKind::Grave => true,
            SiteKind::BossGate => st.objective.complete(),
            SiteKind::Exit => true,
            _ => false,
        };
        if v.length() > r - 16.0 {
            if !goal {
                continue;
            }
            v = v.normalize() * (r - 10.0);
        }
        p.turned(
            icon,
            cx + v.x,
            cy + v.y,
            if goal { 23.0 } else { 17.0 },
            0.0,
            WHITE,
        );
    }
    for (_, e) in st.enemies.iter().filter(|(_, e)| e.awake) {
        let v = Vec2::new(e.pos.x - at.x, e.pos.z - at.z) / span * (r - 6.0);
        if v.length() < r - 12.0 {
            let big = e.def().cost > 30.0;
            p.fill(
                cx + v.x - 2.0,
                cy + v.y - 2.0,
                if big { 6.0 } else { 4.0 },
                if big { 6.0 } else { 4.0 },
                RED,
            );
        }
    }
    p.turned("map_player", cx, cy, 19.0, -f.camera.yaw, WHITE);
    p.image(
        "map_ring",
        cx - r - 5.0,
        cy - r - 5.0,
        r * 2.0 + 10.0,
        r * 2.0 + 10.0,
        WHITE,
    );
    p.outlined(
        Face::Title,
        20.0,
        cx,
        cy - r - 11.0,
        Align::Center,
        CREAM,
        "N",
    );
}

fn vitals(p: &mut Pen, s: &Session, h: f32) {
    let me = &s.sim.state.player;
    let max = me.max_health();
    let portrait = match s.sim.state.config.character {
        CharacterId::OrchardWitch => "portrait_witch",
        #[allow(unreachable_patterns)]
        c => [
            "portrait_witch",
            "portrait_reaper",
            "portrait_huntsman",
            "portrait_scarecrow",
        ][CharacterId::ALL.iter().position(|k| *k == c).unwrap_or(0) % 4],
    };
    let (x, y) = (166.0, h - 90.0);
    let bar = |p: &mut Pen, y: f32, w: f32, bh: f32, fill: &str, t: f32, back: [f32; 4]| {
        p.fill(x, y, w, bh, INK);
        p.fill(x, y + 4.0, w - 14.0, bh - 8.0, back);
        p.bar(fill, x, y + 4.0, w - 14.0, bh - 8.0, t);
        p.image(
            "bar_frame_end",
            x + w - 20.0,
            y - 3.0,
            bh * 0.9,
            bh + 6.0,
            WHITE,
        );
    };
    bar(
        p,
        y,
        272.0,
        36.0,
        "fill_health",
        me.health / max,
        [0.26, 0.13, 0.17, 1.0],
    );
    if me.shield > 0.0 {
        p.bar("fill_shield", x, y + 4.0, 258.0, 9.0, me.shield / max);
    }
    let text = if me.shield >= 1.0 {
        format!("{:.0} / {:.0}  +{:.0}", me.health.ceil(), max, me.shield)
    } else {
        format!("{:.0} / {:.0}", me.health.ceil(), max)
    };
    p.outlined(
        Face::Body,
        21.0,
        x + 130.0,
        y + 5.0,
        Align::Center,
        PALE,
        &text,
    );
    bar(
        p,
        y + 42.0,
        240.0,
        24.0,
        "fill_resource",
        me.resource / s.sim.character().resource.max.max(1.0),
        [0.10, 0.22, 0.26, 1.0],
    );
    p.image(portrait, 8.0, h - 180.0, 176.0, 176.0, WHITE);
    p.image("drop", x + 4.0, y + 38.0, 30.0, 30.0, WHITE);
    let mut sx = x + 20.0;
    for (k, st) in me.statuses.iter() {
        let t = format!("{k:?} {:.0}s", (st.ticks as f32 / 60.0).ceil());
        let tw = p.width(Face::Body, 16.0, &t) + 20.0;
        p.plate("plate", sx, y - 36.0, tw, 30.0, 8.0, WHITE);
        p.text(Face::Body, 16.0, sx + 10.0, y - 31.0, Align::Left, RED, &t);
        sx += tw + 5.0;
    }
}

const PALE: [f32; 4] = [1.0, 0.95, 0.86, 1.0];

pub fn keycap(p: &mut Pen, cx: f32, cy: f32, label: &str, scale: f32) {
    let w = (p.width(Face::Title, 21.0 * scale, label) + 17.0 * scale).max(33.0 * scale);
    let h = 33.0 * scale;
    p.plate(
        "keycap",
        cx - w / 2.0,
        cy - h / 2.0,
        w,
        h,
        8.0 * scale,
        WHITE,
    );
    p.text(
        Face::Title,
        21.0 * scale,
        cx,
        cy - 13.5 * scale,
        Align::Center,
        INK,
        label,
    );
}

fn abilities(p: &mut Pen, s: &Session, keys: &KeyNames) {
    let me = &s.sim.state.player;
    let def = s.sim.character();
    let (size, gap) = (100.0, 15.5);
    let y = p.h - 134.0;
    let steady = s.feel.reduced_motion || !s.feel.flashes;
    for i in 0..4 {
        let slot = &me.abilities[i];
        let x = p.w / 2.0 - 226.0 + i as f32 * (size + gap);
        let poor = me.resource < def.abilities[i].cost;
        let ready = slot.charges > 0;
        let dim = if ready && !poor || i == 3 && me.empowered > 0 {
            WHITE
        } else {
            [0.50, 0.50, 0.56, 1.0]
        };
        let running = i == 3 && me.empowered > 0;
        // A finisher at hand glows until it is used.
        let waits = i == 3 && ready && !poor && !running;
        let hot = s.cues.ready[i] > 0.0 || waits || running;
        let nudge = (s.cues.denied[i] * 18.0).sin() * 4.0 * s.cues.denied[i];
        let x = x + nudge;
        if waits {
            let beat = if steady {
                0.7
            } else {
                0.5 + 0.5 * (s.time * 3.0).sin()
            };
            let g = 6.0 + 5.0 * beat;
            p.plate(
                "plate_hot",
                x - g,
                y - g,
                size + 2.0 * g,
                size + 2.0 * g,
                19.0,
                fade(WHITE, 0.30 + 0.35 * beat),
            );
        }
        p.plate(
            if hot { "plate_hot" } else { "plate" },
            x,
            y,
            size,
            size,
            17.0,
            if ready || running {
                WHITE
            } else {
                [0.78, 0.76, 0.78, 1.0]
            },
        );
        let icon = format!("ability_{}", snake(def.abilities[i].name));
        p.image(
            if p.atlas.image_size(&icon).is_some() {
                &icon
            } else {
                "emblem_leaf"
            },
            x + 13.0,
            y + 10.0,
            size - 26.0,
            size - 26.0,
            dim,
        );
        if running {
            remaining(p, s, x + size / 2.0, y + size / 2.0);
        } else if !ready && slot.cooldown_total > 0.0 {
            let r = p.px(Rect::new(x + 9.0, y + 9.0, size - 18.0, size - 18.0));
            p.ui.sweep(
                r,
                slot.cooldown / slot.cooldown_total,
                [0.06, 0.07, 0.13, 0.66],
            );
            let t = if slot.cooldown >= 1.0 {
                format!("{:.0}s", slot.cooldown.ceil())
            } else {
                format!("{:.1}", slot.cooldown)
            };
            p.outlined(
                Face::Title,
                25.0,
                x + size - 13.0,
                y + 56.0,
                Align::Right,
                CREAM,
                &t,
            );
        } else if slot.max_charges > 1 {
            p.outlined(
                Face::Title,
                21.0,
                x + size - 12.0,
                y + 60.0,
                Align::Right,
                CREAM,
                &slot.charges.to_string(),
            );
        }
        keycap(p, x + size / 2.0, y + size, &keys.abilities[i], 1.0);
    }
}

/// Ring of diamonds round the finisher's icon that goes out as its time does, with the seconds left.
fn remaining(p: &mut Pen, s: &Session, cx: f32, cy: f32) {
    const BEADS: u32 = 28;
    let left = s.sim.state.player.empowered;
    // A run resumed in the middle of one does not know its length.
    let share = left as f32 / s.cues.finisher.max(left).max(1) as f32;
    for i in 0..BEADS {
        let a = i as f32 / BEADS as f32 * std::f32::consts::TAU;
        let lit = (i as f32) < share * BEADS as f32;
        p.turned(
            "diamond",
            cx + a.sin() * 56.0,
            cy - a.cos() * 56.0,
            if lit { 13.0 } else { 7.0 },
            -a,
            if lit { WHITE } else { fade(DIM, 0.6) },
        );
    }
    p.outlined(
        Face::Title,
        27.0,
        cx,
        cy + 10.0,
        Align::Center,
        GOLD,
        &format!("{:.0}", (left as f32 / 60.0).ceil()),
    );
}

/// The second attack beside the abilities: its rest, and for the Witch the seeds that wait for it.
fn second(p: &mut Pen, s: &Session, keys: &KeyNames) {
    let st = &s.sim.state;
    let me = &st.player;
    let size = 76.0;
    let (x, y) = (p.w / 2.0 + 252.0, p.h - 110.0);
    let x = x + (s.cues.denied[5] * 18.0).sin() * 4.0 * s.cues.denied[5];
    let seeds = st
        .projectiles
        .iter()
        .filter(|(_, q)| q.planted && q.side == Side::Player && q.fuse.is_none())
        .count();
    let witch = st.config.character == CharacterId::OrchardWitch;
    let armed = witch && seeds > 0;
    p.plate(
        if armed { "plate_hot" } else { "plate" },
        x,
        y,
        size,
        size,
        13.0,
        WHITE,
    );
    let icon = if witch { "seedling" } else { ammo_icon(s) };
    let swell = if armed { 5.0 * s.seed_pulse() } else { 0.0 };
    p.image(
        icon,
        x + 11.0 - swell / 2.0,
        y + 7.0 - swell / 2.0,
        size - 22.0 + swell,
        size - 22.0 + swell,
        if witch && !armed {
            [0.50, 0.50, 0.56, 1.0]
        } else {
            WHITE
        },
    );
    let slot = &me.secondary;
    if slot.charges == 0 && slot.cooldown_total > 0.0 {
        let r = p.px(Rect::new(x + 7.0, y + 7.0, size - 14.0, size - 14.0));
        p.ui.sweep(
            r,
            slot.cooldown / slot.cooldown_total,
            [0.06, 0.07, 0.13, 0.66],
        );
    }
    if witch {
        p.outlined(
            Face::Title,
            29.0,
            x + size - 5.0,
            y - 8.0,
            Align::Right,
            if armed { GOLD } else { DIM },
            &seeds.to_string(),
        );
    } else if me.tally > 0 {
        let name = s.sim.character().passive.name;
        p.outlined(
            Face::Body,
            19.0,
            x + size / 2.0,
            y - 26.0,
            Align::Center,
            GOLD,
            &format!("{name} ×{}", me.tally),
        );
    }
    keycap(p, x + size / 2.0, y + size, &keys.secondary, 0.85);
}

/// Name and sentence of an ability that is still new, over the ability bar.
fn lesson(p: &mut Pen, s: &Session) {
    let Some((skill, age)) = s.cues.lesson else {
        return;
    };
    let def = s.sim.character().skill(skill);
    let a = (age * 8.0).min(1.0) * ((crate::session::LESSON - age) * 2.0).clamp(0.0, 1.0);
    let tw = p
        .width(Face::Body, 21.0, def.sentence)
        .max(p.width(Face::Title, 25.0, def.name));
    let (w, cx, y) = (tw + 48.0, p.w / 2.0, p.h - 232.0);
    p.plate("plate", cx - w / 2.0, y, w, 70.0, 14.0, fade(WHITE, a));
    p.text(
        Face::Title,
        25.0,
        cx,
        y + 8.0,
        Align::Center,
        fade(GOLD, a),
        def.name,
    );
    p.text(
        Face::Body,
        21.0,
        cx,
        y + 37.0,
        Align::Center,
        fade(CREAM, a),
        def.sentence,
    );
}

/// Every skill as a card over the ability bar: key, name and what it does.
fn cards(p: &mut Pen, s: &Session, keys: &KeyNames) {
    let def = s.sim.character();
    let gap = 8.0;
    let w = ((p.w - 40.0).min(1500.0) - gap * 5.0) / 6.0;
    let h = 222.0;
    let (x0, y) = (p.w / 2.0 - w * 3.0 - gap * 2.5, p.h - 196.0 - h);
    for (i, skill) in Skill::ALL.into_iter().enumerate() {
        let d = def.skill(skill);
        let key = match skill {
            Skill::Primary => &keys.primary,
            Skill::Secondary => &keys.secondary,
            Skill::Ability(k) => &keys.abilities[k as usize],
        };
        let x = x0 + i as f32 * (w + gap);
        p.plate("panel", x, y, w, h, 12.0, WHITE);
        let icon = format!("ability_{}", snake(d.name));
        let icon = match skill {
            Skill::Ability(_) if p.atlas.image_size(&icon).is_some() => icon.as_str(),
            Skill::Secondary if def.id == CharacterId::OrchardWitch => "seedling",
            _ => ammo_icon(s),
        };
        p.image(icon, x + 14.0, y + 12.0, 52.0, 52.0, WHITE);
        let cap = p.width(Face::Title, 21.0, key) + 17.0;
        keycap(p, x + w - 14.0 - cap.max(33.0) / 2.0, y + 36.0, key, 1.0);
        let mut ty = y + 70.0;
        for l in p.wrap(Face::Title, 20.0, w - 28.0, d.name) {
            p.text(Face::Title, 20.0, x + 14.0, ty, Align::Left, GOLD, &l);
            ty += 22.0;
        }
        ty += 3.0;
        for l in p.wrap(Face::Body, 17.0, w - 28.0, d.sentence) {
            p.text(Face::Body, 17.0, x + 14.0, ty, Align::Left, CREAM, &l);
            ty += 20.5;
        }
    }
}
