//! What to do next in a region: gather, trade, serve the objectives, ring for the boss and leave.

use glam::Vec3;
use pa_sim::character::CharacterId;
use pa_sim::items::{self, Rarity, Tag};
use pa_sim::math::flat_distance;
use pa_sim::pickup::PickupKind;
use pa_sim::sites::StockEntry;
use pa_sim::{EntityId, ItemId, RunPhase};
use pa_world::SiteKind;

use crate::eyes::{Body, Mark};
use crate::memory::Memory;
use crate::travel::Roads;

/// Reach of the hand at a site, a little short of what the game allows.
pub const REACH: f32 = 2.4;
const MINUTE: u64 = 3600;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Site(u32, SiteKind),
    Loot(EntityId),
    /// Waits for health before the next risk.
    Rest,
}

#[derive(Clone, Copy, Debug)]
pub struct Goal {
    pub aim: Aim,
    pub pos: Vec3,
    pub since: u64,
}

#[derive(Default)]
pub struct Errands {
    pub goal: Option<Goal>,
    /// Sites left alone for a while: site, until when, how often it failed. None is given up for good.
    cool: Vec<(u32, u64, u32)>,
    entered: u64,
    decided: u64,
    /// Cheapest thing left at the tinker's that was too dear.
    tinker: Option<u32>,
    rested: u64,
    /// Ticks lately given to picking things up. Too many, and only what is needed is still fetched.
    gathering: u64,
    done: u32,
    stage: u32,
}

impl Errands {
    pub fn enter(&mut self, tick: u64, stage: u32) {
        *self = Errands {
            entered: tick,
            stage,
            ..Errands::default()
        };
    }

    pub fn fails(&self, site: u32) -> u32 {
        self.cool.iter().find(|c| c.0 == site).map_or(0, |c| c.2)
    }

    /// The goal could not be had now. It is tried again later, from another side.
    pub fn put_off(&mut self, tick: u64) {
        match self.goal.take().map(|g| g.aim) {
            Some(Aim::Site(n, kind)) => {
                let needed = matches!(
                    kind,
                    SiteKind::Objective | SiteKind::BossGate | SiteKind::Exit
                );
                let rest = if needed { 20 * 60 } else { 2 * MINUTE };
                match self.cool.iter_mut().find(|c| c.0 == n) {
                    Some(c) => {
                        c.2 += 1;
                        c.1 = tick + rest * u64::from(c.2.min(4));
                    }
                    None => self.cool.push((n, tick + rest, 1)),
                }
            }
            Some(Aim::Loot(id)) => self.cool.push((u32::MAX - id.slot, tick + MINUTE, 1)),
            _ => {}
        }
    }

    pub fn traded(&mut self, stock: &[StockEntry], renew: u32, coins: u32) {
        let dear = stock.iter().filter(|e| !e.sold && e.price > coins);
        let next = dear.map(|e| e.price).min().unwrap_or(u32::MAX);
        // New wares are worth coming back for, but not at once.
        let fresh = renewing(stock, renew).max(coins + coins / 3);
        self.tinker = Some(next.min(fresh));
        self.goal = None;
    }

    fn cooling(&self, n: u32, tick: u64) -> bool {
        self.cool.iter().any(|c| c.0 == n && c.1 > tick)
    }

