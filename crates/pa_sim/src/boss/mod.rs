//! Boss fights: an enemy body that follows a script, in an arena that closes around it and has rules of its own.

pub(crate) mod festival_king;
pub(crate) mod harvest_warden;
pub(crate) mod hollow_stag;
pub(crate) mod keeper_of_seasons;
pub(crate) mod winter_crown;

mod arena;
mod script;

use glam::Vec3;
use pa_world::RegionId;
use serde::{Deserialize, Serialize};

use crate::chain::ProcChain;
use crate::collide::Body;
use crate::enemy::{Arrival, EnemyKind};
use crate::events::SimEvent;
use crate::ids::EntityId;
use crate::items::ItemId;
use crate::math::{flat, forward, yaw_of};
use crate::pickup::PickupKind;
use crate::player::{PLAYER_HEIGHT, PLAYER_RADIUS, PLAYER_STEP};
use crate::sim::Sim;
use crate::sites::ChoiceOrigin;
use crate::state::RunPhase;

pub use arena::{Arena, LANE_WARNING, Lanes, Season};
pub(crate) use script::Scripted;
pub use script::{BROKEN, Combo, EXPOSED, Entrance, Script, Step, WeakPoint};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BossId {
    HarvestWarden,
    FestivalKing,
    HollowStag,
    KeeperOfSeasons,
    WinterCrown,
}

pub struct BossPhase {
    pub name: &'static str,
    /// The phase begins when health falls to this share.
    pub from_health: f32,
    /// Indices into the attacks of the body.
    pub moves: &'static [u8],
    /// Moves added on difficulties that ask for more.
    pub extra_moves: &'static [u8],
    /// Sequences of moves; in between it picks one of `moves` by itself.
    pub plan: &'static [Combo],
    pub arena: &'static [Arena],
    /// Said as the phase begins.
    pub line: &'static str,
    /// What the player is told to do in it.
    pub hint: &'static str,
}

pub struct BossDef {
    pub id: BossId,
    pub region: RegionId,
    pub title: &'static str,
    pub body: EnemyKind,
    pub epithet: &'static str,
    /// Seconds of its entrance.
    pub introduction: f32,
    pub entrance: Entrance,
    /// Seconds at the beginning of a phase in which nothing can harm it.
    pub transition: f32,
    pub phases: &'static [BossPhase],
    pub weak_point: WeakPoint,
    /// Seconds it takes to come apart, and what is said meanwhile.
    pub unravel: f32,
    pub farewell: &'static str,
    /// Kept by whoever beats it. Nothing else gives it.
    pub trophy: ItemId,
    /// Seconds within which beating it earns a second gift.
    pub par: f32,
    pub coins: u32,
}

static BOSSES: [&BossDef; 5] = [
    &harvest_warden::DEF,
    &festival_king::DEF,
    &hollow_stag::DEF,
    &keeper_of_seasons::DEF,
    &winter_crown::DEF,
];

impl BossId {
    /// Every boss, in the order of `BOSSES`.
    pub const ALL: [BossId; 5] = [
        Self::HarvestWarden,
        Self::FestivalKing,
        Self::HollowStag,
        Self::KeeperOfSeasons,
        Self::WinterCrown,
    ];

