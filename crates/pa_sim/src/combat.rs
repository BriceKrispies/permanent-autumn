//! The one path every wound, heal and status goes through, whoever caused it.

use glam::Vec3;

use crate::chain::{ProcChain, Source};
use crate::effects::EffectCtx;
use crate::events::{ActorRef, Flavour, Side, SimEvent};
use crate::ids::EntityId;
use crate::math::{flat, flat_distance, forward, ticks};
use crate::pickup::PickupKind;
use crate::player::{PLAYER_HEIGHT, PLAYER_RADIUS};
use crate::projectile::{DAMAGE_CEILING, Projectile, ProjectileKind};
use crate::rules::{Effect, Trigger};
use crate::sim::Sim;
use crate::state::RunPhase;
use crate::stats::Stat;
use crate::status::{StatusHit, StatusKind};

/// Harm done to an enemy.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub amount: f32,
    pub flavour: Flavour,
    pub source: Source,
    pub chain: ProcChain,
    pub can_crit: bool,
    pub knockback: Vec3,
    pub status: Option<StatusHit>,
    /// Where the blow comes from; guards only stop what is in front of them.
    pub origin: Vec3,
}

/// Harm done by the enemy side to the player and allies.
#[derive(Clone, Copy, Debug)]
pub struct EnemyStrike {
    pub amount: f32,
    pub flavour: Flavour,
    pub source: Source,
    pub status: Option<StatusHit>,
    pub origin: Vec3,
}

/// An explosion on the player's side.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub radius: f32,
    pub damage: f32,
    pub flavour: Flavour,
    pub source: Source,
    pub chain: ProcChain,
    pub status: Option<StatusHit>,
    pub knockback: f32,
    pub can_crit: bool,
}

/// Share of blast damage left at the rim.
const RIM_DAMAGE: f32 = 0.5;
const BRITTLE_TAKEN: f32 = 1.25;
const BRITTLE_CRIT: f32 = 1.4;
/// A single blow taking this share of a light enemy's health interrupts it.
const STAGGER_SHARE: f32 = 0.3;
const STAGGER_MASS: f32 = 1.5;
/// Direct hits cannot land on the player more often than this.
const MERCY_TICKS: u32 = 9;

pub fn armour_factor(armour: f32) -> f32 {
    100.0 / (100.0 + armour.max(0.0) * 6.0)
}

impl Sim {
    /// Damage of the player's attacks for a coefficient.
    pub(crate) fn player_damage(&self, coefficient: f32) -> f32 {
        self.state.player.stats.get(Stat::Damage) * coefficient
    }

