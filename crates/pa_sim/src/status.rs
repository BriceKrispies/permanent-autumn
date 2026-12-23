//! Status effects carried by enemies and by the player.

use serde::{Deserialize, Serialize};

use crate::chain::{ProcChain, Source};
use crate::math::ticks;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum StatusKind {
    /// Damage over time; the strongest application wins.
    Burn,
    /// Damage over time; applications add up.
    Poison,
    /// Slows; enough of it freezes solid.
    Frost,
    /// Damage over time that doubles while the victim moves.
    Bleed,
    /// Victims flee.
    Fear,
    /// Victims cannot move.
    Root,
    /// Victims fight for the other side.
    Charm,
    /// Victims take more damage, critical hits most of all.
    Brittle,
}

impl StatusKind {
    pub const ALL: [StatusKind; 8] = [
        Self::Burn,
        Self::Poison,
        Self::Frost,
        Self::Bleed,
        Self::Fear,
        Self::Root,
        Self::Charm,
        Self::Brittle,
    ];

    pub fn deals_damage(self) -> bool {
        matches!(self, Self::Burn | Self::Poison | Self::Bleed)
    }
}

/// Interval between damage pulses of a status.
pub const STATUS_PULSE: u32 = 30;
/// Frost of this strength freezes.
pub const FREEZE_AT: f32 = 5.0;
/// Poison never adds up beyond this many times its strongest single application.
const POISON_LAYERS: f32 = 12.0;

/// A status as it is dealt: `power` is damage per second for damaging kinds and layers for the others.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StatusHit {
    pub kind: StatusKind,
    pub seconds: f32,
    pub power: f32,
}

impl StatusHit {
    pub const fn new(kind: StatusKind, seconds: f32, power: f32) -> StatusHit {
        StatusHit {
            kind,
            seconds,
            power,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Status {
    pub power: f32,
    /// Strongest single application; the poison ceiling is measured against it.
    pub peak: f32,
    pub ticks: u32,
    pub clock: u32,
    pub source: Source,
    pub chain: ProcChain,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Statuses([Option<Status>; 8]);

impl Statuses {
    pub fn get(&self, kind: StatusKind) -> Option<&Status> {
        self.0[kind as usize].as_ref()
    }

    pub fn has(&self, kind: StatusKind) -> bool {
        self.0[kind as usize].is_some()
    }

    pub fn any(&self) -> bool {
        self.0.iter().any(Option::is_some)
    }

    pub fn power(&self, kind: StatusKind) -> f32 {
        self.get(kind).map_or(0.0, |s| s.power)
    }

    pub fn iter(&self) -> impl Iterator<Item = (StatusKind, &Status)> {
        StatusKind::ALL
            .iter()
            .filter_map(|&k| self.get(k).map(|s| (k, s)))
    }

    pub fn clear(&mut self, kind: StatusKind) {
        self.0[kind as usize] = None;
    }

    pub fn apply(&mut self, hit: StatusHit, source: Source, chain: ProcChain) {
        let duration = ticks(hit.seconds);
        let slot = &mut self.0[hit.kind as usize];
        match slot {
            None => {
                *slot = Some(Status {
                    power: hit.power,
                    peak: hit.power,
                    ticks: duration,
                    clock: 0,
                    source,
                    chain,
                })
            }
            Some(s) => {
                s.peak = s.peak.max(hit.power);
                s.power = match hit.kind {
                    StatusKind::Poison => (s.power + hit.power).min(s.peak * POISON_LAYERS),
                    StatusKind::Frost => (s.power + hit.power).min(FREEZE_AT * 2.0),
                    _ => s.power.max(hit.power),
                };
                s.ticks = s.ticks.max(duration);
                s.source = source;
                s.chain = chain;
            }
        }
    }

    /// Advance one tick. Returns the damage pulses due now, by kind.
    pub fn step(&mut self, moving: bool) -> [Option<(f32, Source, ProcChain)>; 8] {
        std::array::from_fn(|i| {
            let kind = StatusKind::ALL[i];
            let s = self.0[i].as_mut()?;
            s.ticks -= 1;
            s.clock += 1;
            let mut pulse = None;
            if kind.deals_damage() && s.clock.is_multiple_of(STATUS_PULSE) {
                let boost = if kind == StatusKind::Bleed && moving {
                    2.0
                } else {
                    1.0
                };
                pulse = Some((
                    s.power * boost * STATUS_PULSE as f32 / crate::TICK_HZ as f32,
                    s.source,
                    s.chain,
                ));
            }
            if s.ticks == 0 {
                self.0[i] = None;
            }
            pulse
        })
    }

    pub fn frozen(&self) -> bool {
        self.power(StatusKind::Frost) >= FREEZE_AT
    }

    /// Multiplier on movement speed.
    pub fn speed_factor(&self) -> f32 {
        if self.frozen() || self.has(StatusKind::Root) {
            return 0.0;
        }
        1.0 - 0.12 * self.power(StatusKind::Frost).min(4.0)
    }
}
