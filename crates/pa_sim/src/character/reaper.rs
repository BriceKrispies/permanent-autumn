//! The Reaper: a scythe for those who keep close. Harvest comes from kills and pays for the cuts.

use glam::Vec3;

use super::{
    Cast, CharacterDef, CharacterId, Kit, ResourceDef, Skill, SkillDef, Unlock, WeaponDef, in_cone,
    in_corridor, transform,
};
use crate::chain::ProcChain;
use crate::combat::Strike;
use crate::events::{Flavour, Side, SimEvent};
use crate::field::{Field, FieldKind, Follow};
use crate::math::{flat, forward, ticks};
use crate::player::{Buff, DashSpec, DashStyle};
use crate::projectile::{Burst, Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::stats::{Stat, StatOp};

const CRESCENT: Skill = Skill::Ability(0);
const GATHER: Skill = Skill::Ability(1);
const FURROW: Skill = Skill::Ability(2);
const FINAL_HARVEST: Skill = Skill::Ability(3);

const FINAL_SECONDS: f32 = 8.0;
/// Harvest from a kill, and from a kill during Final Harvest.
const HARVEST_KILL: f32 = 12.0;
const HARVEST_FINAL: f32 = 25.0;
/// Share of the damage dealt that comes back as health.
const LIFESTEAL: f32 = 0.05;
/// Below this share of its health a foe is executed: struck for more.
const EXECUTE_AT: f32 = 0.35;
const EXECUTE_BONUS: f32 = 2.0;
const EXECUTE_BONUS_FINAL: f32 = 3.0;
/// Half-angles of the cones, in radians.
const SWEEP_ARC: f32 = 1.31;
const THRUST_ARC: f32 = 1.05;

pub static DEF: CharacterDef = CharacterDef {
    id: CharacterId::Reaper,
    name: "The Reaper",
    description: "Walks into the crowd with a harvesting scythe, cutting, pulling and executing until nothing stands.",
    passive: (
        "Bountiful",
        "Defeated enemies yield harvest, and more of it during Final Harvest. Harvest pays for the cuts.",
    ),
    health: 110.0,
    damage: 12.0,
    armour: 4.0,
    health_regen: 0.5,
    move_speed: 1.05,
    jump_height: 1.0,
    extra_jumps: 0,
    resource: ResourceDef {
        name: "Harvest",
        max: 100.0,
        start: 0.0,
        regen: 4.0,
    },
    weapon: WeaponDef {
        name: "Harvesting Scythe",
        ammo: 1,
        regen_delay: 0.0,
        regen: 0.05,
    },
    primary: SkillDef {
        name: "Sweeping Strikes",
        description: "Swings the scythe in a wide arc for 260% damage, alternating sides with each swing. Heals a little of what it cuts.",
        anticipation: 0.10,
        release: 0.05,
        recovery: 0.16,
        cooldown: 0.0,
        charges: 1,
        cost: 0.0,
        ammo: 0,
        charge: 0.0,
    },
    secondary: SkillDef {
        name: "Execution Strike",
        description: "Hold to draw. The release thrusts for up to 800% damage in a cone. Foes below a third of their health take double.",
        anticipation: 0.08,
        release: 0.06,
        recovery: 0.25,
        cooldown: 0.4,
        charges: 1,
        cost: 0.0,
        ammo: 0,
        charge: 1.0,
    },
    abilities: [
        SkillDef {
            name: "Reaping Arc",
            description: "Throws a crescent of cutting energy that passes through up to eight foes for 200% damage.",
            anticipation: 0.1,
            release: 0.05,
            recovery: 0.15,
            cooldown: 5.0,
            charges: 1,
            cost: 15.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Gather",
            description: "Pulls every foe nearby into the reaper, then bursts for 150% damage around them.",
            anticipation: 0.15,
            release: 0.1,
            recovery: 0.2,
            cooldown: 10.0,
            charges: 1,
            cost: 15.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Furrow",
            description: "Dashes forward through the foes ahead, cutting a path for 200% damage.",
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
            name: "Final Harvest",
            description: "For 8 seconds reach grows by half, attacks come 60% faster and executions hit three times as hard. Kills give more harvest.",
            anticipation: 0.25,
            release: 0.1,
            recovery: 0.2,
            cooldown: 35.0,
            charges: 1,
            cost: 50.0,
            ammo: 0,
            charge: 0.0,
        },
    ],
    unlock: "Defeat 150 enemies in one run.",
    unlock_when: Unlock::Kills(150),
    kit: &Reaper,
};

struct Reaper;

impl Kit for Reaper {
    fn release(&self, sim: &mut Sim, cast: &Cast) {
        match cast.skill {
            Skill::Primary => sweep(sim, cast),
            Skill::Secondary => thrust(sim, cast),
            CRESCENT => crescent(sim, cast),
            GATHER => gather(sim, cast),
            FURROW => furrow(sim, cast),
            FINAL_HARVEST => {
                transform(sim, FINAL_HARVEST, FINAL_SECONDS);
                sim.state.player.add_buff(Buff {
                    source: cast.source,
                    stat: Stat::AttackSpeed,
                    op: StatOp::More,
                    amount: 1.6,
                    ticks: ticks(FINAL_SECONDS),
                });
            }
            Skill::Ability(_) => {}
        }
    }

    fn enemy_killed(&self, sim: &mut Sim, _pos: Vec3) {
        let gain = if sim.state.player.empowered > 0 {
            HARVEST_FINAL
        } else {
            HARVEST_KILL
        };
        sim.gain_resource(gain, ProcChain::root(1.0));
    }
}

/// Where the scythe is: at the hands, facing the way the player faces.
fn frame(sim: &Sim) -> (Vec3, Vec3) {
    let p = &sim.state.player;
    (p.pos + Vec3::Y, forward(p.yaw))
}

/// Final Harvest lengthens the reach of every cut.
fn reach_of(sim: &Sim, base: f32) -> f32 {
    if sim.state.player.empowered > 0 {
        base * 1.5
    } else {
        base
    }
}

/// Strikes each foe in `hit` and returns the damage dealt. A foe below the execution line takes the bonus.
fn cut(
    sim: &mut Sim,
    hit: &[crate::ids::EntityId],
    origin: Vec3,
    cast: &Cast,
    base: f32,
    knock: f32,
) -> f32 {
    let bonus = if sim.state.player.empowered > 0 {
        EXECUTE_BONUS_FINAL
    } else {
        EXECUTE_BONUS
    };
    let mut dealt = 0.0;
    for &id in hit {
        let Some(e) = sim.state.enemies.get(id) else {
            continue;
        };
        let execute = e.health < e.max_health * EXECUTE_AT;
        let amount = base * if execute { bonus } else { 1.0 };
        let push = flat(e.center() - origin).normalize_or_zero() * knock;
        sim.damage_enemy(
            id,
            &Strike {
                amount,
                flavour: Flavour::Physical,
                source: cast.source,
                chain: cast.chain,
                can_crit: true,
                knockback: push,
                status: None,
                origin,
            },
        );
        dealt += amount;
    }
    dealt
}

fn lifesteal(sim: &mut Sim, dealt: f32, cast: &Cast) {
    sim.heal_player(dealt * LIFESTEAL, cast.source, cast.chain);
}

/// Alternating sweeps of the primary. The side flips each time so that the animation has a direction to follow.
fn sweep(sim: &mut Sim, cast: &Cast) {
    let (origin, dir) = frame(sim);
    let reach = reach_of(sim, 2.6);
    let side = {
        let p = &mut sim.state.player;
        p.swing = -p.swing;
        p.swing
    };
    sim.events.push(SimEvent::MeleeSwing {
        skill: cast.skill,
        side,
        origin,
        dir,
        reach,
    });
    let hit = in_cone(sim, origin, dir, reach, SWEEP_ARC);
    let base = sim.player_damage(2.6) * cast.power;
    let dealt = cut(sim, &hit, origin, cast, base, 1.5);
    lifesteal(sim, dealt, cast);
}

/// The charged thrust. Its side is 0: a thrust has no swing to alternate.
fn thrust(sim: &mut Sim, cast: &Cast) {
    let (origin, dir) = frame(sim);
    let reach = reach_of(sim, 3.0);
    sim.events.push(SimEvent::MeleeSwing {
        skill: cast.skill,
        side: 0,
        origin,
        dir,
        reach,
    });
    let hit = in_cone(sim, origin, dir, reach, THRUST_ARC);
    let base = sim.player_damage(8.0) * cast.power;
    let dealt = cut(sim, &hit, origin, cast, base, 2.5);
    lifesteal(sim, dealt, cast);
}

fn crescent(sim: &mut Sim, cast: &Cast) {
    let speed = 24.0 * sim.state.player.stats.get(Stat::ProjectileSpeed);
    let origin = sim.state.player.eye();
    let dir = sim.state.player.aim();
    let mut shot = Projectile::new(
        ProjectileKind::Crescent,
        Side::Player,
        origin,
        dir * speed,
        cast.source,
    );
    shot.damage = sim.player_damage(2.0) * cast.power;
    shot.can_crit = true;
    shot.knockback = 1.5;
    shot.pierce = 8;
    shot.ticks = ticks(1.1);
    shot.chain = cast.chain;
    sim.spawn_projectile(shot);
}

/// A field that travels with the reaper and draws foes in, then goes off where they gather.
fn gather(sim: &mut Sim, cast: &Cast) {
    let area = sim.state.player.stats.get(Stat::AreaSize);
    let pos = sim.state.player.pos;
    let mut f = Field::new(
        FieldKind::Gather,
        Side::Player,
        pos,
        6.0 * area,
        1.4,
        cast.source,
    );
    f.follow = Follow::Player;
    f.pull = 9.0;
    f.pulse = ticks(0.25);
    f.damage = sim.player_damage(0.2) * cast.power;
    f.chain = cast.chain.with(0.3);
    f.burst = Some(Burst {
        radius: 2.2 * area,
        damage: sim.player_damage(1.5) * cast.power,
        coefficient: 0.6,
    });
    sim.spawn_field(f);
}

/// A dash whose path is cut as it is taken: everything in the corridor it crosses is struck at once.
fn furrow(sim: &mut Sim, cast: &Cast) {
    let (speed, seconds) = (20.0, 0.3);
    let origin = sim.state.player.pos;
    let dir = sim.begin_dash_as(DashSpec {
        speed,
        seconds,
        style: DashStyle::Furrow,
        lift: 0.0,
    });
    let hit = in_corridor(sim, origin, dir, speed * seconds, 1.0);
    let base = sim.player_damage(2.0) * cast.power;
    cut(sim, &hit, origin, cast, base, 1.0);
}