    pub fn damage_enemy(&mut self, id: EntityId, strike: &Strike) {
        let Some(e) = self.state.enemies.get(id) else {
            return;
        };
        if e.health <= 0.0 || e.invulnerable() {
            return;
        }
        let def = e.def();
        let (pos, center, elite, boss) = (e.pos, e.center(), e.elite, def.boss);
        let brittle = e.statuses.has(StatusKind::Brittle);
        let facing = forward(e.yaw).dot(flat(strike.origin - e.pos).normalize_or_zero());
        let guarded = e.guarding && facing > 0.2;

        let critical = strike.can_crit && {
            let p = self.state.player.stats.get(Stat::CritChance);
            self.lucky(p)
        };
        let mut amount = strike.amount;
        if critical {
            amount *= self.state.player.stats.get(Stat::CritDamage);
        }
        if brittle {
            amount *= if critical {
                BRITTLE_TAKEN * BRITTLE_CRIT
            } else {
                BRITTLE_TAKEN
            };
        }
        amount *= armour_factor(def.armour);
        if guarded {
            amount *= 0.25;
            self.events.push(SimEvent::EnemyBlocked { id, pos: center });
        }
        if boss {
            amount *= self.exposed_factor(id);
        }
        let amount = amount.min(DAMAGE_CEILING);

        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        let absorbed = amount.min(e.shield);
        let shield_broke = e.shield > 0.0 && absorbed >= e.shield;
        e.shield -= absorbed;
        e.health -= amount - absorbed;
        e.awake = true;
        if amount > 0.0 {
            e.hurt_flash = 8;
        }
        e.vel += strike.knockback / def.mass;
        if boss && amount > 0.0 {
            let direct = strike.chain.depth == 0 && strike.chain.coefficient > 0.0;
            self.boss_struck(id, amount, direct, strike.source, strike.flavour);
        }
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        let killed = e.health <= 0.0;
        let staggered = !killed
            && def.mass <= STAGGER_MASS
            && amount >= e.max_health * STAGGER_SHARE
            && e.stagger(ticks(0.35));

        if shield_broke {
            self.events
                .push(SimEvent::EnemyShieldBroken { id, pos: center });
        }
        if staggered {
            self.events.push(SimEvent::EnemyStaggered { id, pos });
        }
        if amount > 0.0 {
            self.state.stats.record_damage(strike.source, amount);
            self.events.push(SimEvent::EnemyHurt {
                id,
                pos: center,
                amount,
                critical,
                flavour: strike.flavour,
                source: strike.source,
                killed,
                depth: strike.chain.depth,
            });
            if elite.is_some() && !killed {
                self.elite_hurt(id);
            }
        }
        let ctx = EffectCtx {
            pos: center,
            dir: (center - strike.origin).normalize_or_zero(),
            target: Some(id),
            amount,
            critical,
            ..EffectCtx::new(strike.source, strike.chain)
        };
        if amount > 0.0 && strike.chain.coefficient > 0.0 {
            self.fire(Trigger::Hit, ctx);
            if critical {
                self.fire(Trigger::Crit, ctx);
            }
        }
        if let Some(s) = strike.status {
            self.afflict_enemy(id, s, strike.source, strike.chain);
        }
        if killed {
            self.enemy_killed(id, strike.flavour, ctx);
        }
    }

    pub(crate) fn afflict_enemy(
        &mut self,
        id: EntityId,
        mut hit: StatusHit,
        source: Source,
        chain: ProcChain,
    ) {
        hit.seconds *= self.state.player.stats.get(Stat::StatusDuration);
        hit.power *= self.state.player.stats.get(Stat::StatusPower);
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        // Bosses shrug off control but not harm.
        let control = matches!(
            hit.kind,
            StatusKind::Fear | StatusKind::Root | StatusKind::Charm
        );
        if e.invulnerable() || (control && e.def().boss) {
            return;
        }
        e.statuses.apply(hit, source, chain);
        if e.def().boss && e.statuses.frozen() {
            e.statuses.clear(StatusKind::Frost);
            e.statuses
                .apply(StatusHit { power: 2.0, ..hit }, source, chain);
        }
        let ctx = EffectCtx {
            pos: e.center(),
            target: Some(id),
            amount: hit.power,
            status: Some(hit.kind),
            ..EffectCtx::new(source, chain)
        };
        self.events.push(SimEvent::StatusApplied {
            actor: ActorRef::Enemy(id),
            kind: hit.kind,
            pos: ctx.pos,
        });
        self.fire(Trigger::StatusApplied, ctx);
    }

    pub(crate) fn step_enemy_statuses(&mut self, id: EntityId) {
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        if !e.statuses.any() {
            return;
        }
        let moving = flat(e.vel).length() > 1.0;
        let pulses = e.statuses.step(moving);
        let origin = e.pos;
        for (kind, pulse) in StatusKind::ALL.into_iter().zip(pulses) {
            let Some((amount, source, chain)) = pulse else {
                continue;
            };
            let strike = Strike {
                amount,
                flavour: status_flavour(kind),
                source,
                chain: chain.with(0.0),
                can_crit: false,
                knockback: Vec3::ZERO,
                status: None,
                origin,
            };
            self.damage_enemy(id, &strike);
        }
    }

