//! Bellweather Village: a dusk festival town. Tall timber houses stand wall to wall along cobbled streets, round a market
//! square and the tower plaza; a canal runs between walled quays with a lane on each bank; a bell tower closes the main
//! street; the festival ground at the town's edge is ringed with stands, tents, striped poles and banners.
//!
//! Layout 0 puts the tower square north of the start, the canal across the town and a loop of streets round the
//! square. Layout 1 is a canal ring round a market island. Layout 2 climbs terraces to the tower. Houses are laid along
//! each street from the street itself (see `lay_row`), so the seed changes their rhythm and widths; the walk-in shells, the
//! tower, the mill and the festival ground are placed by hand. Walk-in shells keep their doorway centred on a navigation
//! cell: a 1.6 m gap between cell centres is otherwise shut by the navigation clearance.

use crate::builder::*;
use crate::nav::nearest_walkable;
use crate::noise::fbm;
use crate::*;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const HALF: f32 = 170.0;
/// Canal surface and half-width of its water.
const WATER: f32 = -0.6;
const CANAL: f32 = 2.4;
/// The festival ground is flat inside this radius; stands and poles stand just outside it.
const ARENA_R: f32 = 25.0;
/// Gallery deck length (8.8 m) plus a stair's run (6 m) on each side.
const GALLERY_HALF: f32 = 4.4;
const STAIR_RUN: f32 = 6.0;
/// Distance from a street's centreline to the front of the houses along it.
const FRONT: f32 = 3.8;
const MAIN_HALF: f32 = 3.3;
const SIDE_HALF: f32 = 2.8;
const LANE_HALF: f32 = 2.4;
/// Centre of a quay lane from the canal's centreline: the quay wall stands at 3.3 m.
const LANE: f32 = 5.9;
/// Offset of a back street from the street it runs behind.
const BACK: f32 = 17.0;
/// Depth of the canal's water at its middle.
const CANAL_DEPTH: f32 = 2.2;

/// Facade types: model, width along the street and depth (matching assets_src/blender/bellweather.py and footprint.rs).
struct Kind {
    asset: &'static str,
    w: f32,
    d: f32,
    weight: f32,
}

const KINDS: [Kind; 6] = [
    Kind {
        asset: "bw_house_a",
        w: 7.1,
        d: 5.8,
        weight: 3.0,
    },
    Kind {
        asset: "bw_house_b",
        w: 5.85,
        d: 5.1,
        weight: 3.0,
    },
    Kind {
        asset: "bw_house_c",
        w: 4.25,
        d: 6.1,
        weight: 3.0,
    },
    Kind {
        asset: "bw_house_d",
        w: 7.35,
        d: 5.6,
        weight: 1.2,
    },
    Kind {
        asset: "bw_house_e",
        w: 8.65,
        d: 5.7,
        weight: 1.0,
    },
    Kind {
        asset: "bw_house_f",
        w: 5.62,
        d: 6.44,
        weight: 2.0,
    },
];

/// Wall and roof colour multipliers, one per house.
const TINTS: [[f32; 3]; 8] = [
    [1.0, 1.0, 1.0],
    [1.04, 0.9, 0.82],
    [0.86, 0.96, 1.06],
    [0.98, 1.06, 0.86],
    [1.08, 0.95, 0.72],
    [0.92, 0.86, 1.02],
    [1.0, 0.82, 0.78],
    [0.9, 1.0, 0.94],
];

struct Plan {
    start: [f32; 2],
    /// Terraces climbing north: heights come from `terrace()` instead of the rolling base.
    hillside: bool,
    /// Streets, each with houses along both sides. Street 0 is the main road from the start.
    streets: &'static [&'static [[f32; 2]]],
    /// Canal centrelines; each is crossed by the bridges and the gallery.
    canal: &'static [&'static [[f32; 2]]],
    bridges: &'static [[f32; 2]],
    /// Upper walkway across the canal, snapped to the nearest canal point.
    gallery: [f32; 2],
    square: [f32; 2],
    square_r: f32,
    plaza: [f32; 2],
    tower: [f32; 2],
    arena: [f32; 2],
    /// Where the festival ground meets its road; the rim there stays open.
    arena_entry: [f32; 2],
    /// Walk-in buildings: model, position, and quarter turns of yaw (the door faces +Z at zero). Each stands in a street
    /// front with its door on the street, so the position is the street's x or y offset by half the shell's depth plus FRONT.
    interiors: &'static [(&'static str, [f32; 2], f32)],
    mill: [f32; 2],
    mill_faces: [f32; 2],
    /// Bell hints: the frame stands at the street side nearest each hint.
    bells: [([f32; 2], &'static str); 3],
    merchant: [f32; 2],
    exit: [f32; 2],
    encounters: &'static [[f32; 2]],
}

const PLANS: [Plan; 3] = [
    Plan {
        start: [0.0, 46.0],
        hillside: false,
        streets: &[
            &[[0.0, 50.0], [0.0, 22.0], [0.0, -4.0]],
            &[[0.0, -28.0], [0.0, -36.0], [0.0, -46.0], [0.0, -54.0]],
            &[
                [-10.0, -18.0],
                [-26.0, -20.0],
                [-31.0, -30.0],
                [-31.0, -40.0],
                [-31.0, -48.0],
                [-26.0, -55.0],
                [-9.0, -56.0],
            ],
            &[
                [10.0, -18.0],
                [26.0, -20.0],
                [31.0, -30.0],
                [31.0, -40.0],
                [31.0, -48.0],
                [26.0, -55.0],
                [9.0, -56.0],
            ],
            &[[0.0, 30.0], [-24.0, 30.0], [-44.0, 24.0], [-54.0, 18.0]],
            &[
                [0.0, 30.0],
                [24.0, 30.0],
                [44.0, 24.0],
                [52.0, 8.0],
                [44.0, -12.0],
                [31.0, -30.0],
            ],
        ],
        canal: &[&[
            [-110.0, -44.0],
            [-60.0, -41.0],
            [-31.0, -41.0],
            [0.0, -41.0],
            [31.0, -41.0],
            [60.0, -41.0],
            [110.0, -44.0],
        ]],
        bridges: &[[0.0, -41.0], [-31.0, -41.0], [31.0, -41.0]],
        gallery: [-60.0, -41.0],
        square: [0.0, -16.0],
        square_r: 12.0,
        plaza: [0.0, -56.0],
        tower: [0.0, -66.0],
        arena: [-80.0, 16.0],
        arena_entry: [-54.0, 18.0],
        interiors: &[
            ("bw_bakery", [-6.3, 10.5], 1.0),
            ("bw_tavern", [6.8, 14.5], -1.0),
            ("bw_workshop", [-6.3, 40.5], 1.0),
        ],
        mill: [-46.0, -34.0],
        mill_faces: [-46.0, -41.0],
        bells: [
            ([-8.0, -28.0], "Market Bell"),
            ([-40.0, -46.0], "Lock Bell"),
            ([8.0, -62.0], "Tower Bell"),
        ],
        merchant: [8.0, -6.0],
        exit: [-70.0, -62.0],
        encounters: &[
            [0.0, -16.0],
            [0.0, 8.0],
            [-22.0, -22.0],
            [22.0, -22.0],
            [-12.0, -62.0],
            [12.0, -62.0],
            [-60.0, -28.0],
            [-40.0, 24.0],
        ],
    },
    Plan {
        start: [0.0, 46.0],
        hillside: false,
        streets: &[
            &[
                [0.0, 50.0],
                [0.0, 34.0],
                [0.0, 23.0],
                [0.0, 12.0],
                [0.0, -4.0],
            ],
            &[
                [0.0, -16.0],
                [0.0, -30.0],
                [0.0, -39.0],
                [0.0, -50.0],
                [0.0, -60.0],
            ],
            &[
                [9.0, -62.0],
                [20.0, -60.0],
                [46.0, -44.0],
                [60.0, -30.0],
                [64.0, -17.0],
            ],
            &[[0.0, 50.0], [24.0, 48.0], [40.0, 36.0], [42.0, 10.0]],
            &[[-6.0, 44.0], [-22.0, 32.0], [-36.0, 14.0], [-38.0, 4.0]],
        ],
        canal: &[
            &[[31.0, -8.0], [21.9, 13.9], [0.0, 23.0]],
            &[[0.0, 23.0], [-21.9, 13.9], [-31.0, -8.0]],
            &[[-31.0, -8.0], [-21.9, -29.9], [0.0, -39.0]],
            &[[0.0, -39.0], [21.9, -29.9], [31.0, -8.0]],
        ],
        bridges: &[[0.0, 23.0], [0.0, -39.0]],
        gallery: [21.9, -29.9],
        square: [0.0, -8.0],
        square_r: 11.0,
        plaza: [0.0, -62.0],
        tower: [0.0, -72.0],
        arena: [64.0, 8.0],
        arena_entry: [40.0, 8.0],
        interiors: &[
            ("bw_bakery", [-6.3, 37.5], 1.0),
            ("bw_tavern", [6.8, 37.5], -1.0),
            ("bw_workshop", [-6.3, 8.5], 1.0),
        ],
        mill: [-40.0, -8.0],
        mill_faces: [-31.0, -8.0],
        bells: [
            ([-6.0, -22.0], "Island Bell"),
            ([-30.0, 6.0], "Mill Bell"),
            ([30.0, -54.0], "Plaza Bell"),
        ],
        merchant: [-6.0, 2.0],
        exit: [34.0, -84.0],
        encounters: &[
            [0.0, -8.0],
            [0.0, 30.0],
            [-30.0, -30.0],
            [30.0, -60.0],
            [40.0, 20.0],
            [-40.0, -2.0],
            [-12.0, -28.0],
            [10.0, 10.0],
        ],
    },
    Plan {
        start: [0.0, 58.0],
        hillside: true,
        streets: &[
            &[
                [0.0, 62.0],
                [0.0, 44.0],
                [0.0, 26.0],
                [0.0, 12.0],
                [0.0, -8.0],
            ],
            &[
                [-6.0, -8.0],
                [-20.0, -14.0],
                [-30.0, -30.0],
                [-38.0, -46.0],
                [-38.0, -60.0],
                [-24.0, -72.0],
                [-8.0, -78.0],
            ],
            &[
                [6.0, -8.0],
                [20.0, -14.0],
                [30.0, -30.0],
                [38.0, -46.0],
                [38.0, -60.0],
                [24.0, -72.0],
                [8.0, -78.0],
            ],
            &[[-38.0, -46.0], [-48.0, -45.0], [-56.0, -44.0]],
        ],
        canal: &[&[
            [-110.0, 26.0],
            [-60.0, 26.0],
            [-20.0, 26.0],
            [20.0, 26.0],
            [60.0, 26.0],
            [110.0, 26.0],
        ]],
        bridges: &[[0.0, 26.0]],
        gallery: [-44.0, 26.0],
        square: [0.0, -8.0],
        square_r: 11.0,
        plaza: [0.0, -78.0],
        tower: [0.0, -88.0],
        arena: [-72.0, -42.0],
        arena_entry: [-44.0, -44.0],
        interiors: &[
            ("bw_bakery", [-6.3, 44.5], 1.0),
            ("bw_tavern", [6.8, 50.5], -1.0),
            ("bw_workshop", [-6.3, 54.5], 1.0),
        ],
        mill: [-22.0, 34.0],
        mill_faces: [-22.0, 26.0],
        bells: [
            ([-16.0, -44.0], "Terrace Bell"),
            ([-24.0, 40.0], "Mill Bell"),
            ([8.0, -84.0], "Summit Bell"),
        ],
        merchant: [8.0, 4.0],
        exit: [34.0, -96.0],
        encounters: &[
            [0.0, -8.0],
            [0.0, 40.0],
            [-30.0, -30.0],
            [30.0, -30.0],
            [-38.0, -62.0],
            [38.0, -62.0],
            [0.0, -78.0],
            [-30.0, 8.0],
        ],
    },
];

fn v2(p: [f32; 2]) -> Vec2 {
    Vec2::from(p)
}

fn ctl(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|p| v2(*p)).collect()
}

