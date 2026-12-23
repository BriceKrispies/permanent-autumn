//! The Orchard Witch: plants seeds everywhere and makes them go off.

use glam::Vec3;

use super::{
    Cast, CharacterDef, CharacterId, Kit, ResourceDef, Skill, SkillDef, Unlock, WeaponDef,
    transform,
};
use crate::chain::{ProcChain, Source};
use crate::combat::Blast;
use crate::events::{Flavour, Side};
use crate::field::{Field, FieldKind, Follow};
use crate::math::{flat, forward, rotate_y, ticks};
use crate::projectile::{Burst, Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::stats::{Stat, StatOp};
use crate::status::{StatusHit, StatusKind};

const BLOOM: Skill = Skill::Ability(0);
const RING: Skill = Skill::Ability(1);
const ROOTSTEP: Skill = Skill::Ability(2);
const MOON: Skill = Skill::Ability(3);

pub static DEF: CharacterDef = CharacterDef {
    id: CharacterId::OrchardWitch,
    name: "The Orchard Witch",
    description: "Sows seeds that stay where they land, then makes the whole field go off at once.",
    passive: (
        "Fertile Ground",
        "Defeated enemies leave fertile patches. Plants grown there are half again as strong.",
    ),
    health: 100.0,
    damage: 12.0,
    armour: 0.0,
    health_regen: 1.0,
    move_speed: 1.0,
    jump_height: 1.0,
    extra_jumps: 0,
    resource: ResourceDef {
        name: "Sap",
        max: 100.0,
        start: 60.0,
        regen: 5.0,
    },
    weapon: WeaponDef {
        name: "Applewood Staff",
        ammo: 9,
        regen_delay: 0.28,
        regen: 0.09,
    },
    primary: SkillDef {
        name: "Seed Volley",
        description: "Fire seeds for 90% damage. They stay planted where they land.",
        anticipation: 0.034,
        release: 0.034,
        recovery: 0.07,
        cooldown: 0.0,
        charges: 1,
        cost: 0.0,
        ammo: 1,
        charge: 0.0,
    },
    secondary: SkillDef {
        name: "Germinate",
        description: "Every planted seed detonates for 130% damage. Sap makes the bursts larger and stronger.",
        anticipation: 0.1,
        release: 0.05,
        recovery: 0.2,
        cooldown: 0.8,
        charges: 1,
        cost: 0.0,
        ammo: 0,
        charge: 0.0,
    },
    abilities: [
        SkillDef {
            name: "Wild Bloom",
            description: "Five flowers grow in an area and burst for 200% damage each.",
            anticipation: 0.12,
            release: 0.05,
            recovery: 0.2,
            cooldown: 7.0,
            charges: 1,
            cost: 20.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Thorn Ring",
            description: "For 6 seconds a ring of thorns cuts enemies, stops their projectiles and grants 40 armour.",
            anticipation: 0.08,
            release: 0.05,
            recovery: 0.15,
            cooldown: 14.0,
            charges: 1,
            cost: 15.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Rootstep",
            description: "Travel through the ground, unharmed, and emerge in a burst of roots for 160% damage.",
            anticipation: 0.0,
            release: 0.05,
            recovery: 0.05,
            cooldown: 5.0,
            charges: 1,
            cost: 0.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Harvest Moon",
            description: "For 9 seconds planted seeds multiply, bursting plants scatter new seeds and Sap flows freely.",
            anticipation: 0.25,
            release: 0.1,
            recovery: 0.2,
            cooldown: 45.0,
            charges: 1,
            cost: 0.0,
            ammo: 0,
            charge: 0.0,
        },
    ],
    unlock: "Available from the start.",
    unlock_when: Unlock::Always,
    kit: &Witch,
};

const SAP_PER_SEED: f32 = 4.0;
/// Plants made by plants stop after this many generations.
const MAX_GENERATION: u8 = 2;
/// Seeds that multiply per beat of the moon, oldest first.
const MOON_SEEDS: usize = 8;

struct Witch;

impl Kit for Witch {
    fn release(&self, sim: &mut Sim, cast: &Cast) {
        match cast.skill {
            Skill::Primary => fire_seed(sim, cast),
            Skill::Secondary => germinate(sim, cast),
            BLOOM => wild_bloom(sim, cast),
            RING => thorn_ring(sim, cast),
            ROOTSTEP => sim.begin_dash(28.0, 0.27, true),
            MOON => transform(sim, MOON, 9.0),
            Skill::Ability(_) => {}
        }
    }

    fn tick(&self, sim: &mut Sim) {
        let moon = sim.state.player.empowered;
        if moon == 0 {
            return;
        }
        let max = sim.state.player.stats.get(Stat::ResourceMax);
        sim.state.player.resource = (sim.state.player.resource + 0.5).min(max);
        if moon.is_multiple_of(45) {
            multiply_seeds(sim);
        }
    }

    fn dash_ended(&self, sim: &mut Sim) {
        let pos = sim.state.player.pos;
        let boost = sim.plant_boost(pos);
        let blast = Blast {
            radius: 3.8 * sim.state.player.stats.get(Stat::AreaSize),
            damage: sim.player_damage(1.6) * boost,
            flavour: Flavour::Nature,
            source: Source::Skill(ROOTSTEP),
            chain: ProcChain::root(1.0),
            status: Some(StatusHit::new(StatusKind::Root, 1.6, 1.0)),
            knockback: 0.0,
            can_crit: true,
        };
        sim.explode(pos + Vec3::Y * 0.4, &blast);
    }

    fn enemy_killed(&self, sim: &mut Sim, pos: Vec3) {
        // One patch per spot: a crowd dying together should not use up the field budget.
        let covered = sim
            .state
            .fields
            .iter()
            .any(|(_, f)| f.fertile && f.contains(pos, -1.0));
        if covered {
            return;
        }
        let ground = sim.place.ground(pos, 0.3, 0.5).y;
        let at = Vec3::new(pos.x, ground, pos.z);
        let mut f = Field::new(
            FieldKind::FertilePatch,
            Side::Player,
            at,
            3.5,
            12.0,
            Source::Passive,
        );
        f.fertile = true;
        sim.spawn_field(f);
    }

    fn plant_burst(&self, sim: &mut Sim, pos: Vec3, generation: u8) {
        if sim.state.player.empowered == 0 || generation >= MAX_GENERATION {
            return;
        }
        let turn = sim.state.rng.skill.range(0.0, std::f32::consts::TAU);
        for i in 0..2 {
            let out = forward(turn + i as f32 * std::f32::consts::PI);
            let mut p = seed(sim, pos + Vec3::Y * 0.4, out * 4.0 + Vec3::Y * 7.0, 0.7);
            p.source = Source::Skill(MOON);
            p.gravity = 20.0;
            p.generation = generation + 1;
            p.chain = ProcChain::root(0.5);
            sim.spawn_projectile(p);
        }
    }
}

fn seed(sim: &Sim, pos: Vec3, vel: Vec3, power: f32) -> Projectile {
    let mut p = Projectile::new(
        ProjectileKind::Seed,
        Side::Player,
        pos,
        vel,
        Source::Skill(Skill::Primary),
    );
    p.gravity = 4.0;
    p.damage = sim.player_damage(0.9) * power;
    p.flavour = Flavour::Nature;
    p.can_crit = true;
    p.knockback = 1.0;
    p.plants = true;
    p.burst = Some(Burst {
        radius: 2.4 * sim.state.player.stats.get(Stat::AreaSize),
        damage: sim.player_damage(1.3) * power,
        coefficient: 0.5,
    });
    p
}

fn fire_seed(sim: &mut Sim, cast: &Cast) {
    let speed = 55.0 * sim.state.player.stats.get(Stat::ProjectileSpeed);
    let (origin, dir) = (sim.state.player.eye(), sim.state.player.aim());
    // A slight fan keeps a burst from stacking on one spot, so germination covers ground.
    let wobble = sim.state.rng.skill.range(-0.008, 0.008);
    let mut p = seed(sim, origin, rotate_y(dir, wobble) * speed, cast.power);
    p.source = cast.source;
    p.chain = cast.chain;
    sim.spawn_projectile(p);
}

/// Bursts ripple outward from the caster so that a full field reads as a chain, not one flash.
fn germinate(sim: &mut Sim, cast: &Cast) {
    let me = sim.state.player.pos;
    let mut planted: Vec<_> = sim
        .state
        .projectiles
        .iter()
        .filter(|(_, p)| p.planted && p.side == Side::Player && p.fuse.is_none())
        .map(|(id, p)| (p.pos.distance(me), id))
        .collect();
    planted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut spent = 0.0;
    for (i, (_, id)) in planted.iter().enumerate() {
        let fed = sim.state.player.resource - spent >= SAP_PER_SEED;
        if fed {
            spent += SAP_PER_SEED;
        }
        let Some(p) = sim.state.projectiles.get_mut(*id) else {
            continue;
        };
        p.fuse = Some((i as u32 * 2).min(24));
        p.source = cast.source;
        if let Some(b) = &mut p.burst {
            b.damage *= cast.power * if fed { 1.4 } else { 1.0 };
            b.radius *= if fed { 1.25 } else { 1.0 };
        }
    }
    sim.spend_resource(spent);
}

fn bloom(sim: &Sim, pos: Vec3, delay: f32, power: f32) -> Field {
    let mut f = Field::new(
        FieldKind::WildBloom,
        Side::Player,
        pos,
        1.0,
        delay,
        Source::Skill(BLOOM),
    );
    f.plant = true;
    f.chain = ProcChain::root(0.8);
    f.burst = Some(Burst {
        radius: 3.2 * sim.state.player.stats.get(Stat::AreaSize),
        damage: sim.player_damage(2.0) * power * sim.plant_boost(pos),
        coefficient: 0.8,
    });
    f
}

fn wild_bloom(sim: &mut Sim, cast: &Cast) {
    let center = sim.aim_point(32.0);
    for i in 0..5 {
        let out = if i == 0 {
            Vec3::ZERO
        } else {
            forward(i as f32 * std::f32::consts::FRAC_PI_2) * 2.8
        };
        let mut pos = center + out;
        pos.y = sim.place.ground(pos + Vec3::Y * 0.5, 0.2, 1.0).y;
        let f = bloom(sim, pos, 0.55 + i as f32 * 0.12, cast.power);
        sim.spawn_field(f);
    }
}

fn thorn_ring(sim: &mut Sim, cast: &Cast) {
    let pos = sim.state.player.pos;
    let radius = 3.4 * sim.state.player.stats.get(Stat::AreaSize);
    let mut f = Field::new(
        FieldKind::ThornRing,
        Side::Player,
        pos,
        radius,
        6.0,
        cast.source,
    );
    f.follow = Follow::Player;
    f.blocks_projectiles = true;
    f.pulse = 15;
    f.damage = sim.player_damage(0.5) * cast.power * sim.plant_boost(pos);
    f.chain = ProcChain::root(0.25);
    sim.spawn_field(f);
    sim.state.player.add_buff(crate::player::Buff {
        source: cast.source,
        stat: Stat::Armour,
        op: StatOp::Add,
        amount: 40.0,
        ticks: ticks(6.0),
    });
}

fn multiply_seeds(sim: &mut Sim) {
    let mut parents: Vec<Projectile> = sim
        .state
        .projectiles
        .iter()
        .filter(|(_, p)| p.planted && p.plants && p.fuse.is_none() && p.generation < MAX_GENERATION)
        .map(|(_, p)| *p)
        .collect();
    parents.sort_by_key(|p| p.serial);
    for parent in parents.into_iter().take(MOON_SEEDS) {
        let turn = sim.state.rng.skill.range(0.0, std::f32::consts::TAU);
        let mut p = parent;
        p.pos = flat(parent.pos + forward(turn) * 1.6);
        p.pos.y = sim
            .place
            .ground(p.pos + Vec3::Y * (parent.pos.y + 0.5), 0.1, 0.5)
            .y
            + 0.05;
        p.stuck = None;
        p.generation += 1;
        p.source = Source::Skill(MOON);
        sim.spawn_projectile(p);
    }
}
