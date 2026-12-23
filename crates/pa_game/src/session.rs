//! A run as the player sees it: the simulation plus everything visual that follows from it.

use crate::actors::{Actors, action_time, snake};
use crate::fx::{Burst, Fx};
use crate::minimap::{self, Chart};
use crate::{regions, scenery::Movers};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use pa_asset::{Library, pose::Pose};
use pa_render::{Camera, Dynamic, Environment, Particle, ParticleKind as K, PointLight, Renderer};
use pa_sim::events::{ActorRef, Flavour, Side};
use pa_sim::field::FieldKind;
use pa_sim::items::{self, Rarity};
use pa_sim::math::{aim_dir, angle_delta, flat, right};
use pa_sim::pickup::PickupKind;
use pa_sim::projectile::ProjectileKind;
use pa_sim::status::StatusKind;
use pa_sim::{ActionKind, DT, Input, RunConfig, Sim, SimEvent, Skill};
use pa_world::{Level, SiteKind, Surface};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// Comfort settings that shape the camera.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    pub fov: f32,
    pub bob: f32,
    pub shake: f32,
    pub reduced_motion: bool,
}

impl Default for Feel {
    fn default() -> Self {
        Feel {
            fov: 58.0,
            bob: 1.0,
            shake: 1.0,
            reduced_motion: false,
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

/// How a projectile is drawn.
struct Look {
    model: &'static str,
    scale: f32,
    trail: [f32; 4],
    glow: f32,
    spin: f32,
}

fn projectile_look(k: ProjectileKind) -> Look {
    let l = |model, scale, trail, glow, spin| Look {
        model,
        scale,
        trail,
        glow,
        spin,
    };
    match k {
        ProjectileKind::Seed => l("proj_seed", 1.25, crate::fx::LEAF, 1.0, 0.0),
        ProjectileKind::Thorn => l("proj_thorn", 1.0, [0.60, 0.85, 0.36, 1.0], 0.5, 0.0),
        ProjectileKind::PoisonFragment => {
            l("proj_fragment", 1.0, [0.62, 0.84, 0.22, 1.0], 0.6, 9.0)
        }
        ProjectileKind::RottenApple => {
            l("proj_rotten_apple", 1.0, [0.62, 0.70, 0.22, 0.8], 0.25, 7.0)
        }
        ProjectileKind::StrawBlade => {
            l("proj_straw_blade", 1.0, [0.98, 0.80, 0.36, 0.9], 0.3, 16.0)
        }
        ProjectileKind::HayBale => l("proj_hay_bale", 1.0, [0.90, 0.72, 0.34, 0.5], 0.0, 5.0),
        ProjectileKind::PumpkinBomb => {
            l("proj_pumpkin_bomb", 1.0, [1.0, 0.56, 0.18, 1.0], 0.7, 6.0)
        }
        #[allow(unreachable_patterns)]
        _ => l("proj_seed", 1.0, [1.0, 0.86, 0.6, 1.0], 0.4, 6.0),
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
    pub denied: [f32; 6],
    pub ready: [f32; 4],
    pub coins: f32,
}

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
    pub environment: Environment,
    pub cues: Cues,
    pub feel: Feel,
    /// Arms and weapon are hidden in some captures.
    pub show_arms: bool,
    pub fx: Fx,
    movers: Movers,
    actors: Actors,
    body: Body,
    lids: Vec<f32>,
    /// Shots of the player still on their way from the hand to the line of aim, with their age.
    launched: HashMap<pa_sim::EntityId, f32>,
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
            body: Body {
                prev: pos,
                now: pos,
                eye_y: pos.y,
                last_aim: Vec2::new(sim.state.player.yaw, sim.state.player.pitch),
                ..Default::default()
            },
            chart,
            environment: regions::environment(region),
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
        self.sim.step(input);
        let events = std::mem::take(&mut self.sim.events);
        for e in &events {
            if let SimEvent::EnemyDied { id, .. } = e
                && let Some((_, body)) = dying.iter().find(|(i, _)| i == id)
            {
                self.actors.died(lib, body);
            }
            self.react(e);
        }
        self.sim.events = events;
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
            SimEvent::Dashed { from, dir, .. } => self.fx.burst(
                *from + Vec3::Y * 0.2,
                -*dir,
                Burst {
                    kind: K::MapleLeaf,
                    count: 18,
                    speed: (1.5, 5.0),
                    up: 0.9,
                    size: (0.10, 0.08),
                    life: (0.5, 1.2),
                    color: [1.35, 0.6, 0.3, 1.0],
                    gravity: 4.0,
                    drag: 2.0,
                    ..Default::default()
                },
            ),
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
                self.fx.burst(
                    *origin + *dir * 0.9 - right(self.sim.state.player.yaw) * 0.35 - Vec3::Y * 0.2,
                    *dir,
                    Burst {
                        kind: K::Glow,
                        count: 5,
                        speed: (0.5, 3.0),
                        up: 1.2,
                        size: (0.025, 0.0),
                        life: (0.12, 0.3),
                        color: crate::fx::LEAF,
                        additive: 1.0,
                        ..Default::default()
                    },
                );
                self.fx.flash(
                    *origin + *dir * 0.6,
                    4.0,
                    light(crate::fx::LEAF, 0.35),
                    0.12,
                );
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
            } => {
                let c = projectile_look(*kind).trail;
                self.fx.burst(
                    *pos,
                    *normal,
                    Burst {
                        kind: K::Spark,
                        count: 1,
                        speed: (0.0, 0.1),
                        size: (0.30, 0.08),
                        life: (0.08, 0.13),
                        color: [1.0, 1.0, 0.86, 0.6],
                        additive: 1.0,
                        ..Default::default()
                    },
                );
                self.fx.burst(
                    *pos,
                    *normal,
                    Burst {
                        kind: K::Streak,
                        count: 6,
                        speed: (2.0, 6.0),
                        up: 0.9,
                        size: (0.025, 0.0),
                        life: (0.12, 0.3),
                        color: c,
                        additive: 0.8,
                        gravity: 6.0,
                        stretch: 0.05,
                        ..Default::default()
                    },
                );
                if actor.is_none() {
                    self.fx.burst(
                        *pos,
                        *normal,
                        Burst {
                            kind: K::Puff,
                            count: 3,
                            speed: (0.4, 1.4),
                            up: 0.7,
                            size: (0.06, 0.22),
                            color: [0.84, 0.74, 0.56, 0.6],
                            ..Default::default()
                        },
                    );
                }
            }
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
                let color = if *critical {
                    [1.0, 0.76, 0.24, 1.0]
                } else {
                    [c[0] * 0.4 + 0.6, c[1] * 0.4 + 0.55, c[2] * 0.4 + 0.48, 1.0]
                };
                self.fx.number(
                    *pos + Vec3::Y * 0.5,
                    short(*amount),
                    color,
                    if *critical { 1.45 } else { 1.0 },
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
                self.cues.banner = Some((
                    boss.def().title.to_string(),
                    self.sim.level().region.name().into(),
                    0.0,
                ));
                self.body.trauma = 0.8;
            }
            SimEvent::BossPhase { boss, phase, pos } => {
                self.note(boss.def().phases[*phase as usize].name);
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
            _ => {}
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
            fov: (self.feel.fov + sprint).to_radians(),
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
        let camera = self.camera(yaw, pitch, alpha);
        let wind = Vec3::new(self.environment.wind.x, 0.0, self.environment.wind.y)
            * (0.6 + self.environment.wind_strength);
        self.fx.step(dt, camera.eye, wind);
        let (mut dynamics, mut particles, mut lights) = (vec![], vec![], vec![]);
        self.movers.append(self.time, &mut dynamics);
        self.actors
            .draw(&self.sim, lib, alpha, dt, self.time, &mut dynamics);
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
        self.fields(&mut particles, &mut lights);
        self.allies(lib, &mut dynamics);
        self.statuses(&mut particles, dt);
        if self.show_arms && !self.sim.state.player.burrowed() {
            self.arms(lib, &camera, alpha, dt, &mut dynamics);
        }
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
        if let Some(b) = &mut c.banner {
            b.2 += dt;
        }
        c.banner.take_if(|b| b.2 > 3.6);
        if let Some(n) = &mut c.note {
            n.1 += dt;
        }
        c.note.take_if(|n| n.1 > 2.6);
        let p = &self.sim.state.player;
        let low = (1.0 - p.health / (p.max_health() * 0.3).max(1.0)).clamp(0.0, 1.0)
            * (0.35 + 0.1 * (self.time * 5.0).sin());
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
                SiteKind::BossGate => "harvest_bell",
                SiteKind::Exit => "exit_gate",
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
                    *l = (*l + if spent { dt * 1.6 } else { 0.0 }).min(1.0);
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
            let grown = if p.planted {
                1.1 + 0.12 * (self.time * 6.0 + id.slot as f32).sin()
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
            if p.planted {
                particles.push(Particle::sprite(
                    K::Glow,
                    pos,
                    0.24,
                    [c[0], c[1], c[2], 0.5],
                    1.0,
                ));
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
                    0.034 * k * (0.5 + p.radius * 2.0).min(1.6),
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
                if lights.len() < 8 {
                    lights.push(PointLight {
                        position: pos,
                        radius: 2.6,
                        color: light(c, look.glow * 0.35),
                    });
                }
            }
        }
    }

    fn fields(&self, particles: &mut Vec<Particle>, lights: &mut Vec<PointLight>) {
        for (id, f) in self.sim.state.fields.iter() {
            let hostile = f.side == Side::Enemy;
            let c = match f.kind {
                FieldKind::SporeCloud => [0.86, 0.62, 0.84, 1.0],
                FieldKind::PoisonCloud | FieldKind::RotPuddle => [0.62, 0.80, 0.24, 1.0],
                FieldKind::WildBloom => [0.98, 0.72, 0.80, 1.0],
                FieldKind::ThornRing | FieldKind::FertilePatch => [0.52, 0.84, 0.36, 1.0],
                FieldKind::FlamePatch => [1.0, 0.50, 0.14, 1.0],
                FieldKind::FrostPatch => [0.66, 0.90, 1.0, 1.0],
                FieldKind::ShockRing => [1.0, 0.70, 0.30, 1.0],
                _ => [0.94, 0.84, 0.56, 1.0],
            };
            let at = f.pos + Vec3::Y * 0.10;
            let seed = id.slot as f32 * 0.37;
            if f.delay > 0 {
                // Warning on the ground, red for what will hurt the player.
                let w = if hostile {
                    [0.95, 0.25, 0.18, 0.85]
                } else {
                    [c[0], c[1], c[2], 0.6]
                };
                particles.push(Particle {
                    seed,
                    ..Particle::sprite(K::GroundZone, at, f.radius, w, 0.2)
                });
                continue;
            }
            if f.ring {
                particles.push(Particle {
                    seed,
                    ..Particle::sprite(K::GroundRing, at, f.radius / 0.86, c, 0.7)
                });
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
            let n = (f.radius * 7.0) as usize;
            for k in 0..n {
                let h = |m: f32| ((k as f32 + 1.0) * m + seed).fract();
                let (a, r, t) = (
                    h(0.618) * TAU,
                    h(0.417).sqrt() * f.radius,
                    (self.time * (0.3 + 0.3 * h(0.271)) + h(0.733)).fract(),
                );
                let place = |a: f32, r: f32, y: f32| f.pos + Vec3::new(a.cos() * r, y, a.sin() * r);
                let up = (t * PI).sin() * fade;
                particles.push(match f.kind {
                    FieldKind::FlamePatch => Particle {
                        seed: t,
                        ..Particle::sprite(
                            K::Glow,
                            place(a, r, 0.1 + t * 1.1),
                            0.34 * (1.0 - t) + 0.05,
                            [1.0, 0.62 - 0.35 * t, 0.12, up],
                            1.0,
                        )
                    },
                    FieldKind::WildBloom | FieldKind::FertilePatch => Particle {
                        rotation: a + self.time,
                        seed: t,
                        ..Particle::sprite(
                            K::Petal,
                            place(a + self.time * 0.6, r, 0.15 + t * 1.5),
                            0.10,
                            [c[0], c[1], c[2], up],
                            0.15,
                        )
                    },
                    FieldKind::ThornRing => {
                        let a = k as f32 / n as f32 * TAU;
                        Particle::beam(
                            K::Streak,
                            place(a, f.radius, -0.1),
                            place(a + 0.06, f.radius * 1.05, 0.7 + 0.5 * h(0.31)),
                            0.075,
                            [0.42, 0.34, 0.20, fade],
                            0.0,
                        )
                    }
                    FieldKind::Vortex | FieldKind::ThresherStorm => Particle {
                        seed: h(0.9),
                        rotation: t * 20.0,
                        ..Particle::sprite(
                            K::MapleLeaf,
                            place(a + self.time * 5.0, r * (0.35 + t * 0.65), t * 3.6),
                            0.12,
                            [1.4, 0.8, 0.35, up],
                            0.0,
                        )
                    },
                    FieldKind::FrostPatch => Particle {
                        ..Particle::sprite(
                            K::Spark,
                            place(a, r, 0.1 + t * 0.8),
                            0.10,
                            [0.8, 0.94, 1.0, up],
                            0.8,
                        )
                    },
                    _ => Particle {
                        seed: h(0.9),
                        rotation: a,
                        ..Particle::sprite(
                            K::Puff,
                            place(a + t * 0.5, r, 0.25 + t * 0.9),
                            0.26 + 0.22 * t,
                            [c[0], c[1], c[2], up * 0.5],
                            0.0,
                        )
                    },
                });
            }
            if matches!(f.kind, FieldKind::FlamePatch | FieldKind::WildBloom) {
                lights.push(PointLight {
                    position: f.pos + Vec3::Y,
                    radius: f.radius * 2.0,
                    color: light(c, 1.2 * fade),
                });
            }
        }
    }

    fn allies(&self, lib: &Library, out: &mut Vec<Dynamic>) {
        for (id, a) in self.sim.state.allies.iter() {
            let Some(mi) = lib
                .find(&format!("ally_{}", snake(&format!("{:?}", a.kind))))
                .or_else(|| lib.find("pumpkin_crawler"))
            else {
                continue;
            };
            let mesh = &lib.meshes[mi];
            let mut pose = Pose::bind(mesh);
            let (clip, t) = match a.action.kind {
                ActionKind::Attack(_) => ("attack_0", action_time(&a.action, 0.0)),
                _ => ("move", self.time * 1.3 + id.slot as f32 * 0.3),
            };
            if let Some(c) = mesh.clip(clip) {
                pose.apply(mesh, c, t, 1.0);
            }
            let mut d = Dynamic::new(
                mi,
                Mat4::from_translation(a.pos)
                    * Mat4::from_rotation_y(a.yaw + PI)
                    * Mat4::from_scale(Vec3::splat(0.62)),
            );
            d.joints = pose.skin(mesh);
            d.tint = Vec3::new(0.85, 1.15, 0.85);
            out.push(d);
        }
    }

    /// Slow wisps on everything afflicted.
    fn statuses(&mut self, out: &mut Vec<Particle>, _dt: f32) {
        for (id, e) in self.sim.state.enemies.iter() {
            let Some(p) = self.actors.position(id, 1.0) else {
                continue;
            };
            let d = e.def();
            for (j, (kind, s)) in e.statuses.iter().enumerate() {
                let c = status_color(kind);
                let n = (2.0 + s.power.max(0.0).sqrt()).min(6.0) as usize;
                for k in 0..n {
                    let t = (self.time * 0.9 + k as f32 / n as f32 + j as f32 * 0.17).fract();
                    let a = k as f32 * 2.4 + j as f32 + id.slot as f32;
                    let q = p + Vec3::new(
                        a.cos() * d.radius,
                        d.height * (0.2 + 0.8 * t),
                        a.sin() * d.radius,
                    );
                    out.push(Particle::sprite(
                        if kind == StatusKind::Burn {
                            K::Glow
                        } else {
                            K::Petal
                        },
                        q,
                        if kind == StatusKind::Burn { 0.16 } else { 0.05 },
                        [c[0], c[1], c[2], (t * PI).sin()],
                        if kind == StatusKind::Burn { 1.0 } else { 0.3 },
                    ));
                }
            }
            if e.elite.is_some() {
                out.push(Particle::sprite(
                    K::GroundRing,
                    p + Vec3::Y * 0.08,
                    d.radius * 2.2,
                    [1.0, 0.78, 0.36, 0.8],
                    0.7,
                ));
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
