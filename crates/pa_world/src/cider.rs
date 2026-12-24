//! Cider Hill: terraced orchards under a windmill, a stream, a village and wheat fields.
//!
//! Layout 0 is composed so that the starting view is the art reference.

use crate::builder::*;
use crate::noise::fbm;
use crate::*;
use glam::{Vec2, Vec3};

struct Plan {
    road: &'static [[f32; 2]],
    lanes: &'static [&'static [[f32; 2]]],
    stream: &'static [[f32; 2]],
    bridges: &'static [([f32; 2], f32)],
    mill: [f32; 2],
    mill_height: f32,
    mill_spread: f32,
    houses: &'static [(&'static str, [f32; 2], f32)],
    village: [f32; 2],
    hero: [f32; 2],
    hero_yaw: f32,
    arena: [f32; 2],
    mechanisms: [([f32; 2], &'static str, &'static str); 3],
    fields: &'static [([f32; 2], f32)],
    orchards: &'static [([f32; 2], f32)],
    merchant: [f32; 2],
    exit: [f32; 2],
}

const PLANS: [Plan; 3] = [
    Plan {
        road: &[[0.5, 12.0], [0.2, 0.0], [0.0, -14.0], [1.6, -32.0], [3.5, -52.0], [-2.0, -76.0], [-10.0, -98.0], [-4.0, -122.0], [6.0, -146.0]],
        lanes: &[
            &[[0.2, -17.0], [-6.0, -17.0], [-17.0, -17.0], [-34.0, -15.0], [-58.0, -13.0], [-79.0, -21.0], [-82.0, -34.0], [-88.0, -58.0], [-70.0, -86.0], [-46.0, -92.0]],
            &[[1.8, -38.0], [-8.0, -44.0], [-20.0, -46.0], [-31.0, -52.0], [-26.0, -62.0]],
            &[[3.5, -52.0], [18.0, -50.0], [38.0, -56.0], [62.0, -44.0], [84.0, -52.0]],
            &[[38.0, -56.0], [46.0, -84.0], [34.0, -108.0], [6.0, -120.0]],
            &[[-10.0, -98.0], [-28.0, -98.0], [-46.0, -92.0], [-52.0, -76.0], [-46.0, -66.0]],
            &[[62.0, -44.0], [66.0, -14.0], [40.0, 8.0], [14.0, 12.0], [0.5, 12.0]],
        ],
        stream: &[[-9.0, 60.0], [-6.8, 20.0], [-7.4, 2.0], [-9.6, -8.0], [-11.0, -18.0], [-17.0, -27.5], [-30.0, -31.0], [-54.0, -27.0], [-82.0, -34.0], [-110.0, -30.0], [-170.0, -36.0]],
        bridges: &[([-10.8, -17.2], 0.0), ([-82.0, -34.0], 1.5)],
        mill: [-36.0, -68.0],
        mill_height: 14.4,
        mill_spread: 52.0,
        houses: &[("cottage_0", [14.5, -60.0], -1.2), ("cottage_1", [19.8, -42.5], -1.32), ("cottage_0", [42.3, -45.0], -2.53), ("cottage_1", [31.4, -44.0], 2.71), ("cottage_1", [29.7, -63.0], 0.61), ("cottage_0", [45.5, -59.5], -1.05), ("barn", [56.0, -68.0], 0.4), ("cottage_1", [70.0, -34.0], -1.8)],
        village: [36.0, -54.0],
        hero: [7.7, -9.6],
        hero_yaw: 0.25,
        arena: [6.0, -118.0],
        mechanisms: [([-27.0, -65.0], "Brake wheel", "mill_brake"), ([-73.0, -23.0], "Sluice gate", "mill_sluice"), ([66.0, -52.0], "Drive gear", "mill_gear")],
        fields: &[([24.0, -24.0], 15.0), ([46.0, -14.0], 17.0), ([84.0, -72.0], 20.0), ([-46.0, 12.0], 20.0)],
        orchards: &[([-36.0, -52.0], 34.0), ([-76.0, -70.0], 24.0), ([60.0, -96.0], 26.0), ([-60.0, -20.0], 22.0), ([26.0, -88.0], 14.0)],
        merchant: [36.0, -51.0],
        exit: [6.0, -147.0],
    },
    Plan {
        road: &[[0.0, 14.0], [0.0, -4.0], [-10.0, -24.0], [-28.0, -36.0], [-52.0, -38.0], [-74.0, -56.0], [-78.0, -84.0], [-58.0, -108.0], [-30.0, -122.0], [0.0, -132.0], [20.0, -148.0]],
        lanes: &[
            &[[0.0, -4.0], [18.0, -14.0], [38.0, -30.0], [44.0, -54.0], [36.0, -76.0], [14.0, -92.0], [-12.0, -104.0], [-30.0, -122.0]],
            &[[-28.0, -36.0], [-20.0, -58.0], [2.0, -66.0], [24.0, -62.0], [44.0, -54.0]],
            &[[44.0, -54.0], [72.0, -60.0], [90.0, -84.0], [74.0, -112.0], [40.0, -118.0], [0.0, -132.0]],
            &[[-52.0, -38.0], [-60.0, -10.0], [-36.0, 12.0], [0.0, 14.0]],
        ],
        stream: &[[96.0, 40.0], [60.0, 14.0], [28.0, -2.0], [22.0, -22.0], [20.0, -44.0], [8.0, -56.0], [-4.0, -78.0], [-34.0, -84.0], [-50.0, -92.0], [-90.0, -120.0], [-140.0, -124.0]],
        bridges: &[([22.0, -17.0], -0.42), ([12.8, -64.4], -0.1), ([-1.5, -98.0], 0.4), ([-66.0, -100.0], -0.8)],
        mill: [46.0, -92.0],
        mill_height: 15.0,
        mill_spread: 40.0,
        houses: &[("cottage_0", [-40.0, -50.0], 0.2), ("cottage_1", [-56.0, -52.0], 0.1), ("barn", [-64.0, -28.0], 1.3), ("cottage_1", [-42.0, -24.0], 3.0), ("cottage_0", [-90.0, -66.0], 1.5), ("cottage_1", [-64.0, -72.0], -1.4)],
        village: [-54.0, -40.0],
        hero: [-8.0, -10.0],
        hero_yaw: 2.6,
        arena: [-24.0, -120.0],
        mechanisms: [([30.0, -84.0], "Brake wheel", "mill_brake"), ([4.0, -52.0], "Sluice gate", "mill_sluice"), ([-70.0, -40.0], "Drive gear", "mill_gear")],
        fields: &[([-24.0, -8.0], 14.0), ([-86.0, -30.0], 20.0), ([70.0, -30.0], 22.0), ([-20.0, 34.0], 20.0)],
        orchards: &[([62.0, -86.0], 28.0), ([24.0, -104.0], 14.0), ([40.0, -10.0], 16.0), ([-96.0, -96.0], 22.0), ([-4.0, -36.0], 12.0)],
        merchant: [-46.0, -33.0],
        exit: [20.0, -148.0],
    },
    Plan {
        road: &[[0.0, 14.0], [2.0, -8.0], [14.0, -26.0], [34.0, -34.0], [56.0, -48.0], [60.0, -74.0], [42.0, -94.0], [16.0, -98.0], [-12.0, -104.0], [-30.0, -124.0], [-26.0, -148.0]],
        lanes: &[
            &[[2.0, -8.0], [-18.0, -16.0], [-40.0, -12.0], [-62.0, -30.0], [-66.0, -58.0], [-50.0, -82.0], [-12.0, -104.0]],
            &[[14.0, -26.0], [2.0, -44.0], [-16.0, -52.0], [-40.0, -46.0], [-62.0, -30.0]],
            &[[2.0, -44.0], [6.0, -68.0], [16.0, -98.0]],
            &[[60.0, -74.0], [84.0, -92.0], [76.0, -122.0], [44.0, -132.0], [8.0, -130.0], [-30.0, -124.0]],
            // The way up to the mill.
            &[[-66.0, -58.0], [-74.0, -56.0], [-82.0, -62.0], [-74.0, -70.0]],
        ],
        stream: &[[-130.0, 20.0], [-84.0, 4.0], [-50.0, 2.0], [-30.0, -6.0], [-28.0, -30.0], [-28.0, -56.0], [-14.0, -76.0], [22.0, -80.0], [44.0, -72.0], [80.0, -60.0], [140.0, -66.0]],
        bridges: &[([-29.2, -13.0], 0.2), ([-28.0, -49.6], -0.2), ([10.6, -79.0], 1.35), ([59.5, -66.0], 1.5)],
        mill: [-88.0, -84.0],
        mill_height: 16.0,
        mill_spread: 42.0,
        houses: &[("cottage_1", [26.0, -42.0], 0.3), ("cottage_0", [44.0, -30.0], 3.4), ("barn", [70.0, -36.0], -1.9), ("cottage_1", [44.0, -54.0], 0.7), ("cottage_0", [72.0, -62.0], -1.6), ("cottage_1", [30.0, -18.0], -2.9)],
        village: [44.0, -42.0],
        hero: [10.6, -12.0],
        hero_yaw: 0.9,
        arena: [-16.0, -118.0],
        mechanisms: [([-74.0, -70.0], "Brake wheel", "mill_brake"), ([-38.0, -58.0], "Sluice gate", "mill_sluice"), ([62.0, -44.0], "Drive gear", "mill_gear")],
        fields: &[([-52.0, 24.0], 18.0), ([26.0, -60.0], 13.0), ([88.0, -40.0], 20.0), ([36.0, 6.0], 18.0)],
        orchards: &[([-82.0, -58.0], 26.0), ([-10.0, -32.0], 12.0), ([70.0, -106.0], 22.0), ([-50.0, -100.0], 16.0), ([-70.0, -108.0], 18.0)],
        merchant: [36.0, -40.0],
        exit: [-26.0, -148.0],
    },
];

