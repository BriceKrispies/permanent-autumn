//! Root strangler: lies hidden under the roots, then bursts up to bind the one who walked over it.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::RootStrangler,
    name: "Root Strangler",
    description: "Burrows beneath the roots and waits. The ground heaves first; step off the heave and it bursts up where you were.",
    health: 85.0,
    damage: 12.0,
    speed: 3.2,
    turn: 5.0,
    radius: 0.5,
    height: 1.2,
    armour: 1.0,
    mass: 2.0,
    hover: None,
    behaviours: &[
        Behaviour::Ambush {
            wake: 5.0,
            patience: 18.0,
        },
        Behaviour::Pursue { stop: 2.4 },
    ],
    attacks: &[
        AttackDef {
            name: "Burst up",
            range: (3.2, 7.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 0.5,
            recovery: 0.9,
            cooldown: 4.5,
            pattern: Pattern::Leap { radius: 1.8 },
            flavour: Flavour::Nature,
            status: Some(StatusHit::new(StatusKind::Root, 1.6, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Grasp",
            range: (0.0, 3.3),
            anticipation: 0.6,
            commit: 0.25,
            release: 0.15,
            recovery: 0.7,
            cooldown: 1.2,
            pattern: Pattern::Sweep {
                reach: 3.2,
                half_angle: 1.2,
            },
            flavour: Flavour::Nature,
            status: Some(StatusHit::new(StatusKind::Root, 1.0, 1.0)),
            ..AttackDef::NEW
        },
    ],
    coins: 4.0,
    cost: 18.0,
    weight: 0.6,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Amberwood, RegionId::LastOrchard],
    boss: false,
};
