//! Boss fights as scripted events, and what is left of them.

use glam::Vec3;
use pa_sim::boss::EXPOSED;
use pa_sim::math::flat_distance;
use pa_sim::pickup::PickupKind;
use pa_sim::{BossId, Buttons, EnemyKind, EntityId, Input, RunPhase, Sim, SimEvent, items};

use crate::support::*;

fn fight(boss: BossId) -> (Sim, EntityId) {
    let mut sim = quiet(level_in(boss.def().region));
    let id = sim.start_boss().expect("the boss comes");
    (sim, id)
}

/// A blow that would fell the boss after this many seconds of one every tick.
fn steady(sim: &Sim, boss: EntityId, over: f32) -> pa_sim::combat::Strike {
    let e = sim.state.enemies.get(boss).unwrap();
    let armour = pa_sim::combat::armour_factor(e.def().armour);
    blow(e.max_health / (seconds(over) as f32 * armour), false)
}

#[test]
fn every_boss_makes_its_entrance_goes_through_its_phases_and_leaves_its_trophy() {
    for id in BossId::ALL {
        let def = id.def();
        let (mut sim, boss) = fight(id);
        let strike = steady(&sim, boss, 70.0);
        let full = sim.state.enemies.get(boss).unwrap().health;
        sim.state.player.health = 20.0;
        let (mut phases, mut opened, mut unravelled, mut rewarded) = (0, 0, 0, None);
        let mut time = 0;
        while sim.state.phase == RunPhase::Boss {
            protect(&mut sim);
            sim.damage_enemy(boss, &strike);
            sim.step(&Input::default());
            time += 1;
            if unravelled == 0 && sim.state.boss.is_some_and(|b| b.script.dying > 0) {
                unravelled = time;
            }
            assert!(time < seconds(200.0), "{} does not fall", def.title);
            if time == seconds(def.introduction) - 5 {
                let e = sim.state.enemies.get(boss).unwrap();
                assert_eq!(e.health, full, "{} was hurt on entering", def.title);
            }
            for e in &sim.events {
                match e {
                    SimEvent::BossPhase { .. } => phases += 1,
                    SimEvent::BossOpened { .. } => opened += 1,
                    SimEvent::BossRewarded { unhurt, trophy, .. } => {
                        rewarded = Some((*unhurt, *trophy))
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(phases, def.phases.len() - 1, "{}", def.title);
        assert!(opened > 2, "{} opened {opened} times", def.title);
        assert!(unravelled > 0, "{} did not unravel", def.title);
        assert!(
            time - unravelled >= seconds(def.unravel) - 2,
            "{} went at once",
            def.title
        );
        // Nothing got through, so there is a second gift.
        assert_eq!(rewarded, Some((true, def.trophy)), "{}", def.title);
        assert_eq!(sim.state.choices.len(), 2, "{}", def.title);
        assert_eq!(sim.state.player.count_of(def.trophy), 1);
        assert!(sim.state.player.health >= sim.state.player.max_health() - 0.1);
        let coins = |p: &pa_sim::pickup::Pickup| matches!(p.kind, PickupKind::Coins(_));
        assert!(sim.state.pickups.iter().filter(|(_, p)| coins(p)).count() > 5);
        assert!(sim.state.exit_open && sim.state.enemies.get(boss).is_none());
    }
}

#[test]
fn one_huge_blow_ends_a_phase_and_not_the_fight() {
    let (mut sim, boss) = fight(BossId::HarvestWarden);
    wait(&mut sim, BossId::HarvestWarden.def().introduction + 0.5);
    sim.damage_enemy(boss, &blow(1.0e9, false));
    let e = sim.state.enemies.get(boss).unwrap();
    assert!((e.health / e.max_health - 0.66).abs() < 0.01);
}

#[test]
fn an_open_weak_point_takes_more_and_a_burst_of_harm_opens_it() {
    let (mut sim, boss) = fight(BossId::HarvestWarden);
    wait(&mut sim, BossId::HarvestWarden.def().introduction + 0.2);
    let max = sim.state.enemies.get(boss).unwrap().max_health;
    let harm = |sim: &mut Sim| {
        let before = sim.state.enemies.get(boss).unwrap().health;
        sim.damage_enemy(boss, &blow(max * 0.02, false));
        before - sim.state.enemies.get(boss).unwrap().health
    };
    let closed = harm(&mut sim);
    let mut broken = false;
    for _ in 0..seconds(6.0) {
        protect(&mut sim);
        if !broken {
            sim.damage_enemy(boss, &blow(max * 0.01, false));
        }
        sim.step(&Input::default());
        broken |= count(&sim, |e| {
            matches!(e, SimEvent::BossOpened { broken: true, .. })
        }) > 0;
        if broken {
            break;
        }
    }
    assert!(broken, "the meter never filled");
    let open = harm(&mut sim);
    assert!(
        (open / closed - EXPOSED).abs() < 0.01,
        "{closed} then {open}"
    );
}

#[test]
fn a_fight_is_the_same_after_loading() {
    for id in [BossId::KeeperOfSeasons, BossId::WinterCrown] {
        let (mut sim, boss) = fight(id);
        let strike = steady(&sim, boss, 60.0);
        for _ in 0..seconds(45.0) {
            protect(&mut sim);
            sim.damage_enemy(boss, &strike);
            sim.step(&Input::default());
        }
        let mut other = Sim::load(&sim.save(), level_in(id.def().region)).expect("it loads");
        for t in 0..seconds(20.0) {
            for s in [&mut sim, &mut other] {
                protect(s);
                s.damage_enemy(boss, &strike);
                s.step(&walk(0.3));
            }
            assert_eq!(sim.events, other.events, "differs {t} ticks after loading");
        }
        assert_eq!(sim.hash(), other.hash());
    }
}

#[test]
fn the_dark_harms_only_outside_the_light() {
    let (mut sim, boss) = fight(BossId::HollowStag);
    wait(&mut sim, BossId::HollowStag.def().introduction + 0.5);
    sim.damage_enemy(boss, &blow(1.0e9, false));
    let mut dark = [0.0f32; 2];
    for (inside, worst) in dark.iter_mut().enumerate() {
        for _ in 0..seconds(9.0) {
            protect(&mut sim);
            sim.step(&Input::default());
            let light = sim
                .state
                .fields
                .iter()
                .map(|(_, f)| f)
                .find(|f| f.kind.is_refuge())
                .map(|f| (f.pos, f.radius));
            if let Some((pos, radius)) = light {
                let away = Vec3::X * (radius + 40.0);
                sim.state.player.pos = if inside == 1 { pos } else { away - pos };
                if inside == 1 {
                    assert!(flat_distance(sim.state.player.pos, pos) < radius);
                }
            }
            let now = sim.state.boss.map_or(0.0, |b| b.script.exposure);
            *worst = if inside == 1 { now } else { worst.max(now) };
        }
    }
    assert!(dark[0] >= 1.0 && dark[1] == 0.0, "{dark:?}");
}

#[test]
fn the_reaping_hook_sweeps_on_every_fifth_attack() {
    let mut sim = alone();
    give(&mut sim, "Reaping Hook", 1);
    let hook = items::by_name("Reaping Hook").unwrap().id;
    let (mut attacks, mut sweeps) = (0, 0);
    run(&mut sim, &press(Buttons::PRIMARY), 12.0, |s| {
        attacks += count(s, |e| {
            matches!(
                e,
                SimEvent::SkillReleased {
                    skill: pa_sim::Skill::Primary,
                    echo: false,
                    ..
                }
            )
        });
        sweeps += count(
            s,
            |e| matches!(e, SimEvent::ItemTriggered { item, .. } if *item == hook),
        );
    });
    assert!(attacks >= 10);
    assert_eq!(sweeps, attacks / 5);
}

#[test]
fn the_kings_fireworks_go_from_kill_to_kill() {
    let mut sim = alone();
    give(&mut sim, "King's Baton", 1);
    let baton = items::by_name("King's Baton").unwrap().id;
    let ids: Vec<_> = (0..5)
        .map(|i| {
            let at = Vec3::new(i as f32 * 6.0, 0.0, -25.0);
            let id = sim.place_enemy(EnemyKind::PumpkinCrawler, at).unwrap();
            sim.state.enemies.get_mut(id).unwrap().health = 1.0;
            id
        })
        .collect();
    sim.damage_enemy(ids[0], &blow(10.0, false));
    let mut shows = 0;
    run(&mut sim, &Input::default(), 4.0, |s| {
        shows += count(
            s,
            |e| matches!(e, SimEvent::ItemTriggered { item, .. } if *item == baton),
        );
    });
    assert!(shows >= 3, "only {shows} went up");
}

#[test]
fn winters_heart_beats_once_in_every_region() {
    let mut sim = alone();
    give(&mut sim, "Winter's Heart", 1);
    let saved = |sim: &mut Sim| {
        wait(sim, 2.0);
        sim.state.player.invulnerable = 0;
        let strike = pa_sim::combat::EnemyStrike {
            amount: 1.0e6,
            flavour: pa_sim::events::Flavour::Physical,
            source: pa_sim::Source::World,
            status: None,
            origin: Vec3::ZERO,
        };
        sim.damage_player(&strike);
        sim.state.player_alive()
    };
    assert!(saved(&mut sim));
    sim.enter_level(level_with(60.0, vec![]));
    assert!(saved(&mut sim), "a new region did not renew it");
    assert!(!saved(&mut sim), "it beat twice in one region");
}
