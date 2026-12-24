//! The map picture, drawn from the level itself in the manner of an ink chart.

use glam::Vec2;
use pa_world::{Level, Surface};

pub const SIZE: u32 = 768;
/// Pixels per dot of a map symbol.
const DOT: i32 = 2;
const INK: [f32; 3] = [24.0, 26.0, 44.0];
const CREAM: [f32; 3] = [243.0, 227.0, 195.0];

pub struct Chart {
    pub rgba: Vec<u8>,
    pub origin: Vec2,
    pub extent: f32,
}

impl Chart {
    pub fn uv(&self, x: f32, z: f32) -> Vec2 {
        (Vec2::new(x, z) - self.origin) / self.extent
    }
}

/// Trees of every region: plain ones, Amberwood's, the Abbey's maples, the Orchard's.
fn is_tree(a: &str) -> bool {
    a.starts_with("tree")
        || a.starts_with("aw_tree")
        || a.starts_with("ha_maple")
        || a.starts_with("lo_frost_tree")
        || a.starts_with("lo_mushroom_giant")
}

/// Houses and halls of Brindlewick and the Abbey.
fn is_building(a: &str) -> bool {
    a.starts_with("bw_house")
        || matches!(
            a,
            "bw_tavern"
                | "bw_bakery"
                | "bw_workshop"
                | "bw_gallery"
                | "bw_tower"
                | "bw_watermill"
                | "ha_chapel"
                | "ha_chapel_abbey"
                | "ha_library"
                | "ha_tower"
        )
}

pub fn draw(level: &Level) -> Chart {
    let g = &level.ground;
    let extent = g.size().max_element();
    let mut ink = vec![0.0f32; (SIZE * SIZE) as usize];
    let metre = SIZE as f32 / extent;
    let world = |i: u32| g.origin + Vec2::new((i % SIZE) as f32, (i / SIZE) as f32) / metre;
    let hash = |a: u32, b: u32| {
        (a.wrapping_mul(374_761_393) ^ b.wrapping_mul(668_265_263)).wrapping_mul(1_274_126_177)
            >> 16
            & 255
    };
    for i in 0..SIZE * SIZE {
        let p = world(i);
        let h = g.height(p.x, p.y);
        let slope = g.normal(p.x, p.y).y;
        let (px, py) = (i % SIZE, i / SIZE);
        let wet = level.water.iter().find(|w| {
            p.x >= w.min.x && p.y >= w.min.y && p.x < w.max.x && p.y < w.max.y && h < w.level - 0.05
        });
        let mut v: f32 = 0.0;
        if let Some(w) = wet {
            let depth = w.level - h;
            // Bank line, then broken ripples.
            v = if depth < 0.45 {
                0.85
            } else if (py + hash(px / 9, py / 5) % 3).is_multiple_of(5)
                && hash(px / 7, py / 5) > 130
            {
                0.55
            } else {
                0.10
            };
        } else {
            match g.surface(p.x, p.y) {
                Surface::Cobble => v = 0.95,
                Surface::Dirt => v = 0.62,
                Surface::Crop if (px + py / 2).is_multiple_of(7) && hash(px / 3, py / 4) > 90 => {
                    v = 0.42
                }
                _ => {}
            }
            if slope < 0.80 && (px * 2 + py).is_multiple_of(6) {
                v = v.max(0.5);
            }
        }
        ink[i as usize] = v;
    }
    let mut stamp = |c: Vec2, rows: &[&str], v: f32| {
        let p = (c - g.origin) * metre;
        let h = rows.len() as i32;
        for (y, r) in rows.iter().enumerate() {
            let w = r.len() as i32;
            for (x, k) in r.bytes().enumerate() {
                for (dx, dy) in (0..DOT * DOT).map(|i| (i % DOT, i / DOT)) {
                    let (sx, sy) = (
                        p.x as i32 + (x as i32 - w / 2) * DOT + dx,
                        p.y as i32 + (y as i32 - h / 2) * DOT + dy,
                    );
                    if k != b' ' && sx >= 0 && sy >= 0 && (sx as u32) < SIZE && (sy as u32) < SIZE {
                        ink[(sy as u32 * SIZE + sx as u32) as usize] =
                            if k == b'#' { v } else { 0.0 };
                    }
                }
            }
        }
    };
    let crown = [
        "  ...  ", " .###. ", ".#####.", ".#####.", ".#####.", " .###. ", "  .#.  ", "  .#.  ",
    ];
    let fir = [
        "   .   ", "  .#.  ", "  .#.  ", " .###. ", " .###. ", ".#####.", ".#####.", "  .#.  ",
    ];
    let house = [
        "    .    ",
        "   .#.   ",
        "  .###.  ",
        " .#####. ",
        ".#######.",
        ".#.....#.",
        ".#.###.#.",
        ".#.#.#.#.",
        ".#######.",
        ".........",
    ];
    let stone = [" ## ", "#..#", " ## "];
    let mut last: Vec<Vec2> = vec![];
    for p in &level.placements {
        if p.dressing {
            continue;
        }
        let c = Vec2::new(p.position.x, p.position.z);
        let glyph: &[&str] = match p.asset.as_str() {
            a if a.starts_with("conifer") || a == "lo_frost_tree" => &fir,
            a if is_tree(a) => &crown,
            a if a.starts_with("cottage")
                || a.starts_with("barn")
                || a.starts_with("house")
                || is_building(a) =>
            {
                &house
            }
            a if a.starts_with("rock")
                || a.starts_with("ha_outcrop")
                || a == "aw_standing_stone" =>
            {
                &stone
            }
            _ => continue,
        };
        // Woods would turn solid; keep symbols apart.
        let apart = if glyph.len() == house.len() {
            0.0
        } else {
            15.0
        };
        if last.iter().rev().any(|q| q.distance(c) < apart) {
            continue;
        }
        last.push(c);
        stamp(c, glyph, 0.8);
    }
    let rgba = ink
        .iter()
        .flat_map(|&v| {
            let c = |i: usize| (INK[i] + (CREAM[i] - INK[i]) * v) as u8;
            [c(0), c(1), c(2), 255]
        })
        .collect();
    Chart {
        rgba,
        origin: g.origin,
        extent,
    }
}
