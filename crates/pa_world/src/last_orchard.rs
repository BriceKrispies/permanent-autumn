//! The Last Orchard: the broken land round the last living tree.
//!
//! The tree stands at the origin in a hollow, half blazing autumn and half frozen; the frontier of winter runs through
//! its trunk and across the land, with ice and snow on one side and burning colour on the other. Terraces and islands
//! rise behind steep edges, so only root ramps and bridges lead up and the roots are the routes. Islands, waterfalls,
//! stones and leaves hang in the air as dressing with no collision. The start looks down an avenue of orchard trees
//! at the tree.
//!
//! The solid models' collider sizes are written out in `solids` with the sizes given to the models in
//! `assets_src/blender/last_orchard.py`; keep the two in step.

use crate::builder::*;
use crate::noise::fbm;
use crate::*;
use glam::{Quat, Vec2, Vec3};

const HALF: f32 = 170.0;
const ARENA_R: f32 = 30.0;
/// Floor of the hollow and of the arena.
const HOLLOW: f32 = -1.0;
/// Height of terraces, island tops and bridge decks.
const TOP: f32 = 6.0;
/// Root models: a ramp is 4.4 m wide, 12 m long and 6 m high at unit scale.
const ROOT_HALF: f32 = 2.2;
const ROOT_LEN: f32 = 12.0;
const ROOT_RISE: f32 = 6.0;
/// Bridges start this far inside each island centre.
const INSET: f32 = 12.0;
/// Collider radius of the colossus trunk.
const TRUNK_R: f32 = 9.5;
const TAU: f32 = std::f32::consts::TAU;
/// Tint that turns golden grass and wheat to frozen blue-white.
const FROZEN: Vec3 = Vec3::new(0.55, 0.82, 1.4);
const ISLANDS: [&str; 3] = [
    "lo_island_float_0",
    "lo_island_float_1",
    "lo_island_float_2",
];

/// Degrees from +X towards +Z, and metres from the tree.
type Polar = (f32, f32);

fn pol((deg, r): Polar) -> Vec2 {
    let a = deg.to_radians();
    Vec2::new(a.cos(), a.sin()) * r
}

/// Raised ground: an annulus from `r0` to `r1` round `c`, or a disc when `r0` is zero.
#[derive(Clone, Copy)]
struct Rise {
    c: Polar,
    r0: f32,
    r1: f32,
    h: f32,
}

