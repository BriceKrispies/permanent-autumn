//! The player: movement feel, skill timing, resources and what is carried.

use glam::Vec3;
use pa_world::Surface;
use serde::{Deserialize, Serialize};

use crate::action::{Action, ActionKind, Phase};
use crate::chain::{ProcChain, Source};
use crate::character::{Cast, CharacterDef, Skill, button_of, charge_power};
use crate::collide::Body;
use crate::effects::EffectCtx;
use crate::events::{DenyReason, SimEvent};
use crate::input::{Buttons, Input};
use crate::items::{self, ItemId, MAX_RULES};
use crate::math::{aim_dir, approach, flat, forward, right, segment_to_upright, ticks};
use crate::rules::{Condition, Trigger};
use crate::sim::Sim;
use crate::stats::{Stat, StatBlock, StatBuilder, StatOp};
use crate::status::{StatusKind, Statuses};
use crate::streak::Streak;
use crate::{DT, TICK_HZ};

pub const PLAYER_RADIUS: f32 = 0.35;
pub const PLAYER_HEIGHT: f32 = 1.8;
pub const EYE_HEIGHT: f32 = 1.65;
pub const GRAVITY: f32 = 26.0;
const WALK_SPEED: f32 = 7.1;
const SPRINT_SPEED: f32 = 10.5;
const GROUND_ACCEL: f32 = 100.0;
const AIR_ACCEL: f32 = 34.0;
const JUMP_HEIGHT: f32 = 1.35;
pub(crate) const PLAYER_STEP: f32 = 0.45;
/// One more than the six ticks of grace, because the first airborne tick already counts one off.
const COYOTE_TICKS: u32 = 7;
const BUFFER_TICKS: u32 = 7;
/// A skill pressed slightly early still comes out.
const SKILL_BUFFER_TICKS: u32 = 9;
/// Acquisitions remembered for effects that copy recent items.
const RECENT_ITEMS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkillSlot {
    pub charges: u32,
    pub max_charges: u32,
    /// Seconds until the next charge; 0 when full.
    pub cooldown: f32,
    /// Full length of that wait, for the display.
    pub cooldown_total: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Buff {
    pub source: Source,
    pub stat: Stat,
    pub op: StatOp,
    pub amount: f32,
    pub ticks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: ItemId,
    pub count: u32,
    /// Ticks until each rule may fire again.
    pub cooldowns: [u32; MAX_RULES],
    /// Times each rule has fired this run.
    pub used: [u32; MAX_RULES],
}

/// How a dash looks and what it does beyond moving.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DashStyle {
    /// Along the ground, as any sprint.
    Run,
    /// Under the ground, out of reach of everything, and out again where it ends.
    Burrow,
    /// Scattered into crows, out of reach of everything, in the air.
    Flock,
    /// A leap: the dash carries an upward speed as well.
    Leap,
    /// Cutting a path through foes as it goes.
    Furrow,
}

