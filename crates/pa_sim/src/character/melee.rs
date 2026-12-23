//! Shapes of contact at arm's length, shared by the characters that fight close.

use glam::Vec3;

use crate::ids::EntityId;
use crate::math::flat;
use crate::sim::Sim;

/// Living enemies inside a cone from `origin` along `dir`, reaching `reach` metres past their bodies. Those right
/// beside the origin count whatever their facing; the cone's `half_angle` is in radians.
pub(crate) fn in_cone(
    sim: &Sim,
    origin: Vec3,
    dir: Vec3,
    reach: f32,
    half_angle: f32,
) -> Vec<EntityId> {
    let facing = flat(dir).normalize_or_zero();
    let cos = half_angle.cos();
    sim.state
        .enemies
        .iter()
        .filter(|(_, e)| e.health > 0.0 && !e.invulnerable())
        .filter(|(_, e)| {
            let to = e.center() - origin;
            let across = flat(to);
            let gap = across.length() - e.def().radius;
            let level = to.y.abs() <= e.def().height * 0.5 + 1.0;
            let turned = across.normalize_or_zero().dot(facing) >= cos || gap <= 0.3;
            level && turned && gap <= reach
        })
        .map(|(id, _)| id)
        .collect()
}

/// Living enemies inside a corridor that starts at `origin` and runs `length` metres along `dir`, `half_width` to
/// either side of it.
pub(crate) fn in_corridor(
    sim: &Sim,
    origin: Vec3,
    dir: Vec3,
    length: f32,
    half_width: f32,
) -> Vec<EntityId> {
    let heading = flat(dir).normalize_or_zero();
    sim.state
        .enemies
        .iter()
        .filter(|(_, e)| e.health > 0.0 && !e.invulnerable())
        .filter(|(_, e)| {
            let rel = flat(e.center() - origin);
            let along = rel.dot(heading);
            let across = (rel - heading * along).length();
            let r = e.def().radius;
            along >= -r && along <= length + r && across <= half_width + r
        })
        .map(|(id, _)| id)
        .collect()
}
