use super::{ItemDef, ItemId, Rarity, Tag};
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::projectile::ProjectileKind;
use crate::rules::{
    Amount, Basis, BlastSpec, Condition, Effect, FieldSpec, ProjectileSpec, Rule, SowSpec, Spread,
    StatusSpec, Trigger,
};
use crate::stats::{Stacking, Stat, StatMod, StatOp};
use crate::status::StatusKind;

const COMMON: ItemDef = ItemDef {
    rarity: Rarity::Common,
    ..ItemDef::NEW
};

pub static ITEMS: &[ItemDef] = &[
    ItemDef {
        id: ItemId(0),
        name: "Golden Apple",
        description: "Increases maximum health by 25.",
        stacking: "+25 health per copy (linear)",
        tags: &[Tag::Defence],
        stats: &[StatMod::new(
            Stat::MaxHealth,
            StatOp::Add,
            Stacking::linear(25.0, 25.0),
        )],
        ..COMMON
    },
    ItemDef {
        id: ItemId(1),
        name: "Honeycomb",
        description: "Every 4 seconds, restores 4 health.",
        stacking: "+3 health per copy (linear)",
        tags: &[Tag::Healing],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(4.0),
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(4.0, 3.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(2),
        name: "Acorn",
        description: "Grants 12 armour while moving.",
        stacking: "+8 armour per copy (linear)",
        tags: &[Tag::Defence, Tag::Mobility],
        stats: &[
            StatMod::new(Stat::Armour, StatOp::Add, Stacking::linear(12.0, 8.0))
                .when(Condition::Moving),
        ],
        ..COMMON
    },
    ItemDef {
        id: ItemId(3),
        name: "Spotted Mushroom",
        description: "Standing still for a second grows a cloud of spores that heals 2 health twice a second.",
        stacking: "+1 health and +0.6 m per copy (linear)",
        tags: &[Tag::Healing, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::StationaryFor(1.0)],
            cooldown: Stacking::flat(3.0),
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::SporeCloud,
                radius: Stacking::linear(3.0, 0.6),
                seconds: Stacking::flat(3.0),
                heal: Amount::flat(Stacking::linear(2.0, 1.0)),
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(4),
        name: "Blightcap",
        description: "Hits have a chance to poison for 25% damage a second over 4 seconds.",
        stacking: "11% chance, rising toward certainty (hyperbolic); +10% damage per copy (linear)",
        tags: &[Tag::Status, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Hit,
            chance: Stacking::hyperbolic(0.12, 1.0),
            actions: &[Effect::ApplyStatus(StatusSpec {
                kind: StatusKind::Poison,
                seconds: Stacking::flat(4.0),
                power: Amount::damage(Stacking::linear(0.25, 0.1)),
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(5),
        name: "Whetstone",
        description: "Hones your blade on the fence post until it bites: damage is 12% higher.",
        stacking: "+12% damage per copy (linear)",
        tags: &[Tag::Damage],
        stats: &[StatMod::new(
            Stat::Damage,
            StatOp::Increase,
            Stacking::linear(0.12, 0.12),
        )],
        ..COMMON
    },
    ItemDef {
        id: ItemId(6),
        name: "Cider Jug",
        description: "Every enemy you defeat leaves 2 health in the jug for you.",
        stacking: "+1 health per copy (linear)",
        tags: &[Tag::Healing],
        rules: &[Rule {
            trigger: Trigger::Kill,
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(2.0, 1.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(7),
        name: "Bellrope",
        description: "Landing from a fall rings a rope bell: 40% damage in 3 m, and the sound knocks foes back.",
        stacking: "+20% damage and +0.5 m per copy (linear)",
        tags: &[Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Landed,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(3.0, 0.5),
                damage: Amount::damage(Stacking::linear(0.4, 0.2)),
                flavour: Flavour::Sound,
                coefficient: 0.4,
                knockback: 3.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(8),
        name: "Crow Feather",
        description: "Each metre you walk has a half chance to throw a crow feather ahead for 20% damage.",
        stacking: "+1 feather per copy (linear)",
        tags: &[Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::Moved,
            chance: Stacking::flat(0.5),
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Thorn,
                count: Stacking::linear(1.0, 1.0),
                damage: Amount::damage(Stacking::linear(0.2, 0.05)),
                speed: 18.0,
                spread: Spread::Fan(0.15),
                flavour: Flavour::Wind,
                coefficient: 0.2,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(9),
        name: "Tallow Candle",
        description: "While you walk, a tallow candle drops a flame patch under you every 6 seconds: 3 seconds of 20% damage a pulse.",
        stacking: "10% less waiting and +0.4 m of radius per copy (exponential and linear)",
        tags: &[Tag::Area, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::Moving],
            cooldown: Stacking::exponential(6.0, 0.9),
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::FlamePatch,
                radius: Stacking::linear(2.0, 0.4),
                seconds: Stacking::flat(3.0),
                damage: Amount::damage(Stacking::flat(0.2)),
                coefficient: 0.2,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(10),
        name: "Pitchfork",
        description: "Basic attacks have a 20% chance to hurl a pitchfork for 100% damage.",
        stacking: "20% chance, rising toward certainty (hyperbolic); +50% damage per copy (linear)",
        tags: &[Tag::Damage, Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::Attack,
            chance: Stacking::hyperbolic(0.25, 1.0),
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::HayBale,
                damage: Amount::damage(Stacking::linear(1.0, 0.5)),
                speed: 22.0,
                flavour: Flavour::Physical,
                coefficient: 0.6,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(11),
        name: "Pinecone",
        description: "Taking a direct blow drops a pinecone that bursts at your feet for half of the blow.",
        stacking: "+25% of the blow and +0.3 m of radius per copy (linear)",
        tags: &[Tag::Defence, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::DamageTaken,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(2.5, 0.3),
                damage: Amount::new(Basis::EventAmount, Stacking::linear(0.5, 0.25)),
                flavour: Flavour::Nature,
                coefficient: 0.4,
                knockback: 4.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(12),
        name: "Scythe Handle",
        description: "A worn ash handle that makes your scythe swing 10% faster.",
        stacking: "+10% attack speed per copy (linear)",
        tags: &[Tag::Damage],
        stats: &[StatMod::new(
            Stat::AttackSpeed,
            StatOp::Increase,
            Stacking::linear(0.1, 0.1),
        )],
        ..COMMON
    },
    ItemDef {
        id: ItemId(13),
        name: "Wool Scarf",
        description: "Wool wound twice round the neck keeps 6 armour against the cold and the blows.",
        stacking: "+6 armour per copy (linear)",
        tags: &[Tag::Defence],
        stats: &[StatMod::new(
            Stat::Armour,
            StatOp::Add,
            Stacking::linear(6.0, 6.0),
        )],
        ..COMMON
    },
    ItemDef {
        id: ItemId(14),
        name: "Seed Pouch",
        description: "Your projectiles that land have a 15% chance to spill a seed where they hit: it takes root and bursts after 12 seconds for 30% damage.",
        stacking: "+1 seed and +10% damage per copy (linear)",
        tags: &[Tag::Projectile],
        rules: &[Rule {
            trigger: Trigger::ProjectileImpact,
            chance: Stacking::flat(0.15),
            actions: &[Effect::Sow(SowSpec {
                count: Stacking::linear(1.0, 1.0),
                radius: Stacking::flat(2.0),
                damage: Amount::damage(Stacking::linear(0.3, 0.1)),
                coefficient: 0.3,
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(15),
        name: "Blackberry Jam",
        description: "Every heal also restores resource worth 20% of the health it gave.",
        stacking: "+10% of the healing per copy (linear)",
        tags: &[Tag::Healing, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::Healed,
            actions: &[Effect::RestoreResource(Amount::new(
                Basis::EventAmount,
                Stacking::linear(0.2, 0.1),
            ))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(16),
        name: "Tallow Dip",
        description: "A dip of tallow in the wick: using an ability restores 6 resource.",
        stacking: "+3 resource per copy (linear)",
        tags: &[Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::AbilityUsed,
            actions: &[Effect::RestoreResource(Amount::flat(Stacking::linear(
                6.0, 3.0,
            )))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(17),
        name: "Straw Boots",
        description: "Dashing gives 25% more speed for 2 seconds.",
        stacking: "+15% speed per copy (linear)",
        tags: &[Tag::Mobility],
        rules: &[Rule {
            trigger: Trigger::Dash,
            actions: &[Effect::Buff {
                stat: Stat::MoveSpeed,
                op: StatOp::Increase,
                amount: Stacking::linear(0.25, 0.15),
                seconds: Stacking::flat(2.0),
            }],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(18),
        name: "Shepherd's Crook",
        description: "Each jump stamps the ground for 30% damage within 4 m and knocks foes back.",
        stacking: "+15% damage and +0.5 m per copy (linear)",
        tags: &[Tag::Mobility, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Jump,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(4.0, 0.5),
                damage: Amount::damage(Stacking::linear(0.3, 0.15)),
                flavour: Flavour::Physical,
                coefficient: 0.3,
                knockback: 6.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(19),
        name: "Bramble Wreath",
        description: "While below half health, restores 3 health every 2 seconds.",
        stacking: "+1.5 health per copy (linear)",
        tags: &[Tag::Healing],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::HealthBelow(0.5)],
            cooldown: Stacking::flat(2.0),
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(3.0, 1.5)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(20),
        name: "Wind Chime",
        description: "Every field your items make heals you for 2 health.",
        stacking: "+1 health per copy (linear)",
        tags: &[Tag::Healing],
        rules: &[Rule {
            trigger: Trigger::FieldCreated,
            conditions: &[Condition::FromItem],
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(2.0, 1.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(21),
        name: "Honey Jar",
        description: "Coins you gain heal you for 20% of their number.",
        stacking: "+10% of the coins per copy (linear)",
        tags: &[Tag::Healing, Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::CoinsGained,
            actions: &[Effect::Heal(Amount::new(
                Basis::EventAmount,
                Stacking::linear(0.2, 0.1),
            ))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(22),
        name: "Ember Lamp",
        description: "Critical hits set the enemy alight for 3 seconds at 15% damage a second.",
        stacking: "+5% damage a second per copy (linear)",
        tags: &[Tag::Status, Tag::Critical],
        rules: &[Rule {
            trigger: Trigger::Crit,
            actions: &[Effect::ApplyStatus(StatusSpec {
                kind: StatusKind::Burn,
                seconds: Stacking::flat(3.0),
                power: Amount::damage(Stacking::linear(0.15, 0.05)),
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(23),
        name: "Cricket Cage",
        description: "Each enemy you defeat drops 3 coins from the cage.",
        stacking: "+2 coins per copy (linear)",
        tags: &[Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::Kill,
            actions: &[Effect::Coins(Amount::flat(Stacking::linear(3.0, 2.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(24),
        name: "Mulled Wine",
        description: "Every 15 seconds your strikes hit 20% harder for 5 seconds.",
        stacking: "+10% damage per copy (linear)",
        tags: &[Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(15.0),
            actions: &[Effect::Buff {
                stat: Stat::Damage,
                op: StatOp::Increase,
                amount: Stacking::linear(0.2, 0.1),
                seconds: Stacking::flat(5.0),
            }],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(25),
        name: "Corn Dolly",
        description: "Taking an item in hand wraps you in 4 shield.",
        stacking: "+2 shield per copy (linear)",
        tags: &[Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::ItemGained,
            actions: &[Effect::Shield(Amount::flat(Stacking::linear(4.0, 2.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(26),
        name: "Pear Preserve",
        description: "Every shield you gain heals you for 2 health.",
        stacking: "+1 health per copy (linear)",
        tags: &[Tag::Healing, Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::ShieldGained,
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(2.0, 1.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(27),
        name: "Tin Whistle",
        description: "Every ally that rises gets a tune: allies deal 25% more damage for 6 seconds.",
        stacking: "+15% ally damage per copy (linear)",
        tags: &[Tag::Summon],
        rules: &[Rule {
            trigger: Trigger::AllySpawned,
            actions: &[Effect::Buff {
                stat: Stat::AllyDamage,
                op: StatOp::Increase,
                amount: Stacking::linear(0.25, 0.15),
                seconds: Stacking::flat(6.0),
            }],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(28),
        name: "Pewter Mug",
        description: "Every purchase heals you for 3% of your maximum health.",
        stacking: "+2% of maximum health per copy (linear)",
        tags: &[Tag::Healing, Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::CoinsSpent,
            actions: &[Effect::Heal(Amount::new(
                Basis::MaxHealth,
                Stacking::linear(0.03, 0.02),
            ))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(29),
        name: "Turnip Lantern",
        description: "Clearing an objective or winning a challenge pays 25 coins.",
        stacking: "+15 coins per copy (linear)",
        tags: &[Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::SiteCleared,
            actions: &[Effect::Coins(Amount::flat(Stacking::linear(25.0, 15.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(30),
        name: "Hayrake",
        description: "Hits have a 10% chance to rake three thorns out ahead for 40% damage each.",
        stacking: "+1 thorn per copy (linear)",
        tags: &[Tag::Projectile, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Hit,
            chance: Stacking::flat(0.1),
            actions: &[Effect::Projectiles(ProjectileSpec {
                kind: ProjectileKind::Thorn,
                count: Stacking::linear(3.0, 1.0),
                damage: Amount::damage(Stacking::linear(0.4, 0.1)),
                speed: 22.0,
                spread: Spread::Fan(0.2),
                flavour: Flavour::Physical,
                coefficient: 0.25,
                ..ProjectileSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(31),
        name: "Gleaner's Sack",
        description: "Every 12 seconds the sack pays out 5 coins.",
        stacking: "+3 coins per copy (linear)",
        tags: &[Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(12.0),
            actions: &[Effect::Coins(Amount::flat(Stacking::linear(5.0, 3.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(32),
        name: "Sundial",
        description: "Standing still for 2 seconds grants 10 armour for 3 seconds.",
        stacking: "+5 armour per copy (linear)",
        tags: &[Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::Timer,
            conditions: &[Condition::StationaryFor(2.0)],
            cooldown: Stacking::flat(3.0),
            actions: &[Effect::Buff {
                stat: Stat::Armour,
                op: StatOp::Add,
                amount: Stacking::linear(10.0, 5.0),
                seconds: Stacking::flat(3.0),
            }],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(33),
        name: "Rosehip Tea",
        description: "Healing beyond full health sweetens you: 10% more damage for 4 seconds.",
        stacking: "+5% damage per copy (linear)",
        tags: &[Tag::Healing, Tag::Damage],
        rules: &[Rule {
            trigger: Trigger::Healed,
            conditions: &[Condition::Overflowing],
            actions: &[Effect::Buff {
                stat: Stat::Damage,
                op: StatOp::Increase,
                amount: Stacking::linear(0.1, 0.05),
                seconds: Stacking::flat(4.0),
            }],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(34),
        name: "Gourd Flask",
        description: "Each ability that comes back ready restores 3 health.",
        stacking: "+2 health per copy (linear)",
        tags: &[Tag::Healing, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::AbilityReady,
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(3.0, 2.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(35),
        name: "Sparrow Nest",
        description: "Kills made by your allies restore 3 resource.",
        stacking: "+2 resource per copy (linear)",
        tags: &[Tag::Summon, Tag::Ability],
        rules: &[Rule {
            trigger: Trigger::Kill,
            conditions: &[Condition::FromAlly],
            actions: &[Effect::RestoreResource(Amount::flat(Stacking::linear(
                3.0, 2.0,
            )))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(36),
        name: "Hayloft Torch",
        description: "Dashing sets a fire burst at your feet for 40% damage in 1.5 m.",
        stacking: "+20% damage and +0.3 m per copy (linear)",
        tags: &[Tag::Mobility, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Dash,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(1.5, 0.3),
                damage: Amount::damage(Stacking::linear(0.4, 0.2)),
                flavour: Flavour::Fire,
                coefficient: 0.4,
                knockback: 2.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(37),
        name: "Chestnut Roaster",
        description: "Every explosion you set off heals you for 1 health.",
        stacking: "+1 health per copy (linear)",
        tags: &[Tag::Healing, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Burst,
            actions: &[Effect::Heal(Amount::flat(Stacking::linear(1.0, 1.0)))],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(38),
        name: "Mulch Heap",
        description: "Your projectiles that land have a 25% chance to leave a patch of bloom for 4 seconds, healing 1 health a half-second.",
        stacking: "+1 health a pulse and +0.5 m of radius per copy (linear)",
        tags: &[Tag::Healing, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::ProjectileImpact,
            chance: Stacking::flat(0.25),
            actions: &[Effect::Field(FieldSpec {
                kind: FieldKind::WildBloom,
                radius: Stacking::linear(2.0, 0.5),
                seconds: Stacking::flat(4.0),
                heal: Amount::flat(Stacking::linear(1.0, 1.0)),
                coefficient: 0.2,
                ..FieldSpec::NEW
            })],
            ..Rule::NEW
        }],
        ..COMMON
    },
    ItemDef {
        id: ItemId(39),
        name: "Dried Sunflower",
        description: "Every 20 seconds a shield worth 10% of your maximum health gathers around you.",
        stacking: "+5% of maximum health per copy (linear)",
        tags: &[Tag::Defence],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(20.0),
            actions: &[Effect::Shield(Amount::new(
                Basis::MaxHealth,
                Stacking::linear(0.1, 0.05),
            ))],
            ..Rule::NEW
        }],
        ..COMMON
    },
];
