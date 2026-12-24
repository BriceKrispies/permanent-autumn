//! Fighting: what threatens and when, where to step, whom to strike and with what.

use glam::{Vec2, Vec3};
use pa_sim::character::{CharacterId, Skill};
use pa_sim::enemy::{EnemyKind, Pattern};
use pa_sim::math::{aim_dir, flat, flat_distance, forward, rotate_y, yaw_of};
use pa_world::Rng;

use crate::eyes::{Body, Pose, middle};
use crate::hands::{Intent, Press};
use crate::memory::{Known, Memory};
use crate::travel::Roads;

/// Width of the own body plus a margin for error.
const ME: f32 = 0.35;
const CARE: f32 = 0.55;
/// Seconds a step is thought ahead.
const AHEAD: f32 = 1.1;

#[derive(Clone, Copy, Debug)]
enum Shape {
    Disc {
        at: Vec3,
        v: Vec3,
        r: f32,
    },
    /// Part of a disc within `half` radians of `yaw`.
    Sector {
        at: Vec3,
        yaw: f32,
        half: f32,
        r: f32,
    },
    Lane {
        a: Vec3,
        b: Vec3,
        r: f32,
    },
}

impl Shape {
    /// Metres outside the shape at `t` seconds from now; negative inside.
    fn gap(&self, p: Vec3, t: f32) -> f32 {
        match *self {
            Shape::Disc { at, v, r } => flat_distance(at + v * t, p) - r,
            Shape::Sector { at, yaw, half, r } => {
                let to = flat(p - at);
                let d = to.length() - r;
                let off = to.angle_between(forward(yaw));
                if to.length() < 0.6 || off <= half {
                    d
                } else {
                    d.max(to.length() * (off - half).min(1.5).sin())
                }
            }
            Shape::Lane { a, b, r } => {
                let (d, p) = (flat(b - a), flat(p - a));
                let k = (p.dot(d) / d.length_squared().max(1e-3)).clamp(0.0, 1.0);
                (p - d * k).length() - r
            }
        }
    }
}

/// Harm expected at a place during a span of seconds from now.
#[derive(Clone, Copy, Debug)]
struct Threat {
    shape: Shape,
    from: f32,
    to: f32,
    weight: f32,
    /// Hurts for as long as one stays, not once.
    lasts: bool,
}

/// How a character likes to fight.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Metres kept between the bodies.
    near: f32,
    far: f32,
    /// How far it opens a fight.
    pub sight: f32,
    melee: bool,
    /// Speed and gravity of the basic shot, for the lead.
    shot: f32,
    drop: f32,
    /// Height on the target aimed at, as a share.
    height: f32,
}

impl Style {
    pub fn of(hero: CharacterId) -> Style {
        match hero {
            CharacterId::OrchardWitch => Style {
                near: 8.0,
                far: 17.0,
                sight: 34.0,
                melee: false,
                shot: 55.0,
                drop: 4.0,
                height: 0.5,
            },
            CharacterId::Reaper => Style {
                near: 0.0,
                far: 1.7,
                sight: 24.0,
                melee: true,
                shot: 1000.0,
                drop: 0.0,
                height: 0.55,
            },
            // The upper body is the weak point of the arrows.
            CharacterId::Huntsman => Style {
                near: 11.0,
                far: 23.0,
                sight: 40.0,
                melee: false,
                shot: 60.0,
                drop: 2.0,
                height: 0.8,
            },
            CharacterId::Scarecrow => Style {
                near: 7.0,
                far: 15.0,
                sight: 32.0,
                melee: false,
                shot: 34.0,
                drop: 0.0,
                height: 0.55,
            },
        }
    }
}

/// Where the mind wants to be apart from the fight.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pull {
    /// Direction of the way, and how much it matters.
    pub dir: Vec3,
    pub weight: f32,
    /// A place not to leave: middle and radius.
    pub leash: Option<(Vec3, f32)>,
    /// Hands are busy at a site: stand unless it hurts.
    pub stand: bool,
}

