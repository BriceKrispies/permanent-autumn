//! `stress`: renders fixed, seeded set-ups offscreen with a fixed time step and reports frame times.

use crate::capture::{camera, canvas};
use crate::hud::{self, KeyNames, Pen};
use crate::presets;
use crate::session::Session;
use anyhow::{Context, Result, bail};
use glam::Vec3;
use pa_render::ui::UiBatch;
use pa_render::{Gpu, Quality, Renderer, Scene};
use pa_sim::enemy;
use pa_sim::events::Side;
use pa_sim::field::{Field, FieldKind};
use pa_sim::math::{forward, ticks, yaw_of};
use pa_sim::pickup::PickupKind;
use pa_sim::projectile::{Projectile, ProjectileKind};
use pa_sim::{CharacterId, DT, Input, RunConfig, Sim, Source};
use pa_world::RegionId;
use std::path::Path;
use web_time::Instant;

const SEED: u64 = 1;
const WARMUP: u32 = 30;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Vista,
    Horde,
    Storm,
    Clutter,
    Boss,
}

/// Name, region index and what is set up.
const SCENES: [(&str, usize, Kind); 9] = [
    ("vista1", 0, Kind::Vista),
    ("vista2", 1, Kind::Vista),
    ("vista3", 2, Kind::Vista),
    ("vista4", 3, Kind::Vista),
    ("vista5", 4, Kind::Vista),
    ("horde", 2, Kind::Horde),
    ("storm", 0, Kind::Storm),
    ("clutter", 1, Kind::Clutter),
    ("boss", 4, Kind::Boss),
];

struct Args {
    names: Vec<&'static str>,
    frames: u32,
    size: (u32, u32),
    quality: usize,
}

fn parse(args: &[String]) -> Result<Args> {
    let mut a = Args {
        names: vec![],
        frames: 300,
        size: (1920, 1080),
        quality: 2,
    };
    let mut it = args.iter();
    while let Some(k) = it.next() {
        let mut v = || it.next().with_context(|| format!("{k} needs a value"));
        match k.as_str() {
            "--frames" => a.frames = v()?.parse::<u32>()?.max(1),
            "--size" => {
                let (w, h) = v()?.split_once('x').context("size is WxH")?;
                a.size = (w.parse()?, h.parse()?);
            }
            "--quality" => {
                let q = v()?;
                a.quality = presets::named(q)
                    .with_context(|| format!("quality {q} is low, medium or high"))?;
            }
            "all" => {}
            name if !name.starts_with("--") => {
                let known = SCENES.iter().map(|s| s.0).find(|n| *n == name);
                let Some(known) = known else {
                    let all: Vec<_> = SCENES.iter().map(|s| s.0).collect();
                    bail!("no scene {name}; scenes are {}", all.join(", "));
                };
                a.names.push(known);
            }
            other => bail!("unknown option {other}"),
        }
    }
    Ok(a)
}

/// Small deterministic generator, so that the set-ups are the same every run.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}

/// A point in front of the player, as seen from `yaw`, on the ground.
fn ahead(sim: &Sim, rng: &mut Lcg, yaw: f32, spread: f32, near: f32, far: f32) -> Vec3 {
    let p = sim.state.player.pos + forward(yaw + rng.range(-spread, spread)) * rng.range(near, far);
    Vec3::new(p.x, sim.level().ground.height(p.x, p.z), p.z)
}

