//! The Huntsman: a bow that rewards the drawn shot, the aimed shot and the animal at heel.

use super::{
    Cast, CharacterDef, CharacterId, Kit, ResourceDef, Skill, SkillDef, Unlock, WeaponDef,
    ground_at, transform,
};
use crate::ally::{Ally, AllyKind};
use crate::chain::{ProcChain, Source};
use crate::events::Side;
use crate::ids::EntityId;
use crate::math::{forward, ticks};
use crate::player::{Buff, DashSpec, DashStyle};
use crate::projectile::{Fragments, Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::stats::{Stat, StatOp};

const SPLINTERSHOT: Skill = Skill::Ability(0);
const COMPANION: Skill = Skill::Ability(1);
const BOUND: Skill = Skill::Ability(2);
const WILD_HUNT: Skill = Skill::Ability(3);

const COMPANION_SECONDS: f32 = 20.0;
const WILD_HUNT_SECONDS: f32 = 8.0;
/// Most precise hits the tally holds, and the ticks-worth of seconds before it lapses.
const KEEN_LIMIT: u32 = 5;
const KEEN_LAPSE_SECONDS: f32 = 5.0;

pub static DEF: CharacterDef = CharacterDef {
    id: CharacterId::Huntsman,
    name: "The Huntsman",
    description: "Draws a recurve bow with a long memory: charged arrows, aimed shots and a fox at heel.",
    passive: (
        "Keen Eye",
        "Each precise hit to the upper body adds to a tally. Critical chance and damage rise with it, and Focus flows back.",
    ),
    health: 95.0,
    damage: 12.0,
    armour: 0.0,
    health_regen: 1.0,
    move_speed: 1.0,
    jump_height: 1.0,
    extra_jumps: 1,
    resource: ResourceDef {
        name: "Focus",
        max: 100.0,
        start: 50.0,
        regen: 4.0,
    },
    weapon: WeaponDef {
        name: "Recurve Bow",
        ammo: 6,
        regen_delay: 0.5,
        regen: 0.5,
    },
    primary: SkillDef {
        name: "Variable-Charge Arrow",
        description: "Hold to draw. A full draw looses an arrow for 340% damage, a tap for 40%. Headshots deal half as much again.",
        anticipation: 0.05,
        release: 0.05,
        recovery: 0.12,
        cooldown: 0.0,
        charges: 1,
        cost: 0.0,
        ammo: 1,
        charge: 0.6,
    },
    secondary: SkillDef {
        name: "Precision Shot",
        description: "A steady arrow for 360% damage, slow to recharge. Headshots deal half as much again.",
        anticipation: 0.18,
        release: 0.05,
        recovery: 0.2,
        cooldown: 1.5,
        charges: 1,
        cost: 0.0,
        ammo: 1,
        charge: 0.0,
    },
    abilities: [
        SkillDef {
            name: "Splintershot",
            description: "An arrow that breaks into six splinters where it lands, each for half its damage.",
            anticipation: 0.12,
            release: 0.05,
            recovery: 0.15,
            cooldown: 6.0,
            charges: 1,
            cost: 25.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Hunting Companion",
            description: "A fox joins the hunt for 20 seconds, running at the foes near it.",
            anticipation: 0.2,
            release: 0.1,
            recovery: 0.2,
            cooldown: 25.0,
            charges: 1,
            cost: 30.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Hunter's Bound",
            description: "A leap along the movement keys, covering 3.6 metres and rising as it goes.",
            anticipation: 0.0,
            release: 0.05,
            recovery: 0.05,
            cooldown: 4.0,
            charges: 1,
            cost: 0.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Wild Hunt",
            description: "For 8 seconds three spectral hounds hunt beside the bow, and every shot is surer: critical chance rises by a quarter.",
            anticipation: 0.3,
            release: 0.1,
            recovery: 0.2,
            cooldown: 40.0,
            charges: 1,
            cost: 60.0,
            ammo: 0,
            charge: 0.0,
        },
    ],
    unlock: "Defeat four elites in one run.",
    unlock_when: Unlock::Elites(4),
    kit: &Huntsman,
};

struct Huntsman;

impl Kit for Huntsman {
    fn release(&self, sim: &mut Sim, cast: &Cast) {
        match cast.skill {
            Skill::Primary => {
                let arrow = shaft(sim, cast, 3.4);
                sim.spawn_projectile(arrow);
            }
            Skill::Secondary => {
                let arrow = shaft(sim, cast, 3.6);
                sim.spawn_projectile(arrow);
            }
            SPLINTERSHOT => splintershot(sim, cast),
            COMPANION => companion(sim, cast),
            BOUND => {
                sim.begin_dash_as(DashSpec {
                    speed: 12.0,
                    seconds: 0.3,
                    style: DashStyle::Leap,
                    lift: 4.5,
                });
            }
            WILD_HUNT => wild_hunt(sim, cast),
            Skill::Ability(_) => {}
        }
    }

    fn tick(&self, sim: &mut Sim) {
        let p = &mut sim.state.player;
        if p.tally_clock > 0 {
            p.tally_clock -= 1;
            if p.tally_clock == 0 {
                p.tally = 0;
            }
        }
        if p.tally > 0 {
            let tally = p.tally as f32;
            p.add_buff(Buff {
                source: Source::Passive,
                stat: Stat::CritChance,
                op: StatOp::Add,
                amount: 0.05 * tally,
                ticks: 2,
            });
            p.add_buff(Buff {
                source: Source::Passive,
                stat: Stat::CritDamage,
                op: StatOp::Add,
                amount: 0.1 * tally,
                ticks: 2,
            });
        }
    }

    fn precise_hit(&self, sim: &mut Sim, _target: EntityId) {
        let empowered = sim.state.player.empowered > 0;
        let p = &mut sim.state.player;
        p.tally = (p.tally + if empowered { 2 } else { 1 }).min(KEEN_LIMIT);
        p.tally_clock = ticks(KEEN_LAPSE_SECONDS);
        let focus = if empowered { 12.0 } else { 6.0 };
        sim.gain_resource(focus, ProcChain::root(1.0));
    }
}

/// An arrow from the eye along the aim. It strikes the upper body for more, which is what Keen Eye counts.
fn shaft(sim: &Sim, cast: &Cast, coefficient: f32) -> Projectile {
    let p = &sim.state.player;
    let speed = 60.0 * p.stats.get(Stat::ProjectileSpeed);
    let mut arrow = Projectile::new(
        ProjectileKind::Arrow,
        Side::Player,
        p.eye(),
        p.aim() * speed,
        cast.source,
    );
    arrow.gravity = 2.0;
    arrow.damage = sim.player_damage(coefficient) * cast.power;
    arrow.can_crit = true;
    arrow.knockback = 2.5;
    arrow.ticks = ticks(2.0);
    arrow.chain = cast.chain;
    arrow.weakpoint = 1.5;
    arrow
}

fn splintershot(sim: &mut Sim, cast: &Cast) {
    let mut arrow = shaft(sim, cast, 2.4);
    arrow.fragments = Some(Fragments {
        count: 6,
        damage: arrow.damage * 0.5,
        speed: 14.0,
    });
    sim.spawn_projectile(arrow);
}

fn companion(sim: &mut Sim, cast: &Cast) {
    let p = &sim.state.player;
    let at = p.pos + forward(p.yaw) * 1.2;
    let pos = ground_at(sim, at);
    let life = COMPANION_SECONDS * sim.state.player.stats.get(Stat::AllyDuration);
    let damage = sim.player_damage(1.0) * cast.power;
    let fox = Ally::new(AllyKind::Fox, pos, damage, ticks(life), cast.source);
    sim.spawn_ally(fox, cast.chain);
}

fn wild_hunt(sim: &mut Sim, cast: &Cast) {
    transform(sim, WILD_HUNT, WILD_HUNT_SECONDS);
    sim.state.player.add_buff(Buff {
        source: cast.source,
        stat: Stat::CritChance,
        op: StatOp::Add,
        amount: 0.25,
        ticks: ticks(WILD_HUNT_SECONDS),
    });
    let life = WILD_HUNT_SECONDS * sim.state.player.stats.get(Stat::AllyDuration);
    let damage = sim.player_damage(0.9) * cast.power * sim.state.player.stats.get(Stat::AllyDamage);
    let (me, yaw) = (sim.state.player.pos, sim.state.player.yaw);
    for i in 0..3 {
        let turn = yaw + i as f32 * std::f32::consts::TAU / 3.0;
        let pos = ground_at(sim, me + forward(turn) * 1.8);
        let hound = Ally::new(AllyKind::Hound, pos, damage, ticks(life), cast.source);
        sim.spawn_ally(hound, cast.chain);
    }
}
