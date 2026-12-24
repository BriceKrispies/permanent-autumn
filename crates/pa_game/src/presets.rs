//! The named quality settings of the settings page.

use pa_render::Quality;

/// Name, draw distance, vegetation, shadows, render scale.
const PRESETS: [(&str, f32, f32, u32, f32); 3] = [
    ("Low", 0.6, 0.35, 1, 0.75),
    ("Medium", 0.8, 0.7, 1, 1.0),
    ("High", 1.0, 1.0, 2, 1.0),
];

pub const NAMES: [&str; 4] = ["Low", "Medium", "High", "Custom"];

/// Which preset the quality matches; 3 when none does.
pub fn which(q: &Quality) -> usize {
    PRESETS
        .iter()
        .position(|x| x.2 == q.vegetation && x.3 == q.shadows && x.4 == q.render_scale)
        .unwrap_or(3)
}

/// `base` with the preset `at` (0 to 2) applied.
pub fn apply(base: &Quality, at: usize) -> Quality {
    let k = PRESETS[at.min(2)];
    Quality {
        draw_distance: k.1,
        vegetation: k.2,
        shadows: k.3,
        render_scale: k.4,
        msaa: if at == 0 { 1 } else { 4 },
        ambient_occlusion: at > 0,
        particles: if at == 0 { 0.5 } else { 1.0 },
        texture_half: at == 0,
        ..base.clone()
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Preset by name, as typed on a command line.
pub fn named(name: &str) -> Option<usize> {
    PRESETS.iter().position(|p| p.0.eq_ignore_ascii_case(name))
}
