//! `drive`: works the whole game with scripted keys and pointer, without a window, and photographs the screens.

use crate::capture::{canvas, write};
use crate::cheats;
use crate::controls::Devices;
use crate::game::Game;
use crate::profile::Profile;
use crate::sounds::Sounds;
use anyhow::{Context, Result, bail};
use glam::Vec2;
use pa_render::{Gpu, Renderer};
use pa_sim::CharacterId;
use std::path::{Path, PathBuf};

const DT: f32 = 1.0 / 60.0;

/// Steps separated by spaces: `key:Name[,frames]`, `down:Name` and `up:Name` (a key held), `move:x,y` and `click:x,y` in pixels, `look:dx,dy`, `type:text`, `wait:frames`,
/// `item:Name,n`, `coins:n`, `site:Kind` (walks up to one), `kill` (the player), `win`, `leave`, `shot:name`, `expect:Screen`,
/// `dev:command` (a developer command, `_` for spaces: `dev:region_2`),
/// `begin:seed[,character 1-4]` (a new run) and `auto:SECONDS[:EVERY]` (the automatic player plays the run, with a
/// photograph every EVERY seconds). `human:SEED[,CHARACTER 1-4]:EVERY` lets the artificial player start a run at the
/// title screen and play it to its summary with keys and mouse; it fails unless the run is won.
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
    let mut auto_runs = 0;
    let mut d = Devices::default();
    let mut film = std::env::var_os("PA_VIDEO")
        .map(|p| film(Path::new(&p), size))
        .transpose()?;
    let mut shown = 0u64;
    let mut frames = |g: &mut Game, d: &mut Devices, n: u32| {
        for _ in 0..n {
            g.frame(DT, d, &view, size);
            if let Some(f) = film.as_mut()
                && shown.is_multiple_of(2)
            {
                let picture = g.renderer.gpu.read_texture(&target).expect("a frame");
                let pipe = f.stdin.as_mut().expect("a pipe to the encoder");
                std::io::Write::write_all(pipe, &picture).expect("the encoder takes the frame");
            }
            shown += 1;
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
            "down" => {
                d.press(f[0]);
                frames(&mut g, &mut d, 2);
            }
            "up" => {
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
                cheats::give(
                    &mut g,
                    &f[0].replace("_", " "),
                    num(1).unwrap_or(1.0) as u32,
                )?;
            }
            "coins" => drop(cheats::coins(&mut g, num(0).unwrap_or(0.0) as u32)),
            "site" => {
                cheats::to_site(&mut g, v)?;
                frames(&mut g, &mut d, 2);
            }
            "dev" => {
                let cmd =
                    crate::console::parse(&v.replace('_', " ")).map_err(anyhow::Error::msg)?;
                println!("{}", cheats::run(&mut g, &cmd)?);
                frames(&mut g, &mut d, 2);
            }
            "kill" => cheats::kill_player(&mut g),
            "win" => cheats::win(&mut g),
            "leave" => cheats::leave(&mut g),
            "begin" => {
                let hero = CharacterId::ALL[(num(1).unwrap_or(1.0) as usize).clamp(1, 4) - 1];
                cheats::begin(&mut g, num(0).unwrap_or(0.0) as u64, hero);
                frames(&mut g, &mut d, 2);
            }
            "auto" => {
                let mut it = v.split(':').map(|x| x.parse::<f32>().ok());
                let seconds = it.next().flatten().context("auto needs SECONDS")?;
                let every = it.next().flatten().map(|e| (e * 60.0) as u32);
                let name = format!("auto{auto_runs}");
                auto_runs += 1;
                let seed = g.session.sim.state.config.seed;
                g.dev.toggle_auto(&g.session.sim, g.choices.in_run)?;
                let mut shots = 0;
                for n in 1..=(seconds * 60.0) as u32 {
                    frames(&mut g, &mut d, 1);
                    if every.is_some_and(|e| n % e.max(1) == 0) {
                        let out = folder.join(format!("{name}_{shots:03}.png"));
                        write(&g.renderer, &target, &out)?;
                        shots += 1;
                    }
                    if !g.dev.auto_running() {
                        break;
                    }
                }
                g.dev.stop_auto();
                let s = &g.session.sim.state;
                println!(
                    "auto seed {seed}: {:?}, {}, tick {}, {} kills, {} photographs",
                    s.phase,
                    s.region.name(),
                    s.tick,
                    s.stats.kills,
                    shots
                );
            }
            "human" => {
                let mut photo = |g: &Game, name: &str| {
                    write(&g.renderer, &target, &folder.join(format!("{name}.png")))
                };
                crate::person::play(&mut g, &mut d, v, &mut frames, &mut photo)?;
            }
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
    if let Some(mut f) = film {
        drop(f.stdin.take());
        anyhow::ensure!(f.wait()?.success(), "the encoder failed");
    }
    wave(&folder.join("sound.wav"), &heard)
}

/// An encoder that takes every second frame: `PA_VIDEO=run.mp4` films what a script does, without its sound.
fn film(out: &Path, size: (u32, u32)) -> Result<std::process::Child> {
    std::process::Command::new("ffmpeg")
        .args([
            "-v", "error", "-n", "-f", "rawvideo", "-pix_fmt", "rgba", "-r", "30",
        ])
        .args(["-s", &format!("{}x{}", size.0, size.1), "-i", "-"])
        .args(["-vf", "scale=1280:720:flags=area", "-pix_fmt", "yuv420p"])
        .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "25"])
        .arg(out)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .context("ffmpeg films the run")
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
