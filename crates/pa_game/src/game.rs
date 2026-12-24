//! The whole game apart from the window: screens, the run and the profile. Also driven without a window by `capture`.

use crate::controls::{Act, Devices, label};
use crate::hud::{self, KeyNames, Pen};
use crate::menus::{self, Ask, Choices, Screen};
use crate::profile::{self, Profile};
use crate::session::{Feel, Frame, Session};
use crate::sounds::{Mood, Sounds};
use crate::widgets::Ui;
use glam::{Vec2, Vec3};
use pa_render::{
    Camera, Renderer, Scene,
    ui::{Rect, UiBatch},
};
use pa_sim::input::{LOOK_PER_COUNT, Stance};
use pa_sim::{Command, DT, Input, RunConfig, RunPhase, Sim, SimEvent, Skill, items};
use pa_world::{RegionId, stage_level};

/// Seconds the cards of all skills stay as a character's first run begins, and the uses of an ability that explain it.
const FIRST_CARDS: f32 = 9.0;
const LESSONS: u32 = 3;

/// Requests to whoever owns the window.
#[derive(Default)]
pub struct Wants {
    pub quit: bool,
    pub settings_changed: bool,
}

pub struct Game {
    pub renderer: Renderer,
    pub profile: Profile,
    pub session: Session,
    pub screen: Screen,
    pub choices: Choices,
    pub ui: Ui,
    pub sounds: Sounds,
    /// Screens to return to and where the focus stood on them.
    back: Vec<(Screen, (Option<Rect>, f32))>,
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    lag: f32,
    sprint: bool,
    since_save: f32,
    /// Seconds since the run ended, before the summary comes up.
    ended: f32,
    /// A key press meant for the menu must not reach the fight.
    swallow: bool,
    pub dev: crate::dev::Dev,
}

fn backdrop(r: &mut Renderer) -> Session {
    let mut s = Session::new(
        RunConfig::new(1, pa_sim::CharacterId::OrchardWitch),
        pa_world::generate_layout(RegionId::CiderHill, 1, 0),
        r,
    );
    s.sim.state.director.enabled = false;
    s.show_arms = false;
    s.cues.banner = None;
    s
}

fn chance_seed() -> u64 {
    let t = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    pa_world::Rng::new(t).next_u64() % 1_000_000_000_000
}

impl Game {
    pub fn new(mut renderer: Renderer, profile: Profile, sounds: Sounds) -> Game {
        renderer.set_quality(profile.settings.quality.clone());
        let session = backdrop(&mut renderer);
        let mut g = Game {
            renderer,
            profile,
            session,
            screen: Screen::Title,
            choices: Choices::default(),
            ui: Ui::default(),
            sounds,
            back: vec![],
            yaw: 0.0,
            pitch: 0.0,
            lag: 0.0,
            sprint: false,
            since_save: 0.0,
            ended: 0.0,
            swallow: false,
            dev: crate::dev::Dev::new(),
        };
        g.choices.can_resume = profile::has_run();
        let info = g.renderer.gpu.adapter.get_info();
        g.choices.renderer = format!("{} ({:?})", info.name, info.backend);
        g.apply();
        g
    }

    fn apply(&mut self) {
        let s = &self.profile.settings;
        if *self.renderer.quality() != s.quality {
            self.renderer.set_quality(s.quality.clone());
        }
        self.session.feel = Feel {
            fov: s.fov,
            bob: s.bob,
            shake: s.shake * s.hit_feedback.max(0.2),
            reduced_motion: s.reduced_motion,
            flashes: s.flashes,
            high_contrast: s.high_contrast,
        };
        self.session.fx.density = s.quality.particles;
        self.session.fx.calm = !s.flashes;
        self.sounds.settings(s);
    }

    pub(crate) fn enter(&mut self, session: Session) {
        self.yaw = session.sim.state.player.yaw;
        self.pitch = session.sim.state.player.pitch;
        self.session = session;
        self.apply();
        self.choices.in_run = true;
        self.lag = 0.0;
        self.since_save = 0.0;
        self.ended = 0.0;
        self.sprint = false;
        self.go(Screen::Play);
        self.back.clear();
    }

    pub fn begin(&mut self, mut config: RunConfig) {
        if config.seed == 0 {
            config.seed = chance_seed();
        }
        self.settle_saved_run();
        self.profile.legacy.begin();
        config.legacy = self.profile.legacy.clone();
        self.profile.save();
        let level = stage_level(config.seed, 0);
        let s = Session::new(config, level, &mut self.renderer);
        profile::save_run(&s.sim);
        self.enter(s);
        let hero = format!("{:?}", self.session.sim.state.config.character);
        if self.profile.walked.insert(hero) {
            self.session.cues.cards = FIRST_CARDS;
            self.profile.save();
        }
    }

