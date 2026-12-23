//! Woodland archer: keeps well back, strafes along a line and shoots aimed arrows.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::projectile::ProjectileKind;

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::WoodlandArcher,
    name: "Woodland Archer",
    description: "Stays at the edge of the trees and loosens arrows at where you are going. It backs off from anyone who reaches it.",
    health: 50.0,
    damage: 9.0,
    speed: 5.6,
    turn: 9.0,
    radius: 0.35,
    height: 1.9,
    armour: 0.0,
    mass: 0.8,
    hover: None,
    behaviours: &[
        Behaviour::Retreat { within: 7.0 },
        Behaviour::Strafe {
            near: 7.0,
            far: 13.0,
        },
        Behaviour::Pursue { stop: 12.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Aimed shot",
            range: (6.0, 30.0),
            anticipation: 0.9,
            commit: 0.35,
            release: 0.1,
            recovery: 0.6,
            cooldown: 2.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Arrow,
                count: 1,
                fan: 0.0,
                speed: 26.0,
                radius: 0.2,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Volley",
            range: (6.0, 26.0),
            anticipation: 1.0,
            commit: 0.4,
            release: 0.15,
            recovery: 0.8,
            cooldown: 4.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Arrow,
                count: 3,
                fan: 0.5,
                speed: 22.0,
                radius: 0.2,
            },
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 3.0,
    cost: 11.0,
    weight: 0.7,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Amberwood],
    boss: false,
};
