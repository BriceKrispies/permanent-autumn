//! The developer overlay: timings, counts, world views and a one-line console. Opened with F1 in a program started
//! with `--dev` or with `PA_DEV` set; never otherwise.

use crate::console;
use crate::controls::Devices;
use crate::game::Game;
use crate::hud::{CREAM, DIM, GOLD, INK, Pen, RED, WHITE, fade};
use crate::session::Session;
use glam::{Quat, Vec2, Vec3};
use pa_render::ui::{Align, Face};
use pa_render::{Camera, FrameStats};
use pa_sim::math::forward;
use pa_sim::{ActionKind, DT, Input, Phase, Sim};
use pa_world::Collider;
use std::collections::VecDeque;

const GREEN: [f32; 4] = [0.55, 0.85, 0.50, 1.0];
const CYAN: [f32; 4] = [0.45, 0.85, 0.90, 1.0];
const BLUE: [f32; 4] = [0.50, 0.62, 0.95, 1.0];
const GRAPH: usize = 200;
const LOG: usize = 7;

/// Whether this program may show the overlay at all.
pub fn allowed() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("PA_DEV").is_some() || std::env::args().any(|a| a == "--dev")
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.location().search().ok())
            .is_some_and(|s| s.trim_start_matches('?').split('&').any(|q| q == "dev"))
    }
}

/// The automatic player of the visible program.
#[cfg(not(target_arch = "wasm32"))]
struct Auto {
    bot: pa_bot::Bot,
    ticks: u64,
    waited: f32,
}

pub struct Dev {
    pub enabled: bool,
    pub open: bool,
    /// The console has the keyboard, and the game stands still.
    pub typing: bool,
    pub god: bool,
    pub no_cooldowns: bool,
    /// Multiplies the pace of the simulation; 0 freezes it.
    pub scale: f32,
    /// Ticks still to run while frozen.
    pub steps: u32,
    /// Milliseconds the last ticks took.
    pub sim_ms: f32,
    nav: bool,
    areas: bool,
    colliders: bool,
    attacks: bool,
    line: String,
    history: Vec<String>,
    recall: Option<usize>,
    log: VecDeque<(String, bool)>,
    frames: VecDeque<f32>,
    #[cfg(not(target_arch = "wasm32"))]
    auto: Option<Auto>,
}

impl Dev {
    pub fn new() -> Dev {
        Dev {
            enabled: allowed(),
            open: false,
            typing: false,
            god: false,
            no_cooldowns: false,
            scale: 1.0,
            steps: 0,
            sim_ms: 0.0,
            nav: false,
            areas: false,
            colliders: false,
            attacks: false,
            line: String::new(),
            history: vec![],
            recall: None,
            log: VecDeque::new(),
            frames: VecDeque::new(),
            #[cfg(not(target_arch = "wasm32"))]
            auto: None,
        }
    }

    pub fn say(&mut self, text: impl Into<String>, ok: bool) {
        self.log.push_back((text.into(), ok));
        while self.log.len() > LOG {
            self.log.pop_front();
        }
    }

    pub fn record(&mut self, dt: f32) {
        if self.open {
            self.frames.push_back(dt * 1000.0);
            while self.frames.len() > GRAPH {
                self.frames.pop_front();
            }
        }
    }

