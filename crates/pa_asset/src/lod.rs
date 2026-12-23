//! Level-of-detail construction. Solids are simplified; cards are thinned and the survivors enlarged, which keeps
//! a canopy's volume and colour where edge collapse would tear it apart.

use crate::{Lod, Vertex};
use glam::Vec3;

/// (fraction of solid triangles, fraction of cards, card enlargement)
const LEVELS: [(f32, f32, f32); 3] = [(0.45, 0.55, 1.3), (0.14, 0.26, 1.85), (0.05, 0.12, 2.6)];

pub fn build(vertices: &mut Vec<Vertex>, solid: Vec<u32>, cutout: Vec<u32>, radius: f32, skinned: bool) -> (Vec<u32>, Vec<Lod>) {
    let mut indices = Vec::new();
    let mut lods = Vec::new();
    let mut push = |s: &[u32], c: &[u32]| {
        let a = indices.len() as u32;
        indices.extend_from_slice(s);
        let b = indices.len() as u32;
        indices.extend_from_slice(c);
        lods.push(Lod { solid: a..b, cutout: b..indices.len() as u32 });
    };
    push(&solid, &cutout);
    if solid.len() + cutout.len() < 300 {
        return (indices, lods);
    }
    let cards = card_list(vertices, &cutout);
    let positions: Vec<[f32; 3]> = vertices.iter().map(|v| v.position).collect();
    // Seams in the paint keep tubes from collapsing; from a distance they do not show, so far levels ignore them.
    let mut first = std::collections::HashMap::new();
    let welded: Vec<u32> = solid.iter().map(|&i| *first.entry(positions[i as usize].map(|x| (x * 2000.0).round() as i32)).or_insert(i)).collect();
    for (i, (keep_solid, keep_cards, grow)) in LEVELS.into_iter().enumerate() {
        if skinned && i == 2 {
            break;
        }
        let target = ((solid.len() as f32 * keep_solid) as usize / 3 * 3).max(36);
        let solid = if i > 0 && !skinned && cards.len() > 40 { &welded } else { &solid };
        let simplified = if solid.len() > target {
            let adapter = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&positions), 12, 0).expect("valid stride");
            // Boughs under leaves may shift; walls may not.
            let error = if cards.len() > 40 { [0.006, 0.04, 0.1] } else { [0.003, 0.012, 0.035] }[i];
            let careful = meshopt::simplify(solid, &adapter, target, error, meshopt::SimplifyOptions::None, None);
            if careful.len() > target * 2 && !skinned && cards.len() > 40 {
                meshopt::simplify_sloppy(solid, &adapter, target, error * 2.0, None)
            } else {
                careful
            }
        } else {
            solid.clone()
        };
        let mut kept = Vec::new();
        let grow = if radius < 1.0 { 1.0 } else { grow };
        for (k, card) in cards.iter().enumerate() {
            let h = (k as u32).wrapping_mul(0x9E37_79B9) as f32 / u32::MAX as f32;
            if h > keep_cards && cards.len() > 6 {
                continue;
            }
            let base = vertices.len() as u32;
            let used: Vec<u32> = {
                let mut u = card.clone();
                u.sort_unstable();
                u.dedup();
                u
            };
            let c = used.iter().map(|&i| Vec3::from(vertices[i as usize].position)).sum::<Vec3>() / used.len() as f32;
            for &i in &used {
                let mut v = vertices[i as usize];
                v.position = (c + (Vec3::from(v.position) - c) * grow).into();
                vertices.push(v);
            }
            kept.extend(card.iter().map(|i| base + used.binary_search(i).expect("listed") as u32));
        }
        push(&simplified, &kept);
    }
    (indices, lods)
}

/// Groups cutout triangles into connected cards.
fn card_list(vertices: &[Vertex], cutout: &[u32]) -> Vec<Vec<u32>> {
    let mut root: Vec<u32> = (0..vertices.len() as u32).collect();
    fn find(root: &mut [u32], mut i: u32) -> u32 {
        while root[i as usize] != i {
            root[i as usize] = root[root[i as usize] as usize];
            i = root[i as usize];
        }
        i
    }
    for t in cutout.chunks_exact(3) {
        let a = find(&mut root, t[0]);
        for &i in &t[1..] {
            let b = find(&mut root, i);
            root[b as usize] = a;
        }
    }
    let mut groups: std::collections::BTreeMap<u32, Vec<u32>> = Default::default();
    for t in cutout.chunks_exact(3) {
        groups.entry(find(&mut root, t[0])).or_default().extend_from_slice(t);
    }
    groups.into_values().collect()
}
