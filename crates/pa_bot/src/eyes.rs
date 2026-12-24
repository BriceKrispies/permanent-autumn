//! What a person at the screen knows, and when. Nothing behind this module may touch the simulation.
//!
//! Known at once (`Body`): the own body, the view, and the gauges of the display that belong to it: health, shield,
//! resource, ammunition, charges, coins.
//!
//! Known after the reaction time (`Percept`, through `Delay`):
//! - Enemies, enemy shots, ground areas, seeds of the own, pickups and breakables inside the view frustum (58 degrees
//!   high, 16:9), large enough on the screen, with a free line from the eye. Of an enemy: kind, place, motion, facing,
//!   health bar, guard, and the pose of its attack. Not the ticks left of it nor where it is aimed.
//! - The minimap: a dot for every awake enemy within 50 m, whatever stands between, without its kind.
//! - Sites: those of the big map from the start, chests from when the minimap first shows them, breakables when seen.
//! - The prompt of the site in reach, the objective count, the boss bar and the seal of its arena.
//! - The direction marks of wounds, and a sound of winding up from something out of view, without a direction.
//!
//! The ground (`Chart`): the big map draws the whole region from the start (terrain, water, roads, steep slopes,
//! buildings, trees), so the walkable grid of the region is taken as known. What the map does not draw but the grid
//! knows is small: barrels, rocks and fences. Distances on it are the player's own reckoning.

use std::collections::VecDeque;

use glam::Vec3;
use pa_sim::action::{ActionKind, Phase};
use pa_sim::character::CharacterId;
use pa_sim::enemy::EnemyKind;
use pa_sim::events::Side;
use pa_sim::field::FieldKind;
use pa_sim::legacy::Growth;
use pa_sim::math::{aim_dir, flat_distance, right};
use pa_sim::pickup::PickupKind;
use pa_sim::player::PLAYER_HEIGHT;
use pa_sim::projectile::ProjectileKind;
use pa_sim::sites::{Interaction, ObjectiveTask};
use pa_sim::stats::Stat;
use pa_sim::{EntityId, ItemId, RunPhase, Sim, SimEvent, Skill};
use pa_world::{NavGrid, RegionId, SiteKind};

/// Ticks between two looks at the world.
pub const LOOK_EVERY: u64 = 2;
/// Nobody reacts faster than this: 180 ms.
pub const FASTEST: u64 = 11;
/// Metres the round minimap covers.
pub const MINIMAP: f32 = 50.0;
/// Half the view in tangents: 58 degrees high at 16:9.
const HALF_HIGH: f32 = 0.554_3;
const HALF_WIDE: f32 = HALF_HIGH * 16.0 / 9.0;
/// Height of the picture in pixels, and the least a thing must cover to be noticed.
const PIXELS: f32 = 941.0;
const NOTICED: f32 = 7.0;
const HEARD: f32 = 25.0;
/// Metres per second on foot, as felt; items and slowness multiply it.
const WALK: f32 = 7.1;

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub tick: u64,
    pub hero: CharacterId,
    pub pos: Vec3,
    pub eye: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub dashing: bool,
    /// In the middle of a skill.
    pub busy: bool,
    pub empowered: bool,
    /// Walking speed now; 0 when rooted or frozen.
    pub speed: f32,
    pub health: f32,
    pub max_health: f32,
    pub shield: f32,
    pub ammo: u32,
    pub max_ammo: u32,
    /// Charged, paid for and lit up on the display.
    pub second: bool,
    pub ready: [bool; 4],
    pub charges: [u32; 4],
    pub drawing: Option<Skill>,
    pub draw: f32,
    pub coins: u32,
}

