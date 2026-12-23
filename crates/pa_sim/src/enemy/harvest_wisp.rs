//! Harvest wisp: a small glowing swarmer that darts in straight lines and bursts when struck.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::HarvestWisp,
    name: "Harvest Wisp",
    description: "A ember of harvest light that comes in a crowd. Each one darts in a straight line; a sidestep leaves it behind.",
    health: 24.0,
    damage: 5.0,
    speed: 6.4,
    turn: 9.0,
    radius: 0.3,
    height: 0.9,
    armour: 0.0,
    mass: 0.4,
    hover: Some(1.5),
    behaviours: &[Behaviour::Pursue { stop: 3.0 }],
    attacks: &[AttackDef {
        name: "Dart",
        range: (2.5, 9.0),
        anticipation: 0.5,
        commit: 0.2,
        release: 0.35,
        recovery: 0.4,
        cooldown: 1.4,
        pattern: Pattern::Rush {
            speed: 13.0,
            width: 0.45,
        },
        ..AttackDef::NEW
    }],
    coins: 1.0,
    cost: 4.0,
    weight: 1.0,
    from_stage: 0,
    group: (4, 7),
    regions: &[
        RegionId::CiderHill,
        RegionId::Amberwood,
        RegionId::LastOrchard,
    ],
    boss: false,
};
