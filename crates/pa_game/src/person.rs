//! `drive human:…`: the artificial player at the real game, from the title screen to the summary of the run. It
//! works the same keys, mouse and pointer as a person at the window; the game cannot tell the difference.

use crate::controls::Devices;
use crate::game::Game;
use crate::menus::Screen;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use pa_bot::hands::{HandState, Key, Keys};
use pa_bot::player::{Player, Skill, Turn};
use pa_sim::{CharacterId, RunPhase, SimEvent};

/// Runs frames of the game with these devices.
pub type Frames<'a> = &'a mut dyn FnMut(&mut Game, &mut Devices, u32);
/// Keeps a picture of the screen under a name.
pub type Photo<'a> = &'a mut dyn FnMut(&Game, &str) -> Result<()>;

const SIZE: Vec2 = Vec2::new(1672.0, 941.0);
/// Frames without the run going on after which something is wrong.
const STUCK: u32 = 60 * 60;

struct Person {
    down: Keys,
    /// Size of the menus' units in pixels.
    scale: f32,
}

impl Person {
    fn hold(&mut self, d: &mut Devices, h: &HandState) {
        for k in Key::ALL {
            match (self.down.has(k), h.keys.has(k)) {
                (false, true) => d.press(k.name()),
                (true, false) => d.release(k.name()),
                _ => {}
            }
        }
        self.down = h.keys;
        d.motion = h.mouse;
    }

    fn glide(&self, g: &mut Game, d: &mut Devices, frames: Frames, to: Vec2) {
        let from = d.pointer;
        // Round by a little, so that the pointer moves even when it is there already.
        let bend = Vec2::new(0.0, 46.0);
        for i in 1..=16 {
            let t = i as f32 / 16.0;
            let s = t * t * (3.0 - 2.0 * t);
            d.pointer = from.lerp(to, s) + bend * (4.0 * s * (1.0 - s));
            frames(g, d, 1);
        }
        frames(g, d, 2);
    }

    fn click(&self, g: &mut Game, d: &mut Devices, frames: Frames, at: Vec2) {
        self.glide(g, d, &mut *frames, at * self.scale);
        d.press(Key::Left.name());
        frames(g, d, 4);
        d.release(Key::Left.name());
        frames(g, d, 6);
    }

    fn tap(&self, g: &mut Game, d: &mut Devices, frames: Frames, key: &str) {
        d.press(key);
        frames(g, d, 4);
        d.release(key);
        frames(g, d, 6);
    }

    /// Middle of card `n` of a row of `count`, as `menus::cards` lays them out.
    fn card(&self, n: u8, count: usize) -> Vec2 {
        let page = SIZE / self.scale;
        let w = 226.0f32.min((page.x - 60.0) / count.max(1) as f32 - 12.0);
        let x0 = page.x / 2.0 - (w + 12.0) * count as f32 / 2.0 + 6.0;
        Vec2::new(
            x0 + (w + 12.0) * f32::from(n) + w / 2.0,
            page.y * 0.28 + 186.0,
        )
    }

    /// Points at a card and confirms it. The world stands still until the confirming frame, and the key is let go
    /// before the next one.
    fn take(&self, g: &mut Game, d: &mut Devices, frames: Frames, n: u8, count: usize) {
        self.confirm(g, d, frames, self.card(n, count));
    }

    fn confirm(&self, g: &mut Game, d: &mut Devices, frames: Frames, at: Vec2) {
        self.glide(g, d, &mut *frames, at * self.scale);
        d.press("Enter");
        frames(g, d, 1);
        d.release("Enter");
    }
}

fn expect(g: &Game, s: Screen) -> Result<()> {
    ensure!(
        g.screen == s,
        "expected the {s:?} screen, found {:?}",
        g.screen
    );
    Ok(())
}

