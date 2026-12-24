//! Things lying on the ground for the player to collect.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::DT;
use crate::chain::{ProcChain, Source};
use crate::events::SimEvent;
use crate::items::ItemId;
use crate::math::ticks;
use crate::player::PLAYER_HEIGHT;
use crate::sim::Sim;
use crate::stats::Stat;

pub const MAX_PICKUPS: usize = 128;
const GRAVITY: f32 = 16.0;
const COLLECT_RADIUS: f32 = 1.1;
/// Items are not drawn to the player, so walking past one must be enough.
const ITEM_RADIUS: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum PickupKind {
    Coins(u32),
    Heal(f32),
    Item(ItemId),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pickup {
    pub kind: PickupKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: u32,
    pub serial: u64,
}

impl Sim {
    /// Tosses a pickup up from `pos`. When there is no room the oldest coins or healing are collected at once, so
    /// nothing earned is lost.
    pub(crate) fn drop_pickup(&mut self, kind: PickupKind, pos: Vec3) {
        if self.state.pickups.is_full() {
            let oldest = self
                .state
                .pickups
                .iter()
                .min_by_key(|(_, p)| (matches!(p.kind, PickupKind::Item(_)), p.serial))
                .map(|(id, _)| id);
            if let Some(p) = oldest.and_then(|id| self.state.pickups.remove(id)) {
                self.collect(&p);
            }
        }
        let a = self.state.rng.loot.range(0.0, std::f32::consts::TAU);
        // Items are not drawn to the player, so they must land within reach of whoever opened the chest.
        let fling = if matches!(kind, PickupKind::Item(_)) {
            1.0
        } else {
            2.0
        };
        let vel = Vec3::new(a.cos() * fling, 6.0, a.sin() * fling);
        let serial = self.state.take_serial();
        if let Some(id) = self.state.pickups.insert(Pickup {
            kind,
            pos,
            vel,
            age: 0,
            serial,
        }) {
            self.events.push(SimEvent::PickupSpawned { id, kind, pos });
        }
    }

    pub(crate) fn step_pickups(&mut self) {
        if !self.state.player_alive() {
            return;
        }
        let chest = self.state.player.pos + Vec3::Y * PLAYER_HEIGHT * 0.5;
        let reach = self.state.player.stats.get(Stat::PickupRadius);
        for slot in 0..self.state.pickups.slot_count() {
            let Some(id) = self.state.pickups.id_at(slot) else {
                continue;
            };
            let Some(mut p) = self.state.pickups.get(id).copied() else {
                continue;
            };
            p.age += 1;
            let to = chest - p.pos;
            let dist = to.length();
            let settled = p.age > ticks(0.3);
            if settled
                && dist
                    < if p.kind_is_item() {
                        ITEM_RADIUS
                    } else {
                        COLLECT_RADIUS
                    }
            {
                self.state.pickups.remove(id);
                self.collect(&p);
                continue;
            }
            if settled && dist < reach && !p.kind_is_item() {
                p.pos += to / dist.max(1e-3) * (9.0 + 18.0 * (1.0 - dist / reach)) * DT;
            } else {
                p.vel.y -= GRAVITY * DT;
                p.pos += p.vel * DT;
                let ground = self.place.ground(p.pos + Vec3::Y * 0.3, 0.2, 0.3).y + 0.3;
                if p.pos.y <= ground {
                    p.pos.y = ground;
                    p.vel = Vec3::ZERO;
                }
            }
            if let Some(stored) = self.state.pickups.get_mut(id) {
                *stored = p;
            }
        }
    }

    fn collect(&mut self, p: &Pickup) {
        self.events.push(SimEvent::PickupCollected {
            kind: p.kind,
            pos: p.pos,
        });
        match p.kind {
            PickupKind::Coins(n) => self.gain_coins(n),
            PickupKind::Heal(h) => {
                self.heal_player(h, Source::World, ProcChain::root(1.0));
            }
            PickupKind::Item(item) => self.gain_item(item, 1, ProcChain::root(1.0)),
        }
    }
}

impl Pickup {
    fn kind_is_item(&self) -> bool {
        matches!(self.kind, PickupKind::Item(_))
    }
}
