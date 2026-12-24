//! Attack primitives. Every attack winds up, commits its aim before release, strikes and recovers, so that moving
//! in time always avoids it.

use glam::Vec3;

use super::{Arrival, Enemy, EnemyKind};
use crate::DT;
use crate::action::{Action, Phase};
use crate::chain::{ProcChain, Source};
use crate::combat::{EnemyStrike, Strike};
use crate::events::{ActorRef, Flavour, Side, SimEvent};
use crate::field::{Field, FieldKind, Follow};
use crate::ids::EntityId;
use crate::math::{ballistic, flat, flat_distance, forward, rotate_y, ticks, turn_toward, yaw_of};
use crate::player::GRAVITY;
use crate::projectile::{Burst, Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::status::{StatusHit, StatusKind};

/// Something an attack leaves on the ground. In attack data `damage` is a coefficient of the attacker's damage.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GroundHazard {
    pub kind: FieldKind,
    pub radius: f32,
    pub seconds: f32,
    pub damage: f32,
    /// Seconds of visible warning before it hurts.
    pub delay: f32,
    pub flavour: Flavour,
    pub status: Option<StatusHit>,
}

impl GroundHazard {
    pub fn scaled(self, damage: f32) -> GroundHazard {
        GroundHazard {
            damage: self.damage * damage,
            ..self
        }
    }
}

/// Longest wait in seconds between recovering from one attack and starting a different one.
const PAUSE: f32 = 1.2;
/// Share of the old idle time between attacks that is left.
pub(crate) const IDLE: f32 = 0.78;

#[derive(Clone, Copy, Debug)]
pub enum Pattern {
    /// Strikes a sector in front once.
    Sweep {
        reach: f32,
        half_angle: f32,
    },
    /// Runs straight along the committed aim for the whole release, striking whatever it touches once. Flyers dive.
    Rush {
        speed: f32,
        width: f32,
    },
    /// Jumps to the committed spot and strikes around the landing.
    Leap {
        radius: f32,
    },
    /// Strikes around a point this far ahead; `ring` adds an expanding wave (speed, final radius) to jump over.
    Slam {
        radius: f32,
        ahead: f32,
        ring: Option<(f32, f32)>,
    },
    /// Straight shots in a fan. A `fan` of a full turn makes an even ring.
    Shoot {
        kind: ProjectileKind,
        count: u32,
        fan: f32,
        speed: f32,
        radius: f32,
    },
    /// Tight bundles of shots thrown out evenly all around, the first at the victim. The gaps between them are wide
    /// enough to step into.
    Sheaves {
        kind: ProjectileKind,
        sheaves: u32,
        each: u32,
        speed: f32,
        radius: f32,
    },
    /// Shots in an arc that burst where they land. The first goes to the committed spot, others around it.
    Lob {
        kind: ProjectileKind,
        count: u32,
        scatter: f32,
        speed: f32,
        burst: f32,
        hazard: Option<GroundHazard>,
    },
    /// Hazards placed on the committed spot.
    Deny {
        hazard: GroundHazard,
        count: u32,
        scatter: f32,
    },
    /// Blocks most damage from the front for the whole release.
    Guard,
    /// Shields allies nearby by a share of their health.
    Support {
        radius: f32,
        share: f32,
    },
    Summon {
        kind: EnemyKind,
        count: u32,
    },
    /// A hazard that moves with the attacker and drags victims in, for the whole release.
    Storm {
        radius: f32,
        pull: f32,
    },
}

impl Pattern {
    pub fn needs_sight(&self) -> bool {
        matches!(
            self,
            Pattern::Rush { .. }
                | Pattern::Leap { .. }
                | Pattern::Shoot { .. }
                | Pattern::Sheaves { .. }
                | Pattern::Storm { .. }
        )
    }

