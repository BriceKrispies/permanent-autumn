//! Festival puppet: a jerking marionette that leaps on its strings and binds its victim in place.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::FestivalPuppet,
    name: "Festival Puppet",
    description: "A marionette on strings nobody holds. It leaps at the end of them, and where they catch you, you stop.",
    health: 55.0,
    damage: 8.0,
    speed: 5.4,
    turn: 8.0,
    radius: 0.35,
    height: 1.5,
    armour: 0.0,
    mass: 0.8,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 2.0 }],
    attacks: &[
        AttackDef {
            name: "Strings",
            range: (1.5, 6.0),
            anticipation: 0.7,
            commit: 0.25,
            release: 0.5,
            recovery: 0.7,
            cooldown: 2.2,
            pattern: Pattern::Leap { radius: 1.2 },
            flavour: Flavour::Physical,
            status: Some(StatusHit::new(StatusKind::Root, 1.2, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Jig",
            range: (0.0, 2.4),
            anticipation: 0.55,
            commit: 0.2,
            release: 0.15,
            recovery: 0.6,
            cooldown: 1.0,
            pattern: Pattern::Sweep {
                reach: 2.2,
                half_angle: 2.0,
            },
            ..AttackDef::NEW
        },
    ],
    coins: 2.0,
    cost: 9.0,
    weight: 0.8,
    from_stage: 0,
    group: (2, 3),
    regions: &[RegionId::Bellweather],
    boss: false,
};
