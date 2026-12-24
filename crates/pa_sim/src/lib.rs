//! The game as a deterministic fixed-step function. See docs/ARCHITECTURE.md.

pub mod action;
pub mod ally;
pub mod boss;
pub mod chain;
pub mod character;
pub mod collide;
pub mod combat;
pub mod dev;
pub mod difficulty;
pub mod director;
pub mod effects;
pub mod enemy;
pub mod events;
pub mod field;
pub mod ids;
pub mod input;
pub mod items;
pub mod legacy;
pub mod math;
pub mod nav;
pub mod pickup;
pub mod player;
pub mod projectile;
pub mod rules;
pub mod save;
pub mod sim;
pub mod sites;
pub mod state;
pub mod stats;
pub mod status;
pub mod streak;

pub use action::{Action, ActionKind, Phase};
pub use boss::BossId;
pub use chain::Source;
pub use character::{CharacterId, Skill};
pub use difficulty::Difficulty;
pub use enemy::{EliteKind, EnemyKind};
pub use events::SimEvent;
pub use ids::{EntityId, Pool};
pub use input::{Buttons, Command, Input};
pub use items::ItemId;
pub use legacy::Legacy;
pub use save::SaveError;
pub use sim::Sim;
pub use state::{RunConfig, RunPhase, SimState};

/// Simulation steps per second.
pub const TICK_HZ: u32 = 60;
pub const DT: f32 = 1.0 / TICK_HZ as f32;
