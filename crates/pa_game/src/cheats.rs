//! Developer steps shared by `drive` and the overlay console.

use crate::console::{Cmd, typed};
use crate::game::{Game, item_named};
use crate::session::Session;
use anyhow::{Context, Result, bail};
use glam::Vec3;
use pa_sim::chain::ProcChain;
use pa_sim::enemy::{self, Arrival};
use pa_sim::math::{forward, yaw_of};
use pa_sim::{EliteKind, EnemyKind, RunConfig};
use pa_world::{Level, RegionId, SiteKind};

pub fn enemy_named(name: &str) -> Option<EnemyKind> {
    let flat = |s: &str| s.to_lowercase().replace(['_', ' '], "");
    enemy::roster()
        .find(|d| typed(d.name) == typed(name) || flat(&format!("{:?}", d.kind)) == flat(name))
        .map(|d| d.kind)
}

pub fn give(g: &mut Game, name: &str, n: u32) -> Result<String> {
    let id = item_named(name).with_context(|| format!("no item {name}"))?;
    g.session.sim.gain_item(id, n, ProcChain::root(1.0));
    g.profile.found(id);
    Ok(format!("gave {n} {name}"))
}

pub fn coins(g: &mut Game, n: u32) -> String {
    g.session.sim.state.player.coins = n;
    format!("{n} coins")
}

