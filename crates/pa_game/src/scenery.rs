//! Parts of the scenery that move by themselves.

use glam::{Mat4, Quat, Vec3};
use pa_asset::Library;
use pa_render::Dynamic;
use pa_world::Level;

struct Mover {
    mesh: usize,
    base: Mat4,
    /// Turns per second about the local Z axis, and the angle at time zero.
    speed: f32,
    phase: f32,
}

#[derive(Default)]
pub struct Movers(Vec<Mover>);

/// Models with a turning part: owner, part, hub position, speed and starting angle.
const PARTS: &[(&str, &str, Vec3, f32, f32)] = &[
    (
        "windmill",
        "windmill_sails",
        Vec3::new(0.0, 15.4, 5.85),
        0.035,
        0.62,
    ),
    (
        "bw_watermill",
        "bw_waterwheel",
        Vec3::new(0.0, 2.9, 3.2),
        0.05,
        0.4,
    ),
    (
        "ha_orrery",
        "ha_orrery_rings",
        Vec3::new(0.0, 9.5, 0.0),
        0.02,
        0.0,
    ),
];

impl Movers {
    pub fn new(level: &Level, library: &Library) -> Self {
        let mut out = vec![];
        for p in &level.placements {
            for (owner, part, hub, speed, phase) in PARTS {
                if p.asset == *owner
                    && let Some(mesh) = library.find(part)
                {
                    out.push(Mover {
                        mesh,
                        base: Mat4::from_scale_rotation_translation(
                            p.scale, p.rotation, p.position,
                        ) * Mat4::from_translation(*hub),
                        speed: *speed,
                        phase: *phase,
                    });
                }
            }
        }
        Movers(out)
    }

    pub fn append(&self, time: f32, out: &mut Vec<Dynamic>) {
        out.extend(self.0.iter().map(|m| {
            Dynamic::new(
                m.mesh,
                m.base
                    * Mat4::from_quat(Quat::from_rotation_z(
                        m.phase + time * m.speed * std::f32::consts::TAU,
                    )),
            )
        }));
    }
}
