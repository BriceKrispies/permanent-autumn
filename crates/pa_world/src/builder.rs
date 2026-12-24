//! Shared tools for composing a region: terrain features, paths, water, placement, scatter, navigation.

use crate::footprint::{Shape, shapes};
use crate::noise::fbm;
use crate::*;
use glam::{Quat, Vec2, Vec3};

/// Dense samples along a smooth curve through the control points.
pub fn curve(points: &[Vec2], step: f32) -> Vec<Vec2> {
    let n = points.len();
    if n < 2 {
        return points.to_vec();
    }
    let at = |i: isize| points[i.clamp(0, n as isize - 1) as usize];
    let mut out = Vec::new();
    for i in 0..n as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let k = (b.distance(c) / step).ceil().max(1.0) as usize;
        for j in 0..k {
            let t = j as f32 / k as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3));
        }
    }
    out.push(points[n - 1]);
    out
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Yaw that turns a model's front (+Z) along `dir`.
pub fn yaw_to(dir: Vec2) -> f32 {
    dir.x.atan2(dir.y)
}

/// Distance to the nearest curve sample and that sample's index, per grid vertex.
pub struct PathField {
    pub distance: Vec<f32>,
    nearest: Vec<u32>,
}

pub struct Builder {
    /// Trodden ground where nothing small grows.
    pub bare: Vec<(Vec2, f32)>,
    pub level: Level,
    pub rng: Rng,
    pub seed: u32,
    /// Circles already taken by solid objects.
    taken: Vec<(Vec2, f32)>,
    cells: std::collections::BTreeMap<(i32, i32), Vec<u32>>,
}

const HASH: f32 = 8.0;

impl Builder {
    pub fn new(region: RegionId, seed: u64, layout: u32, half: f32) -> Self {
        let rng = Rng::new(seed).fork(region.name()).fork(&layout.to_string());
        let empty = EncounterArea { center: Vec3::ZERO, radius: 0.0, spawn_points: vec![] };
        let level = Level {
            region,
            seed,
            layout,
            ground: Heightfield::flat(half, 1.0, 0.0),
            water: vec![],
            placements: vec![],
            colliders: vec![],
            nav: NavGrid::default(),
            player_start: Vec3::ZERO,
            player_yaw: 0.0,
            encounters: vec![],
            boss_arena: empty,
            sites: vec![],
            landmarks: vec![],
            paths: vec![],
            kill_height: -30.0,
        };
        Builder { level, seed: (seed as u32) ^ (layout * 7919), rng, bare: vec![], taken: vec![], cells: Default::default() }
    }

    /// Replace each height with `f(position, current)`.
    pub fn shape(&mut self, f: impl Fn(Vec2, f32) -> f32) {
        let g = &mut self.level.ground;
        for iz in 0..g.depth {
            for ix in 0..g.width {
                let i = g.index(ix, iz);
                g.heights[i] = f(g.position(ix, iz), g.heights[i]);
            }
        }
    }

    pub fn field(&self, line: &[Vec2], reach: f32) -> PathField {
        let g = &self.level.ground;
        let mut distance = vec![f32::MAX; g.heights.len()];
        let mut nearest = vec![0; g.heights.len()];
        for (k, p) in line.iter().enumerate() {
            let lo = ((*p - g.origin - reach) / g.spacing).max(Vec2::ZERO);
            let hi = ((*p - g.origin + reach) / g.spacing).max(Vec2::ZERO);
            for iz in lo.y as u32..=(hi.y as u32).min(g.depth - 1) {
                for ix in lo.x as u32..=(hi.x as u32).min(g.width - 1) {
                    let i = g.index(ix, iz);
                    let d = g.position(ix, iz).distance(*p);
                    if d < distance[i] {
                        (distance[i], nearest[i]) = (d, k as u32);
                    }
                }
            }
        }
        PathField { distance, nearest }
    }

    /// Set part of a vertex's splat to one surface.
    pub fn paint(&mut self, i: usize, s: Surface, amount: f32) {
        let w = &mut self.level.ground.splat[i];
        let a = amount.clamp(0.0, 1.0);
        for (k, v) in w.iter_mut().enumerate() {
            let target = if k == s as usize { 255.0 } else { 0.0 };
            *v = (*v as f32 + (target - *v as f32) * a).round() as u8;
        }
    }

