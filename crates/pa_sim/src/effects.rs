//! The rule engine: events look up the player's rules, rules queue effects, and the queue is worked off within a
//! budget each tick. Nothing here recurses; an effect that causes an event only adds to the queue.

use std::collections::VecDeque;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::ally::Ally;
use crate::chain::{ProcChain, RuleKey, Source};
use crate::character::{Cast, Skill};
use crate::combat::{Blast, Strike};
use crate::events::{Flavour, Side, SimEvent};
use crate::field::Field;
use crate::ids::EntityId;
use crate::items::{self, ItemId};
use crate::math::{flat, forward, rotate_y, ticks};
use crate::player::{Buff, Player};
use crate::projectile::{Burst, DAMAGE_CEILING, PLANT_LIFE, Projectile, ProjectileKind};
use crate::rules::{
    Amount, Basis, BlastSpec, Condition, Effect, FieldSpec, ProjectileSpec, RipenSpec, Rule,
    SowSpec, Spread, StatusSpec, TRIGGER_COUNT, Trigger,
};
use crate::sim::Sim;
use crate::stats::Stat;
use crate::status::StatusHit;

/// Rule firings carried out per tick; the rest wait for the next one.
pub const EFFECT_BUDGET: u32 = 256;
/// Beyond this many waiting effects, repeats of a rule add their weight to the one already waiting.
pub const QUEUE_SOFT_CAP: usize = 1024;

/// The event a rule reacts to, as seen by its effects.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EffectCtx {
    pub pos: Vec3,
    pub dir: Vec3,
    pub target: Option<EntityId>,
    pub projectile: Option<EntityId>,
    pub amount: f32,
    pub excess: f32,
    pub critical: bool,
    pub status: Option<crate::status::StatusKind>,
    pub source: Source,
    pub chain: ProcChain,
}

