//! The Keeper of Seasons: a floating armoured guardian that turns the wind, the leaves and the frost, and its mechanical rings.

use pa_world::RegionId;

use super::{Arena, BossDef, BossId, BossPhase, Combo, Entrance, Step, WeakPoint};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::items::ItemId;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

const GALE: u8 = 0;
const LEAVES: u8 = 1;
const SIGILS: u8 = 2;
const MILL: u8 = 3;
const LANCE: u8 = 4;
const MONKS: u8 = 5;
const RINGS: u8 = 6;
const DIVE: u8 = 7;

pub static DEF: BossDef = BossDef {
    id: BossId::KeeperOfSeasons,
    region: RegionId::HighAbbey,
    title: "The Keeper of Seasons",
    body: EnemyKind::KeeperOfSeasons,
    epithet: "Warden of the turning year",
    introduction: 5.5,
    entrance: Entrance {
        from: 0.45,
        to: 0.45,
        drop: 9.0,
        hint: "The rings are turning: the year is about to begin",
    },
    transition: 2.2,
    phases: &[
        BossPhase {
            name: "Equinox",
            from_health: 1.0,
            moves: &[GALE, LEAVES, SIGILS, MILL],
            extra_moves: &[LANCE],
            plan: &[
                Combo {
                    steps: &[Step::Do(MILL), Step::Open(2.4)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(LEAVES), Step::Do(SIGILS), Step::Rest(0.8)],
                    weight: 0.8,
                },
                Combo {
                    steps: &[Step::Do(GALE), Step::Open(2.6)],
                    weight: 1.0,
                },
            ],
            arena: &[Arena::Seasons {
                ruled: 1,
                turn: 8.0,
            }],
            line: "Every season in its place.",
            hint: "One quarter belongs to a season: stand in another",
        },
        BossPhase {
            name: "Solstice",
            from_health: 0.66,
            moves: &[GALE, LEAVES, SIGILS, LANCE, MONKS],
            extra_moves: &[RINGS],
            plan: &[
                Combo {
                    steps: &[
                        Step::Do(LANCE),
                        Step::Do(LANCE),
                        Step::Do(SIGILS),
                        Step::Open(2.2),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(GALE), Step::Open(2.6)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(MONKS), Step::Do(LEAVES), Step::Rest(1.0)],
                    weight: 0.5,
                },
                Combo {
                    steps: &[Step::Do(LANCE), Step::Do(MILL), Step::Open(2.4)],
                    weight: 1.0,
                },
            ],
            arena: &[Arena::Seasons {
                ruled: 2,
                turn: 8.0,
            }],
            line: "Two seasons at once. The year runs wild.",
            hint: "Keep to the two free quarters; strike when the gale has blown out",
        },
        BossPhase {
            name: "Winter's turn",
            from_health: 0.33,
            moves: &[RINGS, MILL, DIVE, LANCE, GALE],
            extra_moves: &[MONKS],
            plan: &[
                Combo {
                    steps: &[Step::Do(DIVE), Step::Open(3.0)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(RINGS), Step::Do(MILL), Step::Open(2.4)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[
                        Step::Do(LANCE),
                        Step::Do(LANCE),
                        Step::Do(DIVE),
                        Step::Open(3.0),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(GALE), Step::Do(RINGS), Step::Open(2.4)],
                    weight: 0.8,
                },
            ],
            arena: &[Arena::Seasons {
                ruled: 3,
                turn: 9.0,
            }],
            line: "Winter's turn. Then nothing's.",
            hint: "Only one quarter is safe, and it moves on; strike after the dive",
        },
    ],
    weak_point: WeakPoint {
        name: "the axle of the rings",
        height: 0.55,
        hint: "The rings stand still and the axle shows: strike it",
    },
    unravel: 4.5,
    farewell: "The year is standing still",
    trophy: ItemId(403),
    par: 110.0,
    coins: 60,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::KeeperOfSeasons,
    name: "The Keeper of Seasons",
    description: "A guardian in lacquered plate that hangs above the cloister. It turns the wind, the falling leaves and the frost, and its brass rings turn with it.",
    health: 2250.0,
    damage: 17.0,
    speed: 3.4,
    turn: 2.6,
    radius: 1.2,
    height: 3.6,
    armour: 6.0,
    mass: 40.0,
    hover: Some(2.2),
    behaviours: &[Behaviour::Pursue { stop: 6.0 }],
    attacks: &[
        AttackDef {
            name: "Gale",
            range: (0.0, 14.0),
            anticipation: 1.1,
            commit: 0.3,
            release: 2.6,
            recovery: 1.2,
            cooldown: 8.0,
            pattern: Pattern::Storm {
                radius: 5.0,
                pull: 2.8,
            },
            damage: 0.5,
            flavour: Flavour::Wind,
            weight: 0.9,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Falling leaves",
            range: (5.0, 25.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.3,
            recovery: 1.2,
            cooldown: 8.0,
            pattern: Pattern::Sheaves {
                kind: ProjectileKind::Petal,
                sheaves: 4,
                each: 4,
                speed: 20.0,
                radius: 0.3,
            },
            flavour: Flavour::Wind,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Frost sigils",
            range: (3.0, 30.0),
            anticipation: 1.1,
            commit: 0.3,
            release: 0.3,
            recovery: 1.0,
            cooldown: 5.0,
            pattern: Pattern::Deny {
                hazard: GroundHazard {
                    kind: FieldKind::FrostPatch,
                    radius: 2.4,
                    seconds: 5.0,
                    damage: 0.35,
                    delay: 0.8,
                    flavour: Flavour::Frost,
                    status: Some(StatusHit::new(StatusKind::Frost, 3.0, 1.5)),
                },
                count: 4,
                scatter: 6.0,
            },
            flavour: Flavour::Frost,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Mill ring",
            range: (0.0, 10.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.2,
            recovery: 1.4,
            cooldown: 6.0,
            pattern: Pattern::Slam {
                radius: 3.0,
                ahead: 0.0,
                ring: Some((14.0, 20.0)),
            },
            damage: 1.2,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Hoarfrost lance",
            range: (6.0, 30.0),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 3.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::IceShard,
                count: 3,
                fan: 0.5,
                speed: 20.0,
                radius: 0.25,
            },
            flavour: Flavour::Frost,
            status: Some(StatusHit::new(StatusKind::Frost, 2.0, 1.0)),
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Call the monks",
            range: (0.0, 60.0),
            anticipation: 1.1,
            release: 0.3,
            recovery: 1.0,
            cooldown: 16.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::FrostboundMonk,
                count: 2,
            },
            weight: 0.6,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Frozen rings",
            range: (4.0, 18.0),
            anticipation: 1.2,
            commit: 0.4,
            release: 0.2,
            recovery: 1.3,
            cooldown: 7.0,
            pattern: Pattern::Slam {
                radius: 2.6,
                ahead: 4.0,
                ring: Some((14.0, 18.0)),
            },
            damage: 1.1,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Mechanical dive",
            range: (6.0, 15.0),
            anticipation: 1.1,
            commit: 0.35,
            release: 0.9,
            recovery: 1.5,
            cooldown: 6.0,
            pattern: Pattern::Rush {
                speed: 16.0,
                width: 2.0,
            },
            damage: 1.4,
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