const HALF: f32 = 170.0;
const WATER: f32 = -1.25;
const TERRACE: f32 = 1.6;

fn v2(p: [f32; 2]) -> Vec2 {
    Vec2::from(p)
}

fn line(points: &[[f32; 2]], centre: Vec2) -> Vec<Vec2> {
    points.iter().map(|p| v2(*p) + centre).collect()
}

pub fn generate(seed: u64, layout: u32) -> Level {
    let plan = &PLANS[layout as usize % PLANS.len()];
    let mut b = Builder::new(RegionId::CiderHill, seed, layout, HALF);
    // Plans are written around the start; the map is centred on the action.
    let o = Vec2::new(0.0, 62.0);
    let s = b.seed;
    let mill = v2(plan.mill) + o;
    let flat = |p: Vec2| 1.0 - smoothstep(12.0, 34.0, p.distance(v2(plan.arena) + o));
    let hill = |p: Vec2| {
        let d = (p.distance(mill) + fbm(p.x * 0.035, p.y * 0.035, 2, s + 9) * 9.0) / plan.mill_spread;
        plan.mill_height * (1.0 - smoothstep(0.16, 1.0, d))
    };
    b.shape(|p, _| {
        let edge = p.abs().max_element();
        let rim = smoothstep(HALF - 46.0, HALF, edge + fbm(p.x * 0.03, p.y * 0.03, 2, s + 2) * 12.0) * 9.0;
        let roll = (fbm(p.x * 0.018, p.y * 0.018, 3, s) * 1.9 + 0.35).max(-0.5) * (1.0 - flat(p));
        let h = hill(p);
        // Terraces: flat treads and short steep risers, fading out at the crown and the foot.
        let t = h / TERRACE;
        let tread = (t.floor() + smoothstep(0.80, 1.0, t.fract())) * TERRACE;
        roll * (1.0 - h / plan.mill_height) + tread + rim
    });
    b.paint_where(Surface::Rock, |p, _| {
        let t = hill(p) / TERRACE;
        if t > 0.05 && t.fract() > 0.84 && p.distance(mill) > 8.0 { 0.2 } else { 0.0 }
    });
    b.paint_where(Surface::LeafLitter, |p, _| smoothstep(0.12, 0.5, fbm(p.x * 0.07, p.y * 0.07, 3, s + 21)) * 0.75);
    for (c, r) in plan.fields {
        let c = v2(*c) + o;
        b.paint_where(Surface::Crop, |p, _| 1.0 - smoothstep(*r - 1.5, *r + 1.0, p.distance(c) + fbm(p.x * 0.2, p.y * 0.2, 2, s + 4) * 3.0));
    }
    b.stream(&line(plan.stream, o), 2.5, WATER, 1.25, 1.1);
    let mut roads = vec![];
    for l in plan.lanes {
        let l = line(l, o);
        roads.push(b.road(&l, 1.7, Surface::Dirt, 2.6).distance);
        b.reserve_line(&l, 1.9);
    }
    let main = line(plan.road, o);
    roads.push(b.road(&main, 3.3, Surface::Cobble, 3.0).distance);
    b.reserve_line(&main, 3.0);
    let arena = v2(plan.arena) + o;
    b.paint_where(Surface::Dirt, |p, _| (1.0 - smoothstep(9.0, 15.0, p.distance(arena) + fbm(p.x * 0.2, p.y * 0.2, 2, s) * 4.0)) * 0.8);
    b.paint_where(Surface::Dirt, |p, _| 0.95 * (1.0 - smoothstep(16.0, 18.0, p.distance(arena))));
    b.paint_where(Surface::Rock, |p, _| 0.45 * (smoothstep(17.6, 18.3, p.distance(arena)) * (1.0 - smoothstep(18.9, 19.6, p.distance(arena)))));
    b.reserve(arena, 13.0);
    b.bare.push((arena, 17.3));
    // Roads levelled the banks where they cross; reopen the channel there.
    let field = b.stream(&line(plan.stream, o), 2.5, WATER, 1.25, 1.1);
    b.level.water.truncate(b.level.water.len() / 2);
    let g = &b.level.ground;
    let (w, d) = (g.width, g.depth);
    let to_road: Vec<f32> = (0..(w * d) as usize).map(|i| roads.iter().map(|r| r[i]).fold(f32::MAX, f32::min)).collect();
    let main_road = roads.pop().expect("main road");
    let cell = move |p: Vec2| {
        let q = (p + HALF).clamp(Vec2::ZERO, Vec2::new(w as f32 - 1.0, d as f32 - 1.0));
        (q.y as u32 * w + q.x as u32) as usize
    };

    // Landmarks and buildings.
    let my = b.height(mill.x, mill.y);
    b.shape(|p, h| h + (my - h) * (1.0 - smoothstep(8.5, 11.0, p.distance(mill))));
    let facing = yaw_to(o - mill);
    b.put("windmill", mill.x, mill.y, facing, 1.0);
    b.landmark("The Old Mill", "mill", mill.x, mill.y);
    let hero = v2(plan.hero) + o;
    b.put("tree_hero", hero.x, hero.y, plan.hero_yaw, 1.0);
    for (a, p, yaw) in plan.houses {
        let p = v2(*p) + o;
        let r = if *a == "barn" { 6.0 } else { 5.0 };
        let y = b.height(p.x, p.y);
        b.shape(|q, h| h + (y - h) * (1.0 - smoothstep(r, r + 4.0, q.distance(p))));
        b.put(a, p.x, p.y, *yaw, 1.0);
        let front = Vec2::new(yaw.sin(), yaw.cos());
        let side = front.perp();
        for (k, prop) in [(2.2, "barrel"), (-2.4, "crate_apples"), (-3.4, "pumpkin_0"), (3.1, "haybale")] {
            let q = p + front * (r - 0.9) + side * (k + b.rng.range(-0.3, 0.3));
            if b.rng.chance(0.75) {
                let turn = yaw + b.rng.range(-0.4, 0.4);
                b.put(prop, q.x, q.y, turn, 1.0);
            }
        }
    }
    let village = v2(plan.village) + o;
    b.landmark("Cider Row", "house", village.x, village.y);
    for (p, yaw) in plan.bridges {
        let p = v2(*p) + o;
        b.put_at("bridge_stone", Vec3::new(p.x, WATER + 1.25, p.y), *yaw, 1.0, Vec3::ONE);
        // Bring both banks up to the ends of the deck.
        let dir = Vec2::new(yaw.cos(), -yaw.sin());
        for side in [-1.0, 1.0] {
            let e = p + dir * 7.6 * side;
            b.shape(|q, h| {
                let along = (q - p).dot(dir) * side;
                if along < 5.4 { h } else { h + (WATER + 1.22 - h) * (1.0 - smoothstep(1.7, 4.2, q.distance(e))) }
            });
        }
        b.reserve(p, 7.0);
    }

    if layout == 0 {
        reference_dressing(&mut b, o);
    }

    // Walls along the cobbled road, broken where lanes join.
    let left: Vec<Vec2> = offset(&curve(&main, 1.0), -4.3);
    let right: Vec<Vec2> = offset(&curve(&main, 1.0), 4.4);
    let lane_near = |p: Vec2| plan.lanes.iter().any(|l| curve(&line(l, o), 1.0).iter().any(|q| q.distance(p) < 3.2));
    for (k, side) in [left, right].into_iter().enumerate() {
        let gate = |p: Vec2| fbm(p.x * 0.05 + k as f32 * 31.0, p.y * 0.05, 1, s + 8) < 0.02;
        let near_start = |p: Vec2| layout == 0 && (p.distance(o) < 24.0 || (k == 0 && p.distance(o) < 44.0));
        let blocked: Vec<bool> = side.iter().map(|p| lane_near(*p) || b.under_water(p.x, p.y, 0.3) || !clear_of_solids(&b, *p) || gate(*p) || near_start(*p) || p.distance(arena) < 17.0).collect();
        for run in side.iter().zip(&blocked).collect::<Vec<_>>().split(|(_, b)| **b) {
            let pts: Vec<Vec2> = run.iter().map(|(p, _)| **p).collect();
            if pts.len() > 5 {
                let kind: &[&str] = if fbm(pts[0].x * 0.1, pts[0].y * 0.1, 1, s + 3) > -0.15 { &["wall_stone_0", "wall_stone_1", "wall_stone_2"] } else { &["fence_0", "fence_1"] };
                let len = if kind[0].starts_with('f') { 2.5 } else { 2.0 };
                b.run(kind, &pts, len, |_| false);
            }
        }
    }
    terrace_walls(&mut b, &hill, mill, &to_road, &cell);

    // Orchards: rows along the contour, broken up so they read as planted and then forgotten.
    for (c, r) in plan.orchards {
        let c = v2(*c) + o;
        b.scatter(5.4, |b, p, roll| {
            if p.distance(c) > *r || roll < 0.12 || to_road[cell(p)] < 3.4 || b.slope(p.x, p.y) < 0.90 || !b.is_free(p, 2.1) || b.under_water(p.x, p.y, 0.6) || p.distance(mill) < 13.0 {
                return;
            }
            let hue = fbm(p.x * 0.045, p.y * 0.045, 2, s + 11);
            let asset = if hue < -0.22 { ["tree_gold_0", "tree_gold_1"][b.rng.below(2)] } else if hue > 0.3 { ["tree_orange_0", "tree_orange_1"][b.rng.below(2)] } else { ["tree_red_0", "tree_red_1", "tree_red_2"][b.rng.below(3)] };
            let (yaw, k) = (b.rng.range(0.0, std::f32::consts::TAU), b.rng.range(0.78, 1.08));
            b.put(asset, p.x, p.y, yaw, k);
        });
    }
    // Woods on the rim, thick enough to close the view.
    b.scatter(4.6, |b, p, roll| {
        let edge = p.abs().max_element();
        let wood = smoothstep(HALF - 44.0, HALF - 18.0, edge + fbm(p.x * 0.04, p.y * 0.04, 2, s + 6) * 14.0);
        if roll > wood * 0.85 || to_road[cell(p)] < 5.0 || !b.is_free(p, 1.6) || b.under_water(p.x, p.y, 0.5) {
            return;
        }
        let k = b.rng.f32();
        let asset = if k < 0.45 { ["conifer_0", "conifer_1", "conifer_2"][b.rng.below(3)] } else if k < 0.7 { "tree_scarlet_0" } else if k < 0.85 { "tree_orange_0" } else { "tree_gold_1" };
        let (yaw, k) = (b.rng.range(0.0, std::f32::consts::TAU), b.rng.range(0.85, 1.35));
        b.put(asset, p.x, p.y, yaw, k);
    });
    b.scatter(9.0, |b, p, roll| {
        if roll > 0.42 || to_road[cell(p)] < 2.8 || !b.is_free(p, 0.9) || p.distance(arena) < 18.0 {
            return;
        }
        let near_water = field.distance[cell(p)] < 6.0;
        let k = b.rng.f32();
        let asset = if near_water || k < 0.3 { ["rock_0", "rock_1", "rock_2"][b.rng.below(3)] } else if k < 0.75 { ["shrub_red", "shrub_gold", "shrub_orange"][b.rng.below(3)] } else if k < 0.82 { "haybale" } else { "pumpkin_0" };
        let (yaw, sc) = (b.rng.range(0.0, std::f32::consts::TAU), b.rng.range(0.7, 1.25));
        b.put(asset, p.x, p.y, yaw, sc);
    });
    b.scatter(2.3, |b, p, roll| {
        let d = field.distance[cell(p)];
        if d > 1.8 && d < 4.3 && roll < 0.5 && b.is_free(p, 0.4) {
            let (yaw, k) = (b.rng.range(0.0, std::f32::consts::TAU), b.rng.range(0.5, 1.15));
            let a = ["rock_1", "rock_3", "rock_3", "rock_0"][b.rng.below(4)];
            b.put(a, p.x, p.y, yaw, k);
        } else if d > 2.0 && d < 4.0 && roll > 0.72 {
            b.dress("reeds", p.x, p.y, 0.9, Vec3::ONE);
        }
    });

    threshing_ground(&mut b, arena, &curve(&main, 1.0), &to_road, &cell);
    wayside(&mut b, plan, layout, o, s, &main, arena, &to_road, &cell);
    ground_cover(&mut b, plan, o, s, &to_road, &main_road, &cell);

    for (p, name, asset) in plan.mechanisms {
        let p = v2(p) + o;
        b.put(asset, p.x, p.y, yaw_to(o - p), 1.0);
        b.site(SiteKind::Objective, p.x, p.y, 0.0, name);
        b.landmark(name, "objective", p.x, p.y);
        b.encounter(p.x, p.y, 15.0);
    }
    for t in [0.16, 0.36, 0.55, 0.74] {
        let c = curve(&main, 1.0);
        let p = c[(c.len() as f32 * t) as usize];
        b.encounter(p.x, p.y, 16.0);
    }
    for l in plan.lanes {
        let c = curve(&line(l, o), 1.0);
        let p = c[c.len() / 2];
        b.encounter(p.x, p.y, 14.0);
    }
    let m = v2(plan.merchant) + o;
    b.site(SiteKind::Merchant, m.x, m.y, 0.0, "Tinker's cart");
    b.landmark("Tinker", "merchant", m.x, m.y);
    treasures(&mut b, &to_road, &cell, mill);
    b.site(SiteKind::BossGate, arena.x, arena.y, 0.0, "Harvest bell");
    let ay = b.height(arena.x, arena.y);
    b.level.boss_arena = EncounterArea { center: Vec3::new(arena.x, ay, arena.y), radius: 17.0, spawn_points: vec![] };
    let e = v2(plan.exit) + o;
    b.site(SiteKind::Exit, e.x, e.y, 0.0, "Road to Bellweather");
    b.level.player_start = Vec3::new(o.x, 0.0, o.y);
    b.finish()
}

