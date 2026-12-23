//! Bread golem: a slow crust-plated bruiser that proofs itself back up when it is hurt.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::BreadGolem,
    name: "Bread Golem",
    description: "Baked into a crust as hard as a millstone. It slams the ground, sweeps with floury fists and rises again on its own dough. Hit it between the proofs.",
    health: 250.0,
    damage: 16.0,
    speed: 3.0,
    turn: 2.4,
    radius: 0.9,
    height: 2.5,
    armour: 4.0,
    mass: 4.5,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 2.4 }],
    attacks: &[
        AttackDef {
            name: "Crust slam",
            range: (0.0, 3.0),
            anticipation: 1.0,
            commit: 0.35,
            release: 0.2,
            recovery: 1.1,
            cooldown: 2.4,
            pattern: Pattern::Slam {
                radius: 2.6,
                ahead: 1.4,
                ring: None,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Floury fist",
            range: (0.0, 3.0),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.2,
            recovery: 0.8,
            cooldown: 1.6,
            pattern: Pattern::Sweep {
                reach: 2.9,
                half_angle: 1.1,
            },
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Proof",
            range: (0.0, 40.0),
            anticipation: 0.8,
            release: 0.2,
            recovery: 0.7,
            cooldown: 10.0,
            pattern: Pattern::Support {
                radius: 9.0,
                share: 0.25,
            },
            weight: 0.5,
            ..AttackDef::NEW
        },
    ],
    coins: 6.0,
    cost: 30.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 1),
    regions: &[RegionId::Bellweather],
    boss: false,
};
