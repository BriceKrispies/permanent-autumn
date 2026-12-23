//! The Amberwood: colossal twisting trees under an amber canopy, giant mushrooms and moss-covered ruins.
//!
//! Layout 0 is a ring road round a pond with a root bridge across it. Layout 1 joins three glades by ravines
//! and crosses a gully on a root causeway. Layout 2 spirals up a mound to the crown of the hollow giant.

use crate::builder::*;
use crate::noise::fbm;
use crate::*;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const HALF: f32 = 150.0;
/// Radius of the boss glade; its ring of stones stands just outside it.
const ARENA_R: f32 = 24.0;
/// Where the three shrines sit along the spiral of layout 2.
const SHRINE_T: [f32; 3] = [0.3, 0.6, 0.9];
/// Most colossal trees within reach of the routes; each one costs shadow time.
const GIANTS: usize = 190;

struct Plan {
    start: [f32; 2],
    giant: [f32; 2],
    /// Routes in map coordinates; a loop repeats its first point.
    routes: &'static [&'static [[f32; 2]]],
    /// Routes cut as ravines: sunk, with banks.
    ravines: &'static [&'static [[f32; 2]]],
    glades: &'static [[f32; 2]],
    /// Ponds: centre, radius, depth.
    ponds: &'static [([f32; 2], f32, f32)],
    /// Dips under a walk.
    gullies: &'static [[f32; 2]],
    /// Elevated walks: centre, asset, yaw, half-length along the local X axis.
    walks: &'static [([f32; 2], &'static str, f32, f32)],
    mound: bool,
    fights: &'static [[f32; 2]],
    shrines: [([f32; 2], &'static str, &'static str); 3],
    arena: [f32; 2],
    exit: [f32; 2],
    merchant: [f32; 2],
    secret: [f32; 2],
    ruins: &'static [(&'static str, [f32; 2], f32)],
    /// Distances ahead of the start at which a pair of giants frames the path to the Hollow Giant.
    flank: &'static [f32],
    /// Sunken courts of the lost place: centre and yaw of the colonnade axis.
    courts: &'static [([f32; 2], f32)],
}

