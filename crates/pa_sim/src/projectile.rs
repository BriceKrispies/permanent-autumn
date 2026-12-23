//! Projectiles of both sides, including seeds that stay planted where they land.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::DT;
use crate::chain::{ProcChain, Source};
use crate::combat::{Blast, EnemyStrike, Strike};
use crate::effects::EffectCtx;
use crate::enemy::GroundHazard;
use crate::events::{ActorRef, Flavour, Side, SimEvent};
use crate::ids::EntityId;
use crate::math::{approach, forward, segment_to_upright, ticks};
use crate::player::{PLAYER_HEIGHT, PLAYER_RADIUS};
use crate::rules::Trigger;
use crate::sim::Sim;
use crate::status::StatusHit;

/// What a projectile looks and sounds like. Behaviour lives in the fields of `Projectile`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectileKind {
    Seed,
    Thorn,
    PoisonFragment,
    RottenApple,
    StrawBlade,
    HayBale,
    PumpkinBomb,
    Arrow,
    IceShard,
    Ember,
    Loaf,
    Wisp,
    Petal,
    /// The reaper's crescent of cutting energy.
    Crescent,
    /// A splinter from an arrow that broke up.
    Splinter,
    /// A crow of the scarecrow's.
    Crow,
}

pub const MAX_PROJECTILES: usize = 512;
/// Damage is held below this so that no build can reach infinity.
pub const DAMAGE_CEILING: f32 = 1.0e12;
const HOMING_RANGE: f32 = 16.0;
/// Seconds a planted seed lives before it bursts (if it has a burst) and goes.
pub(crate) const PLANT_LIFE: f32 = 12.0;

/// What a projectile does when it bursts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Burst {
    pub radius: f32,
    pub damage: f32,
    pub coefficient: f32,
}

/// Splinters a shot breaks into where it lands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fragments {
    pub count: u32,
    /// Damage of each splinter.
    pub damage: f32,
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Projectile {
    pub kind: ProjectileKind,
    pub side: Side,
    pub pos: Vec3,
    pub vel: Vec3,
    pub gravity: f32,
    pub radius: f32,
    pub damage: f32,
    pub flavour: Flavour,
    pub source: Source,
    pub chain: ProcChain,
    pub can_crit: bool,
    pub knockback: f32,
    pub pierce: u32,
    /// Most recent victims, so that a piercing shot strikes each once.
    pub hits: [Option<EntityId>; 4],
    /// Turn rate toward enemies in radians per second.
    pub homing: f32,
    /// Remaining life.
    pub ticks: u32,
    pub status: Option<StatusHit>,
    pub burst: Option<Burst>,
    /// Multiplier on damage where it strikes the upper body of an enemy. 1 for shots without a weak point.
    pub weakpoint: f32,
    /// Breaks into splinters where it lands.
    pub fragments: Option<Fragments>,
    /// Stays where it lands and waits to be germinated.
    pub plants: bool,
    pub planted: bool,
    /// Carrier of a planted seed and the offset on it.
    pub stuck: Option<(EntityId, Vec3)>,
    /// Ticks until a triggered seed bursts.
    pub fuse: Option<u32>,
    /// How many times this line of plants has reproduced.
    pub generation: u8,
    /// Ticks for which a vortex still carries it.
    pub carried: u32,
    /// Left behind on impact by enemy projectiles.
    pub hazard: Option<GroundHazard>,
    /// Order of creation.
    pub serial: u64,
}

impl Projectile {
    pub fn new(
        kind: ProjectileKind,
        side: Side,
        pos: Vec3,
        vel: Vec3,
        source: Source,
    ) -> Projectile {
        Projectile {
            kind,
            side,
            pos,
            vel,
            gravity: 0.0,
            radius: 0.15,
            damage: 0.0,
            flavour: Flavour::Physical,
            source,
            chain: ProcChain::root(1.0),
            can_crit: false,
            knockback: 0.0,
            pierce: 0,
            hits: [None; 4],
            homing: 0.0,
            ticks: 240,
            status: None,
            burst: None,
            weakpoint: 1.0,
            fragments: None,
            plants: false,
            planted: false,
            stuck: None,
            fuse: None,
            generation: 0,
            carried: 0,
            hazard: None,
            serial: 0,
        }
    }
}

