//! Levels, a scripted hand and a simple player to drive the simulation with.

use glam::{Vec2, Vec3};
use pa_sim::character::{CharacterId, Skill, SkillDef};
use pa_sim::collide::Place;
use pa_sim::enemy::{Enemy, Pattern};
use pa_sim::events::{ActorRef, Flavour, Side};
use pa_sim::field::Field;
use pa_sim::math::{flat, flat_distance, forward, pitch_of, right, rotate_y, ticks, yaw_of};
use pa_sim::stats::Stat;
use pa_sim::{
    Buttons, EnemyKind, EntityId, Input, Phase, RunConfig, Sim, SimEvent, Source, TICK_HZ, items,
};
use pa_world::{Collider, Level, RegionId, Rng};

/// Flat ground with the given colliders and navigation that knows about them.
pub fn level_with(half_extent: f32, colliders: Vec<Collider>) -> Level {
    let mut level = Level::sandbox(half_extent);
    level.colliders = colliders;
    let place = Place::new(level.clone());
    for z in 0..level.nav.depth {
        for x in 0..level.nav.width {
            let free = place.is_free(level.nav.center(x, z), 0.6, 1.8, 0.45);
            level.nav.cost[(z * level.nav.width + x) as usize] = free as u8;
        }
    }
    level
}

/// Flat ground that stands in for the given region, so that its cast and its boss apply.
pub fn level_in(region: RegionId) -> Level {
    let mut level = level_with(60.0, vec![]);
    level.region = region;
    level
}

/// A witch alone on open ground.
pub fn alone() -> Sim {
    alone_as(CharacterId::OrchardWitch)
}

/// A character alone on open ground.
pub fn alone_as(character: CharacterId) -> Sim {
    quiet_as(level_with(90.0, vec![]), character)
}

/// A witch in `level` with the director switched off.
pub fn quiet(level: Level) -> Sim {
    quiet_as(level, CharacterId::OrchardWitch)
}

/// A character in `level` with the director switched off.
pub fn quiet_as(level: Level, character: CharacterId) -> Sim {
    let mut sim = Sim::new(RunConfig::new(11, character), level);
    sim.state.director.enabled = false;
    sim
}

pub fn give(sim: &mut Sim, name: &str, copies: u32) {
    let def = items::by_name(name).unwrap_or_else(|| panic!("no item called {name}"));
    sim.gain_item(def.id, copies, pa_sim::chain::ProcChain::root(1.0));
}

pub fn item_source(name: &str) -> Source {
    Source::Item(items::by_name(name).expect("item exists").id)
}

pub fn seconds(s: f32) -> u32 {
    (s * TICK_HZ as f32) as u32
}

pub fn wait(sim: &mut Sim, s: f32) {
    run(sim, &Input::default(), s, |_| {});
}

/// Steps with one input for a while, showing each tick to `see`.
pub fn run(sim: &mut Sim, input: &Input, s: f32, mut see: impl FnMut(&Sim)) {
    for _ in 0..seconds(s) {
        sim.step(input);
        see(sim);
    }
}

pub fn walk(yaw: f32) -> Input {
    Input {
        move_axis: Vec2::Y,
        yaw,
        ..Input::default()
    }
}

pub fn press(buttons: Buttons) -> Input {
    Input {
        buttons,
        ..Input::default()
    }
}

/// A blow against an enemy as a full-strength attack of the player's.
pub fn blow(amount: f32, can_crit: bool) -> pa_sim::combat::Strike {
    pa_sim::combat::Strike {
        amount,
        flavour: Flavour::Physical,
        source: Source::World,
        chain: pa_sim::chain::ProcChain::root(1.0),
        can_crit,
        knockback: Vec3::ZERO,
        status: None,
        origin: Vec3::ZERO,
    }
}

/// Enemies that outlast any test and never attack, standing at the given places.
pub fn dummies(sim: &mut Sim, places: impl IntoIterator<Item = Vec3>) -> Vec<EntityId> {
    places
        .into_iter()
        .map(|p| {
            let id = sim
                .place_enemy(EnemyKind::HayGolem, p)
                .expect("room for a dummy");
            let e = sim.state.enemies.get_mut(id).expect("just placed");
            e.health = 1.0e9;
            e.max_health = 1.0e9;
            // Transformed for good would make it invulnerable, so it is held in a stagger instead.
            e.action = pa_sim::Action::start(
                pa_sim::ActionKind::Stagger,
                pa_sim::Phase::Recovery,
                u32::MAX,
            );
            id
        })
        .collect()
}

