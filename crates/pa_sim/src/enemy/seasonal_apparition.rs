//! Seasonal apparition: a pale herald of the turning year that calls wisps, rains icicles and gusts the ground.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::SeasonalApparition,
    name: "Seasonal Apparition",
    description: "The herald of a season that has not yet come. It calls harvest wisps to it, drops icicles from above, and gusts the ground into a whirl.",
    health: 120.0,
    damage: 10.0,
    speed: 3.6,
    turn: 4.0,
    radius: 0.5,
    height: 1.9,
    armour: 0.0,
    mass: 1.0,
    hover: Some(2.0),
    behaviours: &[Behaviour::Orbit { radius: 8.0 }],
    attacks: &[
        AttackDef {
            name: "Call the wisps",
            range: (0.0, 60.0),
            anticipation: 1.0,
            release: 0.3,
            recovery: 0.8,
            cooldown: 14.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::HarvestWisp,
                count: 2,
            },
            weight: 0.5,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Icicle rain",
            range: (4.0, 20.0),
            anticipation: 1.0,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 4.0,
            pattern: Pattern::Lob {
                kind: ProjectileKind::IceShard,
                count: 4,
                scatter: 3.5,
                speed: 12.0,
                burst: 1.4,
                hazard: None,
            },
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 1.5, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Winter gust",
            range: (0.0, 10.0),
            anticipation: 1.1,
            commit: 0.4,
            release: 1.8,
            recovery: 0.9,
            cooldown: 9.0,
            pattern: Pattern::Storm {
                radius: 3.5,
                pull: 2.5,
            },
            damage: 0.4,
            flavour: Flavour::Wind,
            weight: 0.6,
            ..AttackDef::NEW
        },
    ],
    coins: 6.0,
    cost: 26.0,
    weight: 0.4,
    from_stage: 0,
    group: (1, 1),
    regions: &[RegionId::LastOrchard],
    boss: false,
};