    pub(crate) fn enemy_killed(&mut self, id: EntityId, flavour: Flavour, ctx: EffectCtx) {
        let Some(e) = self.state.enemies.get(id).copied() else {
            return;
        };
        self.events.push(SimEvent::EnemyDied {
            id,
            kind: e.kind,
            elite: e.elite,
            pos: e.pos,
            flavour,
            source: ctx.source,
        });
        self.state.stats.record_kill(e.kind, e.elite.is_some());
        if e.rewards {
            let gain = self.state.player.stats.get(Stat::CoinGain);
            let elite = if e.elite.is_some() { 3.0 } else { 1.0 };
            let worth = e.def().coins * elite * gain * self.state.price_scale;
            // Fractions are paid by chance so that small rewards keep their average.
            let whole = worth.floor();
            let coins = whole as u32 + self.state.rng.loot.chance(worth - whole) as u32;
            if coins > 0 {
                self.drop_pickup(PickupKind::Coins(coins), e.center());
            }
            if self.state.rng.loot.chance(0.06) {
                self.drop_pickup(PickupKind::Heal(8.0), e.center());
            }
        }
        if let Some(kind) = e.elite {
            self.elite_died(&e, kind);
        }
        if self.difficulty().death_retaliation && !e.def().boss {
            self.retaliate(&e);
        }
        let kit = self.character().kit;
        kit.enemy_killed(self, e.pos);
        self.fire(Trigger::Kill, ctx);
        if e.def().boss {
            self.boss_defeated(id, e.pos);
        }
    }

    /// Hard Winter: the dead throw a slow ring of blades that can be walked between.
    fn retaliate(&mut self, e: &crate::enemy::Enemy) {
        for i in 0..5 {
            let dir = forward(e.yaw + (i as f32 + 0.5) / 5.0 * std::f32::consts::TAU);
            let mut p = Projectile::new(
                ProjectileKind::StrawBlade,
                Side::Enemy,
                e.center() + dir * e.def().radius,
                dir * 6.0,
                Source::Enemy(e.kind),
            );
            p.damage = e.damage * 0.5;
            p.ticks = ticks(2.5);
            self.spawn_projectile(p);
        }
    }

    /// Damages everything on the enemy side within `blast.radius` and breaks props.
    pub fn explode(&mut self, pos: Vec3, blast: &Blast) {
        self.events.push(SimEvent::Explosion {
            pos,
            radius: blast.radius,
            flavour: blast.flavour,
            side: Side::Player,
            source: blast.source,
        });
        self.break_props(pos, blast.radius);
        self.fire(
            Trigger::Burst,
            EffectCtx {
                pos,
                amount: blast.damage,
                ..EffectCtx::new(blast.source, blast.chain)
            },
        );
        for slot in 0..self.state.enemies.slot_count() {
            let Some(id) = self.state.enemies.id_at(slot) else {
                continue;
            };
            let Some(e) = self.state.enemies.get(id) else {
                continue;
            };
            let to = e.center() - pos;
            let gap = (to.length() - e.def().radius).max(0.0);
            if gap > blast.radius || e.health <= 0.0 {
                continue;
            }
            let falloff = 1.0 - (1.0 - RIM_DAMAGE) * gap / blast.radius.max(1e-3);
            let push = flat(to).normalize_or_zero() + Vec3::Y * 0.35;
            self.damage_enemy(
                id,
                &Strike {
                    amount: blast.damage * falloff,
                    flavour: blast.flavour,
                    source: blast.source,
                    chain: blast.chain,
                    can_crit: blast.can_crit,
                    knockback: push * blast.knockback,
                    status: blast.status,
                    origin: pos,
                },
            );
        }
    }

