use std::collections::BTreeSet;

use pa_sim::BossId;
use pa_sim::boss::Step;
use pa_sim::character::{CharacterId, Skill};
use pa_sim::enemy::{self, MAX_ATTACKS};
use pa_sim::items::{self, MAX_RULES};
use pa_sim::rules::{Effect, Trigger};
use pa_sim::status::StatusKind;
use pa_sim::streak::{Feat, Tier};
use pa_world::RegionId;

#[test]
fn items_are_numbered_and_described_consistently() {
    for rarity in items::Rarity::ALL {
        for (i, d) in items::of_rarity(rarity).iter().enumerate() {
            assert_eq!(
                d.id.0,
                rarity.base() + i as u16,
                "{} is out of place",
                d.name
            );
            assert_eq!(d.rarity, rarity, "{}", d.name);
            assert!(
                !d.description.is_empty() && !d.stacking.is_empty() && !d.tags.is_empty(),
                "{}",
                d.name
            );
            assert!(
                !d.stats.is_empty() || !d.rules.is_empty(),
                "{} does nothing",
                d.name
            );
            assert!(d.rules.len() <= MAX_RULES, "{} has too many rules", d.name);
            assert_eq!(
                items::all().filter(|o| o.name == d.name).count(),
                1,
                "{} exists twice",
                d.name
            );
            for r in d.rules {
                // The first lethal rule decides, so one that cannot save the player would block the others.
                let saves = r
                    .actions
                    .iter()
                    .any(|a| matches!(a, Effect::Survive { .. }));
                assert_eq!(saves, r.trigger == Trigger::LethalDamage, "{}", d.name);
            }
        }
    }
}

#[test]
fn every_boss_has_a_trophy_of_its_own_that_nothing_else_gives() {
    assert_eq!(items::trophies().len(), BossId::ALL.len());
    for (boss, d) in BossId::ALL.iter().zip(items::trophies()) {
        assert_eq!(boss.def().trophy, d.id, "{}", boss.def().title);
        assert!(
            std::ptr::eq(items::def(d.id), d),
            "{} is out of place",
            d.name
        );
        assert!(d.trophy && !items::of_rarity(d.rarity).iter().any(|o| o.name == d.name));
        assert!(d.rules.len() <= MAX_RULES && !d.description.is_empty());
    }
}

#[test]
fn every_boss_script_is_sound() {
    for boss in BossId::ALL {
        let def = boss.def();
        assert!((4.0..=6.0).contains(&def.introduction), "{}", def.title);
        assert!((3.0..=5.0).contains(&def.unravel), "{}", def.title);
        assert!(def.transition <= 2.5, "{}", def.title);
        for p in def.phases {
            assert!(!p.arena.is_empty() && !p.line.is_empty() && !p.hint.is_empty());
            assert!((2..=8).contains(&p.plan.len()), "{}: {}", def.title, p.name);
            let steps = || p.plan.iter().flat_map(|c| c.steps);
            assert!(
                steps().any(|s| matches!(s, Step::Open(_))),
                "{}: {} never opens its weak point",
                def.title,
                p.name
            );
            for s in steps() {
                if let Step::Do(m) = s {
                    assert!((*m as usize) < def.body.def().attacks.len());
                }
            }
        }
    }
}

#[test]
fn every_attack_gives_warning_and_commits_its_aim() {
    for d in enemy::roster() {
        assert!(
            std::ptr::eq(d, d.kind.def()),
            "{} is in the wrong place of the roster",
            d.name
        );
        assert!(
            !d.attacks.is_empty() && d.attacks.len() <= MAX_ATTACKS,
            "{}",
            d.name
        );
        for a in d.attacks.iter().filter(|a| a.pattern.is_offensive()) {
            assert!(
                a.anticipation >= 0.4,
                "{}: {} comes without warning",
                d.name,
                a.name
            );
            assert!(
                a.commit >= 0.2 && a.commit < a.anticipation,
                "{}: {} never commits",
                d.name,
                a.name
            );
        }
    }
}

#[test]
fn the_ordinary_cast_is_complete_and_every_name_is_unique() {
    let ordinary: Vec<_> = enemy::roster().filter(|d| !d.boss).collect();
    assert!(
        ordinary.len() >= 24,
        "only {} ordinary enemies",
        ordinary.len()
    );
    for d in &ordinary {
        assert!(!d.regions.is_empty(), "{} belongs to no region", d.name);
        assert!(!d.description.is_empty(), "{} has no description", d.name);
    }
    for region in RegionId::ALL {
        let cast = ordinary
            .iter()
            .filter(|d| d.regions.contains(&region))
            .count();
        assert!(cast >= 5, "{} has only {cast} enemies", region.name());
    }
    let names: BTreeSet<&str> = enemy::roster().map(|d| d.name).collect();
    assert_eq!(names.len(), enemy::roster().count(), "two share a name");
}

#[test]
fn every_region_has_one_boss_and_every_boss_has_phases_and_moves() {
    for region in RegionId::ALL {
        let bosses = BossId::ALL
            .iter()
            .filter(|b| b.def().region == region)
            .count();
        assert_eq!(bosses, 1, "{} has {bosses} bosses", region.name());
    }
    assert_eq!(
        BossId::of_region(RegionId::LastOrchard),
        BossId::WinterCrown
    );
    for boss in BossId::ALL {
        let def = boss.def();
        let body = def.body.def();
        assert!(body.boss, "{} is not marked as a boss", def.title);
        assert!(
            def.phases.len() >= 3,
            "{} has {} phases",
            def.title,
            def.phases.len()
        );
        assert!(
            def.phases
                .windows(2)
                .all(|w| w[1].from_health < w[0].from_health),
            "{}: phases do not come in falling health",
            def.title
        );
        assert!(
            body.attacks.len() >= 7 && body.attacks.len() <= MAX_ATTACKS,
            "{} has {} moves",
            def.title,
            body.attacks.len()
        );
        let mut listed = BTreeSet::new();
        for phase in def.phases {
            for m in phase.moves.iter().chain(phase.extra_moves) {
                assert!(
                    (*m as usize) < body.attacks.len(),
                    "{}: move {m} is missing",
                    def.title
                );
            }
            listed.extend(phase.moves.iter().copied());
        }
        assert_eq!(
            listed.len(),
            body.attacks.len(),
            "{}: some move is in no phase",
            def.title
        );
    }
}

#[test]
fn no_two_things_the_player_reads_about_share_a_name() {
    let mut names: Vec<String> = items::all().map(|d| d.name.to_string()).collect();
    for c in CharacterId::ALL {
        let def = c.def();
        names.extend(Skill::ALL.map(|s| def.skill(s).name.to_string()));
        names.push(def.passive.name.to_string());
    }
    names.extend(Tier::ALL.map(|t| t.name().to_string()));
    names.extend(Feat::ALL.map(|f| f.name().to_string()));
    names.extend(StatusKind::ALL.map(|k| format!("{k:?}")));
    let mut seen = BTreeSet::new();
    for n in names {
        assert!(seen.insert(n.to_lowercase()), "{n} names two things");
    }
}
