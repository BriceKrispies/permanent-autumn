//! What is heard: turns the events of the simulation and the state of the world into cues.

use crate::profile::Settings;
use crate::session::Session;
use crate::store::data_dir;
use glam::{Vec2, Vec3};
use pa_audio::{Audio, Ears, Volumes};
use pa_sim::ally::AllyKind;
use pa_sim::enemy::EnemyKind;
use pa_sim::events::{Flavour, Side};
use pa_sim::field::FieldKind;
use pa_sim::items::{self, Rarity};
use pa_sim::math::right;
use pa_sim::pickup::PickupKind;
use pa_sim::player::DashStyle;
use pa_sim::projectile::ProjectileKind;
use pa_sim::status::StatusKind;
use pa_sim::{BossId, CharacterId, EntityId, SimEvent, Skill};
use pa_world::{Level, RegionId, SiteKind, Surface};
use std::collections::HashMap;
use std::path::Path;

/// Which screen is up, as far as sound is concerned.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Title,
    Play,
    /// A menu over a run.
    Menu,
    Victory,
    Defeat,
}

/// Lasting sounds of the current level.
#[derive(Default)]
struct Place {
    key: (u64, u32),
    shore: Vec<(Vec3, f32)>,
    mills: Vec<Vec3>,
    fires: Vec<Vec3>,
    trees: Vec<Vec3>,
}

pub struct Sounds {
    pub audio: Audio,
    place: Place,
    strides: HashMap<EntityId, (Vec3, f32)>,
    charging: Option<f32>,
    /// A finisher ran at the last tick.
    finisher: bool,
    working: Option<Vec3>,
    /// How much fighting there is, 0 to 1, slow to fall.
    heat: f32,
    next_chance: f32,
    beat: f32,
    time: f32,
    dice: u32,
}

/// Family of voices an enemy speaks with.
fn voice(k: EnemyKind) -> &'static str {
    use EnemyKind as E;
    match k {
        E::StrawScarecrow | E::Pitchfork => "straw",
        E::PumpkinCrawler | E::MushroomCreature => "bug",
        E::AppleSpirit | E::HarvestWisp | E::LivingLantern | E::ForestSpirit => "spirit",
        E::SeasonalApparition => "spirit",
        E::HayGolem | E::BreadGolem => "golem",
        E::Crow => "crow",
        E::PossessedEquipment | E::AnimatedArmor | E::AbbeySentinel => "metal",
        E::FestivalPuppet | E::AnimatedMask => "puppet",
        E::WoodlandArcher | E::RootStrangler | E::BarkKnight => "wood",
        E::ThornBeast => "beast",
        E::BellSpirit => "bell",
        E::FrostboundMonk => "monk",
        E::WinterWolf => "wolf",
        E::HarvestWarden
        | E::FestivalKing
        | E::HollowStag
        | E::KeeperOfSeasons
        | E::WinterCrown => "boss",
    }
}

/// Sound of one stride and its length in metres; None floats.
fn gait(k: EnemyKind) -> Option<(&'static str, f32)> {
    use EnemyKind as E;
    if k.def().hover.is_some() {
        return matches!(k, E::Crow).then_some(("wings", 2.6));
    }
    match voice(k) {
        "golem" | "boss" => Some(("heavy_step", 2.2)),
        "metal" => Some(("metal_step", 1.4)),
        "beast" => Some(("heavy_step", 1.9)),
        "spirit" | "bell" => None,
        _ => Some(("light_step", 1.3)),
    }
}

fn region_name(r: RegionId) -> &'static str {
    match r {
        RegionId::CiderHill => "cider_hill",
        RegionId::Bellweather => "bellweather",
        RegionId::Amberwood => "amberwood",
        RegionId::HighAbbey => "high_abbey",
        RegionId::LastOrchard => "last_orchard",
    }
}

