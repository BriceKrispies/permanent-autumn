//! Deeds that are remembered. Each is judged from the profile and the run that just ended or is under way.

use crate::profile::Profile;
use pa_sim::{Difficulty, RunPhase, Sim, items::Rarity};

pub struct Deed {
    pub id: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    done: fn(&Profile, Option<&Sim>) -> bool,
}

const fn deed(
    id: &'static str,
    title: &'static str,
    text: &'static str,
    done: fn(&Profile, Option<&Sim>) -> bool,
) -> Deed {
    Deed {
        id,
        title,
        text,
        done,
    }
}

fn boss(p: &Profile, s: Option<&Sim>, k: &str) -> bool {
    p.enemies.contains_key(k)
        || s.is_some_and(|s| {
            s.state
                .stats
                .kills_by_kind
                .iter()
                .any(|(e, _)| format!("{e:?}") == k)
        })
}

fn won(s: Option<&Sim>, f: impl Fn(&Sim) -> bool) -> bool {
    s.is_some_and(|s| s.state.phase == RunPhase::Won && f(s))
}

fn held(s: Option<&Sim>, f: impl Fn(&pa_sim::player::ItemStack) -> bool, n: usize) -> bool {
    s.is_some_and(|s| s.state.player.items.iter().filter(|i| f(i)).count() >= n)
}

