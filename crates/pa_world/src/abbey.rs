//! The High Abbey: a honey-stone monastery on rock pillars above a sea of cloud.
//!
//! Every terrace is a pillar of strata-broken rock whose outline is ragged and whose face drops far below the lowest
//! ledge into cloud banks; a fall ends on safe ground well under the kill height. Beyond the terraces, free pillars and
//! ridges rise out of the cloud, with snowy peaks behind them. Parapets are low and pierced so the view stays open.
//!
//! Layout 0 is a paved courtyard under the great orrery, ringed by a cloister, with the abbey church across the north
//! bridge. Layout 1 is a stair climbing ledge by ledge, with side terraces, to the church on the summit. Layout 2 is two
//! cliffs joined by three long bridges, with the church facing the gate across the chasm.

use crate::builder::*;
use crate::noise::fbm;
use crate::*;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const HALF: f32 = 170.0;
/// Floor of the world, far under the clouds.
const FLOOR: f32 = -60.0;
/// Centre height of the cloud banks; their tops stay under the lowest ledge.
const SEA: f32 = -8.0;
/// Level of the terraces in layouts 0 and 2.
const TOP: f32 = 14.0;
/// Level of the lowest ledge in layout 1.
const BASE: f32 = 10.0;
/// Radius of the boss terrace.
const ARENA: f32 = 24.0;
/// How far a terrace brim may bulge past its rectangle.
const RAG: f32 = 2.6;
const SHORT: &str = "ha_bridge_short";
const LONG: &str = "ha_bridge_long";
const STAIR: &str = "ha_stair";
const CHURCH: &str = "ha_chapel_abbey";
const GATE: &str = "ha_gate";

#[derive(Clone, Copy)]
struct Plate {
    c: Vec2,
    r: Vec2,
    h: f32,
}

fn plate(x: f32, z: f32, rx: f32, rz: f32, h: f32) -> Plate {
    Plate {
        c: Vec2::new(x, z),
        r: Vec2::new(rx, rz),
        h,
    }
}

/// A bridge or stair. Bridges lie level at `y`; a stair rises 4 m from `y` along its local X.
#[derive(Clone, Copy)]
struct Link {
    asset: &'static str,
    at: Vec2,
    y: f32,
    yaw: f32,
    /// Half the model's length.
    half: f32,
}

impl Link {
    fn new(asset: &'static str, x: f32, z: f32, y: f32, yaw: f32) -> Link {
        Link {
            asset,
            at: Vec2::new(x, z),
            y,
            yaw,
            half: if asset == LONG { 17.0 } else { 8.0 },
        }
    }

    /// Direction of the model's local X axis on the ground.
    fn dir(&self) -> Vec2 {
        Vec2::new(self.yaw.cos(), -self.yaw.sin())
    }

    /// The two landings: where the span meets each terrace edge.
    fn ends(&self) -> [Vec2; 2] {
        let d = self.dir() * (self.half - 1.0);
        [self.at - d, self.at + d]
    }

    fn distance(&self, p: Vec2) -> f32 {
        let [a, b] = self.ends();
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        p.distance(a + (b - a) * t)
    }
}

/// Paving: flagstones laid over a region, where grass never grows.
#[derive(Clone, Copy)]
enum Pave {
    Disc(Vec2, f32),
    Rect(Vec2, Vec2),
}

impl Pave {
    fn sdf(&self, p: Vec2) -> f32 {
        match *self {
            Pave::Disc(c, r) => p.distance(c) - r,
            Pave::Rect(c, h) => {
                let q = (p - c).abs() - h;
                q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
            }
        }
    }
}

/// A free pillar or ridge rising from the cloud: a rounded rectangle, long axis along its local Y.
#[derive(Clone, Copy)]
struct Mass {
    c: Vec2,
    half: Vec2,
    yaw: f32,
    top: f32,
}

impl Mass {
    fn at(&self, l: Vec2) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        self.c + Vec2::new(l.x * c - l.y * s, l.x * s + l.y * c)
    }

    fn distance(&self, p: Vec2) -> f32 {
        let (s, c) = self.yaw.sin_cos();
        let q = p - self.c;
        let round = self.half.min_element() * 0.8;
        let l = Vec2::new(q.x * c + q.y * s, -q.x * s + q.y * c).abs()
            - (self.half - Vec2::splat(round));
        l.max(Vec2::ZERO).length() + l.x.max(l.y).min(0.0) - round
    }
}

struct Ground {
    plates: Vec<Plate>,
    links: Vec<Link>,
    pave: Vec<Pave>,
    masses: Vec<Mass>,
    /// Footbridges between free pillars: position, yaw, deck height.
    spans: Vec<(Vec2, f32, f32)>,
    /// Where the boss terrace is flat and the inlay lies.
    arena: Vec2,
    /// Points that dressing and treasure keep away from: the start.
    clear: Vec<Vec2>,
}

impl Ground {
    /// Distance outside the nearest terrace rectangle; negative on a top.
    fn edge(&self, p: Vec2) -> f32 {
        self.plates
            .iter()
            .map(|pl| outside(pl, p))
            .fold(f32::MAX, f32::min)
    }

    fn paved(&self, p: Vec2) -> bool {
        self.pave.iter().any(|v| v.sdf(p) < 0.3)
    }

    fn pave_sdf(&self, p: Vec2) -> f32 {
        self.pave.iter().map(|v| v.sdf(p)).fold(f32::MAX, f32::min)
    }

    fn near_link(&self, p: Vec2, d: f32) -> bool {
        self.links.iter().any(|l| l.distance(p) < d) || self.clear.iter().any(|k| k.distance(p) < d)
    }

    /// The brim's ragged bulge, flattened to a straight edge near every landing so that a stair or bridge always meets
    /// a clean edge with deck cells over it.
    fn rag(&self, p: Vec2, s: u32) -> f32 {
        let near = self
            .links
            .iter()
            .flat_map(|l| l.ends())
            .map(|e| e.distance(p))
            .fold(f32::MAX, f32::min);
        ragged(p, s) * smoothstep(5.0, 11.0, near)
    }

    /// Is `p` within `d` of a landing? Parapets stop there.
    fn opening(&self, p: Vec2, d: f32) -> bool {
        self.links
            .iter()
            .any(|l| l.ends().iter().any(|e| e.distance(p) < d))
    }
}

/// Distance outside a plate's rectangle; negative inside.
fn outside(pl: &Plate, p: Vec2) -> f32 {
    let q = (p - pl.c).abs() - pl.r;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
}

fn densify(ring: &[Vec2], step: f32) -> Vec<Vec2> {
    let mut out = vec![];
    for w in ring.windows(2) {
        let n = (w[0].distance(w[1]) / step).ceil().max(1.0) as usize;
        out.extend((0..n).map(|i| w[0].lerp(w[1], i as f32 / n as f32)));
    }
    out.push(ring[ring.len() - 1]);
    out
}