impl Place {
    fn new(l: &Level) -> Place {
        let mut p = Place {
            key: (l.seed, l.region as u32),
            ..Default::default()
        };
        for w in &l.water {
            let speed = w.flow.length();
            let mut x = w.min.x;
            while x < w.max.x {
                let mut z = w.min.y;
                while z < w.max.y {
                    if l.ground.height(x, z) < w.level - 0.1 {
                        p.shore.push((Vec3::new(x, w.level, z), speed));
                    }
                    z += 5.0;
                }
                x += 5.0;
            }
        }
        for (i, m) in l.placements.iter().enumerate() {
            let a = m.asset.as_str();
            let has = |n: &[&str]| n.iter().any(|n| a.contains(n));
            if has(&["windmill", "watermill", "orrery"]) {
                p.mills.push(m.position + Vec3::Y * 4.0);
            } else if has(&["fire", "brazier", "oven", "forge"]) {
                p.fires.push(m.position + Vec3::Y * 0.6);
            } else if has(&["tree"]) && i % 7 == 0 {
                p.trees.push(m.position + Vec3::Y * 5.0);
            }
        }
        p
    }
}

impl Sounds {
    pub fn new(assets: &Path, live: bool) -> Sounds {
        let music = vec![data_dir().join("music"), assets.join("music")];
        Sounds {
            audio: Audio::new(&assets.join("sounds"), music, live),
            place: Place::default(),
            strides: HashMap::new(),
            charging: None,
            finisher: false,
            working: None,
            heat: 0.0,
            next_chance: 2.0,
            beat: 0.0,
            time: 0.0,
            dice: 0x2545_f491,
        }
    }

    pub fn settings(&mut self, s: &Settings) {
        // Ears judge loudness by its square rather better than by its measure.
        let curve = |v: f32| v * v;
        self.audio.volumes(Volumes {
            master: curve(s.master) * 1.3,
            effects: curve(s.effects),
            ambience: curve(s.ambience),
            interface: curve(s.interface),
            music: curve(s.music),
        });
    }

    fn roll(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }

    fn at(&self, cue: &str, at: Vec3, gain: f32) {
        self.audio.play(cue, Some(at), gain, 1.0);
    }

    fn own(&self, cue: &str, gain: f32) {
        self.audio.play(cue, None, gain, 1.0);
    }