    pub fn def(self) -> &'static BossDef {
        BOSSES[self as usize]
    }

    /// The boss that guards a region; the first in the list stands in where none claims it.
    pub fn of_region(region: RegionId) -> BossId {
        BOSSES
            .iter()
            .find(|b| b.region == region)
            .unwrap_or(&BOSSES[0])
            .id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BossFight {
    pub boss: BossId,
    pub enemy: EntityId,
    pub phase: u8,
    pub center: Vec3,
    pub radius: f32,
    /// Closed as soon as the player is inside.
    pub sealed: bool,
    pub script: Script,
}

/// Pieces the coins of a boss fall in.
const SHOWER: u32 = 12;

impl Sim {
    /// Brings up the region's boss in its arena.
    pub fn start_boss(&mut self) -> Option<EntityId> {
        if self.state.boss.is_some() {
            return None;
        }
        let boss = BossId::of_region(self.place.level.region);
        let def = boss.def();
        let arena = &self.place.level.boss_arena;
        let (center, radius) = (arena.center, arena.radius);
        // Room for the boss even when the level is crowded: lesser enemies give way.
        while self.state.enemies.is_full() {
            let id =
                (0..self.state.enemies.slot_count()).find_map(|i| self.state.enemies.id_at(i))?;
            self.state.enemies.remove(id);
        }
        let (from, to) = self.entrance_way(radius, &def.entrance, center);
        let id = self.spawn_enemy(
            def.body,
            from,
            Arrival {
                rise: def.introduction,
                ..Arrival::default()
            },
        )?;
        self.state.boss = Some(BossFight {
            boss,
            enemy: id,
            phase: 0,
            center,
            radius,
            sealed: false,
            script: Script::new(from, to),
        });
        self.state.phase = RunPhase::Boss;
        self.events.push(SimEvent::BossStarted {
            boss,
            id,
            pos: from,
        });
        Some(id)
    }

    /// Moves open to an enemy, if it is the boss.
    pub(crate) fn boss_moves(&self, id: EntityId) -> Option<u16> {
        let fight = self.state.boss.filter(|b| b.enemy == id)?;
        let phase = &fight.boss.def().phases[fight.phase as usize];
        let extra: &[u8] = if self.difficulty().boss_extra_moves {
            phase.extra_moves
        } else {
            &[]
        };
        Some(phase.moves.iter().chain(extra).fold(0, |m, i| m | 1 << i))
    }

    pub(crate) fn boss_defeated(&mut self, id: EntityId, pos: Vec3) {
        let Some(fight) = self.state.boss.filter(|b| b.enemy == id) else {
            return;
        };
        let def = fight.boss.def();
        self.state.boss = None;
        self.state.phase = RunPhase::BossDefeated;
        self.state.stats.bosses += 1;
        self.gain_seed();
        self.events.push(SimEvent::BossDefeated {
            boss: fight.boss,
            pos,
        });
        // A shower of coins, thrown toward the player and to both sides.
        let coins = (def.coins as f32 * self.state.price_scale) as u32;
        let toward = yaw_of(flat(self.state.player.pos - pos));
        for i in 0..SHOWER {
            let share = coins / SHOWER + (i < coins % SHOWER) as u32;
            if share > 0 {
                let way = forward(toward + (i as f32 / (SHOWER - 1) as f32 - 0.5) * 2.4);
                self.drop_pickup(PickupKind::Coins(share), pos + way * 2.0 + Vec3::Y);
            }
        }
        let p = &mut self.state.player;
        let gained = p.max_health() - p.health;
        if gained > 0.0 {
            p.health += gained;
            self.events.push(SimEvent::PlayerHealed {
                amount: gained,
                excess: 0.0,
                source: crate::chain::Source::World,
            });
        }
        self.gain_item(def.trophy, 1, ProcChain::root(1.0));
        let (unhurt, swift) = (fight.script.unhurt, fight.swift());
        self.events.push(SimEvent::BossRewarded {
            boss: fight.boss,
            trophy: def.trophy,
            unhurt,
            swift,
        });
        self.offer_items(ChoiceOrigin::Boss, pos);
        if unhurt || swift {
            self.offer_items(ChoiceOrigin::Boss, pos);
        }
        self.open_exit();
    }

    pub(crate) fn confine_to_arena(&mut self, before: Vec3) {
        let Some(fight) = &mut self.state.boss else {
            return;
        };
        let p = &mut self.state.player;
        let out = flat(p.pos - fight.center);
        let limit = fight.radius - 0.5;
        if !fight.sealed {
            if out.length() < limit - 2.0 {
                fight.sealed = true;
                let (center, radius) = (fight.center, fight.radius);
                self.events.push(SimEvent::ArenaSealed { center, radius });
            }
            return;
        }
        if out.length() > limit {
            let n = out.normalize();
            let inside = p.pos - n * (out.length() - limit);
            let fits = self
                .place
                .fits(inside, PLAYER_RADIUS, PLAYER_HEIGHT, PLAYER_STEP);
            p.pos = if fits { inside } else { held(before, p.pos) };
            p.vel -= n * p.vel.dot(n).max(0.0);
        }
    }

    pub(crate) fn keep_in_arena(&self, id: EntityId, before: Vec3, body: &mut Body) {
        let Some(fight) = self.state.boss.filter(|b| b.enemy == id) else {
            return;
        };
        let out = flat(body.pos - fight.center);
        let limit = fight.radius - body.radius;
        if out.length() > limit {
            let inside = body.pos - out.normalize() * (out.length() - limit);
            let fits = self.place.fits(inside, body.radius, body.height, body.step);
            body.pos = if fits { inside } else { held(before, body.pos) };
        }
    }
}

/// Where a body stays when the arena's edge would press it into something solid: it does not advance this tick, but
/// may still fall.
fn held(before: Vec3, now: Vec3) -> Vec3 {
    Vec3::new(before.x, now.y, before.z)
}
