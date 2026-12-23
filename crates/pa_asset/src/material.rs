//! The fixed material vocabulary shared by the Blender scripts and the shaders.

/// Shading model indices understood by `scene.wgsl`.
pub mod shading {
    pub const PAINT: u32 = 0;
    pub const FOLIAGE: u32 = 1;
    pub const GRASS: u32 = 2;
    pub const METAL: u32 = 3;
    pub const GLOSS: u32 = 4;
    pub const SKIN: u32 = 5;
    pub const CLOTH: u32 = 6;
    pub const GLOW: u32 = 7;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Solid,
    /// Alpha-tested, double-sided.
    Cutout,
}

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub name: &'static str,
    pub class: Class,
    pub shading: u32,
    /// Texture array layer: detail layers for solids, cutout layers for cutouts.
    pub layer: u32,
    /// Texture repeats per metre of UV.
    pub scale: f32,
    pub relief: f32,
    pub wind: f32,
    /// Strength of post-process contour lines on this material.
    pub ink: f32,
    pub emissive: f32,
}

const fn solid(name: &'static str, shading: u32, layer: u32, scale: f32, relief: f32) -> Material {
    Material { name, class: Class::Solid, shading, layer, scale, relief, wind: 0.0, ink: 1.0, emissive: 0.0 }
}

const fn cut(name: &'static str, shading: u32, layer: u32, wind: f32) -> Material {
    Material { name, class: Class::Cutout, shading, layer, scale: 1.0, relief: 0.0, wind, ink: 0.0, emissive: 0.0 }
}

use shading::*;

pub const MATERIALS: &[Material] = &[
    solid("canvas", PAINT, 0, 0.5, 0.3),
    solid("bark", PAINT, 1, 0.5, 1.0),
    solid("wood", PAINT, 2, 0.8, 0.8),
    solid("masonry", PAINT, 3, 0.28, 1.0),
    solid("rock", PAINT, 4, 0.35, 0.8),
    solid("plaster", PAINT, 5, 0.4, 0.5),
    solid("shingles", PAINT, 6, 0.32, 1.0),
    solid("cobble", PAINT, 7, 0.3, 1.0),
    solid("cloth", CLOTH, 12, 1.2, 0.4),
    solid("leather", GLOSS, 13, 3.0, 0.6),
    solid("straw", PAINT, 14, 0.9, 0.9),
    solid("metal", METAL, 15, 1.4, 0.5),
    solid("brass", METAL, 15, 3.0, 0.4),
    solid("fruit", GLOSS, 16, 1.0, 0.2),
    solid("pumpkin", GLOSS, 16, 0.6, 0.3),
    solid("moss", PAINT, 17, 0.7, 0.9),
    solid("snow", PAINT, 18, 0.4, 0.4),
    solid("skin", SKIN, 19, 3.0, 0.15),
    solid("fineleather", GLOSS, 13, 6.0, 0.6),
    solid("finecloth", CLOTH, 12, 5.0, 0.4),
    solid("finebark", PAINT, 1, 2.6, 1.0),
    Material { ink: 0.0, ..solid("leafcore", FOLIAGE, 0, 0.7, 0.4) },
    Material { emissive: 3.0, ink: 0.4, ..solid("glow", GLOW, 0, 1.0, 0.0) },
    Material { emissive: 1.4, ink: 0.4, ..solid("ember", GLOW, 0, 1.0, 0.0) },
    cut("leaf_maple", FOLIAGE, 0, 1.0),
    cut("leaf_oval", FOLIAGE, 1, 1.0),
    cut("leaf_aspen", FOLIAGE, 2, 1.2),
    cut("grass_tuft", GRASS, 3, 1.0),
    cut("grass_wheat", GRASS, 4, 1.3),
    cut("grass_reeds", GRASS, 5, 1.0),
    cut("leaf_ivy", FOLIAGE, 6, 0.3),
    cut("grass_flowers", GRASS, 7, 0.8),
    cut("leaf_pine", FOLIAGE, 8, 0.25),
    cut("grass_fern", GRASS, 9, 0.6),
    Material { ink: 0.5, ..cut("straw_fringe", CLOTH, 10, 0.15) },
    Material { ink: 1.0, ..cut("rag", CLOTH, 11, 0.0) },
    cut("leaf_single", FOLIAGE, 12, 0.0),
];

pub fn index_of(name: &str) -> Option<usize> {
    MATERIALS.iter().position(|m| m.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_fit_a_byte() {
        assert!(MATERIALS.len() < 256);
        for (i, m) in MATERIALS.iter().enumerate() {
            assert_eq!(index_of(m.name), Some(i), "{}", m.name);
        }
    }
}
