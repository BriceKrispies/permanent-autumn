use crate::{Clip, Joint, Mesh, Track, Vertex, lod, material};
use anyhow::{Context, Result, bail};
use glam::{Mat4, Quat, Vec3};
use gltf::animation::util::ReadOutputs;
use std::path::Path;

pub fn load_glb(path: &Path) -> Result<Mesh> {
    read(path).with_context(|| path.display().to_string())
}

fn read(path: &Path) -> Result<Mesh> {
    let file = gltf::Gltf::open(path)?;
    let blob = file.blob.as_deref().context("no binary chunk")?;
    let doc = &file.document;
    let source = doc.meshes().next().context("no mesh")?;
    let name = path.file_stem().context("no file name")?.to_string_lossy().into_owned();
    let mut vertices = Vec::new();
    let (mut solid, mut cutout) = (Vec::new(), Vec::new());
    for prim in source.primitives() {
        let mat_name = prim.material().name().context("unnamed material")?;
        let Some(mat) = material::index_of(mat_name) else { bail!("material '{mat_name}' is not in the vocabulary") };
        let reader = prim.reader(|_| Some(blob));
        let base = vertices.len() as u32;
        let pos: Vec<_> = reader.read_positions().context("no positions")?.collect();
        let nrm: Vec<_> = reader.read_normals().context("no normals")?.collect();
        let uv: Vec<_> = reader.read_tex_coords(0).context("no uvs")?.into_f32().collect();
        let col: Vec<_> = reader.read_colors(0).context("no colours")?.into_rgba_u8().collect();
        let joints: Vec<_> = reader.read_joints(0).map(|j| j.into_u16().collect()).unwrap_or_default();
        let weights: Vec<_> = reader.read_weights(0).map(|w| w.into_f32().collect()).unwrap_or_default();
        for i in 0..pos.len() {
            if !pos[i].iter().chain(&nrm[i]).chain(&uv[i]).all(|v| v.is_finite()) {
                bail!("vertex {i} of '{mat_name}' is not finite");
            }
            let n = nrm[i].map(|v| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8);
            vertices.push(Vertex {
                position: pos[i],
                normal_material: [n[0], n[1], n[2], mat as u8],
                uv: uv[i],
                color: col[i],
                joints: joints.get(i).map_or([0; 4], |j: &[u16; 4]| j.map(|v| v as u8)),
                weights: weights.get(i).map_or([255, 0, 0, 0], |w: &[f32; 4]| quantize_weights(*w)),
            });
        }
        let out = if material::MATERIALS[mat].class == material::Class::Cutout { &mut cutout } else { &mut solid };
        out.extend(reader.read_indices().context("no indices")?.into_u32().map(|i| i + base));
    }
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for v in &vertices {
        min = min.min(v.position.into());
        max = max.max(v.position.into());
    }
    let center = (min + max) * 0.5;
    let radius = vertices.iter().map(|v| Vec3::from(v.position).distance(center)).fold(0.0, f32::max);
    let joints = read_joints(doc, blob);
    let clips = read_clips(doc, blob);
    let (indices, lods) = lod::build(&mut vertices, solid, cutout, radius, !joints.is_empty());
    Ok(Mesh { name, vertices, indices, lods, min, max, center, radius, joints, clips })
}

fn quantize_weights(w: [f32; 4]) -> [u8; 4] {
    let sum: f32 = w.iter().sum::<f32>().max(1e-6);
    let mut q = w.map(|v| (v / sum * 255.0).round() as i32);
    q[0] += 255 - q.iter().sum::<i32>();
    q.map(|v| v.clamp(0, 255) as u8)
}

fn read_joints(doc: &gltf::Document, blob: &[u8]) -> Vec<Joint> {
    let Some(skin) = doc.skins().next() else { return vec![] };
    let nodes: Vec<_> = skin.joints().collect();
    let order: Vec<usize> = nodes.iter().map(|n| n.index()).collect();
    let bind: Vec<Mat4> = skin
        .reader(|_| Some(blob))
        .read_inverse_bind_matrices()
        .map(|m| m.map(|m| Mat4::from_cols_array_2d(&m)).collect())
        .unwrap_or_default();
    let mut parent = vec![None; nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        for c in n.children() {
            if let Some(k) = order.iter().position(|&o| o == c.index()) {
                parent[k] = Some(i);
            }
        }
    }
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| Joint {
            name: n.name().unwrap_or("").to_string(),
            parent: parent[i],
            translation: n.transform().decomposed().0.into(),
            inverse_bind: bind.get(i).copied().unwrap_or(Mat4::IDENTITY),
        })
        .collect()
}

fn read_clips(doc: &gltf::Document, blob: &[u8]) -> Vec<Clip> {
    let Some(skin) = doc.skins().next() else { return vec![] };
    let order: Vec<usize> = skin.joints().map(|n| n.index()).collect();
    doc.animations()
        .map(|a| {
            let mut tracks: Vec<Track> = Vec::new();
            let mut duration = 0.0f32;
            for c in a.channels() {
                let Some(joint) = order.iter().position(|&o| o == c.target().node().index()) else { continue };
                let r = c.reader(|_| Some(blob));
                let (Some(times), Some(out)) = (r.read_inputs(), r.read_outputs()) else { continue };
                let times: Vec<f32> = times.collect();
                duration = duration.max(times.last().copied().unwrap_or(0.0));
                let k = tracks.iter().position(|t| t.joint == joint).unwrap_or_else(|| {
                    tracks.push(Track { joint, times: times.clone(), ..Default::default() });
                    tracks.len() - 1
                });
                match out {
                    ReadOutputs::Rotations(q) => tracks[k].rotations = q.into_f32().map(Quat::from_array).collect(),
                    ReadOutputs::Translations(t) => tracks[k].translations = t.map(Vec3::from).collect(),
                    ReadOutputs::Scales(s) => tracks[k].scales = s.map(Vec3::from).collect(),
                    ReadOutputs::MorphTargetWeights(_) => {}
                }
            }
            let looping = a.extras().as_ref().is_some_and(|e| e.get().contains("\"loop\":true"));
            Clip { name: a.name().unwrap_or("").to_string(), duration, looping, tracks }
        })
        .collect()
}
