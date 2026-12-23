//! Interactions that no code spells out, and the limits that hold when a build goes out of control.

use glam::Vec3;
use pa_sim::ally::MAX_ALLIES;
use pa_sim::effects::QUEUE_SOFT_CAP;
use pa_sim::events::{Flavour, Side};
use pa_sim::field::MAX_FIELDS;
use pa_sim::math::forward;
use pa_sim::pickup::MAX_PICKUPS;
use pa_sim::player::Buff;
use pa_sim::projectile::{MAX_PROJECTILES, ProjectileKind};
use pa_sim::stats::{Stat, StatOp};
use pa_sim::{Buttons, EliteKind, EnemyKind, Input, Sim, SimEvent, Skill, Source, items};

use crate::support::*;

fn crowd(sim: &mut Sim, n: usize, health: f32) {
    for i in 0..n {
        let at = Vec3::new(
            (i % 5) as f32 * 1.6 - 3.2,
            0.0,
            -10.0 - (i / 5) as f32 * 1.6,
        );
        if let Some(id) = sim.place_enemy(EnemyKind::StrawScarecrow, at) {
            let e = sim.state.enemies.get_mut(id).unwrap();
            e.health = health;
            e.max_health = health;
        }
    }
}

#[test]
fn a_split_seed_leads_to_lightning_poison_explosion_ally_and_onward() {
    let mut sim = alone();
    for (name, n) in [
        ("Split Seed", 30),
        ("Lightning Rod", 1),
        ("Blightcap", 40),
        ("Rotten Apple", 5),
        ("Pumpkin Lantern", 40),
    ] {
        give(&mut sim, name, n);
    }
    // Every hit is critical by a buff rather than by a pile of rods: those would strike the crowd dead before a
    // single pulse of poison, which comes half a second after it is applied.
    sim.state.player.buffs.push(Buff {
        source: Source::World,
        stat: Stat::CritChance,
        op: StatOp::Add,
        amount: 1.0,
        ticks: u32::MAX,
    });
    crowd(&mut sim, 24, 900.0);
    let (rod, blight, rotten) = (
        item_source("Lightning Rod"),
        item_source("Blightcap"),
        item_source("Rotten Apple"),
    );
    let (mut lightning, mut poison, mut explosion, mut ally) = (0, 0, 0, 0);
    let mut seeds = (0, 0);
    let mut poison_kills = 0;
    let mut watch = |sim: &Sim| {
        for e in &sim.events {
            match e {
                SimEvent::SkillReleased {
                    skill: Skill::Primary,
                    ..
                } => seeds.0 += 1,
                SimEvent::ProjectileSpawned {
                    kind: ProjectileKind::Seed,
                    ..
                } => seeds.1 += 1,
                SimEvent::EnemyHurt {
                    source,
                    depth,
                    flavour,
                    ..
                } => {
                    if *source == rod {
                        lightning = lightning.max(*depth);
                    } else if *source == blight && *flavour == Flavour::Poison {
                        poison = poison.max(*depth);
                    } else if *source == rotten {
                        explosion = explosion.max(*depth);
                    }
                }
                SimEvent::EnemyDied { source, .. } if *source == blight => poison_kills += 1,
                SimEvent::AllySpawned { depth, .. } => ally = ally.max(*depth),
                _ => {}
            }
        }
    };
    for t in 0..seconds(15.0) {
        protect(&mut sim);
        let mut input = press(Buttons::PRIMARY);
        input.buttons.set(Buttons::SECONDARY, t % 80 == 79);
        input.pitch = -0.06;
        sim.step(&input);
        watch(&sim);
    }
    assert!(
        seeds.1 > seeds.0 * 2,
        "{} shots became only {} seeds",
        seeds.0,
        seeds.1
    );
    // Each step sits one link deeper than the one that caused it.
    assert!(
        lightning >= 2,
        "no lightning from a split seed (depth {lightning})"
    );
    assert!(
        poison >= 3,
        "no poison from that lightning (depth {poison})"
    );
    assert!(poison_kills > 0, "poison killed nobody");
    assert!(
        explosion >= 4,
        "no explosion from a poison death (depth {explosion})"
    );
    assert!(ally >= 5, "no ally from that explosion (depth {ally})");

    // Everything of the player's own is gone; what the allies do sets the same items off again.
    let own = |sim: &Sim| {
        sim.state
            .projectiles
            .iter()
            .any(|(_, p)| p.side == Side::Player)
            || sim
                .state
                .fields
                .iter()
                .any(|(_, f)| f.side == Side::Player && f.damage > 0.0)
    };
    for _ in 0..seconds(14.0) {
        protect(&mut sim);
        sim.step(&Input::default());
        if !own(&sim) {
            break;
        }
    }
    assert!(
        !own(&sim) && !sim.state.allies.is_empty(),
        "no allies outlived the seeds"
    );
    crowd(&mut sim, 10, 900.0);
    let (mut bites, mut bolts) = (0, 0);
    for _ in 0..seconds(5.0) {
        protect(&mut sim);
        sim.step(&Input::default());
        bites += count(&sim, |e| {
            matches!(
                e,
                SimEvent::EnemyHurt {
                    source: Source::Ally(_),
                    ..
                }
            )
        });
        bolts += count(
            &sim,
            |e| matches!(e, SimEvent::EnemyHurt { source, depth: 1, .. } if *source == rod),
        );
    }
    assert!(
        bites > 0 && bolts > 0,
        "{bites} ally strikes caused {bolts} bolts of lightning"
    );
}

