//! The Harvest Warden: a towering scarecrow of straw, timber and farm machinery.

use pa_world::RegionId;

use super::{BossDef, BossId, BossPhase};
use crate::enemy::{AttackDef, Behaviour, EnemyDef, EnemyKind, GroundHazard, Pattern};
use crate::events::Flavour;
use crate::field::FieldKind;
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
    introduction: 2.6,
    transition: 1.8,
    phases: &[
        BossPhase {
            name: "Reaping",
            from_health: 1.0,
            moves: &[SCYTHE, SLAM, BALES],
            extra_moves: &[CHARGE],
        },
        BossPhase {
            name: "Threshing",
            from_health: 0.66,
            moves: &[SCYTHE, SLAM, CHARGE, PUMPKINS, MUSTER],
            extra_moves: &[BLADES],
        },
        BossPhase {
            name: "Last sheaf",
            from_health: 0.33,
            moves: &[SCYTHE, SLAM, CHARGE, PUMPKINS, BLADES, THRESHER],
            extra_moves: &[MUSTER],
        },
    ],
    coins: 40,
};

pub static BODY: EnemyDef = EnemyDef {
    kind: EnemyKind::HarvestWarden,
    name: "The Harvest Warden",
    description: "It was built to keep the harvest safe. Nobody told it the harvest was over.",
    health: 2600.0,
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
                ring: Some((11.0, 22.0)),
            },
            damage: 1.3,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Furrow charge",
            range: (8.0, 30.0),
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
            range: (0.0, 40.0),
            anticipation: 0.9,
            commit: 0.3,
            release: 0.3,
            recovery: 0.8,
            cooldown: 4.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::StrawBlade,
                count: 14,
                fan: std::f32::consts::TAU,
                speed: 12.0,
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
