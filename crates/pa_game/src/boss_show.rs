//! How a boss fight looks beyond its bodies: the light of the arena, its warnings and refuges, the entrance, the open
//! weak point, the end, and the bar above it all.

use crate::hud::{CREAM, DIM, GOLD, INK, Pen};
use glam::{Mat4, Vec3};
use pa_asset::Library;
use pa_render::ui::{Align, Face};
use pa_render::{Dynamic, Environment, Particle, ParticleKind as K, PointLight};
use pa_sim::boss::{BossFight, LANE_WARNING, Season};
use pa_sim::field::{Field, FieldKind};
use pa_sim::math::{forward, right};
use pa_sim::{ActionKind, BossId, Sim, TICK_HZ};
use pa_world::RegionId;
use std::f32::consts::TAU;

/// How far each mood of the arena has come, from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mood {
    dark: f32,
    cold: f32,
    storm: f32,
    hush: f32,
    heat: f32,
}

impl Mood {
    /// What the fight calls for now.
    fn wanted(sim: &Sim) -> Mood {
        let mut m = Mood::default();
        let Some(b) = &sim.state.boss else { return m };
        if b.script.dying > 0 {
            return m;
        }
        let last = b.phase as usize + 1 == b.boss.def().phases.len();
        match (b.boss, b.phase) {
            (BossId::HarvestWarden, _) => m.heat = if last { 0.8 } else { 0.0 },
            (BossId::FestivalKing, _) => m.dark = 0.45,
            (BossId::HollowStag, 0) => m.hush = 0.8,
            (BossId::HollowStag, _) => (m.dark, m.hush) = (1.0, 0.3),
            (BossId::KeeperOfSeasons, p) => m.hush = 0.12 * p as f32,
            (BossId::WinterCrown, p) => {
                m.cold = 0.4 + 0.2 * p as f32;
                m.storm = if last { 1.0 } else { 0.15 * p as f32 };
            }
        }
        m
    }

    pub fn step(&mut self, sim: &Sim, dt: f32) {
        let to = Mood::wanted(sim);
        let k = 1.0 - (-dt * 0.9).exp();
        for (v, t) in [
            (&mut self.dark, to.dark),
            (&mut self.cold, to.cold),
            (&mut self.storm, to.storm),
            (&mut self.hush, to.hush),
            (&mut self.heat, to.heat),
        ] {
            *v += (t - *v) * k;
            if t == 0.0 && *v < 0.002 {
                *v = 0.0;
            }
        }
    }

    /// The air of the region under this mood.
    pub fn air(&self, calm: &Environment) -> Environment {
        let mut e = calm.clone();
        let night = 1.0 - 0.93 * self.dark;
        let toward = |v: &mut Vec3, to: Vec3, k: f32| *v = v.lerp(to, k.clamp(0.0, 1.0));
        toward(
            &mut e.sun_color,
            Vec3::new(0.72, 0.88, 1.1),
            self.cold * 0.8,
        );
        toward(&mut e.fog_color, Vec3::new(0.62, 0.74, 0.86), self.cold);
        toward(&mut e.fog_color, Vec3::new(0.80, 0.36, 0.14), self.heat);
        toward(&mut e.sky_horizon, Vec3::new(0.80, 0.36, 0.14), self.heat);
        toward(&mut e.sky_zenith, Vec3::new(0.30, 0.38, 0.50), self.cold);
        toward(&mut e.fog_color, Vec3::new(0.008, 0.010, 0.026), self.dark);
        e.sun_color *= night;
        e.sky_zenith *= night;
        e.sky_horizon *= night;
        e.ambient_sky *= 1.0 - 0.80 * self.dark;
        e.ambient_ground *= 1.0 - 0.80 * self.dark;
        e.fog_density += 0.030 * self.dark * self.dark
            + 0.028 * self.hush
            + 0.008 * self.cold
            + 0.030 * self.storm
            + 0.004 * self.heat;
        let near = (self.dark + self.hush + self.storm).min(1.0);
        e.fog_start += (4.0 - e.fog_start) * near;
        e.sun_glow *= night;
        e.wind_strength += self.cold + 3.0 * self.storm - 0.6 * self.hush.min(e.wind_strength);
        e.saturation *= 1.0 - 0.30 * self.cold - 0.20 * self.hush;
        e.warmth += 0.05 * self.heat - 0.02 * self.cold;
        e.vignette += 0.25 * self.dark + 0.12 * self.storm;
        e
    }
}

