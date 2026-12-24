//! A run as the player sees it: the simulation plus everything visual that follows from it.

use crate::actors::{Actors, action_time, snake};
use crate::boss_show::{self, Mood, Stage};
use crate::fx::{Burst, Fx};
use crate::minimap::{self, Chart};
use crate::{regions, scenery::Movers};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use pa_asset::{Library, pose::Pose};
use pa_render::{Camera, Dynamic, Environment, Particle, ParticleKind as K, PointLight, Renderer};
use pa_sim::events::{ActorRef, Flavour, Side};
use pa_sim::field::FieldKind;
use pa_sim::items::{self, Rarity};
use pa_sim::legacy::Growth;
use pa_sim::math::{aim_dir, angle_delta, flat, right};
use pa_sim::pickup::PickupKind;
use pa_sim::status::StatusKind;
use pa_sim::{ActionKind, DT, Input, RunConfig, Sim, SimEvent, Skill};
use pa_world::{Level, SiteKind, Surface};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

mod looks;
mod tables;
use tables::{field_look, projectile_look};

/// Comfort settings that shape the camera.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    pub fov: f32,
    pub bob: f32,
    pub shake: f32,
    pub reduced_motion: bool,
    /// Bright flashes allowed.
    pub flashes: bool,
    /// Clear outlines on enemies and strong edges on warnings.
    pub high_contrast: bool,
}

impl Default for Feel {
    fn default() -> Self {
        Feel {
            fov: 58.0,
            bob: 1.0,
            shake: 1.0,
            reduced_motion: false,
            flashes: true,
            high_contrast: false,
        }
    }
}

pub fn rarity_color(r: Rarity) -> [f32; 4] {
    match r {
        Rarity::Common => [0.95, 0.89, 0.76, 1.0],
        Rarity::Uncommon => [0.42, 0.80, 0.50, 1.0],
        Rarity::Rare => [0.86, 0.32, 0.26, 1.0],
        Rarity::Legendary => [0.96, 0.72, 0.22, 1.0],
    }
}

fn flavour_color(f: Flavour) -> [f32; 4] {
    match f {
        Flavour::Physical => [1.0, 0.93, 0.78, 1.0],
        Flavour::Nature => [0.46, 0.95, 0.42, 1.0],
        Flavour::Fire => [1.0, 0.52, 0.16, 1.0],
        Flavour::Poison => [0.66, 0.86, 0.24, 1.0],
        Flavour::Frost => [0.62, 0.88, 1.0, 1.0],
        Flavour::Lightning => [0.80, 0.90, 1.0, 1.0],
        Flavour::Sound => [1.0, 0.80, 0.36, 1.0],
        Flavour::Wind => [0.86, 0.96, 0.92, 1.0],
        Flavour::Arcane => [0.80, 0.56, 1.0, 1.0],
    }
}

fn status_color(k: StatusKind) -> [f32; 4] {
    match k {
        StatusKind::Burn => [1.0, 0.5, 0.15, 1.0],
        StatusKind::Poison => [0.62, 0.84, 0.22, 1.0],
        StatusKind::Frost => [0.6, 0.86, 1.0, 1.0],
        StatusKind::Bleed => [0.80, 0.10, 0.10, 1.0],
        StatusKind::Fear => [0.45, 0.30, 0.62, 1.0],
        StatusKind::Root => [0.42, 0.66, 0.28, 1.0],
        StatusKind::Charm => [1.0, 0.55, 0.72, 1.0],
        StatusKind::Brittle => [0.92, 0.90, 0.80, 1.0],
    }
}

fn light(c: [f32; 4], k: f32) -> Vec3 {
    Vec3::new(c[0] * c[0], c[1] * c[1], c[2] * c[2]) * k
}

fn dust(s: Surface) -> [f32; 4] {
    match s {
        Surface::Cobble | Surface::Rock => [0.80, 0.74, 0.64, 0.5],
        Surface::Snow => [0.95, 0.97, 1.0, 0.7],
        Surface::Dirt => [0.62, 0.46, 0.32, 0.55],
        _ => [0.86, 0.66, 0.30, 0.5],
    }
}

pub struct Frame {
    pub camera: Camera,
    pub dynamics: Vec<Dynamic>,
    pub particles: Vec<Particle>,
    pub lights: Vec<PointLight>,
    pub hurt: f32,
}

/// Feedback the interface shows for a moment.
#[derive(Default)]
pub struct Cues {
    pub hit: f32,
    pub kill: f32,
    pub crit: bool,
    /// World direction damage came from, and how recent it is.
    pub hurt_from: Vec<(Vec3, f32)>,
    /// Large announcement: title, subtitle, age.
    pub banner: Option<(String, String, f32)>,
    /// Items gained lately with their age.
    pub gained: Vec<(items::ItemId, f32)>,
    pub note: Option<(String, f32)>,
    /// Seconds left as fog, of how many.
    pub fog: (f32, f32),
    pub denied: [f32; 6],
    pub ready: [f32; 4],
    pub coins: f32,
    /// Length in ticks of the finisher that runs now.
    pub finisher: u32,
    /// An ability explained by the ability bar because it is still new, and for how long it has been.
    pub lesson: Option<(Skill, f32)>,
    /// All skills shown as cards: while the key is held, and for so many seconds from the start of a first run.
    pub explain: bool,
    pub cards: f32,
}

/// Seconds a lesson stays.
pub const LESSON: f32 = 4.5;