/// What a dash does: its speed and length, how it looks, and any upward speed it starts with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DashSpec {
    pub speed: f32,
    pub seconds: f32,
    pub style: DashStyle,
    pub lift: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dash {
    pub velocity: Vec3,
    pub ticks: u32,
    /// Out of reach of everything: burrowing or flocking.
    pub burrow: bool,
    pub style: DashStyle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub sprinting: bool,
    pub health: f32,
    pub shield: f32,
    pub resource: f32,
    pub ammo: u32,
    pub statuses: Statuses,
    pub stats: StatBlock,
    pub action: Action,
    pub secondary: SkillSlot,
    pub abilities: [SkillSlot; 4],
    /// Remaining ticks of the character's transformed state.
    pub empowered: u32,
    pub dash: Option<Dash>,
    pub invulnerable: u32,
    pub hurt_flash: u32,
    pub coins: u32,
    pub items: Vec<ItemStack>,
    pub recent: Vec<ItemId>,
    pub buffs: Vec<Buff>,
    pub last_attack: Option<Skill>,
    /// The charged skill whose button is held, if any.
    pub holding: Option<Skill>,
    /// How far the held draw has got, from 0 to 1. Zero when nothing is held.
    pub charge: f32,
    /// Power of the next release of the current skill: a charged skill's draw, otherwise 1.
    pub shot: f32,
    /// Side of the last melee swing: +1 or -1, alternating with each swing.
    pub swing: i8,
    /// Precise hits in a row, up to a limit set by the character.
    pub tally: u32,
    /// Ticks until the tally lapses without another precise hit.
    pub tally_clock: u32,
    /// The running chain of kills.
    pub streak: Streak,

    pub(crate) buttons: Buttons,
    pub(crate) queued: Option<(Skill, u32)>,
    /// Ticks left on a primary press made during a recovery.
    pub(crate) primary_buffer: u32,
    pub(crate) coyote: u32,
    pub(crate) jump_buffer: u32,
    pub(crate) jumps_used: u32,
    pub(crate) still: u32,
    pub(crate) stride: f32,
    pub(crate) metre: f32,
    pub(crate) ammo_clock: f32,
    pub(crate) regen_clock: u32,
    pub(crate) safe_ticks: u32,
    pub(crate) safe_pos: Vec3,
}

