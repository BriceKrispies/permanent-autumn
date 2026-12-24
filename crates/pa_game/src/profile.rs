//! What persists between runs: settings, records, unlocks and the run in progress.

use crate::controls::{Bindings, default_bindings};
use crate::store;
use pa_render::Quality;
use pa_sim::legacy::{self, End};
use pa_sim::state::RunStats;
use pa_sim::{CharacterId, EnemyKind, ItemId, Legacy, RunPhase, Sim, SimState, Source, items};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sensitivity: f32,
    pub pad_sensitivity: f32,
    pub invert_y: bool,
    pub fov: f32,
    pub bob: f32,
    pub shake: f32,
    pub hit_feedback: f32,
    pub reduced_motion: bool,
    pub flashes: bool,
    pub damage_numbers: bool,
    pub sprint_toggle: bool,
    pub ui_scale: f32,
    pub high_contrast: bool,
    pub master: f32,
    pub effects: f32,
    pub ambience: f32,
    pub interface: f32,
    pub music: f32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub fps_limit: u32,
    pub quality: Quality,
    pub bindings: Bindings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sensitivity: 1.0,
            pad_sensitivity: 1.0,
            invert_y: false,
            fov: 58.0,
            bob: 1.0,
            shake: 1.0,
            hit_feedback: 1.0,
            reduced_motion: false,
            flashes: true,
            damage_numbers: true,
            sprint_toggle: true,
            ui_scale: 1.0,
            high_contrast: false,
            master: 0.8,
            effects: 1.0,
            ambience: 0.8,
            interface: 0.8,
            music: 0.7,
            fullscreen: !cfg!(target_arch = "wasm32"),
            vsync: true,
            fps_limit: 0,
            quality: Quality::default(),
            bindings: default_bindings(),
        }
    }
}

/// One finished run.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub seed: u64,
    pub character: String,
    pub difficulty: String,
    pub endless: bool,
    pub won: bool,
    /// Regions entered, 1 for the first.
    pub regions: u32,
    pub region: String,
    pub seconds: u32,
    pub kills: u32,
    pub elites: u32,
    pub bosses: u32,
    pub best_chain: u32,
    pub damage: f64,
    pub biggest_hit: f32,
    pub items: Vec<(String, u32)>,
    pub killed_by: Option<String>,
    /// Seconds since 1970.
    pub at: u64,
}

impl Default for Record {
    fn default() -> Self {
        Record {
            seed: 0,
            character: String::new(),
            difficulty: String::new(),
            endless: false,
            won: false,
            regions: 1,
            region: String::new(),
            seconds: 0,
            kills: 0,
            elites: 0,
            bosses: 0,
            best_chain: 0,
            damage: 0.0,
            biggest_hit: 0.0,
            items: vec![],
            killed_by: None,
            at: 0,
        }
    }
}

pub const PROFILE_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub version: u32,
    pub settings: Settings,
    pub characters: BTreeSet<String>,
    /// Copies of each item ever picked up, by name.
    pub items: BTreeMap<String, u32>,
    /// Defeats by enemy, by variant name.
    pub enemies: BTreeMap<String, u32>,
    pub achievements: BTreeSet<String>,
    /// Uses of each skill, by name.
    pub skill_uses: BTreeMap<String, u32>,
    /// Characters a run was begun with.
    pub walked: BTreeSet<String>,
    pub history: Vec<Record>,
    pub runs: u32,
    pub wins: u32,
    pub wins_by_character: BTreeMap<String, u32>,
    pub best_difficulty: u32,
    pub play_seconds: u64,
    /// What the orchard remembers; the run in progress writes its changes here as they happen.
    pub legacy: Legacy,
}

fn profile_path() -> PathBuf {
    store::data_dir().join("profile.json")
}

fn run_path() -> PathBuf {
    store::data_dir().join("run.sav")
}

