//! The Hollow Stag: a supernatural deer whose antlers carry a canopy. It roots the forest floor and sheds spores.

use pa_world::RegionId;

use super::{Arena, BossDef, BossId, BossPhase, Combo, Entrance, Step, WeakPoint};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::items::ItemId;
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
    epithet: "What the forest forgot",
    introduction: 6.0,
    entrance: Entrance {
        from: 0.95,
        to: 0.5,
        drop: 0.0,
        hint: "The forest has gone silent: something walks in the fog",
    },
    transition: 2.2,
    phases: &[
        BossPhase {
            name: "Browsing",
            from_health: 1.0,
            moves: &[SWEEP, STAMP, SHARDS, CHARGE],
            extra_moves: &[CANOPY],
            plan: &[
                Combo {
                    steps: &[Step::Do(CHARGE), Step::Open(2.6)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(SWEEP), Step::Do(STAMP), Step::Open(2.0)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(SHARDS), Step::Do(CHARGE), Step::Open(2.6)],
                    weight: 1.0,
                },
            ],
            arena: &[Arena::Mist { every: 9.0 }],
            line: "The fog walks with it.",
            hint: "Keep out of the drifting mist; strike when it has charged past",
        },
        BossPhase {
            name: "Spore canopy",
            from_health: 0.66,
            moves: &[SWEEP, STAMP, CANOPY, ROOTS, CHARGE],
            extra_moves: &[WHIRL],
            plan: &[
                Combo {
                    steps: &[Step::Do(CANOPY), Step::Do(SWEEP), Step::Open(2.2)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[
                        Step::Do(SWEEP),
                        Step::Do(SWEEP),
                        Step::Do(STAMP),
                        Step::Open(2.2),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(ROOTS), Step::Rest(1.2)],
                    weight: 0.5,
                },
                Combo {
                    steps: &[Step::Do(CHARGE), Step::Open(2.6)],
                    weight: 1.2,
                },
            ],
            arena: &[Arena::Dark {
                pools: 3,
                radius: 5.0,
                stay: 11.0,
            }],
            line: "The light goes out of the wood.",
            hint: "Stay in the pools of light and watch for its eyes",
        },
        BossPhase {
            name: "Hollow",
            from_health: 0.33,
            moves: &[SWEEP, CANOPY, WHIRL, RING, CHARGE],
            extra_moves: &[SHARDS],
            plan: &[
                Combo {
                    steps: &[Step::Do(WHIRL), Step::Open(3.0)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(RING), Step::Do(CHARGE), Step::Open(2.8)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[
                        Step::Do(SWEEP),
                        Step::Do(SWEEP),
                        Step::Do(CHARGE),
                        Step::Open(2.8),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(CANOPY), Step::Do(RING), Step::Open(2.2)],
                    weight: 0.8,
                },
            ],
            arena: &[
                Arena::Dark {
                    pools: 2,
                    radius: 4.4,
                    stay: 9.0,
                },
                Arena::Mist { every: 13.0 },
            ],
            line: "Only its hunger is left.",
            hint: "Follow the light; strike when its whirl has blown out",
        },
    ],
    weak_point: WeakPoint {
        name: "the hollow in its chest",
        height: 0.6,
        hint: "Its hollow chest lies open: strike it",
    },
    unravel: 5.0,
    farewell: "The forest is letting go",
    trophy: ItemId(402),
    par: 110.0,
    coins: 60,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::HollowStag,
    name: "The Hollow Stag",
    description: "A stag as tall as a barn, with antlers that hold a miniature autumn canopy. Its hollow chest is full of the forest's rot and its spores drift for a long while.",
    health: 2160.0,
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
            range: (8.0, 23.0),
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
            range: (5.0, 24.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.3,
            recovery: 1.1,
            cooldown: 9.0,
            pattern: Pattern::Sheaves {
                kind: ProjectileKind::Petal,
                sheaves: 4,
                each: 4,
                speed: 20.0,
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
