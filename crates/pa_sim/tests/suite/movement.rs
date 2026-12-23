use glam::{Vec2, Vec3};
use pa_sim::{Buttons, Input, SimEvent};
use pa_world::{Collider, Level, Rng};

use crate::support::*;

const LEFT: f32 = std::f32::consts::FRAC_PI_2;

fn block(center: Vec3, half: Vec3) -> Collider {
    Collider::Box {
        center,
        half,
        yaw: 0.0,
    }
}

fn ledge(height: f32) -> Collider {
    block(
        Vec3::new(0.0, height * 0.5, -5.0),
        Vec3::new(3.0, height * 0.5, 1.0),
    )
}

fn ramp(degrees: f32) -> Collider {
    let rise = degrees.to_radians().tan() * 8.0;
    Collider::Ramp {
        a: Vec3::new(0.0, 0.0, -3.0),
        b: Vec3::new(0.0, rise, -11.0),
        half_width: 2.0,
        thickness: 0.3,
    }
}

/// Highest and final position of someone walking for a while.
fn walked(level: Level, from: Vec3, yaw: f32, s: f32) -> (f32, Vec3) {
    let mut sim = quiet(level);
    sim.teleport(from);
    let mut top = f32::MIN;
    run(&mut sim, &walk(yaw), s, |sim| {
        top = top.max(sim.state.player.pos.y)
    });
    (top, sim.state.player.pos)
}

#[test]
fn low_ledges_are_stepped_over_and_high_ones_block() {
    let (top, end) = walked(level_with(30.0, vec![ledge(0.4)]), Vec3::ZERO, 0.0, 2.0);
    assert!(
        end.z < -8.0 && top > 0.35,
        "a 0.4 m ledge should be walked over: {end}, top {top}"
    );
    let (_, end) = walked(level_with(30.0, vec![ledge(0.6)]), Vec3::ZERO, 0.0, 2.0);
    assert!(
        end.z > -3.8 && end.y < 0.05,
        "a 0.6 m ledge should block: {end}"
    );
}

#[test]
fn ramps_are_walkable_on_top_and_solid_elsewhere() {
    let (top, _) = walked(level_with(30.0, vec![ramp(40.0)]), Vec3::ZERO, 0.0, 2.0);
    assert!(
        top > 6.0,
        "a 40 degree ramp should be climbed, reached {top}"
    );
    let (top, _) = walked(level_with(30.0, vec![ramp(60.0)]), Vec3::ZERO, 0.0, 2.0);
    assert!(
        top < 0.6,
        "a 60 degree ramp should not be climbed, reached {top}"
    );

    let from_the_side = |z: f32| {
        walked(
            level_with(30.0, vec![ramp(40.0)]),
            Vec3::new(5.0, 0.0, z),
            LEFT,
            2.0,
        )
        .1
    };
    assert!(
        from_the_side(-4.5).x > 2.25,
        "the low flank of a ramp is a wall: {}",
        from_the_side(-4.5)
    );
    assert!(
        from_the_side(-10.0).x < -3.0,
        "there is room to walk under the high end: {}",
        from_the_side(-10.0)
    );
}

#[test]
fn hillsides_are_climbed_up_to_the_slope_limit() {
    let hill = |degrees: f32| {
        let mut level = level_with(30.0, vec![]);
        for z in 0..level.ground.depth {
            for x in 0..level.ground.width {
                let i = level.ground.index(x, z);
                let p = level.ground.position(x, z);
                level.ground.heights[i] = (-3.0 - p.y).max(0.0) * degrees.to_radians().tan();
            }
        }
        walked(level, Vec3::ZERO, 0.0, 2.5).0
    };
    assert!(
        hill(40.0) > 5.0,
        "a 40 degree hill should be climbed, reached {}",
        hill(40.0)
    );
    assert!(
        hill(60.0) < 2.0,
        "a 60 degree hill should not be climbed, reached {}",
        hill(60.0)
    );
}

