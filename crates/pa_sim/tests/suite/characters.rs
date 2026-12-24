//! Each character as a player meets it: its fights, its skills, the items on its primary and what its unlock asks.

use glam::Vec3;
use pa_sim::character::{CharacterId, Skill};
use pa_sim::player::Buff;
use pa_sim::state::RunStats;
use pa_sim::stats::{Stat, StatOp};
use pa_sim::{Buttons, EnemyKind, Input, Sim, SimEvent, Source};

use crate::support::*;

/// Presses a skill the way a player does: a tap, or the whole draw of a charged skill.
fn fire(sim: &mut Sim, skill: Skill, seen: &mut Vec<SimEvent>) {
    let input = press(button(skill));
    let presses = hold(sim.character().skill(skill));
    for _ in 0..presses {
        sim.step(&input);
        seen.extend(sim.events.iter().cloned());
    }
}

fn collect(sim: &mut Sim, input: &Input, s: f32, seen: &mut Vec<SimEvent>) {
    for _ in 0..seconds(s) {
        sim.step(input);
        seen.extend(sim.events.iter().cloned());
    }
}

/// Full resource and a full magazine, as a player who has been waiting has.
fn refill(sim: &mut Sim) {
    let max = stat(sim, Stat::ResourceMax);
    sim.state.player.resource = max;
    sim.state.player.ammo = sim.state.player.max_ammo();
}

/// What a skill is for, as the event it leaves behind.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leaves {
    /// Harm dealt to enemies by the skill itself.
    Damage,
    Projectiles,
    Field,
    /// An ally that the skill brings: a companion, an effigy or hounds.
    Companion,
    Dash,
    Transformation,
}

fn leaves(character: CharacterId) -> [(Skill, Leaves); 6] {
    use Leaves::*;
    let ability = Skill::Ability;
    match character {
        CharacterId::OrchardWitch => [
            (Skill::Primary, Projectiles),
            (Skill::Secondary, Damage),
            (ability(0), Field),
            (ability(1), Field),
            (ability(2), Dash),
            (ability(3), Transformation),
        ],
        CharacterId::Reaper => [
            (Skill::Primary, Damage),
            (Skill::Secondary, Damage),
            (ability(0), Projectiles),
            (ability(1), Field),
            (ability(2), Dash),
            (ability(3), Transformation),
        ],
        CharacterId::Huntsman => [
            (Skill::Primary, Projectiles),
            (Skill::Secondary, Projectiles),
            (ability(0), Projectiles),
            (ability(1), Companion),
            (ability(2), Dash),
            (ability(3), Transformation),
        ],
        CharacterId::Scarecrow => [
            (Skill::Primary, Projectiles),
            (Skill::Secondary, Damage),
            (ability(0), Projectiles),
            (ability(1), Companion),
            (ability(2), Dash),
            (ability(3), Transformation),
        ],
    }
}

fn observed(e: &SimEvent, skill: Skill, leaves: Leaves) -> bool {
    match (leaves, e) {
        (Leaves::Damage, SimEvent::EnemyHurt { source, .. }) => *source == Source::Skill(skill),
        (Leaves::Projectiles, SimEvent::ProjectileSpawned { .. }) => true,
        (Leaves::Field, SimEvent::FieldSpawned { .. }) => true,
        (Leaves::Companion, SimEvent::AllySpawned { .. }) => true,
        (Leaves::Dash, SimEvent::Dashed { .. }) => true,
        (Leaves::Transformation, SimEvent::Transformed { skill: s, .. }) => *s == skill,
        _ => false,
    }
}

#[test]
fn every_character_defeats_every_ordinary_enemy() {
    for character in CharacterId::ALL {
        for kind in foes() {
            let mut sim = alone_as(character);
            let foe = sim.place_enemy(kind, Vec3::new(0.0, 0.0, -14.0)).unwrap();
            let mut fighter = Fighter::for_character(character);
            let mut time = 0;
            while sim.state.enemies.get(foe).is_some() {
                let input = fighter.input(&sim, foe);
                sim.step(&input);
                dismiss_company(&mut sim, foe);
                time += 1;
                assert!(
                    sim.state.player_alive(),
                    "{kind:?} killed the {character:?}"
                );
                let left = sim.state.enemies.get(foe).map(|e| e.health);
                assert!(
                    time < seconds(60.0),
                    "{character:?} against {kind:?}: {left:?} health left after a minute"
                );
            }
            assert_eq!(sim.state.stats.kills, 1, "{character:?} against {kind:?}");
        }
    }
}

