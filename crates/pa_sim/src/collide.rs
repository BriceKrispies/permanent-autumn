//! Static collision: a uniform grid over the level's colliders, upright-body movement and ray queries.

use glam::{Vec2, Vec3};
use pa_world::{Collider, Level, Surface};

use crate::DT;
use crate::math::flat;

/// Steepest walkable slope, 48 degrees.
const MIN_GROUND_NORMAL_Y: f32 = 0.669;
const MAX_SLOPE: f32 = 1.111;
const CELL: f32 = 4.0;
/// Part of a body's radius that still counts as standing on an edge. Just under 1 so that a body pushed flush
/// against a wall never counts as standing on it.
const SUPPORT: f32 = 0.9;
const MAX_SPEED: f32 = 120.0;

/// Collider indices bucketed by ground cell, stored flat to keep queries free of allocation.
struct Grid {
    origin: Vec2,
    width: usize,
    depth: usize,
    start: Vec<u32>,
    items: Vec<u32>,
}

/// The level together with the acceleration structure derived from it.
pub struct Place {
    pub level: Level,
    grid: Grid,
}

/// An upright body: `pos` is the centre of the feet.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub height: f32,
    pub step: f32,
    pub grounded: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MoveReport {
    /// Downward speed at the moment of touching the ground.
    pub landed: Option<f32>,
    pub hit_wall: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub y: f32,
    pub normal: Vec3,
    /// Standing on a collider rather than on the terrain.
    pub built: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub distance: f32,
    pub point: Vec3,
    pub normal: Vec3,
}

/// Horizontal outline of a collider, or of the part of it that blocks a body.
enum Footprint {
    Rect {
        center: Vec2,
        axis: Vec2,
        half: Vec2,
    },
    Disc {
        center: Vec2,
        radius: f32,
    },
}

impl Footprint {
    /// Signed distance from `p` to the outline and the outward direction there.
    fn distance(&self, p: Vec2) -> (f32, Vec2) {
        match *self {
            Footprint::Disc { center, radius } => {
                let d = p - center;
                let len = d.length();
                (len - radius, if len > 1e-5 { d / len } else { Vec2::X })
            }
            Footprint::Rect { center, axis, half } => {
                let side = Vec2::new(-axis.y, axis.x);
                let d = p - center;
                let local = Vec2::new(d.dot(axis), d.dot(side));
                let q = local.abs() - half;
                let sign = Vec2::new(1f32.copysign(local.x), 1f32.copysign(local.y));
                if q.x > 0.0 || q.y > 0.0 {
                    let out = q.max(Vec2::ZERO);
                    let len = out.length();
                    let n = out / len * sign;
                    (len, axis * n.x + side * n.y)
                } else if q.x > q.y {
                    (q.x, axis * sign.x)
                } else {
                    (q.y, side * sign.y)
                }
            }
        }
    }
}

/// The inclined slab in its own terms: length along the ground, direction and rise per metre.
struct Incline {
    a: Vec3,
    axis: Vec2,
    length: f32,
    slope: f32,
}

fn incline(a: Vec3, b: Vec3) -> Option<Incline> {
    let d = Vec2::new(b.x - a.x, b.z - a.z);
    let length = d.length();
    (length > 1e-3).then(|| Incline {
        a,
        axis: d / length,
        length,
        slope: (b.y - a.y) / length,
    })
}

impl Incline {
    fn along(&self, p: Vec2) -> f32 {
        (p - Vec2::new(self.a.x, self.a.z))
            .dot(self.axis)
            .clamp(0.0, self.length)
    }

    fn section(&self, lo: f32, hi: f32, half_width: f32) -> Footprint {
        Footprint::Rect {
            center: Vec2::new(self.a.x, self.a.z) + self.axis * (lo + hi) * 0.5,
            axis: self.axis,
            half: Vec2::new((hi - lo) * 0.5, half_width),
        }
    }

