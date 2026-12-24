//! Every screen outside the fight. Each draws itself and says what should happen next.

use crate::achievements::DEEDS;
use crate::controls::{Act, Devices, label};
use crate::hud::{CREAM, DIM, GOLD, INK, Pen, RED, WHITE, fade, keycap};
use crate::profile::{Profile, Record, known_enemy, source_name};
use crate::session::{Session, rarity_color, short};
use crate::widgets::{Ui, sheet};
use pa_render::ui::{Align, Face, Rect};
use pa_sim::items::{self, ItemDef};
use pa_sim::{BossId, CharacterId, Command, Difficulty, enemy};
use pa_world::SiteKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Play,
    Title,
    Characters,
    Difficulty,
    Settings,
    Controls,
    Pause,
    Satchel,
    Items,
    Enemies,
    Achievements,
    History,
    Credits,
    Summary,
    Merchant,
    Recycler,
}

/// What a screen asks of the game.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Go(Screen),
    Back,
    Begin,
    Resume,
    Abandon,
    ToTitle,
    Quit,
    Command(Command),
    /// Settings changed and must take effect.
    Apply,
    Rebind(Act, usize),
}

pub struct Choices {
    pub character: CharacterId,
    pub difficulty: Difficulty,
    pub endless: bool,
    pub seed_text: String,
    pub summary: Option<(Record, Vec<String>)>,
    pub can_resume: bool,
    pub in_run: bool,
    pub waiting: Option<(Act, usize)>,
    pub tab: usize,
    pub shown_item: usize,
    pub shown_enemy: usize,
    /// Adapter and backend, for the settings page.
    pub renderer: String,
}

impl Default for Choices {
    fn default() -> Self {
        Choices {
            character: CharacterId::OrchardWitch,
            difficulty: Difficulty::Autumn,
            endless: false,
            seed_text: String::new(),
            summary: None,
            can_resume: false,
            in_run: false,
            waiting: None,
            tab: 0,
            shown_item: 0,
            shown_enemy: 0,
            renderer: String::new(),
        }
    }
}

const PORTRAITS: [&str; 4] = [
    "portrait_witch",
    "portrait_reaper",
    "portrait_huntsman",
    "portrait_scarecrow",
];

pub fn draw(
    s: Screen,
    u: &mut Ui,
    p: &mut Pen,
    c: &mut Choices,
    pr: &mut Profile,
    run: &Session,
    d: &Devices,
) -> Option<Ask> {
    if s != Screen::Title {
        p.fill(
            0.0,
            0.0,
            p.w,
            p.h,
            fade(INK, if s == Screen::Pause { 0.55 } else { 0.72 }),
        );
    }
    let ask = match s {
        Screen::Play => None,
        Screen::Title => title(u, p, c),
        Screen::Characters => characters(u, p, c, pr),
        Screen::Difficulty => difficulty(u, p, c, pr, d),
        Screen::Settings => settings(u, p, c, pr),
        Screen::Controls => controls(u, p, c, pr),
        Screen::Pause => pause(u, p, run),
        Screen::Satchel => satchel(u, p, run),
        Screen::Items => encyclopedia(u, p, c, pr),
        Screen::Enemies => bestiary(u, p, c, pr),
        Screen::Achievements => achievements(u, p, pr),
        Screen::History => history(u, p, pr),
        Screen::Credits => credits(u, p),
        Screen::Summary => summary(u, p, c, run),
        Screen::Merchant => merchant(u, p, run),
        Screen::Recycler => recycler(u, p, run),
    };
    let closes =
        !matches!(s, Screen::Title | Screen::Play | Screen::Summary) && c.waiting.is_none();
    ask.or_else(|| (u.back && closes).then_some(Ask::Back))
}

fn footer(u: &mut Ui, p: &mut Pen, r: Rect) -> Option<Ask> {
    u.button(
        p,
        Rect::new(p.w / 2.0 - 110.0, r.y + r.h - 34.0, 220.0, 50.0),
        "Back",
        true,
    )
    .then_some(Ask::Back)
}

fn lines(p: &mut Pen, px: f32, x: f32, mut y: f32, w: f32, c: [f32; 4], t: &str) -> f32 {
    for l in p.wrap(Face::Body, px, w, t) {
        p.text(Face::Body, px, x, y, Align::Left, c, &l);
        y += px * 1.28;
    }
    y
}

fn title(u: &mut Ui, p: &mut Pen, c: &mut Choices) -> Option<Ask> {
    p.fill(0.0, 0.0, p.w, p.h, fade(INK, 0.16));
    let x = (p.w * 0.27).max(300.0);
    p.image("sun", x - 62.0, 58.0, 124.0, 124.0, WHITE);
    p.outlined(
        Face::Title,
        104.0,
        x,
        172.0,
        Align::Center,
        CREAM,
        "Permanent",
    );
    p.outlined(Face::Title, 104.0, x, 262.0, Align::Center, GOLD, "Autumn");
    for s in [-1.0, 1.0] {
        p.turned(
            "leaf_sprig",
            x + s * 236.0,
            328.0,
            70.0,
            if s < 0.0 { std::f32::consts::PI } else { 0.0 },
            WHITE,
        );
    }
    let mut out = None;
    let mut y = 402.0;
    let mut b = |p: &mut Pen, t: &str, on: bool, a: Ask| {
        if u.button(p, Rect::new(x - 170.0, y, 340.0, 52.0), t, on) {
            out = Some(a);
        }
        y += 57.0;
    };
    if c.can_resume {
        b(p, "Continue", true, Ask::Resume);
    }
    b(p, "New run", true, Ask::Go(Screen::Characters));
    b(p, "Items", true, Ask::Go(Screen::Items));
    b(p, "Enemies", true, Ask::Go(Screen::Enemies));
    b(p, "Achievements", true, Ask::Go(Screen::Achievements));
    b(p, "Past runs", true, Ask::Go(Screen::History));
    b(p, "Settings", true, Ask::Go(Screen::Settings));
    let _ = b;
    for (i, (t, a)) in [("Credits", Ask::Go(Screen::Credits)), ("Quit", Ask::Quit)]
        .into_iter()
        .enumerate()
        .take(if cfg!(target_arch = "wasm32") { 1 } else { 2 })
    {
        if u.button(
            p,
            Rect::new(x - 170.0 + i as f32 * 173.0, y, 167.0, 48.0),
            t,
            true,
        ) {
            out = Some(a);
        }
    }
    p.outlined(
        Face::Body,
        16.0,
        p.w - 16.0,
        p.h - 28.0,
        Align::Right,
        CREAM,
        concat!("version ", env!("CARGO_PKG_VERSION")),
    );
    out
}

