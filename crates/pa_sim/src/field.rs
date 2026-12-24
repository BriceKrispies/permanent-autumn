//! Area effects that last: clouds, patches, blooms, barriers, vortices and expanding rings.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::DT;
use crate::boss::Season;
use crate::chain::{ProcChain, Source};
use crate::collide::{Body, Place};
use crate::combat::{Blast, EnemyStrike, Strike};
use crate::effects::EffectCtx;
use crate::enemy::GroundHazard;
use crate::events::{Flavour, Side, SimEvent};
use crate::ids::EntityId;
use crate::math::{flat, flat_distance, ticks};
use crate::player::{PLAYER_HEIGHT, PLAYER_RADIUS};
use crate::projectile::{Burst, DAMAGE_CEILING};
use crate::rules::Trigger;
use crate::sim::Sim;
use crate::status::StatusHit;

/// What a field looks and sounds like. Behaviour lives in the fields of `Field`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldKind {
    SporeCloud,
    PoisonCloud,
    WildBloom,
    ThornRing,
    FertilePatch,
    Vortex,
    RotPuddle,
    FlamePatch,
    FrostPatch,
    /// Expanding ring along the ground, avoided by jumping.
    ShockRing,
    ThresherStorm,
    /// A reaper's gathering sweep: foes are drawn toward the reaper.
    Gather,
    /// The Scarecrow's fear: foes within flee.
    Terror,
    /// The Scarecrow's effigy: foes are drawn toward it.
    Lure,
    /// The wave of the Witch's Germinate, which harms nothing itself.
    Germination,
    /// The ground under the Witch's moon, where its seeds fall.
    HarvestMoon,

    // Laid out by the arenas of bosses
    ScythedRow,
    BurningRow,
    DanceTile,
    /// Where a rocket comes down.
    RocketMark,
    MistBank,
    /// Safe ground in the dark.
    LightPool,
    SeasonGround(Season),
    RimeIce,
    /// Ground the frost has not reached.
    ThawedGround,
    BrazierGlow,
    IcicleMark,
}

impl FieldKind {
    /// Whether exposure cannot reach the player inside.
    pub fn is_refuge(self) -> bool {
        matches!(
            self,
            Self::LightPool | Self::ThawedGround | Self::BrazierGlow
        )
    }

    /// Whether an arena lays it out rather than an attack.
    pub fn of_arena(self) -> bool {
        self.is_refuge()
            || matches!(
                self,
                Self::ScythedRow
                    | Self::BurningRow
                    | Self::DanceTile
                    | Self::RocketMark
                    | Self::MistBank
                    | Self::SeasonGround(_)
                    | Self::RimeIce
                    | Self::IcicleMark
            )
    }
}

pub const MAX_FIELDS: usize = 96;
/// Vertical reach of a field above and below its centre.
const FIELD_HEIGHT: f32 = 2.5;
const RING_BAND: f32 = 0.5;
/// Feet above the ground by this much clear an expanding ring.
const RING_CLEARANCE: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Follow {
    None,
    Player,
    Enemy(EntityId),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub kind: FieldKind,
    pub side: Side,
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    /// Metres per second by which the radius grows.
    pub growth: f32,
    /// Ticks of warning before the field acts.
    pub delay: u32,
    /// Remaining life once active.
    pub ticks: u32,
    pub age: u32,
    pub pulse: u32,
    pub damage: f32,
    pub heal: f32,
    pub flavour: Flavour,
    pub status: Option<StatusHit>,
    /// Speed at which victims are drawn to the centre, or driven from it if negative.
    pub pull: f32,
    /// Strikes only at its edge, and each victim once.
    pub ring: bool,
    /// A ring that has already struck the player.
    pub struck: bool,
    pub blocks_projectiles: bool,
    pub carries_projectiles: bool,
    /// Boosts plant abilities used inside.
    pub fertile: bool,
    pub follow: Follow,
    /// Goes off when the field ends.
    pub burst: Option<Burst>,
    pub source: Source,
    pub chain: ProcChain,
    pub serial: u64,
}

impl Field {
    pub fn new(
        kind: FieldKind,
        side: Side,
        pos: Vec3,
        radius: f32,
        seconds: f32,
        source: Source,
    ) -> Field {
        Field {
            kind,
            side,
            pos,
            vel: Vec3::ZERO,
            radius,
            growth: 0.0,
            delay: 0,
            ticks: ticks(seconds),
            age: 0,
            pulse: 30,
            damage: 0.0,
            heal: 0.0,
            flavour: Flavour::Nature,
            status: None,
            pull: 0.0,
            ring: false,
            struck: false,
            blocks_projectiles: false,
            carries_projectiles: false,
            fertile: false,
            follow: Follow::None,
            burst: None,
            source,
            chain: ProcChain::root(0.0),
            serial: 0,
        }
    }