    /// Height a body of this radius may be below the surface ahead of it and still walk up.
    fn step(&self, radius: f32, step: f32) -> f32 {
        if self.slope.abs() <= MAX_SLOPE {
            step.max(radius * self.slope.abs() * 1.5 + 0.1)
        } else {
            step
        }
    }
}

fn box_axis(yaw: f32) -> Vec2 {
    Vec2::new(yaw.cos(), -yaw.sin())
}

fn xz(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

fn bounds(c: &Collider) -> (Vec2, Vec2) {
    match *c {
        Collider::Box { center, half, yaw } => {
            let (s, c) = (yaw.sin().abs(), yaw.cos().abs());
            let e = Vec2::new(half.x * c + half.z * s, half.x * s + half.z * c);
            (xz(center) - e, xz(center) + e)
        }
        Collider::Cylinder { base, radius, .. } => (xz(base) - radius, xz(base) + radius),
        Collider::Ramp {
            a, b, half_width, ..
        } => (xz(a).min(xz(b)) - half_width, xz(a).max(xz(b)) + half_width),
    }
}

/// Outline of the part of `c` that a body between `feet` and `head` cannot pass.
fn blocking(c: &Collider, feet: f32, head: f32, step: f32, radius: f32) -> Option<Footprint> {
    match *c {
        Collider::Box { center, half, yaw } => {
            (center.y + half.y > feet + step && center.y - half.y < head).then(|| Footprint::Rect {
                center: xz(center),
                axis: box_axis(yaw),
                half: Vec2::new(half.x, half.z),
            })
        }
        Collider::Cylinder {
            base,
            radius: r,
            height,
        } => (base.y + height > feet + step && base.y < head).then(|| Footprint::Disc {
            center: xz(base),
            radius: r,
        }),
        Collider::Ramp {
            a,
            b,
            half_width,
            thickness,
        } => {
            let i = incline(a, b)?;
            // The surface height is linear along the slab, so the blocking part is one interval of its length.
            let low = feet + i.step(radius, step) - a.y;
            let high = head + thickness - a.y;
            let (lo, hi) = if i.slope.abs() < 1e-4 {
                if 0.0 > low && 0.0 < high {
                    (0.0, i.length)
                } else {
                    return None;
                }
            } else if i.slope > 0.0 {
                (low / i.slope, high / i.slope)
            } else {
                (high / i.slope, low / i.slope)
            };
            let (lo, hi) = (lo.max(0.0), hi.min(i.length));
            (lo < hi).then(|| i.section(lo, hi, half_width))
        }
    }
}

/// Top surface of `c` under a body at `p`, if the body can stand there from `feet`.
fn support(c: &Collider, p: Vec2, feet: f32, step: f32, radius: f32) -> Option<(f32, Vec3)> {
    let (outline, top, normal, reach) = match *c {
        Collider::Box { center, half, yaw } => (
            Footprint::Rect {
                center: xz(center),
                axis: box_axis(yaw),
                half: Vec2::new(half.x, half.z),
            },
            center.y + half.y,
            Vec3::Y,
            step,
        ),
        Collider::Cylinder {
            base,
            radius: r,
            height,
        } => (
            Footprint::Disc {
                center: xz(base),
                radius: r,
            },
            base.y + height,
            Vec3::Y,
            step,
        ),
        Collider::Ramp {
            a, b, half_width, ..
        } => {
            let i = incline(a, b)?;
            let top = a.y + i.slope * i.along(p);
            let normal = Vec3::new(-i.slope * i.axis.x, 1.0, -i.slope * i.axis.y).normalize();
            (
                i.section(0.0, i.length, half_width),
                top,
                normal,
                i.step(radius, step),
            )
        }
    };
    (top <= feet + reach && outline.distance(p).0 <= radius * SUPPORT).then_some((top, normal))
}

/// Lowest underside of `c` at `p`, if the body is beneath the collider's outline.
fn underside(c: &Collider, p: Vec2, radius: f32) -> Option<f32> {
    let (outline, bottom) = match *c {
        Collider::Box { center, half, yaw } => (
            Footprint::Rect {
                center: xz(center),
                axis: box_axis(yaw),
                half: Vec2::new(half.x, half.z),
            },
            center.y - half.y,
        ),
        Collider::Cylinder {
            base, radius: r, ..
        } => (
            Footprint::Disc {
                center: xz(base),
                radius: r,
            },
            base.y,
        ),
        Collider::Ramp {
            a,
            b,
            half_width,
            thickness,
        } => {
            let i = incline(a, b)?;
            (
                i.section(0.0, i.length, half_width),
                a.y + i.slope * i.along(p) - thickness,
            )
        }
    };
    (outline.distance(p).0 <= radius * SUPPORT).then_some(bottom)
}

impl Grid {
    fn new(level: &Level) -> Grid {
        let size = level.ground.size();
        let width = (size.x / CELL).ceil().max(1.0) as usize;
        let depth = (size.y / CELL).ceil().max(1.0) as usize;
        let mut grid = Grid {
            origin: level.ground.origin,
            width,
            depth,
            start: vec![0; width * depth + 1],
            items: Vec::new(),
        };
        for c in &level.colliders {
            let (lo, hi) = bounds(c);
            grid.each_cell(lo, hi, |start, _, i| start[i + 1] += 1);
        }
        for i in 0..width * depth {
            grid.start[i + 1] += grid.start[i];
        }
        grid.items = vec![0; grid.start[width * depth] as usize];
        let mut next = grid.start.clone();
        for (k, c) in level.colliders.iter().enumerate() {
            let (lo, hi) = bounds(c);
            grid.each_cell(lo, hi, |_, items, i| {
                items[next[i] as usize] = k as u32;
                next[i] += 1;
            });
        }
        grid
    }

    /// Cell range covering a rectangle; anything outside the level belongs to the border cells.
    fn range(&self, lo: Vec2, hi: Vec2) -> (usize, usize, usize, usize) {
        let at = |v: f32, n: usize| (v / CELL).clamp(0.0, (n - 1) as f32) as usize;
        let (a, b) = (lo - self.origin, hi - self.origin);
        (
            at(a.x, self.width),
            at(b.x, self.width),
            at(a.y, self.depth),
            at(b.y, self.depth),
        )
    }

    fn each_cell(&mut self, lo: Vec2, hi: Vec2, mut f: impl FnMut(&mut [u32], &mut [u32], usize)) {
        let (x0, x1, z0, z1) = self.range(lo, hi);
        for z in z0..=z1 {
            for x in x0..=x1 {
                f(&mut self.start, &mut self.items, z * self.width + x);
            }
        }
    }
}

impl Place {
    pub fn new(level: Level) -> Place {
        let grid = Grid::new(&level);
        Place { level, grid }
    }

    /// Visits every collider whose cell touches the square around `p`. One collider may be visited more than once,
    /// so `f` must not mind repeats.
    fn near(&self, p: Vec2, reach: f32, mut f: impl FnMut(&Collider)) {
        let (x0, x1, z0, z1) = self.grid.range(p - reach, p + reach);
        for z in z0..=z1 {
            for x in x0..=x1 {
                let i = z * self.grid.width + x;
                for &k in
                    &self.grid.items[self.grid.start[i] as usize..self.grid.start[i + 1] as usize]
                {
                    f(&self.level.colliders[k as usize]);
                }
            }
        }
    }

    /// The surface a body at `pos` stands on or would fall to.
    pub fn ground(&self, pos: Vec3, radius: f32, step: f32) -> Ground {
        let mut best = Ground {
            y: self.level.ground.height(pos.x, pos.z),
            normal: self.level.ground.normal(pos.x, pos.z),
            built: false,
        };
        self.near(xz(pos), radius, |c| {
            if let Some((y, normal)) = support(c, xz(pos), pos.y, step, radius)
                && y > best.y
            {
                best = Ground {
                    y,
                    normal,
                    built: true,
                };
            }
        });
        best
    }

    pub fn surface(&self, pos: Vec3, built: bool) -> Surface {
        if built {
            Surface::Cobble
        } else {
            self.level.ground.surface(pos.x, pos.z)
        }
    }

    pub fn in_water(&self, pos: Vec3) -> bool {
        self.level.water.iter().any(|w| {
            pos.x >= w.min.x
                && pos.z >= w.min.y
                && pos.x <= w.max.x
                && pos.z <= w.max.y
                && pos.y < w.level
        })
    }

    /// Whether a body fits at `pos` without touching anything solid.
    pub fn is_free(&self, pos: Vec3, radius: f32, height: f32, step: f32) -> bool {
        let mut free = self.level.ground.contains(pos.x, pos.z);
        self.near(xz(pos), radius, |c| {
            if let Some(f) = blocking(c, pos.y, pos.y + height, step, radius) {
                free &= f.distance(xz(pos)).0 >= radius - 1e-3;
            }
        });
        free
    }

    /// Move a body by its velocity for one tick, sliding along walls, stepping up ledges and following ground.
    pub fn move_body(&self, b: &mut Body) -> MoveReport {
        let mut report = MoveReport::default();
        b.vel = b.vel.clamp_length_max(MAX_SPEED);
        let was_grounded = b.grounded && b.vel.y <= 0.0;
        // Sub-steps shorter than half the radius cannot skip past even a thin wall.
        let steps = (flat(b.vel).length() * DT / (b.radius * 0.5))
            .ceil()
            .clamp(1.0, 32.0);
        let dt = DT / steps;
        b.grounded = false;
        for _ in 0..steps as u32 {
            // The velocity is read anew each time because contacts bend it.
            self.slide(b, flat(b.vel) * dt, &mut report);
            self.rise_or_fall(b, b.vel.y * dt, was_grounded, &mut report);
        }
        report
    }

    /// Position moved inside the edge of the level.
    fn bounded(&self, pos: Vec3, radius: f32) -> Vec3 {
        let lo = self.level.ground.origin + radius;
        let hi = lo + self.level.ground.size() - 2.0 * radius;
        Vec3::new(pos.x.clamp(lo.x, hi.x), pos.y, pos.z.clamp(lo.y, hi.y))
    }

    /// Whether a body touches nothing beyond the overlap that stepping off an edge may leave.
    pub(crate) fn fits(&self, pos: Vec3, radius: f32, height: f32, step: f32) -> bool {
        self.is_free(pos, radius * (SUPPORT - 0.02), height, step)
    }

    fn slide(&self, b: &mut Body, d: Vec3, report: &mut MoveReport) {
        let from = b.pos;
        b.pos += d;
        let field = &self.level.ground;
        let mut h = field.height(b.pos.x, b.pos.z);
        if h > b.pos.y {
            let n = field.normal(b.pos.x, b.pos.z);
            if n.y < MIN_GROUND_NORMAL_Y {
                let uphill = -flat(n).normalize_or_zero();
                let climb = d.dot(uphill);
                if climb > 0.0 {
                    b.pos -= uphill * climb;
                    b.vel -= uphill * b.vel.dot(uphill).max(0.0);
                    report.hit_wall = true;
                }
                h = field.height(b.pos.x, b.pos.z);
            }
            if h > b.pos.y + b.step {
                b.pos = from;
                b.vel.x = 0.0;
                b.vel.z = 0.0;
                report.hit_wall = true;
                return;
            }
        }
        // Two passes settle a body in a corner; a third would only polish.
        for _ in 0..2 {
            let mut pos = b.pos;
            let mut vel = b.vel;
            self.near(xz(b.pos), b.radius, |c| {
                let Some(f) = blocking(c, pos.y, pos.y + b.height, b.step, b.radius) else {
                    return;
                };
                let (dist, n) = f.distance(xz(pos));
                if dist < b.radius {
                    let n = Vec3::new(n.x, 0.0, n.y);
                    pos += n * (b.radius - dist);
                    vel -= n * vel.dot(n).min(0.0);
                    report.hit_wall = true;
                }
            });
            // The edge of the level is one more wall. It has to take part here: applied after the walls had their say,
            // it would press a body back into whatever just pushed it out.
            b.pos = self.bounded(pos, b.radius);
            report.hit_wall |= b.pos != pos;
            b.vel = vel;
        }
        // Wedged between two things that push each other's way: not moving is the only safe answer.
        let free = |p: Vec3| self.fits(p, b.radius, b.height, b.step);
        if report.hit_wall && !free(b.pos) && free(from) {
            b.pos = from;
            b.vel.x = 0.0;
            b.vel.z = 0.0;
        }
    }

    fn rise_or_fall(&self, b: &mut Body, dy: f32, was_grounded: bool, report: &mut MoveReport) {
        let ground = self.ground(b.pos, b.radius, b.step);
        let mut y = b.pos.y + dy;
        if dy > 0.0 {
            let head = b.pos.y + b.height;
            self.near(xz(b.pos), b.radius, |c| {
                if let Some(bottom) = underside(c, xz(b.pos), b.radius)
                    && bottom >= head - 0.05
                    && bottom < y + b.height
                {
                    y = bottom - b.height;
                    b.vel.y = 0.0;
                }
            });
            b.pos.y = if ground.built { y } else { y.max(ground.y) };
            return;
        }
        let follow = if was_grounded || b.grounded {
            b.step
        } else {
            0.0
        };
        if y > ground.y + follow {
            b.pos.y = y;
            b.grounded = false;
            return;
        }
        b.pos.y = ground.y;
        if ground.normal.y < MIN_GROUND_NORMAL_Y {
            let downhill = flat(ground.normal).normalize_or_zero();
            let slope = flat(ground.normal).length() / ground.normal.y;
            b.vel += downhill * 9.0 * DT;
            b.vel.y = -b.vel.dot(downhill).max(0.0) * slope;
            return;
        }
        if !was_grounded && report.landed.is_none() {
            report.landed = Some(-b.vel.y);
        }
        b.vel.y = 0.0;
        b.grounded = true;
    }

    /// First solid thing along a ray.
    pub fn raycast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<RayHit> {
        let mut best = self.ray_terrain(from, dir, max);
        let mut limit = best.map_or(max, |h| h.distance);
        let mut test = |c: &Collider| {
            if let Some((t, normal)) = ray_collider(c, from, dir)
                && t < limit
            {
                limit = t;
                best = Some(RayHit {
                    distance: t,
                    point: from + dir * t,
                    normal,
                });
            }
        };
        // Walk the ray in cell-sized pieces so that only nearby colliders are tested.
        let flat_len = flat(dir).length() * max;
        let pieces = (flat_len / CELL).ceil().max(1.0);
        for i in 0..pieces as u32 {
            let mid = from + dir * max * ((i as f32 + 0.5) / pieces);
            self.near(xz(mid), flat_len / pieces * 0.5 + 0.01, &mut test);
        }
        best
    }

    pub fn segment_clear(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let len = d.length();
        len < 1e-3 || self.raycast(a, d / len, len).is_none()
    }

    fn ray_terrain(&self, from: Vec3, dir: Vec3, max: f32) -> Option<RayHit> {
        let field = &self.level.ground;
        let above = |t: f32| {
            let p = from + dir * t;
            p.y - field.height(p.x, p.z)
        };
        let stride = (field.spacing * 0.5).min(max).max(0.05);
        let mut lo = 0.0;
        while lo < max {
            let hi = (lo + stride).min(max);
            if above(hi) <= 0.0 {
                let (mut a, mut b) = (lo, hi);
                for _ in 0..12 {
                    let m = (a + b) * 0.5;
                    if above(m) > 0.0 { a = m } else { b = m }
                }
                let point = from + dir * b;
                return Some(RayHit {
                    distance: b,
                    point,
                    normal: field.normal(point.x, point.z),
                });
            }
            lo = hi;
        }
        None
    }
}

/// Entry distance and face normal of a ray against an axis-aligned box centred on the origin.
fn ray_box(o: Vec3, d: Vec3, half: Vec3) -> Option<(f32, Vec3)> {
    let (mut near, mut far, mut normal) = (0.0f32, f32::INFINITY, None);
    for i in 0..3 {
        if d[i].abs() < 1e-8 {
            if o[i].abs() > half[i] {
                return None;
            }
            continue;
        }
        let (t0, t1) = (
            (-half[i] * d[i].signum() - o[i]) / d[i],
            (half[i] * d[i].signum() - o[i]) / d[i],
        );
        if t0 > near {
            near = t0;
            let mut n = Vec3::ZERO;
            n[i] = -d[i].signum();
            normal = Some(n);
        }
        far = far.min(t1);
    }
    // A ray that starts inside reports nothing, so that something embedded in a wall can leave it.
    (near <= far).then_some(normal.map(|n| (near, n))).flatten()
}

fn ray_collider(c: &Collider, from: Vec3, dir: Vec3) -> Option<(f32, Vec3)> {
    match *c {
        Collider::Box { center, half, yaw } => {
            let axis = box_axis(yaw);
            let (u, w) = (
                Vec3::new(axis.x, 0.0, axis.y),
                Vec3::new(-axis.y, 0.0, axis.x),
            );
            let o = from - center;
            let (t, n) = ray_box(
                Vec3::new(o.dot(u), o.y, o.dot(w)),
                Vec3::new(dir.dot(u), dir.y, dir.dot(w)),
                half,
            )?;
            Some((t, u * n.x + Vec3::Y * n.y + w * n.z))
        }
        Collider::Cylinder {
            base,
            radius,
            height,
        } => {
            let o = from - base;
            let (a, b, k) = (
                dir.x * dir.x + dir.z * dir.z,
                o.x * dir.x + o.z * dir.z,
                o.x * o.x + o.z * o.z - radius * radius,
            );
            if k > 0.0 && a > 1e-9 {
                let disc = b * b - a * k;
                if disc >= 0.0 {
                    let t = (-b - disc.sqrt()) / a;
                    let y = o.y + dir.y * t;
                    if t >= 0.0 && (0.0..=height).contains(&y) {
                        return Some((t, flat(o + dir * t) / radius));
                    }
                }
            }
            let (cap, n) = if dir.y < 0.0 {
                (height, Vec3::Y)
            } else {
                (0.0, -Vec3::Y)
            };
            let t = (cap - o.y) / dir.y;
            let p = o + dir * t;
            (t.is_finite() && t >= 0.0 && p.x * p.x + p.z * p.z <= radius * radius)
                .then_some((t, n))
        }
        Collider::Ramp {
            a,
            b,
            half_width,
            thickness,
        } => {
            let i = incline(a, b)?;
            let (u, w) = (
                Vec3::new(i.axis.x, 0.0, i.axis.y),
                Vec3::new(-i.axis.y, 0.0, i.axis.x),
            );
            // Shearing by the slope turns the slab into a box and keeps the ray straight.
            let shear = |v: Vec3| {
                let s = v.dot(u);
                Vec3::new(s, v.y - i.slope * s, v.dot(w))
            };
            let half = Vec3::new(i.length * 0.5, thickness * 0.5, half_width);
            let o = shear(from - a) - Vec3::new(half.x, -half.y, 0.0);
            let (t, n) = ray_box(o, shear(dir), half)?;
            let normal = (u * (n.x - i.slope * n.y) + Vec3::Y * n.y + w * n.z).normalize();
            Some((t, normal))
        }
    }
}