    /// A run still saved when another begins is given up: the orchard counts it, and it cannot be resumed after.
    fn settle_saved_run(&mut self) {
        if let Some(old) = profile::load_run() {
            profile::discard_run();
            self.profile.orchard_ends(&old.state);
            self.profile.save();
        }
    }

    /// The simulation without its presentation; the backdrop takes its place.
    pub(crate) fn take_sim(&mut self) -> Sim {
        let empty = Sim::new(
            self.session.sim.state.config.clone(),
            pa_world::Level::sandbox(8.0),
        );
        std::mem::replace(&mut self.session.sim, empty)
    }

    fn go(&mut self, s: Screen) {
        if s != self.screen {
            self.ui.sounds.push("ui_open");
            self.back.push((self.screen, self.ui.place()));
            self.ui.reset();
            self.screen = s;
        }
        self.swallow = true;
    }

    pub fn playing(&self) -> bool {
        self.screen == Screen::Play
            && self.session.sim.pending_choice().is_none()
            && !self.dev.typing
    }

    fn leave(&mut self) {
        self.screen = Screen::Title;
        self.back.clear();
        self.ui.reset();
        self.choices.in_run = false;
        self.choices.can_resume = profile::has_run();
        self.session = backdrop(&mut self.renderer);
        self.apply();
    }

    pub(crate) fn answer(&mut self, ask: Ask, wants: &mut Wants) {
        match ask {
            Ask::Go(s) => self.go(s),
            Ask::Back => {
                self.ui.sounds.push("ui_close");
                let home = if self.choices.in_run {
                    Screen::Play
                } else {
                    Screen::Title
                };
                let (screen, place) = self.back.pop().unwrap_or((home, (None, 0.0)));
                self.screen = screen;
                self.ui.restore(place);
                self.swallow = true;
                self.profile.save();
            }
            Ask::Begin => {
                let c = &self.choices;
                let mut config = RunConfig::new(c.seed_text.parse().unwrap_or(0), c.character);
                config.difficulty = c.difficulty;
                config.endless = c.endless && self.profile.endless_open();
                self.begin(config);
            }
            Ask::Resume => match profile::load_run() {
                Some(sim) => {
                    let s = Session::resume(sim, &mut self.renderer);
                    self.enter(s);
                }
                None => self.choices.can_resume = false,
            },
            Ask::Abandon => {
                self.conclude();
            }
            Ask::ToTitle => {
                if self.choices.in_run && self.screen != Screen::Summary {
                    profile::save_run(&self.session.sim);
                }
                self.leave();
            }
            Ask::Quit => wants.quit = true,
            Ask::Command(c) => self.command(c),
            Ask::Apply => {
                self.apply();
                wants.settings_changed = true;
            }
            Ask::Rebind(a, k) => self.choices.waiting = Some((a, k)),
        }
    }

    /// Carries out a menu decision as one tick of the simulation.
    pub(crate) fn command(&mut self, c: Command) {
        let input = Input {
            yaw: self.yaw,
            pitch: self.pitch,
            command: Some(c),
            ..Default::default()
        };
        self.session.tick(&input, &self.renderer.library);
        self.watch();
    }

    /// Books the run and shows how it went.
    fn conclude(&mut self) {
        let grew = self.profile.orchard_ends(&self.session.sim.state);
        profile::discard_run();
        let (record, mut news) = self.profile.finish(&self.session.sim);
        if let Some(line) = pa_sim::legacy::line(&self.profile.legacy, grew) {
            news.insert(0, line);
        }
        self.choices.summary = Some((record, news));
        self.choices.in_run = false;
        self.screen = Screen::Summary;
        self.back.clear();
        self.ui.reset();
        self.swallow = true;
    }

    /// Consequences of the last tick outside the simulation.
    fn watch(&mut self) {
        self.sounds.tick(&self.session);
        let mut open = None;
        let mut orchard = false;
        for e in &self.session.sim.events {
            match e {
                SimEvent::SeedFound { .. }
                | SimEvent::HeirloomPlanted { .. }
                | SimEvent::HeirloomHarvested { .. }
                | SimEvent::CaskBanked { .. }
                | SimEvent::CaskPaid { .. }
                | SimEvent::GraveFound { .. } => orchard = true,
                SimEvent::MerchantOpened { .. } => open = Some(Screen::Merchant),
                SimEvent::RecyclerOpened { .. } => open = Some(Screen::Recycler),
                SimEvent::ItemGained { item, .. } => self.profile.found(*item),
                SimEvent::SkillReleased {
                    skill, echo: false, ..
                } => {
                    let name = self.session.sim.character().skill(*skill).name;
                    if self.profile.used(name) <= LESSONS && *skill != Skill::Primary {
                        self.session.cues.lesson = Some((*skill, 0.0));
                    }
                }
                _ => {}
            }
        }
        if orchard {
            self.profile.orchard_keeps(&self.session.sim);
        }
        if let Some(s) = open {
            self.go(s);
        }
    }

