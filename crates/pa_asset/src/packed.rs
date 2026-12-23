//! Prepared models in one compact file, for builds that cannot read or simplify GLB files themselves.
//!
//! Numbers are stored as differences between neighbours, split into planes of like bytes, which a
//! general compressor then shrinks well.

use crate::{Clip, Joint, Lod, Mesh, Vertex};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Head {
    name: String,
    vertices: usize,
    indices: usize,
    /// Steps per metre of stored positions.
    grain: f32,
    lods: Vec<Lod>,
    min: Vec3,
    max: Vec3,
    center: Vec3,
    radius: f32,
    joints: Vec<Joint>,
    clips: Vec<Clip>,
}

const UV_GRAIN: f32 = 8192.0;

fn put(out: &mut Vec<u8>, values: impl Iterator<Item = i32>) {
    let mut last = 0i32;
    let d: Vec<[u8; 4]> = values
        .map(|v| {
            let d = v.wrapping_sub(last);
            last = v;
            ((d << 1) ^ (d >> 31)).to_le_bytes()
        })
        .collect();
    for plane in 0..4 {
        out.extend(d.iter().map(|b| b[plane]));
    }
}

fn get(rest: &mut &[u8], n: usize) -> Result<Vec<i32>> {
    ensure!(rest.len() >= n * 4, "the models are cut short");
    let (b, r) = rest.split_at(n * 4);
    *rest = r;
    let mut last = 0i32;
    Ok((0..n)
        .map(|i| {
            let z = u32::from_le_bytes([b[i], b[n + i], b[2 * n + i], b[3 * n + i]]);
            last = last.wrapping_add((z >> 1) as i32 ^ -((z & 1) as i32));
            last
        })
        .collect())
}

pub fn write(meshes: &[Mesh]) -> Result<Vec<u8>> {
    let heads: Vec<Head> = meshes
        .iter()
        .map(|m| Head {
            name: m.name.clone(),
            vertices: m.vertices.len(),
            indices: m.indices.len(),
            // Things held close to the eye need the finer steps.
            grain: if m.radius < 3.0 { 16384.0 } else { 4096.0 },
            lods: m.lods.clone(),
            min: m.min,
            max: m.max,
            center: m.center,
            radius: m.radius,
            joints: m.joints.clone(),
            clips: m.clips.clone(),
        })
        .collect();
    let head = bincode::serde::encode_to_vec(&heads, bincode::config::standard())?;
    let mut out = (head.len() as u32).to_le_bytes().to_vec();
    out.extend(head);
    for (m, h) in meshes.iter().zip(&heads) {
        let v = &m.vertices;
        for c in 0..3 {
            put(&mut out, v.iter().map(|v| (v.position[c] * h.grain).round() as i32));
        }
        for c in 0..2 {
            put(&mut out, v.iter().map(|v| (v.uv[c] * UV_GRAIN).round() as i32));
        }
        for f in [|v: &Vertex| v.normal_material, |v: &Vertex| v.color, |v: &Vertex| v.joints, |v: &Vertex| v.weights] {
            for c in 0..4 {
                out.extend(v.iter().map(|v| f(v)[c]));
            }
        }
        put(&mut out, m.indices.iter().map(|i| *i as i32));
    }
    Ok(out)
}

pub fn read(bytes: &[u8]) -> Result<Vec<Mesh>> {
    let n = u32::from_le_bytes(bytes.get(..4).context("no models")?.try_into()?) as usize;
    let (heads, _): (Vec<Head>, _) =
        bincode::serde::decode_from_slice(bytes.get(4..4 + n).context("the models are cut short")?, bincode::config::standard())?;
    let mut rest = &bytes[4 + n..];
    heads
        .into_iter()
        .map(|h| {
            let n = h.vertices;
            let p = [get(&mut rest, n)?, get(&mut rest, n)?, get(&mut rest, n)?];
            let uv = [get(&mut rest, n)?, get(&mut rest, n)?];
            ensure!(rest.len() >= n * 16, "the models are cut short");
            let (b, r) = rest.split_at(n * 16);
            rest = r;
            let four = |k: usize, i: usize| [0, 1, 2, 3].map(|c| b[(k * 4 + c) * n + i]);
            let vertices = (0..n)
                .map(|i| Vertex {
                    position: [0, 1, 2].map(|c| p[c][i] as f32 / h.grain),
                    uv: [0, 1].map(|c| uv[c][i] as f32 / UV_GRAIN),
                    normal_material: four(0, i),
                    color: four(1, i),
                    joints: four(2, i),
                    weights: four(3, i),
                })
                .collect();
            let indices: Vec<u32> = get(&mut rest, h.indices)?.into_iter().map(|i| i as u32).collect();
            ensure!(indices.iter().all(|i| (*i as usize) < n), "{}: a corner is missing", h.name);
            Ok(Mesh {
                name: h.name,
                vertices,
                indices,
                lods: h.lods,
                min: h.min,
                max: h.max,
                center: h.center,
                radius: h.radius,
                joints: h.joints,
                clips: h.clips,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_survive_packing() {
        let v = |x: f32| Vertex {
            position: [x, -x * 2.0, 0.25],
            normal_material: [127, 0, 129, 3],
            uv: [x, -1.5],
            color: [1, 2, 3, 4],
            joints: [5, 0, 0, 0],
            weights: [255, 0, 0, 0],
        };
        let m = Mesh {
            name: "a".into(),
            vertices: vec![v(-70.5), v(0.125), v(3.0)],
            indices: vec![2, 0, 1],
            lods: vec![Lod { solid: 0..3, cutout: 3..3 }],
            min: Vec3::ZERO,
            max: Vec3::ONE,
            center: Vec3::ONE,
            radius: 80.0,
            joints: vec![],
            clips: vec![],
        };
        let b = write(std::slice::from_ref(&m)).unwrap();
        let r = &read(&b).unwrap()[0];
        assert_eq!((&r.vertices, &r.indices, r.lods[0].solid.clone()), (&m.vertices, &m.indices, 0..3));
        assert!(read(&b[..b.len() - 1]).is_err());
    }
}
