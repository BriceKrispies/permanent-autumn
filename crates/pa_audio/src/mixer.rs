//! Turns playing voices into stereo sound. Knows nothing of devices, so it also runs into a file.

use crate::bank::{Bank, Bus, Clip};
use glam::Vec3;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

const VOICES: usize = 56;
/// Gains are recomputed this often, in frames.
const BLOCK: usize = 128;

#[derive(Clone, Copy, Debug)]
pub struct Volumes {
    pub master: f32,
    pub effects: f32,
    pub ambience: f32,
    pub interface: f32,
    pub music: f32,
}

impl Default for Volumes {
    fn default() -> Self {
        Volumes {
            master: 0.8,
            effects: 1.0,
            ambience: 0.8,
            interface: 0.8,
            music: 0.7,
        }
    }
}

/// Where the player's ears are and what surrounds them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ears {
    pub at: Vec3,
    pub right: Vec3,
    /// How much the place echoes, 0 to 1.
    pub echo: f32,
    /// World sounds sink behind a menu, 0 to 1.
    pub hush: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub cue: u16,
    /// None sounds in the player's head.
    pub at: Option<Vec3>,
    pub gain: f32,
    pub pitch: f32,
}

/// A sound that goes on for as long as it is held every frame under the same key.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub key: u64,
    pub play: Play,
}

pub enum Order {
    Play(Play),
    /// The complete list of held sounds; anything missing fades away.
    Frame(Ears, Vec<Hold>),
    Volumes(Volumes),
    /// The next piece of music, or none, faded over seconds.
    Music(Option<Stream>, f32),
    /// Everything in the world ends, as on leaving a run.
    Clear,
}

/// Music arriving in pieces from its decoder.
pub struct Stream {
    pub pieces: Receiver<Vec<i16>>,
    pub channels: usize,
    pub rate: u32,
}

struct Tune {
    stream: Stream,
    piece: Vec<i16>,
    at: f64,
    gain: f32,
    /// Change of gain per frame.
    slope: f32,
    over: bool,
}

struct Voice {
    cue: u16,
    clip: Arc<Clip>,
    bus: Bus,
    at: Option<Vec3>,
    reach: f32,
    looped: bool,
    key: Option<u64>,
    held: bool,
    pos: f64,
    step: f64,
    gain: f32,
    /// Fades held sounds in and out.
    swell: f32,
    now: [f32; 2],
    dull: f32,
    low: [f32; 2],
    /// How loud it reached the ears last, to decide who must go.
    heard: f32,
    age: u64,
}

pub struct Mixer {
    bank: Arc<Bank>,
    orders: Receiver<Order>,
    rate: f32,
    voices: Vec<Voice>,
    tunes: Vec<Tune>,
    ears: Ears,
    hush: f32,
    echo: f32,
    volumes: Volumes,
    last: Vec<(u64, usize)>,
    clock: u64,
    chance: u32,
    room: Room,
    squeeze: f32,
}

impl Mixer {
    pub fn new(bank: Arc<Bank>, orders: Receiver<Order>, rate: u32) -> Mixer {
        Mixer {
            last: vec![(0, usize::MAX); bank.cues.len()],
            bank,
            orders,
            rate: rate as f32,
            voices: Vec::with_capacity(VOICES + 1),
            tunes: vec![],
            ears: Ears {
                right: Vec3::X,
                ..Default::default()
            },
            hush: 0.0,
            echo: 0.0,
            volumes: Volumes::default(),
            clock: 1 << 20,
            chance: 0x9e37_79b9,
            room: Room::new(rate as f32),
            squeeze: 1.0,
        }
    }

    pub fn sounding(&self) -> usize {
        self.voices.len()
    }

