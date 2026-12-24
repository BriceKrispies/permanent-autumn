//! Decides from what was seen, heard and remembered. It gets percepts, the chart and the own body, never the
//! simulation: nothing in this module or in those it uses names `pa_sim::Sim`.

use glam::{Vec2, Vec3};
use pa_sim::math::{angle_delta, flat, flat_distance, forward, yaw_of};
use pa_sim::sites::ObjectiveTask;
use pa_world::{Rng, SiteKind};

use crate::errands::{Aim, Errands, Goal, REACH};
use crate::eyes::{Body, Chart, Percept};
use crate::fight::{Fight, Pull, Style, sight};
use crate::hands::{Intent, Press};
use crate::memory::Memory;
use crate::travel::{Roads, STRANDED, Walk, Way};

/// Seconds without a kill, harm done or ground gained after which it breaks off, and the same without counting harm:
/// foes that shield and heal each other can be struck for ever.
const IN_VAIN: u64 = 20 * 60;
const IN_VAIN_ANYWAY: u64 = 50 * 60;

struct Gain {
    kills: u32,
    dealt: f32,
    left: f32,
    /// When anything last went forward, and when anything but harm did.
    at: u64,
    ground: u64,
}

pub struct Mind {
    pub memory: Memory,
    pub fight: Fight,
    pub errands: Errands,
    style: Style,
    lag: u64,
    roads: Option<Roads>,
    arena: (Vec3, f32),
    walk: Walk,
    rng: Rng,
    pub stage: u32,
    /// Whether the feet did what the way asked for last time.
    followed: bool,
    gain: Gain,
    /// Goes on without fighting until then.
    onward: u64,
    /// Where to stand for the goal, with the failures it was chosen after.
    stand: Option<(Aim, u32, Vec3)>,
    /// Ticks at the goal without the goal being done, and when the hand last reached out.
    waiting: u32,
    reached: u64,
    glance: f32,
    stranded: bool,
    layout: u32,
    pub note: String,
}

impl Mind {
    pub fn new(seed: u64, hero: pa_sim::CharacterId, lag: u64) -> Mind {
        Mind {
            memory: Memory::default(),
            fight: Fight::new(),
            errands: Errands::default(),
            style: Style::of(hero),
            lag,
            roads: None,
            arena: (Vec3::ZERO, 0.0),
            walk: Walk::default(),
            rng: Rng::new(seed).fork("mind"),
            stage: 0,
            followed: false,
            gain: Gain {
                kills: 0,
                dealt: 0.0,
                left: f32::MAX,
                at: 0,
                ground: 0,
            },
            onward: 0,
            stand: None,
            waiting: 0,
            reached: 0,
            glance: 0.0,
            stranded: false,
            layout: 0,
            note: String::new(),
        }
    }

    pub fn enter(&mut self, chart: &Chart, tick: u64, stage: u32) {
        self.memory.clear();
        self.fight.reset();
        self.errands.enter(tick, stage);
        self.roads = Some(Roads::new(chart));
        self.arena = chart.arena;
        self.layout = chart.layout;
        self.walk = Walk::default();
        self.stage = stage;
        self.stand = None;
        self.onward = 0;
        self.gain = Gain {
            kills: 0,
            dealt: 0.0,
            left: f32::MAX,
            at: tick,
            ground: tick,
        };
    }

    pub fn notice(&mut self, p: Percept, b: &Body) {
        self.memory.take(p, b.pos);
        self.memory.picked(b.pos);
    }

    pub fn act(&mut self, b: &Body) -> Intent {
        let mut out = Intent {
            look: Vec2::new(b.yaw, 0.0),
            calm: true,
            ..Intent::default()
        };
        let Some(mut roads) = self.roads.take() else {
            return out;
        };
        self.memory.walk(b);
        self.decide(b, &mut roads, &mut out);
        self.roads = Some(roads);
        out
    }