const PLANS: [Plan; 3] = [
    Plan {
        start: [0.0, -44.0],
        giant: [0.0, 44.0],
        routes: &[
            &[[24.0, 0.0], [17.0, 17.0], [0.0, 24.0], [-17.0, 17.0], [-24.0, 0.0], [-17.0, -17.0], [0.0, -24.0], [17.0, -17.0], [24.0, 0.0]],
            &[[0.0, -44.0], [0.0, -34.0], [0.0, -24.0]],
            &[[0.0, 24.0], [0.0, 34.0], [0.0, 40.0]],
            &[[-24.0, 0.0], [-32.0, 0.0], [-40.0, 0.0]],
            &[[24.0, 0.0], [34.0, 0.0], [46.0, 0.0]],
        ],
        ravines: &[],
        glades: &[],
        ponds: &[([0.0, 0.0], 15.0, 1.6)],
        gullies: &[],
        walks: &[([0.0, 0.0], "aw_root_bridge", FRAC_PI_2, 20.0)],
        mound: false,
        fights: &[[24.0, 0.0], [17.0, -17.0], [-17.0, -17.0], [-30.0, 0.0], [42.0, 0.0]],
        shrines: [
            ([21.0, 21.0], "Shrine of the Waking Root", "aw_shrine_root"),
            ([-21.0, 21.0], "Shrine of the Sporefall", "aw_shrine_stele"),
            ([21.0, -21.0], "Shrine of the Hollow Light", "aw_shrine_altar"),
        ],
        arena: [-62.0, 0.0],
        exit: [58.0, 0.0],
        merchant: [-26.0, -46.0],
        secret: [-54.0, -52.0],
        ruins: &[
            ("aw_column_fallen", [12.0, -52.0], -0.6),
            ("aw_ruin_wall", [11.0, -39.0], 0.4),
            ("aw_column", [-30.0, 22.0], 1.0),
            ("aw_ruin_wall", [30.0, 26.0], -0.8),
            ("aw_statue", [-38.0, -20.0], 0.6),
        ],
        flank: &[12.0, 78.0],
        courts: &[([-19.0, -32.0], PI)],
    },
    Plan {
        start: [0.0, -96.0],
        giant: [0.0, 0.0],
        routes: &[
            &[[0.0, -96.0], [0.0, -80.0], [0.0, -62.0]],
            &[[-10.0, -44.0], [-24.0, -30.0], [-34.0, -8.0], [-40.0, 14.0]],
            &[[10.0, -44.0], [24.0, -30.0], [34.0, -8.0], [40.0, 14.0]],
            &[[-34.0, 40.0], [-14.0, 48.0], [14.0, 48.0], [34.0, 40.0]],
            &[[-30.0, 26.0], [-14.0, 14.0], [0.0, 8.0], [14.0, 14.0], [30.0, 26.0]],
            &[[14.0, -50.0], [40.0, -58.0], [66.0, -62.0]],
            &[[-14.0, -50.0], [-40.0, -60.0], [-62.0, -70.0]],
        ],
        ravines: &[
            &[[-10.0, -44.0], [-24.0, -30.0], [-34.0, -8.0], [-40.0, 14.0]],
            &[[10.0, -44.0], [24.0, -30.0], [34.0, -8.0], [40.0, 14.0]],
            &[[-34.0, 40.0], [-14.0, 48.0], [14.0, 48.0], [34.0, 40.0]],
        ],
        glades: &[[-42.0, 30.0], [42.0, 30.0], [0.0, -48.0]],
        ponds: &[([-8.0, -22.0], 5.0, 0.8), ([8.0, -22.0], 5.0, 0.8)],
        gullies: &[[0.0, -80.0]],
        walks: &[([0.0, -80.0], "aw_causeway", FRAC_PI_2, 7.0)],
        mound: false,
        fights: &[[-30.0, -20.0], [30.0, -20.0], [0.0, 48.0], [-14.0, 14.0], [-40.0, -58.0]],
        shrines: [
            ([-42.0, 30.0], "Shrine of the Waking Root", "aw_shrine_root"),
            ([42.0, 30.0], "Shrine of the Sporefall", "aw_shrine_stele"),
            ([0.0, -48.0], "Shrine of the Hollow Light", "aw_shrine_altar"),
        ],
        arena: [88.0, -62.0],
        exit: [-72.0, -72.0],
        merchant: [-58.0, 24.0],
        secret: [66.0, 46.0],
        ruins: &[
            ("aw_arch", [0.0, 48.0], FRAC_PI_2),
            ("aw_column", [-54.0, 40.0], 0.2),
            ("aw_column", [54.0, 44.0], 1.1),
            ("aw_ruin_wall", [-20.0, -68.0], 0.5),
            ("aw_ruin_wall", [22.0, -70.0], -0.4),
            ("aw_statue", [30.0, -84.0], 2.2),
        ],
        flank: &[26.0],
        courts: &[([-20.0, -86.0], PI)],
    },
    Plan {
        start: [0.0, -34.0],
        giant: [0.0, 0.0],
        routes: &[
            &[
                [34.0, 0.0],
                [29.4, 17.0],
                [17.0, 29.4],
                [0.0, 34.0],
                [-17.0, 29.4],
                [-29.4, 17.0],
                [-34.0, 0.0],
                [-29.4, -17.0],
                [-17.0, -29.4],
                [0.0, -34.0],
                [17.0, -29.4],
                [29.4, -17.0],
                [34.0, 0.0],
            ],
            &[[0.0, -34.0], [0.0, -30.0], [0.0, -24.0]],
            &[[-34.0, 0.0], [-38.0, 0.0], [-42.0, 0.0]],
        ],
        ravines: &[],
        glades: &[],
        ponds: &[([-40.0, -30.0], 6.0, 1.0)],
        gullies: &[],
        walks: &[],
        mound: true,
        fights: &[[34.0, 0.0], [0.0, 34.0], [-24.0, 24.0], [-34.0, 0.0], [24.0, -24.0]],
        shrines: [
            ([0.0, 0.0], "Shrine of the Waking Root", "aw_shrine_root"),
            ([0.0, 0.0], "Shrine of the Sporefall", "aw_shrine_stele"),
            ([0.0, 0.0], "Shrine of the Hollow Light", "aw_shrine_altar"),
        ],
        arena: [-66.0, 0.0],
        exit: [6.0, 3.0],
        merchant: [-20.0, -44.0],
        secret: [58.0, 40.0],
        ruins: &[("aw_column", [24.0, 42.0], 0.4), ("aw_column", [-44.0, -24.0], 1.0), ("aw_arch", [-22.0, 42.0], 0.0), ("aw_ruin_wall", [40.0, -20.0], 1.2), ("aw_column_fallen", [-10.0, -56.0], 0.0)],
        flank: &[5.0],
        courts: &[([-42.0, 50.0], -2.26)],
    },
];

/// Distance from `p` to the segment `a`-`b`.
fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-4)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn v2(p: [f32; 2]) -> Vec2 {
    Vec2::from(p)
}

fn route_pts(p: &[[f32; 2]]) -> Vec<Vec2> {
    p.iter().map(|q| v2(*q)).collect()
}

/// A point on the spiral that climbs the mound round the giant; `t` runs from 0 at the foot to 1 at the crown.
fn spiral_at(giant: Vec2, t: f32) -> Vec2 {
    let a = -FRAC_PI_2 + t * 1.3 * TAU;
    giant + Vec2::new(a.cos(), a.sin()) * (24.0 - 16.0 * t)
}

fn spiral(giant: Vec2) -> Vec<Vec2> {
    (0..=14).map(|k| spiral_at(giant, k as f32 / 14.0)).collect()
}

/// Where shrine `i` stands: on the mound, just outside the spiral.
fn shrine_pos(plan: &Plan, i: usize) -> Vec2 {
    if plan.mound {
        let giant = v2(plan.giant);
        let q = spiral_at(giant, SHRINE_T[i]);
        q + (q - giant).normalize() * 3.0
    } else {
        v2(plan.shrines[i].0)
    }
}

/// Set the ground to `h` within `r`, blending out over `blend` metres.
fn flatten_to(b: &mut Builder, c: Vec2, h: f32, r: f32, blend: f32) {
    b.shape(|p, cur| cur + (h - cur) * (1.0 - smoothstep(r, r + blend, p.distance(c))));
}

fn flatten(b: &mut Builder, c: Vec2, r: f32, blend: f32) {
    let h = b.height(c.x, c.y);
    flatten_to(b, c, h, r, blend);
}

/// A sunken, level clearing.
fn glade(b: &mut Builder, c: Vec2, r: f32, sink: f32) {
    let h = b.height(c.x, c.y) - sink;
    flatten_to(b, c, h, r * 0.7, 8.0);
}

