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
