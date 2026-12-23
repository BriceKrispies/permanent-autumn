//! Bind group layouts and render pipelines.

use crate::Gpu;
use pa_asset::Vertex;
use wgpu::*;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

pub struct Layouts {
    pub frame: BindGroupLayout,
    pub view: BindGroupLayout,
    pub shadow: BindGroupLayout,
    pub post: BindGroupLayout,
    pub ui: BindGroupLayout,
}

pub struct Pipelines {
    pub solid: RenderPipeline,
    pub cutout: RenderPipeline,
    pub terrain: RenderPipeline,
    pub water: RenderPipeline,
    pub backdrop: RenderPipeline,
    pub sky: RenderPipeline,
    pub particles: RenderPipeline,
    pub shadow_solid: RenderPipeline,
    pub shadow_cutout: RenderPipeline,
    pub shadow_terrain: RenderPipeline,
    pub ao: RenderPipeline,
    pub bright: RenderPipeline,
    pub down: RenderPipeline,
    pub compose: RenderPipeline,
    pub ui: RenderPipeline,
}

fn entry(binding: u32, ty: BindingType) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry { binding, visibility: ShaderStages::VERTEX_FRAGMENT, ty, count: None }
}
fn uniform(dynamic: bool) -> BindingType {
    BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: dynamic, min_binding_size: None }
}
fn storage() -> BindingType {
    BindingType::Buffer { ty: BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None }
}
fn texture(dim: TextureViewDimension, filterable: bool) -> BindingType {
    BindingType::Texture { sample_type: TextureSampleType::Float { filterable }, view_dimension: dim, multisampled: false }
}
const FILTER: BindingType = BindingType::Sampler(SamplerBindingType::Filtering);

impl Layouts {
    pub fn new(d: &Device) -> Self {
        use TextureViewDimension::{D2, D2Array};
        let make = |label, entries: &[BindGroupLayoutEntry]| d.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries });
        Layouts {
            frame: make("frame", &[
                entry(0, uniform(false)), entry(1, storage()), entry(2, storage()), entry(3, storage()), entry(4, FILTER),
                entry(5, texture(D2Array, true)), entry(6, texture(D2Array, true)), entry(7, texture(D2Array, true)), entry(8, FILTER),
                entry(9, texture(D2, false)), entry(10, texture(D2, true)), entry(11, texture(D2, true)),
            ]),
            view: make("view", &[entry(0, uniform(true))]),
            shadow: make("shadow", &[
                entry(0, BindingType::Texture { sample_type: TextureSampleType::Depth, view_dimension: D2Array, multisampled: false }),
                entry(1, BindingType::Sampler(SamplerBindingType::Comparison)),
            ]),
            post: make("post", &[
                entry(0, texture(D2, true)), entry(1, texture(D2, false)), entry(2, texture(D2, true)), entry(3, texture(D2, true)), entry(4, FILTER),
            ]),
            ui: make("ui", &[
                entry(0, uniform(false)), entry(1, texture(D2, true)), entry(2, texture(D2, true)), entry(3, FILTER), entry(4, texture(D2, true)),
            ]),
        }
    }
}

const VERTEX: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3, 1 => Uint8x4, 2 => Float32x2, 3 => Unorm8x4, 4 => Uint8x4, 5 => Unorm8x4];
const INSTANCE: &[VertexAttribute] = &vertex_attr_array![6 => Uint32];
const GROUND: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3, 1 => Snorm8x4];
const WATER: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3, 1 => Float32x2];
const BACKDROP: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4];
const PARTICLE: &[VertexAttribute] = &vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];

fn buffer(stride: u64, step_mode: VertexStepMode, attributes: &'static [VertexAttribute]) -> Option<VertexBufferLayout<'static>> {
    Some(VertexBufferLayout { array_stride: stride, step_mode, attributes })
}

struct Spec<'a> {
    label: &'a str,
    layout: &'a PipelineLayout,
    module: &'a ShaderModule,
    vs: &'a str,
    fs: Option<&'a str>,
    buffers: &'a [Option<VertexBufferLayout<'static>>],
    targets: &'a [Option<ColorTargetState>],
    depth: Option<(CompareFunction, bool)>,
    cull: Option<Face>,
    samples: u32,
    a2c: bool,
    bias: DepthBiasState,
    strip: bool,
}

fn build(d: &Device, s: Spec<'_>) -> RenderPipeline {
    d.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(s.label),
        layout: Some(s.layout),
        vertex: VertexState { module: s.module, entry_point: Some(s.vs), compilation_options: Default::default(), buffers: s.buffers },
        primitive: PrimitiveState {
            cull_mode: s.cull,
            topology: if s.strip { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList },
            ..Default::default()
        },
        depth_stencil: s.depth.map(|(cmp, write)| DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(cmp),
            stencil: Default::default(),
            bias: s.bias,
        }),
        multisample: MultisampleState { count: s.samples, alpha_to_coverage_enabled: s.a2c && s.samples > 1, ..Default::default() },
        fragment: s.fs.map(|fs| FragmentState { module: s.module, entry_point: Some(fs), compilation_options: Default::default(), targets: s.targets }),
        multiview_mask: None,
        cache: None,
    })
}

/// Built-in shader text, or the file of that name under `PA_SHADERS` so shaders can be edited without rebuilding.
fn source(name: &str, builtin: &str) -> String {
    std::env::var_os("PA_SHADERS").and_then(|d| std::fs::read_to_string(std::path::Path::new(&d).join(name)).ok()).unwrap_or_else(|| builtin.into())
}