impl Profile {
    pub fn load() -> Profile {
        for bytes in store::versions(&profile_path()) {
            match serde_json::from_slice::<serde_json::Value>(&bytes)
                .map_err(anyhow::Error::from)
                .and_then(read)
            {
                Ok(p) => return p,
                Err(e) => log::warn!("profile: {e}"),
            }
        }
        Profile {
            version: PROFILE_VERSION,
            ..Default::default()
        }
    }

    pub fn save(&self) {
        let r = serde_json::to_vec_pretty(self)
            .map_err(anyhow::Error::from)
            .and_then(|b| store::write(&profile_path(), &b));
        if let Err(e) = r {
            log::error!("could not save the profile: {e}");
        }
    }

    pub fn has(&self, c: CharacterId) -> bool {
        c == CharacterId::OrchardWitch || self.characters.contains(&format!("{c:?}"))
    }

    pub fn endless_open(&self) -> bool {
        self.wins > 0
    }

    /// Enters a run into the books. Returns what it unlocked, for the summary.
    pub fn finish(&mut self, sim: &Sim) -> (Record, Vec<String>) {
        let s = &sim.state;
        let r = record(sim);
        self.runs += 1;
        self.play_seconds += u64::from(r.seconds);
        for (k, n) in &s.stats.kills_by_kind {
            *self.enemies.entry(format!("{k:?}")).or_default() += n;
        }
        let mut news = vec![];
        for c in CharacterId::ALL {
            if !self.has(c) && c.unlocked_by(&s.stats) {
                self.characters.insert(format!("{c:?}"));
                news.push(format!("{} joins you", c.def().name));
            }
        }
        if r.won {
            if self.wins == 0 {
                news.push("Endless autumn is open".into());
            }
            self.wins += 1;
            *self
                .wins_by_character
                .entry(r.character.clone())
                .or_default() += 1;
            self.best_difficulty = self.best_difficulty.max(s.config.difficulty as u32 + 1);
        }
        self.history.insert(0, r.clone());
        self.history.truncate(100);
        for a in crate::achievements::earned(self, Some(sim)) {
            news.push(format!("Achievement: {}", a.title));
        }
        self.save();
        (r, news)
    }

    /// Books what a run leaves in the orchard: how many trees grew. A run counts once, however often this is called
    /// for it, and one given up in its first minutes does not count.
    pub fn orchard_ends(&mut self, s: &SimState) -> u32 {
        let how = match s.phase {
            RunPhase::Dead => End::Died,
            RunPhase::Won => End::Won,
            _ => End::Abandoned,
        };
        legacy::ends(&mut self.legacy, how, s)
    }

    /// The run in progress changed the orchard (planted, harvested, banked, drawn, collected): keep that now.
    pub fn orchard_keeps(&mut self, sim: &Sim) {
        self.legacy = sim.state.legacy.clone();
        save_run(sim);
        self.save();
    }

    /// Counts a use of a skill and returns how many there have been.
    pub fn used(&mut self, skill: &str) -> u32 {
        let n = self.skill_uses.entry(skill.to_string()).or_default();
        *n = n.saturating_add(1);
        *n
    }

    pub fn found(&mut self, item: ItemId) {
        *self
            .items
            .entry(items::def(item).name.to_string())
            .or_default() += 1;
    }
}

fn read(v: serde_json::Value) -> anyhow::Result<Profile> {
    let mut p: Profile = serde_json::from_value(migrate(v))?;
    // An action added since the file was written gets its usual keys.
    for (act, keys) in default_bindings() {
        p.settings.bindings.entry(act).or_insert(keys);
    }
    Ok(p)
}

/// Brings older profile files to the current shape.
fn migrate(mut v: serde_json::Value) -> serde_json::Value {
    let version = v.get("version").and_then(|x| x.as_u64()).unwrap_or(0);
    if version < 1 {
        v["version"] = 1.into();
    }
    v
}

pub fn source_name(s: Source) -> String {
    match s {
        Source::Skill(_) => "Your own hand".into(),
        Source::Passive => "Your nature".into(),
        Source::Item(i) => items::get(i).map_or("An item", |d| d.name).into(),
        Source::Ally(a) => {
            let n = crate::actors::snake(&format!("{a:?}")).replace('_', " ");
            n[..1].to_uppercase() + &n[1..]
        }
        Source::Enemy(k) => k.def().name.into(),
        Source::World => "The season".into(),
    }
}

