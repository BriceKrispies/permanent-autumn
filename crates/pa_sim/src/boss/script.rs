//! How a boss fight runs: the entrance, phases with an announced beginning, sequences of moves with openings in
//! between, the weak point, the stagger meter and the boss's end. The bosses' files hold the data.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::arena::Arena;
use super::{BossFight, BossPhase};
use crate::DT;
use crate::action::{Action, ActionKind, Phase};
use crate::chain::{ProcChain, Source};
use crate::effects::EffectCtx;
use crate::enemy::{Enemy, Pattern};
use crate::events::{Flavour, Side, SimEvent};
use crate::ids::EntityId;
use crate::math::{flat, flat_distance, forward, ticks, yaw_of};
use crate::nav::line_walkable;
use crate::sim::Sim;
use crate::status::StatusKind;

/// One step of a combo.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    /// An attack, by its index in the attacks of the body.
    Do(u8),
    /// Seconds of holding back while it keeps moving.
    Rest(f32),
    /// Seconds for which it stands spent with its weak point open.
    Open(f32),
}

/// Moves that belong together. Between two combos the boss makes one move of its own choice.
#[derive(Clone, Copy, Debug)]
pub struct Combo {
    pub steps: &'static [Step],
    pub weight: f32,
}

/// How the boss comes in. Distances are shares of the arena's radius from its centre.
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    pub from: f32,
    pub to: f32,
    /// Metres above its place from which it comes down.
    pub drop: f32,
    /// What the player is told meanwhile.
    pub hint: &'static str,
}

pub struct WeakPoint {
    pub name: &'static str,
    /// Share of the body's height at which it lies.
    pub height: f32,
    /// What the player is told while it is open.
    pub hint: &'static str,
}

/// Damage taken while the weak point is open.
pub const EXPOSED: f32 = 1.5;
/// Seconds for which a full stagger meter throws the boss down.
pub const BROKEN: f32 = 4.5;
/// Share of full health that has to be dealt quickly to fill the meter the first time.
const STAGGER_SHARE: f32 = 0.13;
/// Growth of that share with each time it was filled.
const STAGGER_GROWTH: f32 = 0.2;
/// Seconds without harm before the meter runs down, and how fast it then does per second.
const STAGGER_HOLD: f32 = 2.5;
const STAGGER_DECAY: f32 = 0.1;
/// Seconds it tries to get into range for the next move of a combo.
const PATIENCE: f32 = 2.5;
/// Seconds between two moves of a combo, on top of the recovery.
const BREATH: f32 = 0.2;
/// Nobody else is called up while this many are there.
const COMPANY: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Script {
    /// Ticks since the entrance ended.
    pub age: u32,
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    combo: Option<u8>,
    step: u8,
    last: Option<u8>,
    /// The next move is of its own choice.
    free: bool,
    rest: u32,
    patience: u32,
    /// How full the stagger meter is, from 0 to 1.
    pub stagger: f32,
    calm: u32,
    /// Times the meter was filled.
    pub breaks: u8,
    /// Thrown down by the meter rather than spent after a move.
    pub broken: bool,
    /// The player has not been harmed since the fight began.
    pub unhurt: bool,
    /// How far the cold or the dark has got to the player outside every refuge, from 0 to 1.
    pub exposure: f32,
    /// Ticks since the phase began, which the arena goes by.
    pub clock: u32,
    /// Direction and side of what rolls through the arena next.
    pub lane: Option<super::arena::Lanes>,
    /// Ticks left of its end.
    pub dying: u32,
    last_blow: (Source, Flavour),
}

impl Script {
    pub(super) fn new(from: Vec3, to: Vec3) -> Script {
        Script {
            age: 0,
            from,
            to,
            combo: None,
            step: 0,
            last: None,
            free: false,
            rest: 0,
            patience: 0,
            stagger: 0.0,
            calm: 0,
            breaks: 0,
            broken: false,
            unhurt: true,
            exposure: 0.0,
            clock: 0,
            lane: None,
            dying: 0,
            last_blow: (Source::World, Flavour::Physical),
        }
    }

    fn next_step(&mut self, len: usize) {
        self.step += 1;
        if self.step as usize >= len {
            self.last = self.combo.take();
            self.step = 0;
            self.free = true;
        }
        self.patience = ticks(PATIENCE);
    }
}

/// What the script asks of a boss that could act now.
pub(crate) enum Scripted {
    /// Any move open to it.
    Free,
    Hold,
    Move(u8),
}

