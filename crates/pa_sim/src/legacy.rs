//! What the orchard remembers from one run to the next: heirloom trees, the grave lantern and the cider cask.
//!
//! `Legacy` is plain data. The profile keeps the master copy; a run starts from a copy (`RunConfig::legacy`, which is
//! what the level is furnished from) and changes its own (`SimState::legacy`).

use glam::Vec2;
use pa_world::nav::gap;
use pa_world::{Collider, Level, RegionId, Site, SiteKind};
use serde::{Deserialize, Serialize};

use crate::chain::ProcChain;
use crate::events::{DenyReason, SimEvent};
use crate::items::{self, ItemId};
use crate::sim::Sim;
use crate::sites::{ChoiceOrigin, Interaction};
use crate::state::SimState;

pub const PLOTS: usize = 3;
/// Coins laid in with one use of the cask.
pub const CASK_STEP: u32 = 25;
pub const CASK_CAP: u32 = 200;
/// Harvests after which a tree is old.
pub const OLD_AFTER: u32 = 3;
/// A run given up before this does not count as one that ended.
pub const ABANDON_TICKS: u64 = 3 * 60 * 60;
/// Clearance from other sites and from solids, in metres.
const APART: f32 = 2.5;
const CLUSTER: f32 = 3.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Growth {
    #[default]
    Empty,
    Sprout,
    Sapling,
    Bearing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plot {
    pub growth: Growth,
    /// Times it has given fruit.
    pub harvests: u32,
    /// `Legacy::begun` of the run that planted it; that run's end does not grow it.
    pub planted_run: u32,
}

impl Plot {
    pub fn old(&self) -> bool {
        self.growth == Growth::Bearing && self.harvests >= OLD_AFTER
    }
}

/// Where an earlier run ended in death.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub region: RegionId,
    /// Ground position x and z; the lantern stands on the walkable cell nearest to it.
    pub at: [f32; 2],
    pub character: String,
    pub item: ItemId,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cask {
    pub coins: u32,
    /// `Legacy::begun` of the run that last laid coins in.
    pub laid_run: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Legacy {
    pub plots: [Plot; PLOTS],
    pub grave: Option<Grave>,
    pub cask: Cask,
    pub seeds: u32,
    /// Runs started; names the current run.
    pub begun: u32,
    /// The run whose end has been applied, so that no run counts twice.
    pub ended: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Died,
    Won,
    Abandoned,
}

impl Legacy {
    /// A run is about to start from this state.
    pub fn begin(&mut self) {
        self.begun += 1;
    }

    /// The cask would pay out now: coins from an earlier run lie in it.
    pub fn cask_pays(&self) -> bool {
        self.cask.coins > 0 && self.cask.laid_run != self.begun
    }
}

/// Applies the end of a run: trees grow, the cask earns, a death leaves a grave. Returns how many trees grew.
/// A run counts once, however often this is called for it; one given up in its first minutes does not count.
pub fn ends(l: &mut Legacy, how: End, s: &SimState) -> u32 {
    if l.begun != 0 && l.ended == l.begun || how == End::Abandoned && s.tick < ABANDON_TICKS {
        return 0;
    }
    l.ended = l.begun;
    let mut grew = 0;
    for p in &mut l.plots {
        let next = match p.growth {
            Growth::Sprout => Growth::Sapling,
            Growth::Sapling => Growth::Bearing,
            g => g,
        };
        if next != p.growth && p.planted_run != l.begun {
            p.growth = next;
            grew += 1;
        }
    }
    l.cask.coins = ((l.cask.coins as f32 * 1.25).round() as u32).min(CASK_CAP);
    if how == End::Died
        && let Some(held) = s
            .player
            .items
            .iter()
            .max_by_key(|h| (items::def(h.id).rarity, h.count, std::cmp::Reverse(h.id)))
    {
        l.grave = Some(Grave {
            region: s.region,
            at: [s.player.pos.x, s.player.pos.z],
            character: s.config.character.def().name.to_string(),
            item: held.id,
        });
    }
    grew
}

/// One line for the run summary about what the orchard keeps.
pub fn line(l: &Legacy, grew: u32) -> Option<String> {
    let mut parts = Vec::new();
    if grew > 0 {
        let n = ["", "One", "Two", "Three"][(grew as usize).min(PLOTS)];
        parts.push(format!(
            "{n} {} grew.",
            if grew == 1 { "tree" } else { "trees" }
        ));
    }
    if l.cask.coins > 0 {
        parts.push(format!("The cask holds {} coins.", l.cask.coins));
    }
    if let Some(g) = &l.grave {
        parts.push(format!("A lantern waits in {}.", g.region.name()));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// What a plot is called, given how far its tree has come.
pub fn plot_name(g: Growth) -> &'static str {
    match g {
        Growth::Empty => "Heirloom plot",
        Growth::Sprout | Growth::Sapling => "Heirloom sapling",
        Growth::Bearing => "Heirloom tree",
    }
}

/// Adds the sites that the orchard remembers to a level that was just generated. Deterministic: nothing here draws
/// from the run's random streams, and the same level and legacy always give the same sites.
pub fn furnish(level: &mut Level, legacy: &Legacy, stage: u32) {
    let mut taken: Vec<Vec2> = level.sites.iter().map(|s| flat(s.position)).collect();
    if stage == 0 && level.region == RegionId::CiderHill && !level.paths.is_empty() {
        garden(level, legacy, &mut taken);
    }
    if stage < RegionId::ALL.len() as u32
        && let Some(g) = legacy.grave.as_ref().filter(|g| g.region == level.region)
    {
        let (target, arena) = (Vec2::from(g.at), flat(level.boss_arena.center));
        let keep = level.boss_arena.radius + 4.0;
        let spot = find(level, &taken, APART, |p| {
            (p.distance(arena) >= keep).then(|| p.distance(target))
        });
        if let Some(at) = spot {
            put(level, &mut taken, SiteKind::Grave, at, "Grave lantern");
        }
    }
}

fn flat(p: glam::Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

fn put(level: &mut Level, taken: &mut Vec<Vec2>, kind: SiteKind, at: glam::Vec3, name: &str) {
    let to = flat(level.player_start) - flat(at);
    taken.push(flat(at));
    level.sites.push(Site {
        kind,
        position: at,
        yaw: to.x.atan2(to.y),
        name: name.to_string(),
    });
}

/// Three plots and the cask, beside the road a little way from the start.
fn garden(level: &mut Level, legacy: &Legacy, taken: &mut Vec<Vec2>) {
    let start = flat(level.player_start);
    let road = |p: Vec2| {
        level
            .paths
            .iter()
            .flat_map(|l| l.windows(2))
            .map(|w| segment_distance(p, w[0], w[1]))
            .fold(f32::MAX, f32::min)
    };
    let mut anchor = None;
    let mut band = (12.0, 26.0);
    for (limits, beside) in [
        ((12.0, 26.0), true),
        ((12.0, 26.0), false),
        ((6.0, 40.0), false),
    ] {
        band = limits;
        anchor = find(level, taken, CLUSTER, |p| {
            let d = p.distance(start);
            if d < limits.0 || d > limits.1 {
                return None;
            }
            let r = if beside { road(p) } else { 5.0 };
            (2.5..=9.0)
                .contains(&r)
                .then(|| (d - 19.0).abs() + (r - 5.0).abs() * 1.5)
        });
        if anchor.is_some() {
            break;
        }
    }
    let Some(anchor) = anchor else { return };
    let centre = flat(anchor);
    put(
        level,
        taken,
        SiteKind::Heirloom,
        anchor,
        plot_name(Growth::Empty),
    );
    for kind in [SiteKind::Heirloom, SiteKind::Heirloom, SiteKind::Cask] {
        let spot = find(level, taken, CLUSTER, |p| {
            let d = p.distance(start);
            (d >= band.0 && d <= band.1).then(|| p.distance(centre))
        });
        let Some(at) = spot else { return };
        let name = if kind == SiteKind::Cask {
            "Cider cask"
        } else {
            plot_name(Growth::Empty)
        };
        put(level, taken, kind, at, name);
    }
    // Names follow what is planted as the run began.
    let plots = level
        .sites
        .iter_mut()
        .filter(|s| s.kind == SiteKind::Heirloom);
    for (s, p) in plots.zip(&legacy.plots) {
        s.name = plot_name(p.growth).to_string();
    }
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let t = if d.length_squared() > 1e-6 {
        ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    p.distance(a + d * t)
}

/// The walkable cell with the lowest `key` (cells it returns `None` for are out) where something can stand: on
/// open ground, apart from the sites taken and from solids. The order is fixed: by key, then row, then column.
fn find(
    level: &Level,
    taken: &[Vec2],
    apart: f32,
    key: impl Fn(Vec2) -> Option<f32>,
) -> Option<glam::Vec3> {
    let nav = &level.nav;
    let mut cells = Vec::new();
    for j in 0..nav.depth {
        for i in 0..nav.width {
            if nav.cost[(j * nav.width + i) as usize] == 0 {
                continue;
            }
            let c = nav.center(i, j);
            if let Some(k) = key(flat(c)) {
                cells.push((k, j, i));
            }
        }
    }
    cells.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    cells
        .into_iter()
        .map(|(_, j, i)| nav.center(i, j))
        .find(|&c| stands(level, taken, c, apart))
}

fn stands(level: &Level, taken: &[Vec2], c: glam::Vec3, apart: f32) -> bool {
    let p = flat(c);
    let g = &level.ground;
    (c.y - g.height(c.x, c.z)).abs() < 0.3
        && g.normal(c.x, c.z).y > 0.9
        && taken.iter().all(|q| q.distance(p) >= apart)
        && level
            .colliders
            .iter()
            .all(|k| matches!(k, Collider::Ramp { .. }) || gap(k, p) >= APART)
}

impl Sim {
    /// Which plot a site is, counting the heirloom sites of the level.
    pub fn plot_of(&self, site: usize) -> Option<usize> {
        let sites = &self.place.level.sites;
        (sites.get(site)?.kind == SiteKind::Heirloom)
            .then(|| {
                sites[..site]
                    .iter()
                    .filter(|s| s.kind == SiteKind::Heirloom)
                    .count()
            })
            .filter(|n| *n < PLOTS)
    }

    /// The plot a site stands for, as it is now.
    pub fn plot(&self, site: usize) -> Option<Plot> {
        self.plot_of(site).map(|n| self.state.legacy.plots[n])
    }

    /// The name of a site now: plots change with their trees.
    pub fn site_label(&self, site: usize) -> String {
        match self.plot(site) {
            Some(p) => plot_name(p.growth).to_string(),
            None => self.place.level.sites[site].name.clone(),
        }
    }

    pub fn cask_pays(&self) -> bool {
        self.state.legacy.cask_pays()
    }

    /// Whether interacting with the site does anything now (beyond the checks every site shares).
    pub fn legacy_open(&self, site: usize) -> bool {
        match self.plot(site) {
            Some(p) => match p.growth {
                Growth::Empty => true,
                Growth::Bearing => self.state.sites[site].uses > 0,
                _ => false,
            },
            None => true,
        }
    }

    pub(crate) fn legacy_denied(&self, site: usize) -> Option<DenyReason> {
        let l = &self.state.legacy;
        match self.place.level.sites[site].kind {
            SiteKind::Heirloom
                if self.plot(site).is_some_and(|p| p.growth == Growth::Empty) && l.seeds == 0 =>
            {
                Some(DenyReason::Resource)
            }
            SiteKind::Cask if !l.cask_pays() => {
                if self.state.player.coins == 0 {
                    Some(DenyReason::Coins)
                } else if l.cask.coins >= CASK_CAP {
                    Some(DenyReason::Locked)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// A seed for a boss or a secret.
    pub(crate) fn gain_seed(&mut self) {
        self.state.legacy.seeds += 1;
        self.events.push(SimEvent::SeedFound {
            total: self.state.legacy.seeds,
        });
    }

    pub(crate) fn use_legacy(&mut self, at: &Interaction) {
        let i = at.site as usize;
        let pos = self.place.level.sites[i].position;
        let site = at.site;
        match at.kind {
            SiteKind::Heirloom => {
                let Some(n) = self.plot_of(i) else { return };
                let plot = self.state.legacy.plots[n];
                match plot.growth {
                    Growth::Empty => {
                        let l = &mut self.state.legacy;
                        l.seeds -= 1;
                        l.plots[n] = Plot {
                            growth: Growth::Sprout,
                            harvests: 0,
                            planted_run: l.begun,
                        };
                        self.events.push(SimEvent::HeirloomPlanted { site, pos });
                    }
                    Growth::Bearing => {
                        self.state.sites[i].uses = 0;
                        self.state.legacy.plots[n].harvests += 1;
                        let old = plot.old();
                        let origin = if old {
                            ChoiceOrigin::OldTree
                        } else {
                            ChoiceOrigin::Tree
                        };
                        self.offer_items(origin, pos);
                        self.events
                            .push(SimEvent::HeirloomHarvested { site, pos, old });
                    }
                    _ => {}
                }
            }
            SiteKind::Cask => {
                if self.state.legacy.cask_pays() {
                    let amount = std::mem::take(&mut self.state.legacy.cask.coins);
                    let p = &mut self.state.player;
                    p.coins = p.coins.saturating_add(amount);
                    let total = p.coins;
                    self.events.push(SimEvent::CoinsGained { amount, total });
                    self.events.push(SimEvent::CaskPaid { site, amount });
                } else {
                    let l = &mut self.state.legacy;
                    let amount = CASK_STEP
                        .min(self.state.player.coins)
                        .min(CASK_CAP - l.cask.coins);
                    if amount == 0 {
                        return;
                    }
                    l.cask.coins += amount;
                    l.cask.laid_run = l.begun;
                    let kept = l.cask.coins;
                    let p = &mut self.state.player;
                    p.coins -= amount;
                    let total = p.coins;
                    self.events.push(SimEvent::CoinsSpent { amount, total });
                    self.events
                        .push(SimEvent::CaskBanked { site, amount, kept });
                }
            }
            SiteKind::Grave => {
                self.state.sites[i].uses = 0;
                if let Some(g) = self.state.legacy.grave.take() {
                    self.gain_item(g.item, 1, ProcChain::root(1.0));
                    self.events.push(SimEvent::GraveFound {
                        site,
                        item: g.item,
                        pos,
                    });
                }
            }
            _ => {}
        }
    }
}