    /// Reads the keys meant for the overlay and returns the console lines to run.
    pub fn input(&mut self, d: &Devices) -> Vec<String> {
        let mut out = vec![];
        if !self.enabled {
            return out;
        }
        let hit = |k: &str| d.pressed.iter().any(|p| p == k);
        if hit("F1") {
            self.open = !self.open;
            self.typing = false;
        }
        if !self.open {
            return out;
        }
        if !self.typing {
            for (k, flag) in [
                ("F2", &mut self.nav),
                ("F3", &mut self.areas),
                ("F4", &mut self.colliders),
                ("F5", &mut self.attacks),
            ] {
                if hit(k) {
                    *flag = !*flag;
                }
            }
            if hit("Backquote") {
                self.typing = true;
                self.recall = None;
            }
            return out;
        }
        self.line
            .extend(d.typed.chars().filter(|c| !c.is_control()));
        for k in &d.pressed {
            match k.as_str() {
                "Backspace" => {
                    self.line.pop();
                }
                "Escape" => {
                    self.typing = false;
                    self.line.clear();
                }
                "Enter" | "NumpadEnter" => {
                    let line = std::mem::take(&mut self.line);
                    self.typing = false;
                    if !line.trim().is_empty() {
                        self.history.push(line.clone());
                        out.push(line);
                    }
                }
                "Tab" => {
                    let found = console::complete(&self.line);
                    if found.len() > 1 {
                        self.say(found.join("  "), true);
                    }
                    self.line = console::accept(&self.line);
                }
                "ArrowUp" | "ArrowDown" if !self.history.is_empty() => {
                    let last = self.history.len() - 1;
                    let at = match (k.as_str(), self.recall) {
                        ("ArrowUp", None) => last,
                        ("ArrowUp", Some(i)) => i.saturating_sub(1),
                        (_, Some(i)) => (i + 1).min(last),
                        (_, None) => last,
                    };
                    self.recall = Some(at);
                    self.line = self.history[at].clone();
                }
                _ => {}
            }
        }
        out
    }

    /// The time the simulation may advance by this frame.
    pub fn pace(&mut self, dt: f32) -> f32 {
        if self.scale > 0.0 {
            return dt * self.scale;
        }
        let n = self.steps.min(10);
        self.steps -= n;
        DT * n as f32
    }

