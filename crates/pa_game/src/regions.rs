//! Light, air and horizon of each region.

use glam::{Vec2, Vec3};
use pa_render::{BackdropDesc, Environment, srgb};
use pa_sim::CharacterId;
use pa_world::RegionId;

fn cider() -> Environment {
    Environment {
        // Over the right shoulder, so the great apple tree dapples the road ahead.
        sun_dir: Vec3::new(0.50, 0.70, 0.52),
        sun_color: Vec3::new(1.26, 1.03, 0.78),
        sky_zenith: srgb(0x2f6cc0),
        sky_horizon: srgb(0x9cc4e4),
        ambient_sky: Vec3::new(0.29, 0.335, 0.50),
        ambient_ground: Vec3::new(0.29, 0.225, 0.205),
        fog_color: srgb(0x93b0d2),
        fog_density: 0.0032,
        fog_falloff: 0.03,
        fog_base: 0.0,
        fog_start: 30.0,
        sun_glow: 0.35,
        wind: Vec2::new(0.8, -0.35),
        wind_strength: 1.0,
        cloud_amount: 1.0,
        clouds: vec![
            [std::f32::consts::PI - 0.13, 0.10, 0.30, 0.0],
            [std::f32::consts::PI + 0.52, 0.09, 0.26, 1.0],
            [std::f32::consts::PI - 0.62, 0.07, 0.22, 3.0],
            [-2.0, 0.12, 0.30, 4.0],
            [-1.0, 0.10, 0.34, 1.0],
            [0.0, 0.14, 0.36, 0.0],
            [0.9, 0.08, 0.30, 2.0],
            [1.7, 0.12, 0.32, 4.0],
            [2.35, 0.30, 0.20, 5.0],
            [-2.5, 0.34, 0.18, 5.0],
            [std::f32::consts::PI - 0.35, 0.05, 0.16, 5.0],
        ],
        saturation: 1.06,
        contrast: 1.06,
        warmth: 0.012,
        vignette: 0.22,
        layers: [
            (8, 0.42, Vec3::new(1.56, 1.22, 0.70)),
            (9, 0.36, Vec3::new(1.36, 1.06, 0.80)),
            (7, 0.33, Vec3::new(1.62, 1.47, 1.32)),
            (4, 0.24, Vec3::new(1.42, 1.32, 1.20)),
            (10, 0.42, Vec3::new(1.02, 0.96, 0.92)),
            (11, 0.40, Vec3::new(1.58, 1.26, 0.70)),
            (17, 0.50, Vec3::new(1.0, 1.05, 0.7)),
            (18, 0.25, Vec3::new(1.9, 1.95, 2.05)),
        ],
    }
}

/// Late golden afternoon: a low sun from the west, long shadows, rose-gold haze over a dusty sky.
fn bellweather() -> Environment {
    Environment {
        sun_dir: Vec3::new(-0.55, 0.20, -0.80).normalize(),
        sun_color: Vec3::new(1.35, 0.86, 0.52),
        sky_zenith: srgb(0x2b3f86),
        sky_horizon: srgb(0xf2a47a),
        ambient_sky: Vec3::new(0.34, 0.36, 0.55),
        ambient_ground: Vec3::new(0.30, 0.22, 0.20),
        fog_color: srgb(0xc58a8c),
        fog_density: 0.0045,
        fog_falloff: 0.04,
        fog_start: 24.0,
        sun_glow: 0.9,
        cloud_amount: 0.8,
        clouds: vec![
            [std::f32::consts::PI - 0.20, 0.09, 0.28, 0.0],
            [std::f32::consts::PI + 0.40, 0.08, 0.24, 1.0],
            [-1.2, 0.10, 0.30, 4.0],
            [0.2, 0.12, 0.34, 0.0],
            [2.6, 0.07, 0.20, 5.0],
        ],
        saturation: 1.10,
        contrast: 1.10,
        warmth: 0.04,
        vignette: 0.30,
        layers: [
            (8, 0.42, Vec3::new(1.62, 1.16, 0.74)),
            (9, 0.36, Vec3::new(1.42, 1.02, 0.78)),
            (7, 0.33, Vec3::new(1.30, 1.22, 1.22)),
            (4, 0.24, Vec3::new(1.46, 1.24, 1.10)),
            (10, 0.42, Vec3::new(1.08, 0.92, 0.90)),
            (11, 0.40, Vec3::new(1.62, 1.18, 0.72)),
            (17, 0.50, Vec3::new(1.02, 1.00, 0.72)),
            (18, 0.25, Vec3::new(1.9, 1.9, 2.0)),
        ],
        ..cider()
    }
}

