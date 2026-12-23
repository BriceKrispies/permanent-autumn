//! Winter wolf: a fast pack hunter that flanks, pounces on a line and snaps at whatever is close.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::WinterWolf,
    name: "Winter Wolf",
    description: "Hunts in threes and fives, always from two sides at once. Its pounce leaves frost on the ground where it lands. Keep a wall at your back and step out of the pounce line.",
    health: 95.0,
    damage: 12.0,
    speed: 8.0,
    turn: 10.0,
    radius: 0.5,
    height: 1.2,
    armour: 0.0,
    mass: 1.0,
    hover: None,
    behaviours: &[
        Behaviour::Flank { radius: 5.0 },
        Behaviour::Pursue { stop: 2.5 },
    ],
    attacks: &[
        AttackDef {
            name: "Pounce",
            range: (4.0, 12.0),
            anticipation: 0.6,
            commit: 0.25,
            release: 0.45,
            recovery: 0.7,
            cooldown: 2.4,
            pattern: Pattern::Rush {
                speed: 17.0,
                width: 0.7,
            },
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 2.0, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Snap",
            range: (0.0, 2.8),
            anticipation: 0.5,
            commit: 0.2,
            release: 0.12,
            recovery: 0.6,
            cooldown: 1.0,
            pattern: Pattern::Sweep {
                reach: 2.2,
                half_angle: 1.2,
            },
            ..AttackDef::NEW
        },
    ],
    coins: 4.0,
    cost: 14.0,
    weight: 0.9,
    from_stage: 0,
    group: (3, 5),
    regions: &[RegionId::HighAbbey, RegionId::LastOrchard],
    boss: false,
};