/// Parallel curve; positive is to the right of travel.
fn offset(c: &[Vec2], d: f32) -> Vec<Vec2> {
    (0..c.len())
        .map(|i| {
            let t = (c[(i + 1).min(c.len() - 1)] - c[i.saturating_sub(1)]).normalize_or(Vec2::Y);
            c[i] + Vec2::new(-t.y, t.x) * d
        })
        .collect()
}

fn clear_of_solids(b: &Builder, p: Vec2) -> bool {
    !b.level.colliders.iter().any(|c| match *c {
        Collider::Cylinder { base, radius, .. } => p.distance(Vec2::new(base.x, base.z)) < radius + 0.7,
        Collider::Box { center, half, .. } => p.distance(Vec2::new(center.x, center.z)) < half.x.hypot(half.z) * 0.85 + 0.4,
        Collider::Ramp { a, b, half_width, .. } => {
            let m = (a + b) * 0.5;
            p.distance(Vec2::new(m.x, m.z)) < half_width + 2.2
        }
    })
}

/// Dry-stone retaining walls on the terrace risers, traced along the contour of the unquantised hill.
fn terrace_walls(b: &mut Builder, hill: &impl Fn(Vec2) -> f32, mill: Vec2, to_road: &[f32], cell: &impl Fn(Vec2) -> usize) {
    for level in [2, 4, 6, 8] {
        let target = (level as f32 - 0.10) * TERRACE;
        let mut pts = vec![];
        for i in 0..400 {
            let a = i as f32 / 400.0 * std::f32::consts::TAU;
            let u = Vec2::new(a.cos(), a.sin());
            let (mut lo, mut hi) = (6.0, 60.0);
            for _ in 0..22 {
                let m = (lo + hi) * 0.5;
                if hill(mill + u * m) > target { lo = m } else { hi = m }
            }
            pts.push(mill + u * lo);
        }
        let skip: Vec<bool> = pts.iter().enumerate().map(|(i, p)| to_road[cell(*p)] < 3.2 || (i / 23 + level) % 6 == 0 || b.under_water(p.x, p.y, 0.5) || p.distance(mill) < 11.0 || !b.level.ground.contains(p.x, p.y)).collect();
        for run in pts.iter().zip(&skip).collect::<Vec<_>>().split(|(_, s)| **s) {
            let run: Vec<Vec2> = run.iter().map(|(p, _)| **p).collect();
            if run.len() > 3 {
                b.run(&["terrace_wall_0", "terrace_wall_1"], &run, 2.0, |_| false);
            }
        }
    }
}

