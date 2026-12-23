//! Clip sampling and blending into joint matrices.

use crate::{Clip, Mesh};
use glam::{Mat4, Quat, Vec3};

/// Local transform of every joint.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub translation: Vec<Vec3>,
    pub rotation: Vec<Quat>,
    pub scale: Vec<Vec3>,
}

impl Pose {
    pub fn bind(mesh: &Mesh) -> Pose {
        let n = mesh.joints.len();
        Pose {
            translation: mesh.joints.iter().map(|j| j.translation).collect(),
            rotation: vec![Quat::IDENTITY; n],
            scale: vec![Vec3::ONE; n],
        }
    }

    /// Blend `clip` at `time` over this pose with weight `w`. Joints the clip does not animate blend to bind.
    pub fn apply(&mut self, mesh: &Mesh, clip: &Clip, time: f32, w: f32) {
        self.layer(mesh, clip, time, w, true);
    }

    /// As `apply`, but joints without a track keep their current pose: for partial-body overlays.
    pub fn overlay(&mut self, mesh: &Mesh, clip: &Clip, time: f32, w: f32) {
        self.layer(mesh, clip, time, w, false);
    }

    fn layer(&mut self, mesh: &Mesh, clip: &Clip, time: f32, w: f32, whole: bool) {
        if w <= 0.0 {
            return;
        }
        let t = if clip.looping && clip.duration > 0.0 { time.rem_euclid(clip.duration) } else { time.clamp(0.0, clip.duration) };
        for j in 0..self.rotation.len() {
            let track = clip.tracks.iter().find(|t| t.joint == j);
            if track.is_none() && !whole {
                continue;
            }
            let (mut q, mut p, mut s) = (Quat::IDENTITY, mesh.joints[j].translation, Vec3::ONE);
            if let Some(tr) = track {
                let i = tr.times.partition_point(|&k| k <= t).clamp(1, tr.times.len().max(2) - 1);
                let (a, b) = (i - 1, i.min(tr.times.len() - 1));
                let span = (tr.times[b] - tr.times[a]).max(1e-6);
                let u = ((t - tr.times[a]) / span).clamp(0.0, 1.0);
                let u = u * u * (3.0 - 2.0 * u);
                if !tr.rotations.is_empty() {
                    q = tr.rotations[a].slerp(tr.rotations[b], u);
                }
                if !tr.translations.is_empty() {
                    p = tr.translations[a].lerp(tr.translations[b], u);
                }
                if !tr.scales.is_empty() {
                    s = tr.scales[a].lerp(tr.scales[b], u);
                }
            }
            self.rotation[j] = self.rotation[j].slerp(q, w);
            self.translation[j] = self.translation[j].lerp(p, w);
            self.scale[j] = self.scale[j].lerp(s, w);
        }
    }

    /// Joint matrices in model space, without the inverse bind.
    pub fn world(&self, mesh: &Mesh) -> Vec<Mat4> {
        let mut out: Vec<Mat4> = Vec::with_capacity(self.rotation.len());
        for (i, j) in mesh.joints.iter().enumerate() {
            let local = Mat4::from_scale_rotation_translation(self.scale[i], self.rotation[i], self.translation[i]);
            out.push(j.parent.map_or(local, |p| out[p] * local));
        }
        out
    }

    /// Skinning matrices.
    pub fn skin(&self, mesh: &Mesh) -> Vec<Mat4> {
        self.world(mesh).iter().zip(&mesh.joints).map(|(m, j)| *m * j.inverse_bind).collect()
    }
}
