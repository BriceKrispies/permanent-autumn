struct VOut {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) color: vec4f,
    @location(4) @interpolate(flat) mat: u32,
    @location(5) @interpolate(flat) inst: u32,
}
struct FOut { @location(0) color: vec4f, @location(1) aux: vec4f }

@vertex fn vs_mesh(v: VIn) -> VOut {
    let w = to_world(v); let inst = instances[v.instance];
    var o: VOut; o.world = w.p; o.normal = w.n; o.uv = v.uv; o.mat = w.mat; o.inst = v.instance;
    o.color = vec4f(v.color.rgb * TINT_RANGE * inst.tint.rgb, v.color.a);
    if (u32(inst.extra.w) & 1u) == 1u { o.clip = frame.fp_view_proj * vec4f(w.p, 1.0); } else { o.clip = frame.view_proj * vec4f(w.p, 1.0); }
    return o;
}

struct SOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) layer: u32 }
@vertex fn vs_shadow(v: VIn) -> SOut {
    let w = to_world(v); var o: SOut; o.clip = view.view_proj * vec4f(w.p, 1.0); o.uv = v.uv; o.layer = u32(materials[w.mat].p.x); return o;
}
@fragment fn fs_shadow_cutout(i: SOut) { if textureSampleLevel(cutout, samp, i.uv, i.layer, 1.0).a < 0.4 { discard; } }

fn cascade_sample(p: vec3f, c: i32, r: f32) -> f32 {
    let q = frame.cascades[c] * vec4f(p, 1.0); let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    if any(uv < vec2f(0.001)) || any(uv > vec2f(0.999)) { return 1.0; }
    let px = r / f32(textureDimensions(shadow_map).x); let a = hash21(floor(p.xz * 90.0) + p.y) * 6.283; var s = 0.0;
    let rot = mat2x2f(cos(a), sin(a), -sin(a), cos(a));
    let k = array<vec2f, 8>(vec2f(-.33, -.66), vec2f(.71, -.52), vec2f(-.88, .12), vec2f(.24, .18), vec2f(.92, .36), vec2f(-.42, .78), vec2f(.36, .88), vec2f(-.05, -.18));
    for (var i = 0; i < 8; i++) { s += textureSampleCompareLevel(shadow_map, shadow_samp, uv + rot * k[i] * px, c, q.z); }
    return s / 8.0;
}
fn sun_shadow(p: vec3f, n: vec3f) -> f32 {
    let d = distance(p, frame.eye.xyz);
    if frame.counts.z < 0.5 || d > frame.cascade_far.w { return 1.0; }
    var c = 3; if d < frame.cascade_far.x { c = 0; } else if d < frame.cascade_far.y { c = 1; } else if d < frame.cascade_far.z { c = 2; }
    let bias = array<f32, 4>(0.025, 0.06, 0.16, 0.4);
    let s = cascade_sample(p + n * bias[c] + frame.sun_dir.xyz * bias[c], c, 1.9 - f32(c) * 0.25);
    return mix(s, 1.0, smoothstep(frame.cascade_far.w * 0.85, frame.cascade_far.w, d));
}

// Share of a point's colour that the air has replaced.
fn fog_share(p: vec3f, d: f32) -> f32 {
    let h = exp(-max(p.y - frame.fog_params.y, 0.0) * frame.fog_params.x);
    return 1.0 - exp(-max(d - frame.fog_params.z, 0.0) * frame.fog.a * (0.35 + 0.65 * h));
}

fn aerial(c: vec3f, p: vec3f) -> vec3f {
    let to = p - frame.eye.xyz; let d = length(to); let dir = to / max(d, 1e-4);
    let f = fog_share(p, d);
    let glow = pow(max(dot(dir, frame.sun_dir.xyz), 0.0), 5.0) * frame.fog_params.w;
    return mix(c, frame.fog.rgb + frame.sun_color.rgb * glow * 0.4, clamp(f, 0.0, 0.94));
}

