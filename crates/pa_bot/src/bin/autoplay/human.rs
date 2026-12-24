//! Runs of the artificial player, their reports and their recordings.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use pa_bot::player::{Player, Skill, Turn, unfinished};
use pa_bot::rarity_count;
use pa_bot::tape::{Tape, advance, start};
use pa_sim::chain::Source;
use pa_sim::{CharacterId, Difficulty, RunConfig, RunPhase, Sim, SimEvent};
use rayon::prelude::*;

/// Ticks of play after which a region counts as not finishable for the player: 20 minutes.
const REGION_LIMIT: u64 = 20 * 60 * 60;
/// Moments in one menu after which something is wrong with it.
const MENU_LIMIT: u32 = 60 * 60;

struct Report {
    seed: u64,
    hero: CharacterId,
    won: bool,
    /// Of play, in seconds.
    time: u64,
    why: String,
    text: String,
}

struct Setup {
    skill: Skill,
    record: Option<PathBuf>,
    trace: bool,
}

struct Marks {
    began: u64,
    taken: f64,
    kills: u32,
    low: f32,
    boss: Option<u64>,
    boss_took: Option<u64>,
}

impl Marks {
    fn new(sim: &Sim) -> Marks {
        let s = &sim.state;
        Marks {
            began: s.tick,
            taken: s.stats.damage_taken,
            kills: s.stats.kills,
            low: 1.0,
            boss: None,
            boss_took: None,
        }
    }

    fn line(&self, name: &str, sim: &Sim) -> String {
        let s = &sim.state;
        let secs = |t: u64| t as f32 / 60.0;
        let boss = match (self.boss_took, self.boss) {
            (Some(t), _) => format!("{:.0}s", secs(t)),
            (None, Some(t)) => format!("{:.0}s, not beaten", secs(s.tick - t)),
            _ => "not met".into(),
        };
        format!(
            "{name:<16} {:>5.0}s  boss {boss:<16} kills {:<4} wounds {:<5.0} lowest {:.0}%  items {}  coins {}",
            secs(s.tick - self.began),
            s.stats.kills - self.kills,
            s.stats.damage_taken - self.taken,
            self.low * 100.0,
            rarity_count(sim).iter().sum::<u32>(),
            s.player.coins,
        )
    }
}

fn play(seed: u64, hero: CharacterId, difficulty: Difficulty, setup: &Setup) -> Report {
    let mut config = RunConfig::new(seed, hero);
    config.difficulty = difficulty;
    let mut sim = start(config);
    let mut player = Player::new(seed, setup.skill);
    let mut tape = setup.record.as_ref().map(|_| Tape::new(&sim));
    let mut marks = Marks::new(&sim);
    let mut lines = vec![];
    let mut wounds: VecDeque<(u64, String)> = VecDeque::new();
    let mut menu = 0;
    let mut why = String::new();
    loop {
        let turn = player.turn(&sim);
        let Some(input) = player.input(turn, &sim) else {
            menu += 1;
            if menu > MENU_LIMIT {
                why = "a menu never closed".into();
                break;
            }
            continue;
        };
        menu = 0;
        let (stage, region) = (sim.state.stage, sim.state.region);
        // The step of a region's last tick also enters the next one, so its account is taken before.
        let before = marks.line(region.name(), &sim);
        advance(&mut sim, &input);
        if let Some(t) = &mut tape {
            t.note(&input, &sim);
        }
        let s = &sim.state;
        if s.stage != stage {
            lines.push(before);
            marks = Marks::new(&sim);
        }
        for e in &sim.events {
            match e {
                SimEvent::PlayerHurt { amount, source, .. } => {
                    wounds.push_back((s.tick, format!("{amount:.1} from {}", name(*source))));
                    if wounds.len() > 60 {
                        wounds.pop_front();
                    }
                }
                SimEvent::BossStarted { .. } => marks.boss = Some(s.tick),
                SimEvent::BossDefeated { .. } => {
                    marks.boss_took = marks.boss.map(|b| s.tick - b);
                }
                SimEvent::Recovered { pos } => {
                    player.tell(
                        &sim,
                        &format!("fell out of the world, put back at {pos:.1}"),
                    );
                }
                _ => {}
            }
        }
        marks.low = marks.low.min(s.player.health / s.player.max_health());
        if setup.trace && s.tick.is_multiple_of(60) {
            let keys = matches!(turn, Turn::Play(_));
            println!(
                "[{seed} {hero:?}] {:>5}s {} {}{}",
                s.tick / 60,
                s.region.name(),
                player.say(&sim),
                if keys { "" } else { " | in a menu" }
            );
        }
        match s.phase {
            RunPhase::Won => break,
            RunPhase::Dead => {
                why = format!(
                    "killed by {}",
                    s.stats.killed_by.map_or("nothing".into(), name)
                );
                break;
            }
            _ => {}
        }
        if s.tick - marks.began > REGION_LIMIT {
            why = format!(
                "20 minutes in {} were not enough: objectives {}/{}, boss {}, exit {}",
                s.region.name(),
                s.objective.done,
                s.objective.total,
                if s.boss.is_some() { "met" } else { "not met" },
                if s.exit_open { "open" } else { "closed" }
            );
            break;
        }
    }
    lines.push(marks.line(sim.state.region.name(), &sim));
    report(seed, &sim, &player, setup, tape, &lines, &wounds, &why)
}