/// Grass, wheat, flowers and fallen leaves.
fn ground_cover(b: &mut Builder, plan: &Plan, o: Vec2, s: u32, to_road: &[f32], main: &[f32], cell: &impl Fn(Vec2) -> usize) {
    let fields: Vec<(Vec2, f32)> = plan.fields.iter().map(|(c, r)| (v2(*c) + o, *r)).collect();
    b.scatter(0.85, |b, p, roll| {
        if p.abs().max_element() > HALF - 22.0 || b.under_water(p.x, p.y, 0.25) {
            return;
        }
        let d = to_road[cell(p)];
        let crop = fields.iter().any(|(c, r)| p.distance(*c) + fbm(p.x * 0.2, p.y * 0.2, 2, s + 4) * 3.0 < *r - 0.6);
        let shade = b.rng.range(0.86, 1.1);
        if crop {
            if d > 1.8 {
                let a = ["wheat_0", "wheat_1", "wheat_2"][b.rng.below(3)];
                b.dress(a, p.x, p.y, shade, Vec3::splat(shade));
            }
            return;
        }
        let on_main = main[cell(p)];
        if d < 1.5 || on_main < 3.0 {
            return;
        }
        let lush = fbm(p.x * 0.09, p.y * 0.09, 3, s + 31) + if on_main < 5.2 { 0.4 } else { 0.0 };
        if roll > 0.42 + lush * 0.9 {
            return;
        }
        let k = b.rng.f32();
        let warm = Vec3::new(1.0, 0.94 + 0.12 * b.rng.f32(), 0.9) * shade;
        if k < 0.05 {
            b.dress("flowers_white", p.x, p.y, shade, Vec3::ONE);
        } else if k < 0.09 {
            b.dress("fern", p.x, p.y, shade, Vec3::ONE);
        } else if k < 0.24 && on_main < 7.5 {
            let a = ["wheat_0", "wheat_1", "wheat_2"][b.rng.below(3)];
            b.dress(a, p.x, p.y, shade * 0.8, warm);
        } else {
            let a = ["grass_0", "grass_1", "grass_2"][b.rng.below(3)];
            let k = b.rng.range(0.75, 1.3);
            b.dress(a, p.x, p.y, k, warm);
        }
    });
    b.scatter(3.4, |b, p, roll| {
        if p.abs().max_element() < HALF - 22.0 && roll < 0.36 && !b.under_water(p.x, p.y, 0.1) {
            let a = ["leafpile_0", "leafpile_1"][b.rng.below(2)];
            b.dress(a, p.x, p.y, 1.0, Vec3::ONE);
        } else if roll > 0.985 && to_road[cell(p)] > 2.0 {
            let a = ["mushroom_red", "mushroom_brown"][b.rng.below(2)];
            b.dress(a, p.x, p.y, 1.1, Vec3::ONE);
        }
    });
}