/// Sink the ground either side of a line, leaving a floor and banks no steeper than about 25 degrees.
fn ravine(b: &mut Builder, line: &[Vec2]) {
    let f = b.field(&curve(line, 1.0), 12.0);
    let g = &mut b.level.ground;
    for iz in 0..g.depth {
        for ix in 0..g.width {
            let i = g.index(ix, iz);
            let d = f.distance[i];
            if d < 12.0 {
                g.heights[i] -= 2.6 * (1.0 - smoothstep(3.0, 9.0, d));
            }
        }
    }
}

/// A basin of still water. Its bank stays above the water out to well past the water box, so no corner of the
/// box can lie over low ground and show as a flat sheet.
fn pond(b: &mut Builder, c: Vec2, r: f32, depth: f32) {
    let level = b.height(c.x, c.y) - 0.7;
    b.shape(|p, h| {
        let d = p.distance(c) / r;
        let bed = level - depth * (1.0 - d * d).max(0.0);
        let bank = h.max(level + 0.45);
        let inner = bed + (bank - bed) * smoothstep(0.85, 1.2, d);
        inner + (h - inner) * smoothstep(1.7, 2.3, d)
    });
    let ext = Vec2::splat(r * 1.1);
    b.level.water.push(WaterBody { min: c - ext, max: c + ext, level, flow: Vec2::ZERO });
}

/// Half length and half width of a sunken court, and how deep its floor lies below the land round it.
const COURT_U: f32 = 9.0;
const COURT_W: f32 = 6.5;
const COURT_SINK: f32 = 1.0;

fn court_axes(a: f32) -> (Vec2, Vec2) {
    (Vec2::new(a.cos(), -a.sin()), Vec2::new(a.sin(), a.cos()))
}

/// Sink a level rectangular floor into the land, banked on all sides.
fn sink_court(b: &mut Builder, c: Vec2, a: f32) {
    let (ex, ez) = court_axes(a);
    let floor = b.height(c.x, c.y) - COURT_SINK;
    b.shape(|p, h| {
        let q = p - c;
        let d = (q.dot(ex).abs() - COURT_U).max(q.dot(ez).abs() - COURT_W).max(0.0);
        floor + (h - floor) * smoothstep(0.0, 4.0, d)
    });
}

/// One lost place: stairs down into a sunken court, a broken colonnade in two rows, a toppled statue, overgrown side
/// walls and a far wall with an arch through it.
fn court(b: &mut Builder, c: Vec2, a: f32) {
    let (ex, ez) = court_axes(a);
    let at = |u: f32, w: f32| c + ex * u + ez * w;
    let floor = b.height(c.x, c.y);
    let s = at(-COURT_U - 1.8, 0.0);
    b.put_at("aw_stairs", Vec3::new(s.x, floor, s.y), a + PI, 1.0, Vec3::ONE);
    for row in [-1.0f32, 1.0] {
        for i in 0..6 {
            let p = at(-6.5 + 2.6 * i as f32, row * 3.6);
            let k = b.rng.f32();
            if k < 0.2 {
                let yaw = a + b.rng.range(-0.5, 0.5) + if b.rng.chance(0.5) { PI } else { 0.0 };
                b.put("aw_column_fallen", p.x, p.y, yaw, 0.8);
            } else if k < 0.9 {
                let sc = [1.0, 0.85, 0.7, 0.55][b.rng.below(4)];
                let yaw = b.rng.range(0.0, TAU);
                b.put("aw_column", p.x, p.y, yaw, sc);
            }
        }
    }
    let wall = a + FRAC_PI_2;
    let arch = at(COURT_U - 0.8, 0.0);
    b.put("aw_arch", arch.x, arch.y, wall, 1.0);
    for w in [-4.0f32, 4.0, -7.0, 7.0] {
        let p = at(COURT_U - 0.8, w);
        b.put("aw_ruin_wall", p.x, p.y, wall, 1.0);
    }
    for (u, w) in [(-4.0f32, 6.2f32), (-0.5, 6.2), (3.5, 6.2), (-4.0, -6.2), (3.0, -6.2), (6.5, -6.2)] {
        if b.rng.chance(0.75) {
            let p = at(u, w);
            b.put("aw_ruin_wall", p.x, p.y, a, 1.0);
        }
    }
    let st = at(2.5, -0.4);
    b.put("aw_statue", st.x, st.y, a + 0.35, 1.0);
    b.reserve(c, 12.5);
}

/// An elevated walk over its ends: the ends are levelled to one height and the model is set on it.
fn walk(b: &mut Builder, c: Vec2, asset: &str, yaw: f32, half: f32) {
    let dir = Vec2::new(yaw.cos(), -yaw.sin());
    let h = b.height(c.x - dir.x * half, c.y - dir.y * half);
    for e in [-1.0, 1.0] {
        flatten_to(b, c + dir * half * e, h, 4.0, 3.0);
    }
    b.put_at(asset, Vec3::new(c.x, h, c.y), yaw, 1.0, Vec3::ONE);
}

