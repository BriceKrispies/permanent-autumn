//! Two players. `player::Player` is the artificial one: it sees, reacts and moves its hands as a person does.
//! `Bot`, the oracle, reads the simulation and serves balance work.
//!
//! What follows here is the oracle: it plays through the same input a person has, looks with a limited hand, dodges
//! what it notices, collects, buys, finds the way and rings the bell.

pub mod errands;
pub mod eyes;
pub mod fight;
pub mod hands;
pub mod memory;
pub mod mind;
pub mod player;
pub mod tape;
pub mod travel;

use glam::{Vec2, Vec3};
use pa_sim::enemy::attack::Pattern;
use pa_sim::events::Side;
use pa_sim::field::FieldKind;
use pa_sim::items::{self, Rarity};
use pa_sim::legacy::{CASK_CAP, Growth};
use pa_sim::math::{aim_dir, angle_delta, flat, forward, right, yaw_of};
use pa_sim::nav::{FlowField, goal_near, line_walkable};
use pa_sim::pickup::PickupKind;
use pa_sim::{
    ActionKind, Buttons, CharacterId, Command, DT, EntityId, Input, Phase, RunPhase, Sim, Skill,
};
use pa_world::{Rng, SiteKind};

/// How well it plays.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    /// Radians per second the view can turn.
    pub turn: f32,
    /// Aiming error in radians.
    pub error: f32,
    /// Share of attacks it notices and evades.
    pub care: f32,
}