#[derive(Default)]
struct Body {
    prev: Vec3,
    now: Vec3,
    eye_y: f32,
    dip: f32,
    dip_vel: f32,
    trauma: f32,
    kick: f32,
    stride: f32,
    speed: f32,
    air: f32,
    sway: Vec2,
    last_aim: Vec2,
    roll: f32,
    clip: Option<(&'static str, f32)>,
    from: Option<(&'static str, f32, f32)>,
}

pub struct Session {
    pub sim: Sim,
    pub chart: Chart,
    /// The air as it is now, and as it is when no boss changes it.
    pub environment: Environment,
    calm: Environment,
    mood: Mood,
    pub cues: Cues,
    pub feel: Feel,
    /// Arms and weapon are hidden in some captures.
    pub show_arms: bool,
    pub fx: Fx,
    pub chain: crate::streak::Show,
    movers: Movers,
    actors: Actors,
    body: Body,
    lids: Vec<f32>,
    /// Shots of the player still on their way from the hand to the line of aim, with their age.
    launched: HashMap<pa_sim::EntityId, f32>,
    looks: looks::Looks,
    pub time: f32,
}

const SKILL_CLIPS: [&str; 6] = [
    "primary",
    "secondary",
    "ability_0",
    "ability_1",
    "ability_2",
    "ability_3",
];

impl Session {
    pub fn new(config: RunConfig, level: Level, renderer: &mut Renderer) -> Session {
        let sim = Sim::new(config, level);
        Self::resume(sim, renderer)
    }

    /// Presentation for a simulation that already exists.
    pub fn resume(sim: Sim, r: &mut Renderer) -> Session {
        let level = sim.level();
        let region = level.region;
        r.load_level(level, &regions::horizon(region, level.seed));
        let chart = minimap::draw(level);
        r.set_map(minimap::SIZE, minimap::SIZE, &chart.rgba);
        let pos = sim.state.player.pos;
        let mut fx = Fx::new(level.seed);
        fx.density = r.quality().particles;
        Session {
            movers: Movers::new(level, &r.library),
            lids: vec![0.0; level.sites.len()],
            launched: HashMap::new(),
            looks: Default::default(),
            body: Body {
                prev: pos,
                now: pos,
                eye_y: pos.y,
                last_aim: Vec2::new(sim.state.player.yaw, sim.state.player.pitch),
                ..Default::default()
            },
            chart,
            environment: regions::environment(region),
            calm: regions::environment(region),
            mood: Mood::default(),
            cues: Cues {
                banner: Some((
                    region.name().to_string(),
                    format!("Region {} of 5", region.index() + 1),
                    0.0,
                )),
                ..Default::default()
            },
            feel: Feel::default(),
            show_arms: true,
            fx,
            chain: Default::default(),
            actors: Actors::default(),
            time: 0.0,
            sim,
        }
    }

    pub fn tick(&mut self, input: &Input, lib: &Library) {
        let dying: Vec<_> = self
            .sim
            .state
            .enemies
            .iter()
            .map(|(id, e)| (id, e.clone()))
            .collect();
        let lasted = self.sim.state.player.empowered > 0;
        self.sim.step(input);
        let events = std::mem::take(&mut self.sim.events);
        self.note_weak(&events);
        for e in &events {
            if let SimEvent::EnemyDied { id, .. } = e
                && let Some((_, body)) = dying.iter().find(|(i, _)| i == id)
            {
                self.actors.died(lib, body);
            }
            self.react(e);
            let comfort = self.comfort();
            self.chain
                .event(e, &mut self.fx, &self.sim.state.player, comfort);
        }
        self.sim.events = events;
        if lasted && self.sim.state.player.empowered == 0 {
            self.finisher_ends();
        }
        self.actors.tick(&self.sim);
        let p = &self.sim.state.player;
        let b = &mut self.body;
        b.prev = b.now;
        b.now = p.pos;
        if b.prev.distance(b.now) > 3.0 {
            b.prev = b.now;
            b.eye_y = b.now.y;
        }
        let v = flat(p.vel).length();
        b.speed += ((v / 6.0).min(1.5) - b.speed) * 0.18;
        b.air += (f32::from(!p.grounded) - b.air) * 0.15;
        if p.grounded {
            b.stride += v * DT;
        }
        // Steps and landings are absorbed by the knees.
        b.eye_y += (b.now.y - b.eye_y) * if p.grounded { 0.35 } else { 1.0 };
        b.dip_vel += (-b.dip * 190.0 - b.dip_vel * 20.0) * DT;
        b.dip += b.dip_vel * DT;
        b.trauma = (b.trauma - DT * 1.6).max(0.0);
        b.kick *= 0.86;
        let strafe = p.vel.dot(right(p.yaw)) / 8.0;
        b.roll += (-strafe * 0.012 - b.roll) * 0.12;
    }

    pub fn comfort(&self) -> crate::streak::Comfort {
        crate::streak::Comfort {
            reduced_motion: self.feel.reduced_motion,
            flashes: self.feel.flashes,
        }
    }

    fn shake(&mut self, at: Vec3, power: f32) {
        let d = at.distance(self.sim.state.player.pos);
        self.body.trauma = (self.body.trauma + power * (1.0 - d / 28.0).max(0.0)).min(1.0);
    }

    fn react(&mut self, e: &SimEvent) {
        let eye = self.sim.state.player.eye();
        match e {
            SimEvent::Landed {
                pos,
                speed,
                surface,
            } => {
                self.body.dip_vel -= (speed * 0.13).min(1.6);
                if *speed > 5.0 {
                    self.fx.burst(
                        *pos,
                        Vec3::Y,
                        Burst {
                            kind: K::Puff,
                            count: (speed * 0.9) as u32,
                            speed: (0.6, 2.2),
                            up: 0.4,
                            size: (0.12, 0.42),
                            life: (0.3, 0.6),
                            color: dust(*surface),
                            drag: 3.0,
                            ..Default::default()
                        },
                    );
                }
            }
            SimEvent::Footstep {
                pos,
                surface,
                wet,
                sprinting,
            } => {
                if *wet {
                    self.fx.burst(
                        *pos,
                        Vec3::Y,
                        Burst {
                            kind: K::Streak,
                            count: 7,
                            speed: (1.0, 2.6),
                            up: 1.6,
                            size: (0.02, 0.01),
                            color: [0.75, 0.92, 0.95, 0.8],
                            gravity: 9.0,
                            stretch: 0.05,
                            ..Default::default()
                        },
                    );
                } else if *sprinting {
                    self.fx.burst(
                        *pos,
                        Vec3::Y,
                        Burst {
                            kind: K::Puff,
                            count: 2,
                            speed: (0.2, 0.8),
                            up: 0.5,
                            size: (0.08, 0.26),
                            color: dust(*surface),
                            ..Default::default()
                        },
                    );
                    if matches!(surface, Surface::Grass | Surface::LeafLitter) {
                        self.fx.burst(
                            *pos,
                            Vec3::Y,
                            Burst {
                                kind: K::MapleLeaf,
                                count: 1,
                                speed: (0.6, 1.4),
                                up: 1.5,
                                size: (0.07, 0.07),
                                life: (0.8, 1.4),
                                color: [1.3, 0.6, 0.3, 1.0],
                                gravity: 2.0,
                                ..Default::default()
                            },
                        );
                    }
                }
            }
            SimEvent::Jumped { pos, midair: true } => self.fx.burst(
                *pos,
                Vec3::NEG_Y,
                Burst {
                    kind: K::Petal,
                    count: 12,
                    speed: (1.0, 3.0),
                    up: 0.8,
                    size: (0.06, 0.03),
                    color: [0.95, 0.89, 0.8, 1.0],
                    gravity: 3.0,
                    ..Default::default()
                },
            ),
            SimEvent::Dashed { from, dir, style } => self.dash_look(*from, *dir, *style),
            SimEvent::SkillReleased {
                skill,
                origin,
                dir,
                echo,
            } => {
                if !echo {
                    self.body.kick = match skill {
                        Skill::Primary => 0.5,
                        Skill::Secondary => 1.0,
                        Skill::Ability(_) => 1.3,
                    };
                }
                self.release_look(*skill, *origin, *dir);
            }
            SimEvent::SkillDenied { skill, .. } => {
                let i = match skill {
                    Skill::Primary => 4,
                    Skill::Secondary => 5,
                    Skill::Ability(i) => *i as usize,
                };
                self.cues.denied[i] = 1.0;
            }
            SimEvent::AbilityReady { slot } => self.cues.ready[*slot as usize] = 1.0,
            SimEvent::ProjectileSpawned {
                id,
                side: Side::Player,
                pos,
                ..
            } if pos.distance(eye) < 1.5 => drop(self.launched.insert(*id, 0.0)),
            SimEvent::ProjectileHit {
                kind,
                pos,
                normal,
                actor,
                ..
            } => self.impact(*kind, *pos, *normal, actor.is_some()),
            SimEvent::Explosion {
                pos,
                radius,
                flavour,
                side,
                ..
            } => {
                let c = flavour_color(*flavour);
                let n = (radius * 7.0) as u32;
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.12,
                    (radius * 0.25, radius * 1.15),
                    0.38,
                    c,
                    0.7,
                );
                self.fx.still(
                    K::Glow,
                    *pos + Vec3::Y * 0.5,
                    (radius * 0.7, radius * 0.3),
                    0.14,
                    [c[0], c[1], c[2], 0.45],
                    1.0,
                );
                self.fx.burst(
                    *pos + Vec3::Y * 0.3,
                    Vec3::Y,
                    Burst {
                        kind: K::Puff,
                        count: n / 2 + 3,
                        speed: (0.6, radius * 1.5),
                        up: 0.6,
                        size: (radius * 0.12, radius * 0.24),
                        life: (0.35, 0.8),
                        color: [c[0] * 0.8, c[1] * 0.75, c[2] * 0.7, 0.85],
                        drag: 3.0,
                        ..Default::default()
                    },
                );
                let bit = if *flavour == Flavour::Fire {
                    K::Glow
                } else {
                    K::Petal
                };
                self.fx.burst(
                    *pos + Vec3::Y * 0.4,
                    Vec3::Y,
                    Burst {
                        kind: bit,
                        count: n + 6,
                        speed: (2.0, radius * 3.2),
                        up: 0.9,
                        size: (0.09, 0.03),
                        life: (0.4, 1.0),
                        color: c,
                        additive: if bit == K::Glow { 1.0 } else { 0.25 },
                        gravity: 7.0,
                        drag: 1.6,
                        ..Default::default()
                    },
                );
                self.fx
                    .flash(*pos + Vec3::Y, radius * 2.5, light(c, 1.2), 0.28);
                self.shake(*pos, if *side == Side::Enemy { 0.45 } else { 0.22 });
            }
            SimEvent::ChainLightning { points, .. } => {
                for w in points.windows(2) {
                    self.fx.bolt(w[0], w[1]);
                }
            }
            SimEvent::EnemyHurt {
                id,
                pos,
                amount,
                critical,
                flavour,
                killed,
                depth,
                ..
            } => {
                let c = flavour_color(*flavour);
                if *depth == 0 {
                    self.cues.hit = 1.0;
                    self.cues.crit = *critical;
                }
                if *killed {
                    self.cues.kill = 1.0;
                }
                self.fx.burst(
                    *pos,
                    Vec3::Y * 0.3 + (eye - *pos).normalize_or_zero() * 0.5,
                    Burst {
                        kind: K::Streak,
                        count: if *critical { 9 } else { 4 },
                        speed: (2.0, 5.5),
                        up: 0.9,
                        size: (0.022, 0.0),
                        life: (0.15, 0.35),
                        color: [1.0, 0.80, 0.42, 1.0],
                        gravity: 8.0,
                        stretch: 0.045,
                        ..Default::default()
                    },
                );
                let weak = self.looks.weak.contains(id);
                let color = if weak {
                    [1.0, 0.98, 0.84, 1.0]
                } else if *critical {
                    [1.0, 0.76, 0.24, 1.0]
                } else {
                    [c[0] * 0.4 + 0.6, c[1] * 0.4 + 0.55, c[2] * 0.4 + 0.48, 1.0]
                };
                self.fx.number(
                    *pos + Vec3::Y * 0.5,
                    short(*amount),
                    color,
                    if *critical {
                        1.45
                    } else if weak {
                        1.25
                    } else {
                        1.0
                    },
                );
            }
            SimEvent::EnemyDied {
                pos,
                elite,
                flavour,
                ..
            } => {
                let at = *pos + Vec3::Y * 0.8;
                self.fx.burst(
                    at,
                    Vec3::Y,
                    Burst {
                        kind: K::MapleLeaf,
                        count: 14,
                        speed: (1.5, 5.0),
                        up: 0.8,
                        size: (0.10, 0.08),
                        life: (0.7, 1.6),
                        color: [1.35, 0.55, 0.28, 1.0],
                        gravity: 4.0,
                        ..Default::default()
                    },
                );
                self.fx.burst(
                    at,
                    Vec3::Y,
                    Burst {
                        kind: K::Streak,
                        count: 16,
                        speed: (2.0, 6.5),
                        up: 0.7,
                        size: (0.02, 0.012),
                        life: (0.4, 0.8),
                        color: [0.96, 0.78, 0.36, 1.0],
                        gravity: 10.0,
                        stretch: 0.05,
                        ..Default::default()
                    },
                );
                self.fx.burst(
                    at,
                    Vec3::Y,
                    Burst {
                        kind: K::Puff,
                        count: 6,
                        speed: (0.4, 1.8),
                        size: (0.25, 0.6),
                        life: (0.35, 0.7),
                        color: [0.80, 0.66, 0.46, 0.75],
                        ..Default::default()
                    },
                );
                if elite.is_some() {
                    self.fx.still(
                        K::GroundRing,
                        *pos + Vec3::Y * 0.1,
                        (0.5, 4.0),
                        0.5,
                        flavour_color(*flavour),
                        0.8,
                    );
                }
            }
            SimEvent::EnemyShieldBroken { pos, .. } | SimEvent::ShieldBroken { pos } => {
                self.fx.burst(
                    *pos + Vec3::Y,
                    Vec3::Y,
                    Burst {
                        kind: K::Petal,
                        count: 16,
                        speed: (2.0, 5.0),
                        size: (0.08, 0.02),
                        color: [0.72, 0.84, 1.0, 1.0],
                        additive: 0.5,
                        gravity: 6.0,
                        ..Default::default()
                    },
                )
            }
            SimEvent::EnemyBlocked { pos, .. } => self.fx.burst(
                *pos + Vec3::Y,
                Vec3::Y,
                Burst {
                    kind: K::Spark,
                    count: 4,
                    speed: (1.0, 3.0),
                    size: (0.16, 0.0),
                    color: [1.0, 0.9, 0.6, 1.0],
                    additive: 1.0,
                    ..Default::default()
                },
            ),
            SimEvent::StatusApplied { actor, kind, pos } if *actor != ActorRef::Player => {
                self.fx.burst(
                    *pos + Vec3::Y,
                    Vec3::Y,
                    Burst {
                        kind: K::Glow,
                        count: 5,
                        speed: (0.5, 1.8),
                        size: (0.10, 0.02),
                        color: status_color(*kind),
                        additive: 0.6,
                        ..Default::default()
                    },
                )
            }
            SimEvent::PlayerHurt {
                amount,
                absorbed,
                direction,
                ..
            } => {
                let share = (amount + absorbed) / self.sim.state.player.max_health().max(1.0);
                self.body.trauma = (self.body.trauma + 0.25 + share * 1.6).min(1.0);
                self.cues.hurt_from.push((*direction, 0.0));
            }
            SimEvent::PlayerHealed { amount, .. } if *amount >= 1.0 => self.fx.burst(
                eye - Vec3::Y * 0.5 + aim_dir(self.sim.state.player.yaw, 0.0) * 0.9,
                Vec3::Y,
                Burst {
                    kind: K::Glow,
                    count: 5,
                    speed: (0.3, 1.0),
                    up: 1.4,
                    size: (0.035, 0.0),
                    color: [0.56, 1.0, 0.5, 1.0],
                    additive: 1.0,
                    ..Default::default()
                },
            ),
            SimEvent::LethalSurvived { item, .. } => {
                self.cues.banner = Some((items::def(*item).name.to_string(), "Not yet".into(), 0.0))
            }
            SimEvent::SpawnEffect { pos, .. } => {
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.1,
                    (0.3, 1.3),
                    0.7,
                    [0.95, 0.62, 0.25, 1.0],
                    0.5,
                );
                self.fx.burst(
                    *pos,
                    Vec3::Y,
                    Burst {
                        kind: K::MapleLeaf,
                        count: 12,
                        speed: (1.0, 4.0),
                        up: 1.8,
                        size: (0.09, 0.07),
                        life: (0.6, 1.3),
                        color: [1.35, 0.6, 0.3, 1.0],
                        gravity: 4.0,
                        ..Default::default()
                    },
                );
                self.fx.burst(
                    *pos,
                    Vec3::Y,
                    Burst {
                        kind: K::Puff,
                        count: 6,
                        speed: (0.5, 1.6),
                        size: (0.2, 0.5),
                        color: [0.62, 0.46, 0.32, 0.8],
                        ..Default::default()
                    },
                );
            }
            SimEvent::EnemySupported { pos, radius, .. } => self.fx.still(
                K::GroundRing,
                *pos + Vec3::Y * 0.15,
                (0.5, *radius),
                0.6,
                [0.72, 0.84, 1.0, 1.0],
                0.7,
            ),
            SimEvent::ItemGained { item, .. } => self.cues.gained.push((*item, 0.0)),
            SimEvent::CoinsGained { .. } => self.cues.coins = 1.0,
            SimEvent::PropBroken { pos, .. } => {
                self.fx.burst(
                    *pos + Vec3::Y * 0.5,
                    Vec3::Y,
                    Burst {
                        kind: K::Petal,
                        count: 22,
                        speed: (2.0, 6.0),
                        up: 0.8,
                        size: (0.13, 0.10),
                        life: (0.5, 1.0),
                        color: [0.62, 0.40, 0.24, 1.0],
                        gravity: 12.0,
                        ..Default::default()
                    },
                );
                self.fx.burst(
                    *pos + Vec3::Y * 0.5,
                    Vec3::Y,
                    Burst {
                        kind: K::Glow,
                        count: 8,
                        speed: (1.0, 4.0),
                        size: (0.10, 0.10),
                        life: (0.6, 1.0),
                        color: [0.85, 0.16, 0.12, 1.0],
                        gravity: 12.0,
                        ..Default::default()
                    },
                );
            }
            SimEvent::SiteUsed { pos, .. } => self.fx.burst(
                *pos + Vec3::Y * 0.8,
                Vec3::Y,
                Burst {
                    kind: K::Glow,
                    count: 22,
                    speed: (1.0, 4.0),
                    up: 1.4,
                    size: (0.08, 0.0),
                    life: (0.5, 1.1),
                    color: [1.0, 0.80, 0.36, 1.0],
                    additive: 1.0,
                    gravity: 2.0,
                    ..Default::default()
                },
            ),
            SimEvent::SecretFound { .. } => self.note("You found something forgotten"),
            SimEvent::SiteDenied { reason, .. } => self.note(match reason {
                pa_sim::events::DenyReason::Coins => "Not enough coins",
                pa_sim::events::DenyReason::Locked => "Not yet",
                _ => "It does not answer",
            }),
            SimEvent::ChallengeStarted { .. } => self.note("Hold your ground"),
            SimEvent::ChallengeEnded { won, .. } => self.note(if *won {
                "The stone is satisfied"
            } else {
                "The stone falls silent"
            }),
            SimEvent::ObjectiveSiteDone { site, done, total } => {
                let name = self.sim.level().sites[*site as usize].name.clone();
                self.cues.banner = Some((name, format!("{done} of {total}"), 0.0));
            }
            SimEvent::ObjectiveCompleted => {
                self.cues.banner = Some((
                    "The bell can be rung".into(),
                    "Call the keeper of this place".into(),
                    0.0,
                ))
            }
            SimEvent::BossStarted { boss, .. } => {
                self.cues.banner =
                    Some((boss.def().title.to_string(), boss.def().epithet.into(), 0.0));
                self.body.trauma = 0.8;
            }
            SimEvent::BossPhase { boss, phase, pos } => {
                self.note(boss.def().phases[*phase as usize].line);
                self.shake(*pos, 0.8);
                self.fx.still(
                    K::GroundRing,
                    *pos + Vec3::Y * 0.2,
                    (1.0, 12.0),
                    0.9,
                    [1.0, 0.6, 0.25, 1.0],
                    0.9,
                );
            }
            SimEvent::BossDefeated { boss, pos } => {
                self.cues.banner = Some(("Laid to rest".into(), boss.def().title.to_string(), 0.0));
                self.shake(*pos, 1.0);
                self.fx.burst(
                    *pos + Vec3::Y * 2.0,
                    Vec3::Y,
                    Burst {
                        kind: K::MapleLeaf,
                        count: 120,
                        speed: (3.0, 12.0),
                        up: 0.8,
                        size: (0.16, 0.12),
                        life: (1.5, 3.5),
                        color: [1.4, 0.6, 0.3, 1.0],
                        gravity: 4.0,
                        ..Default::default()
                    },
                );
            }
            SimEvent::ExitOpened { .. } => self.note("The road onward is open"),
            SimEvent::SeedFound { .. } => self.note("You found an heirloom seed"),
            SimEvent::HeirloomPlanted { pos, .. } => {
                self.note("It will stand when you come back.");
                self.fx.burst(
                    *pos + Vec3::Y * 0.3,
                    Vec3::Y,
                    Burst {
                        kind: K::Glow,
                        count: 14,
                        speed: (0.3, 1.0),
                        up: 1.2,
                        size: (0.05, 0.0),
                        color: [1.0, 0.8, 0.4, 1.0],
                        additive: 1.0,
                        ..Default::default()
                    },
                );
            }
            SimEvent::BossOpened { pos, broken, .. } => {
                if *broken {
                    self.shake(*pos, 0.6);
                    self.fx.still(
                        K::GroundRing,
                        *pos + Vec3::Y * 0.2,
                        (0.5, 7.0),
                        0.6,
                        [1.0, 0.84, 0.42, 1.0],
                        1.0,
                    );
                }
            }
            SimEvent::BossUnravels { boss, pos, .. } => {
                self.note(boss.def().farewell);
                self.shake(*pos, 0.9);
            }
            SimEvent::BossRewarded {
                trophy,
                unhurt,
                swift,
                ..
            } => {
                let why = match (*unhurt, *swift) {
                    (true, true) => "Unhurt and swift: choose twice",
                    (true, false) => "Not a scratch: choose twice",
                    (false, true) => "Swiftly done: choose twice",
                    _ => "Choose a gift",
                };
                self.note(&format!("Trophy: {}. {why}", items::def(*trophy).name));
            }
            SimEvent::FogBegan { seconds } => {
                let p = self.sim.state.player.pos;
                self.cues.fog = (*seconds, *seconds);
                self.fx.burst(
                    p + Vec3::Y,
                    Vec3::Y,
                    Burst {
                        kind: K::Puff,
                        count: 26,
                        speed: (1.0, 4.0),
                        up: 0.2,
                        size: (0.4, 0.9),
                        life: (0.5, 1.2),
                        color: [0.80, 0.82, 0.90, 0.6],
                        gravity: 0.0,
                        ..Default::default()
                    },
                );
            }
            SimEvent::HeirloomHarvested { old, .. } => {
                self.cues.banner = Some((
                    if *old {
                        "The old tree gives again"
                    } else {
                        "The orchard remembers you"
                    }
                    .into(),
                    "Choose its fruit".into(),
                    0.0,
                ));
            }
            SimEvent::CaskBanked { amount, kept, .. } => {
                self.note(&format!("{amount} coins laid in. The cask keeps {kept}"));
            }
            SimEvent::CaskPaid { amount, .. } => {
                self.cues.banner =
                    Some(("The cask gives back".into(), format!("{amount} coins"), 0.0));
            }
            SimEvent::GraveFound { item, .. } => {
                self.cues.banner = Some((
                    "A lantern left for you".into(),
                    items::def(*item).name.to_string(),
                    0.0,
                ));
            }
            other => self.look_event(other),
        }
    }