    fn mark<'a>(&self, m: &'a Memory, n: u32) -> Option<&'a Mark> {
        m.sites.iter().find(|s| s.site == n)
    }

    /// Farthest walk an optional site is worth, or `None` when it is of no use now.
    fn worth(&self, s: &Mark, m: &Memory, b: &Body) -> Option<f32> {
        if !s.open {
            return None;
        }
        let coins = b.coins;
        let minutes = (b.tick - self.entered) as f32 / MINUTE as f32;
        // The season presses: threat rises while one shops. Who has to stand close needs more before a boss.
        let extra = if b.hero == CharacterId::Reaper {
            3.0
        } else {
            0.0
        };
        let haste = ((9.0 + extra - minutes) / 3.0).clamp(0.0, 1.0);
        // Coins are for spending: with plenty of them no paid thing is too late, and few are too far.
        let paid = |price: u32| {
            let times = coins as f32 / price.max(1) as f32;
            (times * 0.25).clamp(haste, haste.max(2.0))
        };
        let far = match s.kind {
            SiteKind::Chest => (coins >= s.price).then_some(75.0 * paid(s.price)),
            SiteKind::LargeChest => (coins >= s.price).then_some(110.0 * paid(s.price)),
            SiteKind::Secret => (coins >= s.price).then_some(70.0 * haste),
            SiteKind::ItemChoice => Some(130.0 * haste),
            SiteKind::Grave => Some(90.0 * haste),
            SiteKind::Heirloom if s.barren => {
                let seeds = m.view.as_ref().map_or(0, |v| v.seeds_held);
                (seeds > 0).then_some(35.0 * haste)
            }
            SiteKind::Heirloom => Some(130.0 * haste),
            SiteKind::Merchant => {
                let least = self.tinker.unwrap_or_else(|| self.usual_price(m));
                (coins >= least).then_some(110.0 * paid(least))
            }
            SiteKind::ChallengeShrine => (b.share() > 0.8 && !s.running).then_some(80.0 * haste),
            SiteKind::SacrificeShrine => {
                (b.share() > 0.93 && m.near(b.pos, 45.0) == 0).then_some(60.0 * haste)
            }
            // What is left when nothing can be bought any more goes to the next run.
            SiteKind::Cask => {
                let last = self.stage % 5 == 4 && m.view.as_ref().is_some_and(|v| v.exit_open);
                (last && coins > 0).then_some(45.0)
            }
            _ => None,
        }?;
        Some(far)
    }

    /// What a common thing probably costs: as much as the chests here, and some more.
    fn usual_price(&self, m: &Memory) -> u32 {
        let chest = m
            .sites
            .iter()
            .find(|s| s.kind == SiteKind::Chest && s.price > 0);
        chest.map_or(45, |s| s.price * 3 / 2)
    }

    fn valid(&self, m: &Memory, b: &Body) -> bool {
        let Some(g) = &self.goal else { return false };
        match g.aim {
            Aim::Site(n, _) => self.mark(m, n).is_some_and(|s| match s.kind {
                SiteKind::Objective => s.open && s.progress < 1.0,
                SiteKind::BossGate | SiteKind::Exit => s.open,
                _ => self.worth(s, m, b).is_some(),
            }),
            Aim::Loot(id) => m.loot.iter().any(|l| l.0.id == id),
            Aim::Rest => b.share() < 0.92 && b.tick < g.since + 40 * 60,
        }
    }

    /// The objective being defended, if any.
    pub fn defended<'a>(&self, m: &'a Memory) -> Option<&'a Mark> {
        m.sites
            .iter()
            .find(|s| s.kind == SiteKind::Objective && s.running && s.progress < 1.0)
    }

    pub fn think(&mut self, m: &Memory, b: &Body, roads: &mut Roads, fighting: bool) {
        let Some(view) = &m.view else { return };
        let valid = self.valid(m, b);
        // A thing on the ground does not stay the goal just because a fight drags on.
        let fetching = self
            .goal
            .is_some_and(|g| matches!(g.aim, Aim::Loot(_)) && b.tick > g.since + 300);
        if valid && (b.tick < self.decided + 60 || fighting && !fetching) {
            return;
        }
        if !valid && self.goal.is_none() && b.tick < self.decided + 12 {
            return;
        }
        let spent = (b.tick - self.decided.min(b.tick)).min(120);
        if self.goal.is_some_and(|g| matches!(g.aim, Aim::Loot(_))) {
            self.gathering += spent;
        } else {
            self.gathering = self.gathering.saturating_sub(spent / 2);
        }
        if view.done > self.done {
            self.done = view.done;
            self.gathering = 0;
        }
        self.decided = b.tick;
        roads.survey(b);
        let held = self.goal.filter(|_| valid);
        let mut best: Option<(f32, Goal)> = None;
        let mut offer = |cost: f32, aim: Aim, pos: Vec3| {
            // What is already on the way keeps a lead.
            let cost = cost
                - if held.is_some_and(|g| g.aim == aim) {
                    18.0
                } else {
                    0.0
                };
            if best.is_none_or(|(c, _)| cost < c) {
                best = Some((
                    cost,
                    Goal {
                        aim,
                        pos,
                        since: b.tick,
                    },
                ));
            }
        };
        if let Some(d) = self.defended(m) {
            offer(-1000.0, Aim::Site(d.site, d.kind), d.pos);
        }
        let hurt = 1.0 - b.share();
        let usual = self.usual_price(m);
        let greedy = self.gathering < 20 * 60;
        for (l, _) in &m.loot {
            let far = match l.kind {
                PickupKind::Item(_) => 90.0,
                PickupKind::Heal(_) if hurt > if greedy { 0.12 } else { 0.4 } => 20.0 + 60.0 * hurt,
                PickupKind::Heal(_) => 0.0,
                // Worth a walk by what they buy; nothing to one who cannot spend what is in the purse.
                PickupKind::Coins(n) if greedy && b.coins < usual * 6 => {
                    (6.0 + 40.0 * n as f32 / usual as f32).min(26.0)
                }
                PickupKind::Coins(_) => 0.0,
            };
            if flat_distance(l.pos, b.pos) > far || self.cooling(u32::MAX - l.id.slot, b.tick) {
                continue;
            }
            if let Some(d) = roads.length(l.pos)
                && d < far * 1.4
            {
                let lead = if matches!(l.kind, PickupKind::Item(_)) {
                    60.0
                } else {
                    30.0
                };
                offer(d - lead, Aim::Loot(l.id), l.pos);
            }
        }
        let boss_time = view.done >= view.total;
        let after = view.exit_open;
        for s in &m.sites {
            if self.cooling(s.site, b.tick) {
                continue;
            }
            let aim = Aim::Site(s.site, s.kind);
            let d = roads.length(s.pos);
            match s.kind {
                SiteKind::Objective if s.open && s.progress < 1.0 && !boss_time => {
                    // Unreachable on the chart is still tried, last.
                    offer(d.unwrap_or(900.0) + 25.0, aim, s.pos);
                }
                SiteKind::BossGate if boss_time && s.open && view.phase == RunPhase::Exploring => {
                    let (well, wait) = if b.hero == CharacterId::Reaper {
                        (0.88, 150 * 60)
                    } else {
                        (0.8, 75 * 60)
                    };
                    if b.share() < well && self.rested < wait {
                        offer(350.0, Aim::Rest, b.pos);
                    }
                    offer(d.unwrap_or(900.0) + 400.0, aim, s.pos);
                }
                SiteKind::Exit if after => offer(d.unwrap_or(900.0) + 500.0, aim, s.pos),
                _ => {
                    if let (Some(far), Some(d)) = (self.worth(s, m, b), d) {
                        let far = far * if boss_time { 1.3 } else { 1.0 };
                        if d < far {
                            offer(d, aim, s.pos);
                        }
                    }
                }
            }
        }
        // Worn out and nobody near: a rest before the next thing.
        if b.share() < 0.45 && !fighting && self.rested < 150 * 60 {
            offer(-20.0, Aim::Rest, b.pos);
        }
        let next = best.map(|x| x.1);
        match (next, held) {
            (Some(n), Some(h)) if n.aim == h.aim => {
                self.goal = Some(Goal {
                    since: h.since,
                    ..n
                });
            }
            (Some(n), _) => self.goal = Some(n),
            // Everything cools off: try the first needed thing again at once.
            (None, _) => {
                self.goal = None;
                for c in &mut self.cool {
                    c.1 = 0;
                }
            }
        }
    }

    pub fn resting(&mut self) {
        self.rested += 1;
    }
}