impl EffectCtx {
    pub fn new(source: Source, chain: ProcChain) -> EffectCtx {
        EffectCtx {
            pos: Vec3::ZERO,
            dir: Vec3::ZERO,
            target: None,
            projectile: None,
            amount: 0.0,
            excess: 0.0,
            critical: false,
            status: None,
            source,
            chain,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueuedEffect {
    pub item: ItemId,
    pub rule: u8,
    /// How many firings this entry stands for; scales its magnitudes.
    pub weight: f32,
    pub ctx: EffectCtx,
}

/// For each trigger, the inventory slots and rules that listen to it. Derived from the inventory.
#[derive(Default)]
pub(crate) struct RuleIndex([Vec<(u16, u8)>; TRIGGER_COUNT]);

impl RuleIndex {
    pub fn rebuild(&mut self, player: &Player) {
        self.0.iter_mut().for_each(Vec::clear);
        for (slot, stack) in player.items.iter().enumerate() {
            for (r, rule) in items::def(stack.id).rules.iter().enumerate() {
                self.0[rule.trigger as usize].push((slot as u16, r as u8));
            }
        }
    }
}

impl Sim {
    /// Beneficial roll: every point of luck is another try, a fraction of a point a chance of one.
    pub(crate) fn lucky(&mut self, p: f32) -> bool {
        if p <= 0.0 {
            return false;
        }
        if p >= 1.0 {
            return true;
        }
        let luck = self.state.player.stats.get(Stat::Luck).max(0.0);
        let rng = &mut self.state.rng.proc;
        let extra = luck as u32 + rng.chance(luck.fract()) as u32;
        // Past this many tries the outcome is settled for every chance worth writing down.
        (0..=extra.min(64)).any(|_| rng.chance(p))
    }

    /// Tell every matching rule that something happened.
    pub(crate) fn fire(&mut self, trigger: Trigger, ctx: EffectCtx) {
        for k in 0..self.rules.0[trigger as usize].len() {
            let (slot, rule) = self.rules.0[trigger as usize][k];
            if let Some(q) = self.try_rule(trigger, slot as usize, rule as usize, &ctx) {
                self.enqueue(q);
            }
        }
    }

    /// Like `fire`, but only the first rule that accepts the event reacts. Returns its item, index and copies.
    pub(crate) fn fire_first(
        &mut self,
        trigger: Trigger,
        ctx: EffectCtx,
    ) -> Option<(ItemId, usize, u32)> {
        for k in 0..self.rules.0[trigger as usize].len() {
            let (slot, rule) = self.rules.0[trigger as usize][k];
            if let Some(q) = self.try_rule(trigger, slot as usize, rule as usize, &ctx) {
                self.enqueue(q);
                return Some((
                    q.item,
                    rule as usize,
                    self.state.player.items[slot as usize].count,
                ));
            }
        }
        None
    }

    fn try_rule(
        &mut self,
        trigger: Trigger,
        slot: usize,
        r: usize,
        ctx: &EffectCtx,
    ) -> Option<QueuedEffect> {
        let stack = &self.state.player.items[slot];
        let (id, copies) = (stack.id, stack.count);
        let rule: &'static Rule = &items::def(id).rules[r];
        let key = RuleKey::new(id, r);
        if stack.cooldowns[r] > 0 || !ctx.chain.allows(key, trigger.is_self_limiting()) {
            return None;
        }
        if rule
            .uses
            .is_some_and(|u| stack.used[r] as f32 >= u.at(copies))
        {
            return None;
        }
        if !rule.conditions.iter().all(|c| self.holds(*c, Some(ctx))) {
            return None;
        }
        let coefficient = if trigger.uses_coefficient() {
            ctx.chain.coefficient
        } else {
            1.0
        };
        if !self.lucky(rule.chance.at(copies) * coefficient) {
            return None;
        }
        let stack = &mut self.state.player.items[slot];
        let wait = rule.cooldown.at(copies);
        if wait > 0.0 || trigger == Trigger::Timer {
            stack.cooldowns[r] = ticks(wait);
        }
        stack.used[r] = stack.used[r].saturating_add(1);
        if stack.used[r] % rule.every.0 != rule.every.1 {
            return None;
        }
        let ctx = EffectCtx {
            chain: ctx.chain.extend(key),
            ..*ctx
        };
        Some(QueuedEffect {
            item: id,
            rule: r as u8,
            weight: 1.0,
            ctx,
        })
    }

    pub(crate) fn holds(&self, c: Condition, ctx: Option<&EffectCtx>) -> bool {
        let target = || {
            ctx.and_then(|c| c.target)
                .and_then(|t| self.state.enemies.get(t))
        };
        match c {
            Condition::WasCritical => ctx.is_some_and(|c| c.critical),
            Condition::Overflowing => ctx.is_some_and(|c| c.excess > 0.0),
            Condition::FromPrimary => {
                ctx.is_some_and(|c| c.source == Source::Skill(Skill::Primary))
            }
            Condition::FromSkill => ctx.is_some_and(|c| matches!(c.source, Source::Skill(_))),
            Condition::TargetHas(kind) => target().is_some_and(|e| e.statuses.has(kind)),
            Condition::TargetAfflicted => target().is_some_and(|e| e.statuses.any()),
            Condition::TargetElite => target().is_some_and(|e| e.elite.is_some() || e.def().boss),
            Condition::TargetBoss => target().is_some_and(|e| e.def().boss),
            Condition::FromItem => ctx.is_some_and(|c| matches!(c.source, Source::Item(_))),
            Condition::FromAlly => ctx.is_some_and(|c| matches!(c.source, Source::Ally(_))),
            other => self.state.player.holds(other),
        }
    }

    fn enqueue(&mut self, q: QueuedEffect) {
        let queue: &mut VecDeque<QueuedEffect> = &mut self.state.effects;
        if queue.len() >= QUEUE_SOFT_CAP
            && let Some(waiting) = queue
                .iter_mut()
                .rev()
                .find(|w| w.item == q.item && w.rule == q.rule)
        {
            waiting.weight += q.weight;
            return;
        }
        queue.push_back(q);
    }

    /// Work off the queue within what is left of the tick's budget.
    pub(crate) fn resolve_effects(&mut self, budget: &mut u32) {
        while *budget > 0 {
            let Some(q) = self.state.effects.pop_front() else {
                return;
            };
            *budget -= 1;
            self.state.stats.procs += 1;
            let copies = self.state.player.count_of(q.item).max(1);
            self.events.push(SimEvent::ItemTriggered {
                item: q.item,
                pos: q.ctx.pos,
            });
            for effect in items::def(q.item).rules[q.rule as usize].actions {
                self.apply_effect(effect, copies, &q);
            }
        }
    }

    fn measure(&self, a: &Amount, copies: u32, q: &QueuedEffect) -> f32 {
        let base = match a.basis {
            Basis::Flat => 1.0,
            Basis::PlayerDamage => self.player_damage(1.0),
            Basis::MaxHealth => self.state.player.stats.get(Stat::MaxHealth),
            Basis::EventAmount => q.ctx.amount,
            Basis::EventExcess => q.ctx.excess,
        };
        (base * a.scale.at(copies) * q.weight).min(DAMAGE_CEILING)
    }

    fn status_hit(&self, s: &StatusSpec, copies: u32, q: &QueuedEffect) -> StatusHit {
        StatusHit {
            kind: s.kind,
            seconds: s.seconds.at(copies),
            power: self.measure(&s.power, copies, q),
        }
    }

    fn apply_effect(&mut self, effect: &Effect, n: u32, q: &QueuedEffect) {
        let ctx = &q.ctx;
        let source = Source::Item(q.item);
        match effect {
            Effect::Projectiles(spec) => self.throw_projectiles(spec, n, q),
            Effect::SplitProjectile { count, damage } => {
                self.split_projectile(count.at(n), damage.at(n) * q.weight, ctx)
            }
            Effect::Explode(spec) => self.explode_effect(spec, n, q),
            Effect::ChainLightning {
                targets,
                range,
                damage,
                coefficient,
                status,
            } => {
                let strike = Strike {
                    amount: self.measure(damage, n, q),
                    flavour: Flavour::Lightning,
                    source,
                    chain: ctx.chain.with(*coefficient),
                    can_crit: false,
                    knockback: Vec3::ZERO,
                    status: status.map(|s| self.status_hit(&s, n, q)),
                    origin: ctx.pos,
                };
                self.chain_lightning(targets.at(n) as usize, *range, strike, ctx);
            }
            Effect::ApplyStatus(spec) => {
                if let Some(t) = ctx.target {
                    let hit = self.status_hit(spec, n, q);
                    self.afflict_enemy(t, hit, source, ctx.chain);
                }
            }
            Effect::SpreadStatus {
                radius,
                targets,
                duration,
            } => self.spread_status(radius.at(n), targets.at(n) as usize, *duration, source, ctx),
            Effect::Heal(a) => {
                let amount = self.measure(a, n, q);
                self.heal_player(amount, source, ctx.chain);
            }
            Effect::Shield(a) => {
                let amount = self.measure(a, n, q);
                self.shield_player_from(amount, source, ctx.chain);
            }
            Effect::Summon {
                ally,
                count,
                seconds,
                damage,
            } => {
                let life = seconds.at(n) * self.state.player.stats.get(Stat::AllyDuration);
                let damage =
                    self.measure(damage, n, q) * self.state.player.stats.get(Stat::AllyDamage);
                for i in 0..count.at(n) as u32 {
                    let around = forward(i as f32 * 2.4) * (0.6 * i as f32);
                    let pos = flat(ctx.pos + around)
                        + Vec3::Y * self.place.ground(ctx.pos + around, 0.3, 0.5).y;
                    self.spawn_ally(
                        Ally::new(*ally, pos, damage, ticks(life), source),
                        ctx.chain,
                    );
                }
            }
            Effect::Field(spec) => self.spawn_effect_field(spec, n, q),
            Effect::ReduceCooldowns(seconds) => {
                self.reduce_cooldowns(seconds.at(n) * q.weight, ctx.chain)
            }
            Effect::Sow(spec) => self.sow(spec, n, q),
            Effect::Ripen(spec) => self.ripen(spec, n, q),
            Effect::RepeatAttack { power } => {
                if let Some(skill) = self.state.player.last_attack {
                    let cast = Cast {
                        skill,
                        power: power.at(n) * q.weight,
                        source,
                        chain: ctx.chain,
                        echo: true,
                    };
                    self.release_skill(&cast);
                }
            }
            Effect::DuplicateRecent { rarity, count } => {
                let recent = self.state.player.recent.iter().rev();
                let found = recent.copied().find(|i| {
                    let d = items::def(*i);
                    d.rarity == *rarity && !d.trophy
                });
                if let Some(item) = found {
                    self.gain_item(item, count.at(n) as u32, ctx.chain);
                }
            }
            Effect::Buff {
                stat,
                op,
                amount,
                seconds,
            } => {
                let buff = Buff {
                    source,
                    stat: *stat,
                    op: *op,
                    amount: amount.at(n),
                    ticks: ticks(seconds.at(n)),
                };
                self.state.player.add_buff(buff);
            }
            Effect::RestoreResource(a) => {
                let amount = self.measure(a, n, q);
                self.gain_resource(amount, ctx.chain);
            }
            Effect::Coins(a) => {
                let amount = self.measure(a, n, q);
                self.gain_coins_from(amount.min(1.0e6) as u32, source, ctx.chain);
            }
            Effect::Fog { seconds } => {
                let seconds = seconds.at(n);
                let p = &mut self.state.player;
                p.invulnerable = p.invulnerable.max(ticks(seconds));
                self.events.push(SimEvent::FogBegan { seconds });
            }
            // Read by the lethal check itself, before anything is queued.
            Effect::Survive { .. } => {}
        }
    }

    fn throw_projectiles(&mut self, spec: &ProjectileSpec, n: u32, q: &QueuedEffect) {
        let count = spec.count.at(n).max(0.0) as u32;
        let heading = flat(q.ctx.dir).normalize_or(forward(self.state.player.yaw));
        let speed = spec.speed * self.state.player.stats.get(Stat::ProjectileSpeed);
        for i in 0..count {
            let angle = match spec.spread {
                Spread::Radial => i as f32 / count as f32 * std::f32::consts::TAU,
                Spread::Fan(step) => (i as f32 - (count - 1) as f32 * 0.5) * step,
            };
            let dir = rotate_y(heading, angle);
            let lift = Vec3::Y * spec.gravity * 0.25;
            let source = Source::Item(q.item);
            let mut p = Projectile::new(
                spec.kind,
                Side::Player,
                q.ctx.pos,
                dir * speed + lift,
                source,
            );
            p.damage = self.measure(&spec.damage, n, q);
            p.gravity = spec.gravity;
            p.homing = spec.homing;
            p.pierce = spec.pierce.at(n) as u32;
            p.flavour = spec.flavour;
            p.chain = q.ctx.chain.with(spec.coefficient);
            p.can_crit = true;
            p.knockback = 2.0;
            p.ticks = ticks(2.0);
            p.status = spec.status.map(|s| self.status_hit(&s, n, q));
            p.hits[0] = q.ctx.target;
            self.spawn_projectile(p);
        }
    }

    fn split_projectile(&mut self, count: f32, damage: f32, ctx: &EffectCtx) {
        let Some(parent) = ctx
            .projectile
            .and_then(|id| self.state.projectiles.get(id))
            .copied()
        else {
            return;
        };
        for i in 0..count as u32 {
            // Alternate sides, a little wider each time, so that the original keeps the centre.
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let angle = side * 0.07 * (i / 2 + 1) as f32;
            let mut p = parent;
            p.vel = rotate_y(parent.vel, angle);
            p.damage *= damage;
            if let Some(b) = &mut p.burst {
                b.damage *= damage;
            }
            p.chain = ctx.chain.with(parent.chain.coefficient);
            self.spawn_projectile(p);
        }
    }

    fn explode_effect(&mut self, spec: &BlastSpec, n: u32, q: &QueuedEffect) {
        let blast = Blast {
            radius: spec.radius.at(n) * self.state.player.stats.get(Stat::AreaSize),
            damage: self.measure(&spec.damage, n, q),
            flavour: spec.flavour,
            source: Source::Item(q.item),
            chain: q.ctx.chain.with(spec.coefficient),
            status: spec.status.map(|s| self.status_hit(&s, n, q)),
            knockback: spec.knockback,
            can_crit: true,
        };
        self.explode(q.ctx.pos, &blast);
    }

    fn spawn_effect_field(&mut self, spec: &FieldSpec, n: u32, q: &QueuedEffect) {
        let radius = spec.radius.at(n) * self.state.player.stats.get(Stat::AreaSize);
        let mut pos = q.ctx.pos;
        pos.y = self.place.ground(pos, 0.2, 0.5).y;
        let source = Source::Item(q.item);
        let mut f = Field::new(
            spec.kind,
            Side::Player,
            pos,
            radius,
            spec.seconds.at(n),
            source,
        );
        f.vel = flat(q.ctx.dir).normalize_or_zero() * spec.speed;
        f.pulse = ticks(spec.pulse);
        f.damage = self.measure(&spec.damage, n, q);
        f.heal = self.measure(&spec.heal, n, q);
        f.status = spec.status.map(|s| self.status_hit(&s, n, q));
        f.pull = spec.pull;
        f.carries_projectiles = spec.carries_projectiles;
        f.chain = q.ctx.chain.with(spec.coefficient);
        self.spawn_field(f);
    }

    /// Jumps from the target of the event to the nearest enemy not yet struck, `targets` times.
    fn chain_lightning(&mut self, targets: usize, range: f32, strike: Strike, ctx: &EffectCtx) {
        let mut struck: Vec<EntityId> = ctx.target.into_iter().collect();
        let mut points = vec![ctx.pos];
        let mut at = ctx.pos;
        for _ in 0..targets {
            let next = self
                .state
                .enemies
                .iter()
                .filter(|(id, e)| e.health > 0.0 && !e.invulnerable() && !struck.contains(id))
                .map(|(id, e)| (e.center().distance(at), id, e.center()))
                .filter(|(d, ..)| *d <= range)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, id, pos)) = next else { break };
            struck.push(id);
            points.push(pos);
            self.damage_enemy(
                id,
                &Strike {
                    origin: at,
                    ..strike
                },
            );
            at = pos;
        }
        if points.len() > 1 {
            self.events.push(SimEvent::ChainLightning {
                points,
                source: strike.source,
            });
        }
    }

    fn spread_status(
        &mut self,
        radius: f32,
        targets: usize,
        duration: f32,
        source: Source,
        ctx: &EffectCtx,
    ) {
        let (Some(kind), Some(from)) = (ctx.status, ctx.target) else {
            return;
        };
        let Some(status) = self
            .state
            .enemies
            .get(from)
            .and_then(|e| e.statuses.get(kind))
            .copied()
        else {
            return;
        };
        let hit = StatusHit {
            kind,
            seconds: status.ticks as f32 / crate::TICK_HZ as f32 * duration,
            power: status.peak,
        };
        // Those not yet afflicted come first, then the nearest.
        let mut near: Vec<(bool, f32, EntityId)> = self
            .state
            .enemies
            .iter()
            .filter(|(id, e)| *id != from && e.health > 0.0)
            .map(|(id, e)| (e.statuses.has(kind), e.center().distance(ctx.pos), id))
            .filter(|(_, d, _)| *d <= radius)
            .collect();
        near.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (_, _, id) in near.into_iter().take(targets) {
            self.spread_one(id, hit, source, ctx.chain);
        }
    }

    /// The peak already includes the player's status multipliers, so they are taken out before it is applied anew.
    fn spread_one(&mut self, id: EntityId, hit: StatusHit, source: Source, chain: ProcChain) {
        let stats = &self.state.player.stats;
        let raw = StatusHit {
            seconds: hit.seconds / stats.get(Stat::StatusDuration),
            power: hit.power / stats.get(Stat::StatusPower),
            ..hit
        };
        self.afflict_enemy(id, raw, source, chain);
    }

    pub(crate) fn reduce_cooldowns(&mut self, seconds: f32, chain: ProcChain) {
        for slot in 0..4 {
            self.advance_cooldown(Skill::Ability(slot), seconds, chain);
        }
    }

    /// Sets down a seed at the event, each planted seed announced to the rules as a plant.
    fn sow(&mut self, spec: &SowSpec, n: u32, q: &QueuedEffect) {
        let ctx = &q.ctx;
        let source = Source::Item(q.item);
        let radius = spec.radius.at(n) * self.state.player.stats.get(Stat::AreaSize);
        let damage = self.measure(&spec.damage, n, q);
        for i in 0..spec.count.at(n).max(0.0) as u32 {
            let mut at = ctx.pos + forward(i as f32 * 2.4) * (0.4 * i as f32);
            // Seeds stick to the enemy they land on and move with it; otherwise they take root on the ground.
            let stuck = ctx
                .target
                .and_then(|t| self.state.enemies.get(t).map(|e| (t, at - e.pos)));
            if stuck.is_none() {
                at.y = self.place.ground(at, 0.2, 0.5).y;
            }
            let mut p = Projectile::new(ProjectileKind::Seed, Side::Player, at, Vec3::ZERO, source);
            p.planted = true;
            p.ticks = ticks(PLANT_LIFE);
            p.stuck = stuck;
            p.flavour = Flavour::Nature;
            p.chain = ctx.chain;
            p.burst = Some(Burst {
                radius,
                damage: damage * self.plant_boost(at),
                coefficient: spec.coefficient,
            });
            let Some(id) = self.spawn_projectile(p) else {
                continue;
            };
            self.events.push(SimEvent::ProjectilePlanted {
                id,
                kind: p.kind,
                pos: at,
            });
            let planted = EffectCtx {
                pos: at,
                projectile: Some(id),
                ..EffectCtx::new(source, ctx.chain)
            };
            self.fire(Trigger::ProjectilePlanted, planted);
        }
    }

    /// Planted player projectiles near the event are armed to burst after a delay, each with this blast. A seed
    /// ripened this way belongs to the item that ripened it, and its burst chains from there.
    fn ripen(&mut self, spec: &RipenSpec, n: u32, q: &QueuedEffect) {
        let radius = spec.radius.at(n) * self.state.player.stats.get(Stat::AreaSize);
        let at = q.ctx.pos;
        let burst = Burst {
            radius,
            damage: self.measure(&spec.damage, n, q),
            coefficient: spec.coefficient,
        };
        let fuse = ticks(spec.delay);
        let ready: Vec<EntityId> = self
            .state
            .projectiles
            .iter()
            .filter(|(_, p)| {
                p.planted
                    && p.side == Side::Player
                    && p.fuse.is_none()
                    && p.pos.distance(at) <= radius
            })
            .map(|(id, _)| id)
            .collect();
        for id in ready {
            if let Some(p) = self.state.projectiles.get_mut(id) {
                p.burst = Some(burst);
                p.fuse = Some(fuse);
                p.source = Source::Item(q.item);
                p.chain = q.ctx.chain;
            }
        }
    }

    /// Runs timer rules and counts rule cooldowns down.
    pub(crate) fn step_rules(&mut self) {
        for stack in &mut self.state.player.items {
            for c in &mut stack.cooldowns {
                *c = c.saturating_sub(1);
            }
        }
        let p = &self.state.player;
        let ctx = EffectCtx {
            pos: p.pos + Vec3::Y,
            dir: forward(p.yaw),
            ..EffectCtx::new(Source::Passive, ProcChain::root(1.0))
        };
        self.fire(Trigger::Timer, ctx);
    }
}