    pub fn note(&mut self, text: &str) {
        self.cues.note = Some((text.to_string(), 0.0));
    }

    fn camera(&mut self, yaw: f32, pitch: f32, alpha: f32) -> Camera {
        let p = &self.sim.state.player;
        let b = &self.body;
        let mut eye = b.prev.lerp(b.now, alpha);
        eye.y = b.eye_y + pa_sim::player::EYE_HEIGHT + b.dip;
        let still = if self.feel.reduced_motion { 0.0 } else { 1.0 };
        let gait = b.stride * PI / 1.5;
        let bob = self.feel.bob * still * b.speed * (1.0 - b.air);
        eye += Vec3::Y * (gait * 2.0).sin() * 0.022 * bob + right(yaw) * gait.sin() * 0.018 * bob;
        if p.burrowed() {
            eye.y -= 0.9;
        }
        let s = b.trauma * b.trauma * self.feel.shake * still;
        let n = |k: f32| (self.time * k).sin() * (self.time * k * 0.63 + 1.7).cos();
        let sprint = if p.sprinting {
            (b.speed - 0.9).clamp(0.0, 0.5) * 8.0 * still
        } else {
            0.0
        };
        let mut cam = Camera {
            eye,
            yaw: yaw + n(47.0) * 0.03 * s,
            pitch: pitch + n(53.0) * 0.03 * s + b.kick * 0.006,
            roll: (b.roll + n(41.0) * 0.03 * s) * if still > 0.0 { 1.0 } else { 0.0 },
            fov: (self.feel.fov + sprint + self.chain.fov()).to_radians(),
            fp_fov: 50f32.to_radians(),
        };
        if p.health <= 0.0 {
            cam.eye.y -= 1.1;
            cam.roll = 0.5;
        }
        cam
    }

