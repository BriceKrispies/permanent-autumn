//! Navigation grid: one standing height per half-metre-scale cell, blocked by slopes, water and solids.

use crate::{Collider, Level, NavGrid};
use glam::{Vec2, Vec3};

const CELL: f32 = 1.0;
/// Clearance kept from solids so that wide enemies do not scrape along walls.
const CLEAR: f32 = 0.45;
const STEP: f32 = 0.55;
const WADE: f32 = 0.75;
/// Height between neighbouring cell centres that a walkable slope can reach.
const CLIMB: f32 = 1.05;
/// What the player's body steps over; the same as `PLAYER_STEP` in the simulation.
const BODY_STEP: f32 = 0.45;

/// Height of a ramp's top under `p`, when `p` is over it.
pub fn ramp_top(a: Vec3, b: Vec3, half_width: f32, p: Vec2) -> Option<f32> {
    let (a2, b2) = (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z));
    let d = b2 - a2;
    let len = d.length().max(1e-4);
    let u = d / len;
    let t = (p - a2).dot(u);
    let s = (p - a2).dot(u.perp()).abs();
    (t >= -0.05 && t <= len + 0.05 && s <= half_width).then(|| a.y + (b.y - a.y) * (t / len).clamp(0.0, 1.0))
}

/// Horizontal gap between a point and a solid; negative inside.
pub fn gap(c: &Collider, p: Vec2) -> f32 {
    match *c {
        Collider::Cylinder { base, radius, .. } => p.distance(Vec2::new(base.x, base.z)) - radius,
        Collider::Box { center, half, yaw } => {
            let d = p - Vec2::new(center.x, center.z);
            let (s, k) = yaw.sin_cos();
            let l = Vec2::new(d.x * k - d.y * s, d.x * s + d.y * k).abs() - Vec2::new(half.x, half.z);
            l.max(Vec2::ZERO).length() + l.x.max(l.y).min(0.0)
        }
        Collider::Ramp { .. } => f32::MAX,
    }
}

fn span(c: &Collider) -> (f32, f32) {
    match *c {
        Collider::Cylinder { base, height, .. } => (base.y, base.y + height),
        Collider::Box { center, half, .. } => (center.y - half.y, center.y + half.y),
        Collider::Ramp { a, b, thickness, .. } => (a.y.min(b.y) - thickness, a.y.max(b.y)),
    }
}

fn reach(c: &Collider) -> (Vec2, f32) {
    match *c {
        Collider::Cylinder { base, radius, .. } => (Vec2::new(base.x, base.z), radius),
        Collider::Box { center, half, .. } => (Vec2::new(center.x, center.z), half.x.hypot(half.z)),
        Collider::Ramp { a, b, half_width, .. } => (Vec2::new(a.x + b.x, a.z + b.z) * 0.5, Vec2::new(a.x - b.x, a.z - b.z).length() * 0.5 + half_width),
    }
}

pub fn build(level: &Level) -> NavGrid {
    let g = &level.ground;
    let (w, d) = ((g.size().x / CELL) as u32, (g.size().y / CELL) as u32);
    let n = (w * d) as usize;
    let mut nav = NavGrid { origin: g.origin, cell: CELL, width: w, depth: d, cost: vec![1; n], floor: vec![0.0; n] };
    let center = |i: u32, j: u32| g.origin + (Vec2::new(i as f32, j as f32) + 0.5) * CELL;
    let mut decked = vec![false; n];
    for j in 0..d {
        for i in 0..w {
            let p = center(i, j);
            nav.floor[(j * w + i) as usize] = g.height(p.x, p.y);
        }
    }
    let around = |c: &Collider| {
        let (p, r) = reach(c);
        let lo = ((p - g.origin - r - 1.0) / CELL).max(Vec2::ZERO);
        let hi = ((p - g.origin + r + 1.0) / CELL).max(Vec2::ZERO);
        let (x1, y1) = ((hi.x as u32).min(w - 1), (hi.y as u32).min(d - 1));
        (lo.y as u32..=y1).flat_map(move |j| (lo.x as u32..=x1).map(move |i| (i, j)))
    };
    for c in &level.colliders {
        let Collider::Ramp { a, b, half_width, .. } = *c else { continue };
        for (i, j) in around(c) {
            let k = (j * w + i) as usize;
            if let Some(y) = ramp_top(a, b, half_width, center(i, j)) {
                if y > nav.floor[k] - 0.3 {
                    nav.floor[k] = nav.floor[k].max(y);
                    decked[k] = true;
                }
            }
        }
    }
    for j in 0..d {
        for i in 0..w {
            let k = (j * w + i) as usize;
            let p = center(i, j);
            if decked[k] {
                continue;
            }
            let steep = g.normal(p.x, p.y).y < 0.72;
            let deep = level.water.iter().any(|b| p.x >= b.min.x && p.x <= b.max.x && p.y >= b.min.y && p.y <= b.max.y && nav.floor[k] < b.level - WADE);
            let edge = i < 2 || j < 2 || i + 2 >= w || j + 2 >= d;
            if steep || deep || edge {
                nav.cost[k] = 0;
            }
        }
    }
    block_lips(level, &decked, &mut nav);
    for c in &level.colliders {
        if matches!(c, Collider::Ramp { .. }) {
            continue;
        }
        let (lo, hi) = span(c);
        for (i, j) in around(c) {
            let k = (j * w + i) as usize;
            if hi > nav.floor[k] + STEP && lo < nav.floor[k] + 1.6 && gap(c, center(i, j)) < CLEAR {
                nav.cost[k] = 0;
            }
        }
    }
    keep_reachable(&mut nav, level.player_start);
    nav
}

