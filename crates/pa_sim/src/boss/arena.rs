//! What the arena itself does during a boss's phase. Everything is announced on the ground before it acts.
//!
//! In the dark and in the cold only refuges are safe: outside them exposure builds up, and full exposure hurts.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::DT;
use crate::chain::Source;
use crate::combat::EnemyStrike;
use crate::enemy::Enemy;
use crate::events::{Flavour, Side};
use crate::field::{Field, FieldKind};
use crate::math::{flat, flat_distance, forward, right, ticks};
use crate::projectile::{Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::status::{StatusHit, StatusKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const ALL: [Season; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];
}

/// Rules of an arena. Times are in seconds.
#[derive(Clone, Copy, Debug)]
pub enum Arena {
    /// A scythed row through the place where the player stands; its stubble goes on hurting.
    Rows { every: f32, burning: bool },
    /// Bales roll across in lanes with gaps between them.
    Bales { every: f32 },
    /// Every other tile of the dance floor strikes on the beat.
    Dance { beat: f32 },
    /// A line of rockets comes down one after another.
    Fireworks { every: f32, count: u32 },
    /// Banks of spore mist drift across.
    Mist { every: f32 },
    /// Pitch dark but for a few pools of light that move on.
    Dark { pools: u32, radius: f32, stay: f32 },
    /// This many quarters are ruled by their season, and the rule moves on by one quarter each time.
    Seasons { ruled: u32, turn: f32 },
    /// Half the arena is frozen, and then the other half.
    HalfFrost { stay: f32 },
    /// Frost closes in from the edge to this share of the radius, holds and draws back.
    Advance { to: f32, over: f32, hold: f32 },
    /// Only the light of the burning braziers is warm.
    Braziers { lit: u32, stay: f32 },
    /// Icicles fall around the player.
    Icicles { every: f32, count: u32 },
}

/// Seconds by which a refuge outlasts the coming of the next.
const OVERLAP: f32 = 3.0;
/// Seconds outside a refuge before exposure is full, and seconds inside until it is gone.
const EXPOSED_AFTER: f32 = 5.0;
const RECOVERS_IN: f32 = 1.2;
/// Seconds between the blows of full exposure, and the share of maximum health each takes.
const EXPOSURE_PULSE: f32 = 0.75;
const EXPOSURE_BLOW: f32 = 0.05;
/// Bales: seconds of warning, speed, distance between lanes.
pub const LANE_WARNING: f32 = 1.3;
const LANE_SPEED: f32 = 9.5;
const LANE_GAP: f32 = 4.6;
/// Distance between the middles of two dance tiles.
const TILE: f32 = 5.0;
/// Hazards beyond this distance from the player are left out where a rule would cover the whole arena.
const NEARBY: f32 = 13.0;

/// Lanes in which something rolls: along `along`, the middle one through `middle`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lanes {
    pub along: Vec3,
    pub middle: Vec3,
    /// Clock of the script at which they roll.
    pub at: u32,
}

impl Lanes {
    /// Points on the middle line of each lane.
    pub fn each(&self) -> impl Iterator<Item = Vec3> {
        let across = Vec3::new(self.along.z, 0.0, -self.along.x);
        let middle = self.middle;
        (-2..=2).map(move |i| middle + across * i as f32 * LANE_GAP)
    }
}

impl Arena {
    /// What the player is told while the dark or the cold gets to them.
    pub(super) fn refuge_hint(&self) -> Option<&'static str> {
        match self {
            Arena::Dark { .. } => Some("Get into the light"),
            Arena::Advance { .. } => Some("Get out of the frost, toward the middle"),
            Arena::Braziers { .. } => Some("Warm yourself at a burning brazier"),
            _ => None,
        }
    }
}

/// A hazard of the arena before it is placed.
#[derive(Clone, Copy)]
struct Mark {
    kind: FieldKind,
    radius: f32,
    delay: f32,
    seconds: f32,
    /// Coefficient of the boss's damage.
    damage: f32,
    flavour: Flavour,
    status: Option<StatusHit>,
}

impl Mark {
    /// Strikes once when the warning is over.
    const fn blow(kind: FieldKind, radius: f32, delay: f32, damage: f32, flavour: Flavour) -> Mark {
        Mark {
            kind,
            radius,
            delay,
            seconds: 0.2,
            damage,
            flavour,
            status: None,
        }
    }
}

