//! What each projectile, ally and field looks like. One row per kind; the tests walk every kind.

use pa_render::ParticleKind as K;
use pa_sim::ally::AllyKind;
use pa_sim::field::FieldKind;
use pa_sim::projectile::ProjectileKind;
use pa_sim::{CharacterId, Skill};

/// How a projectile ends where it lands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Impact {
    Leaves,
    Chips,
    Frost,
    Embers,
    Crumbs,
    Wisp,
    Petals,
    Feathers,
    Cut,
    Splash,
}

/// Bits a projectile sheds along its flight: kind, size, additive share and how fast they fall.
#[derive(Clone, Copy)]
pub struct Shed {
    pub kind: K,
    pub size: f32,
    pub additive: f32,
    pub fall: f32,
}

/// How a projectile is drawn.
#[derive(Clone, Copy)]
pub struct Look {
    pub model: &'static str,
    pub scale: f32,
    pub trail: [f32; 4],
    /// Trail width against the usual.
    pub width: f32,
    pub glow: f32,
    pub spin: f32,
    /// Strength of the light it carries; 0 for none.
    pub light: f32,
    pub shed: Option<Shed>,
    pub impact: Impact,
}

#[cfg(test)]
pub const PROJECTILES: [ProjectileKind; 16] = [
    ProjectileKind::Seed,
    ProjectileKind::Thorn,
    ProjectileKind::PoisonFragment,
    ProjectileKind::RottenApple,
    ProjectileKind::StrawBlade,
    ProjectileKind::HayBale,
    ProjectileKind::PumpkinBomb,
    ProjectileKind::Arrow,
    ProjectileKind::IceShard,
    ProjectileKind::Ember,
    ProjectileKind::Loaf,
    ProjectileKind::Wisp,
    ProjectileKind::Petal,
    ProjectileKind::Crescent,
    ProjectileKind::Splinter,
    ProjectileKind::Crow,
];

