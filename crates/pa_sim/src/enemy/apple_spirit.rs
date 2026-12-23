//! Apple spirit: throws from afar, spoils the ground and ripens its friends.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern, ROT_PUDDLE};
use crate::events::Flavour;
use crate::projectile::ProjectileKind;

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::AppleSpirit,
    name: "Apple Spirit",
    description: "Keeps its distance and lobs rotten apples that spoil the ground. Its scent shields those around it.",
    health: 60.0,
    damage: 9.0,
    speed: 4.8,
    turn: 6.0,
    radius: 0.4,
    height: 1.4,
    armour: 0.0,
    mass: 0.8,
    hover: None,
    behaviours: &[
        Behaviour::Retreat { within: 10.0 },
        Behaviour::Strafe {
            near: 10.0,
            far: 20.0,
        },
        Behaviour::Pursue { stop: 18.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Rotten apple",
            range: (5.0, 24.0),
            anticipation: 0.6,
            commit: 0.2,
            release: 0.1,
            recovery: 0.5,
            cooldown: 1.8,
            pattern: Pattern::Lob {
                kind: ProjectileKind::RottenApple,
                count: 1,
                scatter: 0.0,
                speed: 15.0,
                burst: 1.8,
                hazard: None,
            },
            flavour: Flavour::Poison,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Spoil the ground",
            range: (4.0, 20.0),
            anticipation: 0.7,
            commit: 0.2,
            release: 0.1,
            recovery: 0.6,
            cooldown: 6.0,
            pattern: Pattern::Deny {
                hazard: ROT_PUDDLE,
                count: 3,
                scatter: 3.2,
            },
            flavour: Flavour::Poison,
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Ripening scent",
            range: (0.0, 40.0),
            anticipation: 0.8,
            release: 0.2,
            recovery: 0.6,
            cooldown: 9.0,
            pattern: Pattern::Support {
                radius: 9.0,
                share: 0.35,
            },
            weight: 0.4,
            ..AttackDef::NEW
        },
    ],
    coins: 2.0,
    cost: 13.0,
    weight: 0.7,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::CiderHill, RegionId::LastOrchard],
    boss: false,
};
