//! Abbey sentinel: a plate-clad guardian with a halberd, a bell-toll ring and a guard stance.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::AbbeySentinel,
    name: "Abbey Sentinel",
    description: "A guardian of the cloister, grey stone under old iron. Its halberd reaches far; its bell-toll sends a ring out across the flagstones. Its guard covers the front only.",
    health: 190.0,
    damage: 15.0,
    speed: 2.8,
    turn: 3.0,
    radius: 0.6,
    height: 2.4,
    armour: 8.0,
    mass: 3.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 3.0 }],
    attacks: &[
        AttackDef {
            name: "Halberd sweep",
            range: (0.0, 3.2),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 1.8,
            pattern: Pattern::Sweep {
                reach: 3.1,
                half_angle: 1.5,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Bell toll",
            range: (0.0, 9.0),
            anticipation: 1.1,
            commit: 0.4,
            release: 0.2,
            recovery: 1.0,
            cooldown: 5.0,
            pattern: Pattern::Slam {
                radius: 2.2,
                ahead: 0.0,
                ring: Some((5.0, 11.0)),
            },
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Bell guard",
            range: (0.0, 8.0),
            anticipation: 0.4,
            release: 2.0,
            recovery: 0.5,
            cooldown: 7.0,
            pattern: Pattern::Guard,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 6.0,
    cost: 30.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::HighAbbey],
    boss: false,
};
