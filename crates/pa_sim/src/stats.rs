//! Player statistics: a base block plus item and buff modifiers, each with an explicit stacking law.

use serde::{Deserialize, Serialize};

use crate::rules::Condition;

/// How a magnitude grows with the number of copies `n` (at least 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stacking {
    /// `a + b (n - 1)`
    Linear { a: f32, b: f32 },
    /// `cap (1 - 1 / (1 + a n))`: always improves, never reaches `cap`.
    Hyperbolic { a: f32, cap: f32 },
    /// `a r^(n - 1)`
    Exponential { a: f32, r: f32 },
    /// `floor(a + b (n - 1))`
    Count { a: f32, b: f32 },
}

impl Stacking {
    pub const ZERO: Stacking = Stacking::flat(0.0);
    pub const ONE: Stacking = Stacking::flat(1.0);

    /// The same at any number of copies.
    pub const fn flat(a: f32) -> Stacking {
        Stacking::Linear { a, b: 0.0 }
    }

    pub const fn linear(a: f32, b: f32) -> Stacking {
        Stacking::Linear { a, b }
    }

    pub const fn hyperbolic(a: f32, cap: f32) -> Stacking {
        Stacking::Hyperbolic { a, cap }
    }

    pub const fn exponential(a: f32, r: f32) -> Stacking {
        Stacking::Exponential { a, r }
    }

    pub const fn count(a: f32, b: f32) -> Stacking {
        Stacking::Count { a, b }
    }

    pub fn at(self, copies: u32) -> f32 {
        let n = copies.max(1) as f32;
        match self {
            Stacking::Linear { a, b } => a + b * (n - 1.0),
            Stacking::Hyperbolic { a, cap } => cap * (1.0 - 1.0 / (1.0 + a * n)),
            Stacking::Exponential { a, r } => a * r.powf(n - 1.0),
            Stacking::Count { a, b } => (a + b * (n - 1.0)).floor(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Stat {
    MaxHealth,
    /// Health per second.
    Regen,
    Damage,
    /// Multiplier.
    AttackSpeed,
    CritChance,
    /// Multiplier applied to critical hits.
    CritDamage,
    Armour,
    /// Multiplier.
    MoveSpeed,
    ExtraJumps,
    /// Multiplier.
    JumpHeight,
    /// Extra rolls for beneficial random effects.
    Luck,
    /// Multiplier on how fast cooldowns run.
    CooldownRate,
    /// Extra charges on every ability.
    AbilityCharges,
    /// Multiplier.
    ProjectileSpeed,
    /// Multiplier on the radius of player effects.
    AreaSize,
    /// Multiplier on damage over time and status strength.
    StatusPower,
    /// Multiplier.
    StatusDuration,
    /// Multiplier on healing received.
    Healing,
    ResourceMax,
    /// Multiplier.
    ResourceRegen,
    /// Multiplier.
    CoinGain,
    /// Metres.
    PickupRadius,
    /// Multiplier.
    AllyDamage,
    /// Multiplier.
    AllyDuration,
    /// Extra shots held by the weapon.
    WeaponAmmo,
}

pub const STAT_COUNT: usize = Stat::WeaponAmmo as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatOp {
    /// Added to the base.
    Add,
    /// Percentages that sum with each other before multiplying.
    Increase,
    /// An independent multiplier.
    More,
}

#[derive(Clone, Copy, Debug)]
pub struct StatMod {
    pub stat: Stat,
    pub op: StatOp,
    pub amount: Stacking,
    /// The modifier counts only while this holds.
    pub when: Condition,
}

impl StatMod {
    pub const fn new(stat: Stat, op: StatOp, amount: Stacking) -> StatMod {
        StatMod {
            stat,
            op,
            amount,
            when: Condition::Always,
        }
    }

    pub const fn when(self, when: Condition) -> StatMod {
        StatMod { when, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StatBlock([f32; STAT_COUNT]);

impl StatBlock {
    pub fn get(&self, stat: Stat) -> f32 {
        self.0[stat as usize]
    }

    pub fn set(&mut self, stat: Stat, value: f32) {
        self.0[stat as usize] = value;
    }

    /// Neutral block: multipliers 1, everything else 0 except the shared baselines.
    pub fn baseline() -> StatBlock {
        let mut s = StatBlock([0.0; STAT_COUNT]);
        for m in [
            Stat::AttackSpeed,
            Stat::MoveSpeed,
            Stat::JumpHeight,
            Stat::CooldownRate,
            Stat::ProjectileSpeed,
            Stat::AreaSize,
            Stat::StatusPower,
            Stat::StatusDuration,
            Stat::Healing,
            Stat::ResourceRegen,
            Stat::CoinGain,
            Stat::AllyDamage,
            Stat::AllyDuration,
        ] {
            s.set(m, 1.0);
        }
        s.set(Stat::CritChance, 0.05);
        s.set(Stat::CritDamage, 2.0);
        s.set(Stat::PickupRadius, 4.0);
        s
    }
}

/// Accumulates modifiers in any order and yields the same block.
pub struct StatBuilder {
    base: StatBlock,
    add: [f32; STAT_COUNT],
    increase: [f32; STAT_COUNT],
    more: [f32; STAT_COUNT],
}

impl StatBuilder {
    pub fn new(base: StatBlock) -> Self {
        StatBuilder {
            base,
            add: [0.0; STAT_COUNT],
            increase: [0.0; STAT_COUNT],
            more: [1.0; STAT_COUNT],
        }
    }

    pub fn apply(&mut self, stat: Stat, op: StatOp, amount: f32) {
        let i = stat as usize;
        match op {
            StatOp::Add => self.add[i] += amount,
            StatOp::Increase => self.increase[i] += amount,
            StatOp::More => self.more[i] *= amount,
        }
    }

    pub fn finish(self) -> StatBlock {
        let mut out = StatBlock(std::array::from_fn(|i| {
            (self.base.0[i] + self.add[i]) * (1.0 + self.increase[i]).max(0.05) * self.more[i]
        }));
        // Reductions must never leave the player with no health at all.
        out.set(Stat::MaxHealth, out.get(Stat::MaxHealth).max(1.0));
        out
    }
}