    pub fn paint_where(&mut self, s: Surface, f: impl Fn(Vec2, f32) -> f32) {
        for iz in 0..self.level.ground.depth {
            for ix in 0..self.level.ground.width {
                let i = self.level.ground.index(ix, iz);
                let a = f(self.level.ground.position(ix, iz), self.level.ground.heights[i]);
                if a > 0.0 {
                    self.paint(i, s, a);
                }
            }
        }
    }

    /// Lay a path: smooth its long profile, level the ground across it and surface it.
    pub fn road(&mut self, control: &[Vec2], half_width: f32, surface: Surface, shoulder: f32) -> PathField {
        let line = curve(control, 0.7);
        let raw: Vec<f32> = line.iter().map(|p| self.level.ground.height(p.x, p.y)).collect();
        let win = 9usize;
        let profile: Vec<f32> = (0..raw.len())
            .map(|i| {
                let (a, b) = (i.saturating_sub(win), (i + win + 1).min(raw.len()));
                raw[a..b].iter().sum::<f32>() / (b - a) as f32
            })
            .collect();
        let field = self.field(&line, half_width + shoulder + 2.0);
        for iz in 0..self.level.ground.depth {
            for ix in 0..self.level.ground.width {
                let i = self.level.ground.index(ix, iz);
                let d = field.distance[i];
                if d > half_width + shoulder + 1.0 {
                    continue;
                }
                let p = self.level.ground.position(ix, iz);
                let k = 1.0 - smoothstep(half_width * 0.9, half_width + shoulder, d);
                let h = &mut self.level.ground.heights[i];
                *h += (profile[field.nearest[i] as usize] - *h) * k;
                let ragged = d + fbm(p.x * 0.55, p.y * 0.55, 2, self.seed) * 0.75;
                self.paint(i, Surface::Dirt, 1.0 - smoothstep(half_width - 0.1, half_width + 1.1, ragged));
                self.paint(i, surface, 1.0 - smoothstep(half_width - 0.9, half_width - 0.05, ragged));
            }
        }
        self.level.paths.push(line.iter().step_by(6).copied().chain(line.last().copied()).collect());
        field
    }

    /// Carve a watercourse with a constant surface level and register the water along it.
    pub fn stream(&mut self, control: &[Vec2], half_width: f32, level: f32, depth: f32, speed: f32) -> PathField {
        let line = curve(control, 0.8);
        let field = self.field(&line, half_width + 9.0);
        let seed = self.seed;
        for iz in 0..self.level.ground.depth {
            for ix in 0..self.level.ground.width {
                let i = self.level.ground.index(ix, iz);
                let p = self.level.ground.position(ix, iz);
                let d = field.distance[i] + fbm(p.x * 0.3, p.y * 0.3, 2, seed + 5) * 1.1;
                if d > half_width + 5.0 {
                    continue;
                }
                let h = &mut self.level.ground.heights[i];
                let bank = level + 0.35 + (*h - level - 0.35).max(0.0) * smoothstep(half_width + 0.3, half_width + 4.5, d);
                let bed = level - depth * (1.0 - (d / half_width).clamp(0.0, 1.0).powi(2));
                *h = bed + (bank - bed) * smoothstep(half_width * 0.72, half_width + 0.5, d);
                self.paint(i, Surface::Dirt, 1.0 - smoothstep(half_width - 0.2, half_width + 1.6, d));
                self.paint(i, Surface::Rock, 0.7 * (1.0 - smoothstep(half_width - 1.4, half_width + 0.4, d)));
            }
        }
        // One rectangle per stretch so the flow follows the bends; rectangles are disjoint along the main axis.
        let g = &self.level.ground;
        let end = g.origin + g.size();
        let main_z = (line[line.len() - 1] - line[0]).abs();
        let along_z = main_z.y >= main_z.x;
        let axis = |p: Vec2| if along_z { p.y } else { p.x };
        let (first, last) = (axis(line[0]), axis(line[line.len() - 1]));
        let lo_end = if along_z { g.origin.y } else { g.origin.x };
        let hi_end = if along_z { end.y } else { end.x };
        let pieces = ((last - first).abs() / 14.0).ceil().max(1.0) as usize;
        for k in 0..pieces {
            let a = first + (last - first) * k as f32 / pieces as f32;
            let b = first + (last - first) * (k + 1) as f32 / pieces as f32;
            let find = |v: f32| *line.iter().min_by(|p, q| (axis(**p) - v).abs().total_cmp(&(axis(**q) - v).abs())).expect("non-empty");
            let (pa, pb) = (find(a), find(b));
            let (mut lo, mut hi) = (a.min(b), a.max(b));
            if lo <= first.min(last) + 0.01 {
                lo = lo_end;
            }
            if hi >= first.max(last) - 0.01 {
                hi = hi_end;
            }
            let r = half_width + 12.0;
            let (s0, s1) = if along_z { (pa.x.min(pb.x) - r, pa.x.max(pb.x) + r) } else { (pa.y.min(pb.y) - r, pa.y.max(pb.y) + r) };
            let (min, max) = if along_z { (Vec2::new(s0, lo), Vec2::new(s1, hi)) } else { (Vec2::new(lo, s0), Vec2::new(hi, s1)) };
            self.level.water.push(WaterBody { min: min.max(g.origin), max: max.min(end), level, flow: (pb - pa).normalize_or(Vec2::Y) * speed });
        }
        field
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.level.ground.height(x, z)
    }

