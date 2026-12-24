//! What the orchard remembers: trees that grow over runs, the grave lantern and the cider cask.

use glam::Vec2;
use pa_sim::chain::ProcChain;
use pa_sim::events::DenyReason;
use pa_sim::legacy::{self, End, Growth, Legacy};
use pa_sim::{Buttons, CharacterId, Input, RunConfig, RunPhase, Sim, SimEvent, items};
use pa_world::{RegionId, SiteKind};

use crate::support::*;

/// The first Cider Hill of a run that begins from `legacy`.
fn run_from(legacy: &mut Legacy) -> Sim {
    legacy.begin();
    let mut config = RunConfig::new(11, CharacterId::OrchardWitch);
    config.legacy = legacy.clone();
    let mut sim = Sim::new(config, pa_world::generate(RegionId::CiderHill, 7));
    sim.state.director.enabled = false;
    sim
}

fn site_of(sim: &Sim, kind: SiteKind, n: usize) -> usize {
    sim.level()
        .sites
        .iter()
        .enumerate()
        .filter(|(_, s)| s.kind == kind)
        .nth(n)
        .expect("site exists")
        .0
}

/// Stands at a site and presses interact once; returns what that tick reported.
fn use_site(sim: &mut Sim, site: usize) -> Vec<SimEvent> {
    sim.teleport(sim.level().sites[site].position);
    sim.step(&Input::default());
    sim.step(&press(Buttons::INTERACT));
    sim.events.clone()
}

fn end(legacy: &mut Legacy, sim: &mut Sim, how: End) -> u32 {
    legacy::ends(legacy, how, &sim.state)
}

#[test]
fn the_garden_stands_beside_the_start_and_is_the_same_every_time() {
    let (a, b) = (
        run_from(&mut Legacy::default()),
        run_from(&mut Legacy::default()),
    );
    let start = a.level().player_start;
    let spots: Vec<_> = a
        .level()
        .sites
        .iter()
        .filter(|s| matches!(s.kind, SiteKind::Heirloom | SiteKind::Cask))
        .collect();
    assert_eq!(
        spots
            .iter()
            .filter(|s| s.kind == SiteKind::Heirloom)
            .count(),
        3
    );
    assert_eq!(spots.iter().filter(|s| s.kind == SiteKind::Cask).count(), 1);
    for s in &spots {
        let d = Vec2::new(s.position.x - start.x, s.position.z - start.z).length();
        assert!((12.0..=26.0).contains(&d), "{} is {d} m away", s.name);
        assert!(a.level().nav.walkable(s.position.x, s.position.z));
    }
    let places = |s: &Sim| -> Vec<_> { s.level().sites.iter().map(|s| s.position).collect() };
    assert_eq!(places(&a), places(&b));
}

#[test]
fn a_planted_seed_grows_one_stage_for_each_run_that_ends_later() {
    let mut l = Legacy {
        seeds: 1,
        ..Default::default()
    };
    let mut sim = run_from(&mut l);
    let plot = site_of(&sim, SiteKind::Heirloom, 0);
    let events = use_site(&mut sim, plot);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::HeirloomPlanted { .. }))
    );
    assert_eq!(sim.state.legacy.seeds, 0);
    assert_eq!(sim.plot(plot).unwrap().growth, Growth::Sprout);
    // A second press finds nothing to do there.
    assert!(
        !use_site(&mut sim, plot)
            .iter()
            .any(|e| matches!(e, SimEvent::HeirloomPlanted { .. }))
    );

    // The profile takes the run's legacy; the run that planted it does not grow it.
    l = sim.state.legacy.clone();
    sim.state.phase = RunPhase::Dead;
    assert_eq!(end(&mut l, &mut sim, End::Died), 0);
    assert_eq!(l.plots[0].growth, Growth::Sprout);
    // Ending the same run again changes nothing.
    assert_eq!(end(&mut l, &mut sim, End::Died), 0);

    for want in [Growth::Sapling, Growth::Bearing] {
        let mut next = run_from(&mut l);
        assert_eq!(end(&mut l, &mut next, End::Won), 1);
        assert_eq!(l.plots[0].growth, want);
    }
}

#[test]
fn a_bearing_tree_gives_fruit_once_a_run_and_an_old_tree_says_so() {
    let mut l = Legacy::default();
    l.plots[1].growth = Growth::Bearing;
    let mut sim = run_from(&mut l);
    let tree = site_of(&sim, SiteKind::Heirloom, 1);
    assert_eq!(sim.site_label(tree), "Heirloom tree");
    let events = use_site(&mut sim, tree);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::HeirloomHarvested { old: false, .. }))
    );
    assert_eq!(sim.pending_choice().map(|c| c.options.len()), Some(3));
    assert!(sim.interaction().is_none_or(|i| i.site as usize != tree));
    assert!(
        !use_site(&mut sim, tree)
            .iter()
            .any(|e| matches!(e, SimEvent::HeirloomHarvested { .. }))
    );

    // Only the next run can ask again, and after three harvests the tree is old.
    l = sim.state.legacy.clone();
    l.plots[1].harvests = legacy::OLD_AFTER;
    let mut again = run_from(&mut l);
    let events = use_site(&mut again, tree);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::HeirloomHarvested { old: true, .. }))
    );
}

