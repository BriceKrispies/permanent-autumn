//! The vocabulary items are written in. An item that cannot be expressed needs a new word here, never a special
//! case elsewhere.

use serde::{Deserialize, Serialize};

use crate::ally::AllyKind;
use crate::events::Flavour;
use crate::field::FieldKind;
use crate::items::Rarity;
use crate::projectile::ProjectileKind;
use crate::stats::{Stacking, Stat, StatOp};
use crate::status::StatusKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Trigger {
    /// Whenever the rule's cooldown has run out and its conditions hold.
    Timer,
    /// A basic attack was released.
    Attack,
    Hit,
    Crit,
    ProjectileCreated,
    ProjectileImpact,
    AbilityUsed,
    /// Every metre travelled on foot.
    Moved,
    Jump,
    Landed,
    Dash,
    DamageTaken,
    /// The player would have died.
    LethalDamage,
    Healed,
    ShieldBreak,
    Kill,
    StatusApplied,
    ItemGained,
    ResourceSpent,
    ResourceGained,
    CoinsGained,
    /// A shield gained some health.
    ShieldGained,
    /// An ability's charge came back.
    AbilityReady,
    /// An ally was summoned.
    AllySpawned,
    /// A player projectile stuck to the ground or to an enemy.
    ProjectilePlanted,
    /// A field, vortex or patch, was created.
    FieldCreated,
    /// An explosion went off.
    Burst,
    /// Coins were paid to a merchant, shrine or other site.
    CoinsSpent,
    /// An objective site was cleared or a challenge was won.
    SiteCleared,
}

pub const TRIGGER_COUNT: usize = Trigger::SiteCleared as usize + 1;

impl Trigger {
    /// Triggers caused by a damage instance roll against its proc coefficient; the rest happen or do not.
    pub fn uses_coefficient(self) -> bool {
        matches!(
            self,
            Trigger::Hit | Trigger::Crit | Trigger::ProjectileImpact | Trigger::StatusApplied
        )
    }

    /// Triggers that use up something finite and so may fire the same rule again within a chain.
    pub fn is_self_limiting(self) -> bool {
        self == Trigger::Kill
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condition {
    Always,
    Moving,
    /// Standing still for at least this many seconds.
    StationaryFor(f32),
    Airborne,
    Sprinting,
    HealthBelow(f32),
    HealthAbove(f32),
    Shielded,
    /// The event was a critical hit.
    WasCritical,
    /// Part of the event had no effect, such as healing past full health.
    Overflowing,
    /// The event came from the primary attack.
    FromPrimary,
    /// The event came from a skill rather than from an item, ally or status.
    FromSkill,
    TargetHas(StatusKind),
    TargetAfflicted,
    TargetElite,
    /// The target of the event is a boss.
    TargetBoss,
    /// The event came from an item's rule, such as an explosion or projectile an item made.
    FromItem,
    /// The event came from an ally.
    FromAlly,
}

/// What a magnitude is measured in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Basis {
    Flat,
    PlayerDamage,
    MaxHealth,
    /// The size of the triggering event: damage dealt or taken, health restored, resource spent.
    EventAmount,
    /// The part of the event that had no effect, such as healing past full health.
    EventExcess,
}

#[derive(Clone, Copy, Debug)]
pub struct Amount {
    pub basis: Basis,
    pub scale: Stacking,
}

impl Amount {
    pub const NONE: Amount = Amount::flat(Stacking::ZERO);

    pub const fn new(basis: Basis, scale: Stacking) -> Amount {
        Amount { basis, scale }
    }

    pub const fn flat(scale: Stacking) -> Amount {
        Amount {
            basis: Basis::Flat,
            scale,
        }
    }