pub fn projectile_look(k: ProjectileKind) -> Look {
    let shed = |kind, size, additive, fall| {
        Some(Shed {
            kind,
            size,
            additive,
            fall,
        })
    };
    let l = |model, scale, trail, width, glow, spin, light, shed, impact| Look {
        model,
        scale,
        trail,
        width,
        glow,
        spin,
        light,
        shed,
        impact,
    };
    use ProjectileKind as P;
    match k {
        P::Seed => l(
            "proj_seed",
            1.25,
            crate::fx::LEAF,
            1.0,
            1.0,
            0.0,
            0.35,
            shed(K::OvalLeaf, 0.05, 0.0, 0.8),
            Impact::Leaves,
        ),
        P::Thorn => l(
            "proj_thorn",
            1.0,
            [0.60, 0.85, 0.36, 1.0],
            0.8,
            0.4,
            0.0,
            0.0,
            None,
            Impact::Chips,
        ),
        P::PoisonFragment => l(
            "proj_poison_fragment",
            1.0,
            [0.62, 0.84, 0.22, 1.0],
            1.0,
            0.6,
            9.0,
            0.3,
            shed(K::Glow, 0.05, 0.6, -0.6),
            Impact::Splash,
        ),
        P::RottenApple => l(
            "proj_rotten_apple",
            1.0,
            [0.62, 0.70, 0.22, 0.8],
            1.2,
            0.2,
            7.0,
            0.0,
            shed(K::Puff, 0.07, 0.0, 0.4),
            Impact::Splash,
        ),
        P::StrawBlade => l(
            "proj_straw_blade",
            1.0,
            [0.98, 0.80, 0.36, 0.9],
            0.9,
            0.2,
            16.0,
            0.0,
            shed(K::Petal, 0.05, 0.0, 1.0),
            Impact::Crumbs,
        ),
        P::HayBale => l(
            "proj_hay_bale",
            1.0,
            [0.90, 0.72, 0.34, 0.5],
            1.4,
            0.0,
            5.0,
            0.0,
            shed(K::Petal, 0.07, 0.0, 1.4),
            Impact::Crumbs,
        ),
        P::PumpkinBomb => l(
            "proj_pumpkin_bomb",
            1.0,
            [1.0, 0.56, 0.18, 1.0],
            1.4,
            0.7,
            6.0,
            0.4,
            shed(K::Glow, 0.07, 1.0, 1.2),
            Impact::Embers,
        ),
        P::Arrow => l(
            "proj_arrow",
            1.5,
            [0.96, 0.90, 0.74, 0.8],
            0.55,
            0.0,
            0.0,
            0.0,
            None,
            Impact::Chips,
        ),
        P::IceShard => l(
            "proj_ice_shard",
            1.0,
            [0.66, 0.90, 1.0, 1.0],
            0.9,
            0.5,
            0.0,
            0.3,
            shed(K::Spark, 0.08, 0.8, 0.0),
            Impact::Frost,
        ),
        P::Ember => l(
            "proj_ember",
            1.0,
            [1.0, 0.52, 0.14, 1.0],
            1.3,
            1.0,
            5.0,
            0.6,
            shed(K::Glow, 0.05, 1.0, 1.6),
            Impact::Embers,
        ),
        P::Loaf => l(
            "proj_loaf",
            1.0,
            [0.92, 0.72, 0.42, 0.7],
            1.0,
            0.0,
            6.0,
            0.0,
            shed(K::Petal, 0.045, 0.0, 1.5),
            Impact::Crumbs,
        ),
        P::Wisp => l(
            "proj_wisp",
            1.0,
            [1.0, 0.90, 0.52, 1.0],
            1.3,
            1.0,
            0.0,
            0.5,
            shed(K::Glow, 0.07, 1.0, -0.5),
            Impact::Wisp,
        ),
        P::Petal => l(
            "proj_petal",
            1.0,
            [1.0, 0.72, 0.82, 0.9],
            0.8,
            0.3,
            5.0,
            0.0,
            shed(K::Petal, 0.05, 0.1, 0.7),
            Impact::Petals,
        ),
        P::Crescent => l(
            "proj_crescent",
            1.6,
            [0.55, 1.0, 0.90, 1.0],
            2.2,
            0.6,
            0.0,
            0.4,
            None,
            Impact::Cut,
        ),
        P::Splinter => l(
            "proj_splinter",
            1.0,
            [0.80, 0.60, 0.35, 0.8],
            0.6,
            0.0,
            12.0,
            0.0,
            None,
            Impact::Chips,
        ),
        P::Crow => l(
            "proj_crow",
            1.2,
            [0.30, 0.24, 0.38, 0.8],
            1.0,
            0.0,
            0.0,
            0.0,
            shed(K::Petal, 0.05, 0.0, 1.2),
            Impact::Feathers,
        ),
    }
}