pub struct Stage<'a> {
    pub particles: &'a mut Vec<Particle>,
    pub lights: &'a mut Vec<PointLight>,
    pub time: f32,
}

/// A number between 0 and 1 that is always the same for the same `k`.
fn chance(k: usize, m: f32) -> f32 {
    ((k as f32 + 1.0) * m).fract()
}

fn season_color(s: Season) -> [f32; 4] {
    match s {
        Season::Spring => [0.56, 0.90, 0.40, 1.0],
        Season::Summer => [1.0, 0.66, 0.16, 1.0],
        Season::Autumn => [0.95, 0.42, 0.18, 1.0],
        Season::Winter => [0.64, 0.86, 1.0, 1.0],
    }
}

impl Stage<'_> {
    fn glow(&mut self, at: Vec3, size: f32, c: [f32; 4]) {
        self.particles
            .push(Particle::sprite(K::Glow, at, size, c, 1.0));
    }

    fn light(&mut self, position: Vec3, radius: f32, color: Vec3) {
        self.lights.push(PointLight {
            position,
            radius,
            color,
        });
    }

    fn zone(&mut self, at: Vec3, radius: f32, c: [f32; 4]) {
        self.particles
            .push(Particle::sprite(K::GroundZone, at, radius, c, 0.25));
    }

    /// What an arena lays on the ground. `seed` tells one field from another.
    pub fn ground(&mut self, f: &Field, seed: f32) {
        let at = f.pos + Vec3::Y * 0.10;
        let left = f.ticks as f32 / TICK_HZ as f32;
        let up = (left * 2.0).min(1.0);
        if f.kind.is_refuge() {
            // One that is about to go out flickers.
            let flicker = if left < 3.0 {
                0.55 + 0.45 * (self.time * 14.0).sin()
            } else {
                1.0
            } * up;
            let (c, light) = match f.kind {
                FieldKind::LightPool => ([1.0, 0.92, 0.66], Vec3::new(1.0, 0.85, 0.52)),
                FieldKind::BrazierGlow => ([1.0, 0.58, 0.22], Vec3::new(1.0, 0.48, 0.14)),
                _ => {
                    // The edge of the ground that is still free of frost.
                    self.particles.push(Particle {
                        age: 0.4,
                        ..Particle::sprite(
                            K::GroundRing,
                            at,
                            f.radius / 0.86,
                            [0.80, 0.94, 1.0, 0.9],
                            0.7,
                        )
                    });
                    let n = (f.radius * 5.0) as usize;
                    for k in 0..n {
                        let a = k as f32 / n as f32 * TAU + self.time * 0.05;
                        let t = (self.time * 0.4 + chance(k, 0.618)).fract();
                        let r = f.radius + chance(k, 0.271) * 1.6;
                        self.particles.push(Particle::sprite(
                            K::Puff,
                            at + Vec3::new(a.cos() * r, t * 1.8, a.sin() * r),
                            0.5,
                            [0.86, 0.94, 1.0, 0.5 * (1.0 - t)],
                            0.0,
                        ));
                    }
                    return;
                }
            };
            let tint = [c[0], c[1], c[2], 0.55 * flicker];
            self.zone(at, f.radius, tint);
            self.light(f.pos + Vec3::Y * 2.4, f.radius * 2.2, light * 2.6 * flicker);
            for k in 0..14 {
                let t = (self.time * 0.22 + chance(k, 0.618)).fract();
                let (a, r) = (k as f32 * 2.4, f.radius * chance(k, 0.417).sqrt());
                self.glow(
                    at + Vec3::new(a.cos() * r, t * 3.0, a.sin() * r),
                    0.05,
                    [c[0], c[1], c[2], (1.0 - t) * flicker],
                );
            }
            if f.kind == FieldKind::LightPool {
                self.particles.push(Particle::beam(
                    K::Beam,
                    f.pos,
                    f.pos + Vec3::Y * 14.0,
                    f.radius * 0.45,
                    [c[0], c[1], c[2], 0.10 * flicker],
                    1.0,
                ));
            }
            return;
        }
        let c = match f.kind {
            FieldKind::ScythedRow => [0.93, 0.78, 0.38, 1.0],
            FieldKind::BurningRow | FieldKind::RocketMark => [1.0, 0.48, 0.14, 1.0],
            FieldKind::DanceTile => [
                [1.0, 0.42, 0.58, 1.0],
                [0.42, 0.80, 1.0, 1.0],
                [1.0, 0.82, 0.32, 1.0],
            ][((f.pos.x * 0.2).round() - (f.pos.z * 0.2).round()).rem_euclid(3.0) as usize],
            FieldKind::MistBank => [0.80, 0.70, 0.86, 1.0],
            FieldKind::SeasonGround(s) => season_color(s),
            _ => [0.70, 0.90, 1.0, 1.0],
        };
        if f.delay > 0 {
            // It grows together as its moment comes.
            let wait = f.delay as f32 / TICK_HZ as f32;
            let near = 1.0 - (wait / 1.5).min(1.0);
            let shade = if matches!(f.kind, FieldKind::DanceTile) {
                [c[0], c[1], c[2], 0.45 + 0.5 * near]
            } else {
                [0.95, 0.25, 0.18, 0.40 + 0.5 * near]
            };
            self.particles.push(Particle {
                seed,
                ..Particle::sprite(K::GroundZone, at, f.radius, shade, 0.2)
            });
            self.zone(at + Vec3::Y * 0.02, f.radius * near, shade);
            if matches!(f.kind, FieldKind::RocketMark | FieldKind::IcicleMark) && wait < 0.7 {
                // What is about to land there.
                let high = f.pos + Vec3::Y * wait * 26.0;
                self.particles.push(Particle::beam(
                    K::Streak,
                    high,
                    high + Vec3::Y * 2.2,
                    0.16,
                    c,
                    0.8,
                ));
            }
            return;
        }
        self.particles.push(Particle {
            seed,
            ..Particle::sprite(
                K::GroundZone,
                at,
                f.radius,
                [c[0], c[1], c[2], 0.6 * up],
                0.25,
            )
        });
        let n = (f.radius * 5.0) as usize;
        for k in 0..n {
            let h = |m: f32| (chance(k, m) + seed).fract();
            let t = (self.time * (0.4 + 0.3 * h(0.271)) + h(0.733)).fract();
            let (a, r) = (h(0.618) * TAU, h(0.417).sqrt() * f.radius);
            let place = |y: f32| f.pos + Vec3::new(a.cos() * r, y, a.sin() * r);
            let fades = (1.0 - t) * up;
            let p = match f.kind {
                // Stubble.
                FieldKind::ScythedRow => Particle::beam(
                    K::Streak,
                    place(0.0),
                    place(0.35 + 0.2 * h(0.31)),
                    0.05,
                    [0.86, 0.70, 0.34, up],
                    0.0,
                ),
                FieldKind::BurningRow
                | FieldKind::RocketMark
                | FieldKind::SeasonGround(Season::Summer) => Particle::sprite(
                    K::Glow,
                    place(0.1 + t * 1.2),
                    0.30 * (1.0 - t) + 0.05,
                    [1.0, 0.62 - 0.35 * t, 0.12, fades],
                    1.0,
                ),
                FieldKind::DanceTile => Particle::sprite(
                    K::Spark,
                    place(t * 2.6),
                    0.14,
                    [c[0], c[1], c[2], fades],
                    0.9,
                ),
                FieldKind::MistBank => Particle::sprite(
                    K::Puff,
                    place(0.4 + t * 1.8),
                    0.9 + 0.5 * t,
                    [c[0], c[1], c[2], 0.5 * fades],
                    0.0,
                ),
                FieldKind::SeasonGround(Season::Spring) => Particle {
                    rotation: a + self.time,
                    ..Particle::sprite(
                        K::Petal,
                        place(0.1 + t * 1.4),
                        0.11,
                        [c[0], c[1], c[2], fades],
                        0.2,
                    )
                },
                FieldKind::SeasonGround(Season::Autumn) => {
                    let spin = a + self.time * 3.0;
                    let q = f.pos + Vec3::new(spin.cos() * r, t * 2.4, spin.sin() * r);
                    Particle {
                        rotation: t * 16.0,
                        ..Particle::sprite(K::MapleLeaf, q, 0.12, [1.4, 0.7, 0.3, fades], 0.0)
                    }
                }
                _ => Particle::sprite(
                    K::Spark,
                    place(0.1 + t * 0.9),
                    0.10,
                    [0.82, 0.95, 1.0, fades],
                    0.8,
                ),
            };
            self.particles.push(p);
        }
    }

    /// Everything about the fight that hangs on the boss or on the arena as a whole. `feet` is where it is drawn.
    pub fn fight(&mut self, sim: &Sim, b: &BossFight, feet: Vec3, eye: Vec3, storm: &Mood) {
        let Some(e) = sim.state.enemies.get(b.enemy) else {
            return;
        };
        let (body, def) = (e.def(), b.boss.def());
        if let Some(l) = &b.script.lane {
            // The lanes light up before anything rolls down them.
            let wait = l.at.saturating_sub(b.script.clock) as f32 / TICK_HZ as f32 / LANE_WARNING;
            let c = [0.95, 0.28, 0.16, 0.35 + 0.5 * (1.0 - wait)];
            for p in l.each() {
                let mut last = None;
                for i in -20..=20 {
                    let mut q = p + l.along * i as f32 * 2.0;
                    q.y = sim.level().ground.height(q.x, q.z).max(b.center.y) + 0.15;
                    let inside = q.distance(b.center) < b.radius;
                    if inside && let Some(a) = last {
                        self.particles
                            .push(Particle::beam(K::Beam, a, q, 0.55, c, 0.5));
                    }
                    last = inside.then_some(q);
                }
            }
        }
        if b.boss == BossId::FestivalKing {
            self.lanterns(
                sim,
                b,
                e.action.kind == ActionKind::Rise,
                e.action.fraction(),
            );
        }
        if e.action.kind == ActionKind::Rise {
            self.entrance(b.boss, feet, body.height, e.action.fraction());
        }
        let height = body.height;
        if b.boss == BossId::HollowStag && b.script.dying == 0 {
            // Two eyes are what the dark leaves of it.
            let ahead = forward(e.yaw) * 1.5 + Vec3::Y * height * 0.86;
            for s in [-0.24, 0.24] {
                let at = feet + ahead + right(e.yaw) * s;
                self.glow(at, 0.22, [1.0, 0.78, 0.30, 1.0]);
                self.glow(at, 0.08, [1.0, 1.0, 0.85, 1.0]);
            }
        }
        if b.open(e) {
            let at = feet + Vec3::Y * height * def.weak_point.height;
            let beat = 0.75 + 0.25 * (self.time * 9.0).sin();
            self.glow(at, 1.1 * beat, [1.0, 0.74, 0.26, 0.8]);
            self.glow(at, 0.45, [1.0, 0.96, 0.80, 1.0]);
            self.light(at, 7.0, Vec3::new(1.0, 0.62, 0.20) * 2.2 * beat);
            let left = 1.0 - e.action.fraction();
            // The ring closes as the opening does.
            self.particles.push(Particle {
                age: 0.4,
                ..Particle::sprite(
                    K::GroundRing,
                    b.center.with_x(feet.x).with_z(feet.z) + Vec3::Y * 0.12,
                    body.radius + 3.0 * left,
                    [1.0, 0.76, 0.32, 0.9],
                    0.7,
                )
            });
            for k in 0..10 {
                let t = (self.time * 0.9 + chance(k, 0.618)).fract();
                let a = k as f32 * 2.4 + self.time;
                let out = Vec3::new(a.cos(), 0.6, a.sin()) * t * 2.0;
                self.particles.push(Particle::sprite(
                    K::Spark,
                    at + out,
                    0.14,
                    [1.0, 0.8, 0.36, 1.0 - t],
                    1.0,
                ));
            }
        }
        if b.script.dying > 0 {
            self.unravel(b.boss, feet, height, e.action.fraction());
        }
        if storm.storm > 0.05 {
            for k in 0..(150.0 * storm.storm) as usize {
                let t = (self.time * (0.7 + 0.5 * chance(k, 0.271)) + chance(k, 0.733)).fract();
                let at = eye
                    + Vec3::new(
                        (chance(k, 0.618) - 0.5) * 26.0 + (t - 0.5) * 16.0,
                        (0.6 - t) * 9.0,
                        (chance(k, 0.417) - 0.5) * 26.0,
                    );
                self.particles.push(Particle::beam(
                    K::Streak,
                    at,
                    at + Vec3::new(0.7, -0.35, 0.0),
                    0.03,
                    [0.94, 0.97, 1.0, 0.7 * storm.storm],
                    0.2,
                ));
            }
        }
    }

    /// Lanterns around the dance floor, which come on one after another as the King comes down.
    fn lanterns(&mut self, sim: &Sim, b: &BossFight, entering: bool, t: f32) {
        const COUNT: usize = 14;
        let lit = if entering {
            t * 1.25 * COUNT as f32
        } else if b.script.dying > 0 {
            let whole = b.boss.def().unravel * TICK_HZ as f32;
            b.script.dying as f32 / whole * COUNT as f32
        } else {
            COUNT as f32
        };
        let beat = 0.85 + 0.15 * (self.time * 6.0).sin();
        for k in 0..COUNT {
            let on = (lit - k as f32).clamp(0.0, 1.0);
            if on <= 0.0 {
                continue;
            }
            let mut at = b.center + forward(k as f32 / COUNT as f32 * TAU) * (b.radius - 1.0);
            at.y = sim.level().ground.height(at.x, at.z).max(b.center.y) + 3.6;
            at.y += (self.time * 1.3 + k as f32).sin() * 0.2;
            let c = [
                [1.0, 0.55, 0.20],
                [1.0, 0.34, 0.36],
                [0.46, 0.80, 1.0],
                [0.72, 0.95, 0.40],
            ][k % 4];
            self.glow(at, 0.9 * on * beat, [c[0], c[1], c[2], 0.8 * on]);
            self.glow(at, 0.32 * on, [1.0, 0.95, 0.80, on]);
            if k % 2 == 0 {
                self.light(at, 9.0, Vec3::from(c) * 1.2 * on * beat);
            }
        }
    }

    fn entrance(&mut self, boss: BossId, feet: Vec3, height: f32, t: f32) {
        let fades = (t * 6.0).min(1.0) * ((1.0 - t) * 4.0).min(1.0);
        for k in 0..70 {
            let f = (self.time * (0.35 + 0.3 * chance(k, 0.271)) + chance(k, 0.733)).fract();
            let a = chance(k, 0.618) * TAU + self.time * 1.4;
            let r = 1.2 + 2.6 * chance(k, 0.417);
            let around = |r: f32, y: f32| feet + Vec3::new(a.cos() * r, y, a.sin() * r);
            let alpha = (1.0 - f) * fades;
            self.particles.push(match boss {
                // Straw torn loose as it pulls itself up.
                BossId::HarvestWarden => Particle {
                    rotation: a + f * 9.0,
                    ..Particle::sprite(
                        K::OvalLeaf,
                        around(r * (0.4 + f), f * height),
                        0.16,
                        [1.3, 0.95, 0.40, alpha],
                        0.0,
                    )
                },
                BossId::FestivalKing => Particle {
                    rotation: a + f * 9.0,
                    ..Particle::sprite(
                        K::Petal,
                        around(r, height * (1.0 - f)),
                        0.13,
                        [
                            [1.3, 0.4, 0.4, alpha],
                            [0.4, 0.8, 1.2, alpha],
                            [1.3, 1.0, 0.4, alpha],
                        ][k % 3],
                        0.2,
                    )
                },
                // Fog that it brings along.
                BossId::HollowStag => Particle::sprite(
                    K::Puff,
                    around(r * 1.6, f * 2.6),
                    1.1,
                    [0.70, 0.72, 0.80, 0.5 * alpha],
                    0.0,
                ),
                // Rings of brass light that begin to turn.
                BossId::KeeperOfSeasons => {
                    let ring = k % 3;
                    let turn = k as f32 / 70.0 * TAU * 3.0 + self.time * (0.5 + 4.0 * t);
                    let (s, c) = turn.sin_cos();
                    let r = 2.4 + ring as f32 * 0.8;
                    let v = [
                        Vec3::new(c, s, 0.0),
                        Vec3::new(c, 0.0, s),
                        Vec3::new(0.0, c, s),
                    ][ring];
                    Particle::sprite(
                        K::Glow,
                        feet + Vec3::Y * height * 0.5 + v * r,
                        0.12,
                        [1.0, 0.78, 0.34, fades],
                        1.0,
                    )
                }
                BossId::WinterCrown => Particle::sprite(
                    K::Spark,
                    around(r * (1.6 - f), f * height),
                    0.16,
                    [0.80, 0.94, 1.0, alpha],
                    0.9,
                ),
            });
        }
    }

    /// The boss drifts apart into what it was made of.
    fn unravel(&mut self, boss: BossId, feet: Vec3, height: f32, t: f32) {
        let n = 40 + (140.0 * t) as usize;
        for k in 0..n {
            let f = (self.time * (0.3 + 0.3 * chance(k, 0.271)) + chance(k, 0.733)).fract();
            let a = chance(k, 0.618) * TAU + f * 2.0;
            let r = 0.6 + f * 4.0;
            let y = height * chance(k, 0.417) + f * f * 6.0;
            let at = feet + Vec3::new(a.cos() * r, y, a.sin() * r);
            let alpha = 1.0 - f;
            let (kind, c, size) = match boss {
                BossId::HarvestWarden => (K::OvalLeaf, [1.3, 0.95, 0.40, alpha], 0.18),
                BossId::FestivalKing => (
                    K::Petal,
                    [
                        [1.3, 0.4, 0.4, alpha],
                        [0.4, 0.8, 1.2, alpha],
                        [1.3, 1.0, 0.4, alpha],
                    ][k % 3],
                    0.15,
                ),
                BossId::HollowStag => (K::MapleLeaf, [1.0, 0.8, 0.4, alpha], 0.16),
                BossId::KeeperOfSeasons => (
                    K::MapleLeaf,
                    [season_color(Season::ALL[k % 4])]
                        .map(|c| [c[0] * 1.2, c[1] * 1.2, c[2] * 1.2, alpha])[0],
                    0.15,
                ),
                BossId::WinterCrown => (K::Spark, [0.80, 0.94, 1.0, alpha], 0.18),
            };
            self.particles.push(Particle {
                rotation: a * 2.0 + f * 8.0,
                seed: chance(k, 0.9),
                ..Particle::sprite(kind, at, size, c, if kind == K::Spark { 0.9 } else { 0.0 })
            });
        }
        let at = feet + Vec3::Y * height * 0.5;
        self.glow(at, 1.0 + 3.0 * t, [1.0, 0.84, 0.50, 0.5 * t]);
        self.light(at, 6.0 + 10.0 * t, Vec3::new(1.0, 0.75, 0.4) * 3.0 * t);
        self.particles.push(Particle::beam(
            K::Beam,
            feet,
            feet + Vec3::Y * 24.0,
            0.2 + 1.2 * t,
            [1.0, 0.86, 0.54, 0.35 * t],
            1.0,
        ));
    }
}

