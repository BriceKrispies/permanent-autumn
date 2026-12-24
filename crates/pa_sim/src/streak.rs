//! Chains: kills, hits and feats in quick succession build a value that pays out in coins when it runs dry.
//! (`chain` is about proc chains; this is the player's streak.)

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::TICK_HZ;
use crate::chain::Source;
use crate::character::Skill;
use crate::events::SimEvent;
use crate::ids::EntityId;
use crate::math::flat_distance;
use crate::pickup::PickupKind;
use crate::sim::Sim;
use crate::stats::{Stat, StatBuilder, StatOp};

/// Seconds a chain survives without a gain.
pub const WINDOW_TICKS: u32 = 4 * TICK_HZ;
const KILL: f32 = 1.0;
const ELITE_KILL: f32 = 3.0;
const BOSS_WEAK_POINT: f32 = 5.0;
/// One hit may add this much, and none sooner than `HIT_GAP` ticks after the last.
const HIT: f32 = 0.12;
const HIT_GAP: u64 = 10;
/// Gain multiplier for a means unlike the last few.
const VARIETY: f32 = 1.5;
const MULTI_TICKS: u64 = 36;
const LOW_HEALTH: f32 = 0.3;
const FAR: f32 = 28.0;
/// Coins paid by a chain worth `PAR` value, before the price scale: about one common chest.
const PAR: f32 = 30.0;
const PAY: f32 = 24.0;
const PAY_CAP: f32 = 60.0;
const BURST_PIECES: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tier {
    Spark,
    Kindling,
    Blaze,
    Wildfire,
    Firestorm,
}

impl Tier {
    pub const ALL: [Tier; 5] = [
        Tier::Spark,
        Tier::Kindling,
        Tier::Blaze,
        Tier::Wildfire,
        Tier::Firestorm,
    ];
    /// Value at which each tier begins.
    const FROM: [f32; 5] = [3.0, 8.0, 16.0, 30.0, 55.0];

    pub fn name(self) -> &'static str {
        match self {
            Tier::Spark => "Spark",
            Tier::Kindling => "Kindling",
            Tier::Blaze => "Blaze",
            Tier::Wildfire => "Wildfire",
            Tier::Firestorm => "Firestorm",
        }
    }

    pub fn of(value: f32) -> Option<Tier> {
        Tier::ALL
            .into_iter()
            .zip(Tier::FROM)
            .rev()
            .find(|(_, from)| value >= *from)
            .map(|(t, _)| t)
    }

    /// Share added to move and attack speed.
    pub fn speed_bonus(self) -> f32 {
        [0.02, 0.04, 0.07, 0.10, 0.12][self as usize]
    }

    /// Metres added to the pickup radius.
    pub fn magnet_bonus(self) -> f32 {
        [0.5, 1.0, 1.5, 2.0, 3.0][self as usize]
    }

    /// Share of maximum health returned when a chain of this tier ends.
    fn heal(self) -> f32 {
        match self {
            Tier::Wildfire => 0.05,
            Tier::Firestorm => 0.08,
            _ => 0.0,
        }
    }
}

/// A deed worth calling out, each with its own bonus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Feat {
    /// Three kills within 0.6 s.
    Threefold,
    /// A kill while off the ground.
    OnTheWing,
    /// A kill that struck the weak point.
    ThroughTheHeart,
    /// Dashed through an enemy's attack.
    Slipped,
    /// A kill at low health.
    LastBreath,
    /// Staggered an enemy.
    Unbalanced,
    /// A hit from far away.
    Farshot,
}

const FEATS: usize = 7;

impl Feat {
    pub const ALL: [Feat; FEATS] = [
        Feat::Threefold,
        Feat::OnTheWing,
        Feat::ThroughTheHeart,
        Feat::Slipped,
        Feat::LastBreath,
        Feat::Unbalanced,
        Feat::Farshot,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Feat::Threefold => "Threefold",
            Feat::OnTheWing => "On the wing",
            Feat::ThroughTheHeart => "Through the heart",
            Feat::Slipped => "Slipped through",
            Feat::LastBreath => "Last breath",
            Feat::Unbalanced => "Unbalanced",
            Feat::Farshot => "Far shot",
        }
    }

    fn bonus(self) -> f32 {
        match self {
            Feat::Threefold => 3.0,
            Feat::OnTheWing => 1.5,
            Feat::ThroughTheHeart => 2.0,
            Feat::Slipped => 2.0,
            Feat::LastBreath => 3.0,
            Feat::Unbalanced => 1.0,
            Feat::Farshot => 2.0,
        }
    }

    /// Ticks before the same feat counts again.
    fn rest(self) -> u64 {
        match self {
            Feat::Slipped | Feat::Farshot => 90,
            Feat::Unbalanced => 30,
            _ => 0,
        }
    }
}

