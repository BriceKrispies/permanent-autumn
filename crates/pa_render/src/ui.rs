//! Immediate-mode 2D batch: atlas images, glyphs and simple shapes, in output pixels.

use crate::{Gpu, textures};
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::Path;

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Quad {
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub color: [f32; 4],
    /// kind, rotation, parameter, unused
    pub p: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Face {
    Body,
    Title,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

struct Glyph {
    uv: [f32; 4],
    size: [f32; 2],
    offset: [f32; 2],
    advance: f32,
}

const GLYPHS: u32 = 2048;
const ATLAS: u32 = 4096;

/// Quads for one frame. Colours are sRGB with straight alpha.
#[derive(Default)]
pub struct UiBatch {
    pub quads: Vec<Quad>,
}

/// Image and glyph atlases; owns layout metrics so callers can measure text.
pub struct UiAtlas {
    fonts: Vec<fontdue::Font>,
    glyphs: BTreeMap<(Face, char, u32), Glyph>,
    pen: (u32, u32, u32),
    images: BTreeMap<String, ([f32; 4], [f32; 2])>,
    glyph_tex: wgpu::Texture,
    pub glyph_view: wgpu::TextureView,
    pub image_view: wgpu::TextureView,
}

impl UiAtlas {
    pub fn load(gpu: &Gpu, dir: &Path) -> Result<Self> {
        let font = |n: &str| -> Result<fontdue::Font> {
            let p = dir.join("fonts").join(n);
            let bytes = pa_files::read(&p)?;
            fontdue::Font::from_bytes(&bytes[..], fontdue::FontSettings::default()).map_err(|e| anyhow::anyhow!("{n}: {e}"))
        };
        let fonts = vec![font("body.ttf")?, font("title.ttf")?];
        let mut files = Vec::new();
        for p in pa_files::list(&dir.join("ui"), "png")? {
            let im = image::load_from_memory(&pa_files::read(&p)?).with_context(|| p.display().to_string())?.to_rgba8();
            files.push((p.file_stem().context("name")?.to_string_lossy().into_owned(), im));
        }
        files.sort_by_key(|(n, im)| (std::cmp::Reverse(im.height()), n.clone()));
        let mut sheet = image::RgbaImage::new(ATLAS, ATLAS);
        let (mut x, mut y, mut row) = (0, 0, 0);
        let mut images = BTreeMap::new();
        for (name, im) in files {
            let (w, h) = im.dimensions();
            if x + w > ATLAS {
                (x, y, row) = (0, y + row + 2, 0);
            }
            anyhow::ensure!(y + h <= ATLAS && w <= ATLAS, "UI atlas is full at {name}");
            image::imageops::replace(&mut sheet, &im, x as i64, y as i64);
            let k = ATLAS as f32;
            images.insert(name, ([x as f32 / k, y as f32 / k, (x + w) as f32 / k, (y + h) as f32 / k], [w as f32, h as f32]));
            x += w + 2;
            row = row.max(h);
        }
        let img = textures::simple(gpu, "ui images", wgpu::TextureFormat::Rgba8Unorm, ATLAS, ATLAS, 4, &sheet);
        let glyph_tex = textures::simple(gpu, "ui glyphs", wgpu::TextureFormat::R8Unorm, GLYPHS, GLYPHS, 1, &vec![0; (GLYPHS * GLYPHS) as usize]);
        Ok(UiAtlas {
            fonts,
            glyphs: BTreeMap::new(),
            pen: (0, 0, 0),
            images,
            glyph_view: glyph_tex.create_view(&Default::default()),
            image_view: img.create_view(&Default::default()),
            glyph_tex,
        })
    }

    pub fn image_size(&self, name: &str) -> Option<[f32; 2]> {
        self.images.get(name).map(|i| i.1)
    }

    fn glyph(&mut self, gpu: &Gpu, face: Face, c: char, px: u32) -> &Glyph {
        if !self.glyphs.contains_key(&(face, c, px)) {
            let (m, data) = self.fonts[face as usize].rasterize(c, px as f32);
            let (w, h) = (m.width as u32, m.height as u32);
            if self.pen.0 + w + 1 > GLYPHS {
                self.pen = (0, self.pen.1 + self.pen.2 + 1, 0);
            }
            if self.pen.1 + h + 1 > GLYPHS {
                // Full: start again. Every glyph still on screen is re-rasterised on its next use.
                self.glyphs.clear();
                self.pen = (0, 0, 0);
            }
            let (x, y) = (self.pen.0, self.pen.1);
            if w > 0 && h > 0 {
                gpu.queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &self.glyph_tex, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
                    &data,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w), rows_per_image: Some(h) },
                    wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                );
            }
            self.pen = (x + w + 1, y, self.pen.2.max(h));
            let k = GLYPHS as f32;
            let g = Glyph {
                uv: [x as f32 / k, y as f32 / k, (x + w) as f32 / k, (y + h) as f32 / k],
                size: [w as f32, h as f32],
                offset: [m.xmin as f32, -(m.ymin as f32) - h as f32],
                advance: m.advance_width,
            };
            self.glyphs.insert((face, c, px), g);
        }
        &self.glyphs[&(face, c, px)]
    }

    pub fn measure(&self, face: Face, px: f32, text: &str) -> f32 {
        let px = px.round().max(1.0);
        text.chars().map(|c| self.fonts[face as usize].metrics(c, px).advance_width).sum()
    }

    /// Breaks text at spaces so that no line is wider than `width`.
    pub fn wrap(&self, face: Face, px: f32, width: f32, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if self.measure(face, px, &next) > width && !line.is_empty() {
                    out.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = next;
                }
            }
            out.push(line);
        }
        out
    }
}

