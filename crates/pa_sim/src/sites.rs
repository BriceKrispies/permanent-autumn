//! Places the player uses: treasure, trade, shrines, the region's objective, the boss gate and the way out.

use glam::Vec3;
use pa_world::{RegionId, SiteKind};
use serde::{Deserialize, Serialize};

use crate::DT;
use crate::chain::{ProcChain, Source};
use crate::effects::EffectCtx;
use crate::events::{DenyReason, SimEvent};
use crate::input::{Buttons, Command, Input};
use crate::items::{self, ItemId, MAX_RULES, Rarity};
use crate::math::{flat_distance, ticks};
use crate::pickup::PickupKind;
use crate::player::ItemStack;
use crate::rules::Trigger;
use crate::sim::Sim;
use crate::state::RunPhase;
use crate::stats::Stat;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StockEntry {
    pub item: ItemId,
    pub price: u32,
    pub sold: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SiteState {
    /// Uses left; at 0 the site is spent.
    pub uses: u32,
    /// Coins asked, 0 for free.
    pub price: u32,
    pub stock: Vec<StockEntry>,
    pub reroll_price: u32,
    /// Objective sites: share done.
    pub progress: f32,
    /// A running defence or challenge: ticks since it began.
    pub running: Option<u32>,
    /// Secrets stay off the map until found.
    pub discovered: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Objective {
    pub done: u32,
    pub total: u32,
}

impl Objective {
    pub fn complete(&self) -> bool {
        self.done >= self.total
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChoiceOrigin {
    Site,
    Challenge,
    Boss,
    /// Fruit of an heirloom tree, and of an old one.
    Tree,
    OldTree,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemChoice {
    pub options: Vec<ItemId>,
    pub origin: ChoiceOrigin,
}

/// How an objective site is completed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObjectiveTask {
    /// Hold the interact key for this many seconds.
    Hold { seconds: f32 },
    /// Start it, then stay within `radius` for this many seconds while enemies come.
    Defend { seconds: f32, radius: f32 },
}

/// What pressing or holding interact would do right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interaction {
    pub site: u32,
    pub kind: SiteKind,
    pub price: u32,
    pub task: Option<ObjectiveTask>,
    /// Why it would be refused.
    pub denied: Option<DenyReason>,
}

const REACH: f32 = 2.8;
const SECRET_SIGHT: f32 = 7.0;
/// Chance weights by rarity.
const CHEST: [f32; 4] = [78.0, 20.0, 2.0, 0.0];
const LARGE_CHEST: [f32; 4] = [0.0, 78.0, 20.0, 2.0];
const SECRET: [f32; 4] = [0.0, 60.0, 34.0, 6.0];
const SACRIFICE: [f32; 4] = [0.0, 75.0, 23.0, 2.0];
const CHOICE: [f32; 4] = [55.0, 38.0, 7.0, 0.0];
const CHALLENGE: [f32; 4] = [0.0, 70.0, 27.0, 3.0];
const BOSS: [f32; 4] = [0.0, 0.0, 78.0, 22.0];
const TREE: [f32; 4] = [34.0, 46.0, 18.0, 2.0];
const OLD_TREE: [f32; 4] = [8.0, 42.0, 38.0, 12.0];
/// Merchants always carry this spread.
const STOCK: [Rarity; 5] = [
    Rarity::Common,
    Rarity::Common,
    Rarity::Uncommon,
    Rarity::Uncommon,
    Rarity::Rare,
];
const CHEST_PRICE: f32 = 24.0;
const LARGE_CHEST_PRICE: f32 = 60.0;
const REROLL_PRICE: f32 = 12.0;
const SACRIFICE_SHARE: f32 = 0.35;
const CHALLENGE_SECONDS: f32 = 50.0;
const CHALLENGE_WAVES: u32 = 3;

fn item_price(rarity: Rarity) -> f32 {
    match rarity {
        Rarity::Common => 22.0,
        Rarity::Uncommon => 48.0,
        Rarity::Rare => 120.0,
        Rarity::Legendary => 260.0,
    }
}

impl Sim {
    /// Sets up the sites of a level that was just entered.
    pub(crate) fn prepare_sites(&mut self) {
        self.state.price_scale = self.threat().powf(1.25);
        self.state.sites.clear();
        let kinds: Vec<SiteKind> = self.place.level.sites.iter().map(|s| s.kind).collect();
        for kind in &kinds {
            let mut site = SiteState {
                uses: 1,
                price: 0,
                stock: Vec::new(),
                reroll_price: 0,
                progress: 0.0,
                running: None,
                discovered: *kind != SiteKind::Secret,
            };
            match kind {
                SiteKind::Chest => site.price = self.scaled_price(CHEST_PRICE),
                SiteKind::LargeChest => site.price = self.scaled_price(LARGE_CHEST_PRICE),
                SiteKind::Merchant => {
                    site.stock = self.roll_stock();
                    site.reroll_price = self.scaled_price(REROLL_PRICE);
                }
                SiteKind::SacrificeShrine => site.uses = 2,
                SiteKind::Recycler => site.uses = 3,
                _ => {}
            }
            self.state.sites.push(site);
        }
        let total = kinds.iter().filter(|k| **k == SiteKind::Objective).count() as u32;
        self.state.objective = Objective { done: 0, total };
    }

    fn scaled_price(&self, base: f32) -> u32 {
        (base * self.state.price_scale).round().max(1.0) as u32
    }

    fn roll_stock(&mut self) -> Vec<StockEntry> {
        let mut stock: Vec<StockEntry> = Vec::new();
        for rarity in STOCK {
            let taken: Vec<ItemId> = stock.iter().map(|s| s.item).collect();
            if let Some(item) = self.pick_item(rarity, &taken) {
                let whim = self.state.rng.loot.range(0.9, 1.15);
                let price = self.scaled_price(item_price(items::def(item).rarity) * whim);
                stock.push(StockEntry {
                    item,
                    price,
                    sold: false,
                });
            }
        }
        stock
    }

    /// A random unlocked item of a rarity outside `taken`.
    fn pick_item(&mut self, rarity: Rarity, taken: &[ItemId]) -> Option<ItemId> {
        let pool: Vec<ItemId> = self
            .state
            .config
            .unlocked_items
            .iter()
            .copied()
            .filter(|i| {
                items::get(*i).is_some_and(|d| d.rarity == rarity && !d.trophy)
                    && !taken.contains(i)
            })
            .collect();
        (!pool.is_empty()).then(|| *self.state.rng.loot.pick(&pool))
    }

    /// Rolls a rarity, once more per point of luck keeping the best, then an item of it. A rarity with nothing
    /// left to give passes the roll down.
    fn roll_item(&mut self, weights: &[f32; 4], taken: &[ItemId]) -> Option<ItemId> {
        let tries = 1 + self.state.player.stats.get(Stat::Luck).clamp(0.0, 8.0) as u32;
        let best = (0..tries)
            .map(|_| self.state.rng.loot.weighted(weights))
            .max()
            .unwrap_or(0);
        let order = Rarity::ALL[..=best]
            .iter()
            .rev()
            .chain(&Rarity::ALL[best + 1..]);
        order.copied().find_map(|r| self.pick_item(r, taken))
    }

    pub(crate) fn offer_items(&mut self, origin: ChoiceOrigin, pos: Vec3) {
        let weights = match origin {
            ChoiceOrigin::Site => &CHOICE,
            ChoiceOrigin::Challenge => &CHALLENGE,
            ChoiceOrigin::Boss => &BOSS,
            ChoiceOrigin::Tree => &TREE,
            ChoiceOrigin::OldTree => &OLD_TREE,
        };
        let mut options = Vec::new();
        for _ in 0..3 {
            if let Some(i) = self.roll_item(weights, &options) {
                options.push(i);
            }
        }
        if options.is_empty() {
            self.drop_pickup(
                PickupKind::Coins(self.scaled_price(LARGE_CHEST_PRICE)),
                pos + Vec3::Y,
            );
            return;
        }
        self.events.push(SimEvent::ItemChoiceOffered {
            options: options.clone(),
        });
        self.state.choices.push(ItemChoice { options, origin });
    }

    /// The item choice on offer, if any.
    pub fn pending_choice(&self) -> Option<&ItemChoice> {
        self.state.choices.first()
    }

    /// Gives copies of an item, as if picked up.
    pub fn gain_item(&mut self, item: ItemId, count: u32, chain: ProcChain) {
        if items::get(item).is_none() || count == 0 {
            return;
        }
        let p = &mut self.state.player;
        let total = match p.items.iter_mut().find(|s| s.id == item) {
            Some(s) => {
                s.count = s.count.saturating_add(count);
                s.count
            }
            None => {
                // Timers start wound up, so that an item does not go off in the hand.
                let mut cooldowns = [0; MAX_RULES];
                for (c, r) in cooldowns.iter_mut().zip(items::def(item).rules) {
                    if r.trigger == Trigger::Timer {
                        *c = ticks(r.cooldown.at(count));
                    }
                }
                p.items.push(ItemStack {
                    id: item,
                    count,
                    cooldowns,
                    used: [0; MAX_RULES],
                });
                count
            }
        };
        p.remember(item);
        p.refresh_stats(self.state.config.character.def(), self.state.stage);
        let pos = p.pos + Vec3::Y;
        self.rules.rebuild(&self.state.player);
        self.state.stats.items_gained = self.state.stats.items_gained.saturating_add(count);
        self.events.push(SimEvent::ItemGained {
            item,
            count: total,
            pos,
        });
        self.fire(
            Trigger::ItemGained,
            EffectCtx {
                pos,
                amount: count as f32,
                ..EffectCtx::new(Source::Passive, chain)
            },
        );
    }

    /// Removes one copy. Returns whether there was one.
    pub fn lose_item(&mut self, item: ItemId) -> bool {
        let p = &mut self.state.player;
        let Some(i) = p.items.iter().position(|s| s.id == item) else {
            return false;
        };
        p.items[i].count -= 1;
        if p.items[i].count == 0 {
            p.items.remove(i);
            p.recent.retain(|r| *r != item);
            self.rules.rebuild(&self.state.player);
        }
        self.events.push(SimEvent::ItemLost { item });
        true
    }

    pub fn gain_coins(&mut self, amount: u32) {
        self.gain_coins_from(amount, Source::Passive, ProcChain::root(1.0));
    }

    /// Coins from an event: the rules of the source may spend them on further effects.
    pub(crate) fn gain_coins_from(&mut self, amount: u32, source: Source, chain: ProcChain) {
        if amount == 0 {
            return;
        }
        let p = &mut self.state.player;
        p.coins = p.coins.saturating_add(amount);
        self.state.stats.coins_earned += amount as u64;
        let (total, pos) = (p.coins, p.pos + Vec3::Y);
        self.events.push(SimEvent::CoinsGained { amount, total });
        let ctx = EffectCtx {
            pos,
            amount: amount as f32,
            ..EffectCtx::new(source, chain)
        };
        self.fire(Trigger::CoinsGained, ctx);
    }

    /// Spends coins on a purchase. Returns false, spending nothing, when there are too few.
    pub fn pay(&mut self, price: u32) -> bool {
        let p = &mut self.state.player;
        if p.coins < price {
            return false;
        }
        p.coins -= price;
        if price > 0 {
            let (total, pos) = (p.coins, self.state.player.pos + Vec3::Y);
            self.events.push(SimEvent::CoinsSpent {
                amount: price,
                total,
            });
            let ctx = EffectCtx {
                pos,
                amount: price as f32,
                ..EffectCtx::new(Source::Passive, ProcChain::root(1.0))
            };
            self.fire(Trigger::CoinsSpent, ctx);
        }
        true
    }

    /// The task of an objective site. Sites alternate, so that no region is all of one kind.
    pub fn objective_task(&self, site: u32) -> Option<ObjectiveTask> {
        let sites = &self.place.level.sites;
        if sites.get(site as usize)?.kind != SiteKind::Objective {
            return None;
        }
        let nth = sites[..site as usize]
            .iter()
            .filter(|s| s.kind == SiteKind::Objective)
            .count();
        Some(if nth % 2 == 0 {
            ObjectiveTask::Hold { seconds: 1.5 }
        } else {
            ObjectiveTask::Defend {
                seconds: 16.0,
                radius: 14.0,
            }
        })
    }

    /// Nearest usable site in reach, for the prompt and for the interact button.
    pub fn interaction(&self) -> Option<Interaction> {
        let me = self.state.player.pos;
        let (i, site) = self
            .place
            .level
            .sites
            .iter()
            .enumerate()
            .filter(|(i, s)| {
                let st = &self.state.sites[*i];
                let open = match s.kind {
                    SiteKind::Exit => self.state.exit_open,
                    SiteKind::Breakable => false,
                    _ => st.uses > 0 && st.running.is_none(),
                };
                open && self.legacy_open(*i)
                    && flat_distance(s.position, me) <= REACH
                    && (s.position.y - me.y).abs() < 2.5
            })
            .min_by(|a, b| {
                a.1.position
                    .distance(me)
                    .total_cmp(&b.1.position.distance(me))
            })?;
        let price = self.state.sites[i].price;
        let denied = match site.kind {
            SiteKind::Chest | SiteKind::LargeChest if self.state.player.coins < price => {
                Some(DenyReason::Coins)
            }
            SiteKind::BossGate
                if !self.state.objective.complete() || self.state.phase != RunPhase::Exploring =>
            {
                Some(DenyReason::Locked)
            }
            SiteKind::Merchant if !self.merchant_deals() => Some(DenyReason::Locked),
            SiteKind::SacrificeShrine if self.state.player.health <= self.sacrifice() => {
                Some(DenyReason::Resource)
            }
            SiteKind::Heirloom | SiteKind::Cask => self.legacy_denied(i),
            _ => None,
        };
        Some(Interaction {
            site: i as u32,
            kind: site.kind,
            price,
            task: self.objective_task(i as u32),
            denied,
        })
    }

    /// The place of a kind that serves the player. Its screen may have opened in the middle of a run or a blow, and each
    /// order moves the world a tick, so it serves a few steps further out than it opens, whatever else lies nearer.
    fn counter(&self, kind: SiteKind) -> Option<u32> {
        let me = self.state.player.pos;
        let sites = self.place.level.sites.iter().enumerate();
        sites
            .filter(|(i, s)| {
                let st = &self.state.sites[*i];
                s.kind == kind
                    && st.uses > 0
                    && st.running.is_none()
                    && s.position.distance(me) <= REACH * 2.5
                    && (kind != SiteKind::Merchant || self.merchant_deals())
            })
            .min_by(|a, b| {
                let d = |s: &pa_world::Site| s.position.distance(me);
                d(a.1).total_cmp(&d(b.1))
            })
            .map(|(i, _)| i as u32)
    }

    fn sacrifice(&self) -> f32 {
        self.state.player.max_health() * SACRIFICE_SHARE
    }

    fn merchant_deals(&self) -> bool {
        !self.difficulty().single_merchant
            || self
                .state
                .merchant_stage
                .is_none_or(|s| s == self.state.stage)
    }

    pub(crate) fn step_sites(&mut self, input: &Input, pressed: Buttons) {
        if let Some(c) = input.command {
            self.carry_out(c);
        }
        let near = self.interaction();
        if pressed.has(Buttons::INTERACT)
            && let Some(i) = near
        {
            match i.denied {
                Some(reason) => self.events.push(SimEvent::SiteDenied {
                    site: i.site,
                    reason,
                }),
                None => self.use_site(&i),
            }
        }
        let holding = near
            .filter(|_| input.buttons.has(Buttons::INTERACT))
            .map(|i| i.site);
        for i in 0..self.state.sites.len() {
            match self.place.level.sites[i].kind {
                SiteKind::Objective => self.step_objective(i, holding == Some(i as u32)),
                SiteKind::ChallengeShrine => self.step_challenge(i),
                SiteKind::Secret
                    if !self.state.sites[i].discovered
                        && self.place.level.sites[i]
                            .position
                            .distance(self.state.player.pos)
                            < SECRET_SIGHT =>
                {
                    self.state.sites[i].discovered = true;
                    self.events.push(SimEvent::SecretFound { site: i as u32 });
                }
                _ => {}
            }
        }
    }

    fn use_site(&mut self, at: &Interaction) {
        let i = at.site as usize;
        let pos = self.place.level.sites[i].position;
        let above = pos + Vec3::Y;
        match at.kind {
            SiteKind::Chest | SiteKind::LargeChest | SiteKind::Secret => {
                if !self.pay(at.price) {
                    return;
                }
                self.state.sites[i].uses -= 1;
                if at.kind == SiteKind::Secret {
                    self.gain_seed();
                }
                let weights = match at.kind {
                    SiteKind::Chest => &CHEST,
                    SiteKind::LargeChest => &LARGE_CHEST,
                    _ => &SECRET,
                };
                match self.roll_item(weights, &[]) {
                    Some(item) => self.drop_pickup(PickupKind::Item(item), above),
                    None => self.drop_pickup(PickupKind::Coins(at.price.max(10)), above),
                }
            }
            SiteKind::Merchant => {
                self.events.push(SimEvent::MerchantOpened { site: at.site });
                return;
            }
            SiteKind::Recycler => {
                self.events.push(SimEvent::RecyclerOpened { site: at.site });
                return;
            }
            SiteKind::SacrificeShrine => {
                let cost = self.sacrifice();
                self.state.player.health -= cost;
                self.state.sites[i].uses -= 1;
                if let Some(item) = self.roll_item(&SACRIFICE, &[]) {
                    self.drop_pickup(PickupKind::Item(item), above);
                }
            }
            SiteKind::ChallengeShrine => {
                self.state.sites[i].running = Some(0);
                self.events.push(SimEvent::ChallengeStarted {
                    site: at.site,
                    seconds: CHALLENGE_SECONDS,
                });
            }
            SiteKind::ItemChoice => {
                self.state.sites[i].uses -= 1;
                self.offer_items(ChoiceOrigin::Site, pos);
            }
            SiteKind::Objective => {
                if let Some(ObjectiveTask::Defend { .. }) = at.task {
                    self.state.sites[i].running = Some(0);
                }
                self.events
                    .push(SimEvent::ObjectiveStarted { site: at.site });
            }
            SiteKind::BossGate => {
                if self.start_boss().is_some() {
                    self.state.sites[i].uses -= 1;
                }
            }
            SiteKind::Exit => self.leave_region(),
            SiteKind::Breakable => return,
            SiteKind::Heirloom | SiteKind::Cask | SiteKind::Grave => {
                self.use_legacy(at);
                return;
            }
        }
        self.events.push(SimEvent::SiteUsed {
            site: at.site,
            kind: at.kind,
            pos,
        });
    }

    fn leave_region(&mut self) {
        if self.place.level.region == RegionId::LastOrchard && !self.state.config.endless {
            self.state.phase = RunPhase::Won;
            self.events.push(SimEvent::RunWon);
        } else {
            self.state.phase = RunPhase::Leaving;
            self.events.push(SimEvent::RegionLeft);
        }
    }

    fn step_objective(&mut self, i: usize, held: bool) {
        let site = i as u32;
        if self.state.sites[i].uses == 0 {
            return;
        }
        let before = self.state.sites[i].progress;
        let rate = match self.objective_task(site) {
            Some(ObjectiveTask::Hold { seconds }) => {
                if held {
                    DT / seconds
                } else {
                    -DT / seconds
                }
            }
            Some(ObjectiveTask::Defend { seconds, radius }) => {
                let Some(age) = self.state.sites[i].running else {
                    return;
                };
                self.state.sites[i].running = Some(age + 1);
                let pos = self.place.level.sites[i].position;
                let inside = flat_distance(pos, self.state.player.pos) <= radius;
                if inside && age % ticks(3.6) == 0 {
                    self.send_wave(pos, None);
                }
                // Leaving the ground undefended loses it slowly.
                if inside {
                    DT / seconds
                } else {
                    -0.3 * DT / seconds
                }
            }
            None => return,
        };
        let now = (before + rate).clamp(0.0, 1.0);
        self.state.sites[i].progress = now;
        // A tenth is a fine enough step for the display and keeps the event list short.
        if now > before && (now * 10.0) as u32 != (before * 10.0) as u32 {
            self.events.push(SimEvent::ObjectiveProgressed {
                site,
                fraction: now,
            });
        }
        if now <= 0.0 && before > 0.0 {
            self.events.push(SimEvent::ObjectiveInterrupted { site });
        }
        if now >= 1.0 {
            self.state.sites[i].uses = 0;
            self.state.sites[i].running = None;
            self.state.objective.done += 1;
            let Objective { done, total } = self.state.objective;
            self.events
                .push(SimEvent::ObjectiveSiteDone { site, done, total });
            if done >= total {
                self.events.push(SimEvent::ObjectiveCompleted);
            }
            let pos = self.place.level.sites[i].position;
            self.site_cleared(pos);
        }
    }

    /// An objective was finished or a challenge won at `pos`: rules hear about it.
    pub fn site_cleared(&mut self, pos: Vec3) {
        self.fire(
            Trigger::SiteCleared,
            EffectCtx {
                pos,
                ..EffectCtx::new(Source::Passive, ProcChain::root(1.0))
            },
        );
    }

    fn send_wave(&mut self, center: Vec3, challenge: Option<u32>) {
        if let Some(plan) = self.plan_group() {
            self.spawn_group(&plan, center, challenge);
        }
    }

    fn step_challenge(&mut self, i: usize) {
        let Some(age) = self.state.sites[i].running else {
            return;
        };
        let site = i as u32;
        let pos = self.place.level.sites[i].position;
        self.state.sites[i].running = Some(age + 1);
        let spacing = ticks(5.0);
        if age % spacing == 0 && age / spacing < CHALLENGE_WAVES {
            self.send_wave(pos, Some(site));
        }
        let left = self
            .state
            .enemies
            .iter()
            .any(|(_, e)| e.challenge == Some(site) && e.health > 0.0);
        let won = age > spacing * CHALLENGE_WAVES && !left;
        if won || age >= ticks(CHALLENGE_SECONDS) {
            self.state.sites[i].running = None;
            self.state.sites[i].uses = 0;
            self.events.push(SimEvent::ChallengeEnded { site, won });
            if won {
                self.site_cleared(pos);
                self.offer_items(ChoiceOrigin::Challenge, pos);
            }
        }
    }

    fn carry_out(&mut self, command: Command) {
        let near = |sim: &Sim, kind| sim.counter(kind);
        match command {
            Command::ChooseItem(n) => {
                let Some(choice) = self.state.choices.first() else {
                    return;
                };
                if let Some(&item) = choice.options.get(n as usize) {
                    self.state.choices.remove(0);
                    self.gain_item(item, 1, ProcChain::root(1.0));
                }
            }
            Command::Buy(n) => {
                let Some(site) = near(self, SiteKind::Merchant) else {
                    return;
                };
                let entry = self.state.sites[site as usize]
                    .stock
                    .get(n as usize)
                    .copied();
                let Some(entry) = entry.filter(|e| !e.sold) else {
                    return;
                };
                if !self.pay(entry.price) {
                    self.events.push(SimEvent::SiteDenied {
                        site,
                        reason: DenyReason::Coins,
                    });
                    return;
                }
                self.state.sites[site as usize].stock[n as usize].sold = true;
                self.state.merchant_stage.get_or_insert(self.state.stage);
                self.gain_item(entry.item, 1, ProcChain::root(1.0));
            }
            Command::Reroll => {
                let Some(site) = near(self, SiteKind::Merchant) else {
                    return;
                };
                let price = self.state.sites[site as usize].reroll_price;
                if !self.pay(price) {
                    self.events.push(SimEvent::SiteDenied {
                        site,
                        reason: DenyReason::Coins,
                    });
                    return;
                }
                let stock = self.roll_stock();
                let s = &mut self.state.sites[site as usize];
                s.stock = stock;
                s.reroll_price = (price as f32 * 1.6).ceil() as u32;
                self.events.push(SimEvent::MerchantRestocked { site });
            }
            Command::Recycle(item) => {
                let Some(site) = near(self, SiteKind::Recycler) else {
                    return;
                };
                let Some(def) = items::get(item) else { return };
                if self.state.player.count_of(item) == 0 {
                    return;
                }
                let Some(other) = self.pick_item(def.rarity, &[item]) else {
                    self.events.push(SimEvent::SiteDenied {
                        site,
                        reason: DenyReason::Locked,
                    });
                    return;
                };
                self.lose_item(item);
                self.state.sites[site as usize].uses -= 1;
                self.gain_item(other, 1, ProcChain::root(1.0));
            }
        }
    }

    pub(crate) fn open_exit(&mut self) {
        self.state.exit_open = true;
        let sites = &self.place.level.sites;
        let exit = sites
            .iter()
            .find(|s| s.kind == SiteKind::Exit)
            .map(|s| s.position);
        self.events.push(SimEvent::ExitOpened {
            pos: exit.unwrap_or(self.place.level.boss_arena.center),
        });
    }

    /// Breaks props around a point where the player's attacks land.
    pub(crate) fn break_props(&mut self, pos: Vec3, radius: f32) {
        for i in 0..self.state.sites.len() {
            let site = &self.place.level.sites[i];
            if site.kind != SiteKind::Breakable || self.state.sites[i].uses == 0 {
                continue;
            }
            let at = site.position + Vec3::Y * 0.5;
            if at.distance(pos) > radius + 0.7 {
                continue;
            }
            self.state.sites[i].uses = 0;
            self.events.push(SimEvent::PropBroken {
                site: i as u32,
                pos: at,
            });
            let worth = self.state.rng.loot.range(1.0, 3.5) * self.state.price_scale;
            self.drop_pickup(PickupKind::Coins(worth as u32), at);
            if self.state.rng.loot.chance(0.1) {
                self.drop_pickup(PickupKind::Heal(8.0), at);
            }
        }
    }
}
