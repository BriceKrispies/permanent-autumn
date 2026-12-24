use glam::Vec3;
use pa_sim::director::Pacing;
use pa_sim::enemy::{self, Arrival, MAX_ATTACKS, MAX_ENEMIES};
use pa_sim::math::{flat, flat_distance, forward};
use pa_sim::{CharacterId, EnemyKind, Input, RunConfig, Sim, SimEvent};
use pa_world::{Collider, RegionId};

use crate::support::*;

/// Every enemy and boss of the roster.
fn every_kind() -> Vec<EnemyKind> {
    enemy::roster().map(|d| d.kind).collect()
}

#[test]
fn every_attack_can_be_avoided_by_moving_and_hurts_those_who_stand_still() {
    let wrong: Vec<String> = every_kind().into_iter().filter_map(unfair).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What is unfair about an enemy, if anything.
fn unfair(kind: EnemyKind) -> Option<String> {
    let mut sim = alone();
    let foe = sim.place_enemy(kind, Vec3::new(0.0, 0.0, -9.0)).unwrap();
    let mut dodger = Dodger::default();
    let mut released = [0; MAX_ATTACKS];
    let attacks = kind.def().attacks.len();
    for _ in 0..seconds(180.0) {
        let input = dodger.input(&sim, foe);
        sim.step(&input);
        dismiss_company(&mut sim, foe);
        for e in &sim.events {
            match e {
                SimEvent::EnemyAttackReleased { attack, .. } => released[*attack as usize] += 1,
                SimEvent::PlayerHurt { .. } => {
                    let foe = sim.state.enemies.get(foe).unwrap();
                    let (cause, action) = (cause_of_harm(&sim), foe.action);
                    let dist = flat_distance(foe.pos, sim.state.player.pos);
                    let height = sim.state.player.pos.y;
                    return Some(format!(
                        "{kind:?} hit a dodging player: {cause}; {dist:.1} m away, feet at {height:.2}, during \
                         {action:?} after {released:?}"
                    ));
                }
                _ => {}
            }
        }
        if released[..attacks].iter().all(|n| *n >= 2) {
            break;
        }
    }
    if !released[..attacks].iter().all(|n| *n >= 2) {
        return Some(format!(
            "{kind:?} did not use all its attacks: {released:?}"
        ));
    }
    let mut sim = alone();
    sim.place_enemy(kind, Vec3::new(0.0, 0.0, -9.0)).unwrap();
    let mut hurt = 0;
    run(&mut sim, &Input::default(), 20.0, |s| {
        hurt += count(s, |e| matches!(e, SimEvent::PlayerHurt { .. }))
    });
    (hurt == 0).then(|| format!("{kind:?} cannot hit a player who stands still"))
}

#[test]
fn a_crowd_finds_its_way_round_takes_turns_and_keeps_apart() {
    let wall = Collider::Box {
        center: Vec3::new(0.0, 1.5, -8.0),
        half: Vec3::new(12.0, 1.5, 0.5),
        yaw: 0.0,
    };
    let mut sim = quiet(level_with(60.0, vec![wall]));
    let ids: Vec<_> = (0..20)
        .filter_map(|i| {
            let at = Vec3::new(
                (i % 5) as f32 * 1.5 - 3.0,
                0.0,
                -14.0 - (i / 5) as f32 * 1.5,
            );
            sim.place_enemy(EnemyKind::StrawScarecrow, at)
        })
        .collect();
    let mut attacks = 0;
    for _ in 0..seconds(20.0) {
        protect(&mut sim);
        sim.step(&Input::default());
        let attacking = sim
            .state
            .enemies
            .iter()
            .filter(|(_, e)| e.action.is_attacking())
            .count() as u32;
        assert!(
            attacking <= sim.attacker_limit(),
            "{attacking} attack at once"
        );
        attacks += count(&sim, |e| matches!(e, SimEvent::EnemyAttackStarted { .. }));
    }
    assert!(attacks > 5, "only {attacks} attacks in 20 seconds");
    let near =
        |id: &pa_sim::EntityId| flat(sim.state.enemies.get(*id).unwrap().pos).length() < 12.0;
    let arrived = ids.iter().filter(|id| near(id)).count();
    assert!(
        arrived >= 18,
        "only {arrived} of {} got around the wall",
        ids.len()
    );
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            let (a, b) = (
                sim.state.enemies.get(*a).unwrap(),
                sim.state.enemies.get(*b).unwrap(),
            );
            // Lunges may pass through others; those walking or waiting may not.
            let calm = a.action.is_none() && b.action.is_none();
            assert!(
                !calm || flat_distance(a.pos, b.pos) > 0.35,
                "two scarecrows stand in each other"
            );
        }
    }
}

