//! The item catalogue. Items are data: to add one, append it to the file of its rarity with the next free number.

mod common;
mod legendary;
mod rare;
mod trophy;
mod uncommon;

use serde::{Deserialize, Serialize};

use crate::rules::Rule;
use crate::stats::StatMod;

/// Permanent number of an item: the hundreds are its rarity, the rest its place in that rarity's file. Saves and
/// input logs refer to items by it, so numbers are never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

impl Rarity {
    pub const ALL: [Rarity; 4] = [Self::Common, Self::Uncommon, Self::Rare, Self::Legendary];

    /// First item number of the rarity.
    pub const fn base(self) -> u16 {
        self as u16 * 100
    }
}

/// What an item is about, for filters and themed pools.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Damage,
    Defence,
    Healing,
    Mobility,
    Projectile,
    Status,
    Summon,
    Area,
    Ability,
    Critical,
    Economy,
    Luck,
}

/// Rules one item may have; fixed so that a stack's timers are plain arrays.
pub const MAX_RULES: usize = 4;

#[derive(Clone, Copy, Debug)]
pub struct ItemDef {
    pub id: ItemId,
    pub name: &'static str,
    pub description: &'static str,
    /// How further copies add up, as shown in the encyclopedia.
    pub stacking: &'static str,
    pub rarity: Rarity,
    pub tags: &'static [Tag],
    pub stats: &'static [StatMod],
    pub rules: &'static [Rule],
    /// Comes from one boss and from nowhere else.
    pub trophy: bool,
}

impl ItemDef {
    pub(crate) const NEW: ItemDef = ItemDef {
        id: ItemId(0),
        name: "",
        description: "",
        stacking: "",
        rarity: Rarity::Common,
        tags: &[],
        stats: &[],
        rules: &[],
        trophy: false,
    };
}

/// Items of one rarity in number order.
pub fn of_rarity(rarity: Rarity) -> &'static [ItemDef] {
    match rarity {
        Rarity::Common => common::ITEMS,
        Rarity::Uncommon => uncommon::ITEMS,
        Rarity::Rare => rare::ITEMS,
        Rarity::Legendary => legendary::ITEMS,
    }
}

/// The trophies in the order of the bosses.
pub fn trophies() -> &'static [ItemDef] {
    trophy::ITEMS
}

pub fn all() -> impl Iterator<Item = &'static ItemDef> {
    Rarity::ALL
        .into_iter()
        .flat_map(of_rarity)
        .chain(trophies())
}

pub fn get(id: ItemId) -> Option<&'static ItemDef> {
    if let Some(i) = id.0.checked_sub(trophy::BASE) {
        return trophies().get(i as usize);
    }
    let rarity = *Rarity::ALL.get(id.0 as usize / 100)?;
    of_rarity(rarity).get(id.0 as usize % 100)
}

/// Definition of an item known to exist. Ids from outside go through `get` first.
pub fn def(id: ItemId) -> &'static ItemDef {
    get(id).expect("item ids are checked where they enter the simulation")
}

pub fn by_name(name: &str) -> Option<&'static ItemDef> {
    all().find(|d| d.name == name)
}
