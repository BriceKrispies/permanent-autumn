//! A recorded run: its settings and every input, so that it can be played again without any player. A tape proves a
//! run: the simulation is a function of the seed and the inputs, and the hashes on the tape say where it must arrive.

use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use pa_sim::{Input, RunConfig, RunPhase, Sim};
use pa_world::stage_level;
use serde::{Deserialize, Serialize};

const MAGIC: &[u8; 8] = b"PALOG\0\0\x01";
/// Ticks between hashes: ten seconds.
const MARK: u64 = 600;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tape {
    /// Of the game. Another version may play the same inputs differently.
    pub version: String,
    pub config: RunConfig,
    /// Inputs and for how many ticks in a row each was given.
    pub inputs: Vec<(u32, Input)>,
    /// Hash of the state every ten seconds of inputs.
    pub marks: Vec<u64>,
    pub ticks: u64,
    pub end: u64,
    pub phase: RunPhase,
}

impl Tape {
    pub fn new(sim: &Sim) -> Tape {
        Tape {
            version: VERSION.into(),
            config: sim.state.config.clone(),
            inputs: vec![],
            marks: vec![],
            ticks: 0,
            end: sim.hash(),
            phase: sim.state.phase,
        }
    }

    /// Notes an input that was just given and what became of it.
    pub fn note(&mut self, i: &Input, sim: &Sim) {
        match self.inputs.last_mut() {
            Some((n, last)) if last == i => *n += 1,
            _ => self.inputs.push((1, *i)),
        }
        self.ticks += 1;
        if self.ticks.is_multiple_of(MARK) {
            self.marks.push(sim.hash());
        }
    }

    pub fn finish(&mut self, sim: &Sim) {
        self.end = sim.hash();
        self.phase = sim.state.phase;
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut out = MAGIC.to_vec();
        out.extend(bincode::serde::encode_to_vec(
            self,
            bincode::config::standard(),
        )?);
        std::fs::write(path, out).with_context(|| path.display().to_string())
    }

    pub fn load(path: &Path) -> Result<Tape> {
        let bytes = std::fs::read(path).with_context(|| path.display().to_string())?;
        let body = bytes
            .strip_prefix(MAGIC.as_slice())
            .context("not a recorded run")?;
        Ok(bincode::serde::decode_from_slice(body, bincode::config::standard())?.0)
    }

    /// Plays the inputs from the start and compares every hash. Returns where the run arrived.
    pub fn replay(&self) -> Result<Sim> {
        let mut sim = start(self.config.clone());
        let mut done = 0u64;
        for (n, i) in &self.inputs {
            for _ in 0..*n {
                advance(&mut sim, i);
                done += 1;
                if done.is_multiple_of(MARK) {
                    let k = (done / MARK) as usize - 1;
                    let want = self.marks.get(k).context("a hash is missing on the tape")?;
                    ensure!(
                        *want == sim.hash(),
                        "differs from the recording between {} s and {} s (recorded with version {}, this is {VERSION})",
                        done / 60 - 10,
                        done / 60,
                        self.version
                    );
                }
            }
        }
        if done != self.ticks || sim.hash() != self.end || sim.state.phase != self.phase {
            bail!("ends differently from the recording");
        }
        Ok(sim)
    }
}

pub fn start(config: RunConfig) -> Sim {
    let level = stage_level(config.seed, 0);
    Sim::new(config, level)
}

/// One tick, and the next region when the last one was left, as the game does it.
pub fn advance(sim: &mut Sim, i: &Input) {
    sim.step(i);
    if sim.state.phase == RunPhase::Leaving {
        let next = stage_level(sim.state.config.seed, sim.state.stage + 1);
        sim.enter_level(next);
    }
}