    fn arms(&mut self, lib: &Library, cam: &Camera, alpha: f32, dt: f32, out: &mut Vec<Dynamic>) {
        let name = format!(
            "arms_{}",
            snake(&format!("{:?}", self.sim.state.config.character))
                .rsplit('_')
                .next()
                .unwrap_or("witch")
        );
        let Some(mi) = lib.find(&name).or_else(|| lib.find("arms_witch")) else {
            return;
        };
        let mesh = &lib.meshes[mi];
        let p = &self.sim.state.player;
        let b = &mut self.body;
        let want = match p.action.kind {
            ActionKind::Skill(s) => {
                let i = match s {
                    Skill::Primary => 0,
                    Skill::Secondary => 1,
                    Skill::Ability(i) => 2 + i as usize,
                };
                Some((SKILL_CLIPS[i], action_time(&p.action, alpha)))
            }
            _ => None,
        };
        if want.map(|w| w.0) != b.clip.map(|c| c.0) {
            b.from = b.clip.map(|(c, t)| (c, t, 1.0));
        }
        b.clip = want;
        let mut pose = Pose::bind(mesh);
        if let Some(c) = mesh.clip("idle") {
            pose.apply(mesh, c, self.time, 1.0);
        }
        if let Some((c, t, left)) = &mut b.from {
            *left -= dt / 0.14;
            if let Some(k) = mesh.clip(c) {
                pose.apply(mesh, k, *t, left.max(0.0));
            }
            if *left <= 0.0 {
                b.from = None;
            }
        }
        if let Some((c, t)) = b.clip
            && let Some(k) = mesh.clip(c)
        {
            pose.apply(mesh, k, t, (t / 0.25).min(1.0));
        }
        let lower = if p.health <= 0.0 {
            1.0
        } else if p.sprinting && b.clip.is_none() {
            0.16
        } else {
            0.0
        };
        if lower > 0.0
            && let Some(k) = mesh.clip("lowered")
        {
            pose.apply(mesh, k, 0.0, lower);
        }
        // The hands lag behind the view and swing with the stride.
        let aim = Vec2::new(cam.yaw, cam.pitch);
        let turn = Vec2::new(angle_delta(b.last_aim.x, aim.x), aim.y - b.last_aim.y) / dt.max(1e-3);
        b.last_aim = aim;
        let target = (turn * 0.012).clamp(Vec2::splat(-0.055), Vec2::splat(0.055));
        b.sway += (target - b.sway) * (dt * 11.0).min(1.0);
        let motion = if self.feel.reduced_motion { 0.35 } else { 1.0 };
        let gait = b.stride * PI / 1.5;
        let swing = b.speed * (1.0 - b.air) * self.feel.bob * motion;
        let offset = Vec3::new(
            b.sway.x * 0.5 + gait.sin() * 0.010 * swing,
            -b.sway.y * 0.45 - (gait * 2.0).cos().abs() * 0.010 * swing + b.dip * 0.35
                - b.air * p.vel.y.clamp(-8.0, 8.0) * 0.0035,
            b.kick * 0.022,
        ) * Vec3::new(1.0, 1.0, 1.0);
        let turn = Quat::from_euler(
            glam::EulerRot::YXZ,
            b.sway.x * 0.7,
            -b.sway.y * 0.6 + b.kick * 0.02,
            b.sway.x * 0.5 + gait.sin() * 0.008 * swing,
        );
        let mut d = Dynamic::new(
            mi,
            cam.transform() * Mat4::from_rotation_translation(turn, offset),
        );
        d.joints = pose.skin(mesh);
        d.first_person = true;
        d.shadow = false;
        out.push(d);
    }