pub fn ring(radius: f32, n: usize) -> impl Iterator<Item = Vec3> {
    (0..n).map(move |i| forward(i as f32 / n as f32 * std::f32::consts::TAU) * radius)
}

/// Buttons mashed and steered at random, the same for the same seed.
pub struct Script(Rng, Input);

impl Script {
    pub fn new(seed: u64) -> Script {
        Script(Rng::new(seed), Input::default())
    }

    pub fn next(&mut self) -> Input {
        let Script(rng, input) = self;
        if rng.chance(0.1) {
            input.yaw = rng.range(-3.1, 3.1);
            input.pitch = rng.range(-0.4, 0.2);
        }
        if rng.chance(0.05) {
            input.move_axis =
                Vec2::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).clamp_length_max(1.0);
        }
        input.buttons = Buttons(0);
        for bit in 0..9 {
            let likely = if bit == 2 { 0.8 } else { 0.05 };
            input.buttons.set(Buttons(1 << bit), rng.chance(likely));
        }
        *input
    }
}

/// Walks up to its enemy, stands and backs off in turn until an attack has begun, then runs clear of it the way its
/// shape suggests. Reacts no faster than a person does, and uses only what is plain to see: the enemy's posture, marked
/// or burning ground, shots in the air and where a lobbed one will come down, and rings running out along the ground.
#[derive(Default)]
pub struct Dodger {
    threatened: u32,
    /// Where the Dodger first stood. It returns there, so that a run never ends against an edge of the level.
    home: Option<Vec3>,
}

const REACTION: u32 = 9;
/// How far from home the Dodger stands still, and how far it follows or backs off before it turns home.
const HOME_RADIUS: f32 = 6.0;
const STRAY_RADIUS: f32 = 30.0;
const WALK: f32 = 7.1;
const SPRINT: f32 = 10.5;
/// Seconds ahead the Dodger sees where its way leads, and the steps it looks at.
const FORESIGHT: f32 = 0.6;
const STEPS: u32 = 12;

impl Dodger {
    pub fn input(&mut self, sim: &Sim, enemy: EntityId) -> Input {
        let me = sim.state.player.pos;
        let home = *self.home.get_or_insert(me);
        let Some(e) = sim.state.enemies.get(enemy) else {
            return Input::default();
        };
        let to = flat(e.pos - me).normalize_or(Vec3::X);
        let attacking = e.action.is_attacking();
        let hostile = || {
            let fields = sim.state.fields.iter().map(|(_, f)| f);
            fields.filter(|f| f.side == Side::Enemy && !f.ring)
        };
        let near = |f: &&Field| flat_distance(f.pos, me) < f.radius + 1.5;
        let shots = sim.state.projectiles.iter().any(|(_, p)| {
            p.side == Side::Enemy && (p.gravity > 0.0 || flat(me - p.pos).dot(p.vel) > 0.0)
        });
        // An expanding ring is jumped at the last moment, whatever else is going on.
        let ring = sim.state.fields.iter().any(|(_, f)| {
            let gap = flat_distance(f.pos, me) - f.radius - 0.5;
            let outward = flat(me - f.pos).normalize_or_zero();
            let closing = f.growth - sim.state.player.vel.dot(outward);
            f.side == Side::Enemy && f.ring && f.delay == 0 && gap > -0.3 && gap < closing * 0.12
        });
        let jump = if ring { Buttons::JUMP } else { Buttons::NONE };
        let go = |dir: Vec3, buttons: Buttons| {
            let mut input = if dir == Vec3::ZERO {
                Input {
                    yaw: yaw_of(to),
                    ..Input::default()
                }
            } else {
                walk(yaw_of(dir))
            };
            input.buttons = buttons | jump;
            input
        };

        if !(attacking || shots || hostile().any(|f| near(&f))) {
            self.threatened = 0;
            let (stray, dist) = (flat_distance(home, me), flat_distance(e.pos, me));
            let homeward = flat(home - me).normalize_or_zero();
            // The distance keeps changing, so that moves for near and far all get their turn.
            let wish = match sim.state.tick / 240 % 3 {
                _ if stray > STRAY_RADIUS => homeward,
                0 if stray > HOME_RADIUS => homeward,
                1 if dist < 16.0 => -to,
                2 if dist > e.def().radius + 3.0 => to,
                _ => Vec3::ZERO,
            };
            return go(clear_way(sim, None, wish, WALK), Buttons::NONE);
        }
        self.threatened += 1;
        if self.threatened <= REACTION {
            return go(Vec3::ZERO, Buttons::NONE);
        }
        let away = match e.action.kind {
            pa_sim::ActionKind::Attack(i) if attacking => matches!(
                e.def().attacks[i as usize].pattern,
                Pattern::Sweep { .. } | Pattern::Slam { .. } | Pattern::Storm { .. }
            ),
            _ => false,
        };
        // A hazard is left by the straight line out from its nearest centre. A sweep, blow or storm is left straight
        // back from its enemy, and a rush is stepped out of sideways.
        let hazard = hostile()
            .filter(near)
            .min_by(|a, b| flat_distance(a.pos, me).total_cmp(&flat_distance(b.pos, me)))
            .map(|f| flat(me - f.pos).normalize_or(-to));
        let wish = match hazard {
            Some(out) => out,
            None if away => -to,
            None => right(yaw_of(to)),
        };
        go(clear_way(sim, Some(e), wish, SPRINT), Buttons::SPRINT)
    }
}

