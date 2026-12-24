struct PIn {
    @location(0) a: vec4f,     // position, size
    @location(1) b: vec4f,     // axis (stretch direction * length), rotation
    @location(2) color: vec4f, // premultiplied by nothing; a = opacity
    @location(3) p: vec4f,     // kind, additive 0..1, age 0..1, seed
}
struct POut { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) color: vec4f, @location(2) @interpolate(flat) p: vec4f, @location(3) world: vec3f, @location(4) @interpolate(flat) size: f32 }

@vertex fn vs_particle(@builtin(vertex_index) vi: u32, i: PIn) -> POut {
    let c = array<vec2f, 6>(vec2f(-1., -1.), vec2f(1., -1.), vec2f(-1., 1.), vec2f(1., -1.), vec2f(1., 1.), vec2f(-1., 1.))[vi]; let to = normalize(frame.eye.xyz - i.a.xyz); let len = length(i.b.xyz); var pos: vec3f; let kind = i32(i.p.x);
    if kind == 5 || kind == 8 { // flat on the ground
        let s = sin(i.b.w); let k = cos(i.b.w); pos = i.a.xyz + vec3f(c.x * k - c.y * s, 0.0, c.x * s + c.y * k) * i.a.w;
    } else if len > 0.001 {
        let ax = i.b.xyz / len; let side = normalize(cross(ax, to) + vec3f(1e-5, 0.0, 0.0)); pos = i.a.xyz + ax * c.y * len * 0.5 + side * c.x * i.a.w;
    } else {
        let right = normalize(cross(vec3f(0.0, 1.0, 0.0), to)); let up = cross(to, right); let s = sin(i.b.w); let k = cos(i.b.w); let q = vec2f(c.x * k - c.y * s, c.x * s + c.y * k); var flat_ = 1.0; if kind == 1 { flat_ = 0.25 + 0.75 * abs(sin(i.p.w * 40.0 + frame.eye.w * (2.0 + i.p.w * 3.0))); }
        pos = i.a.xyz + (right * q.x * flat_ + up * q.y) * i.a.w;
    }
    var o: POut; o.clip = frame.view_proj * vec4f(pos, 1.0); o.uv = c; o.color = i.color; o.p = i.p; o.world = pos; o.size = i.a.w; return o;
}
@fragment fn fs_particle(i: POut) -> @location(0) vec4f {
    let kind = i32(i.p.x); let r = length(i.uv); var a = 0.0; var c = to_linear(i.color.rgb); let age = i.p.z; let n = vnoise(i.uv * 3.0 + i.p.w * 70.0); let grow = 1.0 + i.p.y * 1.6;
    switch kind {
        case 0: { a = smoothstep(1.0, 0.0, r); a *= a; }                                            // soft glow
        case 1, 9: { let q = i.uv * 0.5 + 0.5; let half_ = select(0.0, 0.5, kind == 9); let t = textureSampleLevel(cutout, samp, vec2f(q.x * 0.5 + half_, q.y), 12, 1.5); a = smoothstep(0.3, 0.6, t.a); c = to_linear(i.color.rgb * t.rgb * 1.5) * (frame.ambient_sky.rgb + frame.sun_color.rgb * 0.85); }
        case 2: { a = smoothstep(1.0, 0.15, abs(i.uv.x)) * smoothstep(1.0, 0.2, abs(i.uv.y)); c = mix(c, vec3f(1.0), smoothstep(0.45, 0.0, abs(i.uv.x)) * i.p.y * 0.8); } // streak
        case 3: { let e = r + (n - 0.5) * 0.7; a = smoothstep(0.86, 0.74, e); let rim = smoothstep(0.56, 0.76, e); let lit = smoothstep(-0.5, 0.7, dot(i.uv, vec2f(-0.6, 0.8)) + (n - 0.5) * 0.6); c = c * (0.45 + 0.65 * lit) * mix(1.0, 0.62, rim) * (frame.ambient_sky.rgb + frame.sun_color.rgb * 0.7); } // puff with an inked rim
        case 4: { a = smoothstep(0.08, 0.0, abs(i.uv.x)) * (1.0 - abs(i.uv.y)) + smoothstep(0.08, 0.0, abs(i.uv.y)) * (1.0 - abs(i.uv.x)) + smoothstep(0.35, 0.0, r); } // spark star
        case 5: { let w = 0.16 * (1.0 - age) + 0.03; a = smoothstep(w, 0.0, abs(r - 0.86 + (vnoise(i.uv * 6.0 + i.p.w * 9.0) - 0.5) * 0.08)); } // ground ring
        case 6: { let q = abs(i.uv); a = smoothstep(1.0, 0.9, pow(q.x, 1.5) * 1.6 + q.y * q.y); c *= 0.7 + 0.5 * step(i.uv.x, 0.0); } // petal, chip
        case 7: { a = smoothstep(1.0, 0.0, abs(i.uv.x)); a = pow(a, 1.6); c = mix(c, vec3f(1.0), smoothstep(0.3, 0.0, abs(i.uv.x)) * 0.75); } // beam, trail
        case 8: { let e = r + (vnoise(i.uv * 5.0 + i.p.w * 9.0) - 0.5) * 0.25; a = smoothstep(0.95, 0.85, e) * (0.35 + 0.65 * smoothstep(0.6, 0.92, e)); } // ground zone
        case 10: { let seas = vnoise(i.uv * 2.2 + 13.0) * 0.6 + vnoise(i.uv * 5.0 + 29.0) * 0.4; let disc = smoothstep(0.72, 0.70, r); let halo = smoothstep(1.0, 0.70, r); c = mix(c * mix(vec3f(1.0), vec3f(0.62, 0.68, 0.84), smoothstep(0.48, 0.62, seas)), c, 1.0 - disc); a = max(disc, halo * halo * 0.4); } // moon with darker seas and a halo
        default: { a = smoothstep(1.0, 0.6, r); }
    }
    // What is large and close would veil the view: it clears within about twice its own size, and ground marks clear underfoot.
    let away = distance(i.world, frame.eye.xyz);
    if kind == 5 || kind == 8 { a *= 0.25 + 0.75 * smoothstep(1.4, 4.0, away); } else { a *= smoothstep(0.7, 2.2, away / max(i.size, 0.05)); }
    a *= i.color.a; if a < 0.004 { discard; } let v = c * grow * a; return vec4f(v, a * (1.0 - i.p.y));
}