/// The braziers of the arena, burning or not. Their fire comes with their fields.
pub fn braziers(sim: &Sim, lib: &Library, out: &mut Vec<Dynamic>, stage: &mut Stage) {
    let Some(b) = &sim.state.boss else { return };
    for at in b.braziers() {
        let mut at = at;
        at.y = sim.level().ground.height(at.x, at.z).max(b.center.y);
        if let Some(mi) = lib.find("lo_brazier").or_else(|| lib.find("ha_brazier")) {
            out.push(Dynamic::new(mi, Mat4::from_translation(at)));
        }
        let burns = sim.state.fields.iter().any(|(_, f)| {
            f.kind == FieldKind::BrazierGlow && (f.pos - at).with_y(0.0).length() < 1.0
        });
        if !burns {
            continue;
        }
        for k in 0..16 {
            let t = (stage.time * (0.9 + 0.5 * chance(k, 0.271)) + chance(k, 0.733)).fract();
            let a = k as f32 * 2.4;
            let r = 0.35 * (1.0 - t);
            stage.glow(
                at + Vec3::new(a.cos() * r, 1.5 + t * 1.3, a.sin() * r),
                0.42 * (1.0 - t) + 0.08,
                [1.0, 0.62 - 0.35 * t, 0.12, (1.0 - t) * 0.9],
            );
        }
    }
}

