struct U { size: vec4f }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var glyphs: texture_2d<f32>;
@group(0) @binding(3) var s: sampler;
@group(0) @binding(4) var map_tex: texture_2d<f32>;
struct I { @location(0) rect: vec4f, @location(1) uv: vec4f, @location(2) color: vec4f, @location(3) p: vec4f }
struct O { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) color: vec4f, @location(2) @interpolate(flat) p: vec4f, @location(3) q: vec2f }
@vertex fn vs(@builtin(vertex_index) vi: u32, i: I) -> O {
    let c = vec2f(f32(vi & 1u), f32(vi >> 1u)); let ctr = i.rect.xy + i.rect.zw * 0.5; let l = (c - 0.5) * i.rect.zw; let a = i.p.y; let pos = ctr + vec2f(l.x * cos(a) - l.y * sin(a), l.x * sin(a) + l.y * cos(a));
    var o: O; o.clip = vec4f(pos.x / u.size.x * 2.0 - 1.0, 1.0 - pos.y / u.size.y * 2.0, 0.0, 1.0); o.uv = mix(i.uv.xy, i.uv.zw, c); o.color = i.color; o.p = i.p; o.q = c; return o;
}
@fragment fn fs(i: O) -> @location(0) vec4f {
    let k = i32(i.p.x); var c = i.color;
    if k == 1 { c *= textureSampleLevel(atlas, s, i.uv, 0.0); }
    else if k == 2 { let d = textureSampleLevel(glyphs, s, i.uv, 0.0).r; c.a *= d; }
    else if k == 3 { let v = i.q * 2.0 - 1.0; let a = atan2(v.x, -v.y) / 6.28318 + select(0.0, 1.0, v.x < 0.0); if a > i.p.z { discard; } }   // clockwise sweep
    else if k == 4 { let v = i.q * 2.0 - 1.0; if dot(v, v) > 1.0 { discard; } c *= textureSampleLevel(map_tex, s, i.uv, 0.0); }
    else if k == 5 { let v = i.q * 2.0 - 1.0; let r = length(v); c.a *= smoothstep(1.0, 0.94, r) * smoothstep(1.0 - i.p.z, 1.06 - i.p.z, r); }
    let rgb = pow(c.rgb, vec3f(2.2)); return vec4f(rgb * c.a, c.a);
}
