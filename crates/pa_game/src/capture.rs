//! `capture`: render named cameras of a region to PNG without a window.

use crate::{regions, scenery};
use anyhow::{Context, Result, bail};
use glam::{Mat4, Vec3};
use pa_asset::{Library, pose::Pose};
use pa_render::{Camera, Dynamic, Gpu, Quality, Renderer, Scene};
use pa_sim::CharacterId;
use pa_world::{Level, RegionId};
use std::path::{Path, PathBuf};

pub const REFERENCE_FOV: f32 = 58.0;

pub struct Args {
    pub region: RegionId,
    pub seed: u64,
    pub layout: Option<u32>,
    pub size: (u32, u32),
    pub out: PathBuf,
    /// `ref`, or `x,y,z,yaw,pitch` in degrees, with y above the ground and x/z relative to the start.
    pub shots: Vec<String>,
    pub time: f32,
    pub arms: bool,
    /// `model@clip@time@x,z,yaw`: posed models placed relative to the start, yaw in degrees.
    pub actors: Vec<String>,
    /// Clip and time shown on posed models.
    pub clip: String,
    pub clip_time: f32,
    pub character: CharacterId,
    /// Script of a played scene, see `staged`.
    pub play: Option<String>,
}

/// A model holding one moment of a clip.
fn posed(
    library: &Library,
    name: &str,
    clip: &str,
    time: f32,
    at: Mat4,
    first_person: bool,
) -> Result<Dynamic> {
    let i = library
        .find(name)
        .with_context(|| format!("no model {name}"))?;
    let mesh = &library.meshes[i];
    let mut pose = Pose::bind(mesh);
    pose.apply(
        mesh,
        mesh.clip(clip)
            .with_context(|| format!("{name} has no clip {clip}"))?,
        time,
        1.0,
    );
    let mut d = Dynamic::new(i, at);
    d.joints = pose.skin(mesh);
    d.first_person = first_person;
    d.shadow = !first_person;
    Ok(d)
}

pub fn parse(args: &[String]) -> Result<Args> {
    let mut a = Args {
        region: RegionId::CiderHill,
        seed: 1,
        layout: None,
        size: (1672, 941),
        out: "tmp/shot.png".into(),
        shots: vec![],
        time: 2.0,
        arms: false,
        actors: vec![],
        clip: "idle".into(),
        clip_time: 0.0,
        play: None,
        character: CharacterId::OrchardWitch,
    };
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let mut v = || it.next().with_context(|| format!("{k} needs a value"));
        match k.as_str() {
            "--region" => {
                a.region = *RegionId::ALL
                    .get(v()?.parse::<usize>()?.wrapping_sub(1))
                    .context("region is 1 to 5")?
            }
            "--seed" => a.seed = v()?.parse()?,
            "--layout" => a.layout = Some(v()?.parse()?),
            "--size" => {
                let (w, h) = v()?.split_once('x').context("size is WxH")?;
                a.size = (w.parse()?, h.parse()?);
            }
            "--out" => a.out = v()?.into(),
            "--shot" => a.shots.push(v()?.clone()),
            "--actor" => a.actors.push(v()?.clone()),
            "--arms" => a.arms = true,
            "--clip" => a.clip = v()?.clone(),
            "--clip-time" => a.clip_time = v()?.parse()?,
            "--play" => a.play = Some(v()?.clone()),
            "--character" => {
                a.character = *CharacterId::ALL
                    .get(v()?.parse::<usize>()?.wrapping_sub(1))
                    .context("character is 1 to 4")?
            }
            "--time" => a.time = v()?.parse()?,
            other => bail!("unknown option {other}"),
        }
    }
    if a.shots.is_empty() {
        a.shots.push("ref".into());
    }
    Ok(a)
}