    pub fn slope(&self, x: f32, z: f32) -> f32 {
        self.level.ground.normal(x, z).y
    }

    pub fn under_water(&self, x: f32, z: f32, margin: f32) -> bool {
        let h = self.height(x, z);
        self.level.water.iter().any(|w| x >= w.min.x && x <= w.max.x && z >= w.min.y && z <= w.max.y && h < w.level + margin)
    }

    pub fn is_free(&self, p: Vec2, r: f32) -> bool {
        let reach = (r + 12.0) / HASH;
        let c = p / HASH;
        for i in (c.x - reach).floor() as i32..=(c.x + reach).floor() as i32 {
            for j in (c.y - reach).floor() as i32..=(c.y + reach).floor() as i32 {
                if let Some(v) = self.cells.get(&(i, j)) {
                    if v.iter().any(|&k| self.taken[k as usize].0.distance(p) < self.taken[k as usize].1 + r) {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn reserve(&mut self, p: Vec2, r: f32) {
        self.cells.entry(((p.x / HASH).floor() as i32, (p.y / HASH).floor() as i32)).or_default().push(self.taken.len() as u32);
        self.taken.push((p, r));
    }

    pub fn reserve_line(&mut self, line: &[Vec2], r: f32) {
        for p in curve(line, r.max(1.0)) {
            self.reserve(p, r);
        }
    }

    /// Place a model with its base at `position`, registering its colliders and footprint.
    pub fn put_at(&mut self, asset: &str, position: Vec3, yaw: f32, scale: f32, tint: Vec3) {
        let rot = Quat::from_rotation_y(yaw);
        let mut radius: f32 = 0.0;
        for s in shapes(asset) {
            let (off, r) = match *s {
                Shape::Post { x, z, radius, height, base } => {
                    let c = position + rot * Vec3::new(x, base, z) * scale;
                    self.level.colliders.push(Collider::Cylinder { base: c - Vec3::Y * 0.4, radius: radius * scale, height: height * scale + 0.4 });
                    (Vec2::new(x, z), radius)
                }
                Shape::Block { center, half, turn } => {
                    self.level.colliders.push(Collider::Box { center: position + rot * Vec3::from(center) * scale, half: Vec3::from(half) * scale, yaw: yaw + turn });
                    (Vec2::new(center[0], center[2]), half[0].hypot(half[2]))
                }
                Shape::Slope { a, b, half_width, thickness } => {
                    let q = |v: [f32; 3]| position + rot * Vec3::from(v) * scale;
                    self.level.colliders.push(Collider::Ramp { a: q(a), b: q(b), half_width: half_width * scale, thickness: thickness * scale });
                    (Vec2::new((a[0] + b[0]) * 0.5, (a[2] + b[2]) * 0.5), half_width)
                }
            };
            radius = radius.max((off.length() + r) * scale);
        }
        if radius > 0.0 {
            self.reserve(Vec2::new(position.x, position.z), radius);
        }
        self.level.placements.push(Placement { asset: asset.into(), position, rotation: rot, scale: Vec3::splat(scale), tint, dressing: false });
    }

    pub fn put(&mut self, asset: &str, x: f32, z: f32, yaw: f32, scale: f32) {
        let y = self.height(x, z);
        self.put_at(asset, Vec3::new(x, y, z), yaw, scale, Vec3::ONE);
    }

    /// Ground cover: aligned to the slope, no collision, thinned by quality settings.
    pub fn dress(&mut self, asset: &str, x: f32, z: f32, scale: f32, tint: Vec3) {
        if self.bare.iter().any(|(c, r)| c.distance(Vec2::new(x, z)) < *r) {
            return;
        }
        let n = self.level.ground.normal(x, z);
        let yaw = self.rng.range(0.0, std::f32::consts::TAU);
        let rotation = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, 0.8).normalize()) * Quat::from_rotation_y(yaw);
        let position = Vec3::new(x, self.height(x, z), z);
        self.level.placements.push(Placement { asset: asset.into(), position, rotation, scale: Vec3::splat(scale), tint, dressing: true });
    }

    /// Visit jittered grid points `spacing` apart over the whole map.
    pub fn scatter(&mut self, spacing: f32, mut f: impl FnMut(&mut Self, Vec2, f32)) {
        let g = &self.level.ground;
        let (o, s) = (g.origin, g.size());
        let (nx, nz) = ((s.x / spacing) as u32, (s.y / spacing) as u32);
        for j in 0..nz {
            for i in 0..nx {
                let jit = Vec2::new(self.rng.f32(), self.rng.f32());
                let roll = self.rng.f32();
                f(self, o + (Vec2::new(i as f32, j as f32) + jit) * spacing, roll);
            }
        }
    }

    /// Repeat a piece of length `len` along a line, following the ground and skipping `skip` points.
    pub fn run(&mut self, assets: &[&str], line: &[Vec2], len: f32, skip: impl Fn(Vec2) -> bool) {
        let mut at = 0.0;
        let total: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let point = |s: f32| {
            let mut left = s;
            for w in line.windows(2) {
                let d = w[0].distance(w[1]);
                if left <= d {
                    return w[0].lerp(w[1], left / d.max(1e-4));
                }
                left -= d;
            }
            line[line.len() - 1]
        };
        while at + len * 0.6 <= total {
            let (a, b) = (point(at), point((at + len).min(total)));
            at += len;
            let m = (a + b) * 0.5;
            if skip(m) {
                continue;
            }
            let dir = (b - a).normalize_or(Vec2::X);
            let asset = *self.rng.pick(assets);
            // Pieces run along their local X axis.
            let yaw = (-dir.y).atan2(dir.x);
            let y = self.height(a.x, a.y).min(self.height(b.x, b.y)).min(self.height(m.x, m.y));
            self.put_at(asset, Vec3::new(m.x, y, m.y), yaw, 1.0, Vec3::ONE);
        }
    }

    pub fn site(&mut self, kind: SiteKind, x: f32, z: f32, yaw: f32, name: &str) {
        let position = Vec3::new(x, self.height(x, z), z);
        self.level.sites.push(Site { kind, position, yaw, name: name.into() });
    }

    pub fn landmark(&mut self, name: &str, icon: &str, x: f32, z: f32) {
        let position = Vec3::new(x, self.height(x, z), z);
        self.level.landmarks.push(Landmark { name: name.into(), icon: icon.into(), position });
    }

    /// Declare a fight area; spawn points are filled in by `finish`.
    pub fn encounter(&mut self, x: f32, z: f32, radius: f32) {
        let center = Vec3::new(x, self.height(x, z), z);
        self.level.encounters.push(EncounterArea { center, radius, spawn_points: vec![] });
    }

    /// Build navigation, drop what cannot be reached, and choose spawn points.
    pub fn finish(mut self) -> Level {
        let s = self.level.player_start;
        self.level.player_start.y = self.height(s.x, s.z);
        self.level.nav = crate::nav::build(&self.level);
        let nav = &self.level.nav;
        let mut rng = self.rng.fork("spawns");
        let mut fill = |a: &mut EncounterArea| {
            if let Some(c) = crate::nav::nearest_walkable(nav, a.center, 14.0) {
                a.center = c;
            }
            for _ in 0..400 {
                if a.spawn_points.len() >= 14 {
                    break;
                }
                let t = rng.range(0.0, std::f32::consts::TAU);
                let d = a.radius * rng.f32().sqrt();
                let (x, z) = (a.center.x + t.cos() * d, a.center.z + t.sin() * d);
                let Some((i, j)) = nav.cell_of(x, z) else { continue };
                let p = nav.center(i, j);
                if nav.walkable(x, z) && a.spawn_points.iter().all(|q| q.distance(p) > 3.0) {
                    a.spawn_points.push(p);
                }
            }
        };
        self.level.encounters.iter_mut().for_each(&mut fill);
        fill(&mut self.level.boss_arena);
        self.level
    }
}