/// Smooth centreline through control points.
fn spline(points: &[[f32; 2]]) -> Vec<Vec2> {
    curve(&ctl(points), 1.0)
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

/// Closest sample of the polylines to `p`, and the unit tangent there. Where lines meet, the tangents of every
/// sample within a metre are averaged, so a crossing at a joint between two arcs keeps the line's direction.
fn nearest(lines: &[Vec<Vec2>], p: Vec2) -> (Vec2, Vec2) {
    let mut at = (f32::MAX, Vec2::ZERO);
    for l in lines {
        for q in l {
            let d = q.distance_squared(p);
            if d < at.0 {
                at = (d, *q);
            }
        }
    }
    let mut tan = Vec2::ZERO;
    for l in lines {
        for i in 0..l.len() {
            if l[i].distance_squared(at.1) < 1.0 {
                tan += (l[(i + 1).min(l.len() - 1)] - l[i.saturating_sub(1)]).normalize_or_zero();
            }
        }
    }
    (at.1, tan.normalize_or(Vec2::X))
}

/// Yaw that turns the model's front (+Z) along `d`.
fn yaw_z(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}

/// Yaw that turns the model's local X axis along `d`.
fn yaw_x(d: Vec2) -> f32 {
    (-d.y).atan2(d.x)
}

fn angle_gap(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

/// Model-space offset `(x, z)` rotated into the world for a building at `o` turned by `yaw`.
fn local(o: Vec2, yaw: f32, x: f32, z: f32) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    o + Vec2::new(x * c + z * s, -x * s + z * c)
}

/// Doorway centre on a navigation cell centre: the lateral coordinate of a door at quarter turn `q` is x or z.
fn snap_door(p: Vec2, q: f32) -> Vec2 {
    if (q as i32).rem_euclid(2) == 0 {
        Vec2::new(p.x.floor() + 0.5, p.y)
    } else {
        Vec2::new(p.x, p.y.floor() + 0.5)
    }
}

/// Oriented footprint of a building on the ground plane: `hx` along its local X, `hz` along its local Z.
struct Obb {
    c: Vec2,
    yaw: f32,
    hx: f32,
    hz: f32,
}

impl Obb {
    fn axes(&self) -> [Vec2; 2] {
        let (s, c) = self.yaw.sin_cos();
        [Vec2::new(c, -s), Vec2::new(s, c)]
    }

    fn contains(&self, p: Vec2, pad: f32) -> bool {
        let d = p - self.c;
        let [ax, az] = self.axes();
        d.dot(ax).abs() <= self.hx + pad && d.dot(az).abs() <= self.hz + pad
    }

    /// Separating-axis test; `shrink` lets neighbours overlap by that much without counting.
    fn overlaps(&self, o: &Obb, shrink: f32) -> bool {
        let (a, b) = (self.axes(), o.axes());
        let d = o.c - self.c;
        for ax in a.iter().chain(b.iter()) {
            let pa = self.hx * ax.dot(a[0]).abs() + self.hz * ax.dot(a[1]).abs();
            let pb = o.hx * ax.dot(b[0]).abs() + o.hz * ax.dot(b[1]).abs();
            if d.dot(*ax).abs() > pa + pb - shrink {
                return false;
            }
        }
        true
    }
}

/// Level the ground under a building to `y`, blending out over two metres past its walls.
fn level_rect(b: &mut Builder, o: &Obb, y: f32) {
    let [ax, az] = o.axes();
    b.shape(|p, h| {
        let d = p - o.c;
        let q = Vec2::new(d.dot(ax).abs() - o.hx, d.dot(az).abs() - o.hz);
        h + (y - h) * (1.0 - smoothstep(0.6, 2.6, q.max(Vec2::ZERO).length()))
    });
}

/// Ground the houses may not stand on, and the houses already standing.
struct Town {
    to_road: Vec<f32>,
    canal: Vec<f32>,
    w: u32,
    d: u32,
    blocks: Vec<(Vec2, f32)>,
    placed: Vec<Obb>,
    /// Centre, yaw and facade type of every house.
    homes: Vec<(Vec2, f32, usize)>,
    /// Alleys and yards left between houses: point on the street, street tangent, side normal, gap width.
    gaps: Vec<(Vec2, Vec2, Vec2, f32)>,
}

impl Town {
    fn cell(&self, p: Vec2) -> usize {
        let q = (p + HALF).clamp(
            Vec2::ZERO,
            Vec2::new(self.w as f32 - 1.0, self.d as f32 - 1.0),
        );
        (q.y as u32 * self.w + q.x as u32) as usize
    }

    /// Whether a house here keeps off roads, water, the quays and the landmarks, and clear of its neighbours.
    fn fits(&self, _b: &Builder, o: &Obb) -> bool {
        for (sx, sz) in [
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, 0.0),
        ] {
            let p = local(o.c, o.yaw, sx * o.hx, sz * o.hz);
            let i = self.cell(p);
            if p.abs().max_element() > HALF - 9.0
                || self.to_road[i] < 3.3
                || self.canal[i] < 4.4
                || self.blocks.iter().any(|(c, r)| c.distance(p) < *r)
            {
                return false;
            }
        }
        !self.placed.iter().any(|q| q.overlaps(o, 0.25))
    }

    fn covered(&self, p: Vec2) -> bool {
        self.placed.iter().any(|q| q.contains(p, 0.3))
    }

    /// Put a house in if it fits and its front stands on level enough ground.
    fn place(&mut self, b: &mut Builder, k: usize, o: Obb) -> bool {
        if !self.fits(b, &o) {
            return false;
        }
        let kd = &KINDS[k];
        let ys: Vec<f32> = [-1.0, 0.0, 1.0]
            .iter()
            .map(|sx| {
                let p = local(o.c, o.yaw, sx * o.hx, o.hz);
                b.height(p.x, p.y)
            })
            .collect();
        let (lo, hi) = (
            ys.iter().cloned().fold(f32::MAX, f32::min),
            ys.iter().cloned().fold(f32::MIN, f32::max),
        );
        if hi - lo > 1.15 {
            return false;
        }
        let t = TINTS[b.rng.below(TINTS.len())];
        b.put_at(
            kd.asset,
            Vec3::new(o.c.x, lo, o.c.y),
            o.yaw,
            1.0,
            Vec3::from(t),
        );
        self.homes.push((o.c, o.yaw, k));
        self.placed.push(o);
        true
    }
}

