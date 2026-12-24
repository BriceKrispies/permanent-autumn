//! The Scarecrow: a field of crows and hooked tools. Foes scatter from it, and what it frightens makes it stronger.

use glam::Vec3;

use super::{
    Cast, CharacterDef, CharacterId, Kit, PassiveDef, ResourceDef, Skill, SkillDef, Unlock,
    WeaponDef, in_cone, transform,
};
use crate::ally::{Ally, AllyKind};
use crate::chain::{ProcChain, Source};
use crate::combat::{Blast, Strike};
use crate::events::{Flavour, Side, SimEvent};
use crate::field::{Field, FieldKind, Follow};
use crate::math::{flat, flat_distance, forward, ticks};
use crate::player::{Buff, DashSpec, DashStyle};
use crate::projectile::{Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::stats::{Stat, StatOp};
use crate::status::{StatusHit, StatusKind};

const MURDER: Skill = Skill::Ability(0);
const EFFIGY: Skill = Skill::Ability(1);
const SCATTER: Skill = Skill::Ability(2);
const TERROR: Skill = Skill::Ability(3);

const CROW_SPEED: f32 = 34.0;
const MURDER_CROWS: u32 = 6;
const EFFIGY_SECONDS: f32 = 10.0;
const TERROR_SECONDS: f32 = 10.0;
/// Frightened foes within this distance count toward Unsettling Presence, up to the cap.
const PRESENCE_RANGE: f32 = 12.0;
const PRESENCE_CAP: f32 = 5.0;
/// Extra damage for each frightened foe counted.
const PRESENCE_SHARE: f32 = 0.08;
const DREAD_KILL: f32 = 12.0;
const DREAD_HOOK: f32 = 5.0;
/// Half-angle of the hook's cone, in radians.
const HOOK_ARC: f32 = 1.22;

pub static DEF: CharacterDef = CharacterDef {
    id: CharacterId::Scarecrow,
    name: "The Scarecrow",
    description: "Hooked tools and a murder of crows. Foes scatter from it, and the ground it frightens grows dangerous.",
    passive: PassiveDef {
        name: "Unsettling Presence",
        sentence: "Each frightened enemy nearby makes you hit harder.",
        numbers: "+8% damage each, up to five.",
    },
    health: 85.0,
    damage: 12.0,
    armour: 0.0,
    health_regen: 1.0,
    move_speed: 1.05,
    jump_height: 1.0,
    extra_jumps: 0,
    resource: ResourceDef {
        name: "Dread",
        max: 100.0,
        start: 0.0,
        regen: 1.5,
    },
    weapon: WeaponDef {
        name: "Crow Hook",
        ammo: 12,
        regen_delay: 0.3,
        regen: 0.12,
    },
    primary: SkillDef {
        name: "Spectral Crows",
        sentence: "Send a crow that hunts an enemy down and frightens it.",
        numbers: "180% damage.",
        anticipation: 0.045,
        release: 0.045,
        recovery: 0.074,
        cooldown: 0.0,
        charges: 1,
        cost: 0.0,
        ammo: 1,
        charge: 0.0,
    },
    secondary: SkillDef {
        name: "Hooked Reap",
        sentence: "Hook everyone in front of you, drag them in and pin them.",
        numbers: "300% damage, pinned for a second. Gives 5 Dread.",
        anticipation: 0.1,
        release: 0.06,
        recovery: 0.164,
        cooldown: 1.0,
        charges: 1,
        cost: 0.0,
        ammo: 0,
        charge: 0.0,
    },
    abilities: [
        SkillDef {
            name: "Murder",
            sentence: "Release six crows that hunt down whatever is near.",
            numbers: "180% damage each.",
            anticipation: 0.2,
            release: 0.1,
            recovery: 0.2,
            cooldown: 6.4,
            charges: 1,
            cost: 25.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Effigy",
            sentence: "Plant a straw man that enemies attack instead of you.",
            numbers: "10 seconds or 150 health.",
            anticipation: 0.2,
            release: 0.1,
            recovery: 0.25,
            cooldown: 16.0,
            charges: 1,
            cost: 30.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Scatter",
            sentence: "Turn into crows, fly ahead and land in a burst of fear.",
            numbers: "80% damage. Nothing can hurt the crows.",
            anticipation: 0.0,
            release: 0.05,
            recovery: 0.05,
            cooldown: 4.8,
            charges: 1,
            cost: 0.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Terror of the Fields",
            sentence: "Fill the ground around you with terror that makes enemies flee.",
            numbers: "10 seconds, 9 metres, 100% damage twice a second.",
            anticipation: 0.25,
            release: 0.1,
            recovery: 0.2,
            cooldown: 32.0,
            charges: 1,
            cost: 50.0,
            ammo: 0,
            charge: 0.0,
        },
    ],
    unlock: "Defeat a region's boss in one run.",
    unlock_when: Unlock::Bosses(1),
    kit: &Scarecrow,
};

struct Scarecrow;

impl Kit for Scarecrow {
    fn release(&self, sim: &mut Sim, cast: &Cast) {
        match cast.skill {
            Skill::Primary => {
                let speed = CROW_SPEED * sim.state.player.stats.get(Stat::ProjectileSpeed);
                let vel = sim.state.player.aim() * speed;
                let shot = crow(sim, cast, vel, 1.8);
                sim.spawn_projectile(shot);
            }
            Skill::Secondary => hook(sim, cast),
            MURDER => murder(sim, cast),
            EFFIGY => effigy(sim, cast),
            SCATTER => {
                sim.begin_dash_as(DashSpec {
                    speed: 16.0,
                    seconds: 0.4,
                    style: DashStyle::Flock,
                    lift: 0.0,
                });
            }
            TERROR => terror(sim, cast),
            Skill::Ability(_) => {}
        }
    }

    fn tick(&self, sim: &mut Sim) {
        let me = sim.state.player.pos;
        let frightened = sim
            .state
            .enemies
            .iter()
            .filter(|(_, e)| {
                e.health > 0.0
                    && e.statuses.has(StatusKind::Fear)
                    && flat_distance(e.pos, me) <= PRESENCE_RANGE
            })
            .count() as f32;
        let share = PRESENCE_SHARE * frightened.min(PRESENCE_CAP);
        if share > 0.0 {
            sim.state.player.add_buff(Buff {
                source: Source::Passive,
                stat: Stat::Damage,
                op: StatOp::Increase,
                amount: share,
                ticks: 2,
            });
        }
    }

    /// The crows settle again and frighten whatever is near.
    fn dash_ended(&self, sim: &mut Sim) {
        let pos = sim.state.player.pos;
        let blast = Blast {
            radius: 3.0 * sim.state.player.stats.get(Stat::AreaSize),
            damage: sim.player_damage(0.8),
            flavour: Flavour::Arcane,
            source: Source::Skill(SCATTER),
            chain: ProcChain::root(0.5),
            status: Some(StatusHit::new(StatusKind::Fear, 1.5, 1.0)),
            knockback: 2.0,
            can_crit: true,
        };
        sim.explode(pos + Vec3::Y * 0.4, &blast);
    }

    fn enemy_killed(&self, sim: &mut Sim, _pos: Vec3) {
        sim.gain_resource(DREAD_KILL, ProcChain::root(1.0));
    }
}

/// A crow of the player's from the eye, on the given velocity.
fn crow(sim: &Sim, cast: &Cast, vel: Vec3, coefficient: f32) -> Projectile {
    let mut c = Projectile::new(
        ProjectileKind::Crow,
        Side::Player,
        sim.state.player.eye(),
        vel,
        cast.source,
    );
    c.damage = sim.player_damage(coefficient) * cast.power;
    c.homing = 4.0;
    c.can_crit = true;
    c.knockback = 1.0;
    c.ticks = ticks(1.5);
    c.chain = cast.chain;
    c.status = Some(StatusHit::new(StatusKind::Fear, 1.0, 1.0));
    c
}

/// Crows in a ring, climbing a little, all homing on whatever is near.
fn murder(sim: &mut Sim, cast: &Cast) {
    let speed = CROW_SPEED * sim.state.player.stats.get(Stat::ProjectileSpeed);
    let turn = sim.state.rng.skill.range(0.0, std::f32::consts::TAU);
    for i in 0..MURDER_CROWS {
        let angle = turn + i as f32 / MURDER_CROWS as f32 * std::f32::consts::TAU;
        let vel = (forward(angle) * 0.8 + Vec3::Y * 0.5).normalize_or_zero() * speed;
        let c = crow(sim, cast, vel, 1.8);
        sim.spawn_projectile(c);
    }
}

/// A lure: a field that draws enemies to the effigy, and an effigy that stands and takes their blows.
fn effigy(sim: &mut Sim, cast: &Cast) {
    let area = sim.state.player.stats.get(Stat::AreaSize);
    let at = sim.aim_point(6.0);
    let mut lure = Field::new(
        FieldKind::Lure,
        Side::Player,
        at,
        9.0 * area,
        EFFIGY_SECONDS,
        cast.source,
    );
    lure.pull = 4.5;
    sim.spawn_field(lure);
    let life = EFFIGY_SECONDS * sim.state.player.stats.get(Stat::AllyDuration);
    let effigy = Ally::new(AllyKind::Effigy, at, 0.0, ticks(life), cast.source);
    sim.spawn_ally(effigy, cast.chain);
}

/// A close hook: it drags what it catches in toward the player and holds it there.
fn hook(sim: &mut Sim, cast: &Cast) {
    let p = &sim.state.player;
    let (origin, dir) = (p.pos + Vec3::Y, forward(p.yaw));
    let reach = 2.4;
    sim.events.push(SimEvent::MeleeSwing {
        skill: cast.skill,
        side: 0,
        origin,
        dir,
        reach,
    });
    let hit = in_cone(sim, origin, dir, reach, HOOK_ARC);
    let base = sim.player_damage(3.0) * cast.power;
    for id in &hit {
        let Some(e) = sim.state.enemies.get(*id) else {
            continue;
        };
        let drag = flat(origin - e.center()).normalize_or_zero() * 3.0;
        sim.damage_enemy(
            *id,
            &Strike {
                amount: base,
                flavour: Flavour::Physical,
                source: cast.source,
                chain: cast.chain,
                can_crit: true,
                knockback: drag,
                status: Some(StatusHit::new(StatusKind::Root, 1.0, 1.0)),
                origin,
            },
        );
    }
    if !hit.is_empty() {
        sim.gain_resource(DREAD_HOOK, ProcChain::root(1.0));
    }
}

/// Ground that frightens: a field that follows the Scarecrow for its whole length.
fn terror(sim: &mut Sim, cast: &Cast) {
    transform(sim, TERROR, TERROR_SECONDS);
    let area = sim.state.player.stats.get(Stat::AreaSize);
    let mut f = Field::new(
        FieldKind::Terror,
        Side::Player,
        sim.state.player.pos,
        9.0 * area,
        TERROR_SECONDS,
        cast.source,
    );
    f.follow = Follow::Player;
    f.pulse = ticks(0.5);
    f.damage = sim.player_damage(1.0) * cast.power;
    f.status = Some(StatusHit::new(StatusKind::Fear, 0.8, 1.0));
    f.chain = cast.chain.with(0.3);
    sim.spawn_field(f);
}