fn bump(n: vec3f, p: vec3f, h: f32, k: f32) -> vec3f {
    let dx = dpdx(p); let dy = dpdy(p); let r1 = cross(dy, n); let r2 = cross(n, dx); let det = dot(dx, r1);
    let g = sign(det) * (dpdx(h) * r1 + dpdy(h) * r2);
    return normalize(abs(det) * n - g * k + n * 1e-7);
}

// Two-tone painter's light. `wrap` softens the terminator, `rough` breaks it up with brush texture.
fn light(albedo: vec3f, n: vec3f, p: vec3f, ao: f32, sh: f32, wrap: f32, brush: f32) -> vec3f {
    let nl = dot(n, frame.sun_dir.xyz); let k = smoothstep(-0.06 - wrap, 0.38 - wrap * 0.4, nl + brush);
    let up = n.y * 0.5 + 0.5; let amb = mix(frame.ambient_ground.rgb, frame.ambient_sky.rgb, up);
    let cool = mix(vec3f(0.62, 0.55, 0.72), vec3f(1.0), ao);
    var c = albedo * (amb * ao * cool + frame.sun_color.rgb * k * sh * mix(0.75, 1.0, ao));
    for (var i = 0; i < i32(frame.counts.x); i++) {
        let l = frame.lights[i * 2]; let to = l.xyz - p; let d2 = dot(to, to); let r = l.w;
        if d2 < r * r { let f = pow(1.0 - sqrt(d2) / r, 2.0); c += albedo * frame.lights[i * 2 + 1].rgb * f * (0.35 + 0.65 * max(dot(n, to) / sqrt(d2 + 1e-4), 0.0)); }
    }
    return c;
}

// Ink lies on the thing, not on the air before it: it fades as the thing does.
fn aux(n: vec3f, p: vec3f, ink: f32) -> vec4f {
    let d = distance(p, frame.eye.xyz); let clear = 1.0 - fog_share(p, d);
    return vec4f(n.xz, d * sign(n.y + 1e-4), ink * clear * clear);
}

fn dissolve(i: VOut) {
    let d = instances[i.inst].tint.a;
    if d > 0.0 && vnoise(i.world.xz * 9.0 + i.world.y * 7.0) * 0.8 + vnoise(i.world.zy * 23.0) * 0.2 < d { discard; }
}