#[test]
fn a_vortex_carries_projectiles() {
    let mut sim = alone();
    give(&mut sim, "Autumn Gale", 3);
    sim.step(&press(Buttons::ABILITY_SHIFT));
    let mut carried = 0;
    let up = Input {
        pitch: 0.05,
        ..press(Buttons::PRIMARY)
    };
    run(&mut sim, &up, 2.0, |s| {
        carried += s
            .state
            .projectiles
            .iter()
            .filter(|(_, p)| p.carried > 0)
            .count();
    });
    assert!(carried > 0, "the vortex let every seed pass");
}

#[test]
fn fifty_of_everything_stays_within_bounds() {
    let mut sim = alone();
    for d in items::all() {
        give(&mut sim, d.name, 50);
    }
    let rules: usize = items::all().map(|d| d.rules.len()).sum();
    let mut script = Script::new(8);
    let mut fullest = 0;
    for t in 0..seconds(60.0) {
        if t % 20 == 0 && sim.state.enemies.len() < 40 {
            for i in 0..8 {
                let at = sim.state.player.pos + forward(t as f32 + i as f32 * 0.8) * 9.0;
                sim.place_enemy(EnemyKind::StrawScarecrow, at);
            }
            let elite = Some(EliteKind::ALL[(t / 20) as usize % 5]);
            let at = sim.state.player.pos + forward(t as f32) * 12.0;
            let arrival = pa_sim::enemy::Arrival {
                elite,
                rewards: true,
                ..Default::default()
            };
            sim.spawn_enemy(EnemyKind::HayGolem, at, arrival);
        }
        // Lives are given back, so that being struck down over and over is part of the load.
        for stack in &mut sim.state.player.items {
            stack.used = Default::default();
        }
        sim.step(&script.next());
        let s = &sim.state;
        assert!(s.player_alive(), "died at tick {t}");
        assert!(s.projectiles.len() <= MAX_PROJECTILES);
        assert!(s.fields.len() <= MAX_FIELDS);
        assert!(s.allies.len() <= MAX_ALLIES);
        assert!(s.pickups.len() <= MAX_PICKUPS);
        assert!(
            s.effects.len() <= QUEUE_SOFT_CAP + rules,
            "{} effects wait at tick {t}",
            s.effects.len()
        );
        fullest = fullest.max(s.projectiles.len());
        let numbers = [
            s.player.health,
            s.player.shield,
            s.player.pos.length(),
            s.player.vel.length(),
        ];
        assert!(
            numbers.iter().all(|n| n.is_finite()),
            "tick {t}: {numbers:?}"
        );
        assert!(
            s.projectiles
                .iter()
                .all(|(_, p)| p.damage.is_finite() && p.pos.is_finite())
        );
        assert!(
            s.enemies
                .iter()
                .all(|(_, e)| e.health.is_finite() && e.pos.is_finite())
        );
        assert!(s.effects.iter().all(|q| q.weight.is_finite()));
    }
    let stats = &sim.state.stats;
    assert!(
        stats.damage_dealt.is_finite() && stats.kills > 100 && stats.procs > 10_000,
        "{stats:?}"
    );
    assert!(
        fullest > 100,
        "the load was too light to prove anything: {fullest} projectiles"
    );
}

#[test]
fn a_seed_becomes_thorns_then_a_hit_then_poison() {
    let mut sim = alone();
    for (name, n) in [
        ("Seed Pouch", 10),
        ("Sower's Hand", 3),
        ("Hayrake", 2),
        ("Blightcap", 40),
    ] {
        give(&mut sim, name, n);
    }
    crowd(&mut sim, 24, 900.0);
    let poison = item_source("Blightcap");
    let mut deepest = 0;
    for _ in 0..seconds(15.0) {
        protect(&mut sim);
        sim.step(&press(Buttons::PRIMARY));
        for e in &sim.events {
            if let SimEvent::EnemyHurt {
                source,
                depth,
                flavour: Flavour::Poison,
                ..
            } = e
                && *source == poison
            {
                deepest = deepest.max(*depth);
            }
        }
    }
    assert!(
        deepest >= 4,
        "poison from the blightcap came at depth {deepest}: no seed reached four links"
    );
}

#[test]
fn a_kill_pays_coins_that_heal_into_a_shield_that_calls_an_ally() {
    let mut sim = alone();
    for name in ["Cricket Cage", "Honey Jar", "Cider Press", "Corn Maiden"] {
        give(&mut sim, name, 1);
    }
    let maiden = item_source("Corn Maiden");
    let mut deepest = 0;
    for _ in 0..60 {
        // Full health makes every heal overflow, and an empty shield gains from the first sliver.
        sim.state.player.health = sim.state.player.max_health();
        sim.state.player.shield = 0.0;
        let c = sim
            .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -30.0))
            .unwrap();
        sim.damage_enemy(c, &blow(1.0e6, false));
        sim.step(&Input::default());
        for e in &sim.events {
            if let SimEvent::AllySpawned { source, depth, .. } = e
                && *source == maiden
            {
                deepest = deepest.max(*depth);
            }
        }
    }
    assert!(
        deepest >= 4,
        "the maiden's ally came at depth {deepest}: the kill did not reach four links"
    );
}