struct Plan {
    /// Radius of the flat hollow round the tree.
    hollow: f32,
    arena: Polar,
    exit: Polar,
    start: Polar,
    merchant: Polar,
    rises: Vec<Rise>,
    /// Root ramps: the ground end, then the end on raised ground.
    ramps: Vec<(Polar, Polar)>,
    /// Bridges at terrace height between the centres of two islands.
    bridges: Vec<(Polar, Polar)>,
    roads: Vec<Vec<Polar>>,
    /// Straight dirt roads that lead from the start towards the tree.
    spokes: Vec<(Polar, Polar)>,
    /// The avenue of orchard trees along the first spoke: its angle, and the radii it runs between.
    avenue: (f32, f32, f32),
    /// Visual root arches over a road, at points on it.
    arches: Vec<Polar>,
    /// Frozen side: direction in degrees, and the band in metres along it over which frost rises. The frontier
    /// runs through the trunk, at right angles to the direction.
    frost: (f32, f32, f32),
    /// Angles over which cobbles run to the outer edge of the first terrace and stop at it.
    cobble: Option<(f32, f32)>,
    objectives: [(Polar, &'static str); 3],
    /// Standing fragments of earlier regions, turned to face the tree.
    fragments: Vec<(Polar, &'static str)>,
    encounters: Vec<Polar>,
    /// Orchard blocks: centre, trees along the tangent, trees across it.
    orchards: Vec<(Polar, u32, u32)>,
    /// Wheat fields: centre and radius.
    fields: Vec<(Polar, f32)>,
    /// Floating islands: position, height of their top, model, scale.
    floats: Vec<(Polar, f32, usize, f32)>,
}

fn ring(r: f32) -> Vec<Polar> {
    (0..=8).map(|i| (i as f32 * 45.0, r)).collect()
}

fn plan(layout: u32) -> Plan {
    match layout % 3 {
        // Spiral: a ring terrace round the tree, entered from outside, left by root ramps that wind inward.
        0 => Plan {
            hollow: 44.0,
            arena: (270.0, 40.0),
            exit: (270.0, 24.0),
            start: (270.0, 108.0),
            merchant: (330.0, 50.0),
            rises: vec![Rise {
                c: (0.0, 0.0),
                r0: 74.0,
                r1: 110.0,
                h: TOP,
            }],
            ramps: vec![
                ((0.0, 118.0), (0.0, 104.0)),
                ((180.0, 118.0), (180.0, 104.0)),
                ((270.0, 126.0), (270.0, 110.0)),
                ((300.0, 66.0), (300.0, 80.0)),
                ((120.0, 66.0), (120.0, 80.0)),
            ],
            bridges: vec![],
            roads: vec![ring(130.0)],
            spokes: vec![
                ((270.0, 128.0), (270.0, 120.0)),
                ((270.0, 108.0), (270.0, 78.0)),
            ],
            avenue: (270.0, 95.0, 78.0),
            arches: vec![
                (45.0, 130.0),
                (225.0, 130.0),
                (135.0, 130.0),
                (315.0, 130.0),
            ],
            frost: (180.0, -6.0, 6.0),
            cobble: Some((200.0, 250.0)),
            objectives: [
                ((50.0, 92.0), "Root heart of the mill"),
                ((242.0, 140.0), "Root heart of the bell"),
                ((214.0, 58.0), "Root heart of the arch"),
            ],
            fragments: vec![
                ((60.0, 92.0), "lo_mill_broken"),
                ((250.0, 140.0), "lo_bell_stump"),
                ((208.0, 58.0), "lo_abbey_arch"),
                ((150.0, 92.0), "lo_mushroom_giant"),
            ],
            encounters: vec![
                (30.0, 92.0),
                (150.0, 92.0),
                (240.0, 92.0),
                (200.0, 60.0),
                (330.0, 62.0),
                (60.0, 128.0),
                (250.0, 128.0),
            ],
            orchards: vec![
                ((310.0, 92.0), 7, 4),
                ((100.0, 92.0), 7, 4),
                ((20.0, 146.0), 8, 3),
                ((100.0, 146.0), 8, 3),
                ((180.0, 146.0), 8, 3),
                ((330.0, 146.0), 8, 3),
            ],
            fields: vec![((300.0, 142.0), 13.0), ((150.0, 142.0), 13.0)],
            floats: vec![
                ((20.0, 130.0), 28.0, 0, 1.0),
                ((100.0, 130.0), 32.0, 1, 1.1),
                ((160.0, 136.0), 30.0, 2, 1.6),
                ((215.0, 120.0), 38.0, 0, 1.1),
                ((340.0, 128.0), 30.0, 1, 1.0),
                ((225.0, 64.0), 56.0, 0, 1.3),
                ((315.0, 64.0), 60.0, 1, 1.2),
            ],
        },
        // Islands: three terraces on the lowland, two root bridges, ramps up from the lowland, the arena to the south.
        1 => Plan {
            hollow: 16.0,
            arena: (270.0, 40.0),
            exit: (270.0, 24.0),
            start: (270.0, 120.0),
            merchant: (210.0, 100.0),
            rises: vec![
                Rise {
                    c: (90.0, 60.0),
                    r0: 0.0,
                    r1: 18.0,
                    h: TOP,
                },
                Rise {
                    c: (180.0, 60.0),
                    r0: 0.0,
                    r1: 18.0,
                    h: TOP,
                },
                Rise {
                    c: (0.0, 60.0),
                    r0: 0.0,
                    r1: 18.0,
                    h: TOP,
                },
            ],
            ramps: vec![
                ((90.0, 84.0), (90.0, 72.0)),
                ((180.0, 84.0), (180.0, 72.0)),
                ((0.0, 84.0), (0.0, 72.0)),
                ((90.0, 36.0), (90.0, 48.0)),
                ((180.0, 36.0), (180.0, 48.0)),
                ((0.0, 36.0), (0.0, 48.0)),
            ],
            bridges: vec![((90.0, 60.0), (180.0, 60.0)), ((90.0, 60.0), (0.0, 60.0))],
            roads: vec![ring(120.0)],
            spokes: vec![((270.0, 116.0), (270.0, 78.0))],
            avenue: (270.0, 107.0, 82.0),
            arches: vec![(200.0, 120.0), (20.0, 120.0), (315.0, 120.0)],
            frost: (0.0, -6.0, 6.0),
            cobble: None,
            objectives: [
                ((75.0, 56.0), "Root heart of the mill"),
                ((165.0, 56.0), "Root heart of the bell"),
                ((345.0, 56.0), "Root heart of the arch"),
            ],
            fragments: vec![
                ((90.0, 60.0), "lo_mill_broken"),
                ((180.0, 60.0), "lo_bell_stump"),
                ((0.0, 60.0), "lo_abbey_arch"),
                ((300.0, 110.0), "lo_mushroom_giant"),
            ],
            encounters: vec![
                (90.0, 60.0),
                (180.0, 60.0),
                (0.0, 60.0),
                (120.0, 110.0),
                (240.0, 110.0),
                (60.0, 128.0),
                (300.0, 128.0),
            ],
            orchards: vec![
                ((60.0, 132.0), 7, 3),
                ((210.0, 132.0), 7, 3),
                ((300.0, 138.0), 8, 3),
                ((240.0, 90.0), 6, 3),
                ((30.0, 96.0), 6, 3),
            ],
            fields: vec![((250.0, 100.0), 14.0), ((20.0, 104.0), 13.0)],
            floats: vec![
                ((20.0, 122.0), 26.0, 0, 1.0),
                ((95.0, 120.0), 34.0, 1, 1.1),
                ((165.0, 118.0), 30.0, 2, 1.6),
                ((205.0, 125.0), 38.0, 0, 1.1),
                ((300.0, 118.0), 32.0, 1, 1.0),
                ((200.0, 64.0), 56.0, 0, 1.3),
                ((340.0, 64.0), 60.0, 1, 1.2),
            ],
        },
        // Frontier: a mound on each side of the tree, the frost stopping at the line x = 0, reached from inside and out.
        _ => Plan {
            hollow: 44.0,
            arena: (270.0, 40.0),
            exit: (270.0, 24.0),
            start: (270.0, 132.0),
            merchant: (60.0, 62.0),
            rises: vec![
                Rise {
                    c: (180.0, 96.0),
                    r0: 0.0,
                    r1: 20.0,
                    h: TOP,
                },
                Rise {
                    c: (0.0, 96.0),
                    r0: 0.0,
                    r1: 20.0,
                    h: TOP,
                },
            ],
            ramps: vec![
                ((180.0, 66.0), (180.0, 80.0)),
                ((180.0, 128.0), (180.0, 110.0)),
                ((0.0, 66.0), (0.0, 80.0)),
                ((0.0, 128.0), (0.0, 110.0)),
            ],
            bridges: vec![],
            roads: vec![ring(132.0)],
            spokes: vec![((270.0, 128.0), (270.0, 80.0))],
            avenue: (270.0, 119.0, 82.0),
            arches: vec![
                (60.0, 132.0),
                (240.0, 132.0),
                (120.0, 132.0),
                (300.0, 132.0),
            ],
            frost: (180.0, -6.0, 6.0),
            cobble: None,
            objectives: [
                ((172.0, 92.0), "Root heart of the bell"),
                ((8.0, 92.0), "Root heart of the mill"),
                ((216.0, 70.0), "Root heart of the arch"),
            ],
            fragments: vec![
                ((180.0, 96.0), "lo_bell_stump"),
                ((0.0, 96.0), "lo_mill_broken"),
                ((225.0, 68.0), "lo_abbey_arch"),
                ((300.0, 110.0), "lo_mushroom_giant"),
            ],
            encounters: vec![
                (180.0, 96.0),
                (0.0, 96.0),
                (120.0, 60.0),
                (300.0, 60.0),
                (60.0, 126.0),
                (240.0, 126.0),
                (150.0, 128.0),
            ],
            orchards: vec![
                ((300.0, 124.0), 7, 3),
                ((60.0, 120.0), 7, 3),
                ((140.0, 132.0), 7, 3),
                ((220.0, 132.0), 7, 3),
                ((330.0, 70.0), 6, 3),
                ((200.0, 70.0), 6, 3),
            ],
            fields: vec![((300.0, 100.0), 14.0), ((240.0, 100.0), 14.0)],
            floats: vec![
                ((25.0, 128.0), 28.0, 0, 1.0),
                ((95.0, 126.0), 34.0, 1, 1.1),
                ((160.0, 134.0), 30.0, 2, 1.5),
                ((215.0, 128.0), 38.0, 0, 1.1),
                ((330.0, 128.0), 32.0, 1, 1.0),
                ((195.0, 62.0), 56.0, 0, 1.3),
                ((345.0, 62.0), 60.0, 1, 1.2),
            ],
        },
    }
}

fn dir_of(deg: f32) -> Vec2 {
    let a = deg.to_radians();
    Vec2::new(a.cos(), a.sin())
}

fn pick<'a>(b: &mut Builder, names: &[&'a str]) -> &'a str {
    names[b.rng.below(names.len())]
}

/// Ground you can stand a post or a stone on.
fn level_at(b: &Builder, p: Vec2, min: f32) -> bool {
    b.slope(p.x, p.y) > min
}

