//! Enemies: definitions, live state and lookup. Each archetype is one file of data composed from the behaviour and
//! attack primitives in `brain` and `attack`.

mod abbey_sentinel;
mod animated_armor;
mod animated_mask;
mod apple_spirit;
pub mod attack;
mod bark_knight;
mod bell_spirit;
mod brain;
mod bread_golem;
mod crow;
mod elite;
mod festival_puppet;
mod forest_spirit;
mod frostbound_monk;
mod harvest_wisp;
mod hay_golem;
mod living_lantern;
mod mushroom_creature;
mod pitchfork;
mod possessed_equipment;
mod pumpkin_crawler;
mod root_strangler;
mod seasonal_apparition;
mod straw_scarecrow;
mod thorn_beast;
mod winter_wolf;
mod woodland_archer;

use glam::Vec3;
use pa_world::RegionId;
use serde::{Deserialize, Serialize};

pub use attack::{AttackDef, GroundHazard, Pattern};
pub use brain::Behaviour;
pub use elite::{EliteDef, EliteKind};

use crate::action::{Action, ActionKind, Phase};
use crate::events::{ActorRef, Flavour, SimEvent};
use crate::field::FieldKind;
use crate::ids::EntityId;
use crate::math::ticks;
use crate::sim::Sim;
use crate::status::Statuses;

/// The discriminant indexes `ROSTER`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EnemyKind {
    StrawScarecrow,
    PumpkinCrawler,
    Pitchfork,
    AppleSpirit,
    HayGolem,
    Crow,
    HarvestWarden,
    PossessedEquipment,
    HarvestWisp,
    FestivalPuppet,
    AnimatedMask,
    LivingLantern,
    BreadGolem,
    WoodlandArcher,
    MushroomCreature,
    RootStrangler,
    BarkKnight,
    ForestSpirit,
    ThornBeast,
    AbbeySentinel,
    AnimatedArmor,
    BellSpirit,
    FrostboundMonk,
    WinterWolf,
    SeasonalApparition,
    FestivalKing,
    HollowStag,
    KeeperOfSeasons,
    WinterCrown,
}

static ROSTER: [&EnemyDef; 29] = [
    &straw_scarecrow::DEF,
    &pumpkin_crawler::DEF,
    &pitchfork::DEF,
    &apple_spirit::DEF,
    &hay_golem::DEF,
    &crow::DEF,
    &crate::boss::harvest_warden::BODY,
    &possessed_equipment::DEF,
    &harvest_wisp::DEF,
    &festival_puppet::DEF,
    &animated_mask::DEF,
    &living_lantern::DEF,
    &bread_golem::DEF,
    &woodland_archer::DEF,
    &mushroom_creature::DEF,
    &root_strangler::DEF,
    &bark_knight::DEF,
    &forest_spirit::DEF,
    &thorn_beast::DEF,
    &abbey_sentinel::DEF,
    &animated_armor::DEF,
    &bell_spirit::DEF,
    &frostbound_monk::DEF,
    &winter_wolf::DEF,
    &seasonal_apparition::DEF,
    &crate::boss::festival_king::BODY,
    &crate::boss::hollow_stag::BODY,
    &crate::boss::keeper_of_seasons::BODY,
    &crate::boss::winter_crown::BODY,
];

/// Every enemy and boss, for the encyclopedia and the director.
pub fn roster() -> impl Iterator<Item = &'static EnemyDef> {
    ROSTER.iter().copied()
}

pub const MAX_ENEMIES: usize = 64;
pub const MAX_ATTACKS: usize = 10;

pub struct EnemyDef {
    pub kind: EnemyKind,
    pub name: &'static str,
    pub description: &'static str,
    pub health: f32,
    pub damage: f32,
    pub speed: f32,
    /// Radians per second.
    pub turn: f32,
    pub radius: f32,
    pub height: f32,
    pub armour: f32,
    /// Divides knockback; light enemies can be staggered.
    pub mass: f32,
    /// Height above ground for enemies that fly.
    pub hover: Option<f32>,
    /// Tried in order each tick; the first with an opinion moves the enemy.
    pub behaviours: &'static [Behaviour],
    pub attacks: &'static [AttackDef],
    pub coins: f32,
    /// Director credits for one.
    pub cost: f32,
    /// How often the director picks it, relative to the others.
    pub weight: f32,
    /// First stage of a run in which it appears.
    pub from_stage: u32,
    /// Smallest and largest group it arrives in.
    pub group: (u32, u32),
    pub regions: &'static [RegionId],
    pub boss: bool,
}

impl EnemyKind {
    pub fn def(self) -> &'static EnemyDef {
        ROSTER[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub grounded: bool,
    pub health: f32,
    pub max_health: f32,
    pub shield: f32,
    /// Shield it started with, for the bar.
    pub max_shield: f32,
    pub statuses: Statuses,
    pub action: Action,
    pub elite: Option<EliteKind>,
    pub hurt_flash: u32,
    pub guarding: bool,
    /// Where the current attack is aimed: the feet of its victim when the aim was last updated.
    pub aim: Vec3,
    pub target: Option<ActorRef>,
    /// False while an ambusher still pretends to be scenery.
    pub awake: bool,

    /// Damage of a blow with coefficient 1.
    pub(crate) damage: f32,
    pub(crate) charge: Vec3,
    pub(crate) struck: bool,
    pub(crate) rewards: bool,
    pub(crate) cooldown: u32,
    pub(crate) cooldowns: [u32; MAX_ATTACKS],
    /// Age at which each attack was last begun.
    pub(crate) used_at: [u32; MAX_ATTACKS],
    pub(crate) poise: u32,
    pub(crate) retort: u32,
    /// Side this one prefers when circling, 1 or -1.
    pub(crate) side: f32,
    pub(crate) age: u32,
    /// Challenge shrine this enemy belongs to.
    pub(crate) challenge: Option<u32>,
}

impl Enemy {
    pub fn def(&self) -> &'static EnemyDef {
        self.kind.def()
    }

