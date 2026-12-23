//! Sound: recordings, a mixer with positions, echo and limits, streamed music, and the device.
//!
//! Music is supplied by the owner of the project as Ogg Vorbis files; see `Audio::music`. Without
//! them, and without a sound device, everything else works the same.

pub mod bank;
pub mod mixer;

pub use bank::{Bank, Bus, Clip};
pub use mixer::{Ears, Hold, Mixer, Order, Play, Stream, Volumes};

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use glam::Vec3;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel, sync_channel};
use std::sync::{Arc, Mutex};
use web_time::{Duration, Instant};

pub struct Audio {
    pub bank: Arc<Bank>,
    orders: Sender<Order>,
    /// Kept beside the device, so that sound survives a change of headphones.
    mixer: Arc<Mutex<Mixer>>,
    device: Option<cpal::Stream>,
    lost: Arc<AtomicBool>,
    retry: Option<Instant>,
    live: bool,
    holds: Vec<Hold>,
    folders: Vec<PathBuf>,
    tune: Option<PathBuf>,
    volumes: Volumes,
    rate: u32,
}

impl Audio {
    /// `live` opens the sound device; otherwise `render` produces the sound. Music is looked for in `folders`.
    pub fn new(sounds: &Path, folders: Vec<PathBuf>, live: bool) -> Audio {
        let bank = Arc::new(Bank::load(sounds));
        let rate = 48000;
        let (orders, inbox) = channel();
        let mut a = Audio {
            mixer: Arc::new(Mutex::new(Mixer::new(bank.clone(), inbox, rate))),
            bank,
            orders,
            device: None,
            lost: Arc::default(),
            retry: None,
            live,
            holds: vec![],
            folders,
            tune: None,
            volumes: Volumes::default(),
            rate,
        };
        if live {
            a.connect();
        }
        a
    }

    fn connect(&mut self) {
        self.lost.store(false, Ordering::Relaxed);
        self.device = match self.open() {
            Ok(s) => Some(s),
            Err(e) => {
                log::warn!("no sound device: {e:#}");
                None
            }
        };
        self.retry = self
            .device
            .is_none()
            .then(|| Instant::now() + Duration::from_secs(5));
    }

    fn open(&mut self) -> Result<cpal::Stream> {
        let device = cpal::default_host()
            .default_output_device()
            .context("none is connected")?;
        let config = device.default_output_config()?;
        let rate = config.sample_rate().0;
        if rate != self.rate {
            let (orders, inbox) = channel();
            self.orders = orders;
            self.rate = rate;
            self.mixer = Arc::new(Mutex::new(Mixer::new(self.bank.clone(), inbox, rate)));
            self.tune = None;
            self.send(Order::Volumes(self.volumes));
        }
        let c: cpal::StreamConfig = config.clone().into();
        let stream = match config.sample_format() {
            SampleFormat::F32 => self.build::<f32>(&device, &c)?,
            SampleFormat::I16 => self.build::<i16>(&device, &c)?,
            SampleFormat::I32 => self.build::<i32>(&device, &c)?,
            SampleFormat::U16 => self.build::<u16>(&device, &c)?,
            other => anyhow::bail!("samples of type {other} are not supported"),
        };
        stream.play()?;
        Ok(stream)
    }

    fn build<T: SizedSample + FromSample<f32>>(
        &self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
    ) -> Result<cpal::Stream> {
        let ch = config.channels as usize;
        let mixer = self.mixer.clone();
        let lost = self.lost.clone();
        let mut buffer = vec![];
        Ok(device.build_output_stream(
            config,
            move |out: &mut [T], _| {
                buffer.resize(out.len() / ch * 2, 0.0f32);
                // Only this callback locks the mixer while the device is open.
                match mixer.try_lock() {
                    Ok(mut m) => m.render(&mut buffer),
                    Err(_) => buffer.fill(0.0),
                }
                for (o, b) in out.chunks_mut(ch).zip(buffer.chunks(2)) {
                    for (i, s) in o.iter_mut().enumerate() {
                        *s = T::from_sample(match (ch, i) {
                            (1, _) => (b[0] + b[1]) * 0.5,
                            (_, 0 | 1) => b[i],
                            _ => 0.0,
                        });
                    }
                }
            },
            move |e| {
                log::warn!("sound device: {e}");
                lost.store(true, Ordering::Relaxed);
            },
            None,
        )?)
    }