#[test]
fn enemies_never_pop_into_view_and_come_in_waves() {
    let mut level = level_with(60.0, vec![]);
    // Near enough that some arrivals must happen in plain view.
    level.encounters[0].spawn_points = ring(17.0, 12).collect();
    let mut sim = Sim::new(
        pa_sim::RunConfig::new(4, pa_sim::CharacterId::OrchardWitch),
        level,
    );
    let mut announced_ahead = 0;
    let (mut seen, mut arrivals) = (Vec::new(), 0);
    for t in 0..seconds(240.0) {
        protect(&mut sim);
        sim.step(&Input {
            yaw: t as f32 * 0.004,
            ..Input::default()
        });
        let p = &sim.state.player;
        for (i, e) in sim.events.iter().enumerate() {
            match e {
                SimEvent::EnemySpawned { pos, .. } => {
                    arrivals += 1;
                    let to = flat(*pos - p.pos);
                    let announced = i > 0
                        && matches!(&sim.events[i - 1], SimEvent::SpawnEffect { pos: at, .. } if at == pos);
                    let in_view = to.normalize().dot(forward(p.yaw)) > 0.5;
                    announced_ahead += (announced && in_view) as u32;
                    assert!(to.length() >= 11.9, "arrived {} m away", to.length());
                    assert!(
                        announced || !in_view || to.length() > 25.0,
                        "popped up {} m ahead",
                        to.length()
                    );
                }
                SimEvent::PacingChanged { pacing } => seen.push(*pacing),
                _ => {}
            }
        }
        // The fight goes well: whoever is left when the wave ends is dealt with.
        if sim.state.director.pacing == Pacing::Rest {
            for (_, e) in sim.state.enemies.iter_mut() {
                e.health = 0.0;
            }
        }
        assert!(sim.state.enemies.len() <= MAX_ENEMIES);
    }
    assert!(announced_ahead > 0, "no arrival tested the rule");
    assert!(arrivals > 15, "only {arrivals} enemies in four minutes");
    assert!(
        seen.starts_with(&[Pacing::Peak, Pacing::Rest, Pacing::BuildUp, Pacing::Peak]),
        "pacing went {seen:?}"
    );
}

#[test]
fn elites_are_tougher_and_worth_more() {
    for elite in pa_sim::EliteKind::ALL {
        let mut sim = alone();
        let at = Vec3::new(0.0, 0.0, -12.0);
        let plain = sim.place_enemy(EnemyKind::StrawScarecrow, at).unwrap();
        let plain = *sim.state.enemies.get(plain).unwrap();
        let arrival = Arrival {
            elite: Some(elite),
            rewards: true,
            ..Arrival::default()
        };
        let id = sim
            .spawn_enemy(EnemyKind::StrawScarecrow, at * 1.3, arrival)
            .unwrap();
        let e = *sim.state.enemies.get(id).unwrap();
        assert!(
            e.max_health + e.shield > 2.0 * plain.max_health,
            "{elite:?}"
        );
        sim.damage_enemy(id, &blow(1.0e6, false));
        sim.step(&Input::default());
        assert_eq!(sim.state.stats.elites, 1, "{elite:?} was not counted");
        let coins: u32 = sim
            .state
            .pickups
            .iter()
            .map(|(_, p)| {
                if let pa_sim::pickup::PickupKind::Coins(n) = p.kind {
                    n
                } else {
                    0
                }
            })
            .sum();
        assert!(coins >= 5, "{elite:?} dropped {coins} coins");
    }
}

#[test]
fn each_regions_director_spawns_only_its_own_cast() {
    for region in RegionId::ALL {
        let cast: Vec<EnemyKind> = enemy::roster()
            .filter(|d| !d.boss && d.regions.contains(&region))
            .map(|d| d.kind)
            .collect();
        let mut level = level_with(60.0, vec![]);
        level.region = region;
        let mut sim = Sim::new(RunConfig::new(7, CharacterId::OrchardWitch), level);
        sim.state.stage = region.index() as u32;
        let mut spawned: Vec<EnemyKind> = Vec::new();
        for t in 0..seconds(240.0) {
            protect(&mut sim);
            sim.step(&Input {
                yaw: t as f32 * 0.004,
                ..Input::default()
            });
            for e in &sim.events {
                if let SimEvent::EnemySpawned { kind, .. } = e
                    && !spawned.contains(kind)
                {
                    spawned.push(*kind);
                }
            }
            // Waves follow one another only when the last one falls.
            if t % seconds(8.0) == 0 {
                sim.state.enemies.clear();
            }
        }
        for kind in &spawned {
            assert!(
                cast.contains(kind),
                "{kind:?} came to {}, whose cast is {cast:?}",
                region.name()
            );
        }
        assert!(
            spawned.len() >= 3,
            "{} spawned only {spawned:?}",
            region.name()
        );
    }
}
