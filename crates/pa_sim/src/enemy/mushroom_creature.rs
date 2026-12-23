//! Mushroom creature: sits as still as a stump until you pass, then sows spore clouds on the ground around you.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::MushroomCreature,
    name: "Mushroom Creature",
    description: "A toadstool the height of a child, sitting in the moss. Walk past it at a distance; come close and it sows spores that linger on the ground.",
    health: 95.0,
    damage: 8.0,
    speed: 2.6,
    turn: 3.0,
    radius: 0.6,
    height: 1.2,
    armour: 2.0,
    mass: 2.5,
    hover: None,
    behaviours: &[
        Behaviour::Ambush {
            wake: 6.0,
            patience: 20.0,
        },
        Behaviour::Pursue { stop: 2.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Spore puff",
            range: (3.0, 12.0),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 5.0,
            pattern: Pattern::Deny {
                hazard: GroundHazard {
                    kind: FieldKind::SporeCloud,
                    radius: 2.4,
                    seconds: 5.0,
                    damage: 0.3,
                    delay: 0.6,
                    flavour: Flavour::Poison,
                    status: Some(StatusHit::new(StatusKind::Poison, 3.0, 1.0)),
                },
                count: 3,
                scatter: 3.5,
            },
            flavour: Flavour::Poison,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Cap bash",
            range: (0.0, 2.6),
            anticipation: 0.7,
            commit: 0.25,
            release: 0.15,
            recovery: 0.8,
            cooldown: 1.6,
            pattern: Pattern::Sweep {
                reach: 2.0,
                half_angle: 1.6,
            },
            ..AttackDef::NEW
        },
    ],
    coins: 4.0,
    cost: 16.0,
    weight: 0.6,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Amberwood],
    boss: false,
};
