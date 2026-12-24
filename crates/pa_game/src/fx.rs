//! Short-lived particles, lights and floating numbers. Purely visual; uses its own random stream.

use glam::Vec3;
use pa_render::{Particle, ParticleKind as K, PointLight};
use pa_world::Rng;

pub const LEAF: [f32; 4] = [0.45, 0.95, 0.42, 1.0];
pub const MAX: usize = 6000;

#[derive(Clone, Copy)]
struct Mote {
    p: Particle,
    vel: Vec3,
    gravity: f32,
    drag: f32,
    spin: f32,
    life: f32,
    age: f32,
    size: (f32, f32),
    /// Streaks stretch along their velocity by this many seconds of travel.
    stretch: f32,
}

pub struct Number {
    pub pos: Vec3,
    pub text: String,
    pub color: [f32; 4],
    pub size: f32,
    pub age: f32,
}

struct Flash {
    light: PointLight,
    age: f32,
    life: f32,
}

pub struct Fx {
    motes: Vec<Mote>,
    flashes: Vec<Flash>,
    pub numbers: Vec<Number>,
    drift: Vec<(Vec3, f32)>,
    rng: Rng,
    /// Share of particles kept, from the quality setting.
    pub density: f32,
    /// Bright flashes are softened (the `flashes` setting off).
    pub calm: bool,
}

/// How a burst of particles looks and moves.
#[derive(Clone, Copy)]
pub struct Burst {
    pub kind: K,
    pub count: u32,
    pub speed: (f32, f32),
    pub up: f32,
    pub size: (f32, f32),
    pub life: (f32, f32),
    pub color: [f32; 4],
    pub additive: f32,
    pub gravity: f32,
    pub drag: f32,
    pub stretch: f32,
}