/// Facade types in a random order weighted by `weight`.
fn kind_order(b: &mut Builder) -> Vec<usize> {
    let mut pool: Vec<usize> = (0..KINDS.len()).collect();
    let mut out = vec![];
    while !pool.is_empty() {
        let w: Vec<f32> = pool.iter().map(|&k| KINDS[k].weight).collect();
        let i = b.rng.weighted(&w);
        out.push(pool.remove(i));
    }
    out
}

/// Gap to leave after a house: mostly none, sometimes a 2.7 m alley, now and then a 5.5 m yard.
fn next_gap(b: &mut Builder) -> f32 {
    let g = b.rng.f32();
    if g < 0.74 {
        0.1
    } else if g < 0.92 {
        2.7
    } else {
        5.5
    }
}

/// Houses along one side of a street, shoulder to shoulder, each turned to face it.
fn lay_row(town: &mut Town, b: &mut Builder, line: &[Vec2], side: f32) {
    let mut cum = vec![0.0f32];
    for w in line.windows(2) {
        cum.push(cum[cum.len() - 1] + w[0].distance(w[1]));
    }
    let total = cum[cum.len() - 1];
    let at = |s: f32| -> (Vec2, Vec2) {
        let i = cum.partition_point(|&c| c < s).clamp(1, line.len() - 1);
        let t = ((s - cum[i - 1]) / (cum[i] - cum[i - 1]).max(1e-4)).clamp(0.0, 1.0);
        let (j0, j1) = (i.saturating_sub(3), (i + 3).min(line.len() - 1));
        (
            line[i - 1].lerp(line[i], t),
            (line[j1] - line[j0]).normalize_or(Vec2::X),
        )
    };
    let mut s = 1.5;
    while s < total - 2.0 {
        let mut done = false;
        for k in kind_order(b) {
            let kd = &KINDS[k];
            let (q, t) = at((s + kd.w * 0.5).min(total));
            let n = Vec2::new(-t.y, t.x) * side;
            let o = Obb {
                c: q + n * (FRONT + kd.d * 0.5),
                yaw: yaw_z(-n),
                hx: kd.w * 0.5,
                hz: kd.d * 0.5,
            };
            if town.place(b, k, o) {
                let gap = next_gap(b);
                if gap > 2.0 {
                    let (g, gt) = at((s + kd.w + gap * 0.5).min(total));
                    town.gaps.push((g, gt, Vec2::new(-gt.y, gt.x) * side, gap));
                }
                s += kd.w + gap;
                done = true;
                break;
            }
        }
        if !done {
            s += 2.0;
        }
    }
}

/// Houses round a square or plaza, fronts on a circle of radius `r_front` about `c`.
fn lay_ring(town: &mut Town, b: &mut Builder, c: Vec2, r_front: f32) {
    let mut a = b.rng.range(0.0, TAU);
    let end = a + TAU - 0.05;
    while a < end {
        let mut done = false;
        for k in kind_order(b) {
            let kd = &KINDS[k];
            let da = 2.0 * (kd.w / (2.0 * r_front)).min(1.0).asin();
            let mid = a + da * 0.5;
            let dir = Vec2::new(mid.cos(), mid.sin());
            let o = Obb {
                c: c + dir * (r_front * (da * 0.5).cos() + kd.d * 0.5),
                yaw: yaw_z(-dir),
                hx: kd.w * 0.5,
                hz: kd.d * 0.5,
            };
            if town.place(b, k, o) {
                let gap = next_gap(b);
                a += da + gap / r_front;
                done = true;
                break;
            }
        }
        if !done {
            a += 2.0 / r_front;
        }
    }
}

/// Whether the ground at `p` is paved or trampled: nothing green grows there.
fn paved(b: &Builder, p: Vec2) -> bool {
    matches!(
        b.level.ground.surface(p.x, p.y),
        Surface::Cobble | Surface::Dirt | Surface::Rock
    )
}

/// Contiguous stretches of `line` whose points satisfy `keep` and that hold at least six points.
fn clip_runs(line: &[Vec2], keep: &dyn Fn(Vec2) -> bool) -> Vec<Vec<Vec2>> {
    let mut out: Vec<Vec<Vec2>> = vec![];
    let mut cur: Vec<Vec2> = vec![];
    for p in line {
        if keep(*p) {
            cur.push(*p);
        } else {
            if cur.len() >= 6 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
        }
    }
    if cur.len() >= 6 {
        out.push(cur);
    }
    out
}

/// Point at arclength `s` along a polyline, with its tangent.
fn along(line: &[Vec2], s: f32) -> (Vec2, Vec2) {
    let mut left = s;
    for (i, w) in line.windows(2).enumerate() {
        let d = w[0].distance(w[1]);
        if left <= d || i + 2 == line.len() {
            let j1 = (i + 4).min(line.len() - 1);
            return (
                w[0].lerp(w[1], (left / d.max(1e-4)).clamp(0.0, 1.0)),
                (line[j1] - line[i.saturating_sub(3)]).normalize_or(Vec2::X),
            );
        }
        left -= d;
    }
    (line[line.len() - 1], Vec2::X)
}

fn length(line: &[Vec2]) -> f32 {
    line.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Distance from `p` to the nearest sample of a polyline.
fn near_line(l: &[Vec2], p: Vec2) -> f32 {
    l.iter().map(|q| q.distance(p)).fold(f32::MAX, f32::min)
}

/// A pocket for a bell frame: set back into a street front, 4.6 m from the road's centre line past its edge, with room round it
/// for houses to close in on three sides. Nearest street samples to `p` are tried first, both sides.
fn bell_spot(
    lines: &[Vec<Vec2>],
    halves: &[f32],
    p: Vec2,
    ok: &dyn Fn(Vec2) -> bool,
) -> Option<(Vec2, Vec2)> {
    let mut samples: Vec<(f32, Vec2, Vec2, f32)> = vec![];
    for (l, h) in lines.iter().zip(halves) {
        for i in (0..l.len()).step_by(2) {
            let d = l[i].distance(p);
            if d < 60.0 {
                let t =
                    (l[(i + 1).min(l.len() - 1)] - l[i.saturating_sub(1)]).normalize_or(Vec2::X);
                samples.push((d, l[i], t, *h));
            }
        }
    }
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, q, t, h) in samples {
        for side in [1.0f32, -1.0] {
            let n = Vec2::new(-t.y, t.x) * side;
            let spot = q + n * (h + 4.6);
            if ok(spot) {
                return Some((spot, -n));
            }
        }
    }
    None
}

/// Grid of distances to the nearest house, kept to `reach` metres.
fn house_field(town: &Town, reach: f32) -> Vec<f32> {
    let mut f = vec![f32::MAX; (town.w * town.d) as usize];
    let r = reach as i32;
    for (c, _, _) in &town.homes {
        let (cx, cz) = ((c.x + HALF) as i32, (c.y + HALF) as i32);
        for z in (cz - r).max(0)..=(cz + r).min(town.d as i32 - 1) {
            for x in (cx - r).max(0)..=(cx + r).min(town.w as i32 - 1) {
                let d = Vec2::new(x as f32 - HALF, z as f32 - HALF).distance(*c);
                let i = (z as u32 * town.w + x as u32) as usize;
                if d < f[i] {
                    f[i] = d;
                }
            }
        }
    }
    f
}

