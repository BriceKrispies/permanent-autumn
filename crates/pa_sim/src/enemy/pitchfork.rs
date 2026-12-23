//! Animated pitchfork: circles at a distance and charges in a straight line.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::Pitchfork,
    name: "Animated Pitchfork",
    description: "Circles, levels its tines and charges. Step aside and it runs itself into the nearest wall.",
    health: 70.0,
    damage: 14.0,
    speed: 6.2,
    turn: 7.0,
    radius: 0.35,
    height: 1.9,
    armour: 2.0,
    mass: 0.9,
    hover: None,
    behaviours: &[
        Behaviour::Retreat { within: 5.0 },
        Behaviour::Strafe {
            near: 5.0,
            far: 12.0,
        },
        Behaviour::Pursue { stop: 11.0 },
    ],
    attacks: &[AttackDef {
        name: "Charge",
        range: (4.0, 14.0),
        anticipation: 0.8,
        commit: 0.3,
        release: 0.8,
        recovery: 0.9,
        cooldown: 2.0,
        pattern: Pattern::Rush {
            speed: 19.0,
            width: 0.7,
        },
        status: Some(StatusHit::new(StatusKind::Bleed, 3.0, 2.0)),
        ..AttackDef::NEW
    }],
    coins: 2.0,
    cost: 12.0,
    weight: 0.8,
    from_stage: 0,
    group: (1, 3),
    regions: &[RegionId::CiderHill, RegionId::Bellweather],
    boss: false,
};