impl Default for Burst {
    fn default() -> Self {
        Burst {
            kind: K::Glow,
            count: 8,
            speed: (1.0, 4.0),
            up: 1.0,
            size: (0.12, 0.0),
            life: (0.3, 0.7),
            color: [1.0; 4],
            additive: 0.0,
            gravity: 0.0,
            drag: 1.5,
            stretch: 0.0,
        }
    }
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed).fork("fx");
        let drift = (0..150)
            .map(|_| {
                (
                    Vec3::new(
                        rng.range(-22.0, 22.0),
                        rng.range(-3.0, 11.0),
                        rng.range(-22.0, 22.0),
                    ),
                    rng.f32(),
                )
            })
            .collect();
        Fx {
            motes: vec![],
            flashes: vec![],
            numbers: vec![],
            drift,
            rng,
            density: 1.0,
            calm: false,
        }
    }

    fn unit(&mut self) -> Vec3 {
        let z = self.rng.range(-1.0, 1.0);
        let a = self.rng.range(0.0, std::f32::consts::TAU);
        let r = (1.0f32 - z * z).sqrt();
        Vec3::new(r * a.cos(), z, r * a.sin())
    }

    pub fn burst(&mut self, at: Vec3, dir: Vec3, b: Burst) {
        let n = (b.count as f32 * self.density).ceil() as u32;
        for _ in 0..n {
            if self.motes.len() >= MAX {
                return;
            }
            let u = self.unit();
            let v = (u + dir * b.up).normalize_or(Vec3::Y) * self.rng.range(b.speed.0, b.speed.1);
            let k = self.rng.range(0.7, 1.3);
            let mut p = Particle::sprite(b.kind, at + u * 0.05, b.size.0 * k, b.color, b.additive);
            p.seed = self.rng.f32();
            p.rotation = self.rng.range(0.0, 6.0);
            let (life, spin) = (
                self.rng.range(b.life.0, b.life.1),
                self.rng.range(-4.0, 4.0),
            );
            self.motes.push(Mote {
                p,
                vel: v,
                gravity: b.gravity,
                drag: b.drag,
                spin,
                life,
                age: 0.0,
                size: (b.size.0 * k, b.size.1 * k),
                stretch: b.stretch,
            });
        }
    }

    /// One particle that stays where it is.
    pub fn still(
        &mut self,
        kind: K,
        at: Vec3,
        size: (f32, f32),
        life: f32,
        color: [f32; 4],
        additive: f32,
    ) {
        if self.motes.len() < MAX {
            let mut p = Particle::sprite(kind, at, size.0, color, additive);
            p.seed = self.rng.f32();
            self.motes.push(Mote {
                p,
                vel: Vec3::ZERO,
                gravity: 0.0,
                drag: 0.0,
                spin: 0.0,
                life,
                age: 0.0,
                size,
                stretch: 0.0,
            });
        }
    }

    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, life: f32, color: [f32; 4]) {
        if self.motes.len() < MAX {
            let p = Particle::beam(K::Beam, a, b, width, color, 1.0);
            self.motes.push(Mote {
                p,
                vel: Vec3::ZERO,
                gravity: 0.0,
                drag: 0.0,
                spin: 0.0,
                life,
                age: 0.0,
                size: (width, width * 0.3),
                stretch: 0.0,
            });
        }
    }

    /// A stroke of `kind` between two points that fades out; `additive` 0 gives dark ink.
    #[allow(clippy::too_many_arguments)]
    pub fn stroke(
        &mut self,
        kind: K,
        a: Vec3,
        b: Vec3,
        width: f32,
        life: f32,
        color: [f32; 4],
        additive: f32,
    ) {
        if self.motes.len() < MAX {
            let p = Particle::beam(kind, a, b, width, color, additive);
            self.motes.push(Mote {
                p,
                vel: Vec3::ZERO,
                gravity: 0.0,
                drag: 0.0,
                spin: 0.0,
                life,
                age: 0.0,
                size: (width, width * 0.4),
                stretch: 0.0,
            });
        }
    }

    /// Jagged bolt between two points.
    pub fn bolt(&mut self, a: Vec3, b: Vec3) {
        let n = ((b - a).length() * 1.6).clamp(3.0, 14.0) as u32;
        let mut last = a;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let j = if i == n {
                Vec3::ZERO
            } else {
                self.unit() * 0.28
            };
            let q = a.lerp(b, t) + j;
            self.beam(last, q, 0.10, 0.18, [0.72, 0.86, 1.0, 1.0]);
            last = q;
        }
        self.flash(b, 5.0, Vec3::new(0.8, 1.1, 1.8), 0.16);
    }

    pub fn flash(&mut self, position: Vec3, radius: f32, color: Vec3, life: f32) {
        self.flashes.push(Flash {
            light: PointLight {
                position,
                radius,
                color,
            },
            age: 0.0,
            life,
        });
    }

    pub fn number(&mut self, pos: Vec3, text: String, color: [f32; 4], size: f32) {
        if self.numbers.len() < 90 {
            let o = self.unit() * 0.25;
            self.numbers.push(Number {
                pos: pos + o,
                text,
                color,
                size,
                age: 0.0,
            });
        }
    }

    pub fn step(&mut self, dt: f32, eye: Vec3, wind: Vec3) {
        for m in &mut self.motes {
            m.age += dt;
            m.vel.y -= m.gravity * dt;
            m.vel *= (1.0 - m.drag * dt).max(0.0);
            let p = Vec3::from(m.p.position) + m.vel * dt;
            m.p.position = p.into();
            m.p.rotation += m.spin * dt;
        }
        self.motes.retain(|m| m.age < m.life);
        for f in &mut self.flashes {
            f.age += dt;
        }
        self.flashes.retain(|f| f.age < f.life);
        for n in &mut self.numbers {
            n.age += dt;
            n.pos.y += dt * 1.1;
        }
        self.numbers.retain(|n| n.age < 0.9);
        // Leaves always in the air; wrapped into a box round the viewer.
        for (p, s) in &mut self.drift {
            *p += (wind * (0.8 + *s)
                + Vec3::new(
                    (p.y * 1.3 + *s * 9.0).sin() * 0.6,
                    -0.55 - 0.5 * *s,
                    (p.x + *s * 7.0).cos() * 0.5,
                ))
                * dt;
            let wrap = |v: f32, c: f32, h: f32| c + (v - c + h).rem_euclid(2.0 * h) - h;
            *p = Vec3::new(
                wrap(p.x, eye.x, 22.0),
                wrap(p.y, eye.y + 3.0, 7.0),
                wrap(p.z, eye.z, 22.0),
            );
        }
    }

    pub fn collect(&self, out: &mut Vec<Particle>, lights: &mut Vec<PointLight>) {
        let keep = (self.drift.len() as f32 * self.density) as usize;
        for (p, s) in &self.drift[..keep] {
            let c = [
                [1.35, 0.42, 0.28, 1.0],
                [1.5, 0.8, 0.3, 1.0],
                [1.5, 1.1, 0.4, 1.0],
            ][(*s * 2.99) as usize];
            let mut q = Particle::sprite(
                if *s < 0.7 { K::MapleLeaf } else { K::OvalLeaf },
                *p,
                0.05 + 0.045 * *s,
                c,
                0.0,
            );
            q.seed = *s;
            q.rotation = p.y * 1.7 + *s * 6.0;
            out.push(q);
        }
        for m in &self.motes {
            let t = m.age / m.life;
            let mut p = m.p;
            p.size = m.size.0 + (m.size.1 - m.size.0) * t;
            p.age = t;
            p.color[3] *= 1.0 - t * t;
            if m.stretch > 0.0 {
                p.axis = (m.vel * m.stretch).into();
            }
            out.push(p);
        }
        for f in &self.flashes {
            let k = 1.0 - f.age / f.life;
            let soft = if self.calm { 0.3 } else { 1.0 };
            lights.push(PointLight {
                color: f.light.color * k * k * soft,
                ..f.light
            });
        }
    }
}
