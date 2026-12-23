//! Bark knight: a shield bearer that braces its ward over its comrades and charges with a lance.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::BarkKnight,
    name: "Bark Knight",
    description: "Armoured in living bark. It works round to your side, braces a ward over the others, then charges with a lance. Its ward covers the front only.",
    health: 170.0,
    damage: 13.0,
    speed: 4.2,
    turn: 4.0,
    radius: 0.6,
    height: 2.3,
    armour: 6.0,
    mass: 3.0,
    hover: None,
    behaviours: &[
        Behaviour::Flank { radius: 4.0 },
        Behaviour::Pursue { stop: 2.4 },
    ],
    attacks: &[
        AttackDef {
            name: "Lance charge",
            range: (3.0, 10.0),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.5,
            recovery: 0.8,
            cooldown: 3.5,
            pattern: Pattern::Rush {
                speed: 12.0,
                width: 0.9,
            },
            status: Some(StatusHit::new(StatusKind::Bleed, 3.0, 2.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Bark ward",
            range: (0.0, 40.0),
            anticipation: 0.7,
            release: 0.2,
            recovery: 0.6,
            cooldown: 9.0,
            pattern: Pattern::Support {
                radius: 7.0,
                share: 0.2,
            },
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Stand firm",
            range: (0.0, 6.0),
            anticipation: 0.4,
            release: 1.6,
            recovery: 0.4,
            cooldown: 6.0,
            pattern: Pattern::Guard,
            drift: 0.4,
            weight: 0.6,
            ..AttackDef::NEW
        },
    ],
    coins: 5.0,
    cost: 22.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Amberwood],
    boss: false,
};