    /// Everything to draw, `alpha` of the way from the previous tick to the current one.
    pub fn frame(&mut self, lib: &Library, yaw: f32, pitch: f32, alpha: f32, dt: f32) -> Frame {
        self.time += dt;
        self.mood.step(&self.sim, dt);
        self.environment = self.mood.air(&self.calm);
        let camera = self.camera(yaw, pitch, alpha);
        let wind = Vec3::new(self.environment.wind.x, 0.0, self.environment.wind.y)
            * (0.6 + self.environment.wind_strength);
        self.fx.step(dt, camera.eye, wind);
        let (mut dynamics, mut particles, mut lights) = (vec![], vec![], vec![]);
        self.movers.append(self.time, &mut dynamics);
        let drawn = dynamics.len();
        self.actors
            .draw(&self.sim, lib, alpha, dt, self.time, &mut dynamics);
        self.touch_enemies(&mut dynamics[drawn..]);
        self.sites(lib, dt, &mut dynamics, &mut particles, &mut lights);
        self.pickups(lib, &mut dynamics, &mut particles, &mut lights);
        self.projectiles(
            lib,
            &camera,
            alpha,
            dt,
            &mut dynamics,
            &mut particles,
            &mut lights,
        );
        self.finisher(&camera, dt, &mut particles, &mut lights);
        self.fields(&mut particles, &mut lights);
        if let Some(b) = &self.sim.state.boss {
            let mut stage = Stage {
                particles: &mut particles,
                lights: &mut lights,
                time: self.time,
            };
            if let Some(feet) = self.actors.position(b.enemy, alpha) {
                stage.fight(&self.sim, b, feet, camera.eye, &self.mood);
            }
            boss_show::braziers(&self.sim, lib, &mut dynamics, &mut stage);
        }
        self.allies(lib, &mut dynamics, &mut particles);
        self.statuses(&mut particles);
        self.charge_glow(&camera, &mut particles, &mut lights);
        if self.show_arms && !self.sim.state.player.burrowed() {
            self.arms(lib, &camera, alpha, dt, &mut dynamics);
        }
        let comfort = self.comfort();
        self.chain.frame(
            dt,
            &camera,
            &self.sim.state.player,
            &mut self.fx,
            &mut lights,
            comfort,
        );
        self.fx.collect(&mut particles, &mut lights);
        let c = &mut self.cues;
        for v in [&mut c.hit, &mut c.kill, &mut c.coins]
            .into_iter()
            .chain(&mut c.denied)
            .chain(&mut c.ready)
        {
            *v = (*v - dt * 4.0).max(0.0);
        }
        c.hurt_from.iter_mut().for_each(|h| h.1 += dt);
        c.hurt_from.retain(|h| h.1 < 1.2);
        c.gained.iter_mut().for_each(|h| h.1 += dt);
        c.gained.retain(|h| h.1 < 5.0);
        c.fog.0 = (c.fog.0 - dt).max(0.0);
        if let Some(b) = &mut c.banner {
            b.2 += dt;
        }
        c.banner.take_if(|b| b.2 > 3.6);
        if let Some(n) = &mut c.note {
            n.1 += dt;
        }
        c.note.take_if(|n| n.1 > 2.6);
        if let Some(l) = &mut c.lesson {
            l.1 += dt;
        }
        c.lesson.take_if(|l| l.1 > LESSON);
        // The cards make way as soon as there is something to do.
        let start = self.sim.level().player_start;
        if self.sim.state.player.pos.distance(start) > 5.0 || !self.sim.state.enemies.is_empty() {
            c.cards = c.cards.min(0.3);
        }
        c.cards = (c.cards - dt).max(0.0);
        let p = &self.sim.state.player;
        let throb = if self.feel.flashes {
            0.1 * (self.time * 5.0).sin()
        } else {
            0.0
        };
        let low =
            (1.0 - p.health / (p.max_health() * 0.3).max(1.0)).clamp(0.0, 1.0) * (0.35 + throb);
        let recent = c
            .hurt_from
            .iter()
            .map(|h| 1.0 - h.1 / 1.2)
            .fold(0.0, f32::max);
        Frame {
            camera,
            dynamics,
            particles,
            lights,
            hurt: (recent * 0.7).max(low).min(1.0),
        }
    }

