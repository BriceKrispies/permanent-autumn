//! Thorn beast: a bramble-backed brute that bites up close, charges through the thicket and fires a fan of thorns.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::ThornBeast,
    name: "Thorn Beast",
    description: "A boar grown over with brambles. It circles at a distance, fires a fan of thorns and charges, and bites whoever it ends up beside. Sidestep the charge, and do not stay near it.",
    health: 140.0,
    damage: 15.0,
    speed: 5.6,
    turn: 4.5,
    radius: 0.8,
    height: 1.4,
    armour: 1.0,
    mass: 2.6,
    hover: None,
    behaviours: &[
        Behaviour::Strafe {
            near: 6.5,
            far: 9.0,
        },
        Behaviour::Pursue { stop: 2.5 },
    ],
    attacks: &[
        AttackDef {
            name: "Bite",
            range: (0.0, 3.2),
            anticipation: 0.6,
            commit: 0.25,
            release: 0.15,
            recovery: 0.7,
            cooldown: 1.4,
            pattern: Pattern::Sweep {
                reach: 2.4,
                half_angle: 1.0,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Thorn charge",
            range: (6.0, 12.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 0.7,
            recovery: 1.1,
            cooldown: 5.0,
            pattern: Pattern::Rush {
                speed: 16.0,
                width: 1.0,
            },
            status: Some(StatusHit::new(StatusKind::Bleed, 3.0, 2.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Thorn volley",
            range: (5.0, 18.0),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 6.5,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Thorn,
                count: 5,
                fan: 1.0,
                speed: 13.0,
                radius: 0.2,
            },
            flavour: Flavour::Nature,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 5.0,
    cost: 24.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Amberwood],
    boss: false,
};