/// Low golden sun through the crowns, amber sky between them, and a green-gold haze that starts nearer than Cider Hill's.
fn amberwood() -> Environment {
    Environment {
        sun_dir: Vec3::new(0.55, 0.48, 0.68),
        sun_color: Vec3::new(1.30, 1.00, 0.66),
        sky_zenith: srgb(0x3c76a0),
        sky_horizon: srgb(0xe6c77e),
        ambient_sky: Vec3::new(0.27, 0.27, 0.33),
        ambient_ground: Vec3::new(0.25, 0.17, 0.18),
        fog_color: srgb(0xc98f4e),
        fog_density: 0.0072,
        fog_falloff: 0.035,
        fog_base: 0.0,
        fog_start: 18.0,
        sun_glow: 0.9,
        wind: Vec2::new(0.5, -0.25),
        wind_strength: 0.8,
        cloud_amount: 0.6,
        saturation: 1.02,
        contrast: 1.05,
        warmth: 0.03,
        vignette: 0.3,
        layers: [
            (8, 0.42, Vec3::new(1.10, 1.12, 0.74)),
            (9, 0.36, Vec3::new(1.20, 1.00, 0.78)),
            (7, 0.33, Vec3::new(1.30, 1.20, 1.00)),
            (4, 0.24, Vec3::new(1.10, 1.10, 1.00)),
            (10, 0.42, Vec3::new(1.50, 1.10, 0.55)),
            (11, 0.40, Vec3::new(1.20, 1.10, 0.70)),
            (17, 0.50, Vec3::new(0.90, 1.10, 0.60)),
            (18, 0.25, Vec3::new(1.90, 1.95, 2.05)),
        ],
        clouds: vec![
            [std::f32::consts::PI - 0.35, 0.05, 0.16, 5.0],
            [-2.5, 0.34, 0.18, 5.0],
            [0.9, 0.08, 0.30, 2.0],
            [2.35, 0.30, 0.20, 5.0],
        ],
    }
}

/// A clear, cold morning above a sea of cloud: deep blue zenith, a low honey sun and blue shadows, mist that thickens
/// toward the cloud tops and thins up on the ledges.
fn abbey() -> Environment {
    Environment {
        sun_dir: Vec3::new(-0.42, 0.62, 0.62),
        sun_color: Vec3::new(1.40, 1.22, 0.96),
        sky_zenith: srgb(0x1d4a9c),
        sky_horizon: srgb(0xc9dcec),
        ambient_sky: Vec3::new(0.24, 0.31, 0.52),
        ambient_ground: Vec3::new(0.27, 0.28, 0.34),
        fog_color: srgb(0xc3d6ea),
        fog_density: 0.0042,
        fog_falloff: 0.08,
        fog_base: -6.0,
        fog_start: 28.0,
        sun_glow: 0.22,
        wind: Vec2::new(1.3, -0.6),
        wind_strength: 1.6,
        cloud_amount: 0.55,
        clouds: vec![
            [std::f32::consts::PI - 0.20, 0.08, 0.34, 0.0],
            [-1.1, 0.06, 0.30, 2.0],
            [0.4, 0.09, 0.36, 4.0],
            [2.6, 0.07, 0.28, 5.0],
        ],
        saturation: 1.02,
        contrast: 1.04,
        warmth: 0.0,
        vignette: 0.18,
        layers: [
            (8, 0.42, Vec3::new(1.22, 1.26, 1.04)),
            (9, 0.34, Vec3::new(1.30, 1.12, 0.84)),
            (7, 0.33, Vec3::new(1.45, 1.32, 1.12)),
            (4, 0.24, Vec3::new(1.24, 1.16, 1.02)),
            (10, 0.42, Vec3::new(1.45, 0.95, 0.60)),
            (11, 0.40, Vec3::new(1.30, 1.24, 1.14)),
            (17, 0.50, Vec3::new(0.86, 1.08, 0.86)),
            (18, 0.25, Vec3::new(1.55, 1.62, 1.78)),
        ],
    }
}

fn last_orchard() -> Environment {
    Environment {
        // Low golden sun, kept below Cider Hill's strength so that sunlit wheat stays golden; violet-blue shadow and a
        // dim gold haze at the horizon.
        sun_dir: Vec3::new(-0.62, 0.36, 0.45),
        sun_color: Vec3::new(1.06, 0.84, 0.62),
        sky_zenith: srgb(0x3b4aa0),
        sky_horizon: srgb(0xd8b27e),
        ambient_sky: Vec3::new(0.28, 0.29, 0.50),
        ambient_ground: Vec3::new(0.29, 0.22, 0.27),
        fog_color: srgb(0xc7a37f),
        fog_density: 0.0042,
        fog_falloff: 0.035,
        fog_start: 40.0,
        sun_glow: 0.4,
        wind: Vec2::new(-0.6, 0.4),
        wind_strength: 1.5,
        cloud_amount: 0.7,
        clouds: vec![
            [std::f32::consts::PI - 0.4, 0.10, 0.30, 0.0],
            [-1.2, 0.12, 0.30, 1.0],
            [0.8, 0.09, 0.25, 2.0],
        ],
        saturation: 1.04,
        contrast: 1.04,
        warmth: 0.03,
        vignette: 0.2,
        layers: [
            (8, 0.42, Vec3::new(1.42, 1.14, 0.62)),
            (9, 0.36, Vec3::new(1.3, 1.02, 0.7)),
            (7, 0.33, Vec3::new(1.35, 1.28, 1.3)),
            (4, 0.24, Vec3::new(1.3, 1.25, 1.2)),
            (10, 0.42, Vec3::new(1.0, 0.92, 0.9)),
            (11, 0.40, Vec3::new(1.42, 1.1, 0.62)),
            (17, 0.50, Vec3::new(0.9, 1.0, 0.8)),
            (18, 0.25, Vec3::new(1.8, 1.9, 2.2)),
        ],
        ..cider()
    }
}