    fn sites(
        &mut self,
        lib: &Library,
        dt: f32,
        out: &mut Vec<Dynamic>,
        particles: &mut Vec<Particle>,
        lights: &mut Vec<PointLight>,
    ) {
        let gate_ready = self.sim.state.objective.complete() && self.sim.state.boss.is_none();
        for (i, (s, st)) in self
            .sim
            .level()
            .sites
            .iter()
            .zip(&self.sim.state.sites)
            .enumerate()
        {
            let spent = st.uses == 0;
            let model = match s.kind {
                SiteKind::Chest | SiteKind::Secret => "chest",
                SiteKind::LargeChest => "chest_large",
                SiteKind::Merchant => "tinker_wagon",
                SiteKind::SacrificeShrine => "shrine_sacrifice",
                SiteKind::ChallengeShrine => "shrine_challenge",
                SiteKind::Recycler => "cider_still",
                SiteKind::ItemChoice => "offering_table",
                SiteKind::Breakable if !spent => "barrel",
                // The bell has done its work once the boss is up, and the arena is left clear.
                SiteKind::BossGate
                    if self.sim.state.boss.is_none() && !self.sim.state.exit_open =>
                {
                    "harvest_bell"
                }
                SiteKind::Exit => "exit_gate",
                SiteKind::Heirloom => match self.sim.plot(i).map(|p| p.growth) {
                    Some(Growth::Sprout) => "heirloom_sprout",
                    Some(Growth::Sapling) => "heirloom_sapling",
                    Some(Growth::Bearing) if spent => "heirloom_tree_bare",
                    Some(Growth::Bearing) => "heirloom_tree",
                    _ => "heirloom_plot",
                },
                SiteKind::Cask => "cider_cask",
                SiteKind::Grave if !spent => "grave_lantern",
                _ => "",
            };
            let at = Mat4::from_translation(s.position) * Mat4::from_rotation_y(s.yaw);
            let beckon = |particles: &mut Vec<Particle>, c: [f32; 4], n: usize| {
                for k in 0..n {
                    let f = (self.time * 0.35 + k as f32 / n as f32).fract();
                    let a = k as f32 * 2.4 + self.time * 0.7;
                    particles.push(Particle::sprite(
                        K::Glow,
                        s.position + Vec3::new(a.cos() * 0.7, 0.3 + f * 1.8, a.sin() * 0.7),
                        0.045,
                        [c[0], c[1], c[2], (f * PI).sin()],
                        1.0,
                    ));
                }
            };
            match s.kind {
                SiteKind::Objective if st.progress < 1.0 => {
                    beckon(particles, [1.0, 0.76, 0.32, 1.0], 9);
                    if st.running.is_some() {
                        particles.push(Particle {
                            age: 0.4,
                            ..Particle::sprite(
                                K::GroundRing,
                                s.position + Vec3::Y * 0.15,
                                self.sim.objective_task(i as u32).map_or(6.0, |t| match t {
                                    pa_sim::sites::ObjectiveTask::Defend { radius, .. } => radius,
                                    _ => 2.0,
                                }),
                                [1.0, 0.76, 0.32, 0.9],
                                0.6,
                            )
                        });
                    }
                }
                SiteKind::SacrificeShrine | SiteKind::ChallengeShrine if !spent => {
                    beckon(particles, [1.0, 0.45, 0.25, 1.0], 5);
                    lights.push(PointLight {
                        position: s.position + Vec3::Y * 0.9,
                        radius: 4.0,
                        color: Vec3::new(1.0, 0.45, 0.15) * 0.8,
                    });
                }
                SiteKind::Grave if !spent => {
                    beckon(particles, [1.0, 0.72, 0.38, 1.0], 6);
                    lights.push(PointLight {
                        position: s.position + Vec3::Y * 1.3,
                        radius: 5.0,
                        color: Vec3::new(1.0, 0.7, 0.32) * 0.7,
                    });
                }
                SiteKind::Heirloom
                    if !spent
                        && self
                            .sim
                            .plot(i)
                            .is_some_and(|p| p.growth == Growth::Bearing) =>
                {
                    beckon(particles, [1.0, 0.55, 0.25, 1.0], 8);
                }
                SiteKind::BossGate if gate_ready => beckon(particles, [1.0, 0.76, 0.32, 1.0], 12),
                SiteKind::Exit if self.sim.state.exit_open => {
                    for k in 0..4 {
                        particles.push(Particle {
                            seed: k as f32 * 0.21,
                            rotation: self.time * 0.3 + k as f32,
                            ..Particle::sprite(
                                K::Glow,
                                s.position + Vec3::Y * (1.2 + k as f32 * 0.7),
                                1.5,
                                [1.0, 0.74, 0.34, 0.35],
                                1.0,
                            )
                        });
                    }
                    beckon(particles, [1.0, 0.76, 0.32, 1.0], 14);
                }
                _ => {}
            }
            let Some(mi) = lib.find(model) else { continue };
            let mesh = &lib.meshes[mi];
            let mut d = Dynamic::new(mi, at);
            let clip = match s.kind {
                SiteKind::Chest | SiteKind::LargeChest | SiteKind::Secret => {
                    let l = &mut self.lids[i];
                    *l = (*l + if spent { dt * 3.0 } else { 0.0 }).min(1.0);
                    Some(("open", *l))
                }
                SiteKind::BossGate => Some(if self.sim.state.boss.is_some() {
                    ("ring", self.time)
                } else {
                    ("still", 0.0)
                }),
                _ => None,
            };
            if let Some((c, t)) = clip
                && let Some(k) = mesh.clip(c)
            {
                let mut pose = Pose::bind(mesh);
                pose.apply(mesh, k, t, 1.0);
                d.joints = pose.skin(mesh);
            }
            out.push(d);
        }
    }

