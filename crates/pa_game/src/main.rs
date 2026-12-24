mod achievements;
mod actors;
mod app;
mod boss_show;
#[cfg(not(target_arch = "wasm32"))]
mod capture;
mod cheats;
mod console;
mod controls;
mod dev;
#[cfg(not(target_arch = "wasm32"))]
mod drive;
mod fx;
mod game;
mod hud;
mod menus;
mod minimap;
#[cfg(not(target_arch = "wasm32"))]
mod person;
mod presets;
mod profile;
mod regions;
mod scenery;
mod session;
mod sounds;
mod store;
mod streak;
#[cfg(not(target_arch = "wasm32"))]
mod stress;
#[cfg(target_arch = "wasm32")]
mod web;
mod widgets;

#[cfg(not(target_arch = "wasm32"))]
use anyhow::Result;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(not(target_arch = "wasm32"))]
/// `assets` beside the executable in a package, or above it in the working tree during development.
fn assets_dir() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.ancestors()
        .skip(1)
        .take(4)
        .map(|p| p.join("assets"))
        .find(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from("assets"))
}

/// The page calls `web::play` once its data has arrived.
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<()> {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("warn,pa_render=info"),
    )
    .init();
    let args: Vec<String> = std::env::args().skip(1).filter(|a| a != "--dev").collect();
    match args.first().map(String::as_str) {
        None => app::run(assets_dir()),
        Some("capture") => capture::run(&assets_dir(), &args[1..]),
        Some("pack") => pack(
            &assets_dir(),
            args.get(1).map_or("pack.bin", String::as_str),
        ),
        Some("drive") => drive::run(&assets_dir(), &args[1..]),
        Some("stress") => stress::run(&assets_dir(), &args[1..]),
        _ => anyhow::bail!(
            "usage: permanent-autumn [capture [--region 1-5] [--seed N] [--shot ref|x,y,z,yaw,pitch] [--play \"steps\"] [--out file] | pack file | drive \"steps\" [folder] | stress [name] [--frames N] [--size WxH] [--quality low|medium|high]] [--dev]"
        ),
    }
}

/// Everything a browser needs, in one file, with the models already prepared.
#[cfg(not(target_arch = "wasm32"))]
fn pack(assets: &std::path::Path, out: &str) -> Result<()> {
    let library = pa_asset::Library::load_dir(&assets.join("models"))?;
    let mut files = vec![(
        "assets/models.bin".to_string(),
        pa_asset::packed::write(&library.meshes)?,
    )];
    for (dir, ext) in [
        ("fonts", "ttf"),
        ("ui", "png"),
        ("textures/detail", "png"),
        ("textures/cutout", "png"),
        ("textures/cloud", "png"),
        ("sounds", "ogg"),
        ("sounds", "json"),
        ("music", "ogg"),
    ] {
        for p in pa_files::list(&assets.join(dir), ext)? {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            files.push((format!("assets/{dir}/{name}"), std::fs::read(&p)?));
        }
    }
    let all = files.iter().map(|(n, b)| (n.as_str(), b.as_slice()));
    std::fs::write(out, pa_files::Pack::write(all))?;
    Ok(())
}