impl Sim {
    /// Runs the arena for a tick. During the entrance only the frost is at work.
    pub(super) fn step_arena(&mut self, e: &Enemy, entering: bool) {
        let Some(fight) = self.state.boss else { return };
        let clock = fight.script.clock - 1;
        let (c, r) = (fight.center, fight.radius);
        let me = self.state.player.pos;
        // How often a rule has had its turn, if this is the tick of one.
        let turn = |every: f32| {
            clock
                .is_multiple_of(ticks(every))
                .then(|| clock / ticks(every))
        };
        for rule in fight.stage().arena {
            if entering && !matches!(rule, Arena::HalfFrost { .. }) {
                continue;
            }
            match *rule {
                Arena::Rows { every, burning } => {
                    if turn(every).is_some_and(|n| n > 0) {
                        self.scythe_row(e, burning);
                    }
                }
                Arena::Bales { every } => {
                    if turn(every).is_some() {
                        let along = forward(self.state.rng.ai.range(0.0, std::f32::consts::TAU));
                        // A little beside the player, so that one lane or a gap is always a step away.
                        let aside = self.state.rng.ai.range(-1.0, 1.0);
                        let middle = me + right(crate::math::yaw_of(along)) * aside;
                        if let Some(b) = &mut self.state.boss {
                            b.script.lane = Some(Lanes {
                                along,
                                middle,
                                at: clock + ticks(LANE_WARNING),
                            });
                        }
                    }
                    if let Some(l) = fight.script.lane.filter(|l| l.at <= clock) {
                        self.roll_bales(e, &l);
                        if let Some(b) = &mut self.state.boss {
                            b.script.lane = None;
                        }
                    }
                }
                Arena::Dance { beat } => {
                    if let Some(n) = turn(beat) {
                        self.light_tiles(e, n, beat);
                    }
                }
                Arena::Fireworks { every, count } => {
                    if turn(every).is_some_and(|n| n > 0) {
                        let way = forward(self.state.rng.ai.range(0.0, std::f32::consts::TAU));
                        for i in 0..count {
                            let mark = Mark::blow(
                                FieldKind::RocketMark,
                                2.3,
                                1.3 + 0.22 * i as f32,
                                0.8,
                                Flavour::Fire,
                            );
                            self.mark(e, me + way * 3.4 * i as f32, &mark);
                        }
                    }
                }
                Arena::Mist { every } => {
                    if turn(every).is_some() {
                        let a = self.state.rng.ai.range(0.0, std::f32::consts::TAU);
                        for i in 0..2 {
                            let from = forward(a + i as f32 * 2.6) * r * 0.8;
                            let mark = Mark {
                                seconds: every,
                                status: Some(StatusHit::new(StatusKind::Poison, 2.0, 1.0)),
                                ..Mark::blow(FieldKind::MistBank, 3.4, 1.5, 0.25, Flavour::Poison)
                            };
                            if let Some(f) = self.mark(e, c + from, &mark) {
                                f.vel = flat(me - (c + from)).normalize_or_zero() * 2.2;
                            }
                        }
                    }
                }
                Arena::Dark {
                    pools,
                    radius,
                    stay,
                } => {
                    if let Some(n) = turn(stay) {
                        let a = self.state.rng.ai.range(0.0, std::f32::consts::TAU);
                        for i in 0..pools {
                            let way = forward(a + i as f32 / pools as f32 * std::f32::consts::TAU);
                            // The first light is where the player stands.
                            let at = if n == 0 && i == 0 {
                                me
                            } else {
                                c + way * r * self.state.rng.ai.range(0.35, 0.65)
                            };
                            self.refuge(FieldKind::LightPool, at, radius, stay + OVERLAP);
                        }
                    }
                }
                Arena::Seasons { ruled, turn: long } => {
                    if let Some(n) = turn(long) {
                        for k in 0..ruled {
                            self.rule_quarter(e, n + k, long);
                        }
                    }
                }
                Arena::HalfFrost { stay } => {
                    if let Some(n) = turn(stay) {
                        // First the half behind the boss.
                        let side = flat(fight.script.to - me).normalize_or(Vec3::X);
                        let side = if n % 2 == 0 { side } else { -side };
                        self.freeze_half(e, side, stay);
                    }
                }
                Arena::Advance { to, over, hold } => {
                    let whole = 2.0 * over + hold;
                    if turn(whole).is_some()
                        && let Some(f) = self.refuge(FieldKind::ThawedGround, c, r + 1.0, whole)
                    {
                        f.growth = -(r * (1.0 - to)) / over;
                    }
                    let at = clock % ticks(whole);
                    let turned = if at == ticks(over) {
                        Some(0.0)
                    } else if at == ticks(over + hold) {
                        Some(r * (1.0 - to) / over)
                    } else {
                        None
                    };
                    if let Some(growth) = turned {
                        for (_, f) in self.state.fields.iter_mut() {
                            if f.kind == FieldKind::ThawedGround {
                                f.growth = growth;
                            }
                        }
                    }
                }
                Arena::Braziers { lit, stay } => {
                    if let Some(n) = turn(stay) {
                        for k in 0..lit {
                            // Lit ones face each other; the next to burn stands beside the last.
                            let q = n + k * 2;
                            let at = c + brazier(q) * r;
                            self.refuge(FieldKind::BrazierGlow, at, 5.2, stay + OVERLAP);
                        }
                    }
                }
                Arena::Icicles { every, count } => {
                    if turn(every).is_some_and(|n| n > 0) {
                        for i in 0..count {
                            let mark = Mark {
                                status: Some(StatusHit::new(StatusKind::Frost, 1.5, 1.0)),
                                ..Mark::blow(
                                    FieldKind::IcicleMark,
                                    1.8,
                                    1.2 + 0.1 * i as f32,
                                    0.6,
                                    Flavour::Frost,
                                )
                            };
                            let at = self.scattered(me, i, 5.5);
                            self.mark(e, at, &mark);
                        }
                    }
                }
            }
        }
        if !entering {
            self.expose(e, clock);
        }
    }