@fragment fn fs_solid(i: VOut, @builtin(front_facing) front: bool) -> FOut {
    dissolve(i);
    let m = materials[i.mat]; let inst = instances[i.inst]; var n = normalize(i.normal); let view_dir = normalize(frame.eye.xyz - i.world);
    let t = textureSample(detail, samp, i.uv * m.p.y, i32(m.p.x)); let model = i32(m.p.w);
    var alb = to_linear(i.color.rgb * mix(vec3f(0.5), t.rgb, 0.94)); let dist = distance(i.world, frame.eye.xyz);
    n = bump(n, i.world, t.a, m.p.z * 0.028 / max(m.p.y, 0.3) * clamp(1.4 - dist / 40.0, 0.0, 1.0));
    let fp = (u32(inst.extra.w) & 1u) == 1u; var sh = sun_shadow(i.world, normalize(i.normal)); if fp { sh = max(sh, 0.25); }
    let brush = (t.g - 0.5) * 0.35; var wrap = 0.0; if model == 5 || model == 1 { wrap = 0.25; }
    var c = light(alb, n, i.world, i.color.a, sh, wrap, brush);
    let h = normalize(view_dir + frame.sun_dir.xyz); let nh = max(dot(n, h), 0.0); let fres = pow(1.0 - max(dot(n, view_dir), 0.0), 3.0);
    if model == 3 {
        let r = reflect(-view_dir, n); let env = mix(frame.ambient_ground.rgb * 0.6, mix(frame.sky_horizon.rgb, frame.sun_color.rgb, 0.4) * 1.2, smoothstep(-0.15, 0.5, r.y + brush));
        c = c * 0.55 + alb * env * 1.1 * i.color.a + alb * frame.sun_color.rgb * smoothstep(0.86, 0.96, nh + brush * 0.12) * 2.2 * sh;
    } else if model == 4 {
        let soft = i32(m.p.x) == 13; let gn = max(dot(normalize(i.normal), h), 0.0); let spec = select(smoothstep(0.93, 0.985, nh + brush * 0.05) * 0.5, smoothstep(0.90, 1.0, gn + brush * 0.10) * 0.10, soft);
        c += frame.sun_color.rgb * spec * sh * i.color.a + alb * frame.sky_horizon.rgb * fres * 0.5 * i.color.a;
    } else if model == 5 {
        c += alb * vec3f(0.5, 0.13, 0.07) * smoothstep(0.35, -0.15, abs(dot(n, frame.sun_dir.xyz) - 0.1)) * frame.sun_color.rgb * 0.35 * sh;
    } else if model == 6 { c += alb * frame.ambient_sky.rgb * fres * 0.7; }
    if m.q.x > 0.0 { c = to_linear(i.color.rgb) * m.q.x; }
    if (u32(inst.extra.w) & 2u) == 2u { c += vec3f(1.0, 0.86, 0.60) * smoothstep(0.30, 0.80, 1.0 - max(dot(n, view_dir), 0.0)) * 0.9; }
    c = mix(c, vec3f(1.0, 0.86, 0.72) * 1.2, inst.extra.z);
    if !fp { c = aerial(c, i.world); }
    var o: FOut; o.color = vec4f(c, 1.0); o.aux = aux(normalize(i.normal), i.world, m.q.z); return o;
}

@fragment fn fs_cutout(i: VOut, @builtin(front_facing) front: bool) -> FOut {
    dissolve(i);
    let m = materials[i.mat]; let layer = i32(m.p.x); let t = textureSample(cutout, samp, i.uv, layer);
    let dims = vec2f(textureDimensions(cutout)); let dx = dpdx(i.uv * dims); let dy = dpdy(i.uv * dims);
    let mip = max(0.0, 0.5 * log2(max(dot(dx, dx), dot(dy, dy)))); var a = (t.a * (1.0 + mip * 0.22) - 0.42) / max(fwidth(t.a), 0.08) + 0.5;
    let g = normalize(cross(dpdx(i.world), dpdy(i.world)));
    if i32(m.p.w) != 2 { a *= smoothstep(0.10, 0.30, abs(dot(g, normalize(frame.eye.xyz - i.world)))); }
    if a < 0.08 { discard; }
    let inst = instances[i.inst]; var n = normalize(i.normal); let model = i32(m.p.w); let alb = to_linear(i.color.rgb * t.rgb); let vd = normalize(frame.eye.xyz - i.world);
    let fp = (u32(inst.extra.w) & 1u) == 1u; if model == 6 && !front { n = -n; }
    var sh = sun_shadow(i.world, n); if fp { sh = max(sh, 0.25); }
    var c = light(alb, n, i.world, i.color.a, sh, 0.35, (t.g - 0.5) * 0.3);
    if model == 1 || model == 2 {
        let back = pow(max(dot(-vd, frame.sun_dir.xyz), 0.0), 2.0); let through = 0.22 + back * 1.1;
        c += alb * vec3f(1.25, 0.95, 0.45) * frame.sun_color.rgb * through * mix(0.55, 1.0, sh) * (0.35 + 0.65 * i.color.a);
    }
    c = mix(c, vec3f(1.0, 0.86, 0.72) * 1.2, inst.extra.z);
    if !fp { c = aerial(c, i.world); }
    var o: FOut; o.color = vec4f(c, clamp(a, 0.0, 1.0)); o.aux = aux(n, i.world, m.q.z); return o;
}