enum Contact {
    World(Vec3),
    Actor(ActorRef),
}

impl Sim {
    /// Adds a projectile. At the cap the oldest one of the same side gives way and hands its damage on.
    pub fn spawn_projectile(&mut self, mut p: Projectile) -> Option<EntityId> {
        p.serial = self.state.take_serial();
        let (own, other) = match p.side {
            Side::Player => (0, 1),
            Side::Enemy => (1, 0),
        };
        let (pool, shots) = (&mut self.state.projectiles, &mut self.state.shots);
        if pool.is_full() {
            let victim = match shots[own].pop_oldest(pool) {
                Some(id) => id,
                None => shots[other].pop_oldest(pool)?,
            };
            let old = pool.remove(victim)?;
            if old.side == p.side {
                p.damage += old.damage;
                if let (Some(b), Some(o)) = (p.burst.as_mut(), old.burst) {
                    b.damage = (b.damage + o.damage).min(DAMAGE_CEILING);
                }
            }
        }
        p.damage = p.damage.min(DAMAGE_CEILING);
        let id = pool.insert(p)?;
        shots[own].push(id, pool);
        self.events.push(SimEvent::ProjectileSpawned {
            id,
            kind: p.kind,
            side: p.side,
            pos: p.pos,
            vel: p.vel,
        });
        if p.side == Side::Player && !p.planted {
            let ctx = EffectCtx {
                pos: p.pos,
                dir: p.vel.normalize_or_zero(),
                projectile: Some(id),
                amount: p.damage,
                ..EffectCtx::new(p.source, p.chain)
            };
            self.fire(Trigger::ProjectileCreated, ctx);
        }
        Some(id)
    }

    pub(crate) fn step_projectiles(&mut self) {
        for slot in 0..self.state.projectiles.slot_count() {
            let Some(id) = self.state.projectiles.id_at(slot) else {
                continue;
            };
            let Some(mut p) = self.state.projectiles.get(id).copied() else {
                continue;
            };
            let alive = if p.planted {
                self.step_planted(&mut p)
            } else {
                self.step_flying(id, &mut p)
            };
            // Striking something can fill the pool and evict this very projectile; then there is nothing to update.
            if alive {
                if let Some(stored) = self.state.projectiles.get_mut(id) {
                    *stored = p;
                }
            } else {
                self.state.projectiles.remove(id);
            }
        }
    }

    fn step_planted(&mut self, p: &mut Projectile) -> bool {
        if let Some((carrier, offset)) = p.stuck {
            match self.state.enemies.get(carrier) {
                Some(e) if e.health > 0.0 => p.pos = e.pos + offset,
                _ => {
                    p.stuck = None;
                    p.pos.y = self.place.ground(p.pos, 0.1, 0.2).y + 0.05;
                }
            }
        }
        if let Some(fuse) = &mut p.fuse {
            if *fuse == 0 {
                self.burst_planted(p);
                return false;
            }
            *fuse -= 1;
            return true;
        }
        p.ticks = p.ticks.saturating_sub(1);
        // Seeds sown by items ripen by themselves, since not every character can call them up.
        if p.ticks == 0 && matches!(p.source, Source::Item(_)) {
            self.burst_planted(p);
        }
        p.ticks > 0
    }

    fn burst_planted(&mut self, p: &Projectile) {
        if let Some(b) = p.burst {
            self.explode(
                p.pos,
                &Blast {
                    radius: b.radius,
                    damage: b.damage,
                    flavour: p.flavour,
                    source: p.source,
                    chain: p.chain.with(b.coefficient),
                    status: None,
                    knockback: 3.0,
                    can_crit: true,
                },
            );
        }
        let kit = self.character().kit;
        kit.plant_burst(self, p.pos, p.generation);
    }