fn characters(u: &mut Ui, p: &mut Pen, c: &mut Choices, pr: &Profile) -> Option<Ask> {
    let r = sheet(p, 1400.0, 850.0, "Who walks the road?");
    let n = CharacterId::ALL.len();
    let w = (r.w - 14.0 * (n - 1) as f32) / n as f32;
    for (i, id) in CharacterId::ALL.into_iter().enumerate() {
        let q = Rect::new(r.x + i as f32 * (w + 14.0), r.y, w, 270.0);
        let open = pr.has(id);
        let hot = u.area(q, false);
        let sel = c.character == id;
        p.plate(
            if sel || hot { "plate_hot" } else { "plate" },
            q.x,
            q.y,
            q.w,
            q.h,
            18.0,
            WHITE,
        );
        let s = 196.0f32.min(q.w - 20.0);
        p.image(
            PORTRAITS[i % 4],
            q.x + (q.w - s) / 2.0,
            q.y + 14.0,
            s,
            s,
            if open { WHITE } else { [0.16, 0.17, 0.26, 1.0] },
        );
        if !open {
            p.image(
                "lock",
                q.x + q.w / 2.0 - 30.0,
                q.y + 90.0,
                60.0,
                60.0,
                WHITE,
            );
        }
        p.text(
            Face::Title,
            27.0,
            q.x + q.w / 2.0,
            q.y + 220.0,
            Align::Center,
            if sel { GOLD } else { CREAM },
            id.def().name,
        );
        if hot && open {
            c.character = id;
        }
        if u.chosen(q, hot) && open {
            return Some(Ask::Go(Screen::Difficulty));
        }
        if hot && !open {
            p.outlined(
                Face::Body,
                21.0,
                p.w / 2.0,
                r.y + r.h - 62.0,
                Align::Center,
                GOLD,
                id.def().unlock,
            );
        }
    }
    let d = c.character.def();
    let y = r.y + 288.0;
    let half = r.w * 0.36;
    let mut yy = lines(p, 19.0, r.x, y, half - 24.0, CREAM, d.description) + 8.0;
    let own = &d.passive;
    p.text(Face::Title, 22.0, r.x, yy, Align::Left, GOLD, own.name);
    yy = lines(p, 18.0, r.x, yy + 28.0, half - 24.0, CREAM, own.sentence);
    yy = lines(p, 15.0, r.x, yy + 2.0, half - 24.0, DIM, own.numbers) + 8.0;
    p.text(
        Face::Body,
        18.0,
        r.x,
        yy,
        Align::Left,
        DIM,
        &format!(
            "Health {:.0}   Damage {:.0}   {}   {}",
            d.health, d.damage, d.weapon.name, d.resource.name
        ),
    );
    let skills = [
        (&d.primary, "LMB"),
        (&d.secondary, "RMB"),
        (&d.abilities[0], "Q"),
        (&d.abilities[1], "E"),
        (&d.abilities[2], "SHIFT"),
        (&d.abilities[3], "R"),
    ];
    let sw = (r.w - half) / 2.0;
    for (i, (s, k)) in skills.into_iter().enumerate() {
        let (x, y) = (r.x + half + (i % 2) as f32 * sw, y + (i / 2) as f32 * 124.0);
        let icon = format!("ability_{}", crate::actors::snake(s.name));
        if p.atlas.image_size(&icon).is_some() {
            p.plate("plate", x, y, 70.0, 70.0, 12.0, WHITE);
            p.image(&icon, x + 8.0, y + 8.0, 54.0, 54.0, WHITE);
        } else {
            keycap(p, x + 35.0, y + 32.0, k, 1.1);
        }
        p.text(
            Face::Title,
            20.0,
            x + 82.0,
            y - 2.0,
            Align::Left,
            GOLD,
            s.name,
        );
        let below = lines(p, 16.0, x + 82.0, y + 23.0, sw - 96.0, CREAM, s.sentence);
        lines(p, 14.0, x + 82.0, below + 2.0, sw - 96.0, DIM, s.numbers);
    }
    let ry = r.y + r.h - 34.0;
    if u.button(
        p,
        Rect::new(p.w / 2.0 - 250.0, ry, 220.0, 50.0),
        "Back",
        true,
    ) {
        return Some(Ask::Back);
    }
    u.button(
        p,
        Rect::new(p.w / 2.0 + 30.0, ry, 220.0, 50.0),
        "Onward",
        true,
    )
    .then_some(Ask::Go(Screen::Difficulty))
}

fn difficulty(u: &mut Ui, p: &mut Pen, c: &mut Choices, pr: &Profile, d: &Devices) -> Option<Ask> {
    let r = sheet(p, 860.0, 820.0, "How late is the season?");
    u.prefer(Rect::new(
        r.x,
        r.y + c.difficulty as u32 as f32 * 100.0,
        r.w,
        93.0,
    ));
    for (i, k) in Difficulty::ALL.into_iter().enumerate() {
        let q = Rect::new(r.x, r.y + i as f32 * 100.0, r.w, 93.0);
        let sel = c.difficulty == k;
        let hot = u.area(q, false);
        p.plate(
            if hot { "plate_hot" } else { "plate" },
            q.x,
            q.y,
            q.w,
            q.h,
            15.0,
            WHITE,
        );
        p.image(
            [
                "sun",
                "emblem_leaf",
                "emblem_peak",
                "emblem_moon",
                "badge_last_leaf",
            ][i],
            q.x + 14.0,
            q.y + 10.0,
            64.0,
            64.0,
            WHITE,
        );
        p.text(
            Face::Title,
            26.0,
            q.x + 92.0,
            q.y + 12.0,
            Align::Left,
            if sel { GOLD } else { CREAM },
            k.def().name,
        );
        lines(
            p,
            18.0,
            q.x + 92.0,
            q.y + 42.0,
            q.w - 150.0,
            CREAM,
            k.def().description,
        );
        if sel {
            p.turned(
                "diamond",
                q.x + q.w - 32.0,
                q.y + q.h / 2.0,
                30.0,
                0.0,
                GOLD,
            );
        }
        if u.chosen(q, hot) {
            if sel {
                return Some(Ask::Begin);
            }
            c.difficulty = k;
        }
    }
    let y = r.y + 516.0;
    if pr.endless_open() {
        u.toggle(
            p,
            Rect::new(r.x, y, r.w, 38.0),
            "Endless: the road goes round",
            &mut c.endless,
        );
    } else {
        p.text(
            Face::Body,
            19.0,
            r.x + 14.0,
            y + 6.0,
            Align::Left,
            DIM,
            "Endless autumn opens once a run is completed.",
        );
    }
    // Digits typed here choose the seed.
    for ch in d.typed.chars().filter(char::is_ascii_digit) {
        if c.seed_text.len() < 18 {
            c.seed_text.push(ch);
        }
    }
    if d.pressed.iter().any(|k| k == "Backspace") {
        c.seed_text.pop();
    }
    let seed = if c.seed_text.is_empty() {
        "by chance (type digits to choose)".into()
    } else {
        c.seed_text.clone()
    };
    p.text(
        Face::Body,
        19.0,
        r.x + 14.0,
        y + 48.0,
        Align::Left,
        CREAM,
        &format!("Seed: {seed}"),
    );
    let ry = r.y + r.h - 34.0;
    if u.button(
        p,
        Rect::new(p.w / 2.0 - 250.0, ry, 220.0, 50.0),
        "Back",
        true,
    ) {
        return Some(Ask::Back);
    }
    u.button(
        p,
        Rect::new(p.w / 2.0 + 30.0, ry, 220.0, 50.0),
        "Begin",
        true,
    )
    .then_some(Ask::Begin)
}