// ---- terrain ----
struct TOut { @builtin(position) clip: vec4f, @location(0) world: vec3f, @location(1) normal: vec3f }
@vertex fn vs_terrain(@location(0) p: vec3f, @location(1) n: vec4f) -> TOut { var o: TOut; o.world = p; o.normal = n.xyz; o.clip = frame.view_proj * vec4f(p, 1.0); return o; }
@vertex fn vs_terrain_shadow(@location(0) p: vec3f, @location(1) n: vec4f) -> @builtin(position) vec4f { return view.view_proj * vec4f(p, 1.0); }

@fragment fn fs_terrain(i: TOut) -> FOut {
    let guv = (i.world.xz - frame.ground.xy) / frame.ground.zw; let dims = vec2f(textureDimensions(splat_a)); let suv = (guv * (dims - 1.0) + 0.5) / dims;
    let jag = (vec2f(vnoise(i.world.xz * 1.9), vnoise(i.world.xz * 1.9 + 37.0)) - 0.5) * 1.3 / dims;
    let wa = textureSample(splat_a, samp_clamp, suv + jag); let wb = textureSample(splat_b, samp_clamp, suv + jag); var n = normalize(i.normal); let dist = distance(i.world, frame.eye.xyz);
    var w = array<f32, 8>(wa.x, wa.y, wa.z, wa.w, wb.x, wb.y, wb.z, wb.w); let steep = smoothstep(0.68, 0.54, n.y); for (var k = 0; k < 8; k++) { w[k] *= 1.0 - steep; } w[3] += steep;
    var col = vec3f(0.0); var ht = 0.0; var sum = 1e-5; var stone = 0.0; let wx = dpdx(i.world); let wy = dpdy(i.world);
    for (var k = 0; k < 8; k++) {
        if w[k] < 0.02 { continue; }
        let L = frame.layers[k]; var uv = i.world.xz * L.y; var ux = wx.xz * L.y; var uy = wy.xz * L.y;
        if k == 3 && steep > 0.5 { uv = vec2f(i.world.x + i.world.z, i.world.y * 1.4) * L.y; ux = vec2f(wx.x + wx.z, wx.y * 1.4) * L.y; uy = vec2f(wy.x + wy.z, wy.y * 1.4) * L.y; }
        let t = textureSampleGrad(detail, samp, uv, i32(L.x), ux, uy); let e = pow(w[k], 1.4) * (0.25 + t.a * 1.5) ; let b = e * e;
        col += t.rgb * frame.layer_tint[k].rgb * b; ht += t.a * b; sum += b; if k == 2 { stone = b; }
    }
    col /= sum; ht /= sum; stone /= sum;
    let macro_ = vnoise(i.world.xz * 0.11) * 0.6 + vnoise(i.world.xz * 0.37 + 9.0) * 0.4; col *= mix(vec3f(0.84, 0.82, 0.86), vec3f(1.14, 1.10, 1.02), macro_);
    n = bump(n, i.world, ht, 0.06 * clamp(1.3 - dist / 34.0, 0.0, 1.0)); let alb = to_linear(col);
    var c = light(alb, n, i.world, 1.0, sun_shadow(i.world, normalize(i.normal)), 0.1, (ht - 0.5) * 0.2); c = aerial(c, i.world);
    var o: FOut; o.color = vec4f(c, 1.0); o.aux = aux(normalize(i.normal), i.world, 0.15); return o;
}