    /// Strikes the player and every ally whose feet are within `radius` of `pos` and `height` of its level.
    pub(crate) fn enemy_area_hit(
        &mut self,
        pos: Vec3,
        radius: f32,
        height: f32,
        strike: &EnemyStrike,
    ) {
        self.enemy_hit_where(strike, |feet, r, _| {
            flat_distance(feet, pos) <= radius + r && (feet.y - pos.y).abs() <= height
        });
    }

    /// Strikes the player and every ally for which `inside(feet, radius, height)` holds. Returns whether any was.
    pub(crate) fn enemy_hit_where(
        &mut self,
        strike: &EnemyStrike,
        inside: impl Fn(Vec3, f32, f32) -> bool,
    ) -> bool {
        let mut hit = false;
        if self.state.player_alive() && inside(self.state.player.pos, PLAYER_RADIUS, PLAYER_HEIGHT)
        {
            hit = true;
            self.damage_player(strike);
        }
        for slot in 0..self.state.allies.slot_count() {
            let Some(id) = self.state.allies.id_at(slot) else {
                continue;
            };
            let Some(a) = self.state.allies.get(id) else {
                continue;
            };
            if inside(a.pos, a.def().radius, a.def().height) {
                hit = true;
                self.damage_ally(id, strike.amount);
            }
        }
        hit
    }

    pub fn damage_player(&mut self, strike: &EnemyStrike) {
        if !self.state.player_alive() || self.state.player.invulnerable > 0 {
            return;
        }
        self.state.player.invulnerable = MERCY_TICKS;
        self.wound_player(strike, true);
        if let Some(s) = strike.status
            && self.state.player_alive()
        {
            self.afflict_player(s, strike.source);
        }
    }

    pub(crate) fn afflict_player(&mut self, hit: StatusHit, source: Source) {
        let p = &mut self.state.player;
        p.statuses.apply(hit, source, ProcChain::root(0.0));
        self.events.push(SimEvent::StatusApplied {
            actor: ActorRef::Player,
            kind: hit.kind,
            pos: p.pos,
        });
    }

    pub(crate) fn step_player_statuses(&mut self) {
        let moving = flat(self.state.player.vel).length() > 1.0;
        let pulses = self.state.player.statuses.step(moving);
        let origin = self.state.player.pos;
        for (kind, pulse) in StatusKind::ALL.into_iter().zip(pulses) {
            let Some((amount, source, _)) = pulse else {
                continue;
            };
            let strike = EnemyStrike {
                amount,
                flavour: status_flavour(kind),
                source,
                status: None,
                origin,
            };
            self.wound_player(&strike, false);
        }
    }

    /// Applies harm past the mercy window. Only direct blows count as damage received for rules, or a burn would
    /// set off thorns twice a second.
    fn wound_player(&mut self, strike: &EnemyStrike, direct: bool) {
        if !self.state.player_alive() || strike.amount <= 0.0 {
            return;
        }
        let stats = self.state.player.stats;
        let brittle = if self.state.player.statuses.has(StatusKind::Brittle) {
            BRITTLE_TAKEN
        } else {
            1.0
        };
        let amount = (strike.amount
            * self.difficulty().enemy_damage
            * brittle
            * armour_factor(stats.get(Stat::Armour)))
        .min(DAMAGE_CEILING);
        let p = &mut self.state.player;
        let absorbed = amount.min(p.shield);
        let shield_broke = p.shield > 0.0 && absorbed >= p.shield;
        p.shield -= absorbed;
        p.health -= amount - absorbed;
        p.hurt_flash = 12;
        let pos = p.pos + Vec3::Y * PLAYER_HEIGHT * 0.5;
        let direction = flat(strike.origin - p.pos).normalize_or_zero();
        let lethal = p.health <= 0.0;
        self.state.stats.damage_taken += amount as f64;
        self.fight_drew_blood();
        self.events.push(SimEvent::PlayerHurt {
            amount,
            absorbed,
            flavour: strike.flavour,
            source: strike.source,
            direction,
        });
        let ctx = EffectCtx {
            pos,
            dir: direction,
            amount,
            ..EffectCtx::new(strike.source, ProcChain::root(1.0))
        };
        if shield_broke {
            self.events.push(SimEvent::ShieldBroken { pos });
            self.fire(Trigger::ShieldBreak, ctx);
        }
        if lethal && !self.survive_lethal(ctx) {
            self.state.player.health = 0.0;
            self.state.phase = RunPhase::Dead;
            self.state.stats.killed_by = Some(strike.source);
            self.events.push(SimEvent::PlayerDied {
                pos: self.state.player.pos,
                source: strike.source,
            });
            return;
        }
        if direct {
            self.fire(Trigger::DamageTaken, ctx);
        }
    }

