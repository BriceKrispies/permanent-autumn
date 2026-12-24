//! The Festival King: an enormous effigy of masks, ribbons and drums that keeps the dance going. Its masks join in.

use pa_world::RegionId;

use super::{Arena, BossDef, BossId, BossPhase, Combo, Entrance, Step, WeakPoint};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::items::ItemId;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

const LASH: u8 = 0;
const STAMP: u8 = 1;
const CONFETTI: u8 = 2;
const BANNER: u8 = 3;
const TRUMPET: u8 = 4;
const DANCERS: u8 = 5;
const FIREWORKS: u8 = 6;
const BELL: u8 = 7;

pub static DEF: BossDef = BossDef {
    id: BossId::FestivalKing,
    region: RegionId::Bellweather,
    title: "The Festival King",
    body: EnemyKind::FestivalKing,
    epithet: "Lord of the last dance",
    introduction: 5.5,
    entrance: Entrance {
        from: 0.45,
        to: 0.45,
        drop: 14.0,
        hint: "The lanterns are lighting: make room for the dance",
    },
    transition: 2.0,
    phases: &[
        BossPhase {
            name: "Parade",
            from_health: 1.0,
            moves: &[LASH, STAMP, CONFETTI],
            extra_moves: &[TRUMPET],
            plan: &[
                Combo {
                    steps: &[
                        Step::Do(LASH),
                        Step::Do(LASH),
                        Step::Do(STAMP),
                        Step::Open(2.2),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(CONFETTI), Step::Do(STAMP), Step::Open(2.2)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(LASH), Step::Rest(0.8), Step::Do(CONFETTI)],
                    weight: 0.6,
                },
            ],
            arena: &[Arena::Dance { beat: 3.2 }],
            line: "Take your places for the parade!",
            hint: "Dance: leave the lit tiles before the beat",
        },
        BossPhase {
            name: "Masquerade",
            from_health: 0.66,
            moves: &[LASH, STAMP, CONFETTI, TRUMPET, DANCERS],
            extra_moves: &[FIREWORKS],
            plan: &[
                Combo {
                    steps: &[Step::Do(TRUMPET), Step::Open(2.6)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(DANCERS), Step::Do(CONFETTI), Step::Rest(1.0)],
                    weight: 0.6,
                },
                Combo {
                    steps: &[
                        Step::Do(LASH),
                        Step::Do(STAMP),
                        Step::Do(TRUMPET),
                        Step::Open(2.6),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(CONFETTI), Step::Do(STAMP), Step::Open(2.2)],
                    weight: 0.8,
                },
            ],
            arena: &[Arena::Fireworks {
                every: 5.0,
                count: 5,
            }],
            line: "Masks on. Let the sky dance too.",
            hint: "Walk away from the rocket marks; strike after the trumpet charge",
        },
        BossPhase {
            name: "Last bell",
            from_health: 0.33,
            moves: &[LASH, STAMP, BANNER, FIREWORKS, BELL],
            extra_moves: &[TRUMPET],
            plan: &[
                Combo {
                    steps: &[Step::Do(BELL), Step::Open(3.0)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(BANNER), Step::Open(2.8)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[
                        Step::Do(LASH),
                        Step::Do(LASH),
                        Step::Do(BELL),
                        Step::Open(3.0),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(FIREWORKS), Step::Do(STAMP), Step::Open(2.2)],
                    weight: 0.8,
                },
            ],
            arena: &[
                Arena::Dance { beat: 2.8 },
                Arena::Fireworks {
                    every: 9.0,
                    count: 4,
                },
            ],
            line: "One more round, before the bell.",
            hint: "Keep to the beat and jump the bell's ring; strike when it has tolled",
        },
    ],
    weak_point: WeakPoint {
        name: "the cracked bell",
        height: 0.5,
        hint: "The bell in its ribs swings free: strike it",
    },
    unravel: 4.5,
    farewell: "The music is running down",
    trophy: ItemId(401),
    par: 100.0,
    coins: 60,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::FestivalKing,
    name: "The Festival King",
    description: "A crowned effigy of masks, ribbons and drums that has not stopped dancing since the harvest fair. Its masks come down to dance with you.",
    health: 2070.0,
    damage: 16.0,
    speed: 4.0,
    turn: 2.6,
    radius: 1.3,
    height: 4.6,
    armour: 4.0,
    mass: 40.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 3.5 }],
    attacks: &[
        AttackDef {
            name: "Ribbon lash",
            range: (0.0, 5.5),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.2,
            recovery: 0.7,
            cooldown: 0.7,
            pattern: Pattern::Sweep {
                reach: 5.5,
                half_angle: 1.3,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Drum stamp",
            range: (0.0, 12.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 0.2,
            recovery: 0.9,
            cooldown: 3.8,
            pattern: Pattern::Slam {
                radius: 3.0,
                ahead: 2.0,
                ring: Some((14.0, 17.0)),
            },
            damage: 1.2,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Confetti volley",
            range: (7.0, 40.0),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.3,
            recovery: 0.8,
            cooldown: 3.5,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Petal,
                count: 5,
                fan: 0.9,
                speed: 13.0,
                radius: 0.3,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Banner storm",
            range: (0.0, 14.0),
            anticipation: 1.1,
            commit: 0.3,
            release: 3.0,
            recovery: 1.3,
            cooldown: 9.0,
            pattern: Pattern::Storm {
                radius: 5.0,
                pull: 2.4,
            },
            damage: 0.5,
            drift: 1.1,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Trumpet charge",
            range: (8.0, 19.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 0.9,
            recovery: 1.3,
            cooldown: 5.0,
            pattern: Pattern::Rush {
                speed: 20.0,
                width: 1.6,
            },
            damage: 1.4,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Masked dancers",
            range: (0.0, 60.0),
            anticipation: 1.0,
            release: 0.3,
            recovery: 0.9,
            cooldown: 16.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::AnimatedMask,
                count: 2,
            },
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Festival fireworks",
            range: (6.0, 40.0),
            anticipation: 0.9,
            commit: 0.25,
            release: 0.3,
            recovery: 0.9,
            cooldown: 5.0,
            pattern: Pattern::Lob {
                kind: ProjectileKind::Ember,
                count: 4,
                scatter: 5.0,
                speed: 13.0,
                burst: 2.2,
                hazard: Some(GroundHazard {
                    kind: FieldKind::FlamePatch,
                    radius: 1.6,
                    seconds: 4.0,
                    damage: 0.25,
                    delay: 0.4,
                    flavour: Flavour::Fire,
                    status: None,
                }),
            },
            flavour: Flavour::Fire,
            status: Some(StatusHit::new(StatusKind::Burn, 2.0, 3.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Last bell",
            range: (0.0, 6.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.2,
            recovery: 1.4,
            cooldown: 7.0,
            pattern: Pattern::Slam {
                radius: 4.0,
                ahead: 0.0,
                ring: Some((14.0, 20.0)),
            },
            damage: 1.3,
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