fn settings(u: &mut Ui, p: &mut Pen, c: &mut Choices, pr: &mut Profile) -> Option<Ask> {
    let r = sheet(p, 980.0, 800.0, "Settings");
    let tabs = ["Picture", "Sound", "Play", "Comfort"];
    for (i, t) in tabs.iter().enumerate() {
        let w = r.w / 4.0;
        let q = Rect::new(r.x + i as f32 * w, r.y - 6.0, w - 8.0, 44.0);
        if u.button(p, q, t, true) {
            c.tab = i;
        }
        if c.tab == i {
            p.fill(q.x + 14.0, q.y + q.h - 2.0, q.w - 28.0, 3.0, GOLD);
        }
    }
    let s = &mut pr.settings;
    let mut y = r.y + 54.0;
    let mut row = || {
        let q = Rect::new(r.x, y, r.w, 40.0);
        y += 42.0;
        q
    };
    let mut ch = false;
    let mut ask = None;
    let pct = |v: f32| format!("{:.0}%", v * 100.0);
    match c.tab {
        0 => {
            let q = &mut s.quality;
            let mut at = crate::presets::which(q);
            if u.cycle(p, row(), "Quality", &mut at, &crate::presets::NAMES) {
                *q = crate::presets::apply(q, at);
                ch = true;
            }
            ch |= u.toggle(p, row(), "Full screen", &mut s.fullscreen);
            ch |= u.toggle(p, row(), "Vertical sync", &mut s.vsync);
            let limits = [0, 60, 90, 120, 144, 240];
            let mut l = limits.iter().position(|x| *x == s.fps_limit).unwrap_or(0);
            if u.cycle(
                p,
                row(),
                "Frame limit",
                &mut l,
                &["None", "60", "90", "120", "144", "240"],
            ) {
                s.fps_limit = limits[l];
                ch = true;
            }
            let mut sh = q.shadows as usize;
            if u.cycle(p, row(), "Shadows", &mut sh, &["Off", "Soft", "Full"]) {
                q.shadows = sh as u32;
                ch = true;
            }
            let t = pct(q.vegetation);
            ch |= u.slider(
                p,
                row(),
                "Grass and leaves",
                &mut q.vegetation,
                (0.1, 1.0),
                &t,
            );
            let t = pct(q.particles);
            ch |= u.slider(p, row(), "Particles", &mut q.particles, (0.2, 1.0), &t);
            let t = pct(q.draw_distance);
            ch |= u.slider(
                p,
                row(),
                "Draw distance",
                &mut q.draw_distance,
                (0.4, 1.5),
                &t,
            );
            let t = pct(q.render_scale);
            ch |= u.slider(
                p,
                row(),
                "Resolution scale",
                &mut q.render_scale,
                (0.5, 1.0),
                &t,
            );
            ch |= u.toggle(p, row(), "Ambient shading", &mut q.ambient_occlusion);
            let mut aa = usize::from(q.msaa > 1);
            if u.cycle(p, row(), "Edge smoothing", &mut aa, &["Off", "On"]) {
                q.msaa = if aa == 1 { 4 } else { 1 };
                ch = true;
            }
            ch |= u.toggle(p, row(), "Glow", &mut q.bloom);
            let t = pct(q.ink);
            ch |= u.slider(p, row(), "Ink lines", &mut q.ink, (0.0, 1.0), &t);
            ch |= u.toggle(
                p,
                row(),
                "Half-size textures (after restart)",
                &mut q.texture_half,
            );
            let line = format!("Renderer: {}", c.renderer);
            p.text(
                Face::Body,
                16.0,
                r.x + 6.0,
                r.y + r.h - 20.0,
                Align::Left,
                DIM,
                &line,
            );
        }
        1 => {
            for (n, v) in [
                ("Everything", &mut s.master),
                ("Fight and world", &mut s.effects),
                ("Surroundings", &mut s.ambience),
                ("Menus", &mut s.interface),
                ("Music", &mut s.music),
            ] {
                let t = pct(*v);
                ch |= u.slider(p, row(), n, v, (0.0, 1.0), &t);
            }
        }
        2 => {
            let t = format!("{:.2}", s.sensitivity);
            ch |= u.slider(
                p,
                row(),
                "Mouse sensitivity",
                &mut s.sensitivity,
                (0.1, 3.0),
                &t,
            );
            let t = format!("{:.2}", s.pad_sensitivity);
            ch |= u.slider(
                p,
                row(),
                "Stick sensitivity",
                &mut s.pad_sensitivity,
                (0.2, 3.0),
                &t,
            );
            ch |= u.toggle(p, row(), "Invert up and down", &mut s.invert_y);
            let t = format!("{:.0} degrees", s.fov);
            ch |= u.slider(p, row(), "Field of view", &mut s.fov, (50.0, 85.0), &t);
            ch |= u.toggle(p, row(), "Sprint stays on", &mut s.sprint_toggle);
            ch |= u.toggle(p, row(), "Damage numbers", &mut s.damage_numbers);
            if u.button(p, Rect::new(r.x, y + 14.0, 300.0, 48.0), "Controls", true) {
                ask = Some(Ask::Go(Screen::Controls));
            }
        }
        _ => {
            ch |= u.toggle(p, row(), "Reduced motion", &mut s.reduced_motion);
            let t = pct(s.bob);
            ch |= u.slider(p, row(), "Walking sway", &mut s.bob, (0.0, 1.0), &t);
            let t = pct(s.shake);
            ch |= u.slider(p, row(), "Camera shake", &mut s.shake, (0.0, 1.0), &t);
            let t = pct(s.hit_feedback);
            ch |= u.slider(
                p,
                row(),
                "Hit feedback",
                &mut s.hit_feedback,
                (0.0, 1.0),
                &t,
            );
            ch |= u.toggle(p, row(), "Bright flashes", &mut s.flashes);
            let t = pct(s.ui_scale);
            ch |= u.slider(p, row(), "Interface size", &mut s.ui_scale, (0.7, 1.3), &t);
            ch |= u.toggle(p, row(), "Strong outlines on enemies", &mut s.high_contrast);
        }
    }
    ask.or_else(|| footer(u, p, r)).or(ch.then_some(Ask::Apply))
}