pub fn generate(seed: u64, layout: u32) -> Level {
    let plan = &PLANS[layout as usize % PLANS.len()];
    let mut b = Builder::new(RegionId::Amberwood, seed, layout, HALF);
    let s = b.seed;
    let giant = v2(plan.giant);
    let arena = v2(plan.arena);
    let climb = spiral(giant);

    // Rolling forest floor, rising at the edges so the view closes.
    b.shape(|p, _| {
        let edge = p.abs().max_element();
        let rim = smoothstep(HALF - 65.0, HALF - 2.0, edge + fbm(p.x * 0.03, p.y * 0.03, 2, s + 2) * 12.0) * 24.0;
        fbm(p.x * 0.02, p.y * 0.02, 3, s) * 2.2 + 0.4 + rim
    });
    if plan.mound {
        // A cone of slope 34 degrees, flat on top: walkable all round, climbed by the spiral.
        b.shape(|p, h| {
            let d = p.distance(giant);
            let target = 8.0 * ((22.0 - d) / 12.0).clamp(0.0, 1.0);
            h + (target - h) * (1.0 - smoothstep(20.0, 25.0, d))
        });
    }
    for c in plan.glades {
        glade(&mut b, v2(*c), 15.0, 2.5);
    }
    for r in plan.ravines {
        ravine(&mut b, &route_pts(r));
    }
    for c in plan.gullies {
        let c = v2(*c);
        b.shape(|p, h| h - 2.4 * (1.0 - smoothstep(3.5, 8.0, p.distance(c))));
    }
    for (c, r, d) in plan.ponds {
        pond(&mut b, v2(*c), *r, *d);
    }
    for (c, asset, yaw, half) in plan.walks {
        walk(&mut b, v2(*c), asset, *yaw, *half);
    }
    for (c, a) in plan.courts {
        sink_court(&mut b, v2(*c), *a);
    }
    flatten(&mut b, arena, 25.0, 6.0);
    flatten(&mut b, v2(plan.secret), 6.0, 4.0);
    for i in 0..3 {
        flatten(&mut b, shrine_pos(plan, i), 3.0, 3.0);
    }

    // Ground paint: mostly amber and rust leaf litter with dark earth and islands of moss; green stays an accent.
    b.paint_where(Surface::LeafLitter, |p, _| 0.62 + smoothstep(0.1, 0.5, fbm(p.x * 0.05, p.y * 0.05, 3, s + 21)) * 0.36);
    b.paint_where(Surface::Dirt, |p, _| smoothstep(0.52, 0.68, fbm(p.x * 0.07, p.y * 0.07, 3, s + 61)) * 0.8);
    b.paint_where(Surface::Moss, |p, _| smoothstep(0.58, 0.72, fbm(p.x * 0.06, p.y * 0.06, 2, s + 40)) * 0.9 + (1.0 - smoothstep(4.0, 12.0, p.distance(giant))) * 0.5);
    // The sacred clearing: packed earth and worn paving, mossy only outside its stones.
    b.paint_where(Surface::Dirt, |p, _| 1.0 - smoothstep(ARENA_R - 3.0, ARENA_R + 1.0, p.distance(arena)));
    b.paint_where(Surface::Cobble, |p, _| smoothstep(0.42, 0.55, fbm(p.x * 0.22, p.y * 0.22, 2, s + 90)) * (1.0 - smoothstep(ARENA_R - 8.0, ARENA_R - 2.0, p.distance(arena))) * 0.85);
    // Worn paving in rings round the middle, and a mosaic of fallen leaf inlaid between them.
    b.paint_where(Surface::Cobble, |p, _| {
        let d = p.distance(arena);
        let ring = [4.0f32, 10.0, 16.0, 21.0].iter().map(|r| 1.0 - smoothstep(0.9, 1.7, (d - r).abs())).fold(0.0f32, f32::max);
        let worn = smoothstep(0.25, 0.45, fbm(p.x * 0.3, p.y * 0.3, 2, s + 93));
        (ring * worn + (1.0 - smoothstep(2.0, 3.5, d))) * (1.0 - smoothstep(ARENA_R - 2.0, ARENA_R, d))
    });
    b.paint_where(Surface::LeafLitter, |p, _| {
        let q = p - arena;
        let d = q.length();
        let petal = smoothstep(0.55, 0.7, (6.0 * q.y.atan2(q.x)).cos() * (d * 0.45).sin());
        petal * smoothstep(5.0, 7.0, d) * (1.0 - smoothstep(ARENA_R - 6.0, ARENA_R - 3.0, d)) + smoothstep(ARENA_R - 4.0, ARENA_R - 1.0, d) * 0.9
    });
    b.paint_where(Surface::Moss, |p, _| smoothstep(ARENA_R + 1.0, ARENA_R + 3.0, p.distance(arena)) * (1.0 - smoothstep(ARENA_R + 3.0, ARENA_R + 9.0, p.distance(arena))) * 0.6);

    for (c, a) in plan.courts {
        let (c, a) = (v2(*c), *a);
        let (ex, ez) = court_axes(a);
        b.paint_where(Surface::Cobble, |p, _| {
            let q = p - c;
            0.85 * (1.0 - smoothstep(0.0, 1.5, (q.dot(ex).abs() - COURT_U + 0.5).max(q.dot(ez).abs() - COURT_W + 0.5)))
        });
        b.paint_where(Surface::Moss, |p, _| {
            let q = p - c;
            let inside = 1.0 - smoothstep(0.0, 3.0, (q.dot(ex).abs() - COURT_U).max(q.dot(ez).abs() - COURT_W));
            inside * smoothstep(0.35, 0.6, fbm(p.x * 0.2, p.y * 0.2, 2, s + 77)) * 0.8
        });
    }

    // Routes: packed earth, and root steps on the spiral.
    let mut fields = vec![];
    for r in plan.routes {
        fields.push(b.road(&route_pts(r), 1.8, Surface::Dirt, 2.2));
    }
    if plan.mound {
        fields.push(b.road(&climb, 2.0, Surface::Rock, 2.0));
    }
    let (w, d) = (b.level.ground.width, b.level.ground.depth);
    let route: Vec<f32> = (0..(w * d) as usize).map(|i| fields.iter().map(|f| f.distance[i]).fold(f32::MAX, f32::min)).collect();
    let cell = move |p: Vec2| {
        let q = (p + HALF).clamp(Vec2::ZERO, Vec2::new(w as f32 - 1.0, d as f32 - 1.0));
        (q.y as u32 * w + q.x as u32) as usize
    };

    // Landmark, ruins and the three shrines.
    b.put("aw_tree_hollow", giant.x, giant.y, PI, 1.0);
    b.landmark("The Hollow Giant", "tree", giant.x, giant.y);
    b.reserve(giant, 4.0);
    // Two giants stand either side of the path and frame the lit opening of the Hollow Giant at its end.
    let start = v2(plan.start);
    let ahead = (giant - start).normalize();
    let across = Vec2::new(-ahead.y, ahead.x);
    for (k, f) in plan.flank.iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let p = start + ahead * *f + across * side * (6.8 + 0.5 * k as f32);
            let asset = if side < 0.0 { "aw_tree_1" } else { "aw_tree_0" };
            b.put(asset, p.x, p.y, if side < 0.0 { 1.3 } else { 4.1 }, 1.12);
        }
    }
    for (c, a) in plan.courts {
        court(&mut b, v2(*c), *a);
    }
    for (asset, p, yaw) in plan.ruins {
        let p = v2(*p);
        b.put(asset, p.x, p.y, *yaw, 1.0);
    }
    for (i, (_, name, asset)) in plan.shrines.iter().enumerate() {
        let p = shrine_pos(plan, i);
        let yaw = yaw_to(giant - p);
        b.put(asset, p.x, p.y, yaw, 1.0);
        b.site(SiteKind::Objective, p.x, p.y, yaw, name);
        b.landmark(name, "objective", p.x, p.y);
        b.encounter(p.x, p.y, 15.0);
    }

    // The boss glade: open floor, and a ring of old stones just outside it.
    b.reserve(arena, 27.5);
    let ah = b.height(arena.x, arena.y);
    let toward_centre = (-arena.y).atan2(-arena.x);
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        if ((a - toward_centre + PI).rem_euclid(TAU) - PI).abs() < 0.5 {
            continue;
        }
        let p = arena + Vec2::new(a.cos(), a.sin()) * (ARENA_R + 2.0);
        b.put("aw_standing_stone", p.x, p.y, a, 1.0);
    }
    // Huge arching roots between the stones, a great antlered fallen giant at the far side and glowing mushrooms on the rim.
    for k in 0..7 {
        let a = (k as f32 + 0.5) / 7.0 * TAU;
        if ((a - toward_centre + PI).rem_euclid(TAU) - PI).abs() < 0.6 {
            continue;
        }
        let p = arena + Vec2::new(a.cos(), a.sin()) * (ARENA_R + 5.5);
        b.put("aw_root_arch", p.x, p.y, (-a.cos()).atan2(-a.sin()), 1.0);
    }
    let away = Vec2::new(-toward_centre.cos(), -toward_centre.sin());
    let sp = arena + away * (ARENA_R + 1.0);
    b.put("aw_antler_shrine", sp.x, sp.y, yaw_to(-away), 1.0);
    for k in 0..26 {
        let a = k as f32 / 26.0 * TAU + b.rng.range(-0.08, 0.08);
        let p = arena + Vec2::new(a.cos(), a.sin()) * (ARENA_R - 1.2 + b.rng.range(-0.8, 0.8));
        let sc = b.rng.range(0.9, 1.3);
        b.dress("aw_glow_mushroom", p.x, p.y, sc, Vec3::ONE);
    }
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + 0.3;
        let p = arena + Vec2::new(a.cos(), a.sin()) * 11.0;
        b.dress("aw_floor_roots", p.x, p.y, 1.0, Vec3::ONE);
        let q = arena + Vec2::new(a.cos(), a.sin()) * 3.0;
        b.dress("aw_floor_roots", q.x, q.y, 0.8, Vec3::ONE);
    }
    for _ in 0..90 {
        let a = b.rng.range(0.0, TAU);
        let d = b.rng.range(ARENA_R - 5.0, ARENA_R - 0.5);
        let p = arena + Vec2::new(a.cos(), a.sin()) * d;
        let leaf = if b.rng.chance(0.5) { "leafpile_0" } else { "leafpile_1" };
        b.dress(leaf, p.x, p.y, 1.2, Vec3::ONE);
    }
    b.site(SiteKind::BossGate, arena.x, arena.y, 0.0, "Ring of stones");
    b.landmark("The Stag's Glade", "ring", arena.x, arena.y);
    b.level.boss_arena = EncounterArea { center: Vec3::new(arena.x, ah, arena.y), radius: ARENA_R, spawn_points: vec![] };

    // Fight areas on the routes, and the spiral.
    for p in plan.fights {
        let p = v2(*p);
        b.encounter(p.x, p.y, 14.0);
    }
    if plan.mound {
        for t in [0.45, 0.75] {
            let p = spiral_at(giant, t);
            b.encounter(p.x, p.y, 14.0);
        }
    }

    let m = v2(plan.merchant);
    b.site(SiteKind::Merchant, m.x, m.y, 0.0, "Mushroom peddler");
    b.landmark("Peddler", "merchant", m.x, m.y);
    b.reserve(m, 3.0);
    let e = v2(plan.exit);
    b.site(SiteKind::Exit, e.x, e.y, 0.0, "Path to the High Abbey");
    b.reserve(e, 3.0);
    let sc = v2(plan.secret);
    b.site(SiteKind::Secret, sc.x, sc.y, 0.0, "Hidden clearing cache");
    b.reserve(sc, 6.0);

    treasures(&mut b, &route, &cell);
    let courts: Vec<Vec2> = plan.courts.iter().map(|(c, _)| v2(*c)).collect();
    // Where colossal trunks cluster: round the clearing, each shrine, the start, the hollow giant and the sites.
    let mut focus: Vec<(Vec2, f32, f32, usize)> = vec![(arena, ARENA_R + 6.0, ARENA_R + 24.0, 30), (start, 8.0, 28.0, 10), (giant, 9.0, 26.0, 10)];
    for i in 0..3 {
        focus.push((shrine_pos(plan, i), 6.0, 24.0, 8));
    }
    for q in [m, e, sc] {
        focus.push((q, 6.0, 22.0, 5));
    }
    // Sightlines kept clear: from the start along its view, and from 14 m before each objective on the start side.
    let mut lanes: Vec<(Vec2, Vec2)> = vec![(start, giant)];
    for i in 0..3 {
        let o = shrine_pos(plan, i);
        lanes.push((o + (start - o).normalize_or_zero() * 14.0, o));
    }
    forest(&mut b, &route, &cell, giant, &focus, &lanes);
    ground_cover(&mut b, &route, &cell, plan.ponds, &courts, arena, s);
    b.level.player_start = Vec3::new(plan.start[0], 0.0, plan.start[1]);
    // Face the giant: forward is (-sin yaw, -cos yaw).
    let toward = giant - v2(plan.start);
    b.level.player_yaw = (-toward.x).atan2(-toward.y);
    b.finish()
}