/// `spec` is `SEED[,CHARACTER 1-4]:EVERY`, with a photograph every EVERY seconds and at every boss that falls.
pub fn play(g: &mut Game, d: &mut Devices, spec: &str, frames: Frames, photo: Photo) -> Result<()> {
    let (who, every) = spec
        .split_once(':')
        .context("human needs SEED[,CHARACTER]:EVERY")?;
    let mut who = who.split(',');
    let seed: u64 = who
        .next()
        .and_then(|x| x.parse().ok())
        .filter(|s| *s > 0)
        .context("human needs a seed above 0")?;
    let n: usize = who.next().map_or(Ok(1), str::parse)?;
    ensure!((1..=4).contains(&n), "characters are 1 to 4");
    let hero = CharacterId::ALL[n - 1];
    let every = (every.parse::<f32>()? * 60.0).max(1.0) as u32;
    if !g.profile.has(hero) {
        // Everything else in this run is earned at the keys.
        println!("human: {hero:?} was still locked in this profile and is opened for the run");
        g.profile.characters.insert(format!("{hero:?}"));
    }
    let k = (SIZE.y / 941.0).min(SIZE.x / 1180.0) * g.profile.settings.ui_scale;
    let mut p = Person {
        down: Keys::default(),
        scale: k,
    };

    expect(g, Screen::Title)?;
    frames(g, d, 60);
    photo(g, "human_title")?;
    let page = SIZE / k;
    let row = if g.choices.can_resume { 57.0 } else { 0.0 };
    let new_run = Vec2::new((page.x * 0.27).max(300.0), 402.0 + row + 26.0);
    p.click(g, d, &mut *frames, new_run);
    expect(g, Screen::Characters)?;
    for _ in 1..n {
        p.tap(g, d, &mut *frames, "ArrowRight");
    }
    photo(g, "human_character")?;
    p.tap(g, d, &mut *frames, "Enter");
    expect(g, Screen::Difficulty)?;
    ensure!(
        g.choices.character == hero,
        "{:?} was chosen",
        g.choices.character
    );
    g.choices.seed_text.clear();
    for c in seed.to_string().chars() {
        d.typed = c.into();
        frames(g, d, 7);
    }
    photo(g, "human_difficulty")?;
    // The run starts on this press, so the key is up again before the first tick is played.
    d.press("Enter");
    frames(g, d, 1);
    d.release("Enter");
    expect(g, Screen::Play)?;
    let started = &g.session.sim.state.config;
    ensure!(
        started.seed == seed && started.character == hero,
        "another run began: seed {} {:?}",
        started.seed,
        started.character
    );

    let mut player = Player::new(seed, Skill::CAREFUL);
    let (mut clock, mut shots, mut idle, mut bosses) = (0u32, 0, 0, 0);
    let mut astray = 0u32;
    let mut stage = g.session.sim.state.stage;
    let mut tick = g.session.sim.state.tick;
    while g.screen != Screen::Summary {
        let phase = g.session.sim.state.phase;
        if matches!(phase, RunPhase::Dead | RunPhase::Won) {
            p.hold(d, &HandState::default());
            frames(g, d, 1);
        } else {
            let turn = player.turn(&g.session.sim);
            let planned = player.input(turn, &g.session.sim);
            match turn {
                Turn::Play(h) => {
                    ensure!(g.playing(), "the {:?} screen is in the way", g.screen);
                    p.hold(d, &h);
                    let before = g.session.sim.state.tick;
                    let place = g.session.sim.state.stage;
                    frames(g, d, 1);
                    let s = &g.session.sim.state;
                    if s.stage == place {
                        // One frame is one tick, and the game must read the hands as the headless run does.
                        let same = planned.is_some_and(|i| i.yaw == s.player.yaw);
                        astray += u32::from(s.tick != before + 1 || !same);
                    }
                }
                Turn::Wait => {
                    p.hold(d, &HandState::default());
                    frames(g, d, 1);
                }
                Turn::Choose(n) => {
                    let count = g
                        .session
                        .sim
                        .pending_choice()
                        .map_or(1, |c| c.options.len());
                    p.take(g, d, &mut *frames, n, count);
                }
                Turn::Buy(n) => {
                    expect(g, Screen::Merchant)?;
                    let sim = &g.session.sim;
                    let count = sim
                        .interaction()
                        .map_or(1, |i| sim.state.sites[i.site as usize].stock.len());
                    p.take(g, d, &mut *frames, n, count);
                }
                Turn::Renew => {
                    expect(g, Screen::Merchant)?;
                    // Middle of the "New wares" button under the cards.
                    let page = SIZE / p.scale;
                    let at = Vec2::new(page.x / 2.0 - 125.0, page.y * 0.28 + 437.0);
                    p.confirm(g, d, &mut *frames, at);
                }
                Turn::Close => {
                    expect(g, Screen::Merchant)?;
                    d.press("Escape");
                    frames(g, d, 1);
                    d.release("Escape");
                    expect(g, Screen::Play)?;
                }
            }
        }
        clock += 1;
        let s = &g.session.sim.state;
        idle = if s.tick == tick { idle + 1 } else { 0 };
        tick = s.tick;
        if idle > STUCK {
            bail!("nothing moves on the {:?} screen", g.screen);
        }
        if s.stage != stage {
            stage = s.stage;
            println!("human: {} s, enters {}", s.tick / 60, s.region.name());
        }
        let fell = g
            .session
            .sim
            .events
            .iter()
            .any(|e| matches!(e, SimEvent::BossDefeated { .. }));
        if fell && idle == 0 {
            bosses += 1;
            println!(
                "human: {} s, boss {bosses} falls in {}",
                s.tick / 60,
                s.region.name()
            );
            photo(g, &format!("human_boss{bosses}"))?;
        }
        if clock.is_multiple_of(every) {
            photo(g, &format!("human_{shots:04}"))?;
            shots += 1;
        }
    }
    frames(g, d, 30);
    photo(g, "human_summary")?;
    let s = &g.session.sim.state;
    println!(
        "human seed {seed} {hero:?}: {:?} in {} after {} s, {bosses} bosses, {} kills, {shots} photographs, hash {:016x}, {astray} frames read differently",
        s.phase,
        s.region.name(),
        s.tick / 60,
        s.stats.kills,
        g.session.sim.hash()
    );
    for n in &player.notes {
        println!("    ! {n}");
    }
    if s.phase != RunPhase::Won {
        for l in &player.diary {
            println!("      {l}");
        }
        bail!("the run was not won");
    }
    Ok(())
}