impl Body {
    pub fn of(sim: &Sim) -> Body {
        let p = &sim.state.player;
        let c = sim.character();
        let lit = |k: usize| p.abilities[k].charges > 0 && p.resource >= c.abilities[k].cost;
        Body {
            tick: sim.state.tick,
            hero: sim.state.config.character,
            pos: p.pos,
            eye: p.eye(),
            vel: p.vel,
            yaw: p.yaw,
            pitch: p.pitch,
            grounded: p.grounded,
            dashing: p.dash.is_some(),
            busy: !p.action.is_none(),
            empowered: p.empowered > 0,
            speed: WALK * p.stats.get(Stat::MoveSpeed) * p.statuses.speed_factor(),
            health: p.health,
            max_health: p.max_health(),
            shield: p.shield,
            ammo: p.ammo,
            max_ammo: p.max_ammo(),
            second: p.secondary.charges > 0 && p.resource >= c.secondary.cost,
            ready: std::array::from_fn(lit),
            charges: p.abilities.map(|a| a.charges),
            drawing: p.holding,
            draw: p.charge,
            coins: p.coins,
        }
    }

    pub fn share(&self) -> f32 {
        self.health / self.max_health.max(1.0)
    }
}

/// The region as the big map shows it.
pub struct Chart {
    pub level: u64,
    pub region: RegionId,
    pub layout: u32,
    pub nav: NavGrid,
    pub arena: (Vec3, f32),
}

impl Chart {
    pub fn of(sim: &Sim) -> Chart {
        let l = sim.level();
        Chart {
            level: l.seed ^ u64::from(sim.state.stage) << 48,
            region: l.region,
            layout: l.layout,
            nav: l.nav.clone(),
            arena: (l.boss_arena.center, l.boss_arena.radius),
        }
    }
}

/// What an enemy's body shows it is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Idle,
    Rising,
    /// Winds up attack `n` of its kind.
    WindUp(u8),
    Strike(u8),
    Recover,
    /// Reeling: open to blows.
    Reeling,
    /// Changing shape; nothing hurts it.
    Changing,
}

#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub id: EntityId,
    pub kind: EnemyKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pose: Pose,
    /// Share of health on its bar.
    pub life: f32,
    pub warded: bool,
    pub guarding: bool,
    pub elite: bool,
    pub immune: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub kind: ProjectileKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub gravity: f32,
    pub radius: f32,
}

/// An area on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub id: EntityId,
    pub kind: FieldKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub growth: f32,
    /// Only the red warning so far.
    pub warning: bool,
    /// Strikes at its rim alone and is jumped over.
    pub ring: bool,
    pub pull: bool,
}

/// Ground that shelters in an arena.
#[derive(Clone, Copy, Debug)]
pub struct Refuge {
    pub id: EntityId,
    pub pos: Vec3,
    pub radius: f32,
    pub fading: bool,
}

/// What a scripted arena shows. See `stage`.
#[derive(Clone, Debug, Default)]
pub struct Stage {
    pub refuges: Vec<Refuge>,
    /// Share of the exposure gauge that is filled.
    pub exposure: f32,
    /// Lines along which something is about to run: two ends and the half width to keep clear.
    pub lanes: Vec<(Vec3, Vec3, f32)>,
    /// A weak point lies open here.
    pub weak: Option<Vec3>,
}

#[derive(Clone, Copy, Debug)]
pub struct Loot {
    pub id: EntityId,
    pub kind: PickupKind,
    pub pos: Vec3,
}

/// A site as the maps show it.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub site: u32,
    pub kind: SiteKind,
    pub pos: Vec3,
    pub price: u32,
    pub open: bool,
    pub progress: f32,
    pub running: bool,
    /// An empty plot wants a seed; the display counts the seeds.
    pub barren: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Prompt {
    pub site: u32,
    pub kind: SiteKind,
    pub denied: bool,
    pub task: Option<ObjectiveTask>,
}

