use pa_sim::character::CharacterId;
use pa_sim::{Difficulty, RunConfig, SaveError, Sim, items};
use pa_world::Level;

use crate::support::*;

/// A busy run: every item, the director at work and a hand that never rests.
fn busy(seed: u64, character: CharacterId) -> Sim {
    let config = RunConfig {
        difficulty: Difficulty::LastLeaf,
        ..RunConfig::new(seed, character)
    };
    let mut sim = Sim::new(config, Level::sandbox(60.0));
    for d in items::all() {
        give(&mut sim, d.name, 2);
    }
    // Enough health to stay in the fight for the whole test.
    give(&mut sim, "Golden Apple", 60);
    sim
}

#[test]
fn the_same_seed_and_input_give_the_same_run() {
    for character in CharacterId::ALL {
        let (mut a, mut b, mut other) =
            (busy(5, character), busy(5, character), busy(6, character));
        let (mut x, mut y, mut z) = (Script::new(1), Script::new(1), Script::new(1));
        for t in 0..2400 {
            a.step(&x.next());
            b.step(&y.next());
            other.step(&z.next());
            assert_eq!(
                a.events, b.events,
                "{character:?}: events differ at tick {t}"
            );
            if t % 60 == 0 {
                assert_eq!(
                    a.hash(),
                    b.hash(),
                    "{character:?}: state differs at tick {t}"
                );
            }
        }
        assert_eq!(a.hash(), b.hash());
        assert_ne!(a.hash(), other.hash(), "another seed must give another run");
        assert!(
            a.state.stats.kills > 0,
            "{character:?}: nothing happened in this run"
        );
    }
}

#[test]
fn a_saved_run_continues_exactly_where_it_was() {
    let mut sim = busy(9, CharacterId::OrchardWitch);
    let mut script = Script::new(2);
    for _ in 0..1337 {
        sim.step(&script.next());
    }
    let bytes = sim.save();
    let mut resumed = Sim::load(&bytes, Level::sandbox(60.0)).expect("a fresh save loads");
    assert_eq!(sim.hash(), resumed.hash());
    for t in 0..900 {
        let input = script.next();
        sim.step(&input);
        resumed.step(&input);
        assert_eq!(
            sim.events, resumed.events,
            "the resumed run differs {t} ticks after loading"
        );
    }
    assert_eq!(sim.hash(), resumed.hash());
}

#[test]
fn damaged_and_foreign_saves_are_refused() {
    let sim = busy(1, CharacterId::OrchardWitch);
    let good = sim.save();
    let load = |bytes: &[u8]| Sim::load(bytes, Level::sandbox(60.0)).err();
    assert_eq!(load(&good), None);

    let mut flipped = good.clone();
    let middle = good.len() / 2;
    flipped[middle] ^= 1;
    assert_eq!(load(&flipped), Some(SaveError::Corrupt));
    assert_eq!(load(&good[..good.len() - 3]), Some(SaveError::Corrupt));
    assert_eq!(load(b"hello"), Some(SaveError::NotASave));
    let mut newer = good.clone();
    newer[4] = 200;
    assert_eq!(load(&newer), Some(SaveError::Version(200)));

    let mut elsewhere = Level::sandbox(60.0);
    elsewhere.seed = 77;
    assert!(matches!(
        Sim::load(&good, elsewhere),
        Err(SaveError::WrongLevel { .. })
    ));
}
