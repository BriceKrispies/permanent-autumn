//! Chains of kills: how they grow, end, pay and speed the player up.

use glam::Vec3;
use pa_sim::combat::Strike;
use pa_sim::stats::Stat;
use pa_sim::status::{StatusHit, StatusKind};
use pa_sim::streak::{Feat, Tier};
use pa_sim::{EnemyKind, Sim, SimEvent, Skill, Source};

use crate::support::*;

/// A player standing on the ground with nothing around.
fn grounded() -> Sim {
    let mut sim = alone();
    wait(&mut sim, 1.0);
    sim
}

/// Kills one crawler by a burn that carries `source`, and returns what happened meanwhile.
fn kill_by(sim: &mut Sim, source: Source) -> Vec<SimEvent> {
    let id = sim
        .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -30.0))
        .unwrap();
    sim.state.enemies.get_mut(id).unwrap().health = 1.0;
    let strike = Strike {
        source,
        status: Some(StatusHit::new(StatusKind::Burn, 5.0, 50.0)),
        ..blow(0.0, false)
    };
    sim.damage_enemy(id, &strike);
    let mut seen = Vec::new();
    for _ in 0..seconds(3.0) {
        sim.step(&Default::default());
        seen.extend(sim.events.iter().cloned());
        if sim.state.enemies.get(id).is_none() {
            break;
        }
    }
    assert!(sim.state.enemies.get(id).is_none(), "the crawler lives");
    seen
}

const PRIMARY: Source = Source::Skill(Skill::Primary);
const SECONDARY: Source = Source::Skill(Skill::Secondary);

#[test]
fn a_different_means_of_killing_is_worth_more_than_a_repeat() {
    let mut same = grounded();
    kill_by(&mut same, PRIMARY);
    kill_by(&mut same, PRIMARY);
    assert_eq!(same.state.player.streak.value, 2.5);

    let mut varied = grounded();
    kill_by(&mut varied, PRIMARY);
    let seen = kill_by(&mut varied, SECONDARY);
    assert_eq!(varied.state.player.streak.value, 3.0);
    assert!(seen.contains(&SimEvent::ChainTier { tier: Tier::Spark }));
}

#[test]
fn a_chain_ends_when_its_window_runs_out_and_pays_coins() {
    let mut sim = grounded();
    kill_by(&mut sim, PRIMARY);
    kill_by(&mut sim, SECONDARY);
    let mut ended = None;
    run(&mut sim, &Default::default(), 5.0, |s| {
        for e in &s.events {
            if let SimEvent::ChainEnded { value, best, coins } = e {
                ended = Some((*value, *best, *coins));
            }
        }
    });
    let (value, best, coins) = ended.expect("the chain ended");
    assert_eq!((value, best), (3, 3));
    assert!(coins > 0);
    assert!(!sim.state.player.streak.active());
    assert_eq!(sim.state.stats.best_chain, 3);
}

#[test]
fn a_kill_at_low_health_is_called_out() {
    let mut sim = grounded();
    sim.state.player.health = 0.2 * sim.state.player.max_health();
    let seen = kill_by(&mut sim, PRIMARY);
    assert!(seen.iter().any(|e| matches!(
        e,
        SimEvent::ChainGrew {
            feat: Some(Feat::LastBreath),
            ..
        }
    )));
    assert_eq!(sim.state.player.streak.value, 4.5);
}

#[test]
fn a_tier_speeds_the_player_up_while_it_lasts() {
    let mut sim = grounded();
    let (speed, magnet) = (
        sim.state.player.stats.get(Stat::MoveSpeed),
        sim.state.player.stats.get(Stat::PickupRadius),
    );
    let s = &mut sim.state.player.streak;
    (s.value, s.tier, s.window) = (20.0, Some(Tier::Blaze), seconds(2.0));
    sim.step(&Default::default());
    let now = sim.state.player.stats;
    assert!((now.get(Stat::MoveSpeed) - speed * 1.07).abs() < 1e-3);
    assert!((now.get(Stat::PickupRadius) - magnet - 1.5).abs() < 1e-3);
    wait(&mut sim, 3.0);
    assert_eq!(sim.state.player.stats.get(Stat::MoveSpeed), speed);
}