    fn play(&mut self, dt: f32, d: &Devices) {
        let s = self.profile.settings.clone();
        let b = &s.bindings;
        let flip = if s.invert_y { -1.0 } else { 1.0 };
        let look = d.motion * LOOK_PER_COUNT * s.sensitivity
            + Vec2::new(d.stick_look.x, -d.stick_look.y)
                * d.stick_look.length()
                * 3.4
                * s.pad_sensitivity
                * dt;
        let mut view = Stance {
            yaw: self.yaw,
            pitch: self.pitch,
            sprint: self.sprint,
        };
        let hands = d.manual(b, Vec2::new(look.x, look.y * flip), s.sprint_toggle);
        let mut input = view.apply(&hands);
        (self.yaw, self.pitch, self.sprint) = (view.yaw, view.pitch, view.sprint);
        if self.swallow {
            input.buttons = Default::default();
            self.swallow = d.held.contains("Mouse1")
                || d.held.contains("Space")
                || d.held.contains("PadSouth");
        }
        let cues = &mut self.session.cues;
        cues.explain = d.down(b, Act::Explain);
        if d.hit(b, Act::Explain) {
            cues.cards = 0.0;
        }
        self.lag = (self.lag + dt).min(0.1);
        let started = web_time::Instant::now();
        let mut ran = false;
        while self.lag >= DT {
            self.lag -= DT;
            ran = true;
            let (mut yaw, mut pitch) = (self.yaw, self.pitch);
            let step = self
                .dev
                .prepare(&mut self.session.sim, input, &mut yaw, &mut pitch);
            (self.yaw, self.pitch) = (yaw, pitch);
            self.session.tick(&step, &self.renderer.library);
            self.watch();
            if self.screen != Screen::Play || self.session.sim.pending_choice().is_some() {
                self.lag = 0.0;
                break;
            }
        }
        if ran {
            self.dev.sim_ms = started.elapsed().as_secs_f32() * 1000.0;
        }
        if self.session.sim.state.tick.is_multiple_of(60) {
            for a in crate::achievements::earned(&mut self.profile, Some(&self.session.sim)) {
                self.session.note(&format!("Achievement: {}", a.title));
                self.sounds.interface(&["achievement"]);
            }
        }
        self.since_save += dt;
        match self.session.sim.state.phase {
            RunPhase::Leaving => {
                let mut sim = self.take_sim();
                let next = stage_level(sim.state.config.seed, sim.state.stage + 1);
                sim.enter_level(next);
                profile::save_run(&sim);
                self.profile.save();
                let s = Session::resume(sim, &mut self.renderer);
                self.enter(s);
            }
            RunPhase::Dead | RunPhase::Won => {
                self.ended += dt;
                let wait = if self.session.sim.state.phase == RunPhase::Won {
                    6.0
                } else {
                    2.6
                };
                if self.ended > wait {
                    self.conclude();
                }
            }
            _ if self.since_save > 20.0 => {
                self.since_save = 0.0;
                profile::save_run(&self.session.sim);
            }
            _ => {}
        }
        if self.screen == Screen::Play {
            if d.hit(b, Act::Pause) {
                self.go(Screen::Pause);
            } else if d.hit(b, Act::Inventory) {
                self.go(Screen::Satchel);
            }
        }
    }

    /// Saves what a sudden end would lose.
    pub fn keep(&mut self) {
        if self.choices.in_run
            && !matches!(self.session.sim.state.phase, RunPhase::Dead | RunPhase::Won)
        {
            profile::save_run(&self.session.sim);
        }
        self.profile.save();
    }

