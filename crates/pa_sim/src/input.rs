//! What the player asks for in one tick. An input log plus a seed reproduces a run.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::items::ItemId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buttons(pub u16);

impl Buttons {
    pub const NONE: Buttons = Buttons(0);
    pub const JUMP: Buttons = Buttons(1);
    pub const SPRINT: Buttons = Buttons(1 << 1);
    pub const PRIMARY: Buttons = Buttons(1 << 2);
    pub const SECONDARY: Buttons = Buttons(1 << 3);
    pub const ABILITY_Q: Buttons = Buttons(1 << 4);
    pub const ABILITY_E: Buttons = Buttons(1 << 5);
    pub const ABILITY_SHIFT: Buttons = Buttons(1 << 6);
    pub const ABILITY_R: Buttons = Buttons(1 << 7);
    pub const INTERACT: Buttons = Buttons(1 << 8);

    pub const ABILITIES: [Buttons; 4] = [
        Self::ABILITY_Q,
        Self::ABILITY_E,
        Self::ABILITY_SHIFT,
        Self::ABILITY_R,
    ];

    pub fn has(self, other: Buttons) -> bool {
        self.0 & other.0 != 0
    }

    pub fn set(&mut self, other: Buttons, on: bool) {
        if on {
            self.0 |= other.0;
        } else {
            self.0 &= !other.0;
        }
    }

    /// Buttons down now that were up in `previous`.
    pub fn pressed_since(self, previous: Buttons) -> Buttons {
        Buttons(self.0 & !previous.0)
    }

    /// Buttons up now that were down in `previous`.
    pub fn released_since(self, previous: Buttons) -> Buttons {
        Buttons(!self.0 & previous.0)
    }
}

impl std::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, rhs: Buttons) -> Buttons {
        Buttons(self.0 | rhs.0)
    }
}

/// A menu decision. It travels in the input so that it is replayed with everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Take option `n` of the pending item choice.
    ChooseItem(u8),
    /// Buy entry `n` of the stock of the merchant in reach.
    Buy(u8),
    /// Pay the merchant in reach for a new stock.
    Reroll,
    /// Feed one copy of an item to the recycler in reach.
    Recycle(ItemId),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Input {
    /// x right, y forward, length at most 1.
    pub move_axis: Vec2,
    /// Absolute aim angles in radians.
    pub yaw: f32,
    pub pitch: f32,
    pub buttons: Buttons,
    pub command: Option<Command>,
}

/// Radians of view for one count of mouse motion at sensitivity 1.
pub const LOOK_PER_COUNT: f32 = 0.0011;
pub const PITCH_LIMIT: f32 = std::f32::consts::FRAC_PI_2 - 0.02;

/// What the hands do at one moment, before it becomes input. The window and the artificial player both build this.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Manual {
    /// x right, y forward; both keys of an axis cancel out.
    pub axis: Vec2,
    /// Everything but sprint.
    pub buttons: Buttons,
    /// Turn of the view in radians: x to the right, y down.
    pub look: Vec2,
    pub sprint: SprintKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SprintKey {
    /// Runs while the key is down.
    Held(bool),
    /// A press switches running on or off; standing still switches it off.
    Toggle { pressed: bool },
}

impl Default for SprintKey {
    fn default() -> SprintKey {
        SprintKey::Toggle { pressed: false }
    }
}

/// What stays from one moment to the next: where the view points and whether sprint is switched on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    pub yaw: f32,
    pub pitch: f32,
    pub sprint: bool,
}

impl Stance {
    pub fn apply(&mut self, m: &Manual) -> Input {
        self.yaw = (self.yaw - m.look.x).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - m.look.y).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        match m.sprint {
            SprintKey::Held(on) => self.sprint = on,
            SprintKey::Toggle { pressed } => self.sprint ^= pressed,
        }
        let mut buttons = m.buttons;
        buttons.set(Buttons::SPRINT, self.sprint);
        let move_axis = m.axis.clamp_length_max(1.0);
        if matches!(m.sprint, SprintKey::Toggle { .. }) && move_axis.length() < 0.1 {
            self.sprint = false;
        }
        Input {
            move_axis,
            yaw: self.yaw,
            pitch: self.pitch,
            buttons,
            command: None,
        }
    }
}