/// The yaw that makes a player look along `dir`.
fn look(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

pub fn generate(seed: u64, layout: u32) -> Level {
    let mut b = Builder::new(RegionId::HighAbbey, seed, layout, HALF);
    let (start, yaw) = match layout % 3 {
        0 => courtyard(&mut b),
        1 => ledges(&mut b),
        _ => facing(&mut b),
    };
    b.level.player_start = Vec3::new(start.x, 0.0, start.y);
    b.level.player_yaw = yaw;
    b.finish()
}

fn world(
    b: &mut Builder,
    plates: Vec<Plate>,
    links: Vec<Link>,
    pave: Vec<Pave>,
    arena: Vec2,
    start: Vec2,
    forward: Vec2,
) -> Ground {
    let mut r = b.rng.fork("masses");
    let (masses, spans) = masses(&mut r, &plates, start, forward);
    // Anyone who falls between the terraces is recovered at once: the line lies under the lowest terrace and over the
    // first strata shelf of every face, so no shelf or pillar top below the brim can strand a player.
    b.level.kill_height = plates.iter().map(|p| p.h).fold(f32::MAX, f32::min) - 3.0;
    Ground {
        plates,
        links,
        pave,
        masses,
        spans,
        arena,
        clear: vec![start],
    }
}

/// Free pillars and ridges out in the cloud, clear of the terraces, kept low across the first view.
fn masses(
    r: &mut Rng,
    plates: &[Plate],
    start: Vec2,
    forward: Vec2,
) -> (Vec<Mass>, Vec<(Vec2, f32, f32)>) {
    let hmax = plates.iter().map(|p| p.h).fold(f32::MIN, f32::max);
    let hmin = plates.iter().map(|p| p.h).fold(f32::MAX, f32::min);
    let mut out: Vec<Mass> = vec![];
    let mut spans = vec![];
    let clear = |m: &Mass| {
        let spine = [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(|t| m.at(Vec2::new(0.0, m.half.y * t)));
        !spine.iter().any(|q| {
            q.abs().max_element() > 156.0
                || plates.iter().any(|pl| outside(pl, *q) < m.half.x + 14.0)
        })
    };
    for _ in 0..600 {
        if out.len() >= 22 {
            break;
        }
        let a = r.range(0.0, TAU);
        let c = Vec2::new(a.cos(), a.sin()) * r.range(55.0, 150.0);
        let half = if r.f32() < 0.4 {
            Vec2::new(r.range(3.5, 6.0), r.range(12.0, 26.0))
        } else {
            Vec2::splat(r.range(3.5, 8.5))
        };
        let mut m = Mass {
            c,
            half,
            yaw: r.range(0.0, PI),
            top: r.range(hmin - 4.0, hmax + 14.0).max(SEA + 12.0),
        };
        if !clear(&m) {
            continue;
        }
        if (c - start).normalize_or(Vec2::Y).dot(forward) > 0.8 {
            m.top = m.top.min(hmax - 8.0).max(SEA + 12.0);
        }
        out.push(m);
        // Every third pillar has a twin across a gap of 11 m, joined by a small footbridge.
        if out.len() % 3 == 1 {
            let axis = Vec2::new(m.yaw.cos(), m.yaw.sin());
            let twin = Mass {
                c: m.c + axis * (2.0 * m.half.x + 11.0),
                ..m
            };
            if clear(&twin) && out.len() < 22 {
                spans.push((m.c + axis * (m.half.x + 5.5), -m.yaw, m.top + 0.3));
                out.push(twin);
            }
        }
    }
    (out, spans)
}

fn ragged(p: Vec2, s: u32) -> f32 {
    (fbm(p.x * 0.09, p.y * 0.09, 3, s.wrapping_add(5)) * 0.9 + 0.5).clamp(0.0, 1.0) * RAG
}

/// Height of a pillar whose top is at `top`, `d` metres outside its brim: a sheer face with strata shelves that come and
/// go along it, and a talus flaring toward the floor.
fn face(top: f32, d: f32, p: Vec2, s: u32) -> f32 {
    if d <= 0.0 {
        return top;
    }
    if d > 30.0 {
        return FLOOR;
    }
    let mut h = top - (top - FLOOR) * smoothstep(0.0, 2.4, d);
    for (k, depth) in [3.5f32, 8.5, 15.0, 24.0, 36.0].into_iter().enumerate() {
        let n = fbm(
            p.x * 0.13 + k as f32 * 9.0,
            p.y * 0.13 - k as f32 * 4.0,
            2,
            s.wrapping_add(40 + k as u32),
        );
        let width = (n - 0.3).max(0.0) * 7.0;
        h = h.max(top - depth - 5.0 * (d - width).max(0.0));
    }
    h.max(FLOOR)
}

/// Terrain, crossings, arena inlay, parapets, cliff outcrops, free pillars and the cloud sea.
fn ground(b: &mut Builder, g: &Ground) {
    terrain(b, g);
    let a = g.arena;
    let y = b.height(a.x, a.y) + 0.03;
    b.put_at(
        "ha_arena_inlay",
        Vec3::new(a.x, y, a.y),
        0.0,
        1.0,
        Vec3::ONE,
    );
    for l in &g.links {
        b.put_at(
            l.asset,
            Vec3::new(l.at.x, l.y, l.at.y),
            l.yaw,
            1.0,
            Vec3::ONE,
        );
        let d = l.dir() * l.half;
        b.level.paths.push(vec![l.at - d, l.at + d]);
    }
    parapets(b, g);
    outcrops(b, g);
    distant(b, g);
    pines(b, g);
    sea(b);
}

fn terrain(b: &mut Builder, g: &Ground) {
    let s = b.seed;
    b.shape(|p, _| {
        // The arena is kept flat so that the fight and its inlay sit on a true floor.
        let calm = smoothstep(ARENA - 6.0, ARENA + 4.0, p.distance(g.arena));
        let mut h = FLOOR + fbm(p.x * 0.02, p.y * 0.02, 3, s) * 4.0;
        for pl in &g.plates {
            let d = outside(pl, p) - g.rag(p, s);
            if d < 30.0 {
                let top = pl.h + fbm(p.x * 0.06, p.y * 0.06, 3, s.wrapping_add(7)) * 0.12 * calm;
                h = h.max(face(top, d, p, s));
            }
        }
        for m in &g.masses {
            let d = m.distance(p) - ragged(p, s.wrapping_add(3)) * 0.8;
            if d < 30.0 {
                let top = m.top + fbm(p.x * 0.1, p.y * 0.1, 2, s.wrapping_add(9)) * 1.6;
                h = h.max(face(top, d, p, s.wrapping_add(11)));
            }
        }
        h
    });
    let gr = b.level.ground.clone();
    b.paint_where(
        Surface::Rock,
        |_, h| if h < FLOOR + 30.0 { 0.9 } else { 0.0 },
    );
    b.paint_where(Surface::LeafLitter, |p, _| {
        if g.edge(p) < -1.0 {
            smoothstep(0.1, 0.5, fbm(p.x * 0.07, p.y * 0.07, 3, s.wrapping_add(21))) * 0.8
        } else {
            0.0
        }
    });
    b.paint_where(Surface::Snow, |p, _| {
        let e = g.edge(p);
        if e > -1.0 {
            return 0.0;
        }
        let drift = smoothstep(5.0, 1.2, -e)
            * (0.3 + 0.5 * (fbm(p.x * 0.2, p.y * 0.2, 2, s.wrapping_add(35)) * 0.5 + 0.5));
        let patch = smoothstep(0.3, 0.6, fbm(p.x * 0.05, p.y * 0.05, 2, s.wrapping_add(33))) * 0.7;
        drift.max(patch) * 0.9
    });
    // Cliffs are bare rock; every shelf, ledge and pillar top that is flat enough carries clean snow.
    b.paint_where(Surface::Rock, |p, _| {
        1.0 - smoothstep(0.80, 0.92, gr.normal(p.x, p.y).y)
    });
    // Strata: horizontal bands of ochre earth and moss that follow the height, so a face never repeats one rock colour.
    b.paint_where(Surface::Dirt, |p, h| {
        let wall = 1.0 - smoothstep(0.80, 0.92, gr.normal(p.x, p.y).y);
        let band = (h * 0.85 + fbm(p.x * 0.05, p.y * 0.05, 2, s.wrapping_add(51)) * 5.0).sin();
        wall * smoothstep(-0.1, 0.5, band) * 0.85
    });
    b.paint_where(Surface::Moss, |p, h| {
        let wall = 1.0 - smoothstep(0.80, 0.92, gr.normal(p.x, p.y).y);
        let low = smoothstep(14.0, -4.0, h);
        wall * low * smoothstep(0.0, 0.5, fbm(p.x * 0.09, p.y * 0.09, 3, s.wrapping_add(53))) * 0.8
    });
    b.paint_where(Surface::Snow, |p, h| {
        if g.edge(p) > -0.2 && h > SEA - 4.0 {
            smoothstep(0.88, 0.97, gr.normal(p.x, p.y).y) * 0.9
        } else {
            0.0
        }
    });
    b.paint_where(Surface::Cobble, |p, _| {
        1.0 - smoothstep(-0.5, 0.7, g.pave_sdf(p))
    });
}

/// Low pierced balustrades along each terrace edge, broken where a crossing lands and where terraces overlap.
fn parapets(b: &mut Builder, g: &Ground) {
    for (i, pl) in g.plates.iter().enumerate() {
        let (lo, hi) = (
            pl.c - pl.r + Vec2::splat(1.2),
            pl.c + pl.r - Vec2::splat(1.2),
        );
        let ring = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y), lo];
        let skip = |m: Vec2| {
            g.opening(m, 3.0)
                || g.plates
                    .iter()
                    .enumerate()
                    .any(|(j, o)| j != i && outside(o, m) < -1.5)
        };
        b.run(&["ha_bulwark"], &densify(&ring, 0.5), 2.0, skip);
    }
}