fn controls(u: &mut Ui, p: &mut Pen, c: &mut Choices, pr: &mut Profile) -> Option<Ask> {
    let r = sheet(p, 900.0, 840.0, "Controls");
    p.text(
        Face::Body,
        18.0,
        r.x + r.w * 0.55,
        r.y - 8.0,
        Align::Center,
        DIM,
        "Keys and mouse",
    );
    p.text(
        Face::Body,
        18.0,
        r.x + r.w * 0.84,
        r.y - 8.0,
        Align::Center,
        DIM,
        "Gamepad",
    );
    let mut out = None;
    for (i, (act, name, _)) in Act::ALL.iter().enumerate() {
        let y = r.y + 18.0 + i as f32 * 41.0;
        p.text(
            Face::Body,
            21.0,
            r.x + 14.0,
            y + 6.0,
            Align::Left,
            CREAM,
            name,
        );
        for k in 0..2 {
            let q = Rect::new(r.x + r.w * (0.42 + 0.29 * k as f32), y, r.w * 0.26, 37.0);
            let text = if c.waiting == Some((*act, k)) {
                "press...".to_string()
            } else {
                label(&pr.settings.bindings[act][k])
            };
            if u.button(p, q, &text, true) && c.waiting.is_none() {
                out = Some(Ask::Rebind(*act, k));
            }
        }
    }
    let ry = r.y + r.h - 32.0;
    if u.button(p, Rect::new(r.x, ry, 260.0, 46.0), "Restore", true) {
        pr.settings.bindings = crate::controls::default_bindings();
        out = Some(Ask::Apply);
    }
    if u.button(
        p,
        Rect::new(r.x + r.w - 220.0, ry, 220.0, 46.0),
        "Back",
        true,
    ) {
        out = Some(Ask::Back);
    }
    out
}

fn pause(u: &mut Ui, p: &mut Pen, run: &Session) -> Option<Ask> {
    let r = sheet(p, 460.0, 520.0, "Resting");
    let mut out = None;
    for (i, (t, a)) in [
        ("Walk on", Ask::Back),
        ("Satchel", Ask::Go(Screen::Satchel)),
        ("Items", Ask::Go(Screen::Items)),
        ("Settings", Ask::Go(Screen::Settings)),
        ("Save and leave", Ask::ToTitle),
        ("Give up the run", Ask::Abandon),
    ]
    .into_iter()
    .enumerate()
    {
        if u.button(
            p,
            Rect::new(r.x + 20.0, r.y + 4.0 + i as f32 * 62.0, r.w - 40.0, 54.0),
            t,
            true,
        ) {
            out = Some(a);
        }
    }
    p.text(
        Face::Body,
        17.0,
        p.w / 2.0,
        r.y + r.h - 24.0,
        Align::Center,
        DIM,
        &format!("Seed {}", run.sim.state.config.seed),
    );
    out
}

fn item_card(p: &mut Pen, d: &ItemDef, r: Rect, count: u32) {
    p.image(
        &format!("item_{}", crate::actors::snake(d.name)),
        r.x + r.w / 2.0 - 60.0,
        r.y + 6.0,
        120.0,
        120.0,
        WHITE,
    );
    p.text(
        Face::Title,
        28.0,
        r.x + r.w / 2.0,
        r.y + 132.0,
        Align::Center,
        rarity_color(d.rarity),
        d.name,
    );
    let class = match trophy_of(d) {
        Some(b) => format!("Trophy of {}", b.def().title),
        None => format!("{:?}", d.rarity),
    };
    let sub = if count > 0 {
        format!("{class}, {count} held")
    } else {
        class
    };
    p.text(
        Face::Body,
        17.0,
        r.x + r.w / 2.0,
        r.y + 166.0,
        Align::Center,
        DIM,
        &sub,
    );
    let y = lines(
        p,
        20.0,
        r.x + 8.0,
        r.y + 200.0,
        r.w - 16.0,
        CREAM,
        d.description,
    );
    lines(p, 17.0, r.x + 8.0, y + 10.0, r.w - 16.0, GOLD, d.stacking);
}

/// The boss that alone gives this item.
fn trophy_of(d: &ItemDef) -> Option<BossId> {
    BossId::ALL.into_iter().find(|b| b.def().trophy == d.id)
}

/// Grid of item emblems. Returns the focused and the chosen index.
#[allow(clippy::too_many_arguments)]
fn grid(
    u: &mut Ui,
    p: &mut Pen,
    view: Rect,
    cell: f32,
    n: usize,
    mut draw: impl FnMut(&mut Pen, usize, Rect, bool),
) -> (Option<usize>, Option<usize>) {
    let cols = ((view.w / cell) as usize).max(1);
    let rows = n.div_ceil(cols);
    let off = u.scrolled(view, rows as f32 * cell);
    let (mut hot, mut chosen) = (None, None);
    for i in 0..n {
        let q = Rect::new(
            view.x + (i % cols) as f32 * cell,
            view.y + (i / cols) as f32 * cell - off,
            cell - 6.0,
            cell - 6.0,
        );
        if q.y < view.y - cell || q.y > view.y + view.h {
            continue;
        }
        // Rows leaving the window fade rather than spill over its edge.
        let inside = q.y >= view.y - 2.0 && q.y + q.h <= view.y + view.h + 8.0;
        let h = u.area(q, false);
        if inside {
            p.plate(
                if h { "plate_hot" } else { "slot" },
                q.x,
                q.y,
                q.w,
                q.h,
                cell * 0.16,
                WHITE,
            );
            draw(p, i, q, h);
        }
        if h {
            hot = Some(i);
        }
        if u.chosen(q, h) {
            chosen = Some(i);
        }
    }
    if rows as f32 * cell > view.h {
        let t = view.h / (rows as f32 * cell);
        p.fill(
            view.x + view.w + 4.0,
            view.y,
            4.0,
            view.h,
            fade(CREAM, 0.15),
        );
        p.fill(
            view.x + view.w + 4.0,
            view.y + off * t,
            4.0,
            view.h * t,
            GOLD,
        );
    }
    (hot, chosen)
}