    fn roll(&mut self) -> f32 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 17;
        self.chance ^= self.chance << 5;
        (self.chance >> 8) as f32 / (1u32 << 24) as f32
    }

    fn start(&mut self, p: Play, key: Option<u64>) {
        let bank = self.bank.clone();
        let Some(cue) = bank.cues.get(p.cue as usize) else {
            return;
        };
        let info = &cue.info;
        let n = cue.clips.len();
        let i = p.cue as usize;
        if n == 0 {
            return;
        }
        if key.is_none() {
            let since = (self.clock - self.last[i].0) as f32 / self.rate;
            if self.last[i].0 > 0 && since < info.gap {
                return;
            }
            if p.at
                .is_some_and(|a| a.distance_squared(self.ears.at) > info.reach * info.reach)
            {
                return;
            }
            // The oldest of the same kind makes room for the new one.
            let same = || self.voices.iter().enumerate().filter(|v| v.1.cue == p.cue);
            if same().count() >= info.limit
                && let Some((old, _)) = same().min_by_key(|v| v.1.age)
            {
                self.voices[old].held = false;
                self.voices[old].key = Some(u64::MAX);
            }
        }
        let mut pick = (self.roll() * n as f32) as usize % n;
        if n > 1 && pick == self.last[i].1 {
            pick = (pick + 1) % n;
        }
        self.last[i] = (self.clock, pick);
        let clip = cue.clips[pick].clone();
        let vary = 1.0 + (self.roll() * 2.0 - 1.0) * info.vary;
        let looped = info.looped;
        let pos = if looped {
            f64::from(self.roll()) * (clip.frames() - 1) as f64
        } else {
            0.0
        };
        self.voices.push(Voice {
            cue: p.cue,
            step: f64::from(clip.rate) / f64::from(self.rate) * f64::from(p.pitch * vary),
            clip,
            bus: info.bus,
            at: p.at,
            reach: info.reach,
            looped,
            key,
            held: true,
            pos,
            gain: info.gain * p.gain,
            swell: if key.is_some() { 0.0 } else { 1.0 },
            now: [f32::NAN; 2],
            dull: 1.0,
            low: [0.0; 2],
            heard: 1.0,
            age: self.clock,
        });
        if self.voices.len() > VOICES
            && let Some(quiet) = (0..self.voices.len() - 1)
                .min_by(|a, b| self.voices[*a].heard.total_cmp(&self.voices[*b].heard))
        {
            self.voices.swap_remove(quiet);
        }
    }

    fn obey(&mut self) {
        while let Ok(o) = self.orders.try_recv() {
            match o {
                Order::Play(p) => self.start(p, None),
                Order::Volumes(v) => self.volumes = v,
                Order::Clear => self.voices.retain(|v| v.bus == Bus::Interface),
                Order::Music(next, fade) => {
                    let slope = 1.0 / (fade.max(0.05) * self.rate);
                    for t in &mut self.tunes {
                        t.slope = -slope;
                    }
                    if let Some(stream) = next {
                        self.tunes.push(Tune {
                            stream,
                            piece: vec![],
                            at: 0.0,
                            gain: 0.0,
                            slope,
                            over: false,
                        });
                    }
                }
                Order::Frame(ears, holds) => {
                    self.ears = ears;
                    for v in &mut self.voices {
                        if v.key.is_some() {
                            v.held = false;
                        }
                    }
                    for h in holds {
                        let gain = self
                            .bank
                            .cues
                            .get(h.play.cue as usize)
                            .map_or(0.0, |c| c.info.gain);
                        let old = self
                            .voices
                            .iter_mut()
                            .find(|v| v.key == Some(h.key) && v.cue == h.play.cue);
                        if let Some(v) = old {
                            v.held = true;
                            v.at = h.play.at;
                            v.gain = gain * h.play.gain;
                            v.step = f64::from(v.clip.rate) / f64::from(self.rate)
                                * f64::from(h.play.pitch);
                        } else {
                            self.start(h.play, Some(h.key));
                        }
                    }
                }
            }
        }
    }

    /// Fills interleaved stereo.
    pub fn render(&mut self, out: &mut [f32]) {
        self.obey();
        for block in out.chunks_mut(BLOCK * 2) {
            self.block(block);
        }
    }

    fn block(&mut self, out: &mut [f32]) {
        let n = out.len() / 2;
        let mut dry = [0.0f32; BLOCK * 2];
        let mut send = [0.0f32; BLOCK];
        let ease = n as f32 / self.rate;
        self.hush += (self.ears.hush - self.hush) * (ease * 6.0).min(1.0);
        self.echo += (self.ears.echo - self.echo) * (ease * 1.5).min(1.0);
        let world = 1.0 - self.hush * 0.75;
        let (ears, volumes) = (self.ears, self.volumes);
        for v in &mut self.voices {
            let bus = match v.bus {
                Bus::Effects => volumes.effects * world,
                Bus::Ambience => volumes.ambience * world,
                Bus::Interface => volumes.interface,
            };
            if v.key.is_some() {
                // Replaced one-shots carry a key no one holds and end quickly.
                let speed = if v.key == Some(u64::MAX) { 12.0 } else { 2.5 };
                let to = f32::from(v.held);
                v.swell += (to - v.swell).clamp(-ease * speed, ease * speed);
            }
            let (mut near, mut pan, mut dull) = (1.0, 0.0, 1.0);
            if let Some(at) = v.at {
                let off = at - ears.at;
                let d = off.length();
                let share = (d / v.reach).min(1.0);
                near = (1.0 - share).powi(2) / (1.0 + d * 0.06);
                pan = off.dot(ears.right) / d.max(1.5) * 0.85;
                // Air and leaves swallow the brightness of far sounds.
                dull = 1.0 - 0.85 * share.sqrt() * (d / 60.0).min(1.0).sqrt();
            }
            let g = v.gain * bus * near * v.swell;
            v.heard = g;
            let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
            let aim = [g * angle.cos() * 1.414, g * angle.sin() * 1.414];
            if v.now[0].is_nan() {
                v.now = aim;
                v.dull = dull;
            }
            let slope = [
                (aim[0] - v.now[0]) / n as f32,
                (aim[1] - v.now[1]) / n as f32,
            ];
            v.dull += (dull - v.dull) * 0.2;
            let wet = match v.bus {
                Bus::Effects => 0.5,
                Bus::Ambience => 0.15,
                Bus::Interface => 0.0,
            };
            let (c, frames) = (&v.clip, v.clip.frames());
            for i in 0..n {
                let a = v.pos as usize;
                if a + 1 >= frames && !v.looped {
                    v.pos = frames as f64;
                    break;
                }
                let t = (v.pos - a as f64) as f32;
                let b = if a + 1 >= frames { 0 } else { a + 1 };
                for ch in 0..2 {
                    let k = ch.min(c.channels - 1);
                    let (x, y) = (
                        f32::from(c.data[a * c.channels + k]),
                        f32::from(c.data[b * c.channels + k]),
                    );
                    let s = (x + (y - x) * t) / 32768.0;
                    v.low[ch] += (s - v.low[ch]) * v.dull;
                    v.now[ch] += slope[ch];
                    let s = v.low[ch] * v.now[ch];
                    dry[i * 2 + ch] += s;
                    send[i] += s * wet;
                }
                v.pos += v.step;
                if v.looped && v.pos >= frames as f64 {
                    v.pos %= frames as f64;
                }
            }
        }
        self.voices.retain(|v| {
            (v.looped || v.pos < v.clip.frames() as f64)
                && (v.key.is_none() || v.held || v.swell > 0.0)
        });
        let level = volumes.music * (1.0 - self.hush * 0.4) * 0.8;
        for t in &mut self.tunes {
            t.add(&mut dry[..n * 2], self.rate, level);
        }
        self.tunes
            .retain(|t| !t.over && (t.slope > 0.0 || t.gain > 0.0));
        self.room.add(&send[..n], &mut dry[..n * 2], self.echo);
        // A fast limiter keeps thirty explosions from tearing the speakers.
        let peak = dry[..n * 2].iter().fold(0.0f32, |m, s| m.max(s.abs())) * volumes.master;
        let want = if peak > 0.9 { 0.9 / peak } else { 1.0 };
        let from = self.squeeze;
        self.squeeze = if want < from {
            want
        } else {
            from + (want - from) * (ease * 5.0).min(1.0)
        };
        for i in 0..n {
            let g = from + (self.squeeze - from) * ((i + 1) as f32 / 24.0).min(1.0);
            for ch in 0..2 {
                out[i * 2 + ch] = (dry[i * 2 + ch] * volumes.master * g).clamp(-1.0, 1.0);
            }
        }
        self.clock += n as u64;
    }
}

