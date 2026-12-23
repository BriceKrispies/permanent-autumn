//! Creatures fighting for the player. Their blows use the same path as the player's own.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::DT;
use crate::action::{Action, ActionKind, Phase};
use crate::chain::{ProcChain, Source};
use crate::collide::Body;
use crate::combat::{Blast, Strike};
use crate::effects::EffectCtx;
use crate::events::{Flavour, SimEvent};
use crate::ids::EntityId;
use crate::math::{approach, flat, flat_distance, ticks, turn_toward, yaw_of};
use crate::projectile::DAMAGE_CEILING;
use crate::rules::Trigger;
use crate::sim::Sim;

pub const MAX_ALLIES: usize = 24;
const SIGHT: f32 = 24.0;
/// Allies further from the player than this without a target come back.
const HEEL: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AllyKind {
    PumpkinImp,
    /// The Huntsman's companion.
    Fox,
    /// Spectral hounds of Wild Hunt.
    Hound,
    /// The Scarecrow's straw decoy: it strikes nothing and stays where it was put.
    Effigy,
}

pub struct AllyDef {
    pub name: &'static str,
    pub health: f32,
    pub speed: f32,
    pub radius: f32,
    pub height: f32,
    /// Distance between bodies at which it strikes.
    pub reach: f32,
    pub anticipation: f32,
    pub recovery: f32,
    pub flavour: Flavour,
    /// Proc coefficient of its strikes.
    pub coefficient: f32,
    /// Radius and share of strike damage of the burst when it perishes.
    pub farewell: Option<(f32, f32)>,
    /// Looks for foes and strikes them. False for things that only stand in the way.
    pub strikes: bool,
    /// Never leaves the place it was put.
    pub anchored: bool,
}

