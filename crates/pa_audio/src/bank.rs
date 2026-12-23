//! The recordings of the game and how each cue is meant to sound.

use anyhow::{Context, Result};
use lewton::inside_ogg::OggStreamReader;
use rayon::prelude::*;
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bus {
    Effects,
    Ambience,
    Interface,
}

/// One entry of `cues.json`, written by `tools/build_sounds.py`.
#[derive(Clone, Debug, Deserialize)]
pub struct CueInfo {
    pub files: Vec<String>,
    pub bus: Bus,
    pub gain: f32,
    /// Distance in metres at which it can no longer be heard.
    pub reach: f32,
    /// How many may sound at once.
    pub limit: usize,
    /// Least time between two starts, in seconds.
    pub gap: f32,
    /// Random change of pitch, as a share.
    pub vary: f32,
    pub looped: bool,
}

pub struct Clip {
    pub rate: u32,
    pub channels: usize,
    pub data: Vec<i16>,
}

impl Clip {
    pub fn frames(&self) -> usize {
        self.data.len() / self.channels
    }

    pub fn read(path: &Path) -> Result<Clip> {
        let mut r = open(path)?;
        let channels = r.ident_hdr.audio_channels as usize;
        let mut data = vec![];
        while let Some(p) = r.read_dec_packet_itl()? {
            data.extend(p);
        }
        // The last granule position says where the recording really ends.
        if let Some(end) = r.get_last_absgp() {
            data.truncate(end as usize * channels);
        }
        Ok(Clip {
            rate: r.ident_hdr.audio_sample_rate,
            channels,
            data,
        })
    }
}

pub fn open(path: &Path) -> Result<OggStreamReader<Cursor<Cow<'static, [u8]>>>> {
    OggStreamReader::new(Cursor::new(pa_files::read(path)?))
        .with_context(|| path.display().to_string())
}

pub struct Cue {
    pub info: CueInfo,
    pub clips: Vec<Arc<Clip>>,
}

#[derive(Default)]
pub struct Bank {
    pub cues: Vec<Cue>,
    names: HashMap<String, u16>,
}

impl Bank {
    /// Recordings that cannot be read are reported and left out; the game goes on without them.
    pub fn load(folder: &Path) -> Bank {
        let table: HashMap<String, CueInfo> = match pa_files::read(&folder.join("cues.json"))
            .and_then(|b| Ok(serde_json::from_slice(&b)?))
        {
            Ok(t) => t,
            Err(e) => {
                log::warn!("no sounds: {e:#}");
                return Bank::default();
            }
        };
        let mut table: Vec<_> = table.into_iter().collect();
        table.sort_by(|a, b| a.0.cmp(&b.0));
        let loaded: Vec<(String, Cue)> = table
            .into_par_iter()
            .map(|(name, info)| {
                let read = |f: &String| match Clip::read(&folder.join(f)) {
                    Ok(c) if c.frames() > 1 => Some(Arc::new(c)),
                    Ok(_) => None,
                    Err(e) => {
                        log::warn!("sound {f}: {e:#}");
                        None
                    }
                };
                let clips = info.files.iter().filter_map(read).collect();
                (name, Cue { info, clips })
            })
            .collect();
        let mut bank = Bank::default();
        for (name, cue) in loaded {
            bank.names.insert(name, bank.cues.len() as u16);
            bank.cues.push(cue);
        }
        bank
    }

    pub fn find(&self, name: &str) -> Option<u16> {
        self.names.get(name).copied()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.names.keys().map(String::as_str)
    }
}