fn treasures(b: &mut Builder, to_road: &[f32], cell: &impl Fn(Vec2) -> usize, mill: Vec2) {
    let mut rng = b.rng.fork("treasure");
    let mut found: Vec<Vec2> = vec![];
    let mut place = |b: &mut Builder, kind: SiteKind, name: &str, lo: f32, hi: f32| {
        for _ in 0..600 {
            let p = Vec2::new(rng.range(-115.0, 115.0), rng.range(-100.0, 80.0));
            let d = to_road[cell(p)];
            if d < lo || d > hi || b.slope(p.x, p.y) < 0.93 || !b.is_free(p, 1.2) || b.under_water(p.x, p.y, 0.6) || p.distance(mill) < 12.0 || found.iter().any(|q| q.distance(p) < 24.0) {
                continue;
            }
            found.push(p);
            b.reserve(p, 1.2);
            let yaw = rng.range(0.0, std::f32::consts::TAU);
            b.site(kind, p.x, p.y, yaw, name);
            return;
        }
    };
    for _ in 0..4 {
        place(b, SiteKind::Chest, "Orchard chest", 2.4, 9.0);
    }
    for _ in 0..2 {
        place(b, SiteKind::LargeChest, "Harvest coffer", 5.0, 22.0);
    }
    place(b, SiteKind::SacrificeShrine, "Shrine of the Last Fruit", 3.0, 14.0);
    place(b, SiteKind::ChallengeShrine, "Threshing stone", 3.0, 16.0);
    place(b, SiteKind::ItemChoice, "Offering table", 3.0, 18.0);
    place(b, SiteKind::Recycler, "Cider still", 3.0, 14.0);
    place(b, SiteKind::Secret, "Forgotten cache", 12.0, 60.0);
    for _ in 0..12 {
        place(b, SiteKind::Breakable, "Apple barrel", 2.2, 8.0);
    }
}

