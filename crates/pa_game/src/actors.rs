//! Animation state of everything that moves, derived from the simulation each frame.

use glam::{Mat4, Vec3};
use pa_asset::{Library, pose::Pose};
use pa_render::Dynamic;
use pa_sim::enemy::Enemy;
use pa_sim::{Action, ActionKind, BossId, EntityId, Phase, Sim};
use std::collections::HashMap;

/// `StrawScarecrow` to `straw_scarecrow`; `Wild Bloom` to `wild_bloom`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') && c != '\'' {
            out.push('_');
        }
    }
    out
}

/// Attack and skill clips are three units long: wind-up, strike, recovery.
pub fn action_time(a: &Action, alpha: f32) -> f32 {
    let f = if a.duration == 0 {
        1.0
    } else {
        ((a.ticks as f32 + alpha) / a.duration as f32).min(1.0)
    };
    match a.phase {
        Phase::Anticipation => f,
        Phase::Release => 1.0 + f,
        Phase::Recovery => 2.0 + f,
    }
}

struct Track {
    prev: Vec3,
    now: Vec3,
    yaw: (f32, f32),
    stride: f32,
    moving: f32,
    /// Clip being left, its time and how much of it remains.
    from: Option<(String, f32, f32)>,
    clip: (String, f32),
    seen: u64,
}

struct Corpse {
    model: usize,
    at: Mat4,
    age: f32,
    tint: Vec3,
}

#[derive(Default)]
pub struct Actors {
    tracks: HashMap<EntityId, Track>,
    corpses: Vec<Corpse>,
}

/// Model that draws an enemy and the scale it needs. Bodies without a model of their own borrow the scarecrow's.
fn model(lib: &Library, e: &Enemy) -> (usize, f32) {
    let d = e.def();
    let own = lib.find(&snake(&format!("{:?}", e.kind)));
    own.map_or_else(
        || (lib.find("straw_scarecrow").unwrap_or(0), d.height / 2.0),
        |i| (i, 1.0),
    )
}

fn elite_tint(e: &Enemy) -> Vec3 {
    if e.elite.is_some() {
        Vec3::new(0.86, 0.80, 1.15)
    } else {
        Vec3::ONE
    }
}

impl Actors {
    pub fn tick(&mut self, sim: &Sim) {
        let t = sim.state.tick;
        for (id, e) in sim.state.enemies.iter() {
            let k = self.tracks.entry(id).or_insert_with(|| Track {
                prev: e.pos,
                now: e.pos,
                yaw: (e.yaw, e.yaw),
                stride: 0.0,
                moving: 0.0,
                from: None,
                clip: ("idle".into(), 0.0),
                seen: t,
            });
            k.prev = k.now;
            k.now = e.pos;
            k.yaw = (k.yaw.1, e.yaw);
            let step = Vec3::new(k.now.x - k.prev.x, 0.0, k.now.z - k.prev.z).length();
            if step > 2.0 {
                k.prev = k.now;
            }
            k.stride += step;
            k.moving += ((step * 60.0 / e.def().speed.max(0.5)).min(1.0) - k.moving) * 0.2;
            k.seen = t;
        }
        self.tracks.retain(|_, k| k.seen == t);
    }

    pub fn died(&mut self, lib: &Library, e: &Enemy) {
        let (model, s) = model(lib, e);
        let at = Mat4::from_translation(e.pos)
            * Mat4::from_rotation_y(e.yaw + std::f32::consts::PI)
            * Mat4::from_scale(Vec3::splat(s));
        self.corpses.push(Corpse {
            model,
            at,
            // A boss has come apart already.
            age: if BossId::ALL.iter().any(|b| b.def().body == e.kind) {
                1.05
            } else {
                0.0
            },
            tint: elite_tint(e),
        });
    }

    /// Where an enemy is drawn between ticks.
    pub fn position(&self, id: EntityId, alpha: f32) -> Option<Vec3> {
        self.tracks.get(&id).map(|k| k.prev.lerp(k.now, alpha))
    }