    /// The input of the next tick, after the developer cheats and the automatic player have had their say.
    pub fn prepare(
        &mut self,
        sim: &mut Sim,
        input: Input,
        yaw: &mut f32,
        pitch: &mut f32,
    ) -> Input {
        let p = &mut sim.state.player;
        if self.god {
            p.health = p.max_health();
            p.invulnerable = p.invulnerable.max(2);
        }
        if self.no_cooldowns {
            for s in std::iter::once(&mut p.secondary).chain(p.abilities.iter_mut()) {
                s.cooldown = 0.0;
                s.charges = s.max_charges;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(a) = &mut self.auto {
            a.ticks += 1;
            if a.ticks.is_multiple_of(60 * 180) {
                a.bot.retry();
            }
            let i = a.bot.input(sim);
            (*yaw, *pitch) = (i.yaw, i.pitch);
            return i;
        }
        let _ = (yaw, pitch);
        input
    }

    pub fn auto_running(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self.auto.is_some();
        #[cfg(target_arch = "wasm32")]
        false
    }

    /// Hands the run to the automatic player, or takes it back.
    pub fn toggle_auto(&mut self, sim: &Sim, in_run: bool) -> anyhow::Result<String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.auto.take().is_some() {
                return Ok("auto off".into());
            }
            if !in_run {
                anyhow::bail!("start a run first");
            }
            let bot = pa_bot::Bot::new(sim.state.config.seed, pa_bot::Hand::GOOD);
            self.auto = Some(Auto {
                bot,
                ticks: 0,
                waited: 0.0,
            });
            Ok("auto on".into())
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (sim, in_run);
            anyhow::bail!("the automatic player is not in the browser")
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn stop_auto(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.auto = None;
        }
    }

    pub fn draw(&self, p: &mut Pen, s: &Session, cam: &Camera, stats: &FrameStats) {
        if !self.enabled || !self.open {
            return;
        }
        let size = Vec2::new(p.w, p.h);
        let ctx = View { cam, size };
        if self.nav {
            nav(p, s, &ctx);
        }
        if self.areas {
            areas(p, s, &ctx);
        }
        if self.colliders {
            colliders(p, s, &ctx);
        }
        if self.attacks {
            attacks(p, s, &ctx);
        }
        self.stats_panel(p, s, stats);
        self.console_panel(p, s);
    }

    fn stats_panel(&self, p: &mut Pen, s: &Session, st: &FrameStats) {
        let sim = &s.sim;
        let state = &sim.state;
        let level = sim.level();
        let ms = self.frames.back().copied().unwrap_or(0.0);
        let mut sorted: Vec<f32> = self.frames.iter().copied().collect();
        sorted.sort_by(f32::total_cmp);
        let p99 = sorted
            .get(((sorted.len() as f32 * 0.99) as usize).min(sorted.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0.0);
        let d = &state.director;
        let plan = d.plan.map_or("none".to_string(), |q| {
            format!(
                "{:?} x{}{}",
                q.kind,
                q.count,
                if q.elite.is_some() { " elite" } else { "" }
            )
        });
        let pos = state.player.pos;
        let tris = st.triangles as f32 / 1e6;
        let mut flags = vec![];
        if self.god {
            flags.push("god".to_string());
        }
        if self.no_cooldowns {
            flags.push("no cooldowns".into());
        }
        if self.scale != 1.0 {
            flags.push(format!("time x{}", self.scale));
        }
        if self.auto_running() {
            flags.push("auto".into());
        }
        let on = |b: bool| if b { GOLD } else { DIM };
        let lines: Vec<(String, [f32; 4])> = vec![
            (
                format!(
                    "{:.0} fps   {ms:.1} ms   p99 {p99:.1} ms",
                    1000.0 / ms.max(0.01)
                ),
                CREAM,
            ),
            (
                format!(
                    "cpu  sim {:.2}  cull {:.2}  record {:.2} ms",
                    self.sim_ms, st.cull_ms, st.record_ms
                ),
                CREAM,
            ),
            (
                format!(
                    "gpu  shadow {:.2}  main {:.2}  post {:.2} ms",
                    st.gpu_shadow_ms, st.gpu_main_ms, st.gpu_post_ms
                ),
                CREAM,
            ),
            (
                format!(
                    "draws {}  instances {}  triangles {tris:.2}m",
                    st.draws, st.instances
                ),
                CREAM,
            ),
            (
                format!(
                    "enemies {}  projectiles {}  particles {}  fields {}  pickups {}",
                    state.enemies.len(),
                    state.projectiles.len(),
                    st.particles,
                    state.fields.len(),
                    state.pickups.len()
                ),
                CREAM,
            ),
            (
                format!(
                    "at {:.1} {:.1} {:.1}  yaw {:.0}",
                    pos.x,
                    pos.y,
                    pos.z,
                    state.player.yaw.to_degrees()
                ),
                CREAM,
            ),
            (
                format!(
                    "{}  layout {}  seed {}  level {}",
                    state.region.name(),
                    level.layout,
                    state.config.seed,
                    state.level_seed
                ),
                CREAM,
            ),
            (
                format!(
                    "stage {}  tick {}  {:?}  threat {:.2}",
                    state.stage,
                    state.tick,
                    state.phase,
                    sim.threat()
                ),
                CREAM,
            ),
            (
                format!(
                    "director {}  {:?}  credits {:.0}  {:.0}s  next {plan}",
                    if d.enabled { "on" } else { "off" },
                    d.pacing,
                    d.credits,
                    d.clock as f32 * DT
                ),
                CREAM,
            ),
            (
                if flags.is_empty() {
                    "no cheats".to_string()
                } else {
                    flags.join("  ")
                },
                GOLD,
            ),
        ];
        let (x, y) = (12.0, 12.0);
        let w = 372.0;
        let h = lines.len() as f32 * 19.0 + 104.0;
        p.fill(x - 6.0, y - 6.0, w, h, fade(INK, 0.82));
        let mut at = y;
        for (t, c) in &lines {
            p.text(Face::Body, 15.0, x, at, Align::Left, *c, t);
            at += 19.0;
        }
        // Frame times: bars on a scale of 0 to 33 ms, with the line of 60 frames a second.
        let (gy, gh) = (at + 6.0, 60.0);
        p.fill(x, gy, GRAPH as f32 * 1.8, gh, fade(INK, 0.9));
        for (i, f) in self.frames.iter().enumerate() {
            let bar = (f / 33.3).min(1.0) * gh;
            let c = if *f < 17.0 {
                GREEN
            } else if *f < 25.0 {
                GOLD
            } else {
                RED
            };
            p.fill(x + i as f32 * 1.8, gy + gh - bar, 1.6, bar, c);
        }
        p.fill(
            x,
            gy + gh * (1.0 - 16.7 / 33.3),
            GRAPH as f32 * 1.8,
            1.0,
            fade(WHITE, 0.5),
        );
        let keys = [
            ("F2 nav", self.nav),
            ("F3 areas", self.areas),
            ("F4 colliders", self.colliders),
            ("F5 attacks", self.attacks),
        ];
        let mut kx = x;
        for (t, f) in keys {
            kx += p.text(Face::Body, 14.0, kx, gy + gh + 8.0, Align::Left, on(f), t) + 14.0;
        }
    }

    fn console_panel(&self, p: &mut Pen, s: &Session) {
        let w = 760.0f32.min(p.w - 24.0);
        let (x, y) = (12.0, p.h - 56.0);
        let shown = self.log.len() as f32;
        if shown > 0.0 {
            p.fill(
                x,
                y - shown * 19.0 - 14.0,
                w,
                shown * 19.0 + 8.0,
                fade(INK, 0.78),
            );
            for (i, (t, ok)) in self.log.iter().enumerate() {
                let c = if *ok { CREAM } else { RED };
                p.text(
                    Face::Body,
                    15.0,
                    x + 8.0,
                    y - (shown - i as f32) * 19.0 - 8.0,
                    Align::Left,
                    c,
                    t,
                );
            }
        }
        p.plate("plate", x, y, w, 40.0, 12.0, WHITE);
        if !self.typing {
            p.text(
                Face::Body,
                16.0,
                x + 16.0,
                y + 10.0,
                Align::Left,
                DIM,
                "` opens the console   help lists commands",
            );
            return;
        }
        let text = format!("> {}", self.line);
        let end = p.text(
            Face::Body,
            20.0,
            x + 16.0,
            y + 8.0,
            Align::Left,
            CREAM,
            &text,
        );
        if (s.time * 2.0) as i32 % 2 == 0 {
            p.fill(x + 17.0 + end, y + 9.0, 2.0, 22.0, GOLD);
        }
        let found = console::complete(&self.line);
        if !found.is_empty() && found.len() <= 12 {
            p.text(
                Face::Body,
                14.0,
                x + 16.0,
                y - 17.0
                    - if self.log.is_empty() {
                        0.0
                    } else {
                        self.log.len() as f32 * 19.0 + 12.0
                    },
                Align::Left,
                DIM,
                &found.join("  "),
            );
        }
    }
}

impl Default for Dev {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// Runs the lines typed into the console.
    pub(crate) fn dev_lines(&mut self, lines: Vec<String>) {
        for line in lines {
            let done = console::parse(&line)
                .map_err(anyhow::Error::msg)
                .and_then(|c| crate::cheats::run(self, &c));
            match done {
                Ok(t) => self.dev.say(t, true),
                Err(e) => self.dev.say(format!("{e:#}"), false),
            }
        }
    }

    /// Lets the automatic player deal with the screens that wait for a decision.
    pub(crate) fn dev_auto(&mut self, dt: f32) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use crate::game::Wants;
            use crate::menus::{Ask, Screen};
            if self.dev.auto.is_none() {
                return;
            }
            if !self.choices.in_run {
                self.dev.auto = None;
                self.dev.say("auto stopped: the run is over", true);
                return;
            }
            let sim = &self.session.sim;
            let Some(a) = self.dev.auto.as_mut() else {
                return;
            };
            if self.screen == Screen::Play {
                a.waited = 0.0;
                if sim.pending_choice().is_some()
                    && let Some(c) = a.bot.input(sim).command
                {
                    self.command(c);
                }
            } else if matches!(
                self.screen,
                Screen::Merchant | Screen::Recycler | Screen::Satchel | Screen::Pause
            ) {
                a.waited += dt;
                if a.waited > 0.4 {
                    a.waited = 0.0;
                    self.answer(Ask::Back, &mut Wants::default());
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = dt;
    }
}

struct View<'a> {
    cam: &'a Camera,
    size: Vec2,
}

impl View<'_> {
    fn at(&self, p: Vec3) -> Option<Vec2> {
        Session::project(self.cam, self.size, p).map(|(v, _)| v)
    }

    fn dot(&self, pen: &mut Pen, p: Vec3, size: f32, c: [f32; 4]) {
        if let Some(v) = self.at(p) {
            pen.fill(v.x - size / 2.0, v.y - size / 2.0, size, size, c);
        }
    }

    fn line(&self, pen: &mut Pen, a: Vec3, b: Vec3, c: [f32; 4]) {
        let (Some(u), Some(v)) = (self.at(a), self.at(b)) else {
            return;
        };
        let n = ((u.distance(v) / 6.0) as usize).clamp(1, 40);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let q = u.lerp(v, t);
            pen.fill(q.x - 1.0, q.y - 1.0, 2.0, 2.0, c);
        }
    }