    fn step_flying(&mut self, id: EntityId, p: &mut Projectile) -> bool {
        if p.ticks == 0 {
            return false;
        }
        p.ticks -= 1;
        if p.carried > 0 {
            p.carried -= 1;
        } else {
            p.vel.y -= p.gravity * DT;
            if p.homing > 0.0 {
                self.steer_homing(p);
            }
        }
        let seg = p.vel * DT;
        let Some((contact, point, normal)) = self.first_contact(p, seg) else {
            p.pos += seg;
            if p.side == Side::Player {
                self.break_props(p.pos, 0.0);
            }
            return true;
        };
        let actor = match contact {
            Contact::World(_) => None,
            Contact::Actor(a) => Some(a),
        };
        self.events.push(SimEvent::ProjectileHit {
            id,
            kind: p.kind,
            side: p.side,
            pos: point,
            normal,
            actor,
        });
        p.pos = point;
        match p.side {
            Side::Player => self.player_projectile_landed(id, p, contact),
            Side::Enemy => {
                self.enemy_projectile_landed(p, actor);
                false
            }
        }
    }

    fn player_projectile_landed(
        &mut self,
        id: EntityId,
        p: &mut Projectile,
        contact: Contact,
    ) -> bool {
        let dir = p.vel.normalize_or_zero();
        let mut ctx = EffectCtx {
            pos: p.pos,
            dir,
            amount: p.damage,
            ..EffectCtx::new(p.source, p.chain)
        };
        match contact {
            Contact::Actor(ActorRef::Enemy(e)) => {
                // Struck high on the body, a shot finds the weak point.
                let weak = p.weakpoint > 1.0
                    && self
                        .state
                        .enemies
                        .get(e)
                        .is_some_and(|t| p.pos.y - t.pos.y >= t.def().height * 0.6);
                let amount = if weak {
                    p.damage * p.weakpoint
                } else {
                    p.damage
                };
                self.damage_enemy(
                    e,
                    &Strike {
                        amount,
                        flavour: p.flavour,
                        source: p.source,
                        chain: p.chain,
                        can_crit: p.can_crit,
                        knockback: dir * p.knockback,
                        status: p.status,
                        origin: p.pos - dir,
                    },
                );
                if weak {
                    self.events.push(SimEvent::WeakPointHit {
                        pos: p.pos,
                        target: e,
                    });
                    let kit = self.character().kit;
                    kit.precise_hit(self, e);
                }
                ctx.target = Some(e);
                self.fire(Trigger::ProjectileImpact, ctx);
                if p.plants {
                    let offset = self.state.enemies.get(e).map(|e| p.pos - e.pos);
                    p.stuck = offset.map(|o| (e, o));
                    self.plant(id, p);
                    return true;
                }
                if p.burst.is_none() && p.pierce > 0 {
                    p.pierce -= 1;
                    p.hits.rotate_right(1);
                    p.hits[0] = Some(e);
                    return true;
                }
            }
            _ => {
                self.break_props(p.pos, 0.6);
                self.fire(Trigger::ProjectileImpact, ctx);
                if p.plants {
                    if let Contact::World(normal) = contact {
                        p.pos += normal * 0.05;
                    }
                    self.plant(id, p);
                    return true;
                }
            }
        }
        if let Some(b) = p.burst {
            self.explode(
                p.pos,
                &Blast {
                    radius: b.radius,
                    damage: b.damage,
                    flavour: p.flavour,
                    source: p.source,
                    chain: p.chain.with(b.coefficient),
                    status: p.status,
                    knockback: p.knockback,
                    can_crit: p.can_crit,
                },
            );
        }
        if let Some(f) = p.fragments {
            self.splinter(p, f);
        }
        false
    }

    /// Splinters fly out in a ring from where a shot broke up.
    fn splinter(&mut self, p: &Projectile, f: Fragments) {
        let count = f.count.max(1);
        let turn = self.state.rng.skill.range(0.0, std::f32::consts::TAU);
        for i in 0..f.count {
            let angle = turn + i as f32 / count as f32 * std::f32::consts::TAU;
            let vel = forward(angle) * f.speed + Vec3::Y * 2.0;
            let mut child =
                Projectile::new(ProjectileKind::Splinter, Side::Player, p.pos, vel, p.source);
            child.damage = f.damage;
            child.gravity = 6.0;
            child.can_crit = p.can_crit;
            child.flavour = p.flavour;
            child.knockback = 1.0;
            child.chain = p.chain.with(0.5);
            child.ticks = ticks(0.5);
            self.spawn_projectile(child);
        }
    }