/// Strata outcrops hung down the cliff faces, in tiers, so that no face is bare terrain texture.
fn outcrops(b: &mut Builder, g: &Ground) {
    let s = b.seed;
    for pl in g.plates.iter() {
        let (lo, hi) = (pl.c - pl.r, pl.c + pl.r);
        let corners = [
            Vec2::new(lo.x, lo.y),
            Vec2::new(hi.x, lo.y),
            Vec2::new(hi.x, hi.y),
            Vec2::new(lo.x, hi.y),
        ];
        let outward = [
            Vec2::new(0.0, -1.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(-1.0, 0.0),
        ];
        for side in 0..4 {
            let (a, e, n) = (corners[side], corners[(side + 1) % 4], outward[side]);
            let len = a.distance(e);
            let dir = (e - a) / len;
            for tier in 0..3 {
                let y = pl.h - 0.5 - tier as f32 * 6.4;
                if y < SEA - 3.0 {
                    continue;
                }
                let mut t = 3.5 + tier as f32 * 3.2;
                while t < len - 3.5 {
                    let p = a + dir * t;
                    t += 7.0;
                    if g.opening(p, 7.0)
                        || g.plates
                            .iter()
                            .any(|o| outside(o, p + n * 3.0) < 3.0 && !std::ptr::eq(o, pl))
                    {
                        continue;
                    }
                    let at = p + n * (g.rag(p, s) - 0.6);
                    let asset = ["ha_outcrop_0", "ha_outcrop_1", "ha_outcrop_2"][b.rng.below(3)];
                    let sc = b.rng.range(0.9, 1.3);
                    b.put_at(asset, Vec3::new(at.x, y, at.y), yaw_to(n), sc, Vec3::ONE);
                }
            }
        }
    }
}

/// The far cliffs: strata outcrops hung in tiers round every free pillar, waterfalls falling into the cloud, small
/// chapels on the wide tops and footbridges between twin pillars.
fn distant(b: &mut Builder, g: &Ground) {
    for (k, m) in g.masses.iter().enumerate() {
        let reach = m.half.max_element() * 2.0 + 4.0;
        let rim = |a: f32| {
            let d = Vec2::new(a.cos(), a.sin());
            let (mut lo, mut hi) = (0.0f32, reach);
            for _ in 0..24 {
                let t = (lo + hi) * 0.5;
                if m.distance(m.c + d * t) < 0.0 {
                    lo = t;
                } else {
                    hi = t;
                }
            }
            (m.c + d * lo, d)
        };
        for i in 0..8 {
            let (p, out) = rim(i as f32 * TAU / 8.0 + k as f32);
            for tier in 0..5 {
                let y = m.top - 0.5 - tier as f32 * 6.4 - (i % 2) as f32 * 3.2;
                if y < SEA - 3.0 {
                    break;
                }
                let asset = ["ha_outcrop_0", "ha_outcrop_1", "ha_outcrop_2"][b.rng.below(3)];
                let sc = b.rng.range(0.85, 1.2);
                let at = p - out * 0.5;
                b.put_at(asset, Vec3::new(at.x, y, at.y), yaw_to(out), sc, Vec3::ONE);
            }
        }
        if k % 3 == 0 {
            let (p, out) = rim((-m.c).to_angle());
            b.put_at(
                "ha_dec_fall",
                Vec3::new(p.x + out.x * 0.3, m.top - 0.2, p.y + out.y * 0.3),
                yaw_to(out),
                1.0,
                Vec3::ONE,
            );
        }
        if m.half.min_element() >= 4.5 && k % 2 == 0 {
            let along = Vec2::new(-m.yaw.sin(), m.yaw.cos());
            let y = b.height(m.c.x, m.c.y);
            b.put_at(
                "ha_dec_chapel",
                Vec3::new(m.c.x, y, m.c.y),
                yaw_to(along),
                1.0,
                Vec3::ONE,
            );
            b.reserve(m.c, 5.0);
        }
    }
    for &(p, yaw, y) in &g.spans {
        b.put_at("ha_dec_span", Vec3::new(p.x, y, p.y), yaw, 1.0, Vec3::ONE);
    }
}

/// Pines on the tops of the free pillars.
fn pines(b: &mut Builder, g: &Ground) {
    for m in &g.masses {
        let n = ((m.half.x * m.half.y) / 18.0).clamp(2.0, 9.0) as usize;
        for _ in 0..n {
            let l = Vec2::new(
                b.rng.range(-1.0, 1.0) * m.half.x * 0.6,
                b.rng.range(-1.0, 1.0) * m.half.y * 0.6,
            );
            let p = m.at(l);
            if m.distance(p) < -1.8 && b.is_free(p, 2.0) {
                let a = ["conifer_0", "conifer_1", "conifer_2"][b.rng.below(3)];
                let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.8, 1.5));
                b.put(a, p.x, p.y, yaw, sc);
            }
        }
    }
}