#[test]
fn jumps_reach_their_height_and_forgive_timing() {
    let mut sim = alone();
    let mut top = 0.0f32;
    sim.step(&press(Buttons::JUMP));
    run(&mut sim, &Input::default(), 1.0, |s| {
        top = top.max(s.state.player.pos.y)
    });
    assert!((top - 1.35).abs() < 0.03, "jump apex {top}");

    // Walk off a platform and press jump a given number of ticks later.
    let late_jump = |ticks: u32| {
        let mut sim = quiet(level_with(
            30.0,
            vec![block(Vec3::new(0.0, 2.0, 0.0), Vec3::new(2.0, 2.0, 2.0))],
        ));
        sim.teleport(Vec3::new(0.0, 4.0, 0.0));
        wait(&mut sim, 0.2);
        assert!(sim.state.player.grounded, "standing on the platform");
        let mut airborne = 0;
        for _ in 0..120 {
            let mut input = walk(0.0);
            input.buttons.set(Buttons::JUMP, airborne == ticks);
            sim.step(&input);
            if count(&sim, |e| matches!(e, SimEvent::Jumped { .. })) > 0 {
                return true;
            }
            airborne += !sim.state.player.grounded as u32;
        }
        false
    };
    assert!(
        late_jump(5),
        "five ticks past the edge is within coyote time"
    );
    assert!(!late_jump(12), "twelve ticks past the edge is too late");

    // Press again just before landing.
    let mut sim = alone();
    let mut jumps = 0;
    let mut early = false;
    for t in 0..90 {
        let p = &sim.state.player;
        let falling = p.vel.y < 0.0 && p.pos.y > 0.0 && p.pos.y < 0.4;
        let tap = t == 0 || (falling && !early);
        early |= falling;
        sim.step(&press(if tap { Buttons::JUMP } else { Buttons::NONE }));
        jumps += count(&sim, |e| {
            matches!(e, SimEvent::Jumped { midair: false, .. })
        });
    }
    assert_eq!(
        jumps, 2,
        "a jump pressed just before landing happens on landing"
    );
}

#[test]
fn dashing_never_leaves_a_thin_walled_room() {
    let wall =
        |x: f32, z: f32, hx: f32, hz: f32| block(Vec3::new(x, 3.0, z), Vec3::new(hx, 3.0, hz));
    let walls = vec![
        wall(-3.0, 0.0, 0.05, 3.1),
        wall(3.0, 0.0, 0.05, 3.1),
        wall(0.0, -3.0, 3.1, 0.05),
        wall(0.0, 3.0, 3.1, 0.05),
    ];
    let mut sim = quiet(level_with(30.0, walls));
    let mut rng = Rng::new(3);
    let mut dashes = 0;
    for t in 0..seconds(60.0) {
        let mut input = walk(rng.range(-3.1, 3.1));
        input.buttons.set(Buttons::ABILITY_SHIFT, t % 2 == 0);
        // Rootstep again at once.
        sim.state.player.abilities[2].charges = 1;
        sim.step(&input);
        dashes += count(&sim, |e| matches!(e, SimEvent::Dashed { .. }));
        let p = sim.state.player.pos;
        assert!(
            p.x.abs() < 3.0 && p.z.abs() < 3.0,
            "left the room at tick {t}: {p}"
        );
    }
    assert!(dashes > 100, "only {dashes} dashes were tried");
}

#[test]
fn nobody_ends_up_inside_solid_things() {
    for seed in 0..6 {
        let mut rng = Rng::new(seed);
        let clutter = (0..90)
            .map(|i| {
                let at = Vec3::new(rng.range(-14.0, 14.0), 0.0, rng.range(-14.0, 14.0));
                let height = rng.range(0.2, 3.0);
                if i % 2 == 0 {
                    Collider::Cylinder {
                        base: at,
                        radius: rng.range(0.2, 1.2),
                        height,
                    }
                } else {
                    let half = Vec3::new(rng.range(0.1, 1.5), height * 0.5, rng.range(0.1, 1.5));
                    Collider::Box {
                        center: at + Vec3::Y * half.y,
                        half,
                        yaw: rng.range(0.0, 3.0),
                    }
                }
            })
            .filter(|c| match c {
                Collider::Box { center, .. } => center.length() > 3.5,
                Collider::Cylinder { base, .. } => base.length() > 3.5,
                Collider::Ramp { .. } => true,
            })
            .collect();
        let mut sim = quiet(level_with(16.0, clutter));
        let mut script = Script::new(seed);
        for t in 0..seconds(30.0) {
            let mut input = script.next();
            input.move_axis = Vec2::Y;
            sim.step(&input);
            let p = sim.state.player.pos;
            // Edges are allowed to overlap by the tenth of a radius that counts as standing on them.
            assert!(
                sim.place().is_free(p, 0.28, 1.8, 0.45),
                "seed {seed} tick {t}: inside something at {p}"
            );
        }
    }
}

#[test]
fn falling_out_of_the_world_puts_the_player_back() {
    let mut level = level_with(30.0, vec![]);
    for z in 0..level.ground.depth {
        for x in 0..level.ground.width {
            let i = level.ground.index(x, z);
            if level.ground.position(x, z).y < -8.0 {
                level.ground.heights[i] = -100.0;
            }
        }
    }
    let mut sim = quiet(level);
    let mut recovered = 0;
    run(&mut sim, &walk(0.0), 6.0, |s| {
        recovered += count(s, |e| matches!(e, SimEvent::Recovered { .. }))
    });
    assert!(recovered > 0, "still falling at {}", sim.state.player.pos);
    assert!(sim.state.player_alive());
}
