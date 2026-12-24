//! The simulation: one tick in a fixed order.

use pa_world::Level;

use crate::character::CharacterDef;
use crate::collide::Place;
use crate::difficulty::DifficultyDef;
use crate::director::Director;
use crate::effects::{EFFECT_BUDGET, RuleIndex};
use crate::events::SimEvent;
use crate::ids::AgeQueue;
use crate::input::Input;
use crate::nav::{FlowField, goal_near};
use crate::save::StateHasher;
use crate::state::{RunConfig, RunPhase, SimState};

/// Ticks between checks whether the shared flow field needs a new goal.
const FLOW_INTERVAL: u64 = 12;

pub struct Sim {
    pub state: SimState,
    /// What happened during the last step.
    pub events: Vec<SimEvent>,
    pub(crate) place: Place,
    pub(crate) flow: FlowField,
    pub(crate) rules: RuleIndex,
}

impl Sim {
    pub fn new(config: RunConfig, level: Level) -> Sim {
        let mut level = level;
        crate::legacy::furnish(&mut level, &config.legacy, 0);
        let state = SimState::new(config, &level);
        let mut sim = Sim::assemble(state, level);
        sim.prepare_sites();
        sim.update_flow();
        sim
    }

    /// Puts a state and its level together and derives the rest from them.
    pub(crate) fn assemble(state: SimState, level: Level) -> Sim {
        let mut sim = Sim {
            state,
            events: Vec::new(),
            place: Place::new(level),
            flow: FlowField::default(),
            rules: RuleIndex::default(),
        };
        sim.flow.rebuild(&sim.place.level.nav, sim.state.nav_goal);
        sim.rules.rebuild(&sim.state.player);
        sim
    }

    /// Carries the run into the next region.
    pub fn enter_level(&mut self, level: Level) {
        let mut level = level;
        crate::legacy::furnish(&mut level, &self.state.config.legacy, self.state.stage + 1);
        self.place = Place::new(level);
        let level = &self.place.level;
        let s = &mut self.state;
        s.stage += 1;
        s.phase = RunPhase::Exploring;
        s.region = level.region;
        s.level_seed = level.seed;
        s.enemies.clear();
        s.projectiles.clear();
        s.shots.iter_mut().for_each(AgeQueue::clear);
        s.fields.clear();
        s.allies.clear();
        s.pickups.clear();
        s.effects.clear();
        s.boss = None;
        s.player.renew_uses();
        s.exit_open = false;
        s.director = Director {
            enabled: s.director.enabled,
            ..Director::new()
        };
        s.player.arrive(level.player_start, level.player_yaw);
        s.player.refresh_stats(s.config.character.def(), s.stage);
        self.events.clear();
        self.prepare_sites();
        self.state.nav_goal = None;
        self.flow.rebuild(&self.place.level.nav, None);
        self.update_flow();
    }

    /// Advances one tick.
    pub fn step(&mut self, input: &Input) {
        self.events.clear();
        if matches!(self.state.phase, RunPhase::Leaving | RunPhase::Won) {
            return;
        }
        self.state.tick += 1;
        let mut budget = EFFECT_BUDGET;
        if self.state.player_alive() {
            let pressed = input.buttons.pressed_since(self.state.player.buttons);
            self.step_player(input);
            if self.state.player_alive() {
                self.step_sites(input, pressed);
            }
        }
        // Once here, so that effects of this tick's shots reach them before they fly off, and once at the end.
        self.resolve_effects(&mut budget);
        self.step_allies();
        self.step_enemies();
        self.step_projectiles();
        self.step_fields();
        self.step_pickups();
        self.step_director();
        self.resolve_effects(&mut budget);
        self.bury_enemies();
        self.step_streak();
        // Buffs that this tick's effects added count in the stats as soon as the tick ends, not a tick later.
        if self.state.player_alive() {
            let (def, stage) = (self.character(), self.state.stage);
            self.state.player.refresh_stats(def, stage);
        }
        if self.state.tick.is_multiple_of(FLOW_INTERVAL) {
            self.update_flow();
        }
    }

    fn update_flow(&mut self) {
        let nav = &self.place.level.nav;
        let goal = goal_near(nav, self.state.player.pos);
        // Over unwalkable ground the last goal stands.
        if goal.is_some() && goal != self.state.nav_goal {
            self.state.nav_goal = goal;
            self.flow.rebuild(nav, goal);
        }
    }

    pub fn level(&self) -> &Level {
        &self.place.level
    }

    /// Collision queries for cameras, aiming aids and developer views.
    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn character(&self) -> &'static CharacterDef {
        self.state.config.character.def()
    }

    pub fn difficulty(&self) -> &'static DifficultyDef {
        self.state.config.difficulty.def()
    }

    /// Digest of the whole state: equal exactly when two runs are in the same state.
    pub fn hash(&self) -> u64 {
        StateHasher::digest(&self.state)
    }

    /// Developer command: moves the player at once.
    pub fn teleport(&mut self, pos: glam::Vec3) {
        let yaw = self.state.player.yaw;
        self.state.player.arrive(pos, yaw);
        self.update_flow();
    }
}
