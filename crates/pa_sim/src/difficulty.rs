//! Difficulty levels. Each adds a mechanic on top of the previous one.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    HarvestFair,
    #[default]
    Autumn,
    EarlyFrost,
    HardWinter,
    LastLeaf,
}

pub struct DifficultyDef {
    pub name: &'static str,
    pub description: &'static str,
    pub enemy_damage: f32,
    pub enemy_health: f32,
    /// Speed at which threat rises with time.
    pub threat_rate: f32,
    /// Elites appear in the first region.
    pub early_elites: bool,
    /// Enemies throw blades when they die.
    pub death_retaliation: bool,
    pub healing: f32,
    pub boss_extra_moves: bool,
    /// Only one merchant will deal with the player in a whole run.
    pub single_merchant: bool,
}

const AUTUMN: DifficultyDef = DifficultyDef {
    name: "Autumn",
    description: "The season as it is meant to be.",
    enemy_damage: 1.0,
    enemy_health: 1.0,
    threat_rate: 1.0,
    early_elites: false,
    death_retaliation: false,
    healing: 1.0,
    boss_extra_moves: false,
    single_merchant: false,
};

static DIFFICULTIES: [DifficultyDef; 5] = [
    DifficultyDef {
        name: "Harvest Fair",
        description: "Enemies hit softer and the season turns slowly.",
        enemy_damage: 0.7,
        enemy_health: 0.9,
        threat_rate: 0.75,
        ..AUTUMN
    },
    AUTUMN,
    DifficultyDef {
        name: "Early Frost",
        description: "Elite enemies roam from the first region on.",
        threat_rate: 1.15,
        early_elites: true,
        ..AUTUMN
    },
    DifficultyDef {
        name: "Hard Winter",
        description: "Early Frost, and the fallen throw blades as they die.",
        enemy_damage: 1.1,
        threat_rate: 1.3,
        early_elites: true,
        death_retaliation: true,
        ..AUTUMN
    },
    DifficultyDef {
        name: "Last Leaf",
        description: "Hard Winter, with half the healing, fiercer bosses and a single merchant in the whole run.",
        enemy_damage: 1.2,
        enemy_health: 1.1,
        threat_rate: 1.45,
        early_elites: true,
        death_retaliation: true,
        healing: 0.5,
        boss_extra_moves: true,
        single_merchant: true,
    },
];

impl Difficulty {
    pub const ALL: [Difficulty; 5] = [
        Self::HarvestFair,
        Self::Autumn,
        Self::EarlyFrost,
        Self::HardWinter,
        Self::LastLeaf,
    ];

    pub fn def(self) -> &'static DifficultyDef {
        &DIFFICULTIES[self as usize]
    }
}