    fn decide(&mut self, b: &Body, roads: &mut Roads, out: &mut Intent) {
        if b.tick.is_multiple_of(9) || self.fight.known(&self.memory).is_none() {
            self.fight.choose(&self.memory, b, &self.style, self.lag);
        }
        let boss = self.memory.view.as_ref().and_then(|v| v.boss);
        let onward = b.tick < self.onward && boss.is_none();
        let target = self.fight.known(&self.memory).copied();
        let gap = |p: Vec3| flat_distance(p, b.pos);
        let fighting = target.is_some_and(|t| {
            let d = gap(t.foe.pos);
            let seen = t.seen + self.lag + 60 >= b.tick || d < 6.0;
            seen && (!onward || d < 5.0)
        });
        let target = target.filter(|_| fighting || boss.is_some());

        // The goal, and the way there.
        if boss.is_none() {
            self.errands.think(&self.memory, b, roads, fighting);
        } else {
            self.errands.goal = self.heal_in_reach(b);
        }
        let mut pull = Pull::default();
        let mut look = None;
        let mut jump = false;
        if let Some(goal) = self.errands.goal {
            self.go(
                goal, b, roads, fighting, &mut pull, &mut look, &mut jump, out,
            );
        } else {
            self.followed = false;
        }
        if boss.is_some() {
            if self.errands.goal.is_some() {
                pull.weight = pull.weight.max(3.0);
            }
            pull.leash = Some((self.arena.0, self.arena.1 - 3.0));
            if gap(self.arena.0) > self.arena.1 - 3.0 {
                pull.dir = flat(self.arena.0 - b.pos).normalize_or_zero();
                pull.weight = 3.0;
            }
        } else if let Some(d) = self.errands.defended(&self.memory) {
            pull.leash = Some((d.pos, 10.0));
        } else if let Some(s) = self
            .memory
            .sites
            .iter()
            .find(|s| s.kind == SiteKind::ChallengeShrine && s.running)
        {
            pull.leash = Some((s.pos, 24.0));
        }
        self.keep_account(b, boss.is_some());

        // The eyes, and what the hands do with them.
        if let Some(t) = &target {
            let aim = self.fight.aim(t, &self.memory, b, &self.style);
            let near = gap(t.foe.pos) < 12.0;
            if !onward || near {
                out.look = sight(b, aim);
                out.calm = false;
                self.fight.strike(t, aim, &self.memory, b, self.lag, out);
            }
        }
        if target.is_none() || out.calm {
            out.look = self.look_about(b, look);
        }

        // The feet. In quiet ground they simply follow the way.
        let quiet = target.is_none()
            && self.memory.shots.is_empty()
            && self.memory.areas.is_empty()
            && self.memory.near(b.pos, 16.0) == 0;
        if quiet {
            self.fight.danger = 0.0;
            if pull.weight > 0.0 && !pull.stand {
                let turn = -angle_delta(b.yaw, yaw_of(pull.dir));
                let eighth = (turn / std::f32::consts::FRAC_PI_4).round() as i32;
                out.step = Some(eighth.rem_euclid(8) as u8);
            }
        } else {
            self.fight.steer(
                &self.memory,
                b,
                roads,
                &self.style,
                &pull,
                &mut self.rng,
                out,
            );
        }
        out.jump |= jump && b.grounded;
        // Following the way or not decides whether standing still counts as being stuck.
        if let Some(s) = out.step
            && pull.weight >= 2.0
        {
            let dir = forward(b.yaw - f32::from(s) * std::f32::consts::FRAC_PI_4);
            self.followed = dir.dot(pull.dir) > 0.5;
        } else {
            self.followed = false;
        }
    }

    /// Healing worth a detour while the boss is up.
    fn heal_in_reach(&self, b: &Body) -> Option<Goal> {
        if b.share() > 0.6 {
            return None;
        }
        self.memory
            .loot
            .iter()
            .filter(|l| matches!(l.0.kind, pa_sim::pickup::PickupKind::Heal(_)))
            .filter(|l| flat_distance(l.0.pos, self.arena.0) < self.arena.1 - 2.0)
            .min_by(|x, y| flat_distance(x.0.pos, b.pos).total_cmp(&flat_distance(y.0.pos, b.pos)))
            .map(|l| Goal {
                aim: Aim::Loot(l.0.id),
                pos: l.0.pos,
                since: b.tick,
            })
    }

