//! Trophies: one from each boss, and from nowhere else.

use super::{ItemDef, ItemId, Rarity, Tag};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::rules::{
    Amount, Basis, BlastSpec, Condition, Effect, FieldSpec, ProjectileSpec, Rule, SowSpec, Spread,
    StatusSpec, Trigger,
};
use crate::stats::{Stacking, Stat, StatOp};
use crate::status::StatusKind;

const TROPHY: ItemDef = ItemDef {
    rarity: Rarity::Legendary,
    trophy: true,
    ..ItemDef::NEW
};

/// First number of a trophy.
pub(super) const BASE: u16 = 400;

/// In the order of the bosses.
pub static ITEMS: &[ItemDef] = &[
    ItemDef {
        id: ItemId(400),
        name: "Reaping Hook",
        description: "Every fifth primary attack also sweeps a wide crescent through everything ahead for 200% damage a blade.",
        stacking: "+100% damage per copy (linear), +2 blades per copy (linear)",
        tags: &[Tag::Damage, Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::Attack,
            conditions: &[Condition::FromPrimary],
            every: (5, 0),
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Crescent,
                count: Stacking::linear(5.0, 2.0),
                damage: Amount::damage(Stacking::linear(2.0, 1.0)),
                speed: 26.0,
                spread: Spread::Fan(0.2),
                pierce: Stacking::flat(99.0),
                flavour: Flavour::Physical,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..TROPHY
    },
    ItemDef {
        id: ItemId(401),
        name: "King's Baton",
        description: "Every kill sends up fireworks: a burst for 150% damage and three rockets that seek the next enemy for 100%. What they kill sends up more.",
        stacking: "+1 rocket and +75% damage per copy (linear)",
        tags: &[Tag::Area, Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::Kill,
            actions: &[
                Effect::Explode(BlastSpec {
                    radius: Stacking::flat(3.5),
                    damage: Amount::damage(Stacking::linear(1.5, 0.75)),
                    flavour: Flavour::Fire,
                    coefficient: 0.3,
                    knockback: 5.0,
                    status: None,
                }),
                Effect::Projectiles(ProjectileSpec {
                    kind: ProjectileKind::Ember,
                    count: Stacking::linear(3.0, 1.0),
                    damage: Amount::damage(Stacking::linear(1.0, 0.5)),
                    speed: 17.0,
                    homing: 7.0,
                    flavour: Flavour::Fire,
                    coefficient: 0.3,
                    ..ProjectileSpec::NEW
                }),
            ],
            ..Rule::NEW
        }],
        ..TROPHY
    },
    ItemDef {
        id: ItemId(402),
        name: "Hollow Crown",
        description: "Dodging turns you into fog for 1 second: nothing can harm you, and you move 35% faster. Once every 5 seconds.",
        stacking: "+0.4 seconds per copy (linear)",
        tags: &[Tag::Defence, Tag::Mobility],
        rules: &[Rule {
            trigger: Trigger::Dash,
            cooldown: Stacking::flat(5.0),
            actions: &[
                Effect::Fog {
                    seconds: Stacking::linear(1.0, 0.4),
                },
                Effect::Buff {
                    stat: Stat::MoveSpeed,
                    op: StatOp::More,
                    amount: Stacking::flat(1.35),
                    seconds: Stacking::linear(1.0, 0.4),
                },
            ],
            ..Rule::NEW
        }],
        ..TROPHY
    },
    ItemDef {
        id: ItemId(403),
        name: "The Fifth Season",
        description: "Each ability turns the year and does what the season asks: spring heals 6% of your health and sows a seed, summer bursts for 250% damage, autumn takes 2 seconds off your cooldowns, winter freezes the ground around you.",
        stacking: "+50% of each season's gift per copy (linear)",
        tags: &[Tag::Ability, Tag::Area, Tag::Healing],
        rules: &[
            Rule {
                trigger: Trigger::AbilityUsed,
                every: (4, 1),
                actions: &[
                    Effect::Heal(Amount::new(Basis::MaxHealth, Stacking::linear(0.06, 0.03))),
                    Effect::Sow(SowSpec {
                        count: Stacking::ONE,
                        radius: Stacking::flat(3.0),
                        damage: Amount::damage(Stacking::linear(1.0, 0.5)),
                        coefficient: 0.5,
                    }),
                ],
                ..Rule::NEW
            },
            Rule {
                trigger: Trigger::AbilityUsed,
                every: (4, 2),
                actions: &[Effect::Explode(BlastSpec {
                    radius: Stacking::flat(6.0),
                    damage: Amount::damage(Stacking::linear(2.5, 1.25)),
                    flavour: Flavour::Fire,
                    coefficient: 0.5,
                    knockback: 6.0,
                    status: Some(StatusSpec {
                        kind: StatusKind::Burn,
                        seconds: Stacking::flat(3.0),
                        power: Amount::damage(Stacking::linear(0.3, 0.15)),
                    }),
                })],
                ..Rule::NEW
            },
            Rule {
                trigger: Trigger::AbilityUsed,
                every: (4, 3),
                actions: &[Effect::ReduceCooldowns(Stacking::linear(2.0, 1.0))],
                ..Rule::NEW
            },
            Rule {
                trigger: Trigger::AbilityUsed,
                every: (4, 0),
                actions: &[Effect::Field(FieldSpec {
                    kind: FieldKind::FrostPatch,
                    radius: Stacking::flat(6.0),
                    seconds: Stacking::linear(4.0, 2.0),
                    damage: Amount::damage(Stacking::linear(0.3, 0.15)),
                    status: Some(StatusSpec {
                        kind: StatusKind::Frost,
                        seconds: Stacking::flat(2.0),
                        power: Amount::flat(Stacking::flat(1.5)),
                    }),
                    ..FieldSpec::NEW
                })],
                ..Rule::NEW
            },
        ],
        ..TROPHY
    },
    ItemDef {
        id: ItemId(404),
        name: "Winter's Heart",
        description: "Once in every region, a blow that would kill you leaves you standing at 40% health and freezes everything within 30 m.",
        stacking: "+1 time per region and +1 second of frost per copy (linear)",
        tags: &[Tag::Defence, Tag::Status],
        rules: &[Rule {
            trigger: Trigger::LethalDamage,
            uses: Some(Stacking::count(1.0, 1.0)),
            renewed: true,
            actions: &[
                Effect::Survive {
                    health: Stacking::flat(0.4),
                },
                Effect::Explode(BlastSpec {
                    radius: Stacking::flat(30.0),
                    damage: Amount::damage(Stacking::linear(1.0, 0.5)),
                    flavour: Flavour::Frost,
                    coefficient: 0.0,
                    knockback: 0.0,
                    status: Some(StatusSpec {
                        kind: StatusKind::Frost,
                        seconds: Stacking::linear(4.0, 1.0),
                        power: Amount::flat(Stacking::flat(6.0)),
                    }),
                }),
            ],
            ..Rule::NEW
        }],
        ..TROPHY
    },
];