/// `wish`, or where that leads into harm the direction nearest to it that leads into the least.
/// `foe` is an enemy whose attack has been noticed.
fn clear_way(sim: &Sim, foe: Option<&Enemy>, wish: Vec3, speed: f32) -> Vec3 {
    let mut best = (harm(sim, foe, wish * speed), wish);
    let start = wish.normalize_or(Vec3::X);
    let turns = (1..=8).flat_map(|i| [i as f32, -(i as f32)]);
    let ways = turns.map(|i| rotate_y(start, i * std::f32::consts::PI / 8.0));
    for way in ways.chain([Vec3::ZERO]) {
        if best.0 == 0.0 {
            break;
        }
        let h = harm(sim, foe, way * speed);
        if h < best.0 - 1e-3 {
            best = (h, way);
        }
    }
    best.1
}

/// How much visible harm lies on the way at velocity `vel`: 0 for none.
fn harm(sim: &Sim, foe: Option<&Enemy>, vel: Vec3) -> f32 {
    let me = sim.state.player.pos;
    let mut sum = 0.0;
    // Depth inside a circle, with a little room to spare.
    let inside = |q: Vec3, center: Vec3, radius: f32| {
        let depth = radius + 0.7 - flat_distance(q, center);
        if depth > 0.0 { 0.3 + depth } else { 0.0 }
    };
    for i in 1..=STEPS {
        let t = FORESIGHT * i as f32 / STEPS as f32;
        let last = i == STEPS;
        let q = me + vel * t;
        for (_, f) in sim.state.fields.iter() {
            if f.side == Side::Enemy && !f.ring {
                // Marked ground may still be crossed, but not ended up on.
                let harmless = f.delay as f32 / TICK_HZ as f32 > t && !last;
                sum += inside(q, f.pos + f.vel * t, f.radius) * if harmless { 0.2 } else { 1.0 };
            }
        }
        for (_, p) in sim.state.projectiles.iter() {
            if p.side != Side::Enemy {
                continue;
            }
            let at = p.pos + p.vel * t - Vec3::Y * 0.5 * p.gravity * t * t;
            let body = q + Vec3::Y * (at.y - q.y).clamp(0.0, 1.8);
            if at.y > me.y - 0.5 && at.distance(body) < p.radius + 0.65 {
                sum += 3.0;
            }
            if let Some(b) = p.burst
                && last
                && p.gravity > 0.0
            {
                // Where a lobbed shot comes down.
                let fall = p.vel.y
                    + (p.vel.y * p.vel.y + 2.0 * p.gravity * (p.pos.y - me.y).max(0.0)).sqrt();
                let landing = p.pos + flat(p.vel) * (fall / p.gravity);
                sum += 3.0 * inside(q, landing, b.radius);
            }
        }
        if let Some(e) = foe
            && let pa_sim::ActionKind::Attack(a) = e.action.kind
            && e.action.is_attacking()
        {
            let a = &e.def().attacks[a as usize];
            let winding = e.action.phase == Phase::Anticipation;
            let left = e.action.remaining() as f32 / TICK_HZ as f32;
            let strikes = winding && (t >= left || last);
            // The aim stands still once it is committed.
            let committed = !winding || left <= a.commit;
            sum += match a.pattern {
                Pattern::Sweep { reach, .. } if strikes => inside(q, e.pos, reach),
                Pattern::Slam {
                    radius,
                    ahead,
                    ring,
                } if strikes => {
                    let room = if ring.is_some() { 1.5 } else { 0.0 };
                    inside(q, e.pos, ahead + radius + room)
                }
                Pattern::Storm { radius, .. } if strikes || !winding => {
                    inside(q, e.pos, radius + 1.0)
                }
                Pattern::Leap { radius } if committed => inside(q, e.aim, radius),
                Pattern::Rush { speed, width } if committed => {
                    let line = flat(e.aim - e.pos).normalize_or_zero();
                    let along = flat(q - e.pos).dot(line).clamp(0.0, speed * a.release);
                    inside(q, e.pos + line * along, width)
                }
                _ => 0.0,
            };
        }
    }
    sum
}

