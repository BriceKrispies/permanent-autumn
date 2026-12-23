//! Hay golem: a slow wall that has to be walked around.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::projectile::ProjectileKind;

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::HayGolem,
    name: "Hay Golem",
    description: "Slow and enormous. It braces behind packed hay, so strike from behind, and leave when both arms go up.",
    health: 330.0,
    damage: 22.0,
    speed: 3.4,
    turn: 2.6,
    radius: 1.0,
    height: 2.9,
    armour: 5.0,
    mass: 5.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 2.6 }],
    attacks: &[
        AttackDef {
            name: "Slam",
            range: (0.0, 4.5),
            anticipation: 0.95,
            commit: 0.3,
            release: 0.15,
            recovery: 1.1,
            cooldown: 1.4,
            pattern: Pattern::Slam {
                radius: 3.4,
                ahead: 1.8,
                ring: None,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Bale toss",
            range: (6.0, 20.0),
            anticipation: 0.9,
            commit: 0.25,
            release: 0.15,
            recovery: 0.9,
            cooldown: 4.0,
            pattern: Pattern::Lob {
                kind: ProjectileKind::HayBale,
                count: 1,
                scatter: 0.0,
                speed: 14.0,
                burst: 2.4,
                hazard: None,
            },
            damage: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Brace",
            range: (4.0, 25.0),
            anticipation: 0.4,
            release: 1.8,
            recovery: 0.3,
            cooldown: 7.0,
            pattern: Pattern::Guard,
            drift: 0.8,
            weight: 0.5,
            ..AttackDef::NEW
        },
    ],
    coins: 6.0,
    cost: 38.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 1),
    regions: &[RegionId::CiderHill],
    boss: false,
};