    #[allow(clippy::too_many_arguments)]
    fn go(
        &mut self,
        goal: Goal,
        b: &Body,
        roads: &mut Roads,
        fighting: bool,
        pull: &mut Pull,
        look: &mut Option<Vec3>,
        jump: &mut bool,
        out: &mut Intent,
    ) {
        let (to, near) = match goal.aim {
            Aim::Rest => {
                self.errands.resting();
                self.gain.at = b.tick;
                self.gain.ground = b.tick;
                self.waiting = 0;
                return;
            }
            Aim::Loot(_) => (goal.pos, 0.6),
            Aim::Site(n, _) => {
                let fails = self.errands.fails(n);
                let known = self
                    .stand
                    .filter(|s| s.0 == goal.aim && s.1 == fails)
                    .map(|s| s.2);
                let spot = known.unwrap_or_else(|| {
                    roads.survey(b);
                    let all = roads.stands(goal.pos, REACH);
                    let p = all.get(fails as usize % all.len().max(1)).copied();
                    let p = p.unwrap_or(goal.pos);
                    self.stand = Some((goal.aim, fails, p));
                    p
                });
                (spot, 0.9)
            }
        };
        let secs = (b.tick - self.gain.ground.min(b.tick)) as f32 / 60.0;
        let weight = if !fighting {
            6.0
        } else if b.tick < self.onward {
            4.0
        } else {
            (0.5 + 0.05 * secs).min(3.0)
        };
        // In reach already, whatever the spot chosen: the prompt says so.
        let prompt = self.memory.view.as_ref().and_then(|v| v.prompt);
        let served = match goal.aim {
            Aim::Site(n, _) => prompt.filter(|p| p.site == n),
            _ => None,
        };
        if let Some(d) = self.errands.defended(&self.memory)
            && goal.aim == Aim::Site(d.site, d.kind)
        {
            self.waiting = 0;
            self.gain.at = b.tick;
            self.gain.ground = b.tick;
            if flat_distance(d.pos, b.pos) > 8.0 {
                // Back by the way there is, not straight at a wall.
                if let Way::Go {
                    dir,
                    ahead,
                    jump: j,
                } = self.walk.step(roads, b, to, 2.0, self.followed)
                {
                    pull.dir = dir;
                    pull.weight = 5.0;
                    *look = Some(ahead);
                    *jump = j;
                }
            }
            return;
        }
        if let Some(p) = served {
            self.waiting += 1;
            pull.stand = true;
            *look = Some(goal.pos + Vec3::Y * 0.8);
            match p.task {
                Some(ObjectiveTask::Hold { .. }) => {
                    if self.fight.danger < 0.7 {
                        out.interact = Press::Hold;
                    } else {
                        pull.stand = false;
                    }
                }
                // One short press, then a pause to see what came of it.
                _ => {
                    if b.tick > self.reached + 48 {
                        self.reached = b.tick;
                    }
                    if b.tick < self.reached + 6 {
                        out.interact = Press::Tap;
                    }
                }
            }
            if p.kind == SiteKind::Cask && (p.denied || self.waiting > 60 * 7) {
                self.waiting = 0;
                self.errands.put_off(b.tick);
            } else if p.denied || self.waiting > 60 * 9 {
                self.note = format!(
                    "{:?} {} at {:.1}: {}",
                    p.kind,
                    p.site,
                    goal.pos,
                    if p.denied {
                        "refused"
                    } else {
                        "nothing came of it"
                    }
                );
                self.waiting = 0;
                self.errands.put_off(b.tick);
            }
            return;
        }
        match self.walk.step(roads, b, to, near, self.followed) {
            Way::Go {
                dir,
                ahead,
                jump: j,
            } => {
                self.waiting = self.waiting.saturating_sub(1);
                let off = self.walk.note == STRANDED;
                if off && !self.stranded {
                    self.note = format!(
                        "off the walkable ground at {:.1}, layout {}",
                        b.pos, self.layout
                    );
                }
                self.stranded = off;
                pull.dir = dir;
                pull.weight = weight;
                *look = Some(ahead);
                *jump = j;
            }
            Way::There => {
                self.waiting += 1;
                *look = Some(goal.pos + Vec3::Y * 0.8);
                if let Aim::Loot(id) = goal.aim {
                    if self.waiting > 50 {
                        self.memory.loot.retain(|l| l.0.id != id);
                        self.errands.put_off(b.tick);
                        self.waiting = 0;
                    }
                } else if self.waiting > 60 {
                    self.note = format!("no prompt for {:?} from {to:.1}", goal.aim);
                    self.waiting = 0;
                    self.errands.put_off(b.tick);
                }
            }
            Way::Lost => {
                self.note = format!(
                    "lost at {:.1} on the way to {:?} at {:.1}, layout {}: {}",
                    b.pos, goal.aim, goal.pos, self.layout, self.walk.note
                );
                self.waiting = 0;
                self.errands.put_off(b.tick);
            }
        }
    }