    /// Whether it does harm, and so needs one of the limited attack turns.
    pub fn is_offensive(&self) -> bool {
        !matches!(
            self,
            Pattern::Guard | Pattern::Support { .. } | Pattern::Summon { .. }
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AttackDef {
    pub name: &'static str,
    /// Distance to the victim between which it is used.
    pub range: (f32, f32),
    pub anticipation: f32,
    /// Seconds before release at which the aim stops following the victim.
    pub commit: f32,
    pub release: f32,
    pub recovery: f32,
    /// Seconds before this attack may be used again. Others may follow after `PAUSE` at most.
    pub cooldown: f32,
    pub pattern: Pattern,
    /// Coefficient of the attacker's damage.
    pub damage: f32,
    pub flavour: Flavour,
    pub status: Option<StatusHit>,
    /// Share of walking speed kept toward the victim during release.
    pub drift: f32,
    pub weight: f32,
}

impl AttackDef {
    pub const NEW: AttackDef = AttackDef {
        name: "",
        range: (0.0, 3.0),
        anticipation: 0.5,
        commit: 0.25,
        release: 0.1,
        recovery: 0.5,
        cooldown: 1.5,
        pattern: Pattern::Guard,
        damage: 1.0,
        flavour: Flavour::Physical,
        status: None,
        drift: 0.0,
        weight: 1.0,
    };
}

/// What an enemy is currently after.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Prey {
    pub actor: ActorRef,
    pub feet: Vec3,
    pub height: f32,
}

impl Enemy {
    fn enemy_strike(&self, a: &AttackDef) -> EnemyStrike {
        EnemyStrike {
            amount: self.damage * a.damage,
            flavour: a.flavour,
            source: Source::Enemy(self.kind),
            status: a.status.or_else(|| self.elite.and_then(|e| e.def().on_hit)),
            origin: self.center(),
        }
    }
}

impl Sim {
    /// Advances the attack an enemy is in. Returns the velocity it demands, if the attack moves the enemy itself.
    pub(super) fn step_attack(
        &mut self,
        id: EntityId,
        index: u8,
        prey: Option<Prey>,
    ) -> Option<Vec3> {
        let e = self.state.enemies.get_mut(id)?;
        let def = e.def();
        let a = &def.attacks[index as usize];
        e.action.ticks += 1;
        let done = e.action.ticks >= e.action.duration;
        match e.action.phase {
            Phase::Anticipation => {
                if e.action.remaining() > ticks(a.commit)
                    && let Some(p) = prey
                {
                    e.aim = p.feet;
                }
                e.yaw = turn_toward(e.yaw, yaw_of(e.aim - e.pos), def.turn * 1.5);
                if done {
                    e.action.enter(Phase::Release, ticks(a.release));
                    // The strike goes where the aim is even if the body had no time to turn all the way.
                    e.yaw = yaw_of(e.aim - e.pos);
                    e.struck = false;
                    let e = *e;
                    let dir = flat(e.aim - e.pos).normalize_or(forward(e.yaw));
                    self.events.push(SimEvent::EnemyAttackReleased {
                        id,
                        kind: e.kind,
                        attack: index,
                        pos: e.pos,
                        dir,
                    });
                    self.begin_release(id, e, a, dir);
                }
                None
            }
            Phase::Release => {
                let e = *e;
                let motion = self.during_release(id, &e, a, prey);
                if done {
                    self.end_release(id, a);
                }
                motion
            }
            Phase::Recovery => {
                if done {
                    e.action = Action::NONE;
                }
                None
            }
        }
    }

    fn begin_release(&mut self, id: EntityId, e: Enemy, a: &AttackDef, dir: Vec3) {
        let strike = e.enemy_strike(a);
        let reach_up = e.def().height + 0.5;
        match a.pattern {
            Pattern::Sweep { reach, half_angle } => {
                self.strike_where(id, &strike, |feet, r, _| {
                    let to = flat(feet - e.pos);
                    let level = (feet.y - e.pos.y).abs() < reach_up;
                    level
                        && to.length() <= reach + r
                        && (to.length() < 0.5 || to.angle_between(dir) <= half_angle)
                });
            }
            Pattern::Rush { speed, .. } => {
                let dir = if e.def().hover.is_some() {
                    (e.aim + Vec3::Y * 1.0 - e.center()).normalize_or(dir)
                } else {
                    dir
                };
                self.set_charge(id, dir * speed);
            }
            Pattern::Leap { .. } => {
                let v = ballistic(e.pos, e.aim, a.release, GRAVITY);
                self.set_charge(id, v);
            }
            Pattern::Slam {
                radius,
                ahead,
                ring,
            } => {
                let mut at = e.pos + dir * ahead;
                // A flyer's blow lands on the ground beneath it, where the victims stand.
                if e.def().hover.is_some() {
                    at.y = self.place.ground(at + Vec3::Y * 0.5, 0.2, 0.5).y;
                }
                self.events.push(SimEvent::Explosion {
                    pos: at,
                    radius,
                    flavour: a.flavour,
                    side: Side::Enemy,
                    source: strike.source,
                });
                self.strike_where(id, &strike, |feet, r, _| {
                    flat_distance(feet, at) <= radius + r && (feet.y - at.y).abs() < 1.5
                });
                if let Some((speed, last)) = ring {
                    let mut f = Field::new(
                        FieldKind::ShockRing,
                        Side::Enemy,
                        at,
                        radius,
                        (last - radius) / speed,
                        strike.source,
                    );
                    f.growth = speed;
                    f.ring = true;
                    f.damage = strike.amount * 0.7;
                    f.flavour = a.flavour;
                    self.spawn_field(f);
                }
            }
            Pattern::Shoot {
                kind,
                count,
                fan,
                speed,
                radius,
            } => {
                let muzzle = e.center() + dir * e.def().radius;
                let base = (e.aim + Vec3::Y * 1.0 - muzzle).normalize_or(dir);
                let full = fan >= std::f32::consts::TAU - 0.01;
                for i in 0..count {
                    let angle = if full {
                        fan * i as f32 / count as f32
                    } else if count > 1 {
                        fan * (i as f32 / (count - 1) as f32 - 0.5)
                    } else {
                        0.0
                    };
                    let mut p =
                        self.enemy_shot(&e, kind, muzzle, rotate_y(base, angle) * speed, &strike);
                    p.radius = radius;
                    self.spawn_projectile(p);
                }
            }
            Pattern::Sheaves {
                kind,
                sheaves,
                each,
                speed,
                radius,
            } => {
                let muzzle = e.center() + dir * e.def().radius;
                let base = (e.aim + Vec3::Y * 1.0 - muzzle).normalize_or(dir);
                for i in 0..sheaves * each {
                    let (sheaf, straw) = (i / each, i % each);
                    let angle = sheaf as f32 / sheaves as f32 * std::f32::consts::TAU
                        + (straw as f32 - (each - 1) as f32 * 0.5) * 0.07;
                    let mut p =
                        self.enemy_shot(&e, kind, muzzle, rotate_y(base, angle) * speed, &strike);
                    p.radius = radius;
                    self.spawn_projectile(p);
                }
            }
            Pattern::Lob {
                kind,
                count,
                scatter,
                speed,
                burst,
                hazard,
            } => {
                let muzzle = e.center() + Vec3::Y * e.def().height * 0.3;
                for i in 0..count {
                    let at = self.scattered(e.aim, i, scatter);
                    let gravity = 18.0;
                    let flight = (muzzle.distance(at) / speed).clamp(0.6, 1.8);
                    let mut p = self.enemy_shot(
                        &e,
                        kind,
                        muzzle,
                        ballistic(muzzle, at, flight, gravity),
                        &strike,
                    );
                    p.gravity = gravity;
                    p.radius = 0.25;
                    p.burst = Some(Burst {
                        radius: burst,
                        damage: strike.amount,
                        coefficient: 0.0,
                    });
                    p.hazard = hazard.map(|h| h.scaled(e.damage));
                    self.spawn_projectile(p);
                }
            }
            Pattern::Deny {
                hazard,
                count,
                scatter,
            } => {
                for i in 0..count {
                    let mut at = self.scattered(e.aim, i, scatter);
                    at.y = self.place.ground(at + Vec3::Y * 0.5, 0.2, 0.5).y;
                    self.spawn_hazard(at, &hazard.scaled(e.damage), strike.source);
                }
            }
            Pattern::Guard => {
                if let Some(e) = self.state.enemies.get_mut(id) {
                    e.guarding = true;
                }
            }
            Pattern::Support { radius, share } => {
                self.events.push(SimEvent::EnemySupported {
                    id,
                    pos: e.pos,
                    radius,
                });
                for (_, other) in self.state.enemies.iter_mut() {
                    if other.pos.distance(e.pos) <= radius && !other.def().boss {
                        other.shield = other.shield.max(other.max_health * share);
                        other.max_shield = other.max_shield.max(other.shield);
                    }
                }
            }
            Pattern::Summon { kind, count } => {
                for i in 0..count {
                    let out =
                        rotate_y(dir, (i as f32 + 0.5) / count as f32 * std::f32::consts::TAU);
                    let at = e.pos + out * (e.def().radius + 3.0);
                    self.spawn_enemy(
                        kind,
                        at,
                        Arrival {
                            rise: 1.0,
                            ..Arrival::default()
                        },
                    );
                }
            }
            Pattern::Storm { radius, pull } => {
                let mut f = Field::new(
                    FieldKind::ThresherStorm,
                    Side::Enemy,
                    e.pos,
                    radius,
                    a.release,
                    strike.source,
                );
                f.follow = Follow::Enemy(id);
                f.damage = strike.amount;
                f.flavour = a.flavour;
                f.pull = pull;
                f.pulse = 20;
                self.spawn_field(f);
            }
        }
    }

    fn during_release(
        &mut self,
        id: EntityId,
        e: &Enemy,
        a: &AttackDef,
        prey: Option<Prey>,
    ) -> Option<Vec3> {
        match a.pattern {
            Pattern::Rush { width, .. } => {
                if !e.struck {
                    let (low, high) = (e.pos.y - 0.3, e.pos.y + e.def().height);
                    let hit = self.strike_where(id, &e.enemy_strike(a), |feet, r, h| {
                        flat_distance(feet, e.pos) <= width + r && feet.y < high && feet.y + h > low
                    });
                    if hit && let Some(e) = self.state.enemies.get_mut(id) {
                        e.struck = true;
                    }
                }
                // A charge that leaves the ground falls like anything else.
                let fall = if e.def().hover.is_some() || e.grounded {
                    e.charge.y
                } else {
                    e.vel.y - GRAVITY * DT
                };
                Some(Vec3::new(e.charge.x, fall, e.charge.z))
            }
            Pattern::Leap { .. } => {
                // The jump is steered by gravity alone once it has begun.
                let airtime = e.action.ticks as f32 * DT;
                Some(e.charge - Vec3::Y * GRAVITY * airtime)
            }
            _ if a.drift > 0.0 => {
                let to = prey
                    .map(|p| flat(p.feet - e.pos).normalize_or_zero())
                    .unwrap_or_default();
                Some(to * e.def().speed * a.drift + Vec3::Y * e.vel.y.min(0.0))
            }
            _ => None,
        }
    }

    fn end_release(&mut self, id: EntityId, a: &AttackDef) {
        let jitter = self.state.rng.ai.range(0.85, 1.25);
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        e.action.enter(Phase::Recovery, ticks(a.recovery));
        // Only a short breath holds every attack back. Were it the full cooldown, one rarely used move would silence
        // all the others for as long.
        // Bosses leave the least dead time.
        let idle = if e.def().boss { IDLE * 0.8 } else { IDLE };
        e.cooldown = ticks(a.recovery + a.cooldown.min(PAUSE) * idle * jitter);
        e.guarding = false;
        if let Pattern::Rush { .. } = a.pattern {
            e.vel *= 0.3;
        }
        let e = *e;
        if let Pattern::Leap { radius } = a.pattern {
            self.strike_where(id, &e.enemy_strike(a), |feet, r, _| {
                flat_distance(feet, e.pos) <= radius + r && (feet.y - e.pos.y).abs() < 1.2
            });
        }
    }

    fn set_charge(&mut self, id: EntityId, v: Vec3) {
        if let Some(e) = self.state.enemies.get_mut(id) {
            e.charge = v;
        }
    }

    /// First shot on the spot, the rest spread evenly around it.
    pub(crate) fn scattered(&mut self, center: Vec3, i: u32, scatter: f32) -> Vec3 {
        if i == 0 {
            return center;
        }
        let r = scatter * self.state.rng.ai.range(0.6, 1.0);
        center + forward(i as f32 * 2.4) * r
    }

    /// A charmed enemy's shots fly for the player.
    fn enemy_shot(
        &self,
        e: &Enemy,
        kind: ProjectileKind,
        pos: Vec3,
        vel: Vec3,
        strike: &EnemyStrike,
    ) -> Projectile {
        let charmed = e.statuses.has(StatusKind::Charm);
        let side = if charmed { Side::Player } else { Side::Enemy };
        let mut p = Projectile::new(kind, side, pos, vel, strike.source);
        p.damage = strike.amount;
        p.flavour = strike.flavour;
        p.status = strike.status;
        p.chain = ProcChain::root(0.0);
        p.ticks = ticks(4.0);
        p
    }

    /// Strikes everyone the attacker is hostile to inside a shape. A charmed attacker is hostile to its own.
    fn strike_where(
        &mut self,
        id: EntityId,
        strike: &EnemyStrike,
        inside: impl Fn(Vec3, f32, f32) -> bool,
    ) -> bool {
        let charmed = self
            .state
            .enemies
            .get(id)
            .is_some_and(|e| e.statuses.has(StatusKind::Charm));
        if !charmed {
            return self.enemy_hit_where(strike, inside);
        }
        let mut hit = false;
        for slot in 0..self.state.enemies.slot_count() {
            let Some(other) = self.state.enemies.id_at(slot).filter(|o| *o != id) else {
                continue;
            };
            let Some(o) = self.state.enemies.get(other) else {
                continue;
            };
            if inside(o.pos, o.def().radius, o.def().height) {
                hit = true;
                self.damage_enemy(
                    other,
                    &Strike {
                        amount: strike.amount,
                        flavour: strike.flavour,
                        source: strike.source,
                        chain: ProcChain::root(0.0),
                        can_crit: false,
                        knockback: Vec3::ZERO,
                        status: strike.status,
                        origin: strike.origin,
                    },
                );
            }
        }
        hit
    }
}
