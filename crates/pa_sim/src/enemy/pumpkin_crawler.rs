//! Pumpkin crawler: lies among real pumpkins, then comes in a swarm.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::PumpkinCrawler,
    name: "Pumpkin Crawler",
    description: "Looks like any other pumpkin until you come close. Fast, frail and never alone.",
    health: 34.0,
    damage: 6.0,
    speed: 7.4,
    turn: 10.0,
    radius: 0.4,
    height: 0.8,
    armour: 0.0,
    mass: 0.6,
    hover: None,
    behaviours: &[
        Behaviour::Ambush {
            wake: 22.0,
            patience: 14.0,
        },
        Behaviour::Pursue { stop: 2.2 },
    ],
    attacks: &[AttackDef {
        name: "Leap",
        range: (1.0, 5.5),
        anticipation: 0.45,
        commit: 0.2,
        release: 0.5,
        recovery: 0.6,
        cooldown: 1.2,
        pattern: Pattern::Leap { radius: 0.9 },
        ..AttackDef::NEW
    }],
    coins: 1.0,
    cost: 5.0,
    weight: 0.9,
    from_stage: 0,
    group: (4, 7),
    regions: &[RegionId::CiderHill, RegionId::Bellweather],
    boss: false,
};
