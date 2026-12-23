//! Frostbound monk: a robed ascetic that throws ice shards from range and leaves frost on the ground it marks.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::FrostboundMonk,
    name: "Frostbound Monk",
    description: "A monk in rime-stiff robes who never comes close. It throws shards of ice and marks the ground with sigils that freeze whatever stands on them.",
    health: 80.0,
    damage: 10.0,
    speed: 4.0,
    turn: 6.0,
    radius: 0.4,
    height: 1.8,
    armour: 0.0,
    mass: 0.9,
    hover: None,
    behaviours: &[
        Behaviour::Retreat { within: 6.0 },
        Behaviour::Strafe {
            near: 6.0,
            far: 12.0,
        },
        Behaviour::Pursue { stop: 11.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Ice shards",
            range: (5.0, 22.0),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.15,
            recovery: 0.7,
            cooldown: 2.2,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::IceShard,
                count: 3,
                fan: 0.4,
                speed: 18.0,
                radius: 0.2,
            },
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 2.5, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Frost sigil",
            range: (3.0, 14.0),
            anticipation: 1.0,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 6.0,
            pattern: Pattern::Deny {
                hazard: GroundHazard {
                    kind: FieldKind::FrostPatch,
                    radius: 2.2,
                    seconds: 4.0,
                    damage: 0.3,
                    delay: 0.7,
                    flavour: Flavour::Frost,
                    status: Some(StatusHit::new(StatusKind::Frost, 3.0, 1.5)),
                },
                count: 2,
                scatter: 3.0,
            },
            flavour: Flavour::Frost,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 5.0,
    cost: 20.0,
    weight: 0.6,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::HighAbbey],
    boss: false,
};
