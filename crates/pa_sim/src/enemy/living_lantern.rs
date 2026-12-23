//! Living lantern: a floating lamp that lobs embers and leaves burning ground where they fall.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

const FLAME: GroundHazard = GroundHazard {
    kind: FieldKind::FlamePatch,
    radius: 1.6,
    seconds: 3.0,
    damage: 0.3,
    delay: 0.5,
    flavour: Flavour::Fire,
    status: None,
};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::LivingLantern,
    name: "Living Lantern",
    description: "A paper lantern with a stubborn flame. It backs off from you and lobs embers at the ground you are about to stand on.",
    health: 45.0,
    damage: 7.0,
    speed: 3.2,
    turn: 4.0,
    radius: 0.35,
    height: 1.2,
    armour: 0.0,
    mass: 0.8,
    hover: Some(1.3),
    behaviours: &[
        Behaviour::Retreat { within: 6.0 },
        Behaviour::Pursue { stop: 9.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Ember toss",
            range: (5.0, 20.0),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.2,
            recovery: 0.7,
            cooldown: 2.6,
            pattern: Pattern::Lob {
                kind: ProjectileKind::Ember,
                count: 1,
                scatter: 0.0,
                speed: 14.0,
                burst: 1.5,
                hazard: Some(FLAME),
            },
            flavour: Flavour::Fire,
            status: Some(StatusHit::new(StatusKind::Burn, 2.0, 2.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Lantern flare",
            range: (3.0, 14.0),
            anticipation: 1.0,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 6.0,
            pattern: Pattern::Deny {
                hazard: GroundHazard {
                    radius: 1.8,
                    seconds: 3.5,
                    delay: 0.6,
                    ..FLAME
                },
                count: 2,
                scatter: 2.5,
            },
            flavour: Flavour::Fire,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 3.0,
    cost: 14.0,
    weight: 0.6,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Bellweather, RegionId::Amberwood],
    boss: false,
};
