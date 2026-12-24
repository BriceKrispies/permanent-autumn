//! Decision making: whom to go for, whether to attack, and how to move meanwhile.

use glam::Vec3;

use super::Enemy;
use super::attack::{IDLE, Prey};
use crate::action::{Action, ActionKind, Phase};
use crate::boss::Scripted;
use crate::collide::Body;
use crate::events::{ActorRef, SimEvent};
use crate::ids::EntityId;
use crate::math::{
    approach, flat, flat_distance, forward, right, rotate_y, ticks, turn_toward, yaw_of,
};
use crate::nav::line_walkable;
use crate::player::{GRAVITY, PLAYER_HEIGHT, PLAYER_RADIUS};
use crate::sim::Sim;
use crate::status::StatusKind;
use crate::{DT, TICK_HZ};

/// Movement primitives. Distances are to the prey in metres.
#[derive(Clone, Copy, Debug)]
pub enum Behaviour {
    /// Keep perfectly still until the prey comes this close, strikes first or stays away for too many seconds.
    Ambush { wake: f32, patience: f32 },
    /// Back off while the prey is closer than this.
    Retreat { within: f32 },
    /// Circle the prey between these distances.
    Strafe { near: f32, far: f32 },
    /// Approach by way of a point beside and behind the prey, until this close.
    Flank { radius: f32 },
    /// Circle overhead at about this distance.
    Orbit { radius: f32 },
    /// Close in by the shared flow field, then hold at this distance.
    Pursue { stop: f32 },
}

/// Distance at which an ally draws attention away from the player.
const DISTRACTION: f32 = 7.0;
const ACCEL: f32 = 43.0;
/// Enemies close in faster than their listed speed says.
const APPROACH: f32 = 1.12;

impl Sim {
    /// How many enemies may threaten the player at once.
    pub fn attacker_limit(&self) -> u32 {
        (3.0 + (self.threat() - 1.0) * 0.5).min(6.0) as u32
    }

    pub(crate) fn step_enemies(&mut self) {
        let mut attackers = self
            .state
            .enemies
            .iter()
            .filter(|(_, e)| e.action.is_attacking())
            .count() as u32;
        for slot in 0..self.state.enemies.slot_count() {
            let Some(id) = self.state.enemies.id_at(slot) else {
                continue;
            };
            self.step_enemy_statuses(id);
            self.step_enemy(id, &mut attackers);
        }
    }

    /// The dead stay until the end of the tick so that effects about them can still find them.
    pub(crate) fn bury_enemies(&mut self) {
        for slot in 0..self.state.enemies.slot_count() {
            let Some(id) = self.state.enemies.id_at(slot) else {
                continue;
            };
            if self.state.enemies.get(id).is_some_and(|e| e.health <= 0.0) {
                self.state.enemies.remove(id);
            }
        }
    }