/// The button that fires a skill.
pub fn button(skill: Skill) -> Buttons {
    match skill {
        Skill::Primary => Buttons::PRIMARY,
        Skill::Secondary => Buttons::SECONDARY,
        Skill::Ability(i) => Buttons::ABILITIES[i as usize],
    }
}

/// Ticks a skill's button is held for: the whole draw of a charged skill, otherwise a single press.
pub fn hold(def: &SkillDef) -> u32 {
    if def.charge > 0.0 {
        ticks(def.charge) + 2
    } else {
        1
    }
}

/// Whether the button of a skill is down at `clock` when the player fires it once every `hold + gap` ticks.
pub fn pressed_at(def: &SkillDef, clock: u32, gap: u32) -> bool {
    clock % (hold(def) + gap) < hold(def)
}

/// Plays a character competently enough to win fights: aims, shoots or strikes, uses abilities and avoids blows.
/// Its own skills decide how it presses: a charged skill is held until the draw is full, and a close fighter
/// keeps to arm's length instead of the range of a shot.
#[derive(Default)]
pub struct Fighter {
    clock: u32,
    melee: bool,
}

impl Fighter {
    pub fn for_character(character: CharacterId) -> Fighter {
        Fighter {
            clock: 0,
            melee: character == CharacterId::Reaper,
        }
    }

    pub fn input(&mut self, sim: &Sim, enemy: EntityId) -> Input {
        self.clock += 1;
        let p = &sim.state.player;
        let def = sim.character();
        let Some(e) = sim.state.enemies.get(enemy) else {
            return Input::default();
        };
        let to = e.center() - p.eye();
        let dist = flat(to).length();
        let lead = to + e.vel * (to.length() / 55.0);
        let mut input = Input {
            yaw: yaw_of(lead),
            pitch: pitch_of(lead),
            ..Input::default()
        };
        let (near, far) = if self.melee { (0.9, 2.0) } else { (9.0, 15.0) };
        input.move_axis = Vec2::new(
            1.0,
            if dist > far {
                1.0
            } else if dist < near {
                -1.0
            } else {
                0.0
            },
        );

        let close_blow = match e.action.kind {
            pa_sim::ActionKind::Attack(i) if e.action.is_attacking() => matches!(
                e.def().attacks[i as usize].pattern,
                Pattern::Sweep { .. } | Pattern::Slam { .. } | Pattern::Storm { .. }
            ),
            _ => false,
        };
        if close_blow && dist < 12.0 {
            let mut flee = walk(yaw_of(-to));
            flee.buttons = Buttons::SPRINT;
            input = flee;
        } else {
            // Each skill is pressed on its own rhythm. A charged skill is held for its draw, so its rest is shorter.
            let rest = |s: &SkillDef, gap: u32| if s.charge > 0.0 { 20 } else { gap };
            let at = self.clock;
            let primary = &def.primary;
            input
                .buttons
                .set(Buttons::PRIMARY, pressed_at(primary, at, rest(primary, 0)));
            let secondary = &def.secondary;
            input.buttons.set(
                Buttons::SECONDARY,
                pressed_at(secondary, at, rest(secondary, 89)),
            );
            let (q, e, r) = (&def.abilities[0], &def.abilities[1], &def.abilities[3]);
            input
                .buttons
                .set(Buttons::ABILITY_Q, pressed_at(q, at, rest(q, 39)));
            input.buttons.set(
                Buttons::ABILITY_E,
                dist < 12.0 && pressed_at(e, at, rest(e, 49)),
            );
            input
                .buttons
                .set(Buttons::ABILITY_R, pressed_at(r, at, rest(r, 69)));
        }
        if !close_blow && let Some(way) = ground_way(sim) {
            // Steps aside without looking away.
            input.move_axis = Vec2::new(way.dot(right(input.yaw)), way.dot(forward(input.yaw)));
        }
        let wave = sim.state.fields.iter().any(|(_, f)| {
            let gap = flat_distance(f.pos, p.pos) - f.radius;
            f.side == Side::Enemy && f.ring && (0.0..2.0).contains(&gap)
        });
        input.buttons.set(Buttons::JUMP, wave && p.grounded);
        input
    }
}