impl Player {
    pub fn new(def: &CharacterDef, pos: Vec3, yaw: f32) -> Player {
        let slot = |s: &crate::character::SkillDef| SkillSlot {
            charges: s.charges,
            max_charges: s.charges,
            cooldown: 0.0,
            cooldown_total: s.cooldown,
        };
        Player {
            pos,
            vel: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            grounded: true,
            sprinting: false,
            health: def.health,
            shield: 0.0,
            resource: def.resource.start,
            ammo: def.weapon.ammo,
            statuses: Statuses::default(),
            stats: def.base_stats(0),
            action: Action::NONE,
            secondary: slot(&def.secondary),
            abilities: std::array::from_fn(|i| slot(&def.abilities[i])),
            empowered: 0,
            dash: None,
            invulnerable: 0,
            hurt_flash: 0,
            coins: 0,
            items: Vec::new(),
            recent: Vec::new(),
            buffs: Vec::new(),
            last_attack: None,
            holding: None,
            charge: 0.0,
            shot: 1.0,
            swing: 1,
            tally: 0,
            tally_clock: 0,
            streak: Streak::default(),
            buttons: Buttons::NONE,
            queued: None,
            primary_buffer: 0,
            coyote: 0,
            jump_buffer: 0,
            jumps_used: 0,
            still: 0,
            stride: 0.0,
            metre: 0.0,
            ammo_clock: 0.0,
            regen_clock: 0,
            safe_ticks: 0,
            safe_pos: pos,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * EYE_HEIGHT
    }

    pub fn aim(&self) -> Vec3 {
        aim_dir(self.yaw, self.pitch)
    }

    pub fn max_health(&self) -> f32 {
        self.stats.get(Stat::MaxHealth)
    }

    pub fn max_ammo(&self) -> u32 {
        self.stats.get(Stat::WeaponAmmo).max(1.0) as u32
    }

    pub fn burrowed(&self) -> bool {
        self.dash.is_some_and(|d| d.burrow)
    }

    pub fn count_of(&self, item: ItemId) -> u32 {
        self.items
            .iter()
            .find(|s| s.id == item)
            .map_or(0, |s| s.count)
    }

    pub(crate) fn remember(&mut self, item: ItemId) {
        if self.recent.len() >= RECENT_ITEMS {
            self.recent.remove(0);
        }
        self.recent.push(item);
    }

    /// Stands the player at a new place with nothing of the old one left over.
    pub(crate) fn arrive(&mut self, pos: Vec3, yaw: f32) {
        self.pos = pos;
        self.vel = Vec3::ZERO;
        self.yaw = yaw;
        self.grounded = false;
        self.dash = None;
        self.queued = None;
        self.holding = None;
        self.charge = 0.0;
        self.action = Action::NONE;
        self.safe_pos = pos;
        self.safe_ticks = 0;
    }

    /// Rules that act a number of times per region may do so again.
    pub(crate) fn renew_uses(&mut self) {
        for stack in &mut self.items {
            for (used, rule) in stack.used.iter_mut().zip(items::def(stack.id).rules) {
                if rule.renewed {
                    *used = 0;
                }
            }
        }
    }

    /// The same buff from the same source refreshes instead of adding up.
    pub(crate) fn add_buff(&mut self, buff: Buff) {
        let same =
            |b: &&mut Buff| b.source == buff.source && b.stat == buff.stat && b.op == buff.op;
        match self.buffs.iter_mut().find(same) {
            Some(b) => {
                *b = Buff {
                    ticks: b.ticks.max(buff.ticks),
                    ..buff
                }
            }
            None => self.buffs.push(buff),
        }
    }

    /// Conditions about the player alone; the rest need an event and never hold here.
    pub(crate) fn holds(&self, c: Condition) -> bool {
        let health = self.health / self.max_health();
        match c {
            Condition::Always => true,
            Condition::Moving => flat(self.vel).length() > 1.0,
            Condition::StationaryFor(s) => self.still as f32 >= s * TICK_HZ as f32,
            Condition::Airborne => !self.grounded,
            Condition::Sprinting => self.sprinting,
            Condition::HealthBelow(f) => health < f,
            Condition::HealthAbove(f) => health > f,
            Condition::Shielded => self.shield > 0.0,
            Condition::WasCritical
            | Condition::Overflowing
            | Condition::FromPrimary
            | Condition::FromSkill
            | Condition::TargetHas(_)
            | Condition::TargetAfflicted
            | Condition::TargetElite
            | Condition::TargetBoss
            | Condition::FromItem
            | Condition::FromAlly => false,
        }
    }

    pub(crate) fn refresh_stats(&mut self, def: &CharacterDef, stage: u32) {
        let mut b = StatBuilder::new(def.base_stats(stage));
        for stack in &self.items {
            for m in items::def(stack.id).stats {
                if self.holds(m.when) {
                    b.apply(m.stat, m.op, m.amount.at(stack.count));
                }
            }
        }
        self.streak.apply(&mut b);
        for buff in &self.buffs {
            b.apply(buff.stat, buff.op, buff.amount);
        }
        let before = self.max_health();
        self.stats = b.finish();
        let after = self.max_health();
        // Gaining maximum health also grants it; losing it only trims what no longer fits.
        self.health = (self.health + (after - before).max(0.0)).min(after);
        self.resource = self.resource.min(self.stats.get(Stat::ResourceMax));
        let extra = self.stats.get(Stat::AbilityCharges) as u32;
        for (slot, skill) in self.abilities.iter_mut().zip(&def.abilities) {
            let max = skill.charges + extra;
            slot.charges = (slot.charges + max.saturating_sub(slot.max_charges)).min(max);
            slot.max_charges = max;
        }
    }

    fn slot_mut(&mut self, skill: Skill) -> Option<&mut SkillSlot> {
        match skill {
            Skill::Primary => None,
            Skill::Secondary => Some(&mut self.secondary),
            Skill::Ability(i) => self.abilities.get_mut(i as usize),
        }
    }
}

impl Sim {
    pub(crate) fn step_player(&mut self, input: &Input) {
        let def = self.character();
        let stage = self.state.stage;
        let p = &mut self.state.player;
        p.yaw = input.yaw;
        p.pitch = input.pitch.clamp(-1.55, 1.55);
        p.invulnerable = p.invulnerable.saturating_sub(1);
        p.hurt_flash = p.hurt_flash.saturating_sub(1);
        p.empowered = p.empowered.saturating_sub(1);
        p.buffs.retain_mut(|b| {
            b.ticks = b.ticks.saturating_sub(1);
            b.ticks > 0
        });
        p.refresh_stats(def, stage);
        self.step_player_statuses();
        if !self.state.player_alive() {
            return;
        }
        let previous = self.state.player.buttons;
        let pressed = input.buttons.pressed_since(previous);
        let released = input.buttons.released_since(previous);
        self.state.player.buttons = input.buttons;
        self.step_locomotion(input, pressed);
        self.step_recovery();
        self.step_skills(input, pressed, released);
        def.kit.tick(self);
        self.step_rules();
    }

