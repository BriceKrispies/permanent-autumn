//! Where damage comes from and how far a chain of effects may run.

use serde::{Deserialize, Serialize};

use crate::ally::AllyKind;
use crate::character::Skill;
use crate::enemy::EnemyKind;
use crate::items::ItemId;

/// Owner of a piece of damage, healing or a spawned thing, for the run summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Skill(Skill),
    Passive,
    Item(ItemId),
    Ally(AllyKind),
    Enemy(EnemyKind),
    World,
}

pub const MAX_CHAIN_DEPTH: usize = 10;

/// Identifies one rule of one item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleKey(u16);

impl RuleKey {
    pub fn new(item: ItemId, rule: usize) -> RuleKey {
        // Offset by one so that the zero of an unused history entry never matches a real rule.
        RuleKey(item.0 * crate::items::MAX_RULES as u16 + rule as u16 + 1)
    }
}

/// Travels with every damage instance and everything it spawns. Each link fires exactly one rule, so the history
/// is a complete record and a fixed array suffices.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProcChain {
    pub depth: u8,
    /// Proc coefficient of the current instance: scales the chance of every rule it triggers.
    pub coefficient: f32,
    fired: [RuleKey; MAX_CHAIN_DEPTH],
}

impl ProcChain {
    pub fn root(coefficient: f32) -> ProcChain {
        ProcChain {
            depth: 0,
            coefficient,
            fired: Default::default(),
        }
    }

    /// A rule fires once per chain. `repeatable` lifts that for triggers that use up something finite, such as a
    /// death, so that death explosions can run through a crowd; the depth limit still holds.
    pub fn allows(&self, rule: RuleKey, repeatable: bool) -> bool {
        (self.depth as usize) < MAX_CHAIN_DEPTH && (repeatable || !self.fired.contains(&rule))
    }

    pub fn extend(mut self, rule: RuleKey) -> ProcChain {
        self.fired[self.depth as usize] = rule;
        self.depth += 1;
        self
    }

    pub fn with(self, coefficient: f32) -> ProcChain {
        ProcChain {
            coefficient,
            ..self
        }
    }
}
