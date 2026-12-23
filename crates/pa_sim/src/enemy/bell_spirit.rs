//! Bell spirit: a flying bell-ringer that shields its fellows, peals a ring of sound across the ground and pulls in with a storm of chimes.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::BellSpirit,
    name: "Bell Spirit",
    description: "A bell with wings and no clapper. It keeps its distance, rings a wave of sound that runs out along the ground, and shields the company around it. Outrun the wave.",
    health: 75.0,
    damage: 8.0,
    speed: 4.2,
    turn: 4.0,
    radius: 0.45,
    height: 1.1,
    armour: 0.0,
    mass: 0.9,
    hover: Some(2.0),
    behaviours: &[
        Behaviour::Retreat { within: 3.0 },
        Behaviour::Strafe {
            near: 3.5,
            far: 8.0,
        },
        Behaviour::Pursue { stop: 8.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Chime wave",
            range: (6.0, 15.0),
            anticipation: 1.1,
            commit: 0.4,
            release: 0.2,
            recovery: 1.0,
            cooldown: 5.0,
            pattern: Pattern::Slam {
                radius: 2.0,
                ahead: 0.0,
                ring: Some((5.5, 12.0)),
            },
            flavour: Flavour::Sound,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Peal of friends",
            range: (0.0, 40.0),
            anticipation: 0.8,
            release: 0.2,
            recovery: 0.6,
            cooldown: 9.0,
            pattern: Pattern::Support {
                radius: 8.0,
                share: 0.25,
            },
            flavour: Flavour::Sound,
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Dissonant peal",
            range: (0.0, 4.5),
            anticipation: 1.0,
            commit: 0.4,
            release: 2.0,
            recovery: 0.8,
            cooldown: 8.0,
            pattern: Pattern::Storm {
                radius: 4.0,
                pull: 2.0,
            },
            damage: 0.4,
            flavour: Flavour::Sound,
            weight: 0.6,
            ..AttackDef::NEW
        },
    ],
    coins: 5.0,
    cost: 18.0,
    weight: 0.6,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Bellweather, RegionId::HighAbbey],
    boss: false,
};