pub fn camera(level: &Level, shot: &str) -> Result<Camera> {
    let s = level.player_start;
    // Named places: `aerial`, `arena`, and `goal0..2` seen from a dozen steps before the objective.
    let place = |at: Vec3, back: f32, up: f32, pitch: f32| {
        let away =
            (Vec3::new(at.x, 0.0, at.z) - Vec3::new(s.x, 0.0, s.z)).normalize_or(Vec3::NEG_Z);
        let p = at - away * back;
        let eye = Vec3::new(p.x, level.ground.height(p.x, p.z).max(at.y - 6.0) + up, p.z);
        Camera {
            eye,
            yaw: (-away.x).atan2(-away.z),
            pitch,
            roll: 0.0,
            fov: REFERENCE_FOV.to_radians(),
            fp_fov: 0.87,
        }
    };
    if shot == "aerial" {
        return Ok(place(
            level.boss_arena.center * 0.5 + s * 0.5,
            95.0,
            75.0,
            -0.62,
        ));
    } else if shot == "arena" {
        return Ok(place(
            level.boss_arena.center,
            level.boss_arena.radius * 0.9,
            1.65,
            0.05,
        ));
    } else if let Some(n) = shot.strip_prefix("goal") {
        let sites = level
            .sites
            .iter()
            .filter(|s| s.kind == pa_world::SiteKind::Objective);
        let at = sites
            .map(|s| s.position)
            .nth(n.parse()?)
            .context("no such objective")?;
        return Ok(place(at, 12.0, 1.65, 0.03));
    }
    let (offset, yaw, pitch) = if shot == "ref" {
        (Vec3::new(0.0, 1.65, 0.0), level.player_yaw, 0.012)
    } else {
        let v = shot
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<f32>, _>>()
            .with_context(|| format!("shot '{shot}'"))?;
        let [x, y, z, yaw, pitch] = v[..] else {
            bail!("shot needs x,y,z,yaw,pitch")
        };
        (Vec3::new(x, y, z), yaw.to_radians(), pitch.to_radians())
    };
    let ground = level.ground.height(s.x + offset.x, s.z + offset.z);
    let eye = Vec3::new(s.x + offset.x, ground + offset.y, s.z + offset.z);
    Ok(Camera {
        eye,
        yaw,
        pitch,
        roll: 0.0,
        fov: REFERENCE_FOV.to_radians(),
        fp_fov: 50f32.to_radians(),
    })
}

pub fn run(assets: &Path, args: &[String]) -> Result<()> {
    let a = parse(args)?;
    let started = std::time::Instant::now();
    let level = match a.layout {
        Some(l) => pa_world::generate_layout(a.region, a.seed, l),
        None => pa_world::generate(a.region, a.seed),
    };
    println!(
        "level: {} placements, {} colliders in {:.0} ms",
        level.placements.len(),
        level.colliders.len(),
        started.elapsed().as_secs_f32() * 1e3
    );
    let gpu = Gpu::new(pa_render::gpu::instance(), None)?;
    let mut r = Renderer::new(
        gpu,
        assets,
        Quality::default(),
        wgpu::TextureFormat::Rgba8UnormSrgb,
    )?;
    if let Some(script) = &a.play {
        return staged(&mut r, level, &a, script);
    }
    r.load_level(&level, &regions::horizon(a.region, a.seed));
    println!("ready in {:.0} ms", started.elapsed().as_secs_f32() * 1e3);
    let env = regions::environment(a.region);
    let ui = Default::default();
    let movers = scenery::Movers::new(&level, &r.library);
    let mut dynamics = vec![];
    movers.append(a.time, &mut dynamics);
    for actor in &a.actors {
        let f: Vec<&str> = actor.split('@').collect();
        let [name, clip, time, place] = f[..] else {
            bail!("actor needs model@clip@time@x,z,yaw")
        };
        let q = place
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<f32>, _>>()?;
        let [x, z, yaw] = q[..] else {
            bail!("actor place needs x,z,yaw")
        };
        let (x, z) = (level.player_start.x + x, level.player_start.z + z);
        let at = Mat4::from_translation(Vec3::new(x, level.ground.height(x, z), z))
            * Mat4::from_rotation_y(yaw.to_radians());
        dynamics.push(posed(&r.library, name, clip, time.parse()?, at, false)?);
    }
    let fixed = dynamics.len();
    for (i, shot) in a.shots.iter().enumerate() {
        let cam = camera(&level, shot)?;
        dynamics.truncate(fixed);
        if a.arms {
            dynamics.push(posed(
                &r.library,
                "arms_witch",
                &a.clip,
                a.clip_time,
                cam.transform(),
                true,
            )?);
        }
        let scene = Scene {
            camera: cam,
            time: a.time,
            environment: &env,
            dynamics: &dynamics,
            particles: &[],
            lights: &[],
            ui: &ui,
            hurt: 0.0,
        };
        let out = if a.shots.len() == 1 {
            a.out.clone()
        } else {
            a.out.with_file_name(format!(
                "{}_{i}.png",
                a.out.file_stem().unwrap_or_default().to_string_lossy()
            ))
        };
        save(&mut r, &scene, a.size, &out)?;
        // Timestamps are read back a frame later.
        save(&mut r, &scene, a.size, &out)?;
        let s = r.stats;
        if std::env::var_os("PA_COST").is_some() {
            let mut most: Vec<_> = r.cost().collect();
            most.sort_by_key(|c| std::cmp::Reverse(c.3));
            for (name, lod, n, tris) in most.iter().take(8) {
                println!("  {name} level {lod}: {n} in view, {tris} triangles");
            }
        }
        println!(
            "{} draws {} tris {} instances {} cull {:.2} ms gpu shadow {:.2} main {:.2} post {:.2} ms",
            out.display(),
            s.draws,
            s.triangles,
            s.instances,
            s.cull_ms,
            s.gpu_shadow_ms,
            s.gpu_main_ms,
            s.gpu_post_ms
        );
    }
    Ok(())
}

