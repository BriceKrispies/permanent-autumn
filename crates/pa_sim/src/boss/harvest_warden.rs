//! The Harvest Warden: a towering scarecrow of straw, timber and farm machinery.

use pa_world::RegionId;

use super::{Arena, BossDef, BossId, BossPhase, Combo, Entrance, Step, WeakPoint};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::items::ItemId;
use crate::projectile::ProjectileKind;
use crate::status::{StatusHit, StatusKind};

const SCYTHE: u8 = 0;
const SLAM: u8 = 1;
const CHARGE: u8 = 2;
const BALES: u8 = 3;
const PUMPKINS: u8 = 4;
const BLADES: u8 = 5;
const THRESHER: u8 = 6;
const MUSTER: u8 = 7;

pub static DEF: BossDef = BossDef {
    id: BossId::HarvestWarden,
    region: RegionId::CiderHill,
    title: "The Harvest Warden",
    body: EnemyKind::HarvestWarden,
    epithet: "It keeps what was sown",
    introduction: 5.0,
    entrance: Entrance {
        from: 0.8,
        to: 0.5,
        drop: 0.0,
        hint: "The harvest wagon stirs: keep back",
    },
    transition: 2.0,
    phases: &[
        BossPhase {
            name: "Reaping",
            from_health: 1.0,
            moves: &[SCYTHE, SLAM, BALES],
            extra_moves: &[CHARGE],
            plan: &[
                Combo {
                    steps: &[
                        Step::Do(SCYTHE),
                        Step::Do(SCYTHE),
                        Step::Do(SLAM),
                        Step::Open(2.2),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(BALES), Step::Do(SLAM), Step::Open(2.2)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(SCYTHE), Step::Rest(0.8), Step::Do(SCYTHE)],
                    weight: 0.6,
                },
            ],
            arena: &[Arena::Rows {
                every: 9.0,
                burning: false,
            }],
            line: "The field is not yet cut.",
            hint: "Step out of the marked rows; strike when its slam leaves it spent",
        },
        BossPhase {
            name: "Threshing",
            from_health: 0.66,
            moves: &[SCYTHE, SLAM, CHARGE, PUMPKINS, MUSTER],
            extra_moves: &[BLADES],
            plan: &[
                Combo {
                    steps: &[Step::Do(CHARGE), Step::Open(2.6)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[Step::Do(PUMPKINS), Step::Do(CHARGE), Step::Open(2.6)],
                    weight: 1.0,
                },
                Combo {
                    steps: &[
                        Step::Do(SCYTHE),
                        Step::Do(SCYTHE),
                        Step::Do(SLAM),
                        Step::Open(2.2),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[Step::Do(MUSTER), Step::Do(BALES), Step::Rest(1.0)],
                    weight: 0.5,
                },
            ],
            arena: &[Arena::Bales { every: 7.0 }],
            line: "Bring in the bales. All of them.",
            hint: "Stand between the lanes; strike after its charge",
        },
        BossPhase {
            name: "Last sheaf",
            from_health: 0.33,
            moves: &[SCYTHE, SLAM, CHARGE, PUMPKINS, BLADES, THRESHER],
            extra_moves: &[MUSTER],
            plan: &[
                Combo {
                    steps: &[Step::Do(THRESHER), Step::Open(3.0)],
                    weight: 1.2,
                },
                Combo {
                    steps: &[
                        Step::Do(SCYTHE),
                        Step::Do(SCYTHE),
                        Step::Do(CHARGE),
                        Step::Open(2.6),
                    ],
                    weight: 1.0,
                },
                Combo {
                    steps: &[
                        Step::Do(PUMPKINS),
                        Step::Do(BLADES),
                        Step::Do(SLAM),
                        Step::Open(2.4),
                    ],
                    weight: 1.0,
                },
            ],
            arena: &[
                Arena::Rows {
                    every: 8.0,
                    burning: true,
                },
                Arena::Bales { every: 11.0 },
            ],
            line: "One sheaf is left, and it burns.",
            hint: "Keep off the burning rows; strike when its storm has blown out",
        },
    ],
    weak_point: WeakPoint {
        name: "the heart of the last sheaf",
        height: 0.62,
        hint: "The heart of straw lies bare: strike it",
    },
    unravel: 4.0,
    farewell: "The straw is coming loose",
    trophy: ItemId(400),
    par: 90.0,
    coins: 60,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::HarvestWarden,
    name: "The Harvest Warden",
    description: "It was built to keep the harvest safe. Nobody told it the harvest was over.",
    health: 2340.0,
    damage: 18.0,
    speed: 4.6,
    turn: 2.8,
    radius: 1.4,
    height: 5.0,
    armour: 4.0,
    mass: 40.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 3.5 }],
    attacks: &[
        AttackDef {
            name: "Scythe sweep",
            range: (0.0, 6.0),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.2,
            recovery: 0.7,
            cooldown: 0.6,
            pattern: Pattern::Sweep {
                reach: 6.0,
                half_angle: 1.4,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Ground slam",
            range: (0.0, 14.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 0.2,
            recovery: 0.9,
            cooldown: 3.5,
            pattern: Pattern::Slam {
                radius: 3.5,
                ahead: 2.0,
                ring: Some((14.0, 22.0)),
            },
            damage: 1.3,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Furrow charge",
            range: (8.0, 22.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 1.0,
            recovery: 1.2,
            cooldown: 5.0,
            pattern: Pattern::Rush {
                speed: 21.0,
                width: 1.7,
            },
            damage: 1.5,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Rolling bales",
            range: (7.0, 40.0),
            anticipation: 0.8,
            commit: 0.25,
            release: 0.3,
            recovery: 0.8,
            cooldown: 3.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::HayBale,
                count: 3,
                fan: 0.7,
                speed: 14.0,
                radius: 0.7,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Pumpkin mortar",
            range: (6.0, 40.0),
            anticipation: 0.9,
            commit: 0.25,
            release: 0.3,
            recovery: 0.9,
            cooldown: 5.0,
            pattern: Pattern::Lob {
                kind: ProjectileKind::PumpkinBomb,
                count: 6,
                scatter: 6.0,
                speed: 13.0,
                burst: 2.3,
                hazard: Some(GroundHazard {
                    kind: FieldKind::FlamePatch,
                    radius: 1.8,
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
            name: "Blade fan",
            range: (5.0, 40.0),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.3,
            recovery: 0.8,
            cooldown: 4.0,
            pattern: Pattern::Sheaves {
                kind: ProjectileKind::StrawBlade,
                sheaves: 4,
                each: 4,
                speed: 22.0,
                radius: 0.25,
            },
            damage: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Threshing storm",
            range: (0.0, 16.0),
            anticipation: 1.1,
            commit: 0.3,
            release: 3.0,
            recovery: 1.4,
            cooldown: 9.0,
            pattern: Pattern::Storm {
                radius: 5.0,
                pull: 2.6,
            },
            damage: 0.5,
            drift: 1.15,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Muster the field",
            range: (0.0, 60.0),
            anticipation: 1.0,
            release: 0.3,
            recovery: 0.8,
            cooldown: 16.0,
            pattern: Pattern::Summon {
                kind: EnemyKind::StrawScarecrow,
                count: 3,
            },
            weight: 0.6,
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
