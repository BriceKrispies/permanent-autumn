//! A region played from arrival to exit, and the places used on the way.

use glam::Vec3;
use pa_sim::events::DenyReason;
use pa_sim::math::{flat, flat_distance, yaw_of};
use pa_sim::sites::{ChoiceOrigin, ObjectiveTask};
use pa_sim::{BossId, Buttons, Command, Input, RunPhase, Sim, SimEvent, items};
use pa_world::{Level, Site, SiteKind};

use crate::support::*;

fn level_of(sites: &[(SiteKind, f32, f32)]) -> Level {
    let mut level = level_with(60.0, vec![]);
    level.sites = sites
        .iter()
        .map(|(kind, x, z)| Site {
            kind: *kind,
            position: Vec3::new(*x, 0.0, *z),
            yaw: 0.0,
            name: format!("{kind:?}"),
        })
        .collect();
    level
}

fn at(sim: &Sim, site: usize) -> Vec3 {
    sim.level().sites[site].position
}

/// Walks to a site.
fn reach(sim: &mut Sim, site: usize) {
    let goal = at(sim, site);
    for _ in 0..seconds(30.0) {
        let to = flat(goal - sim.state.player.pos);
        if to.length() < 1.5 {
            return;
        }
        sim.step(&Input {
            buttons: Buttons::SPRINT,
            ..walk(yaw_of(to))
        });
    }
    panic!("could not walk to site {site}");
}

/// One fresh press of the interact key. Returns whether an event matching `wanted` followed.
fn interact(sim: &mut Sim, wanted: impl Fn(&SimEvent) -> bool) -> bool {
    sim.step(&Input::default());
    sim.step(&press(Buttons::INTERACT));
    sim.events.iter().any(wanted)
}

fn command(sim: &mut Sim, command: Command) {
    sim.step(&Input {
        command: Some(command),
        ..Input::default()
    });
}

#[test]
fn a_region_is_played_from_arrival_to_exit() {
    use SiteKind::*;
    let sites = [
        (Objective, 15.0, 0.0),
        (Objective, 0.0, 15.0),
        (Objective, -15.0, 0.0),
        (BossGate, 0.0, -12.0),
        (Exit, 5.0, -12.0),
    ];
    let mut sim = quiet(level_of(&sites));
    // What a first region usually yields.
    for (name, n) in [
        ("Golden Apple", 3),
        ("Honeycomb", 2),
        ("Acorn", 2),
        ("Blightcap", 1),
        ("Split Seed", 1),
        ("Lightning Rod", 1),
        ("Cider Press", 1),
    ] {
        give(&mut sim, name, n);
    }

    reach(&mut sim, 3);
    let locked = |e: &SimEvent| {
        matches!(
            e,
            SimEvent::SiteDenied {
                reason: DenyReason::Locked,
                ..
            }
        )
    };
    assert!(
        interact(&mut sim, locked),
        "the gate opened before the objective was done"
    );

    let mut fighter = Fighter::default();
    for site in 0..3 {
        reach(&mut sim, site);
        assert!(
            interact(&mut sim, |e| matches!(e, SimEvent::ObjectiveStarted { .. })),
            "site {site}"
        );
        let task = sim.objective_task(site as u32).unwrap();
        let mut left = seconds(90.0);
        while sim.state.objective.done == site as u32 {
            let input = match task {
                ObjectiveTask::Hold { .. } => press(Buttons::INTERACT),
                ObjectiveTask::Defend { radius, .. } => {
                    let home = flat(at(&sim, site) - sim.state.player.pos);
                    match nearest_enemy(&sim) {
                        Some(foe) if home.length() < radius * 0.7 => fighter.input(&sim, foe),
                        _ if home.length() > 1.0 => Input {
                            buttons: Buttons::SPRINT,
                            ..walk(yaw_of(home))
                        },
                        _ => Input::default(),
                    }
                }
            };
            sim.step(&input);
            assert!(sim.state.player_alive(), "died at objective {site}");
            left -= 1;
            assert!(
                left > 0,
                "objective {site} never finished: {:?}",
                sim.state.sites[site]
            );
        }
    }
    assert!(sim.state.objective.complete());
    while let Some(foe) = nearest_enemy(&sim) {
        let input = fighter.input(&sim, foe);
        sim.step(&input);
        assert!(sim.state.player_alive(), "died clearing up");
    }

    reach(&mut sim, 3);
    assert!(
        interact(&mut sim, |e| matches!(e, SimEvent::BossStarted { .. })),
        "the gate stayed shut"
    );
    let boss = sim.state.boss.expect("a boss fight").enemy;
    let (mut phases, mut time, mut gifts) = (0, 0, 1);
    while sim.state.phase == RunPhase::Boss {
        let input = fighter.input(&sim, boss);
        sim.step(&input);
        phases += count(&sim, |e| matches!(e, SimEvent::BossPhase { .. }));
        // A fight in good time or without a scratch earns a second gift.
        gifts += count(
            &sim,
            |e| matches!(e, SimEvent::BossRewarded { unhurt, swift, .. } if *unhurt || *swift),
        );
        time += 1;
        let left = sim.state.enemies.get(boss).map(|e| e.health);
        assert!(
            sim.state.player_alive(),
            "the boss won with {left:?} health left"
        );
        assert!(
            time < seconds(300.0),
            "the boss still has {left:?} health after five minutes"
        );
    }
    assert_eq!(sim.state.phase, RunPhase::BossDefeated);
    assert_eq!(phases, 2, "the boss skipped a phase");

    let choice = sim
        .pending_choice()
        .expect("a boss leaves a choice")
        .clone();
    assert_eq!(
        (choice.origin, choice.options.len()),
        (ChoiceOrigin::Boss, 3)
    );
    let before = sim.state.player.count_of(choice.options[1]);
    command(&mut sim, Command::ChooseItem(1));
    assert_eq!(sim.state.player.count_of(choice.options[1]), before + 1);
    if gifts == 2 {
        command(&mut sim, Command::ChooseItem(0));
    }
    assert!(sim.pending_choice().is_none());

    reach(&mut sim, 4);
    assert!(interact(&mut sim, |e| matches!(e, SimEvent::RegionLeft)));
    assert_eq!(sim.state.phase, RunPhase::Leaving);

    let (carried, health) = (
        sim.state.player.items.clone(),
        sim.state.player.max_health(),
    );
    sim.enter_level(level_of(&sites));
    assert_eq!((sim.state.phase, sim.state.stage), (RunPhase::Exploring, 1));
    let ids =
        |v: &[pa_sim::player::ItemStack]| v.iter().map(|s| (s.id, s.count)).collect::<Vec<_>>();
    assert_eq!(ids(&sim.state.player.items), ids(&carried));
    assert!(
        sim.state.player.max_health() > health,
        "a new region strengthens the player a little"
    );
    assert!(!sim.state.objective.complete() && sim.state.boss.is_none());
}

