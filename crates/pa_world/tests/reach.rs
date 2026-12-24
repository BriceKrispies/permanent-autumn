//! Every place a run needs can be walked to, in every layout of every region.

use pa_world::{RegionId, generate_layout};

#[test]
fn every_site_can_be_walked_to() {
    let mut cut_off = Vec::new();
    for region in RegionId::ALL {
        for layout in 0..3 {
            for seed in 1..=5 {
                let l = generate_layout(region, seed, layout);
                for s in &l.sites {
                    let near = pa_world::nav::nearest_walkable(&l.nav, s.position, 3.0);
                    if near.is_none_or(|p| (p.y - s.position.y).abs() > 1.5) {
                        cut_off.push(format!(
                            "{region:?} layout {layout} seed {seed}: {:?} {} at {}",
                            s.kind, s.name, s.position
                        ));
                    }
                }
            }
        }
    }
    assert!(cut_off.is_empty(), "{cut_off:#?}");
}

/// The renderer leaves out what it has no model for, so a model that was never built is only missed by looking.
#[test]
fn everything_placed_has_a_model() {
    let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models");
    let mut missing = std::collections::BTreeSet::new();
    for region in RegionId::ALL {
        for layout in 0..3 {
            for p in &generate_layout(region, 1, layout).placements {
                if !models.join(format!("{}.glb", p.asset)).exists() {
                    missing.insert(format!("{region:?}: {}", p.asset));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