// ---- water ----
struct WOut { @builtin(position) clip: vec4f, @location(0) world: vec3f, @location(1) flow: vec2f }
@vertex fn vs_water(@location(0) p: vec3f, @location(1) flow: vec2f) -> WOut { var o: WOut; o.world = p; o.flow = flow; o.clip = frame.view_proj * vec4f(p, 1.0); return o; }
@fragment fn fs_water(i: WOut) -> FOut {
    let guv = (i.world.xz - frame.ground.xy) / frame.ground.zw; let dims = vec2f(textureDimensions(ground_height)); let q = guv * (dims - 1.0); let b = vec2i(floor(q)); let f = fract(q); let mx = vec2i(dims) - 1;
    let h = mix(mix(textureLoad(ground_height, clamp(b, vec2i(0), mx), 0).r, textureLoad(ground_height, clamp(b + vec2i(1, 0), vec2i(0), mx), 0).r, f.x), mix(textureLoad(ground_height, clamp(b + vec2i(0, 1), vec2i(0), mx), 0).r, textureLoad(ground_height, clamp(b + vec2i(1, 1), vec2i(0), mx), 0).r, f.x), f.y);
    let depth = i.world.y - h; if depth < -0.02 { discard; }
    let t = frame.eye.w; let p = i.world.xz; let fl = i.flow; let len = max(length(fl), 0.05); let along = fl / len; let across = vec2f(-along.y, along.x); let u = vec2f(dot(p, along) * 0.55, dot(p, across) * 2.1);
    let r1 = vnoise(u * 1.4 - vec2f(t * len * 0.8, 0.0)); let r2 = vnoise(u * 3.1 - vec2f(t * len * 1.5, 4.0)); let r = r1 * 0.6 + r2 * 0.4; let n = normalize(vec3f((r1 - 0.5) * 0.35, 1.0, (r2 - 0.5) * 0.35));
    let vd = normalize(frame.eye.xyz - i.world); let fres = 0.12 + 0.75 * pow(1.0 - max(dot(n, vd), 0.0), 3.0); let sh = sun_shadow(i.world, vec3f(0.0, 1.0, 0.0));
    let deep = vec3f(0.018, 0.12, 0.155); let shallow = vec3f(0.10, 0.36, 0.34); var c = mix(shallow, deep, smoothstep(0.05, 1.1, depth)) * (0.45 + 0.65 * sh);
    let sky = mix(frame.sky_horizon.rgb, frame.sky_zenith.rgb, 0.35); let refl = mix(vec3f(0.16, 0.10, 0.06), sky, smoothstep(0.35, 0.62, r + 0.08)); c = mix(c, refl, fres * 0.8);
    c = mix(c, vec3f(0.45, 0.72, 0.68), smoothstep(0.70, 0.76, r2) * 0.35 * (0.4 + 0.6 * sh));
    let glint = smoothstep(0.80, 0.86, vnoise(u * vec2f(5.0, 9.0) - vec2f(t * len * 2.4, 0.0))) * smoothstep(0.55, 0.7, r1); c += frame.sun_color.rgb * glint * sh * 1.1;
    let shore = depth + (r - 0.5) * 0.16; let foam = smoothstep(0.10, 0.05, abs(shore - 0.09)) * 0.75 + smoothstep(0.03, 0.0, abs(shore - 0.26)) * 0.3; c = mix(c, vec3f(0.86, 0.90, 0.88) * (0.45 + 0.55 * sh), clamp(foam, 0.0, 1.0));
    var o: FOut; o.color = vec4f(aerial(c, i.world), smoothstep(-0.02, 0.14, depth) * mix(0.72, 0.96, smoothstep(0.0, 0.8, depth))); o.aux = vec4f(0.0); return o;
}