/// Puts the player beside the first site of a kind (by its name, for example `Chest`).
pub fn to_site(g: &mut Game, kind: &str) -> Result<String> {
    let sites = &g.session.sim.level().sites;
    let s = sites
        .iter()
        .find(|s| format!("{:?}", s.kind) == kind)
        .with_context(|| format!("no site {kind}"))?;
    let near = if s.kind == SiteKind::BossGate {
        0.0
    } else {
        1.6
    };
    let p = s.position + Vec3::new(near, 0.0, 0.0);
    g.session.sim.teleport(p);
    Ok(format!("at {kind}"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn kill_player(g: &mut Game) {
    g.session.sim.state.player.health = 0.0;
    g.session.sim.state.phase = pa_sim::RunPhase::Dead;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn win(g: &mut Game) {
    g.session.sim.state.phase = pa_sim::RunPhase::Won;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn leave(g: &mut Game) {
    g.session.sim.state.phase = pa_sim::RunPhase::Leaving;
}

pub fn begin(g: &mut Game, seed: u64, character: pa_sim::CharacterId) {
    let mut config = RunConfig::new(seed, character);
    config.difficulty = g.choices.difficulty;
    g.begin(config);
}

fn need_run(g: &Game) -> Result<()> {
    if g.choices.in_run {
        Ok(())
    } else {
        bail!("start a run first")
    }
}

fn enter_level(g: &mut Game, level: Level, stage: u32) -> Result<()> {
    need_run(g)?;
    let mut sim = g.take_sim();
    sim.dev_enter_level(level, stage);
    crate::profile::save_run(&sim);
    let s = Session::resume(sim, &mut g.renderer);
    g.enter(s);
    Ok(())
}

fn spawn(g: &mut Game, name: &str, count: u32, elite: bool) -> Result<String> {
    need_run(g)?;
    let kind = enemy_named(name).with_context(|| format!("no enemy {name}"))?;
    let sim = &mut g.session.sim;
    let (at, yaw) = (sim.state.player.pos, sim.state.player.yaw);
    let mut made = 0;
    for i in 0..count {
        let turn = (i as f32 - (count - 1) as f32 / 2.0) * 0.3;
        let p = at + forward(yaw + turn) * (6.0 + (i / 8) as f32 * 2.0);
        let arrival = Arrival {
            elite: elite.then(|| EliteKind::ALL[i as usize % EliteKind::ALL.len()]),
            rewards: true,
            ..Arrival::default()
        };
        let Some(id) = sim.spawn_enemy(kind, p, arrival) else {
            break;
        };
        if let Some(e) = sim.state.enemies.get_mut(id) {
            e.awake = true;
        }
        made += 1;
    }
    Ok(format!("spawned {made} {}", kind.def().name))
}

fn boss(g: &mut Game) -> Result<String> {
    need_run(g)?;
    let sim = &mut g.session.sim;
    let a = sim.level().boss_arena.clone();
    let from = a.center + Vec3::X * a.radius * 0.75;
    sim.teleport(from);
    sim.state.player.yaw = yaw_of(a.center - from);
    g.yaw = sim.state.player.yaw;
    match sim.start_boss() {
        Some(_) => Ok("the boss rises".into()),
        None => bail!("a boss is already up"),
    }
}

fn kill_nearest(g: &mut Game) -> Result<String> {
    let sim = &mut g.session.sim;
    let at = sim.state.player.pos;
    let near = sim
        .state
        .enemies
        .iter()
        .min_by(|a, b| {
            a.1.pos
                .distance_squared(at)
                .total_cmp(&b.1.pos.distance_squared(at))
        })
        .map(|(id, _)| id)
        .context("no enemies")?;
    sim.dev_kill_enemy(near);
    Ok("killed the nearest".into())
}

pub fn run(g: &mut Game, cmd: &Cmd) -> Result<String> {
    let in_run = g.choices.in_run;
    match cmd {
        Cmd::Help => Ok(crate::console::USAGE
            .iter()
            .map(|u| u.1)
            .collect::<Vec<_>>()
            .join(", ")),
        Cmd::God(on) => {
            g.dev.god = on.unwrap_or(!g.dev.god);
            Ok(format!("god {}", if g.dev.god { "on" } else { "off" }))
        }
        Cmd::NoCooldowns(on) => {
            g.dev.no_cooldowns = *on;
            Ok(format!("cooldowns {}", if *on { "off" } else { "on" }))
        }
        Cmd::TimeScale(None) => Ok(format!("time scale {}", g.dev.scale)),
        Cmd::TimeScale(Some(s)) => {
            g.dev.scale = *s;
            Ok(format!("time scale {s}"))
        }
        Cmd::Step(n) => {
            g.dev.scale = 0.0;
            g.dev.steps += n;
            Ok(format!("stepping {n}"))
        }
        Cmd::Auto => g.dev.toggle_auto(&g.session.sim, in_run),
        Cmd::Seed(n) => {
            let c = if in_run {
                g.session.sim.state.config.character
            } else {
                g.choices.character
            };
            begin(g, *n, c);
            Ok(format!("new run, seed {n}"))
        }
        _ if !in_run => bail!("start a run first"),
        Cmd::Director(on) => {
            g.session.sim.state.director.enabled = *on;
            Ok(format!("director {}", if *on { "on" } else { "off" }))
        }
        Cmd::Give { item, count } => give(g, item, *count),
        Cmd::Coins(n) => Ok(coins(g, *n)),
        Cmd::Spawn {
            enemy,
            count,
            elite,
        } => spawn(g, enemy, *count, *elite),
        Cmd::Boss => boss(g),
        Cmd::Kill => kill_nearest(g),
        Cmd::KillAll => Ok(format!("killed {}", g.session.sim.dev_kill_all())),
        Cmd::Objective => Ok(format!(
            "{} objectives done",
            g.session.sim.dev_complete_objectives()
        )),
        Cmd::Exit => {
            g.session.sim.dev_open_exit();
            to_site(g, "Exit")
        }
        Cmd::Tp([x, y, z]) => {
            g.session.sim.teleport(Vec3::new(*x, *y, *z));
            Ok(format!("at {x} {y} {z}"))
        }
        Cmd::Region { region, layout } => {
            let id = *RegionId::ALL
                .get((*region as usize).wrapping_sub(1))
                .context("region is 1 to 5")?;
            let sim = &g.session.sim;
            let seed = sim.state.config.seed;
            let level = match layout {
                Some(l) => pa_world::generate_layout(id, seed, *l),
                None => pa_world::generate(id, seed),
            };
            let stage = sim.state.stage;
            enter_level(g, level, stage)?;
            Ok(format!("entered {}", id.name()))
        }
        Cmd::Stage(n) => {
            let level = pa_world::stage_level(g.session.sim.state.config.seed, *n);
            let name = level.region.name();
            enter_level(g, level, *n)?;
            Ok(format!("stage {n}, {name}"))
        }
    }
}