pub fn generate(seed: u64, layout: u32) -> Level {
    let plan = plan(layout);
    let mut b = Builder::new(RegionId::LastOrchard, seed, layout, HALF);
    let s = b.seed;
    let arena = pol(plan.arena);
    let start = pol(plan.start);
    let (frost_deg, c0, c1) = plan.frost;
    let frost_dir = dir_of(frost_deg);
    // The season border wanders on two scales (about 8 m and 2.5 m), so snow runs in tongues into the leaves and leaves
    // drift over the snow. In the arena and at the trunk it only frays, so each half still reads plainly.
    let wander = move |p: Vec2| {
        let w = fbm(p.x * 0.013, p.y * 0.013, 2, s + 31) * 16.0
            + fbm(p.x * 0.06, p.y * 0.06, 2, s + 37) * 5.0;
        w * smoothstep(ARENA_R - 2.0, ARENA_R + 16.0, p.distance(arena))
            * smoothstep(12.0, 40.0, p.length())
            + fbm(p.x * 0.11, p.y * 0.11, 2, s + 41) * 7.0
            + fbm(p.x * 0.45, p.y * 0.45, 2, s + 43) * 2.4
    };
    let cold = move |p: Vec2| smoothstep(c0, c1, p.dot(frost_dir) + wander(p));
    // Where the border crosses the line `t` metres along it.
    let border_u = move |t: f32| {
        let tv = frost_dir.perp();
        let mid = (c0 + c1) * 0.5;
        let mut u = mid;
        for _ in 0..5 {
            u = mid - wander(tv * t + frost_dir * u);
        }
        u
    };
    let fields: Vec<(Vec2, f32)> = plan.fields.iter().map(|&(c, r)| (pol(c), r)).collect();

    // Ground: rolling lowland, a rim, the hollow round the tree, the flat arena, then the raised ground.
    let (hollow, rises) = (plan.hollow, plan.rises.clone());
    b.shape(|p, _| {
        let edge = p.abs().max_element();
        let rim = smoothstep(
            HALF - 46.0,
            HALF,
            edge + fbm(p.x * 0.03, p.y * 0.03, 2, s + 2) * 12.0,
        ) * 9.0;
        let mut h = fbm(p.x * 0.018, p.y * 0.018, 3, s) * 1.4 + rim;
        h += (HOLLOW - h) * (1.0 - smoothstep(hollow, hollow + 14.0, p.length()));
        h += (HOLLOW - h) * (1.0 - smoothstep(ARENA_R - 3.0, ARENA_R + 6.0, p.distance(arena)));
        for r in &rises {
            let d = p.distance(pol(r.c));
            h += (r.h - h)
                * smoothstep(r.r0 - 4.0, r.r0, d)
                * (1.0 - smoothstep(r.r1, r.r1 + 4.0, d));
        }
        h
    });
    let shaped = b.level.ground.clone();
    // Winter: a narrow, ragged frontier, bare rock on the steep faces, wheat fields, the paved arena.
    b.paint_where(Surface::Snow, |p, _| {
        smoothstep(
            0.35,
            0.7,
            cold(p) + fbm(p.x * 0.05, p.y * 0.05, 2, s + 7) * 0.35,
        ) * 0.95
    });
    b.paint_where(Surface::Rock, |p, _| {
        smoothstep(0.9, 0.6, shaped.normal(p.x, p.y).y)
    });
    b.paint_where(Surface::Crop, |p, _| {
        let k = fields
            .iter()
            .map(|(c, r)| {
                1.0 - smoothstep(
                    *r - 1.5,
                    *r + 1.0,
                    p.distance(*c) + fbm(p.x * 0.2, p.y * 0.2, 2, s + 4) * 3.0,
                )
            })
            .fold(0.0, f32::max);
        k * (1.0 - cold(p)) * 0.9
    });
    if let (Some((a0, a1)), Some(edge)) = (plan.cobble, plan.rises.first().map(|r| r.r1)) {
        b.paint_where(Surface::Cobble, |p, h| {
            let a = p.y.atan2(p.x).to_degrees().rem_euclid(360.0);
            let on = a >= a0
                && a <= a1
                && p.length() > edge - 14.0
                && p.length() < edge
                && h > TOP - 0.5;
            if on {
                1.0
            } else {
                0.0
            }
        });
    }
    b.paint_where(Surface::Cobble, |p, _| {
        1.0 - smoothstep(ARENA_R - 8.0, ARENA_R - 3.0, p.distance(arena))
    });
    // The arena floor is two seasons: leaf litter on the warm half, snow on the frozen half, the border following the
    // frontier through the tree, with cobbles showing through.
    b.paint_where(Surface::LeafLitter, |p, _| {
        (1.0 - smoothstep(ARENA_R - 6.0, ARENA_R - 2.0, p.distance(arena))) * (1.0 - cold(p)) * 0.8
    });
    b.paint_where(Surface::Snow, |p, _| {
        (1.0 - smoothstep(ARENA_R - 6.0, ARENA_R - 2.0, p.distance(arena))) * cold(p) * 0.85
    });

    // Roads first, so that the ramps read the levelled ground at their feet.
    let mut roads = vec![];
    for r in &plan.roads {
        let line: Vec<Vec2> = r.iter().map(|&p| pol(p)).collect();
        roads.push(b.road(&line, 2.6, Surface::Dirt, 2.0).distance);
        b.reserve_line(&line, 2.6);
    }
    for &(from, to) in &plan.spokes {
        let line = [pol(from), pol(to)];
        roads.push(b.road(&line, 2.4, Surface::Dirt, 2.0).distance);
        b.reserve_line(&line, 2.4);
    }
    for &(from, to) in &plan.ramps {
        ramp(&mut b, pol(from), pol(to));
    }
    for &(from, to) in &plan.bridges {
        bridge(&mut b, pol(from), pol(to));
    }
    let (w, d) = (b.level.ground.width, b.level.ground.depth);
    let road_d: Vec<f32> = (0..(w * d) as usize)
        .map(|i| roads.iter().map(|r| r[i]).fold(f32::MAX, f32::min))
        .collect();
    let cell = move |p: Vec2| {
        let q = (p + HALF).clamp(Vec2::ZERO, Vec2::new(w as f32 - 1.0, d as f32 - 1.0));
        (q.y as u32 * w + q.x as u32) as usize
    };

    // The tree, turned so that its frozen half faces the frost, and the fragments of earlier regions.
    let turn = std::f32::consts::PI - frost_deg.to_radians();
    place(&mut b, "lo_colossus", Vec2::ZERO, turn, Vec3::ONE);
    for &(p, asset) in &plan.fragments {
        let at = pol(p);
        place(&mut b, asset, at, yaw_to(-at), Vec3::ONE);
        b.reserve(at, 8.0);
    }
    // Sightlines stay clear: the first view, the views of the objectives and of the arena.
    let toward = |to: Vec2| (to - start).normalize_or(Vec2::Y);
    for (p, _) in plan.objectives {
        let at = pol(p);
        let dir = toward(at);
        b.reserve_line(&[at - dir * 26.0, at + dir * 2.0], 3.2);
        b.reserve(at, 6.0);
    }
    let dir = toward(arena);
    b.reserve_line(&[arena - dir * 34.0, arena + dir * 3.0], 4.0);
    for &(p, asset) in &plan.fragments {
        vignette(&mut b, pol(p), asset);
    }
    for &p in &plan.arches {
        let at = pol(p);
        let tangent = Vec2::new(-at.y, at.x).normalize_or(Vec2::Y);
        let base = ground(&b, at);
        push(
            &mut b,
            "lo_root_arch",
            base,
            yaw_to(tangent),
            Vec3::splat(1.4),
            Vec3::ONE,
        );
    }

    // Inlaid in the floor: a whole ring of flat roots, and leaves or ice scattered on each season's half.
    for k in 0..16 {
        let a = (k as f32 + 0.5) / 16.0 * TAU;
        let p = arena + dir_of(a.to_degrees()) * (ARENA_R - 9.0);
        let t = Vec2::new(-a.sin(), a.cos());
        let base = ground(&b, p) - Vec3::Y * 0.03;
        push(
            &mut b,
            "lo_ring_root",
            base,
            (-t.y).atan2(t.x),
            Vec3::new(0.95, 0.5, 1.3),
            Vec3::ONE,
        );
    }
    for _ in 0..170 {
        let a = b.rng.range(0.0, TAU);
        let d = ARENA_R * b.rng.f32().sqrt() * 0.92;
        let p = arena + dir_of(a.to_degrees()) * d;
        let c = cold(p);
        let (asset, sc) = if c > 0.55 {
            if b.rng.chance(0.35) {
                ("lo_leaf_ice", b.rng.range(0.5, 0.8))
            } else {
                ("lo_drift", b.rng.range(0.5, 1.0))
            }
        } else if c < 0.45 {
            (
                pick(&mut b, &["leafpile_0", "leafpile_1"]),
                b.rng.range(0.9, 1.3),
            )
        } else {
            continue;
        };
        b.dress(asset, p.x, p.y, sc, Vec3::ONE);
    }

    // The arena: open floor, ringed by low roots with gaps for the ways in.
    for (rr, n, stretch) in [(ARENA_R + 3.5, 24, 1.0), (ARENA_R + 8.0, 30, 0.88)] {
        for k in 0..n {
            let a = (k as f32 + 0.5 + b.rng.range(-0.1, 0.1)) / n as f32 * TAU;
            let p = arena + dir_of(a.to_degrees()) * rr;
            if b.rng.chance(0.22)
                || p.length() < 24.0
                || road_d[cell(p)] < 4.0
                || !level_at(&b, p, 0.9)
            {
                continue;
            }
            let t = Vec2::new(-a.sin(), a.cos());
            let base = ground(&b, p) - Vec3::Y * 0.05;
            let yaw = (-t.y).atan2(t.x);
            push(
                &mut b,
                "lo_ring_root",
                base,
                yaw,
                Vec3::new(stretch, 1.8, 1.8),
                Vec3::ONE,
            );
        }
    }
    // Braziers, burning on the warm side and frozen blue on the cold, and broken statues round the floor.
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * TAU;
        let p = arena + dir_of(a.to_degrees()) * (ARENA_R - 2.5);
        if !b.is_free(p, 1.4) || !level_at(&b, p, 0.93) || road_d[cell(p)] < 3.0 {
            continue;
        }
        let base = ground(&b, p);
        let toward = yaw_to(arena - p);
        if k % 4 == 2 {
            push(&mut b, "lo_statue", base, toward, Vec3::ONE, Vec3::ONE);
            solids(&mut b, "lo_statue", base, toward, Vec3::ONE);
        } else {
            let tint = if cold(p) > 0.5 {
                Vec3::new(0.5, 0.85, 1.3)
            } else {
                Vec3::new(1.2, 0.75, 0.35)
            };
            push(&mut b, "lo_brazier", base, toward, Vec3::ONE, tint);
            solids(&mut b, "lo_brazier", base, toward, Vec3::ONE);
        }
    }
    dress_cliffs(&mut b, &plan, cold, &road_d, &cell);

    // The way in: a dirt road under an avenue of golden trees, walls, lanterns and baskets, a hero tree to one
    // side and ice to the other.
    avenue(&mut b, &plan, cold, &road_d, &cell);
    let n = start.normalize_or(Vec2::NEG_Y);
    let (fwd, right) = (-n, Vec2::new(n.y, -n.x));
    // Open view: nothing taller than a crystal within 12 m, the hero tree out at the edge of the picture.
    let hero = start + fwd * 20.0 - right * 10.5;
    b.put("tree_hero", hero.x, hero.y, 0.6, 1.0);
    for (asset, ahead, side, sc) in [
        ("lo_ice_crystal", 14.0, 8.0, 1.0),
        ("lo_leaf_ice", 18.0, 6.0, 1.0),
        ("lo_drift", 10.0, 9.0, 1.4),
        ("lo_ice_crystal", 26.0, 11.0, 1.8),
    ] {
        let p = start + fwd * ahead + right * side;
        let base = ground(&b, p);
        let yaw = b.rng.range(0.0, TAU);
        push(&mut b, asset, base, yaw, Vec3::splat(sc), Vec3::ONE);
    }
    b.reserve(start, 13.0);

    // Orchard rows, with lanterns in the trees, baskets between them and fruit in the grass.
    for &(c, cols, rows) in &plan.orchards {
        let at = pol(c);
        let along = dir_of(c.0 + 90.0);
        let across = along.perp();
        for i in 0..cols {
            for j in 0..rows {
                let o = along * ((i as f32 - cols as f32 / 2.0) * 7.0)
                    + across * ((j as f32 - rows as f32 / 2.0) * 8.0);
                let p = at + o + Vec2::new(b.rng.range(-0.5, 0.5), b.rng.range(-0.5, 0.5));
                if p.length() < 24.0
                    || p.abs().max_element() > HALF - 18.0
                    || p.distance(arena) < ARENA_R + 6.0
                    || road_d[cell(p)] < 4.0
                    || !level_at(&b, p, 0.95)
                    || !b.is_free(p, 1.8)
                {
                    continue;
                }
                orchard_tree(&mut b, p, cold(p));
                if (i + j) % 3 == 0 {
                    lantern(&mut b, p);
                }
                if (i * 2 + j) % 5 == 0 {
                    let q = p + along * 1.5 + across * 0.6;
                    let (base, yaw) = (ground(&b, q), b.rng.range(0.0, TAU));
                    push(&mut b, "lo_basket", base, yaw, Vec3::ONE, Vec3::ONE);
                }
                for _ in 0..2 {
                    let q = p + Vec2::new(b.rng.range(-1.6, 1.6), b.rng.range(-1.6, 1.6));
                    b.dress("lo_apples", q.x, q.y, 1.0, Vec3::ONE);
                }
            }
        }
    }

    // The frontier of winter, a line through the tree: crystals, leaves caught in ice and drifts along it, and
    // frozen waterfalls on the cold side.
    let tv = frost_dir.perp();
    let mut t = -150.0;
    while t < 150.0 {
        let u = border_u(t) + b.rng.range(-2.0, 9.0);
        let p = tv * t + frost_dir * u;
        t += b.rng.range(3.5, 7.0);
        let k = b.rng.f32();
        if p.length() < 17.0
            || p.distance(start) < 14.0
            || p.distance(arena) < ARENA_R + 2.0
            || p.abs().max_element() > HALF - 16.0
            || road_d[cell(p)] < 2.8
            || !level_at(&b, p, 0.9)
            || !b.is_free(p, 0.6)
        {
            continue;
        }
        let base = ground(&b, p);
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.9, 1.5));
        let asset = if k < 0.4 {
            "lo_ice_crystal"
        } else if k < 0.65 {
            "lo_leaf_ice"
        } else {
            "lo_drift"
        };
        push(&mut b, asset, base, yaw, Vec3::splat(sc), Vec3::ONE);
    }
    let mut t = -140.0;
    while t < 140.0 {
        let p = tv * t + frost_dir * (border_u(t) + b.rng.range(7.0, 13.0));
        t += b.rng.range(22.0, 30.0);
        if p.length() < 26.0
            || p.distance(start) < 45.0
            || p.distance(arena) < ARENA_R + 6.0
            || p.abs().max_element() > HALF - 24.0
            || road_d[cell(p)] < 6.0
            || !level_at(&b, p, 0.93)
            || !b.is_free(p, 3.4)
        {
            continue;
        }
        let sc = b.rng.range(1.0, 1.5);
        let yaw = yaw_to(-frost_dir) + b.rng.range(-0.4, 0.4);
        place(&mut b, "lo_ice_fall", p, yaw, Vec3::splat(sc));
    }

    // Floating islands over the paths, their undersides in view, and stones and leaves hanging still in the air.
    let mut hang = b.rng.fork("hang");
    for &(p, y, model, sc) in &plan.floats {
        let at = pol(p);
        let yaw = hang.range(0.0, TAU);
        push(
            &mut b,
            ISLANDS[model],
            Vec3::new(at.x, y, at.y),
            yaw,
            Vec3::splat(sc),
            Vec3::ONE,
        );
    }
    // Stones and leaves hang in groups: round each island, and two drifts beside the crown of the tree.
    let mut groups: Vec<(Vec3, f32)> = plan
        .floats
        .iter()
        .map(|&(p, y, m, sc)| {
            (
                Vec3::new(pol(p).x, y, pol(p).y),
                [16.0, 12.5, 8.0][m] * sc * 1.5,
            )
        })
        .collect();
    for side in [-1.0f32, 1.0] {
        let at = tv * side * 46.0;
        groups.push((Vec3::new(at.x, hang.range(40.0, 52.0), at.y), 9.0));
    }
    for (c, spread) in groups {
        for k in 0..6 {
            let a = hang.range(0.0, TAU);
            let o = Vec3::new(a.cos() * spread, hang.range(-6.0, 6.0), a.sin() * spread);
            let (yaw, sc) = (hang.range(0.0, TAU), hang.range(0.5, 1.0));
            let at = c + o;
            if k < 4 {
                push(
                    &mut b,
                    "lo_stone_float",
                    at,
                    yaw,
                    Vec3::splat(sc),
                    Vec3::ONE,
                );
            } else {
                push(&mut b, "lo_leaf_hang", at, yaw, Vec3::ONE, Vec3::ONE);
            }
        }
    }

    // Cover: wind-blown wheat in the fields, grass and flowers everywhere else, frozen blue on the cold side.
    let in_field = |p: Vec2| fields.iter().any(|(c, r)| p.distance(*c) < *r - 0.6);
    b.scatter(1.0, |b, p, roll| {
        if !in_field(p) || cold(p) > 0.45 || road_d[cell(p)] < 2.8 || roll > 0.85 {
            return;
        }
        let a = pick(b, &["wheat_0", "wheat_1", "wheat_2"]);
        let shade = b.rng.range(0.86, 1.1);
        b.dress(a, p.x, p.y, shade * 1.1, Vec3::new(1.0, 0.95, 0.9) * shade);
    });
    b.scatter(1.3, |b, p, roll| {
        let c = cold(p);
        if p.length() < 11.0
            || p.abs().max_element() > HALF - 10.0
            || p.distance(arena) < ARENA_R + 2.5
            || road_d[cell(p)] < 2.9
            || in_field(p)
            || b.slope(p.x, p.y) < 0.8
            || roll > 0.74 - 0.3 * c
        {
            return;
        }
        let shade = b.rng.range(0.86, 1.1);
        let (k, jit) = (b.rng.f32(), b.rng.f32());
        if c > 0.5 {
            let a = if k < 0.4 {
                pick(b, &["wheat_0", "wheat_1", "wheat_2"])
            } else {
                pick(b, &["grass_0", "grass_1", "grass_2"])
            };
            b.dress(a, p.x, p.y, shade * 0.95, FROZEN * (0.9 + 0.2 * jit));
        } else if k < 0.3 {
            let a = pick(b, &["wheat_0", "wheat_1", "wheat_2"]);
            b.dress(
                a,
                p.x,
                p.y,
                shade * 0.9,
                Vec3::new(1.0, 0.94 + 0.1 * jit, 0.9) * shade,
            );
        } else {
            let a = pick(b, &["grass_0", "grass_1", "grass_2"]);
            b.dress(
                a,
                p.x,
                p.y,
                shade * 1.1,
                Vec3::new(1.0, 0.94 + 0.1 * jit, 0.9) * shade,
            );
        }
    });
    b.scatter(3.6, |b, p, roll| {
        let c = cold(p);
        if p.length() < 14.0
            || p.abs().max_element() > HALF - 10.0
            || p.distance(arena) < ARENA_R + 2.5
            || road_d[cell(p)] < 2.5
            || b.slope(p.x, p.y) < 0.85
        {
            return;
        }
        if c > 0.55 {
            let open = fbm(p.x * 0.018, p.y * 0.018, 3, 4417);
            if roll < 0.12 || (open > 0.12 && roll < 0.4) {
                let sc = b.rng.range(1.2, 2.6) * (1.0 + open.max(0.0) * 2.0);
                b.dress("lo_drift", p.x, p.y, sc, Vec3::ONE);
            } else if open > 0.05
                && roll > 0.9
                && plan.objectives.iter().all(|(o, _)| {
                    let o = pol(*o);
                    p.distance(o) > 26.0 && seg_distance(p, start, o) > 14.0
                })
            {
                let sc = b.rng.range(0.42, 0.65);
                b.dress("lo_fallen_log", p.x, p.y, sc, Vec3::ONE);
            }
        } else if roll < 0.32 {
            let a = pick(b, &["leafpile_0", "leafpile_1"]);
            b.dress(a, p.x, p.y, 1.0, Vec3::ONE);
        } else if roll < 0.40 {
            b.dress("flowers_white", p.x, p.y, 1.1, Vec3::ONE);
        } else if roll < 0.46 {
            b.dress("fern", p.x, p.y, 1.1, Vec3::ONE);
        } else if roll > 0.97 {
            let a = pick(b, &["mushroom_red", "mushroom_brown"]);
            b.dress(a, p.x, p.y, 1.2, Vec3::ONE);
        }
    });
    // Tongues and drifts across the border: leaves lying on the snow, snow lying among the leaves.
    b.scatter(2.8, |b, p, roll| {
        let c = cold(p);
        if roll > 0.3
            || p.distance(arena) < ARENA_R + 2.0
            || p.length() < 16.0
            || road_d[cell(p)] < 2.5
            || b.slope(p.x, p.y) < 0.85
        {
            return;
        }
        if c > 0.45 && c < 0.9 {
            let a = pick(b, &["leafpile_0", "leafpile_1"]);
            b.dress(a, p.x, p.y, 1.1, Vec3::ONE);
        } else if c > 0.1 && c <= 0.45 {
            let sc = b.rng.range(0.9, 1.7);
            b.dress("lo_drift", p.x, p.y, sc, Vec3::ONE);
        }
    });
    // Burning colour on the warm side of the frontier: shrubs and heaped leaves right up to the ice.
    b.scatter(4.0, |b, p, roll| {
        let along = p.dot(frost_dir) + wander(p);
        if along > c0 - 1.0 || along < c0 - 34.0 || roll > 0.55 || p.length() < 20.0 {
            return;
        }
        if road_d[cell(p)] < 3.0
            || p.distance(arena) < ARENA_R + 4.0
            || !b.is_free(p, 1.2)
            || b.slope(p.x, p.y) < 0.9
        {
            return;
        }
        let a = pick(b, &["shrub_red", "shrub_orange", "shrub_gold"]);
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.9, 1.5));
        b.put(a, p.x, p.y, yaw, sc);
    });
    b.scatter(8.0, |b, p, roll| {
        let c = cold(p);
        if c > 0.5 && fbm(p.x * 0.018, p.y * 0.018, 3, 4417) < -0.1 && roll < 0.8 {
            // A dense stand: another tree squeezed in beside this one.
            let q = p + Vec2::new(b.rng.range(-3.5, 3.5), b.rng.range(-3.5, 3.5));
            if b.is_free(q, 1.8)
                && road_d[cell(q)] > 5.0
                && q.distance(arena) > 36.0
                && b.slope(q.x, q.y) > 0.9
            {
                let (k, yw) = (b.rng.range(0.8, 1.2), b.rng.range(0.0, TAU));
                place(b, "lo_frost_tree", q, yw, Vec3::splat(k));
            }
        }
        if p.length() < 24.0
            || p.abs().max_element() > HALF - 14.0
            || roll > 0.62
            || road_d[cell(p)] < 5.0
            || !b.is_free(p, 1.8)
            || b.slope(p.x, p.y) < 0.9
            || p.distance(arena) < 36.0
        {
            return;
        }
        // Slow noise opens clearings and thickens stands, so the snow forest is not an even grid.
        let stand = fbm(p.x * 0.018, p.y * 0.018, 3, 4417);
        if c > 0.5 && stand > 0.1 {
            return;
        }
        let yaw = b.rng.range(0.0, TAU);
        if b.rng.f32() < c {
            let k = b.rng.range(0.9, 1.3);
            place(b, "lo_frost_tree", p, yaw, Vec3::splat(k));
        } else {
            let a = pick(
                b,
                &[
                    "tree_gold_0",
                    "tree_gold_1",
                    "tree_orange_0",
                    "tree_red_0",
                    "tree_scarlet_0",
                ],
            );
            let k = b.rng.range(0.85, 1.2);
            b.put(a, p.x, p.y, yaw, k);
        }
    });
    b.scatter(7.0, |b, p, roll| {
        if p.length() > 150.0
            || road_d[cell(p)] < 3.0
            || roll > 0.4
            || !b.is_free(p, 1.0)
            || p.distance(arena) < 36.0
        {
            return;
        }
        let k = b.rng.f32();
        let a = if k < 0.5 {
            pick(b, &["rock_0", "rock_1", "rock_2", "rock_3"])
        } else {
            pick(b, &["shrub_gold", "shrub_red", "shrub_orange"])
        };
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.7, 1.25));
        b.put(a, p.x, p.y, yaw, sc);
    });

    // Sites are chosen on walkable ground from a preview of the navigation grid, which finish() rebuilds unchanged.
    b.level.player_start = Vec3::new(start.x, 0.0, start.y);
    // Forward is (-sin yaw, -cos yaw), so this looks from the start at the tree.
    b.level.player_yaw = start.x.atan2(start.y);
    let nav = crate::nav::build(&b.level);
    let reach = reachable(&nav, start);
    let mut used: Vec<Vec2> = vec![];
    for (p, name) in plan.objectives {
        let at = settle(&b, &nav, &reach, pol(p), &used);
        used.push(at);
        let base = ground(&b, at);
        push(
            &mut b,
            "lo_root_heart",
            base,
            yaw_to(-at),
            Vec3::ONE,
            Vec3::ONE,
        );
        b.site(SiteKind::Objective, at.x, at.y, 0.0, name);
        b.landmark(name, "objective", at.x, at.y);
        b.encounter(at.x, at.y, 15.0);
    }
    for &p in &plan.encounters {
        let at = settle(&b, &nav, &reach, pol(p), &used);
        used.push(at);
        b.encounter(at.x, at.y, 14.0);
    }
    let mut rng = b.rng.fork("treasure");
    let mut found: Vec<(Vec2, f32)> = vec![(arena, ARENA_R + 6.0), (start, 30.0)];
    found.extend(plan.objectives.iter().map(|(p, _)| (pol(*p), 18.0)));
    let kinds = [
        (SiteKind::Chest, "Orchard chest", 4),
        (SiteKind::LargeChest, "Root coffer", 2),
        (SiteKind::SacrificeShrine, "Shrine of the Last Fruit", 1),
        (SiteKind::ChallengeShrine, "Frost shrine", 1),
        (SiteKind::ItemChoice, "Offering table", 1),
        (SiteKind::Recycler, "Stillroom of the last press", 1),
        (SiteKind::Secret, "Hollow under the roots", 1),
        (SiteKind::Breakable, "Apple barrel", 12),
    ];
    for (kind, name, n) in kinds {
        for _ in 0..n {
            if let Some(p) = spot(&b, &nav, &reach, &mut rng, &found) {
                found.push((p, 18.0));
                let yaw = rng.range(0.0, TAU);
                b.site(kind, p.x, p.y, yaw, name);
                b.reserve(p, 1.2);
            }
        }
    }
    let mp = settle(&b, &nav, &reach, pol(plan.merchant), &used);
    used.push(mp);
    b.site(SiteKind::Merchant, mp.x, mp.y, 0.0, "Tinker's cart");
    b.landmark("Tinker", "merchant", mp.x, mp.y);
    let e = settle(&b, &nav, &reach, pol(plan.exit), &used);
    // The exit is the heart of the tree held in its roots on open ground between the arena and the trunk, seen from the
    // arena's far edge with the tree behind it. The gate model stands round it, turned to face the arena.
    let face = yaw_to((arena - e).normalize_or(Vec2::Y));
    let base = ground(&b, e);
    push(&mut b, "lo_heart_fruit", base, face, Vec3::ONE, Vec3::ONE);
    b.site(SiteKind::Exit, e.x, e.y, face, "Heart of the Last Tree");
    b.landmark("Heart of the Last Tree", "objective", e.x, e.y);
    b.landmark("The Last Tree", "mill", 0.0, 0.0);
    b.site(SiteKind::BossGate, arena.x, arena.y, 0.0, "Crown of frost");
    let ay = b.height(arena.x, arena.y);
    b.level.boss_arena = EncounterArea {
        center: Vec3::new(arena.x, ay, arena.y),
        radius: ARENA_R,
        spawn_points: vec![],
    };
    b.finish()
}