    pub const fn damage(scale: Stacking) -> Amount {
        Amount {
            basis: Basis::PlayerDamage,
            scale,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StatusSpec {
    pub kind: StatusKind,
    pub seconds: Stacking,
    pub power: Amount,
}

/// How spawned projectiles leave the point of the event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spread {
    /// Evenly around the horizon.
    Radial,
    /// Fanned around the direction of the event, with this many radians between neighbours.
    Fan(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct ProjectileSpec {
    pub kind: ProjectileKind,
    pub count: Stacking,
    pub damage: Amount,
    pub speed: f32,
    pub gravity: f32,
    pub spread: Spread,
    /// Turn rate toward enemies in radians per second.
    pub homing: f32,
    pub pierce: Stacking,
    pub flavour: Flavour,
    pub coefficient: f32,
    pub status: Option<StatusSpec>,
}

impl ProjectileSpec {
    pub const NEW: ProjectileSpec = ProjectileSpec {
        kind: ProjectileKind::Thorn,
        count: Stacking::ONE,
        damage: Amount::NONE,
        speed: 24.0,
        gravity: 0.0,
        spread: Spread::Radial,
        homing: 0.0,
        pierce: Stacking::ZERO,
        flavour: Flavour::Nature,
        coefficient: 0.5,
        status: None,
    };
}

#[derive(Clone, Copy, Debug)]
pub struct BlastSpec {
    pub radius: Stacking,
    pub damage: Amount,
    pub flavour: Flavour,
    pub coefficient: f32,
    pub knockback: f32,
    pub status: Option<StatusSpec>,
}

/// A seed set down where an event happened. It takes root, and bursts once its life runs out or sooner when ripened.
#[derive(Clone, Copy, Debug)]
pub struct SowSpec {
    /// Seeds set down at once, spread a little apart.
    pub count: Stacking,
    pub radius: Stacking,
    pub damage: Amount,
    pub coefficient: f32,
}

/// Planted player projectiles near the event are set to burst after `delay` seconds.
#[derive(Clone, Copy, Debug)]
pub struct RipenSpec {
    pub radius: Stacking,
    pub delay: f32,
    pub damage: Amount,
    pub coefficient: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FieldSpec {
    pub kind: FieldKind,
    pub radius: Stacking,
    pub seconds: Stacking,
    /// Seconds between pulses.
    pub pulse: f32,
    /// Damage to each enemy inside per pulse.
    pub damage: Amount,
    /// Health to the player inside per pulse.
    pub heal: Amount,
    pub status: Option<StatusSpec>,
    /// Travel speed along the direction of the event.
    pub speed: f32,
    /// Speed at which enemies are drawn to the centre, divided by their mass.
    pub pull: f32,
    /// Player projectiles inside are swept along.
    pub carries_projectiles: bool,
    pub coefficient: f32,
}

impl FieldSpec {
    pub const NEW: FieldSpec = FieldSpec {
        kind: FieldKind::SporeCloud,
        radius: Stacking::flat(3.0),
        seconds: Stacking::flat(4.0),
        pulse: 0.5,
        damage: Amount::NONE,
        heal: Amount::NONE,
        status: None,
        speed: 0.0,
        pull: 0.0,
        carries_projectiles: false,
        coefficient: 0.2,
    };
}

#[derive(Clone, Copy, Debug)]
pub enum Effect {
    Projectiles(ProjectileSpec),
    /// Copy the projectile of the event, each copy carrying `damage` of the original.
    SplitProjectile {
        count: Stacking,
        damage: Stacking,
    },
    Explode(BlastSpec),
    ChainLightning {
        targets: Stacking,
        range: f32,
        damage: Amount,
        coefficient: f32,
        status: Option<StatusSpec>,
    },
    /// To the target of the event.
    ApplyStatus(StatusSpec),
    /// Pass the status of the event on to enemies around its target.
    SpreadStatus {
        radius: Stacking,
        targets: Stacking,
        duration: f32,
    },
    Heal(Amount),
    Shield(Amount),
    Summon {
        ally: AllyKind,
        count: Stacking,
        seconds: Stacking,
        damage: Amount,
    },
    Field(FieldSpec),
    /// Seconds off every ability cooldown.
    ReduceCooldowns(Stacking),
    /// Sets down seeds where the event happened, so that items reacting to plants and ripening can use them.
    Sow(SowSpec),
    /// Planted player projectiles near the event burst after a delay.
    Ripen(RipenSpec),
    /// Cast the last basic attack again at this share of its damage.
    RepeatAttack {
        power: Stacking,
    },
    /// Another copy of a recently collected item of this rarity.
    DuplicateRecent {
        rarity: Rarity,
        count: Stacking,
    },
    Buff {
        stat: Stat,
        op: StatOp,
        amount: Stacking,
        seconds: Stacking,
    },
    RestoreResource(Amount),
    Coins(Amount),
    /// The player is fog for a while, and nothing can strike fog.
    Fog {
        seconds: Stacking,
    },
    /// Cancel a lethal blow and return to this share of maximum health. Only meaningful on `LethalDamage`.
    Survive {
        health: Stacking,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub trigger: Trigger,
    pub conditions: &'static [Condition],
    /// Probability before the proc coefficient and luck.
    pub chance: Stacking,
    /// Seconds before the rule may fire again.
    pub cooldown: Stacking,
    /// Times the rule may ever fire in a run.
    pub uses: Option<Stacking>,
    /// Whether the times are counted anew in each region.
    pub renewed: bool,
    /// Acts only on every nth event that would set it off: at `(n, k)`, when the count leaves the rest `k`.
    pub every: (u32, u32),
    pub actions: &'static [Effect],
}

impl Rule {
    pub const NEW: Rule = Rule {
        trigger: Trigger::Timer,
        conditions: &[],
        chance: Stacking::ONE,
        cooldown: Stacking::ZERO,
        uses: None,
        renewed: false,
        every: (1, 0),
        actions: &[],
    };
}
