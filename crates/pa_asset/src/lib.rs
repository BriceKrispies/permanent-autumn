//! Runtime meshes, skeletons and clips, loaded from the GLB files the Blender scripts write.

pub mod material;
#[cfg(not(target_arch = "wasm32"))]
mod load;
#[cfg(not(target_arch = "wasm32"))]
mod lod;
pub mod packed;
pub mod pose;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ops::Range;

/// Vertex tints above 1 are allowed; they are stored divided by this.
pub const TINT_RANGE: f32 = 1.6;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    /// Signed-normalised xyz; the fourth byte is the material index.
    pub normal_material: [u8; 4],
    pub uv: [f32; 2],
    /// Tint / `TINT_RANGE`, then baked occlusion.
    pub color: [u8; 4],
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}

/// Index ranges of one level of detail.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lod {
    pub solid: Range<u32>,
    pub cutout: Range<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub translation: Vec3,
    pub inverse_bind: Mat4,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Track {
    pub joint: usize,
    pub times: Vec<f32>,
    pub rotations: Vec<Quat>,
    pub translations: Vec<Vec3>,
    pub scales: Vec<Vec3>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clip {
    pub name: String,
    pub duration: f32,
    pub looping: bool,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub name: String,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub lods: Vec<Lod>,
    pub min: Vec3,
    pub max: Vec3,
    pub center: Vec3,
    pub radius: f32,
    pub joints: Vec<Joint>,
    pub clips: Vec<Clip>,
}

impl Mesh {
    pub fn clip(&self, name: &str) -> Option<&Clip> {
        self.clips.iter().find(|c| c.name == name)
    }

    pub fn joint(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|j| j.name == name)
    }
}

/// All models by name, in a stable order.
#[derive(Default)]
pub struct Library {
    pub meshes: Vec<Mesh>,
    index: BTreeMap<String, usize>,
}

impl Library {
    /// Reads the prepared `models.bin` where there is one, else every GLB file in `dir`.
    pub fn load_dir(dir: &std::path::Path) -> anyhow::Result<Library> {
        let prepared = dir.with_extension("bin");
        let meshes = if pa_files::exists(&prepared) {
            packed::read(&pa_files::read(&prepared)?)?
        } else {
            read_glbs(dir)?
        };
        let index = meshes.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect();
        Ok(Library { meshes, index })
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    pub fn get(&self, name: &str) -> Option<&Mesh> {
        self.find(name).map(|i| &self.meshes[i])
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_glbs(dir: &std::path::Path) -> anyhow::Result<Vec<Mesh>> {
    use rayon::prelude::*;
    pa_files::list(dir, "glb")?.par_iter().map(|p| load::load_glb(p)).collect()
}

#[cfg(target_arch = "wasm32")]
fn read_glbs(_: &std::path::Path) -> anyhow::Result<Vec<Mesh>> {
    anyhow::bail!("the data pack holds no models")
}
