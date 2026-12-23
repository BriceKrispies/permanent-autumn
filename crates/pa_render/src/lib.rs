//! Stylised wgpu renderer: consumes a `Level` once per region and a `Scene` once per frame.

mod backdrop;
mod cull;
pub mod gpu;
mod pipelines;
mod renderer;
pub mod scene;
mod textures;
pub mod ui;

pub use backdrop::BackdropDesc;
pub use gpu::Gpu;
pub use renderer::{FrameStats, Renderer};
pub use scene::*;