    /// Places a hazard if there is ground for it inside the arena.
    fn mark(&mut self, e: &Enemy, at: Vec3, m: &Mark) -> Option<&mut Field> {
        let fight = self.state.boss?;
        if flat_distance(at, fight.center) > fight.radius + 0.5 {
            return None;
        }
        let at = Vec3::new(at.x, fight.center.y, at.z);
        let y = self.place.ground(at + Vec3::Y, 0.2, 0.5).y;
        let source = Source::Enemy(e.kind);
        let at = Vec3::new(at.x, y, at.z);
        let mut f = Field::new(m.kind, Side::Enemy, at, m.radius, m.seconds, source);
        f.damage = e.damage * m.damage;
        f.delay = ticks(m.delay);
        f.flavour = m.flavour;
        f.status = m.status;
        let id = self.spawn_field(f)?;
        self.state.fields.get_mut(id)
    }

    fn refuge(
        &mut self,
        kind: FieldKind,
        at: Vec3,
        radius: f32,
        seconds: f32,
    ) -> Option<&mut Field> {
        let y = self.place.ground(at + Vec3::Y, 0.2, 0.5).y;
        let at = Vec3::new(at.x, y, at.z);
        let f = Field::new(kind, Side::Enemy, at, radius, seconds, Source::World);
        let id = self.spawn_field(f)?;
        self.state.fields.get_mut(id)
    }

    fn scythe_row(&mut self, e: &Enemy, burning: bool) {
        let way = forward(self.state.rng.ai.range(0.0, std::f32::consts::TAU));
        let me = self.state.player.pos;
        let (kind, flavour) = if burning {
            (FieldKind::BurningRow, Flavour::Fire)
        } else {
            (FieldKind::ScythedRow, Flavour::Physical)
        };
        let mark = Mark {
            seconds: 4.0,
            ..Mark::blow(kind, 1.5, 1.4, 0.35, flavour)
        };
        for i in -6..=6 {
            self.mark(e, me + way * i as f32 * 2.4, &mark);
        }
    }

    fn roll_bales(&mut self, e: &Enemy, lanes: &Lanes) {
        let Some(fight) = self.state.boss else { return };
        for p in lanes.each() {
            // Where the lane enters the arena.
            let to = flat(p - fight.center);
            let along = to.dot(lanes.along);
            let aside = (to - lanes.along * along).length();
            let reach = fight.radius - 1.0;
            if aside >= reach {
                continue;
            }
            let half = (reach * reach - aside * aside).sqrt();
            let from = p - lanes.along * (along + half);
            let y = self.place.ground(from + Vec3::Y, 0.4, 0.5).y;
            let mut b = Projectile::new(
                ProjectileKind::HayBale,
                Side::Enemy,
                Vec3::new(from.x, y + 0.9, from.z),
                lanes.along * LANE_SPEED,
                Source::Enemy(e.kind),
            );
            b.radius = 0.8;
            b.damage = e.damage * 0.9;
            b.ticks = ticks(2.0 * half / LANE_SPEED);
            self.spawn_projectile(b);
        }
    }

    fn light_tiles(&mut self, e: &Enemy, n: u32, beat: f32) {
        let Some(fight) = self.state.boss else { return };
        let me = self.state.player.pos;
        let mark = Mark::blow(FieldKind::DanceTile, 2.3, beat * 0.55, 0.7, Flavour::Sound);
        let near = |v: f32, c: f32| ((v - c) / TILE).round() as i32;
        let (x, z) = (near(me.x, fight.center.x), near(me.z, fight.center.z));
        for i in x - 3..=x + 3 {
            for j in z - 3..=z + 3 {
                let at = fight.center + Vec3::new(i as f32, 0.0, j as f32) * TILE;
                let lit = (i + j).rem_euclid(2) as u32 == n % 2;
                if lit && flat_distance(at, me) <= NEARBY {
                    self.mark(e, at, &mark);
                }
            }
        }
    }