fn held_grid(u: &mut Ui, p: &mut Pen, run: &Session, view: Rect) -> (Option<usize>, Option<usize>) {
    let held = &run.sim.state.player.items;
    grid(u, p, view, 84.0, held.len(), |p, i, q, _| {
        p.item(held[i].id, q.x + 10.0, q.y + 6.0, 58.0, 1.0);
        p.fill(
            q.x + 12.0,
            q.y + q.h - 8.0,
            q.w - 24.0,
            3.0,
            rarity_color(items::def(held[i].id).rarity),
        );
        p.outlined(
            Face::Body,
            19.0,
            q.x + q.w - 7.0,
            q.y + q.h - 32.0,
            Align::Right,
            CREAM,
            &format!("×{}", held[i].count),
        );
    })
}

fn satchel(u: &mut Ui, p: &mut Pen, run: &Session) -> Option<Ask> {
    let r = sheet(p, 1420.0, 820.0, "Satchel");
    let me = &run.sim.state.player;
    let view = Rect::new(r.x, r.y, 600.0, r.h - 60.0);
    if me.items.is_empty() {
        p.text(
            Face::Body,
            21.0,
            view.x + 10.0,
            view.y + 10.0,
            Align::Left,
            DIM,
            "Nothing gathered yet.",
        );
    }
    let (hot, _) = held_grid(u, p, run, view);
    let mx = r.x + r.w - 390.0;
    let mr = Rect::new(mx * p.k, r.y * p.k, 380.0 * p.k, 380.0 * p.k);
    p.ui.map(mr, [0.0, 0.0, 1.0, 1.0], WHITE);
    p.image("map_ring", mx - 12.0, r.y - 12.0, 404.0, 404.0, WHITE);
    let at = |x: f32, z: f32| {
        let q = run.chart.uv(x, z);
        (mx + q.x * 380.0, r.y + q.y * 380.0)
    };
    for (n, (s, st)) in run
        .sim
        .level()
        .sites
        .iter()
        .zip(&run.sim.state.sites)
        .enumerate()
    {
        let icon = match s.kind {
            SiteKind::Objective if st.progress < 1.0 => "map_objective",
            SiteKind::Merchant => "map_merchant",
            SiteKind::Heirloom if run.sim.legacy_open(n) => "map_shrine",
            SiteKind::Cask => "map_chest",
            SiteKind::Grave if st.uses > 0 => "map_objective",
            SiteKind::BossGate => "map_boss",
            SiteKind::Exit if run.sim.state.exit_open => "map_exit",
            SiteKind::SacrificeShrine
            | SiteKind::ChallengeShrine
            | SiteKind::ItemChoice
            | SiteKind::Recycler
                if st.uses > 0 =>
            {
                "map_shrine"
            }
            _ => continue,
        };
        let (x, y) = at(s.position.x, s.position.z);
        p.turned(icon, x, y, 22.0, 0.0, WHITE);
    }
    let (x, y) = at(me.pos.x, me.pos.z);
    p.turned("map_player", x, y, 24.0, -me.yaw, WHITE);
    let sx = r.x + 640.0;
    if let Some(i) = hot.filter(|i| *i < me.items.len()) {
        item_card(
            p,
            items::def(me.items[i].id),
            Rect::new(sx, r.y, 320.0, 400.0),
            me.items[i].count,
        );
    }
    use pa_sim::stats::Stat;
    let st = |s| me.stats.get(s);
    let rows = [
        ("Health", format!("{:.0}", me.max_health())),
        ("Damage", format!("{:.0}", st(Stat::Damage))),
        ("Attack speed", format!("{:.2}", st(Stat::AttackSpeed))),
        (
            "Critical chance",
            format!("{:.0}%", st(Stat::CritChance) * 100.0),
        ),
        ("Armour", format!("{:.0}", st(Stat::Armour))),
        ("Speed", format!("{:.2}", st(Stat::MoveSpeed))),
        ("Luck", format!("{:.0}", st(Stat::Luck))),
    ];
    for (i, (n, v)) in rows.iter().enumerate() {
        let y = r.y + 410.0 + i as f32 * 30.0;
        p.text(Face::Body, 20.0, mx + 20.0, y, Align::Left, CREAM, n);
        p.text(Face::Body, 20.0, mx + 370.0, y, Align::Right, GOLD, v);
    }
    footer(u, p, r)
}

fn encyclopedia(u: &mut Ui, p: &mut Pen, c: &mut Choices, pr: &Profile) -> Option<Ask> {
    let r = sheet(p, 1380.0, 830.0, "Items");
    let all: Vec<_> = items::all().collect();
    let view = Rect::new(r.x, r.y + 26.0, 900.0, r.h - 92.0);
    let known = |d: &ItemDef| pr.items.contains_key(d.name);
    p.text(
        Face::Body,
        18.0,
        r.x,
        r.y - 6.0,
        Align::Left,
        DIM,
        &format!(
            "{} of {} found",
            all.iter().filter(|d| known(d)).count(),
            all.len()
        ),
    );
    let (hot, _) = grid(u, p, view, 88.0, all.len(), |p, i, q, _| {
        let k = known(all[i]);
        p.image(
            &format!("item_{}", crate::actors::snake(all[i].name)),
            q.x + 11.0,
            q.y + 9.0,
            60.0,
            60.0,
            if k { WHITE } else { [0.20, 0.21, 0.30, 1.0] },
        );
        p.fill(
            q.x + 12.0,
            q.y + q.h - 8.0,
            q.w - 24.0,
            3.0,
            fade(rarity_color(all[i].rarity), if k { 1.0 } else { 0.35 }),
        );
    });
    c.shown_item = hot.unwrap_or(c.shown_item).min(all.len() - 1);
    let d = all[c.shown_item];
    let card = Rect::new(r.x + 940.0, r.y, r.w - 940.0, 500.0);
    if known(d) {
        item_card(p, d, card, 0);
        p.text(
            Face::Body,
            17.0,
            card.x + card.w / 2.0,
            r.y + r.h - 100.0,
            Align::Center,
            DIM,
            &format!("Gathered {} times", pr.items[d.name]),
        );
    } else {
        p.text(
            Face::Title,
            28.0,
            card.x + card.w / 2.0,
            card.y + 132.0,
            Align::Center,
            DIM,
            "Not yet found",
        );
        p.text(
            Face::Body,
            18.0,
            card.x + card.w / 2.0,
            card.y + 170.0,
            Align::Center,
            rarity_color(d.rarity),
            &match (trophy_of(d), d.rarity) {
                // A boss that has been met has a name.
                (Some(b), _) if known_enemy(pr, b.def().body) > 0 => {
                    format!("Trophy of {}", b.def().title)
                }
                (Some(b), _) => format!("Trophy of the guardian of {}", b.def().region.name()),
                (_, r) => format!("{r:?}"),
            },
        );
    }
    footer(u, p, r)
}