    /// Breaks off what leads nowhere: no kill, no harm done, no ground gained.
    fn keep_account(&mut self, b: &Body, boss: bool) {
        let g = &mut self.gain;
        if self.memory.kills > g.kills {
            g.kills = self.memory.kills;
            g.at = b.tick;
            g.ground = b.tick;
        }
        if self.memory.dealt > g.dealt + 1.0 {
            g.dealt = self.memory.dealt;
            g.at = b.tick;
        }
        let left = self.walk.left();
        if left < g.left - 1.0 || left > g.left + 25.0 {
            if left < g.left {
                g.at = b.tick;
                g.ground = b.tick;
            }
            g.left = left;
        }
        if boss {
            g.ground = b.tick;
        }
        let vain = b.tick > g.at + IN_VAIN || b.tick > g.ground + IN_VAIN_ANYWAY;
        if vain {
            g.at = b.tick;
            g.ground = b.tick;
            if !boss {
                let who = self.fight.known(&self.memory).map(|k| k.foe.kind);
                self.note = format!("breaks off at {:.1}: no gain against {who:?}", b.pos);
                self.onward = b.tick + 14 * 60;
                for k in &self.memory.foes {
                    self.fight.ignored.push((k.foe.id, b.tick + 25 * 60));
                }
                self.fight.drop_target(b.tick, 25);
            }
        }
    }

    /// Where to look when there is nobody to aim at.
    fn look_about(&mut self, b: &Body, ahead: Option<Vec3>) -> Vec2 {
        let level = |dir: Vec3| Vec2::new(yaw_of(dir), -0.04);
        if let Some((dir, at)) = self.memory.wound
            && b.tick < at + self.lag + 50
            && dir.length_squared() > 0.1
        {
            return level(dir);
        }
        // Where a fight is certain, it looks for the farther ones too.
        let boss = self.memory.view.as_ref().is_some_and(|v| v.boss.is_some());
        let far = if boss || self.errands.defended(&self.memory).is_some() {
            60.0
        } else {
            15.0
        };
        let near = self
            .memory
            .foes
            .iter()
            .map(|k| k.at(b.tick))
            .chain(self.memory.strangers.iter().copied())
            .filter(|p| flat_distance(*p, b.pos) < far)
            .min_by(|x, y| flat_distance(*x, b.pos).total_cmp(&flat_distance(*y, b.pos)));
        if let Some(p) = near
            && (b.tick >= self.onward || flat_distance(p, b.pos) < 5.0)
        {
            return level(p - b.pos);
        }
        if b.tick < self.memory.noise_at + 60 && self.memory.noise_at > 0 && ahead.is_none() {
            return level(-forward(b.yaw));
        }
        match ahead {
            Some(p) => {
                let d = flat(p - b.pos);
                if d.length() < 0.4 {
                    return Vec2::new(b.yaw, -0.05);
                }
                let rise = (p.y - b.pos.y).clamp(-6.0, 6.0) / d.length().max(4.0);
                Vec2::new(yaw_of(d), rise.atan().clamp(-0.6, 0.5) - 0.05)
            }
            None => {
                if b.tick.is_multiple_of(100) {
                    self.glance = b.yaw + self.rng.range(-2.4, 2.4);
                }
                Vec2::new(self.glance, -0.03)
            }
        }
    }

    /// One line on what it is up to.
    pub fn say(&self, b: &Body) -> String {
        let goal = self.errands.goal.map_or("nothing".into(), |g| {
            format!(
                "{:?} at ({:.0} {:.0} {:.0})",
                g.aim, g.pos.x, g.pos.y, g.pos.z
            )
        });
        let foe = self.fight.known(&self.memory).map_or("nobody".into(), |k| {
            format!(
                "{:?} {:.0} m {:.0}% {:?}",
                k.foe.kind,
                flat_distance(k.foe.pos, b.pos),
                k.foe.life * 100.0,
                k.foe.pose
            )
        });
        format!(
            "at ({:.1} {:.1} {:.1}) hp {:.0}/{:.0}+{:.0} coins {} | goal {goal}, {:.0} m left {} | foe {foe}, {} near, danger {:.1}{}",
            b.pos.x,
            b.pos.y,
            b.pos.z,
            b.health,
            b.max_health,
            b.shield,
            b.coins,
            self.walk.left().min(9999.0),
            self.walk.note,
            self.memory.near(b.pos, 25.0),
            self.fight.danger,
            if b.tick < self.onward {
                " | goes on"
            } else {
                ""
            },
        )
    }
}