pub fn generate(seed: u64, layout: u32) -> Level {
    let plan = &PLANS[layout as usize % PLANS.len()];
    let mut b = Builder::new(RegionId::Bellweather, seed, layout, HALF);
    let s = b.seed;
    let square = v2(plan.square);
    let sq_r = plan.square_r;
    let plaza = v2(plan.plaza);
    let tower = v2(plan.tower);
    let arena = v2(plan.arena);
    let start = v2(plan.start);
    let mill = v2(plan.mill);

    // Water and the crossings come first: the terrain is levelled around them.
    let canal_lines: Vec<Vec<Vec2>> = plan.canal.iter().map(|l| spline(l)).collect();
    let (g, gt) = nearest(&canal_lines, v2(plan.gallery));
    let gc = Vec2::new(-gt.y, gt.x);
    let gyaw = yaw_z(gc);
    let stair_bottoms = [
        g + gc * (GALLERY_HALF + STAIR_RUN),
        g - gc * (GALLERY_HALF + STAIR_RUN),
    ];
    let bridges: Vec<(Vec2, f32)> = plan
        .bridges
        .iter()
        .map(|p| {
            let (at, t) = nearest(&canal_lines, v2(*p));
            (at, yaw_x(Vec2::new(-t.y, t.x)))
        })
        .collect();
    let bridge_pts: Vec<Vec2> = bridges.iter().map(|x| x.0).collect();
    let entry = v2(plan.arena_entry) - arena;
    let entry_angle = entry.y.atan2(entry.x);

    let terrace = |p: Vec2| {
        let t = ((10.0 - p.y) / 16.0).max(0.0);
        2.0 * (t.floor() + smoothstep(0.0, 0.5, t.fract()))
    };
    let base_y = |p: Vec2| if plan.hillside { terrace(p) } else { 0.0 };
    let mut pads: Vec<(Vec2, f32, f32)> = vec![
        (square, sq_r + 2.0, 0.0),
        (plaza, 9.0, 0.0),
        (tower, 5.0, 0.0),
        (arena, ARENA_R + 1.0, 0.0),
    ];
    for p in &mut pads {
        p.2 = base_y(p.0);
    }
    for p in stair_bottoms {
        pads.push((p, 3.0, 0.0));
    }
    b.shape(|p, _| {
        let edge = p.abs().max_element();
        let rim = smoothstep(
            HALF - 46.0,
            HALF,
            edge + fbm(p.x * 0.03, p.y * 0.03, 2, s + 2) * 12.0,
        ) * 9.0;
        let roll = fbm(p.x * 0.018, p.y * 0.018, 3, s) * 2.2 * smoothstep(40.0, 110.0, p.length());
        let mut h = rim + roll + base_y(p);
        for (c, r, y) in &pads {
            h += (y - h) * (1.0 - smoothstep(*r, *r + 8.0, p.distance(*c)));
        }
        h
    });
    b.paint_where(Surface::LeafLitter, |p, _| {
        smoothstep(0.1, 0.5, fbm(p.x * 0.06, p.y * 0.06, 3, s + 21)) * 0.5
    });
    b.paint_where(Surface::Cobble, |p, _| {
        1.0 - smoothstep(
            sq_r - 0.5,
            sq_r + 1.0,
            p.distance(square) + fbm(p.x * 0.2, p.y * 0.2, 2, s) * 0.8,
        )
    });
    b.paint_where(Surface::Cobble, |p, _| {
        1.0 - smoothstep(
            6.5,
            8.5,
            p.distance(plaza) + fbm(p.x * 0.2, p.y * 0.2, 2, s + 5) * 0.8,
        )
    });
    b.paint_where(Surface::Cobble, |p, _| {
        1.0 - smoothstep(ARENA_R + 0.5, ARENA_R + 2.0, p.distance(arena))
    });
    // The ground the stands and tents occupy is trampled earth, never grass.
    b.paint_where(Surface::Dirt, |p, _| {
        let d = p.distance(arena);
        0.9 * smoothstep(ARENA_R + 2.2, ARENA_R + 3.5, d)
            * (1.0 - smoothstep(ARENA_R + 9.0, ARENA_R + 12.0, d))
    });

    // The canal is carved before the streets and again after them, so the streets cannot level the channel.
    let mut canal_field = None;
    for l in plan.canal {
        let f = b.stream(&ctl(l), CANAL, WATER, CANAL_DEPTH, 1.0);
        canal_field.get_or_insert(f);
    }
    let n_canal = b.level.water.len();

    // Streets: the plan's, a lane along each bank of the canal, and a back street parallel to every street, joined to the rest.
    let plan_lines: Vec<Vec<Vec2>> = plan.streets.iter().map(|l| curve(&ctl(l), 1.0)).collect();
    let mut defs: Vec<(Vec<Vec2>, f32)> = plan
        .streets
        .iter()
        .enumerate()
        .map(|(k, l)| (ctl(l), if k == 0 { MAIN_HALF } else { SIDE_HALF }))
        .collect();
    for line in &canal_lines {
        for side in [-1.0f32, 1.0] {
            let pts = offset(line, side * LANE);
            for run in clip_runs(&pts, &|p| {
                p.length() < 80.0
                    && g.distance(p) > 13.0
                    && mill.distance(p) > 9.0
                    && p.distance(arena) > ARENA_R + 12.0
            }) {
                defs.push((
                    run.iter()
                        .step_by(4)
                        .copied()
                        .chain(run.last().copied())
                        .collect(),
                    LANE_HALF,
                ));
            }
        }
    }
    let shells: Vec<Vec2> = plan.interiors.iter().map(|i| v2(i.1)).collect();
    for (k, line) in plan_lines.iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let pts = offset(line, side * BACK);
            let keep = |p: Vec2| {
                p.abs().max_element() < 104.0
                    && p.distance(square) > sq_r + 9.0
                    && p.distance(plaza) > 14.0
                    && p.distance(tower) > 16.0
                    && p.distance(arena) > ARENA_R + 18.0
                    && p.distance(g) > 16.0
                    && p.distance(mill) > 11.0
                    && nearest(&canal_lines, p).0.distance(p) > 9.5
                    && bridge_pts.iter().all(|q| q.distance(p) > 10.0)
                    && shells.iter().all(|q| q.distance(p) > 8.0)
                    && plan_lines
                        .iter()
                        .enumerate()
                        .all(|(j, l)| j == k || near_line(l, p) > 9.5)
            };
            for run in clip_runs(&pts, &keep) {
                if run.len() < 14 {
                    continue;
                }
                let ends = [run[0], run[run.len() - 1]];
                defs.push((
                    run.iter()
                        .step_by(4)
                        .copied()
                        .chain(run.last().copied())
                        .collect(),
                    SIDE_HALF,
                ));
                for e in ends {
                    let join = plan_lines
                        .iter()
                        .flat_map(|l| l.iter().copied())
                        .min_by(|a, c| a.distance(e).total_cmp(&c.distance(e)));
                    if let Some(j) = join
                        && j.distance(e) < 16.0
                    {
                        defs.push((vec![e, (e + j) * 0.5, j], SIDE_HALF));
                    }
                }
            }
        }
    }
    let mut fields: Vec<Vec<f32>> = vec![];
    let mut street_lines: Vec<Vec<Vec2>> = vec![];
    let mut halves: Vec<f32> = vec![];
    for (c, half) in &defs {
        fields.push(b.road(c, *half, Surface::Cobble, 2.2).distance);
        b.reserve_line(c, *half);
        street_lines.push(curve(c, 1.0));
        halves.push(*half);
    }
    for l in plan.canal {
        b.stream(&ctl(l), CANAL, WATER, CANAL_DEPTH, 1.0);
    }
    b.level.water.truncate(n_canal);
    let canal_field = canal_field.expect("canal");

    let (w, d) = (b.level.ground.width, b.level.ground.depth);
    let to_road: Vec<f32> = (0..(w * d) as usize)
        .map(|i| fields.iter().map(|f| f[i]).fold(f32::MAX, f32::min))
        .collect();
    drop(fields);
    let mut town = Town {
        to_road,
        canal: canal_field.distance.clone(),
        w,
        d,
        blocks: vec![
            (tower, 9.0),
            (square, sq_r + 0.5),
            (plaza, 8.2),
            (arena, ARENA_R + 14.0),
            (g, 9.5),
            (mill, 6.5),
        ],
        placed: vec![],
        homes: vec![],
        gaps: vec![],
    };
    for p in stair_bottoms {
        town.blocks.push((p, 5.0));
    }

    // Crossings and landmarks.
    for (at, yaw) in &bridges {
        b.put_at(
            "bw_bridge",
            Vec3::new(at.x, 0.0, at.y),
            *yaw,
            1.0,
            Vec3::ONE,
        );
        b.reserve(*at, 4.0);
        town.blocks.push((*at, 5.5));
    }
    b.put_at("bw_gallery", Vec3::new(g.x, 0.0, g.y), gyaw, 1.0, Vec3::ONE);
    for (k, bottom) in stair_bottoms.iter().enumerate() {
        let toward = if k == 0 { -gc } else { gc };
        b.put_at(
            "bw_stair",
            Vec3::new(bottom.x, 0.0, bottom.y),
            yaw_z(toward),
            1.0,
            Vec3::ONE,
        );
        b.reserve(*bottom, 3.0);
    }
    b.reserve(g, 5.0);
    b.put("bw_tower", tower.x, tower.y, 0.0, 1.0);
    b.reserve(tower, 4.0);
    b.landmark("Bell Tower", "house", tower.x, tower.y);
    b.put("bw_fountain", square.x, square.y, 0.0, 1.0);
    b.reserve(square, 2.8);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.7;
        let p = square + Vec2::new(a.cos(), a.sin()) * 5.2;
        b.put("bw_table", p.x, p.y, a + 1.2, 1.0);
    }

    // Mill: the wheel turns on the canal side (see scenery.rs PARTS).
    let mill_yaw = yaw_z(v2(plan.mill_faces) - mill);
    let mill_box = Obb {
        c: mill,
        yaw: mill_yaw,
        hx: 2.7,
        hz: 2.5,
    };
    let mill_y = b.height(mill.x, mill.y);
    level_rect(&mut b, &mill_box, mill_y);
    b.put("bw_watermill", mill.x, mill.y, mill_yaw, 1.0);
    b.landmark("The Mill", "mill", mill.x, mill.y);
    town.placed.push(mill_box);

    // Walk-in buildings in the street fronts. Their rooms are remembered for the interior sites.
    let mut rooms: Vec<(&str, Vec2, f32)> = vec![];
    for &(asset, p, q) in plan.interiors {
        let yaw = q * FRAC_PI_2;
        let at = snap_door(v2(p), q);
        let (hw, hd) = match asset {
            "bw_tavern" => (4.0, 3.0),
            "bw_workshop" => (3.0, 2.5),
            _ => (3.2, 2.5),
        };
        let o = Obb {
            c: at,
            yaw,
            hx: hw,
            hz: hd,
        };
        let y = b.height(at.x, at.y);
        level_rect(&mut b, &o, y);
        b.put(asset, at.x, at.y, yaw, 1.0);
        town.placed.push(o);
        rooms.push((asset, at, yaw));
    }
    let tavern = rooms
        .iter()
        .find(|r| r.0 == "bw_tavern")
        .map(|r| local(r.1, r.2, 2.6, -2.0));
    let bakery = rooms
        .iter()
        .find(|r| r.0 == "bw_bakery")
        .map(|r| local(r.1, r.2, -1.8, 0.8));
    let workshop = rooms
        .iter()
        .find(|r| r.0 == "bw_workshop")
        .map(|r| local(r.1, r.2, 1.8, -1.4));

    // Objective bells stand in small squares set back into the street fronts: cobbles, lamps, a stall and planters, houses round them.
    let mut bell_at: Vec<(Vec2, &str)> = vec![];
    for (p, name) in plan.bells {
        let p = v2(p);
        let taken: Vec<Vec2> = bell_at.iter().map(|x| x.0).collect();
        let ok = |q: Vec2| {
            let i = town.cell(q);
            !b.under_water(q.x, q.y, 1.5)
                && town.canal[i] > 8.0
                && town.to_road[i] > 4.0
                && !town.placed.iter().any(|o| o.contains(q, 5.0))
                && !town.blocks.iter().any(|(c, r)| c.distance(q) < r + 3.0)
                && q.distance(arena) > ARENA_R + 16.0
                && taken.iter().all(|t| t.distance(q) > 14.0)
        };
        let (at, face) = bell_spot(&street_lines, &halves, p, &ok)
            .unwrap_or((p, (square - p).normalize_or(Vec2::Y)));
        let yaw = yaw_z(face);
        let t = Vec2::new(-face.y, face.x);
        b.paint_where(Surface::Cobble, |q, _| {
            1.0 - smoothstep(4.6, 5.8, q.distance(at))
        });
        b.put("bw_bell_frame", at.x, at.y, yaw, 1.0);
        for e in [-1.0f32, 1.0] {
            let l = at + t * e * 4.0 - face * 2.4;
            b.put("bw_lamp", l.x, l.y, 0.0, 1.0);
            let st = at + t * e * 3.3 - face * 0.3;
            if e < 0.0 {
                b.put(
                    ["bw_stall_a", "bw_stall_b", "bw_stall_c"][bell_at.len() % 3],
                    st.x,
                    st.y,
                    yaw,
                    1.0,
                );
            } else {
                b.put("bw_planter", st.x, st.y, yaw, 1.0);
            }
        }
        let tb = at - face * 3.4;
        b.put("bw_barrels", tb.x, tb.y, yaw, 1.0);
        town.blocks.push((at, 5.0));
        bell_at.push((at, name));
    }

    // Houses: round the square and the plaza, then along every street shoulder to shoulder.
    lay_ring(&mut town, &mut b, square, sq_r + 1.5);
    lay_ring(&mut town, &mut b, plaza, 9.0);
    for line in &street_lines {
        for side in [-1.0f32, 1.0] {
            lay_row(&mut town, &mut b, line, side);
        }
    }

    // Washing lines across the alleys, stalls in the yards.
    let gaps = std::mem::take(&mut town.gaps);
    for (k, (gp, t, n, width)) in gaps.iter().enumerate() {
        if *width < 3.0 {
            let p = *gp + *n * (FRONT + 2.6);
            let y = b.height(p.x, p.y);
            b.put_at(
                "bw_washline",
                Vec3::new(p.x, y, p.y),
                yaw_x(*t),
                1.0,
                Vec3::ONE,
            );
        } else {
            let p = *gp + *n * (FRONT + 1.4);
            let asset = ["bw_stall_a", "bw_stall_b", "bw_stall_c"][k % 3];
            b.put(asset, p.x, p.y, yaw_z(-*n), 1.0);
        }
    }

    // Doorsteps, barrels and planters in front of the houses.
    let homes = town.homes.clone();
    for (c, yaw, k) in &homes {
        let kd = &KINDS[*k];
        let roll = b.rng.f32();
        let x =
            if b.rng.chance(0.5) { 1.0 } else { -1.0 } * (kd.w * 0.5 - 1.2 - b.rng.range(0.0, 1.1));
        if roll < 0.28 {
            let p = local(*c, *yaw, x, kd.d * 0.5 + 0.55);
            b.put("bw_pumpkins", p.x, p.y, *yaw, 1.0);
        } else if roll < 0.43 {
            let p = local(*c, *yaw, x, kd.d * 0.5 + 0.25);
            b.put("bw_barrels", p.x, p.y, *yaw, 1.0);
        } else if roll < 0.58 {
            let p = local(*c, *yaw, x, kd.d * 0.5 + 0.22);
            b.put("bw_planter", p.x, p.y, *yaw, 1.0);
        }
    }

    // Gardens behind the houses: a stone wall or a clipped hedge across the back, then orchard rows, right up to the walls.
    for (c, yaw, k) in &homes {
        let kd = &KINDS[*k];
        let wall = b.rng.chance(0.5);
        let mut x = -kd.w * 0.5 + 1.0;
        while x < kd.w * 0.5 {
            let p = local(*c, *yaw, x, kd.d * 0.5 + 1.9);
            let i = town.cell(p);
            if !town.covered(p)
                && town.to_road[i] > 3.6
                && town.canal[i] > 5.0
                && !b.under_water(p.x, p.y, 0.6)
                && b.is_free(p, 0.9)
            {
                if wall {
                    let n = b.rng.below(3);
                    b.put(
                        ["wall_stone_0", "wall_stone_1", "wall_stone_2"][n],
                        p.x,
                        p.y,
                        *yaw,
                        1.0,
                    );
                } else {
                    let tint = Vec3::new(0.86, 0.94, 0.8) * b.rng.range(0.85, 1.1);
                    let y = b.height(p.x, p.y);
                    let a = ["shrub_red", "shrub_gold", "shrub_orange"][b.rng.below(3)];
                    b.put_at(a, Vec3::new(p.x, y, p.y), *yaw, 1.35, tint);
                }
            }
            x += 2.0;
        }
        if b.rng.chance(0.55) {
            for row in 0..2 {
                let mut x = -kd.w * 0.5 + 1.5;
                while x < kd.w * 0.5 {
                    let p = local(
                        *c,
                        *yaw,
                        x + b.rng.range(-0.4, 0.4),
                        kd.d * 0.5 + 4.6 + row as f32 * 3.6,
                    );
                    let i = town.cell(p);
                    if !town.covered(p)
                        && town.to_road[i] > 4.5
                        && town.canal[i] > 6.0
                        && !b.under_water(p.x, p.y, 0.6)
                        && b.is_free(p, 1.7)
                    {
                        let a = [
                            "tree_red_0",
                            "tree_orange_0",
                            "tree_scarlet_0",
                            "tree_gold_0",
                        ][b.rng.below(4)];
                        let sc = b.rng.range(0.55, 0.75);
                        let ty = b.rng.range(0.0, TAU);
                        b.put(a, p.x, p.y, ty, sc);
                    }
                    x += 3.6;
                }
            }
        }
    }

    // Street lamps at the road edges, bunting across the streets where both facades stand.
    for (i, line) in street_lines.iter().enumerate() {
        let (half, tot) = (halves[i], length(line));
        let mut s = 5.0 + 3.0 * (i % 3) as f32;
        let mut side = 1.0f32;
        while s < tot - 3.0 {
            let (q, t) = along(line, s);
            let p = q + Vec2::new(-t.y, t.x) * side * (half + 0.4);
            let cell = town.cell(p);
            if town.to_road[cell] >= half + 0.3
                && town.canal[cell] > 5.0
                && p.distance(square) > sq_r + 0.5
                && !town.placed.iter().any(|o| o.contains(p, 0.0))
                && !b.under_water(p.x, p.y, 0.6)
            {
                let yaw = b.rng.range(0.0, TAU);
                b.put("bw_lamp", p.x, p.y, yaw, 1.0);
            }
            side = -side;
            s += 13.0;
        }
        let mut s = 7.0 + 2.0 * i as f32;
        while s < tot - 5.0 {
            let (q, t) = along(line, s);
            let n = Vec2::new(-t.y, t.x);
            if town.covered(q + n * (FRONT + 1.6))
                && town.covered(q - n * (FRONT + 1.6))
                && q.distance(square) > sq_r + 1.0
            {
                let y = b.height(q.x, q.y);
                b.put_at(
                    "bw_bunting",
                    Vec3::new(q.x, y, q.y),
                    yaw_x(n),
                    1.0,
                    Vec3::ONE,
                );
                s += 14.0;
            } else {
                s += 3.0;
            }
        }
    }

    // The square: market stalls round the fountain, lamps on its rim; the plaza: banners and planters before the tower.
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0 + 0.4;
        let p = square + Vec2::new(a.cos(), a.sin()) * (sq_r - 3.0);
        if town.to_road[town.cell(p)] > 4.5 {
            b.put(
                ["bw_stall_a", "bw_stall_b", "bw_stall_c"][k % 3],
                p.x,
                p.y,
                yaw_z(square - p),
                1.0,
            );
        }
        let a2 = a + TAU / 16.0;
        let q = square + Vec2::new(a2.cos(), a2.sin()) * (sq_r - 0.3);
        if town.to_road[town.cell(q)] > 3.5 {
            b.put("bw_lamp", q.x, q.y, a2, 1.0);
        }
    }
    let td = (tower - plaza).normalize_or(Vec2::NEG_Y);
    let pd = Vec2::new(-td.y, td.x);
    for e in [-1.0f32, 1.0] {
        let p = plaza + td * 2.5 + pd * e * 5.4;
        b.put("bw_banner", p.x, p.y, yaw_z(-td), 1.0);
        let q = plaza + td * 3.0 + pd * e * 2.4;
        b.put("bw_planter", q.x, q.y, yaw_z(-td), 1.0);
        let l = plaza - td * 3.5 + pd * e * 6.2;
        if town.to_road[town.cell(l)] > 3.5 {
            b.put("bw_lamp", l.x, l.y, 0.0, 1.0);
        }
    }

    // Dirt yards behind the houses: nothing green between the rows.
    {
        let gr = &b.level.ground;
        let (origin, sp, gw, gd) = (gr.origin, gr.spacing, gr.width, gr.depth);
        for (c, _, _) in &homes {
            let lo = ((*c - origin - 9.0) / sp).max(Vec2::ZERO);
            let hi = ((*c - origin + 9.0) / sp).max(Vec2::ZERO);
            for iz in lo.y as u32..=(hi.y as u32).min(gd - 1) {
                for ix in lo.x as u32..=(hi.x as u32).min(gw - 1) {
                    let i = b.level.ground.index(ix, iz);
                    let p = b.level.ground.position(ix, iz);
                    let a = 0.8 * (1.0 - smoothstep(5.5, 9.0, p.distance(*c)));
                    if a > 0.0 && b.level.ground.splat[i][Surface::Cobble as usize] < 100 {
                        b.paint(i, Surface::Dirt, a);
                    }
                }
            }
        }
    }
    let near = house_field(&town, 72.0);

    // Field strips round the town, painted as crop and sown with wheat; barns and hay outside; a wall closes the edge.
    {
        let gr = &b.level.ground;
        let (gw, gd) = (gr.width, gr.depth);
        for iz in 0..gd {
            for ix in 0..gw {
                let i = b.level.ground.index(ix, iz);
                let p = b.level.ground.position(ix, iz);
                let strip = ((p.x * 0.8 + p.y * 0.6) / 9.0).floor() as i32;
                if strip.rem_euclid(2) != 0
                    || p.distance(arena) < ARENA_R + 14.0
                    || p.abs().max_element() > HALF - 30.0
                {
                    continue;
                }
                let dh = near[town.cell(p)];
                let a = smoothstep(9.0, 13.0, dh) * (1.0 - smoothstep(56.0, 70.0, dh));
                let sf = &b.level.ground.splat[i];
                if a > 0.0
                    && sf[Surface::Cobble as usize] < 60
                    && sf[Surface::Dirt as usize] < 120
                    && !b.under_water(p.x, p.y, 0.5)
                {
                    b.paint(i, Surface::Crop, a);
                }
            }
        }
    }
    b.scatter(1.7, |b, p, roll| {
        let strip = ((p.x * 0.8 + p.y * 0.6) / 9.0).floor() as i32;
        let dh = near[town.cell(p)];
        if strip.rem_euclid(2) != 0
            || !(11.0..64.0).contains(&dh)
            || roll > 0.8
            || p.distance(arena) < ARENA_R + 14.0
            || p.abs().max_element() > HALF - 30.0
            || b.level.ground.surface(p.x, p.y) != Surface::Crop
            || b.under_water(p.x, p.y, 0.5)
            || !b.is_free(p, 1.0)
        {
            return;
        }
        let k = b.rng.below(3);
        let sc = b.rng.range(0.9, 1.25);
        b.dress(
            ["wheat_0", "wheat_1", "wheat_2"][k],
            p.x,
            p.y,
            sc,
            Vec3::ONE,
        );
    });
    b.scatter(26.0, |b, p, roll| {
        let dh = near[town.cell(p)];
        if !(16.0..70.0).contains(&dh)
            || roll > 0.7
            || p.distance(arena) < ARENA_R + 16.0
            || p.abs().max_element() > HALF - 34.0
            || town.canal[town.cell(p)] < 8.0
            || town.to_road[town.cell(p)] < 8.0
            || !b.is_free(p, 8.0)
            || b.under_water(p.x, p.y, 1.0)
        {
            return;
        }
        let yaw = b.rng.range(0.0, TAU);
        b.put("barn", p.x, p.y, yaw, 1.0);
        for _ in 0..3 {
            let q = p + Vec2::new(b.rng.range(-9.0, 9.0), b.rng.range(-9.0, 9.0));
            if q.distance(p) > 7.0 && b.is_free(q, 2.2) && town.canal[town.cell(q)] > 6.0 {
                let a = if b.rng.chance(0.6) {
                    "haystack"
                } else {
                    "haybale"
                };
                let ty = b.rng.range(0.0, TAU);
                b.put(a, q.x, q.y, ty, 1.0);
            }
        }
    });
    // Orchard blocks on a lattice: rows of small trees close to the houses.
    b.scatter(4.4, |b, p, roll| {
        let dh = near[town.cell(p)];
        let cell = ((p.x / 30.0).floor() as i32 * 7 + (p.y / 30.0).floor() as i32 * 13 + s as i32)
            .rem_euclid(3);
        if cell == 2
            || !(7.0..60.0).contains(&dh)
            || roll > 0.8
            || p.distance(arena) < ARENA_R + 14.0
            || p.abs().max_element() > HALF - 34.0
            || town.canal[town.cell(p)] < 6.0
            || town.to_road[town.cell(p)] < 5.0
            || !b.is_free(p, 2.0)
            || b.under_water(p.x, p.y, 1.0)
            || paved(b, p)
        {
            return;
        }
        let a = [
            "tree_red_0",
            "tree_orange_0",
            "tree_scarlet_0",
            "tree_red_1",
            "tree_orange_1",
        ][b.rng.below(5)];
        let sc = b.rng.range(0.6, 0.85);
        let ty = b.rng.range(0.0, TAU);
        b.put(a, p.x, p.y, ty, sc);
    });
    // The town wall: a ring of wall sections with a ditch of trees outside it; gaps where the festival ground and the water are.
    {
        let r = 110.0;
        let ring = [
            Vec2::new(-r, -r),
            Vec2::new(r, -r),
            Vec2::new(r, r),
            Vec2::new(-r, r),
            Vec2::new(-r, -r),
        ];
        let mut pts: Vec<Vec2> = vec![];
        for w in ring.windows(2) {
            let n = (w[0].distance(w[1]) / 2.0) as usize;
            for k in 0..n {
                pts.push(w[0].lerp(w[1], k as f32 / n as f32));
            }
        }
        let wall_skip = |m: Vec2| {
            b_under(&canal_lines, m)
                || m.distance(arena) < ARENA_R + 44.0
                || m.distance(v2(plan.exit)) < 12.0
        };
        let mut i = 0;
        while i + 2 < pts.len() {
            let (a, c) = (pts[i], pts[i + 2]);
            let m = (a + c) * 0.5;
            let dir = (c - a).normalize_or(Vec2::X);
            i += 2;
            if wall_skip(m) {
                continue;
            }
            let y = b
                .height(a.x, a.y)
                .min(b.height(c.x, c.y))
                .min(b.height(m.x, m.y));
            b.put_at(
                "bw_gwall",
                Vec3::new(m.x, y, m.y),
                yaw_x(dir),
                1.0,
                Vec3::ONE,
            );
            if b.rng.chance(0.55) {
                let out = if m.x.abs() > m.y.abs() {
                    Vec2::new(m.x.signum(), 0.0)
                } else {
                    Vec2::new(0.0, m.y.signum())
                };
                let o = m + out * 6.0;
                if b.is_free(o, 2.0) {
                    let a = ["conifer_0", "conifer_1", "tree_gold_1", "tree_red_2"][b.rng.below(4)];
                    let (ty, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.9, 1.2));
                    b.put(a, o.x, o.y, ty, sc);
                }
            }
        }
    }

    // Canal quays on both banks, broken at the crossings, the gallery and the mill; punts and mooring posts.
    for line in &canal_lines {
        for side in [-1.0f32, 1.0] {
            let pts = offset(line, side * (CANAL + 0.5));
            let skip = |m: Vec2| {
                g.distance(m) < 9.0
                    || bridge_pts.iter().any(|q| q.distance(m) < 5.0)
                    || mill.distance(m) < 7.0
            };
            b.run(&["bw_quay"], &pts, 2.0, skip);
            let mut s = 5.0;
            let tot = length(&pts);
            while s < tot - 3.0 {
                let (q, _) = along(&pts, s);
                if !skip(q) && q.abs().max_element() < HALF - 12.0 {
                    b.put_at("bw_post", Vec3::new(q.x, 0.6, q.y), 0.0, 1.0, Vec3::ONE);
                }
                s += 11.0;
            }
        }
        let tot = length(line);
        let mut s = 10.0;
        while s < tot - 8.0 {
            let (q, t) = along(line, s);
            let q = q + Vec2::new(-t.y, t.x) * b.rng.range(-0.5, 0.5);
            if g.distance(q) > 12.0
                && bridge_pts.iter().all(|p| p.distance(q) > 8.0)
                && mill.distance(q) > 10.0
                && q.abs().max_element() < HALF - 14.0
            {
                let dy = b.rng.range(-0.06, 0.06);
                b.put_at(
                    "bw_punt",
                    Vec3::new(q.x, WATER - 0.12, q.y),
                    yaw_x(t) + dy,
                    1.0,
                    Vec3::ONE,
                );
            }
            s += 19.0 + b.rng.range(0.0, 8.0);
        }
    }

    // Festival ground: stands and tents round the rim, striped poles and banners between, garlands on the poles,
    // lamps and stalls behind, a festival gate at the entry, the king's dais opposite and a ringed dance floor in the middle.
    let ring = |k: f32| arena + Vec2::new(k.cos(), k.sin());
    let edir = Vec2::new(entry_angle.cos(), entry_angle.sin());
    let ay0 = b.height(arena.x, arena.y);
    b.put_at(
        "bw_pavement",
        Vec3::new(arena.x, ay0 + 0.02, arena.y),
        0.0,
        1.0,
        Vec3::ONE,
    );
    let gate = arena + edir * (ARENA_R + 2.2);
    b.put("bw_gate", gate.x, gate.y, yaw_z(-edir), 1.0);
    let dais = arena - edir * (ARENA_R - 3.2);
    b.put("bw_podium", dais.x, dais.y, yaw_z(edir), 1.0);
    for k in 0..16 {
        let a = k as f32 * TAU / 16.0 + 0.2;
        if angle_gap(a, entry_angle) < 0.5 {
            continue;
        }
        let dir = ring(a) - arena;
        if k % 2 == 0 {
            let p = arena + dir * 29.5;
            b.put("bw_stand", p.x, p.y, yaw_z(-dir), 1.0);
            let l = arena + dir * 26.8 + Vec2::new(-dir.y, dir.x) * 3.2;
            b.put("bw_lamp", l.x, l.y, 0.0, 1.0);
            let st = arena + dir * 38.0;
            b.put(
                ["bw_stall_a", "bw_stall_b", "bw_stall_c"][(k / 2) % 3],
                st.x,
                st.y,
                yaw_z(-dir),
                1.0,
            );
        } else {
            let p = arena + dir * 31.8;
            b.put("bw_tent", p.x, p.y, yaw_z(-dir), 1.0);
            let q = arena + dir * 38.5;
            b.put("bw_tent", q.x, q.y, yaw_z(-dir), 1.0);
        }
    }
    let mut poles: Vec<Option<Vec2>> = vec![];
    for k in 0..16 {
        let a = (k as f32 + 0.5) * TAU / 16.0 + 0.2;
        if angle_gap(a, entry_angle) < 0.35 {
            poles.push(None);
            continue;
        }
        let dir = ring(a) - arena;
        let p = arena + dir * 26.5;
        b.put("bw_pole", p.x, p.y, 0.0, 1.0);
        let q = arena + dir * 30.2;
        b.put("bw_banner", q.x, q.y, yaw_z(-dir), 1.0);
        poles.push(Some(p));
    }
    for k in 0..16 {
        if let (Some(p), Some(q)) = (poles[k], poles[(k + 1) % 16]) {
            let m = (p + q) * 0.5;
            let y = b.height(m.x, m.y);
            b.put_at(
                "bw_festoon",
                Vec3::new(m.x, y, m.y),
                yaw_x((q - p).normalize_or(Vec2::X)),
                1.0,
                Vec3::ONE,
            );
        }
    }
    b.landmark("Festival Ground", "objective", arena.x, arena.y);

    // Rim woods and ground cover. Conifers and open grass keep to the outer edge; the town's own ground is paved or dirt.
    b.scatter(7.0, |b, p, roll| {
        let edge = p.abs().max_element();
        let wood = smoothstep(
            HALF - 64.0,
            HALF - 28.0,
            edge + fbm(p.x * 0.04, p.y * 0.04, 2, s + 6) * 14.0,
        );
        if roll > wood * 0.9 + 0.01
            || near[town.cell(p)] < 16.0
            || town.to_road[town.cell(p)] < 6.0
            || !b.is_free(p, 2.2)
            || b.under_water(p.x, p.y, 0.6)
            || paved(b, p)
            || p.distance(arena) < ARENA_R + 13.0
        {
            return;
        }
        let k = b.rng.f32();
        let asset = if plan.hillside && k < 0.5 && wood > 0.3 {
            ["tree_gold_0", "tree_gold_1"][b.rng.below(2)]
        } else if k < 0.45 && wood > 0.35 {
            ["conifer_0", "conifer_1", "conifer_2"][b.rng.below(3)]
        } else if k < 0.7 {
            ["tree_red_0", "tree_red_1", "tree_red_2"][b.rng.below(3)]
        } else {
            ["tree_orange_0", "tree_orange_1", "tree_scarlet_0"][b.rng.below(3)]
        };
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.75, 1.1));
        b.put(asset, p.x, p.y, yaw, sc);
    });
    b.scatter(9.0, |b, p, roll| {
        if roll > 0.45
            || town.to_road[town.cell(p)] < 3.4
            || near[town.cell(p)] < 9.0
            || !b.is_free(p, 0.9)
            || paved(b, p)
            || p.distance(arena) < ARENA_R + 6.0
        {
            return;
        }
        let near_water = canal_field.distance[town.cell(p)] < 5.0;
        let k = b.rng.f32();
        let asset = if near_water || k < 0.3 {
            ["rock_0", "rock_1", "rock_2"][b.rng.below(3)]
        } else if k < 0.75 {
            ["shrub_red", "shrub_gold", "shrub_orange"][b.rng.below(3)]
        } else {
            "pumpkin_0"
        };
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.7, 1.25));
        b.put(asset, p.x, p.y, yaw, sc);
    });
    b.scatter(2.3, |b, p, roll| {
        let d = canal_field.distance[town.cell(p)];
        if d > 2.0 && d < 3.2 && roll > 0.3 && b.is_free(p, 0.4) && !b.under_water(p.x, p.y, -0.1) {
            b.dress("reeds", p.x, p.y, 0.9, Vec3::ONE);
        }
    });
    b.scatter(1.1, |b, p, roll| {
        if p.abs().max_element() > HALF - 22.0
            || b.under_water(p.x, p.y, 0.25)
            || town.to_road[town.cell(p)] < 1.5
            || p.distance(arena) < ARENA_R + 3.0
            || paved(b, p)
            || b.level.ground.surface(p.x, p.y) == Surface::Crop
            || !b.is_free(p, 1.2)
        {
            return;
        }
        let shade = b.rng.range(0.86, 1.1);
        let open = b.is_free(p, 13.0);
        if roll > if open { 0.5 } else { 0.07 } {
            return;
        }
        let k = b.rng.f32();
        let warm = Vec3::new(1.0, 0.94 + 0.12 * b.rng.f32(), 0.9) * shade;
        if k < 0.05 {
            b.dress("flowers_white", p.x, p.y, shade, Vec3::ONE);
        } else if k < 0.1 {
            b.dress("fern", p.x, p.y, shade, Vec3::ONE);
        } else if k < 0.2 {
            let leaves = ["leafpile_0", "leafpile_1"][b.rng.below(2)];
            b.dress(leaves, p.x, p.y, 1.0, Vec3::ONE);
        } else {
            let a = ["grass_0", "grass_1", "grass_2"][b.rng.below(3)];
            let k = b.rng.range(0.75, 1.3);
            b.dress(a, p.x, p.y, k, warm);
        }
    });

    // Physical world is done: navigation decides where the sites may stand.
    b.level.player_start = Vec3::new(start.x, 0.0, start.y);
    let nav = crate::nav::build(&b.level);
    let snap = |p: Vec2, r: f32| {
        nearest_walkable(&nav, Vec3::new(p.x, 0.0, p.y), r).map(|q| Vec2::new(q.x, q.z))
    };

    let mut rng = b.rng.fork("treasure");
    let mut cands: Vec<Vec2> = vec![];
    for (line, half) in street_lines.iter().zip(&halves) {
        let tot = length(line);
        let mut s = 1.0;
        while s < tot {
            let (q, t) = along(line, s);
            let n = Vec2::new(-t.y, t.x);
            for off in [0.0, half * 0.55, -half * 0.55, half + 0.6, -(half + 0.6)] {
                let p = q + n * off;
                if nav.walkable(p.x, p.y)
                    && !b.under_water(p.x, p.y, 0.6)
                    && p.distance(square) > sq_r
                {
                    cands.push(p);
                }
            }
            s += 1.5;
        }
    }
    rng.shuffle(&mut cands);
    // Nearest walkable ground at growing radii, then the first street spot: every site lands somewhere reachable.
    let snap_far = |p: Vec2| -> Vec2 {
        for r in [8.0, 16.0, 32.0, 64.0, 128.0] {
            if let Some(q) = snap(p, r) {
                return q;
            }
        }
        cands.first().copied().unwrap_or(start)
    };
    for (at, name) in &bell_at {
        let q = snap_far(*at);
        b.site(SiteKind::Objective, q.x, q.y, 0.0, name);
        b.landmark(name, "objective", q.x, q.y);
        b.encounter(q.x, q.y, 14.0);
    }
    for p in plan.encounters {
        let q = snap_far(v2(*p));
        b.encounter(q.x, q.y, 16.0);
    }
    let m = snap_far(v2(plan.merchant));
    b.site(SiteKind::Merchant, m.x, m.y, 0.0, "Tinker's cart");
    b.landmark("Tinker", "merchant", m.x, m.y);
    let e = snap_far(v2(plan.exit));
    b.site(SiteKind::Exit, e.x, e.y, 0.0, "Road to the Ferry");
    let ay = b.height(arena.x, arena.y);
    let gate = snap_far(arena);
    b.site(SiteKind::BossGate, gate.x, gate.y, 0.0, "Festival King");
    b.level.boss_arena = EncounterArea {
        center: Vec3::new(arena.x, ay, arena.y),
        radius: ARENA_R,
        spawn_points: vec![],
    };

    // Treasure: interiors first, then spots found by a fixed walk along every street at several offsets, which only
    // loosens its spacing and distance limits when nothing fits, so every site is always placed.
    let mut found: Vec<Vec2> = b
        .level
        .sites
        .iter()
        .map(|x| Vec2::new(x.position.x, x.position.z))
        .collect();
    let to_road = &town.to_road;
    let mut place = |b: &mut Builder,
                     kind: SiteKind,
                     name: &str,
                     lo: f32,
                     hi: f32,
                     near: Option<Vec2>|
     -> bool {
        if let Some(c) = near.and_then(|c| snap(c, 3.0))
            && !found.iter().any(|q| q.distance(c) < 4.0)
        {
            found.push(c);
            b.site(kind, c.x, c.y, rng.range(0.0, TAU), name);
            return true;
        }
        for (sep, ranged) in [
            (22.0, true),
            (12.0, true),
            (6.0, true),
            (6.0, false),
            (2.5, false),
            (0.8, false),
            (0.0, false),
        ] {
            for p in &cands {
                let dd = to_road[town_cell(w, d, *p)];
                if (ranged && (dd < lo || dd > hi)) || found.iter().any(|q| q.distance(*p) < sep) {
                    continue;
                }
                found.push(*p);
                b.site(kind, p.x, p.y, rng.range(0.0, TAU), name);
                return true;
            }
        }
        false
    };
    place(&mut b, SiteKind::Chest, "Tavern chest", 0.0, 1000.0, tavern);
    place(
        &mut b,
        SiteKind::LargeChest,
        "Workshop coffer",
        0.0,
        1000.0,
        workshop,
    );
    place(
        &mut b,
        SiteKind::Secret,
        "Bakery cache",
        0.0,
        1000.0,
        bakery,
    );
    for _ in 0..3 {
        place(&mut b, SiteKind::Chest, "Market chest", 2.4, 9.0, None);
    }
    place(
        &mut b,
        SiteKind::LargeChest,
        "Canal coffer",
        5.0,
        22.0,
        None,
    );
    place(
        &mut b,
        SiteKind::SacrificeShrine,
        "Shrine of the Bells",
        3.0,
        14.0,
        None,
    );
    place(
        &mut b,
        SiteKind::ChallengeShrine,
        "Lantern stone",
        3.0,
        16.0,
        None,
    );
    place(
        &mut b,
        SiteKind::ItemChoice,
        "Festival table",
        3.0,
        18.0,
        None,
    );
    place(&mut b, SiteKind::Recycler, "Cider press", 3.0, 14.0, None);
    for _ in 0..8 {
        place(
            &mut b,
            SiteKind::Breakable,
            "Crate of pears",
            2.2,
            8.0,
            None,
        );
    }

    // The player looks from the start to the tower: the engine's forward is (-sin yaw, -cos yaw).
    b.level.player_yaw = (start.x - tower.x).atan2(start.y - tower.y);
    b.finish()
}