/// The sea of cloud: banks of puffs below the lowest ledge, out past the edge of the map.
fn sea(b: &mut Builder) {
    for j in -6..=6 {
        for i in -6..=6 {
            let p = Vec2::new(i as f32, j as f32) * 50.0
                + Vec2::new(b.rng.range(-16.0, 16.0), b.rng.range(-16.0, 16.0));
            let a = ["ha_mist_0", "ha_mist_1", "ha_mist_2"][b.rng.below(3)];
            let (yaw, sc, y) = (
                b.rng.range(0.0, TAU),
                b.rng.range(0.85, 1.15),
                SEA + b.rng.range(-1.5, 1.5),
            );
            b.put_at(a, Vec3::new(p.x, y, p.y), yaw, sc, Vec3::ONE);
        }
    }
}

// ------------------------------------------------------------------------------------------------ furnishing

/// A standing building with its landmark, placed at the height of the ground under it.
fn building(b: &mut Builder, asset: &str, at: Vec2, yaw: f32, scale: f32, name: &str, icon: &str) {
    let y = b.height(at.x, at.y);
    b.put_at(asset, Vec3::new(at.x, y, at.y), yaw, scale, Vec3::ONE);
    b.landmark(name, icon, at.x, at.y);
}

/// The orrery gantry; its rings turn at the hub above it (see scenery.rs).
fn orrery(b: &mut Builder, at: Vec2) {
    building(b, "ha_orrery", at, 0.0, 1.0, "Great Orrery", "mill");
}

fn statue(b: &mut Builder, season: usize, at: Vec2, toward: Vec2) {
    b.put(
        &format!("ha_statue_{season}"),
        at.x,
        at.y,
        yaw_to(toward - at),
        1.0,
    );
}

/// Things set down where there is room: `(asset, x, z)`.
fn decor(b: &mut Builder, items: &[(&str, f32, f32)]) {
    for &(asset, x, z) in items {
        if b.is_free(Vec2::new(x, z), 1.4) {
            let yaw = b.rng.range(0.0, TAU);
            b.put(asset, x, z, yaw, 1.0);
        }
    }
}

/// Braziers on either side of every landing.
fn lamps(b: &mut Builder, g: &Ground) {
    for l in &g.links {
        let (d, n) = (l.dir(), l.dir().perp());
        let [e0, e1] = l.ends();
        for (e, inward) in [(e0, -d), (e1, d)] {
            for s in [-1.0f32, 1.0] {
                let p = e + inward * 1.6 + n * s * 3.0;
                if g.edge(p) < -0.8 && b.is_free(p, 0.7) {
                    let yaw = b.rng.range(0.0, TAU);
                    b.put("ha_brazier", p.x, p.y, yaw, 1.0);
                }
            }
        }
    }
}

/// Cloister walk of open pointed arches, `t` along `along` from `base`, the garth on its `yaw` side.
fn cloister(b: &mut Builder, base: Vec2, along: Vec2, yaw: f32, offsets: &[f32]) {
    for &t in offsets {
        let p = base + along * t;
        let y = b.height(p.x, p.y);
        b.put_at("ha_arcade", Vec3::new(p.x, y, p.y), yaw, 1.0, Vec3::ONE);
    }
}

/// The four sides of a square cloister of half-width `half`, open at each gate.
fn cloister_ring(b: &mut Builder, half: f32) {
    let t = [-18.0f32, -12.0, -6.0, 6.0, 12.0, 18.0];
    cloister(b, Vec2::new(0.0, -half), Vec2::X, 0.0, &t);
    cloister(b, Vec2::new(0.0, half), Vec2::X, PI, &t);
    cloister(b, Vec2::new(half, 0.0), Vec2::Y, -FRAC_PI_2, &t);
    cloister(b, Vec2::new(-half, 0.0), Vec2::Y, FRAC_PI_2, &t);
}

/// A seasonal dial: an objective on a stepped plinth with its statue behind it, seen from the start, set in a small
/// garden of its season. The site stands in front of the dial, outside its collider, on the side the player comes from.
fn dial(b: &mut Builder, at: Vec2, start: Vec2, season: usize, tint: Vec3, name: &str) {
    let y = b.height(at.x, at.y);
    b.put_at("ha_dial", Vec3::new(at.x, y, at.y), 0.0, 1.0, tint);
    let to_start = (start - at).normalize_or(Vec2::Y);
    let site = at + to_start * 2.2;
    b.reserve(site, 2.4);
    b.site(SiteKind::Objective, site.x, site.y, 0.0, name);
    b.landmark(name, "objective", at.x, at.y);
    statue(b, season, at - to_start * 5.5, start);
    b.encounter(at.x, at.y, 9.0);
    // Local frame: `u` runs toward the start, `w` across it.
    let at_uw = |u: f32, w: f32| at + to_start * u + to_start.perp() * w;
    // (asset, u, w, faces the dial)
    let garden: &[(&str, f32, f32, bool)] = match season {
        0 => &[
            ("ha_dec_fountain_0", -2.5, -7.0, false),
            ("ha_dec_blossom", -2.5, 7.0, false),
            ("ha_dec_blossom", 6.0, -4.8, false),
            ("ha_dec_blossom", 6.0, 4.8, false),
        ],
        1 => &[
            ("ha_dec_wheat", 0.0, -6.5, false),
            ("ha_dec_wheat", 4.5, -6.5, false),
            ("ha_dec_canopy", -2.5, 7.0, false),
            ("ha_dec_wheat", 6.5, 5.0, false),
        ],
        2 => &[
            ("ha_maple_2", -3.0, -7.5, false),
            ("ha_maple_0", -3.0, 7.5, false),
            ("ha_dec_press", 3.5, -6.5, false),
            ("ha_maple_1", 6.5, 5.5, false),
        ],
        _ => &[
            ("ha_dec_fountain_1", -2.5, -7.0, false),
            ("ha_dec_bare", -2.5, 7.0, false),
            ("ha_dec_bare", 6.0, -4.8, false),
            ("ha_dec_bare", 6.0, 4.8, false),
        ],
    };
    for &(asset, u, w, _) in garden {
        let p = at_uw(u, w);
        if b.is_free(p, 2.2) {
            let yaw = if asset == "ha_dec_wheat" {
                yaw_to(to_start)
            } else {
                b.rng.range(0.0, TAU)
            };
            b.put(asset, p.x, p.y, yaw, 1.0);
        }
    }
    // Benches either side facing the dial, book stands, cover walls across the approach and prayer flags.
    for w in [-3.6f32, 3.6] {
        let p = at_uw(-1.2, w);
        if b.is_free(p, 1.4) {
            b.put("ha_dec_bench", p.x, p.y, yaw_to(at - p), 1.0);
        }
    }
    for w in [-4.4f32, 4.4] {
        let p = at_uw(2.5, w);
        if b.is_free(p, 0.9) {
            b.put("ha_dec_lectern", p.x, p.y, yaw_to(at - p), 1.0);
        }
    }
    for w in [-8.5f32, 8.5] {
        let p = at_uw(3.5, w);
        if b.is_free(p, 2.4) {
            b.put("ha_dec_wall", p.x, p.y, yaw_to(to_start), 1.0);
        }
        let q = at_uw(-4.0, w * 0.9);
        if b.is_free(q, 1.0) {
            b.put("ha_standard", q.x, q.y, 0.0, 1.0);
        }
    }
}