/// Colour of a skill at the hands, and what flies from them.
pub fn skill_look(hero: CharacterId, skill: Skill) -> ([f32; 4], K) {
    use CharacterId as C;
    use Skill::{Ability, Primary, Secondary};
    match (hero, skill) {
        (C::OrchardWitch, Primary) => (crate::fx::LEAF, K::Glow),
        (C::OrchardWitch, Secondary) => ([0.80, 1.0, 0.36, 1.0], K::OvalLeaf),
        (C::OrchardWitch, Ability(0)) => ([1.0, 0.62, 0.78, 1.0], K::Petal),
        (C::OrchardWitch, Ability(1)) => ([0.50, 0.76, 0.30, 1.0], K::Streak),
        (C::OrchardWitch, Ability(2)) => ([0.78, 0.54, 0.32, 1.0], K::Puff),
        (C::OrchardWitch, Ability(_)) => ([0.80, 0.90, 1.0, 1.0], K::Spark),
        (C::Reaper, Primary) => ([0.78, 1.0, 0.94, 1.0], K::Streak),
        (C::Reaper, Secondary) => ([1.0, 0.94, 0.80, 1.0], K::Streak),
        (C::Reaper, Ability(0)) => ([0.55, 1.0, 0.90, 1.0], K::Streak),
        (C::Reaper, Ability(1)) => ([0.42, 0.80, 0.72, 1.0], K::OvalLeaf),
        (C::Reaper, Ability(2)) => ([0.98, 0.80, 0.36, 1.0], K::Streak),
        (C::Reaper, Ability(_)) => ([0.95, 0.36, 0.34, 1.0], K::Spark),
        (C::Huntsman, Primary) => ([0.96, 0.90, 0.74, 1.0], K::Streak),
        (C::Huntsman, Secondary) => ([1.0, 0.96, 0.62, 1.0], K::Spark),
        (C::Huntsman, Ability(0)) => ([0.90, 0.62, 0.32, 1.0], K::Petal),
        (C::Huntsman, Ability(1)) => ([1.0, 0.58, 0.26, 1.0], K::MapleLeaf),
        (C::Huntsman, Ability(2)) => ([0.98, 0.72, 0.80, 1.0], K::Petal),
        (C::Huntsman, Ability(_)) => ([0.62, 0.96, 0.96, 1.0], K::Glow),
        (C::Scarecrow, Primary) => ([0.60, 0.48, 0.80, 1.0], K::Petal),
        (C::Scarecrow, Secondary) => ([0.92, 0.54, 0.28, 1.0], K::Streak),
        (C::Scarecrow, Ability(0)) => ([0.52, 0.42, 0.74, 1.0], K::Petal),
        (C::Scarecrow, Ability(1)) => ([0.98, 0.80, 0.40, 1.0], K::Petal),
        (C::Scarecrow, Ability(2)) => ([0.66, 0.60, 0.78, 1.0], K::Puff),
        (C::Scarecrow, Ability(_)) => ([0.70, 0.40, 0.94, 1.0], K::Glow),
    }
}

/// The colour that marks what is on the player's side.
pub const TEAL: [f32; 4] = [0.30, 0.86, 0.78, 1.0];
pub const RED_INK: [f32; 4] = [0.86, 0.16, 0.12, 1.0];

#[cfg(test)]
pub const ALLIES: [AllyKind; 4] = [
    AllyKind::PumpkinImp,
    AllyKind::Fox,
    AllyKind::Hound,
    AllyKind::Effigy,
];

pub struct AllyLook {
    pub model: &'static str,
    pub scale: f32,
    /// Colour of its arrival and farewell.
    pub aura: [f32; 4],
    /// What flies up when it arrives or goes.
    pub bit: K,
}

pub fn ally_look(k: AllyKind) -> AllyLook {
    match k {
        AllyKind::PumpkinImp => AllyLook {
            model: "ally_pumpkin_imp",
            scale: 1.0,
            aura: [1.0, 0.56, 0.18, 1.0],
            bit: K::Glow,
        },
        AllyKind::Fox => AllyLook {
            model: "ally_fox",
            scale: 1.0,
            aura: [1.3, 0.62, 0.28, 1.0],
            bit: K::MapleLeaf,
        },
        AllyKind::Hound => AllyLook {
            model: "ally_hound",
            scale: 1.0,
            aura: [0.62, 0.96, 0.96, 1.0],
            bit: K::Glow,
        },
        AllyKind::Effigy => AllyLook {
            model: "ally_effigy",
            scale: 1.0,
            aura: [0.98, 0.80, 0.40, 1.0],
            bit: K::Petal,
        },
    }
}

/// How a field's air moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Cloud,
    Spores,
    Puddle,
    Flame,
    Bloom,
    Pollen,
    Thorns,
    Storm,
    Frost,
    Shock,
    Gather,
    Terror,
    Lure,
    Moonlit,
}

#[cfg(test)]
pub const FIELDS: [FieldKind; 16] = [
    FieldKind::SporeCloud,
    FieldKind::PoisonCloud,
    FieldKind::WildBloom,
    FieldKind::ThornRing,
    FieldKind::FertilePatch,
    FieldKind::Vortex,
    FieldKind::RotPuddle,
    FieldKind::FlamePatch,
    FieldKind::FrostPatch,
    FieldKind::ShockRing,
    FieldKind::ThresherStorm,
    FieldKind::Gather,
    FieldKind::Terror,
    FieldKind::Lure,
    FieldKind::Germination,
    FieldKind::HarvestMoon,
];