    fn step_locomotion(&mut self, input: &Input, pressed: Buttons) {
        let p = &mut self.state.player;
        let slow = p.statuses.speed_factor()
            * if p.statuses.has(StatusKind::Fear) {
                0.7
            } else {
                1.0
            };
        let axis = input.move_axis.clamp_length_max(1.0);
        let wish = right(p.yaw) * axis.x + forward(p.yaw) * axis.y;
        let moving = axis.length() > 0.1;
        let shooting = matches!(
            p.action.kind,
            ActionKind::Skill(Skill::Primary | Skill::Secondary)
        );
        p.sprinting = moving
            && input.buttons.has(Buttons::SPRINT)
            && axis.y > -0.1
            && !shooting
            && slow > 0.0;
        let top = if p.sprinting {
            SPRINT_SPEED
        } else {
            WALK_SPEED
        };
        let target = wish * top * p.stats.get(Stat::MoveSpeed) * slow;
        let dash_ends = match &mut p.dash {
            Some(d) => {
                // Upward speed carries a dash off the ground; downward speed only acts in the air.
                let lift = if p.grounded && d.velocity.y <= 0.0 {
                    0.0
                } else {
                    d.velocity.y
                };
                p.vel = Vec3::new(d.velocity.x, lift, d.velocity.z);
                d.ticks -= 1;
                d.ticks == 0
            }
            None => {
                let accel = if p.grounded { GROUND_ACCEL } else { AIR_ACCEL };
                // Letting go of the keys in the air keeps momentum.
                if p.grounded || moving {
                    let run = approach(flat(p.vel), target, accel * DT);
                    p.vel.x = run.x;
                    p.vel.z = run.z;
                }
                if !p.grounded {
                    p.vel.y -= GRAVITY * DT;
                }
                false
            }
        };

        p.coyote = if p.grounded {
            COYOTE_TICKS
        } else {
            p.coyote.saturating_sub(1)
        };
        p.jump_buffer = if pressed.has(Buttons::JUMP) {
            BUFFER_TICKS
        } else {
            p.jump_buffer.saturating_sub(1)
        };
        let extra = p.stats.get(Stat::ExtraJumps) as u32;
        let from_ground = p.coyote > 0;
        if p.jump_buffer > 0
            && p.dash.is_none()
            && slow > 0.0
            && (from_ground || p.jumps_used < extra)
        {
            if !from_ground {
                p.jumps_used += 1;
            }
            let height = JUMP_HEIGHT * p.stats.get(Stat::JumpHeight);
            // The first tick rises before gravity acts; taking half a tick off makes the apex the stated height.
            p.vel.y = (2.0 * GRAVITY * height).sqrt() - GRAVITY * DT * 0.5;
            (p.jump_buffer, p.coyote, p.grounded) = (0, 0, false);
            let pos = p.pos;
            self.events.push(SimEvent::Jumped {
                pos,
                midair: !from_ground,
            });
            self.fire(Trigger::Jump, player_ctx(self, 0.0));
        }

        let p = &mut self.state.player;
        let before = p.pos;
        let mut body = Body {
            pos: p.pos,
            vel: p.vel,
            radius: PLAYER_RADIUS,
            height: PLAYER_HEIGHT,
            step: PLAYER_STEP,
            grounded: p.grounded,
        };
        let report = self.place.move_body(&mut body);
        (p.pos, p.vel, p.grounded) = (body.pos, body.vel, body.grounded);
        self.confine_to_arena(before);
        self.after_move(before, report.landed);
        if dash_ends {
            self.state.player.dash = None;
            let p = &mut self.state.player;
            p.vel = flat(p.vel).clamp_length_max(SPRINT_SPEED) + Vec3::Y * p.vel.y.min(0.0);
            self.character().kit.dash_ended(self);
        }
    }