fn ground(b: &Builder, p: Vec2) -> Vec3 {
    Vec3::new(p.x, b.height(p.x, p.y), p.y)
}

/// Add a placement with no collision.
fn push(b: &mut Builder, asset: &str, base: Vec3, yaw: f32, scale: Vec3, tint: Vec3) {
    b.level.placements.push(Placement {
        asset: asset.into(),
        position: base,
        rotation: Quat::from_rotation_y(yaw),
        scale,
        tint,
        dressing: false,
    });
}

/// Place a model standing on the ground, with its solid parts registered.
fn place(b: &mut Builder, asset: &str, at: Vec2, yaw: f32, scale: Vec3) {
    let base = ground(b, at);
    push(b, asset, base, yaw, scale, Vec3::ONE);
    solids(b, asset, base, yaw, scale);
}

fn column(b: &mut Builder, base: Vec3, radius: f32, height: f32) {
    b.level.colliders.push(Collider::Cylinder {
        base,
        radius,
        height,
    });
    b.reserve(Vec2::new(base.x, base.z), radius);
}

/// Colliders of the solid models. Sizes in metres at unit scale, as in last_orchard.py: lo_colossus trunk radius 9.5
/// and 14 high; lo_frost_tree 0.5 by 3; lo_mill_broken 4.2 by 11; lo_bell_stump 2.6 by 12 (it leans 8 degrees, the
/// collider stands straight); lo_mushroom_giant stem 1.9 by 9; lo_abbey_arch two piers 1.2 square and 6 high at
/// x = +-2.4; lo_ice_fall 2.2 by 9; lo_brazier 0.8 by 1.8; lo_statue 1.1 by 3.6.
fn solids(b: &mut Builder, asset: &str, base: Vec3, yaw: f32, scale: Vec3) {
    let rot = Quat::from_rotation_y(yaw);
    match asset {
        "lo_colossus" => column(b, base, TRUNK_R * scale.x, 14.0 * scale.y),
        "lo_frost_tree" => column(b, base, 0.5 * scale.x, 3.0 * scale.y),
        "lo_mill_broken" => column(b, base, 4.2 * scale.x, 11.0 * scale.y),
        "lo_bell_stump" => column(b, base, 2.6 * scale.x, 12.0 * scale.y),
        "lo_mushroom_giant" => column(b, base, 1.9 * scale.x, 9.0 * scale.y),
        "lo_ice_fall" => column(b, base, 2.2 * scale.x, 9.0 * scale.y),
        "lo_brazier" => column(b, base, 0.8 * scale.x, 1.8 * scale.y),
        "lo_statue" => column(b, base, 1.1 * scale.x, 3.6 * scale.y),
        "lo_abbey_arch" => {
            for x in [-2.4f32, 2.4] {
                let center = base + rot * Vec3::new(x * scale.x, 3.0 * scale.y, 0.0);
                b.level.colliders.push(Collider::Box {
                    center,
                    half: Vec3::new(0.6 * scale.x, 3.0 * scale.y, 0.6 * scale.z),
                    yaw,
                });
            }
        }
        _ => {}
    }
}