#[test]
fn every_skill_of_every_character_leaves_an_observable_effect() {
    for character in CharacterId::ALL {
        for (skill, leaves) in leaves(character) {
            let mut sim = alone_as(character);
            dummies(&mut sim, ring(2.5, 6));
            // Germinate bursts the seeds already planted, so the witch plants some first.
            if character == CharacterId::OrchardWitch && skill == Skill::Secondary {
                run(&mut sim, &press(Buttons::PRIMARY), 1.0, |_| {});
            }
            refill(&mut sim);
            let mut seen = Vec::new();
            fire(&mut sim, skill, &mut seen);
            collect(&mut sim, &Input::default(), 2.5, &mut seen);
            let name = sim.character().skill(skill).name;
            assert!(
                seen.iter().any(|e| observed(e, skill, leaves)),
                "{character:?}'s {name} leaves no {leaves:?}"
            );
        }
    }
}

/// Something the player sees come of a press.
fn shows(e: &SimEvent) -> bool {
    matches!(
        e,
        SimEvent::FieldSpawned { .. }
            | SimEvent::ProjectileSpawned { .. }
            | SimEvent::AllySpawned { .. }
            | SimEvent::Dashed { .. }
            | SimEvent::MeleeSwing { .. }
    )
}

#[test]
fn every_skill_shows_itself_on_empty_ground() {
    for character in CharacterId::ALL {
        for skill in Skill::ALL {
            let mut sim = alone_as(character);
            wait(&mut sim, 0.5);
            refill(&mut sim);
            let mut seen = Vec::new();
            fire(&mut sim, skill, &mut seen);
            collect(&mut sim, &Input::default(), 0.6, &mut seen);
            let name = sim.character().skill(skill).name;
            assert!(
                seen.iter().any(shows),
                "{character:?}'s {name} shows nothing with nobody around"
            );
        }
    }
}

#[test]
fn a_skill_is_told_in_one_plain_sentence() {
    for c in CharacterId::ALL {
        let def = c.def();
        let skills = Skill::ALL.map(|s| (def.skill(s).name, def.skill(s).sentence));
        for (name, sentence) in skills
            .into_iter()
            .chain([(def.passive.name, def.passive.sentence)])
        {
            let words: Vec<_> = sentence.split_whitespace().collect();
            assert!(
                (4..=14).contains(&words.len()) && sentence.matches('.').count() == 1,
                "{name}: {sentence}"
            );
            assert!(
                !words.iter().any(|w| ["if", "while"].contains(w)),
                "{name} needs a condition: {sentence}"
            );
        }
    }
}

#[test]
fn harvest_moon_rains_and_bursts_by_itself_and_leaves_nothing() {
    let mut sim = alone();
    wait(&mut sim, 0.5);
    let own = |s: &Sim| {
        s.state
            .projectiles
            .iter()
            .filter(|(_, p)| p.side == pa_sim::events::Side::Player)
            .count()
    };
    // One seed planted beforehand joins the first beat.
    let down = |buttons| Input {
        pitch: -0.6,
        ..press(buttons)
    };
    run(&mut sim, &down(Buttons::PRIMARY), 0.1, |_| {});
    run(&mut sim, &down(Buttons::NONE), 1.5, |_| {});
    let before = own(&sim);
    assert!(before > 0, "no seed was planted");
    let (mut bursts, mut most, mut quiet, mut longest) = (0, 0, 0, 0);
    let mut see = |s: &Sim| {
        let n = count(s, |e| matches!(e, SimEvent::Explosion { .. }));
        bursts += n;
        most = most.max(own(s));
        quiet = if n > 0 { 0 } else { quiet + 1 };
        longest = longest.max(quiet);
    };
    run(&mut sim, &press(Buttons::ABILITY_R), 0.1, &mut see);
    run(&mut sim, &Input::default(), 9.4, &mut see);
    assert!(bursts >= 60, "only {bursts} seeds burst under the moon");
    assert!(longest <= seconds(1.2), "{longest} ticks without a burst");
    assert!(most <= 20 + before, "{most} seeds at once");
    wait(&mut sim, 0.6);
    assert_eq!(own(&sim), 0, "seeds outlived the moon");
    assert_eq!(sim.state.fields.len(), 0, "the ring outlived the moon");
}

