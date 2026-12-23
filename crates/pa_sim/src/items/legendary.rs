use super::{ItemDef, ItemId, Rarity, Tag};
use crate::ally::AllyKind;
use crate::events::Flavour;
use crate::rules::{
    Amount, Basis, BlastSpec, Effect, RipenSpec, Rule, SowSpec, StatusSpec, Trigger,
};
use crate::stats::{Stacking, Stat, StatMod, StatOp};
use crate::status::StatusKind;

const LEGENDARY: ItemDef = ItemDef {
    rarity: Rarity::Legendary,
    ..ItemDef::NEW
};

pub static ITEMS: &[ItemDef] = &[
    ItemDef {
        id: ItemId(300),
        name: "Endless Basket",
        description: "Every 60 seconds, adds another copy of the last common item you collected.",
        stacking: "20% less waiting per copy (exponential)",
        tags: &[Tag::Economy],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::exponential(60.0, 0.8),
            actions: &[Effect::DuplicateRecent {
                rarity: Rarity::Common,
                count: Stacking::ONE,
            }],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(301),
        name: "The Last Leaf",
        description: "Once, a blow that would kill you leaves you at half health and bursts for 1500% damage.",
        stacking: "+1 life and +500% damage per copy (linear)",
        tags: &[Tag::Defence, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::LethalDamage,
            uses: Some(Stacking::count(1.0, 1.0)),
            actions: &[
                Effect::Survive {
                    health: Stacking::flat(0.5),
                },
                Effect::Explode(BlastSpec {
                    radius: Stacking::linear(12.0, 2.0),
                    damage: Amount::damage(Stacking::linear(15.0, 5.0)),
                    flavour: Flavour::Arcane,
                    coefficient: 1.0,
                    knockback: 14.0,
                    status: None,
                }),
            ],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(302),
        name: "Cider Barrel",
        description: "Healing is halved, but every heal also shields you for the amount you were healed.",
        stacking: "healing kept at 50%, then 75% of the last per copy (exponential); shield +50% per copy (linear)",
        tags: &[Tag::Healing, Tag::Defence],
        stats: &[StatMod::new(
            Stat::Healing,
            StatOp::More,
            Stacking::exponential(0.5, 0.75),
        )],
        rules: &[Rule {
            trigger: Trigger::Healed,
            actions: &[Effect::Shield(Amount::new(
                Basis::EventAmount,
                Stacking::linear(1.0, 0.5),
            ))],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(303),
        name: "Gilded Mallet",
        description: "Each basic attack also stamps the ground at your feet for 50% damage in 2 m, but you move 30% slower.",
        stacking: "movement x0.7, then x0.7 again per copy (exponential); +0.5 m and +25% damage per copy (linear)",
        tags: &[Tag::Damage, Tag::Area],
        stats: &[StatMod::new(
            Stat::MoveSpeed,
            StatOp::More,
            Stacking::exponential(0.7, 0.7),
        )],
        rules: &[Rule {
            trigger: Trigger::Attack,
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(2.0, 0.5),
                damage: Amount::damage(Stacking::linear(0.5, 0.25)),
                flavour: Flavour::Physical,
                coefficient: 0.5,
                knockback: 3.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(304),
        name: "Bone Orchard",
        description: "Every 30 seconds two pumpkin imps rise for 15 seconds; allies last twice as long, but you lose a fifth of your maximum health.",
        stacking: "allies last 2x per copy more (linear); maximum health x0.8, then x0.8 again per copy (exponential); +1 imp and +5 seconds per copy (linear)",
        tags: &[Tag::Summon],
        stats: &[
            StatMod::new(Stat::AllyDuration, StatOp::More, Stacking::linear(2.0, 1.0)),
            StatMod::new(
                Stat::MaxHealth,
                StatOp::More,
                Stacking::exponential(0.8, 0.8),
            ),
        ],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(30.0),
            actions: &[Effect::Summon {
                ally: AllyKind::PumpkinImp,
                count: Stacking::linear(2.0, 1.0),
                seconds: Stacking::linear(15.0, 5.0),
                damage: Amount::damage(Stacking::flat(1.0)),
            }],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(305),
        name: "Harvest Clock",
        description: "Ability cooldowns run twice as fast, and each ability coming ready restores 10 resource, but your resource holds a quarter less.",
        stacking: "cooldowns x2 then x3 per copy (linear); resource capacity x0.75, then x0.75 again per copy (exponential)",
        tags: &[Tag::Ability],
        stats: &[
            StatMod::new(Stat::CooldownRate, StatOp::More, Stacking::linear(2.0, 1.0)),
            StatMod::new(
                Stat::ResourceMax,
                StatOp::More,
                Stacking::exponential(0.75, 0.75),
            ),
        ],
        rules: &[Rule {
            trigger: Trigger::AbilityReady,
            actions: &[Effect::RestoreResource(Amount::flat(Stacking::linear(
                10.0, 5.0,
            )))],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(306),
        name: "Equinox Bell",
        description: "Every 40 seconds the bell tolls for 300% damage in 12 m, but you move 15% slower.",
        stacking: "+2 m and +150% damage per copy (linear); movement x0.85 per copy (exponential)",
        tags: &[Tag::Area, Tag::Damage],
        stats: &[StatMod::new(
            Stat::MoveSpeed,
            StatOp::More,
            Stacking::exponential(0.85, 0.85),
        )],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(40.0),
            actions: &[Effect::Explode(BlastSpec {
                radius: Stacking::linear(12.0, 2.0),
                damage: Amount::damage(Stacking::linear(3.0, 1.5)),
                flavour: Flavour::Sound,
                coefficient: 1.0,
                knockback: 10.0,
                status: None,
            })],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(307),
        name: "Sun-Ripened Vine",
        description: "Every 10 seconds a seed sows at your feet, and all seeds planted within 12 m burst half a second later for 150% damage.",
        stacking: "+2 m and +75% damage per copy (linear)",
        tags: &[Tag::Projectile, Tag::Area],
        rules: &[Rule {
            trigger: Trigger::Timer,
            cooldown: Stacking::flat(10.0),
            actions: &[
                Effect::Sow(SowSpec {
                    count: Stacking::ONE,
                    radius: Stacking::flat(1.0),
                    damage: Amount::NONE,
                    coefficient: 0.5,
                }),
                Effect::Ripen(RipenSpec {
                    radius: Stacking::linear(12.0, 2.0),
                    delay: 0.5,
                    damage: Amount::damage(Stacking::linear(1.5, 0.75)),
                    coefficient: 0.5,
                }),
            ],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(308),
        name: "Frostbitten Sickle",
        description: "Critical hits freeze the enemy solid for 2 seconds, but your attacks come 20% slower.",
        stacking: "+1 second of freezing per copy (linear); attack speed x0.8, then x0.8 again per copy (exponential)",
        tags: &[Tag::Status, Tag::Critical],
        stats: &[StatMod::new(
            Stat::AttackSpeed,
            StatOp::More,
            Stacking::exponential(0.8, 0.8),
        )],
        rules: &[Rule {
            trigger: Trigger::Crit,
            actions: &[Effect::ApplyStatus(StatusSpec {
                kind: StatusKind::Frost,
                seconds: Stacking::linear(2.0, 1.0),
                power: Amount::flat(Stacking::flat(5.0)),
            })],
            ..Rule::NEW
        }],
        ..LEGENDARY
    },
    ItemDef {
        id: ItemId(309),
        name: "Autumn's Ledger",
        description: "Every coin reward is doubled, but your maximum health is 15% lower.",
        stacking: "coin gain x2, then x3 per copy (linear); maximum health x0.85, then x0.85 again per copy (exponential)",
        tags: &[Tag::Economy],
        stats: &[
            StatMod::new(Stat::CoinGain, StatOp::More, Stacking::linear(2.0, 1.0)),
            StatMod::new(
                Stat::MaxHealth,
                StatOp::More,
                Stacking::exponential(0.85, 0.85),
            ),
        ],
        ..LEGENDARY
    },
];