/// Whether `m` lies within 14 m of any canal centre line.
fn b_under(canal: &[Vec<Vec2>], m: Vec2) -> bool {
    canal.iter().any(|l| near_line(l, m) < 14.0)
}

/// Index of the grid vertex nearest `p` in a `w` by `d` grid centred on the origin.
fn town_cell(w: u32, d: u32, p: Vec2) -> usize {
    let q = (p + HALF).clamp(Vec2::ZERO, Vec2::new(w as f32 - 1.0, d as f32 - 1.0));
    (q.y as u32 * w + q.x as u32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_hold_their_counts_and_reachability() {
        for layout in 0..3 {
            for seed in 1..=6 {
                let l = generate(seed, layout);
                let count = |k: SiteKind| l.sites.iter().filter(|s| s.kind == k).count();
                assert_eq!(
                    count(SiteKind::Objective),
                    3,
                    "layout {layout} seed {seed}: Objective"
                );
                assert_eq!(
                    count(SiteKind::Merchant),
                    1,
                    "layout {layout} seed {seed}: Merchant"
                );
                assert_eq!(
                    count(SiteKind::BossGate),
                    1,
                    "layout {layout} seed {seed}: BossGate"
                );
                assert_eq!(
                    count(SiteKind::Exit),
                    1,
                    "layout {layout} seed {seed}: Exit"
                );
                assert!(
                    (3..=4).contains(&count(SiteKind::Chest)),
                    "layout {layout} seed {seed}: Chest"
                );
                assert_eq!(
                    count(SiteKind::LargeChest),
                    2,
                    "layout {layout} seed {seed}: LargeChest"
                );
                assert!(
                    count(SiteKind::Breakable) >= 6,
                    "layout {layout} seed {seed}: Breakable"
                );
                assert!(l.encounters.len() >= 7, "layout {layout} seed {seed}");
                assert!(l.placements.len() <= 60_000);
                assert!(l.nav.walkable(l.player_start.x, l.player_start.z));
                for s in &l.sites {
                    assert!(
                        l.nav.walkable(s.position.x, s.position.z),
                        "{} unreachable",
                        s.name
                    );
                }
                for a in &l.encounters {
                    assert!(
                        a.spawn_points.len() >= 8,
                        "layout {layout} seed {seed}: {} spawns",
                        a.spawn_points.len()
                    );
                    for p in &a.spawn_points {
                        assert!(l.nav.walkable(p.x, p.z));
                    }
                }
                let arena = &l.boss_arena;
                assert!(arena.radius >= 24.0 && arena.spawn_points.len() >= 8);
                assert!(l.nav.walkable(arena.center.x, arena.center.z));
            }
        }
    }
}
