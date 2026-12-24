//! Owns GPU resources and records a frame.

use crate::cull::{Bounds, Frustum, ViewQuery, Visible};
use crate::pipelines::{DEPTH, HDR, Layouts, Pipelines};
use crate::ui::UiAtlas;
use crate::{BackdropDesc, Dynamic, Gpu, Quality, Scene, backdrop, textures};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use pa_asset::{Library, Vertex, material};
use pa_world::Level;
use rayon::prelude::*;
use std::path::Path;
use wgpu::util::DeviceExt;
use wgpu::*;

const CASCADES: usize = 4;
const CASCADE_FAR: [f32; CASCADES] = [13.0, 36.0, 96.0, 240.0];
const VIEW_STRIDE: u64 = 256;
const FIRST_PERSON: f32 = 1.0;
const RIM: f32 = 2.0;
const MAX_JOINTS: usize = 8192;
const MAX_PARTICLES: usize = 24_000;
const WORLD_DEPTH: f32 = 0.9;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FrameUniform {
    view_proj: Mat4,
    fp_view_proj: Mat4,
    inv_view_proj: Mat4,
    cascades: [Mat4; CASCADES],
    cascade_far: Vec4,
    eye: Vec4,
    sun_dir: Vec4,
    sun_color: Vec4,
    sky_zenith: Vec4,
    sky_horizon: Vec4,
    ambient_sky: Vec4,
    ambient_ground: Vec4,
    fog: Vec4,
    fog_params: Vec4,
    ground: Vec4,
    wind: Vec4,
    resolution: Vec4,
    ink: Vec4,
    grade: Vec4,
    layers: [Vec4; 8],
    layer_tint: [Vec4; 8],
    lights: [Vec4; 32],
    counts: Vec4,
    clouds: [Vec4; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    rows: [Vec4; 3],
    tint: Vec4,
    extra: Vec4,
}

impl Instance {
    fn new(m: Mat4, tint: Vec3, dissolve: f32, joint: f32, seed: f32, flash: f32, flags: f32) -> Self {
        Instance { rows: [m.row(0), m.row(1), m.row(2)], tint: tint.extend(dissolve), extra: Vec4::new(joint, seed, flash, flags) }
    }
}

struct MeshRange {
    base_vertex: i32,
    first_index: u32,
}

struct Targets {
    size: (u32, u32),
    msaa: Option<[TextureView; 2]>,
    hdr: TextureView,
    aux: TextureView,
    depth: TextureView,
    ao: TextureView,
    bloom: Vec<TextureView>,
    post: BindGroup,
    ao_group: BindGroup,
    bright_group: BindGroup,
    down_groups: Vec<BindGroup>,
}

struct GroundChunk {
    indices: std::ops::Range<u32>,
    center: Vec3,
    radius: f32,
}

struct World {
    ground_vb: Buffer,
    ground_ib: Buffer,
    chunks: Vec<GroundChunk>,
    water: Option<(Buffer, u32)>,
    backdrop: (Buffer, Buffer, u32),
    frame_group: BindGroup,
    ground: Vec4,
}

/// Timings are in milliseconds and lag two frames behind.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub draws: u32,
    pub triangles: u64,
    pub instances: u32,
    pub particles: u32,
    pub cull_ms: f32,
    pub record_ms: f32,
    pub gpu_shadow_ms: f32,
    pub gpu_main_ms: f32,
    pub gpu_post_ms: f32,
}

struct Timer {
    set: QuerySet,
    resolve: Buffer,
    slots: Vec<(Buffer, std::sync::Arc<std::sync::atomic::AtomicU8>)>,
    next: usize,
    period: f32,
}

pub struct Renderer {
    pub gpu: Gpu,
    pub library: Library,
    pub atlas: UiAtlas,
    pub stats: FrameStats,
    quality: Quality,
    output: TextureFormat,
    layouts: Layouts,
    pipelines: Pipelines,
    frame_buf: Buffer,
    view_buf: Buffer,
    view_group: BindGroup,
    instance_buf: Buffer,
    joint_buf: Buffer,
    material_buf: Buffer,
    particle_buf: Buffer,
    ui_uniform: Buffer,
    ui_buf: Buffer,
    ui_group: BindGroup,
    map_view: TextureView,
    vertex_buf: Buffer,
    index_buf: Buffer,
    ranges: Vec<MeshRange>,
    lod_counts: Vec<usize>,
    detail: TextureView,
    cutout: TextureView,
    clouds: TextureView,
    sampler: Sampler,
    clamp: Sampler,
    shadow_view: TextureView,
    shadow_layers: Vec<TextureView>,
    shadow_group: BindGroup,
    shadow_size: u32,
    visible_bufs: Vec<Buffer>,
    visible: Vec<Visible>,
    static_bounds: Vec<Bounds>,
    static_instances: Vec<Instance>,
    world: Option<World>,
    targets: Option<Targets>,
    timer: Option<Timer>,
}

fn dynamic_buffer(d: &Device, label: &str, size: u64, usage: BufferUsages) -> Buffer {
    d.create_buffer(&BufferDescriptor { label: Some(label), size: size.max(16), usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false })
}