impl BossFight {
    pub fn stage(&self) -> &'static BossPhase {
        &self.boss.def().phases[self.phase as usize]
    }

    /// Whether its weak point lies open.
    pub fn open(&self, e: &Enemy) -> bool {
        e.action.kind == ActionKind::Stagger && self.script.dying == 0
    }

    /// Health at which the next phase begins, as a share. No single blow takes it further.
    fn floor(&self) -> Option<f32> {
        let next = self.boss.def().phases.get(self.phase as usize + 1)?;
        Some(next.from_health)
    }

    /// Whether the time in which a second gift is earned is not over yet.
    pub fn swift(&self) -> bool {
        self.script.age <= ticks(self.boss.def().par)
    }
}

impl Sim {
    /// A place that far from the middle of the arena, best where the player looks and never on top of them, with
    /// open ground up to `to`.
    pub(super) fn entrance_way(&self, radius: f32, way: &Entrance, center: Vec3) -> (Vec3, Vec3) {
        let me = &self.state.player;
        let nav = &self.place.level.nav;
        for i in 0..16 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let yaw = me.yaw + side * ((i + 1) / 2) as f32 * std::f32::consts::TAU / 16.0;
            let [from, to] = [way.from, way.to].map(|d| center + forward(yaw) * radius * d);
            if flat_distance(to, me.pos) > 7.0
                && flat_distance(from, me.pos) > 7.0
                && line_walkable(nav, from, to)
                && line_walkable(nav, center, to)
            {
                return (from, to);
            }
        }
        (center, center)
    }

    pub(crate) fn script(&mut self, id: EntityId) -> Option<&mut Script> {
        let fight = self.state.boss.as_mut().filter(|b| b.enemy == id)?;
        Some(&mut fight.script)
    }

    /// Runs everything about a boss that does not depend on what it is doing. Returns whether that takes up its
    /// whole tick.
    pub(crate) fn direct_boss(&mut self, id: EntityId) -> bool {
        let Some(mut fight) = self.state.boss.filter(|b| b.enemy == id) else {
            return false;
        };
        let Some(e) = self.state.enemies.get(id).copied() else {
            return false;
        };
        if e.health <= 0.0 {
            return false;
        }
        if fight.script.dying > 0 {
            self.unravel(id, &e);
            return true;
        }
        let entering = e.action.kind == ActionKind::Rise;
        let s = &mut fight.script;
        s.clock += 1;
        if entering {
            self.state.boss = Some(fight);
            self.step_arena(&e, true);
            self.come_in(id, &fight, &e);
            return true;
        }
        s.age += 1;
        s.calm += 1;
        if s.calm > ticks(STAGGER_HOLD) {
            s.stagger = (s.stagger - STAGGER_DECAY * DT).max(0.0);
        }
        if e.action.kind != ActionKind::Stagger {
            s.broken = false;
        }
        self.state.boss = Some(fight);
        self.step_arena(&e, false);
        // The strike itself is always carried through.
        let busy = e.action.kind == ActionKind::Transform
            || (e.action.is_attacking() && e.action.phase == Phase::Release);
        if busy {
            return false;
        }
        if fight
            .floor()
            .is_some_and(|f| e.health <= e.max_health * f + 0.5)
        {
            self.next_phase(id);
            return true;
        }
        if fight.script.stagger >= 1.0 && e.action.kind != ActionKind::Stagger {
            if let Some(s) = self.script(id) {
                s.stagger = 0.0;
                s.breaks = s.breaks.saturating_add(1);
                s.broken = true;
            }
            self.open_boss(id, BROKEN);
            self.events
                .push(SimEvent::EnemyStaggered { id, pos: e.pos });
            return true;
        }
        false
    }

    /// Moves it along its entrance. It arrives as the rise ends.
    fn come_in(&mut self, id: EntityId, fight: &BossFight, e: &Enemy) {
        let way = &fight.boss.def().entrance;
        let t = e.action.fraction();
        // It has arrived a little before it can act.
        let t = (t / 0.85).min(1.0);
        let ease = t * t * (3.0 - 2.0 * t);
        let mut pos = fight.script.from.lerp(fight.script.to, ease);
        let ground = self.place.ground(pos + Vec3::Y * 1.0, 0.3, 0.6).y;
        pos.y = ground + e.def().hover.unwrap_or(0.0) + way.drop * (1.0 - ease);
        let facing = flat(self.state.player.pos - pos);
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        e.vel = flat(pos - e.pos) / DT;
        e.pos = pos;
        e.grounded = true;
        e.yaw = yaw_of(facing);
        e.action.ticks += 1;
        if e.action.ticks >= e.action.duration {
            e.action = Action::NONE;
            e.vel = Vec3::ZERO;
            e.awake = true;
        }
    }

    fn next_phase(&mut self, id: EntityId) {
        self.clear_hazards();
        let Some(fight) = &mut self.state.boss else {
            return;
        };
        fight.phase += 1;
        let s = &mut fight.script;
        (s.combo, s.step, s.free, s.rest) = (None, 0, false, 0);
        (s.last, s.lane, s.broken) = (None, None, false);
        (s.clock, s.exposure, s.stagger) = (0, 0.0, 0.0);
        let (boss, phase, seconds) = (fight.boss, fight.phase, fight.boss.def().transition);
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        e.action = Action::start(ActionKind::Transform, Phase::Anticipation, ticks(seconds));
        e.cooldowns = Default::default();
        e.cooldown = 0;
        e.guarding = false;
        e.vel = Vec3::ZERO;
        let pos = e.pos;
        self.events.push(SimEvent::BossPhase { boss, phase, pos });
    }

    /// Lays its weak point open for a while.
    fn open_boss(&mut self, id: EntityId, seconds: f32) {
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        e.action = Action::start(ActionKind::Stagger, Phase::Recovery, ticks(seconds));
        e.guarding = false;
        e.cooldown = 0;
        e.vel = Vec3::ZERO;
        let pos = e.pos;
        let broken = self.script(id).is_some_and(|s| s.broken);
        self.events.push(SimEvent::BossOpened {
            id,
            pos,
            seconds,
            broken,
        });
    }

    /// What the script wants from a boss that is free to act, `dist` away from its prey.
    pub(crate) fn scripted_move(&mut self, id: EntityId, e: &Enemy, dist: f32) -> Scripted {
        let company = self.state.enemies.len() > COMPANY;
        let Some(fight) = self.state.boss.as_mut().filter(|b| b.enemy == id) else {
            return Scripted::Free;
        };
        let plan = fight.boss.def().phases[fight.phase as usize].plan;
        let attacks = e.def().attacks;
        let s = &mut fight.script;
        if s.rest > 0 {
            s.rest -= 1;
            return Scripted::Hold;
        }
        let combo = match s.combo {
            Some(c) => c as usize,
            None if s.free => return Scripted::Free,
            None if e.cooldown > 0 => return Scripted::Hold,
            None => {
                let within = |c: &Combo| match c.steps.first() {
                    Some(Step::Do(m)) => {
                        let (near, far) = attacks[*m as usize].range;
                        (near..=far + 6.0).contains(&dist)
                    }
                    _ => true,
                };
                let mut weights = [0.0; 8];
                for (i, c) in plan.iter().enumerate() {
                    if s.last != Some(i as u8) && within(c) {
                        weights[i] = c.weight;
                    }
                }
                if weights.iter().all(|w| *w <= 0.0) {
                    s.free = true;
                    return Scripted::Free;
                }
                let i = self.state.rng.ai.weighted(&weights[..plan.len()]);
                s.combo = Some(i as u8);
                s.step = 0;
                s.patience = ticks(PATIENCE);
                i
            }
        };
        let steps = plan[combo].steps;
        match steps[s.step as usize] {
            Step::Rest(t) => {
                s.rest = ticks(t);
                s.next_step(steps.len());
                Scripted::Hold
            }
            Step::Open(t) => {
                s.next_step(steps.len());
                self.open_boss(id, t);
                Scripted::Hold
            }
            Step::Do(m) => {
                let a = &attacks[m as usize];
                if company && matches!(a.pattern, Pattern::Summon { .. }) {
                    s.next_step(steps.len());
                    return Scripted::Hold;
                }
                if (a.range.0 * 0.5..=a.range.1).contains(&dist) {
                    s.next_step(steps.len());
                    s.rest = ticks(BREATH);
                    return Scripted::Move(m);
                }
                if s.patience == 0 {
                    // Out of reach for too long: it thinks of something else.
                    s.last = s.combo.take();
                    s.free = true;
                    return Scripted::Free;
                }
                s.patience -= 1;
                Scripted::Hold
            }
        }
    }

    /// The boss has made the move of its own choice.
    pub(crate) fn chose_freely(&mut self, id: EntityId) {
        if let Some(s) = self.script(id) {
            s.free = false;
        }
    }

    /// What a boss left on the ground withers as it begins something new, so that no way out of the new attack is
    /// blocked by the old one.
    pub(crate) fn wither_leavings(&mut self, e: &Enemy) {
        let from = Source::Enemy(e.kind);
        self.end_fields(|f| {
            f.source == from
                && !f.ring
                && f.follow == crate::field::Follow::None
                && !f.kind.of_arena()
        });
    }

    /// Everything hostile on the ground and in the air goes.
    fn clear_hazards(&mut self) {
        self.end_fields(|f| f.side == Side::Enemy);
        for slot in 0..self.state.projectiles.slot_count() {
            if let Some(id) = self.state.projectiles.id_at(slot)
                && self
                    .state
                    .projectiles
                    .get(id)
                    .is_some_and(|p| p.side == Side::Enemy)
            {
                self.state.projectiles.remove(id);
            }
        }
    }

    fn end_fields(&mut self, which: impl Fn(&crate::field::Field) -> bool) {
        for slot in 0..self.state.fields.slot_count() {
            let Some(id) = self.state.fields.id_at(slot) else {
                continue;
            };
            let Some(f) = self.state.fields.get(id).copied().filter(|f| which(f)) else {
                continue;
            };
            self.state.fields.remove(id);
            self.events.push(SimEvent::FieldEnded {
                kind: f.kind,
                pos: f.pos,
            });
        }
    }

    /// What the weak point makes of a blow.
    pub(crate) fn exposed_factor(&self, id: EntityId) -> f32 {
        let open = self.state.boss.filter(|b| b.enemy == id);
        match (open, self.state.enemies.get(id)) {
            (Some(b), Some(e)) if b.open(e) => EXPOSED,
            _ => 1.0,
        }
    }

    /// Holds a boss at the edge of its phase, fills its stagger meter, and turns the killing blow into the
    /// beginning of its end. Called right after `amount` was taken off its health.
    pub(crate) fn boss_struck(
        &mut self,
        id: EntityId,
        amount: f32,
        direct: bool,
        source: Source,
        flavour: Flavour,
    ) {
        let Some(mut fight) = self.state.boss.filter(|b| b.enemy == id) else {
            return;
        };
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        let open = fight.open(e);
        let (max, center) = (e.max_health, e.center());
        if let Some(f) = fight.floor() {
            e.health = e.health.max(max * f);
        } else if e.health <= 0.0 {
            e.health = 1.0;
            let def = fight.boss.def();
            fight.script.dying = ticks(def.unravel);
            fight.script.last_blow = (source, flavour);
            // Held as transformed, which nothing can harm.
            e.action = Action::start(
                ActionKind::Transform,
                Phase::Anticipation,
                ticks(def.unravel),
            );
            e.guarding = false;
            e.vel = Vec3::ZERO;
            e.statuses = Default::default();
            let pos = e.pos;
            self.state.boss = Some(fight);
            self.events.push(SimEvent::BossUnravels {
                boss: fight.boss,
                id,
                pos,
                seconds: def.unravel,
            });
            self.clear_hazards();
            // What it called up falls with it.
            for (o, e) in self.state.enemies.iter_mut() {
                if o != id {
                    e.health = 0.0;
                }
            }
            return;
        }
        let s = &mut fight.script;
        s.calm = 0;
        if !open {
            let share = STAGGER_SHARE * (1.0 + STAGGER_GROWTH * s.breaks as f32);
            s.stagger = (s.stagger + amount / (max * share)).min(1.0);
        }
        self.state.boss = Some(fight);
        if open && direct {
            self.events.push(SimEvent::WeakPointHit {
                pos: center,
                target: id,
            });
        }
    }

    /// The boss comes apart. Nothing can harm the player meanwhile.
    fn unravel(&mut self, id: EntityId, e: &Enemy) {
        let p = &mut self.state.player;
        p.invulnerable = p.invulnerable.max(2);
        for k in StatusKind::ALL {
            p.statuses.clear(k);
        }
        if let Some(e) = self.state.enemies.get_mut(id) {
            e.action.ticks = (e.action.ticks + 1).min(e.action.duration);
        }
        let Some(s) = self.script(id) else { return };
        s.dying -= 1;
        if s.dying > 0 {
            return;
        }
        let (source, flavour) = s.last_blow;
        let ctx = EffectCtx {
            pos: e.center(),
            target: Some(id),
            ..EffectCtx::new(source, ProcChain::root(1.0))
        };
        if let Some(e) = self.state.enemies.get_mut(id) {
            e.health = 0.0;
        }
        self.enemy_killed(id, flavour, ctx);
    }

    /// Notes that the player was harmed.
    pub(crate) fn fight_drew_blood(&mut self) {
        if let Some(b) = &mut self.state.boss {
            b.script.unhurt = false;
        }
    }

    /// What to do next in the fight, in words.
    pub fn boss_hint(&self) -> Option<&'static str> {
        let fight = self.state.boss.as_ref()?;
        let e = self.state.enemies.get(fight.enemy)?;
        let def = fight.boss.def();
        let refuge = fight.stage().arena.iter().find_map(Arena::refuge_hint);
        Some(if fight.script.dying > 0 {
            def.farewell
        } else if e.action.kind == ActionKind::Rise {
            def.entrance.hint
        } else if fight.open(e) {
            def.weak_point.hint
        } else if fight.script.exposure > 0.3 {
            refuge.unwrap_or(fight.stage().hint)
        } else {
            fight.stage().hint
        })
    }

    /// Where the weak point of the boss lies while it is open.
    pub fn weak_point(&self) -> Option<Vec3> {
        let fight = self.state.boss.as_ref()?;
        let e = self.state.enemies.get(fight.enemy)?;
        let up = e.def().height * fight.boss.def().weak_point.height;
        fight.open(e).then(|| e.pos + Vec3::Y * up)
    }
}