/// Hand-placed foreground for the composition of the reference image.
fn reference_dressing(b: &mut Builder, o: Vec2) {
    let wall = |b: &mut Builder, pts: &[[f32; 2]], kind: &[&str], len: f32| {
        let l = line(pts, o);
        b.run(kind, &curve(&l, 0.5), len, |_| false);
    };
    let stone = ["wall_stone_0", "wall_stone_1", "wall_stone_2"];
    wall(b, &[[4.6, -4.6], [4.9, -9.0], [5.3, -13.0]], &stone, 2.0);
    wall(b, &[[5.3, -15.0], [5.0, -20.0], [5.9, -30.0], [7.4, -40.0]], &stone, 2.0);
    wall(b, &[[6.7, -14.2], [9.6, -17.6], [12.8, -21.0]], &["fence_0", "fence_1"], 2.5);
    wall(b, &[[-4.4, -19.6], [-4.0, -26.0], [-2.8, -34.0]], &stone, 2.0);
    for (a, x, z, yaw, k) in [
        ("crate_apples", 4.15, -9.3, 0.25, 1.25), ("pumpkin_2", 4.05, -7.2, 0.4, 1.05), ("pumpkin_1", 3.75, -6.3, 1.4, 0.9), ("pumpkin_1", 4.3, -6.0, 2.4, 0.7),
        ("rock_2", -5.0, -6.2, 0.5, 0.8), ("rock_0", -4.7, -8.6, 1.9, 0.8), ("rock_1", -5.6, -3.6, 2.2, 1.1), ("rock_0", -5.2, -11.6, 2.7, 0.7), ("rock_2", -4.6, -1.4, 1.2, 0.8),
        ("tree_red_1", -24.0, -36.5, 0.0, 0.95), ("tree_red_0", -16.5, -35.5, 1.0, 0.8), ("tree_gold_0", -31.0, -36.0, 2.0, 1.0), ("tree_red_2", -12.0, -37.0, 2.2, 0.75), ("tree_orange_0", -9.5, -50.0, 0.6, 0.8),
        ("tree_scarlet_0", 24.5, -71.0, 0.0, 1.0), ("tree_red_1", 9.0, -72.0, 0.8, 1.0), ("haystack", 13.0, -29.0, 0.0, 1.0), ("cart", -20.5, -22.0, 0.9, 1.0), ("signpost", -4.7, -15.0, 0.9, 1.0),
    ] {
        b.put(a, x + o.x, z + o.y, yaw, k);
    }
    for i in 0..150 {
        // Tall wheat frames both lower corners.
        let left = i % 3 == 0;
        let (x, z) = if left { (b.rng.range(-4.9, -3.6), b.rng.range(-13.0, 1.5)) } else { (b.rng.range(3.0, 6.4), b.rng.range(-5.6, 1.5)) };
        let a = ["wheat_0", "wheat_1", "wheat_2", "grass_1"][b.rng.below(4)];
        let k = b.rng.range(0.55, 0.85);
        let p = Vec2::new(x, z) + o;
        if !b.under_water(p.x, p.y, 0.3) {
            b.dress(a, p.x, p.y, k, Vec3::ONE);
        }
    }
}