    fn pickups(
        &self,
        lib: &Library,
        out: &mut Vec<Dynamic>,
        particles: &mut Vec<Particle>,
        lights: &mut Vec<PointLight>,
    ) {
        for (id, p) in self.sim.state.pickups.iter() {
            let t = self.time + id.slot as f32 * 0.7;
            let lift = Vec3::Y * (0.18 + (t * 2.2).sin() * 0.05);
            let (model, color) = match p.kind {
                PickupKind::Coins(_) => ("coin", [1.0, 0.80, 0.34, 0.5]),
                PickupKind::Heal(_) => ("healing_apple", [0.5, 1.0, 0.45, 0.7]),
                PickupKind::Item(i) => ("item_lantern", rarity_color(items::def(i).rarity)),
            };
            let Some(mi) = lib.find(model) else { continue };
            let item = matches!(p.kind, PickupKind::Item(_));
            let mut d = Dynamic::new(
                mi,
                Mat4::from_translation(p.pos + lift) * Mat4::from_rotation_y(t * 1.8),
            );
            if item {
                d.tint = Vec3::new(color[0], color[1], color[2]) * 1.2;
                particles.push(Particle::sprite(
                    K::Glow,
                    p.pos + lift + Vec3::Y * 0.25,
                    0.75,
                    [color[0], color[1], color[2], 0.5],
                    1.0,
                ));
                particles.push(Particle::beam(
                    K::Beam,
                    p.pos,
                    p.pos + Vec3::Y * 3.2,
                    0.12,
                    [color[0], color[1], color[2], 0.35],
                    1.0,
                ));
                lights.push(PointLight {
                    position: p.pos + Vec3::Y * 0.6,
                    radius: 4.0,
                    color: light(color, 1.3),
                });
            } else {
                particles.push(Particle::sprite(
                    K::Glow,
                    p.pos + lift,
                    0.28,
                    [color[0], color[1], color[2], 0.35],
                    1.0,
                ));
            }
            out.push(d);
        }
    }