    fn ring(&self, pen: &mut Pen, s: &Session, at: Vec3, r: f32, c: [f32; 4]) {
        if r <= 0.0 {
            return;
        }
        let n = 36;
        let ground = &s.sim.level().ground;
        let pt = |i: usize| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, z) = (at.x + a.cos() * r, at.z + a.sin() * r);
            Vec3::new(x, ground.height(x, z) + 0.2, z)
        };
        for i in 0..n {
            self.line(pen, pt(i), pt(i + 1), c);
        }
    }
}

fn nav(p: &mut Pen, s: &Session, v: &View) {
    let sim = &s.sim;
    let nav = &sim.level().nav;
    let me = sim.state.player.pos;
    let reach = 22.0;
    if nav.width == 0 || nav.depth == 0 {
        return;
    }
    let (x0, z0) = nav.cell_of(me.x - reach, me.z - reach).unwrap_or((0, 0));
    let (x1, z1) = nav
        .cell_of(me.x + reach, me.z + reach)
        .unwrap_or((nav.width - 1, nav.depth - 1));
    let step = (((x1.saturating_sub(x0)).max(z1.saturating_sub(z0)) / 36) + 1).max(1);
    let mut z = z0;
    while z <= z1.min(nav.depth - 1) {
        let mut x = x0;
        while x <= x1.min(nav.width - 1) {
            let at = nav.center(x, z) + Vec3::Y * 0.15;
            if nav.cost[(z * nav.width + x) as usize] == 0 {
                v.dot(p, at, 4.0, fade(RED, 0.8));
            } else {
                v.dot(p, at, 3.0, fade(GREEN, 0.45));
                if let Some(dir) = sim.flow().direction(nav, at) {
                    let r = nav.cell * step as f32;
                    v.dot(p, at + dir * r * 0.35, 3.0, fade(GOLD, 0.9));
                    v.dot(p, at + dir * r * 0.7, 4.0, GOLD);
                }
            }
            x += step;
        }
        z += step;
    }
}

