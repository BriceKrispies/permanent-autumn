//! How the player's chain looks and sounds: the counter, call-outs, and what the world does as it climbs.

use crate::fx::{Burst, Fx};
use crate::hud::{CREAM, GOLD, Pen, RED, WHITE, fade};
use glam::{Vec2, Vec3};
use pa_render::ui::{Align, Face};
use pa_render::{Camera, ParticleKind as K, PointLight};
use pa_sim::SimEvent;
use pa_sim::math::{aim_dir, right};
use pa_sim::player::Player;
use pa_sim::streak::{Feat, Tier};
use std::f32::consts::TAU;

const TEAL: [f32; 4] = [0.36, 0.78, 0.74, 1.0];
const EMBER: [f32; 4] = [1.6, 0.62, 0.22, 1.0];
const LEAF: [f32; 4] = [1.35, 0.5, 0.26, 1.0];
/// Diamonds round the counter; each is a slice of the window.
const BEADS: usize = 32;
const CALLOUT_SECONDS: f32 = 1.9;

pub fn tier_color(t: Option<Tier>) -> [f32; 4] {
    match t {
        None | Some(Tier::Spark) => CREAM,
        Some(Tier::Kindling) => GOLD,
        Some(Tier::Blaze) => [1.0, 0.62, 0.24, 1.0],
        Some(Tier::Wildfire) => RED,
        Some(Tier::Firestorm) => TEAL,
    }
}

fn level(t: Option<Tier>) -> usize {
    t.map_or(0, |t| t as usize + 1)
}

#[derive(Default)]
pub struct Show {
    /// 1 at a gain, falling to 0: the number punches.
    punch: f32,
    /// Flash after a tier is reached.
    flash: f32,
    /// Feats called out lately, with their age.
    callouts: Vec<(Feat, f32)>,
    /// A chain that just ended: value, coins and age.
    ended: Option<(u32, u32, f32)>,
    /// Extra field of view in degrees and the glow at the rim, eased toward their targets.
    fov: f32,
    glow: f32,
    embers: f32,
    dice: u32,
}

/// What the presentation settings allow.
#[derive(Clone, Copy)]
pub struct Comfort {
    pub reduced_motion: bool,
    pub flashes: bool,
}

impl Show {
    pub fn fov(&self) -> f32 {
        self.fov
    }

    fn roll(&mut self) -> f32 {
        self.dice = self
            .dice
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223)
            ^ 0x9e37;
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Reacts to one event of the tick, after the simulation has taken it into account.
    pub fn event(&mut self, e: &SimEvent, fx: &mut Fx, p: &Player, comfort: Comfort) {
        match e {
            SimEvent::ChainGrew { feat, .. } => {
                self.punch = 1.0;
                self.ended = None;
                if let Some(f) = feat {
                    self.callouts.insert(0, (*f, 0.0));
                    self.callouts.truncate(4);
                }
            }
            SimEvent::ChainTier { tier } => {
                if comfort.flashes && !comfort.reduced_motion {
                    self.flash = 1.0;
                }
                if !comfort.reduced_motion {
                    self.sweep(fx, p.pos, *tier);
                }
            }
            SimEvent::ChainEnded { value, coins, .. } => {
                self.ended = Some((*value, *coins, 0.0));
                self.punch = 0.0;
            }
            SimEvent::EnemyDied { pos, .. } if p.streak.active() => {
                self.kill(fx, *pos + Vec3::Y * 0.8, p.streak.tier);
            }
            _ => {}
        }
    }