#[derive(Clone, Debug)]
pub struct Percept {
    pub tick: u64,
    pub phase: RunPhase,
    pub foes: Vec<Foe>,
    pub shots: Vec<Shot>,
    pub areas: Vec<Area>,
    /// Own seeds in the ground or on a foe.
    pub seeds: Vec<Vec3>,
    pub loot: Vec<Loot>,
    /// Dots of the minimap, at the player's own height because it shows none.
    pub dots: Vec<Vec3>,
    pub sites: Vec<Mark>,
    pub prompt: Option<Prompt>,
    pub done: u32,
    pub total: u32,
    pub boss: Option<BossBar>,
    pub exit_open: bool,
    pub stage: Stage,
    pub items: Vec<(ItemId, u32)>,
    pub seeds_held: u32,
    /// Directions toward what has just wounded the player.
    pub wounds: Vec<Vec3>,
    /// Something out of view winds up.
    pub noise: bool,
    /// Harm seen to be done: the numbers that fly off enemies.
    pub dealt: f32,
    pub kills: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct BossBar {
    pub id: EntityId,
    pub life: f32,
    pub sealed: bool,
}

/// The camera, for what it frames.
struct Lens {
    eye: Vec3,
    ahead: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Lens {
    fn of(sim: &Sim) -> Lens {
        let p = &sim.state.player;
        let ahead = aim_dir(p.yaw, p.pitch);
        let right = right(p.yaw);
        Lens {
            eye: p.eye(),
            ahead,
            right,
            up: right.cross(ahead),
        }
    }

    /// Whether a point is in the picture and `size` metres there cover enough of it.
    fn frames(&self, p: Vec3, size: f32) -> bool {
        let d = p - self.eye;
        let z = d.dot(self.ahead);
        z > 0.05
            && d.dot(self.right).abs() <= z * HALF_WIDE
            && d.dot(self.up).abs() <= z * HALF_HIGH
            && size / (2.0 * z * HALF_HIGH) * PIXELS >= NOTICED
    }

    fn sees(&self, sim: &Sim, p: Vec3, size: f32) -> bool {
        self.frames(p, size) && sim.place().segment_clear(self.eye, p)
    }

    /// Whether any part of an upright body shows.
    fn sees_body(&self, sim: &Sim, feet: Vec3, height: f32, size: f32) -> bool {
        [0.5, 0.92, 0.12]
            .iter()
            .any(|k| self.sees(sim, feet + Vec3::Y * height * *k, size))
    }
}

#[derive(Default)]
pub struct Eyes {
    level: Option<(u64, u32)>,
    found: Vec<bool>,
    heard: u64,
    wounds: Vec<Vec3>,
    noise: bool,
    dealt: f32,
    kills: u32,
}

impl Eyes {
    /// Takes in this tick. Returns a percept on the ticks on which the eyes sample the world. The caller asks once
    /// per tick of the simulation.
    pub fn look(&mut self, sim: &Sim) -> Option<Percept> {
        let s = &sim.state;
        let level = (s.level_seed, s.stage);
        let fresh = self.level != Some(level);
        if fresh {
            *self = Eyes {
                level: Some(level),
                found: vec![false; sim.level().sites.len()],
                ..Eyes::default()
            };
        }
        let lens = Lens::of(sim);
        if self.heard != s.tick {
            self.heard = s.tick;
            self.listen(sim, &lens);
        }
        (fresh || s.tick.is_multiple_of(LOOK_EVERY)).then(|| self.percept(sim, &lens))
    }

    fn listen(&mut self, sim: &Sim, lens: &Lens) {
        for e in &sim.events {
            match e {
                SimEvent::PlayerHurt { direction, .. } => self.wounds.push(*direction),
                SimEvent::EnemyAttackStarted { pos, .. }
                    if pos.distance(lens.eye) < HEARD && !lens.frames(*pos + Vec3::Y, 9.0) =>
                {
                    self.noise = true;
                }
                SimEvent::EnemyHurt { amount, .. } => self.dealt += amount,
                SimEvent::EnemyDied { .. } => self.kills += 1,
                _ => {}
            }
        }
    }