    fn after_move(&mut self, before: Vec3, landed: Option<f32>) {
        let p = &mut self.state.player;
        let (pos, grounded, sprinting) = (p.pos, p.grounded, p.sprinting);
        let walked = flat(pos - before).length();
        self.state.stats.distance += walked as f64;
        p.still = if walked > 0.5 * DT {
            0
        } else {
            p.still.saturating_add(1)
        };
        let built = pos.y > self.place.level.ground.height(pos.x, pos.z) + 0.05;
        let surface: Surface = self.place.surface(pos, built);
        if grounded {
            p.jumps_used = 0;
            p.stride += walked;
            p.metre += walked;
            p.safe_ticks += 1;
            if p.safe_ticks >= 30 {
                p.safe_ticks = 0;
                p.safe_pos = pos;
            }
        } else {
            p.safe_ticks = 0;
        }
        let stride = if sprinting { 2.7 } else { 2.0 };
        let step = p.stride >= stride;
        if step {
            p.stride -= stride;
        }
        let metre = p.metre >= 1.0;
        if metre {
            p.metre -= 1.0;
        }
        if let Some(speed) = landed.filter(|s| *s > 1.0) {
            self.events.push(SimEvent::Landed {
                pos,
                speed,
                surface,
            });
            self.fire(Trigger::Landed, player_ctx(self, speed));
        }
        if step {
            let wet = self.place.in_water(pos);
            self.events.push(SimEvent::Footstep {
                pos,
                surface,
                wet,
                sprinting,
            });
        }
        if metre {
            self.fire(Trigger::Moved, player_ctx(self, 1.0));
        }
        if pos.y < self.place.level.kill_height {
            self.recover_fall();
        }
    }

    /// Falling out of the world costs a tenth of maximum health but never the run.
    fn recover_fall(&mut self) {
        let p = &mut self.state.player;
        p.pos = p.safe_pos;
        p.vel = Vec3::ZERO;
        p.dash = None;
        p.health = (p.health - p.max_health() * 0.1).max(1.0);
        p.invulnerable = ticks(1.0);
        let pos = p.pos;
        self.events.push(SimEvent::Recovered { pos });
    }

    fn step_recovery(&mut self) {
        let def = self.character();
        let p = &mut self.state.player;
        p.shield *= 1.0 - 0.04 * DT;
        if p.shield < 0.5 {
            p.shield = 0.0;
        }
        let max = p.max_ammo();
        p.ammo = p.ammo.min(max);
        if p.ammo < max {
            p.ammo_clock -= DT * p.stats.get(Stat::AttackSpeed);
            if p.ammo_clock <= 0.0 {
                p.ammo_clock += def.weapon.regen;
                p.ammo += 1;
                self.events
                    .push(SimEvent::AmmoChanged { ammo: p.ammo, max });
            }
        }
        p.regen_clock += 1;
        let pulse = p.regen_clock >= 30;
        if pulse {
            p.regen_clock = 0;
        }
        let rate = p.stats.get(Stat::ResourceRegen);
        p.resource =
            (p.resource + def.resource.regen * rate * DT).min(p.stats.get(Stat::ResourceMax));
        let regen = p.stats.get(Stat::Regen) * 0.5;
        if pulse {
            self.heal_player(regen, Source::Passive, ProcChain::root(1.0));
        }
        let rate = self.state.player.stats.get(Stat::CooldownRate);
        for skill in [
            Skill::Secondary,
            Skill::Ability(0),
            Skill::Ability(1),
            Skill::Ability(2),
            Skill::Ability(3),
        ] {
            self.advance_cooldown(skill, DT * rate, ProcChain::root(1.0));
        }
    }