impl Hand {
    pub const FAIR: Hand = Hand {
        turn: 6.0,
        error: 0.035,
        care: 0.6,
    };
    pub const GOOD: Hand = Hand {
        turn: 9.0,
        error: 0.015,
        care: 0.9,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Goal {
    Site(u32),
    Pickup(EntityId),
    Roam(Vec3),
}

pub struct Bot {
    hand: Hand,
    rng: Rng,
    yaw: f32,
    pitch: f32,
    wobble: Vec2,
    goal: Option<Goal>,
    flow: FlowField,
    flow_to: Option<(u32, u32)>,
    level: u64,
    /// Sites given up in this region.
    skip: Vec<u32>,
    target: Option<EntityId>,
    side: f32,
    /// Best distance to the goal so far and ticks since it improved.
    best: f32,
    idle: u32,
    detour: u32,
    /// Attacks already judged: attacker, start tick, and whether it will be evaded.
    judged: Vec<(EntityId, u64, bool)>,
    last: Buttons,
    pub log: Vec<String>,
    /// Ticks the current goal has been held.
    age: u32,
}

impl Bot {
    pub fn new(seed: u64, hand: Hand) -> Bot {
        Bot {
            hand,
            rng: Rng::new(seed).fork("bot"),
            yaw: 0.0,
            pitch: 0.0,
            wobble: Vec2::ZERO,
            goal: None,
            flow: FlowField::default(),
            flow_to: None,
            level: 0,
            skip: vec![],
            target: None,
            side: 1.0,
            best: f32::MAX,
            idle: 0,
            detour: 0,
            judged: vec![],
            last: Buttons::NONE,
            log: vec![],
            age: 0,
        }
    }

    pub fn input(&mut self, sim: &Sim) -> Input {
        let s = &sim.state;
        let me = s.player.pos;
        if self.level != s.level_seed {
            self.level = s.level_seed;
            self.goal = None;
            self.flow_to = None;
            self.skip.clear();
            self.yaw = s.player.yaw;
            self.pitch = 0.0;
        }
        let mut input = Input {
            yaw: self.yaw,
            pitch: self.pitch,
            ..Default::default()
        };
        if let Some(c) = sim.pending_choice() {
            let rank = |i: &pa_sim::ItemId| items::def(*i).rarity as u32;
            let n = c.options.len();
            let start = self.rng.range(0.0, n as f32) as usize % n.max(1);
            let best = (0..n)
                .map(|k| (k + start) % n)
                .max_by_key(|k| rank(&c.options[*k]));
            input.command = best.map(|k| Command::ChooseItem(k as u8));
            return input;
        }
        if matches!(s.phase, RunPhase::Dead | RunPhase::Won | RunPhase::Leaving) {
            return input;
        }
        self.age += 1;
        self.choose_target(sim);
        let mut dir = Vec3::ZERO;
        let mut look = None;
        let fight = self
            .target
            .and_then(|t| s.enemies.get(t).map(|e| (t, e)))
            .filter(|(_, e)| !e.invulnerable());
        let busy = self.work(sim, &mut input);
        if let Some((_, e)) = fight {
            look = Some(self.aim_at(sim, e));
            if !busy {
                dir = self.dance(sim, e);
            }
        }
        let quiet = s.boss.is_none() && fight.is_none_or(|(_, e)| e.pos.distance(me) > 26.0);
        // A boss that nothing can harm for the moment, or that is out of sight, is kept in view all the same.
        if fight.is_none()
            && let Some(e) = s.boss.and_then(|b| s.enemies.get(b.enemy))
        {
            look = Some(self.aim_at(sim, e));
            dir = if sim.place().segment_clear(s.player.eye(), e.center()) {
                self.dance(sim, e)
            } else {
                self.towards(sim, e.pos).unwrap_or(Vec3::ZERO)
            };
        }
        if quiet && !busy {
            self.choose_goal(sim);
            if let Some(d) = self.way(sim) {
                dir = d;
                input.buttons.set(Buttons::SPRINT, true);
            }
        }
        let danger = self.evade(sim);
        if let Some((d, urgent)) = danger {
            dir = d;
            let ready = s.player.abilities[2].charges > 0;
            if urgent && ready && sim.character().abilities[2].cost <= s.player.resource {
                self.press(&mut input, Buttons::ABILITY_SHIFT);
            }
            input.buttons.set(Buttons::SPRINT, false);
        }
        // No blow is worse than staying out in the cold.
        if !danger.is_some_and(|d| d.1)
            && let Some(d) = self.shelter(sim)
        {
            dir = d;
            input.buttons.set(Buttons::SPRINT, true);
        }
        if self.jump(sim, dir) {
            self.press(&mut input, Buttons::JUMP);
        }
        self.turn(sim, look.unwrap_or_else(|| self.ahead(me, dir)));
        input.yaw = self.yaw;
        input.pitch = self.pitch;
        if dir != Vec3::ZERO {
            let d = dir.normalize_or_zero();
            input.move_axis = Vec2::new(d.dot(right(self.yaw)), d.dot(forward(self.yaw)));
        }
        if let Some((_, e)) = fight {
            self.attack(sim, e, danger.is_some_and(|d| d.1), &mut input);
        }
        self.last = input.buttons;
        input
    }

    /// A button that must be let go between presses.
    fn press(&self, i: &mut Input, b: Buttons) {
        i.buttons.set(b, !self.last.has(b));
    }

    fn ahead(&self, _me: Vec3, dir: Vec3) -> (f32, f32) {
        if dir.length_squared() > 0.01 {
            (yaw_of(dir), -0.05)
        } else {
            (self.yaw, self.pitch * 0.9)
        }
    }

    fn turn(&mut self, _sim: &Sim, to: (f32, f32)) {
        let k = self.hand.error * 0.12;
        let r = Vec2::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
        self.wobble = self.wobble * 0.97 + r * k * 2.0;
        let step = self.hand.turn * DT;
        let dy = angle_delta(self.yaw, to.0 + self.wobble.x);
        self.yaw += (dy * 0.35).clamp(-step, step);
        let dp = to.1 + self.wobble.y - self.pitch;
        self.pitch = (self.pitch + (dp * 0.35).clamp(-step, step)).clamp(-1.5, 1.5);
    }

    fn choose_target(&mut self, sim: &Sim) {
        let s = &sim.state;
        let eye = s.player.eye();
        let hold = s.tick % 12 != 0
            && self
                .target
                .is_some_and(|t| s.enemies.get(t).is_some_and(|e| e.health > 0.0));
        if hold {
            return;
        }
        let mut best: Option<(f32, EntityId)> = None;
        for (id, e) in s.enemies.iter() {
            let d = e.pos.distance(eye);
            if !e.awake || d > 45.0 || !sim.place().segment_clear(eye, e.center()) {
                continue;
            }
            let mut score = d + e.health / e.max_health.max(1.0) * 4.0;
            if self.target == Some(id) {
                score -= 5.0;
            }
            if e.action.is_attacking() {
                score -= 3.0;
            }
            if best.is_none_or(|(b, _)| score < b) {
                best = Some((score, id));
            }
        }
        self.target = best.map(|b| b.1);
    }

    fn aim_at(&mut self, sim: &Sim, e: &pa_sim::enemy::Enemy) -> (f32, f32) {
        let p = &sim.state.player;
        let eye = p.eye();
        let speed = match sim.state.config.character {
            CharacterId::Huntsman => 62.0,
            CharacterId::Reaper => 1000.0,
            _ => 48.0,
        };
        let weak = sim.weak_point().filter(|_| e.def().boss);
        let mut at = weak.unwrap_or_else(|| e.center());
        let t = at.distance(eye) / speed;
        at += e.vel * t;
        let d = at - eye;
        (yaw_of(d), (d.y).atan2(flat(d).length().max(0.01)))
    }

    /// Movement while fighting: keep the right distance and circle.
    fn dance(&mut self, sim: &Sim, e: &pa_sim::enemy::Enemy) -> Vec3 {
        let p = &sim.state.player;
        let to = flat(e.pos - p.pos);
        let d = to.length().max(0.01);
        let to = to / d;
        let (near, far) = match sim.state.config.character {
            CharacterId::Reaper => (1.2, 2.3),
            CharacterId::Huntsman => (11.0, 19.0),
            CharacterId::Scarecrow => (8.0, 14.0),
            CharacterId::OrchardWitch => (8.0, 15.0),
        };
        let near = near + e.def().radius;
        let far = far + e.def().radius;
        if self.rng.chance(DT * 0.5) {
            self.side = -self.side;
        }
        let around = Vec3::new(-to.z, 0.0, to.x) * self.side;
        let mut dir = around * if d < 4.0 { 0.5 } else { 0.9 };
        if d > far {
            dir = to + around * 0.25;
            if d > far * 1.6 && !line_walkable(&sim.level().nav, p.pos, e.pos) {
                return self.towards(sim, e.pos).unwrap_or(to);
            }
        } else if d < near {
            dir -= to * 1.2;
        }
        let ahead = p.pos + dir.normalize_or_zero() * 2.0;
        if !line_walkable(&sim.level().nav, p.pos, ahead) {
            self.side = -self.side;
            return to * f32::from(d > near) - around * 0.8;
        }
        dir
    }

    /// The way to the nearest refuge where the dark or the cold is deadly, unless it is well inside one.
    fn shelter(&mut self, sim: &Sim) -> Option<Vec3> {
        let s = &sim.state;
        s.boss?;
        let me = s.player.pos;
        let (left, f) = s
            .fields
            .iter()
            .map(|(_, f)| f)
            .filter(|f| f.kind.is_refuge())
            .map(|f| {
                // One that is about to go out is no place to run to.
                let fading = if f.ticks < 120 { 12.0 } else { 0.0 };
                (flat(me - f.pos).length() - f.radius + 1.5 + fading, f)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        if left <= 0.0 {
            return None;
        }
        self.towards(sim, f.pos).or(Some(flat(f.pos - me)))
    }

    /// Direction out of danger, and whether it is pressing.
    fn evade(&mut self, sim: &Sim) -> Option<(Vec3, bool)> {
        let s = &sim.state;
        let me = s.player.pos;
        let mut away = Vec3::ZERO;
        let mut urgent = false;
        let tick = s.tick;
        self.judged.retain(|j| tick - j.1 < 600);
        for (id, e) in s.enemies.iter() {
            let ActionKind::Attack(k) = e.action.kind else {
                continue;
            };
            if e.action.phase == Phase::Recovery || e.pos.distance(me) > 30.0 {
                continue;
            }
            let began = tick
                - if e.action.phase == Phase::Anticipation {
                    u64::from(e.action.ticks)
                } else {
                    0
                };
            let known = self
                .judged
                .iter()
                .find(|j| j.0 == id && (j.1 == began || e.action.phase == Phase::Release))
                .map(|j| j.2);
            let evades = known.unwrap_or_else(|| {
                let v = self.rng.chance(self.hand.care);
                self.judged.push((id, began, v));
                v
            });
            if !evades {
                continue;
            }
            let from = flat(me - e.pos);
            let d = from.length().max(0.01);
            let left = if e.action.phase == Phase::Release {
                0
            } else {
                e.action.remaining()
            };
            let across = {
                let line = flat(e.aim - e.pos).normalize_or_zero();
                let n = Vec3::new(-line.z, 0.0, line.x);
                if n.dot(from) >= 0.0 { n } else { -n }
            };
            let (hit, out) = match e.def().attacks[k as usize].pattern {
                Pattern::Sweep { reach, .. } => (d < reach + 1.6, from / d),
                Pattern::Rush { .. } => (true, across),
                Pattern::Leap { radius } | Pattern::Slam { radius, .. } => {
                    let o = flat(me - e.aim);
                    let near = o.length() < radius + 1.6 || d < radius + 1.6;
                    let o = if o.length() > 0.3 { o } else { across };
                    (near, o.normalize_or_zero())
                }
                Pattern::Lob { burst, .. } => {
                    let o = flat(me - e.aim);
                    (o.length() < burst + 1.5, (o + across * 0.5).normalize_or_zero())
                }
                Pattern::Deny { hazard, .. } => {
                    let o = flat(me - e.aim);
                    (
                        o.length() < hazard.radius + 1.0,
                        (o + across * 0.5).normalize_or_zero(),
                    )
                }
                Pattern::Storm { radius, .. } => (d < radius + 3.0, from / d),
                Pattern::Shoot { .. } => (false, across),
                _ => (false, across),
            };
            if hit && left < 40 {
                away += out;
                urgent |= left < 14;
            }
        }
        for (_, p) in s.projectiles.iter() {
            if p.side != Side::Enemy || p.gravity > 1.0 {
                continue;
            }
            let to = s.player.eye() - Vec3::Y * 0.6 - p.pos;
            let v = p.vel.normalize_or_zero();
            let along = to.dot(v);
            let speed = p.vel.length().max(0.1);
            if along > 0.0 && along / speed < 0.7 {
                let miss = to - v * along;
                // Sees a shot as well as it sees blows, but always the same one the same way.
                let sees = (p.damage.to_bits() >> 3) as f32 % 97.0 / 97.0 < self.hand.care;
                if miss.length() < p.radius + 0.9 && sees {
                    let n = Vec3::new(-v.z, 0.0, v.x);
                    away += if n.dot(miss) >= 0.0 { n } else { -n };
                }
            }
        }
        for (_, f) in s.fields.iter() {
            let harmful = f.side == Side::Enemy && !f.ring && f.damage > 0.0;
            let o = flat(me - f.pos);
            if harmful && o.length() < f.radius + 0.8 && (me.y - f.pos.y).abs() < 3.0 {
                away += if o.length() > 0.2 {
                    o.normalize()
                } else {
                    right(self.yaw)
                };
            }
        }
        // Between the lanes before anything rolls down them.
        if let Some(lanes) = s.boss.and_then(|b| b.script.lane) {
            for p in lanes.each() {
                let off = flat(me - p);
                let aside = off - lanes.along * off.dot(lanes.along);
                if aside.length() < 1.7 {
                    away += aside.normalize_or(right(yaw_of(lanes.along)));
                }
            }
        }
        if away.length_squared() < 0.05 {
            return None;
        }
        let nav = &sim.level().nav;
        let out = away.normalize();
        for turn in [0.0, 0.7, -0.7, 1.4, -1.4, 2.2, -2.2] {
            let d = glam::Quat::from_rotation_y(turn) * out;
            if line_walkable(nav, me, me + d * 2.5) {
                return Some((d, urgent));
            }
        }
        Some((out, urgent))
    }

    fn jump(&mut self, sim: &Sim, dir: Vec3) -> bool {
        let s = &sim.state;
        let me = s.player.pos;
        if !s.player.grounded {
            return false;
        }
        let ring = s.fields.iter().any(|(_, f)| {
            let gap = flat(me - f.pos).length() - f.radius;
            f.side == Side::Enemy
                && f.ring
                && f.kind == FieldKind::ShockRing
                && f.delay == 0
                && gap > 0.0
                && gap < f.growth.max(1.0) * 0.16
        });
        ring && self.rng.chance(0.3 + self.hand.care * 0.7) || self.detour > 0 && dir != Vec3::ZERO && self.detour % 40 == 0
    }

    fn attack(&mut self, sim: &Sim, e: &pa_sim::enemy::Enemy, fleeing: bool, input: &mut Input) {
        let s = &sim.state;
        let p = &s.player;
        let eye = p.eye();
        let to = e.center() - eye;
        let d = to.length();
        let off = aim_dir(self.yaw, self.pitch).angle_between(to.normalize_or_zero());
        let size = (e.def().radius / d.max(1.0)).atan();
        let on = off < size + 0.06;
        let hero = s.config.character;
        let edge = d - e.def().radius;
        let reach: f32 = match hero {
            CharacterId::Reaper => 3.6,
            _ => 40.0,
        };
        let c = sim.character();
        let free = |k: usize| {
            p.abilities[k].charges > 0
                && c.abilities[k].cost <= p.resource
                && p.action.is_none()
        };
        let crowd = |r: f32| {
            s.enemies
                .iter()
                .filter(|(_, o)| o.awake && o.pos.distance(p.pos) < r)
                .count()
        };
        let boss = s.boss.is_some();
        if on && !fleeing {
            // An open weak point is what the strong skills are for.
            let last = self.rng.chance(if sim.weak_point().is_some() { 0.3 } else { 0.08 });
            // Abilities one at a time, each where it does something.
            if last && free(3) && (crowd(16.0) >= 5 || boss) && edge < 14.0 {
                self.press(input, Buttons::ABILITY_R);
                return;
            }
            let close = if hero == CharacterId::Reaper { 7.0 } else { 18.0 };
            if last && free(0) && edge < close {
                self.press(input, Buttons::ABILITY_Q);
                return;
            }
            if last && free(1) && (edge < 9.0 || hero == CharacterId::Huntsman) {
                self.press(input, Buttons::ABILITY_E);
                return;
            }
        }
        let drawn = |b: Buttons, sk: Skill, input: &mut Input, want: f32| {
            if p.holding == Some(sk) && p.charge >= want && on {
                input.buttons.set(b, false);
            } else {
                input.buttons.set(b, true);
            }
        };
        let second = p.secondary.charges > 0 && c.secondary.cost <= p.resource;
        let holding = p.holding == Some(Skill::Secondary);
        if holding || second && on && edge < reach.min(24.0) && self.rng.chance(0.06) {
            if c.secondary.charge > 0.0 {
                drawn(Buttons::SECONDARY, Skill::Secondary, input, 1.0);
            } else {
                self.press(input, Buttons::SECONDARY);
            }
            return;
        }
        if edge < reach && (on || p.holding.is_some()) {
            if c.primary.charge > 0.0 {
                let want = if edge > 10.0 { 0.95 } else { 0.55 };
                drawn(Buttons::PRIMARY, Skill::Primary, input, want);
            } else {
                input.buttons.set(Buttons::PRIMARY, p.ammo > 0 || c.weapon.ammo == 0);
            }
        }
    }

    /// Uses whatever the goal is, once in reach. True while it must stand still for it.
    fn work(&mut self, sim: &Sim, input: &mut Input) -> bool {
        let s = &sim.state;
        let Some(Goal::Site(n)) = self.goal else {
            return false;
        };
        let site = &sim.level().sites[n as usize];
        let st = &s.sites[n as usize];
        if st.running.is_some() {
            return false;
        }
        let Some(i) = sim.interaction().filter(|i| i.site == n) else {
            return false;
        };
        if i.denied.is_some() {
            self.drop_goal(n, "refused");
            return false;
        }
        match site.kind {
            SiteKind::Merchant => {
                let coins = s.player.coins;
                let buy = st
                    .stock
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| !e.sold && e.price <= coins)
                    .max_by_key(|(_, e)| items::def(e.item).rarity as u32);
                match buy {
                    Some((k, _)) => input.command = Some(Command::Buy(k as u8)),
                    None => self.drop_goal(n, ""),
                }
                false
            }
            SiteKind::Objective if i.task.is_some() => {
                input.buttons.set(Buttons::INTERACT, true);
                self.idle = 0;
                matches!(i.task, Some(pa_sim::sites::ObjectiveTask::Hold { .. }))
            }
            _ => {
                self.press(input, Buttons::INTERACT);
                false
            }
        }
    }

    fn drop_goal(&mut self, n: u32, why: &str) {
        self.skip.push(n);
        self.goal = None;
        if !why.is_empty() {
            self.log.push(format!("site {n}: {why}"));
        }
    }

    fn wanted(&self, sim: &Sim, n: u32) -> bool {
        let s = &sim.state;
        let site = &sim.level().sites[n as usize];
        let st = &s.sites[n as usize];
        if self.skip.contains(&n) || st.uses == 0 && site.kind != SiteKind::Exit {
            return false;
        }
        let healthy = s.player.health / s.player.max_health();
        match site.kind {
            SiteKind::Objective => st.progress < 1.0 && !s.objective.complete(),
            SiteKind::Chest | SiteKind::LargeChest => s.player.coins >= st.price,
            SiteKind::Secret => st.discovered && s.player.coins >= st.price,
            SiteKind::ItemChoice => true,
            SiteKind::Merchant => st
                .stock
                .iter()
                .any(|e| !e.sold && e.price <= s.player.coins),
            SiteKind::ChallengeShrine => healthy > 0.8,
            SiteKind::BossGate => {
                s.objective.complete() && s.boss.is_none() && !s.exit_open && healthy > 0.75
            }
            SiteKind::Exit => s.exit_open,
            SiteKind::Heirloom => {
                sim.legacy_open(n as usize)
                    && match sim.plot(n as usize).map(|p| p.growth) {
                        Some(Growth::Empty) => s.legacy.seeds > 0,
                        _ => true,
                    }
            }
            // Pays out whenever there is something to draw; lays in coins once a run, when the purse is full.
            SiteKind::Cask => {
                sim.cask_pays()
                    || s.player.coins >= 120
                        && s.legacy.cask.coins < CASK_CAP
                        && s.legacy.cask.laid_run != s.legacy.begun
            }
            // A lantern within a short walk is worth the item.
            SiteKind::Grave => site.position.distance(s.player.pos) < 70.0,
            _ => false,
        }
    }

    fn choose_goal(&mut self, sim: &Sim) {
        let s = &sim.state;
        let me = s.player.pos;
        let valid = match self.goal {
            Some(Goal::Site(n)) => self.wanted(sim, n),
            Some(Goal::Pickup(id)) => s.pickups.get(id).is_some(),
            Some(Goal::Roam(p)) => flat(p - me).length() > 3.0 && self.age < 60 * 20,
            None => false,
        };
        if valid && !s.tick.is_multiple_of(90) {
            return;
        }
        let mut best: Option<(f32, Goal)> = None;
        let mut offer = |cost: f32, g: Goal| {
            if best.is_none_or(|(b, _)| cost < b) {
                best = Some((cost, g));
            }
        };
        for (id, p) in s.pickups.iter() {
            let d = p.pos.distance(me);
            let far = match p.kind {
                PickupKind::Item(_) => 60.0,
                PickupKind::Heal(_) if s.player.health < s.player.max_health() * 0.9 => 40.0,
                _ => 8.0,
            };
            if d < far {
                offer(d - 20.0, Goal::Pickup(id));
            }
        }
        for (n, site) in sim.level().sites.iter().enumerate() {
            let n = n as u32;
            if !self.wanted(sim, n) {
                continue;
            }
            let bias = match site.kind {
                SiteKind::BossGate => 400.0,
                SiteKind::Exit => 600.0,
                SiteKind::Objective => 40.0,
                SiteKind::ChallengeShrine => 60.0,
                _ => 0.0,
            };
            let keep = f32::from(self.goal == Some(Goal::Site(n))) * 25.0;
            offer(site.position.distance(me) + bias - keep, Goal::Site(n));
        }
        if best.is_none() {
            // Nothing to do but wait for health: walk to another encounter.
            let e = &sim.level().encounters;
            if !e.is_empty() {
                let k = self.rng.range(0.0, e.len() as f32) as usize % e.len();
                best = Some((0.0, Goal::Roam(e[k].center)));
            }
        }
        let next = best.map(|b| b.1);
        if next != self.goal {
            self.goal = next;
            self.best = f32::MAX;
            self.idle = 0;
            self.age = 0;
        }
    }

    fn towards(&mut self, sim: &Sim, to: Vec3) -> Option<Vec3> {
        let nav = &sim.level().nav;
        let me = sim.state.player.pos;
        let cell = goal_near(nav, to);
        if cell != self.flow_to {
            self.flow_to = cell;
            self.flow.rebuild_within(nav, cell, 900.0);
        }
        if line_walkable(nav, me, to) && flat(to - me).length() < 14.0 {
            return Some(flat(to - me));
        }
        self.flow.direction(nav, me)
    }

    /// Next step towards the goal, with ways out of being stuck.
    fn way(&mut self, sim: &Sim) -> Option<Vec3> {
        let s = &sim.state;
        let me = s.player.pos;
        let goal = self.goal?;
        let to = match goal {
            Goal::Site(n) => sim.level().sites[n as usize].position,
            Goal::Pickup(id) => s.pickups.get(id)?.pos,
            Goal::Roam(p) => p,
        };
        if let Goal::Site(n) = goal
            && s.sites[n as usize].running.is_some()
        {
            // Defending: stay inside and wait for them to come.
            self.idle = 0;
            return (flat(to - me).length() > 6.0).then(|| flat(to - me));
        }
        let dir = self.towards(sim, to);
        let left = self
            .flow
            .distance(&sim.level().nav, me)
            .unwrap_or_else(|| flat(to - me).length());
        if left < self.best - 0.5 {
            self.best = left;
            self.idle = 0;
        } else {
            self.idle += 1;
        }
        self.detour = self.detour.saturating_sub(1);
        if self.idle > 0 && self.idle % 150 == 0 {
            self.detour = 45;
            self.side = -self.side;
        }
        if self.idle > 60 * 14 {
            self.idle = 0;
            self.log.push(format!(
                "stuck at {:.1} {:.1} {:.1} in {} layout {} on the way to {:?} at {:.1} {:.1} {:.1}",
                me.x, me.y, me.z, s.region.name(), sim.level().layout, goal, to.x, to.y, to.z
            ));
            match goal {
                Goal::Site(n) => self.skip.push(n),
                _ => self.goal = None,
            }
            self.goal = None;
            return None;
        }
        let near = match goal {
            Goal::Site(_) => 1.6,
            _ => 0.3,
        };
        if flat(to - me).length() < near && (to.y - me.y).abs() < 2.0 {
            return None;
        }
        let dir = dir.unwrap_or_else(|| flat(to - me)).normalize_or_zero();
        Some(if self.detour > 0 {
            dir * 0.4 + Vec3::new(-dir.z, 0.0, dir.x) * self.side
        } else {
            dir
        })
    }

    pub fn intent(&self) -> String {
        format!("{:?}, gave up {:?}", self.goal, self.skip)
    }

    /// Lets everything it once gave up be tried again, for when nothing else is left.
    pub fn retry(&mut self) {
        self.skip.clear();
    }
}

/// Weighs an item list for a report.
pub fn rarity_count(sim: &Sim) -> [u32; 4] {
    let mut n = [0; 4];
    for i in &sim.state.player.items {
        let k = match items::def(i.id).rarity {
            Rarity::Common => 0,
            Rarity::Uncommon => 1,
            Rarity::Rare => 2,
            Rarity::Legendary => 3,
        };
        n[k] += i.count;
    }
    n
}