impl AllyKind {
    pub fn def(self) -> &'static AllyDef {
        match self {
            AllyKind::PumpkinImp => &AllyDef {
                name: "Pumpkin Imp",
                health: 60.0,
                speed: 9.0,
                radius: 0.4,
                height: 0.9,
                reach: 1.2,
                anticipation: 0.2,
                recovery: 0.5,
                flavour: Flavour::Fire,
                coefficient: 0.7,
                farewell: Some((2.5, 1.0)),
                strikes: true,
                anchored: false,
            },
            AllyKind::Fox => &AllyDef {
                name: "Hunting Fox",
                health: 70.0,
                speed: 9.5,
                radius: 0.3,
                height: 0.6,
                reach: 1.3,
                anticipation: 0.2,
                recovery: 0.5,
                flavour: Flavour::Physical,
                coefficient: 0.6,
                farewell: None,
                strikes: true,
                anchored: false,
            },
            AllyKind::Hound => &AllyDef {
                name: "Spectral Hound",
                health: 45.0,
                speed: 13.0,
                radius: 0.35,
                height: 0.9,
                reach: 1.2,
                anticipation: 0.12,
                recovery: 0.3,
                flavour: Flavour::Arcane,
                coefficient: 0.6,
                farewell: None,
                strikes: true,
                anchored: false,
            },
            AllyKind::Effigy => &AllyDef {
                name: "Straw Effigy",
                health: 150.0,
                speed: 0.0,
                radius: 0.5,
                height: 1.8,
                reach: 0.0,
                anticipation: 0.0,
                recovery: 0.0,
                flavour: Flavour::Physical,
                coefficient: 0.0,
                farewell: None,
                strikes: false,
                anchored: true,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ally {
    pub kind: AllyKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub grounded: bool,
    pub health: f32,
    pub max_health: f32,
    pub damage: f32,
    /// Remaining life.
    pub ticks: u32,
    pub action: Action,
    pub target: Option<EntityId>,
    pub hurt_flash: u32,
    pub source: Source,
    pub serial: u64,
}

impl Ally {
    pub fn new(kind: AllyKind, pos: Vec3, damage: f32, ticks: u32, source: Source) -> Ally {
        let health = kind.def().health;
        Ally {
            kind,
            pos,
            vel: Vec3::ZERO,
            yaw: 0.0,
            grounded: false,
            health,
            max_health: health,
            damage,
            ticks,
            action: Action::NONE,
            target: None,
            hurt_flash: 0,
            source,
            serial: 0,
        }
    }

    pub fn def(&self) -> &'static AllyDef {
        self.kind.def()
    }
}

impl Sim {
    /// Adds an ally. At the cap the oldest one gives way and hands its remaining fighting time on as damage.
    pub(crate) fn spawn_ally(&mut self, mut a: Ally, chain: ProcChain) {
        a.serial = self.state.take_serial();
        let pool = &mut self.state.allies;
        if pool.is_full() {
            let oldest = pool.iter().min_by_key(|(_, a)| a.serial).map(|(id, _)| id);
            if let Some(old) = oldest.and_then(|id| pool.remove(id)) {
                a.damage += old.damage * old.ticks as f32 / a.ticks.max(1) as f32;
                a.damage = a.damage.min(DAMAGE_CEILING);
            }
        }
        let Some(id) = pool.insert(a) else {
            return;
        };
        self.events.push(SimEvent::AllySpawned {
            id,
            kind: a.kind,
            pos: a.pos,
            source: a.source,
            depth: chain.depth,
        });
        let ctx = EffectCtx {
            pos: a.pos,
            amount: a.damage,
            ..EffectCtx::new(a.source, chain)
        };
        self.fire(Trigger::AllySpawned, ctx);
    }

    pub(crate) fn damage_ally(&mut self, id: EntityId, amount: f32) {
        if let Some(a) = self.state.allies.get_mut(id) {
            a.health -= amount;
            a.hurt_flash = 8;
        }
    }

    pub(crate) fn step_allies(&mut self) {
        for slot in 0..self.state.allies.slot_count() {
            let Some(id) = self.state.allies.id_at(slot) else {
                continue;
            };
            let Some(mut a) = self.state.allies.get(id).copied() else {
                continue;
            };
            a.ticks = a.ticks.saturating_sub(1);
            a.hurt_flash = a.hurt_flash.saturating_sub(1);
            if a.ticks == 0 || a.health <= 0.0 {
                self.state.allies.remove(id);
                self.ally_perished(&a);
                continue;
            }
            self.step_ally(id, &mut a);
            if let Some(stored) = self.state.allies.get_mut(id) {
                *stored = a;
            }
        }
    }

    fn ally_perished(&mut self, a: &Ally) {
        self.events.push(SimEvent::AllyDied {
            kind: a.kind,
            pos: a.pos,
        });
        if let Some((radius, share)) = a.def().farewell {
            let blast = Blast {
                radius,
                damage: a.damage * share,
                flavour: a.def().flavour,
                source: Source::Ally(a.kind),
                chain: ProcChain::root(a.def().coefficient),
                status: None,
                knockback: 3.0,
                can_crit: true,
            };
            self.explode(a.pos + Vec3::Y * 0.4, &blast);
        }
    }

    fn step_ally(&mut self, id: EntityId, a: &mut Ally) {
        let def = a.def();
        if def.strikes
            && a.target
                .and_then(|t| self.state.enemies.get(t))
                .is_none_or(|e| e.health <= 0.0)
        {
            a.target = self.nearest_enemy(a.pos, SIGHT);
        }
        let target = a
            .target
            .and_then(|t| self.state.enemies.get(t))
            .map(|e| (e.pos, e.def().radius, e.center()));

        if !a.action.is_none() {
            a.action.ticks += 1;
            if a.action.ticks >= a.action.duration {
                match a.action.phase {
                    Phase::Anticipation => {
                        a.action.enter(Phase::Release, 1);
                        self.events.push(SimEvent::AllyAttacked {
                            id,
                            kind: a.kind,
                            pos: a.pos,
                        });
                        if let (Some(t), Some((pos, radius, center))) = (a.target, target)
                            && flat_distance(pos, a.pos) <= def.reach + def.radius + radius + 0.6
                        {
                            self.damage_enemy(
                                t,
                                &Strike {
                                    amount: a.damage,
                                    flavour: def.flavour,
                                    source: Source::Ally(a.kind),
                                    chain: ProcChain::root(def.coefficient),
                                    can_crit: true,
                                    knockback: (center - a.pos).normalize_or_zero() * 2.0,
                                    status: None,
                                    origin: a.pos,
                                },
                            );
                        }
                    }
                    Phase::Release => a.action.enter(Phase::Recovery, ticks(def.recovery)),
                    Phase::Recovery => a.action = Action::NONE,
                }
            }
        }

        let (goal, stop) = match target {
            Some((pos, radius, _)) => (pos, def.reach + def.radius + radius),
            None => (self.state.player.pos, HEEL),
        };
        let to = flat(goal - a.pos);
        let dist = to.length();
        if target.is_some() && dist <= stop && a.action.is_none() {
            a.action = Action::start(
                ActionKind::Attack(0),
                Phase::Anticipation,
                ticks(def.anticipation),
            );
        }
        let wish = if !def.anchored && dist > stop * 0.9 && a.action.is_none() {
            to / dist * def.speed
        } else {
            Vec3::ZERO
        };
        let run = approach(flat(a.vel), wish, 50.0 * DT);
        a.vel = Vec3::new(run.x, a.vel.y - 22.0 * DT, run.z);
        if dist > 0.1 {
            a.yaw = turn_toward(a.yaw, yaw_of(to), 12.0);
        }
        let mut body = Body {
            pos: a.pos,
            vel: a.vel,
            radius: def.radius,
            height: def.height,
            step: 0.5,
            grounded: a.grounded,
        };
        let report = self.place.move_body(&mut body);
        // A short hop gets an ally over anything it runs into.
        if report.hit_wall && body.grounded {
            body.vel.y = 6.5;
        }
        (a.pos, a.vel, a.grounded) = (body.pos, body.vel, body.grounded);
    }

    pub(crate) fn nearest_enemy(&self, pos: Vec3, range: f32) -> Option<EntityId> {
        self.state
            .enemies
            .iter()
            .filter(|(_, e)| e.health > 0.0 && !e.invulnerable())
            .map(|(id, e)| (e.pos.distance(pos), id))
            .filter(|(d, _)| *d <= range)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }
}