#[allow(clippy::too_many_arguments)]
fn report(
    seed: u64,
    sim: &Sim,
    player: &Player,
    setup: &Setup,
    tape: Option<Tape>,
    lines: &[String],
    wounds: &VecDeque<(u64, String)>,
    why: &str,
) -> Report {
    let s = &sim.state;
    let won = s.phase == RunPhase::Won;
    let hero = s.config.character;
    let level = s.config.difficulty;
    let mut text = format!(
        "{} seed {seed} {hero:?} {level:?} {}: {:.0} s of play, {:.0} s in menus{}\n",
        if won { "WON " } else { "LOST" },
        setup.skill.name,
        s.tick as f32 / 60.0,
        player.paused as f32 / 60.0,
        if why.is_empty() {
            String::new()
        } else {
            format!(", {why}")
        }
    );
    let mut say = |t: String| text += &format!("    {t}\n");
    for l in lines {
        say(l.clone());
    }
    for n in player.notes.iter().take(if won { 8 } else { 40 }) {
        say(format!("! {n}"));
    }
    if !won {
        say(format!(
            "layout {} of {}, hash {:016x}",
            sim.level().layout,
            s.region.name(),
            sim.hash()
        ));
        for u in unfinished(sim) {
            say(format!("unfinished: {u}"));
        }
        say("wounds of the last 20 s:".into());
        for (t, w) in wounds.iter().filter(|(t, _)| t + 1200 > s.tick) {
            say(format!("  {:>7.1}s {w}", *t as f32 / 60.0));
        }
        say("the last 20 s:".into());
        for d in &player.diary {
            say(format!("  {d}"));
        }
        let mut items: Vec<String> = s
            .player
            .items
            .iter()
            .map(|i| format!("{} {}", i.count, pa_sim::items::def(i.id).name))
            .collect();
        items.sort();
        say(format!("held: {}", items.join(", ")));
    }
    if let (Some(mut t), Some(dir)) = (tape, &setup.record) {
        t.finish(sim);
        let path = dir.join(format!("{seed}-{hero:?}-{level:?}.palog").to_lowercase());
        match t.save(&path) {
            Ok(()) => say(format!("recorded in {}", path.display())),
            Err(e) => say(format!("NOT RECORDED: {e:#}")),
        }
    }
    Report {
        seed,
        hero,
        won,
        time: s.tick / 60,
        why: if won {
            String::new()
        } else {
            format!("{}: {why}", s.region.name())
        },
        text,
    }
}

fn name(s: Source) -> String {
    match s {
        Source::Enemy(k) => k.def().name.into(),
        other => format!("{other:?}"),
    }
}

pub fn play_all(args: &[String]) -> bool {
    let mut setup = Setup {
        skill: Skill::CAREFUL,
        record: None,
        trace: false,
    };
    let mut numbers = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--average" => setup.skill = Skill::AVERAGE,
            "--trace" => setup.trace = true,
            "--record" => match it.next() {
                Some(d) => setup.record = Some(d.into()),
                None => {
                    eprintln!("--record needs a folder");
                    return false;
                }
            },
            n => match n.parse::<u64>() {
                Ok(n) => numbers.push(n),
                Err(_) => {
                    eprintln!("{n} is not a number or a known option");
                    return false;
                }
            },
        }
    }
    let n = |i: usize, d: u64| numbers.get(i).copied().unwrap_or(d);
    let (runs, hero, level, seed) = (n(0, 4), n(1, 0), n(2, 1), n(3, 1));
    let level = Difficulty::ALL[level.min(4) as usize];
    let reports: Vec<Report> = (0..runs)
        .into_par_iter()
        .map(|k| {
            let who = if hero == 0 { k % 4 } else { (hero - 1).min(3) };
            let r = play(seed + k, CharacterId::ALL[who as usize], level, &setup);
            println!("{}", r.text);
            r
        })
        .collect();
    let won = table(&reports);
    println!(
        "{won} of {runs} won on {level:?} by the {} player",
        setup.skill.name
    );
    won as u64 == runs
}

/// Prints every run in a line and the share of runs won by each character. Returns how many were won.
fn table(reports: &[Report]) -> usize {
    println!(
        "{:>6}  {:<12}  {:<6}  {:>6}  reason",
        "seed", "character", "result", "time"
    );
    for r in reports {
        println!(
            "{:>6}  {:<12}  {:<6}  {:>5}s  {}",
            r.seed,
            format!("{:?}", r.hero),
            if r.won { "won" } else { "lost" },
            r.time,
            r.why
        );
    }
    println!();
    for c in CharacterId::ALL {
        let of: Vec<_> = reports.iter().filter(|r| r.hero == c).collect();
        let won = of.iter().filter(|r| r.won).count();
        if !of.is_empty() {
            let name = format!("{c:?}");
            println!(
                "{name:<12}  {won} of {}  {}%",
                of.len(),
                won * 100 / of.len()
            );
        }
    }
    reports.iter().filter(|r| r.won).count()
}

pub fn replay_all(files: &[String]) -> bool {
    if files.is_empty() {
        eprintln!("replay needs files");
        return false;
    }
    let good = files
        .par_iter()
        .map(|f| {
            let done = Tape::load(Path::new(f)).and_then(|t| {
                let sim = t.replay()?;
                anyhow::ensure!(sim.state.phase == RunPhase::Won, "the run was not won");
                Ok((t, sim))
            });
            match done {
                Ok((t, sim)) => {
                    println!(
                        "{f}: {:?} seed {} on {:?} won after {} s, {} bosses, {} hashes agree, end {:016x}",
                        t.config.character,
                        t.config.seed,
                        t.config.difficulty,
                        sim.state.tick / 60,
                        sim.state.stats.bosses,
                        t.marks.len() + 1,
                        t.end
                    );
                    true
                }
                Err(e) => {
                    println!("{f}: FAILED: {e:#}");
                    false
                }
            }
        })
        .filter(|g| *g)
        .count();
    println!("{good} of {} recordings hold", files.len());
    good == files.len()
}
