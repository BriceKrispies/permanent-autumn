//! One flow field toward the player, shared by every ground enemy.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use glam::Vec3;
use pa_world::NavGrid;

use crate::math::flat;

/// Cost of a straight step over a cell of cost 1; diagonals cost 14.
const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;
/// Enemies farther than about this many metres walk straight or are recalled by the director.
const RANGE: f32 = 90.0;
/// Height difference per metre beyond which neighbouring cells are not joined, so that nobody is routed off the
/// side of a bridge.
const MAX_RISE: f32 = 1.1;

const NEIGHBOURS: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

/// Derived from the level and a goal cell, so it is rebuilt rather than saved.
#[derive(Default)]
pub struct FlowField {
    distance: Vec<u32>,
    queue: BinaryHeap<Reverse<(u32, u32)>>,
}

fn index(nav: &NavGrid, x: i32, z: i32) -> Option<usize> {
    (x >= 0 && z >= 0 && (x as u32) < nav.width && (z as u32) < nav.depth)
        .then(|| z as usize * nav.width as usize + x as usize)
}

/// The cell one step away, if a walker can make that step without cutting a blocked corner.
fn step(nav: &NavGrid, x: i32, z: i32, (dx, dz): (i32, i32)) -> Option<usize> {
    let from = index(nav, x, z)?;
    let to = index(nav, x + dx, z + dz)?;
    let open =
        |i: usize| nav.cost[i] > 0 && (nav.floor[i] - nav.floor[from]).abs() <= MAX_RISE * nav.cell;
    if !open(to) {
        return None;
    }
    if dx != 0 && dz != 0 && !(open(index(nav, x + dx, z)?) && open(index(nav, x, z + dz)?)) {
        return None;
    }
    Some(to)
}

/// Nearest walkable cell to a point, within a few metres.
pub fn goal_near(nav: &NavGrid, p: Vec3) -> Option<(u32, u32)> {
    let (cx, cz) = nav.cell_of(p.x, p.z)?;
    let mut best: Option<(i32, (u32, u32))> = None;
    for dz in -4i32..=4 {
        for dx in -4i32..=4 {
            let (x, z) = (cx as i32 + dx, cz as i32 + dz);
            if index(nav, x, z).is_some_and(|i| nav.cost[i] > 0) {
                let d = dx * dx + dz * dz;
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, (x as u32, z as u32)));
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// Whether a straight walk between two points stays on walkable cells.
pub fn line_walkable(nav: &NavGrid, a: Vec3, b: Vec3) -> bool {
    let d = flat(b - a);
    let n = (d.length() / (nav.cell * 0.5)).ceil().max(1.0) as u32;
    let mut floor = None;
    (0..=n).all(|i| {
        let p = a + d * (i as f32 / n as f32);
        let Some((x, z)) = nav.cell_of(p.x, p.z) else {
            return false;
        };
        let k = (z * nav.width + x) as usize;
        let joined = floor.is_none_or(|f: f32| (nav.floor[k] - f).abs() <= MAX_RISE * nav.cell);
        floor = Some(nav.floor[k]);
        nav.cost[k] > 0 && joined
    })
}

impl FlowField {
    pub fn rebuild(&mut self, nav: &NavGrid, goal: Option<(u32, u32)>) {
        self.rebuild_within(nav, goal, RANGE);
    }

    /// Walking distance to the goal in metres, where it is known.
    pub fn distance(&self, nav: &NavGrid, p: Vec3) -> Option<f32> {
        let (x, z) = nav.cell_of(p.x, p.z)?;
        let d = *self.distance.get(index(nav, x as i32, z as i32)?)?;
        (d < u32::MAX).then(|| d as f32 / STRAIGHT as f32 * nav.cell)
    }

    pub fn rebuild_within(&mut self, nav: &NavGrid, goal: Option<(u32, u32)>, range: f32) {
        self.distance.clear();
        self.distance.resize(nav.cost.len(), u32::MAX);
        self.queue.clear();
        let Some((gx, gz)) = goal else { return };
        let limit = (range / nav.cell) as u32 * STRAIGHT;
        let g = gz * nav.width + gx;
        self.distance[g as usize] = 0;
        self.queue.push(Reverse((0, g)));
        while let Some(Reverse((d, i))) = self.queue.pop() {
            if d > self.distance[i as usize] || d > limit {
                continue;
            }
            let (x, z) = ((i % nav.width) as i32, (i / nav.width) as i32);
            for n in NEIGHBOURS {
                let Some(j) = step(nav, x, z, n) else {
                    continue;
                };
                let base = if n.0 != 0 && n.1 != 0 {
                    DIAGONAL
                } else {
                    STRAIGHT
                };
                let nd = d + base * nav.cost[j] as u32;
                if nd < self.distance[j] {
                    self.distance[j] = nd;
                    self.queue.push(Reverse((nd, j as u32)));
                }
            }
        }
    }

    /// Horizontal direction to walk from `p`, or `None` when the goal cannot be reached from there.
    pub fn direction(&self, nav: &NavGrid, p: Vec3) -> Option<Vec3> {
        let (x, z) = nav.cell_of(p.x, p.z)?;
        let (x, z) = (x as i32, z as i32);
        let here = *self.distance.get(index(nav, x, z)?)?;
        let mut best: Option<(u32, usize)> = None;
        for n in NEIGHBOURS {
            // Someone shoved onto a blocked cell may leave it toward any reachable neighbour.
            let j = if here == u32::MAX {
                index(nav, x + n.0, z + n.1)
            } else {
                step(nav, x, z, n)
            };
            if let Some(j) = j
                && self.distance[j] < here
                && best.is_none_or(|(d, _)| self.distance[j] < d)
            {
                best = Some((self.distance[j], j));
            }
        }
        let (_, j) = best?;
        let c = nav.center(j as u32 % nav.width, j as u32 / nav.width);
        Some(flat(c - p).normalize_or_zero())
    }
}
