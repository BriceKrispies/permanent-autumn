//! What happened during a tick. Presentation derives sound, particles, animation cues and HUD feedback from these;
//! dropping them all changes nothing in the simulation.

use glam::Vec3;
use pa_world::{SiteKind, Surface};
use serde::{Deserialize, Serialize};

use crate::ally::AllyKind;
use crate::boss::BossId;
use crate::chain::Source;
use crate::character::Skill;
use crate::director::Pacing;
use crate::enemy::{EliteKind, EnemyKind};
use crate::field::FieldKind;
use crate::ids::EntityId;
use crate::items::ItemId;
use crate::pickup::PickupKind;
use crate::player::DashStyle;
use crate::projectile::ProjectileKind;
use crate::status::StatusKind;
use crate::streak::{Feat, Tier};

/// The look and sound of damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flavour {
    Physical,
    Nature,
    Fire,
    Poison,
    Frost,
    Lightning,
    Sound,
    Wind,
    Arcane,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Player,
    Enemy,
}

/// Anything that can carry a status or be struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActorRef {
    Player,
    Enemy(EntityId),
    Ally(EntityId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DenyReason {
    Cooldown,
    Resource,
    Coins,
    Locked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SimEvent {
    // Player movement
    Jumped {
        pos: Vec3,
        midair: bool,
    },
    Landed {
        pos: Vec3,
        speed: f32,
        surface: Surface,
    },
    Footstep {
        pos: Vec3,
        surface: Surface,
        wet: bool,
        sprinting: bool,
    },
    /// A dash began from `from` along `dir`, drawn in the way `style` says.
    Dashed {
        from: Vec3,
        dir: Vec3,
        style: DashStyle,
    },
    /// The player fell out of the world and was put back.
    Recovered {
        pos: Vec3,
    },

    // Player skills
    SkillStarted {
        skill: Skill,
    },
    SkillReleased {
        skill: Skill,
        origin: Vec3,
        dir: Vec3,
        echo: bool,
    },
    SkillDenied {
        skill: Skill,
        reason: DenyReason,
    },
    AbilityReady {
        slot: u8,
    },
    AmmoChanged {
        ammo: u32,
        max: u32,
    },
    /// A charged skill's button went down: the draw has begun.
    ChargeStarted {
        skill: Skill,
    },
    /// The button came up: the draw had reached `fraction` of full, and the shot is that strong.
    ChargeReleased {
        skill: Skill,
        fraction: f32,
    },
    /// A melee skill swung. `side` alternates between +1 and -1 from swing to swing, and is 0 for a thrust.
    /// `reach` is how far the blow reaches, in metres, from `origin` along `dir`.
    MeleeSwing {
        skill: Skill,
        side: i8,
        origin: Vec3,
        dir: Vec3,
        reach: f32,
    },
    /// The player turned into fog.
    FogBegan {
        seconds: f32,
    },
    /// A skill with a transformed state began it, for `seconds`.
    Transformed {
        skill: Skill,
        seconds: f32,
    },

    // Combat
    ProjectileSpawned {
        id: EntityId,
        kind: ProjectileKind,
        side: Side,
        pos: Vec3,
        vel: Vec3,
    },
    /// A player's shot struck the upper body of `target` and found its weak point.
    WeakPointHit {
        pos: Vec3,
        target: EntityId,
    },
    ProjectileHit {
        id: EntityId,
        kind: ProjectileKind,
        side: Side,
        pos: Vec3,
        normal: Vec3,
        actor: Option<ActorRef>,
    },
    ProjectilePlanted {
        id: EntityId,
        kind: ProjectileKind,
        pos: Vec3,
    },
    ProjectileBlocked {
        kind: ProjectileKind,
        pos: Vec3,
    },
    FieldSpawned {
        id: EntityId,
        kind: FieldKind,
        side: Side,
        pos: Vec3,
        radius: f32,
    },
    FieldEnded {
        kind: FieldKind,
        pos: Vec3,
    },
    Explosion {
        pos: Vec3,
        radius: f32,
        flavour: Flavour,
        side: Side,
        source: Source,
    },
    ChainLightning {
        points: Vec<Vec3>,
        source: Source,
    },
    EnemyHurt {
        id: EntityId,
        pos: Vec3,
        amount: f32,
        critical: bool,
        flavour: Flavour,
        source: Source,
        killed: bool,
        /// Links in the chain of effects that led here; 0 is the player's own attack.
        depth: u8,
    },
    EnemyDied {
        id: EntityId,
        kind: EnemyKind,
        elite: Option<EliteKind>,
        pos: Vec3,
        flavour: Flavour,
        source: Source,
    },
    EnemyShieldBroken {
        id: EntityId,
        pos: Vec3,
    },
    EnemyBlocked {
        id: EntityId,
        pos: Vec3,
    },
    StatusApplied {
        actor: ActorRef,
        kind: StatusKind,
        pos: Vec3,
    },
    PlayerHurt {
        amount: f32,
        absorbed: f32,
        flavour: Flavour,
        source: Source,
        direction: Vec3,
    },
    PlayerHealed {
        amount: f32,
        excess: f32,
        source: Source,
    },
    ShieldGained {
        amount: f32,
    },
    ShieldBroken {
        pos: Vec3,
    },
    LethalSurvived {
        pos: Vec3,
        item: ItemId,
    },
    PlayerDied {
        pos: Vec3,
        source: Source,
    },

    // Enemies and allies
    /// The ground opens (or leaves gather) here before the enemy can act.
    SpawnEffect {
        pos: Vec3,
        kind: EnemyKind,
        seconds: f32,
    },
    EnemySpawned {
        id: EntityId,
        kind: EnemyKind,
        elite: Option<EliteKind>,
        pos: Vec3,
    },
    EnemyAttackStarted {
        id: EntityId,
        kind: EnemyKind,
        attack: u8,
        pos: Vec3,
    },
    EnemyAttackReleased {
        id: EntityId,
        kind: EnemyKind,
        attack: u8,
        pos: Vec3,
        dir: Vec3,
    },
    EnemyStaggered {
        id: EntityId,
        pos: Vec3,
    },
    /// Enemies around this one received shields.
    EnemySupported {
        id: EntityId,
        pos: Vec3,
        radius: f32,
    },
    AllySpawned {
        id: EntityId,
        kind: AllyKind,
        pos: Vec3,
        source: Source,
        depth: u8,
    },
    AllyAttacked {
        id: EntityId,
        kind: AllyKind,
        pos: Vec3,
    },
    AllyDied {
        kind: AllyKind,
        pos: Vec3,
    },

    // Items and economy
    ItemGained {
        item: ItemId,
        count: u32,
        pos: Vec3,
    },
    ItemLost {
        item: ItemId,
    },
    ItemTriggered {
        item: ItemId,
        pos: Vec3,
    },
    ItemChoiceOffered {
        options: Vec<ItemId>,
    },
    CoinsGained {
        amount: u32,
        total: u32,
    },
    CoinsSpent {
        amount: u32,
        total: u32,
    },
    PickupSpawned {
        id: EntityId,
        kind: PickupKind,
        pos: Vec3,
    },
    PickupCollected {
        kind: PickupKind,
        pos: Vec3,
    },

    // World
    SiteUsed {
        site: u32,
        kind: SiteKind,
        pos: Vec3,
    },
    SiteDenied {
        site: u32,
        reason: DenyReason,
    },
    /// The recycler waits for a `Command::Recycle`.
    RecyclerOpened {
        site: u32,
    },
    MerchantOpened {
        site: u32,
    },
    MerchantRestocked {
        site: u32,
    },
    SecretFound {
        site: u32,
    },
    PropBroken {
        site: u32,
        pos: Vec3,
    },
    ChallengeStarted {
        site: u32,
        seconds: f32,
    },
    ChallengeEnded {
        site: u32,
        won: bool,
    },
    ObjectiveStarted {
        site: u32,
    },
    ObjectiveProgressed {
        site: u32,
        fraction: f32,
    },
    ObjectiveInterrupted {
        site: u32,
    },
    ObjectiveSiteDone {
        site: u32,
        done: u32,
        total: u32,
    },
    ObjectiveCompleted,
    PacingChanged {
        pacing: Pacing,
    },
    BossStarted {
        boss: BossId,
        id: EntityId,
        pos: Vec3,
    },
    BossPhase {
        boss: BossId,
        phase: u8,
        pos: Vec3,
    },
    /// Its weak point lies open: after a move that cost it, or because its stagger meter was `broken`.
    BossOpened {
        id: EntityId,
        pos: Vec3,
        seconds: f32,
        broken: bool,
    },
    /// It is beaten and comes apart.
    BossUnravels {
        boss: BossId,
        id: EntityId,
        pos: Vec3,
        seconds: f32,
    },
    BossDefeated {
        boss: BossId,
        pos: Vec3,
    },
    /// What was earned beyond the coins: the trophy, and a second gift for a fight without a scratch or in good time.
    BossRewarded {
        boss: BossId,
        trophy: ItemId,
        unhurt: bool,
        swift: bool,
    },
    ArenaSealed {
        center: Vec3,
        radius: f32,
    },
    ExitOpened {
        pos: Vec3,
    },
    // What the orchard remembers
    SeedFound {
        total: u32,
    },
    HeirloomPlanted {
        site: u32,
        pos: Vec3,
    },
    HeirloomHarvested {
        site: u32,
        pos: Vec3,
        old: bool,
    },
    CaskBanked {
        site: u32,
        amount: u32,
        kept: u32,
    },
    CaskPaid {
        site: u32,
        amount: u32,
    },
    GraveFound {
        site: u32,
        item: ItemId,
        pos: Vec3,
    },
    RegionLeft,
    RunWon,

    // Chains
    ChainGrew {
        value: u32,
        tier: Option<Tier>,
        feat: Option<Feat>,
    },
    ChainTier {
        tier: Tier,
    },
    /// The chain ran out: `best` is the run's best chain, `coins` what this one paid.
    ChainEnded {
        value: u32,
        best: u32,
        coins: u32,
    },
}
