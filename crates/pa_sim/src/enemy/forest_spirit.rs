//! Forest spirit: a flying caster that circles at range, sends slow bolts and rings the clearing with leaves.

use pa_world::RegionId;

use super::{AttackDef, Behaviour, EnemyDef, EnemyKind, Pattern};
use crate::events::Flavour;
use crate::projectile::ProjectileKind;

pub static DEF: EnemyDef = EnemyDef {
    kind: EnemyKind::ForestSpirit,
    name: "Forest Spirit",
    description: "A pale shape drifting between the trunks. It circles at a distance, sends a bolt of light, and when it gathers, a ring of leaves that spreads slowly. Walk across the ring, not away from it.",
    health: 65.0,
    damage: 9.0,
    speed: 5.0,
    turn: 6.0,
    radius: 0.45,
    height: 1.3,
    armour: 0.0,
    mass: 0.8,
    hover: Some(2.2),
    behaviours: &[
        Behaviour::Retreat { within: 5.0 },
        Behaviour::Orbit { radius: 9.0 },
    ],
    attacks: &[
        AttackDef {
            name: "Spirit bolt",
            range: (4.0, 22.0),
            anticipation: 0.7,
            commit: 0.3,
            release: 0.1,
            recovery: 0.5,
            cooldown: 1.8,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Wisp,
                count: 1,
                fan: 0.0,
                speed: 17.0,
                radius: 0.25,
            },
            flavour: Flavour::Arcane,
            ..AttackDef::NEW
        },
        AttackDef {
            name: "Leaf ring",
            range: (0.0, 12.0),
            anticipation: 1.0,
            commit: 0.4,
            release: 0.2,
            recovery: 0.9,
            cooldown: 6.0,
            pattern: Pattern::Shoot {
                kind: ProjectileKind::Petal,
                count: 8,
                fan: std::f32::consts::TAU,
                speed: 6.0,
                radius: 0.3,
            },
            flavour: Flavour::Nature,
            weight: 0.7,
            ..AttackDef::NEW
        },
    ],
    coins: 4.0,
    cost: 15.0,
    weight: 0.7,
    from_stage: 0,
    group: (1, 2),
    regions: &[RegionId::Amberwood, RegionId::LastOrchard],
    boss: false,
};