fn bind(d: &Device, layout: &BindGroupLayout, items: &[BindingResource<'_>]) -> BindGroup {
    let entries: Vec<_> = items.iter().enumerate().map(|(i, r)| BindGroupEntry { binding: i as u32, resource: r.clone() }).collect();
    d.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries })
}

fn shadow_maps(d: &Device, layout: &BindGroupLayout, size: u32) -> (TextureView, Vec<TextureView>, BindGroup) {
    let tex = d.create_texture(&TextureDescriptor {
        label: Some("shadow"),
        size: Extent3d { width: size, height: size, depth_or_array_layers: CASCADES as u32 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: DEPTH,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let all = tex.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() });
    let layers = (0..CASCADES as u32)
        .map(|i| tex.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2), base_array_layer: i, array_layer_count: Some(1), ..Default::default() }))
        .collect();
    let cmp = d.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, compare: Some(CompareFunction::LessEqual), ..Default::default() });
    let group = bind(d, layout, &[BindingResource::TextureView(&all), BindingResource::Sampler(&cmp)]);
    (all, layers, group)
}

fn shadow_size(q: &Quality) -> u32 {
    if q.shadows >= 2 { 2048 } else { 1024 }
}

impl Renderer {
    pub fn new(gpu: Gpu, assets: &Path, quality: Quality, output: TextureFormat) -> Result<Self> {
        let library = Library::load_dir(&assets.join("models"))?;
        let d = &gpu.device;
        let tex = assets.join("textures");
        let detail = textures::upload(&gpu, "detail", &textures::load(&tex.join("detail"), quality.texture_half, false)?);
        let cutout = textures::upload(&gpu, "cutout", &textures::load(&tex.join("cutout"), quality.texture_half, true)?);
        let clouds = textures::upload(&gpu, "clouds", &textures::load(&tex.join("cloud"), false, false)?);
        let atlas = UiAtlas::load(&gpu, assets)?;
        let (mut vertices, mut indices): (Vec<Vertex>, Vec<u32>) = (vec![], vec![]);
        let mut ranges = Vec::new();
        for m in &library.meshes {
            ranges.push(MeshRange { base_vertex: vertices.len() as i32, first_index: indices.len() as u32 });
            vertices.extend_from_slice(&m.vertices);
            indices.extend_from_slice(&m.indices);
        }
        log::info!("{} meshes, {} vertices, {} triangles in all levels", ranges.len(), vertices.len(), indices.len() / 3);
        let init = |label, contents: &[u8], usage| d.create_buffer_init(&util::BufferInitDescriptor { label: Some(label), contents, usage });
        let mats: Vec<[f32; 8]> = material::MATERIALS
            .iter()
            .map(|m| [m.layer as f32, m.scale, m.relief, m.shading as f32, m.emissive, m.wind, m.ink, f32::from(m.class == material::Class::Cutout)])
            .collect();
        let layouts = Layouts::new(d);
        let samples = if quality.msaa >= 4 { 4 } else { 1 };
        let pipelines = Pipelines::new(&gpu, &layouts, samples, output);
        let aniso = |mode, a| {
            d.create_sampler(&SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                anisotropy_clamp: a,
                ..Default::default()
            })
        };
        let sampler = aniso(AddressMode::Repeat, 8);
        let clamp = aniso(AddressMode::ClampToEdge, 1);
        let (shadow_view, shadow_layers, shadow_group) = shadow_maps(d, &layouts.shadow, shadow_size(&quality));
        let view_buf = dynamic_buffer(d, "views", VIEW_STRIDE * CASCADES as u64, BufferUsages::UNIFORM);
        let view_group = bind(d, &layouts.view, &[BindingResource::Buffer(BufferBinding { buffer: &view_buf, offset: 0, size: std::num::NonZeroU64::new(80) })]);
        let ui_uniform = dynamic_buffer(d, "ui uniform", 16, BufferUsages::UNIFORM);
        let blank = textures::simple(&gpu, "map", TextureFormat::Rgba8Unorm, 1, 1, 4, &[0; 4]);
        let map_view = blank.create_view(&Default::default());
        let ui_group = Self::make_ui_group(d, &layouts, &ui_uniform, &atlas, &clamp, &map_view);
        let timer = gpu.timestamps.then(|| Timer {
            set: d.create_query_set(&QuerySetDescriptor { label: None, ty: QueryType::Timestamp, count: 6 }),
            resolve: d.create_buffer(&BufferDescriptor { label: None, size: 256, usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, mapped_at_creation: false }),
            slots: (0..4)
                .map(|_| (d.create_buffer(&BufferDescriptor { label: None, size: 48, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false }), Default::default()))
                .collect(),
            next: 0,
            period: gpu.queue.get_timestamp_period(),
        });
        Ok(Renderer {
            frame_buf: dynamic_buffer(d, "frame", size_of::<FrameUniform>() as u64, BufferUsages::UNIFORM),
            instance_buf: dynamic_buffer(d, "instances", 80 * 4096, BufferUsages::STORAGE),
            joint_buf: dynamic_buffer(d, "joints", 64 * MAX_JOINTS as u64, BufferUsages::STORAGE),
            material_buf: init("materials", bytemuck::cast_slice(&mats), BufferUsages::STORAGE),
            particle_buf: dynamic_buffer(d, "particles", 64 * MAX_PARTICLES as u64, BufferUsages::VERTEX),
            ui_buf: dynamic_buffer(d, "ui", 64 * 8192, BufferUsages::VERTEX),
            vertex_buf: init("vertices", bytemuck::cast_slice(&vertices), BufferUsages::VERTEX),
            index_buf: init("indices", bytemuck::cast_slice(&indices), BufferUsages::INDEX),
            lod_counts: library.meshes.iter().map(|m| m.lods.len()).collect(),
            visible_bufs: (0..=CASCADES).map(|_| dynamic_buffer(d, "visible", 4 * 8192, BufferUsages::VERTEX)).collect(),
            visible: (0..=CASCADES).map(|_| Visible::default()).collect(),
            shadow_size: shadow_size(&quality),
            static_bounds: vec![],
            static_instances: vec![],
            world: None,
            targets: None,
            stats: FrameStats::default(),
            library, atlas, quality, output, layouts, pipelines, view_buf, view_group, ui_uniform, ui_group, map_view, ranges, detail, cutout, clouds, sampler, clamp,
            shadow_view, shadow_layers, shadow_group, timer, gpu,
        })
    }

    fn make_ui_group(d: &Device, l: &Layouts, u: &Buffer, atlas: &UiAtlas, s: &Sampler, map: &TextureView) -> BindGroup {
        bind(d, &l.ui, &[u.as_entire_binding(), BindingResource::TextureView(&atlas.image_view), BindingResource::TextureView(&atlas.glyph_view), BindingResource::Sampler(s), BindingResource::TextureView(map)])
    }

    /// Replace the map picture used by `UiBatch::map`.
    pub fn set_map(&mut self, w: u32, h: u32, rgba: &[u8]) {
        let t = textures::simple(&self.gpu, "map", TextureFormat::Rgba8Unorm, w, h, 4, rgba);
        self.map_view = t.create_view(&Default::default());
        self.ui_group = Self::make_ui_group(&self.gpu.device, &self.layouts, &self.ui_uniform, &self.atlas, &self.clamp, &self.map_view);
    }

    pub fn quality(&self) -> &Quality {
        &self.quality
    }

    /// Texture resolution changes apply on restart; everything else immediately.
    pub fn set_quality(&mut self, q: Quality) {
        if q.msaa != self.quality.msaa {
            self.pipelines = Pipelines::new(&self.gpu, &self.layouts, if q.msaa >= 4 { 4 } else { 1 }, self.output);
            self.targets = None;
        }
        if shadow_size(&q) != self.shadow_size {
            self.shadow_size = shadow_size(&q);
            (self.shadow_view, self.shadow_layers, self.shadow_group) = shadow_maps(&self.gpu.device, &self.layouts.shadow, self.shadow_size);
        }
        self.quality = q;
    }

    /// Upload a region: terrain, water, placements and horizon.
    pub fn load_level(&mut self, level: &Level, horizon: &BackdropDesc) {
        let d = &self.gpu.device;
        let g = &level.ground;
        let mut verts: Vec<([f32; 3], [i8; 4])> = Vec::with_capacity(g.heights.len());
        for iz in 0..g.depth {
            for ix in 0..g.width {
                let p = g.position(ix, iz);
                let n = g.normal(p.x, p.y);
                verts.push(([p.x, g.heights[g.index(ix, iz)], p.y], [(n.x * 127.0) as i8, (n.y * 127.0) as i8, (n.z * 127.0) as i8, 0]));
            }
        }
        const CHUNK: u32 = 32;
        let (mut idx, mut chunks) = (Vec::<u32>::new(), vec![]);
        for cz in (0..g.depth - 1).step_by(CHUNK as usize) {
            for cx in (0..g.width - 1).step_by(CHUNK as usize) {
                let start = idx.len() as u32;
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for iz in cz..(cz + CHUNK).min(g.depth - 1) {
                    for ix in cx..(cx + CHUNK).min(g.width - 1) {
                        let q = g.index(ix, iz) as u32;
                        // Diagonal (0,0)-(1,1), the same split `Heightfield::height` interpolates over.
                        idx.extend_from_slice(&[q, q + g.width + 1, q + 1, q, q + g.width, q + g.width + 1]);
                        for v in [q, q + g.width + 1] {
                            lo = lo.min(verts[v as usize].0.into());
                            hi = hi.max(verts[v as usize].0.into());
                        }
                    }
                }
                chunks.push(GroundChunk { indices: start..idx.len() as u32, center: (lo + hi) * 0.5, radius: (hi - lo).length() * 0.5 + 0.5 });
            }
        }
        let bytes: Vec<u8> = verts.iter().flat_map(|(p, n)| bytemuck::bytes_of(p).iter().chain(bytemuck::bytes_of(n)).copied().collect::<Vec<_>>()).collect();
        let init = |contents: &[u8], usage| d.create_buffer_init(&util::BufferInitDescriptor { label: None, contents, usage });
        let mut water: Vec<[f32; 5]> = vec![];
        for w in &level.water {
            let c = |x: f32, z: f32| [x, w.level, z, w.flow.x, w.flow.y];
            let (a, b) = (w.min, w.max);
            water.extend([c(a.x, a.y), c(a.x, b.y), c(b.x, a.y), c(b.x, a.y), c(a.x, b.y), c(b.x, b.y)]);
        }
        let (bv, bi) = backdrop::build(horizon);
        let tex = |fmt, texel, data: &[u8]| textures::simple(&self.gpu, "ground", fmt, g.width, g.depth, texel, data).create_view(&Default::default());
        let height = tex(TextureFormat::R32Float, 4, bytemuck::cast_slice(&g.heights));
        let half = |o: usize| g.splat.iter().flat_map(|s| s[o..o + 4].to_vec()).collect::<Vec<u8>>();
        let (sa, sb) = (tex(TextureFormat::Rgba8Unorm, 4, &half(0)), tex(TextureFormat::Rgba8Unorm, 4, &half(4)));
        self.static_instances.clear();
        self.static_bounds.clear();
        let mut missing = std::collections::BTreeSet::new();
        for (i, p) in level.placements.iter().enumerate() {
            let Some(mesh) = self.library.find(&p.asset) else {
                missing.insert(p.asset.clone());
                continue;
            };
            let m = Mat4::from_scale_rotation_translation(p.scale, p.rotation, p.position);
            let seed = (i as u32).wrapping_mul(0x9E37_79B9) as f32 / u32::MAX as f32;
            self.static_instances.push(Instance::new(m, p.tint, 0.0, -1.0, seed, 0.0, 0.0));
            let mesh_ref = &self.library.meshes[mesh];
            self.static_bounds.push(Bounds {
                center: m.transform_point3(mesh_ref.center),
                radius: mesh_ref.radius * p.scale.max_element(),
                mesh: mesh as u32,
                thin: if p.dressing { seed.max(1e-3) } else { 0.0 },
                first_person: false,
                shadow: !p.dressing || mesh_ref.radius > 0.7,
            });
        }
        if !missing.is_empty() {
            log::warn!("no model for: {missing:?}");
        }
        let need = (self.static_instances.len() + 4096) as u64 * 80;
        if self.instance_buf.size() < need {
            self.instance_buf = dynamic_buffer(d, "instances", need, BufferUsages::STORAGE);
        }
        self.gpu.queue.write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&self.static_instances));
        let v = BindingResource::TextureView;
        let frame_group = bind(d, &self.layouts.frame, &[
            self.frame_buf.as_entire_binding(), self.instance_buf.as_entire_binding(), self.joint_buf.as_entire_binding(), self.material_buf.as_entire_binding(),
            BindingResource::Sampler(&self.sampler), v(&self.detail), v(&self.cutout), v(&self.clouds), BindingResource::Sampler(&self.clamp), v(&height), v(&sa), v(&sb),
        ]);
        self.world = Some(World {
            ground_vb: init(&bytes, BufferUsages::VERTEX),
            ground_ib: init(bytemuck::cast_slice(&idx), BufferUsages::INDEX),
            chunks,
            water: (!water.is_empty()).then(|| (init(bytemuck::cast_slice(&water), BufferUsages::VERTEX), water.len() as u32)),
            backdrop: (init(bytemuck::cast_slice(&bv), BufferUsages::VERTEX), init(bytemuck::cast_slice(&bi), BufferUsages::INDEX), bi.len() as u32),
            frame_group,
            ground: Vec4::new(g.origin.x, g.origin.y, g.size().x, g.size().y),
        });
    }

    fn make_targets(&self, w: u32, h: u32) -> Targets {
        let d = &self.gpu.device;
        let samples = if self.quality.msaa >= 4 { 4 } else { 1 };
        let make = |label, w: u32, h: u32, format, sample_count, usage| {
            d.create_texture(&TextureDescriptor {
                label: Some(label),
                size: Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let read = TextureUsages::TEXTURE_BINDING;
        let none = TextureUsages::empty();
        let hdr = make("hdr", w, h, HDR, 1, read);
        let aux = make("aux", w, h, HDR, 1, read);
        let ao = make("ao", w / 2, h / 2, TextureFormat::R8Unorm, 1, read);
        let bloom: Vec<_> = (0..5).map(|i| make("bloom", w >> (i + 2), h >> (i + 2), HDR, 1, read)).collect();
        let group = |a: &TextureView, ao: &TextureView, b: &TextureView| {
            let v = BindingResource::TextureView;
            bind(d, &self.layouts.post, &[v(a), v(&aux), v(ao), v(b), BindingResource::Sampler(&self.clamp)])
        };
        Targets {
            size: (w, h),
            msaa: (samples > 1).then(|| [make("hdr ms", w, h, HDR, samples, none), make("aux ms", w, h, HDR, samples, none)]),
            depth: make("depth", w, h, DEPTH, samples, none),
            post: group(&hdr, &ao, &bloom[3]),
            ao_group: group(&hdr, &bloom[0], &bloom[0]),
            bright_group: group(&hdr, &ao, &bloom[4]),
            down_groups: bloom.windows(2).map(|b| group(&b[0], &ao, &ao)).collect(),
            hdr, aux, ao, bloom,
        }
    }

    fn cascades(&self, scene: &Scene<'_>, aspect: f32) -> [(Mat4, Frustum); CASCADES] {
        let sun = scene.environment.sun_dir.normalize();
        let cam = scene.camera.transform();
        let ty = (scene.camera.fov * 0.5).tan();
        let tx = ty * aspect;
        std::array::from_fn(|i| {
            let near = if i == 0 { 0.1 } else { CASCADE_FAR[i - 1] * 0.92 };
            let far = CASCADE_FAR[i];
            // Bounding sphere of the slice, so the map size is constant under rotation and texel snapping holds.
            let k2 = tx * tx + ty * ty;
            let z = (0.5 * (near + far) * (1.0 + k2)).min(far);
            let r = ((far - z).powi(2) + far * far * k2).sqrt().ceil();
            let c = cam.transform_point3(Vec3::new(0.0, 0.0, -z));
            let light = glam::camera::rh::view::look_to_mat4(Vec3::ZERO, -sun, Vec3::Y);
            let mut lc = light.transform_point3(c);
            let texel = 2.0 * r / self.shadow_size as f32;
            lc.x = (lc.x / texel).floor() * texel;
            lc.y = (lc.y / texel).floor() * texel;
            let back = 160.0;
            let proj = glam::camera::rh::proj::directx::orthographic(lc.x - r, lc.x + r, lc.y - r, lc.y + r, -lc.z - r - back, -lc.z + r + 40.0);
            let m = proj * light;
            (m, Frustum::new(m, false))
        })
    }

    /// Record and submit one frame into `out`.
    /// What the last frame's main view drew: model, detail level, copies and triangles.
    pub fn cost(&self) -> impl Iterator<Item = (&str, usize, usize, usize)> {
        self.visible[0].ranges.iter().enumerate().filter(|(_, r)| !r.is_empty()).map(|(b, r)| {
            let m = &self.library.meshes[b / 4];
            let l = &m.lods[b % 4];
            (m.name.as_str(), b % 4, r.len(), (l.solid.len() + l.cutout.len()) / 3 * r.len())
        })
    }

    pub fn render(&mut self, scene: &Scene<'_>, out: &TextureView, out_size: (u32, u32)) {
        let started = web_time::Instant::now();
        let scale = self.quality.render_scale.clamp(0.4, 1.0);
        let size = (((out_size.0 as f32 * scale) as u32).max(8), ((out_size.1 as f32 * scale) as u32).max(8));
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            self.targets = Some(self.make_targets(size.0, size.1));
        }
        self.read_timer();
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        if self.world.is_some() {
            self.record_world(scene, &mut enc, out, size, started);
        } else {
            enc.begin_render_pass(&RenderPassDescriptor { color_attachments: &[Some(attach(out, None, LoadOp::Clear(Color::BLACK)))], ..Default::default() });
        }
        self.record_ui(scene, &mut enc, out, out_size);
        self.gpu.queue.submit([enc.finish()]);
        self.arm_timer();
        self.stats.record_ms = started.elapsed().as_secs_f32() * 1000.0 - self.stats.cull_ms;
    }

    fn record_world(&mut self, scene: &Scene<'_>, enc: &mut CommandEncoder, out: &TextureView, size: (u32, u32), started: web_time::Instant) {
        let q = self.quality.clone();
        let aspect = size.0 as f32 / size.1 as f32;
        let view = scene.camera.view();
        let proj = |fov, near| glam::camera::rh::proj::directx::perspective_infinite_reverse(fov, aspect, near);
        let view_proj = proj(scene.camera.fov, 0.12) * view;
        let fp_view_proj = proj(scene.camera.fp_fov, 0.02) * view;
        let cascades = self.cascades(scene, aspect);

        let mut bounds = std::mem::take(&mut self.static_bounds);
        let fixed = bounds.len();
        let (mut extra, mut palette) = (Vec::with_capacity(scene.dynamics.len()), Vec::<Mat4>::new());
        for d in scene.dynamics.iter().take(4096) {
            let mesh = &self.library.meshes[d.mesh];
            let joint = if d.joints.is_empty() || palette.len() + d.joints.len() > MAX_JOINTS {
                -1.0
            } else {
                palette.extend_from_slice(&d.joints);
                (palette.len() - d.joints.len()) as f32
            };
            let Dynamic { transform, tint, dissolve, flash, first_person, rim, .. } = *d;
            extra.push(Instance::new(transform, tint, dissolve, joint, 0.0, flash, if first_person { FIRST_PERSON } else { 0.0 } + if rim { RIM } else { 0.0 }));
            let grow = if d.joints.is_empty() { 1.0 } else { 1.5 };
            let s = transform.x_axis.truncate().length().max(transform.y_axis.truncate().length());
            bounds.push(Bounds { center: transform.transform_point3(mesh.center), radius: mesh.radius * s * grow, mesh: d.mesh as u32, thin: 0.0, first_person, shadow: d.shadow && !first_person });
        }
        let queue = &self.gpu.queue;
        queue.write_buffer(&self.instance_buf, fixed as u64 * 80, bytemuck::cast_slice(&extra));
        if !palette.is_empty() {
            queue.write_buffer(&self.joint_buf, 0, bytemuck::cast_slice(&palette));
        }
        let shadow_views = if q.shadows == 0 { 0 } else { CASCADES };
        let eye = scene.camera.eye;
        let counts = &self.lod_counts;
        self.visible.par_iter_mut().take(1 + shadow_views).enumerate().for_each(|(i, v)| {
            let query = if i == 0 {
                ViewQuery { frustum: Frustum::new(view_proj, true), eye, reach: q.draw_distance, vegetation: q.vegetation, shadow: false, min_lod: 0 }
            } else {
                let f = Frustum::new(cascades[i - 1].0, false);
                ViewQuery { frustum: f, eye, reach: q.draw_distance, vegetation: q.vegetation, shadow: true, min_lod: [1, 1, 2, 3][i - 1] }
            };
            v.select(&query, &bounds, counts);
        });
        bounds.truncate(fixed);
        self.static_bounds = bounds;
        for i in 0..=shadow_views {
            let ids = &self.visible[i].ids;
            let need = ids.len() as u64 * 4;
            if self.visible_bufs[i].size() < need {
                self.visible_bufs[i] = dynamic_buffer(&self.gpu.device, "visible", need * 3 / 2, BufferUsages::VERTEX);
            }
            queue.write_buffer(&self.visible_bufs[i], 0, bytemuck::cast_slice(ids));
        }
        self.stats = FrameStats { cull_ms: started.elapsed().as_secs_f32() * 1000.0, instances: self.visible[0].ids.len() as u32, gpu_shadow_ms: self.stats.gpu_shadow_ms, gpu_main_ms: self.stats.gpu_main_ms, gpu_post_ms: self.stats.gpu_post_ms, ..Default::default() };

        let world = self.world.as_ref().expect("checked by caller");
        self.write_frame(scene, size, view_proj, fp_view_proj, &cascades, world.ground);
        for (i, c) in cascades.iter().enumerate() {
            queue.write_buffer(&self.view_buf, i as u64 * VIEW_STRIDE, bytemuck::bytes_of(&c.0));
        }
        let parts = &scene.particles[..scene.particles.len().min(MAX_PARTICLES)];
        queue.write_buffer(&self.particle_buf, 0, bytemuck::cast_slice(parts));

        let (mut draws, mut tris) = (0u32, 0u64);
        let mut draw_meshes = |pass: &mut RenderPass<'_>, view: usize, cutout: bool| {
            pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
            pass.set_vertex_buffer(1, self.visible_bufs[view].slice(..));
            pass.set_index_buffer(self.index_buf.slice(..), IndexFormat::Uint32);
            for (b, r) in self.visible[view].ranges.iter().enumerate() {
                let Some(lod) = self.library.meshes[b / 4].lods.get(b % 4).filter(|_| !r.is_empty()) else { continue };
                let part = if cutout { &lod.cutout } else { &lod.solid };
                if part.is_empty() {
                    continue;
                }
                let m = &self.ranges[b / 4];
                pass.draw_indexed(m.first_index + part.start..m.first_index + part.end, m.base_vertex, r.clone());
                draws += 1;
                tris += (part.len() / 3 * r.len()) as u64;
            }
        };
        let stamp = |a: Option<u32>, b: Option<u32>| self.timer.as_ref().map(|t| RenderPassTimestampWrites { query_set: &t.set, beginning_of_pass_write_index: a, end_of_pass_write_index: b });
        let p = &self.pipelines;
        for i in 0..shadow_views {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(depth(&self.shadow_layers[i], 1.0)),
                timestamp_writes: if i == 0 { stamp(Some(0), None) } else if i == CASCADES - 1 { stamp(None, Some(1)) } else { None },
                ..Default::default()
            });
            pass.set_bind_group(0, &world.frame_group, &[]);
            pass.set_bind_group(1, &self.view_group, &[i as u32 * VIEW_STRIDE as u32]);
            pass.set_pipeline(&p.shadow_solid);
            draw_meshes(&mut pass, i + 1, false);
            pass.set_pipeline(&p.shadow_cutout);
            draw_meshes(&mut pass, i + 1, true);
            pass.set_pipeline(&p.shadow_terrain);
            pass.set_vertex_buffer(0, world.ground_vb.slice(..));
            pass.set_index_buffer(world.ground_ib.slice(..), IndexFormat::Uint32);
            for c in world.chunks.iter().filter(|c| cascades[i].1.sees(c.center, c.radius)) {
                pass.draw_indexed(c.indices.clone(), 0, 0..1);
            }
        }
        let t = self.targets.as_ref().expect("made in render");
        {
            let clear = LoadOp::Clear(Color::BLACK);
            let colors = match &t.msaa {
                Some([a, b]) => [Some(attach(a, Some(&t.hdr), clear)), Some(attach(b, Some(&t.aux), clear))],
                None => [Some(attach(&t.hdr, None, clear)), Some(attach(&t.aux, None, clear))],
            };
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &colors,
                depth_stencil_attachment: Some(depth(&t.depth, 0.0)),
                timestamp_writes: stamp(Some(2), Some(3)),
                ..Default::default()
            });
            pass.set_bind_group(0, &world.frame_group, &[]);
            pass.set_bind_group(1, &self.view_group, &[0]);
            pass.set_bind_group(2, &self.shadow_group, &[]);
            let (w, h) = (size.0 as f32, size.1 as f32);
            // First-person models own the nearest slice of depth, so they never sink into walls.
            let fp: Vec<(u32, usize)> = scene.dynamics.iter().enumerate().filter(|(_, d)| d.first_person).map(|(i, d)| ((fixed + i) as u32, d.mesh)).collect();
            if !fp.is_empty() {
                let ids: Vec<u32> = fp.iter().map(|f| f.0).collect();
                let vb = self.gpu.device.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&ids), usage: BufferUsages::VERTEX });
                pass.set_viewport(0.0, 0.0, w, h, WORLD_DEPTH, 1.0);
                pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
                pass.set_vertex_buffer(1, vb.slice(..));
                pass.set_index_buffer(self.index_buf.slice(..), IndexFormat::Uint32);
                for cut in [false, true] {
                    pass.set_pipeline(if cut { &p.cutout } else { &p.solid });
                    for (k, (_, mesh)) in fp.iter().enumerate() {
                        let lod = &self.library.meshes[*mesh].lods[0];
                        let part = if cut { &lod.cutout } else { &lod.solid };
                        let m = &self.ranges[*mesh];
                        pass.draw_indexed(m.first_index + part.start..m.first_index + part.end, m.base_vertex, k as u32..k as u32 + 1);
                    }
                }
            }
            pass.set_viewport(0.0, 0.0, w, h, 0.0, WORLD_DEPTH);
            pass.set_pipeline(&p.solid);
            draw_meshes(&mut pass, 0, false);
            pass.set_pipeline(&p.cutout);
            draw_meshes(&mut pass, 0, true);
            pass.set_pipeline(&p.terrain);
            pass.set_vertex_buffer(0, world.ground_vb.slice(..));
            pass.set_index_buffer(world.ground_ib.slice(..), IndexFormat::Uint32);
            let f = Frustum::new(view_proj, true);
            for c in world.chunks.iter().filter(|c| f.sees(c.center, c.radius)) {
                pass.draw_indexed(c.indices.clone(), 0, 0..1);
                draws += 1;
                tris += c.indices.len() as u64 / 3;
            }
            pass.set_pipeline(&p.backdrop);
            pass.set_vertex_buffer(0, world.backdrop.0.slice(..));
            pass.set_index_buffer(world.backdrop.1.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..world.backdrop.2, 0, 0..1);
            pass.set_pipeline(&p.sky);
            pass.draw(0..3, 0..1);
            if let Some((vb, n)) = &world.water {
                pass.set_pipeline(&p.water);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.draw(0..*n, 0..1);
            }
            if !parts.is_empty() {
                pass.set_pipeline(&p.particles);
                pass.set_vertex_buffer(0, self.particle_buf.slice(..));
                pass.draw(0..6, 0..parts.len() as u32);
            }
        }
        let full = |enc: &mut CommandEncoder, target: &TextureView, pipe: &RenderPipeline, group: &BindGroup, clear: f64, run: bool, ts| {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("post"),
                color_attachments: &[Some(attach(target, None, LoadOp::Clear(Color { r: clear, g: clear, b: clear, a: 1.0 })))],
                timestamp_writes: ts,
                ..Default::default()
            });
            if run {
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, &world.frame_group, &[]);
                pass.set_bind_group(1, group, &[]);
                pass.draw(0..3, 0..1);
            }
        };
        full(enc, &t.ao, &p.ao, &t.ao_group, 1.0, q.ambient_occlusion, stamp(Some(4), None));
        full(enc, &t.bloom[0], &p.bright, &t.bright_group, 0.0, q.bloom, None);
        for (i, g) in t.down_groups.iter().enumerate().take(3) {
            full(enc, &t.bloom[i + 1], &p.down, g, 0.0, q.bloom, None);
        }
        full(enc, out, &p.compose, &t.post, 0.0, true, stamp(None, Some(5)));
        self.stats.draws = draws;
        self.stats.triangles = tris;
        self.stats.particles = parts.len() as u32;
    }

    fn write_frame(&self, scene: &Scene<'_>, size: (u32, u32), view_proj: Mat4, fp_view_proj: Mat4, cascades: &[(Mat4, Frustum); CASCADES], ground: Vec4) {
        let e = scene.environment;
        let mut lights = [Vec4::ZERO; 32];
        let mut order: Vec<_> = scene.lights.iter().collect();
        order.sort_by(|a, b| a.position.distance_squared(scene.camera.eye).total_cmp(&b.position.distance_squared(scene.camera.eye)));
        for (i, l) in order.iter().take(16).enumerate() {
            lights[i * 2] = l.position.extend(l.radius);
            lights[i * 2 + 1] = l.color.extend(0.0);
        }
        let mut clouds = [Vec4::ZERO; 16];
        for (o, c) in clouds.iter_mut().zip(&e.clouds) {
            *o = Vec4::from(*c);
        }
        let wind = e.wind.normalize_or(Vec2::X);
        let u = FrameUniform {
            view_proj,
            fp_view_proj,
            inv_view_proj: view_proj.inverse(),
            cascades: std::array::from_fn(|i| cascades[i].0),
            cascade_far: Vec4::from(CASCADE_FAR),
            eye: scene.camera.eye.extend(scene.time),
            sun_dir: e.sun_dir.normalize().extend(e.cloud_amount),
            sun_color: e.sun_color.extend(0.0),
            sky_zenith: e.sky_zenith.extend(0.0),
            sky_horizon: e.sky_horizon.extend(0.0),
            ambient_sky: e.ambient_sky.extend(0.0),
            ambient_ground: e.ambient_ground.extend(0.0),
            fog: e.fog_color.extend(e.fog_density),
            fog_params: Vec4::new(e.fog_falloff, e.fog_base, e.fog_start, e.sun_glow),
            ground,
            wind: Vec4::new(wind.x, wind.y, e.wind_strength, 0.0),
            resolution: Vec4::new(size.0 as f32, size.1 as f32, 1.0 / size.0 as f32, 1.0 / size.1 as f32),
            ink: Vec4::new(self.quality.ink, 1.0, 46.0, 0.022),
            grade: Vec4::new(e.saturation, e.contrast, e.warmth, e.vignette),
            layers: std::array::from_fn(|i| Vec4::new(e.layers[i].0 as f32, e.layers[i].1, 0.0, 0.0)),
            layer_tint: std::array::from_fn(|i| e.layers[i].2.extend(0.0)),
            lights,
            counts: Vec4::new(scene.lights.len().min(16) as f32, e.clouds.len().min(16) as f32, self.quality.shadows as f32, scene.hurt),
            clouds,
        };
        self.gpu.queue.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&u));
    }

    fn record_ui(&mut self, scene: &Scene<'_>, enc: &mut CommandEncoder, out: &TextureView, size: (u32, u32)) {
        let quads = &scene.ui.quads;
        if quads.is_empty() {
            return;
        }
        let need = quads.len() as u64 * 64;
        if self.ui_buf.size() < need {
            self.ui_buf = dynamic_buffer(&self.gpu.device, "ui", need * 2, BufferUsages::VERTEX);
        }
        self.gpu.queue.write_buffer(&self.ui_buf, 0, bytemuck::cast_slice(quads));
        self.gpu.queue.write_buffer(&self.ui_uniform, 0, bytemuck::cast_slice(&[size.0 as f32, size.1 as f32, 0.0, 0.0]));
        let mut pass = enc.begin_render_pass(&RenderPassDescriptor { label: Some("ui"), color_attachments: &[Some(attach(out, None, LoadOp::Load))], ..Default::default() });
        pass.set_pipeline(&self.pipelines.ui);
        pass.set_bind_group(0, &self.ui_group, &[]);
        pass.set_vertex_buffer(0, self.ui_buf.slice(..));
        pass.draw(0..4, 0..quads.len() as u32);
    }

    fn arm_timer(&mut self) {
        use std::sync::atomic::Ordering::*;
        let Some(t) = &mut self.timer else { return };
        if self.world.is_none() || self.quality.shadows == 0 {
            return;
        }
        let (buf, state) = &t.slots[t.next];
        if state.load(Acquire) != 0 {
            return;
        }
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        enc.resolve_query_set(&t.set, 0..6, &t.resolve, 0);
        enc.copy_buffer_to_buffer(&t.resolve, 0, buf, 0, 48);
        self.gpu.queue.submit([enc.finish()]);
        state.store(1, Release);
        let s = state.clone();
        buf.slice(..).map_async(MapMode::Read, move |r| s.store(if r.is_ok() { 2 } else { 0 }, Release));
        t.next = (t.next + 1) % t.slots.len();
    }

    fn read_timer(&mut self) {
        use std::sync::atomic::Ordering::*;
        let Some(t) = &self.timer else { return };
        let _ = self.gpu.device.poll(PollType::Poll);
        for (buf, state) in &t.slots {
            if state.load(Acquire) == 2 {
                if let Ok(v) = buf.slice(..).get_mapped_range() {
                    let v: Vec<u64> = bytemuck::pod_collect_to_vec(&v);
                    let ms = |a: usize, b: usize| v[b].saturating_sub(v[a]) as f32 * t.period / 1e6;
                    (self.stats.gpu_shadow_ms, self.stats.gpu_main_ms, self.stats.gpu_post_ms) = (ms(0, 1), ms(2, 3), ms(4, 5));
                }
                buf.unmap();
                state.store(0, Release);
            }
        }
    }
}

fn attach<'a>(view: &'a TextureView, resolve: Option<&'a TextureView>, load: LoadOp<Color>) -> RenderPassColorAttachment<'a> {
    let store = if resolve.is_some() { StoreOp::Discard } else { StoreOp::Store };
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: resolve, ops: Operations { load, store } }
}

fn depth(view: &TextureView, clear: f32) -> RenderPassDepthStencilAttachment<'_> {
    RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load: LoadOp::Clear(clear), store: StoreOp::Store }), stencil_ops: None }
}