fn bestiary(u: &mut Ui, p: &mut Pen, c: &mut Choices, pr: &Profile) -> Option<Ask> {
    let r = sheet(p, 1240.0, 830.0, "Enemies");
    let all: Vec<_> = enemy::roster().collect();
    let h = 46.0;
    let view = Rect::new(r.x, r.y, 430.0, r.h - 60.0);
    let off = u.scrolled(view, all.len() as f32 * h);
    for (i, d) in all.iter().enumerate() {
        let q = Rect::new(view.x, view.y + i as f32 * h - off, view.w, h - 4.0);
        if q.y < view.y - h * 1.5 || q.y > view.y + view.h {
            continue;
        }
        let hot = u.area(q, false);
        if hot {
            c.shown_enemy = i;
        }
        if q.y < view.y - 2.0 || q.y + q.h > view.y + view.h + 6.0 {
            continue;
        }
        let n = known_enemy(pr, d.kind);
        if c.shown_enemy == i {
            p.fill(q.x, q.y, q.w, q.h, fade(CREAM, 0.10));
            p.fill(q.x, q.y, 3.0, q.h, GOLD);
        }
        p.text(
            Face::Body,
            21.0,
            q.x + 14.0,
            q.y + 7.0,
            Align::Left,
            if n == 0 {
                DIM
            } else if d.boss {
                GOLD
            } else {
                CREAM
            },
            if n > 0 { d.name } else { "Not yet met" },
        );
        p.text(
            Face::Body,
            18.0,
            q.x + q.w - 10.0,
            q.y + 9.0,
            Align::Right,
            DIM,
            &if n > 0 { n.to_string() } else { String::new() },
        );
    }
    let d = all[c.shown_enemy.min(all.len() - 1)];
    let x = r.x + 480.0;
    let w = r.w - 490.0;
    if known_enemy(pr, d.kind) > 0 {
        p.text(
            Face::Title,
            36.0,
            x,
            r.y,
            Align::Left,
            if d.boss { GOLD } else { CREAM },
            d.name,
        );
        let mut y = lines(p, 21.0, x, r.y + 52.0, w, CREAM, d.description) + 14.0;
        let place = d
            .regions
            .iter()
            .map(|r| r.name())
            .collect::<Vec<_>>()
            .join(", ");
        if !place.is_empty() {
            y = lines(p, 19.0, x, y, w, DIM, &format!("Found in {place}")) + 6.0;
        }
        p.text(
            Face::Body,
            19.0,
            x,
            y,
            Align::Left,
            DIM,
            &format!(
                "Health {:.0}    Damage {:.0}    Speed {:.1}",
                d.health, d.damage, d.speed
            ),
        );
        y += 44.0;
        for a in d.attacks {
            p.turned("diamond", x + 9.0, y + 12.0, 17.0, 0.0, RED);
            p.text(Face::Body, 21.0, x + 28.0, y, Align::Left, CREAM, a.name);
            y += 32.0;
        }
    } else {
        p.text(
            Face::Title,
            30.0,
            x,
            r.y,
            Align::Left,
            DIM,
            "Something is out there.",
        );
    }
    footer(u, p, r)
}

fn achievements(u: &mut Ui, p: &mut Pen, pr: &Profile) -> Option<Ask> {
    let r = sheet(p, 1300.0, 830.0, "Achievements");
    let view = Rect::new(r.x, r.y, r.w - 10.0, r.h - 60.0);
    let (cw, h) = (view.w / 2.0, 92.0);
    let off = u.scrolled(view, DEEDS.len().div_ceil(2) as f32 * h);
    for (i, d) in DEEDS.iter().enumerate() {
        let q = Rect::new(
            view.x + (i % 2) as f32 * cw,
            view.y + (i / 2) as f32 * h - off,
            cw - 10.0,
            h - 8.0,
        );
        if q.y < view.y - h || q.y > view.y + view.h {
            continue;
        }
        let hot = u.area(q, false);
        if q.y < view.y - 2.0 || q.y + q.h > view.y + view.h + 8.0 {
            continue;
        }
        let done = pr.achievements.contains(d.id);
        p.plate(
            if hot { "plate_hot" } else { "plate" },
            q.x,
            q.y,
            q.w,
            q.h,
            14.0,
            WHITE,
        );
        let art = match d.id {
            "chain_wildfire" => "badge_ten_stack".to_string(),
            "chain_harvest_moon" => "badge_twenty_stack".to_string(),
            id => format!("badge_{id}"),
        };
        p.image(
            &art,
            q.x + 12.0,
            q.y + 8.0,
            68.0,
            68.0,
            if done { WHITE } else { [0.24, 0.25, 0.34, 1.0] },
        );
        p.text(
            Face::Title,
            23.0,
            q.x + 94.0,
            q.y + 12.0,
            Align::Left,
            if done { GOLD } else { DIM },
            d.title,
        );
        p.text(
            Face::Body,
            18.0,
            q.x + 94.0,
            q.y + 43.0,
            Align::Left,
            if done { CREAM } else { DIM },
            d.text,
        );
    }
    footer(u, p, r)
}

