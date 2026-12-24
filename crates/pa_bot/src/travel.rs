//! Finding the way on the chart, and getting loose again when a foot catches somewhere.

use glam::Vec3;
use pa_sim::math::{flat, flat_distance, forward};
use pa_sim::nav::FlowField;
use pa_world::NavGrid;

use crate::eyes::{Body, Chart};

/// Rise between neighbouring cells that still joins them, as in `pa_sim::nav`.
const JOINED: f32 = 1.1;
/// Cells costing more than this lie by a ledge; short cuts keep off them.
const SAFE: u8 = 3;
const RANGE: f32 = 6000.0;
/// Seconds a place where the way was blocked is avoided.
const SHUN: u64 = 40 * 60;

/// The note of a walk that has left all known ground.
pub const STRANDED: &str = "stranded off the chart";

type Cell = (u32, u32);

/// The walkable ground, with the places to be careful at.
pub struct Roads {
    nav: NavGrid,
    plain: Vec<u8>,
    shunned: Vec<(Cell, u64)>,
    flow: FlowField,
    goal: Option<Cell>,
    around: FlowField,
    around_at: Option<(u64, Cell)>,
}

impl Roads {
    pub fn new(chart: &Chart) -> Roads {
        let mut nav = chart.nav.clone();
        let (w, d) = (nav.width as i32, nav.depth as i32);
        let cost: Vec<u8> = (0..w * d)
            .map(|k| {
                let k = k as usize;
                if nav.cost[k] == 0 {
                    return 0;
                }
                let (x, z) = (k as i32 % w, k as i32 / w);
                let mut care = 1;
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        let (a, b) = (x + dx, z + dz);
                        if a < 0 || b < 0 || a >= w || b >= d {
                            continue;
                        }
                        let j = (b * w + a) as usize;
                        let rise = (nav.floor[j] - nav.floor[k]).abs();
                        if nav.cost[j] == 0 || rise > JOINED * 1.5 {
                            care = care.max(3);
                        } else if (dx == 0 || dz == 0) && rise > 0.6 {
                            // Joined on the grid, but a step this high on the side of a ramp has to be jumped.
                            care = care.max(5);
                        }
                    }
                }
                care
            })
            .collect();
        nav.cost = cost.clone();
        Roads {
            nav,
            plain: cost,
            shunned: vec![],
            flow: FlowField::default(),
            goal: None,
            around: FlowField::default(),
            around_at: None,
        }
    }

    fn index(&self, (x, z): Cell) -> usize {
        (z * self.nav.width + x) as usize
    }

    fn center(&self, c: Cell) -> Vec3 {
        self.nav.center(c.0, c.1)
    }

    /// The walkable cell a body at `p` stands on, or the nearest one at its level: under a bridge the grid only
    /// knows the deck. `None` when it is nowhere on the grid.
    fn footing(&self, p: Vec3) -> Option<Cell> {
        let fits = |c: Cell| {
            let k = self.index(c);
            let up = p.y - self.nav.floor[k];
            self.nav.cost[k] > 0 && (-1.3..2.0).contains(&up)
        };
        let here = self.nav.cell_of(p.x, p.z)?;
        if fits(here) {
            return Some(here);
        }
        let mut best: Option<(i32, Cell)> = None;
        for dz in -12i32..=12 {
            for dx in -12i32..=12 {
                let (x, z) = (here.0 as i32 + dx, here.1 as i32 + dz);
                if x < 0 || z < 0 || x >= self.nav.width as i32 || z >= self.nav.depth as i32 {
                    continue;
                }
                let c = (x as u32, z as u32);
                let d = dx * dx + dz * dz;
                if fits(c) && best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, c));
                }
            }
        }
        best.map(|b| b.1)
    }

    fn line(&self, a: Vec3, b: Vec3, most: u8) -> bool {
        let d = flat(b - a);
        let n = (d.length() / (self.nav.cell * 0.5)).ceil().max(1.0) as u32;
        let mut floor = a.y;
        let mut slack = 0.9;
        // A body can stand where the chart is closed: on the lip of a bank, against a wall. It may walk off such ground.
        let mut leaving = true;
        (0..=n).all(|i| {
            let p = a + d * (i as f32 / n as f32);
            let Some(c) = self.nav.cell_of(p.x, p.z) else {
                return false;
            };
            let k = self.index(c);
            leaving &= self.nav.cost[k] == 0;
            if leaving {
                return flat(p - a).length() < 1.5;
            }
            let rise = (self.nav.floor[k] - floor).abs();
            floor = self.nav.floor[k];
            let joined = rise <= JOINED + std::mem::take(&mut slack);
            joined && self.nav.cost[k] > 0 && self.nav.cost[k] <= most
        })
    }

    /// Whether a straight walk from `a` to `b` stays on ground.
    pub fn open(&self, a: Vec3, b: Vec3) -> bool {
        self.line(a, b, u8::MAX)
    }

    /// Metres one can walk from `a` along `dir`, at most `far`.
    pub fn room(&self, a: Vec3, dir: Vec3, far: f32) -> f32 {
        if self.open(a, a + dir * far) {
            return far;
        }
        let mut d = 0.0;
        while d + 0.7 < far && self.open(a, a + dir * (d + 0.7)) {
            d += 0.7;
        }
        d
    }

    /// Walking distances from the player are taken afresh when old or far off.
    pub fn survey(&mut self, body: &Body) {
        let Some(c) = self.footing(body.pos) else {
            return;
        };
        let stale = self.around_at.is_none_or(|(t, at)| {
            body.tick > t + 240 || at.0.abs_diff(c.0).max(at.1.abs_diff(c.1)) > 6
        });
        if stale {
            self.around.rebuild_within(&self.nav, Some(c), RANGE);
            self.around_at = Some((body.tick, c));
        }
    }

    /// Reckoned way to a place, longer where care is needed. `None` when no way is known.
    pub fn length(&self, to: Vec3) -> Option<f32> {
        let c = self.footing(to)?;
        self.around.distance(&self.nav, self.center(c))
    }

    /// Standing places from which a site at `at` can be reached by hand, nearest to walk to first.
    pub fn stands(&self, at: Vec3, reach: f32) -> Vec<Vec3> {
        let Some((cx, cz)) = self.nav.cell_of(at.x, at.z) else {
            return vec![];
        };
        let mut out: Vec<(f32, Vec3)> = vec![];
        for dz in -4i32..=4 {
            for dx in -4i32..=4 {
                let (x, z) = (cx as i32 + dx, cz as i32 + dz);
                if x < 0 || z < 0 || x >= self.nav.width as i32 || z >= self.nav.depth as i32 {
                    continue;
                }
                let c = (x as u32, z as u32);
                let p = self.center(c);
                if self.plain[self.index(c)] == 0
                    || flat_distance(p, at) > reach
                    || (p.y - at.y).abs() > 2.2
                {
                    continue;
                }
                if let Some(d) = self.around.distance(&self.nav, p) {
                    out.push((d + flat_distance(p, at) * 2.0, p));
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Points next to each other are no alternatives.
        let mut apart: Vec<Vec3> = vec![];
        for (_, p) in out {
            if apart.iter().all(|q| flat_distance(*q, p) > 1.9) {
                apart.push(p);
            }
        }
        apart
    }

    fn head_for(&mut self, to: Vec3) {
        let c = self.footing(to);
        if c != self.goal {
            self.goal = c;
            self.flow.rebuild_within(&self.nav, c, RANGE);
        }
    }

    /// The next cells on the way.
    fn path(&self, from: Cell, n: usize) -> Vec<Vec3> {
        let mut at = self.center(from);
        let mut out = vec![at];
        for _ in 0..n {
            let Some(d) = self.flow.direction(&self.nav, at) else {
                break;
            };
            let p = at + d * self.nav.cell;
            let Some(c) = self.nav.cell_of(p.x, p.z) else {
                break;
            };
            at = self.center(c);
            out.push(at);
        }
        out
    }

    /// Keeps off a place for a while. The goal's own cells stay open.
    fn shun(&mut self, at: Vec3, now: u64) {
        for (dx, dz) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            if let Some(c) = self.nav.cell_of(at.x + dx, at.z + dz)
                && Some(c) != self.goal
            {
                self.shunned.push((c, now + SHUN));
            }
        }
        self.redraw(now);
    }

    fn redraw(&mut self, now: u64) {
        self.shunned.retain(|s| s.1 > now);
        self.nav.cost.clone_from(&self.plain);
        for (c, _) in &self.shunned {
            let k = (c.1 * self.nav.width + c.0) as usize;
            // Dear, not closed: there may be no other way.
            if self.nav.cost[k] > 0 {
                self.nav.cost[k] = 40;
            }
        }
        self.goal = None;
        self.around_at = None;
    }

    fn expire(&mut self, now: u64) {
        if self.shunned.iter().any(|s| s.1 <= now) {
            self.redraw(now);
        }
    }
}

/// What walking toward a goal asks for now.
#[derive(Clone, Copy, Debug)]
pub enum Way {
    There,
    Go {
        dir: Vec3,
        /// A point on the way to look at.
        ahead: Vec3,
        jump: bool,
    },
    /// Tried everything for now.
    Lost,
}

#[derive(Default)]
pub struct Walk {
    goal: Vec3,
    best: f32,
    /// Ticks of trying since the way last got shorter, and of trying without moving.
    vain: u32,
    jam: u32,
    /// A side step or a step back in progress.
    detour: Option<(Vec3, u64)>,
    turns: u32,
    /// Places kept off since the last real gain, and how far it was when the last one was.
    tries: u32,
    from: f32,
    /// What it did to get loose, for the report.
    pub note: &'static str,
}

impl Walk {
    pub fn left(&self) -> f32 {
        self.best
    }

    /// `tried` says that the last answer was followed, so that waiting or fighting does not count as being stuck.
    pub fn step(
        &mut self,
        roads: &mut Roads,
        body: &Body,
        to: Vec3,
        near: f32,
        tried: bool,
    ) -> Way {
        roads.expire(body.tick);
        if flat_distance(self.goal, to) > 0.5 || self.goal == Vec3::ZERO {
            *self = Walk {
                goal: to,
                best: f32::MAX,
                turns: self.turns,
                note: "",
                ..Walk::default()
            };
        }
        let me = body.pos;
        let gap = flat_distance(me, to);
        if gap < near && (me.y - to.y).abs() < 2.2 {
            self.vain = 0;
            self.jam = 0;
            return Way::There;
        }
        roads.head_for(to);
        if self.note == STRANDED {
            self.note = "";
        }
        let Some(foot) = roads.footing(me) else {
            return self.stranded(body);
        };
        let center = roads.center(foot);
        let on_grid = flat_distance(center, me) < 1.0;
        let left = roads.flow.distance(&roads.nav, center).map(|d| {
            d + if on_grid {
                0.0
            } else {
                flat_distance(center, me) * 3.0
            }
        });
        let Some(left) = left else {
            self.note = "no way on the chart";
            self.vain += 1;
            if self.vain > 120 {
                self.vain = 0;
                return Way::Lost;
            }
            return self.go(flat(to - me).normalize_or_zero(), to, false);
        };
        if left < self.best - 0.5 {
            self.best = left;
            self.vain = 0;
            if self.from == 0.0 {
                self.from = left;
            } else if left < self.from - 12.0 {
                self.tries = 0;
                self.from = left;
            }
        } else if tried {
            self.vain += 1;
        }
        let slow = flat(body.vel).length() < body.speed * 0.35;
        if tried && slow && body.speed > 1.0 {
            self.jam += 1;
        } else {
            self.jam = self.jam.saturating_sub(2);
        }
        if self.tries >= 5 {
            *self = Walk {
                turns: self.turns,
                note: "no gain on five ways round",
                ..Walk::default()
            };
            return Way::Lost;
        }
        let path = roads.path(foot, 22);
        if let Some((dir, until)) = self.detour {
            if body.tick < until {
                return self.go(dir, me + dir * 4.0, self.jam > 10);
            }
            self.detour = None;
        }
        let ahead = if on_grid {
            path.iter()
                .rev()
                .find(|p| roads.line(me, **p, SAFE))
                .or(path.get(1))
                .or(path.first())
                .copied()
                .unwrap_or(to)
        } else {
            center
        };
        let ahead = if flat_distance(ahead, me) < 0.6 {
            to
        } else {
            ahead
        };
        let dir = flat(ahead - me).normalize_or_zero();
        // The longer it lasts, the more is tried: jump, step aside, then keep off the place and go round.
        if self.vain > 60 * 5 {
            self.note = "goes round";
            self.tries += 1;
            self.vain = 0;
            self.best = f32::MAX;
            self.from = 0.0;
            roads.shun(me + dir * 1.4, body.tick);
            self.detour = Some((self.sideways(roads, me, -dir), body.tick + 45));
        } else if self.jam > 45 || self.vain > 200 && self.vain.is_multiple_of(90) {
            self.jam = 0;
            self.note = "steps aside";
            let side = self.sideways(roads, me, dir);
            self.detour = Some((side, body.tick + 26));
        }
        let climbs = path.get(1).is_some_and(|p| p.y > me.y + 0.4);
        let jump = self.jam > if climbs { 6 } else { 14 };
        self.go(dir, ahead, jump)
    }

    fn go(&self, dir: Vec3, ahead: Vec3, jump: bool) -> Way {
        Way::Go { dir, ahead, jump }
    }

    /// Across `dir` and a little along it, to whichever side has room, now left, now right.
    fn sideways(&mut self, roads: &Roads, me: Vec3, dir: Vec3) -> Vec3 {
        self.turns += 1;
        let across = Vec3::new(-dir.z, 0.0, dir.x)
            * if self.turns.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
        let pick = |s: f32| (across * s + dir * 0.35).normalize_or_zero();
        if roads.room(me, pick(1.0), 2.5) >= roads.room(me, pick(-1.0), 2.5) {
            pick(1.0)
        } else {
            pick(-1.0)
        }
    }

    /// Below or outside all known ground: a ledge under a terrace. Walks off it, for a fall puts the player back.
    fn stranded(&mut self, body: &Body) -> Way {
        self.note = STRANDED;
        self.vain += 1;
        if self.vain > 60 * 40 {
            self.vain = 0;
            return Way::Lost;
        }
        let turn = (self.vain / 150) as f32 * 2.4 + self.turns as f32;
        let dir = forward(turn);
        self.go(dir, body.pos + dir * 5.0, self.vain % 40 > 20)
    }
}