    pub fn active(&self) -> bool {
        self.delay == 0
    }

    pub fn contains(&self, p: Vec3, margin: f32) -> bool {
        flat_distance(p, self.pos) <= self.radius + margin
            && (p.y - self.pos.y).abs() <= FIELD_HEIGHT
    }
}

/// Fastest a field drives a light body outward, so that none is flung about at its edge.
const MAX_PUSH: f32 = 10.0;

/// Where a body ends up when a field draws it in for a tick. Moving it apart from its own velocity keeps the pull
/// from being lost to ground friction.
fn drawn(place: &Place, f: &Field, pos: Vec3, speed: f32, radius: f32, height: f32) -> Vec3 {
    let to = flat(f.pos - pos);
    // Never past the centre.
    let vel = to.normalize_or_zero() * speed.min(to.length() / DT);
    let mut body = Body {
        pos,
        vel,
        radius,
        height,
        step: 0.45,
        grounded: false,
    };
    place.move_body(&mut body);
    body.pos
}

impl Sim {
    /// Adds a field. At the cap the oldest one of the same side gives way and hands its damage on.
    pub fn spawn_field(&mut self, mut f: Field) -> Option<EntityId> {
        f.serial = self.state.take_serial();
        let pool = &mut self.state.fields;
        if pool.is_full() {
            let oldest = |side: Option<Side>| {
                pool.iter()
                    .filter(|(_, q)| side.is_none_or(|s| q.side == s))
                    .min_by_key(|(_, q)| q.serial)
                    .map(|(id, _)| id)
            };
            let victim = oldest(Some(f.side)).or_else(|| oldest(None))?;
            let old = pool.remove(victim)?;
            if old.side == f.side {
                f.damage = (f.damage + old.damage).min(DAMAGE_CEILING);
            }
        }
        let id = pool.insert(f)?;
        self.events.push(SimEvent::FieldSpawned {
            id,
            kind: f.kind,
            side: f.side,
            pos: f.pos,
            radius: f.radius,
        });
        // An arena lays out dozens at a time, which would set the player's rules off for nothing.
        if f.kind.of_arena() {
            return Some(id);
        }
        let ctx = EffectCtx {
            pos: f.pos,
            dir: f.vel.normalize_or_zero(),
            amount: f.radius,
            ..EffectCtx::new(f.source, f.chain)
        };
        self.fire(Trigger::FieldCreated, ctx);
        Some(id)
    }

    pub(crate) fn spawn_hazard(&mut self, pos: Vec3, h: &GroundHazard, source: Source) {
        let mut f = Field::new(h.kind, Side::Enemy, pos, h.radius, h.seconds, source);
        f.damage = h.damage;
        f.delay = ticks(h.delay);
        f.flavour = h.flavour;
        f.status = h.status;
        self.spawn_field(f);
    }

    /// Multiplier on plant damage at a point: fertile ground enhances what grows on it.
    pub(crate) fn plant_boost(&self, pos: Vec3) -> f32 {
        if self
            .state
            .fields
            .iter()
            .any(|(_, f)| f.fertile && f.contains(pos, 0.0))
        {
            1.5
        } else {
            1.0
        }
    }

    pub(crate) fn step_fields(&mut self) {
        for slot in 0..self.state.fields.slot_count() {
            let Some(id) = self.state.fields.id_at(slot) else {
                continue;
            };
            let Some(mut f) = self.state.fields.get(id).copied() else {
                continue;
            };
            let alive = self.step_field(&mut f);
            if alive {
                if let Some(stored) = self.state.fields.get_mut(id) {
                    *stored = f;
                }
            } else if self.state.fields.remove(id).is_some() {
                self.events.push(SimEvent::FieldEnded {
                    kind: f.kind,
                    pos: f.pos,
                });
                self.end_field(&f);
            }
        }
    }

    fn step_field(&mut self, f: &mut Field) -> bool {
        match f.follow {
            Follow::None => {
                f.pos += f.vel * DT;
                if f.vel != Vec3::ZERO {
                    f.pos.y = self.place.ground(f.pos + Vec3::Y * 0.5, 0.2, 0.5).y;
                }
            }
            Follow::Player => f.pos = self.state.player.pos,
            Follow::Enemy(e) => match self.state.enemies.get(e) {
                Some(e) => f.pos = e.pos,
                None => return false,
            },
        }
        if f.delay > 0 {
            f.delay -= 1;
            return true;
        }
        f.radius += f.growth * DT;
        f.age += 1;
        f.ticks = f.ticks.saturating_sub(1);
        let pulse = f.age % f.pulse == 1 || f.pulse == 1;
        match f.side {
            Side::Player => self.player_field(f, pulse),
            Side::Enemy => self.enemy_field(f, pulse),
        }
        f.ticks > 0
    }