    fn percept(&mut self, sim: &Sim, lens: &Lens) -> Percept {
        let s = &sim.state;
        let me = s.player.pos;
        let foes = s
            .enemies
            .iter()
            .filter(|(_, e)| e.awake && e.health > 0.0)
            .filter(|(_, e)| lens.sees_body(sim, e.pos, e.def().height, e.def().height))
            .map(|(id, e)| Foe {
                id,
                kind: e.kind,
                pos: e.pos,
                vel: e.vel,
                yaw: e.yaw,
                pose: match (e.action.kind, e.action.phase) {
                    (ActionKind::Rise, _) => Pose::Rising,
                    (ActionKind::Attack(i), Phase::Anticipation) => Pose::WindUp(i),
                    (ActionKind::Attack(i), Phase::Release) => Pose::Strike(i),
                    (ActionKind::Attack(_), Phase::Recovery) => Pose::Recover,
                    (ActionKind::Stagger, _) => Pose::Reeling,
                    (ActionKind::Transform, _) => Pose::Changing,
                    _ => Pose::Idle,
                },
                life: e.health / e.max_health.max(1.0),
                warded: e.shield > 0.0,
                guarding: e.guarding,
                elite: e.elite.is_some(),
                immune: e.invulnerable(),
            })
            .collect();
        let mut shots = vec![];
        let mut seeds = vec![];
        for (_, p) in s.projectiles.iter() {
            if p.planted && p.side == Side::Player {
                if p.fuse.is_none() && lens.sees(sim, p.pos + Vec3::Y * 0.2, 0.5) {
                    seeds.push(p.pos);
                }
            } else if p.side == Side::Enemy && lens.sees(sim, p.pos, (p.radius * 2.0).max(0.3)) {
                shots.push(Shot {
                    kind: p.kind,
                    pos: p.pos,
                    vel: p.vel,
                    gravity: p.gravity,
                    radius: p.radius,
                });
            }
        }
        let stage = stage(sim, lens);
        let areas = s
            .fields
            .iter()
            .filter(|(id, f)| f.side == Side::Enemy && !stage.refuges.iter().any(|r| r.id == *id))
            .filter(|(_, f)| lens.sees_area(sim, f.pos, f.radius))
            .map(|(id, f)| Area {
                id,
                kind: f.kind,
                pos: f.pos,
                vel: f.vel,
                radius: f.radius,
                growth: f.growth,
                warning: f.delay > 0,
                ring: f.ring,
                pull: f.pull > 0.0,
            })
            .collect();
        let loot = s
            .pickups
            .iter()
            .filter(|(_, p)| lens.sees(sim, p.pos + Vec3::Y * 0.3, 0.5))
            .map(|(id, p)| Loot {
                id,
                kind: p.kind,
                pos: p.pos,
            })
            .collect();
        let dots = s
            .enemies
            .iter()
            .filter(|(_, e)| e.awake && flat_distance(e.pos, me) < MINIMAP)
            .map(|(_, e)| Vec3::new(e.pos.x, me.y, e.pos.z))
            .collect();
        Percept {
            tick: s.tick,
            phase: s.phase,
            foes,
            shots,
            areas,
            seeds,
            loot,
            dots,
            sites: self.sites(sim, lens),
            prompt: sim.interaction().map(prompt),
            done: s.objective.done,
            total: s.objective.total,
            boss: s.boss.as_ref().and_then(|b| {
                s.enemies.get(b.enemy).map(|e| BossBar {
                    id: b.enemy,
                    life: e.health / e.max_health.max(1.0),
                    sealed: b.sealed,
                })
            }),
            exit_open: s.exit_open,
            stage,
            items: s.player.items.iter().map(|i| (i.id, i.count)).collect(),
            seeds_held: s.legacy.seeds,
            wounds: std::mem::take(&mut self.wounds),
            noise: std::mem::take(&mut self.noise),
            dealt: std::mem::take(&mut self.dealt),
            kills: std::mem::take(&mut self.kills),
        }
    }