#[test]
fn every_boss_move_is_used_and_every_phase_is_reached() {
    for boss_id in BossId::ALL {
        let def = boss_id.def();
        let attacks = def.body.def().attacks.len();
        let listed: std::collections::BTreeSet<u8> = def
            .phases
            .iter()
            .flat_map(|p| p.moves.iter().copied())
            .collect();
        assert_eq!(
            listed.len(),
            attacks,
            "{} lists {listed:?} of its moves in its phases",
            def.title
        );
        let mut sim = quiet(level_in(def.region));
        let boss = sim.start_boss().unwrap();
        let mut used = std::collections::BTreeSet::new();
        let mut phases = 0;
        for t in 0..seconds(240.0) {
            protect(&mut sim);
            // The boss is walked through its phases by the clock.
            let share = 1.0 - t as f32 / seconds(240.0) as f32 * 0.95;
            if let Some(e) = sim.state.enemies.get_mut(boss) {
                e.health = e.max_health * share;
            }
            let foe = sim.state.enemies.get(boss).unwrap().pos;
            let to = flat(foe - sim.state.player.pos);
            // Near for a while, then far, so that every range comes up.
            let near = (t / seconds(10.0)).is_multiple_of(2);
            let step = if near == (to.length() > 5.0) {
                1.0
            } else {
                -1.0
            };
            sim.step(&Input {
                move_axis: glam::Vec2::new(0.0, step),
                yaw: yaw_of(to),
                ..Input::default()
            });
            phases += count(&sim, |e| matches!(e, SimEvent::BossPhase { .. }));
            for e in &sim.events {
                if let SimEvent::EnemyAttackReleased { id, attack, .. } = e
                    && *id == boss
                {
                    used.insert(*attack);
                }
            }
            assert!(
                flat(sim.state.player.pos).length() <= 42.0,
                "the arena did not hold the player"
            );
        }
        assert_eq!(used, listed, "{}: only moves {used:?} were seen", def.title);
        assert_eq!(
            phases,
            def.phases.len() - 1,
            "{} did not go through every phase",
            def.title
        );
    }
}

#[test]
fn every_boss_can_be_defeated() {
    for boss_id in BossId::ALL {
        let def = boss_id.def();
        let mut sim = quiet(level_in(def.region));
        // A little of what the road there yields.
        for (name, n) in [("Golden Apple", 3), ("Honeycomb", 2), ("Acorn", 2)] {
            give(&mut sim, name, n);
        }
        sim.start_boss().unwrap();
        let boss = sim.state.boss.expect("a boss fight").enemy;
        let mut fighter = Fighter::default();
        let mut time = 0;
        while sim.state.phase == RunPhase::Boss {
            let input = fighter.input(&sim, boss);
            sim.step(&input);
            time += 1;
            let left = sim.state.enemies.get(boss).map(|e| e.health);
            assert!(
                sim.state.player_alive(),
                "{} won with {left:?} health left",
                def.title
            );
            assert!(
                time < seconds(300.0),
                "{} still has {left:?} health after five minutes",
                def.title
            );
        }
        assert_eq!(sim.state.phase, RunPhase::BossDefeated, "{}", def.title);
    }
}