impl UiBatch {
    fn push(&mut self, kind: f32, r: Rect, uv: [f32; 4], color: [f32; 4], rotation: f32, param: f32) {
        self.quads.push(Quad { rect: [r.x, r.y, r.w, r.h], uv, color, p: [kind, rotation, param, 0.0] });
    }

    pub fn fill(&mut self, r: Rect, color: [f32; 4]) {
        self.push(0.0, r, [0.0; 4], color, 0.0, 0.0);
    }

    pub fn image(&mut self, atlas: &UiAtlas, name: &str, r: Rect, color: [f32; 4]) {
        self.image_rotated(atlas, name, r, color, 0.0);
    }

    pub fn image_rotated(&mut self, atlas: &UiAtlas, name: &str, r: Rect, color: [f32; 4], rotation: f32) {
        if let Some((uv, _)) = atlas.images.get(name) {
            self.push(1.0, r, *uv, color, rotation, 0.0);
        } else {
            log::warn!("no UI image '{name}'");
        }
    }

    /// The left `t` of an image, for bars.
    pub fn image_part(&mut self, atlas: &UiAtlas, name: &str, r: Rect, t: f32, color: [f32; 4]) {
        if let Some((uv, _)) = atlas.images.get(name) {
            let t = t.clamp(0.0, 1.0);
            self.push(1.0, Rect { w: r.w * t, ..r }, [uv[0], uv[1], uv[0] + (uv[2] - uv[0]) * t, uv[3]], color, 0.0, 0.0);
        }
    }

    /// Nine-slice panel: `border` in image pixels is drawn at `border * scale` output pixels.
    pub fn panel(&mut self, atlas: &UiAtlas, name: &str, r: Rect, border: f32, scale: f32, color: [f32; 4]) {
        let Some((uv, size)) = atlas.images.get(name) else {
            log::warn!("no UI image '{name}'");
            return;
        };
        let b = (border * scale).min(r.w * 0.5).min(r.h * 0.5);
        let (bu, bv) = (border / size[0] * (uv[2] - uv[0]), border / size[1] * (uv[3] - uv[1]));
        let xs = [r.x, r.x + b, r.x + r.w - b, r.x + r.w];
        let ys = [r.y, r.y + b, r.y + r.h - b, r.y + r.h];
        let us = [uv[0], uv[0] + bu, uv[2] - bu, uv[2]];
        let vs = [uv[1], uv[1] + bv, uv[3] - bv, uv[3]];
        for j in 0..3 {
            for i in 0..3 {
                let q = Rect::new(xs[i], ys[j], xs[i + 1] - xs[i], ys[j + 1] - ys[j]);
                if q.w > 0.0 && q.h > 0.0 {
                    self.push(1.0, q, [us[i], vs[j], us[i + 1], vs[j + 1]], color, 0.0, 0.0);
                }
            }
        }
    }

    /// Clockwise pie from twelve o'clock covering fraction `t`.
    pub fn sweep(&mut self, r: Rect, t: f32, color: [f32; 4]) {
        self.push(3.0, r, [0.0; 4], color, 0.0, t);
    }

    /// Window of the map texture, in map UV, clipped to a circle.
    pub fn map(&mut self, r: Rect, uv: [f32; 4], color: [f32; 4]) {
        self.push(4.0, r, uv, color, 0.0, 0.0);
    }

    pub fn ring(&mut self, r: Rect, thickness: f32, color: [f32; 4]) {
        self.push(5.0, r, [0.0; 4], color, 0.0, thickness);
    }

    /// Draws one line; `y` is the baseline. Returns the advance width.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, gpu: &Gpu, atlas: &mut UiAtlas, face: Face, px: f32, x: f32, y: f32, align: Align, color: [f32; 4], text: &str) -> f32 {
        let px = px.round().max(1.0);
        let w = atlas.measure(face, px, text);
        let mut pen = x - match align {
            Align::Left => 0.0,
            Align::Center => w * 0.5,
            Align::Right => w,
        };
        for c in text.chars() {
            let g = atlas.glyph(gpu, face, c, px as u32);
            if g.size[0] > 0.0 {
                let r = Rect::new((pen + g.offset[0]).round(), (y + g.offset[1]).round(), g.size[0], g.size[1]);
                let uv = g.uv;
                self.push(2.0, r, uv, color, 0.0, 0.0);
            }
            pen += atlas.glyphs[&(face, c, px as u32)].advance;
        }
        w
    }
}
