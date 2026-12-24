//! Plays whole runs without a window and says how they went.
//!
//! - `autoplay human [runs] [character 0-4] [difficulty 0-4] [seed] [--average] [--record DIR] [--trace]`: the
//!   artificial player, which sees and moves as a person does. Character 0 takes them in turn.
//! - `autoplay replay FILE...`: plays recorded inputs again, without any player, and checks hashes and victory.
//! - `autoplay [oracle] [runs] [character] [difficulty] [good|fair] [seed] [stage]`: the player that reads the
//!   simulation, for balance work.
//!
//! `PA_THREADS` sets how many games run at once (6).

mod human;

use pa_bot::{Bot, Hand, rarity_count};
use pa_sim::{CharacterId, Difficulty, RunConfig, RunPhase, Sim};
use pa_world::stage_level;
use rayon::prelude::*;

struct Report {
    line: String,
    won: bool,
    log: Vec<String>,
}

fn play(seed: u64, hero: CharacterId, difficulty: Difficulty, hand: Hand, first: u32) -> Report {
    let mut config = RunConfig::new(seed, hero);
    config.difficulty = difficulty;
    let mut sim = Sim::new(config, stage_level(seed, first));
    sim.state.stage = first;
    let mut bot = Bot::new(seed, hand);
    let mut marks = vec![];
    let mut since = 0;
    let (mut low, mut taken) = (1.0f32, 0.0);
    loop {
        let i = bot.input(&sim);
        sim.step(&i);
        let s = &sim.state;
        low = low.min(s.player.health / s.player.max_health());
        let phase = s.phase;
        if matches!(phase, RunPhase::Leaving | RunPhase::Won | RunPhase::Dead) {
            marks.push(format!(
                "{}:{:.0}s dmg {:.0} low {:.0}% k{} lv{:.0}",
                &s.region.name()[..4],
                (s.tick - since) as f32 / 60.0,
                s.stats.damage_taken - taken,
                low * 100.0,
                s.stats.kills,
                rarity_count(&sim).iter().sum::<u32>(),
            ));
            since = s.tick;
            taken = s.stats.damage_taken;
            low = 1.0;
        }
        match phase {
            RunPhase::Leaving => {
                let next = stage_level(seed, sim.state.stage + 1);
                sim.enter_level(next);
            }
            RunPhase::Won | RunPhase::Dead => break,
            _ => {}
        }
        if sim.state.tick - since > 60 * 60 * 15 {
            marks.push(format!(
                "{} UNFINISHED after 15 min, objectives {}/{} boss {} exit {}",
                sim.state.region.name(),
                sim.state.objective.done,
                sim.state.objective.total,
                sim.state.boss.is_some(),
                sim.state.exit_open
            ));
            let p = &sim.state.player;
            bot.log.push(format!("ends at {:.1} with {:.0} health, {}, wants {}", p.pos, p.health, sim.state.enemies.len(), bot.intent()));
            for (i, t) in sim.level().sites.iter().enumerate() {
                if t.kind == pa_world::SiteKind::Objective {
                    bot.log.push(format!("objective {i} at {:.1}: {:?}", t.position, sim.state.sites[i].progress));
                }
            }
            break;
        }
        if (sim.state.tick - since) % (60 * 180) == 0 {
            bot.retry();
        }
    }
    let s = &sim.state;
    let r = rarity_count(&sim);
    Report {
        won: s.phase == RunPhase::Won,
        line: format!(
            "{:<13} seed {seed:<4} {:<9} {:>5.0}s items {}/{}/{}/{} hp {:.0} by {:?}\n      {}",
            format!("{hero:?}"),
            format!("{:?}", s.phase),
            s.tick as f32 / 60.0,
            r[0],
            r[1],
            r[2],
            r[3],
            s.player.max_health(),
            s.stats.killed_by,
            marks.join(" | ")
        ),
        log: bot.log,
    }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let threads = rayon::ThreadPoolBuilder::new()
        .num_threads(
            std::env::var("PA_THREADS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(6),
        )
        .build()
        .expect("threads can be started");
    let good = match a.first().map(String::as_str) {
        Some("human") => threads.install(|| human::play_all(&a[1..])),
        Some("replay") => threads.install(|| human::replay_all(&a[1..])),
        other => {
            if other == Some("oracle") {
                a.remove(0);
            }
            oracle(&a, &threads);
            true
        }
    };
    if !good {
        std::process::exit(1);
    }
}

fn oracle(a: &[String], threads: &rayon::ThreadPool) {
    let n = |i: usize, d: u64| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (runs, hero, difficulty, seed) = (n(0, 4), n(1, 0), n(2, 1) as usize, n(4, 1));
    let hand = if a.get(3).is_some_and(|h| h == "fair") {
        Hand::FAIR
    } else {
        Hand::GOOD
    };
    let level = Difficulty::ALL[difficulty.min(4)];
    let reports: Vec<Report> = threads.install(|| {
        (0..runs)
            .into_par_iter()
            .map(|k| {
                let who = if hero == 0 { k % 4 } else { hero - 1 } as usize;
                play(seed + k, CharacterId::ALL[who], level, hand, n(5, 0) as u32)
            })
            .collect()
    });
    for r in &reports {
        println!("{}", r.line);
        for l in r.log.iter().take(6) {
            println!("      ! {l}");
        }
    }
    let won = reports.iter().filter(|r| r.won).count();
    println!("{won} of {} won on {level:?}", reports.len());
}