pub struct FieldLook {
    pub color: [f32; 4],
    /// Edge colour on the player's side; hostile fields are always inked red.
    pub edge: [f32; 4],
    pub style: Style,
    /// Light the field gives off.
    pub light: f32,
}

pub fn field_look(k: FieldKind) -> FieldLook {
    const GOLD: [f32; 4] = [0.96, 0.74, 0.28, 1.0];
    const SILVER: [f32; 4] = [0.86, 0.93, 1.0, 1.0];
    let f = |color, edge, style, light| FieldLook {
        color,
        edge,
        style,
        light,
    };
    match k {
        FieldKind::SporeCloud => f([0.86, 0.62, 0.84, 1.0], TEAL, Style::Spores, 0.0),
        FieldKind::PoisonCloud => f([0.62, 0.80, 0.24, 1.0], TEAL, Style::Cloud, 0.0),
        FieldKind::RotPuddle => f([0.48, 0.58, 0.20, 1.0], TEAL, Style::Puddle, 0.0),
        FieldKind::WildBloom => f([0.98, 0.72, 0.80, 1.0], TEAL, Style::Bloom, 1.2),
        FieldKind::ThornRing => f([0.52, 0.84, 0.36, 1.0], TEAL, Style::Thorns, 0.0),
        FieldKind::FertilePatch => f([0.80, 0.88, 0.36, 1.0], TEAL, Style::Pollen, 0.0),
        FieldKind::Vortex => f([0.96, 0.78, 0.40, 1.0], GOLD, Style::Storm, 0.0),
        FieldKind::FlamePatch => f([1.0, 0.50, 0.14, 1.0], GOLD, Style::Flame, 1.2),
        FieldKind::FrostPatch => f([0.66, 0.90, 1.0, 1.0], TEAL, Style::Frost, 0.4),
        FieldKind::ShockRing => f([1.0, 0.70, 0.30, 1.0], GOLD, Style::Shock, 0.0),
        FieldKind::ThresherStorm => f([0.95, 0.66, 0.28, 1.0], GOLD, Style::Storm, 0.0),
        FieldKind::Gather => f([0.70, 0.95, 0.88, 1.0], TEAL, Style::Gather, 0.5),
        FieldKind::Terror => f([0.58, 0.36, 0.78, 1.0], GOLD, Style::Terror, 0.0),
        FieldKind::Lure => f([0.96, 0.80, 0.40, 1.0], GOLD, Style::Lure, 0.5),
        FieldKind::Germination => f([0.80, 1.0, 0.36, 1.0], TEAL, Style::Pollen, 0.0),
        FieldKind::HarvestMoon => f([0.78, 0.88, 1.0, 1.0], SILVER, Style::Moonlit, 1.6),
        // Arena ground is drawn by `boss_show`.
        _ => f([0.94, 0.84, 0.56, 1.0], GOLD, Style::Pollen, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::snake;
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// A model is there if it was baked, or if the Blender module lists it to be baked.
    fn known(name: &str) -> bool {
        let baked = root()
            .join("assets/models")
            .join(format!("{name}.glb"))
            .exists();
        let listed = std::fs::read_to_string(root().join("assets_src/blender/projectiles.py"))
            .is_ok_and(|t| t.contains(&format!("\"{name}\":")));
        baked || listed
    }

    #[test]
    fn every_projectile_has_a_model() {
        for k in PROJECTILES {
            let l = projectile_look(k);
            assert!(known(l.model), "{k:?} names {}", l.model);
        }
    }

    #[test]
    fn every_ally_has_a_model_named_after_it() {
        for k in ALLIES {
            let l = ally_look(k);
            assert_eq!(l.model, format!("ally_{}", snake(&format!("{k:?}"))));
            assert!(known(l.model), "{k:?} names {}", l.model);
        }
    }

    #[test]
    fn every_field_has_a_look() {
        for k in FIELDS {
            assert!(field_look(k).color[3] > 0.0, "{k:?}");
        }
    }
}
