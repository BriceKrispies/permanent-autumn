//! Seeded world generation. Plain data in, plain data out: no files, no GPU, no clock.

mod abbey;
mod amberwood;
mod bellweather;
pub mod builder;
mod cider;
pub mod footprint;
mod last_orchard;
pub mod level;
pub mod nav;
pub mod noise;
pub mod rng;

pub use level::*;
pub use rng::Rng;

/// Build a region. The layout is chosen by the seed.
pub fn generate(region: RegionId, seed: u64) -> Level {
    let layout = Rng::new(seed).fork("layout").fork(region.name()).below(3) as u32;
    generate_layout(region, seed, layout)
}

pub fn generate_layout(region: RegionId, seed: u64, layout: u32) -> Level {
    match region {
        RegionId::CiderHill => cider::generate(seed, layout),
        RegionId::Bellweather => bellweather::generate(seed, layout),
        RegionId::Amberwood => amberwood::generate(seed, layout),
        RegionId::HighAbbey => abbey::generate(seed, layout),
        RegionId::LastOrchard => last_orchard::generate(seed, layout),
    }
}

/// Level of a stage of a run. Every region of every round has a seed of its own.
pub fn stage_level(seed: u64, stage: u32) -> Level {
    let region = RegionId::ALL[stage as usize % 5];
    generate(
        region,
        Rng::new(seed)
            .fork("stage")
            .fork(&stage.to_string())
            .next_u64(),
    )
}