fn areas(p: &mut Pen, s: &Session, v: &View) {
    let level = s.sim.level();
    let all = level
        .encounters
        .iter()
        .map(|a| (a, CYAN))
        .chain([(&level.boss_arena, RED)]);
    for (i, (a, c)) in all.enumerate() {
        v.ring(p, s, a.center, a.radius, c);
        for q in &a.spawn_points {
            v.dot(p, *q + Vec3::Y * 0.3, 6.0, GOLD);
        }
        if let Some(u) = v.at(a.center + Vec3::Y * 2.0) {
            let t = if c == RED {
                "boss arena".to_string()
            } else {
                format!("area {i} ({} spawns)", a.spawn_points.len())
            };
            p.outlined(Face::Body, 15.0, u.x, u.y, Align::Center, c, &t);
        }
    }
}

fn colliders(p: &mut Pen, s: &Session, v: &View) {
    let sim = &s.sim;
    let me = sim.state.player.pos;
    let near = |c: &Collider| -> f32 {
        let at = match c {
            Collider::Box { center, .. } => *center,
            Collider::Cylinder { base, .. } => *base,
            Collider::Ramp { a, b, .. } => (*a + *b) * 0.5,
        };
        Vec2::new(at.x - me.x, at.z - me.z).length()
    };
    let mut list: Vec<(f32, &Collider)> = sim
        .level()
        .colliders
        .iter()
        .map(|c| (near(c), c))
        .filter(|c| c.0 < 32.0)
        .collect();
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, c) in list.into_iter().take(70) {
        match c {
            Collider::Box { center, half, yaw } => {
                let q = Quat::from_rotation_y(*yaw);
                let corner = |sx: f32, sy: f32, sz: f32| {
                    *center + q * Vec3::new(sx * half.x, sy * half.y, sz * half.z)
                };
                let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                for i in 0..4 {
                    let (a, b) = (ring[i], ring[(i + 1) % 4]);
                    v.line(p, corner(a.0, 1.0, a.1), corner(b.0, 1.0, b.1), BLUE);
                    v.line(
                        p,
                        corner(a.0, -1.0, a.1),
                        corner(b.0, -1.0, b.1),
                        fade(BLUE, 0.5),
                    );
                    v.line(
                        p,
                        corner(a.0, -1.0, a.1),
                        corner(a.0, 1.0, a.1),
                        fade(BLUE, 0.5),
                    );
                }
            }
            Collider::Cylinder {
                base,
                radius,
                height,
            } => {
                v.ring(p, s, *base, *radius, BLUE);
                v.ring(p, s, *base + Vec3::Y * height, *radius, fade(BLUE, 0.6));
            }
            Collider::Ramp {
                a,
                b,
                half_width,
                thickness,
            } => {
                let dir = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize_or_zero();
                let side = Vec3::new(-dir.z, 0.0, dir.x) * *half_width;
                let down = Vec3::Y * *thickness;
                for (l, r) in [
                    (*a - side, *b - side),
                    (*a + side, *b + side),
                    (*a - side, *a + side),
                    (*b - side, *b + side),
                ] {
                    v.line(p, l, r, GREEN);
                    v.line(p, l - down, r - down, fade(GREEN, 0.4));
                }
            }
        }
    }
}