/// A lantern hung on a bough out of the trunk at `at`, turned a random way.
fn lantern(b: &mut Builder, at: Vec2) {
    let (base, yaw) = (ground(b, at), b.rng.range(0.0, TAU));
    push(b, "lo_lantern", base, yaw, Vec3::ONE, Vec3::ONE);
}

/// A tree of the orchard: golden and red on the warm side, rimed and bare on the frozen side.
fn orchard_tree(b: &mut Builder, p: Vec2, cold: f32) {
    let yaw = b.rng.range(0.0, TAU);
    if cold > 0.5 {
        let k = b.rng.range(0.95, 1.25);
        place(b, "lo_frost_tree", p, yaw, Vec3::splat(k));
    } else {
        let a = pick(
            b,
            &[
                "tree_gold_0",
                "tree_gold_1",
                "tree_orange_0",
                "tree_orange_1",
                "tree_red_1",
                "tree_red_2",
            ],
        );
        let k = b.rng.range(0.95, 1.2);
        b.put(a, p.x, p.y, yaw, k);
    }
}

/// The avenue from the start to the tree: two rows of golden trees, an outer pair of rows that freeze on the cold
/// side, low walls along the road, lanterns, and baskets under the trees.
fn avenue(
    b: &mut Builder,
    plan: &Plan,
    cold: impl Fn(Vec2) -> f32,
    road_d: &[f32],
    cell: &impl Fn(Vec2) -> usize,
) {
    let (deg, r0, r1) = plan.avenue;
    let r0 = r0.min(plan.start.1 - 13.0);
    let dir = dir_of(deg);
    let side = dir.perp();
    let mut r = r0;
    let mut k = 0;
    while r > r1 {
        let axis = dir * r;
        let h0 = b.height(axis.x, axis.y);
        for (lat, inner) in [(-5.5f32, true), (5.5, true), (-10.5, false), (10.5, false)] {
            let q =
                axis - dir * if inner { 0.0 } else { 4.0 } + side * (lat + b.rng.range(-0.3, 0.3));
            if (b.height(q.x, q.y) - h0).abs() > 1.2
                || !level_at(b, q, 0.95)
                || road_d[cell(q)] < 3.4
                || !b.is_free(q, 1.6)
            {
                continue;
            }
            let c = cold(q);
            if inner || c < 0.5 {
                let a = pick(
                    b,
                    &[
                        "tree_gold_0",
                        "tree_gold_1",
                        "tree_orange_0",
                        "tree_gold_0",
                        "tree_red_1",
                    ],
                );
                let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(1.0, 1.2));
                b.put(a, q.x, q.y, yaw, sc);
            } else {
                let sc = b.rng.range(1.0, 1.3);
                let yaw = b.rng.range(0.0, TAU);
                place(b, "lo_frost_tree", q, yaw, Vec3::splat(sc));
            }
            if inner && (k + lat as i32) % 3 == 0 {
                lantern(b, q);
            }
            if inner && k % 4 == 1 {
                let p = q - side * lat.signum() * 1.6 + dir * 1.0;
                let (base, yaw) = (ground(b, p), b.rng.range(0.0, TAU));
                push(b, "lo_basket", base, yaw, Vec3::ONE, Vec3::ONE);
            }
        }
        k += 1;
        r -= 8.0;
    }
    let g = b.level.ground.clone();
    for lat in [-3.9f32, 3.9] {
        let line = [dir * (r0 + 2.0) + side * lat, dir * r1 + side * lat];
        b.run(
            &["wall_stone_0", "wall_stone_1", "wall_stone_2"],
            &line,
            2.0,
            |p| g.normal(p.x, p.y).y < 0.96 || (p.x * 0.9 + p.y * 1.7).sin() > 0.55,
        );
    }
}

