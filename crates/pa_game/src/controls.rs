//! What is held down, what it is bound to, and how that becomes simulation input.

use glam::Vec2;
use pa_sim::Buttons;
use pa_sim::input::{Manual, SprintKey};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Act {
    Forward,
    Back,
    Left,
    Right,
    Jump,
    Sprint,
    Primary,
    Secondary,
    AbilityQ,
    AbilityE,
    AbilityShift,
    AbilityR,
    Interact,
    Inventory,
    /// Shows every skill as a card while held. Older profiles know the key as `Inspect`, which did nothing.
    #[serde(alias = "Inspect")]
    Explain,
    Pause,
}

/// A browser closes its page on Ctrl+W, so sprinting forwards needs another key there.
const SPRINT: &str = if cfg!(target_arch = "wasm32") {
    "KeyC"
} else {
    "ControlLeft"
};

impl Act {
    pub const ALL: [(Act, &'static str, [&'static str; 2]); 16] = [
        (Act::Forward, "Forward", ["KeyW", ""]),
        (Act::Back, "Back", ["KeyS", ""]),
        (Act::Left, "Left", ["KeyA", ""]),
        (Act::Right, "Right", ["KeyD", ""]),
        (Act::Jump, "Jump", ["Space", "PadSouth"]),
        (Act::Sprint, "Sprint", [SPRINT, "PadLeftThumb"]),
        (
            Act::Primary,
            "Primary attack",
            ["Mouse1", "PadRightTrigger2"],
        ),
        (
            Act::Secondary,
            "Secondary attack",
            ["Mouse2", "PadLeftTrigger2"],
        ),
        (Act::AbilityQ, "First ability", ["KeyQ", "PadLeftTrigger"]),
        (Act::AbilityE, "Second ability", ["KeyE", "PadRightTrigger"]),
        (
            Act::AbilityShift,
            "Movement ability",
            ["ShiftLeft", "PadEast"],
        ),
        (Act::AbilityR, "Final ability", ["KeyR", "PadNorth"]),
        (Act::Interact, "Use", ["KeyF", "PadWest"]),
        (Act::Inventory, "Satchel and map", ["Tab", "PadSelect"]),
        (Act::Explain, "Explain abilities", ["KeyV", "PadDPadUp"]),
        (Act::Pause, "Pause", ["Escape", "PadStart"]),
    ];
}

pub type Bindings = BTreeMap<Act, [String; 2]>;

pub fn default_bindings() -> Bindings {
    Act::ALL
        .iter()
        .map(|(a, _, b)| (*a, b.map(String::from)))
        .collect()
}

/// `KeyQ` as `Q`, `ShiftLeft` as `SHIFT`.
pub fn label(name: &str) -> String {
    match name {
        "" => "none".into(),
        "Mouse1" => "LMB".into(),
        "Mouse2" => "RMB".into(),
        "Mouse3" => "MMB".into(),
        "ControlLeft" | "ControlRight" => "CTRL".into(),
        "Escape" => "ESC".into(),
        "PadSouth" => "A".into(),
        "PadEast" => "B".into(),
        "PadWest" => "X".into(),
        "PadNorth" => "Y".into(),
        "PadLeftTrigger" => "LB".into(),
        "PadRightTrigger" => "RB".into(),
        "PadLeftTrigger2" => "LT".into(),
        "PadRightTrigger2" => "RT".into(),
        "PadLeftThumb" => "LS".into(),
        "PadRightThumb" => "RS".into(),
        _ => {
            let n = name
                .strip_prefix("Key")
                .or_else(|| name.strip_prefix("Digit"))
                .or_else(|| name.strip_prefix("Pad"))
                .unwrap_or(name);
            n.strip_suffix("Left")
                .or_else(|| n.strip_suffix("Right"))
                .filter(|s| !s.is_empty() && *s != "Arrow")
                .unwrap_or(n)
                .to_uppercase()
        }
    }
}

/// Raw device state between frames. Names are those of `label`.
#[derive(Default)]
pub struct Devices {
    pub held: HashSet<String>,
    pub pressed: Vec<String>,
    /// Pointer in pixels and its raw motion since the last frame.
    pub pointer: Vec2,
    pub motion: Vec2,
    pub wheel: f32,
    pub stick_move: Vec2,
    pub stick_look: Vec2,
    /// The last device used was a gamepad.
    pub pad: bool,
    pub typed: String,
}

impl Devices {
    pub fn press(&mut self, name: &str) {
        self.pad = name.starts_with("Pad");
        if self.held.insert(name.to_string()) {
            self.pressed.push(name.to_string());
        }
    }

    pub fn release(&mut self, name: &str) {
        self.held.remove(name);
    }

    pub fn end_frame(&mut self) {
        self.pressed.clear();
        self.motion = Vec2::ZERO;
        self.wheel = 0.0;
        self.typed.clear();
    }

    pub fn down(&self, b: &Bindings, a: Act) -> bool {
        b.get(&a)
            .is_some_and(|k| k.iter().any(|n| self.held.contains(n)))
    }

    pub fn hit(&self, b: &Bindings, a: Act) -> bool {
        b.get(&a)
            .is_some_and(|k| k.iter().any(|n| !n.is_empty() && self.pressed.contains(n)))
    }

    /// What the hands do now. Presses shorter than a tick still count, because `pressed` is merged in.
    pub fn manual(&self, b: &Bindings, look: Vec2, sprint_toggle: bool) -> Manual {
        let on = |a| self.down(b, a) || self.hit(b, a);
        let axis = |p, n| f32::from(u8::from(on(p))) - f32::from(u8::from(on(n)));
        let mut buttons = Buttons::NONE;
        for (a, k) in [
            (Act::Jump, Buttons::JUMP),
            (Act::Primary, Buttons::PRIMARY),
            (Act::Secondary, Buttons::SECONDARY),
            (Act::AbilityQ, Buttons::ABILITY_Q),
            (Act::AbilityE, Buttons::ABILITY_E),
            (Act::AbilityShift, Buttons::ABILITY_SHIFT),
            (Act::AbilityR, Buttons::ABILITY_R),
            (Act::Interact, Buttons::INTERACT),
        ] {
            buttons.set(k, on(a));
        }
        Manual {
            axis: Vec2::new(axis(Act::Right, Act::Left), axis(Act::Forward, Act::Back))
                + self.stick_move,
            buttons,
            look,
            sprint: if sprint_toggle {
                SprintKey::Toggle {
                    pressed: self.hit(b, Act::Sprint),
                }
            } else {
                SprintKey::Held(self.down(b, Act::Sprint))
            },
        }
    }
}
