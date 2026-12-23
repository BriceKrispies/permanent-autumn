//! Straw scarecrow: the steady melee threat that tries to come at you from the side.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::StrawScarecrow,
    name: "Straw Scarecrow",
    description: "Works its way around to your side, then rakes in wide sweeps. It lunges when you keep your distance.",
    health: 95.0,
    damage: 11.0,
    speed: 5.2,
    turn: 6.0,
    radius: 0.45,
    height: 2.0,
    armour: 0.0,
    mass: 1.2,
    hover: None,
    behaviours: &[
        Behaviour::Flank { radius: 4.0 },
        Behaviour::Pursue { stop: 1.8 },
    ],
    attacks: &[
        AttackDef {
            name: "Rake sweep",
            range: (0.0, 2.6),
            anticipation: 0.55,
            commit: 0.2,
            release: 0.12,
            recovery: 0.55,
            cooldown: 0.8,
            pattern: Pattern::Sweep {
                reach: 2.7,
                half_angle: 1.2,
            },
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Lunge",
            range: (3.5, 8.0),
            anticipation: 0.6,
            commit: 0.25,
            release: 0.45,
            recovery: 0.8,
            cooldown: 3.5,
            pattern: Pattern::Rush {
                speed: 15.0,
                width: 0.8,
            },
            damage: 1.2,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 2.0,
    cost: 10.0,
    weight: 1.0,
    from_stage: 0,
    group: (2, 4),
    regions: &[RegionId::CiderHill, RegionId::Bellweather],
    boss: false,
};
