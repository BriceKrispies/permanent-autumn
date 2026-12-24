//! Playable characters: a definition full of numbers plus a `Kit` that turns skill releases into shared primitives.

mod huntsman;
mod melee;
mod reaper;
mod scarecrow;
mod witch;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::chain::{ProcChain, Source};
use crate::events::SimEvent;
use crate::ids::EntityId;
use crate::input::Buttons;
use crate::sim::Sim;
use crate::state::RunStats;
use crate::stats::{Stat, StatBlock};

pub(crate) use melee::{in_cone, in_corridor};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharacterId {
    OrchardWitch,
    Reaper,
    Huntsman,
    Scarecrow,
}

impl CharacterId {
    pub const ALL: [CharacterId; 4] = [
        CharacterId::OrchardWitch,
        CharacterId::Reaper,
        CharacterId::Huntsman,
        CharacterId::Scarecrow,
    ];

    pub fn def(self) -> &'static CharacterDef {
        match self {
            CharacterId::OrchardWitch => &witch::DEF,
            CharacterId::Reaper => &reaper::DEF,
            CharacterId::Huntsman => &huntsman::DEF,
            CharacterId::Scarecrow => &scarecrow::DEF,
        }
    }

    /// Whether the run that produced `stats` has earned this character.
    pub fn unlocked_by(self, stats: &RunStats) -> bool {
        self.def().unlock_when.met_by(stats)
    }
}

/// A button's worth of action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skill {
    Primary,
    Secondary,
    /// Q, E, Shift and R in order.
    Ability(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct SkillDef {
    pub name: &'static str,
    /// What happens on the press, in one plain sentence of at most 14 words.
    pub sentence: &'static str,
    /// The figures behind the sentence.
    pub numbers: &'static str,
    /// Seconds before the effect, of the effect, and before the next basic attack.
    pub anticipation: f32,
    pub release: f32,
    pub recovery: f32,
    pub cooldown: f32,
    pub charges: u32,
    /// Resource spent.
    pub cost: f32,
    /// Weapon ammunition spent.
    pub ammo: u32,
    /// Seconds the button is held to draw fully; 0 for a skill that fires on the press.
    pub charge: f32,
}

/// What a character does without a press.
#[derive(Clone, Copy, Debug)]
pub struct PassiveDef {
    pub name: &'static str,
    pub sentence: &'static str,
    pub numbers: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct ResourceDef {
    pub name: &'static str,
    pub max: f32,
    pub start: f32,
    /// Per second.
    pub regen: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponDef {
    pub name: &'static str,
    pub ammo: u32,
    /// Seconds after a shot before ammunition returns, and seconds per unit from then on.
    pub regen_delay: f32,
    pub regen: f32,
}

/// When a character is available: evaluated from the statistics of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unlock {
    Always,
    /// Enemies defeated in one run.
    Kills(u32),
    /// Elite enemies defeated in one run.
    Elites(u32),
    /// Region bosses defeated in one run.
    Bosses(u32),
}

impl Unlock {
    pub fn met_by(self, stats: &RunStats) -> bool {
        match self {
            Unlock::Always => true,
            Unlock::Kills(n) => stats.kills >= n,
            Unlock::Elites(n) => stats.elites >= n,
            Unlock::Bosses(n) => stats.bosses >= n,
        }
    }
}

pub struct CharacterDef {
    pub id: CharacterId,
    pub name: &'static str,
    pub description: &'static str,
    pub passive: PassiveDef,
    pub health: f32,
    pub damage: f32,
    pub armour: f32,
    pub health_regen: f32,
    /// Multiplier on walking and sprinting speed.
    pub move_speed: f32,
    /// Multiplier on the height of a jump.
    pub jump_height: f32,
    /// Jumps in the air before landing.
    pub extra_jumps: u32,
    pub resource: ResourceDef,
    pub weapon: WeaponDef,
    pub primary: SkillDef,
    pub secondary: SkillDef,
    pub abilities: [SkillDef; 4],
    /// What it takes to play this character, as shown to the player.
    pub unlock: &'static str,
    pub unlock_when: Unlock,
    pub kit: &'static dyn Kit,
}

/// One release of a skill, by the player or repeated by an item.
#[derive(Clone, Copy, Debug)]
pub struct Cast {
    pub skill: Skill,
    /// Share of the skill's normal damage.
    pub power: f32,
    pub source: Source,
    pub chain: ProcChain,
    /// Repeated by an effect: costs nothing and does not count as an attack of the player's.
    pub echo: bool,
}

/// What makes a character play differently. Everything but `release` is optional.
pub trait Kit: Sync {
    fn release(&self, sim: &mut Sim, cast: &Cast);
    fn tick(&self, _sim: &mut Sim) {}
    fn dash_ended(&self, _sim: &mut Sim) {}
    fn enemy_killed(&self, _sim: &mut Sim, _pos: Vec3) {}
    /// A player's shot struck the upper body of an enemy.
    fn precise_hit(&self, _sim: &mut Sim, _target: EntityId) {}
}

impl Skill {
    pub const ALL: [Skill; 6] = [
        Skill::Primary,
        Skill::Secondary,
        Skill::Ability(0),
        Skill::Ability(1),
        Skill::Ability(2),
        Skill::Ability(3),
    ];
}

impl CharacterDef {
    pub fn skill(&self, skill: Skill) -> &SkillDef {
        match skill {
            Skill::Primary => &self.primary,
            Skill::Secondary => &self.secondary,
            Skill::Ability(i) => &self.abilities[i as usize],
        }
    }

    /// Stats before items. Each region adds a fixed amount so that skill and build carry a run.
    pub fn base_stats(&self, stage: u32) -> StatBlock {
        let mut s = StatBlock::baseline();
        s.set(Stat::MaxHealth, self.health + 18.0 * stage as f32);
        s.set(Stat::Damage, self.damage + 3.0 * stage as f32);
        s.set(Stat::Armour, self.armour);
        s.set(Stat::Regen, self.health_regen);
        s.set(Stat::MoveSpeed, self.move_speed);
        s.set(Stat::JumpHeight, self.jump_height);
        s.set(Stat::ExtraJumps, self.extra_jumps as f32);
        s.set(Stat::ResourceMax, self.resource.max);
        s.set(Stat::WeaponAmmo, self.weapon.ammo as f32);
        s
    }
}

/// The button that fires a skill.
pub(crate) fn button_of(skill: Skill) -> Buttons {
    match skill {
        Skill::Primary => Buttons::PRIMARY,
        Skill::Secondary => Buttons::SECONDARY,
        Skill::Ability(i) => Buttons::ABILITIES[i as usize],
    }
}

/// Power of a shot released after the draw reached `fraction` of full: a tap is weaker, a full draw is full power.
pub(crate) fn charge_power(fraction: f32) -> f32 {
    0.4 + 0.6 * fraction.clamp(0.0, 1.0)
}

/// Starts the transformed state of a skill that has one, and reports it.
pub(crate) fn transform(sim: &mut Sim, skill: Skill, seconds: f32) {
    sim.state.player.empowered = crate::math::ticks(seconds);
    sim.events.push(SimEvent::Transformed { skill, seconds });
}

/// The ground under a point, as a place to stand something.
pub(crate) fn ground_at(sim: &Sim, at: Vec3) -> Vec3 {
    let y = sim.place.ground(at, 0.3, 0.5).y;
    Vec3::new(at.x, y, at.z)
}