#[test]
fn coins_health_and_items_can_be_traded() {
    use SiteKind::*;
    let mut sim = quiet(level_of(&[
        (Chest, 10.0, 0.0),
        (Merchant, 0.0, 10.0),
        (Recycler, -10.0, 0.0),
        (SacrificeShrine, 0.0, -10.0),
        (Breakable, 0.0, -16.0),
    ]));
    let total = |sim: &Sim| sim.state.player.items.iter().map(|s| s.count).sum::<u32>();

    reach(&mut sim, 0);
    let poor = |e: &SimEvent| {
        matches!(
            e,
            SimEvent::SiteDenied {
                reason: DenyReason::Coins,
                ..
            }
        )
    };
    assert!(interact(&mut sim, poor), "the chest opened for free");
    sim.gain_coins(5000);
    let price = sim.state.sites[0].price;
    assert!(interact(&mut sim, |e| matches!(
        e,
        SimEvent::SiteUsed { .. }
    )));
    assert_eq!(sim.state.player.coins, 5000 - price);
    let chest = at(&sim, 0);
    for _ in 0..seconds(6.0) {
        // The item lies near the chest; circle it until it is found.
        let to = flat(chest - sim.state.player.pos);
        let input = if to.length() > 0.7 {
            walk(yaw_of(to))
        } else {
            Input::default()
        };
        sim.step(&input);
    }
    assert_eq!(total(&sim), 1, "the chest's item was not picked up");
    assert!(
        !interact(&mut sim, |e| matches!(e, SimEvent::SiteUsed { .. })),
        "the chest opened twice"
    );

    reach(&mut sim, 1);
    let stock = sim.state.sites[1].stock.clone();
    assert_eq!(stock.len(), 5);
    let coins = sim.state.player.coins;
    // Whoever slides a step past the tinker while the wares open is still served.
    let away = flat(sim.state.player.pos - at(&sim, 1)).normalize_or(glam::Vec3::X);
    sim.state.player.pos = at(&sim, 1) + away * 3.3;
    assert!(
        sim.interaction().is_none_or(|i| i.site != 1),
        "still within reach"
    );
    command(&mut sim, Command::Buy(4));
    command(&mut sim, Command::Buy(4));
    assert_eq!(
        (total(&sim), sim.state.player.coins),
        (2, coins - stock[4].price),
        "one sale, once"
    );
    let reroll = sim.state.sites[1].reroll_price;
    command(&mut sim, Command::Reroll);
    assert!(sim.state.sites[1].reroll_price > reroll);
    assert!(sim.state.sites[1].stock.iter().all(|s| !s.sold));

    let old = items::by_name("Golden Apple").unwrap();
    give(&mut sim, old.name, 1);
    let had = sim.state.player.count_of(old.id);
    command(&mut sim, Command::Recycle(old.id));
    assert_eq!(
        sim.state.player.count_of(old.id),
        had,
        "recycled without a recycler in reach"
    );
    reach(&mut sim, 2);
    command(&mut sim, Command::Recycle(old.id));
    assert_eq!(
        (sim.state.player.count_of(old.id), total(&sim)),
        (had - 1, 3)
    );
    let last = *sim.state.player.recent.last().unwrap();
    assert_eq!(items::def(last).rarity, old.rarity);

    reach(&mut sim, 3);
    let health = sim.state.player.health;
    assert!(interact(&mut sim, |e| matches!(
        e,
        SimEvent::SiteUsed { .. }
    )));
    assert!(
        sim.state.player.health < health * 0.8,
        "the shrine took nothing"
    );

    // Looking along -Z at the prop from the shrine.
    let earned = sim.state.stats.coins_earned;
    let mut broken = 0;
    let eye = sim.state.player.eye();
    let to = at(&sim, 4) + Vec3::Y * 0.3 - eye;
    let input = Input {
        yaw: yaw_of(to),
        pitch: pa_sim::math::pitch_of(to),
        ..press(Buttons::PRIMARY)
    };
    run(&mut sim, &input, 1.0, |s| {
        broken += count(s, |e| matches!(e, SimEvent::PropBroken { .. }))
    });
    assert_eq!(broken, 1);
    reach(&mut sim, 4);
    wait(&mut sim, 2.0);
    assert!(
        sim.state.stats.coins_earned > earned,
        "the prop held no coins"
    );
    assert!(flat_distance(at(&sim, 4), sim.state.player.pos) < 2.0);
}
