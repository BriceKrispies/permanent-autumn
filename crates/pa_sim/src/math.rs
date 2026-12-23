//! Direction conventions and small geometry helpers shared by every system.

use glam::Vec3;

use crate::{DT, TICK_HZ};

/// Whole ticks in a duration, never less than one so that no phase can be skipped.
pub fn ticks(seconds: f32) -> u32 {
    ((seconds * TICK_HZ as f32).round() as u32).max(1)
}

/// Horizontal facing for a yaw: 0 looks along -Z and positive yaw turns left.
pub fn forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

pub fn right(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, -yaw.sin())
}

pub fn aim_dir(yaw: f32, pitch: f32) -> Vec3 {
    forward(yaw) * pitch.cos() + Vec3::Y * pitch.sin()
}

pub fn yaw_of(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z)
}

pub fn pitch_of(dir: Vec3) -> f32 {
    dir.y.atan2(flat(dir).length())
}

pub fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

pub fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    flat(a - b).length()
}

pub fn rotate_y(v: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}

/// Move `from` toward `to` by at most `max_step`.
pub fn approach(from: Vec3, to: Vec3, max_step: f32) -> Vec3 {
    let d = to - from;
    let len = d.length();
    if len <= max_step {
        to
    } else {
        from + d * (max_step / len)
    }
}

/// Signed shortest turn from `a` to `b`.
pub fn angle_delta(a: f32, b: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (b - a + PI).rem_euclid(TAU) - PI
}

pub fn turn_toward(yaw: f32, target: f32, rate: f32) -> f32 {
    yaw + angle_delta(yaw, target).clamp(-rate * DT, rate * DT)
}

/// Launch velocity that lands on `to` after `seconds` under `gravity`.
pub fn ballistic(from: Vec3, to: Vec3, seconds: f32, gravity: f32) -> Vec3 {
    let d = to - from;
    Vec3::new(
        d.x / seconds,
        d.y / seconds + 0.5 * gravity * seconds,
        d.z / seconds,
    )
}

/// Squared distance between segment `p..p+d` and the upright segment from `base` up by `height`, with the
/// parameter along the first segment where they are closest.
pub fn segment_to_upright(p: Vec3, d: Vec3, base: Vec3, height: f32) -> (f32, f32) {
    let e = Vec3::Y * height;
    let r = p - base;
    let (a, ee) = (d.length_squared(), height * height);
    let f = e.dot(r);
    let (s, t);
    if a < 1e-9 {
        s = 0.0;
        t = if ee > 1e-9 {
            (f / ee).clamp(0.0, 1.0)
        } else {
            0.0
        };
    } else {
        let c = d.dot(r);
        if ee < 1e-9 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d.dot(e);
            let denom = a * ee - b * b;
            let s0 = if denom > 1e-9 {
                ((b * f - c * ee) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let t0 = (b * s0 + f) / ee;
            if t0 < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t0 > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            } else {
                t = t0;
                s = s0;
            }
        }
    }
    ((p + d * s - (base + e * t)).length_squared(), s)
}
