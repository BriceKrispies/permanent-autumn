//! Texture arrays built from the painted PNG layers, with alpha-preserving mips for cutouts.

use crate::Gpu;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::path::Path;

pub struct Layered {
    pub width: u32,
    pub height: u32,
    /// Per layer, per mip.
    pub layers: Vec<Vec<Vec<u8>>>,
}

/// Loads every PNG in `dir` in name order. `coverage` keeps the alpha-tested area constant down the mip chain.
pub fn load(dir: &Path, half: bool, coverage: bool) -> Result<Layered> {
    let paths = pa_files::list(dir, "png")?;
    let loaded = paths
        .par_iter()
        .map(|p| {
            let im = image::load_from_memory(&pa_files::read(p)?).with_context(|| p.display().to_string())?.to_rgba8();
            let (w, h) = im.dimensions();
            Ok((w, h, mips(im.into_raw(), w, h, coverage)))
        })
        .collect::<Result<Vec<_>>>()?;
    let (w, h) = loaded.first().map(|l| (l.0, l.1)).context("no textures")?;
    anyhow::ensure!(loaded.iter().all(|l| (l.0, l.1) == (w, h)), "{}: layers differ in size", dir.display());
    let skip = usize::from(half);
    let layers = loaded.into_iter().map(|l| l.2.into_iter().skip(skip).collect()).collect();
    Ok(Layered { width: w >> skip, height: h >> skip, layers })
}

fn covered(a: &[u8], scale: f32) -> f32 {
    a.chunks_exact(4).filter(|p| p[3] as f32 * scale > 107.0).count() as f32 / (a.len() / 4) as f32
}

fn mips(base: Vec<u8>, w: u32, h: u32, coverage: bool) -> Vec<Vec<u8>> {
    let target = covered(&base, 1.0);
    let (mut w, mut h) = (w as usize, h as usize);
    let mut out = vec![base];
    while w > 1 && h > 1 {
        let src = out.last().expect("non-empty");
        let (nw, nh) = (w / 2, h / 2);
        let mut dst = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let at = |i: usize, j: usize| src[((y * 2 + j) * w + x * 2 + i) * 4 + c] as u32;
                    dst[(y * nw + x) * 4 + c] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
                }
            }
        }
        out.push(dst);
        (w, h) = (nw, nh);
    }
    if coverage {
        for m in &mut out[1..] {
            let (mut lo, mut hi) = (1.0, 4.0);
            for _ in 0..9 {
                let mid = (lo + hi) * 0.5;
                if covered(m, mid) < target { lo = mid } else { hi = mid }
            }
            m.chunks_exact_mut(4).for_each(|p| p[3] = (p[3] as f32 * lo).min(255.0) as u8);
        }
    }
    out
}

pub fn upload(gpu: &Gpu, label: &str, t: &Layered) -> wgpu::TextureView {
    let mip_count = t.layers[0].len() as u32;
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: t.width, height: t.height, depth_or_array_layers: t.layers.len() as u32 },
        mip_level_count: mip_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (l, mips) in t.layers.iter().enumerate() {
        for (m, data) in mips.iter().enumerate() {
            let (w, h) = ((t.width >> m).max(1), (t.height >> m).max(1));
            write(gpu, &tex, m as u32, l as u32, w, h, 4, data);
        }
    }
    tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}

#[allow(clippy::too_many_arguments)]
pub fn write(gpu: &Gpu, tex: &wgpu::Texture, mip: u32, layer: u32, w: u32, h: u32, texel: u32, data: &[u8]) {
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: mip, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All },
        data,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * texel), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}

pub fn simple(gpu: &Gpu, label: &str, format: wgpu::TextureFormat, w: u32, h: u32, texel: u32, data: &[u8]) -> wgpu::Texture {
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    write(gpu, &tex, 0, 0, w, h, texel, data);
    tex
}