    fn player_field(&mut self, f: &mut Field, pulse: bool) {
        if f.pull != 0.0 {
            for (_, e) in self.state.enemies.iter_mut() {
                let def = e.def();
                if f.contains(e.pos, def.radius) {
                    e.pos = drawn(
                        &self.place,
                        f,
                        e.pos,
                        (f.pull / def.mass).max(-MAX_PUSH),
                        def.radius,
                        def.height,
                    );
                }
            }
        }
        if f.blocks_projectiles {
            self.block_projectiles(f);
        }
        if f.carries_projectiles {
            self.carry_projectiles(f);
        }
        if !pulse {
            return;
        }
        if f.heal > 0.0 && f.contains(self.state.player.pos, PLAYER_RADIUS) {
            self.heal_player(f.heal, f.source, f.chain);
        }
        if f.damage > 0.0 || f.status.is_some() {
            for slot in 0..self.state.enemies.slot_count() {
                let Some(id) = self.state.enemies.id_at(slot) else {
                    continue;
                };
                let hit = self
                    .state
                    .enemies
                    .get(id)
                    .is_some_and(|e| f.contains(e.pos, e.def().radius));
                if hit {
                    self.damage_enemy(
                        id,
                        &Strike {
                            amount: f.damage,
                            flavour: f.flavour,
                            source: f.source,
                            chain: f.chain,
                            can_crit: false,
                            knockback: Vec3::ZERO,
                            status: f.status,
                            origin: f.pos,
                        },
                    );
                }
            }
        }
    }

    fn enemy_field(&mut self, f: &mut Field, pulse: bool) {
        let strike = EnemyStrike {
            amount: f.damage,
            flavour: f.flavour,
            source: f.source,
            status: f.status,
            origin: f.pos,
        };
        let feet = self.state.player.pos;
        if f.ring {
            let edge = (flat_distance(feet, f.pos) - f.radius).abs() <= RING_BAND;
            let low = (-1.0..RING_CLEARANCE).contains(&(feet.y - f.pos.y));
            if !f.struck && edge && low {
                f.struck = true;
                self.damage_player(&strike);
            }
            return;
        }
        if f.pull != 0.0 && f.contains(feet, 0.0) {
            self.state.player.pos =
                drawn(&self.place, f, feet, f.pull, PLAYER_RADIUS, PLAYER_HEIGHT);
        }
        if pulse && (f.damage > 0.0 || f.status.is_some()) {
            self.enemy_area_hit(f.pos, f.radius, FIELD_HEIGHT, &strike);
        }
    }

    fn block_projectiles(&mut self, f: &Field) {
        for slot in 0..self.state.projectiles.slot_count() {
            let Some(id) = self.state.projectiles.id_at(slot) else {
                continue;
            };
            let Some(p) = self.state.projectiles.get(id).copied() else {
                continue;
            };
            if p.side == Side::Enemy && f.contains(p.pos, 0.0) {
                self.state.projectiles.remove(id);
                self.events.push(SimEvent::ProjectileBlocked {
                    kind: p.kind,
                    pos: p.pos,
                });
            }
        }
    }

    fn carry_projectiles(&mut self, f: &Field) {
        for (_, p) in self.state.projectiles.iter_mut() {
            if p.side != Side::Player || p.planted || !f.contains(p.pos, 0.0) {
                continue;
            }
            let out = flat(p.pos - f.pos);
            let swirl = Vec3::new(out.z, 0.0, -out.x).normalize_or(Vec3::X);
            // Orbit fast enough to sweep the vortex, drifting toward the middle of its radius.
            let inward = -out.normalize_or_zero() * (out.length() - f.radius * 0.6) * 4.0;
            p.vel = f.vel + swirl * 14.0 + inward + Vec3::Y * (f.pos.y + 1.0 - p.pos.y) * 4.0;
            p.carried = 2;
            p.ticks = p.ticks.max(30);
        }
    }

    fn end_field(&mut self, f: &Field) {
        let Some(b) = f.burst else { return };
        self.explode(
            f.pos,
            &Blast {
                radius: b.radius,
                damage: b.damage,
                flavour: f.flavour,
                source: f.source,
                chain: f.chain.with(b.coefficient),
                status: f.status,
                knockback: 5.0,
                can_crit: true,
            },
        );
    }
}