/// Words for the bell that calls the boss of a region.
pub fn gate_task(region: RegionId) -> &'static str {
    match region {
        RegionId::CiderHill => "Ring the harvest bell",
        RegionId::Bellweather => "Ring for the last dance",
        RegionId::Amberwood => "Ring the bell in the ring of stones",
        RegionId::HighAbbey => "Ring the bell at the Keeper's gate",
        RegionId::LastOrchard => "Ring the bell at the crown of frost",
    }
}

/// Name, epithet, health with its phases, and the stagger meter.
pub fn bar(p: &mut Pen, sim: &Sim, cx: f32) {
    let Some(b) = &sim.state.boss else { return };
    let Some(e) = sim.state.enemies.get(b.enemy) else {
        return;
    };
    let d = b.boss.def();
    let (bw, left) = (620.0, cx - 310.0);
    p.outlined(Face::Title, 26.0, cx, 108.0, Align::Center, CREAM, d.title);
    p.outlined(Face::Body, 21.0, cx, 136.0, Align::Center, [1.0, 0.86, 0.52, 1.0], d.epithet);
    let entering = e.action.kind == ActionKind::Rise;
    // The bar fills as it comes in.
    let share = if entering {
        e.action.fraction()
    } else if b.script.dying > 0 {
        0.0
    } else {
        e.health / e.max_health
    };
    p.fill(left - 4.0, 162.0, bw + 8.0, 22.0, INK);
    p.bar("fill_boss", left, 166.0, bw, 14.0, share);
    for (i, ph) in d.phases.iter().enumerate().skip(1) {
        let passed = i <= b.phase as usize;
        let x = left + bw * ph.from_health;
        p.fill(x - 1.5, 162.0, 3.0, 22.0, if passed { DIM } else { CREAM });
    }
    if entering || b.script.dying > 0 {
        return;
    }
    let open = b.open(e);
    let (fill, share, word) = if open {
        let word = format!("Strike {}", d.weak_point.name);
        (GOLD, 1.0 - e.action.fraction(), word)
    } else {
        let name = d.phases[b.phase as usize].name.to_string();
        ([0.72, 0.80, 0.92, 1.0], b.script.stagger, name)
    };
    p.fill(left + 106.0, 188.0, bw - 212.0, 9.0, INK);
    p.fill(left + 108.0, 190.0, (bw - 216.0) * share, 5.0, fill);
    let c = if open { GOLD } else { CREAM };
    p.outlined(Face::Body, 21.0, cx, 199.0, Align::Center, c, &word);
}

