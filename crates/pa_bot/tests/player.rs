//! What makes the artificial player an honest one.

use glam::{Vec2, Vec3};
use pa_bot::eyes::{Delay, Eyes, FASTEST};
use pa_bot::hands::{Hands, Intent, Key, Keys, MIN_HOLD, Press, Touch};
use pa_bot::player::{Player, Skill};
use pa_bot::tape::{Tape, advance, start};
use pa_sim::enemy::Arrival;
use pa_sim::input::{LOOK_PER_COUNT, Stance};
use pa_sim::math::angle_delta;
use pa_sim::{CharacterId, EnemyKind, Input, RunConfig, Sim};
use pa_world::{Level, Rng};

/// A witch looking along -Z, with a pillar twelve metres before her.
fn alone() -> Sim {
    let mut sim = Sim::new(
        RunConfig::new(3, CharacterId::OrchardWitch),
        Level::sandbox(60.0),
    );
    sim.state.director.enabled = false;
    sim.teleport(Vec3::new(12.0, 0.0, 0.0));
    sim.state.player.yaw = 0.0;
    sim.state.player.pitch = 0.0;
    sim
}

#[test]
fn only_what_is_in_view_is_seen_and_the_rest_only_as_dots() {
    let mut sim = alone();
    let mut place = |x: f32, z: f32| {
        let at = Vec3::new(x, 0.0, z);
        let id = sim
            .spawn_enemy(EnemyKind::StrawScarecrow, at, Arrival::default())
            .expect("there is room");
        sim.state.enemies.get_mut(id).expect("just made").awake = true;
        id
    };
    let ahead = place(6.0, -14.0);
    let _behind_the_back = place(10.0, 9.0);
    let _behind_the_pillar = place(12.0, -20.0);
    let p = Eyes::default()
        .look(&sim)
        .expect("the first look is at once");
    let seen: Vec<_> = p.foes.iter().map(|f| f.id).collect();
    assert_eq!(seen, [ahead]);
    assert_eq!(p.dots.len(), 3, "the minimap shows every one near");
}

#[test]
fn nothing_younger_than_the_reaction_reaches_the_mind() {
    let mut sim = alone();
    for asked in [0, 12, 20] {
        let (mut eyes, mut delay) = (Eyes::default(), Delay::new(asked));
        let mut noticed = 0;
        for _ in 0..90 {
            let now = sim.state.tick;
            if let Some(p) = eyes.look(&sim) {
                delay.push(p);
            }
            while let Some(p) = delay.due(now) {
                assert!(p.tick + asked.max(FASTEST) <= now);
                noticed += 1;
            }
            sim.step(&Input::default());
        }
        assert!(noticed > 20);
    }
}

#[test]
fn hands_keep_to_their_limits_and_still_get_there() {
    for touch in [Skill::CAREFUL.touch, Skill::AVERAGE.touch] {
        limits(touch);
    }
}

fn limits(touch: Touch) {
    let mut rng = Rng::new(5);
    let mut hands = Hands::new(5, touch);
    let mut stance = Stance::default();
    let mut keys = Keys::default();
    let mut down = [0u32; 13];
    let mut i = Intent::default();
    // Half a count on either axis is gained or lost by rounding.
    // The mouse moves in whole counts, on each axis of its own.
    let limit = touch.speed.to_radians() / 60.0 + LOOK_PER_COUNT * std::f32::consts::SQRT_2;
    for tick in 0..20_000 {
        // An impatient mind: wants something else every few ticks.
        if rng.chance(0.2) {
            let press = [Press::Up, Press::Tap, Press::Hold];
            i = Intent {
                step: rng.chance(0.8).then(|| rng.below(8) as u8),
                jump: rng.chance(0.3),
                dash: rng.chance(0.2),
                q: rng.chance(0.2),
                e: rng.chance(0.2),
                r: rng.chance(0.1),
                interact: *rng.pick(&press),
                primary: *rng.pick(&press),
                secondary: *rng.pick(&press),
                look: Vec2::new(rng.range(0.0, 6.0), rng.range(-1.0, 1.0)),
                calm: false,
            };
        }
        let h = hands.work(&i, &stance);
        let was = stance;
        h.input(keys, &mut stance);
        let turn = Vec2::new(angle_delta(was.yaw, stance.yaw), stance.pitch - was.pitch);
        assert!(turn.length() <= limit, "turns {turn} at tick {tick}");
        for (n, k) in down.iter_mut().zip(Key::ALL) {
            if h.keys.has(k) {
                *n += 1;
            } else {
                assert!(*n == 0 || *n >= MIN_HOLD, "{k:?} let go after {n} ticks");
                *n = 0;
            }
        }
        keys = h.keys;
    }
    i.look = Vec2::new(2.0, 0.2);
    for _ in 0..120 {
        let h = hands.work(&i, &stance);
        h.input(keys, &mut stance);
        keys = h.keys;
    }
    let off = Vec2::new(angle_delta(stance.yaw, 2.0), 0.2 - stance.pitch).length();
    let off = off.to_degrees();
    assert!(off < touch.error * 4.0, "{off} degrees off");
}

#[test]
fn a_recording_replays_to_the_same_state_and_a_changed_one_does_not() {
    let mut sim = start(RunConfig::new(7, CharacterId::Huntsman));
    let mut player = Player::new(7, Skill::CAREFUL);
    let mut tape = Tape::new(&sim);
    while sim.state.tick < 25 * 60 {
        let turn = player.turn(&sim);
        if let Some(i) = player.input(turn, &sim) {
            advance(&mut sim, &i);
            tape.note(&i, &sim);
        }
    }
    tape.finish(&sim);
    assert!(sim.state.stats.distance > 40.0, "the player hardly moved");
    let path = std::env::temp_dir().join(format!("pa_bot_{}.palog", std::process::id()));
    tape.save(&path).expect("saved");
    let mut read = Tape::load(&path).expect("read");
    std::fs::remove_file(&path).ok();
    assert_eq!(read.replay().expect("the same").hash(), sim.hash());
    let half = read.inputs.len() / 2;
    let changed = &mut read.inputs[half].1;
    changed.move_axis = Vec2::new(0.0, -1.0);
    changed.yaw += 0.5;
    assert!(read.replay().is_err());
}
