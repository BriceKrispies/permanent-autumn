//! The encounter director: spends a budget on groups of enemies in waves of tension and rest.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::enemy::{self, Arrival, EliteKind, EnemyKind};
use crate::events::SimEvent;
use crate::math::{flat, flat_distance, forward, ticks};
use crate::sim::Sim;
use crate::state::RunPhase;
use crate::{DT, TICK_HZ};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pacing {
    /// Spending freely until the level is tense enough.
    BuildUp,
    /// Tense: only keeps the pressure up.
    Peak,
    /// Nothing new arrives.
    Rest,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub kind: EnemyKind,
    pub count: u32,
    pub elite: Option<EliteKind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Director {
    /// Off for the developer sandbox and tests.
    pub enabled: bool,
    pub credits: f32,
    pub pacing: Pacing,
    /// Ticks since the pacing last changed.
    pub clock: u32,
    /// The next group, saved up for.
    pub plan: Option<Plan>,
}

impl Director {
    pub fn new() -> Director {
        Director {
            enabled: true,
            credits: 30.0,
            pacing: Pacing::BuildUp,
            clock: 0,
            plan: None,
        }
    }
}

impl Default for Director {
    fn default() -> Self {
        Self::new()
    }
}

/// Most enemies the director keeps alive; the rest of the pool is for bosses, shrines and objectives.
const POPULATION: usize = 36;
const PEAK_SECONDS: f32 = 11.0;
const REST_SECONDS: f32 = 5.0;
/// Enemies further away than this are taken back and their price refunded.
const FORGET: f32 = 85.0;
/// Nobody arrives closer than this, whatever the effect.
const MIN_DISTANCE: f32 = 12.0;
pub(crate) const RISE_SECONDS: f32 = 1.3;
const ELITE_PRICE: f32 = 3.0;
/// A run begins in peace, until the player sets out or this long has passed.
const PEACE_SECONDS: f32 = 14.0;
const SET_OUT: f32 = 9.0;
/// The first fights are small ones; the crowd reaches full size this long into a run.
const EASE_SECONDS: f32 = 80.0;

impl Sim {
    /// Difficulty of the moment: 1 at the start of a run, rising with time and with each region.
    pub fn threat(&self) -> f32 {
        let minutes = self.state.tick as f32 / (60 * TICK_HZ) as f32;
        (1.0 + 0.06 * minutes * self.difficulty().threat_rate)
            * 1.2f32.powi(self.state.stage.min(40) as i32)
    }

    pub(crate) fn step_director(&mut self) {
        if !self.state.director.enabled || self.state.phase != RunPhase::Exploring {
            return;
        }
        let start = self.place.level.player_start;
        let first = self.state.stage == 0;
        if first
            && self.state.tick < u64::from(ticks(PEACE_SECONDS))
            && self.state.enemies.is_empty()
            && flat_distance(self.state.player.pos, start) < SET_OUT
        {
            return;
        }
        self.recall_stragglers();
        let threat = self.threat();
        let active: f32 = self
            .state
            .enemies
            .iter()
            .filter(|(_, e)| e.rewards)
            .map(|(_, e)| e.def().cost)
            .sum();
        let ease = if first {
            0.4 + 0.6 * (self.state.tick as f32 * DT / EASE_SECONDS).min(1.0)
        } else {
            1.0
        };
        let target = 56.0 * (1.0 + 0.25 * (threat - 1.0)) * ease;
        let d = &mut self.state.director;
        d.clock += 1;
        let income = match d.pacing {
            Pacing::BuildUp => 4.2 + 1.0 * threat,
            Pacing::Peak => 2.2 + 0.5 * threat,
            Pacing::Rest => 0.0,
        };
        d.credits = (d.credits + income * DT).min(400.0);
        let next = match d.pacing {
            Pacing::BuildUp if active >= target => Some(Pacing::Peak),
            Pacing::Peak if d.clock >= ticks(PEAK_SECONDS) => Some(Pacing::Rest),
            // Leftovers the player avoids must not hold the next wave up forever.
            Pacing::Rest
                if d.clock >= ticks(REST_SECONDS)
                    && (active < target * 0.35 || d.clock >= ticks(REST_SECONDS * 3.0)) =>
            {
                Some(Pacing::BuildUp)
            }
            _ => None,
        };
        if let Some(pacing) = next {
            d.pacing = pacing;
            d.clock = 0;
            self.events.push(SimEvent::PacingChanged { pacing });
        }
        let spending = match self.state.director.pacing {
            Pacing::BuildUp => true,
            Pacing::Peak => active < target,
            Pacing::Rest => false,
        };
        if spending && self.state.tick.is_multiple_of(20) && self.state.enemies.len() < POPULATION {
            self.spend();
        }
    }

    fn spend(&mut self) {
        let plan = match self.state.director.plan {
            Some(p) => p,
            None => {
                let Some(p) = self.plan_group() else { return };
                self.state.director.plan = Some(p);
                p
            }
        };
        let price = plan.kind.def().cost
            * plan.count as f32
            * if plan.elite.is_some() {
                ELITE_PRICE
            } else {
                1.0
            };
        if self.state.director.credits < price {
            return;
        }
        if self.spawn_group(&plan, self.state.player.pos, None) > 0 {
            self.state.director.credits -= price;
            self.state.director.plan = None;
        }
    }

    /// Picks who comes next. Kinds already present become less likely, which mixes roles by itself.
    pub(crate) fn plan_group(&mut self) -> Option<Plan> {
        let (region, stage) = (self.place.level.region, self.state.stage);
        let options: Vec<_> = enemy::roster()
            .filter(|d| !d.boss && d.from_stage <= stage && d.regions.contains(&region))
            .collect();
        if options.is_empty() {
            return None;
        }
        let weights: Vec<f32> = options
            .iter()
            .map(|d| {
                let present = self
                    .state
                    .enemies
                    .iter()
                    .filter(|(_, e)| e.kind == d.kind)
                    .count();
                d.weight / (1.0 + present as f32 * 0.5)
            })
            .collect();
        let threat = self.threat();
        let rng = &mut self.state.rng.director;
        let def = options[rng.weighted(&weights)];
        let elites = stage > 0 || self.state.config.difficulty.def().early_elites;
        let chance = if elites {
            (0.06 + 0.04 * threat).min(0.5)
        } else {
            0.0
        };
        if rng.chance(chance) {
            return Some(Plan {
                kind: def.kind,
                count: 1,
                elite: Some(*rng.pick(&EliteKind::ALL)),
            });
        }
        let (lo, hi) = def.group;
        let extra = ((threat - 1.0) * 0.4) as u32;
        let count = lo
            + rng.below((hi - lo + 1) as usize) as u32
            + if hi > 1 {
                extra.min(3) + 1
            } else {
                extra.min(1)
            };
        Some(Plan {
            kind: def.kind,
            count,
            elite: None,
        })
    }

    /// Brings a group in around `center`. Returns how many found a place.
    pub(crate) fn spawn_group(&mut self, plan: &Plan, center: Vec3, challenge: Option<u32>) -> u32 {
        let Some(anchor) = self.find_spawn(center) else {
            return 0;
        };
        let mut placed = 0;
        for i in 0..plan.count {
            let spot = if i == 0 {
                Some(anchor)
            } else {
                self.spot_near(anchor)
            };
            let Some(pos) = spot else { continue };
            // Whoever could be seen arriving does so by rising from the ground.
            let rise = if self.sees(pos) { RISE_SECONDS } else { 0.0 };
            let arrival = Arrival {
                elite: plan.elite,
                rise,
                rewards: true,
                challenge,
            };
            if let Some(id) = self.spawn_enemy(plan.kind, pos, arrival) {
                placed += 1;
                // Reinforcements know where to go; only a level's own scenery lies in ambush.
                if challenge.is_some()
                    && let Some(e) = self.state.enemies.get_mut(id)
                {
                    e.awake = true;
                }
            }
        }
        placed
    }

    /// An authored spawn point at a fair distance, or failing that any walkable ground around `center`.
    fn find_spawn(&mut self, center: Vec3) -> Option<Vec3> {
        let me = self.state.player.pos;
        let fair = |p: &Vec3| {
            flat_distance(*p, center) <= 45.0
                && (MIN_DISTANCE + 2.0..=60.0).contains(&flat_distance(*p, me))
        };
        let points: Vec<Vec3> = self
            .place
            .level
            .encounters
            .iter()
            .flat_map(|a| &a.spawn_points)
            .copied()
            .filter(fair)
            .collect();
        if !points.is_empty() {
            return Some(*self.state.rng.director.pick(&points));
        }
        for _ in 0..24 {
            let rng = &mut self.state.rng.director;
            let (turn, reach) = (rng.range(0.0, std::f32::consts::TAU), rng.range(18.0, 40.0));
            if let Some(p) = self.standable(center + forward(turn) * reach).filter(fair) {
                return Some(p);
            }
        }
        None
    }

    fn spot_near(&mut self, anchor: Vec3) -> Option<Vec3> {
        let me = self.state.player.pos;
        (0..8).find_map(|_| {
            let rng = &mut self.state.rng.director;
            let (turn, reach) = (rng.range(0.0, std::f32::consts::TAU), rng.range(1.2, 5.0));
            self.standable(anchor + forward(turn) * reach)
                .filter(|p| flat_distance(*p, me) >= MIN_DISTANCE)
        })
    }

    /// The point on walkable ground at these coordinates, if someone can stand there and reach the player.
    fn standable(&self, p: Vec3) -> Option<Vec3> {
        let nav = &self.place.level.nav;
        let (x, z) = nav.cell_of(p.x, p.z)?;
        let at = Vec3::new(p.x, nav.center(x, z).y, p.z);
        (nav.walkable(p.x, p.z)
            && self.flow.direction(nav, at).is_some()
            && self.place.is_free(at + Vec3::Y * 0.1, 0.5, 1.8, 0.45))
        .then_some(at)
    }

    /// Whether the player could see something standing at `pos`.
    pub(crate) fn sees(&self, pos: Vec3) -> bool {
        let p = &self.state.player;
        let to = pos + Vec3::Y - p.eye();
        // Half of a wide field of view, with a margin for turning.
        let ahead = flat(to).normalize_or_zero().dot(forward(p.yaw)) > 0.4;
        ahead && self.place.segment_clear(p.eye(), pos + Vec3::Y)
    }

    fn recall_stragglers(&mut self) {
        let me = self.state.player.pos;
        for slot in 0..self.state.enemies.slot_count() {
            let Some(id) = self.state.enemies.id_at(slot) else {
                continue;
            };
            let Some(e) = self.state.enemies.get(id) else {
                continue;
            };
            if e.rewards
                && e.challenge.is_none()
                && !e.def().boss
                && flat_distance(e.pos, me) > FORGET
            {
                self.state.director.credits += e.def().cost;
                self.state.enemies.remove(id);
            }
        }
    }
}
