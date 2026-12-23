//! Levels, a scripted hand and a simple player to drive the simulation with.

use glam::{Vec2, Vec3};
use pa_sim::character::{CharacterId, Skill, SkillDef};
use pa_sim::collide::Place;
use pa_sim::enemy::Pattern;
use pa_sim::events::{Flavour, Side};
use pa_sim::math::{flat, flat_distance, forward, pitch_of, right, ticks, yaw_of};
use pa_sim::stats::Stat;
use pa_sim::{
    Buttons, EnemyKind, EntityId, Input, RunConfig, Sim, SimEvent, Source, TICK_HZ, items,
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

/// Keeps still until an attack has begun, then runs clear of it the way its shape suggests. Reacts no faster than
/// a person does.
#[derive(Default)]
pub struct Dodger {
    threatened: u32,
    /// Where the Dodger first stood. It keeps near there, so that a run never ends against an edge of the level.
    home: Option<Vec3>,
}

const REACTION: u32 = 9;
/// How far from home the Dodger strays while it is not threatened.
const HOME_RADIUS: f32 = 6.0;

impl Dodger {
    pub fn input(&mut self, sim: &Sim, enemy: EntityId) -> Input {
        let me = sim.state.player.pos;
        let home = *self.home.get_or_insert(me);
        let Some(e) = sim.state.enemies.get(enemy) else {
            return Input::default();
        };
        let to = flat(e.pos - me).normalize_or(Vec3::X);
        let attacking = e.action.is_attacking();
        let shots = sim
            .state
            .projectiles
            .iter()
            .any(|(_, p)| p.side == Side::Enemy);
        let ground = sim
            .state
            .fields
            .iter()
            .any(|(_, f)| f.side == Side::Enemy && flat_distance(f.pos, me) < f.radius + 1.5);
        let aim = Input {
            yaw: yaw_of(to),
            ..Input::default()
        };
        // An expanding ring is jumped at the last moment.
        let ring = sim.state.fields.iter().any(|(_, f)| {
            let gap = flat_distance(f.pos, me) - f.radius - 0.5;
            let closing = f.growth
                - sim
                    .state
                    .player
                    .vel
                    .dot(flat(me - f.pos).normalize_or_zero());
            f.side == Side::Enemy && f.ring && f.delay == 0 && gap > -0.3 && gap < closing * 0.1
        });
        let aim = Input {
            buttons: if ring { Buttons::JUMP } else { Buttons::NONE },
            ..aim
        };
        if !(attacking || shots || ground) {
            self.threatened = 0;
            // Back to the open ground it started on, so that the distance changes without ending at a wall.
            if flat_distance(home, me) > HOME_RADIUS {
                return walk(yaw_of(flat(home - me)));
            }
            // Keeps changing the distance, so that moves for near and far all get their turn.
            let back_off = (sim.state.tick / 240) % 2 == 1 && flat_distance(e.pos, me) < 16.0;
            return if back_off { walk(yaw_of(-to)) } else { aim };
        }
        self.threatened += 1;
        if self.threatened <= REACTION {
            return aim;
        }
        let away = match e.action.kind {
            pa_sim::ActionKind::Attack(i) if attacking => {
                matches!(
                    e.def().attacks[i as usize].pattern,
                    Pattern::Sweep { .. } | Pattern::Slam { .. } | Pattern::Storm { .. }
                )
            }
            _ => false,
        };
        // A hazard is left by the straight line out from its nearest centre. A sweep, blow or storm is left straight
        // back from its enemy, and a rush is stepped out of sideways.
        let hazard = sim
            .state
            .fields
            .iter()
            .filter(|(_, f)| f.side == Side::Enemy && flat_distance(f.pos, me) < f.radius + 1.5)
            .min_by(|a, b| flat_distance(a.1.pos, me).total_cmp(&flat_distance(b.1.pos, me)))
            .map(|(_, f)| flat(me - f.pos).normalize_or(-to));
        let dir = match hazard {
            Some(out) => out,
            None if away => -to,
            None => right(yaw_of(to)),
        };
        Input {
            buttons: Buttons::SPRINT | aim.buttons,
            ..walk(yaw_of(dir))
        }
    }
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
        let wave = sim.state.fields.iter().any(|(_, f)| {
            let gap = flat_distance(f.pos, p.pos) - f.radius;
            f.side == Side::Enemy && f.ring && (0.0..2.0).contains(&gap)
        });
        input.buttons.set(Buttons::JUMP, wave && p.grounded);
        input
    }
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
