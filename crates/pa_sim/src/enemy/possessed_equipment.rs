//! Possessed plough: a heavy bruiser that stamps rings into the ground and rakes with its harrow.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::PossessedEquipment,
    name: "Possessed Plough",
    description: "A plough that has forgotten its field. It stamps rings into the ground that roll outward, then rakes with its harrow. Jump the ring or stand clear of it.",
    health: 150.0,
    damage: 15.0,
    speed: 3.6,
    turn: 3.2,
    radius: 0.75,
    height: 1.5,
    armour: 3.0,
    mass: 3.5,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 2.6 }],
    attacks: &[
        AttackDef {
            name: "Stamp",
            range: (0.0, 4.0),
            anticipation: 0.9,
            commit: 0.35,
            release: 0.2,
            recovery: 1.0,
            cooldown: 2.6,
            pattern: Pattern::Slam {
                radius: 2.2,
                ahead: 1.2,
                ring: Some((6.0, 9.0)),
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Harrow sweep",
            range: (0.0, 3.0),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 1.6,
            pattern: Pattern::Sweep {
                reach: 3.0,
                half_angle: 1.5,
            },
            weight: 0.9,
            ..AttackDef::NEW
        },
    ],
    coins: 5.0,
    cost: 22.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::CiderHill, RegionId::Bellweather],
    boss: false,
};