    pub fn interface(&self, cues: &[&'static str]) {
        for c in cues {
            self.own(c, 1.0);
        }
    }

    /// Hears one tick of the run.
    pub fn tick(&mut self, s: &Session) {
        let events = &s.sim.events;
        for e in events {
            self.event(e, s);
        }
        let running = s.sim.state.player.empowered > 0;
        if std::mem::replace(&mut self.finisher, running) && !running {
            self.audio.play("transform", None, 0.6, 0.7);
        }
        let ears = s.sim.state.player.eye();
        let mut seen = 0;
        for (id, e) in s.sim.state.enemies.iter() {
            let near = e.pos.distance_squared(ears) < 45.0 * 45.0;
            let Some((cue, stride)) = gait(e.kind).filter(|_| near && e.awake) else {
                self.strides.remove(&id);
                continue;
            };
            seen += 1;
            let slot = self.strides.entry(id).or_insert((e.pos, stride * 0.5));
            let flying = cue == "wings";
            slot.1 += if e.grounded || flying {
                Vec2::new(e.pos.x - slot.0.x, e.pos.z - slot.0.z)
                    .length()
                    .min(1.0)
            } else {
                0.0
            };
            slot.0 = e.pos;
            if slot.1 >= stride {
                slot.1 -= stride;
                self.audio.play(cue, Some(e.pos), 1.0, 1.0);
            }
        }
        if self.strides.len() > seen + 32 {
            let live = &s.sim.state.enemies;
            self.strides.retain(|id, _| live.get(*id).is_some());
        }
    }

    fn event(&mut self, e: &SimEvent, s: &Session) {
        let sim = &s.sim.state;
        let me = sim.player.eye();
        let hero = sim.config.character;
        match e {
            SimEvent::Footstep {
                surface,
                wet,
                sprinting,
                ..
            } => {
                let cue = match surface {
                    _ if *wet => "step_wet",
                    Surface::Grass | Surface::Crop | Surface::Moss => "step_grass",
                    Surface::LeafLitter => "step_leaves",
                    Surface::Dirt => "step_dirt",
                    Surface::Cobble | Surface::Rock => "step_stone",
                    Surface::Snow => "step_snow",
                };
                self.own(cue, if *sprinting { 1.0 } else { 0.75 });
            }
            SimEvent::Jumped { midair, .. } => {
                self.own(if *midair { "jump_air" } else { "jump" }, 1.0);
            }
            SimEvent::Landed { speed, .. } if *speed > 3.0 => {
                let hard = *speed > 11.0;
                self.own(
                    if hard { "land_hard" } else { "land_soft" },
                    (speed / 11.0).clamp(0.4, 1.0),
                );
            }
            SimEvent::Dashed { style, .. } => self.own(
                match style {
                    DashStyle::Run => "dash_run",
                    DashStyle::Burrow => "dash_burrow",
                    DashStyle::Flock => "dash_flock",
                    DashStyle::Leap => "dash_leap",
                    DashStyle::Furrow => "dash_furrow",
                },
                1.0,
            ),
            SimEvent::Recovered { .. } => self.own("dash_burrow", 0.7),
            SimEvent::SkillStarted { skill } => {
                if hero == CharacterId::Huntsman
                    && matches!(skill, Skill::Primary | Skill::Secondary)
                {
                    self.own("bow_draw", 1.0);
                }
            }
            SimEvent::ChargeStarted { .. } => self.charging = Some(0.0),
            SimEvent::ChargeReleased { fraction, .. } => {
                self.charging = None;
                if hero == CharacterId::Huntsman && *fraction > 0.7 {
                    self.own("bow_heavy", 1.0);
                }
            }
            SimEvent::MeleeSwing { .. } => self.own("swing_scythe", 1.0),
            SimEvent::Transformed { .. } => self.own("transform", 1.0),
            SimEvent::SkillReleased {
                skill, echo: false, ..
            } => {
                use CharacterId as C;
                let cue = match (hero, skill) {
                    (C::OrchardWitch, Skill::Secondary) => "shot_thorns",
                    (C::OrchardWitch, Skill::Ability(0)) => "bloom",
                    (C::OrchardWitch, Skill::Ability(1)) => "roots",
                    (C::OrchardWitch, Skill::Ability(3)) => "harvest_storm",
                    (C::Reaper, Skill::Ability(1)) => "field_open",
                    (C::Reaper, Skill::Ability(0)) => "crescent",
                    (C::Huntsman, Skill::Ability(1)) => "ally",
                    (C::Scarecrow, Skill::Secondary) => "swing_scythe",
                    (C::Scarecrow, Skill::Ability(1)) => "ally",
                    (C::Scarecrow, Skill::Ability(3)) => "terror",
                    _ => return,
                };
                self.own(cue, 1.0);
            }
            SimEvent::SkillDenied { .. } | SimEvent::SiteDenied { .. } => self.own("denied", 1.0),
            SimEvent::AbilityReady { .. } => self.own("ready", 1.0),
            SimEvent::ProjectileSpawned {
                kind, side, pos, ..
            } => self.launched(*kind, *side, *pos, me),
            SimEvent::ProjectileHit {
                actor: None, pos, ..
            } => self.at("hit_wood", *pos, 0.8),
            SimEvent::ProjectileBlocked { pos, .. } | SimEvent::EnemyBlocked { pos, .. } => {
                self.at("block", *pos, 1.0);
            }
            SimEvent::WeakPointHit { pos, .. } => self.at("weak_point", *pos, 1.0),
            // Each step up the chain rings a little higher; a tier is a fifth and an octave together.
            SimEvent::ChainGrew { value, feat, .. } => {
                let pitch = 1.0 + 0.04 * (*value).min(24) as f32;
                self.audio.play("coin", None, 0.45, pitch);
                if feat.is_some() {
                    self.audio.play("item_trigger", None, 0.6, pitch * 0.9);
                }
            }
            SimEvent::ChainTier { tier } => {
                let base = 0.85 + 0.07 * *tier as usize as f32;
                for (cue, ratio) in [
                    ("item_rare", 1.0),
                    ("item_uncommon", 1.5),
                    ("item_common", 2.0),
                ] {
                    self.audio.play(cue, None, 0.5, base * ratio);
                }
            }
            SimEvent::ChainEnded { coins, .. } if *coins > 0 => {
                self.audio.play("coins", None, 0.5, 0.9);
            }
            SimEvent::EnemyHurt {
                pos,
                critical,
                depth,
                id,
                killed,
                ..
            } => {
                if *depth <= 1 {
                    let cue = if *critical {
                        "hit_critical"
                    } else {
                        "hit_flesh"
                    };
                    self.at(cue, *pos, if *depth == 0 { 1.0 } else { 0.6 });
                }
                if !killed
                    && self.roll() < 0.35
                    && let Some(e) = sim.enemies.get(*id)
                {
                    self.at(&format!("{}_hurt", voice(e.kind)), *pos, 1.0);
                }
            }
            SimEvent::EnemyDied { kind, pos, .. } => {
                self.at(&format!("{}_die", voice(*kind)), *pos, 1.0);
                self.own("kill", 1.0);
            }
            SimEvent::EnemyShieldBroken { pos, .. } | SimEvent::ShieldBroken { pos } => {
                self.at("shield_break", *pos, 1.0);
            }
            SimEvent::StatusApplied { kind, pos, .. } => self.at(
                match kind {
                    StatusKind::Burn => "status_burn",
                    StatusKind::Poison => "status_poison",
                    StatusKind::Frost => "status_frost",
                    _ => "status_other",
                },
                *pos,
                1.0,
            ),
            SimEvent::Explosion {
                pos,
                radius,
                flavour,
                ..
            } => {
                let cue = match flavour {
                    Flavour::Fire => "boom_fire",
                    Flavour::Nature => "boom_nature",
                    Flavour::Poison => "boom_poison",
                    Flavour::Frost => "boom_frost",
                    Flavour::Sound => "boom_sound",
                    Flavour::Wind => "boom_wind",
                    Flavour::Lightning => "lightning",
                    Flavour::Physical | Flavour::Arcane => "boom",
                };
                let size = (radius / 5.0).clamp(0.45, 1.2);
                self.audio.play(cue, Some(*pos), size, 1.25 - size * 0.25);
            }
            SimEvent::ChainLightning { points, .. } => {
                if let Some(p) = points.last() {
                    self.at("lightning", *p, 1.0);
                }
            }
            SimEvent::FieldSpawned { kind, pos, .. } => {
                match kind {
                    FieldKind::ShockRing
                    | FieldKind::WildBloom
                    | FieldKind::Germination
                    | FieldKind::HarvestMoon => {}
                    // One sound for each kind of trouble the arena makes, and quiet ones: there are many.
                    FieldKind::ScythedRow | FieldKind::BurningRow => {
                        self.at("swing_scythe", *pos, 0.35)
                    }
                    FieldKind::DanceTile => self.at("light_step", *pos, 0.4),
                    FieldKind::RocketMark => self.at("shot_seed", *pos, 0.5),
                    FieldKind::LightPool | FieldKind::BrazierGlow => self.at("shrine", *pos, 0.7),
                    FieldKind::RimeIce | FieldKind::IcicleMark => {
                        self.at("status_frost", *pos, 0.4)
                    }
                    k if k.of_arena() => self.at("leaves_gust", *pos, 0.4),
                    _ => self.at("field_open", *pos, 0.8),
                }
            }
            SimEvent::PlayerHurt {
                amount, absorbed, ..
            } => {
                if *amount > 0.0 {
                    let share = amount / sim.player.max_health().max(1.0);
                    self.own("hurt", (0.5 + share * 3.0).min(1.2));
                } else if *absorbed > 0.0 {
                    self.own("hurt_shield", 1.0);
                }
            }
            SimEvent::PlayerHealed { amount, .. } if *amount >= 5.0 => self.own("heal", 1.0),
            SimEvent::LethalSurvived { .. } => self.own("spared", 1.0),
            SimEvent::PlayerDied { .. } => self.own("die", 1.0),
            SimEvent::SpawnEffect { pos, .. } => self.at("rise", *pos, 1.0),
            SimEvent::EnemySpawned { elite, pos, .. } => {
                if elite.is_some() {
                    self.at("elite", *pos, 1.0);
                }
            }
            SimEvent::EnemyAttackStarted { kind, pos, .. } => {
                self.at(&format!("{}_attack", voice(*kind)), *pos, 1.0);
            }
            SimEvent::EnemyAttackReleased { pos, .. } => self.at("blow", *pos, 0.8),
            SimEvent::EnemyStaggered { pos, .. } => self.at("stagger", *pos, 1.0),
            SimEvent::EnemySupported { pos, .. } => self.at("shrine", *pos, 0.4),
            SimEvent::AllySpawned { kind, pos, .. } | SimEvent::AllyAttacked { kind, pos, .. } => {
                self.at(
                    match kind {
                        AllyKind::Fox => "ally_fox",
                        AllyKind::Hound => "ally_hound",
                        AllyKind::PumpkinImp | AllyKind::Effigy => "ally",
                    },
                    *pos,
                    0.8,
                );
            }
            SimEvent::AllyDied { pos, .. } => self.at("straw_die", *pos, 0.6),
            SimEvent::ItemGained { item, .. } => self.own(
                match items::def(*item).rarity {
                    Rarity::Common => "item_common",
                    Rarity::Uncommon => "item_uncommon",
                    Rarity::Rare => "item_rare",
                    Rarity::Legendary => "item_legendary",
                },
                1.0,
            ),
            SimEvent::ItemTriggered { pos, .. } => self.at("item_trigger", *pos, 1.0),
            SimEvent::ItemChoiceOffered { .. } => self.own("secret", 0.7),
            SimEvent::CoinsGained { .. } => self.own("coin", 0.9),
            SimEvent::CoinsSpent { .. } => self.own("coins_spent", 1.0),
            SimEvent::PickupCollected {
                kind: PickupKind::Heal(_),
                ..
            } => self.own("pick_heal", 1.0),
            SimEvent::SiteUsed { kind, pos, .. } => {
                let cue = match kind {
                    SiteKind::Chest => "chest",
                    SiteKind::LargeChest => "chest_large",
                    SiteKind::SacrificeShrine | SiteKind::ChallengeShrine => "shrine",
                    SiteKind::Objective | SiteKind::Recycler => "lever",
                    SiteKind::BossGate => "great_bell",
                    SiteKind::Exit => "exit_open",
                    _ => return,
                };
                self.at(cue, *pos, 1.0);
            }
            SimEvent::MerchantOpened { .. } | SimEvent::MerchantRestocked { .. } => {
                self.own("merchant", 1.0);
            }
            SimEvent::SecretFound { .. } => self.own("secret", 1.0),
            SimEvent::SeedFound { .. } => self.own("item_common", 1.0),
            SimEvent::HeirloomPlanted { pos, .. } => self.at("shrine", *pos, 0.9),
            SimEvent::HeirloomHarvested { pos, .. } => self.at("chest", *pos, 1.0),
            SimEvent::CaskBanked { .. } | SimEvent::CaskPaid { .. } => self.own("lever", 0.8),
            SimEvent::GraveFound { pos, .. } => self.at("secret", *pos, 1.0),
            SimEvent::PropBroken { pos, .. } => self.at("breakable", *pos, 1.0),
            SimEvent::ChallengeStarted { .. } => self.own("boss_phase", 0.5),
            SimEvent::ChallengeEnded { won, .. } => {
                self.own(if *won { "objective_done" } else { "denied" }, 1.0);
            }
            SimEvent::ObjectiveStarted { site } | SimEvent::ObjectiveProgressed { site, .. } => {
                self.working = s.sim.level().sites.get(*site as usize).map(|s| s.position);
            }
            SimEvent::ObjectiveInterrupted { .. } => self.working = None,
            SimEvent::ObjectiveSiteDone { .. } => {
                self.working = None;
                self.own("objective_done", 1.0);
            }
            SimEvent::ObjectiveCompleted => self.own("great_bell", 0.8),
            SimEvent::BossStarted { boss, pos, .. } => match boss {
                BossId::HarvestWarden => {
                    self.at("branch_creak", *pos, 1.0);
                    self.at("boss_roar", *pos, 0.9);
                }
                BossId::FestivalKing => {
                    self.own("great_bell", 0.7);
                    self.at("boss_roar", *pos, 0.6);
                }
                // The forest holds its breath.
                BossId::HollowStag => self.at("terror", *pos, 0.8),
                BossId::KeeperOfSeasons => {
                    self.at("lever", *pos, 1.0);
                    self.own("bell_far", 1.0);
                }
                BossId::WinterCrown => {
                    self.own("ice_far", 1.0);
                    self.at("boss_roar", *pos, 0.8);
                }
            },
            SimEvent::BossOpened { pos, broken, .. } => {
                self.at("weak_point", *pos, if *broken { 1.2 } else { 0.7 });
            }
            SimEvent::BossUnravels { pos, .. } => {
                self.at("boss_die", *pos, 1.0);
                self.at("leaves_gust", *pos, 1.0);
            }
            SimEvent::FogBegan { .. } => self.own("leaves_gust", 0.7),
            SimEvent::BossPhase { pos, .. } => self.at("boss_phase", *pos, 1.0),
            SimEvent::BossDefeated { .. } => self.own("great_bell", 1.0),
            SimEvent::ArenaSealed { center, .. } => self.at("arena_seal", *center, 1.0),
            SimEvent::ExitOpened { pos } => self.at("exit_open", *pos, 1.0),
            SimEvent::RunWon => self.own("victory", 1.0),
            _ => {}
        }
    }

    fn launched(&self, kind: ProjectileKind, side: Side, pos: Vec3, me: Vec3) {
        use ProjectileKind as P;
        let cue = match (side, kind) {
            (Side::Player, P::Seed) => "shot_seed",
            (Side::Player, P::Arrow) => "bow_shot",
            (Side::Player, P::Crow) => "crow_send",
            (Side::Player, P::Crescent) => "crescent",
            // Splinters, thorns and the like come in dozens out of something already heard.
            (Side::Player, _) => return,
            (_, P::Arrow) => "bow_shot",
            (_, P::Wisp | P::Petal | P::Ember | P::IceShard) => "enemy_shot_magic",
            _ => "enemy_shot",
        };
        if side == Side::Player && pos.distance(me) < 2.0 {
            self.own(cue, 1.0);
        } else {
            self.at(cue, pos, 1.0);
        }
    }

    /// Everything that lasts: surroundings, held sounds, music. `eye` and `yaw` are the camera's.
    pub fn frame(&mut self, s: &Session, eye: Vec3, yaw: f32, dt: f32, mood: Mood) {
        self.time += dt;
        let level = s.sim.level();
        if self.place.key != (level.seed, level.region as u32) {
            self.place = Place::new(level);
            self.strides.clear();
            self.working = None;
            self.heat = 0.0;
        }
        let sim = &s.sim.state;
        let region = level.region;
        let live = mood == Mood::Play;
        self.surroundings(region, eye);
        if live {
            self.chance(region, eye, dt);
            self.held(s, eye, dt);
        }
        let near = sim
            .enemies
            .iter()
            .filter(|(_, e)| e.awake && e.pos.distance_squared(eye) < 30.0 * 30.0)
            .count();
        let to = (near as f32 / 4.0).min(1.0);
        self.heat += (to - self.heat) * (dt * if to > self.heat { 1.2 } else { 0.12 }).min(1.0);
        self.music(s, mood);
        self.audio.frame(Ears {
            at: eye,
            right: right(yaw),
            echo: match region {
                RegionId::CiderHill => 0.12,
                RegionId::Bellweather => 0.3,
                RegionId::Amberwood => 0.28,
                RegionId::HighAbbey => 0.6,
                RegionId::LastOrchard => 0.38,
            },
            hush: match mood {
                Mood::Menu => 1.0,
                Mood::Victory | Mood::Defeat => 0.7,
                _ => 0.0,
            },
        });
    }

    fn surroundings(&mut self, region: RegionId, eye: Vec3) {
        let t = self.time;
        let gust = 0.72 + 0.28 * ((t * 0.11).sin() * (t * 0.047 + 1.0).cos());
        let beds: &[(&str, f32)] = match region {
            RegionId::CiderHill => &[("wind_field", 1.0), ("birds_day", 1.0)],
            RegionId::Bellweather => &[("wind_field", 0.6), ("crickets", 1.0)],
            RegionId::Amberwood => &[("forest_deep", 1.0), ("birds_day", 0.35), ("crickets", 0.6)],
            RegionId::HighAbbey => &[("wind_high", 1.0), ("cold_drone", 0.6)],
            RegionId::LastOrchard => {
                &[("wind_high", 0.7), ("wind_field", 0.5), ("cold_drone", 0.8)]
            }
        };
        for (i, (cue, gain)) in beds.iter().enumerate() {
            let g = if cue.starts_with("wind") { gust } else { 1.0 };
            self.audio.hold(i as u64 + 1, cue, None, gain * g, 1.0);
        }
        let near = |p: &Vec3| p.distance_squared(eye);
        let mut nearest: Option<(Vec3, f32)> = None;
        for (p, flow) in &self.place.shore {
            if nearest.is_none_or(|(q, _)| near(p) < near(&q)) {
                nearest = Some((*p, *flow));
            }
        }
        if let Some((p, flow)) = nearest {
            let g = (0.3 + flow * 0.7).min(1.0);
            self.audio
                .hold(10, "stream", Some(p), g, 0.9 + flow.min(2.0) * 0.08);
        }
        let closest = |v: &[Vec3]| v.iter().copied().min_by(|a, b| near(a).total_cmp(&near(b)));
        if let Some(p) = closest(&self.place.mills) {
            self.audio.hold(11, "mill", Some(p), 1.0, 1.0);
        }
        if let Some(p) = closest(&self.place.fires) {
            self.audio.hold(12, "hearth", Some(p), 1.0, 1.0);
        }
    }

    /// Single sounds from somewhere around, now and then.
    fn chance(&mut self, region: RegionId, eye: Vec3, dt: f32) {
        self.next_chance -= dt;
        if self.next_chance > 0.0 {
            return;
        }
        self.next_chance = 2.5 + self.roll() * 5.5;
        let choices: &[&str] = match region {
            RegionId::CiderHill => &[
                "bird_call",
                "bird_call",
                "leaves_gust",
                "leaves_gust",
                "crow_far",
                "mill_creak",
            ],
            RegionId::Bellweather => &["bell_far", "leaves_gust", "crow_far", "branch_creak"],
            RegionId::Amberwood => &[
                "branch_creak",
                "branch_creak",
                "leaves_gust",
                "bird_call",
                "wolf_far",
            ],
            RegionId::HighAbbey => &["bell_far", "ice_far", "wolf_far", "crow_far"],
            RegionId::LastOrchard => &[
                "leaves_gust",
                "ice_far",
                "bell_far",
                "crow_far",
                "branch_creak",
            ],
        };
        let cue = choices[(self.roll() * choices.len() as f32) as usize % choices.len()];
        let angle = self.roll() * std::f32::consts::TAU;
        let far = if cue.ends_with("_far") {
            50.0
        } else {
            8.0 + self.roll() * 16.0
        };
        let mut at = eye + Vec3::new(angle.cos() * far, 4.0, angle.sin() * far);
        // Birds and boughs are heard where a tree stands, if one does.
        let from = match cue {
            "bird_call" | "branch_creak" | "leaves_gust" => &self.place.trees,
            "mill_creak" => &self.place.mills,
            _ => &vec![],
        };
        let close: Vec<Vec3> = from
            .iter()
            .copied()
            .filter(|p| p.distance_squared(eye) < 40.0 * 40.0)
            .collect();
        if !close.is_empty() {
            at = close[(self.roll() * close.len() as f32) as usize % close.len()];
        } else if cue == "mill_creak" {
            return;
        }
        let gain = 0.6 + self.roll() * 0.4;
        self.at(cue, at, gain);
    }

    fn held(&mut self, s: &Session, eye: Vec3, dt: f32) {
        let sim = &s.sim.state;
        if let Some(t) = &mut self.charging {
            *t += dt;
            let t = t.min(1.6);
            self.audio
                .hold(20, "charge", None, 0.5 + t * 0.4, 0.8 + t * 0.4);
        }
        if let Some(p) = self.working {
            self.audio.hold(21, "objective_run", Some(p), 1.0, 1.0);
        }
        let mut fields: Vec<(f32, u64, &str, Vec3)> = sim
            .fields
            .iter()
            .filter_map(|(id, f)| {
                let cue = match f.kind {
                    FieldKind::FlamePatch | FieldKind::BurningRow | FieldKind::BrazierGlow => {
                        "fire_burning"
                    }
                    FieldKind::Vortex | FieldKind::ThresherStorm | FieldKind::Gather => "vortex",
                    FieldKind::PoisonCloud | FieldKind::SporeCloud | FieldKind::RotPuddle => {
                        "bubbling"
                    }
                    _ => return None,
                };
                Some((f.pos.distance_squared(eye), key(id), cue, f.pos))
            })
            .collect();
        fields.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k, cue, at) in fields.into_iter().take(4) {
            self.audio.hold(1 << 40 | k, cue, Some(at), 1.0, 1.0);
        }
        // Shots passing close by.
        let shots = sim
            .projectiles
            .iter()
            .filter(|(_, p)| p.side == Side::Enemy && p.pos.distance_squared(eye) < 81.0);
        for (id, p) in shots.take(4) {
            let pitch = (p.vel.length() / 16.0).clamp(0.7, 1.5);
            self.audio
                .hold(2 << 40 | key(id), "fly_by", Some(p.pos), 1.0, pitch);
        }
        let share = sim.player.health / sim.player.max_health().max(1.0);
        self.beat -= dt;
        if sim.player_alive() && share < 0.28 && self.beat <= 0.0 {
            self.beat = 0.75 + share * 1.6;
            self.own("heartbeat", 1.0 - share * 1.8);
        }
    }

    /// Pieces the owner may supply; see `assets/music/README.txt`.
    fn music(&mut self, s: &Session, mood: Mood) {
        let region = region_name(s.sim.level().region);
        let fight = format!("{region}_combat");
        let boss = format!("{region}_boss");
        let alive = s.sim.state.boss.is_some();
        let (names, fade): (Vec<&str>, f32) = match mood {
            Mood::Title => (vec!["title"], 2.0),
            Mood::Victory => (vec!["victory", "title"], 1.0),
            Mood::Defeat => (vec!["defeat"], 1.5),
            _ if alive => (vec![&boss, "boss", &fight, "combat", region], 1.0),
            _ if self.heat > 0.55 => (vec![&fight, "combat", region], 1.5),
            _ if self.heat > 0.2 => return,
            _ => (vec![region, "exploration"], 5.0),
        };
        self.audio.music(&names, fade);
    }
}

fn key(id: EntityId) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    id.hash(&mut h);
    h.finish() >> 26
}