#[derive(Default)]
pub struct Fight {
    pub target: Option<pa_sim::EntityId>,
    side: f32,
    /// Foes not worth going after for a while.
    pub ignored: Vec<(pa_sim::EntityId, u64)>,
    step: Option<u8>,
    decided: u64,
    /// Danger of the chosen step, in points of ten health.
    pub danger: f32,
    dash: Option<(u8, u64)>,
    /// The next ability may be used from here on: one thing at a time.
    breath: u64,
    /// The ability being pressed, the charges it had, and when to give up on it.
    casting: Option<(usize, u32, u64)>,
    pub saying: &'static str,
}

impl Fight {
    pub fn new() -> Fight {
        Fight {
            side: 1.0,
            ..Fight::default()
        }
    }

    pub fn drop_target(&mut self, now: u64, seconds: u64) {
        if let Some(t) = self.target.take() {
            self.ignored.push((t, now + seconds * 60));
        }
    }

    /// Picks whom to strike: near, weak, dangerous, and not far from where the view already points.
    pub fn choose(&mut self, m: &Memory, b: &Body, style: &Style, lag: u64) {
        self.ignored.retain(|i| i.1 > b.tick);
        let open_boss = m.stage.weak.is_some();
        // How far the boss is, for one who has to be close to it.
        let boss_gap = m
            .foes
            .iter()
            .find(|k| k.boss() && !k.foe.immune)
            .map(|k| flat_distance(k.at(b.tick), b.pos) - k.foe.kind.def().radius);
        let mut best: Option<(f32, pa_sim::EntityId)> = None;
        for k in &m.foes {
            let at = k.at(b.tick);
            let d = at.distance(b.pos) - k.foe.kind.def().radius;
            let shunned = self.ignored.iter().any(|i| i.0 == k.foe.id);
            let crowding = d < 5.0;
            if k.foe.immune || k.foe.pose == Pose::Rising && d > 14.0 || shunned && !crowding {
                continue;
            }
            if d > style.sight + if k.boss() { 25.0 } else { 0.0 } {
                continue;
            }
            let to = flat(at - b.pos).normalize_or_zero();
            let off = to.angle_between(forward(b.yaw));
            let mut score = d + off * 3.0 + k.foe.life * 5.0;
            score += if k.in_view(b.tick, lag) { 0.0 } else { 14.0 };
            score -= match k.foe.kind {
                // Those that shield, call for others or throw from afar.
                // A scythe cannot catch those that keep away, so far ones are left to come.
                _ if style.melee && d > 9.0 => 0.0,
                EnemyKind::AnimatedMask | EnemyKind::AppleSpirit | EnemyKind::BellSpirit => 6.0,
                EnemyKind::LivingLantern
                | EnemyKind::WoodlandArcher
                | EnemyKind::FrostboundMonk => 4.0,
                _ => 0.0,
            };
            if k.foe.guarding {
                score += 8.0;
            }
            if self.target == Some(k.foe.id) {
                score -= 5.0;
            }
            if style.melee {
                // Out of a scythe's reach.
                score += ((at.y - b.pos.y).abs() - 2.2).max(0.0) * 6.0;
            }
            if k.boss() {
                score += if open_boss {
                    -40.0
                } else if style.melee {
                    -25.0
                } else if d < 11.0 && !k.in_view(b.tick, lag + 20) {
                    // Never the back to a boss that is close.
                    -14.0
                } else {
                    9.0
                };
            } else if style.melee
                && !open_boss
                && d < 3.5
                && boss_gap.is_some_and(|g| g > 7.0 || b.share() < 0.6 && g > 4.5)
            {
                // Those at hand feed the scythe while the boss is away.
                score -= 34.0;
            }
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, k.foe.id));
            }
        }
        self.target = best.map(|x| x.1);
    }

    pub fn known<'a>(&self, m: &'a Memory) -> Option<&'a Known> {
        let t = self.target?;
        m.foes.iter().find(|k| k.foe.id == t)
    }

    // ---------------------------------------------------------------------------------------------- threats

    fn threats(&self, m: &Memory, b: &Body) -> Vec<Threat> {
        let now = b.tick;
        let secs = |ticks: u64| ticks as f32 / 60.0;
        let mut out = vec![];
        for k in &m.foes {
            let Some(a) = k.attack() else { continue };
            let def = k.foe.kind.def();
            let at = k.at(now);
            if flat_distance(at, b.pos) > 38.0 {
                continue;
            }
            let age = secs(now - k.since.min(now));
            // Knows from experience how long each move takes.
            let (from, to) = match k.foe.pose {
                Pose::WindUp(_) => {
                    let left = (a.anticipation - age).max(0.0);
                    (left, left + a.release)
                }
                _ => (0.0, (a.release - age).max(0.0)),
            };
            let weight = def.damage * a.damage / 10.0;
            let to_me = flat(b.pos - at);
            // Turns after the player until its aim is set.
            let yaw = match k.mark {
                Some(p) if flat_distance(p, at) > 0.4 => yaw_of(p - at),
                _ => yaw_of(to_me),
            };
            let dir = forward(yaw);
            let mut add = |shape, from: f32, to: f32, lasts| {
                out.push(Threat {
                    shape,
                    from,
                    to,
                    weight,
                    lasts,
                });
            };
            match a.pattern {
                Pattern::Sweep { reach, half_angle } => {
                    let half = if k.mark.is_some() {
                        half_angle + 0.15
                    } else {
                        3.2
                    };
                    add(
                        Shape::Sector {
                            at,
                            yaw,
                            half,
                            r: reach + ME,
                        },
                        from,
                        from + 0.1,
                        false,
                    );
                }
                Pattern::Rush { speed, width } => {
                    let long = speed * a.release + 1.0;
                    let run = to_me.length() / speed;
                    add(
                        Shape::Lane {
                            a: at,
                            b: at + dir * long,
                            r: width + ME + 0.15,
                        },
                        from + (run - 0.12).max(0.0),
                        (from + run + 0.2).min(to.max(from + 0.1)),
                        false,
                    );
                }
                Pattern::Leap { radius } => {
                    let spot = k.mark.unwrap_or(b.pos + flat(b.vel) * 0.15);
                    add(
                        Shape::Disc {
                            at: spot,
                            v: Vec3::ZERO,
                            r: radius + ME,
                        },
                        (to - 0.1).max(0.0),
                        to + 0.05,
                        false,
                    );
                }
                Pattern::Slam { radius, ahead, .. } => {
                    add(
                        Shape::Disc {
                            at: at + dir * ahead,
                            v: Vec3::ZERO,
                            r: radius + ME,
                        },
                        from,
                        from + 0.12,
                        false,
                    );
                }
                Pattern::Storm { radius, .. } => {
                    add(
                        Shape::Disc {
                            at,
                            v: flat(k.foe.vel) * 0.7,
                            r: radius + ME + 1.2,
                        },
                        from,
                        to.max(from + 0.2),
                        true,
                    );
                }
                Pattern::Lob { burst, .. } => {
                    if let (Some(spot), Pose::WindUp(_)) = (k.mark, k.foe.pose) {
                        add(
                            Shape::Disc {
                                at: spot,
                                v: Vec3::ZERO,
                                r: burst + ME,
                            },
                            from + 0.5,
                            from + 1.0,
                            false,
                        );
                    }
                }
                Pattern::Deny { hazard, .. } => {
                    if let Some(spot) = k.mark {
                        add(
                            Shape::Disc {
                                at: spot,
                                v: Vec3::ZERO,
                                r: hazard.radius + ME,
                            },
                            from + hazard.delay,
                            from + hazard.delay + 1.0,
                            true,
                        );
                    }
                }
                _ => {}
            }
        }
        for (a, seen) in &m.areas {
            if a.ring || (a.pos.y - b.pos.y).abs() > 3.5 {
                continue;
            }
            let age = secs(now - seen.min(&now));
            out.push(Threat {
                shape: Shape::Disc {
                    at: a.pos + a.vel * age,
                    v: a.vel,
                    r: a.radius + a.growth * age + ME + if a.pull { 1.4 } else { 0.1 },
                },
                from: if a.warning { 0.3 } else { 0.0 },
                to: AHEAD,
                weight: 0.55,
                lasts: true,
            });
        }
        let age = secs(now - m.tick.min(now));
        for s in m.shots.iter().filter(|s| s.gravity > 1.0) {
            // A lob: comes down where it reaches the ground under the player.
            let v = s.vel.y - s.gravity * age;
            let y = s.pos.y + s.vel.y * age - 0.5 * s.gravity * age * age - b.pos.y;
            let root = v * v + 2.0 * s.gravity * y;
            if root < 0.0 {
                continue;
            }
            let t = (v + root.sqrt()) / s.gravity;
            out.push(Threat {
                shape: Shape::Disc {
                    at: s.pos + flat(s.vel) * (age + t),
                    v: Vec3::ZERO,
                    r: 2.3 + ME,
                },
                from: (t - 0.08).max(0.0),
                to: t + 0.08,
                weight: 1.0,
                lasts: false,
            });
        }
        for (a, z, r) in &m.stage.lanes {
            out.push(Threat {
                shape: Shape::Lane {
                    a: *a,
                    b: *z,
                    r: *r,
                },
                from: 0.3,
                to: AHEAD,
                weight: 2.0,
                lasts: false,
            });
        }
        out
    }

    /// Harm expected on a straight walk at `v` that ends after `room` metres. Before `safe` seconds nothing counts.
    fn harm(&self, m: &Memory, b: &Body, threats: &[Threat], v: Vec3, room: f32, safe: f32) -> f32 {
        let speed = v.length();
        let place = |t: f32| b.pos + v.normalize_or_zero() * (speed * t).min(room);
        let mut sum = 0.0;
        for h in threats {
            let from = h.from.max(safe);
            if from > h.to || from > AHEAD + 0.5 {
                continue;
            }
            let to = h.to.min(AHEAD + 0.5).max(from);
            let (mut most, mut mean) = (0.0f32, 0.0);
            for i in 0..4 {
                let t = from + (to - from) * i as f32 / 3.0;
                let inside = (1.0 - h.shape.gap(place(t), t).max(0.0) / CARE).clamp(0.0, 1.0);
                most = most.max(inside);
                mean += inside / 4.0;
            }
            let felt = if h.lasts {
                0.25 * most + 0.9 * mean
            } else {
                most
            };
            sum += h.weight * felt / (1.0 + 0.5 * from);
        }
        let age = (b.tick - m.tick.min(b.tick)) as f32 / 60.0;
        for s in m.shots.iter().filter(|s| s.gravity <= 1.0) {
            let r0 = s.pos + s.vel * age - middle(b.pos);
            let rv = s.vel - v;
            let t = -flat(r0).dot(flat(rv)) / flat(rv).length_squared().max(0.01);
            if t < safe || t > 1.3 {
                continue;
            }
            // Past the end of the walk the player stands.
            let p = s.pos + s.vel * (age + t) - middle(place(t));
            if p.y.abs() > 1.2 + s.radius {
                continue;
            }
            let gap = flat(p).length() - s.radius - ME;
            sum += (1.0 - gap.max(0.0) / CARE).clamp(0.0, 1.0) * 1.0 / (1.0 + 0.6 * t);
        }
        sum
    }

    // ---------------------------------------------------------------------------------------------- steps

    /// Decides where to step, and jumps over rings. Everything that wants something of the feet is weighed here.
    #[allow(clippy::too_many_arguments)]
    pub fn steer(
        &mut self,
        m: &Memory,
        b: &Body,
        roads: &Roads,
        style: &Style,
        pull: &Pull,
        rng: &mut Rng,
        out: &mut Intent,
    ) {
        out.jump |= b.grounded && self.ring_comes(m, b);
        if b.tick < self.decided + 3 {
            out.step = self.step;
            self.run_dash(b, out);
            return;
        }
        self.decided = b.tick;
        if rng.chance(0.03) {
            self.side = -self.side;
        }
        let threats = self.threats(m, b);
        let target = self.known(m).copied();
        let hurt = b.share() < 0.4 && !(style.melee && b.share() > 0.2);
        let run = if b.busy && out.primary != Press::Up {
            1.0
        } else {
            1.45
        };
        let mut best: Option<(f32, Option<u8>, f32)> = None;
        for k in 0..9u8 {
            let step = (k > 0).then(|| k - 1);
            let dir = step.map_or(Vec3::ZERO, |s| {
                rotate_y(forward(b.yaw), -f32::from(s) * std::f32::consts::FRAC_PI_4)
            });
            let speed = b.speed
                * if matches!(step, Some(0..=2 | 6 | 7)) {
                    run
                } else {
                    1.0
                };
            let want = speed * AHEAD;
            let room = if step.is_some() {
                roads.room(b.pos, dir, want.min(6.0))
            } else {
                0.0
            };
            let room = if room >= want.min(6.0) { want } else { room };
            let harm = self.harm(m, b, &threats, dir * speed, room, 0.0);
            let end = b.pos + dir * room.min(want * 0.75);
            let mut score = harm * if hurt { 14.0 } else { 9.0 };
            if step.is_some() {
                score += (1.0 - room / want.max(0.1)).max(0.0) * 3.0;
                score -= dir.dot(pull.dir) * pull.weight;
                if pull.stand {
                    score += 4.0;
                }
            } else {
                // Standing still is how one gets shot.
                if !pull.stand && target.is_some() {
                    score += 0.8;
                }
            }
            if let Some((at, r)) = pull.leash {
                score += (flat_distance(end, at) - r).max(0.0) * 2.5;
            }
            if let Some(t) = &target {
                score += self.keep(t, b, end, dir, style, hurt, m);
            }
            if !style.melee || hurt {
                for f in &m.foes {
                    let d = flat_distance(f.at(b.tick), end) - f.foe.kind.def().radius;
                    score += (4.0 - d).max(0.0) * 0.6;
                }
                for d in &m.strangers {
                    score += (4.0 - flat_distance(*d, end)).max(0.0) * 0.5;
                }
            }
            score += self.shelter(m, b, end);
            if self.step == step {
                score -= 0.35;
            }
            if best.is_none_or(|(s, _, _)| score < s) {
                best = Some((score, step, harm));
            }
        }
        let (_, step, harm) = best.unwrap_or((0.0, None, 0.0));
        self.step = step;
        self.danger = harm;
        out.step = step;
        if harm > 0.6 && b.ready[2] && !b.dashing && b.speed > 0.5 && self.dash.is_none() {
            self.plan_dash(m, b, roads, &threats, harm);
        }
        if style.melee
            && let Some(t) = &target
        {
            self.plan_lunge(t, m, b, roads);
        }
        self.run_dash(b, out);
    }

    /// The furrow closes the last metres to a foe that cannot strike back at once, and cuts it.
    fn plan_lunge(&mut self, t: &Known, m: &Memory, b: &Body, roads: &Roads) {
        let d = flat_distance(t.at(b.tick), b.pos) - t.foe.kind.def().radius;
        if self.dash.is_some()
            || !b.ready[2]
            || b.dashing
            || b.speed < 0.5
            || self.danger > 0.3
            || !(3.5..8.0).contains(&d)
            || !t.boss() && b.share() < 0.4
            || t.boss() && !opening(t, m)
        {
            return;
        }
        let to = flat(t.at(b.tick) - b.pos).normalize_or_zero();
        let turn = -pa_sim::math::angle_delta(b.yaw, yaw_of(to)) / std::f32::consts::FRAC_PI_4;
        let s = (turn.round() as i32).rem_euclid(8) as u8;
        let straight = (turn - turn.round()).abs() < 0.25;
        if straight && roads.room(b.pos, to, 6.0) >= 5.9 {
            self.dash = Some((s, b.tick + 14));
        }
    }

    /// Cost of ending a step at `end` with regard to the target: distance, circling, and coming round a guard.
    #[allow(clippy::too_many_arguments)]
    fn keep(
        &self,
        t: &Known,
        b: &Body,
        end: Vec3,
        dir: Vec3,
        style: &Style,
        hurt: bool,
        m: &Memory,
    ) -> f32 {
        let at = t.at(b.tick);
        let r = t.foe.kind.def().radius;
        let d = flat_distance(at, end) - r;
        let (mut near, mut far) = (style.near, style.far);
        if t.boss() && !style.melee {
            near += 2.0;
        }
        if hurt {
            near = (near + 5.0).max(7.0);
            far = far.max(near + 6.0);
        }
        if t.boss() && style.melee {
            // In to strike when it is spent, out when it draws back, and near it otherwise only in good health.
            (near, far) = if opening(t, m) {
                (0.0, 1.5)
            } else if matches!(t.foe.pose, Pose::WindUp(_) | Pose::Strike(_)) {
                (0.0, 7.0)
            } else if b.share() > 0.5 {
                (0.0, 1.7)
            } else {
                (5.6, 7.5)
            };
        } else if m.stage.weak.is_some() && t.boss() {
            // The opening is short: closer, and no circling.
            far = far.min(12.0);
        }
        let mut score =
            (near - d).max(0.0) * 0.9 + (d - far).max(0.0) * if style.melee { 1.1 } else { 0.45 };
        let to = flat(at - b.pos).normalize_or_zero();
        let across = Vec3::new(-to.z, 0.0, to.x) * self.side;
        let circle = if style.melee { 0.25 } else { 0.7 };
        score -= dir.dot(across) * circle;
        if t.foe.guarding {
            // A guard only stops what comes from the front.
            let front = flat(end - at).normalize_or_zero().dot(forward(t.foe.yaw));
            score += front * 1.5;
        }
        score
    }

    /// Cost of being out of shelter where a fight has some.
    fn shelter(&self, m: &Memory, b: &Body, end: Vec3) -> f32 {
        let best = m
            .stage
            .refuges
            .iter()
            .map(|r| {
                let since = m
                    .refuge_since
                    .iter()
                    .find(|q| q.0 == r.id)
                    .map_or(0, |q| q.1);
                let old = (b.tick - since.min(b.tick)) as f32 / 60.0;
                let out = (flat_distance(r.pos, end) - r.radius + 1.0).max(0.0);
                // The newest lasts longest.
                out + if r.fading { 12.0 } else { old * 0.15 }
            })
            .fold(f32::MAX, f32::min);
        if best == f32::MAX {
            return 0.0;
        }
        best.min(20.0) * (0.35 + 1.6 * m.stage.exposure)
    }

    fn ring_comes(&self, m: &Memory, b: &Body) -> bool {
        m.areas.iter().filter(|(a, _)| a.ring).any(|(a, seen)| {
            let age = (b.tick - seen.min(&b.tick)) as f32 / 60.0;
            let from = flat(b.pos - a.pos);
            let gap = from.length() - (a.radius + a.growth * age) - 0.4;
            let closing = a.growth - flat(b.vel).dot(from.normalize_or_zero());
            closing > 0.5 && gap > -0.5 && gap / closing < 0.2 && (a.pos.y - b.pos.y).abs() < 1.5
        })
    }

    fn plan_dash(&mut self, m: &Memory, b: &Body, roads: &Roads, threats: &[Threat], harm: f32) {
        // Metres per second, seconds, and whether it goes out of reach of everything.
        let (speed, time, gone) = match b.hero {
            CharacterId::OrchardWitch => (28.0, 0.27, true),
            CharacterId::Scarecrow => (16.0, 0.4, true),
            CharacterId::Reaper => (20.0, 0.3, false),
            CharacterId::Huntsman => (14.0, 0.45, false),
        };
        // Only what is about to land is worth it.
        if !threats.iter().any(|t| t.from < 0.4) && m.shots.is_empty() {
            return;
        }
        let mut best: Option<(f32, u8)> = None;
        for s in 0..8u8 {
            let dir = rotate_y(forward(b.yaw), -f32::from(s) * std::f32::consts::FRAC_PI_4);
            let far = speed * time;
            let room = roads.room(b.pos, dir, far);
            if room < far * 0.97 {
                continue;
            }
            let left = self.harm(
                m,
                b,
                threats,
                dir * speed,
                room,
                if gone { time } else { 0.0 },
            );
            if best.is_none_or(|(h, _)| left < h) {
                best = Some((left, s));
            }
        }
        if let Some((left, s)) = best
            && left < harm * 0.5
        {
            self.dash = Some((s, b.tick + 14));
        }
    }

    /// A dash goes where the body is already moving, so the feet come first.
    fn run_dash(&mut self, b: &Body, out: &mut Intent) {
        let Some((s, until)) = self.dash else { return };
        if b.tick > until || b.dashing || !b.ready[2] {
            self.dash = None;
            return;
        }
        out.step = Some(s);
        let dir = rotate_y(forward(b.yaw), -f32::from(s) * std::f32::consts::FRAC_PI_4);
        let v = flat(b.vel);
        out.dash = v.length() > 1.5 && v.normalize_or_zero().dot(dir) > 0.75;
    }

    // ---------------------------------------------------------------------------------------------- blows

    /// Where to look to hit the target: its place now and when the shot arrives, and the drop of the shot.
    pub fn aim(&self, t: &Known, m: &Memory, b: &Body, style: &Style) -> Vec3 {
        let def = t.foe.kind.def();
        let mut at = t.at(b.tick) + Vec3::Y * def.height * style.height;
        if t.boss()
            && let Some(w) = m.stage.weak
        {
            at = w;
        }
        let mut fly = at.distance(b.eye) / style.shot;
        fly = (at + t.foe.vel * fly).distance(b.eye) / style.shot;
        if !matches!(t.foe.pose, Pose::WindUp(_)) {
            at += flat(t.foe.vel) * fly;
        }
        at + Vec3::Y * 0.5 * style.drop * fly * fly
    }

    /// Weapon and abilities. `aim` is the point looked at; nothing is loosed before the view is on it.
    pub fn strike(
        &mut self,
        t: &Known,
        aim: Vec3,
        m: &Memory,
        b: &Body,
        lag: u64,
        out: &mut Intent,
    ) {
        let def = t.foe.kind.def();
        let to = aim - b.eye;
        let d = (to.length() - def.radius).max(0.0);
        let off = aim_dir(b.yaw, b.pitch).angle_between(to.normalize_or_zero());
        let size = ((def.radius + 0.15) / to.length().max(1.0)).atan();
        let seen = t.in_view(b.tick, lag);
        let on = off < size + 0.012 && seen;
        let boss = m.foes.iter().any(|k| k.boss() && !k.foe.immune);
        let crowd = |r: f32| m.near(b.pos, r);
        // The finger may be busy, so a key stays wanted until its charge is gone.
        if let Some((slot, had, until)) = self.casting
            && (b.charges[slot] < had || b.tick > until || !b.ready[slot])
        {
            self.casting = None;
            self.breath = b.tick + 12;
        }
        let calm = b.tick >= self.breath && !b.dashing && self.casting.is_none();
        let mut chosen = self.casting.map(|c| c.0);
        let mut cast = |slot: usize, when: bool| {
            if chosen.is_none() && calm && b.ready[slot] && when {
                chosen = Some(slot);
            }
        };
        match b.hero {
            CharacterId::OrchardWitch => {
                let ripe = m
                    .seeds
                    .iter()
                    .filter(|s| {
                        m.foes.iter().any(|k| {
                            let r = k.foe.kind.def().radius + 2.6;
                            k.at(b.tick).distance(**s) < r + 0.5
                        })
                    })
                    .count();
                cast(3, on && (boss || crowd(18.0) >= 5));
                cast(1, crowd(7.0) >= 2 || boss && d < 14.0);
                cast(
                    0,
                    on && d < 30.0 && (boss || crowd(26.0) >= 2 || t.foe.elite),
                );
                let enough = if boss { 5 } else { 3 };
                if b.second && (ripe >= enough || ripe >= 1 && b.ammo == 0) {
                    out.secondary = Press::Tap;
                }
                if on && d < 46.0 {
                    out.primary = Press::Hold;
                }
            }
            CharacterId::Reaper => {
                let level = (t.at(b.tick).y - b.pos.y).abs() < 2.4;
                let reach = if b.empowered { 3.9 } else { 2.6 };
                let facing = off < 0.9 || flat(to).length() < 1.0;
                let spent = opening(t, m);
                let away = t.boss() && !spent && t.attack().is_some();
                // Final Harvest comes before the smaller cuts that share its price.
                let save = boss && b.charges[3] > 0 && !b.ready[3];
                cast(
                    3,
                    d < if boss { 12.0 } else { 6.0 } && (boss || crowd(12.0) >= 4),
                );
                cast(1, !save && !away && (crowd(5.5) >= 2 || boss && d < 4.0));
                cast(
                    0,
                    !save && on && d < 18.0 && (d > 2.5 || !level || crowd(8.0) >= 2),
                );
                let drawing = b.drawing == Some(Skill::Secondary);
                if b.empowered && !drawing && (on || d < reach && facing) {
                    // Every swing throws a crescent, so distance is no matter.
                    if d < 20.0 && !(away && d < 6.5) {
                        out.primary = Press::Hold;
                    }
                } else if drawing {
                    // Let go when it is full and lands, or when the moment has passed.
                    let lands = d < 2.9 && off < 0.45 && level;
                    let done = lands && (b.draw >= 0.98 || self.danger > 1.2);
                    out.secondary = if done { Press::Up } else { Press::Hold };
                } else if b.second && level && d > 3.5 && d < 11.0 && seen {
                    // Draws on the way in, for the scythe has nothing to do there.
                    out.secondary = Press::Hold;
                } else if d < reach && facing && level && !away {
                    out.primary = Press::Hold;
                }
            }
            CharacterId::Huntsman => {
                cast(1, seen && (boss || crowd(30.0) >= 2));
                cast(3, on && (boss || crowd(24.0) >= 5));
                cast(0, on && d < 32.0 && (boss || crowd(26.0) >= 2));
                let drawing = b.drawing == Some(Skill::Primary);
                let need = if d < 7.0 { 0.45 } else { 0.97 };
                if drawing {
                    let loose = on && b.draw >= need;
                    out.primary = if loose { Press::Up } else { Press::Hold };
                } else if b.second && on && b.ammo > 0 && b.draw == 0.0 && d < 50.0 {
                    out.secondary = Press::Tap;
                } else if b.ammo > 0 && d < 52.0 && seen {
                    out.primary = Press::Hold;
                }
            }
            CharacterId::Scarecrow => {
                cast(3, d < 8.0 && (boss || crowd(9.0) >= 3));
                cast(1, crowd(12.0) >= 3 || boss && d < 16.0);
                cast(
                    0,
                    on && d < 30.0 && (boss || crowd(22.0) >= 2 || t.foe.elite),
                );
                if b.second && d < 2.2 && off < 0.9 {
                    out.secondary = Press::Tap;
                }
                // The crows find the last metres themselves.
                if seen && off < size + 0.12 && d < 40.0 {
                    out.primary = Press::Hold;
                }
            }
        }
        if let Some(slot) = chosen {
            if self.casting.is_none() {
                self.casting = Some((slot, b.charges[slot], b.tick + 24));
            }
            match slot {
                0 => out.q = true,
                1 => out.e = true,
                _ => out.r = true,
            }
            // Basic attacks would only get in its way; a draw is kept.
            if b.drawing.is_none() {
                out.primary = Press::Up;
            }
        }
    }

    pub fn reset(&mut self) {
        *self = Fight::new();
    }
}

/// Whether a foe can be struck without an answer: spent, recovering, or busy with something that only reaches far.
fn opening(t: &Known, m: &Memory) -> bool {
    if t.boss() && m.stage.weak.is_some() {
        return true;
    }
    match t.foe.pose {
        Pose::Reeling | Pose::Recover => true,
        Pose::WindUp(_) | Pose::Strike(_) => t.attack().is_some_and(|a| {
            !matches!(
                a.pattern,
                Pattern::Sweep { .. }
                    | Pattern::Slam { .. }
                    | Pattern::Storm { .. }
                    | Pattern::Rush { .. }
                    | Pattern::Leap { .. }
            )
        }),
        _ => false,
    }
}

/// Yaw and pitch from the eye to a point.
pub fn sight(b: &Body, at: Vec3) -> Vec2 {
    let d = at - b.eye;
    Vec2::new(yaw_of(d), d.y.atan2(flat(d).length().max(0.01)))
}