    pub fn draw(
        &mut self,
        sim: &Sim,
        lib: &Library,
        alpha: f32,
        dt: f32,
        time: f32,
        out: &mut Vec<Dynamic>,
    ) {
        let boss = sim.state.boss.as_ref();
        for (id, e) in sim.state.enemies.iter() {
            let Some(k) = self.tracks.get_mut(&id) else {
                continue;
            };
            let (mi, scale) = model(lib, e);
            let mesh = &lib.meshes[mi];
            let phase = (id.slot as f32 * 0.61).fract();
            let (want, at) = match e.action.kind {
                ActionKind::Attack(i) => (format!("attack_{i}"), action_time(&e.action, alpha)),
                _ if boss.is_some_and(|b| b.enemy == id && b.script.dying > 0) => {
                    let own = mesh.clip("unravel").is_some();
                    (
                        if own { "unravel" } else { "death" }.into(),
                        e.action.fraction(),
                    )
                }
                ActionKind::Rise if boss.is_some_and(|b| b.enemy == id) => {
                    // The Stag walks in; the others have an entrance of their own or rise.
                    let walks = boss.is_some_and(|b| b.boss == BossId::HollowStag);
                    if mesh.clip("entrance").is_some() {
                        ("entrance".into(), e.action.fraction())
                    } else if walks {
                        ("walk".into(), 0.0)
                    } else {
                        ("rise".into(), e.action.fraction())
                    }
                }
                ActionKind::Rise => ("rise".into(), e.action.fraction()),
                ActionKind::Stagger => ("stagger".into(), e.action.fraction()),
                ActionKind::Transform => ("transform".into(), e.action.fraction()),
                _ if !e.awake => ("hidden".into(), 0.0),
                _ => ("walk".into(), 0.0),
            };
            if want != k.clip.0 {
                k.from = Some((std::mem::replace(&mut k.clip.0, want), k.clip.1, 1.0));
            }
            k.clip.1 = at;
            let mut pose = Pose::bind(mesh);
            let mut apply = |name: &str, at: f32, w: f32| {
                if name == "walk" {
                    if let Some(c) = mesh.clip("idle") {
                        pose.apply(mesh, c, time + phase * 3.0, w);
                    }
                    if let Some(c) = mesh.clip("move") {
                        // One cycle covers the ground its speed implies, so that feet do not slide.
                        let per_cycle = e.def().speed * c.duration;
                        pose.apply(
                            mesh,
                            c,
                            k.stride / per_cycle.max(0.1) * c.duration,
                            w * k.moving,
                        );
                    }
                } else if let Some(c) = mesh.clip(name).or_else(|| {
                    name.starts_with("attack")
                        .then(|| mesh.clip("attack_0"))
                        .flatten()
                }) {
                    pose.apply(mesh, c, at, w);
                }
            };
            if let Some((name, at, left)) = &mut k.from {
                *left -= dt / 0.12;
                apply(name, *at, 1.0);
                let w = 1.0 - left.max(0.0);
                apply(&k.clip.0, k.clip.1, w);
                if *left <= 0.0 {
                    k.from = None;
                }
            } else {
                apply(&k.clip.0, k.clip.1, 1.0);
            }
            let p = k.prev.lerp(k.now, alpha);
            let yaw = k.yaw.0 + pa_sim::math::angle_delta(k.yaw.0, k.yaw.1) * alpha;
            let mut d = Dynamic::new(
                mi,
                Mat4::from_translation(p)
                    * Mat4::from_rotation_y(yaw + std::f32::consts::PI)
                    * Mat4::from_scale(Vec3::splat(
                        scale * if e.elite.is_some() { 1.15 } else { 1.0 },
                    )),
            );
            d.joints = pose.skin(mesh);
            d.tint = elite_tint(e);
            if e.statuses.frozen() {
                d.tint *= Vec3::new(0.6, 0.85, 1.25);
            }
            if boss.is_some_and(|b| b.enemy == id && b.script.dying > 0) {
                d.dissolve = (e.action.fraction() - 0.5).max(0.0) * 1.3;
            }
            // A boss is hit all the time and must not fade to white under it.
            let most = if e.def().boss { 0.10 } else { 0.38 };
            d.flash = (e.hurt_flash as f32 / 6.0).min(1.0) * most;
            out.push(d);
        }
        for c in &mut self.corpses {
            c.age += dt;
            let mesh = &lib.meshes[c.model];
            let mut pose = Pose::bind(mesh);
            if let Some(k) = mesh.clip("death") {
                pose.apply(mesh, k, (c.age / 0.55).min(1.0), 1.0);
            }
            let mut d = Dynamic::new(c.model, c.at);
            d.joints = pose.skin(mesh);
            d.tint = c.tint;
            d.dissolve = ((c.age - 0.6) / 0.7).clamp(0.0, 1.0);
            out.push(d);
        }
        self.corpses.retain(|c| c.age < 1.3);
    }
}