    /// Looks for a rule that cancels the blow. This cannot wait for the queue: the player is dead or not now.
    fn survive_lethal(&mut self, ctx: EffectCtx) -> bool {
        let Some((item, rule, copies)) = self.fire_first(Trigger::LethalDamage, ctx) else {
            return false;
        };
        let share = crate::items::def(item).rules[rule]
            .actions
            .iter()
            .find_map(|a| match a {
                Effect::Survive { health } => Some(health.at(copies)),
                _ => None,
            });
        let Some(share) = share else { return false };
        let p = &mut self.state.player;
        p.health = p.stats.get(Stat::MaxHealth) * share.clamp(0.01, 1.0);
        p.invulnerable = ticks(1.5);
        self.events
            .push(SimEvent::LethalSurvived { pos: ctx.pos, item });
        true
    }

    /// Restores health and reports what did not fit to the rules.
    pub fn heal_player(&mut self, amount: f32, source: Source, chain: ProcChain) {
        if !self.state.player_alive() || amount <= 0.0 {
            return;
        }
        let healing = self.difficulty().healing;
        let p = &mut self.state.player;
        let amount = amount * p.stats.get(Stat::Healing) * healing;
        let gained = amount.min((p.stats.get(Stat::MaxHealth) - p.health).max(0.0));
        let excess = amount - gained;
        p.health += gained;
        let pos = p.pos + Vec3::Y;
        self.state.stats.healed += gained as f64;
        if gained > 0.0 {
            self.events.push(SimEvent::PlayerHealed {
                amount: gained,
                excess,
                source,
            });
        }
        self.fire(
            Trigger::Healed,
            EffectCtx {
                pos,
                amount: gained,
                excess,
                ..EffectCtx::new(source, chain)
            },
        );
    }

    /// Temporary health on top of the bar, never more than the bar itself.
    pub fn shield_player(&mut self, amount: f32) {
        self.shield_player_from(amount, Source::World, ProcChain::root(1.0));
    }

    /// Like `shield_player`, for a shield that comes from an event. Gaining some is itself an event for rules.
    pub(crate) fn shield_player_from(&mut self, amount: f32, source: Source, chain: ProcChain) {
        let p = &mut self.state.player;
        let before = p.shield;
        p.shield = (p.shield + amount).min(p.stats.get(Stat::MaxHealth));
        let gained = p.shield - before;
        if gained > 0.0 {
            let pos = p.pos + Vec3::Y;
            self.events.push(SimEvent::ShieldGained { amount: gained });
            let ctx = EffectCtx {
                pos,
                amount: gained,
                ..EffectCtx::new(source, chain)
            };
            self.fire(Trigger::ShieldGained, ctx);
        }
    }
}

pub fn status_flavour(kind: StatusKind) -> Flavour {
    match kind {
        StatusKind::Burn => Flavour::Fire,
        StatusKind::Poison => Flavour::Poison,
        StatusKind::Frost | StatusKind::Brittle => Flavour::Frost,
        StatusKind::Bleed => Flavour::Physical,
        StatusKind::Root => Flavour::Nature,
        StatusKind::Fear | StatusKind::Charm => Flavour::Arcane,
    }
}
