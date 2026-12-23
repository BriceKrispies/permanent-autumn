//! Visibility and level-of-detail selection on the CPU, one bucket per (mesh, lod).

use glam::{Mat4, Vec3, Vec4};

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub center: Vec3,
    pub radius: f32,
    pub mesh: u32,
    /// Thinning order for dressing in (0,1]; 0 for objects that are always kept.
    pub thin: f32,
    pub first_person: bool,
    pub shadow: bool,
}

pub struct Frustum([Vec4; 6], usize);

impl Frustum {
    /// `infinite` skips the far plane, which an infinite reversed projection does not have.
    pub fn new(m: Mat4, infinite: bool) -> Self {
        let r = [m.row(0), m.row(1), m.row(2), m.row(3)];
        let near = if infinite { r[3] - r[2] } else { r[2] };
        let far = if infinite { r[2] } else { r[3] - r[2] };
        let p = [r[3] + r[0], r[3] - r[0], r[3] + r[1], r[3] - r[1], near, far];
        Frustum(p.map(|p| p / p.truncate().length().max(1e-9)), if infinite { 5 } else { 6 })
    }

    pub fn sees(&self, c: Vec3, r: f32) -> bool {
        self.0[..self.1].iter().all(|p| p.truncate().dot(c) + p.w > -r)
    }
}

/// Instance ids per bucket, flattened: `ranges[bucket]` indexes `ids`.
#[derive(Default)]
pub struct Visible {
    buckets: Vec<Vec<u32>>,
    pub ids: Vec<u32>,
    pub ranges: Vec<std::ops::Range<u32>>,
}

pub struct ViewQuery {
    pub frustum: Frustum,
    pub eye: Vec3,
    /// Multiplies every distance threshold.
    pub reach: f32,
    pub vegetation: f32,
    /// Shadow views drop dressing and small objects early.
    pub shadow: bool,
    /// Lower bound on detail: shadow cascades use coarser models.
    pub min_lod: usize,
}

impl Visible {
    pub fn select(&mut self, q: &ViewQuery, objects: &[Bounds], lod_counts: &[usize]) {
        self.buckets.resize_with(lod_counts.len() * 4, Vec::new);
        self.buckets.iter_mut().for_each(Vec::clear);
        for (i, b) in objects.iter().enumerate() {
            if b.first_person {
                if !q.shadow {
                    self.buckets[b.mesh as usize * 4].push(i as u32);
                }
                continue;
            }
            if q.shadow && !b.shadow {
                continue;
            }
            let d = (b.center.distance(q.eye) - b.radius).max(0.0);
            let limit = if b.thin > 0.0 {
                let keep = b.thin / q.vegetation.max(1e-3);
                if keep > 1.0 {
                    continue;
                }
                (18.0 + 74.0 * (1.0 - keep)) * q.reach * if q.shadow { 0.35 } else { 1.0 }
            } else {
                b.radius * if q.shadow { 110.0 } else { 260.0 } * q.reach
            };
            if d > limit || !q.frustum.sees(b.center, b.radius) {
                continue;
            }
            // Leaves and stones are no larger on a large model, so its size counts only up to a point.
            let k = d / (b.radius.min(6.0) * q.reach);
            let want = if k < 5.5 { 0 } else if k < 13.0 { 1 } else if k < 30.0 { 2 } else { 3 };
            let lod = want.max(q.min_lod).min(lod_counts[b.mesh as usize] - 1);
            self.buckets[b.mesh as usize * 4 + lod].push(i as u32);
        }
        self.ids.clear();
        self.ranges.clear();
        for b in &self.buckets {
            let s = self.ids.len() as u32;
            self.ids.extend_from_slice(b);
            self.ranges.push(s..self.ids.len() as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed_infinite_frustum_keeps_front_and_rejects_back_and_side() {
        let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(1.0, 1.0, 0.1);
        let f = Frustum::new(proj, true);
        assert!(f.sees(Vec3::new(0.0, 0.0, -5.0), 0.1));
        assert!(f.sees(Vec3::new(0.0, 0.0, -50000.0), 0.1));
        assert!(!f.sees(Vec3::new(0.0, 0.0, 5.0), 0.1));
        assert!(!f.sees(Vec3::new(20.0, 0.0, -5.0), 0.1));
    }
}