    pub fn frame(
        &mut self,
        dt: f32,
        d: &Devices,
        out: &wgpu::TextureView,
        size: (u32, u32),
    ) -> Wants {
        let mut wants = Wants::default();
        self.dev.record(dt);
        let typing = self.dev.typing;
        let lines = self.dev.input(d);
        self.dev_lines(lines);
        self.dev_auto(dt);
        let blank;
        let d = if typing || self.dev.typing {
            blank = Devices {
                pointer: d.pointer,
                ..Default::default()
            };
            &blank
        } else {
            d
        };
        let was_play = self.screen == Screen::Play;
        if self.choices.waiting.is_some()
            && let Some(name) = d.pressed.first()
        {
            let (a, k) = self.choices.waiting.take().expect("checked above");
            if name != "Escape" && name.starts_with("Pad") == (k == 1) {
                // A key does one thing: whoever had it before gives it up.
                for b in self.profile.settings.bindings.values_mut() {
                    if b[k] == *name {
                        b[k].clear();
                    }
                }
                self.profile.settings.bindings.entry(a).or_default()[k] = name.clone();
            }
            self.swallow = true;
        }
        if self.playing() {
            let pace = self.dev.pace(dt);
            self.play(pace, d);
        }
        let live = self.playing();
        self.session.cues.explain &= live;
        let lib = &self.renderer.library;
        let alpha = if live { self.lag / DT } else { 1.0 };
        let mut frame = self.session.frame(
            lib,
            self.yaw,
            self.pitch,
            alpha,
            if live || !self.choices.in_run {
                dt
            } else {
                0.0
            },
        );
        if !self.choices.in_run && self.screen != Screen::Summary {
            frame.camera = self.title_camera();
        }
        let stats = self.renderer.stats;
        let mut ui = UiBatch::default();
        let scale = self.profile.settings.ui_scale;
        let mut pen = Pen::new(
            &mut ui,
            &self.renderer.gpu,
            &mut self.renderer.atlas,
            size,
            scale,
        );
        pen.plated = self.profile.settings.high_contrast;
        if self.choices.in_run && matches!(self.screen, Screen::Play | Screen::Merchant) {
            let pad = usize::from(d.pad);
            let b = &self.profile.settings.bindings;
            let name = |a| b.get(&a).map_or_else(String::new, |k| label(&k[pad]));
            let keys = KeyNames {
                abilities: [
                    Act::AbilityQ,
                    Act::AbilityE,
                    Act::AbilityShift,
                    Act::AbilityR,
                ]
                .map(name),
                primary: name(Act::Primary),
                secondary: name(Act::Secondary),
                interact: name(Act::Interact),
            };
            if !self.profile.settings.damage_numbers {
                self.session.fx.numbers.clear();
            }
            let banner = (!live).then(|| self.session.cues.banner.take()).flatten();
            hud::draw(&mut pen, &self.session, &frame, &keys, alpha);
            if banner.is_some() {
                self.session.cues.banner = banner;
            }
        }
        // The press that opened a menu must not also work it.
        let fresh = was_play && self.screen != Screen::Play;
        let none = Devices {
            pointer: d.pointer,
            ..Default::default()
        };
        let choosing = self.screen == Screen::Play && self.session.sim.pending_choice().is_some();
        let mut ask = None;
        if self.screen != Screen::Play || choosing {
            let k = pen.k;
            self.ui
                .begin(if fresh || self.swallow { &none } else { d }, k, dt);
            self.swallow = false;
            ask = if choosing {
                menus::choice(&mut self.ui, &mut pen, &self.session)
            } else {
                menus::draw(
                    self.screen,
                    &mut self.ui,
                    &mut pen,
                    &mut self.choices,
                    &mut self.profile,
                    &self.session,
                    d,
                )
            };
        }
        self.dev
            .draw(&mut pen, &self.session, &frame.camera, &stats);
        self.sounds.interface(&std::mem::take(&mut self.ui.sounds));
        let mood = match self.screen {
            Screen::Summary if self.choices.summary.as_ref().is_some_and(|r| r.0.won) => {
                Mood::Victory
            }
            Screen::Summary => Mood::Defeat,
            _ if !self.choices.in_run => Mood::Title,
            _ if live => Mood::Play,
            _ => Mood::Menu,
        };
        let c = &frame.camera;
        self.sounds.frame(&self.session, c.eye, c.yaw, dt, mood);
        let Frame {
            camera,
            dynamics,
            particles,
            lights,
            hurt,
        } = frame;
        let scene = Scene {
            camera,
            time: self.session.time,
            environment: &self.session.environment,
            dynamics: &dynamics,
            particles: &particles,
            lights: &lights,
            ui: &ui,
            hurt: if self.choices.in_run { hurt } else { 0.0 },
        };
        self.renderer.render(&scene, out, size);
        if let Some(a) = ask {
            self.answer(a, &mut wants);
        }
        wants
    }

    /// Slow drift over the bridge towards the mill.
    fn title_camera(&self) -> Camera {
        let l = self.session.sim.level();
        let t = (self.session.time * 0.05).sin();
        let p = l.player_start + Vec3::new(-0.6 + t * 1.2, 0.0, 1.0);
        Camera {
            eye: Vec3::new(p.x, l.ground.height(p.x, p.z) + 1.9, p.z),
            yaw: l.player_yaw + 0.16 + t * 0.03,
            pitch: 0.06,
            roll: 0.0,
            fov: 52f32.to_radians(),
            fp_fov: 0.8,
        }
    }
}

/// Every item an item list names, for developer commands.
pub fn item_named(name: &str) -> Option<items::ItemId> {
    let n = name.replace('_', " ").to_lowercase();
    items::all()
        .find(|d| d.name.to_lowercase() == n)
        .map(|d| d.id)
}