    /// Leaves and embers from a kill in a chain: more and brighter the higher the tier.
    fn kill(&mut self, fx: &mut Fx, at: Vec3, tier: Option<Tier>) {
        let n = level(tier) as u32;
        if n == 0 {
            return;
        }
        fx.burst(
            at,
            Vec3::Y,
            Burst {
                kind: K::MapleLeaf,
                count: 4 + 5 * n,
                speed: (2.0, 6.0 + n as f32),
                up: 0.9,
                size: (0.10, 0.07),
                life: (0.8, 1.7),
                color: LEAF,
                gravity: 3.0,
                ..Default::default()
            },
        );
        fx.burst(
            at,
            Vec3::Y,
            Burst {
                kind: K::Spark,
                count: 4 + 6 * n,
                speed: (2.0, 7.0),
                up: 1.2,
                size: (0.07, 0.01),
                life: (0.5, 1.1),
                color: EMBER,
                additive: 1.0,
                gravity: -0.8,
                drag: 1.0,
                ..Default::default()
            },
        );
        if n >= 3 {
            fx.flash(at, 3.0 + n as f32, Vec3::new(1.4, 0.7, 0.28), 0.22);
        }
    }

    /// A ring of leaves leaves the player and sweeps outward.
    fn sweep(&mut self, fx: &mut Fx, at: Vec3, tier: Tier) {
        let n = 20 + 4 * tier as u32;
        for i in 0..n {
            let a = (i as f32 + self.roll() * 0.6) / n as f32 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            fx.burst(
                at + Vec3::Y * 0.5,
                out,
                Burst {
                    kind: if i % 3 == 0 {
                        K::OvalLeaf
                    } else {
                        K::MapleLeaf
                    },
                    count: 1,
                    speed: (7.0, 9.5),
                    up: 8.0,
                    size: (0.14, 0.09),
                    life: (0.7, 1.1),
                    color: tier_color(Some(tier)).map(|c| c * 1.25),
                    gravity: 1.5,
                    drag: 2.0,
                    ..Default::default()
                },
            );
        }
        fx.still(
            K::GroundRing,
            at + Vec3::Y * 0.1,
            (0.5, 9.0),
            0.6,
            tier_color(Some(tier)),
            0.8,
        );
    }

    /// Per frame: eases the camera and glow, ages the call-outs, and throws leaves and embers at the edge of view.
    pub fn frame(
        &mut self,
        dt: f32,
        cam: &Camera,
        p: &Player,
        fx: &mut Fx,
        lights: &mut Vec<PointLight>,
        comfort: Comfort,
    ) {
        self.punch = (self.punch - dt * 5.0).max(0.0);
        self.flash = (self.flash - dt * 2.2).max(0.0);
        for c in &mut self.callouts {
            c.1 += dt;
        }
        self.callouts.retain(|c| c.1 < CALLOUT_SECONDS);
        if let Some(e) = &mut self.ended {
            e.2 += dt;
        }
        self.ended.take_if(|e| e.2 > 2.4);
        let n = if p.streak.active() {
            level(p.streak.tier)
        } else {
            0
        };
        let ease = (dt * 3.0).min(1.0);
        let want_fov = if comfort.reduced_motion {
            0.0
        } else {
            0.9 * n as f32
        };
        self.fov += (want_fov - self.fov) * ease;
        let want_glow = if n >= 3 { 0.1 * (n - 2) as f32 } else { 0.0 };
        self.glow += (want_glow - self.glow) * ease;
        if self.glow > 0.01 {
            lights.push(PointLight {
                position: cam.eye + aim_dir(cam.yaw, cam.pitch) * 0.5,
                radius: 8.0,
                color: Vec3::new(1.0, 0.5, 0.2) * self.glow,
            });
        }
        if comfort.reduced_motion || n < 3 {
            return;
        }
        // Trailing leaves and embers along both edges of the view.
        self.embers += dt * [0.0, 0.0, 0.0, 7.0, 13.0, 22.0][n];
        while self.embers >= 1.0 {
            self.embers -= 1.0;
            let side = if self.roll() < 0.5 { -1.0 } else { 1.0 };
            let at = cam.eye
                + aim_dir(cam.yaw, cam.pitch) * (2.6 + self.roll())
                + right(cam.yaw) * side * (1.5 + self.roll() * 0.6)
                + Vec3::Y * (self.roll() * 2.0 - 1.1);
            let leaf = self.roll() < 0.4;
            fx.burst(
                at,
                Vec3::Y,
                Burst {
                    kind: if leaf { K::MapleLeaf } else { K::Spark },
                    count: 1,
                    speed: (0.2, 0.9),
                    up: 0.5,
                    size: if leaf { (0.07, 0.05) } else { (0.045, 0.01) },
                    life: (0.7, 1.3),
                    color: if leaf { LEAF } else { EMBER },
                    additive: if leaf { 0.0 } else { 1.0 },
                    gravity: if leaf { 0.8 } else { -0.6 },
                    ..Default::default()
                },
            );
        }
    }

