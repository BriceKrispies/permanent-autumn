use super::{ItemDef, ItemId, Rarity, Tag};
use crate::ally::AllyKind;
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::rules::{
    Amount, Basis, BlastSpec, Condition, Effect, FieldSpec, ProjectileSpec, RipenSpec, Rule,
    SowSpec, StatusSpec, Trigger,
};
use crate::stats::{Stacking, Stat, StatMod, StatOp};
use crate::status::StatusKind;

const RARE: ItemDef = ItemDef {
    rarity: Rarity::Rare,
    ..ItemDef::NEW
};

pub static ITEMS: &[ItemDef] = &[
    ItemDef {
        id: ItemId(200),
        name: "Pumpkin Lantern",
        description: "Defeated enemies have a chance to rise as a Pumpkin Imp that fights for you for 12 seconds.",
        stacking: "20% chance, rising toward certainty (hyperbolic); +4 seconds and +40% damage per copy (linear)",
        tags: &[Tag::Summon],
        rules: &[Rule {
            trigger: Trigger::Kill,
            chance: Stacking::hyperbolic(0.25, 1.0),
            actions: &[Effect::Summon {
                ally: AllyKind::PumpkinImp,
                count: Stacking::ONE,
                seconds: Stacking::linear(12.0, 4.0),
                damage: Amount::damage(Stacking::linear(1.0, 0.4)),
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(201),
        name: "Glass Orchard",
        description: "Doubles damage and halves maximum health.",
        stacking: "+100% damage per copy (linear); health halves again per copy (exponential)",
        tags: &[Tag::Damage],
        stats: &[
            StatMod::new(Stat::Damage, StatOp::More, Stacking::linear(2.0, 1.0)),
            StatMod::new(
                Stat::MaxHealth,
                StatOp::More,
                Stacking::exponential(0.5, 0.5),
            ),
        ],
        ..RARE
    },
    ItemDef {
        id: ItemId(202),
        name: "Autumn Gale",
        description: "Dashing sends out a vortex that carries your projectiles and cuts enemies for 30% damage.",
        stacking: "+15% damage, +0.5 m and +0.5 seconds per copy (linear)",
        tags: &[Tag::Mobility, Tag::Projectile, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Dash,
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::Vortex,
                radius: Stacking::linear(3.2, 0.5),
                seconds: Stacking::linear(3.0, 0.5),
                pulse: 0.25,
                damage: Amount::damage(Stacking::linear(0.3, 0.15)),
                speed: 9.0,
                pull: 5.0,
                carries_projectiles: true,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(203),
        name: "Wild Yeast",
        description: "Status effects spread to 2 enemies within 5 m.",
        stacking: "+1 enemy and +1.5 m per copy (linear)",
        tags: &[Tag::Status],
        rules: &[Rule {
            trigger: Trigger::StatusApplied,
            chance: Stacking::flat(4.0),
            cooldown: Stacking::flat(0.2),
            actions: &[Effect::SpreadStatus {
                radius: Stacking::linear(5.0, 1.5),
                targets: Stacking::count(2.0, 1.0),
                duration: 0.8,
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(204),
        name: "Clockwork Sparrow",
        description: "Every 2.5 seconds, repeats your last basic attack.",
        stacking: "15% less waiting per copy (exponential); +25% damage per copy (linear)",
        tags: &[Tag::Damage, Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::exponential(2.5, 0.85),
            actions: &[Effect::RepeatAttack {
                power: Stacking::linear(1.0, 0.25),
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(205),
        name: "Harvest Scissors",
        description: "Defeating an enemy with a critical hit takes 1 second off every ability cooldown.",
        stacking: "+0.5 seconds per copy (linear)",
        tags: &[Tag::Critical, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::Kill,
            conditions: &[Condition::WasCritical],
            actions: &[Effect::ReduceCooldowns(Stacking::linear(1.0, 0.5))],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(206),
        name: "Sowing Bell",
        description: "Hits have a 10% chance to sow a seed on the enemy struck. Each seed that plants rings a bell that ripens the seeds within 3 m: they burst 1.5 seconds later for 80% damage.",
        stacking: "+0.5 m and +40% damage per copy (linear)",
        tags: &[Tag::Projectile, Tag::Area],
        rules: &[
            Rule {
                trigger: Trigger::Hit,
                chance: Stacking::flat(0.1),
                actions: &[Effect::Sow(SowSpec {
                    count: Stacking::ONE,
                    radius: Stacking::flat(1.0),
                    damage: Amount::NONE,
                    coefficient: 0.4,
                })],
                ..Rule::NEW
            },
            Rule {
                trigger: Trigger::ProjectilePlanted,
                actions: &[Effect::Ripen(RipenSpec {
                    radius: Stacking::linear(3.0, 0.5),
                    delay: 1.5,
                    damage: Amount::damage(Stacking::linear(0.8, 0.4)),
                    coefficient: 0.4,
                })],
                ..Rule::NEW
            },
        ],
        ..RARE
    },
    ItemDef {
        id: ItemId(207),
        name: "Tithe of the Fallen",
        description: "Defeating a boss heals a quarter of your maximum health and pays 60 coins.",
        stacking: "+5% of maximum health and +30 coins per copy (linear)",
        tags: &[Tag::Economy, Tag::Healing],
        rules: &[Rule {
            trigger: Trigger::Kill,
            conditions: &[Condition::TargetBoss],
            actions: &[
                Effect::Heal(Amount::new(Basis::MaxHealth, Stacking::linear(0.25, 0.05))),
                Effect::Coins(Amount::flat(Stacking::linear(60.0, 30.0))),
            ],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(208),
        name: "Last Ember",
        description: "A burning enemy that dies bursts into flame for 60% damage in 3 m and sets the crowd alight for 3 seconds.",
        stacking: "+0.4 m and +30% damage per copy (linear)",
        tags: &[Tag::Status, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Kill,
            conditions: &[Condition::TargetHas(StatusKind::Burn)],
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(3.0, 0.4),
                damage: Amount::damage(Stacking::linear(0.6, 0.3)),
                flavour: Flavour::Fire,
                coefficient: 0.5,
                knockback: 2.0,
                status: Some(StatusSpec {
                    kind: StatusKind::Burn,
                    seconds: Stacking::flat(3.0),
                    power: Amount::damage(Stacking::linear(0.15, 0.05)),
                }),
            })],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(209),
        name: "Mother Vine",
        description: "Blows your allies land heal you for 1 health.",
        stacking: "+1 health per copy (linear)",
        tags: &[Tag::Healing, Tag::Summon],
        rules: &[Rule {
            trigger: Trigger::Hit,
            conditions: &[Condition::FromAlly],
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(1.0, 1.0)))],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(210),
        name: "Corn Maiden",
        description: "Each shield you gain has a 20% chance to call a pumpkin imp for 5 seconds.",
        stacking: "20% chance, rising toward certainty (hyperbolic); +2 seconds and +20% damage per copy (linear)",
        tags: &[Tag::Summon, Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::ShieldGained,
            chance: Stacking::hyperbolic(0.25, 1.0),
            actions: &[Effect::Summon {
                ally: AllyKind::PumpkinImp,
                count: Stacking::ONE,
                seconds: Stacking::linear(5.0, 2.0),
                damage: Amount::damage(Stacking::linear(0.6, 0.2)),
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(211),
        name: "Sower's Hand",
        description: "Hits have a 5% chance to sow a seed on the enemy struck. Each seed that plants throws three thorns out in a ring for 40% damage.",
        stacking: "+1 thorn and +15% damage per copy (linear)",
        tags: &[Tag::Projectile, Tag::Damage],
        rules: &[
            Rule {
                trigger: Trigger::Hit,
                chance: Stacking::flat(0.05),
                actions: &[Effect::Sow(SowSpec {
                    count: Stacking::ONE,
                    radius: Stacking::flat(1.0),
                    damage: Amount::NONE,
                    coefficient: 0.3,
                })],
                ..Rule::NEW
            },
            Rule {
                trigger: Trigger::ProjectilePlanted,
                actions: &[Effect::Projectiles(ProjectileSpec {
                    kind: ProjectileKind::Thorn,
                    count: Stacking::linear(3.0, 1.0),
                    damage: Amount::damage(Stacking::linear(0.4, 0.15)),
                    speed: 18.0,
                    flavour: Flavour::Nature,
                    coefficient: 0.3,
                    ..ProjectileSpec::NEW
                })],
                ..Rule::NEW
            },
        ],
        ..RARE
    },
    ItemDef {
        id: ItemId(212),
        name: "Storm Crow",
        description: "Landing from a fall sends lightning to the 3 nearest enemies within 8 m, for 60% damage each.",
        stacking: "+1 target and +30% damage per copy (linear)",
        tags: &[Tag::Damage, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Landed,
            actions: &[Effect::ChainLightning {
                targets: Stacking::linear(3.0, 1.0),
                range: 8.0,
                damage: Amount::damage(Stacking::linear(0.6, 0.3)),
                coefficient: 0.4,
                status: None,
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(213),
        name: "Brass Lantern",
        description: "Every purchase lights a brass lantern that gives 2 luck for 30 seconds.",
        stacking: "+1 luck and +10 seconds per copy (linear)",
        tags: &[Tag::Economy, Tag::Luck],
        rules: &[Rule {
            trigger: Trigger::CoinsSpent,
            actions: &[Effect::Buff {
                stat: Stat::Luck,
                op: StatOp::Add,
                amount: Stacking::linear(2.0, 1.0),
                seconds: Stacking::linear(30.0, 10.0),
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(214),
        name: "Threshing Flail",
        description: "Critical hits drop a thresher storm for 2 seconds that batters foes for 40% damage in 2.5 m.",
        stacking: "+0.4 m and +20% damage per copy (linear)",
        tags: &[Tag::Critical, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Crit,
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::ThresherStorm,
                radius: Stacking::linear(2.5, 0.4),
                seconds: Stacking::flat(2.0),
                damage: Amount::damage(Stacking::linear(0.4, 0.2)),
                coefficient: 0.3,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(215),
        name: "Scarecrow King",
        description: "Using an ability has a 30% chance to call a pumpkin imp for 8 seconds.",
        stacking: "+10% chance, +4 seconds and +50% damage per copy (linear)",
        tags: &[Tag::Summon, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::AbilityUsed,
            chance: Stacking::linear(0.3, 0.1),
            actions: &[Effect::Summon {
                ally: AllyKind::PumpkinImp,
                count: Stacking::ONE,
                seconds: Stacking::linear(8.0, 4.0),
                damage: Amount::damage(Stacking::linear(1.0, 0.5)),
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(216),
        name: "Pruning Shears",
        description: "Hits on elites and bosses heal you for 1 health and restore 2 resource.",
        stacking: "+0.5 health and +1 resource per copy (linear)",
        tags: &[Tag::Healing, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::Hit,
            conditions: &[Condition::TargetElite],
            actions: &[
                Effect::Heal(Amount::flat(Stacking::linear(1.0, 0.5))),
                Effect::RestoreResource(Amount::flat(Stacking::linear(2.0, 1.0))),
            ],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(217),
        name: "Shrike's Spur",
        description: "Dashing lashes the 2 nearest enemies within 12 m with lightning for 50% damage.",
        stacking: "+1 target and +25% damage per copy (linear)",
        tags: &[Tag::Mobility, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Dash,
            actions: &[Effect::ChainLightning {
                targets: Stacking::linear(2.0, 1.0),
                range: 12.0,
                damage: Amount::damage(Stacking::linear(0.5, 0.25)),
                coefficient: 0.4,
                status: None,
            }],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(218),
        name: "Cornucopia",
        description: "Taking an item pays 20 coins from the horn.",
        stacking: "+10 coins per copy (linear)",
        tags: &[Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::ItemGained,
            actions: &[Effect::Coins(Amount::flat(Stacking::linear(20.0, 10.0)))],
            ..Rule::NEW
        }],
        ..RARE
    },
    ItemDef {
        id: ItemId(219),
        name: "Wicker Man",
        description: "An elite that dies goes up in a bonfire: 120% damage in 5 m.",
        stacking: "+0.5 m and +60% damage per copy (linear)",
        tags: &[Tag::Area, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Kill,
            conditions: &[Condition::TargetElite],
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(5.0, 0.5),
                damage: Amount::damage(Stacking::linear(1.2, 0.6)),
                flavour: Flavour::Fire,
                coefficient: 0.6,
                knockback: 6.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..RARE
    },
];