/// Rock ledges, roots and ivy (icicles and snow where frozen) every few metres along the vertical faces of the terraces.
fn dress_cliffs(
    b: &mut Builder,
    plan: &Plan,
    cold: impl Fn(Vec2) -> f32,
    road_d: &[f32],
    cell: &impl Fn(Vec2) -> usize,
) {
    for r in &plan.rises {
        let c = pol(r.c);
        let mut edges = vec![(r.r1 + 3.0, 1.0f32)];
        if r.r0 > 0.0 {
            edges.push((r.r0 - 3.0, -1.0));
        }
        for (rad, face) in edges {
            let n = (TAU * rad / 5.5) as u32;
            for k in 0..n {
                let a = (k as f32 + 0.5 + b.rng.range(-0.15, 0.15)) / n as f32 * TAU;
                let d = dir_of(a.to_degrees());
                let p = c + d * rad;
                let top = c + d * (rad - face * 6.0);
                if p.abs().max_element() > HALF - 14.0
                    || road_d[cell(p)] < 3.5
                    || !b.is_free(p, 1.6)
                    || b.height(top.x, top.y) - b.height(p.x, p.y) < 3.5
                    || b.rng.chance(0.1)
                {
                    continue;
                }
                let asset = if cold(p) > 0.5 {
                    "lo_cliff_cold"
                } else {
                    "lo_cliff_warm"
                };
                let base = ground(b, p);
                push(b, asset, base, yaw_to(d * face), Vec3::ONE, Vec3::ONE);
            }
        }
    }
}