    fn send(&self, o: Order) {
        // Nobody would read the orders without a device.
        if self.device.is_some() || !self.live {
            drop(self.orders.send(o));
        }
    }

    pub fn play(&self, cue: &str, at: Option<Vec3>, gain: f32, pitch: f32) {
        match self.bank.find(cue) {
            Some(cue) => self.send(Order::Play(Play {
                cue,
                at,
                gain,
                pitch,
            })),
            None => log::debug!("no sound called {cue}"),
        }
    }

    /// Keeps a sound going until a frame passes without this call.
    pub fn hold(&mut self, key: u64, cue: &str, at: Option<Vec3>, gain: f32, pitch: f32) {
        if let Some(cue) = self.bank.find(cue) {
            self.holds.push(Hold {
                key,
                play: Play {
                    cue,
                    at,
                    gain,
                    pitch,
                },
            });
        }
    }

    /// Ends the frame: hands over the ears and all held sounds, and looks after the device.
    pub fn frame(&mut self, ears: Ears) {
        if self.live
            && (self.lost.load(Ordering::Relaxed) || self.retry.is_some_and(|t| t < Instant::now()))
        {
            self.device = None;
            self.connect();
        }
        let holds = std::mem::take(&mut self.holds);
        self.send(Order::Frame(ears, holds));
    }

    pub fn volumes(&mut self, v: Volumes) {
        self.volumes = v;
        self.send(Order::Volumes(v));
    }

    pub fn clear(&self) {
        self.send(Order::Clear);
    }

    /// Plays the first of these pieces that exists as `<name>.ogg` in a music folder, or none, and fades
    /// from whatever plays now. The same piece goes on undisturbed.
    pub fn music(&mut self, names: &[&str], fade: f32) {
        let found = names.iter().find_map(|n| {
            let file = format!("{n}.ogg");
            self.folders
                .iter()
                .map(|f| f.join(&file))
                .find(|p| pa_files::exists(p))
        });
        if found == self.tune || (self.live && self.device.is_none()) {
            return;
        }
        let stream = found.as_ref().and_then(|p| match stream(p) {
            Ok(s) => Some(s),
            Err(e) => {
                log::warn!("music {}: {e:#}", p.display());
                None
            }
        });
        self.tune = found;
        self.send(Order::Music(stream, fade));
    }

    /// Sound of the next frames, for an `Audio` without a device.
    pub fn render(&self, out: &mut [f32]) -> usize {
        let mut m = self.mixer.lock().expect("the mixer does not panic");
        m.render(out);
        m.sounding()
    }
}

/// Decodes a piece of music in a thread, over and over, a few pieces ahead of its listener.
fn stream(path: &Path) -> Result<Stream> {
    let mut reader = bank::open(path)?;
    let (rate, channels) = (
        reader.ident_hdr.audio_sample_rate,
        reader.ident_hdr.audio_channels as usize,
    );
    let (send, pieces) = sync_channel(24);
    let path = path.to_owned();
    std::thread::Builder::new()
        .name("music".into())
        .spawn(move || {
            loop {
                let mut any = false;
                while let Ok(Some(p)) = reader.read_dec_packet_itl() {
                    if !p.is_empty() {
                        any = true;
                        if send.send(p).is_err() {
                            return;
                        }
                    }
                }
                match bank::open(&path) {
                    Ok(r) if any => reader = r,
                    _ => return,
                }
            }
        })?;
    Ok(Stream {
        pieces,
        channels,
        rate,
    })
}