/// Brings the scene up to its fixed contents; things that expire are made again.
fn prepare(kind: Kind, sim: &mut Sim, frame: u32, rng: &mut Lcg) {
    let p = &mut sim.state.player;
    p.health = p.max_health();
    p.invulnerable = p.invulnerable.max(2);
    let eye = sim.state.player.pos + Vec3::Y * 1.5;
    let roster: Vec<_> = enemy::roster()
        .filter(|d| !d.boss)
        .map(|d| d.kind)
        .collect();
    let (want_shots, want_fields, want_pickups) = match kind {
        Kind::Storm => (300, 0, 0),
        Kind::Clutter => (0, 80, 120),
        Kind::Boss => (150, 40, 60),
        _ => (0, 0, 0),
    };
    if frame == 0 {
        let (count, boss) = match kind {
            Kind::Horde => (60, false),
            Kind::Boss => (20, true),
            _ => (0, false),
        };
        if boss {
            let a = sim.level().boss_arena.clone();
            let from = a.center + Vec3::X * a.radius * 0.7;
            sim.teleport(from);
            sim.state.player.yaw = yaw_of(a.center - from);
            let _ = sim.start_boss();
        }
        let yaw = sim.state.player.yaw;
        for i in 0..count {
            let at = ahead(sim, rng, yaw, 1.2, 8.0, 30.0);
            let _ = sim.place_enemy(roster[i % roster.len()], at);
        }
    }
    let yaw = sim.state.player.yaw;
    let kinds = [
        ProjectileKind::Seed,
        ProjectileKind::Arrow,
        ProjectileKind::Ember,
        ProjectileKind::IceShard,
        ProjectileKind::Wisp,
        ProjectileKind::Petal,
        ProjectileKind::Thorn,
    ];
    while sim.state.projectiles.len() < want_shots {
        let n = sim.state.projectiles.len();
        let dir = forward(yaw + rng.range(-0.8, 0.8)) + Vec3::Y * rng.range(-0.05, 0.3);
        let mut s = Projectile::new(
            kinds[n % kinds.len()],
            Side::Player,
            eye,
            dir.normalize() * rng.range(8.0, 18.0),
            Source::Passive,
        );
        s.damage = 0.0;
        s.ticks = ticks(3.0);
        if sim.spawn_projectile(s).is_none() {
            break;
        }
    }
    let fields = [
        FieldKind::SporeCloud,
        FieldKind::FlamePatch,
        FieldKind::FrostPatch,
        FieldKind::ThornRing,
        FieldKind::WildBloom,
        FieldKind::Vortex,
    ];
    while sim.state.fields.len() < want_fields {
        let at = ahead(sim, rng, yaw, 0.9, 6.0, 28.0);
        let n = sim.state.fields.len();
        let f = Field::new(
            fields[n % fields.len()],
            Side::Player,
            at,
            2.5,
            6.0,
            Source::Passive,
        );
        if sim.spawn_field(f).is_none() {
            break;
        }
    }
    while sim.state.pickups.len() < want_pickups {
        let at = ahead(sim, rng, yaw, 0.9, 7.0, 26.0);
        let before = sim.state.pickups.len();
        sim.dev_drop_pickup(PickupKind::Coins(1), at + Vec3::Y * 0.5);
        if sim.state.pickups.len() == before {
            break;
        }
    }
}

struct Times {
    cpu: Vec<f32>,
    gpu: Vec<f32>,
    draws: u32,
    instances: u32,
    triangles: u64,
}