    fn step_enemy(&mut self, id: EntityId, attackers: &mut u32) {
        if self.direct_boss(id) {
            return;
        }
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        if e.health <= 0.0 {
            return;
        }
        e.age += 1;
        for t in [
            &mut e.hurt_flash,
            &mut e.cooldown,
            &mut e.poise,
            &mut e.retort,
        ] {
            *t = t.saturating_sub(1);
        }
        e.cooldowns
            .iter_mut()
            .for_each(|c| *c = c.saturating_sub(1));
        if e.statuses.frozen() {
            self.integrate(id, Vec3::ZERO, None);
            return;
        }
        let e = *e;
        let prey = self.choose_prey(id, &e);
        if let Some(stored) = self.state.enemies.get_mut(id) {
            stored.target = prey.map(|p| p.actor);
        }
        self.elite_tick(id, &e);
        match e.action.kind {
            ActionKind::Attack(i) => {
                let motion = self.step_attack(id, i, prey);
                self.integrate(id, Vec3::ZERO, motion);
            }
            ActionKind::Rise | ActionKind::Stagger | ActionKind::Transform => {
                if let Some(e) = self.state.enemies.get_mut(id) {
                    e.action.ticks += 1;
                    if e.action.ticks >= e.action.duration {
                        e.action = Action::NONE;
                    }
                }
                self.integrate(id, Vec3::ZERO, None);
            }
            _ => {
                let fleeing = e.statuses.has(StatusKind::Fear);
                if let Some(p) = prey
                    && !fleeing
                    && self.try_attack(id, &e, &p, attackers)
                {
                    return;
                }
                let wish = match prey {
                    Some(p) if fleeing => flat(e.pos - p.feet).normalize_or_zero(),
                    Some(p) => self.steer(id, &e, &p),
                    None => Vec3::ZERO,
                };
                let face = match prey {
                    Some(p) if !fleeing => flat(p.feet - e.pos),
                    _ => wish,
                };
                if face.length() > 0.1
                    && (e.awake || wish != Vec3::ZERO)
                    && let Some(e) = self.state.enemies.get_mut(id)
                {
                    e.yaw = turn_toward(e.yaw, yaw_of(face), e.def().turn);
                }
                self.integrate(id, wish, None);
            }
        }
    }

