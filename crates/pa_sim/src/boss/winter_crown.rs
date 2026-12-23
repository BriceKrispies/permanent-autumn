//! The Winter Crown: the supernatural winter that is coming for the last tree. Four phases, each adding to the frost.

use pa_world::RegionId;

use super::{BossDef, BossId, BossPhase};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

const LANCE: u8 = 0;
const SWEEP: u8 = 1;
const HOARFROST: u8 = 2;
const BLIZZARD: u8 = 3;
const POUNCE: u8 = 4;
const SHATTER: u8 = 5;
const WOLVES: u8 = 6;
const GLACIER: u8 = 7;
const APPARITION: u8 = 8;

pub static DEF: BossDef = BossDef {
    id: BossId::WinterCrown,
    region: RegionId::LastOrchard,
    title: "The Winter Crown",
    body: EnemyKind::WinterCrown,
    introduction: 3.5,
    transition: 2.4,
    phases: &[
        BossPhase {
            name: "First frost",
            from_health: 1.0,
            moves: &[LANCE, SWEEP, HOARFROST, WOLVES],
            extra_moves: &[POUNCE],
        },
        BossPhase {
            name: "Hard frost",
            from_health: 0.75,
            moves: &[LANCE, SWEEP, HOARFROST, BLIZZARD, POUNCE, WOLVES],
            extra_moves: &[GLACIER],
        },
        BossPhase {
            name: "Black ice",
            from_health: 0.5,
            moves: &[SWEEP, BLIZZARD, POUNCE, SHATTER, GLACIER],
            extra_moves: &[APPARITION],
        },
        BossPhase {
            name: "Last leaf",
            from_health: 0.25,
            moves: &[
                LANCE, POUNCE, SHATTER, GLACIER, APPARITION, WOLVES, BLIZZARD,
            ],
            extra_moves: &[HOARFROST],
        },
    ],
    coins: 80,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::WinterCrown,
    name: "The Winter Crown",
    description: "Winter given a shape: a crown of black ice on a body of drifting snow. Where it walks the grass goes white, and the last leaves fall in reverse.",
    health: 3400.0,
    damage: 20.0,
    speed: 4.4,
    turn: 2.8,
    radius: 1.5,
    height: 5.6,
    armour: 5.0,
    mass: 60.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 4.0 }],
    attacks: &[
        AttackDef {
            name: "Icicle lance",
            range: (5.0, 32.0),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 3.2,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::IceShard,
                count: 5,
                fan: 0.9,
                speed: 18.0,
                radius: 0.25,
            },
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 2.5, 1.2)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Frost sweep",
            range: (0.0, 6.0),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.2,
            recovery: 0.7,
            cooldown: 0.9,
            pattern: Pattern::Sweep {
                reach: 6.0,
                half_angle: 1.5,
            },
            flavour: Flavour::Frost,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Hoarfrost",
            range: (3.0, 25.0),
            anticipation: 1.1,
            commit: 0.3,
            release: 0.3,
            recovery: 1.0,
            cooldown: 5.5,
            pattern: Pattern::Deny {
                hazard: GroundHazard {
                    kind: FieldKind::FrostPatch,
                    radius: 2.6,
                    seconds: 6.0,
                    damage: 0.4,
                    delay: 0.8,
                    flavour: Flavour::Frost,
                    status: Some(StatusHit::new(StatusKind::Frost, 3.0, 2.0)),
                },
                count: 4,
                scatter: 6.0,
            },
            flavour: Flavour::Frost,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Blizzard",
            range: (0.0, 16.0),
            anticipation: 1.2,
            commit: 0.3,
            release: 3.2,
            recovery: 1.4,
            cooldown: 10.0,
            pattern: Pattern::Storm {
                radius: 6.0,
                pull: 3.2,
            },
            damage: 0.5,
            drift: 1.0,
            flavour: Flavour::Wind,
            weight: 0.9,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Black ice pounce",
            range: (8.0, 30.0),
            anticipation: 1.1,
            commit: 0.35,
            release: 1.0,
            recovery: 1.6,
            cooldown: 5.0,
            pattern: Pattern::Rush {
                speed: 22.0,
                width: 1.4,
            },
            damage: 1.5,
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 3.0, 1.5)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Shatter ring",
            range: (0.0, 8.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.2,
            recovery: 1.5,
            cooldown: 7.0,
            pattern: Pattern::Slam {
                radius: 3.5,
                ahead: 0.0,
                ring: Some((6.0, 20.0)),
            },
            damage: 1.3,
            flavour: Flavour::Frost,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Call the wolves",
            range: (0.0, 60.0),
            anticipation: 1.1,
            release: 0.3,
            recovery: 1.0,
            cooldown: 18.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::WinterWolf,
                count: 3,
            },
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Glacier lob",
            range: (6.0, 40.0),
            anticipation: 1.0,
            commit: 0.3,
            release: 0.3,
            recovery: 1.0,
            cooldown: 6.0,
            pattern: Pattern::Lob {
                kind: ProjectileKind::IceShard,
                count: 3,
                scatter: 6.0,
                speed: 13.0,
                burst: 2.4,
                hazard: Some(GroundHazard {
                    kind: FieldKind::FrostPatch,
                    radius: 2.0,
                    seconds: 5.0,
                    damage: 0.35,
                    delay: 0.6,
                    flavour: Flavour::Frost,
                    status: Some(StatusHit::new(StatusKind::Frost, 2.0, 1.5)),
                }),
            },
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 2.0, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Call the apparition",
            range: (0.0, 60.0),
            anticipation: 1.3,
            release: 0.4,
            recovery: 1.2,
            cooldown: 26.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::SeasonalApparition,
                count: 1,
            },
            weight: 0.5,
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