fn run_scene(
    r: &mut Renderer,
    view: &wgpu::TextureView,
    a: &Args,
    region: usize,
    kind: Kind,
) -> Result<Times> {
    let level = pa_world::generate(RegionId::ALL[region], SEED);
    let mut s = Session::new(RunConfig::new(SEED, CharacterId::OrchardWitch), level, r);
    s.sim.state.director.enabled = false;
    s.cues.banner = None;
    let mut rng = Lcg(SEED);
    let vista = if kind == Kind::Vista {
        let yaw = s.sim.level().player_yaw.to_degrees();
        Some(camera(s.sim.level(), &format!("0,10,0,{yaw},-4"))?)
    } else {
        None
    };
    let (mut yaw, pitch) = (s.sim.state.player.yaw, 0.02);
    let mut t = Times {
        cpu: vec![],
        gpu: vec![],
        draws: 0,
        instances: 0,
        triangles: 0,
    };
    for i in 0..WARMUP + a.frames {
        let started = Instant::now();
        prepare(kind, &mut s.sim, i, &mut rng);
        if i == 0 {
            yaw = s.sim.state.player.yaw;
        }
        s.tick(
            &Input {
                yaw,
                pitch,
                ..Default::default()
            },
            &r.library,
        );
        let mut frame = s.frame(&r.library, yaw, pitch, 1.0, DT);
        if let Some(c) = vista {
            frame.camera = c;
        }
        let mut ui = UiBatch::default();
        {
            let mut pen = Pen::new(&mut ui, &r.gpu, &mut r.atlas, a.size, 1.0);
            hud::draw(&mut pen, &s, &frame, &KeyNames::default(), 1.0);
        }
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
        r.render(&scene, view, a.size);
        let cpu = started.elapsed().as_secs_f32() * 1000.0;
        r.gpu.device.poll(wgpu::PollType::wait_indefinitely())?;
        let waited = started.elapsed().as_secs_f32() * 1000.0 - cpu;
        if i >= WARMUP {
            let g = r.stats;
            // Timestamps lag a frame behind; without them the wait after submitting stands in.
            let gpu = if r.gpu.timestamps {
                g.gpu_shadow_ms + g.gpu_main_ms + g.gpu_post_ms
            } else {
                waited
            };
            t.cpu.push(cpu);
            t.gpu.push(gpu);
            (t.draws, t.instances, t.triangles) = (g.draws, g.instances, g.triangles);
        }
    }
    Ok(t)
}

fn percentile(sorted: &[f32], q: f32) -> f32 {
    sorted[((sorted.len() - 1) as f32 * q).round() as usize]
}

fn cells(v: &[f32]) -> String {
    let mut s = v.to_vec();
    s.sort_by(f32::total_cmp);
    let avg = s.iter().sum::<f32>() / s.len() as f32;
    format!(
        "{avg:>6.2} {:>6.2} {:>6.2} {:>6.2} {:>6.2}",
        percentile(&s, 0.5),
        percentile(&s, 0.95),
        percentile(&s, 0.99),
        s[s.len() - 1]
    )
}

/// `stress [name] [--frames N] [--size WxH] [--quality low|medium|high]`
pub fn run(assets: &Path, args: &[String]) -> Result<()> {
    let a = parse(args)?;
    let gpu = Gpu::new(pa_render::gpu::instance(), None)?;
    let info = gpu.adapter.get_info();
    let timed = gpu.timestamps;
    let quality = presets::apply(&Quality::default(), a.quality);
    let mut r = Renderer::new(gpu, assets, quality, wgpu::TextureFormat::Rgba8UnormSrgb)?;
    let target = canvas(&r, a.size);
    let view = target.create_view(&Default::default());
    let chosen: Vec<_> = SCENES
        .iter()
        .filter(|s| a.names.is_empty() || a.names.contains(&s.0))
        .collect();
    println!(
        "{} ({:?}), {}x{}, {} quality, {} frames after {WARMUP} warm-up, fixed step 1/60 s{}",
        info.name,
        info.backend,
        a.size.0,
        a.size.1,
        presets::NAMES[a.quality].to_lowercase(),
        a.frames,
        if timed {
            ""
        } else {
            "; no GPU timestamps, gpu is the wait after submit"
        }
    );
    println!(
        "{:<8} |{:^34}|{:^34}| {:>6} {:>9} {:>9}",
        "scene", "cpu ms", "gpu ms", "draws", "instances", "tris(k)"
    );
    println!(
        "{:<8} |{:>6} {:>6} {:>6} {:>6} {:>6} |{:>6} {:>6} {:>6} {:>6} {:>6} |",
        "", "avg", "p50", "p95", "p99", "worst", "avg", "p50", "p95", "p99", "worst"
    );
    for (name, region, kind) in chosen {
        let t = run_scene(&mut r, &view, &a, *region, *kind)?;
        println!(
            "{name:<8} | {} | {} | {:>6} {:>9} {:>9}",
            cells(&t.cpu),
            cells(&t.gpu),
            t.draws,
            t.instances,
            t.triangles / 1000
        );
    }
    Ok(())
}
