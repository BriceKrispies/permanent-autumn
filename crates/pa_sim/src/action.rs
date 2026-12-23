//! The timed action an actor is performing, in the terms animation needs.

use serde::{Deserialize, Serialize};

use crate::character::Skill;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionKind {
    None,
    /// Coming out of the ground or gathering from the air.
    Rise,
    /// Index into the attacks of the actor's definition.
    Attack(u8),
    Stagger,
    /// A boss changing phase.
    Transform,
    Skill(Skill),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Anticipation,
    Release,
    Recovery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    pub kind: ActionKind,
    pub phase: Phase,
    /// Ticks spent in the current phase.
    pub ticks: u32,
    /// Length of the current phase in ticks.
    pub duration: u32,
}

impl Action {
    pub const NONE: Action = Action {
        kind: ActionKind::None,
        phase: Phase::Recovery,
        ticks: 0,
        duration: 0,
    };

    pub fn start(kind: ActionKind, phase: Phase, duration: u32) -> Action {
        Action {
            kind,
            phase,
            ticks: 0,
            duration,
        }
    }

    pub fn enter(&mut self, phase: Phase, duration: u32) {
        *self = Action::start(self.kind, phase, duration);
    }

    pub fn is_none(&self) -> bool {
        self.kind == ActionKind::None
    }

    /// Winding up or striking: the part that threatens.
    pub fn is_attacking(&self) -> bool {
        matches!(self.kind, ActionKind::Attack(_)) && self.phase != Phase::Recovery
    }

    /// Progress through the phase in 0..=1.
    pub fn fraction(&self) -> f32 {
        if self.duration == 0 {
            1.0
        } else {
            (self.ticks as f32 / self.duration as f32).min(1.0)
        }
    }

    pub fn remaining(&self) -> u32 {
        self.duration.saturating_sub(self.ticks)
    }
}