/// The Harvest Warden's threshing ground: a worn round floor, a broken ring of sheaves, hay ricks, a low wall and carts at its
/// edge, two entrances on the road side, the harvest bell on the far rim and tall banner poles that show it from afar.
/// Everything stands outside the boss radius, so the floor stays clear for the fight.
fn threshing_ground(b: &mut Builder, arena: Vec2, main: &[Vec2], to_road: &[f32], cell: &impl Fn(Vec2) -> usize) {
    use std::f32::consts::{PI, TAU};
    let nearest = main.iter().copied().min_by(|a, c| a.distance(arena).total_cmp(&c.distance(arena))).unwrap_or(arena + Vec2::Y);
    let toward = nearest - arena;
    let a0 = toward.y.atan2(toward.x);
    let near_gate = |a: f32| [a0 - 0.6, a0 + 0.6].iter().any(|e| ((a - e + PI).rem_euclid(TAU) - PI).abs() < 0.3);
    let at = |a: f32, r: f32| arena + Vec2::new(a.cos(), a.sin()) * r;
    let ok = |b: &Builder, p: Vec2| !b.under_water(p.x, p.y, 0.4) && b.is_free(p, 0.8) && b.slope(p.x, p.y) > 0.9 && to_road[cell(p)] > 1.8;
    // Low wall and sheaves: pieces round the rim with breaks, none at the two entrances.
    let n = 46;
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        if near_gate(a) {
            continue;
        }
        let k = b.rng.f32();
        if k < 0.22 {
            continue;
        }
        let p = at(a, 19.4);
        if !ok(b, p) {
            continue;
        }
        if k < 0.62 {
            let t = Vec2::new(-a.sin(), a.cos());
            let w = ["wall_stone_0", "wall_stone_1", "wall_stone_2"][b.rng.below(3)];
            b.put(w, p.x, p.y, (-t.y).atan2(t.x), 1.0);
        } else {
            let q = at(a, 18.4);
            let yaw = b.rng.range(0.0, TAU);
            b.put("haybale", q.x, q.y, yaw, 0.9);
            for _ in 0..3 {
                let d = Vec2::new(b.rng.range(-0.9, 0.9), b.rng.range(-0.9, 0.9));
                let sc = b.rng.range(1.1, 1.5);
                b.dress("wheat_1", q.x + d.x, q.y + d.y, sc, Vec3::ONE);
            }
        }
    }
    // Hay ricks and carts a little further out, grouped on the sides away from the entrances.
    for i in 0..14 {
        let a = i as f32 / 14.0 * TAU + 0.11;
        if near_gate(a) || b.rng.chance(0.35) {
            continue;
        }
        let p = at(a, 22.5 + b.rng.range(-1.0, 1.5));
        if !ok(b, p) {
            continue;
        }
        let yaw = b.rng.range(0.0, TAU);
        if i % 4 == 1 {
            let jitter = b.rng.range(-0.3, 0.3);
            b.put("cart", p.x, p.y, a + PI / 2.0 + jitter, 1.0);
            let q = p + Vec2::new(a.cos(), a.sin()) * 2.4;
            b.put("crate_apples", q.x, q.y, yaw, 1.0);
        } else {
            let k = b.rng.range(1.25, 1.7);
            b.put("haystack", p.x, p.y, yaw, k);
        }
    }
    // The harvest bell on the rim opposite the road, and a ring of tall banner poles round the ground.
    let ab = a0 + PI;
    let bell = at(ab, 20.6);
    b.put("bw_bell_frame", bell.x, bell.y, yaw_to(arena - bell), 1.0);
    b.landmark("Harvest bell", "objective", arena.x, arena.y);
    for k in 0..9 {
        let a = ab + (k as f32 + 0.5) / 9.0 * TAU;
        let p = at(a, 20.8);
        if !near_gate(a) && ok(b, p) {
            b.put("bw_banner", p.x, p.y, yaw_to(arena - p), 1.0);
        }
    }
}