fn attacks(p: &mut Pen, s: &Session, v: &View) {
    let sim = &s.sim;
    let me = sim.state.player.pos;
    for (_, e) in sim.state.enemies.iter() {
        if e.pos.distance(me) > 45.0 {
            continue;
        }
        let def = e.def();
        let (state, color, active) = match e.action.kind {
            ActionKind::Attack(i) => {
                let name = def.attacks.get(i as usize).map_or("attack", |a| a.name);
                let (phase, c) = match e.action.phase {
                    Phase::Anticipation => ("telegraph", GOLD),
                    Phase::Release => ("strike", RED),
                    Phase::Recovery => ("recovery", DIM),
                };
                (
                    format!("{name}: {phase} {}/{}", e.action.ticks, e.action.duration),
                    c,
                    Some(i as usize),
                )
            }
            ActionKind::None => ("idle".to_string(), DIM, None),
            other => (format!("{other:?}"), DIM, None),
        };
        match active.and_then(|i| def.attacks.get(i)) {
            Some(a) => {
                v.ring(p, s, e.pos, a.range.1, color);
                v.ring(p, s, e.pos, a.range.0, fade(color, 0.6));
                v.line(
                    p,
                    e.pos + Vec3::Y * 0.4,
                    e.pos + Vec3::Y * 0.4 + forward(e.yaw) * a.range.1,
                    color,
                );
            }
            None => {
                let far = def.attacks.iter().map(|a| a.range.1).fold(0.0, f32::max);
                v.ring(p, s, e.pos, far.min(30.0), fade(DIM, 0.6));
            }
        }
        if let Some(u) = v.at(e.pos + Vec3::Y * (def.height + 0.9)) {
            p.outlined(
                Face::Body,
                14.0,
                u.x,
                u.y,
                Align::Center,
                CREAM,
                &format!("{} {:.0}/{:.0}", def.name, e.health, e.max_health),
            );
            p.outlined(
                Face::Body,
                13.0,
                u.x,
                u.y + 15.0,
                Align::Center,
                color,
                &state,
            );
        }
    }
}