fn clock(s: u32) -> String {
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn history(u: &mut Ui, p: &mut Pen, pr: &Profile) -> Option<Ask> {
    let r = sheet(p, 1300.0, 830.0, "Past runs");
    p.text(
        Face::Body,
        19.0,
        r.x,
        r.y - 8.0,
        Align::Left,
        DIM,
        &format!(
            "{} runs, {} completed, {} hours on the road",
            pr.runs,
            pr.wins,
            pr.play_seconds / 3600
        ),
    );
    let view = Rect::new(r.x, r.y + 24.0, r.w - 10.0, r.h - 86.0);
    let h = 64.0;
    let off = u.scrolled(view, pr.history.len() as f32 * h);
    for (i, e) in pr.history.iter().enumerate() {
        let q = Rect::new(view.x, view.y + i as f32 * h - off, view.w, h - 6.0);
        if q.y < view.y - h || q.y > view.y + view.h {
            continue;
        }
        let hot = u.area(q, false);
        if q.y < view.y - 2.0 || q.y + q.h > view.y + view.h + 6.0 {
            continue;
        }
        p.plate(
            if hot { "plate_hot" } else { "plate" },
            q.x,
            q.y,
            q.w,
            q.h,
            12.0,
            WHITE,
        );
        let end = if e.won {
            "Completed".to_string()
        } else {
            format!("Fell in {}", e.region)
        };
        p.text(
            Face::Title,
            21.0,
            q.x + 20.0,
            q.y + 15.0,
            Align::Left,
            if e.won { GOLD } else { CREAM },
            &e.character,
        );
        p.text(
            Face::Body,
            19.0,
            q.x + 250.0,
            q.y + 17.0,
            Align::Left,
            CREAM,
            &end,
        );
        p.text(
            Face::Body,
            19.0,
            q.x + 560.0,
            q.y + 17.0,
            Align::Left,
            DIM,
            &format!(
                "{}{}",
                e.difficulty,
                if e.endless { ", endless" } else { "" }
            ),
        );
        p.text(
            Face::Body,
            19.0,
            q.x + 780.0,
            q.y + 17.0,
            Align::Left,
            CREAM,
            &format!("{}   {} defeated", clock(e.seconds), e.kills),
        );
        p.text(
            Face::Body,
            17.0,
            q.x + q.w - 18.0,
            q.y + 19.0,
            Align::Right,
            DIM,
            &format!("seed {}", e.seed),
        );
    }
    if pr.history.is_empty() {
        p.text(
            Face::Body,
            21.0,
            r.x,
            r.y + 40.0,
            Align::Left,
            DIM,
            "No road walked yet.",
        );
    }
    footer(u, p, r)
}

fn credits(u: &mut Ui, p: &mut Pen) -> Option<Ask> {
    let r = sheet(p, 900.0, 640.0, "Credits");
    let text = include_str!("../../../assets/credits.txt");
    let mut y = r.y;
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("# ") {
            p.text(
                Face::Title,
                25.0,
                p.w / 2.0,
                y + 8.0,
                Align::Center,
                GOLD,
                h,
            );
            y += 42.0;
        } else {
            for w in p.wrap(Face::Body, 19.0, r.w, l) {
                p.text(Face::Body, 19.0, p.w / 2.0, y, Align::Center, CREAM, &w);
                y += 26.0;
            }
        }
    }
    footer(u, p, r)
}

fn summary(u: &mut Ui, p: &mut Pen, c: &Choices, run: &Session) -> Option<Ask> {
    let (rec, news) = c.summary.as_ref()?;
    let r = sheet(
        p,
        1240.0,
        830.0,
        if rec.won {
            "Autumn stays"
        } else {
            "The leaves close over"
        },
    );
    let sub = if rec.won {
        "The last tree still stands, and the cold went back over the hills.".to_string()
    } else {
        format!(
            "Brought down by {} in {}",
            rec.killed_by.clone().unwrap_or_else(|| "the season".into()),
            rec.region
        )
    };
    p.text(
        Face::Body,
        23.0,
        p.w / 2.0,
        r.y - 4.0,
        Align::Center,
        if rec.won { GOLD } else { RED },
        &sub,
    );
    let rows = [
        ("Walker", rec.character.clone()),
        ("Difficulty", rec.difficulty.clone()),
        ("Time", clock(rec.seconds)),
        ("Regions reached", rec.regions.to_string()),
        ("Defeated", rec.kills.to_string()),
        ("Elites", rec.elites.to_string()),
        ("Damage dealt", short(rec.damage as f32)),
        ("Heaviest blow", short(rec.biggest_hit)),
        ("Best chain", rec.best_chain.to_string()),
        ("Seed", rec.seed.to_string()),
    ];
    for (i, (n, v)) in rows.iter().enumerate() {
        let y = r.y + 44.0 + i as f32 * 32.0;
        p.text(Face::Body, 21.0, r.x, y, Align::Left, CREAM, n);
        p.text(Face::Body, 21.0, r.x + 400.0, y, Align::Right, GOLD, v);
    }
    let mut src = run.sim.state.stats.damage_by_source.clone();
    src.sort_by(|a, b| b.1.total_cmp(&a.1));
    let x = r.x + 470.0;
    p.text(
        Face::Title,
        22.0,
        x,
        r.y + 40.0,
        Align::Left,
        GOLD,
        "What did the work",
    );
    let top = src.first().map_or(1.0, |s| s.1).max(1.0);
    for (i, (s, d)) in src.iter().take(8).enumerate() {
        let y = r.y + 74.0 + i as f32 * 32.0;
        p.text(Face::Body, 19.0, x, y, Align::Left, CREAM, &source_name(*s));
        p.fill(x + 230.0, y + 5.0, 340.0, 16.0, [0.2, 0.2, 0.3, 1.0]);
        p.bar(
            "fill_health",
            x + 230.0,
            y + 5.0,
            340.0 * (d / top) as f32,
            16.0,
            1.0,
        );
        p.outlined(
            Face::Body,
            16.0,
            x + 240.0,
            y + 2.0,
            Align::Left,
            CREAM,
            &short(*d as f32),
        );
    }
    let y = r.y + 350.0;
    p.text(Face::Title, 22.0, r.x, y, Align::Left, GOLD, "Gathered");
    let held = &run.sim.state.player.items;
    let s = if held.len() > 36 { 44.0 } else { 60.0 };
    let cols = (r.w / s) as usize;
    for (i, it) in held.iter().enumerate() {
        let (x, y) = (
            r.x + (i % cols) as f32 * s,
            y + 34.0 + (i / cols) as f32 * s,
        );
        p.item(it.id, x, y, s - 10.0, 1.0);
        p.outlined(
            Face::Body,
            s * 0.27,
            x + s - 8.0,
            y + s * 0.52,
            Align::Right,
            CREAM,
            &it.count.to_string(),
        );
    }
    for (i, n) in news.iter().take(5).enumerate() {
        p.text(
            Face::Title,
            21.0,
            p.w / 2.0,
            r.y + r.h - 70.0 - (news.len().min(5) - i) as f32 * 28.0,
            Align::Center,
            GOLD,
            n,
        );
    }
    let ry = r.y + r.h - 34.0;
    if u.button(
        p,
        Rect::new(p.w / 2.0 - 270.0, ry, 240.0, 50.0),
        "Again",
        true,
    ) {
        return Some(Ask::Go(Screen::Characters));
    }
    u.button(
        p,
        Rect::new(p.w / 2.0 + 30.0, ry, 240.0, 50.0),
        "Title",
        true,
    )
    .then_some(Ask::ToTitle)
}