    /// Runs a skill's cooldown forward; time beyond one charge counts toward the next.
    pub(crate) fn advance_cooldown(&mut self, skill: Skill, mut seconds: f32, chain: ProcChain) {
        let total = self.character().skill(skill).cooldown;
        let Some(slot) = self.state.player.slot_mut(skill) else {
            return;
        };
        let mut ready = false;
        while slot.charges < slot.max_charges {
            if slot.cooldown > seconds {
                slot.cooldown -= seconds;
                break;
            }
            seconds -= slot.cooldown;
            slot.charges += 1;
            ready = true;
            slot.cooldown = if slot.charges < slot.max_charges {
                total
            } else {
                0.0
            };
        }
        if ready && let Skill::Ability(i) = skill {
            self.events.push(SimEvent::AbilityReady { slot: i });
            let ctx = EffectCtx {
                pos: self.state.player.pos + Vec3::Y,
                ..EffectCtx::new(Source::Passive, chain)
            };
            self.fire(Trigger::AbilityReady, ctx);
        }
    }

    fn step_skills(&mut self, input: &Input, pressed: Buttons, released: Buttons) {
        self.advance_action();
        self.step_charges(pressed, released);
        for (i, b) in Buttons::ABILITIES.into_iter().enumerate() {
            let skill = Skill::Ability(i as u8);
            if pressed.has(b) && !self.is_charged(skill) {
                self.state.player.queued = Some((skill, SKILL_BUFFER_TICKS));
            }
        }
        if pressed.has(Buttons::SECONDARY) && !self.is_charged(Skill::Secondary) {
            self.state.player.queued = Some((Skill::Secondary, SKILL_BUFFER_TICKS));
        }
        if let Some((skill, left)) = self.state.player.queued {
            let done = self.try_skill(skill, left == SKILL_BUFFER_TICKS);
            self.state.player.queued = (!done && left > 1).then_some((skill, left - 1));
        }
        let p = &mut self.state.player;
        p.primary_buffer = if pressed.has(Buttons::PRIMARY) {
            SKILL_BUFFER_TICKS
        } else {
            p.primary_buffer.saturating_sub(1)
        };
        let wants = input.buttons.has(Buttons::PRIMARY) || p.primary_buffer > 0;
        if wants && !self.is_charged(Skill::Primary) && self.try_skill(Skill::Primary, false) {
            self.state.player.primary_buffer = 0;
        }
    }

    fn is_charged(&self, skill: Skill) -> bool {
        self.character().skill(skill).charge > 0.0
    }

    /// A charged skill draws while its button is held and is let go when the button comes up. The shot it releases
    /// is queued like any other skill's press, so a release during a recovery is not lost at once.
    fn step_charges(&mut self, pressed: Buttons, released: Buttons) {
        match self.state.player.holding {
            None => {
                let started = [
                    Skill::Primary,
                    Skill::Secondary,
                    Skill::Ability(0),
                    Skill::Ability(1),
                    Skill::Ability(2),
                    Skill::Ability(3),
                ]
                .into_iter()
                .find(|s| self.is_charged(*s) && pressed.has(button_of(*s)));
                if let Some(skill) = started {
                    let p = &mut self.state.player;
                    p.holding = Some(skill);
                    p.charge = 0.0;
                    self.events.push(SimEvent::ChargeStarted { skill });
                }
            }
            Some(skill) => {
                if released.has(button_of(skill)) {
                    let p = &mut self.state.player;
                    let fraction = p.charge;
                    p.holding = None;
                    p.charge = 0.0;
                    p.shot = charge_power(fraction);
                    self.events
                        .push(SimEvent::ChargeReleased { skill, fraction });
                    self.state.player.queued = Some((skill, SKILL_BUFFER_TICKS));
                } else {
                    let full = self.character().skill(skill).charge;
                    let p = &mut self.state.player;
                    p.charge = (p.charge + DT / full).min(1.0);
                }
            }
        }
    }