/// The way off ground that hurts, or to the nearest refuge where only refuges are safe.
fn ground_way(sim: &Sim) -> Option<Vec3> {
    let me = sim.state.player.pos;
    let fields = || sim.state.fields.iter().map(|(_, f)| f);
    let out: Vec3 = fields()
        .filter(|f| f.side == Side::Enemy && !f.ring && f.damage > 0.0)
        .filter(|f| flat_distance(f.pos, me) < f.radius + 0.8)
        .map(|f| flat(me - f.pos).normalize_or(Vec3::X))
        .sum();
    if out.length() > 0.1 {
        return Some(out.normalize());
    }
    let refuge = fields().filter(|f| f.kind.is_refuge()).min_by(|a, b| {
        let left = |f: &pa_sim::field::Field| flat_distance(f.pos, me) - f.radius;
        left(a).total_cmp(&left(b))
    })?;
    let far = flat_distance(refuge.pos, me) > refuge.radius - 1.5;
    far.then(|| flat(refuge.pos - me).normalize_or_zero())
}

pub fn nearest_enemy(sim: &Sim) -> Option<EntityId> {
    let me = sim.state.player.pos;
    sim.state
        .enemies
        .iter()
        .filter(|(_, e)| e.health > 0.0)
        .min_by(|a, b| a.1.pos.distance(me).total_cmp(&b.1.pos.distance(me)))
        .map(|(id, _)| id)
}

pub fn count(sim: &Sim, what: impl Fn(&SimEvent) -> bool) -> usize {
    sim.events.iter().filter(|e| what(e)).count()
}

/// What struck the player this tick, in words: a shot, a burst, ground, a ring or the enemy's own blow.
pub fn cause_of_harm(sim: &Sim) -> String {
    let me = sim.state.player.pos;
    let hurt = sim.events.iter().find_map(|e| match e {
        SimEvent::PlayerHurt {
            amount,
            source,
            flavour,
            ..
        } => Some(format!("{amount:.1} {flavour:?} from {source:?}")),
        _ => None,
    });
    let shot = sim.events.iter().find_map(|e| match e {
        SimEvent::ProjectileHit {
            kind,
            side: Side::Enemy,
            actor: Some(ActorRef::Player),
            ..
        } => Some(format!("shot {kind:?}")),
        SimEvent::Explosion {
            pos,
            radius,
            side: Side::Enemy,
            ..
        } if flat_distance(*pos, me) < radius + 0.5 => {
            Some(format!("burst or blow of radius {radius} at {pos}"))
        }
        _ => None,
    });
    let ground: Vec<String> = sim
        .state
        .fields
        .iter()
        .map(|(_, f)| f)
        .filter(|f| f.side == Side::Enemy && f.delay == 0)
        .filter(|f| {
            let gap = flat_distance(f.pos, me) - f.radius;
            if f.ring {
                f.struck && gap.abs() < 1.0
            } else {
                gap < 0.5
            }
        })
        .map(|f| {
            let what = if f.ring { "ring" } else { "ground" };
            format!(
                "{what} {:?} of radius {:.1}, age {}",
                f.kind, f.radius, f.age
            )
        })
        .collect();
    let by = match shot {
        Some(s) => s,
        None if !ground.is_empty() => ground.join(" and "),
        None => "the enemy's own blow".into(),
    };
    format!("{} by {by}", hurt.unwrap_or_default())
}

/// Keeps the player from being hurt this tick.
pub fn protect(sim: &mut Sim) {
    sim.state.player.invulnerable = 5;
}

pub fn stat(sim: &Sim, s: Stat) -> f32 {
    sim.state.player.stats.get(s)
}

/// Every enemy that is not a boss.
pub fn foes() -> Vec<EnemyKind> {
    pa_sim::enemy::roster()
        .filter(|d| !d.boss)
        .map(|d| d.kind)
        .collect()
}

/// Summoned company is sent away as it arrives, so that these tests are of the one enemy they name.
pub fn dismiss_company(sim: &mut Sim, foe: EntityId) {
    let company: Vec<EntityId> = sim
        .state
        .enemies
        .iter()
        .map(|(id, _)| id)
        .filter(|id| *id != foe)
        .collect();
    for id in company {
        sim.state.enemies.remove(id);
    }
}
