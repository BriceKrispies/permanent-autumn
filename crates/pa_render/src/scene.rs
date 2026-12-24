//! Plain data handed to the renderer.

use glam::{Mat4, Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Vertical field of view in radians.
    pub fov: f32,
    /// Field of view of the first-person layer.
    pub fp_fov: f32,
}

impl Camera {
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(-sy * cp, sp, -cy * cp)
    }

    /// Camera-to-world transform.
    pub fn transform(&self) -> Mat4 {
        Mat4::from_translation(self.eye)
            * Mat4::from_rotation_y(self.yaw)
            * Mat4::from_rotation_x(self.pitch)
            * Mat4::from_rotation_z(self.roll)
    }

    pub fn view(&self) -> Mat4 {
        self.transform().inverse()
    }
}

/// A moving or animated model drawn this frame.
#[derive(Clone, Debug)]
pub struct Dynamic {
    pub mesh: usize,
    pub transform: Mat4,
    pub tint: Vec3,
    /// 0 solid to 1 gone.
    pub dissolve: f32,
    /// White-out on being hit, 0 to 1.
    pub flash: f32,
    pub first_person: bool,
    /// A light rim along the silhouette, for outlines that read clearly.
    pub rim: bool,
    pub shadow: bool,
    /// Skinning matrices, empty for rigid models.
    pub joints: Vec<Mat4>,
}

impl Dynamic {
    pub fn new(mesh: usize, transform: Mat4) -> Self {
        Dynamic { mesh, transform, tint: Vec3::ONE, dissolve: 0.0, flash: 0.0, first_person: false, rim: false, shadow: true, joints: vec![] }
    }
}

/// Discriminants match the switch in `particles.wgsl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ParticleKind {
    Glow = 0,
    MapleLeaf = 1,
    Streak = 2,
    Puff = 3,
    Spark = 4,
    GroundRing = 5,
    Petal = 6,
    Beam = 7,
    GroundZone = 8,
    OvalLeaf = 9,
    /// A full moon with its halo, facing the camera.
    Moon = 10,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Particle {
    pub position: [f32; 3],
    pub size: f32,
    /// Full-length stretch vector for streaks and beams; zero for camera-facing sprites.
    pub axis: [f32; 3],
    pub rotation: f32,
    pub color: [f32; 4],
    pub kind: f32,
    pub additive: f32,
    pub age: f32,
    pub seed: f32,
}

impl Particle {
    pub fn sprite(kind: ParticleKind, p: Vec3, size: f32, color: [f32; 4], additive: f32) -> Self {
        Particle { position: p.into(), size, axis: [0.0; 3], rotation: 0.0, color, kind: kind as u8 as f32, additive, age: 0.0, seed: 0.0 }
    }

    pub fn beam(kind: ParticleKind, a: Vec3, b: Vec3, width: f32, color: [f32; 4], additive: f32) -> Self {
        Particle { axis: (b - a).into(), ..Self::sprite(kind, (a + b) * 0.5, width, color, additive) }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub position: Vec3,
    pub radius: f32,
    pub color: Vec3,
}

/// Light, air and colour treatment of a region. Colours are linear.
#[derive(Clone, Debug)]
pub struct Environment {
    /// Direction towards the sun.
    pub sun_dir: Vec3,
    pub sun_color: Vec3,
    pub sky_zenith: Vec3,
    pub sky_horizon: Vec3,
    pub ambient_sky: Vec3,
    pub ambient_ground: Vec3,
    pub fog_color: Vec3,
    pub fog_density: f32,
    pub fog_falloff: f32,
    pub fog_base: f32,
    pub fog_start: f32,
    pub sun_glow: f32,
    pub wind: Vec2,
    pub wind_strength: f32,
    pub cloud_amount: f32,
    /// (azimuth, elevation, half width, texture layer)
    pub clouds: Vec<[f32; 4]>,
    pub saturation: f32,
    pub contrast: f32,
    pub warmth: f32,
    pub vignette: f32,
    /// Terrain splat layers: detail texture, repeats per metre, tint.
    pub layers: [(u32, f32, Vec3); 8],
}

pub fn srgb(hex: u32) -> Vec3 {
    let c = Vec3::new((hex >> 16 & 255) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32) / 255.0;
    Vec3::new(c.x.powf(2.2), c.y.powf(2.2), c.z.powf(2.2))
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Quality {
    /// 0 off, 1 one-kilopixel maps, 2 full.
    pub shadows: u32,
    /// Fraction of grass, flowers and leaves kept.
    pub vegetation: f32,
    pub ambient_occlusion: bool,
    pub particles: f32,
    pub msaa: u32,
    pub draw_distance: f32,
    /// Internal resolution relative to the output.
    pub render_scale: f32,
    pub texture_half: bool,
    pub ink: f32,
    pub bloom: bool,
}

impl Default for Quality {
    fn default() -> Self {
        Quality { shadows: 2, vegetation: 1.0, ambient_occlusion: true, particles: 1.0, msaa: 4, draw_distance: 1.0, render_scale: 1.0, texture_half: false, ink: 1.0, bloom: true }
    }
}

pub struct Scene<'a> {
    pub camera: Camera,
    pub time: f32,
    pub environment: &'a Environment,
    pub dynamics: &'a [Dynamic],
    pub particles: &'a [Particle],
    pub lights: &'a [PointLight],
    pub ui: &'a crate::ui::UiBatch,
    /// Red edge when the player has been hurt, 0 to 1.
    pub hurt: f32,
}