    /// Lets its season rule the quarter `k`.
    fn rule_quarter(&mut self, e: &Enemy, k: u32, turn: f32) {
        let Some(fight) = self.state.boss else { return };
        let season = Season::ALL[k as usize % 4];
        let (status, damage, pull) = match season {
            Season::Spring => (Some((StatusKind::Poison, 2.0, 1.5)), 0.25, 0.0),
            Season::Summer => (Some((StatusKind::Burn, 2.0, 3.0)), 0.3, 0.0),
            // The gale drives the player out rather than in.
            Season::Autumn => (None, 0.3, -3.0),
            Season::Winter => (Some((StatusKind::Frost, 2.0, 1.0)), 0.3, 0.0),
        };
        let flavour = [
            Flavour::Nature,
            Flavour::Fire,
            Flavour::Wind,
            Flavour::Frost,
        ][k as usize % 4];
        let mark = Mark {
            kind: FieldKind::SeasonGround(season),
            radius: 0.0,
            delay: 2.8,
            seconds: turn - 3.0,
            damage,
            flavour,
            status: status.map(|(k, s, p)| StatusHit::new(k, s, p)),
        };
        // Circles that fill a quarter: distance, angle within it and size, all in shares.
        const FILL: [(f32, f32, f32); 6] = [
            (0.34, 0.5, 0.16),
            (0.62, 0.24, 0.17),
            (0.62, 0.76, 0.17),
            (0.86, 0.14, 0.15),
            (0.88, 0.5, 0.15),
            (0.86, 0.86, 0.15),
        ];
        for (d, a, size) in FILL {
            let yaw = (k as f32 + a) * std::f32::consts::FRAC_PI_2;
            let at = fight.center + forward(yaw) * fight.radius * d;
            let mark = Mark {
                radius: fight.radius * size,
                ..mark
            };
            if let Some(f) = self.mark(e, at, &mark) {
                f.pull = pull;
            }
        }
    }

    fn freeze_half(&mut self, e: &Enemy, side: Vec3, stay: f32) {
        let Some(fight) = self.state.boss else { return };
        let gap = fight.radius * 0.28;
        let mark = Mark {
            seconds: stay - 2.0,
            status: Some(StatusHit::new(StatusKind::Frost, 1.0, 1.0)),
            ..Mark::blow(FieldKind::RimeIce, gap * 0.6, 2.0, 0.15, Flavour::Frost)
        };
        for i in -4..=4 {
            for j in -4..=4 {
                let off = Vec3::new(i as f32, 0.0, j as f32) * gap;
                if off.dot(side) > gap * 0.7 {
                    self.mark(e, fight.center + off, &mark);
                }
            }
        }
    }

    /// Lets the dark or the cold get to a player outside every refuge.
    fn expose(&mut self, e: &Enemy, clock: u32) {
        let feet = self.state.player.pos;
        let safe = self
            .state
            .fields
            .iter()
            .any(|(_, f)| f.kind.is_refuge() && f.contains(feet, 0.0));
        let Some(fight) = &mut self.state.boss else {
            return;
        };
        let flavour = match fight.stage().arena.iter().find_map(|a| match a {
            Arena::Dark { .. } => Some(Flavour::Arcane),
            Arena::Advance { .. } | Arena::Braziers { .. } => Some(Flavour::Frost),
            _ => None,
        }) {
            Some(f) => f,
            None => return,
        };
        let s = &mut fight.script;
        s.exposure = if safe {
            (s.exposure - DT / RECOVERS_IN).max(0.0)
        } else {
            (s.exposure + DT / EXPOSED_AFTER).min(1.0)
        };
        if s.exposure >= 1.0 && clock.is_multiple_of(ticks(EXPOSURE_PULSE)) {
            let strike = EnemyStrike {
                amount: self.state.player.max_health() * EXPOSURE_BLOW,
                flavour,
                source: Source::Enemy(e.kind),
                status: None,
                origin: e.pos,
            };
            self.damage_player(&strike);
        }
    }
}

/// Place of brazier `k` of four as a share of the arena's radius from its centre.
fn brazier(k: u32) -> Vec3 {
    forward((k % 4) as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4) * 0.55
}

impl super::BossFight {
    /// Where the braziers of the arena stand, if its present phase has any.
    pub fn braziers(&self) -> Vec<Vec3> {
        let has = |a: &Arena| matches!(a, Arena::Braziers { .. });
        if !self.stage().arena.iter().any(has) {
            return Vec::new();
        }
        (0..4)
            .map(|k| self.center + brazier(k) * self.radius)
            .collect()
    }
}