    fn sites(&mut self, sim: &Sim, lens: &Lens) -> Vec<Mark> {
        let s = &sim.state;
        let me = s.player.pos;
        let mut out = vec![];
        for (n, site) in sim.level().sites.iter().enumerate() {
            let st = &s.sites[n];
            let near = flat_distance(site.position, me);
            self.found[n] |= match site.kind {
                SiteKind::Chest | SiteKind::LargeChest => near < MINIMAP,
                SiteKind::Secret => st.discovered && near < MINIMAP,
                SiteKind::Breakable => {
                    near < 30.0 && lens.sees(sim, site.position + Vec3::Y * 0.6, 0.8)
                }
                _ => true,
            };
            if !self.found[n] {
                continue;
            }
            let open = match site.kind {
                SiteKind::Exit => s.exit_open,
                SiteKind::BossGate => s.boss.is_none() && st.uses > 0,
                _ => (st.uses > 0 || st.running.is_some()) && sim.legacy_open(n),
            };
            out.push(Mark {
                site: n as u32,
                kind: site.kind,
                pos: site.position,
                price: st.price,
                open,
                progress: st.progress,
                running: st.running.is_some(),
                barren: sim.plot(n).is_some_and(|p| p.growth == Growth::Empty),
            });
        }
        out
    }
}

impl Lens {
    /// An area shows when its middle or the near part of its rim does.
    fn sees_area(&self, sim: &Sim, pos: Vec3, radius: f32) -> bool {
        let at = pos + Vec3::Y * 0.15;
        let to_eye = Vec3::new(self.eye.x - at.x, 0.0, self.eye.z - at.z);
        let near = at + to_eye.clamp_length_max(radius * 0.9);
        // Standing in it is felt and coloured all over the lower screen.
        to_eye.length() < radius + 0.5
            || self.sees(sim, at, radius)
            || self.sees(sim, near, radius)
            || [-1.0, 1.0]
                .iter()
                .any(|k| self.sees(sim, at + self.right * radius * 0.9 * *k, radius))
    }
}

fn prompt(i: Interaction) -> Prompt {
    Prompt {
        site: i.site,
        kind: i.kind,
        denied: i.denied.is_some(),
        task: i.task,
    }
}

/// Half the width of a lane that something is about to roll down.
const LANE_HALF: f32 = 1.5;

/// What a scripted boss fight shows: safe ground in view, the gauge on the HUD, the warned lanes and an open weak point.
fn stage(sim: &Sim, lens: &Lens) -> Stage {
    let s = &sim.state;
    let Some(boss) = &s.boss else {
        return Stage::default();
    };
    let refuges = s
        .fields
        .iter()
        .filter(|(_, f)| f.kind.is_refuge() && f.delay == 0)
        .filter(|(_, f)| lens.sees_area(sim, f.pos, f.radius))
        .map(|(id, f)| Refuge {
            id,
            pos: f.pos,
            radius: f.radius,
            fading: f.ticks < 40,
        })
        .collect();
    let reach = sim.level().boss_arena.radius;
    let lanes = boss.script.lane.iter().flat_map(|l| {
        let end = l.along * reach;
        l.each().map(move |p| (p - end, p + end, LANE_HALF))
    });
    Stage {
        refuges,
        exposure: boss.script.exposure,
        lanes: lanes.collect(),
        weak: sim.weak_point().filter(|p| lens.sees(sim, *p, 0.5)),
    }
}

/// Holds what was seen until the mind has had time to notice it.
pub struct Delay {
    lag: u64,
    queue: VecDeque<Percept>,
}

impl Delay {
    pub fn new(ticks: u64) -> Delay {
        Delay {
            lag: ticks.max(FASTEST),
            queue: VecDeque::new(),
        }
    }

    pub fn push(&mut self, p: Percept) {
        self.queue.push_back(p);
    }

    /// The next percept old enough at `tick`.
    pub fn due(&mut self, tick: u64) -> Option<Percept> {
        if self.queue.front()?.tick + self.lag > tick {
            return None;
        }
        self.queue.pop_front()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }
}

/// Middle of an upright player standing at `feet`.
pub fn middle(feet: Vec3) -> Vec3 {
    feet + Vec3::Y * PLAYER_HEIGHT * 0.5
}