impl Tune {
    fn add(&mut self, out: &mut [f32], rate: f32, level: f32) {
        let ch = self.stream.channels;
        for frame in out.chunks_mut(2) {
            while self.at as usize + 1 >= self.piece.len() / ch {
                // The last frame stays for interpolation across the seam.
                let keep = self.piece.len().saturating_sub(ch);
                self.at -= (keep / ch) as f64;
                self.piece.drain(..keep);
                match self.stream.pieces.try_recv() {
                    Ok(p) => self.piece.extend(p),
                    // A decoder that lags leaves a gap rather than holding up the device.
                    Err(std::sync::mpsc::TryRecvError::Empty) => return,
                    Err(_) => {
                        self.over = true;
                        return;
                    }
                }
            }
            let (a, t) = (self.at as usize, self.at.fract() as f32);
            self.gain = (self.gain + self.slope).clamp(0.0, 1.0);
            for (k, o) in frame.iter_mut().enumerate() {
                let k = k.min(ch - 1);
                let (x, y) = (
                    f32::from(self.piece[a * ch + k]),
                    f32::from(self.piece[(a + 1) * ch + k]),
                );
                *o += (x + (y - x) * t) / 32768.0 * self.gain * level;
            }
            self.at += f64::from(self.stream.rate) / f64::from(rate);
        }
    }
}