/// The means by which a kill was made: a skill, an item effect, an ally or the world.
fn means_of(source: Source) -> u8 {
    match source {
        Source::Skill(Skill::Primary) => 0,
        Source::Skill(Skill::Secondary) => 1,
        Source::Skill(Skill::Ability(i)) => 2 + i.min(3),
        Source::Item(_) => 6,
        Source::Ally(_) => 7,
        Source::Passive | Source::World | Source::Enemy(_) => 8,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Streak {
    pub value: f32,
    /// Ticks left before the chain ends; 0 when there is none.
    pub window: u32,
    pub tier: Option<Tier>,
    /// Means of the last kills, 255 for none.
    recent: [u8; 3],
    kill_ticks: [u64; 3],
    hit_tick: u64,
    boss_tick: u64,
    feat_ready: [u64; FEATS],
}

impl Default for Streak {
    fn default() -> Self {
        Streak {
            value: 0.0,
            window: 0,
            tier: None,
            recent: [255; 3],
            kill_ticks: [0; 3],
            hit_tick: 0,
            boss_tick: 0,
            feat_ready: [0; FEATS],
        }
    }
}

impl Streak {
    pub fn active(&self) -> bool {
        self.window > 0
    }

    /// Share of the window still open.
    pub fn fraction(&self) -> f32 {
        self.window as f32 / WINDOW_TICKS as f32
    }

    /// Adds the tier's bonuses to the stats being built.
    pub(crate) fn apply(&self, b: &mut StatBuilder) {
        if let Some(t) = self.tier.filter(|_| self.active()) {
            b.apply(Stat::MoveSpeed, StatOp::Increase, t.speed_bonus());
            b.apply(Stat::AttackSpeed, StatOp::Increase, t.speed_bonus());
            b.apply(Stat::PickupRadius, StatOp::Add, t.magnet_bonus());
        }
    }

    fn gain(&mut self, amount: f32, feat: Option<Feat>, out: &mut Vec<SimEvent>) {
        self.value += amount;
        self.window = WINDOW_TICKS;
        let tier = Tier::of(self.value);
        let up = tier > self.tier;
        let whole = self.value as u32;
        if feat.is_some() || amount >= 0.5 || up || (self.value - amount) as u32 != whole {
            out.push(SimEvent::ChainGrew {
                value: whole,
                tier,
                feat,
            });
        }
        if let Some(t) = tier.filter(|_| up) {
            out.push(SimEvent::ChainTier { tier: t });
        }
        self.tier = tier;
    }

    fn feat_ok(&mut self, feat: Feat, tick: u64) -> bool {
        let slot = &mut self.feat_ready[feat as usize];
        let ok = tick >= *slot;
        if ok {
            *slot = tick + feat.rest();
        }
        ok
    }
}

/// What the player was doing at the end of the tick.
struct Facts {
    tick: u64,
    pos: Vec3,
    airborne: bool,
    low: bool,
    dashing: bool,
}

impl Sim {
    /// Reads the tick's events into the chain and ends it when its window has run out.
    pub(crate) fn step_streak(&mut self) {
        if !self.state.player_alive() {
            self.end_streak(false);
            return;
        }
        let p = &self.state.player;
        let facts = Facts {
            tick: self.state.tick,
            pos: p.pos,
            airborne: !p.grounded,
            low: p.health < p.max_health() * LOW_HEALTH,
            dashing: p.dash.is_some(),
        };
        let bosses: Vec<EntityId> = self
            .state
            .enemies
            .iter()
            .filter(|(_, e)| e.def().boss)
            .map(|(id, _)| id)
            .collect();
        let mut streak = std::mem::take(&mut self.state.player.streak);
        let mut out = Vec::new();
        observe(&mut streak, &facts, &self.events, &bosses, &mut out);
        let ended = streak.active() && {
            streak.window -= 1;
            streak.window == 0
        };
        let best = self.state.stats.best_chain.max(streak.value as u32);
        self.state.stats.best_chain = best;
        self.state.player.streak = streak;
        self.events.extend(out);
        if ended {
            self.end_streak(true);
        }
    }

    /// Pays the chain out and starts over. A chain cut short by death pays nothing.
    fn end_streak(&mut self, pay: bool) {
        let s = std::mem::take(&mut self.state.player.streak);
        if s.value <= 0.0 {
            return;
        }
        let tier = s.tier.filter(|_| pay);
        let coins = match tier {
            Some(_) => {
                let worth = PAY * (s.value / PAR).powf(1.15);
                (worth.min(PAY_CAP) * self.state.price_scale).round() as u32
            }
            None => 0,
        };
        let best = self.state.stats.best_chain.max(s.value as u32);
        self.state.stats.best_chain = best;
        self.events.push(SimEvent::ChainEnded {
            value: s.value as u32,
            best,
            coins,
        });
        if coins > 0 {
            let at = self.state.player.pos + Vec3::Y;
            let pieces = coins.min(BURST_PIECES);
            for i in 0..pieces {
                let share = coins / pieces + if i == 0 { coins % pieces } else { 0 };
                self.drop_pickup(PickupKind::Coins(share), at);
            }
        }
        let heal = tier.map_or(0.0, Tier::heal);
        if heal > 0.0 {
            let amount = self.state.player.max_health() * heal;
            self.heal_player(amount, Source::World, crate::chain::ProcChain::root(1.0));
        }
    }
}

fn observe(
    s: &mut Streak,
    f: &Facts,
    events: &[SimEvent],
    bosses: &[EntityId],
    out: &mut Vec<SimEvent>,
) {
    let tick = f.tick;
    let weak = |id: EntityId| {
        events
            .iter()
            .any(|e| matches!(e, SimEvent::WeakPointHit { target, .. } if *target == id))
    };
    for e in events {
        match e {
            SimEvent::EnemyDied {
                id,
                elite,
                source,
                kind,
                ..
            } => {
                let means = means_of(*source);
                let mut gain = if kind.def().boss || elite.is_some() {
                    ELITE_KILL
                } else {
                    KILL
                };
                if !s.recent.contains(&means) {
                    gain *= VARIETY;
                }
                s.recent.rotate_right(1);
                s.recent[0] = means;
                s.kill_ticks.rotate_right(1);
                s.kill_ticks[0] = tick;
                let mut feats = Vec::new();
                if s.kill_ticks[2] > 0 && tick - s.kill_ticks[2] <= MULTI_TICKS {
                    feats.push(Feat::Threefold);
                    s.kill_ticks = [0; 3];
                }
                if f.airborne {
                    feats.push(Feat::OnTheWing);
                }
                if weak(*id) {
                    feats.push(Feat::ThroughTheHeart);
                }
                if f.low {
                    feats.push(Feat::LastBreath);
                }
                s.gain(gain, None, out);
                for feat in feats {
                    if s.feat_ok(feat, tick) {
                        s.gain(feat.bonus(), Some(feat), out);
                    }
                }
            }
            SimEvent::EnemyHurt {
                pos,
                depth: 0,
                killed,
                source: Source::Skill(_),
                ..
            } if s.active() => {
                if !killed && tick >= s.hit_tick + HIT_GAP {
                    s.hit_tick = tick;
                    s.gain(HIT, None, out);
                }
                if flat_distance(*pos, f.pos) > FAR && s.feat_ok(Feat::Farshot, tick) {
                    s.gain(Feat::Farshot.bonus(), Some(Feat::Farshot), out);
                }
            }
            SimEvent::WeakPointHit { target, .. }
                if bosses.contains(target) && tick >= s.boss_tick + 30 =>
            {
                s.boss_tick = tick;
                s.gain(BOSS_WEAK_POINT, Some(Feat::ThroughTheHeart), out);
            }
            SimEvent::EnemyStaggered { .. } if s.active() && s.feat_ok(Feat::Unbalanced, tick) => {
                s.gain(Feat::Unbalanced.bonus(), Some(Feat::Unbalanced), out);
            }
            SimEvent::EnemyAttackReleased { pos, .. }
                if f.dashing
                    && s.active()
                    && flat_distance(*pos, f.pos) < 6.0
                    && s.feat_ok(Feat::Slipped, tick) =>
            {
                s.gain(Feat::Slipped.bonus(), Some(Feat::Slipped), out);
            }
            _ => {}
        }
    }
}