/// A fragment of an earlier region turned into a small scene: rubble, creeping roots, ruined walls, a few props of
/// the place on the side away from the tree, leaves and flowers. Only the props are solid, so the way stays open.
fn vignette(b: &mut Builder, at: Vec2, asset: &str) {
    let (ring, props): (f32, &[&str]) = match asset {
        "lo_mill_broken" => (
            11.0,
            &[
                "cart",
                "barrel",
                "crate_apples",
                "haybale",
                "barrel",
                "haybale",
            ][..],
        ),
        "lo_bell_stump" => (
            9.5,
            &["well", "crate_empty", "barrel", "signpost", "crate_apples"][..],
        ),
        "lo_abbey_arch" => (
            8.5,
            &["haystack", "crate_empty", "barrel", "crate_apples"][..],
        ),
        _ => (8.5, &["pumpkin_0", "pumpkin_2", "haybale", "pumpkin_0"][..]),
    };
    let around = |a: f32, r: f32| at + Vec2::new(a.cos(), a.sin()) * r;
    let base = b.rng.range(0.0, TAU);
    let out = at.y.atan2(at.x);
    for (k, prop) in props.iter().take(3).enumerate() {
        let a = out + (k as f32 - 1.0) * 0.9;
        let p = around(a, ring + b.rng.range(-1.0, 1.5));
        if b.is_free(p, 2.0) && level_at(b, p, 0.93) {
            let yaw = a + b.rng.range(-0.5, 0.5);
            b.put(prop, p.x, p.y, yaw, 1.0);
        }
    }
    for k in 0..3 {
        let a = base + 0.7 + k as f32 * TAU / 3.0;
        let (p, yaw, sc) = (
            around(a, ring - 4.5),
            b.rng.range(0.0, TAU),
            b.rng.range(1.0, 1.5),
        );
        let g = ground(b, p);
        push(b, "lo_rubble", g, yaw, Vec3::splat(sc), Vec3::ONE);
    }
    for k in 0..5 {
        let a = base + 0.3 + k as f32 * TAU / 5.0;
        let p = around(a, 9.0);
        let to = (at - p).normalize_or(Vec2::X);
        let (g, sc) = (ground(b, p), b.rng.range(1.0, 1.35));
        push(
            b,
            "lo_tendril",
            g,
            (-to.y).atan2(to.x),
            Vec3::splat(sc),
            Vec3::ONE,
        );
    }
    for k in 0..5 {
        let a = base + 1.1 + k as f32 * 0.5;
        let p = around(a, ring - 2.0);
        let tangent = Vec2::new(-a.sin(), a.cos());
        if level_at(b, p, 0.93) {
            let kind = pick(b, &["wall_stone_0", "wall_stone_1", "wall_stone_2"]);
            let g = ground(b, p);
            push(
                b,
                kind,
                g,
                (-tangent.y).atan2(tangent.x),
                Vec3::ONE,
                Vec3::ONE,
            );
        }
    }
    for _ in 0..26 {
        let p = around(b.rng.range(0.0, TAU), b.rng.range(4.5, ring + 4.0));
        let k = b.rng.f32();
        let (name, sc) = if k < 0.35 {
            (pick(b, &["leafpile_0", "leafpile_1"]), 1.0)
        } else if k < 0.6 {
            ("flowers_white", 1.1)
        } else if k < 0.8 {
            ("fern", 1.1)
        } else {
            (pick(b, &["mushroom_red", "mushroom_brown"]), 1.3)
        };
        b.dress(name, p.x, p.y, sc, Vec3::ONE);
    }
}

/// A walkable root ramp from `from` (ground) up to `to` (raised ground). The model is scaled to the actual rise and run.
/// Distance from `p` to the segment `a`..`b`.
fn seg_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

