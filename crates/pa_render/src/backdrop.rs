//! Distant mountain ranges: rings of terrain that follow the camera at reduced parallax.

use glam::Vec3;
use pa_world::noise::{fbm, ridge};

#[derive(Clone, Debug)]
pub struct Range {
    pub distance: f32,
    pub depth: f32,
    pub height: f32,
    pub base: f32,
    /// Ridge noise cells around the full circle.
    pub cells: f32,
    pub color: Vec3,
    /// 0 for wooded land fixed in the world, rising to 1 for a flat far plane that follows the camera.
    pub far: f32,
}

#[derive(Clone, Debug)]
pub struct BackdropDesc {
    pub seed: u32,
    pub ranges: Vec<Range>,
}

impl BackdropDesc {
    pub fn mountains(seed: u32) -> Self {
        BackdropDesc {
            seed,
            ranges: vec![
                Range { distance: 2600.0, depth: 700.0, height: 980.0, base: -60.0, cells: 15.0, color: Vec3::new(0.62, 0.68, 0.84), far: 0.95 },
                Range { distance: 1500.0, depth: 520.0, height: 430.0, base: -60.0, cells: 13.0, color: Vec3::new(0.46, 0.55, 0.68), far: 0.55 },
                Range { distance: 760.0, depth: 330.0, height: 150.0, base: -50.0, cells: 11.0, color: Vec3::new(0.38, 0.46, 0.46), far: 0.12 },
                Range { distance: 168.0, depth: 640.0, height: 74.0, base: -7.0, cells: 9.0, color: Vec3::new(0.62, 0.44, 0.27), far: 0.0 },
            ],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BackdropVertex {
    pub position: [f32; 3],
    pub normal: [i8; 4],
    pub color: [u8; 4],
}

pub fn build(desc: &BackdropDesc) -> (Vec<BackdropVertex>, Vec<u32>) {
    const AROUND: u32 = 900;
    const ROWS: u32 = 18;
    let (mut vs, mut is) = (Vec::new(), Vec::new());
    for (ri, r) in desc.ranges.iter().enumerate() {
        let seed = desc.seed.wrapping_add(ri as u32 * 977);
        let point = |i: u32, j: u32| {
            let a = i as f32 / AROUND as f32 * std::f32::consts::TAU;
            let t = j as f32 / ROWS as f32;
            let (s, c) = a.sin_cos();
            let k = r.cells / std::f32::consts::TAU;
            let (nx, nz) = (s * k * (1.0 + t * 0.5) + 50.0, c * k * (1.0 + t * 0.5) + 50.0);
            let crest = ridge(nx, nz, 6, seed) * 0.62 + (fbm(nx * 0.6, nz * 0.6, 2, seed + 3) * 0.5 + 0.5) * 0.38;
            let rise = (t * 1.25).min(1.0);
            let y = r.base + r.height * crest * rise * rise * (3.0 - 2.0 * rise);
            let d = r.distance + r.depth * t;
            Vec3::new(s * d, y, c * d)
        };
        let base = vs.len() as u32;
        for i in 0..=AROUND {
            for j in 0..=ROWS {
                let p = point(i, j);
                let across = point(i + 1, j) - point((i + AROUND - 1) % AROUND, j);
                let up = point(i, (j + 1).min(ROWS)) - point(i, j.saturating_sub(1));
                let n = across.cross(up).normalize_or(Vec3::Y);
                let n = if n.y < 0.0 { -n } else { n };
                let c = r.color * 255.0;
                vs.push(BackdropVertex {
                    position: p.into(),
                    normal: [(n.x * 127.0) as i8, (n.y * 127.0) as i8, (n.z * 127.0) as i8, 0],
                    color: [c.x as u8, c.y as u8, c.z as u8, (r.far * 255.0) as u8],
                });
            }
        }
        for i in 0..AROUND {
            for j in 0..ROWS {
                let q = base + i * (ROWS + 1) + j;
                let s = ROWS + 1;
                is.extend_from_slice(&[q, q + s, q + 1, q + 1, q + s, q + s + 1]);
            }
        }
    }
    (vs, is)
}