pub fn record(sim: &Sim) -> Record {
    let s = &sim.state;
    let st: &RunStats = &s.stats;
    Record {
        seed: s.config.seed,
        character: s.config.character.def().name.into(),
        difficulty: s.config.difficulty.def().name.into(),
        endless: s.config.endless,
        won: s.phase == RunPhase::Won,
        regions: s.stage + 1,
        region: s.region.name().into(),
        seconds: (s.tick / 60) as u32,
        kills: st.kills,
        elites: st.elites,
        bosses: st.bosses,
        best_chain: st.best_chain,
        damage: st.damage_dealt,
        biggest_hit: st.biggest_hit,
        items: s
            .player
            .items
            .iter()
            .map(|i| (items::def(i.id).name.to_string(), i.count))
            .collect(),
        killed_by: st.killed_by.map(source_name),
        at: web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    }
}

pub fn save_run(sim: &Sim) {
    if let Err(e) = store::write(&run_path(), &sim.save()) {
        log::error!("could not save the run: {e}");
    }
}

pub fn discard_run() {
    store::remove(&run_path());
}

pub fn has_run() -> bool {
    store::versions(&run_path())
        .iter()
        .any(|b| pa_sim::save::peek(b).is_ok())
}

/// The run in progress, from the newest version that can be resumed.
pub fn load_run() -> Option<Sim> {
    store::versions(&run_path()).iter().find_map(|b| {
        let (region, seed, _) = pa_sim::save::peek(b)
            .map_err(|e| log::warn!("saved run: {e:?}"))
            .ok()?;
        Sim::load(b, pa_world::generate(region, seed))
            .map_err(|e| log::warn!("saved run: {e:?}"))
            .ok()
    })
}

pub fn known_enemy(p: &Profile, k: EnemyKind) -> u32 {
    p.enemies.get(&format!("{k:?}")).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Act;
    use pa_sim::{RunConfig, legacy::Growth};

    fn run_from(profile: &mut Profile) -> Sim {
        profile.legacy.begin();
        let mut config = RunConfig::new(5, CharacterId::OrchardWitch);
        config.legacy = profile.legacy.clone();
        Sim::new(config, pa_world::Level::sandbox(30.0))
    }

    #[test]
    fn a_profile_from_before_the_lessons_still_loads() {
        let old = serde_json::json!({
            "version": 1,
            "runs": 7,
            "settings": { "bindings": { "Inspect": ["KeyB", ""], "Jump": ["KeyJ", ""] } },
        });
        let mut p = read(old).unwrap();
        assert_eq!(p.runs, 7);
        let keys = &p.settings.bindings;
        assert_eq!(keys[&Act::Explain][0], "KeyB");
        assert_eq!(keys[&Act::Jump][0], "KeyJ");
        assert_eq!(keys.len(), Act::ALL.len());
        assert_eq!((p.used("Gather"), p.used("Gather")), (1, 2));
    }

    #[test]
    fn the_orchard_counts_a_run_once() {
        let mut p = Profile::default();
        p.legacy.plots[0].growth = Growth::Sprout;
        p.legacy.cask.coins = 40;
        let mut sim = run_from(&mut p);
        sim.state.phase = RunPhase::Dead;
        assert_eq!(p.orchard_ends(&sim.state), 1);
        let kept = p.legacy.clone();
        assert_eq!(
            (kept.plots[0].growth, kept.cask.coins),
            (Growth::Sapling, 50)
        );
        // Finishing it again, as a second path to the end of the same run would, changes nothing.
        assert_eq!(p.orchard_ends(&sim.state), 0);
        assert_eq!(p.legacy, kept);
        // A run given up at once is not one that ended.
        let mut quick = run_from(&mut p);
        quick.state.phase = RunPhase::Exploring;
        assert_eq!(p.orchard_ends(&quick.state), 0);
        assert_eq!(p.legacy.plots[0].growth, Growth::Sapling);
    }
}
