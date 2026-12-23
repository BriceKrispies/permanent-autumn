//! Animated mask: a floating face that keeps its distance, calls puppets and sprays petals.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::projectile::ProjectileKind;

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::AnimatedMask,
    name: "Animated Mask",
    description: "A festival face that hangs in the air and laughs at a distance. It calls its puppets to dance, then throws petals while they do.",
    health: 48.0,
    damage: 7.0,
    speed: 4.0,
    turn: 5.0,
    radius: 0.4,
    height: 1.4,
    armour: 0.0,
    mass: 0.7,
    hover: Some(1.6),
    behaviours: &[
        Behaviour::Retreat { within: 6.0 },
        Behaviour::Strafe {
            near: 6.0,
            far: 12.0,
        },
        Behaviour::Pursue { stop: 10.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Call the troupe",
            range: (0.0, 60.0),
            anticipation: 1.0,
            release: 0.3,
            recovery: 0.8,
            cooldown: 14.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::FestivalPuppet,
                count: 2,
            },
            weight: 0.5,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Petal flurry",
            range: (4.0, 16.0),
            anticipation: 0.9,
            commit: 0.35,
            release: 0.2,
            recovery: 0.7,
            cooldown: 3.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Petal,
                count: 3,
                fan: 0.6,
                speed: 11.0,
                radius: 0.3,
            },
            flavour: Flavour::Nature,
            ..AttackDef::NEW
        },
    ],
    coins: 3.0,
    cost: 11.0,
    weight: 0.6,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Bellweather],
    boss: false,
};
