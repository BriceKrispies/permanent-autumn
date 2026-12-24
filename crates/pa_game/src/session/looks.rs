//! Presentation of what used to pass unseen: charges, swings, dashes, weak points, allies, fields and the signs
//! that mark afflicted enemies. Everything here is purely visual.

use super::tables::Look;
use super::tables::{
    Impact, RED_INK, Style, TEAL, ally_look, field_look, projectile_look, skill_look,
};
use super::{Session, light, status_color};
use crate::actors::action_time;
use crate::fx::Burst;
use glam::{Mat4, Vec3};
use pa_asset::{Library, pose::Pose};
use pa_render::{Camera, Dynamic, Particle, ParticleKind as K, PointLight};
use pa_sim::ally::AllyKind;
use pa_sim::events::Side;
use pa_sim::field::FieldKind;
use pa_sim::math::{aim_dir, flat, right, ticks};
use pa_sim::player::DashStyle;
use pa_sim::projectile::ProjectileKind;
use pa_sim::status::StatusKind;
use pa_sim::{ActionKind, CharacterId, EntityId, Phase, SimEvent, Skill};
use std::f32::consts::{PI, TAU};

const INK: [f32; 4] = [0.07, 0.08, 0.14, 0.85];
const CREAM: [f32; 4] = [1.0, 0.95, 0.78, 1.0];
/// Particles past this many are not added by decorations, so that the renderer's budget is never overrun.
const SOFT_LIMIT: usize = 20_000;

/// Bits a projectile sheds behind it, placed from the time alone.
pub(super) fn shed(
    look: &Look,
    pos: Vec3,
    dir: Vec3,
    slot: u32,
    time: f32,
    calm: bool,
    out: &mut Vec<Particle>,
) {
    let Some(s) = look.shed else {
        return;
    };
    if out.len() > SOFT_LIMIT {
        return;
    }
    let c = look.trail;
    for i in 0..2 {
        let ph =
            (time * if calm { 1.5 } else { 3.0 } + slot as f32 * 0.37 + i as f32 * 0.5).fract();
        let wobble = (ph * 9.0 + slot as f32).sin() * 0.08;
        let at = pos - dir * (0.1 + ph * 0.8) - Vec3::Y * (s.fall * ph * ph * 0.5)
            + Vec3::new(wobble, wobble * 0.5, -wobble);
        let mut p = Particle::sprite(
            s.kind,
            at,
            s.size * (1.0 - 0.4 * ph),
            [c[0], c[1], c[2], (1.0 - ph) * 0.9],
            s.additive,
        );
        p.rotation = ph * 7.0 + i as f32;
        p.seed = ph;
        out.push(p);
    }
}

/// State of the looks that outlives one event.
#[derive(Default)]
pub struct Looks {
    /// Enemies struck on their weak point this tick.
    pub weak: Vec<EntityId>,
    /// How far the finisher has taken hold of the light, 0 to 1.
    finisher: f32,
    /// Direction in which the Witch's moon stands, while it does.
    moon: Option<f32>,
}

#[allow(clippy::too_many_arguments)]
fn burst(
    kind: K,
    count: u32,
    speed: (f32, f32),
    size: (f32, f32),
    life: (f32, f32),
    color: [f32; 4],
    additive: f32,
    gravity: f32,
) -> Burst {
    Burst {
        kind,
        count,
        speed,
        up: 0.9,
        size,
        life,
        color,
        additive,
        gravity,
        ..Default::default()
    }
}

pub(super) fn alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// Character's own colour, for swings and charges.
fn character_color(c: CharacterId) -> [f32; 4] {
    match c {
        CharacterId::OrchardWitch => [1.0, 0.80, 0.86, 1.0],
        CharacterId::Reaper => [0.78, 1.0, 0.94, 1.0],
        CharacterId::Huntsman => [0.74, 0.96, 0.58, 1.0],
        CharacterId::Scarecrow => [1.0, 0.78, 0.36, 1.0],
    }
}

impl Session {
    fn character_color(&self) -> [f32; 4] {
        character_color(self.sim.state.config.character)
    }

    /// Where the hands are, in the world, for effects that come from them.
    fn hand_point(&self) -> Vec3 {
        let p = &self.sim.state.player;
        p.eye() + aim_dir(p.yaw, p.pitch) * 0.9 - right(p.yaw) * 0.3 - Vec3::Y * 0.2
    }

    /// A push on the view, which reduced motion tones down.
    fn push_view(&mut self, k: f32) {
        self.body.kick += if self.feel.reduced_motion { k * 0.3 } else { k };
    }

    /// Notes what the whole tick's events say about weak points, which come after the hits they belong to.
    pub(super) fn note_weak(&mut self, events: &[SimEvent]) {
        self.looks.weak.clear();
        for e in events {
            if let SimEvent::WeakPointHit { target, .. } = e {
                self.looks.weak.push(*target);
            }
        }
    }

