//! Animated armour: a suit of plate that advances behind a raised shield and thrusts once it is out of the front.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::AnimatedArmor,
    name: "Animated Armor",
    description: "An empty suit of plate that marches with its shield raised. It thrusts a spear past the rim once you are in reach. Its shield covers the front only; walk round to its side.",
    health: 200.0,
    damage: 14.0,
    speed: 3.6,
    turn: 4.0,
    radius: 0.5,
    height: 2.1,
    armour: 6.0,
    mass: 6.0,
    hover: None,
    behaviours: &[Behaviour::Pursue { stop: 3.0 }],
    attacks: &[
        AttackDef {
            name: "Shield advance",
            range: (2.5, 9.0),
            anticipation: 0.5,
            release: 1.5,
            recovery: 0.4,
            cooldown: 5.0,
            pattern: Pattern::Guard,
            drift: 0.6,
            weight: 0.8,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Spear thrust",
            range: (2.5, 5.0),
            anticipation: 0.8,
            commit: 0.3,
            release: 0.42,
            recovery: 0.9,
            cooldown: 2.5,
            pattern: Pattern::Rush {
                speed: 10.0,
                width: 0.6,
            },
            damage: 1.1,
            ..AttackDef::NEW
        },
    ],
    coins: 6.0,
    cost: 28.0,
    weight: 0.5,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::HighAbbey],
    boss: false,
};
