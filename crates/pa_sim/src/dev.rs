//! Developer commands: put the simulation in a state that play would take long to reach.

use glam::Vec3;
use pa_world::{Level, SiteKind};

use crate::chain::{ProcChain, Source};
use crate::combat::Strike;
use crate::events::{Flavour, SimEvent};
use crate::ids::EntityId;
use crate::nav::FlowField;
use crate::pickup::PickupKind;
use crate::sim::Sim;

impl Sim {
    /// Kills an enemy through the ordinary damage path, so that drops and rules happen.
    pub fn dev_kill_enemy(&mut self, id: EntityId) {
        let Some(e) = self.state.enemies.get(id) else {
            return;
        };
        let strike = Strike {
            amount: 1.0e9,
            flavour: Flavour::Physical,
            source: Source::Passive,
            chain: ProcChain::root(1.0),
            can_crit: false,
            knockback: Vec3::ZERO,
            status: None,
            origin: e.pos,
        };
        self.damage_enemy(id, &strike);
    }

    /// Kills every enemy, the boss included. Returns how many there were.
    pub fn dev_kill_all(&mut self) -> usize {
        let ids: Vec<EntityId> = self.state.enemies.iter().map(|(id, _)| id).collect();
        for id in &ids {
            self.dev_kill_enemy(*id);
        }
        ids.len()
    }

    /// Finishes every objective site of the level. Returns how many were open.
    pub fn dev_complete_objectives(&mut self) -> u32 {
        let mut n = 0;
        for i in 0..self.place.level.sites.len() {
            let site = &self.place.level.sites[i];
            if site.kind != SiteKind::Objective || self.state.sites[i].uses == 0 {
                continue;
            }
            let pos = site.position;
            let s = &mut self.state.sites[i];
            (s.progress, s.uses, s.running) = (1.0, 0, None);
            self.state.objective.done += 1;
            let (done, total) = (self.state.objective.done, self.state.objective.total);
            self.events.push(SimEvent::ObjectiveSiteDone {
                site: i as u32,
                done,
                total,
            });
            if done >= total {
                self.events.push(SimEvent::ObjectiveCompleted);
            }
            self.site_cleared(pos);
            n += 1;
        }
        n
    }

    pub fn dev_open_exit(&mut self) {
        if !self.state.exit_open {
            self.open_exit();
        }
    }

    pub fn dev_drop_pickup(&mut self, kind: PickupKind, pos: Vec3) {
        self.drop_pickup(kind, pos);
    }

    /// Enters a level as the given stage of the run, keeping the player and the items.
    pub fn dev_enter_level(&mut self, level: Level, stage: u32) {
        self.state.stage = stage.saturating_sub(1);
        self.enter_level(level);
        if stage == 0 {
            self.state.stage = 0;
            self.prepare_sites();
        }
    }

    /// The shared flow field toward the player, for the navigation view.
    pub fn flow(&self) -> &FlowField {
        &self.flow
    }
}
