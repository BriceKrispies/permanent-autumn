//! Everything that changes during a run. The level itself is regenerated from its seed and kept beside this.

use std::collections::VecDeque;

use pa_world::{RegionId, Rng};
use serde::{Deserialize, Serialize};

use crate::ally::{Ally, MAX_ALLIES};
use crate::boss::BossFight;
use crate::chain::Source;
use crate::character::CharacterId;
use crate::difficulty::Difficulty;
use crate::director::Director;
use crate::effects::QueuedEffect;
use crate::enemy::{Enemy, EnemyKind, MAX_ENEMIES};
use crate::field::{Field, MAX_FIELDS};
use crate::ids::{AgeQueue, Pool};
use crate::items::{self, ItemId};
use crate::legacy::Legacy;
use crate::pickup::{MAX_PICKUPS, Pickup};
use crate::player::Player;
use crate::projectile::{MAX_PROJECTILES, Projectile};
use crate::sites::{ItemChoice, Objective, SiteState};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunConfig {
    pub seed: u64,
    pub character: CharacterId,
    pub difficulty: Difficulty,
    /// Items that may appear in this run.
    pub unlocked_items: Vec<ItemId>,
    /// The road goes round: after the last region the first follows, and threat keeps rising.
    pub endless: bool,
    /// What the orchard remembered when the run began; the first levels are furnished from it.
    pub legacy: Legacy,
}

impl RunConfig {
    /// A run on standard difficulty with every item unlocked.
    pub fn new(seed: u64, character: CharacterId) -> RunConfig {
        RunConfig {
            seed,
            character,
            difficulty: Difficulty::default(),
            unlocked_items: items::all().map(|d| d.id).collect(),
            endless: false,
            legacy: Legacy::default(),
        }
    }
}

/// Independent streams, so that for example a missed shot does not change what the next chest holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Streams {
    pub proc: Rng,
    pub skill: Rng,
    pub loot: Rng,
    pub ai: Rng,
    pub director: Rng,
}

impl Streams {
    pub fn new(seed: u64) -> Streams {
        let root = Rng::new(seed);
        Streams {
            proc: root.fork("proc"),
            skill: root.fork("skill"),
            loot: root.fork("loot"),
            ai: root.fork("ai"),
            director: root.fork("director"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunPhase {
    Exploring,
    Boss,
    BossDefeated,
    /// The player took the exit; `Sim::enter_level` continues the run.
    Leaving,
    Dead,
    Won,
}

/// Record of the run for the summary.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunStats {
    pub damage_by_source: Vec<(Source, f64)>,
    pub kills_by_kind: Vec<(EnemyKind, u32)>,
    pub damage_dealt: f64,
    pub biggest_hit: f32,
    pub damage_taken: f64,
    pub healed: f64,
    pub kills: u32,
    pub elites: u32,
    pub bosses: u32,
    pub items_gained: u32,
    pub coins_earned: u64,
    pub distance: f64,
    /// Rules of items carried out.
    pub procs: u64,
    pub killed_by: Option<Source>,
    /// Highest value a chain reached.
    pub best_chain: u32,
}

impl RunStats {
    pub(crate) fn record_damage(&mut self, source: Source, amount: f32) {
        self.damage_dealt += amount as f64;
        self.biggest_hit = self.biggest_hit.max(amount);
        match self.damage_by_source.iter_mut().find(|(s, _)| *s == source) {
            Some((_, total)) => *total += amount as f64,
            None => self.damage_by_source.push((source, amount as f64)),
        }
    }

    pub(crate) fn record_kill(&mut self, kind: EnemyKind, elite: bool) {
        self.kills += 1;
        self.elites += elite as u32;
        match self.kills_by_kind.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, n)) => *n += 1,
            None => self.kills_by_kind.push((kind, 1)),
        }
    }

    pub fn damage_from(&self, source: Source) -> f64 {
        self.damage_by_source
            .iter()
            .find(|(s, _)| *s == source)
            .map_or(0.0, |(_, d)| *d)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SimState {
    pub config: RunConfig,
    pub tick: u64,
    pub phase: RunPhase,
    /// Regions entered before this one.
    pub stage: u32,
    /// Identity of the level this state belongs to.
    pub region: RegionId,
    pub level_seed: u64,
    pub rng: Streams,
    pub player: Player,
    pub enemies: Pool<Enemy>,
    pub projectiles: Pool<Projectile>,
    /// Projectiles by age, the player's and the enemies' apart.
    pub(crate) shots: [AgeQueue; 2],
    pub fields: Pool<Field>,
    pub allies: Pool<Ally>,
    pub pickups: Pool<Pickup>,
    /// One entry per site of the level, in the same order.
    pub sites: Vec<SiteState>,
    pub objective: Objective,
    /// Item choices waiting for the player, first one first.
    pub choices: Vec<ItemChoice>,
    pub director: Director,
    pub boss: Option<BossFight>,
    pub exit_open: bool,
    pub stats: RunStats,
    pub effects: VecDeque<QueuedEffect>,
    /// Multiplies prices and coin rewards alike; fixed on entering a level.
    pub price_scale: f32,
    /// Stage of the merchant this run is bound to, where only one will deal.
    pub merchant_stage: Option<u32>,
    /// What the orchard keeps, as this run has changed it.
    pub legacy: Legacy,
    pub(crate) nav_goal: Option<(u32, u32)>,
    pub(crate) next_serial: u64,
}

impl SimState {
    pub(crate) fn new(config: RunConfig, level: &pa_world::Level) -> SimState {
        let legacy = config.legacy.clone();
        let player = Player::new(config.character.def(), level.player_start, level.player_yaw);
        SimState {
            rng: Streams::new(config.seed),
            config,
            tick: 0,
            phase: RunPhase::Exploring,
            stage: 0,
            region: level.region,
            level_seed: level.seed,
            player,
            enemies: Pool::new(MAX_ENEMIES),
            projectiles: Pool::new(MAX_PROJECTILES),
            shots: Default::default(),
            fields: Pool::new(MAX_FIELDS),
            allies: Pool::new(MAX_ALLIES),
            pickups: Pool::new(MAX_PICKUPS),
            sites: Vec::new(),
            objective: Objective::default(),
            choices: Vec::new(),
            director: Director::new(),
            boss: None,
            exit_open: false,
            stats: RunStats::default(),
            effects: VecDeque::new(),
            price_scale: 1.0,
            merchant_stage: None,
            legacy,
            nav_goal: None,
            next_serial: 0,
        }
    }

    pub fn player_alive(&self) -> bool {
        self.phase != RunPhase::Dead
    }

    pub(crate) fn take_serial(&mut self) -> u64 {
        self.next_serial += 1;
        self.next_serial
    }
}