/// Plays a scene for real and photographs it. The script is a list of steps separated by spaces:
/// `at:x,z,yaw[,pitch]` moves the player relative to the start, `enemy:Kind,x,z` places an enemy, `item:Name_with_underscores,n`,
/// `coins:n`, `hold:keys,ticks` (w a s d space sprint fire alt q e shift r use), `wait:ticks`, `hurt:n`, `peace`, `boss`,
/// `cards:1` or `cards:0` (skills explained), `shot`.
fn staged(r: &mut Renderer, level: Level, a: &Args, script: &str) -> Result<()> {
    use crate::{hud, session::Session};
    use pa_sim::{Buttons as B, Input, RunConfig};
    let start = level.player_start;
    let mut s = Session::new(RunConfig::new(a.seed, a.character), level, r);
    s.cues.banner = None;
    let (mut yaw, mut pitch) = (s.sim.state.player.yaw, 0.012f32);
    let mut shot = 0;
    let advance = |s: &mut Session, r: &Renderer, n: u32, input: &Input| {
        for _ in 0..n {
            s.tick(input, &r.library);
            s.frame(&r.library, input.yaw, input.pitch, 1.0, pa_sim::DT);
        }
    };
    for step in script.split_whitespace() {
        let (k, v) = step.split_once(':').unwrap_or((step, ""));
        let f: Vec<&str> = v.split(',').collect();
        let num = |i: usize| f.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
        let ground = |s: &Session, x: f32, z: f32| {
            Vec3::new(
                start.x + x,
                s.sim.level().ground.height(start.x + x, start.z + z),
                start.z + z,
            )
        };
        let idle = Input {
            yaw,
            pitch,
            ..Default::default()
        };
        match k {
            "at" => {
                yaw = num(2).to_radians();
                pitch = num(3).to_radians();
                s.sim.state.player.yaw = yaw;
                let p = ground(&s, num(0), num(1));
                s.sim.teleport(p);
                advance(
                    &mut s,
                    r,
                    2,
                    &Input {
                        yaw,
                        pitch,
                        ..Default::default()
                    },
                );
            }
            "enemy" => {
                let kind = pa_sim::enemy::roster()
                    .map(|d| d.kind)
                    .find(|e| format!("{e:?}") == f[0])
                    .with_context(|| format!("no enemy {}", f[0]))?;
                let p = ground(&s, num(1), num(2));
                s.sim.place_enemy(kind, p);
            }
            "item" => {
                let id =
                    crate::game::item_named(f[0]).with_context(|| format!("no item {}", f[0]))?;
                s.sim.gain_item(
                    id,
                    num(1).max(1.0) as u32,
                    pa_sim::chain::ProcChain::root(1.0),
                );
                s.cues.gained.clear();
            }
            "coins" => s.sim.state.player.coins = num(0) as u32,
            "hurt" => s.sim.state.player.health -= num(0),
            "peace" => s.sim.state.director.enabled = false,
            "boss" => drop(s.sim.start_boss()),
            "wait" => advance(&mut s, r, num(0) as u32, &idle),
            "hold" => {
                let mut input = idle;
                let n = f.last().and_then(|x| x.parse().ok()).unwrap_or(1);
                for key in &f[..f.len() - 1] {
                    match *key {
                        "w" => input.move_axis.y = 1.0,
                        "s" => input.move_axis.y = -1.0,
                        "a" => input.move_axis.x = -1.0,
                        "d" => input.move_axis.x = 1.0,
                        _ => {
                            let all = [
                                ("space", B::JUMP),
                                ("sprint", B::SPRINT),
                                ("fire", B::PRIMARY),
                                ("alt", B::SECONDARY),
                                ("q", B::ABILITY_Q),
                                ("e", B::ABILITY_E),
                                ("shift", B::ABILITY_SHIFT),
                                ("r", B::ABILITY_R),
                                ("use", B::INTERACT),
                            ];
                            let b = all
                                .iter()
                                .find(|x| x.0 == *key)
                                .with_context(|| format!("no key {key}"))?
                                .1;
                            input.buttons.set(b, true);
                        }
                    }
                }
                advance(&mut s, r, n, &input);
            }
            "cards" => s.cues.explain = num(0) > 0.0,
            "shot" => {
                for _ in 0..2 {
                    let frame = s.frame(&r.library, yaw, pitch, 1.0, 1e-4);
                    let mut ui = Default::default();
                    let mut pen = hud::Pen::new(&mut ui, &r.gpu, &mut r.atlas, a.size, 1.0);
                    hud::draw(&mut pen, &s, &frame, &Default::default(), 1.0);
                    let scene = Scene {
                        camera: frame.camera,
                        time: s.time,
                        environment: &s.environment,
                        dynamics: &frame.dynamics,
                        particles: &frame.particles,
                        lights: &frame.lights,
                        ui: &ui,
                        hurt: frame.hurt,
                    };
                    let out = if shot == 0 {
                        a.out.clone()
                    } else {
                        a.out.with_file_name(format!(
                            "{}_{shot}.png",
                            a.out.file_stem().unwrap_or_default().to_string_lossy()
                        ))
                    };
                    save(r, &scene, a.size, &out)?;
                }
                let g = r.stats;
                println!(
                    "shot {shot}: draws {} gpu {:.2} ms",
                    g.draws,
                    g.gpu_shadow_ms + g.gpu_main_ms + g.gpu_post_ms
                );
                shot += 1;
            }
            _ => bail!("unknown step {step}"),
        }
    }
    Ok(())
}

pub fn save(r: &mut Renderer, scene: &Scene<'_>, size: (u32, u32), out: &Path) -> Result<()> {
    let target = canvas(r, size);
    r.render(scene, &target.create_view(&Default::default()), size);
    write(r, &target, out)
}

pub fn canvas(r: &Renderer, size: (u32, u32)) -> wgpu::Texture {
    r.gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

pub fn write(r: &Renderer, target: &wgpu::Texture, out: &Path) -> Result<()> {
    let data = r.gpu.read_texture(target)?;
    if let Some(p) = out.parent() {
        std::fs::create_dir_all(p)?;
    }
    image::save_buffer(
        out,
        &data,
        target.width(),
        target.height(),
        image::ColorType::Rgba8,
    )?;
    Ok(())
}