/// Something to meet every 25 to 35 m along the roads and lanes: field corners with sheaves, apple carts, wells, wayside shrines,
/// gates in walls, and hedges along field borders. Spacing and kind follow noise, so stretches cluster and others stay empty.
#[allow(clippy::too_many_arguments)]
fn wayside(b: &mut Builder, plan: &Plan, layout: u32, o: Vec2, s: u32, main: &[Vec2], arena: Vec2, to_road: &[f32], cell: &impl Fn(Vec2) -> usize) {
    use std::f32::consts::TAU;
    let mut paths: Vec<Vec<Vec2>> = vec![curve(main, 1.0)];
    paths.extend(plan.lanes.iter().map(|l| curve(&line(l, o), 1.0)));
    let free = |b: &Builder, p: Vec2, r: f32| {
        to_road[cell(p)] > 3.6
            && p.distance(arena) > 26.0
            && !(layout == 0 && p.distance(o) < 62.0)
            && !b.under_water(p.x, p.y, 0.5)
            && b.slope(p.x, p.y) > 0.93
            && b.is_free(p, r)
    };
    for path in &paths {
        let mut i = 14usize;
        let mut kind_pick = 0usize;
        while i + 6 < path.len() {
            let q = path[i];
            let t = (path[i + 3] - path[i - 3]).normalize_or(Vec2::X);
            let nrm = Vec2::new(-t.y, t.x);
            let mood = fbm(q.x * 0.03 + 17.0, q.y * 0.03, 2, s + 41);
            // Clearings where the noise is low; clusters (a second feature close behind) where it is high.
            let step = if mood > 0.22 { 11 + b.rng.below(6) } else { 25 + b.rng.below(11) };
            let skip = mood < -0.12 && b.rng.chance(0.7);
            if !skip {
                let side = if b.rng.chance(0.5) { 1.0 } else { -1.0 };
                let p = q + nrm * side * b.rng.range(5.0, 9.0);
                if free(b, p, 3.0) {
                    kind_pick = (kind_pick + 1 + b.rng.below(3)) % 6;
                    let yaw = yaw_to(-nrm * side);
                    match kind_pick {
                        0 => {
                            b.put("haystack", p.x, p.y, yaw, 1.0);
                            for _ in 0..3 {
                                let d = p + Vec2::new(b.rng.range(-3.2, 3.2), b.rng.range(-3.2, 3.2));
                                if d.distance(p) > 2.4 && free(b, d, 1.0) {
                                    let yw = b.rng.range(0.0, TAU);
                                    b.put("haybale", d.x, d.y, yw, 1.0);
                                }
                            }
                            for _ in 0..8 {
                                let d = p + Vec2::new(b.rng.range(-4.0, 4.0), b.rng.range(-4.0, 4.0));
                                let sc = b.rng.range(1.1, 1.5);
                                b.dress("wheat_0", d.x, d.y, sc, Vec3::ONE);
                            }
                        }
                        1 => {
                            b.put("cart", p.x, p.y, yaw + 1.57, 1.0);
                            for (dx, dy) in [(2.1, 0.4), (2.6, -0.5)] {
                                let d = p + Vec2::new(dx, dy);
                                if free(b, d, 0.5) {
                                    b.put("crate_apples", d.x, d.y, yaw, 1.0);
                                }
                            }
                        }
                        2 => {
                            b.put("well", p.x, p.y, yaw, 1.0);
                            for (dx, dy) in [(1.9, 0.6), (-1.7, 1.3)] {
                                let d = p + Vec2::new(dx, dy);
                                if free(b, d, 0.5) {
                                    b.put("barrel", d.x, d.y, yaw, 1.0);
                                }
                            }
                        }
                        3 => {
                            b.put("signpost", p.x, p.y, yaw, 1.15);
                            for (k, a) in ["rock_1", "rock_0", "pumpkin_1"].into_iter().enumerate() {
                                let d = p + Vec2::new(-1.0 + k as f32 * 0.9, 0.9);
                                if free(b, d, 0.4) {
                                    b.put(a, d.x, d.y, yaw, 0.8);
                                }
                            }
                            for k in 0..3 {
                                let d = p + Vec2::new(b.rng.range(-2.0, 2.0), b.rng.range(-2.0, 2.0));
                                if free(b, d, 0.8) {
                                    let a = ["shrub_red", "shrub_gold", "shrub_orange"][k];
                                    b.put(a, d.x, d.y, yaw, 1.0);
                                }
                            }
                        }
                        4 => {
                            // A wall with a gate gap, running along the path.
                            for k in -3..=3 {
                                if k == 0 {
                                    continue;
                                }
                                let d = p + t * (k as f32 * 2.0 + if k > 0 { 0.6 } else { -0.6 });
                                if free(b, d, 0.7) {
                                    let w = ["wall_stone_0", "wall_stone_1", "wall_stone_2"][b.rng.below(3)];
                                    b.put(w, d.x, d.y, (-t.y).atan2(t.x), 1.0);
                                }
                            }
                            for e in [-1.0f32, 1.0] {
                                let d = p + t * e * 1.5;
                                if free(b, d, 0.4) {
                                    b.put("signpost", d.x, d.y, yaw, 0.9);
                                }
                            }
                        }
                        _ => {
                            b.put("tree_hero", p.x, p.y, yaw, 0.6);
                            b.put("barrel", (p + t * 2.4).x, (p + t * 2.4).y, yaw, 1.0);
                        }
                    }
                }
            }
            i += step;
        }
    }
    // Hedges along field borders, with gaps where the noise opens them.
    for (c, r) in plan.fields {
        let c = v2(*c) + o;
        let n = (TAU * r / 1.7) as usize;
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            let gap = fbm(a.cos() * 2.0 + c.x * 0.1, a.sin() * 2.0 + c.y * 0.1, 1, s + 57) < -0.05;
            if gap {
                continue;
            }
            let p = c + Vec2::new(a.cos(), a.sin()) * (r + 0.6);
            if free(b, p, 0.9) {
                let asset = ["shrub_red", "shrub_gold", "shrub_orange"][b.rng.below(3)];
                let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(1.3, 1.7));
                b.put(asset, p.x, p.y, yaw, sc);
            }
        }
    }
}