pub static DEEDS: [Deed; 32] = [
    deed("first_blood", "First Sheaf", "Defeat an enemy.", |p, s| {
        !p.enemies.is_empty() || s.is_some_and(|s| s.state.stats.kills > 0)
    }),
    deed(
        "harvest_warden",
        "The Harvest Is Over",
        "Lay the Harvest Warden to rest.",
        |p, s| boss(p, s, "HarvestWarden"),
    ),
    deed(
        "festival_king",
        "Last Dance",
        "Lay the Festival King to rest.",
        |p, s| boss(p, s, "FestivalKing"),
    ),
    deed(
        "hollow_stag",
        "Fallen Crown of Leaves",
        "Lay the Hollow Stag to rest.",
        |p, s| boss(p, s, "HollowStag"),
    ),
    deed(
        "keeper_of_seasons",
        "The Dial Turns",
        "Lay the Keeper of Seasons to rest.",
        |p, s| boss(p, s, "KeeperOfSeasons"),
    ),
    deed(
        "winter_crown",
        "Not This Year",
        "Lay the Winter Crown to rest.",
        |p, s| boss(p, s, "WinterCrown"),
    ),
    deed(
        "first_win",
        "Permanent Autumn",
        "Complete a run.",
        |p, _| p.wins > 0,
    ),
    deed(
        "witch_win",
        "Good Seed",
        "Complete a run as the Orchard Witch.",
        |p, _| p.wins_by_character.keys().any(|k| k.contains("Witch")),
    ),
    deed(
        "reaper_win",
        "Clean Field",
        "Complete a run as the Reaper.",
        |p, _| p.wins_by_character.keys().any(|k| k.contains("Reaper")),
    ),
    deed(
        "huntsman_win",
        "Straight and True",
        "Complete a run as the Huntsman.",
        |p, _| p.wins_by_character.keys().any(|k| k.contains("Huntsman")),
    ),
    deed(
        "scarecrow_win",
        "Not One Crow",
        "Complete a run as the Scarecrow.",
        |p, _| p.wins_by_character.keys().any(|k| k.contains("Scarecrow")),
    ),
    deed(
        "all_characters",
        "Harvest Home",
        "Complete a run with every character.",
        |p, _| p.wins_by_character.len() >= 4,
    ),
    deed(
        "early_frost",
        "Early Frost",
        "Complete a run on Early Frost or harder.",
        |p, _| p.best_difficulty > Difficulty::EarlyFrost as u32,
    ),
    deed(
        "hard_winter",
        "Hard Winter",
        "Complete a run on Hard Winter or harder.",
        |p, _| p.best_difficulty > Difficulty::HardWinter as u32,
    ),
    deed(
        "last_leaf",
        "Last Leaf",
        "Complete a run on Last Leaf.",
        |p, _| p.best_difficulty > Difficulty::LastLeaf as u32,
    ),
    deed(
        "endless",
        "Round Again",
        "Reach a second Cider Hill in an endless run.",
        |_, s| s.is_some_and(|s| s.state.stage >= 5),
    ),
    deed(
        "endless_deep",
        "No End to It",
        "Reach the tenth region of an endless run.",
        |_, s| s.is_some_and(|s| s.state.stage >= 9),
    ),
    deed(
        "hundred_kills",
        "Threshing Day",
        "Defeat 100 enemies in one run.",
        |_, s| s.is_some_and(|s| s.state.stats.kills >= 100),
    ),
    deed(
        "five_hundred_kills",
        "Bare Fields",
        "Defeat 500 enemies in one run.",
        |_, s| s.is_some_and(|s| s.state.stats.kills >= 500),
    ),
    deed(
        "elites",
        "Giant Pumpkins",
        "Defeat 25 elite enemies in one run.",
        |_, s| s.is_some_and(|s| s.state.stats.elites >= 25),
    ),
    deed(
        "big_hit",
        "Felled in One",
        "Deal 5,000 damage in one blow.",
        |_, s| s.is_some_and(|s| s.state.stats.biggest_hit >= 5000.0),
    ),
    deed(
        "ten_stack",
        "Good Season",
        "Hold 10 of one item.",
        |_, s| held(s, |i| i.count >= 10, 1),
    ),
    deed(
        "twenty_stack",
        "Bumper Crop",
        "Hold 20 of one item.",
        |_, s| held(s, |i| i.count >= 20, 1),
    ),
    deed(
        "thirty_items",
        "Full Basket",
        "Hold 30 different items at once.",
        |_, s| held(s, |_| true, 30),
    ),
    deed(
        "legendary",
        "Once in a Lifetime",
        "Hold a legendary item.",
        |_, s| {
            held(
                s,
                |i| pa_sim::items::def(i.id).rarity == Rarity::Legendary,
                1,
            )
        },
    ),
    deed(
        "three_legendary",
        "Tall Tales",
        "Hold three different legendary items at once.",
        |_, s| {
            held(
                s,
                |i| pa_sim::items::def(i.id).rarity == Rarity::Legendary,
                3,
            )
        },
    ),
    deed("rich", "Market Day", "Hold 500 coins at once.", |_, s| {
        s.is_some_and(|s| s.state.player.coins >= 500)
    }),
    deed(
        "fast_win",
        "Before the Frost",
        "Complete a run within 40 minutes.",
        |_, s| won(s, |s| s.state.tick < 40 * 3600),
    ),
    deed(
        "chain_wildfire",
        "Tinder and Flint",
        "Carry a chain of 30 or more.",
        |_, s| s.is_some_and(|s| s.state.stats.best_chain >= 30),
    ),
    deed(
        "chain_harvest_moon",
        "The Hills Alight",
        "Carry a chain of 55 or more.",
        |_, s| s.is_some_and(|s| s.state.stats.best_chain >= 55),
    ),
    deed(
        "half_collection",
        "Collector",
        "Find 50 different items.",
        |p, _| p.items.len() >= 50,
    ),
    deed(
        "full_collection",
        "The Whole Orchard",
        "Find every item.",
        |p, _| p.items.len() >= pa_sim::items::all().count(),
    ),
];

/// Marks and returns deeds newly done.
pub fn earned(p: &mut Profile, sim: Option<&Sim>) -> Vec<&'static Deed> {
    let new: Vec<_> = DEEDS
        .iter()
        .filter(|d| !p.achievements.contains(d.id) && (d.done)(p, sim))
        .collect();
    p.achievements.extend(new.iter().map(|d| d.id.to_string()));
    new
}