/// A gatehouse that is also the way out: the exit site stands in the middle of its passage.
fn exit_gate(b: &mut Builder, at: Vec2, yaw: f32) {
    building(b, GATE, at, yaw, 1.0, "Valley gate", "house");
    b.reserve(at, 2.4);
    b.site(SiteKind::Exit, at.x, at.y, 0.0, "Stair to the valley");
}

// ------------------------------------------------------------------------------------------------ layouts

/// Layout 0: a paved courtyard is the boss arena, under the orrery and inside a cloister; the abbey church stands across
/// the north bridge, the gatehouse and library behind the start.
fn courtyard(b: &mut Builder) -> (Vec2, f32) {
    let start = Vec2::new(0.0, 52.0);
    let corners = [(1.0f32, -1.0f32), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
    let mut plates = vec![
        plate(0.0, 0.0, 24.0, 24.0, TOP),
        plate(0.0, -55.0, 20.0, 17.0, TOP),
        plate(0.0, 56.0, 20.0, 18.0, BASE),
        plate(50.0, 0.0, 12.0, 16.0, TOP),
        plate(-50.0, 0.0, 12.0, 16.0, TOP),
    ];
    // The south court and its corners lie 4 m below the arena: a broad stair climbs from the gate to the orrery.
    let mut links: Vec<Link> = vec![Link::new(STAIR, 0.0, 31.0, BASE, FRAC_PI_2)];
    links.extend(
        [(0.0, -31.0, FRAC_PI_2), (31.0, 0.0, 0.0), (-31.0, 0.0, 0.0)]
            .iter()
            .map(|&(x, z, yaw)| Link::new(SHORT, x, z, TOP, yaw)),
    );
    let mut pave = vec![
        Pave::Rect(Vec2::ZERO, Vec2::splat(23.5)),
        Pave::Rect(Vec2::new(0.0, -52.0), Vec2::new(14.0, 14.0)),
        Pave::Rect(Vec2::new(0.0, 50.0), Vec2::new(12.0, 11.0)),
        Pave::Rect(Vec2::new(50.0, 0.0), Vec2::new(7.0, 10.0)),
        Pave::Rect(Vec2::new(-50.0, 0.0), Vec2::new(7.0, 10.0)),
    ];
    for (sx, sz) in corners {
        if sz > 0.0 {
            plates.push(plate(46.0 * sx, 44.0 * sz, 12.0, 14.0, BASE));
            links.push(Link::new(SHORT, 27.0 * sx, 48.0 * sz, BASE, 0.0));
            links.push(Link::new(STAIR, 48.0 * sx, 23.0 * sz, BASE, FRAC_PI_2));
        } else {
            plates.push(plate(46.0 * sx, 44.0 * sz, 12.0, 14.0, TOP));
            links.push(Link::new(SHORT, 27.0 * sx, 48.0 * sz, TOP, 0.0));
            links.push(Link::new(SHORT, 48.0 * sx, 23.0 * sz, TOP, FRAC_PI_2));
        }
        pave.push(Pave::Rect(
            Vec2::new(46.0 * sx, 44.0 * sz),
            Vec2::new(7.0, 9.0),
        ));
    }
    let arena = Vec2::ZERO;
    let g = world(b, plates, links, pave, arena, start, Vec2::NEG_Y);
    ground(b, &g);

    building(
        b,
        CHURCH,
        Vec2::new(0.0, -58.0),
        0.0,
        1.0,
        "Abbey Church",
        "house",
    );
    building(
        b,
        GATE,
        Vec2::new(0.0, 41.5),
        0.0,
        1.0,
        "Gatehouse",
        "house",
    );
    building(
        b,
        "ha_library",
        Vec2::new(-9.0, 66.0),
        0.0,
        1.0,
        "Library",
        "house",
    );
    building(
        b,
        "ha_tower",
        Vec2::new(13.0, 67.0),
        0.0,
        1.0,
        "Bell Tower",
        "house",
    );
    orrery(b, Vec2::new(0.0, -14.0));
    cloister_ring(b, 21.0);
    for (k, (x, z)) in [
        (-16.0f32, -16.0f32),
        (16.0, -16.0),
        (16.0, 16.0),
        (-16.0, 16.0),
    ]
    .into_iter()
    .enumerate()
    {
        statue(b, k, Vec2::new(x, z), arena);
    }
    // The hero pair framing the start: Spring and Summer either side of the path, braziers lit between them and the gate.
    statue(b, 0, Vec2::new(-3.8, 47.5), start);
    statue(b, 1, Vec2::new(3.8, 47.5), start);

    dial(
        b,
        Vec2::new(46.0, -49.0),
        start,
        3,
        Vec3::new(1.0, 1.05, 1.15),
        "Dial of First Snow",
    );
    dial(
        b,
        Vec2::new(51.0, -1.0),
        start,
        2,
        Vec3::new(1.3, 0.9, 0.5),
        "Dial of Falling Leaves",
    );
    dial(
        b,
        Vec2::new(-51.0, -1.0),
        start,
        0,
        Vec3::new(0.85, 1.0, 0.95),
        "Dial of the Thaw",
    );
    for (x, z, r) in [
        (46.0, 44.0, 8.0),
        (-46.0, 44.0, 8.0),
        (-46.0, -42.0, 8.0),
        (6.0, 57.0, 8.0),
    ] {
        b.encounter(x, z, r);
    }
    exit_gate(b, Vec2::new(-46.0, -52.0), 0.0);

    lamps(b, &g);
    decor(
        b,
        &[
            ("ha_maple_2", -9.5, 55.0),
            ("ha_maple_0", 15.5, 53.0),
            ("ha_maple_2", -17.0, -45.0),
            ("ha_maple_2", 17.0, -45.0),
            ("ha_maple_1", -17.0, -63.0),
            ("ha_maple_1", 17.0, -63.0),
            ("ha_maple_0", 57.0, 11.0),
            ("ha_maple_1", 57.0, -12.0),
            ("ha_maple_0", -57.0, 11.0),
            ("ha_maple_1", -57.0, -12.0),
            ("ha_maple_2", 55.0, 52.0),
            ("ha_maple_2", -55.0, 52.0),
            ("ha_maple_0", 55.0, -37.0),
            ("ha_maple_1", -55.0, -37.0),
            ("ha_maple_0", 38.0, 36.0),
            ("ha_maple_1", -38.0, 36.0),
            ("ha_standard", -14.0, 47.0),
            ("ha_standard", 14.0, 47.0),
            ("ha_standard", -17.0, -41.0),
            ("ha_standard", 17.0, -41.0),
            ("ha_standard", 58.0, -9.0),
            ("ha_standard", -58.0, 9.0),
            ("ha_standard", 40.0, 52.0),
            ("ha_standard", -40.0, -50.0),
            ("ha_garden_bed", -12.5, 46.0),
            ("ha_garden_bed", 12.5, 46.0),
            ("ha_garden_bed", 46.0, 10.0),
            ("ha_garden_bed", -46.0, -10.0),
            ("ha_garden_bed", 40.0, 52.0),
            ("ha_garden_bed", -34.0, 40.0),
            ("ha_garden_bed", 34.0, -36.0),
        ],
    );
    tail(b, &g, Vec2::new(-52.0, 38.0));
    (start, look(Vec2::NEG_Y))
}

/// Layout 1: ledges climbing north, each pair joined by two stairs, with side terraces off the lower four; the church
/// stands on the summit behind the orrery and the arena.
fn ledges(b: &mut Builder) -> (Vec2, f32) {
    let start = Vec2::new(2.0, 72.0);
    let main = [
        plate(0.0, 66.0, 17.0, 14.0, BASE),
        plate(4.0, 24.0, 17.0, 14.0, BASE + 4.0),
        plate(-4.0, -18.0, 17.0, 14.0, BASE + 8.0),
        plate(4.0, -60.0, 17.0, 14.0, BASE + 12.0),
        plate(0.0, -124.0, 27.0, 36.0, BASE + 16.0),
    ];
    let mut plates = main.to_vec();
    let mut links = vec![];
    for k in 0..4 {
        let (lo, hi) = (main[k], main[k + 1]);
        let z = (lo.c.y - lo.r.y + hi.c.y + hi.r.y) * 0.5;
        for x in [-2.5, 6.5] {
            links.push(Link::new(STAIR, x, z, lo.h, FRAC_PI_2));
        }
    }
    // Side terraces: west of the second ledge, east of the third, west of the fourth, east of the first.
    plates.extend([
        plate(-43.0, 24.0, 16.0, 14.0, BASE + 4.0),
        plate(38.0, -18.0, 11.0, 11.0, BASE + 8.0),
        plate(-38.0, -60.0, 11.0, 11.0, BASE + 12.0),
        plate(42.0, 66.0, 11.0, 11.0, BASE),
    ]);
    links.extend([
        Link::new(SHORT, -20.0, 24.0, BASE + 4.0, 0.0),
        Link::new(SHORT, 20.0, -18.0, BASE + 8.0, 0.0),
        Link::new(SHORT, -20.0, -60.0, BASE + 12.0, 0.0),
        Link::new(SHORT, 24.0, 66.0, BASE, 0.0),
    ]);
    let arena = Vec2::new(0.0, -112.0);
    let mut pave = vec![
        Pave::Disc(arena, 24.5),
        Pave::Rect(Vec2::new(0.0, -138.0), Vec2::new(17.0, 10.0)),
        Pave::Rect(Vec2::new(0.0, -96.0), Vec2::new(10.0, 10.0)),
    ];
    for pl in &plates[..4] {
        pave.push(Pave::Rect(pl.c, Vec2::new(8.0, 8.0)));
    }
    for pl in &plates[5..] {
        pave.push(Pave::Rect(pl.c, Vec2::new(5.0, 5.0)));
    }
    let g = world(b, plates, links, pave, arena, start, Vec2::NEG_Y);
    ground(b, &g);

    building(
        b,
        CHURCH,
        Vec2::new(0.0, -147.5),
        0.0,
        0.85,
        "Abbey Church",
        "house",
    );
    building(
        b,
        "ha_library",
        Vec2::new(-47.0, 31.0),
        0.0,
        1.0,
        "Library",
        "house",
    );
    building(
        b,
        "ha_tower",
        Vec2::new(22.0, -148.0),
        0.0,
        1.0,
        "Bell Tower",
        "house",
    );
    orrery(b, Vec2::new(0.0, -98.0));
    for z in [-133.0f32, -139.0] {
        cloister(b, Vec2::new(-14.5, z), Vec2::Y, FRAC_PI_2, &[0.0]);
        cloister(b, Vec2::new(14.5, z), Vec2::Y, -FRAC_PI_2, &[0.0]);
    }
    for (k, (x, z)) in [
        (-17.0f32, -97.0f32),
        (17.0, -97.0),
        (-17.0, -127.0),
        (17.0, -127.0),
    ]
    .into_iter()
    .enumerate()
    {
        statue(b, k, Vec2::new(x, z), arena);
    }
    statue(b, 0, Vec2::new(-5.5, 66.0), start);
    statue(b, 1, Vec2::new(9.5, 66.0), start);

    dial(
        b,
        Vec2::new(4.0, 21.0),
        start,
        0,
        Vec3::new(0.85, 1.0, 0.95),
        "Dial of the Thaw",
    );
    dial(
        b,
        Vec2::new(-4.0, -21.0),
        start,
        2,
        Vec3::new(1.3, 0.9, 0.5),
        "Dial of Falling Leaves",
    );
    dial(
        b,
        Vec2::new(4.0, -63.0),
        start,
        3,
        Vec3::new(1.0, 1.05, 1.15),
        "Dial of First Snow",
    );
    for (x, z, r) in [
        (-43.0, 19.0, 8.0),
        (38.0, -18.0, 8.0),
        (-38.0, -60.0, 8.0),
        (41.0, 62.0, 8.0),
        (-6.0, 62.0, 8.0),
    ] {
        b.encounter(x, z, r);
    }
    exit_gate(b, Vec2::new(42.0, 73.0), 0.0);

    lamps(b, &g);
    decor(
        b,
        &[
            ("ha_maple_2", -11.0, 70.0),
            ("ha_maple_0", 13.0, 72.0),
            ("ha_maple_1", 14.0, 58.0),
            ("ha_maple_2", -14.0, 30.0),
            ("ha_maple_0", 16.0, 14.0),
            ("ha_maple_2", 14.0, -26.0),
            ("ha_maple_1", -15.0, -10.0),
            ("ha_maple_0", -10.0, -66.0),
            ("ha_maple_2", 18.0, -52.0),
            ("ha_maple_1", 22.0, -100.0),
            ("ha_maple_0", -22.0, -100.0),
            ("ha_maple_2", 21.0, -122.0),
            ("ha_maple_2", -21.0, -122.0),
            ("ha_maple_0", -44.0, 12.0),
            ("ha_maple_1", 46.0, -10.0),
            ("ha_maple_0", -46.0, -52.0),
            ("ha_standard", -12.0, 72.0),
            ("ha_standard", 14.0, 70.0),
            ("ha_standard", -8.0, 40.0),
            ("ha_standard", 14.0, 28.0),
            ("ha_standard", -12.0, -12.0),
            ("ha_standard", 12.0, -22.0),
            ("ha_standard", 12.0, -56.0),
            ("ha_standard", -10.0, -66.0),
            ("ha_standard", -22.0, -92.0),
            ("ha_standard", 22.0, -92.0),
            ("ha_standard", -22.0, -132.0),
            ("ha_standard", 22.0, -132.0),
            ("ha_garden_bed", -11.0, 64.0),
            ("ha_garden_bed", 14.0, 62.0),
            ("ha_garden_bed", -46.0, 15.0),
            ("ha_garden_bed", 36.0, -10.0),
            ("ha_garden_bed", -34.0, -66.0),
            ("ha_garden_bed", 36.0, 58.0),
        ],
    );
    tail(b, &g, Vec2::new(10.0, 70.0));
    (start, look(Vec2::NEG_Y))
}

/// Layout 2: two cliffs face each other over a chasm with three long bridges; the church fronts the middle bridge on the
/// far cliff, the gatehouse guards it on the near one, and a round terrace closes the north end.
fn facing(b: &mut Builder) -> (Vec2, f32) {
    let start = Vec2::new(-46.0, 0.0);
    let plates = vec![
        plate(-36.0, 0.0, 20.0, 52.0, TOP),
        plate(36.0, 0.0, 20.0, 52.0, TOP),
        plate(0.0, -72.0, 26.0, 26.0, TOP),
    ];
    let links = [-28.0, 0.0, 28.0]
        .iter()
        .map(|&z| Link::new(LONG, 0.0, z, TOP, 0.0))
        .collect();
    let arena = Vec2::new(0.0, -72.0);
    let pave = vec![
        Pave::Disc(arena, 24.5),
        Pave::Rect(Vec2::new(-34.0, 0.0), Vec2::new(14.0, 14.0)),
        Pave::Rect(Vec2::new(30.0, 0.0), Vec2::new(14.0, 17.0)),
        Pave::Rect(Vec2::new(34.0, 28.0), Vec2::new(18.0, 7.0)),
        Pave::Rect(Vec2::new(-44.0, -28.0), Vec2::new(7.0, 9.0)),
        Pave::Rect(Vec2::new(-44.0, 28.0), Vec2::new(7.0, 9.0)),
        Pave::Rect(Vec2::new(44.0, -26.0), Vec2::new(7.0, 9.0)),
    ];
    let g = world(b, plates, links, pave, arena, start, Vec2::X);
    ground(b, &g);

    building(
        b,
        CHURCH,
        Vec2::new(40.0, 0.0),
        -FRAC_PI_2,
        1.0,
        "Abbey Church",
        "house",
    );
    building(
        b,
        GATE,
        Vec2::new(-21.5, 0.0),
        -FRAC_PI_2,
        1.0,
        "Gatehouse",
        "house",
    );
    building(
        b,
        "ha_library",
        Vec2::new(36.0, 28.0),
        0.0,
        1.0,
        "Library",
        "house",
    );
    building(
        b,
        "ha_tower",
        Vec2::new(-50.0, -45.0),
        0.0,
        1.0,
        "Bell Tower",
        "house",
    );
    orrery(b, Vec2::new(0.0, -54.0));
    cloister(b, Vec2::new(17.0, 15.0), Vec2::X, PI, &[3.0, 9.0]);
    cloister(b, Vec2::new(17.0, -15.0), Vec2::X, 0.0, &[3.0, 9.0]);
    for (k, (x, z)) in [(20.0f32, 6.5f32), (20.0, -6.5), (25.0, 10.5), (25.0, -10.5)]
        .into_iter()
        .enumerate()
    {
        statue(b, [0, 3, 1, 2][k], Vec2::new(x, z), Vec2::new(0.0, 0.0));
    }

    dial(
        b,
        Vec2::new(-44.0, -28.0),
        start,
        0,
        Vec3::new(0.85, 1.0, 0.95),
        "Dial of the Thaw",
    );
    dial(
        b,
        Vec2::new(-44.0, 28.0),
        start,
        2,
        Vec3::new(1.3, 0.9, 0.5),
        "Dial of Falling Leaves",
    );
    dial(
        b,
        Vec2::new(44.0, -26.0),
        start,
        3,
        Vec3::new(1.0, 1.05, 1.15),
        "Dial of First Snow",
    );
    for (x, z, r) in [
        (30.0, 40.0, 8.0),
        (-36.0, -42.0, 7.5),
        (36.0, -42.0, 7.5),
        (-38.0, 44.0, 8.0),
    ] {
        b.encounter(x, z, r);
    }
    exit_gate(b, Vec2::new(46.0, 47.0), 0.0);

    lamps(b, &g);
    decor(
        b,
        &[
            ("ha_maple_2", -50.0, 8.0),
            ("ha_maple_0", -52.0, -10.0),
            ("ha_maple_2", -28.0, 14.0),
            ("ha_maple_1", -28.0, -14.0),
            ("ha_maple_0", -52.0, 36.0),
            ("ha_maple_2", -30.0, 46.0),
            ("ha_maple_1", -30.0, -34.0),
            ("ha_maple_0", 52.0, -8.0),
            ("ha_maple_2", 52.0, 14.0),
            ("ha_maple_1", 50.0, -44.0),
            ("ha_maple_0", 52.0, 36.0),
            ("ha_maple_2", 22.0, 36.0),
            ("ha_maple_1", 22.0, -34.0),
            ("ha_maple_0", -8.0, -46.0),
            ("ha_maple_2", 12.0, -50.0),
            ("ha_standard", -50.0, 14.0),
            ("ha_standard", -50.0, -14.0),
            ("ha_standard", -28.0, 6.0),
            ("ha_standard", -28.0, -6.0),
            ("ha_standard", 21.0, 20.0),
            ("ha_standard", 21.0, -20.0),
            ("ha_standard", 50.0, 20.0),
            ("ha_standard", 50.0, -16.0),
            ("ha_standard", -22.0, -46.0),
            ("ha_standard", 22.0, -46.0),
            ("ha_garden_bed", -48.0, 0.0),
            ("ha_garden_bed", -26.0, 24.0),
            ("ha_garden_bed", -26.0, -24.0),
            ("ha_garden_bed", 50.0, 4.0),
            ("ha_garden_bed", 24.0, 40.0),
            ("ha_garden_bed", 24.0, -36.0),
        ],
    );
    tail(b, &g, Vec2::new(-30.0, 36.0));
    (start, look(Vec2::X))
}

/// Merchant, boss gate, treasure and the dressing of the terraces.
fn tail(b: &mut Builder, g: &Ground, merchant: Vec2) {
    let arena = g.arena;
    // The table goes at the nearest open spot to the suggestion, so that nothing set down earlier can sit on it.
    let merchant = (0..60)
        .map(|k| {
            let (r, a) = (k as f32 * 0.35, k as f32 * 2.4);
            merchant + Vec2::new(a.cos(), a.sin()) * r
        })
        .find(|&p| g.edge(p) < -3.0 && b.is_free(p, 2.4) && !g.near_link(p, 5.0))
        .unwrap_or(merchant);
    b.reserve(merchant, 2.4);
    b.site(
        SiteKind::Merchant,
        merchant.x,
        merchant.y,
        0.0,
        "Almoner's table",
    );
    b.landmark("Almoner", "merchant", merchant.x, merchant.y);
    b.site(SiteKind::BossGate, arena.x, arena.y, 0.0, "Keeper's gate");
    let ay = b.height(arena.x, arena.y);
    b.level.boss_arena = EncounterArea {
        center: Vec3::new(arena.x, ay, arena.y),
        radius: ARENA,
        spawn_points: vec![],
    };
    treasure(b, g);
    dress(b, g);
}

/// A free point well inside a terrace, cycling through the terraces from `k`.
fn spot(b: &mut Builder, g: &Ground, k: usize) -> Option<Vec2> {
    let n = g.plates.len();
    for t in 0..300 {
        let pl = g.plates[(k + t) % n];
        let p = pl.c
            + Vec2::new(
                b.rng.range(-1.0, 1.0) * (pl.r.x - 3.0),
                b.rng.range(-1.0, 1.0) * (pl.r.y - 3.0),
            );
        if g.edge(p) < -3.0
            && p.distance(g.arena) > ARENA + 3.0
            && !g.near_link(p, 6.0)
            && b.is_free(p, 1.4)
            && b.slope(p.x, p.y) > 0.93
        {
            return Some(p);
        }
    }
    None
}

fn treasure(b: &mut Builder, g: &Ground) {
    let plan = [
        (SiteKind::Chest, "Vestry chest", 4),
        (SiteKind::LargeChest, "Abbot's coffer", 2),
        (SiteKind::SacrificeShrine, "Shrine of the Frost", 1),
        (SiteKind::ChallengeShrine, "Bell-ringer's stone", 1),
        (SiteKind::ItemChoice, "Reading desk", 1),
        (SiteKind::Recycler, "Reliquary still", 1),
        (SiteKind::Secret, "Hidden scriptorium", 1),
        (SiteKind::Breakable, "Reliquary jar", 8),
    ];
    let mut k = 0;
    for (kind, name, n) in plan {
        for _ in 0..n {
            k += 1;
            if let Some(p) = spot(b, g, k) {
                b.reserve(p, 1.4);
                let yaw = b.rng.range(0.0, TAU);
                b.site(kind, p.x, p.y, yaw, name);
            }
        }
    }
}

/// Frosted grass, flowers, fallen leaves, shrubs, rocks, the wind-bent maples and a few pines on the lawns. Never on paving.
fn dress(b: &mut Builder, g: &Ground) {
    b.scatter(1.0, |b, p, roll| {
        if g.edge(p) > -1.8 || roll > 0.45 || g.paved(p) {
            return;
        }
        let shade = b.rng.range(0.88, 1.08);
        let k = b.rng.f32();
        if k < 0.06 {
            b.dress("flowers_white", p.x, p.y, shade, Vec3::ONE);
        } else if k < 0.1 {
            b.dress("fern", p.x, p.y, shade, Vec3::ONE);
        } else {
            let a = ["grass_0", "grass_1", "grass_2"][b.rng.below(3)];
            let sc = b.rng.range(0.8, 1.2);
            b.dress(a, p.x, p.y, sc, Vec3::new(0.94, 0.98, 1.06) * shade);
        }
    });
    b.scatter(3.2, |b, p, roll| {
        if g.edge(p) < -1.5 && roll < 0.4 && !g.paved(p) {
            let a = ["leafpile_0", "leafpile_1"][b.rng.below(2)];
            b.dress(a, p.x, p.y, 1.0, Vec3::ONE);
        }
    });
    b.scatter(8.0, |b, p, roll| {
        if g.edge(p) > -3.0
            || roll > 0.35
            || g.paved(p)
            || !b.is_free(p, 1.2)
            || g.near_link(p, 7.0)
            || p.distance(g.arena) < ARENA + 1.0
        {
            return;
        }
        let a = if b.rng.f32() < 0.5 {
            ["shrub_red", "shrub_gold", "shrub_orange"][b.rng.below(3)]
        } else {
            ["rock_0", "rock_1", "rock_2"][b.rng.below(3)]
        };
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.7, 1.2));
        b.put(a, p.x, p.y, yaw, sc);
    });
    b.scatter(10.0, |b, p, roll| {
        if g.edge(p) > -3.5
            || roll > 0.5
            || g.paved(p)
            || !b.is_free(p, 2.4)
            || g.near_link(p, 8.0)
            || p.distance(g.arena) < ARENA + 1.0
            || b.slope(p.x, p.y) < 0.93
        {
            return;
        }
        let a = ["ha_maple_0", "ha_maple_1", "ha_maple_2"][b.rng.below(3)];
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.9, 1.15));
        b.put(a, p.x, p.y, yaw, sc);
    });
    b.scatter(16.0, |b, p, roll| {
        let e = g.edge(p);
        if !(-7.0..-3.5).contains(&e)
            || roll > 0.3
            || g.paved(p)
            || !b.is_free(p, 1.8)
            || g.near_link(p, 9.0)
            || p.distance(g.arena) < ARENA + 2.0
        {
            return;
        }
        let (yaw, sc) = (b.rng.range(0.0, TAU), b.rng.range(0.7, 1.0));
        b.put("conifer_0", p.x, p.y, yaw, sc);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_are_complete_and_reachable() {
        for layout in 0..3u32 {
            for seed in 0..6u64 {
                let l = generate(seed, layout);
                let count = |k: SiteKind| l.sites.iter().filter(|s| s.kind == k).count();
                assert_eq!(count(SiteKind::Objective), 3, "layout {layout} seed {seed}");
                assert_eq!(count(SiteKind::Merchant), 1);
                assert_eq!(count(SiteKind::BossGate), 1);
                assert_eq!(count(SiteKind::Exit), 1);
                assert!((3..=4).contains(&count(SiteKind::Chest)));
                assert_eq!(count(SiteKind::LargeChest), 2);
                assert_eq!(count(SiteKind::SacrificeShrine), 1);
                assert_eq!(count(SiteKind::ChallengeShrine), 1);
                assert_eq!(count(SiteKind::ItemChoice), 1);
                assert_eq!(count(SiteKind::Recycler), 1);
                assert_eq!(count(SiteKind::Secret), 1);
                assert!(count(SiteKind::Breakable) >= 6);
                assert!(
                    l.encounters.len() >= 7
                        && l.encounters.iter().all(|e| e.spawn_points.len() >= 8)
                );
                assert!(l.boss_arena.radius >= 24.0 && l.boss_arena.spawn_points.len() >= 8);
                assert!(
                    l.sites
                        .iter()
                        .all(|s| l.nav.walkable(s.position.x, s.position.z)),
                    "unreachable site"
                );
                let spawns = l
                    .encounters
                    .iter()
                    .chain(std::iter::once(&l.boss_arena))
                    .flat_map(|e| &e.spawn_points);
                assert!(
                    spawns.clone().all(|p| l.nav.walkable(p.x, p.z)),
                    "unreachable spawn"
                );
                assert!(l.placements.len() <= 60_000);
            }
        }
    }
}