/// Colossal giants only near the walked ground, mid-sized trees beyond them, saplings further out and a ring of
/// cheap tree silhouettes at the rim of the map; giant mushrooms among the roots.
fn forest(b: &mut Builder, route: &[f32], cell: &impl Fn(Vec2) -> usize, giant: Vec2, focus: &[(Vec2, f32, f32, usize)], lanes: &[(Vec2, Vec2)]) {
    // Giants are the costly models in the shadow pass: GIANTS of them, drawn at random from every fitting spot
    // within reach of a route or inside a focus ring, the focus rings filled first so every view has trunks close by.
    let mut spots: Vec<Vec2> = vec![];
    b.scatter(5.0, |b, p, _| {
        let d = route[cell(p)];
        if d < 6.0 || b.slope(p.x, p.y) < 0.86 || b.under_water(p.x, p.y, 0.8) || lanes.iter().any(|(a, o)| seg_dist(p, *a, *o) < 6.0) {
            return;
        }
        if d <= 30.0 || focus.iter().any(|(c, lo, hi, _)| (*lo..=*hi).contains(&p.distance(*c))) {
            spots.push(p);
        }
    });
    for i in (1..spots.len()).rev() {
        let j = b.rng.below(i + 1);
        spots.swap(i, j);
    }
    let mut counts = vec![0usize; focus.len()];
    let mut used = vec![false; spots.len()];
    let mut placed = 0;
    for pass in 0..2 {
        for (i, p) in spots.iter().enumerate() {
            if placed >= GIANTS {
                break;
            }
            let f = focus.iter().position(|(c, lo, hi, _)| (*lo..=*hi).contains(&p.distance(*c)));
            if used[i] || (pass == 0 && f.is_none_or(|f| counts[f] >= focus[f].3)) || !b.is_free(*p, 2.5) {
                continue;
            }
            used[i] = true;
            if let Some(f) = f {
                counts[f] += 1;
            }
            let k = b.rng.f32();
            let asset = if k < 0.4 {
                "aw_tree_0"
            } else if k < 0.7 {
                "aw_tree_1"
            } else {
                "aw_tree_2"
            };
            let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.85, 1.15));
            b.put(asset, p.x, p.y, yaw, sc);
            placed += 1;
        }
    }
    // Middle distance: slim tall trees with bare lower trunks and high crowns fill between the giants.
    b.scatter(5.5, |b, p, roll| {
        if roll > 0.7 || route[cell(p)] < 4.5 || p.abs().max_element() > HALF - 30.0 || b.slope(p.x, p.y) < 0.86 || !b.is_free(p, 1.6) || b.under_water(p.x, p.y, 0.8) {
            return;
        }
        let asset = ["aw_tree_slim_0", "aw_tree_slim_1", "aw_tree_slim_2"][b.rng.below(3)];
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.85, 1.15));
        b.put(asset, p.x, p.y, yaw, sc);
    });
    // Saplings near the paths, and a thinner scatter of them out in the distance.
    b.scatter(4.2, |b, p, roll| {
        let d = route[cell(p)];
        let keep = if p.abs().max_element() > HALF - 62.0 {
            0.5
        } else if d < 40.0 {
            0.3
        } else {
            0.15
        };
        if roll > keep || d < 4.0 || p.abs().max_element() > HALF - 8.0 || b.slope(p.x, p.y) < 0.88 || !b.is_free(p, 1.0) || b.under_water(p.x, p.y, 0.6) {
            return;
        }
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.8, 1.2));
        b.put("aw_sapling", p.x, p.y, yaw, sc);
    });
    // The horizon: two rows of small tree silhouettes standing on the rising rim of the map.
    for (inset, spacing) in [(10.0f32, 6.0f32), (18.0, 7.0), (26.0, 8.0), (34.0, 9.0)] {
        let e = HALF - inset;
        let n = (2.0 * e / spacing) as i32;
        for side in 0..4 {
            for k in 0..n {
                let t = -e + 2.0 * e * (k as f32 + b.rng.range(0.1, 0.9)) / n as f32;
                let off = b.rng.range(-1.5, 1.5);
                let p = match side {
                    0 => Vec2::new(t, -e + off),
                    1 => Vec2::new(t, e + off),
                    2 => Vec2::new(-e + off, t),
                    _ => Vec2::new(e + off, t),
                };
                let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.8, 1.05));
                b.put("aw_tree_far", p.x, p.y, yaw, sc);
            }
        }
    }
    b.scatter(12.0, |b, p, roll| {
        if roll > 0.5 || route[cell(p)] < 5.0 || route[cell(p)] > 34.0 || b.slope(p.x, p.y) < 0.9 || !b.is_free(p, 3.0) || b.under_water(p.x, p.y, 0.6) || p.distance(giant) < 8.0 || lanes.iter().any(|(a, o)| seg_dist(p, *a, *o) < 6.0) {
            return;
        }
        let asset = if b.rng.chance(0.5) { "aw_mushroom_0" } else { "aw_mushroom_1" };
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.9, 1.1));
        b.put(asset, p.x, p.y, yaw, sc);
    });
}