    /// Starts a skill if nothing prevents it. Returns false when it is worth trying again next tick.
    fn try_skill(&mut self, skill: Skill, report: bool) -> bool {
        let def = self.character().skill(skill);
        let p = &mut self.state.player;
        if p.dash.is_some() || p.statuses.frozen() {
            return false;
        }
        let busy = match (p.action.kind, skill) {
            // Abilities and Germinate cut basic attacks short; only another ability's wind-up holds them.
            (ActionKind::Skill(Skill::Ability(_)), _) => {
                p.action.phase != Phase::Recovery || skill == Skill::Primary
            }
            (ActionKind::Skill(_), Skill::Ability(_)) => false,
            (ActionKind::Skill(Skill::Primary), Skill::Secondary) => false,
            (ActionKind::Skill(_), _) => true,
            _ => false,
        };
        if busy || p.ammo < def.ammo {
            return false;
        }
        let deny = if p.slot_mut(skill).is_some_and(|s| s.charges == 0) {
            Some(DenyReason::Cooldown)
        } else if p.resource < def.cost {
            Some(DenyReason::Resource)
        } else {
            None
        };
        if let Some(reason) = deny {
            if report {
                self.events.push(SimEvent::SkillDenied { skill, reason });
            }
            return false;
        }
        if let Some(slot) = p.slot_mut(skill) {
            slot.charges -= 1;
            if slot.cooldown <= 0.0 {
                slot.cooldown = def.cooldown;
            }
        }
        p.shot = if def.charge > 0.0 { p.shot } else { 1.0 };
        if def.ammo > 0 {
            p.ammo -= def.ammo;
            p.ammo_clock = self.state.config.character.def().weapon.regen_delay;
            let (ammo, max) = (p.ammo, p.max_ammo());
            self.events.push(SimEvent::AmmoChanged { ammo, max });
        }
        let windup = self.skill_ticks(skill, def.anticipation);
        self.state.player.action =
            Action::start(ActionKind::Skill(skill), Phase::Anticipation, windup);
        self.events.push(SimEvent::SkillStarted { skill });
        self.spend_resource(def.cost);
        if self.state.player.action.duration == 0 {
            self.release_current(skill);
        }
        true
    }

    /// Phase length in ticks; attack speed shortens basic attacks only.
    fn skill_ticks(&self, skill: Skill, seconds: f32) -> u32 {
        if seconds == 0.0 {
            return 0;
        }
        match skill {
            Skill::Ability(_) => ticks(seconds),
            _ => ticks(seconds / self.state.player.stats.get(Stat::AttackSpeed).max(0.1)),
        }
    }

    fn advance_action(&mut self) {
        let ActionKind::Skill(skill) = self.state.player.action.kind else {
            return;
        };
        let def = self.character().skill(skill);
        self.state.player.action.ticks += 1;
        let a = self.state.player.action;
        if a.ticks < a.duration {
            return;
        }
        match a.phase {
            Phase::Anticipation => self.release_current(skill),
            Phase::Release => {
                let n = self.skill_ticks(skill, def.recovery);
                self.state.player.action.enter(Phase::Recovery, n);
            }
            Phase::Recovery => self.state.player.action = Action::NONE,
        }
    }

    fn release_current(&mut self, skill: Skill) {
        let n = self.skill_ticks(skill, self.character().skill(skill).release);
        self.state.player.action.enter(Phase::Release, n);
        let cast = Cast {
            skill,
            power: self.state.player.shot,
            source: Source::Skill(skill),
            chain: ProcChain::root(1.0),
            echo: false,
        };
        self.release_skill(&cast);
        let mut ctx = player_ctx(self, 0.0);
        ctx.source = cast.source;
        match skill {
            Skill::Primary | Skill::Secondary => {
                if skill == Skill::Primary {
                    self.state.player.last_attack = Some(skill);
                }
                self.fire(Trigger::Attack, ctx);
            }
            Skill::Ability(_) => self.fire(Trigger::AbilityUsed, ctx),
        }
    }