// ---- backdrop mountains ----
struct BOut { @builtin(position) clip: vec4f, @location(0) world: vec3f, @location(1) normal: vec3f, @location(2) color: vec4f }
@vertex fn vs_backdrop(@location(0) p: vec3f, @location(1) n: vec4f, @location(2) c: vec4f) -> BOut { var o: BOut; let w = p + vec3f(frame.eye.x, 0.0, frame.eye.z) * select(0.8, 0.0, c.a < 0.02); o.world = w; o.normal = n.xyz; o.color = c; o.clip = frame.view_proj * vec4f(w, 1.0); return o; }
@fragment fn fs_backdrop(i: BOut) -> FOut {
    let n = normalize(i.normal); let far = i.color.a; let uv = vec2f(atan2(i.world.x - frame.eye.x, i.world.z - frame.eye.z) * 7.0, i.world.y * 0.0042); let t = mix(vec4f(0.5), textureSample(detail, samp, uv, 0), 0.8); let speck = vnoise(vec2f(uv.x * 160.0, i.world.y * 0.16)) * 0.6 + vnoise(vec2f(uv.x * 370.0, i.world.y * 0.4)) * 0.4; let trees = vec4f(vec3f(0.30 + 0.36 * speck), 1.0);
    let k = smoothstep(-0.1, 0.35, dot(n, frame.sun_dir.xyz) + (t.g - 0.5) * 0.5); let wood = smoothstep(0.6, 0.3, far); var c = to_linear(i.color.rgb * mix(t.rgb, trees.rgb, wood) * 2.0);
    c *= frame.ambient_sky.rgb * 1.1 + frame.sun_color.rgb * k * 0.62; c = mix(c, frame.fog.rgb, 0.30 + 0.45 * far); c = mix(c, frame.fog.rgb * 1.08, smoothstep(130.0, -10.0, i.world.y) * (0.55 + 0.2 * far));
    var o: FOut; o.color = vec4f(c, 1.0); o.aux = vec4f(0.0, 0.0, 9000.0, 0.0); return o;
}

// ---- sky ----
struct KOut { @builtin(position) clip: vec4f, @location(0) ndc: vec2f }
@vertex fn vs_sky(@builtin(vertex_index) i: u32) -> KOut { let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0; var o: KOut; o.clip = vec4f(p, 0.0, 1.0); o.ndc = p; return o; }
@fragment fn fs_sky(i: KOut) -> FOut {
    let q = frame.inv_view_proj * vec4f(i.ndc, 0.5, 1.0); let d = normalize(q.xyz / q.w - frame.eye.xyz); let e = d.y; let brush = 0.5 + (textureSampleLevel(detail, samp, vec2f(atan2(d.x, d.z) * 0.95493, e * 2.6), 0, 1.0).g - 0.5) * 2.4;
    var c = mix(frame.sky_horizon.rgb, frame.sky_zenith.rgb, smoothstep(-0.02, 0.62, e + (brush - 0.5) * 0.10)); c = mix(c, c * 1.12 + 0.02, smoothstep(0.55, 0.8, brush) * 0.35);
    let s = max(dot(d, frame.sun_dir.xyz), 0.0); c += frame.sun_color.rgb * (pow(s, 6.0) * 0.10 + pow(s, 90.0) * 0.35 + smoothstep(0.9993, 0.9996, s) * 3.0);
    let az = atan2(d.x, d.z);
    for (var k = 0; k < i32(frame.counts.y); k++) {
        let cl = frame.clouds[k]; var da = az - cl.x - frame.eye.w * 0.0012; da -= 6.28318 * round(da / 6.28318); let uv = vec2f(da / cl.z * 0.5 + 0.5, 0.86 - (e - cl.y) / cl.z);
        if all(uv > vec2f(0.0)) && all(uv < vec2f(1.0)) { let t = textureSampleLevel(clouds, samp_clamp, uv, i32(cl.w), 0.0); let tint = mix(frame.sky_horizon.rgb * 0.9, frame.sun_color.rgb * 0.92 + 0.08, smoothstep(0.62, 0.98, t.r)); c = mix(c, mix(to_linear(t.rgb), tint, 0.35), t.a * frame.sun_dir.w); }
    }
    c = mix(c, frame.fog.rgb, smoothstep(0.10, -0.02, e) * 0.7);
    var o: FOut; o.color = vec4f(c, 1.0); o.aux = vec4f(0.0, 0.0, 9999.0, 0.0); return o;
}
