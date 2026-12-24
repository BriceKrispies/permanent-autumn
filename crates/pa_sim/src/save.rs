//! Saving a run: a header with version and checksum, then the state.

use std::fmt;

use bincode::config::Configuration;
use bincode::enc::write::Writer;
use bincode::error::EncodeError;
use pa_world::{Level, RegionId};
use serde::Serialize;

use crate::sim::Sim;
use crate::state::SimState;

const MAGIC: [u8; 4] = *b"PAUT";
/// Raised whenever the layout of `SimState` changes.
pub const SAVE_VERSION: u32 = 12;
const HEADER: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    NotASave,
    /// Written by another version of the game.
    Version(u32),
    /// The contents do not match their checksum.
    Corrupt,
    /// Intact but not understood.
    Unreadable(String),
    /// The level handed in is not the one the run was saved in.
    WrongLevel {
        region: RegionId,
        seed: u64,
    },
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SaveError::NotASave => write!(f, "this is not a Permanent Autumn save"),
            SaveError::Version(v) => write!(
                f,
                "the save has version {v}, this game reads version {SAVE_VERSION}"
            ),
            SaveError::Corrupt => write!(f, "the save is damaged"),
            SaveError::Unreadable(why) => write!(f, "the save cannot be read: {why}"),
            SaveError::WrongLevel { region, seed } => {
                write!(f, "the save belongs to {} with seed {seed}", region.name())
            }
        }
    }
}

impl std::error::Error for SaveError {}

fn format() -> Configuration {
    bincode::config::standard()
}

/// 64-bit FNV-1a, fed by the serializer directly so that hashing a state allocates nothing.
pub(crate) struct StateHasher(u64);

impl StateHasher {
    fn new() -> StateHasher {
        StateHasher(0xcbf2_9ce4_8422_2325)
    }

    fn absorb(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn of(bytes: &[u8]) -> u64 {
        let mut h = StateHasher::new();
        h.absorb(bytes);
        h.0
    }

    pub fn digest(value: &impl Serialize) -> u64 {
        let mut h = StateHasher::new();
        bincode::serde::encode_into_writer(value, &mut h, format())
            .expect("plain data always serializes");
        h.0
    }
}

impl Writer for &mut StateHasher {
    fn write(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        self.absorb(bytes);
        Ok(())
    }
}

/// Which level a save needs, read without loading it: (region, seed, stage).
pub fn peek(bytes: &[u8]) -> Result<(RegionId, u64, u32), SaveError> {
    let s = decode(bytes)?;
    Ok((s.region, s.level_seed, s.stage))
}

fn decode(bytes: &[u8]) -> Result<SimState, SaveError> {
    if bytes.len() < HEADER || bytes[..4] != MAGIC {
        return Err(SaveError::NotASave);
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes"));
    if version != SAVE_VERSION {
        return Err(SaveError::Version(version));
    }
    let checksum = u64::from_le_bytes(bytes[8..16].try_into().expect("eight bytes"));
    let body = &bytes[HEADER..];
    if StateHasher::of(body) != checksum {
        return Err(SaveError::Corrupt);
    }
    let (state, _) = bincode::serde::decode_from_slice::<SimState, _>(body, format())
        .map_err(|e| SaveError::Unreadable(e.to_string()))?;
    Ok(state)
}

impl Sim {
    pub fn save(&self) -> Vec<u8> {
        let body = bincode::serde::encode_to_vec(&self.state, format())
            .expect("plain data always serializes");
        let mut out = Vec::with_capacity(HEADER + body.len());
        out.extend(MAGIC);
        out.extend(SAVE_VERSION.to_le_bytes());
        out.extend(StateHasher::of(&body).to_le_bytes());
        out.extend(body);
        out
    }

    /// Resumes a run in the level it was saved in; `peek` tells which one that is.
    pub fn load(bytes: &[u8], level: Level) -> Result<Sim, SaveError> {
        let state = decode(bytes)?;
        let mut level = level;
        crate::legacy::furnish(&mut level, &state.config.legacy, state.stage);
        let same = state.region == level.region
            && state.level_seed == level.seed
            && state.sites.len() == level.sites.len();
        if !same {
            return Err(SaveError::WrongLevel {
                region: state.region,
                seed: state.level_seed,
            });
        }
        Ok(Sim::assemble(state, level))
    }
}
