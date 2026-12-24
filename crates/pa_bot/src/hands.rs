//! Turns intentions into what two hands on a keyboard and a mouse can do.
//!
//! Every key belongs to a finger, which holds one key at a time, for at least 50 ms, and needs 50 to 90 ms before its
//! next press. Walking is W, A, S and D, so only eight directions. The mouse moves in whole counts: far targets are
//! reached by a flick with a minimum-jerk profile that lands a little short or long, near ones are followed with a
//! gain below one, and a slow error of about a degree lies on top of everything.

use glam::Vec2;
use pa_sim::Buttons;
use pa_sim::input::{Input, LOOK_PER_COUNT, Manual, SprintKey, Stance};
use pa_sim::math::angle_delta;
use pa_world::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Key {
    W,
    A,
    S,
    D,
    Jump,
    Sprint,
    Left,
    Right,
    Q,
    E,
    Dash,
    R,
    Use,
}

impl Key {
    pub const ALL: [Key; 13] = [
        Key::W,
        Key::A,
        Key::S,
        Key::D,
        Key::Jump,
        Key::Sprint,
        Key::Left,
        Key::Right,
        Key::Q,
        Key::E,
        Key::Dash,
        Key::R,
        Key::Use,
    ];

    /// Name of the default key as the window reports it.
    pub fn name(self) -> &'static str {
        match self {
            Key::W => "KeyW",
            Key::A => "KeyA",
            Key::S => "KeyS",
            Key::D => "KeyD",
            Key::Jump => "Space",
            Key::Sprint => "ControlLeft",
            Key::Left => "Mouse1",
            Key::Right => "Mouse2",
            Key::Q => "KeyQ",
            Key::E => "KeyE",
            Key::Dash => "ShiftLeft",
            Key::R => "KeyR",
            Key::Use => "KeyF",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys(pub u16);

impl Keys {
    pub fn has(self, k: Key) -> bool {
        self.0 & (1 << k as u8) != 0
    }

    pub fn add(&mut self, k: Key) {
        self.0 |= 1 << k as u8;
    }
}

/// The hands at one tick: keys that are down and counts the mouse moved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HandState {
    pub keys: Keys,
    pub mouse: Vec2,
}

impl HandState {
    /// The same input the game makes of these keys and this motion at default settings.
    pub fn input(&self, before: Keys, stance: &mut Stance) -> Input {
        let on = |k| self.keys.has(k);
        let axis = |p, n| f32::from(u8::from(on(p))) - f32::from(u8::from(on(n)));
        let mut buttons = Buttons::NONE;
        for (k, b) in [
            (Key::Jump, Buttons::JUMP),
            (Key::Left, Buttons::PRIMARY),
            (Key::Right, Buttons::SECONDARY),
            (Key::Q, Buttons::ABILITY_Q),
            (Key::E, Buttons::ABILITY_E),
            (Key::Dash, Buttons::ABILITY_SHIFT),
            (Key::R, Buttons::ABILITY_R),
            (Key::Use, Buttons::INTERACT),
        ] {
            buttons.set(b, on(k));
        }
        stance.apply(&Manual {
            axis: Vec2::new(axis(Key::D, Key::A), axis(Key::W, Key::S)),
            buttons,
            look: self.mouse * LOOK_PER_COUNT,
            sprint: SprintKey::Toggle {
                pressed: on(Key::Sprint) && !before.has(Key::Sprint),
            },
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Press {
    #[default]
    Up,
    /// A short press, repeated while it is asked for.
    Tap,
    Hold,
}

/// What the mind wants of the hands now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    /// Eighths of a turn clockwise from straight ahead.
    pub step: Option<u8>,
    pub jump: bool,
    pub dash: bool,
    pub q: bool,
    pub e: bool,
    pub r: bool,
    pub interact: Press,
    pub primary: Press,
    pub secondary: Press,
    /// Yaw and pitch to look along.
    pub look: Vec2,
    /// Looks around at leisure instead of taking aim.
    pub calm: bool,
}

/// Limits and faults of the hands.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    /// Fastest turn in degrees per second.
    pub speed: f32,
    /// Spread of the slow aiming error in degrees.
    pub error: f32,
    /// Spread of the length of a flick, as a share of it.
    pub reach: f32,
    /// Share of the remaining distance covered per tick when following.
    pub gain: f32,
}

/// Fewest ticks a key is down: 50 ms.
pub const MIN_HOLD: u32 = 3;
/// Beyond this many radians the hand flicks instead of following.
const FLICK: f32 = 0.11;
/// Largest change of turning speed between two ticks, in degrees per second.
const JERK: f32 = 190.0;

#[derive(Clone, Copy, Default)]
struct Finger {
    key: Option<Key>,
    /// Ticks since it last went down or up.
    since: u32,
    /// Ticks the present press or pause lasts at least.
    least: u32,
}

impl Finger {
    fn work(&mut self, want: Option<(Key, Press)>, rng: &mut Rng) {
        self.since += 1;
        match self.key {
            Some(k) => {
                let keep = want.is_some_and(|(w, p)| w == k && p == Press::Hold);
                if !keep && self.since >= self.least {
                    self.key = None;
                    self.since = 0;
                    self.least = 3 + rng.below(3) as u32;
                }
            }
            None => {
                if self.since >= self.least
                    && let Some((k, _)) = want
                {
                    self.key = Some(k);
                    self.since = 0;
                    self.least = MIN_HOLD + rng.below(4) as u32;
                }
            }
        }
    }
}

struct Flick {
    way: Vec2,
    at: f32,
    length: f32,
}

pub struct Hands {
    touch: Touch,
    rng: Rng,
    fingers: [Finger; 7],
    flick: Option<Flick>,
    /// Ticks before the next flick.
    rest: u32,
    error: Vec2,
    /// Turning speed in radians per tick, and motion too small for a count so far.
    speed: Vec2,
    carry: Vec2,
    aim: Vec2,
}

impl Hands {
    pub fn new(seed: u64, touch: Touch) -> Hands {
        Hands {
            touch,
            rng: Rng::new(seed).fork("hands"),
            fingers: Default::default(),
            flick: None,
            rest: 0,
            error: Vec2::ZERO,
            speed: Vec2::ZERO,
            carry: Vec2::ZERO,
            aim: Vec2::ZERO,
        }
    }

    /// Lets go of everything, as for a menu.
    pub fn release(&mut self) {
        for f in &mut self.fingers {
            // The hands come back to the keys a moment after a menu closes.
            *f = Finger {
                least: MIN_HOLD,
                ..Finger::default()
            };
        }
        self.flick = None;
        self.speed = Vec2::ZERO;
    }

    pub fn work(&mut self, i: &Intent, stance: &Stance) -> HandState {
        HandState {
            keys: self.press(i, stance),
            mouse: self.turn(i, stance),
        }
    }

    fn press(&mut self, i: &Intent, stance: &Stance) -> Keys {
        let step = i.step.map(|s| s % 8);
        let ways = |n: [u8; 3]| step.is_some_and(|s| n.contains(&s));
        let tap = |on: bool, k: Key| on.then_some((k, Press::Tap));
        let hold = |on: bool, k: Key| on.then_some((k, Press::Hold));
        let held = |p: Press, k: Key| (p != Press::Up).then_some((k, p));
        // Pinky, ring, middle and index finger, thumb, and the two buttons of the mouse.
        let wants = [
            tap(i.dash, Key::Dash).or(tap(step.is_some() && !stance.sprint, Key::Sprint)),
            tap(i.q, Key::Q).or(hold(ways([5, 6, 7]), Key::A)),
            hold(ways([7, 0, 1]), Key::W).or(hold(ways([3, 4, 5]), Key::S)),
            tap(i.r, Key::R)
                .or(tap(i.e, Key::E))
                .or(held(i.interact, Key::Use))
                .or(hold(ways([1, 2, 3]), Key::D)),
            tap(i.jump, Key::Jump),
            held(i.primary, Key::Left),
            held(i.secondary, Key::Right),
        ];
        let mut keys = Keys::default();
        for (f, w) in self.fingers.iter_mut().zip(wants) {
            f.work(w, &mut self.rng);
            if let Some(k) = f.key {
                keys.add(k);
            }
        }
        keys
    }

    fn turn(&mut self, i: &Intent, stance: &Stance) -> Vec2 {
        let spread = self.touch.error.to_radians();
        let push = Vec2::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
        self.error = (self.error * 0.965 + push * spread * 0.45).clamp_length_max(spread * 2.2);
        let left = Vec2::new(
            angle_delta(stance.yaw, i.look.x),
            i.look.y.clamp(-1.4, 1.4) - stance.pitch,
        ) + self.error;
        // A target that moves smoothly is followed ahead of the error.
        let drift = Vec2::new(angle_delta(self.aim.x, i.look.x), i.look.y - self.aim.y);
        let drift = if drift.length() < 0.06 {
            drift * 0.8
        } else {
            Vec2::ZERO
        };
        self.aim = i.look;
        self.rest = self.rest.saturating_sub(1);
        let limit = self.touch.speed.to_radians() / 60.0 * if i.calm { 0.6 } else { 1.0 };
        let edge = if i.calm { FLICK * 1.8 } else { FLICK };
        if self.flick.is_none() && self.rest == 0 && left.length() > edge {
            let miss = 1.0 + self.rng.range(-1.0, 1.0) * self.touch.reach;
            let way = left * miss;
            let ease = 5.0 + left.length().to_degrees() * 0.1;
            self.flick = Some(Flick {
                way,
                at: 0.0,
                length: ease.max(1.95 * way.length() / limit).ceil(),
            });
        }
        let mut want = drift;
        if let Some(f) = &mut self.flick {
            let smooth = |u: f32| u * u * u * (10.0 + u * (6.0 * u - 15.0));
            let before = smooth(f.at / f.length);
            f.at += 1.0;
            want += f.way * (smooth((f.at / f.length).min(1.0)) - before);
            if f.at >= f.length {
                self.flick = None;
                self.rest = 2 + self.rng.below(4) as u32;
            }
        } else {
            want += left * self.touch.gain * if i.calm { 0.5 } else { 1.0 };
        }
        let jerk = JERK.to_radians() / 60.0;
        self.speed += (want - self.speed).clamp_length_max(jerk);
        self.speed = self.speed.clamp_length_max(limit);
        let counts = -self.speed / LOOK_PER_COUNT + self.carry;
        let whole = counts.round();
        self.carry = counts - whole;
        whole
    }
}