/// Row of cards to choose from; `price` under each. Returns the chosen one.
fn cards(
    u: &mut Ui,
    p: &mut Pen,
    y: f32,
    list: &[(items::ItemId, Option<(u32, bool, bool)>)],
) -> Option<usize> {
    let w = 226.0f32.min((p.w - 60.0) / list.len().max(1) as f32 - 12.0);
    let x0 = p.w / 2.0 - (w + 12.0) * list.len() as f32 / 2.0 + 6.0;
    let mut out = None;
    for (i, (id, price)) in list.iter().enumerate() {
        let d = items::def(*id);
        let q = Rect::new(x0 + i as f32 * (w + 12.0), y, w, 372.0);
        let hot = u.area(q, false);
        let sold = price.is_some_and(|x| x.2);
        p.plate(
            if hot { "plate_hot" } else { "plate" },
            q.x,
            q.y - if hot { 8.0 } else { 0.0 },
            q.w,
            q.h,
            18.0,
            if sold { [0.5, 0.5, 0.55, 1.0] } else { WHITE },
        );
        let y = q.y - if hot { 8.0 } else { 0.0 };
        p.image(
            &format!("item_{}", crate::actors::snake(d.name)),
            q.x + q.w / 2.0 - 52.0,
            y + 16.0,
            104.0,
            104.0,
            if sold { DIM } else { WHITE },
        );
        let px = (22.0f32).min(22.0 * (q.w - 24.0) / p.width(Face::Title, 22.0, d.name));
        p.text(
            Face::Title,
            px,
            q.x + q.w / 2.0,
            y + 126.0,
            Align::Center,
            rarity_color(d.rarity),
            d.name,
        );
        lines(
            p,
            16.5,
            q.x + 16.0,
            y + 160.0,
            q.w - 32.0,
            CREAM,
            d.description,
        );
        if let Some((cost, can, sold)) = price {
            if *sold {
                p.text(
                    Face::Title,
                    22.0,
                    q.x + q.w / 2.0,
                    y + 332.0,
                    Align::Center,
                    DIM,
                    "Sold",
                );
            } else {
                p.image("coin", q.x + q.w / 2.0 - 40.0, y + 328.0, 28.0, 28.0, WHITE);
                p.text(
                    Face::Title,
                    24.0,
                    q.x + q.w / 2.0 - 4.0,
                    y + 328.0,
                    Align::Left,
                    if *can { CREAM } else { RED },
                    &cost.to_string(),
                );
            }
        }
        if u.chosen(q, hot) {
            out = Some(i);
        }
    }
    out
}

/// The three gifts of a boss or an offering table. Shown over play, which waits.
pub fn choice(u: &mut Ui, p: &mut Pen, run: &Session) -> Option<Ask> {
    let c = run.sim.pending_choice()?;
    p.fill(0.0, 0.0, p.w, p.h, fade(INK, 0.55));
    p.outlined(
        Face::Title,
        44.0,
        p.w / 2.0,
        p.h * 0.15,
        Align::Center,
        CREAM,
        "Take one",
    );
    let list: Vec<_> = c.options.iter().map(|i| (*i, None)).collect();
    cards(u, p, p.h * 0.28, &list).map(|i| Ask::Command(Command::ChooseItem(i as u8)))
}

fn site(run: &Session, kind: SiteKind) -> Option<usize> {
    run.sim
        .interaction()
        .filter(|i| i.kind == kind)
        .map(|i| i.site as usize)
        .or_else(|| run.sim.level().sites.iter().position(|s| s.kind == kind))
}

fn merchant(u: &mut Ui, p: &mut Pen, run: &Session) -> Option<Ask> {
    let st = &run.sim.state.sites[site(run, SiteKind::Merchant)?];
    let coins = run.sim.state.player.coins;
    p.outlined(
        Face::Title,
        44.0,
        p.w / 2.0,
        p.h * 0.13,
        Align::Center,
        CREAM,
        "The tinker's wares",
    );
    p.image(
        "coin",
        p.w / 2.0 - 46.0,
        p.h * 0.13 + 58.0,
        32.0,
        32.0,
        WHITE,
    );
    p.outlined(
        Face::Title,
        28.0,
        p.w / 2.0 - 4.0,
        p.h * 0.13 + 56.0,
        Align::Left,
        GOLD,
        &coins.to_string(),
    );
    let list: Vec<_> = st
        .stock
        .iter()
        .map(|e| (e.item, Some((e.price, coins >= e.price, e.sold))))
        .collect();
    if let Some(i) = cards(u, p, p.h * 0.28, &list) {
        return Some(Ask::Command(Command::Buy(i as u8)));
    }
    let y = p.h * 0.28 + 410.0;
    if u.button(
        p,
        Rect::new(p.w / 2.0 - 290.0, y, 330.0, 54.0),
        &format!("New wares: {}", st.reroll_price),
        coins >= st.reroll_price,
    ) {
        return Some(Ask::Command(Command::Reroll));
    }
    u.button(
        p,
        Rect::new(p.w / 2.0 + 60.0, y, 230.0, 54.0),
        "Farewell",
        true,
    )
    .then_some(Ask::Back)
}

fn recycler(u: &mut Ui, p: &mut Pen, run: &Session) -> Option<Ask> {
    let r = sheet(p, 1060.0, 760.0, "The still takes one, and gives one");
    let held = &run.sim.state.player.items;
    let (hot, chosen) = held_grid(u, p, run, Rect::new(r.x, r.y, 600.0, r.h - 60.0));
    if let Some(i) = hot.filter(|i| *i < held.len()) {
        item_card(
            p,
            items::def(held[i].id),
            Rect::new(r.x + 640.0, r.y, r.w - 640.0, 400.0),
            held[i].count,
        );
    }
    if let Some(i) = chosen {
        return Some(Ask::Command(Command::Recycle(held[i].id)));
    }
    footer(u, p, r)
}
