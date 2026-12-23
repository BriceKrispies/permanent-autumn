//! `drive`: works the whole game with scripted keys and pointer, without a window, and photographs the screens.

use crate::capture::{canvas, write};
use crate::controls::Devices;
use crate::game::{Game, item_named};
use crate::profile::Profile;
use crate::sounds::Sounds;
use anyhow::{Context, Result, bail};
use glam::{Vec2, Vec3};
use pa_render::{Gpu, Renderer};
use pa_sim::{RunPhase, chain::ProcChain};
use pa_world::SiteKind;
use std::path::{Path, PathBuf};

const DT: f32 = 1.0 / 60.0;

/// Steps separated by spaces: `key:Name[,frames]`, `move:x,y` and `click:x,y` in pixels, `look:dx,dy`, `type:text`, `wait:frames`,
/// `item:Name,n`, `coins:n`, `site:Kind` (walks up to one), `kill` (the player), `win`, `leave`, `shot:name`, `expect:Screen`.
pub fn run(assets: &Path, args: &[String]) -> Result<()> {
    let script = args.first().context("drive needs steps")?;
    let folder = PathBuf::from(args.get(1).map_or("tmp/drive", String::as_str));
    if std::env::var_os("PA_DATA").is_none() {
        bail!("set PA_DATA to a scratch folder, so that no real profile is touched");
    }
    let size = (1672, 941);
    let profile = Profile::load();
    let gpu = Gpu::new(pa_render::gpu::instance(), None)?;
    let r = Renderer::new(
        gpu,
        assets,
        profile.settings.quality.clone(),
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )?;
    let target = canvas(&r, size);
    let view = target.create_view(&Default::default());
    let mut g = Game::new(r, profile, Sounds::new(assets, false));
    let mut heard: Vec<f32> = vec![];
    let mut d = Devices::default();
    let mut frames = |g: &mut Game, d: &mut Devices, n: u32| {
        for _ in 0..n {
            g.frame(DT, d, &view, size);
            let at = heard.len();
            heard.resize(at + 1600, 0.0);
            g.sounds.audio.render(&mut heard[at..]);
            d.end_frame();
        }
    };
    for step in script.split_whitespace() {
        let (k, v) = step.split_once(':').unwrap_or((step, ""));
        let f: Vec<&str> = v.split(',').collect();
        let num = |i: usize| f.get(i).and_then(|x| x.parse::<f32>().ok());
        let xy = Vec2::new(num(0).unwrap_or(0.0), num(1).unwrap_or(0.0));
        match k {
            "key" => {
                d.press(f[0]);
                frames(&mut g, &mut d, num(1).map_or(2, |n| n as u32));
                d.release(f[0]);
                frames(&mut g, &mut d, 2);
            }
            "move" => {
                d.pointer = xy;
                frames(&mut g, &mut d, 2);
            }
            "click" => {
                d.pointer = xy;
                frames(&mut g, &mut d, 2);
                d.press("Mouse1");
                frames(&mut g, &mut d, 2);
                d.release("Mouse1");
                frames(&mut g, &mut d, 2);
            }
            "look" => {
                d.motion = xy;
                frames(&mut g, &mut d, 1);
            }
            "type" => {
                d.typed = v.into();
                frames(&mut g, &mut d, 1);
            }
            "wait" => frames(&mut g, &mut d, num(0).unwrap_or(1.0) as u32),
            "item" => {
                let id = item_named(f[0]).with_context(|| format!("no item {}", f[0]))?;
                g.session
                    .sim
                    .gain_item(id, num(1).unwrap_or(1.0) as u32, ProcChain::root(1.0));
                g.profile.found(id);
            }
            "coins" => g.session.sim.state.player.coins = num(0).unwrap_or(0.0) as u32,
            "site" => {
                let sites = &g.session.sim.level().sites;
                let s = sites
                    .iter()
                    .find(|s| format!("{:?}", s.kind) == v)
                    .with_context(|| format!("no site {v}"))?;
                let near = if s.kind == SiteKind::BossGate {
                    0.0
                } else {
                    1.6
                };
                let p = s.position + Vec3::new(near, 0.0, 0.0);
                g.session.sim.teleport(p);
                frames(&mut g, &mut d, 2);
            }
            "kill" => {
                g.session.sim.state.player.health = 0.0;
                g.session.sim.state.phase = RunPhase::Dead;
            }
            "win" => g.session.sim.state.phase = RunPhase::Won,
            "leave" => g.session.sim.state.phase = RunPhase::Leaving,
            "expect" => {
                let is = format!("{:?}", g.screen);
                if is != v {
                    bail!("expected the {v} screen, found {is}");
                }
            }
            "shot" => {
                frames(&mut g, &mut d, 1);
                let out = folder.join(format!("{v}.png"));
                write(&g.renderer, &target, &out)?;
                println!(
                    "{}: {:?}, region {}, tick {}",
                    out.display(),
                    g.screen,
                    g.session.sim.state.region.name(),
                    g.session.sim.state.tick
                );
            }
            _ => bail!("unknown step {step}"),
        }
    }
    g.keep();
    wave(&folder.join("sound.wav"), &heard)
}

/// Writes 48 kHz stereo.
fn wave(path: &Path, samples: &[f32]) -> Result<()> {
    let size = samples.len() as u32 * 2;
    let mut b = Vec::with_capacity(size as usize + 44);
    b.extend(b"RIFF");
    b.extend((size + 36).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend([1, 0, 2, 0]);
    b.extend(48000u32.to_le_bytes());
    b.extend(192_000u32.to_le_bytes());
    b.extend([4, 0, 16, 0]);
    b.extend(b"data");
    b.extend(size.to_le_bytes());
    for s in samples {
        b.extend(((s * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(path, b)?;
    Ok(())
}
