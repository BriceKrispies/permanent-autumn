//! The Orchard Witch: plants seeds everywhere and makes them go off.

use glam::Vec3;

use super::{
    Cast, CharacterDef, CharacterId, Kit, PassiveDef, ResourceDef, Skill, SkillDef, Unlock,
    WeaponDef, ground_at, transform,
};
use crate::TICK_HZ;
use crate::chain::{ProcChain, Source};
use crate::combat::Blast;
use crate::events::{Flavour, Side};
use crate::field::{Field, FieldKind, Follow};
use crate::math::{flat_distance, forward, rotate_y, ticks};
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
    passive: PassiveDef {
        name: "Fertile Ground",
        sentence: "Defeated enemies leave fertile ground where your plants burst harder.",
        numbers: "Half again as strong, for 12 seconds.",
    },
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
        sentence: "Shoot a seed that stays planted where it lands.",
        numbers: "90% damage on a hit. A seed waits for 12 seconds.",
        anticipation: 0.034,
        release: 0.034,
        recovery: 0.057,
        cooldown: 0.0,
        charges: 1,
        cost: 0.0,
        ammo: 1,
        charge: 0.0,
    },
    secondary: SkillDef {
        name: "Germinate",
        sentence: "Send out a wave that bursts every seed you have planted.",
        numbers: "130% damage each. Every burst drinks 4 Sap to be larger and 40% stronger.",
        anticipation: 0.1,
        release: 0.05,
        recovery: 0.164,
        cooldown: 0.8,
        charges: 1,
        cost: 0.0,
        ammo: 0,
        charge: 0.0,
    },
    abilities: [
        SkillDef {
            name: "Wild Bloom",
            sentence: "Grow five flowers where you aim; they swell and burst.",
            numbers: "200% damage each.",
            anticipation: 0.12,
            release: 0.05,
            recovery: 0.2,
            cooldown: 5.6,
            charges: 1,
            cost: 20.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Thorn Ring",
            sentence: "Raise a ring of thorns that holds back enemies and their shots.",
            numbers: "6 seconds. 60% damage four times a second, and 20 armour for you.",
            anticipation: 0.08,
            release: 0.05,
            recovery: 0.15,
            cooldown: 11.2,
            charges: 1,
            cost: 15.0,
            ammo: 0,
            charge: 0.0,
        },
        SkillDef {
            name: "Rootstep",
            sentence: "Dive underground and burst out ahead in a blast of roots.",
            numbers: "160% damage. Nothing can hurt you below.",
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
            name: "Harvest Moon",
            sentence: "Raise a great moon that rains bursting seeds around you.",
            numbers: "9 seconds, 6 seeds a beat, 130% damage each. Your own seeds inside the ring burst along.",
            anticipation: 0.25,
            release: 0.1,
            recovery: 0.2,
            cooldown: 36.0,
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
/// How far the wave of Germinate runs in a tick, and for how long. Seeds further off burst as it dies away.
const WAVE_STEP: f32 = 1.0;
const WAVE_TICKS: u32 = 24;
const THORN_SECONDS: f32 = 6.0;
const MOON_SECONDS: f32 = 9.0;
const MOON_RADIUS: f32 = 10.0;
/// Ticks between two beats of the moon. On each, what has been planted bursts and new seeds fall; they land well
/// before the next.
const MOON_BEAT: u32 = 45;
/// Seeds a beat, and how many of them fall on enemies inside the ring.
const MOON_SEEDS: usize = 6;
const MOON_AIMED: usize = 3;
const MOON_HEIGHT: f32 = 13.0;
const MOON_FALL: f32 = 30.0;

struct Witch;

impl Kit for Witch {
    fn release(&self, sim: &mut Sim, cast: &Cast) {
        match cast.skill {
            Skill::Primary => fire_seed(sim, cast),
            Skill::Secondary => germinate(sim, cast),
            BLOOM => wild_bloom(sim, cast),
            RING => thorn_ring(sim, cast),
            ROOTSTEP => sim.begin_dash(28.0, 0.27, true),
            MOON => harvest_moon(sim, cast),
            Skill::Ability(_) => {}
        }
    }

    fn tick(&self, sim: &mut Sim) {
        let moon = sim.state.player.empowered;
        let beat = moon > 0 && moon.is_multiple_of(MOON_BEAT);
        // The last tick bursts what the last beat sowed, so that nothing is left when the moon is gone.
        if beat || moon == 1 {
            let reach = moon_radius(sim);
            set_off(sim, reach, Source::Skill(MOON), |_| {});
        }
        if beat {
            rain_seeds(sim);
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

/// Lights the fuse of every planted seed within `reach`, nearest first, so that a full field reads as a chain rippling
/// outward and not as one flash. `feed` may strengthen each burst.
fn set_off(sim: &mut Sim, reach: f32, source: Source, mut feed: impl FnMut(&mut Burst)) {
    let me = sim.state.player.pos;
    let mut planted: Vec<_> = sim
        .state
        .projectiles
        .iter()
        .filter(|(_, p)| p.planted && p.side == Side::Player && p.fuse.is_none())
        .map(|(id, p)| (p.pos.distance(me), id))
        .filter(|(far, _)| *far <= reach)
        .collect();
    planted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut fuse = 0;
    for (far, id) in planted {
        let Some(p) = sim.state.projectiles.get_mut(id) else {
            continue;
        };
        fuse = ((far / WAVE_STEP) as u32).max(fuse + 1).min(WAVE_TICKS);
        p.fuse = Some(fuse);
        p.source = source;
        if let Some(b) = &mut p.burst {
            feed(b);
        }
    }
}

/// The wave runs out whether or not a seed is planted: it shows what the press does, and what it had to work with.
fn germinate(sim: &mut Sim, cast: &Cast) {
    let mut wave = Field::new(
        FieldKind::Germination,
        Side::Player,
        sim.state.player.pos,
        0.5,
        WAVE_TICKS as f32 / TICK_HZ as f32,
        cast.source,
    );
    wave.ring = true;
    wave.growth = WAVE_STEP * TICK_HZ as f32;
    sim.spawn_field(wave);
    let sap = sim.state.player.resource;
    let mut spent = 0.0;
    set_off(sim, f32::INFINITY, cast.source, |b| {
        let fed = sap - spent >= SAP_PER_SEED;
        if fed {
            spent += SAP_PER_SEED;
            b.radius *= 1.25;
        }
        b.damage *= cast.power * if fed { 1.4 } else { 1.0 };
    });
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
        THORN_SECONDS,
        cast.source,
    );
    f.follow = Follow::Player;
    f.blocks_projectiles = true;
    // Pushes outward, harder than anything but a boss walks.
    f.pull = -27.0;
    f.pulse = 15;
    f.damage = sim.player_damage(0.6) * cast.power * sim.plant_boost(pos);
    f.chain = ProcChain::root(0.25);
    sim.spawn_field(f);
    sim.state.player.add_buff(crate::player::Buff {
        source: cast.source,
        stat: Stat::Armour,
        op: StatOp::Add,
        amount: 20.0,
        ticks: ticks(THORN_SECONDS),
    });
}

fn moon_radius(sim: &Sim) -> f32 {
    MOON_RADIUS * sim.state.player.stats.get(Stat::AreaSize)
}

/// The moon follows the Witch: a ring on the ground shows where its seeds fall. `Kit::tick` keeps its beat, and the
/// first one comes in the tick of the cast.
fn harvest_moon(sim: &mut Sim, cast: &Cast) {
    transform(sim, MOON, MOON_SECONDS);
    let mut f = Field::new(
        FieldKind::HarvestMoon,
        Side::Player,
        sim.state.player.pos,
        moon_radius(sim),
        MOON_SECONDS,
        cast.source,
    );
    f.follow = Follow::Player;
    sim.spawn_field(f);
}

/// One beat's seeds: some straight onto the nearest enemies in the ring, the rest anywhere in it.
fn rain_seeds(sim: &mut Sim) {
    let me = sim.state.player.pos;
    let reach = moon_radius(sim);
    let mut targets: Vec<(f32, Vec3)> = sim
        .state
        .enemies
        .iter()
        .filter(|(_, e)| e.health > 0.0 && !e.invulnerable())
        .map(|(_, e)| (flat_distance(e.pos, me), e.pos))
        .filter(|(far, _)| *far <= reach)
        .collect();
    targets.sort_by(|a, b| a.0.total_cmp(&b.0));
    for i in 0..MOON_SEEDS {
        let rng = &mut sim.state.rng.skill;
        let (turn, far) = (
            rng.range(0.0, std::f32::consts::TAU),
            rng.range(0.06, 0.9).sqrt(),
        );
        let to = if i < MOON_AIMED && !targets.is_empty() {
            targets[i % targets.len()].1
        } else {
            me + forward(turn) * far * reach
        };
        let low = ground_at(sim, to + Vec3::Y) + Vec3::Y * 0.5;
        // Under a roof or a bough they fall from just below it.
        let height = sim
            .place
            .raycast(low, Vec3::Y, MOON_HEIGHT)
            .map_or(MOON_HEIGHT, |hit| (hit.distance - 0.3).max(0.5));
        let mut p = seed(sim, low + Vec3::Y * height, Vec3::NEG_Y * MOON_FALL, 1.0);
        p.source = Source::Skill(MOON);
        p.gravity = 0.0;
        p.chain = ProcChain::root(0.5);
        sim.spawn_projectile(p);
    }
}