/// Closes both cells beside a lip that a body cannot step over, such as a ramp that ends below its landing.
fn block_lips(level: &Level, decked: &[bool], nav: &mut NavGrid) {
    const PARTS: usize = 5;
    let w = nav.width;
    let ramps: Vec<_> = level.colliders.iter().filter_map(|c| if let Collider::Ramp { a, b, half_width, .. } = *c { Some((a, b, half_width)) } else { None }).collect();
    let mut lips = Vec::new();
    for j in 0..nav.depth {
        for i in 0..w {
            let k = (j * w + i) as usize;
            for (a, b) in [(i + 1, j), (i, j + 1)] {
                let q = (b * w + a) as usize;
                if a >= w || b >= nav.depth || nav.cost[k] == 0 || nav.cost[q] == 0 || (nav.floor[k] - nav.floor[q]).abs() >= CLIMB {
                    continue;
                }
                let (from, to) = (nav.center(i, j), nav.center(a, b));
                let near = decked[k] || decked[q];
                let mut last = nav.floor[k];
                let lip = (1..=PARTS).any(|t| {
                    let p = from.lerp(to, t as f32 / PARTS as f32);
                    let mut y = level.ground.height(p.x, p.z);
                    if near {
                        y = ramps.iter().filter_map(|&(a, b, h)| ramp_top(a, b, h, Vec2::new(p.x, p.z))).filter(|r| (r - last).abs() < CLIMB).fold(y, f32::max);
                    }
                    let up = (y - last).abs();
                    last = y;
                    up > BODY_STEP
                });
                if lip {
                    lips.extend([k, q]);
                }
            }
        }
    }
    for k in lips {
        nav.cost[k] = 0;
    }
}

fn keep_reachable(nav: &mut NavGrid, start: Vec3) {
    let Some(s) = nearest_walkable(nav, start, 12.0).and_then(|p| nav.cell_of(p.x, p.z)) else {
        nav.cost.fill(0);
        return;
    };
    let w = nav.width;
    let mut seen = vec![false; nav.cost.len()];
    let mut stack = vec![s];
    seen[(s.1 * w + s.0) as usize] = true;
    while let Some((i, j)) = stack.pop() {
        let k = (j * w + i) as usize;
        for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (a, b) = (i as i32 + di, j as i32 + dj);
            if a < 0 || b < 0 || a >= w as i32 || b >= nav.depth as i32 {
                continue;
            }
            let q = (b as u32 * w + a as u32) as usize;
            if !seen[q] && nav.cost[q] > 0 && (nav.floor[q] - nav.floor[k]).abs() < CLIMB {
                seen[q] = true;
                stack.push((a as u32, b as u32));
            }
        }
    }
    for (c, s) in nav.cost.iter_mut().zip(&seen) {
        if !s {
            *c = 0;
        }
    }
}

/// Closest walkable cell centre within `radius`.
pub fn nearest_walkable(nav: &NavGrid, p: Vec3, radius: f32) -> Option<Vec3> {
    let r = (radius / nav.cell) as i32;
    let c = ((Vec2::new(p.x, p.z) - nav.origin) / nav.cell).floor();
    let mut best: Option<(f32, Vec3)> = None;
    for dj in -r..=r {
        for di in -r..=r {
            let (i, j) = (c.x as i32 + di, c.y as i32 + dj);
            if i < 0 || j < 0 || i >= nav.width as i32 || j >= nav.depth as i32 || nav.cost[(j as u32 * nav.width + i as u32) as usize] == 0 {
                continue;
            }
            let q = nav.center(i as u32, j as u32);
            let d = Vec2::new(q.x - p.x, q.z - p.z).length();
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, q));
            }
        }
    }
    best.map(|b| b.1)
}
