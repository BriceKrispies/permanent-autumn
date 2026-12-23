@group(1) @binding(0) var hdr: texture_2d<f32>;
@group(1) @binding(1) var auxt: texture_2d<f32>;
@group(1) @binding(2) var ao_tex: texture_2d<f32>;
@group(1) @binding(3) var bloom_tex: texture_2d<f32>;
@group(1) @binding(4) var pt: sampler;

struct Q { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> Q { let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); var o: Q; o.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0); o.uv = vec2f(p.x, 1.0 - p.y); return o; }

fn ax(p: vec2i) -> vec4f { let d = vec2i(textureDimensions(auxt)); return textureLoad(auxt, clamp(p, vec2i(0), d - 1), 0); }

@fragment fn fs_ao(q: Q) -> @location(0) vec4f {
    let dim = vec2f(textureDimensions(auxt)); let p = vec2i(q.uv * dim); let c = ax(p); let d = abs(c.z); if d > 120.0 { return vec4f(1.0); }
    let ny = sqrt(max(0.0, 1.0 - c.x * c.x - c.y * c.y)) * sign(c.z); let r0 = clamp(0.62 * dim.y / d, 3.0, 90.0); let a0 = hash21(q.clip.xy) * 6.283; var o = 0.0; var w = 0.0;
    for (var i = 0; i < 12; i++) {
        let k = (f32(i) + 0.5) / 12.0; let a = a0 + f32(i) * 2.4; let s = abs(ax(p + vec2i(vec2f(cos(a), sin(a)) * r0 * sqrt(k))).z); let dz = d - s;
        o += smoothstep(0.02 + d * 0.004, 0.25, dz) * smoothstep(1.6, 0.5, dz); w += 1.0;
    }
    return vec4f(clamp(1.0 - o / w * 1.5, 0.0, 1.0));
}

@fragment fn fs_bright(q: Q) -> @location(0) vec4f { let c = textureSampleLevel(hdr, pt, q.uv, 0.0).rgb; let l = max(c.r, max(c.g, c.b)); return vec4f(min(c, vec3f(6.0)) * smoothstep(1.15, 2.0, l), 1.0); }
@fragment fn fs_down(q: Q) -> @location(0) vec4f { let t = 1.0 / vec2f(textureDimensions(hdr)); var c = textureSampleLevel(hdr, pt, q.uv, 0.0).rgb * 0.25; for (var i = 0; i < 4; i++) { let o = vec2f(f32(i & 1) * 2.0 - 1.0, f32(i >> 1) * 2.0 - 1.0); c += textureSampleLevel(hdr, pt, q.uv + o * t * 1.2, 0.0).rgb * 0.1875; } return vec4f(c, 1.0); }

@fragment fn fs_compose(q: Q) -> @location(0) vec4f {
    let dim = vec2f(textureDimensions(hdr)); let p = vec2i(q.uv * dim); let c0 = ax(p); let d = abs(c0.z); var c = textureLoad(hdr, p, 0).rgb;
    var ao = 0.0; let at = 1.0 / vec2f(textureDimensions(ao_tex)); for (var i = 0; i < 4; i++) { ao += textureSampleLevel(ao_tex, pt, q.uv + (vec2f(f32(i & 1), f32(i >> 1)) * 2.0 - 1.0) * at, 0.0).r * 0.25; }
    c *= mix(vec3f(0.42, 0.34, 0.44), vec3f(1.0), ao);
    let th = max(1, i32(round(frame.ink.y * dim.y / 1080.0))); var e = 0.0; let l = ax(p - vec2i(th, 0)); let r = ax(p + vec2i(th, 0)); let u = ax(p - vec2i(0, th)); let b = ax(p + vec2i(0, th));
    let near = min(d, min(min(abs(l.z), abs(r.z)), min(abs(u.z), abs(b.z)))); let k = max(c0.w, max(max(l.w, r.w), max(u.w, b.w)));
    let lap = abs(abs(l.z) + abs(r.z) - 2.0 * d) + abs(abs(u.z) + abs(b.z) - 2.0 * d); e = smoothstep(0.035, 0.11, lap / max(near, 0.35)); let nd = length(l.xy - r.xy) + length(u.xy - b.xy); e = max(e, smoothstep(0.65, 1.5, nd) * 0.75 * smoothstep(38.0, 10.0, near));
    e *= k * smoothstep(frame.ink.z, frame.ink.z * 0.2, near) * frame.ink.x; c = mix(c, INK + c * 0.10, clamp(e, 0.0, 0.93));
    c += textureSampleLevel(bloom_tex, pt, q.uv, 0.0).rgb * 0.55;
    // Shoulder only above the painted range, so lit colours land where the palette put them.
    let m = max(c.r, max(c.g, c.b)); let s = select(m, 0.72 + (1.0 - exp(-(m - 0.72) * 1.7)) * 0.28, m > 0.72); c *= s / max(m, 1e-4); c = mix(c, vec3f(s), smoothstep(1.2, 5.0, m) * 0.75);
    var g = pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.2)); let y = dot(g, vec3f(0.2126, 0.7152, 0.0722)); g = mix(vec3f(y), g, frame.grade.x); g = mix(vec3f(0.44), g, frame.grade.y); g *= vec3f(1.0 + frame.grade.z, 1.0, 1.0 - frame.grade.z);
    let grain = (vnoise(q.clip.xy * 0.55) + vnoise(q.clip.xy * 0.21)) * 0.5 - 0.5; g += grain * frame.ink.w; let v = length((q.uv - 0.5) * vec2f(1.1, 1.0)); g *= 1.0 - smoothstep(0.45, 0.95, v) * frame.grade.w;
    g = mix(g, vec3f(0.55, 0.06, 0.07), smoothstep(0.38, 0.8, v) * frame.counts.w * 0.7);
    return vec4f(pow(clamp(g, vec3f(0.0), vec3f(1.0)), vec3f(2.2)), 1.0);
}
