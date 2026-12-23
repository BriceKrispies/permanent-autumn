//! The Hollow Stag: a supernatural deer whose antlers carry a canopy. It roots the forest floor and sheds spores.

use pa_world::RegionId;

use super::{BossDef, BossId, BossPhase};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

const SWEEP: u8 = 0;
const STAMP: u8 = 1;
const SHARDS: u8 = 2;
const CHARGE: u8 = 3;
const CANOPY: u8 = 4;
const ROOTS: u8 = 5;
const WHIRL: u8 = 6;
const RING: u8 = 7;

pub static DEF: BossDef = BossDef {
    id: BossId::HollowStag,
    region: RegionId::Amberwood,
    title: "The Hollow Stag",
    body: EnemyKind::HollowStag,
    introduction: 3.0,
    transition: 2.0,
    phases: &[
        BossPhase {
            name: "Browsing",
            from_health: 1.0,
            moves: &[SWEEP, STAMP, SHARDS, CHARGE],
            extra_moves: &[CANOPY],
        },
        BossPhase {
            name: "Spore canopy",
            from_health: 0.66,
            moves: &[SWEEP, STAMP, CANOPY, ROOTS, CHARGE],
            extra_moves: &[WHIRL],
        },
        BossPhase {
            name: "Hollow",
            from_health: 0.33,
            moves: &[SWEEP, CANOPY, WHIRL, RING, CHARGE],
            extra_moves: &[SHARDS],
        },
    ],
    coins: 40,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::HollowStag,
    name: "The Hollow Stag",
    description: "A stag as tall as a barn, with antlers that hold a miniature autumn canopy. Its hollow chest is full of the forest's rot and its spores drift for a long while.",
    health: 2400.0,
    damage: 17.0,
    speed: 5.2,
    turn: 2.4,
    radius: 1.2,
    height: 4.2,
    armour: 3.0,
    mass: 40.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 4.0 }],
    attacks: &[
        AttackDef {
            name: "Antler sweep",
            range: (0.0, 5.8),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.2,
            recovery: 0.8,
            cooldown: 0.8,
            pattern: Pattern::Sweep {
                reach: 5.8,
                half_angle: 1.6,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Hoof stamp",
            range: (0.0, 4.5),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.2,
            recovery: 1.0,
            cooldown: 2.6,
            pattern: Pattern::Slam {
                radius: 2.8,
                ahead: 1.6,
                ring: None,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Antler shards",
            range: (5.0, 30.0),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.25,
            recovery: 0.8,
            cooldown: 3.8,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Thorn,
                count: 7,
                fan: 1.1,
                speed: 14.0,
                radius: 0.25,
            },
            flavour: Flavour::Nature,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Antlered charge",
            range: (8.0, 30.0),
            anticipation: 1.1,
            commit: 0.35,
            release: 1.0,
            recovery: 1.8,
            cooldown: 5.5,
            pattern: Pattern::Rush {
                speed: 22.0,
                width: 1.4,
            },
            damage: 1.5,
            status: Some(StatusHit::new(StatusKind::Bleed, 3.0, 2.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Spore canopy",
            range: (4.0, 30.0),
            anticipation: 1.2,
            commit: 0.35,
            release: 0.3,
            recovery: 1.0,
            cooldown: 7.0,
            pattern: Pattern::Deny {
                hazard: GroundHazard {
                    kind: FieldKind::SporeCloud,
                    radius: 2.6,
                    seconds: 6.0,
                    damage: 0.35,
                    delay: 0.8,
                    flavour: Flavour::Poison,
                    status: Some(StatusHit::new(StatusKind::Poison, 3.0, 1.2)),
                },
                count: 5,
                scatter: 7.0,
            },
            flavour: Flavour::Poison,
            weight: 0.9,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Call the roots",
            range: (0.0, 60.0),
            anticipation: 1.1,
            release: 0.3,
            recovery: 0.9,
            cooldown: 16.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::RootStrangler,
                count: 2,
            },
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Pollen whirl",
            range: (0.0, 16.0),
            anticipation: 1.1,
            commit: 0.3,
            release: 3.0,
            recovery: 1.4,
            cooldown: 9.0,
            pattern: Pattern::Storm {
                radius: 5.5,
                pull: 3.0,
            },
            damage: 0.5,
            drift: 1.1,
            flavour: Flavour::Nature,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Leaf ring",
            range: (0.0, 20.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.3,
            recovery: 1.1,
            cooldown: 9.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Petal,
                count: 12,
                fan: std::f32::consts::TAU,
                speed: 7.0,
                radius: 0.3,
            },
            flavour: Flavour::Nature,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 0.0,
    cost: 0.0,
    weight: 0.0,
    from_stage: 0,
    group: (1, 1),
    regions: &[],
    boss: true,
};