pub fn environment(region: RegionId) -> Environment {
    match region {
        RegionId::CiderHill => cider(),
        RegionId::Bellweather => bellweather(),
        RegionId::Amberwood => amberwood(),
        RegionId::HighAbbey => abbey(),
        RegionId::LastOrchard => last_orchard(),
    }
}

/// The light while a finisher lasts: `out` is `clear` turned by `k` (0 to 1) towards the mood of its character.
pub fn mood(clear: &Environment, out: &mut Environment, hero: CharacterId, k: f32) {
    // Sun, sky at the zenith and the horizon, haze; then how far to go, and what the picture loses and gains.
    let (sun, zenith, horizon, fog, share, saturation, vignette) = match hero {
        // Night falls and the moon is the light.
        CharacterId::OrchardWitch => (
            Vec3::new(0.40, 0.54, 0.92),
            srgb(0x0b1436),
            srgb(0x38508a),
            srgb(0x3c5288),
            0.85,
            0.94,
            0.14,
        ),
        CharacterId::Reaper => (
            Vec3::new(0.62, 0.92, 0.86),
            srgb(0x1c4a56),
            srgb(0x7fb0a4),
            srgb(0x6f9c94),
            0.45,
            0.88,
            0.16,
        ),
        CharacterId::Huntsman => (
            Vec3::new(0.86, 1.08, 0.74),
            srgb(0x1f5a58),
            srgb(0xb8d49a),
            srgb(0x8fb088),
            0.40,
            1.04,
            0.10,
        ),
        CharacterId::Scarecrow => (
            Vec3::new(0.66, 0.48, 0.80),
            srgb(0x2a1a44),
            srgb(0x7a4f86),
            srgb(0x5f4470),
            0.65,
            0.92,
            0.18,
        ),
    };
    let t = k.clamp(0.0, 1.0) * share;
    out.sun_color = clear.sun_color.lerp(sun, t);
    out.sky_zenith = clear.sky_zenith.lerp(zenith, t);
    out.sky_horizon = clear.sky_horizon.lerp(horizon, t);
    out.fog_color = clear.fog_color.lerp(fog, t);
    out.ambient_sky = clear.ambient_sky.lerp(sun * 0.34, t * 0.6);
    out.ambient_ground = clear.ambient_ground.lerp(sun * 0.22, t * 0.6);
    out.sun_glow = clear.sun_glow * (1.0 - 0.7 * t);
    out.saturation = clear.saturation + (saturation - 1.0) * k;
    out.vignette = clear.vignette + vignette * k;
}

pub fn horizon(region: RegionId, seed: u64) -> BackdropDesc {
    let mut d = BackdropDesc::mountains(seed as u32);
    if region == RegionId::HighAbbey {
        // Snowy peaks standing out of the cloud sea and fading into mist at their feet; the near ring of wooded hills is
        // pushed out and sunk so that no wall of hill closes the view from the ledges.
        let peaks = [
            (
                2600.0,
                700.0,
                1150.0,
                -300.0,
                11.0,
                Vec3::new(0.92, 0.96, 1.12),
                0.95,
            ),
            (
                1500.0,
                520.0,
                620.0,
                -250.0,
                10.0,
                Vec3::new(0.82, 0.90, 1.08),
                0.55,
            ),
            (
                900.0,
                380.0,
                300.0,
                -170.0,
                12.0,
                Vec3::new(0.66, 0.76, 0.96),
                0.5,
            ),
            (
                420.0,
                500.0,
                260.0,
                -230.0,
                10.0,
                Vec3::new(0.54, 0.62, 0.80),
                0.45,
            ),
        ];
        for (r, (distance, depth, height, base, cells, color, far)) in
            d.ranges.iter_mut().zip(peaks)
        {
            (
                r.distance, r.depth, r.height, r.base, r.cells, r.color, r.far,
            ) = (distance, depth, height, base, cells, color, far);
        }
    }
    d
}