#[test]
fn thorn_ring_holds_a_foe_outside() {
    let mut sim = alone();
    let foe = dummies(&mut sim, [Vec3::new(0.0, 0.0, -2.0)])[0];
    refill(&mut sim);
    sim.step(&press(Buttons::ABILITY_E));
    wait(&mut sim, 3.0);
    let gap = sim.state.enemies.get(foe).unwrap().pos.length();
    assert!(gap > 3.3, "a foe stands {gap} m away, inside the thorns");
}

/// A crowd in a ring around the player, close enough for a scythe and far enough for a shot to fly.
fn gather_foes(sim: &mut Sim) {
    let me = sim.state.player.pos;
    for offset in ring(3.5, 8) {
        if let Some(id) = sim.place_enemy(EnemyKind::StrawScarecrow, me + offset) {
            let e = sim.state.enemies.get_mut(id).expect("just placed");
            e.health = 200.0;
            e.max_health = 200.0;
        }
    }
}

#[test]
fn two_item_chains_run_from_every_character() {
    for character in CharacterId::ALL {
        let mut sim = alone_as(character);
        for (name, n) in [("Blightcap", 12), ("Lightning Rod", 2), ("Rotten Apple", 2)] {
            give(&mut sim, name, n);
        }
        // Every hit is critical, so the rods fire on each of them and the poison has hits to spread from.
        sim.state.player.buffs.push(Buff {
            source: Source::World,
            stat: Stat::CritChance,
            op: StatOp::Add,
            amount: 1.0,
            ticks: u32::MAX,
        });
        let (blight, rod, rotten) = (
            item_source("Blightcap"),
            item_source("Lightning Rod"),
            item_source("Rotten Apple"),
        );
        let mut fighter = Fighter::for_character(character);
        let (mut poison, mut lightning, mut explosion) = (0, 0, 0);
        for _ in 0..seconds(30.0) {
            protect(&mut sim);
            if sim.state.enemies.len() < 3 {
                gather_foes(&mut sim);
            }
            let input = match nearest_enemy(&sim) {
                Some(foe) => fighter.input(&sim, foe),
                None => Input::default(),
            };
            sim.step(&input);
            for e in &sim.events {
                if let SimEvent::EnemyHurt { source, depth, .. } = e {
                    if *source == blight {
                        poison = poison.max(*depth);
                    } else if *source == rod {
                        lightning = lightning.max(*depth);
                    } else if *source == rotten {
                        explosion = explosion.max(*depth);
                    }
                }
            }
        }
        // Lightning on a critical hit, that lightning hitting a poisoned foe, and the poison's kill exploding.
        assert!(
            lightning >= 1,
            "{character:?}: no lightning from a critical hit"
        );
        assert!(
            poison >= 2,
            "{character:?}: lightning did not carry the poison (depth {poison})"
        );
        assert!(
            explosion >= 1,
            "{character:?}: no kill set off the apple (depth {explosion})"
        );
    }
}

#[test]
fn each_character_unlocks_from_what_a_run_achieved() {
    let mut achieved = RunStats::default();
    assert!(CharacterId::OrchardWitch.unlocked_by(&achieved));
    for character in [
        CharacterId::Reaper,
        CharacterId::Huntsman,
        CharacterId::Scarecrow,
    ] {
        assert!(
            !character.unlocked_by(&achieved),
            "{character:?} open at once"
        );
        assert!(
            !character.def().unlock.is_empty(),
            "{character:?} says nothing of its unlock"
        );
    }
    achieved.kills = 150;
    assert!(CharacterId::Reaper.unlocked_by(&achieved));
    assert!(!CharacterId::Huntsman.unlocked_by(&achieved));
    achieved.elites = 4;
    assert!(CharacterId::Huntsman.unlocked_by(&achieved));
    assert!(!CharacterId::Scarecrow.unlocked_by(&achieved));
    achieved.bosses = 1;
    assert!(CharacterId::Scarecrow.unlocked_by(&achieved));
}