#[test]
fn a_grave_returns_the_rarest_item_once_and_is_forgotten() {
    let mut l = Legacy::default();
    let mut sim = run_from(&mut l);
    let rarity = |r| items::all().find(|d| d.rarity == r).expect("an item").id;
    let (common, rare) = (rarity(items::Rarity::Common), rarity(items::Rarity::Rare));
    sim.gain_item(common, 3, ProcChain::root(1.0));
    sim.gain_item(rare, 1, ProcChain::root(1.0));
    sim.teleport(sim.level().player_start);
    let died_at = sim.state.player.pos;
    assert_eq!(end(&mut l, &mut sim, End::Died), 0);
    let grave = l.grave.clone().expect("a death leaves a grave");
    assert_eq!((grave.region, grave.item), (RegionId::CiderHill, rare));

    let mut next = run_from(&mut l);
    let lantern = site_of(&next, SiteKind::Grave, 0);
    let at = next.level().sites[lantern].position;
    assert!(Vec2::new(at.x - died_at.x, at.z - died_at.z).length() < 10.0);
    assert_eq!(next.state.player.count_of(rare), 0);
    let events = use_site(&mut next, lantern);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::GraveFound { item, .. } if *item == rare))
    );
    assert_eq!(next.state.player.count_of(rare), 1);
    assert!(next.state.legacy.grave.is_none());
    assert!(
        !use_site(&mut next, lantern)
            .iter()
            .any(|e| matches!(e, SimEvent::GraveFound { .. }))
    );
    // Another region has no lantern for it.
    let elsewhere = {
        let mut config = RunConfig::new(3, CharacterId::OrchardWitch);
        config.legacy = l;
        Sim::new(config, level_in(RegionId::Amberwood))
    };
    assert!(
        elsewhere
            .level()
            .sites
            .iter()
            .all(|s| s.kind != SiteKind::Grave)
    );
}

#[test]
fn the_cask_keeps_coins_with_interest_and_pays_only_in_a_later_run() {
    let mut l = Legacy::default();
    let mut sim = run_from(&mut l);
    let cask = site_of(&sim, SiteKind::Cask, 0);
    sim.state.player.coins = 60;
    for _ in 0..3 {
        use_site(&mut sim, cask);
    }
    assert_eq!(
        (sim.state.legacy.cask.coins, sim.state.player.coins),
        (60, 0)
    );
    // Nothing to lay in, and what lies in it cannot be drawn in the run that laid it.
    let events = use_site(&mut sim, cask);
    assert!(events.iter().any(|e| matches!(
        e,
        SimEvent::SiteDenied {
            reason: DenyReason::Coins,
            ..
        }
    )));
    sim.state.player.coins = 5;
    use_site(&mut sim, cask);
    assert_eq!(
        (sim.state.legacy.cask.coins, sim.state.player.coins),
        (65, 0)
    );

    l = sim.state.legacy.clone();
    assert_eq!(end(&mut l, &mut sim, End::Won), 0);
    assert_eq!(l.cask.coins, 81);

    let mut next = run_from(&mut l);
    assert!(next.cask_pays());
    use_site(&mut next, cask);
    assert_eq!(
        (next.state.legacy.cask.coins, next.state.player.coins),
        (0, 81)
    );
    // Afterwards it takes deposits again, but they stay in.
    use_site(&mut next, cask);
    assert_eq!(
        (next.state.legacy.cask.coins, next.state.player.coins),
        (25, 56)
    );
    assert!(!next.cask_pays());

    // The cap.
    l.cask.coins = 190;
    let mut last = run_from(&mut l);
    end(&mut l, &mut last, End::Won);
    assert_eq!(l.cask.coins, legacy::CASK_CAP);
}

#[test]
fn a_run_with_legacy_saves_and_loads_the_same() {
    let mut l = Legacy::default();
    l.cask.coins = 30;
    let mut sim = run_from(&mut l);
    sim.state.legacy.seeds = 2;
    let plot = site_of(&sim, SiteKind::Heirloom, 0);
    use_site(&mut sim, plot);
    assert_eq!(sim.state.legacy.seeds, 1);
    let bytes = sim.save();
    let loaded = Sim::load(&bytes, pa_world::generate(RegionId::CiderHill, 7)).expect("loads");
    assert_eq!(loaded.state.legacy, sim.state.legacy);
    assert_eq!(loaded.level().sites.len(), sim.level().sites.len());
    assert_eq!(loaded.hash(), sim.hash());
}