fn ramp(b: &mut Builder, from: Vec2, to: Vec2) {
    // The slope is carved into the terrain itself, 8 m wide and flush with both ends, so what the navigation grid
    // calls walkable is exactly what a body walks on; a separate ramp slab under a steep terrace edge left a wall
    // across its head. The stairs model is dressing laid on the carved slope.
    let (h0, h1) = (b.height(from.x, from.y), b.height(to.x, to.y));
    let run = from.distance(to);
    let dir = (to - from) / run;
    b.shape(|p, h| {
        let t = (p - from).dot(dir).clamp(0.0, run);
        let s = p.distance(from + dir * t);
        let k = 1.0 - smoothstep(ROOT_HALF + 1.8, ROOT_HALF + 5.8, s);
        h + (h0 + (h1 - h0) * (t / run) - h) * k
    });
    b.paint_where(Surface::Cobble, |p, _| {
        let t = (p - from).dot(dir).clamp(0.0, run);
        1.0 - smoothstep(ROOT_HALF + 1.0, ROOT_HALF + 2.5, p.distance(from + dir * t))
    });
    push(
        b,
        "lo_root_ramp",
        Vec3::new(from.x, h0, from.y),
        yaw_to(dir),
        Vec3::new(1.0, (h1 - h0) / ROOT_RISE, run / ROOT_LEN),
        Vec3::ONE,
    );
    // Nothing solid at either end or beside the slope.
    b.reserve_line(&[from, to], 5.0);
    b.reserve(from - dir * 3.0, 6.0);
    b.reserve(to + dir * 3.0, 6.0);
}

/// A flat root bridge between two island centres, cut into deck pieces the length of the model.
fn bridge(b: &mut Builder, from: Vec2, to: Vec2) {
    let dir = (to - from).normalize_or(Vec2::Y);
    let (a, z) = (from + dir * INSET, to - dir * INSET);
    let n = (a.distance(z) / ROOT_LEN).ceil().max(1.0) as u32;
    for k in 0..n {
        let p = a.lerp(z, k as f32 / n as f32);
        let q = a.lerp(z, (k + 1) as f32 / n as f32);
        let run = p.distance(q);
        push(
            b,
            "lo_root_bridge",
            Vec3::new(p.x, TOP, p.y),
            yaw_to(dir),
            Vec3::new(1.0, 1.0, run / ROOT_LEN),
            Vec3::ONE,
        );
        b.level.colliders.push(Collider::Ramp {
            a: Vec3::new(p.x, TOP, p.y),
            b: Vec3::new(q.x, TOP, q.y),
            half_width: ROOT_HALF,
            thickness: 0.9,
        });
    }
}

/// A place where a site may stand: walkable, not decked over, level enough, clear of solids and of the avoid list.
/// Cells of the navigation grid connected to the start.
fn reachable(nav: &NavGrid, start: Vec2) -> Vec<bool> {
    let mut seen = vec![false; nav.cost.len()];
    let Some(c) = crate::nav::nearest_walkable(nav, Vec3::new(start.x, 0.0, start.y), 12.0) else {
        return seen;
    };
    let Some((i, j)) = nav.cell_of(c.x, c.z) else {
        return seen;
    };
    let mut stack = vec![(i as i32, j as i32)];
    seen[(j * nav.width + i) as usize] = true;
    while let Some((i, j)) = stack.pop() {
        let here = (j as u32 * nav.width + i as u32) as usize;
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (a, c) = (i + di, j + dj);
            if a < 0 || c < 0 || a >= nav.width as i32 || c >= nav.depth as i32 {
                continue;
            }
            let k = (c as u32 * nav.width + a as u32) as usize;
            // A body steps up 0.45 m; a cell edge higher than 0.6 m is a wall however the grid counts it.
            if nav.cost[k] > 0 && !seen[k] && (nav.floor[k] - nav.floor[here]).abs() < 0.6 {
                seen[k] = true;
                stack.push((a, c));
            }
        }
    }
    seen
}

/// True when the cell under `p` is walkable, on the ground, and connected to the start.
fn open_cell(b: &Builder, nav: &NavGrid, reach: &[bool], p: Vec2) -> bool {
    let Some((i, j)) = nav.cell_of(p.x, p.y) else {
        return false;
    };
    let k = (j * nav.width + i) as usize;
    nav.cost[k] > 0
        && reach[k]
        && (nav.floor[k] - b.height(p.x, p.y)).abs() < 0.3
        && b.slope(p.x, p.y) > 0.9
}

/// Moves a wanted site position outward in fixed rings to the first spot that is open with open
/// neighbours on every side and clear of earlier sites.
fn settle(b: &Builder, nav: &NavGrid, reach: &[bool], want: Vec2, used: &[Vec2]) -> Vec2 {
    for ring in 0..40 {
        let r = ring as f32 * 1.5;
        let n = if ring == 0 { 1 } else { 16 };
        for a in 0..n {
            let t = a as f32 / n as f32 * TAU + ring as f32 * 0.4;
            let p = want + Vec2::new(t.cos(), t.sin()) * r;
            let wide = (0..8).all(|k| {
                let u = k as f32 / 8.0 * TAU;
                open_cell(b, nav, reach, p + Vec2::new(u.cos(), u.sin()) * 2.5)
            });
            if wide && open_cell(b, nav, reach, p) && used.iter().all(|q| q.distance(p) > 12.0) {
                return p;
            }
        }
    }
    want
}

fn spot(
    b: &Builder,
    nav: &NavGrid,
    reach: &[bool],
    rng: &mut Rng,
    avoid: &[(Vec2, f32)],
) -> Option<Vec2> {
    (0..900).find_map(|_| {
        let p = Vec2::new(rng.range(-150.0, 150.0), rng.range(-150.0, 150.0));
        let (i, j) = nav.cell_of(p.x, p.y)?;
        let k = (j * nav.width + i) as usize;
        let ok = nav.cost[k] > 0
            && reach[k]
            && (nav.floor[k] - b.height(p.x, p.y)).abs() < 0.3
            && b.slope(p.x, p.y) > 0.93
            && b.is_free(p, 1.2)
            && p.length() > 12.0
            && avoid.iter().all(|(q, r)| q.distance(p) > *r);
        ok.then_some(p)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_connect_and_count() {
        for layout in 0..3 {
            for seed in 1..=6 {
                let level = generate(seed, layout);
                let nav = &level.nav;
                let walk = |p: Vec3| nav.walkable(p.x, p.z);
                let tag = format!("layout {layout} seed {seed}");
                assert!(walk(level.player_start), "start {tag}");
                for s in &level.sites {
                    assert!(walk(s.position), "{} {tag}", s.name);
                }
                assert!(level.encounters.len() >= 7, "encounters {tag}");
                for e in &level.encounters {
                    assert!(e.spawn_points.len() >= 8, "spawns {tag}");
                    assert!(
                        e.spawn_points.iter().all(|p| walk(*p)),
                        "spawn off nav {tag}"
                    );
                }
                assert!(
                    level.boss_arena.radius >= 24.0 && walk(level.boss_arena.center),
                    "arena {tag}"
                );
                let count = |k: SiteKind| level.sites.iter().filter(|s| s.kind == k).count();
                assert_eq!(count(SiteKind::Objective), 3, "objectives {tag}");
                assert!((3..=4).contains(&count(SiteKind::Chest)), "chests {tag}");
                assert_eq!(count(SiteKind::LargeChest), 2, "large chests {tag}");
                assert!(count(SiteKind::Breakable) >= 6, "breakables {tag}");
                for k in [
                    SiteKind::Merchant,
                    SiteKind::BossGate,
                    SiteKind::Exit,
                    SiteKind::SacrificeShrine,
                    SiteKind::ChallengeShrine,
                    SiteKind::ItemChoice,
                    SiteKind::Recycler,
                    SiteKind::Secret,
                ] {
                    assert_eq!(count(k), 1, "{k:?} {tag}");
                }
                assert!(level.placements.len() < 60_000, "placements {tag}");
            }
        }
    }
}