impl Pipelines {
    pub fn new(gpu: &Gpu, l: &Layouts, samples: u32, output: TextureFormat) -> Self {
        let d = &gpu.device;
        let common = source("common.wgsl", include_str!("shaders/common.wgsl"));
        let common = common.as_str();
        let split = common.find("@group(1)").expect("marker");
        let after = common.find("const TINT_RANGE").expect("marker");
        let shader = |label: &str, src: String| d.create_shader_module(ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(src.into()) });
        let scene = shader("scene", format!("{common}{}", source("scene.wgsl", include_str!("shaders/scene.wgsl"))));
        let parts = shader("particles", format!("{common}{}", source("particles.wgsl", include_str!("shaders/particles.wgsl"))));
        // Post shares the frame block but rebinds group 1.
        let post = shader("post", format!("{}{}{}", &common[..split], &common[after..], source("post.wgsl", include_str!("shaders/post.wgsl"))));
        let ui = shader("ui", source("ui.wgsl", include_str!("shaders/ui.wgsl")));
        let pl = |groups: &[Option<&BindGroupLayout>]| d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, immediate_size: 0 });
        let main = pl(&[Some(&l.frame), Some(&l.view), Some(&l.shadow)]);
        let shadow = pl(&[Some(&l.frame), Some(&l.view)]);
        let postl = pl(&[Some(&l.frame), Some(&l.post)]);
        let uil = pl(&[Some(&l.ui)]);
        let mesh = [buffer(size_of::<Vertex>() as u64, VertexStepMode::Vertex, VERTEX), buffer(4, VertexStepMode::Instance, INSTANCE)];
        let ground = [buffer(16, VertexStepMode::Vertex, GROUND)];
        let water = [buffer(20, VertexStepMode::Vertex, WATER)];
        let backdrop = [buffer(20, VertexStepMode::Vertex, BACKDROP)];
        let particle = [buffer(64, VertexStepMode::Instance, PARTICLE)];
        let color = |format, blend, write_mask| Some(ColorTargetState { format, blend, write_mask });
        let opaque = [color(HDR, None, ColorWrites::ALL), color(HDR, None, ColorWrites::ALL)];
        let blended = [color(HDR, Some(BlendState::ALPHA_BLENDING), ColorWrites::ALL), color(HDR, None, ColorWrites::empty())];
        let premul = [color(HDR, Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), ColorWrites::ALL), color(HDR, None, ColorWrites::empty())];
        let base = Spec {
            label: "", layout: &main, module: &scene, vs: "vs_mesh", fs: None, buffers: &mesh, targets: &opaque,
            depth: Some((CompareFunction::Greater, true)), cull: None, samples, a2c: false, bias: Default::default(), strip: false,
        };
        let cast = DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 };
        let sh = |label, vs, fs, buffers| build(d, Spec { label, layout: &shadow, vs, fs, buffers, targets: &[], depth: Some((CompareFunction::LessEqual, true)), samples: 1, bias: cast, ..base });
        let full = |label, fs, format| {
            build(d, Spec { label, layout: &postl, module: &post, vs: "vs_full", fs: Some(fs), buffers: &[], targets: &[color(format, None, ColorWrites::ALL)], depth: None, samples: 1, ..base })
        };
        Pipelines {
            solid: build(d, Spec { label: "solid", fs: Some("fs_solid"), cull: Some(Face::Back), ..base }),
            cutout: build(d, Spec { label: "cutout", fs: Some("fs_cutout"), a2c: true, ..base }),
            terrain: build(d, Spec { label: "terrain", vs: "vs_terrain", fs: Some("fs_terrain"), buffers: &ground, cull: Some(Face::Back), ..base }),
            water: build(d, Spec { label: "water", vs: "vs_water", fs: Some("fs_water"), buffers: &water, targets: &blended, depth: Some((CompareFunction::Greater, false)), ..base }),
            backdrop: build(d, Spec { label: "backdrop", vs: "vs_backdrop", fs: Some("fs_backdrop"), buffers: &backdrop, ..base }),
            sky: build(d, Spec { label: "sky", vs: "vs_sky", fs: Some("fs_sky"), buffers: &[], depth: Some((CompareFunction::GreaterEqual, false)), ..base }),
            particles: build(d, Spec { label: "particles", module: &parts, vs: "vs_particle", fs: Some("fs_particle"), buffers: &particle, targets: &premul, depth: Some((CompareFunction::Greater, false)), ..base }),
            shadow_solid: sh("shadow solid", "vs_shadow", None, &mesh),
            shadow_cutout: sh("shadow cutout", "vs_shadow", Some("fs_shadow_cutout"), &mesh),
            shadow_terrain: sh("shadow terrain", "vs_terrain_shadow", None, &ground),
            ao: full("ao", "fs_ao", TextureFormat::R8Unorm),
            bright: full("bright", "fs_bright", HDR),
            down: full("down", "fs_down", HDR),
            compose: full("compose", "fs_compose", output),
            ui: build(d, Spec {
                label: "ui", layout: &uil, module: &ui, vs: "vs", fs: Some("fs"), buffers: &particle,
                targets: &[color(output, Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), ColorWrites::ALL)], depth: None, samples: 1, strip: true, ..base
            }),
        }
    }
}
