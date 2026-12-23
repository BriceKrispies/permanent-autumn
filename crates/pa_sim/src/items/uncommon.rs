use super::{ItemDef, ItemId, Rarity, Tag};
use crate::ally::AllyKind;
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::rules::{
    Amount, Basis, BlastSpec, Condition, Effect, FieldSpec, ProjectileSpec, Rule, Spread,
    StatusSpec, Trigger,
};
use crate::stats::{Stacking, Stat, StatMod, StatOp};
use crate::status::StatusKind;

const UNCOMMON: ItemDef = ItemDef {
    rarity: Rarity::Uncommon,
    ..ItemDef::NEW
};

pub static ITEMS: &[ItemDef] = &[
    ItemDef {
        id: ItemId(100),
        name: "Swallow Feather",
        description: "Grants an additional jump in midair.",
        stacking: "+1 jump per copy (linear)",
        tags: &[Tag::Mobility],
        stats: &[StatMod::new(
            Stat::ExtraJumps,
            StatOp::Add,
            Stacking::linear(1.0, 1.0),
        )],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(101),
        name: "Horseshoe",
        description: "Every chance in your favour gets one more try.",
        stacking: "+1 try per copy (probability combination)",
        tags: &[Tag::Luck],
        stats: &[StatMod::new(
            Stat::Luck,
            StatOp::Add,
            Stacking::linear(1.0, 1.0),
        )],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(102),
        name: "Split Seed",
        description: "Projectiles have a chance to split, each split carrying 60% of the original damage.",
        stacking: "20% chance, rising toward certainty (hyperbolic); +1 split every 3 copies",
        tags: &[Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::ProjectileCreated,
            chance: Stacking::hyperbolic(0.25, 1.0),
            actions: &[Effect::SplitProjectile {
                count: Stacking::count(1.0, 1.0 / 3.0),
                damage: Stacking::flat(0.6),
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(103),
        name: "Lightning Rod",
        description: "Critical hits release lightning that leaps to 3 enemies for 80% damage. +5% critical chance.",
        stacking: "+1 enemy, +30% damage and +5% critical chance per copy (linear)",
        tags: &[Tag::Critical, Tag::Damage],
        stats: &[StatMod::new(
            Stat::CritChance,
            StatOp::Add,
            Stacking::linear(0.05, 0.05),
        )],
        rules: &[Rule {
            trigger: Trigger::Crit,
            actions: &[Effect::ChainLightning {
                targets: Stacking::count(3.0, 1.0),
                range: 10.0,
                damage: Amount::damage(Stacking::linear(0.8, 0.3)),
                coefficient: 0.5,
                status: None,
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(104),
        name: "Rotten Apple",
        description: "Defeated enemies burst for 60% damage and throw poisonous fragments.",
        stacking: "+40% damage, +0.4 m and +2 fragments per copy (linear)",
        tags: &[Tag::Area, Tag::Status],
        rules: &[Rule {
            trigger: Trigger::Kill,
            actions: &[
                Effect::Explode(BlastSpec {
                    radius: Stacking::linear(3.0, 0.4),
                    damage: Amount::damage(Stacking::linear(0.6, 0.4)),
                    flavour: Flavour::Poison,
                    coefficient: 0.5,
                    knockback: 2.0,
                    status: Some(StatusSpec {
                        kind: StatusKind::Poison,
                        seconds: Stacking::flat(4.0),
                        power: Amount::damage(Stacking::linear(0.25, 0.1)),
                    }),
                }),
                Effect::Projectiles(ProjectileSpec {
                    kind: ProjectileKind::PoisonFragment,
                    count: Stacking::count(4.0, 2.0),
                    damage: Amount::damage(Stacking::linear(0.3, 0.1)),
                    speed: 14.0,
                    gravity: 14.0,
                    flavour: Flavour::Poison,
                    coefficient: 0.3,
                    status: Some(StatusSpec {
                        kind: StatusKind::Poison,
                        seconds: Stacking::flat(4.0),
                        power: Amount::damage(Stacking::linear(0.2, 0.1)),
                    }),
                    ..ProjectileSpec::NEW
                }),
            ],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(105),
        name: "Copper Bell",
        description: "Using an ability rings out a shockwave for 120% damage within 7 m.",
        stacking: "+80% damage and +1 m per copy (linear)",
        tags: &[Tag::Ability, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::AbilityUsed,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(7.0, 1.0),
                damage: Amount::damage(Stacking::linear(1.2, 0.8)),
                flavour: Flavour::Sound,
                coefficient: 0.5,
                knockback: 7.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(106),
        name: "Thorn Crown",
        description: "Taking damage throws 8 thorns in all directions, each dealing twice what you suffered.",
        stacking: "+4 thorns and +100% of the damage per copy (linear)",
        tags: &[Tag::Defence, Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::DamageTaken,
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Thorn,
                count: Stacking::count(8.0, 4.0),
                damage: Amount::new(Basis::EventAmount, Stacking::linear(2.0, 1.0)),
                speed: 26.0,
                spread: Spread::Radial,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(107),
        name: "Cider Press",
        description: "Healing beyond full health becomes a shield worth half of it.",
        stacking: "+25% of the excess per copy (linear)",
        tags: &[Tag::Healing, Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::Healed,
            conditions: &[Condition::Overflowing],
            actions: &[Effect::Shield(Amount::new(
                Basis::EventExcess,
                Stacking::linear(0.5, 0.25),
            ))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(108),
        name: "Cracked Crock",
        description: "When your shield breaks, it bursts for 200% damage and makes enemies brittle.",
        stacking: "+150% damage and +1 m per copy (linear)",
        tags: &[Tag::Defence, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::ShieldBreak,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(6.0, 1.0),
                damage: Amount::damage(Stacking::linear(2.0, 1.5)),
                flavour: Flavour::Physical,
                coefficient: 0.5,
                knockback: 6.0,
                status: Some(StatusSpec {
                    kind: StatusKind::Brittle,
                    seconds: Stacking::flat(4.0),
                    power: Amount::flat(Stacking::ONE),
                }),
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(109),
        name: "Bread Crust",
        description: "When your shield breaks, the crust heals 5% of your maximum health.",
        stacking: "+3% of maximum health per copy (linear)",
        tags: &[Tag::Healing, Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::ShieldBreak,
            actions: &[Effect::Heal(Amount::new(
                Basis::MaxHealth,
                Stacking::linear(0.05, 0.03),
            ))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(110),
        name: "Maple Sap",
        description: "Hits on an enemy chilled with frost shatter the ice for 50% damage in 2 m.",
        stacking: "+25% damage and +0.3 m per copy (linear)",
        tags: &[Tag::Status, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Hit,
            conditions: &[Condition::TargetHas(StatusKind::Frost)],
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(2.0, 0.3),
                damage: Amount::damage(Stacking::linear(0.5, 0.25)),
                flavour: Flavour::Frost,
                coefficient: 0.4,
                knockback: 2.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(111),
        name: "Rosary of Acorns",
        description: "Every status you inflict heals you for 1 health.",
        stacking: "+0.5 health per copy (linear)",
        tags: &[Tag::Healing, Tag::Status],
        rules: &[Rule {
            trigger: Trigger::StatusApplied,
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(1.0, 0.5)))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(112),
        name: "Old Scythe",
        description: "Basic attacks have a 10% chance to swing again at half power.",
        stacking: "+5% chance and +25% power per copy (linear)",
        tags: &[Tag::Damage, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::Attack,
            chance: Stacking::linear(0.1, 0.05),
            actions: &[Effect::RepeatAttack {
                power: Stacking::linear(0.5, 0.25),
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(113),
        name: "Spindle Whorl",
        description: "Spending resource gives 8% more damage for 3 seconds.",
        stacking: "+4% damage per copy (linear)",
        tags: &[Tag::Damage, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::ResourceSpent,
            actions: &[Effect::Buff {
                stat: Stat::Damage,
                op: StatOp::Increase,
                amount: Stacking::linear(0.08, 0.04),
                seconds: Stacking::flat(3.0),
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(114),
        name: "Mistletoe Bell",
        description: "Each ability coming back ready throws a shock ring for 60% damage, 5 m across.",
        stacking: "+1 m and +20% damage per copy (linear)",
        tags: &[Tag::Ability, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::AbilityReady,
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::ShockRing,
                radius: Stacking::linear(5.0, 1.0),
                seconds: Stacking::flat(1.5),
                damage: Amount::damage(Stacking::linear(0.6, 0.2)),
                coefficient: 0.4,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(115),
        name: "Wind Fallen",
        description: "Landing scatters 6 fallen leaves in a ring, each for 25% damage.",
        stacking: "+2 leaves and +10% damage per copy (linear)",
        tags: &[Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::Landed,
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Thorn,
                count: Stacking::linear(6.0, 2.0),
                damage: Amount::damage(Stacking::linear(0.25, 0.1)),
                speed: 12.0,
                gravity: 6.0,
                flavour: Flavour::Wind,
                coefficient: 0.25,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(116),
        name: "Burrowing Mole",
        description: "Dashing grants a shield worth 8% of your maximum health.",
        stacking: "+4% of maximum health per copy (linear)",
        tags: &[Tag::Defence, Tag::Mobility],
        rules: &[Rule {
            trigger: Trigger::Dash,
            actions: &[Effect::Shield(Amount::new(
                Basis::MaxHealth,
                Stacking::linear(0.08, 0.04),
            ))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(117),
        name: "Tithe Box",
        description: "Gaining coins restores resource worth a tenth of them.",
        stacking: "+10% of the coins per copy (linear)",
        tags: &[Tag::Economy, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::CoinsGained,
            actions: &[Effect::RestoreResource(Amount::new(
                Basis::EventAmount,
                Stacking::linear(0.1, 0.1),
            ))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(118),
        name: "Kiln Ember",
        description: "One explosion in four leaves a flame patch for 3 seconds that burns for 25% damage a pulse.",
        stacking: "+10% chance and +0.5 m per copy (linear)",
        tags: &[Tag::Area, Tag::Status],
        rules: &[Rule {
            trigger: Trigger::Burst,
            chance: Stacking::linear(0.25, 0.1),
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::FlamePatch,
                radius: Stacking::linear(2.0, 0.5),
                seconds: Stacking::flat(3.0),
                damage: Amount::damage(Stacking::linear(0.25, 0.1)),
                coefficient: 0.3,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(119),
        name: "Weathervane",
        description: "Every field your items make throws a leaf ahead for 30% damage.",
        stacking: "+1 leaf per copy (linear)",
        tags: &[Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::FieldCreated,
            conditions: &[Condition::FromItem],
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Thorn,
                count: Stacking::linear(1.0, 1.0),
                damage: Amount::damage(Stacking::linear(0.3, 0.1)),
                speed: 16.0,
                flavour: Flavour::Wind,
                coefficient: 0.3,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(120),
        name: "Hive Brood",
        description: "Your projectiles that land have a 10% chance to summon a pumpkin imp for 4 seconds.",
        stacking: "+5% chance and +2 seconds per copy (linear)",
        tags: &[Tag::Summon],
        rules: &[Rule {
            trigger: Trigger::ProjectileImpact,
            chance: Stacking::linear(0.1, 0.05),
            actions: &[Effect::Summon {
                ally: AllyKind::PumpkinImp,
                count: Stacking::ONE,
                seconds: Stacking::linear(4.0, 2.0),
                damage: Amount::damage(Stacking::linear(0.5, 0.2)),
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(121),
        name: "Thistle Burr",
        description: "After each blow you take, you gain 8 armour for 4 seconds.",
        stacking: "+4 armour per copy (linear)",
        tags: &[Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::DamageTaken,
            actions: &[Effect::Buff {
                stat: Stat::Armour,
                op: StatOp::Add,
                amount: Stacking::linear(8.0, 4.0),
                seconds: Stacking::flat(4.0),
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(122),
        name: "Stone Lantern",
        description: "While above 90% health, every 6 seconds a lightning bolt leaps to 2 enemies for 80% damage.",
        stacking: "+1 target and +20% damage per copy (linear)",
        tags: &[Tag::Damage, Tag::Critical],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::HealthAbove(0.9)],
            cooldown: Stacking::flat(6.0),
            actions: &[Effect::ChainLightning {
                targets: Stacking::linear(2.0, 1.0),
                range: 9.0,
                damage: Amount::damage(Stacking::linear(0.8, 0.2)),
                coefficient: 0.4,
                status: None,
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(123),
        name: "Scarecrow Hat",
        description: "While airborne, every 2 seconds the hat throws 3 crow feathers down for 30% damage.",
        stacking: "+1 feather and +10% damage per copy (linear)",
        tags: &[Tag::Projectile, Tag::Mobility],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::Airborne],
            cooldown: Stacking::flat(2.0),
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Thorn,
                count: Stacking::linear(3.0, 1.0),
                damage: Amount::damage(Stacking::linear(0.3, 0.1)),
                speed: 10.0,
                gravity: 14.0,
                flavour: Flavour::Wind,
                coefficient: 0.3,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(124),
        name: "Hollow Gourd",
        description: "While shielded, every 4 seconds you regain 10 resource.",
        stacking: "+5 resource per copy (linear)",
        tags: &[Tag::Defence, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::Shielded],
            cooldown: Stacking::flat(4.0),
            actions: &[Effect::RestoreResource(Amount::flat(Stacking::linear(
                10.0, 5.0,
            )))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(125),
        name: "Tinder Box",
        description: "Hits on an enemy already burning call a lightning bolt to 2 more enemies within 6 m for 40% damage.",
        stacking: "+1 target and +15% damage per copy (linear)",
        tags: &[Tag::Status, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Hit,
            conditions: &[Condition::TargetHas(StatusKind::Burn)],
            actions: &[Effect::ChainLightning {
                targets: Stacking::linear(2.0, 1.0),
                range: 6.0,
                damage: Amount::damage(Stacking::linear(0.4, 0.15)),
                coefficient: 0.4,
                status: None,
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(126),
        name: "Gravedigger's Spade",
        description: "An afflicted enemy that dies leaves a rot puddle for 4 seconds that burns for 20% damage a pulse.",
        stacking: "+1 second and +0.5 m per copy (linear)",
        tags: &[Tag::Status, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Kill,
            conditions: &[Condition::TargetAfflicted],
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::RotPuddle,
                radius: Stacking::linear(3.0, 0.5),
                seconds: Stacking::linear(4.0, 1.0),
                damage: Amount::damage(Stacking::flat(0.2)),
                coefficient: 0.3,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(127),
        name: "Harvest Basket",
        description: "Pickups and coins fly to you from 3 m further away.",
        stacking: "+3 m of pickup radius per copy (linear)",
        tags: &[Tag::Economy],
        stats: &[StatMod::new(
            Stat::PickupRadius,
            StatOp::Add,
            Stacking::linear(3.0, 3.0),
        )],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(128),
        name: "Pumpkin Pie",
        description: "Healing beyond full health calls a pumpkin imp for 5 seconds, once every 4 seconds.",
        stacking: "+2 seconds and +20% damage per copy (linear)",
        tags: &[Tag::Healing, Tag::Summon],
        rules: &[Rule {
            trigger: Trigger::Healed,
            conditions: &[Condition::Overflowing],
            cooldown: Stacking::flat(4.0),
            actions: &[Effect::Summon {
                ally: AllyKind::PumpkinImp,
                count: Stacking::ONE,
                seconds: Stacking::linear(5.0, 2.0),
                damage: Amount::damage(Stacking::linear(0.8, 0.2)),
            }],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
    ItemDef {
        id: ItemId(129),
        name: "Wren's Nest",
        description: "Each kill adds a shield worth 3% of your maximum health.",
        stacking: "+2% of maximum health per copy (linear)",
        tags: &[Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::Kill,
            actions: &[Effect::Shield(Amount::new(
                Basis::MaxHealth,
                Stacking::linear(0.03, 0.02),
            ))],
            ..Rule::NEW
        }],
        ..UNCOMMON
    },
];