    fn plant(&mut self, id: EntityId, p: &mut Projectile) {
        p.planted = true;
        p.vel = Vec3::ZERO;
        p.ticks = crate::math::ticks(PLANT_LIFE);
        let boost = self.plant_boost(p.pos);
        if let Some(b) = &mut p.burst {
            b.damage *= boost;
        }
        self.events.push(SimEvent::ProjectilePlanted {
            id,
            kind: p.kind,
            pos: p.pos,
        });
        if p.side == Side::Player {
            let ctx = EffectCtx {
                pos: p.pos,
                projectile: Some(id),
                amount: p.damage,
                ..EffectCtx::new(p.source, p.chain)
            };
            self.fire(Trigger::ProjectilePlanted, ctx);
        }
    }

    fn enemy_projectile_landed(&mut self, p: &Projectile, actor: Option<ActorRef>) {
        let strike = EnemyStrike {
            amount: p.damage,
            flavour: p.flavour,
            source: p.source,
            status: p.status,
            origin: p.pos - p.vel.normalize_or_zero(),
        };
        if let Some(b) = p.burst {
            self.events.push(SimEvent::Explosion {
                pos: p.pos,
                radius: b.radius,
                flavour: p.flavour,
                side: Side::Enemy,
                source: p.source,
            });
            self.enemy_area_hit(p.pos, b.radius, 2.0, &strike);
        } else {
            match actor {
                Some(ActorRef::Player) => self.damage_player(&strike),
                Some(ActorRef::Ally(a)) => self.damage_ally(a, p.damage),
                _ => {}
            }
        }
        if let Some(h) = p.hazard {
            self.spawn_hazard(p.pos, &h, p.source);
        }
    }

    fn first_contact(&self, p: &Projectile, seg: Vec3) -> Option<(Contact, Vec3, Vec3)> {
        let len = seg.length();
        if len < 1e-6 {
            return None;
        }
        let dir = seg / len;
        let mut best = 1.0f32;
        let mut found = None;
        if let Some(h) = self.place.raycast(p.pos, dir, len) {
            best = h.distance / len;
            found = Some((Contact::World(h.normal), h.point, h.normal));
        }
        let mut test = |actor: ActorRef, feet: Vec3, radius: f32, height: f32| {
            let r = radius.min(height * 0.5);
            let reach = radius + p.radius;
            let (d2, s) = segment_to_upright(p.pos, seg, feet + Vec3::Y * r, height - 2.0 * r);
            if d2 < reach * reach && s <= best {
                best = s;
                found = Some((Contact::Actor(actor), p.pos + seg * s, -dir));
            }
        };
        match p.side {
            Side::Player => {
                for (id, e) in self.state.enemies.iter() {
                    if e.health > 0.0 && !p.hits.contains(&Some(id)) {
                        let d = e.def();
                        test(ActorRef::Enemy(id), e.pos, d.radius, d.height);
                    }
                }
            }
            Side::Enemy => {
                if !self.state.player.burrowed() {
                    test(
                        ActorRef::Player,
                        self.state.player.pos,
                        PLAYER_RADIUS,
                        PLAYER_HEIGHT,
                    );
                }
                for (id, a) in self.state.allies.iter() {
                    let d = a.def();
                    test(ActorRef::Ally(id), a.pos, d.radius, d.height);
                }
            }
        }
        found
    }

    fn steer_homing(&self, p: &mut Projectile) {
        let speed = p.vel.length();
        let heading = p.vel.normalize_or_zero();
        let mut best: Option<(f32, Vec3)> = None;
        for (id, e) in self.state.enemies.iter() {
            let to = e.center() - p.pos;
            let d = to.length();
            // Only what lies ahead: a missile that turns back looks broken.
            let ahead = to.dot(heading) > 0.3 * d;
            if e.health > 0.0
                && d < HOMING_RANGE
                && ahead
                && !p.hits.contains(&Some(id))
                && best.is_none_or(|(b, _)| d < b)
            {
                best = Some((d, to / d.max(1e-3)));
            }
        }
        if let Some((_, to)) = best {
            p.vel = approach(heading, to, p.homing * DT).normalize_or(heading) * speed;
        }
    }
}