    pub fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * self.def().height * 0.5
    }

    pub fn invulnerable(&self) -> bool {
        match self.action.kind {
            ActionKind::Transform => true,
            // Nothing is decided before a boss has made its entrance.
            ActionKind::Rise => self.def().boss,
            _ => false,
        }
    }

    /// Interrupts what it is doing unless it is already past the point of no return. Returns whether it worked.
    pub(crate) fn stagger(&mut self, duration: u32) -> bool {
        let free = match self.action.kind {
            ActionKind::None => true,
            ActionKind::Attack(_) => self.action.phase != Phase::Release,
            _ => false,
        };
        if !free || self.poise > 0 {
            return false;
        }
        self.action = Action::start(ActionKind::Stagger, Phase::Recovery, duration);
        self.poise = ticks(1.5);
        true
    }
}

/// How an enemy enters the world.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arrival {
    pub elite: Option<EliteKind>,
    /// Seconds of rising out of the ground before it can act; 0 to be there at once.
    pub rise: f32,
    /// Whether it pays coins.
    pub rewards: bool,
    pub challenge: Option<u32>,
}

/// How much sturdier and fiercer a boss is at a stage, beyond what every enemy gains: the player's items multiply each
/// other, and a boss alone has to last long enough to show all of its phases.
fn boss_growth(stage: u32) -> (f32, f32) {
    let sturdier = match stage {
        0 => 1.0,
        1 => 2.6,
        2 => 3.4,
        3 => 4.4,
        s => 5.6 * 1.35f32.powi((s.min(40) - 4) as i32),
    };
    (sturdier, 1.0 + 0.12 * stage.min(10) as f32)
}

impl Sim {
    /// Adds an enemy scaled to the current threat. Returns `None` when the level is full.
    pub fn spawn_enemy(
        &mut self,
        kind: EnemyKind,
        pos: Vec3,
        arrival: Arrival,
    ) -> Option<EntityId> {
        let def = kind.def();
        let elite = arrival.elite.map(EliteKind::def);
        let threat = self.threat();
        let difficulty = self.difficulty();
        let (sturdier, fiercer) = if def.boss {
            boss_growth(self.state.stage)
        } else {
            (1.0, 1.0)
        };
        let bulk = elite.map_or(1.0, |e| e.health) * sturdier;
        let max_health = def.health * bulk * difficulty.enemy_health * threat;
        let shield = max_health * elite.map_or(0.0, |e| e.shield);
        let ground = self.place.ground(pos + Vec3::Y * 0.5, def.radius, 0.5).y;
        let pos = Vec3::new(pos.x, ground + def.hover.unwrap_or(0.0), pos.z);
        let to_player = self.state.player.pos - pos;
        let action = if arrival.rise > 0.0 {
            Action::start(ActionKind::Rise, Phase::Anticipation, ticks(arrival.rise))
        } else {
            Action::NONE
        };
        let side = if self.state.rng.ai.chance(0.5) {
            1.0
        } else {
            -1.0
        };
        let id = self.state.enemies.insert(Enemy {
            kind,
            pos,
            vel: Vec3::ZERO,
            yaw: crate::math::yaw_of(to_player),
            grounded: def.hover.is_none(),
            health: max_health,
            max_health,
            shield,
            max_shield: shield,
            statuses: Statuses::default(),
            action,
            elite: arrival.elite,
            hurt_flash: 0,
            guarding: false,
            aim: pos,
            target: None,
            awake: false,
            damage: def.damage
                * fiercer
                * elite.map_or(1.0, |e| e.damage)
                * (1.0 + 0.35 * (threat - 1.0)),
            charge: Vec3::ZERO,
            struck: false,
            rewards: arrival.rewards,
            // A moment to be seen before the first attack.
            cooldown: ticks(0.45),
            cooldowns: [0; MAX_ATTACKS],
            used_at: [0; MAX_ATTACKS],
            poise: 0,
            retort: 0,
            side,
            age: 0,
            challenge: arrival.challenge,
        })?;
        if arrival.rise > 0.0 {
            self.events.push(SimEvent::SpawnEffect {
                pos,
                kind,
                seconds: arrival.rise,
            });
        }
        self.events.push(SimEvent::EnemySpawned {
            id,
            kind,
            elite: arrival.elite,
            pos,
        });
        Some(id)
    }
    /// Developer command: puts an enemy into the world at once, without the director.
    pub fn place_enemy(&mut self, kind: EnemyKind, pos: Vec3) -> Option<EntityId> {
        let id = self.spawn_enemy(
            kind,
            pos,
            Arrival {
                rewards: true,
                ..Arrival::default()
            },
        )?;
        if let Some(e) = self.state.enemies.get_mut(id) {
            e.awake = true;
        }
        Some(id)
    }
}

/// Shared by archetypes whose attacks leave rot behind.
pub(crate) const ROT_PUDDLE: GroundHazard = GroundHazard {
    kind: FieldKind::RotPuddle,
    radius: 2.0,
    seconds: 4.0,
    damage: 0.35,
    delay: 0.5,
    flavour: Flavour::Poison,
    status: None,
};