    /// The counter beside the reticle, its call-outs, and the flash of a new tier.
    pub fn draw(&self, p: &mut Pen, me: &Player, centre: Vec2, time: f32, comfort: Comfort) {
        if self.flash > 0.0 {
            p.fill(0.0, 0.0, p.w, p.h, fade(GOLD, 0.16 * self.flash));
        }
        let s = &me.streak;
        let (cx, cy) = (centre.x + 150.0, centre.y);
        if s.active() && s.value >= 1.0 {
            let col = tier_color(s.tier);
            p.image(
                "laurel",
                cx - 58.0,
                cy - 74.0,
                116.0,
                142.0,
                fade(WHITE, 0.9),
            );
            let frac = s.fraction();
            let lit = (frac * BEADS as f32).ceil() as usize;
            let flicker = if frac < 0.25 {
                0.55 + 0.45 * (time * 14.0).sin().abs()
            } else {
                1.0
            };
            for i in 0..lit.min(BEADS) {
                let a = i as f32 / BEADS as f32 * TAU;
                p.turned(
                    "diamond",
                    cx + a.sin() * 66.0,
                    cy - a.cos() * 66.0 - 4.0,
                    10.0,
                    -a,
                    fade(col, flicker),
                );
            }
            let size = 52.0
                * if comfort.reduced_motion {
                    1.0
                } else {
                    1.0 + 0.4 * self.punch
                };
            let tint = if self.punch > 0.0 { GOLD } else { CREAM };
            let number = (s.value as u32).to_string();
            p.outlined(
                Face::Title,
                size,
                cx,
                cy - size * 0.78,
                Align::Center,
                tint,
                &number,
            );
            let name = s.tier.map_or("Chain", Tier::name);
            p.outlined(Face::Title, 25.0, cx, cy + 22.0, Align::Center, col, name);
            for (i, (feat, age)) in self.callouts.iter().enumerate() {
                let a = (1.0 - age / CALLOUT_SECONDS).clamp(0.0, 1.0).sqrt();
                let slide = if comfort.reduced_motion {
                    0.0
                } else {
                    (1.0 - age * 6.0).max(0.0) * 14.0
                };
                p.outlined(
                    Face::Body,
                    22.0,
                    cx + slide,
                    cy + 74.0 + i as f32 * 26.0,
                    Align::Center,
                    fade(if i == 0 { GOLD } else { CREAM }, a),
                    feat.name(),
                );
            }
        } else if let Some((value, coins, age)) = self.ended {
            let a = (1.0 - age / 2.4).clamp(0.0, 1.0).sqrt();
            p.outlined(
                Face::Title,
                26.0,
                cx,
                cy - 22.0,
                Align::Center,
                fade(CREAM, a),
                &format!("Chain of {value}"),
            );
            if coins > 0 {
                p.image("coin", cx - 62.0, cy + 12.0, 30.0, 30.0, fade(WHITE, a));
                p.outlined(
                    Face::Title,
                    24.0,
                    cx - 24.0,
                    cy + 12.0,
                    Align::Left,
                    fade(GOLD, a),
                    &format!("+{coins}"),
                );
            }
        }
    }
}