/// The dark or the cold closing in on the view.
pub fn exposure(p: &mut Pen, sim: &Sim) {
    let Some(b) = &sim.state.boss else { return };
    let k = b.script.exposure;
    if k <= 0.02 {
        return;
    }
    let c = if b.boss == BossId::WinterCrown {
        [0.72, 0.86, 1.0]
    } else {
        [0.02, 0.02, 0.05]
    };
    let (w, h) = (p.w, p.h);
    p.fill(0.0, 0.0, w, h, [c[0], c[1], c[2], 0.34 * k * k]);
    // The edges first, in steps.
    for i in 0..6 {
        let t = (6 - i) as f32 * 26.0 * k;
        let a = [c[0], c[1], c[2], 0.13 * k];
        p.fill(0.0, 0.0, w, t, a);
        p.fill(0.0, h - t, w, t, a);
        p.fill(0.0, t, t, h - 2.0 * t, a);
        p.fill(w - t, t, t, h - 2.0 * t, a);
    }
}

/// The world seen from within a body of fog.
pub fn fog(p: &mut Pen, (left, of): (f32, f32)) {
    if left > 0.0 {
        let a = (left / of.max(0.1) * 3.0).min(1.0);
        p.fill(0.0, 0.0, p.w, p.h, [0.80, 0.83, 0.92, 0.22 * a]);
    }
}
