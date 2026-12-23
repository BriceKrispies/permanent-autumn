struct Frame {
    view_proj: mat4x4f,
    fp_view_proj: mat4x4f,
    inv_view_proj: mat4x4f,
    cascades: array<mat4x4f, 4>,
    cascade_far: vec4f,
    eye: vec4f,            // w: time
    sun_dir: vec4f,        // towards the sun; w: cloud amount
    sun_color: vec4f,
    sky_zenith: vec4f,
    sky_horizon: vec4f,
    ambient_sky: vec4f,
    ambient_ground: vec4f,
    fog: vec4f,            // rgb, density
    fog_params: vec4f,     // height falloff, base height, start, sun glow
    ground: vec4f,         // heightfield origin xz, size xz
    wind: vec4f,           // dir xz, strength, gust
    resolution: vec4f,     // w,h,1/w,1/h
    ink: vec4f,            // strength, thickness, distance, paper
    grade: vec4f,          // saturation, contrast, warmth, vignette
    layers: array<vec4f, 8>, // terrain: detail layer, scale, unused, unused
    layer_tint: array<vec4f, 8>,
    lights: array<vec4f, 32>, // pairs: position+radius, colour
    counts: vec4f,         // lights, clouds, shadow quality, hurt
    clouds: array<vec4f, 16>, // azimuth, elevation, half width, layer
}

struct View { view_proj: mat4x4f, kind: vec4f }

struct Instance {
    r0: vec4f, r1: vec4f, r2: vec4f,
    tint: vec4f,           // rgb, dissolve
    extra: vec4f,          // joint base (-1 none), seed, flash, flags (1: first person)
}

struct Material {
    p: vec4f,              // detail layer, scale, relief, shading model
    q: vec4f,              // emissive, wind, ink, cutout
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> instances: array<Instance>;
@group(0) @binding(2) var<storage, read> joints: array<mat4x4f>;
@group(0) @binding(3) var<storage, read> materials: array<Material>;
@group(0) @binding(4) var samp: sampler;
@group(0) @binding(5) var detail: texture_2d_array<f32>;
@group(0) @binding(6) var cutout: texture_2d_array<f32>;
@group(0) @binding(7) var clouds: texture_2d_array<f32>;
@group(0) @binding(8) var samp_clamp: sampler;
@group(0) @binding(9) var ground_height: texture_2d<f32>;
@group(0) @binding(10) var splat_a: texture_2d<f32>;
@group(0) @binding(11) var splat_b: texture_2d<f32>;
@group(1) @binding(0) var<uniform> view: View;
@group(2) @binding(0) var shadow_map: texture_depth_2d_array;
@group(2) @binding(1) var shadow_samp: sampler_comparison;

const TINT_RANGE = 1.6;
const INK = vec3f(0.018, 0.010, 0.012);

fn to_linear(c: vec3f) -> vec3f { return pow(max(c, vec3f(0.0)), vec3f(2.2)); }
fn hash21(p: vec2f) -> f32 {
    var q = fract(p * vec2f(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}
fn vnoise(p: vec2f) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2f(1.0, 0.0)), u.x), mix(hash21(i + vec2f(0.0, 1.0)), hash21(i + vec2f(1.0, 1.0)), u.x), u.y);
}

struct VIn {
    @location(0) position: vec3f,
    @location(1) nm: vec4u,
    @location(2) uv: vec2f,
    @location(3) color: vec4f,
    @location(4) joints: vec4u,
    @location(5) weights: vec4f,
    @location(6) instance: u32,
}

struct World { p: vec3f, n: vec3f, mat: u32 }

fn unpack_s8(b: u32) -> f32 { return f32(i32(b << 24u) >> 24u) / 127.0; }

fn to_world(v: VIn) -> World {
    let inst = instances[v.instance];
    var p = vec4f(v.position, 1.0);
    var n = vec3f(unpack_s8(v.nm.x), unpack_s8(v.nm.y), unpack_s8(v.nm.z));
    if inst.extra.x >= 0.0 {
        let b = u32(inst.extra.x);
        let m = joints[b + v.joints.x] * v.weights.x + joints[b + v.joints.y] * v.weights.y + joints[b + v.joints.z] * v.weights.z + joints[b + v.joints.w] * v.weights.w;
        p = m * p; n = (m * vec4f(n, 0.0)).xyz;
    }
    var w = vec3f(dot(inst.r0, p), dot(inst.r1, p), dot(inst.r2, p));
    let s2 = vec3f(dot(inst.r0.xyz, inst.r0.xyz) + 1e-8, dot(inst.r1.xyz, inst.r1.xyz) + 1e-8, dot(inst.r2.xyz, inst.r2.xyz) + 1e-8);
    let wn = normalize(vec3f(dot(inst.r0.xyz, n), dot(inst.r1.xyz, n), dot(inst.r2.xyz, n)) / s2 * s2.y);
    let m = materials[v.nm.w];
    if m.q.y > 0.0 {
        let t = frame.eye.w;
        let root = vec3f(inst.r0.w, inst.r1.w, inst.r2.w);
        let h = max(w.y - root.y, 0.0);
        let gust = vnoise(w.xz * 0.045 - frame.wind.xy * t * 0.55) * 1.6 - 0.3;
        let flutter = sin(t * 3.1 + w.x * 1.7 + w.z * 1.3 + v.uv.x * 2.0) * 0.4 + sin(t * 5.3 + w.z * 2.9) * 0.2;
        var reach = min(h * 0.10, 0.5);
        if m.p.w == 2.0 { reach = pow(1.0 - v.uv.y, 1.6) * h * 0.55; }
        let push = frame.wind.xy * (gust + flutter * 0.55) * reach * m.q.y * frame.wind.z;
        w += vec3f(push.x, -length(push) * 0.25 + flutter * 0.02 * m.q.y * frame.wind.z, push.y);
    }
    return World(w, wn, v.nm.w);
}
