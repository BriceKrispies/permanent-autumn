//! The game in a web page: called by `web/index.html` once the data pack has arrived.

use crate::app::{Stage, run};
use anyhow::{Context, Result};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub async fn play(canvas: web_sys::HtmlCanvasElement, pack: Vec<u8>) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);
    start(canvas, pack)
        .await
        .map_err(|e| JsValue::from_str(&format!("{e:#}")))
}

async fn start(canvas: web_sys::HtmlCanvasElement, pack: Vec<u8>) -> Result<()> {
    pa_files::mount(pa_files::Pack::open(pack)?);
    let instance = pa_render::gpu::instance();
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
        .context("the page cannot be drawn to")?;
    let gpu = pa_render::Gpu::open(instance, Some(&surface)).await?;
    run(
        "assets".into(),
        Stage {
            canvas,
            surface,
            gpu,
        },
    )
}