/// A small echoing space: parallel combs into all-passes, slightly different for each ear.
struct Room {
    combs: Vec<(Vec<f32>, usize, f32)>,
    passes: Vec<(Vec<f32>, usize)>,
}

impl Room {
    fn new(rate: f32) -> Room {
        let line = |ms: f32| vec![0.0; (ms * rate / 1000.0) as usize];
        let combs = [31.1, 36.7, 41.3, 45.9, 32.3, 37.9, 42.7, 47.1];
        let passes = [5.3, 1.7, 5.7, 1.9];
        Room {
            combs: combs.iter().map(|ms| (line(*ms), 0, 0.0)).collect(),
            passes: passes.iter().map(|ms| (line(*ms), 0)).collect(),
        }
    }

    fn add(&mut self, send: &[f32], out: &mut [f32], echo: f32) {
        let back = 0.72 + 0.2 * echo;
        for (i, x) in send.iter().enumerate() {
            for ear in 0..2 {
                let mut y = 0.0;
                for (line, at, low) in &mut self.combs[ear * 4..ear * 4 + 4] {
                    let old = line[*at];
                    *low += (old - *low) * 0.45;
                    line[*at] = x + *low * back + 1e-20;
                    *at = (*at + 1) % line.len();
                    y += old;
                }
                for (line, at) in &mut self.passes[ear * 2..ear * 2 + 2] {
                    let old = line[*at];
                    let fed = y + old * 0.5;
                    line[*at] = fed;
                    y = old - fed * 0.5;
                    *at = (*at + 1) % line.len();
                }
                out[i * 2 + ear] += y * 0.22 * echo;
            }
        }
    }
}