    fn projectiles(
        &mut self,
        lib: &Library,
        cam: &Camera,
        alpha: f32,
        dt: f32,
        out: &mut Vec<Dynamic>,
        particles: &mut Vec<Particle>,
        lights: &mut Vec<PointLight>,
    ) {
        let hand = cam
            .transform()
            .transform_vector3(Vec3::new(-0.30, -0.13, -0.35));
        let sim = &self.sim;
        self.launched.retain(|id, age| {
            *age += dt;
            *age < 0.35 && sim.state.projectiles.get(*id).is_some()
        });
        let pulse = self.seed_pulse();
        let mut last = None;
        for (id, p) in self.sim.state.projectiles.iter() {
            let look = projectile_look(p.kind);
            let mut pos = if p.planted {
                p.pos
            } else {
                p.pos - p.vel * DT * (1.0 - alpha)
            };
            let bent = |t: f32| hand * (1.0 - (t / 0.35).clamp(0.0, 1.0)).powi(2);
            let age = self.launched.get(&id).copied();
            if let Some(t) = age {
                pos += bent(t);
            }
            let speed = p.vel.length();
            let dir = if speed > 0.1 { p.vel / speed } else { Vec3::Z };
            let mut turn = Quat::from_rotation_arc(Vec3::Z, dir);
            if look.spin != 0.0 && !p.planted {
                turn *= Quat::from_rotation_x(self.time * look.spin + id.slot as f32);
            }
            // All seeds that wait swell together; one about to burst swells further.
            let grown = if p.planted {
                1.15 + 0.35 * pulse + if p.fuse.is_some() { 0.6 } else { 0.0 }
            } else {
                1.0
            };
            if let Some(mi) = lib.find(look.model).or_else(|| lib.find("proj_seed")) {
                out.push(Dynamic::new(
                    mi,
                    Mat4::from_translation(pos)
                        * Mat4::from_quat(turn)
                        * Mat4::from_scale(Vec3::splat(look.scale * grown)),
                ));
            }
            let c = look.trail;
            looks::shed(
                &look,
                pos,
                dir,
                id.slot,
                self.time,
                self.feel.reduced_motion,
                particles,
            );
            if p.planted {
                self.waiting_seed(pos, c, pulse, last.replace(pos), particles);
                continue;
            }
            // An arc of light behind it, following the path it flew.
            let n = 6;
            let step = (0.17f32).min(1.6 / speed.max(1.0)) / n as f32;
            let back = |t: f32| {
                let q = pos - p.vel * t - Vec3::Y * 0.5 * p.gravity * t * t;
                age.map_or(q, |a| {
                    if t > a {
                        cam.eye + hand * 1.4
                    } else {
                        q + bent(a - t) - bent(a)
                    }
                })
            };
            for i in 0..n {
                let k = 1.0 - i as f32 / n as f32;
                particles.push(Particle::beam(
                    K::Beam,
                    back(step * i as f32),
                    back(step * (i as f32 + 1.25)),
                    0.034 * look.width * k * (0.5 + p.radius * 2.0).min(1.6),
                    [c[0], c[1], c[2], c[3] * k],
                    0.9,
                ));
            }
            if look.glow > 0.0 {
                particles.push(Particle::sprite(
                    K::Glow,
                    pos,
                    0.24,
                    [c[0], c[1], c[2], 0.32 * look.glow],
                    1.0,
                ));
                if look.light > 0.0 && lights.len() < 8 {
                    lights.push(PointLight {
                        position: pos,
                        radius: 2.6,
                        color: light(c, look.light),
                    });
                }
            }
        }
    }

    fn fields(&self, particles: &mut Vec<Particle>, lights: &mut Vec<PointLight>) {
        for (id, f) in self.sim.state.fields.iter() {
            let hostile = f.side == Side::Enemy;
            if f.kind.of_arena() {
                Stage {
                    particles,
                    lights,
                    time: self.time,
                }
                .ground(f, id.slot as f32 * 0.37);
                continue;
            }
            let look = field_look(f.kind);
            let c = look.color;
            let at = f.pos + Vec3::Y * 0.10;
            let seed = id.slot as f32 * 0.37;
            if f.delay > 0 {
                // Warning on the ground, red for what will hurt the player.
                let w = if hostile {
                    [
                        0.95,
                        0.25,
                        0.18,
                        if self.feel.high_contrast { 1.0 } else { 0.85 },
                    ]
                } else {
                    [c[0], c[1], c[2], 0.6]
                };
                particles.push(Particle {
                    seed,
                    ..Particle::sprite(K::GroundZone, at, f.radius, w, 0.2)
                });
                self.field_edge(particles, f.kind, hostile, at, f.radius, 1.0, seed);
                continue;
            }
            if f.kind == FieldKind::Germination {
                self.germination(f, particles);
                continue;
            }
            if f.kind == FieldKind::HarvestMoon {
                let k = (f.ticks as f32 / 30.0).min(1.0);
                self.ground_loop(
                    particles,
                    f.pos,
                    f.radius,
                    0.14,
                    looks::alpha(look.edge, k),
                    0.8,
                );
            }
            if f.ring {
                self.field_edge(particles, f.kind, hostile, at, f.radius, 1.0, seed);
                for k in 0..28 {
                    let a = k as f32 / 28.0 * TAU;
                    particles.push(Particle {
                        seed: k as f32 * 0.13,
                        ..Particle::sprite(
                            K::Puff,
                            at + Vec3::new(a.cos() * f.radius, 0.12, a.sin() * f.radius),
                            0.28,
                            [0.80, 0.66, 0.44, 0.8],
                            0.0,
                        )
                    });
                }
                continue;
            }
            let fade = (f.ticks as f32 / 30.0).min(1.0);
            particles.push(Particle {
                seed,
                ..Particle::sprite(
                    K::GroundZone,
                    at,
                    f.radius,
                    [c[0], c[1], c[2], if hostile { 0.6 } else { 0.42 } * fade],
                    0.25,
                )
            });
            self.field_edge(particles, f.kind, hostile, at, f.radius, fade, seed);
            let n = (f.radius * 7.0) as usize;
            for k in 0..n {
                let h = |m: f32| ((k as f32 + 1.0) * m + seed).fract();
                let (a, r, t) = (
                    h(0.618) * TAU,
                    h(0.417).sqrt() * f.radius,
                    (self.time * (0.3 + 0.3 * h(0.271)) + h(0.733)).fract(),
                );
                particles.push(self.field_mote(f.kind, f, fade, (a, r, t), (k, n, h(0.9))));
            }
            if look.light > 0.0 && lights.len() < 10 {
                lights.push(PointLight {
                    position: f.pos + Vec3::Y,
                    radius: f.radius * 2.0,
                    color: light(c, look.light * fade),
                });
            }
        }
    }

    /// Screen position of a world point in pixels, and its distance, if it is in front of the camera.
    pub fn project(cam: &Camera, size: Vec2, p: Vec3) -> Option<(Vec2, f32)> {
        let v = cam.view() * Vec4::new(p.x, p.y, p.z, 1.0);
        if v.z > -0.1 {
            return None;
        }
        let k = 1.0 / (cam.fov * 0.5).tan() / -v.z * size.y * 0.5;
        Some((
            Vec2::new(size.x * 0.5 + v.x * k, size.y * 0.5 - v.y * k),
            -v.z,
        ))
    }

    pub fn enemy_position(&self, id: pa_sim::EntityId, alpha: f32) -> Option<Vec3> {
        self.actors.position(id, alpha)
    }
}

/// 1234 as `1234`, 12345 as `12.3k`, and so on.
pub fn short(v: f32) -> String {
    match v {
        v if v < 9999.5 => format!("{:.0}", v.max(1.0)),
        v if v < 1e6 => format!("{:.1}k", v / 1e3),
        v if v < 1e9 => format!("{:.1}m", v / 1e6),
        v => format!("{:.1}b", v / 1e9),
    }
}