// -------------------------------------------------------------------------------------------------- items

/// How good another copy of an item is for this character with these things in hand.
pub fn value(
    id: ItemId,
    hero: CharacterId,
    held: &[(ItemId, u32)],
    stage: u32,
    health: f32,
) -> f32 {
    let def = items::def(id);
    let mut v = match def.rarity {
        Rarity::Common => 1.0,
        Rarity::Uncommon => 2.0,
        Rarity::Rare => 3.4,
        Rarity::Legendary => 4.4,
    };
    let count = |t: Tag| -> f32 {
        held.iter()
            .filter(|(i, _)| items::def(*i).tags.contains(&t))
            .map(|(_, n)| *n as f32)
            .sum()
    };
    let melee = hero == CharacterId::Reaper;
    for &t in def.tags {
        let like = match t {
            Tag::Damage => 1.0,
            Tag::Critical => 0.8,
            Tag::Defence => 0.9 + 1.2 / (1.0 + count(t)),
            Tag::Healing => 0.8 + 1.0 / (1.0 + count(t)) + if health < 0.5 { 0.6 } else { 0.0 },
            Tag::Area => 0.6,
            Tag::Projectile => {
                if melee {
                    0.0
                } else {
                    0.8
                }
            }
            Tag::Status | Tag::Summon | Tag::Ability => 0.5,
            Tag::Mobility => 0.4,
            Tag::Luck => 0.5,
            Tag::Economy => {
                if stage < 2 {
                    0.8
                } else {
                    0.0
                }
            }
        };
        v += like * 0.5 + (count(t) * 0.06).min(0.3);
    }
    // Prices that are not worth paying for someone who has to be on their feet at the end.
    v += match def.name {
        "Glass Orchard" => -6.0,
        "Gilded Mallet" => -4.0,
        "Equinox Bell" | "Bone Orchard" => -2.0,
        "Frostbitten Sickle" | "Cider Barrel" | "Autumn's Ledger" => -1.5,
        "The Last Leaf" => 4.0,
        "Golden Apple" | "Honeycomb" | "Whetstone" | "Wool Scarf" | "Cider Jug" => 0.8,
        _ => 0.0,
    };
    v
}

/// The option to take of an item choice.
pub fn pick(
    options: &[ItemId],
    hero: CharacterId,
    held: &[(ItemId, u32)],
    stage: u32,
    health: f32,
) -> usize {
    let v = |k: &usize| value(options[*k], hero, held, stage, health);
    (0..options.len())
        .max_by(|a, b| v(a).total_cmp(&v(b)))
        .unwrap_or(0)
}

/// Coins with which new wares are worth their price: enough left for the dearest of them.
pub fn renewing(stock: &[StockEntry], price: u32) -> u32 {
    price + stock.iter().map(|e| e.price).max().unwrap_or(120)
}

/// What to buy next, if anything.
pub fn buy(
    stock: &[StockEntry],
    coins: u32,
    hero: CharacterId,
    held: &[(ItemId, u32)],
    stage: u32,
    health: f32,
) -> Option<usize> {
    (0..stock.len())
        .filter(|k| !stock[*k].sold && stock[*k].price <= coins)
        .map(|k| (value(stock[k].item, hero, held, stage, health), k))
        .filter(|(v, _)| *v > 1.0)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, k)| k)
}