    /// Events that have no reaction of their own in `react`.
    pub(super) fn look_event(&mut self, e: &SimEvent) {
        let mid = self.sim.state.player.pos + Vec3::Y;
        match e {
            SimEvent::Recovered { pos } => {
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.1,
                    (0.4, 2.2),
                    0.5,
                    CREAM,
                    0.6,
                );
                self.fx.burst(
                    *pos + Vec3::Y * 0.5,
                    Vec3::Y,
                    burst(
                        K::MapleLeaf,
                        14,
                        (1.0, 4.0),
                        (0.09, 0.07),
                        (0.7, 1.4),
                        [1.35, 0.6, 0.3, 1.0],
                        0.0,
                        3.0,
                    ),
                );
            }
            SimEvent::ChargeStarted { .. } => {
                let c = self.character_color();
                let at = self.hand_point();
                self.fx.burst(
                    at,
                    Vec3::Y,
                    burst(
                        K::Glow,
                        4,
                        (0.2, 0.8),
                        (0.03, 0.0),
                        (0.15, 0.3),
                        c,
                        1.0,
                        0.0,
                    ),
                );
            }
            SimEvent::ChargeReleased { fraction, .. } => {
                let (c, at, f) = (self.character_color(), self.hand_point(), *fraction);
                self.fx.still(
                    K::Glow,
                    at,
                    (0.12 + 0.2 * f, 0.02),
                    0.16,
                    alpha(c, 0.9),
                    1.0,
                );
                self.fx.burst(
                    at,
                    aim_dir(self.sim.state.player.yaw, self.sim.state.player.pitch),
                    burst(
                        K::Streak,
                        4 + (f * 10.0) as u32,
                        (2.0, 7.0),
                        (0.02, 0.0),
                        (0.1, 0.25),
                        c,
                        0.9,
                        0.0,
                    ),
                );
                self.fx
                    .flash(at, 3.0 + f * 3.0, light(c, 0.3 + 0.5 * f), 0.14);
                self.push_view(0.4 + f * 1.4);
            }
            SimEvent::MeleeSwing {
                side,
                origin,
                dir,
                reach,
                ..
            } => {
                self.smear(*origin, *dir, *side, *reach);
            }
            SimEvent::Transformed { skill, seconds } => {
                self.cues.finisher = ticks(*seconds);
                let c = self.skill_color(*skill);
                let feet = self.sim.state.player.pos;
                self.fx.still(
                    K::GroundRing,
                    feet + Vec3::Y * 0.12,
                    (0.5, 4.0),
                    0.6,
                    c,
                    0.8,
                );
                self.fx.still(
                    K::GroundRing,
                    feet + Vec3::Y * 0.12,
                    (0.3, 2.4),
                    0.45,
                    INK,
                    0.0,
                );
                self.fx.burst(
                    mid,
                    Vec3::Y,
                    burst(
                        K::MapleLeaf,
                        40,
                        (3.0, 9.0),
                        (0.11, 0.08),
                        (0.7, 1.6),
                        [1.4, 0.6, 0.3, 1.0],
                        0.0,
                        2.5,
                    ),
                );
                self.fx.flash(mid, 6.0, light(c, 0.7), 0.3);
                self.push_view(1.0);
            }
            SimEvent::WeakPointHit { pos, .. } => {
                self.fx
                    .still(K::Spark, *pos, (0.62, 0.15), 0.16, CREAM, 1.0);
                self.fx.burst(
                    *pos,
                    Vec3::Y,
                    burst(
                        K::Streak,
                        9,
                        (3.0, 8.0),
                        (0.024, 0.0),
                        (0.12, 0.3),
                        CREAM,
                        0.8,
                        4.0,
                    ),
                );
            }
            SimEvent::ProjectileSpawned {
                kind,
                side: Side::Enemy,
                pos,
                vel,
                ..
            } => {
                let c = projectile_look(*kind).trail;
                let d = vel.normalize_or_zero();
                self.fx.burst(
                    *pos,
                    d,
                    burst(
                        K::Glow,
                        4,
                        (0.5, 2.0),
                        (0.05, 0.0),
                        (0.1, 0.25),
                        c,
                        1.0,
                        0.0,
                    ),
                );
                self.fx.burst(
                    *pos,
                    d,
                    burst(
                        K::Puff,
                        2,
                        (0.3, 0.9),
                        (0.08, 0.2),
                        (0.25, 0.5),
                        [0.30, 0.22, 0.26, 0.7],
                        0.0,
                        0.0,
                    ),
                );
            }
            SimEvent::ProjectilePlanted { kind, pos, .. } => {
                let c = projectile_look(*kind).trail;
                self.fx
                    .still(K::GroundRing, *pos + Vec3::Y * 0.1, (0.1, 0.9), 0.4, c, 0.6);
                self.fx.burst(
                    *pos,
                    Vec3::Y,
                    burst(
                        K::OvalLeaf,
                        6,
                        (0.8, 2.4),
                        (0.07, 0.05),
                        (0.5, 1.0),
                        [0.6, 1.2, 0.5, 1.0],
                        0.0,
                        3.0,
                    ),
                );
            }
            SimEvent::ProjectileBlocked { pos, .. } => {
                self.fx.still(K::Spark, *pos, (0.4, 0.1), 0.12, CREAM, 1.0);
                self.fx.burst(
                    *pos,
                    Vec3::Y,
                    burst(
                        K::Streak,
                        6,
                        (2.0, 6.0),
                        (0.02, 0.0),
                        (0.1, 0.3),
                        [1.0, 0.9, 0.6, 1.0],
                        0.8,
                        8.0,
                    ),
                );
                self.fx.burst(
                    *pos,
                    Vec3::Y,
                    burst(
                        K::Petal,
                        4,
                        (1.0, 3.0),
                        (0.06, 0.02),
                        (0.3, 0.6),
                        [0.3, 0.26, 0.3, 1.0],
                        0.0,
                        8.0,
                    ),
                );
            }
            SimEvent::FieldSpawned {
                kind,
                side,
                pos,
                radius,
                ..
            } => {
                let (look, hostile) = (field_look(*kind), *side == Side::Enemy);
                let edge = if hostile { RED_INK } else { look.edge };
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.12,
                    (radius * 0.25, radius * 1.1),
                    0.4,
                    edge,
                    0.7,
                );
                let bit = match look.style {
                    Style::Flame => K::Glow,
                    Style::Bloom | Style::Pollen | Style::Terror => K::Petal,
                    Style::Storm | Style::Gather => K::MapleLeaf,
                    Style::Frost => K::Spark,
                    _ => K::Puff,
                };
                let n = (radius * 3.0).clamp(4.0, 18.0) as u32;
                let additive = if matches!(bit, K::Glow | K::Spark) {
                    0.9
                } else {
                    0.1
                };
                self.fx.burst(
                    *pos + Vec3::Y * 0.3,
                    Vec3::Y,
                    burst(
                        bit,
                        n,
                        (1.0, radius.max(1.5) * 1.5),
                        (0.1, 0.05),
                        (0.4, 0.9),
                        look.color,
                        additive,
                        2.0,
                    ),
                );
            }
            SimEvent::FieldEnded { kind, pos } => {
                let c = field_look(*kind).color;
                self.fx.burst(
                    *pos + Vec3::Y * 0.3,
                    Vec3::Y,
                    burst(
                        K::Puff,
                        6,
                        (0.3, 1.0),
                        (0.2, 0.5),
                        (0.4, 0.8),
                        alpha(c, 0.5),
                        0.0,
                        -0.5,
                    ),
                );
            }
            SimEvent::EnemyStaggered { pos, .. } => {
                self.fx.burst(
                    *pos + Vec3::Y * 1.9,
                    Vec3::Y,
                    burst(
                        K::Spark,
                        5,
                        (0.4, 1.1),
                        (0.14, 0.1),
                        (0.4, 0.7),
                        CREAM,
                        0.9,
                        0.0,
                    ),
                );
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.1,
                    (0.4, 1.8),
                    0.35,
                    CREAM,
                    0.6,
                );
            }
            SimEvent::EnemyAttackStarted { pos, .. } => {
                // A red ink ring on the ground warns of the blow.
                let strong = self.feel.high_contrast;
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.1,
                    (0.5, 2.0),
                    0.4,
                    INK,
                    0.0,
                );
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.11,
                    (0.5, if strong { 2.2 } else { 1.8 }),
                    0.4,
                    if strong {
                        RED_INK
                    } else {
                        alpha(RED_INK, 0.75)
                    },
                    0.5,
                );
            }
            SimEvent::EnemyAttackReleased { pos, dir, .. } => {
                let a = *pos + Vec3::Y * 1.0 + *dir * 0.5;
                self.fx.stroke(
                    K::Streak,
                    a,
                    a + *dir * 1.2,
                    0.12,
                    0.16,
                    alpha(RED_INK, 0.8),
                    0.0,
                );
                self.fx.burst(
                    *pos + *dir * 0.8,
                    *dir,
                    burst(
                        K::Puff,
                        3,
                        (0.4, 1.4),
                        (0.1, 0.3),
                        (0.25, 0.5),
                        [0.62, 0.46, 0.32, 0.6],
                        0.0,
                        0.0,
                    ),
                );
            }
            SimEvent::AllySpawned { kind, pos, .. } => self.ally_arrives(*kind, *pos),
            SimEvent::AllyAttacked { kind, pos, .. } => {
                let c = ally_look(*kind).aura;
                self.fx.burst(
                    *pos + Vec3::Y * 0.5,
                    Vec3::Y,
                    burst(
                        K::Streak,
                        5,
                        (2.0, 5.0),
                        (0.02, 0.0),
                        (0.12, 0.25),
                        c,
                        0.8,
                        4.0,
                    ),
                );
            }
            SimEvent::AllyDied { kind, pos } => self.ally_leaves(*kind, *pos),
            SimEvent::ShieldGained { .. } => {
                let at = self.sim.state.player.eye() - Vec3::Y * 0.4;
                self.fx.burst(
                    at,
                    Vec3::Y,
                    burst(
                        K::Petal,
                        10,
                        (1.0, 2.6),
                        (0.07, 0.03),
                        (0.4, 0.8),
                        [0.72, 0.84, 1.0, 1.0],
                        0.4,
                        1.0,
                    ),
                );
            }
            SimEvent::ItemTriggered { pos, .. } => {
                self.fx.still(
                    K::Spark,
                    *pos + Vec3::Y * 1.2,
                    (0.26, 0.05),
                    0.2,
                    [1.0, 0.82, 0.4, 1.0],
                    1.0,
                );
                self.fx.burst(
                    *pos + Vec3::Y,
                    Vec3::Y,
                    burst(
                        K::Glow,
                        3,
                        (0.4, 1.4),
                        (0.05, 0.0),
                        (0.3, 0.6),
                        [1.0, 0.8, 0.36, 1.0],
                        1.0,
                        -1.0,
                    ),
                );
            }
            SimEvent::PickupCollected { kind, pos } => {
                use pa_sim::pickup::PickupKind as P;
                let c = match kind {
                    P::Coins(_) => [1.0, 0.82, 0.30, 1.0],
                    P::Heal(_) => [0.56, 1.0, 0.5, 1.0],
                    P::Item(_) => [1.0, 0.9, 0.6, 1.0],
                };
                self.fx.burst(
                    *pos + Vec3::Y * 0.4,
                    Vec3::Y,
                    burst(
                        K::Glow,
                        if matches!(kind, P::Item(_)) { 12 } else { 6 },
                        (0.6, 2.0),
                        (0.06, 0.0),
                        (0.3, 0.7),
                        c,
                        1.0,
                        -0.5,
                    ),
                );
                if matches!(kind, P::Item(_)) {
                    self.fx
                        .still(K::GroundRing, *pos + Vec3::Y * 0.1, (0.3, 1.6), 0.5, c, 0.7);
                }
            }
            SimEvent::ArenaSealed { center, radius } => {
                self.fx.still(
                    K::GroundRing,
                    *center + Vec3::Y * 0.2,
                    (radius * 0.8, *radius * 1.05),
                    1.4,
                    INK,
                    0.0,
                );
                self.fx.still(
                    K::GroundRing,
                    *center + Vec3::Y * 0.21,
                    (radius * 0.8, *radius * 1.0),
                    1.4,
                    RED_INK,
                    0.6,
                );
                self.push_view(0.8);
            }
            SimEvent::RunWon => {
                self.fx.burst(
                    mid + Vec3::Y * 2.0,
                    Vec3::Y,
                    burst(
                        K::MapleLeaf,
                        80,
                        (2.0, 8.0),
                        (0.14, 0.1),
                        (1.5, 3.0),
                        [1.4, 0.6, 0.3, 1.0],
                        0.0,
                        2.0,
                    ),
                );
            }
            _ => {}
        }
    }

    /// An inked crescent along the arc of a blow, in the colour of whoever struck it.
    fn smear(&mut self, origin: Vec3, dir: Vec3, side: i8, reach: f32) {
        let c = self.character_color();
        let fwd = flat(dir).normalize_or_zero();
        if fwd == Vec3::ZERO {
            return;
        }
        let rgt = fwd.cross(Vec3::Y);
        let s = f32::from(side);
        if side == 0 {
            let (a, b) = (origin + fwd * 0.7, origin + fwd * reach.max(1.5));
            self.fx.stroke(K::Streak, a, b, 0.2, 0.2, INK, 0.0);
            self.fx.stroke(K::Streak, a, b, 0.11, 0.18, c, 0.4);
            self.push_view(0.5);
            return;
        }
        let r = (reach * 0.85).max(1.2);
        let n = 8;
        let point = |t: f32| {
            let a = t * 1.05;
            origin + (fwd * a.cos() - rgt * (s * a.sin())) * r + Vec3::Y * (-0.05 + 0.4 * t * s)
        };
        for i in 0..n {
            let (t0, t1) = (
                i as f32 / n as f32 * 2.0 - 1.0,
                (i + 1) as f32 / n as f32 * 2.0 - 1.0,
            );
            let taper = ((i as f32 + 0.5) / n as f32 * PI).sin();
            let (p0, p1) = (point(t0), point(t1));
            self.fx
                .stroke(K::Streak, p0, p1, 0.07 + 0.2 * taper, 0.22, INK, 0.0);
            self.fx
                .stroke(K::Streak, p0, p1, 0.04 + 0.12 * taper, 0.18, c, 0.4);
        }
        self.fx.burst(
            point(s),
            fwd,
            burst(
                K::MapleLeaf,
                4,
                (1.0, 3.0),
                (0.07, 0.05),
                (0.4, 0.9),
                [1.35, 0.6, 0.3, 1.0],
                0.0,
                3.0,
            ),
        );
        self.push_view(0.3);
    }

    pub(super) fn dash_look(&mut self, from: Vec3, dir: Vec3, style: DashStyle) {
        let at = from + Vec3::Y * 0.2;
        let (kind, n, color, additive, gravity) = match style {
            DashStyle::Leap => (K::Petal, 20, [0.98, 0.72, 0.80, 1.0], 0.2, 3.0),
            DashStyle::Flock => (K::Petal, 22, [0.14, 0.12, 0.18, 1.0], 0.0, 2.0),
            DashStyle::Furrow => (K::Streak, 18, [0.98, 0.80, 0.36, 1.0], 0.2, 4.0),
            DashStyle::Burrow => (K::Petal, 16, [0.44, 0.30, 0.20, 1.0], 0.0, 9.0),
            DashStyle::Run => (K::MapleLeaf, 18, [1.35, 0.6, 0.3, 1.0], 0.0, 4.0),
        };
        let stretch = if kind == K::Streak { 0.05 } else { 0.0 };
        self.fx.burst(
            at,
            -dir,
            Burst {
                stretch,
                drag: 2.0,
                ..burst(
                    kind,
                    n,
                    (1.5, 5.0),
                    (0.10, 0.07),
                    (0.5, 1.2),
                    color,
                    additive,
                    gravity,
                )
            },
        );
        match style {
            DashStyle::Flock => {
                // A smear of shadow where the body was.
                self.fx.stroke(
                    K::Streak,
                    at,
                    at - dir * 2.5,
                    0.5,
                    0.35,
                    alpha([0.1, 0.09, 0.14, 1.0], 0.7),
                    0.0,
                );
            }
            DashStyle::Burrow => self.fx.burst(
                from,
                Vec3::Y,
                burst(
                    K::Puff,
                    6,
                    (0.4, 1.6),
                    (0.15, 0.4),
                    (0.3, 0.6),
                    [0.55, 0.40, 0.28, 0.8],
                    0.0,
                    0.0,
                ),
            ),
            DashStyle::Leap => self.fx.still(
                K::GroundRing,
                from + Vec3::Y * 0.1,
                (0.3, 1.8),
                0.4,
                [1.0, 0.8, 0.86, 1.0],
                0.6,
            ),
            _ => {}
        }
    }

    /// How a projectile ends where it lands.
    pub(super) fn impact(&mut self, kind: ProjectileKind, pos: Vec3, normal: Vec3, on_actor: bool) {
        let look = projectile_look(kind);
        let c = look.trail;
        self.fx.burst(
            pos,
            normal,
            burst(
                K::Spark,
                1,
                (0.0, 0.1),
                (0.30, 0.08),
                (0.08, 0.13),
                [1.0, 1.0, 0.86, 0.6],
                1.0,
                0.0,
            ),
        );
        let streaks = |n| Burst {
            stretch: 0.05,
            ..burst(
                K::Streak,
                n,
                (2.0, 6.0),
                (0.025, 0.0),
                (0.12, 0.3),
                c,
                0.8,
                6.0,
            )
        };
        let fx = &mut self.fx;
        match look.impact {
            Impact::Leaves => {
                fx.burst(pos, normal, streaks(5));
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::OvalLeaf,
                        7,
                        (1.0, 3.5),
                        (0.08, 0.06),
                        (0.4, 0.9),
                        [0.6, 1.2, 0.5, 1.0],
                        0.0,
                        4.0,
                    ),
                );
            }
            Impact::Chips => {
                fx.burst(pos, normal, streaks(3));
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Petal,
                        6,
                        (1.5, 4.5),
                        (0.06, 0.03),
                        (0.3, 0.6),
                        [0.72, 0.52, 0.30, 1.0],
                        0.0,
                        12.0,
                    ),
                );
            }
            Impact::Frost => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Spark,
                        8,
                        (1.0, 4.0),
                        (0.13, 0.04),
                        (0.3, 0.6),
                        c,
                        0.8,
                        2.0,
                    ),
                );
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Petal,
                        6,
                        (1.5, 4.0),
                        (0.07, 0.03),
                        (0.3, 0.6),
                        [0.85, 0.95, 1.0, 1.0],
                        0.3,
                        8.0,
                    ),
                );
            }
            Impact::Embers => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Glow,
                        10,
                        (1.0, 5.0),
                        (0.09, 0.0),
                        (0.3, 0.8),
                        c,
                        1.0,
                        5.0,
                    ),
                );
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Puff,
                        3,
                        (0.4, 1.4),
                        (0.1, 0.3),
                        (0.35, 0.7),
                        [0.25, 0.2, 0.2, 0.7],
                        0.0,
                        -0.5,
                    ),
                );
            }
            Impact::Crumbs => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Petal,
                        8,
                        (1.0, 4.0),
                        (0.07, 0.03),
                        (0.4, 0.9),
                        [0.98, 0.80, 0.40, 1.0],
                        0.0,
                        6.0,
                    ),
                );
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Puff,
                        3,
                        (0.4, 1.4),
                        (0.1, 0.25),
                        (0.3, 0.6),
                        [0.82, 0.68, 0.42, 0.6],
                        0.0,
                        0.0,
                    ),
                );
            }
            Impact::Wisp => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Glow,
                        10,
                        (0.6, 2.4),
                        (0.09, 0.0),
                        (0.4, 0.9),
                        c,
                        1.0,
                        -1.5,
                    ),
                );
            }
            Impact::Petals => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Petal,
                        12,
                        (1.0, 3.0),
                        (0.07, 0.04),
                        (0.5, 1.0),
                        c,
                        0.1,
                        2.5,
                    ),
                );
            }
            Impact::Feathers => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Petal,
                        8,
                        (1.0, 3.5),
                        (0.07, 0.03),
                        (0.5, 1.0),
                        [0.14, 0.12, 0.18, 1.0],
                        0.0,
                        3.0,
                    ),
                );
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Glow,
                        2,
                        (0.2, 1.0),
                        (0.04, 0.0),
                        (0.2, 0.4),
                        [1.0, 0.3, 0.2, 1.0],
                        1.0,
                        0.0,
                    ),
                );
            }
            Impact::Cut => {
                fx.burst(
                    pos,
                    normal,
                    Burst {
                        stretch: 0.07,
                        ..burst(
                            K::Streak,
                            9,
                            (3.0, 8.0),
                            (0.03, 0.0),
                            (0.15, 0.35),
                            c,
                            0.9,
                            3.0,
                        )
                    },
                );
            }
            Impact::Splash => {
                fx.burst(
                    pos,
                    normal,
                    burst(
                        K::Puff,
                        5,
                        (0.6, 2.0),
                        (0.1, 0.3),
                        (0.3, 0.6),
                        alpha(c, 0.7),
                        0.0,
                        1.0,
                    ),
                );
                fx.burst(
                    pos,
                    normal,
                    burst(K::Glow, 5, (1.0, 3.0), (0.06, 0.0), (0.3, 0.6), c, 0.5, 3.0),
                );
            }
        }
        if !on_actor {
            self.fx.burst(
                pos,
                normal,
                burst(
                    K::Puff,
                    3,
                    (0.4, 1.4),
                    (0.06, 0.22),
                    (0.3, 0.6),
                    [0.84, 0.74, 0.56, 0.6],
                    0.0,
                    0.0,
                ),
            );
        }
    }

    fn ally_arrives(&mut self, kind: AllyKind, pos: Vec3) {
        let look = ally_look(kind);
        self.fx.still(
            K::GroundRing,
            pos + Vec3::Y * 0.1,
            (0.3, 1.8),
            0.6,
            TEAL,
            0.7,
        );
        let additive = if look.bit == K::Glow { 1.0 } else { 0.1 };
        self.fx.burst(
            pos,
            Vec3::Y,
            burst(
                look.bit,
                14,
                (1.0, 3.5),
                (0.09, 0.05),
                (0.5, 1.1),
                look.aura,
                additive,
                2.0,
            ),
        );
        self.fx
            .flash(pos + Vec3::Y, 3.5, light(look.aura, 0.5), 0.2);
    }

    fn ally_leaves(&mut self, kind: AllyKind, pos: Vec3) {
        let look = ally_look(kind);
        let additive = if look.bit == K::Glow { 1.0 } else { 0.1 };
        self.fx.burst(
            pos + Vec3::Y * 0.4,
            Vec3::Y,
            burst(
                look.bit,
                20,
                (1.5, 5.0),
                (0.10, 0.04),
                (0.6, 1.3),
                look.aura,
                additive,
                2.5,
            ),
        );
        self.fx.burst(
            pos + Vec3::Y * 0.3,
            Vec3::Y,
            burst(
                K::Puff,
                4,
                (0.4, 1.2),
                (0.2, 0.5),
                (0.4, 0.8),
                alpha(look.aura, 0.4),
                0.0,
                -0.4,
            ),
        );
        self.fx.still(
            K::GroundRing,
            pos + Vec3::Y * 0.1,
            (0.6, 2.2),
            0.45,
            alpha(TEAL, 0.8),
            0.6,
        );
    }

    /// Friendly creatures with their clips, and a small teal mark over each so that no one takes them for foes.
    pub(super) fn allies(
        &self,
        lib: &Library,
        out: &mut Vec<Dynamic>,
        particles: &mut Vec<Particle>,
    ) {
        for (id, a) in self.sim.state.allies.iter() {
            let (look, def) = (ally_look(a.kind), a.kind.def());
            let Some(mi) = lib.find(look.model).or_else(|| lib.find("pumpkin_crawler")) else {
                continue;
            };
            let mesh = &lib.meshes[mi];
            let mut pose = Pose::bind(mesh);
            let moving = flat(a.vel).length() > 0.6;
            let (clip, t) = match a.action.kind {
                ActionKind::Attack(_) => ("attack_0", action_time(&a.action, 0.0)),
                ActionKind::Stagger => ("stagger", a.action.fraction()),
                _ if moving => ("move", self.time * 1.3 + id.slot as f32 * 0.3),
                _ => ("idle", self.time + id.slot as f32 * 0.7),
            };
            if let Some(c) = mesh.clip(clip).or_else(|| mesh.clip("idle")) {
                pose.apply(mesh, c, t, 1.0);
            }
            let mut d = Dynamic::new(
                mi,
                Mat4::from_translation(a.pos)
                    * Mat4::from_rotation_y(a.yaw + PI)
                    * Mat4::from_scale(Vec3::splat(look.scale)),
            );
            d.joints = pose.skin(mesh);
            d.flash =
                (a.hurt_flash as f32 / 6.0).min(1.0) * if self.feel.flashes { 0.38 } else { 0.1 };
            out.push(d);
            if particles.len() < SOFT_LIMIT {
                let bob = if self.feel.reduced_motion {
                    0.0
                } else {
                    (self.time * 3.0 + id.slot as f32).sin() * 0.05
                };
                let top = a.pos + Vec3::Y * (def.height * look.scale + 0.45 + bob);
                particles.push(Particle::sprite(
                    K::Spark,
                    top,
                    0.26,
                    alpha(TEAL, 0.95),
                    1.0,
                ));
                particles.push(Particle::sprite(
                    K::GroundRing,
                    a.pos + Vec3::Y * 0.08,
                    def.radius * 2.4,
                    alpha(TEAL, 0.7),
                    0.6,
                ));
            }
        }
    }

    fn skill_color(&self, skill: Skill) -> [f32; 4] {
        skill_look(self.sim.state.config.character, skill).0
    }

    /// What leaves the hands as a skill goes off: a few sparks for an attack, a handful of its own for an ability.
    pub(super) fn release_look(&mut self, skill: Skill, origin: Vec3, dir: Vec3) {
        let (c, bit) = skill_look(self.sim.state.config.character, skill);
        let at = origin + dir * 0.9 - right(self.sim.state.player.yaw) * 0.35 - Vec3::Y * 0.2;
        self.fx.burst(
            at,
            dir,
            Burst {
                up: 1.2,
                ..burst(
                    K::Glow,
                    5,
                    (0.5, 3.0),
                    (0.025, 0.0),
                    (0.12, 0.3),
                    c,
                    1.0,
                    0.0,
                )
            },
        );
        let strong = skill != Skill::Primary;
        if strong {
            let additive = if matches!(bit, K::Glow | K::Spark | K::Streak) {
                0.8
            } else {
                0.1
            };
            self.fx.burst(
                at,
                dir,
                Burst {
                    up: 1.0,
                    stretch: if bit == K::Streak { 0.05 } else { 0.0 },
                    ..burst(
                        bit,
                        10,
                        (0.8, 3.4),
                        (0.05, 0.02),
                        (0.25, 0.55),
                        c,
                        additive,
                        1.5,
                    )
                },
            );
        }
        self.fx.flash(
            origin + dir * 0.6,
            4.0,
            light(c, if strong { 0.6 } else { 0.35 }),
            0.14,
        );
    }

    /// The common beat of all waiting seeds, 0 to 1, so that they read as one thing to set off.
    pub(crate) fn seed_pulse(&self) -> f32 {
        if self.feel.reduced_motion {
            0.5
        } else {
            (0.5 + 0.5 * (self.time * 5.0).sin()).powi(2)
        }
    }

    /// A seed that waits to be set off: a glowing bud, a ring that swells with all the others, and a thread to the
    /// seed before it.
    pub(super) fn waiting_seed(
        &self,
        pos: Vec3,
        c: [f32; 4],
        pulse: f32,
        before: Option<Vec3>,
        out: &mut Vec<Particle>,
    ) {
        out.push(Particle::sprite(
            K::Glow,
            pos,
            0.22 + 0.22 * pulse,
            alpha(c, 0.45 + 0.4 * pulse),
            1.0,
        ));
        if out.len() > SOFT_LIMIT {
            return;
        }
        out.push(Particle::beam(
            K::Beam,
            pos,
            pos + Vec3::Y * (0.35 + 0.25 * pulse),
            0.035,
            alpha(c, 0.8),
            0.8,
        ));
        out.push(Particle::sprite(
            K::GroundRing,
            pos + Vec3::Y * 0.04,
            0.35 + 0.3 * pulse,
            alpha(c, 0.9 - 0.5 * pulse),
            0.7,
        ));
        if let Some(b) = before.filter(|b| b.distance(pos) < 9.0) {
            let lift = Vec3::Y * 0.12;
            out.push(Particle::beam(
                K::Beam,
                b + lift,
                pos + lift,
                0.022,
                alpha(c, 0.25 + 0.35 * pulse),
                0.9,
            ));
        }
    }

    /// A band of light on the ground, following its rise and fall.
    pub(super) fn ground_loop(
        &self,
        out: &mut Vec<Particle>,
        center: Vec3,
        radius: f32,
        width: f32,
        c: [f32; 4],
        additive: f32,
    ) {
        if out.len() > SOFT_LIMIT {
            return;
        }
        let ground = &self.sim.level().ground;
        let n = ((radius * 5.0) as usize).clamp(16, 72);
        let at = |i: usize| {
            let a = i as f32 / n as f32 * TAU;
            let (x, z) = (center.x + a.cos() * radius, center.z + a.sin() * radius);
            // Over a drop or a wall the band stays near the level it belongs to.
            let y = ground.height(x, z).clamp(center.y - 3.0, center.y + 3.0);
            Vec3::new(x, y + 0.14, z)
        };
        for i in 0..n {
            out.push(Particle::beam(
                K::Beam,
                at(i),
                at(i + 1),
                width,
                c,
                additive,
            ));
        }
    }

    /// The wave of Germinate as it runs outward: a bright band with leaves thrown up along it.
    pub(super) fn germination(&self, f: &pa_sim::field::Field, out: &mut Vec<Particle>) {
        let c = field_look(f.kind).color;
        let left = (f.ticks as f32 / 12.0).min(1.0);
        self.ground_loop(out, f.pos, f.radius, 0.22, alpha(c, left), 0.7);
        self.ground_loop(out, f.pos, f.radius * 0.9, 0.10, alpha(c, 0.5 * left), 0.7);
        let ground = &self.sim.level().ground;
        for k in 0..36 {
            let a = k as f32 / 36.0 * TAU + 0.05;
            let (x, z) = (f.pos.x + a.cos() * f.radius, f.pos.z + a.sin() * f.radius);
            let y = ground.height(x, z).clamp(f.pos.y - 3.0, f.pos.y + 3.0);
            let hop = 0.25 + 0.4 * ((k * 7 % 5) as f32 / 4.0);
            out.push(Particle {
                rotation: a * 3.0 + f.radius,
                seed: k as f32 * 0.13,
                ..Particle::sprite(
                    K::OvalLeaf,
                    Vec3::new(x, y + hop, z),
                    0.13,
                    [0.75, 1.4, 0.5, left],
                    0.0,
                )
            });
        }
    }

    /// What shows for exactly as long as a finisher lasts: the light, a glow at the hands and the Witch's moon.
    pub(super) fn finisher(
        &mut self,
        cam: &Camera,
        dt: f32,
        particles: &mut Vec<Particle>,
        lights: &mut Vec<PointLight>,
    ) {
        let p = &self.sim.state.player;
        let hero = self.sim.state.config.character;
        let was = self.looks.finisher;
        // Taken hold of within a moment, and let go over the last second.
        let target = (p.empowered as f32 / 60.0).min(1.0);
        let k = (was + dt * 1.6).min(target);
        self.looks.finisher = k;
        if k > 0.0 {
            // On top of whatever a boss has made of the air this frame.
            let air = self.environment.clone();
            crate::regions::mood(&air, &mut self.environment, hero, k);
        }
        if k <= 0.0 {
            self.looks.moon = None;
            return;
        }
        if hero != CharacterId::OrchardWitch {
            return;
        }
        // It stands where the Witch looked as it rose.
        let yaw = *self.looks.moon.get_or_insert(cam.yaw);
        let rise = k * k * (3.0 - 2.0 * k);
        let dir = aim_dir(yaw, -0.06 + 0.40 * rise);
        particles.push(Particle::sprite(
            K::Moon,
            cam.eye + dir * 75.0,
            12.0,
            [1.0, 0.97, 0.86, rise],
            0.25,
        ));
        // Its light comes down on her as well; a shaft around the eye would only veil the view.
        if lights.len() < 10 {
            lights.push(PointLight {
                position: p.pos + Vec3::Y * 5.0,
                radius: 14.0,
                color: light([0.70, 0.84, 1.0, 1.0], 1.3 * rise),
            });
        }
    }

    /// The end of a finisher: its power falls back into the ground.
    pub(super) fn finisher_ends(&mut self) {
        let (c, bit) = skill_look(self.sim.state.config.character, Skill::Ability(3));
        let feet = self.sim.state.player.pos;
        self.fx.still(
            K::GroundRing,
            feet + Vec3::Y * 0.12,
            (6.0, 0.3),
            0.6,
            c,
            0.8,
        );
        self.fx.burst(
            feet + Vec3::Y * 0.8 + aim_dir(self.sim.state.player.yaw, 0.0) * 1.5,
            Vec3::NEG_Y,
            burst(bit, 24, (0.8, 3.0), (0.09, 0.03), (0.5, 1.1), c, 0.7, 2.0),
        );
        self.fx.flash(feet + Vec3::Y, 6.0, light(c, 0.8), 0.35);
        self.cues.finisher = 0;
    }

    /// Glow that gathers at the hands: while a charged skill is held, before an ability goes off, and for as long as a
    /// finisher lasts.
    pub(super) fn charge_glow(
        &self,
        cam: &Camera,
        particles: &mut Vec<Particle>,
        lights: &mut Vec<PointLight>,
    ) {
        let p = &self.sim.state.player;
        if p.health <= 0.0 {
            return;
        }
        let (f, c) = match p.action.kind {
            _ if p.holding.is_some() => (p.charge.clamp(0.0, 1.0), self.character_color()),
            ActionKind::Skill(s)
                if s != Skill::Primary && p.action.phase == Phase::Anticipation =>
            {
                (0.3 + 0.7 * p.action.fraction(), self.skill_color(s))
            }
            _ if p.empowered > 0 => (
                0.55 * self.looks.finisher,
                self.skill_color(Skill::Ability(3)),
            ),
            _ => return,
        };
        let m = cam.transform();
        let hand = cam.eye + m.transform_vector3(Vec3::new(-0.30, -0.13, -0.55));
        let (rx, ry) = (m.transform_vector3(Vec3::X), m.transform_vector3(Vec3::Y));
        let pulse = if self.feel.flashes && f >= 1.0 {
            1.0 + 0.2 * (self.time * 18.0).sin()
        } else {
            1.0
        };
        particles.push(Particle::sprite(
            K::Glow,
            hand,
            (0.07 + 0.17 * f) * pulse,
            alpha(c, 0.5 + 0.4 * f),
            1.0,
        ));
        for i in 0..6 {
            let ph = (self.time * 1.7 + i as f32 / 6.0).fract();
            let a = self.time * 3.0 * if self.feel.reduced_motion { 0.3 } else { 1.0 }
                + i as f32 * TAU / 6.0;
            let r = (1.0 - ph) * (0.18 + 0.3 * f);
            particles.push(Particle::sprite(
                K::Glow,
                hand + rx * a.cos() * r + ry * a.sin() * r,
                0.03,
                alpha(c, ph),
                1.0,
            ));
        }
        if f > 0.2 && lights.len() < 10 {
            lights.push(PointLight {
                position: hand,
                radius: 2.5,
                color: light(c, 0.35 * f),
            });
        }
    }

    /// Softer flashes and clearer outlines on what the frame's actors drew.
    pub(super) fn touch_enemies(&self, drawn: &mut [Dynamic]) {
        for d in drawn {
            if !self.feel.flashes {
                d.flash *= 0.3;
            }
            if self.feel.high_contrast && d.dissolve == 0.0 {
                d.rim = true;
                d.tint *= 1.12;
            }
        }
    }

    /// Ground edge of a field: ink outside, colour inside. Hostile edges are always red.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn field_edge(
        &self,
        out: &mut Vec<Particle>,
        kind: FieldKind,
        hostile: bool,
        at: Vec3,
        radius: f32,
        fade: f32,
        seed: f32,
    ) {
        let look = field_look(kind);
        let strong = self.feel.high_contrast && hostile;
        let c = if hostile { RED_INK } else { look.edge };
        let size = radius / 0.86;
        out.push(Particle {
            seed,
            ..Particle::sprite(K::GroundRing, at, size * 1.03, alpha(INK, fade), 0.0)
        });
        out.push(Particle {
            seed,
            ..Particle::sprite(
                K::GroundRing,
                at + Vec3::Y * 0.01,
                size,
                alpha(c, (if hostile { 0.95 } else { 0.8 }) * fade),
                0.55,
            )
        });
        if strong {
            out.push(Particle {
                seed,
                ..Particle::sprite(
                    K::GroundRing,
                    at + Vec3::Y * 0.02,
                    size * 0.97,
                    alpha(c, fade),
                    0.9,
                )
            });
        }
    }

    /// One mote of a field's air, by field kind. `a`, `r` and `t` are the mote's angle, radius and age 0..1.
    pub(super) fn field_mote(
        &self,
        kind: FieldKind,
        f: &pa_sim::field::Field,
        fade: f32,
        (a, r, t): (f32, f32, f32),
        (k, n, h): (usize, usize, f32),
    ) -> Particle {
        let look = field_look(kind);
        let c = look.color;
        let time = self.time;
        let up = (t * PI).sin() * fade;
        let place = |a: f32, r: f32, y: f32| f.pos + Vec3::new(a.cos() * r, y, a.sin() * r);
        let hostile = if f.side == Side::Enemy { 1.0 } else { 0.8 };
        match look.style {
            Style::Flame => Particle {
                seed: t,
                ..Particle::sprite(
                    K::Glow,
                    place(a, r, 0.1 + t * 1.1),
                    0.34 * (1.0 - t) + 0.05,
                    [1.0, 0.62 - 0.35 * t, 0.12, up],
                    1.0,
                )
            },
            Style::Bloom => Particle {
                rotation: a + time,
                seed: t,
                ..Particle::sprite(
                    K::Petal,
                    place(a + time * 0.6, r, 0.15 + t * 1.5),
                    0.10,
                    [c[0], c[1], c[2], up],
                    0.15,
                )
            },
            Style::Pollen => Particle {
                seed: t,
                ..Particle::sprite(
                    if k % 3 == 0 { K::Petal } else { K::Glow },
                    place(a + time * 0.3, r, 0.1 + t * 1.2),
                    if k % 3 == 0 { 0.08 } else { 0.06 },
                    [c[0], c[1], c[2], up * 0.9],
                    if k % 3 == 0 { 0.1 } else { 0.9 },
                )
            },
            Style::Thorns => {
                // A hedge that turns about whoever raised it.
                let turning = if self.feel.reduced_motion { 0.0 } else { 0.9 };
                let a = k as f32 / n as f32 * TAU + time * turning;
                Particle::beam(
                    K::Streak,
                    place(a, f.radius, -0.1),
                    place(a + 0.10, f.radius * 1.04, 0.9 + 0.6 * h),
                    0.075,
                    [0.42, 0.34, 0.20, fade],
                    0.0,
                )
            }
            Style::Storm => {
                if k % 3 == 0 {
                    // A gold straw blade streaking round.
                    let q = a + time * 5.0;
                    Particle::beam(
                        K::Streak,
                        place(q, r, 0.3 + t * 2.4),
                        place(q + 0.18, r, 0.35 + t * 2.4),
                        0.05,
                        [1.0, 0.82, 0.38, up],
                        0.2,
                    )
                } else {
                    Particle {
                        seed: h,
                        rotation: t * 20.0,
                        ..Particle::sprite(
                            K::MapleLeaf,
                            place(a + time * 5.0, r * (0.35 + t * 0.65), t * 3.6),
                            0.12,
                            [1.4, 0.8, 0.35, up],
                            0.0,
                        )
                    }
                }
            }
            Style::Frost => Particle::sprite(
                K::Spark,
                place(a, r, 0.1 + t * 0.8),
                0.10,
                [0.8, 0.94, 1.0, up],
                0.8,
            ),
            Style::Spores => Particle {
                seed: h,
                rotation: a,
                ..if k % 3 == 0 {
                    Particle::sprite(
                        K::Spark,
                        place(a + t * 0.4, r, 0.3 + t * 1.3),
                        0.07,
                        [1.0, 0.86, 0.96, up],
                        0.8,
                    )
                } else {
                    Particle::sprite(
                        K::Puff,
                        place(a + t * 0.5, r, 0.25 + t * 0.9),
                        0.26 + 0.22 * t,
                        [c[0], c[1], c[2], up * 0.5],
                        0.0,
                    )
                }
            },
            Style::Cloud => Particle {
                seed: h,
                rotation: a,
                ..if k % 4 == 0 {
                    Particle::sprite(
                        K::Glow,
                        place(a, r, 0.1 + t * 1.5),
                        0.06,
                        [0.76, 0.96, 0.34, up],
                        0.6,
                    )
                } else {
                    Particle::sprite(
                        K::Puff,
                        place(a + t * 0.5, r, 0.25 + t * 0.9),
                        0.26 + 0.22 * t,
                        [c[0], c[1], c[2], up * 0.5 * hostile],
                        0.0,
                    )
                }
            },
            Style::Puddle => Particle {
                seed: h,
                rotation: a,
                ..if k % 3 == 0 {
                    // A bubble that swells and pops.
                    Particle::sprite(
                        K::Glow,
                        place(a, r, 0.05 + 0.12 * t),
                        0.05 + 0.1 * t,
                        [0.62, 0.8, 0.3, up],
                        0.4,
                    )
                } else {
                    Particle::sprite(
                        K::Puff,
                        place(a + t * 0.2, r, 0.08 + t * 0.3),
                        0.22 + 0.12 * t,
                        [c[0], c[1], c[2], up * 0.45],
                        0.0,
                    )
                }
            },
            Style::Shock => Particle {
                seed: h,
                ..Particle::sprite(
                    K::Spark,
                    place(a, r, 0.2 + t * 0.6),
                    0.12,
                    [c[0], c[1], c[2], up],
                    0.9,
                )
            },
            Style::Gather => {
                // Leaves drawn in towards the middle, faster as they go.
                let q = r * (1.0 - t * t) * 0.95 + 0.2;
                Particle {
                    seed: h,
                    rotation: t * 14.0,
                    ..if k % 3 == 0 {
                        let a = a - time * 3.0 - t * 5.0;
                        Particle::beam(
                            K::Streak,
                            place(a, q, 0.35 + 0.4 * t),
                            place(a - 0.2, q * 0.96, 0.35 + 0.4 * t),
                            0.045,
                            [c[0], c[1], c[2], up],
                            0.7,
                        )
                    } else {
                        Particle::sprite(
                            K::OvalLeaf,
                            place(a - time * 3.0 - t * 5.0, q, 0.3 + 0.9 * t),
                            0.11,
                            [0.7, 1.35, 1.2, up],
                            0.0,
                        )
                    }
                }
            }
            // Moonlight sifting down.
            Style::Moonlit => Particle {
                seed: h,
                ..Particle::sprite(
                    if k % 4 == 0 { K::Spark } else { K::Glow },
                    place(a, r, 3.4 * (1.0 - t)),
                    if k % 4 == 0 { 0.11 } else { 0.05 },
                    [c[0], c[1], c[2], up * 0.9],
                    1.0,
                )
            },
            Style::Terror => Particle {
                seed: h,
                rotation: a * 3.0 + t * 6.0,
                ..if k % 2 == 0 {
                    // Black feathers falling through violet haze.
                    Particle::sprite(
                        K::Petal,
                        place(a + t, r, 2.2 * (1.0 - t)),
                        0.08,
                        [0.12, 0.10, 0.16, up],
                        0.0,
                    )
                } else {
                    Particle::sprite(
                        K::Puff,
                        place(a + t * 0.4, r, 0.3 + t * 1.2),
                        0.3 + 0.2 * t,
                        [c[0], c[1], c[2], up * 0.45],
                        0.0,
                    )
                }
            },
            Style::Lure => {
                let q = r * (1.0 - t * 0.7);
                Particle {
                    seed: h,
                    rotation: a + t * 6.0,
                    ..if k % 2 == 0 {
                        Particle::sprite(
                            K::Glow,
                            place(a + time * 1.5, q, 0.2 + t * 1.2),
                            0.07,
                            [1.0, 0.82, 0.36, up],
                            1.0,
                        )
                    } else {
                        Particle::sprite(
                            K::Petal,
                            place(a + time * 1.5, q, 0.2 + t * 1.2),
                            0.08,
                            [0.98, 0.80, 0.40, up],
                            0.0,
                        )
                    }
                }
            }
        }
    }

    /// Small readable signs on everything afflicted, and a ring under foes when contrast is asked for.
    pub(super) fn statuses(&self, out: &mut Vec<Particle>) {
        for (id, e) in self.sim.state.enemies.iter() {
            let Some(p) = self.actors.position(id, 1.0) else {
                continue;
            };
            if out.len() > SOFT_LIMIT {
                return;
            }
            let d = e.def();
            for (j, (kind, s)) in e.statuses.iter().enumerate() {
                let n = (2.0 + s.power.max(0.0).sqrt()).min(5.0) as usize;
                self.status_signs(
                    out,
                    kind,
                    p,
                    d.radius,
                    d.height,
                    id.slot as f32 + j as f32 * 0.7,
                    n,
                );
            }
            if e.elite.is_some() {
                out.push(Particle::sprite(
                    K::GroundRing,
                    p + Vec3::Y * 0.08,
                    d.radius * 2.2,
                    [1.0, 0.78, 0.36, 0.8],
                    0.7,
                ));
            }
            if self.feel.high_contrast {
                out.push(Particle::sprite(
                    K::GroundRing,
                    p + Vec3::Y * 0.09,
                    d.radius * 2.0,
                    alpha(RED_INK, 0.85),
                    0.4,
                ));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn status_signs(
        &self,
        out: &mut Vec<Particle>,
        kind: StatusKind,
        p: Vec3,
        radius: f32,
        height: f32,
        phase: f32,
        n: usize,
    ) {
        let c = status_color(kind);
        let time = self.time;
        let still = if self.feel.reduced_motion { 0.3 } else { 1.0 };
        for k in 0..n {
            let f = k as f32 / n as f32;
            let t = (time * 0.9 * still + f + phase * 0.17).fract();
            let a = k as f32 * 2.4 + phase;
            let ring = |r: f32, y: f32| p + Vec3::new(a.cos() * r, y, a.sin() * r);
            let blink = (t * PI).sin();
            match kind {
                StatusKind::Burn => {
                    out.push(Particle::sprite(
                        K::Glow,
                        ring(radius * 0.7, height * (0.1 + 0.6 * t)),
                        0.22 * (1.0 - t) + 0.05,
                        [1.0, 0.62 - 0.3 * t, 0.12, blink],
                        1.0,
                    ));
                    if k % 2 == 0 {
                        // A tongue of flame.
                        let base = ring(radius * 0.6, height * 0.35);
                        out.push(Particle::beam(
                            K::Streak,
                            base,
                            base + Vec3::Y * (0.3 + 0.25 * blink),
                            0.07,
                            [1.0, 0.7, 0.2, 0.9],
                            0.8,
                        ));
                    }
                }
                StatusKind::Poison => out.push(Particle::sprite(
                    K::Glow,
                    ring(
                        radius * (0.5 + 0.3 * (t * 9.0).sin()),
                        height * (0.1 + 0.8 * t),
                    ),
                    0.05 + 0.04 * t,
                    [c[0], c[1], c[2], blink],
                    0.3,
                )),
                StatusKind::Frost => {
                    out.push(Particle::sprite(
                        K::Spark,
                        ring(radius * 0.9, height * (0.15 + 0.7 * f)),
                        0.09,
                        [0.82, 0.95, 1.0, blink],
                        0.8,
                    ));
                    if k == 0 {
                        out.push(Particle::sprite(
                            K::GroundRing,
                            p + Vec3::Y * 0.07,
                            radius * 2.0,
                            [0.8, 0.94, 1.0, 0.5],
                            0.5,
                        ));
                    }
                }
                StatusKind::Bleed => out.push(Particle {
                    rotation: t * 8.0 + a,
                    seed: f,
                    ..Particle::sprite(
                        K::MapleLeaf,
                        ring(radius * 0.8, height * 0.95 * (1.0 - t)),
                        0.07,
                        [0.78, 0.08, 0.08, blink.sqrt()],
                        0.0,
                    )
                }),
                StatusKind::Fear => {
                    let w = time * 3.0 * still + k as f32 * TAU / n as f32;
                    out.push(Particle::sprite(
                        K::Glow,
                        p + Vec3::new(w.cos() * 0.3, height + 0.35, w.sin() * 0.3),
                        0.09,
                        [0.55, 0.38, 0.80, 0.9],
                        0.8,
                    ));
                }
                StatusKind::Root => {
                    let sway = (time * 1.5 + a).sin() * 0.05 * still;
                    let base = ring(radius * 0.9, 0.0);
                    out.push(Particle::beam(
                        K::Streak,
                        base,
                        base + Vec3::new(sway, 0.45 + 0.2 * (a * 3.0).sin().abs(), sway),
                        0.07,
                        [0.40, 0.58, 0.24, 1.0],
                        0.0,
                    ));
                }
                StatusKind::Charm => out.push(Particle {
                    rotation: t * 5.0 + a,
                    ..Particle::sprite(
                        K::Petal,
                        ring(radius * 0.5, height * (0.8 + 0.5 * t)),
                        0.07,
                        [1.0, 0.55, 0.72, blink],
                        0.2,
                    )
                }),
                StatusKind::Brittle => {
                    let on = ((time * 2.0 * still + phase + k as f32).sin() * 0.5 + 0.5).powi(2);
                    out.push(Particle::sprite(
                        K::Spark,
                        ring(radius * 0.85, height * (0.2 + 0.6 * f)),
                        0.1,
                        [0.95, 0.92, 0.8, on],
                        0.6,
                    ));
                }
            }
        }
    }
}
