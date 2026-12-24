//! Enchanted crow: circles out of reach and dives.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::Crow,
    name: "Enchanted Crow",
    description: "Wheels overhead, folds its wings and dives at where you stand. Easiest to hit as it climbs again.",
    health: 30.0,
    damage: 8.0,
    speed: 8.2,
    turn: 8.0,
    radius: 0.4,
    height: 0.7,
    armour: 0.0,
    mass: 0.5,
    hover: Some(6.0),
    behaviours: &[Behaviour::Orbit { radius: 10.0 }],
    attacks: &[AttackDef {
        name: "Dive",
        range: (5.0, 12.0),
        anticipation: 0.7,
        commit: 0.3,
        release: 0.65,
        recovery: 0.7,
        cooldown: 2.2,
        pattern: Pattern::Rush {
            speed: 21.0,
            width: 0.6,
        },
        ..AttackDef::NEW
    }],
    coins: 1.0,
    cost: 7.0,
    weight: 0.7,
    from_stage: 0,
    group: (2, 4),
    regions: &[
        RegionId::CiderHill,
        RegionId::Bellweather,
        RegionId::HighAbbey,
    ],
    boss: false,
};