    fn choose_prey(&self, id: EntityId, e: &Enemy) -> Option<Prey> {
        if e.statuses.has(StatusKind::Charm) {
            return self
                .state
                .enemies
                .iter()
                .filter(|(o, x)| *o != id && x.health > 0.0)
                .min_by(|a, b| a.1.pos.distance(e.pos).total_cmp(&b.1.pos.distance(e.pos)))
                .map(|(o, x)| Prey {
                    actor: ActorRef::Enemy(o),
                    feet: x.pos,
                    height: x.def().height,
                });
        }
        let me = &self.state.player;
        let to_player = if self.state.player_alive() {
            me.pos.distance(e.pos)
        } else {
            f32::INFINITY
        };
        // Bosses are not so easily distracted.
        let lure = if e.def().boss {
            0.0
        } else {
            DISTRACTION.min(to_player * 0.7)
        };
        let ally = self
            .state
            .allies
            .iter()
            .map(|(a, x)| (x.pos.distance(e.pos), a, x))
            .filter(|(d, ..)| *d < lure)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, a, x)) = ally {
            return Some(Prey {
                actor: ActorRef::Ally(a),
                feet: x.pos,
                height: x.def().height,
            });
        }
        self.state.player_alive().then_some(Prey {
            actor: ActorRef::Player,
            feet: me.pos,
            height: PLAYER_HEIGHT,
        })
    }

    fn try_attack(&mut self, id: EntityId, e: &Enemy, prey: &Prey, attackers: &mut u32) -> bool {
        let def = e.def();
        let dist = flat_distance(e.pos, prey.feet);
        let scripted = self.scripted_move(id, e, dist);
        match scripted {
            Scripted::Hold => return false,
            Scripted::Free if e.cooldown > 0 => return false,
            _ => {}
        }
        let mask = self.boss_moves(id).unwrap_or(u16::MAX);
        let may_threaten = def.boss || *attackers < self.attacker_limit();
        let mut sight = None;
        let mut weights = [0.0f32; super::MAX_ATTACKS];
        for (i, a) in def.attacks.iter().enumerate() {
            let usable = mask & (1 << i) != 0
                && e.cooldowns[i] == 0
                && (a.range.0..=a.range.1).contains(&dist)
                && (may_threaten || !a.pattern.is_offensive());
            if !usable {
                continue;
            }
            let clear = !a.pattern.needs_sight()
                || *sight.get_or_insert_with(|| {
                    self.place
                        .segment_clear(e.center(), prey.feet + Vec3::Y * prey.height * 0.6)
                });
            if clear {
                // What has not been seen for longest is by far the likeliest, so that every move gets its turn
                // without the order becoming predictable.
                let waited = (e.age - e.used_at[i]) as f32 / TICK_HZ as f32;
                weights[i] = a.weight * (1.0 + waited * waited);
            }
        }
        if let Scripted::Move(m) = scripted {
            weights = Default::default();
            weights[m as usize] = 1.0;
        }
        if weights.iter().all(|w| *w <= 0.0) {
            return false;
        }
        let i = self.state.rng.ai.weighted(&weights[..def.attacks.len()]);
        let a = &def.attacks[i];
        let own = a.cooldown * IDLE * self.state.rng.ai.range(0.85, 1.25);
        if a.pattern.is_offensive() && !def.boss {
            *attackers += 1;
        }
        if def.boss {
            self.wither_leavings(e);
            if matches!(scripted, Scripted::Free) {
                self.chose_freely(id);
            }
        }
        let Some(e) = self.state.enemies.get_mut(id) else {
            return false;
        };
        e.awake = true;
        e.action = Action::start(
            ActionKind::Attack(i as u8),
            Phase::Anticipation,
            ticks(a.anticipation),
        );
        e.cooldowns[i] = ticks(a.anticipation + a.release + a.recovery + own);
        e.used_at[i] = e.age;
        e.aim = prey.feet;
        let (kind, pos) = (e.kind, e.pos);
        self.events.push(SimEvent::EnemyAttackStarted {
            id,
            kind,
            attack: i as u8,
            pos,
        });
        self.integrate(id, Vec3::ZERO, None);
        true
    }

    /// Desired movement as a share of full speed.
    fn steer(&mut self, id: EntityId, e: &Enemy, prey: &Prey) -> Vec3 {
        let to = flat(prey.feet - e.pos);
        let dist = to.length().max(1e-3);
        let ahead = to / dist;
        let around = right(yaw_of(ahead)) * e.side;
        for b in e.def().behaviours {
            let wish = match *b {
                Behaviour::Ambush { wake, patience } => {
                    if e.awake {
                        None
                    } else if dist > wake && e.age < ticks(patience) {
                        Some(Vec3::ZERO)
                    } else {
                        if let Some(e) = self.state.enemies.get_mut(id) {
                            e.awake = true;
                        }
                        None
                    }
                }
                Behaviour::Retreat { within } => {
                    (dist < within).then(|| self.open_way(e, -ahead, around))
                }
                Behaviour::Strafe { near, far } => (near..=far)
                    .contains(&dist)
                    .then(|| self.open_way(e, around * 0.6, -around * 0.6)),
                Behaviour::Flank { radius } => {
                    let facing = forward(self.state.player.yaw);
                    let spot = prey.feet + rotate_y(facing, 2.0 * e.side) * radius;
                    let way = flat(spot - e.pos);
                    // Only from the prey's front, and only when nothing blocks the detour.
                    let useful =
                        dist > radius * 1.1 && dist < radius * 4.0 && facing.dot(-ahead) > 0.3;
                    (useful && line_walkable(&self.place.level.nav, e.pos, spot))
                        .then(|| way.normalize_or_zero())
                }
                Behaviour::Orbit { radius } => {
                    let correction = ahead * ((dist - radius) / radius).clamp(-1.0, 1.0);
                    Some((around + correction * 1.5).normalize_or_zero())
                }
                Behaviour::Pursue { stop } => Some(if dist > stop {
                    self.way_to(e, prey, ahead)
                } else {
                    self.open_way(e, around * 0.35, Vec3::ZERO)
                }),
            };
            if let Some(w) = wish {
                return w;
            }
        }
        Vec3::ZERO
    }

    /// `wish` if a few steps that way stay on walkable ground, otherwise `instead`.
    fn open_way(&self, e: &Enemy, wish: Vec3, instead: Vec3) -> Vec3 {
        let nav = &self.place.level.nav;
        let next = |d: Vec3| e.pos + d.normalize_or_zero() * 1.5;
        if e.def().hover.is_some() || line_walkable(nav, e.pos, next(wish)) {
            wish
        } else if line_walkable(nav, e.pos, next(instead)) {
            instead
        } else {
            Vec3::ZERO
        }
    }

    fn way_to(&self, e: &Enemy, prey: &Prey, ahead: Vec3) -> Vec3 {
        let nav = &self.place.level.nav;
        if e.def().hover.is_some()
            || (flat_distance(e.pos, prey.feet) < 14.0 && line_walkable(nav, e.pos, prey.feet))
        {
            return ahead;
        }
        // The shared field leads to the player; other prey is close enough to be reached directly.
        match prey.actor {
            ActorRef::Player => self.flow.direction(nav, e.pos).unwrap_or(ahead),
            _ => ahead,
        }
    }

    /// Moves an enemy for one tick: `wish` is a share of its speed, `motion` a velocity demanded by an attack.
    fn integrate(&mut self, id: EntityId, wish: Vec3, motion: Option<Vec3>) {
        let push = self.separation(id);
        let Some(e) = self.state.enemies.get(id).copied() else {
            return;
        };
        let def = e.def();
        let pace = def.speed
            * APPROACH
            * e.statuses.speed_factor()
            * e.elite.map_or(1.0, |k| k.def().speed);
        let rooted = e.statuses.has(StatusKind::Root) || e.statuses.frozen();
        let mut vel = e.vel;
        match (motion, def.hover) {
            (Some(m), _) if !rooted => vel = m,
            (_, Some(hover)) => {
                let floor = self.place.level.ground.height(e.pos.x, e.pos.z);
                let climb = (floor + hover - e.pos.y).clamp(-6.0, 6.0) * 2.0;
                vel = approach(vel, wish * pace + push + Vec3::Y * climb, ACCEL * DT);
            }
            _ => {
                let run = approach(flat(vel), wish * pace + push, ACCEL * DT);
                vel = Vec3::new(
                    run.x,
                    if e.grounded && vel.y <= 0.0 {
                        0.0
                    } else {
                        vel.y - GRAVITY * DT
                    },
                    run.z,
                );
            }
        }
        let mut body = Body {
            pos: e.pos,
            vel,
            radius: def.radius,
            height: def.height,
            step: 0.5,
            grounded: e.grounded,
        };
        let report = self.place.move_body(&mut body);
        self.keep_in_arena(id, e.pos, &mut body);
        let lost = body.pos.y < self.place.level.kill_height;
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        (e.pos, e.vel, e.grounded) = (body.pos, body.vel, body.grounded);
        if report.hit_wall {
            e.side = -e.side;
            // Running into a wall ends a charge.
            if e.action.is_attacking()
                && e.action.phase == Phase::Release
                && motion.is_some()
                && def.hover.is_none()
            {
                e.charge = Vec3::new(0.0, e.charge.y, 0.0);
            }
        }
        if lost {
            // Out of the world: gone without reward and without setting anything off.
            e.health = 0.0;
        }
    }

    /// Velocity that keeps bodies apart from each other and from the player.
    fn separation(&self, id: EntityId) -> Vec3 {
        let Some(e) = self.state.enemies.get(id) else {
            return Vec3::ZERO;
        };
        let r = e.def().radius;
        let mut push = Vec3::ZERO;
        let mut apart = |other: Vec3, reach: f32, strength: f32| {
            let d = flat(e.pos - other);
            let len = d.length();
            if len < reach && (e.pos.y - other.y).abs() < e.def().height {
                // Exactly coincident bodies part along a direction of their own.
                let out = if len > 1e-3 {
                    d / len
                } else {
                    forward(id.slot as f32)
                };
                push += out * (1.0 - len / reach) * strength;
            }
        };
        for (o, x) in self.state.enemies.iter() {
            if o != id && x.health > 0.0 {
                apart(x.pos, r + x.def().radius + 0.35, 6.0);
            }
        }
        apart(self.state.player.pos, r + PLAYER_RADIUS + 0.2, 10.0);
        push
    }
}