    pub(crate) fn release_skill(&mut self, cast: &Cast) {
        let p = &self.state.player;
        self.events.push(SimEvent::SkillReleased {
            skill: cast.skill,
            origin: p.eye(),
            dir: p.aim(),
            echo: cast.echo,
        });
        self.character().kit.release(self, cast);
    }

    /// Launches the player along the movement keys, or along the aim without any.
    pub(crate) fn begin_dash(&mut self, speed: f32, seconds: f32, burrow: bool) {
        let (style, lift) = if burrow {
            // Burrowing from the air dives for the ground first.
            (DashStyle::Burrow, -40.0)
        } else {
            (DashStyle::Run, 0.0)
        };
        self.begin_dash_as(DashSpec {
            speed,
            seconds,
            style,
            lift,
        });
    }

    /// Starts a dash and returns its direction.
    pub(crate) fn begin_dash_as(&mut self, spec: DashSpec) -> Vec3 {
        let p = &mut self.state.player;
        // Velocity shows the direction asked for within a tick or two of the keys, which is close enough to feel exact.
        let dir = if flat(p.vel).length() > 1.0 {
            flat(p.vel).normalize()
        } else {
            forward(p.yaw)
        };
        let burrow = matches!(spec.style, DashStyle::Burrow | DashStyle::Flock);
        p.dash = Some(Dash {
            velocity: dir * spec.speed + Vec3::Y * spec.lift,
            ticks: ticks(spec.seconds),
            burrow,
            style: spec.style,
        });
        if burrow {
            p.invulnerable = p.invulnerable.max(ticks(spec.seconds + 0.1));
        }
        let from = p.pos;
        self.events.push(SimEvent::Dashed {
            from,
            dir,
            style: spec.style,
        });
        let mut ctx = player_ctx(self, spec.speed * spec.seconds);
        ctx.dir = dir;
        self.fire(Trigger::Dash, ctx);
        dir
    }

    pub(crate) fn spend_resource(&mut self, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let p = &mut self.state.player;
        p.resource = (p.resource - amount).max(0.0);
        self.fire(Trigger::ResourceSpent, player_ctx(self, amount));
    }

    pub(crate) fn gain_resource(&mut self, amount: f32, chain: ProcChain) {
        let p = &mut self.state.player;
        let max = p.stats.get(Stat::ResourceMax);
        let gained = amount.min(max - p.resource).max(0.0);
        p.resource += gained;
        let ctx = EffectCtx {
            chain,
            excess: amount - gained,
            ..player_ctx(self, gained)
        };
        self.fire(Trigger::ResourceGained, ctx);
    }

    /// Ground under the first enemy or solid thing along the aim, or under the furthest point in range.
    pub(crate) fn aim_point(&self, range: f32) -> Vec3 {
        let p = &self.state.player;
        let (eye, aim) = (p.eye(), p.aim());
        let mut reach = range;
        let mut end = eye + aim * range;
        if let Some(hit) = self.place.raycast(eye, aim, range) {
            reach = hit.distance;
            end = hit.point + hit.normal * 0.2;
        }
        for (_, e) in self.state.enemies.iter() {
            let (d2, s) = segment_to_upright(eye, aim * reach, e.pos, e.def().height);
            // A little generous: near misses of a moving target should still land at its feet.
            let radius = e.def().radius + 0.3;
            if e.health > 0.0 && d2 < radius * radius && s > 0.0 {
                reach *= s;
                end = e.pos + Vec3::Y * 0.2;
            }
        }
        Vec3::new(end.x, self.place.ground(end, 0.2, 0.5).y, end.z)
    }
}

/// Context for events about the player: at chest height, along the horizontal facing.
fn player_ctx(sim: &Sim, amount: f32) -> EffectCtx {
    let p = &sim.state.player;
    EffectCtx {
        pos: p.pos + Vec3::Y,
        dir: forward(p.yaw),
        amount,
        ..EffectCtx::new(Source::Passive, ProcChain::root(1.0))
    }
}