/// Ferns, grass, brambles, berries, toadstool rings, leaf piles and fallen logs, thickest along the paths; rocks and
/// reeds along the pond rims. Nothing grows on the floors of the courts.
fn ground_cover(b: &mut Builder, route: &[f32], cell: &impl Fn(Vec2) -> usize, ponds: &[([f32; 2], f32, f32)], courts: &[Vec2], arena: Vec2, s: u32) {
    let in_court = |p: Vec2| courts.iter().any(|c| p.distance(*c) < 10.5) || p.distance(arena) < ARENA_R + 3.0;
    b.scatter(1.3, |b, p, roll| {
        if p.abs().max_element() > HALF - 22.0 || b.under_water(p.x, p.y, 0.25) || route[cell(p)] < 1.6 || in_court(p) {
            return;
        }
        let lush = fbm(p.x * 0.09, p.y * 0.09, 3, s + 31);
        if roll > 0.42 + lush * 0.3 {
            return;
        }
        let shade = b.rng.range(0.84, 1.1);
        let k = b.rng.f32();
        if k < 0.07 {
            b.dress("fern", p.x, p.y, shade, Vec3::ONE);
        } else if k < 0.2 {
            let sc = b.rng.range(0.8, 1.3);
            b.dress("aw_fern", p.x, p.y, sc, Vec3::splat(shade));
        } else if k < 0.23 {
            b.dress("flowers_white", p.x, p.y, shade, Vec3::ONE);
        } else {
            let a = ["grass_0", "grass_1", "grass_2"][b.rng.below(3)];
            let sc = b.rng.range(0.8, 1.3);
            b.dress(a, p.x, p.y, sc, Vec3::new(1.04, 1.0, 0.8) * shade);
        }
    });
    b.scatter(3.0, |b, p, roll| {
        if p.abs().max_element() > HALF - 22.0 || b.under_water(p.x, p.y, 0.1) || in_court(p) {
            return;
        }
        let d = route[cell(p)];
        if d < 1.6 {
            return;
        }
        let near = if d < 9.0 { 1.0 } else { 0.7 };
        let r = roll / near;
        let sc = b.rng.range(0.85, 1.25);
        if r < 0.16 {
            let a = ["leafpile_0", "leafpile_1"][b.rng.below(2)];
            b.dress(a, p.x, p.y, 1.1, Vec3::ONE);
        } else if r < 0.26 {
            b.dress("aw_fern", p.x, p.y, sc, Vec3::ONE);
        } else if r < 0.31 && d > 2.4 {
            b.dress("aw_bramble", p.x, p.y, sc, Vec3::ONE);
        } else if r < 0.35 {
            b.dress("aw_berry_bush", p.x, p.y, sc, Vec3::ONE);
        } else if r < 0.385 && d > 3.0 {
            b.dress("aw_toadstool_ring", p.x, p.y, 1.0, Vec3::ONE);
        } else if r < 0.43 {
            b.dress("aw_mushroom_2", p.x, p.y, sc, Vec3::ONE);
        } else if r < 0.45 && d > 3.6 && b.is_free(p, 2.4) {
            let yaw = b.rng.range(0.0, TAU);
            b.put("aw_log", p.x, p.y, yaw, sc);
        } else if r > 0.985 {
            let a = ["mushroom_red", "mushroom_brown"][b.rng.below(2)];
            b.dress(a, p.x, p.y, 1.1, Vec3::ONE);
        }
    });
    b.scatter(2.4, |b, p, roll| {
        let rim = ponds.iter().any(|(c, r, _)| {
            let d = p.distance(v2(*c));
            d > r + 0.5 && d < r + 3.5
        });
        if !rim {
            return;
        }
        if roll < 0.5 && b.is_free(p, 0.4) {
            let (yaw, k) = (b.rng.range(0.0, TAU), b.rng.range(0.5, 1.1));
            let a = ["rock_0", "rock_1", "rock_3"][b.rng.below(3)];
            b.put(a, p.x, p.y, yaw, k);
        } else if roll > 0.7 {
            b.dress("reeds", p.x, p.y, 0.9, Vec3::ONE);
        }
    });
}

/// Hidden treasure and the fixed interactive sites, placed in bands of distance from the routes.
fn treasures(b: &mut Builder, route: &[f32], cell: &impl Fn(Vec2) -> usize) {
    let mut rng = b.rng.fork("treasure");
    let mut found: Vec<Vec2> = vec![];
    let mut place = |b: &mut Builder, kind: SiteKind, name: &str, lo: f32, hi: f32| {
        for _ in 0..1500 {
            let p = Vec2::new(rng.range(-120.0, 120.0), rng.range(-110.0, 110.0));
            let d = route[cell(p)];
            if d < lo || d > hi || b.slope(p.x, p.y) < 0.93 || !b.is_free(p, 1.2) || b.under_water(p.x, p.y, 0.6) || found.iter().any(|q| q.distance(p) < 10.0) {
                continue;
            }
            found.push(p);
            b.reserve(p, 1.2);
            let yaw = rng.range(0.0, TAU);
            b.site(kind, p.x, p.y, yaw, name);
            return;
        }
    };
    for _ in 0..4 {
        place(b, SiteKind::Chest, "Mossed cache", 2.4, 14.0);
    }
    for _ in 0..2 {
        place(b, SiteKind::LargeChest, "Ancient coffer", 5.0, 22.0);
    }
    place(b, SiteKind::SacrificeShrine, "Altar of sap", 3.0, 14.0);
    place(b, SiteKind::ChallengeShrine, "Spore ring", 4.0, 16.0);
    place(b, SiteKind::ItemChoice, "Offering stone", 3.0, 18.0);
    place(b, SiteKind::Recycler, "Sap cauldron", 3.0, 14.0);
    for _ in 0..10 {
        place(b, SiteKind::Breakable, "Rotten stump", 2.2, 12.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav::nearest_walkable;

    /// Cells reachable from the start over the same steps `nav` keeps.
    fn reachable(level: &Level) -> Vec<bool> {
        let nav = &level.nav;
        let (w, d) = (nav.width, nav.depth);
        let mut seen = vec![false; nav.cost.len()];
        let c = nearest_walkable(nav, level.player_start, 12.0).and_then(|p| nav.cell_of(p.x, p.z)).expect("start is walkable");
        let s = (c.1 * w + c.0) as usize;
        let mut stack = vec![s];
        seen[s] = true;
        while let Some(k) = stack.pop() {
            let (i, j) = (k as u32 % w, k as u32 / w);
            for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (i as i32 + di, j as i32 + dj);
                if a < 0 || b < 0 || a >= w as i32 || b >= d as i32 {
                    continue;
                }
                let q = (b as u32 * w + a as u32) as usize;
                if !seen[q] && nav.cost[q] > 0 && (nav.floor[q] - nav.floor[k]).abs() < 1.05 {
                    seen[q] = true;
                    stack.push(q);
                }
            }
        }
        seen
    }

    fn reached(level: &Level, seen: &[bool], p: Vec3) -> bool {
        let nav = &level.nav;
        nearest_walkable(nav, p, 3.0).and_then(|c| nav.cell_of(c.x, c.z)).is_some_and(|c| seen[(c.1 * nav.width + c.0) as usize])
    }

    #[test]
    fn layouts_are_reachable_and_complete() {
        for layout in 0..3 {
            for seed in 0..6 {
                let lv = generate(seed, layout);
                let count = |k: SiteKind| lv.sites.iter().filter(|s| s.kind == k).count();
                assert_eq!(count(SiteKind::Objective), 3, "layout {layout} seed {seed}");
                assert!((3..=4).contains(&count(SiteKind::Chest)));
                assert_eq!(count(SiteKind::LargeChest), 2);
                assert!(count(SiteKind::Breakable) >= 6);
                for k in [SiteKind::Merchant, SiteKind::BossGate, SiteKind::Exit, SiteKind::SacrificeShrine, SiteKind::ChallengeShrine, SiteKind::ItemChoice, SiteKind::Recycler, SiteKind::Secret] {
                    assert_eq!(count(k), 1, "{k:?} layout {layout} seed {seed}");
                }
                assert!(lv.encounters.len() >= 7);
                assert!(lv.boss_arena.radius >= 24.0);
                assert!(lv.placements.len() <= 60_000);
                assert!(!lv.landmarks.is_empty() && !lv.paths.is_empty());
                let seen = reachable(&lv);
                for e in lv.encounters.iter().chain(std::iter::once(&lv.boss_arena)) {
                    assert!(e.spawn_points.len() >= 8, "spawns layout {layout} seed {seed}");
                    for p in &e.spawn_points {
                        assert!(reached(&lv, &seen, *p));
                    }
                }
                for s in &lv.sites {
                    assert!(reached(&lv, &seen, s.position), "{} layout {layout} seed {seed}", s.name);
                }
            }
        }
    }
}
