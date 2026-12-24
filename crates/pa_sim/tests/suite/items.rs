//! Every item changes something a player can observe, and a second copy changes it more.

use glam::Vec3;
use pa_sim::ally::AllyKind;
use pa_sim::chain::ProcChain;
use pa_sim::combat::{Blast, EnemyStrike};
use pa_sim::events::Flavour;
use pa_sim::field::FieldKind;
use pa_sim::player::Buff;
use pa_sim::stats::{Stat, StatOp};
use pa_sim::status::{StatusHit, StatusKind};
use pa_sim::{Buttons, EliteKind, EnemyKind, EntityId, Input, Sim, SimEvent, Source, items};

use crate::support::*;

fn hurt(sim: &mut Sim, amount: f32) {
    sim.state.player.invulnerable = 0;
    let origin = sim.state.player.pos + Vec3::X * 3.0;
    let source = Source::World;
    sim.damage_player(&EnemyStrike {
        amount,
        flavour: Flavour::Physical,
        source,
        status: None,
        origin,
    });
}

/// Poison applications in many blows against one dummy.
fn poisonings(sim: &mut Sim) -> f32 {
    let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
    let mut n = 0;
    for _ in 0..800 {
        sim.damage_enemy(d, &blow(1.0, false));
        sim.step(&Input::default());
        n += count(sim, |e| {
            matches!(
                e,
                SimEvent::StatusApplied {
                    kind: StatusKind::Poison,
                    ..
                }
            )
        });
    }
    n as f32
}

/// Health after ten seconds of standing still while wounded.
fn recovered(sim: &mut Sim) -> f32 {
    sim.state.player.health = 10.0;
    wait(sim, 10.0);
    sim.state.player.health
}

/// Kills many crawlers far away and counts the allies that rise.
fn risen(sim: &mut Sim) -> f32 {
    let mut n = 0;
    for _ in 0..400 {
        let c = sim
            .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -30.0))
            .unwrap();
        sim.damage_enemy(c, &blow(1.0e6, false));
        sim.step(&Input::default());
        n += count(sim, |e| matches!(e, SimEvent::AllySpawned { .. }));
    }
    n as f32
}

/// Damage this item has dealt so far.
fn dealt(name: &str, sim: &Sim) -> f32 {
    sim.state.stats.damage_from(item_source(name)) as f32
}

/// Kills one far-off crawler and runs a tick.
fn slay(sim: &mut Sim) {
    let c = sim
        .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -30.0))
        .unwrap();
    sim.damage_enemy(c, &blow(1.0e6, false));
    sim.step(&Input::default());
}

/// Every blow of the player's is critical from now on.
fn sure_crits(sim: &mut Sim) {
    sim.state.player.buffs.push(Buff {
        source: Source::World,
        stat: Stat::CritChance,
        op: StatOp::Add,
        amount: 1.0,
        ticks: u32::MAX,
    });
}

/// Gives an enemy a status without any damage.
fn afflict(sim: &mut Sim, id: EntityId, kind: StatusKind) {
    let hit = StatusHit::new(kind, 5.0, 1.0);
    sim.damage_enemy(
        id,
        &pa_sim::combat::Strike {
            status: Some(hit),
            ..blow(0.0, false)
        },
    );
}

/// Empties one ability's wait, so that it is ready at the next tick.
fn ready_ability(sim: &mut Sim, slot: usize) {
    let a = &mut sim.state.player.abilities[slot];
    a.charges = 0;
    a.cooldown = 0.001;
}

/// Radii of the fields of one kind that were made in this tick, added up.
fn field_area(sim: &Sim, kind: FieldKind) -> f32 {
    sim.events
        .iter()
        .filter_map(|e| match e {
            SimEvent::FieldSpawned {
                kind: k, radius, ..
            } if *k == kind => Some(*radius),
            _ => None,
        })
        .sum()
}

/// A dummy ring around a point, for blasts and chains to find.
fn around(sim: &mut Sim, center: Vec3, radius: f32, n: usize) -> Vec<EntityId> {
    dummies(sim, ring(radius, n).map(|p| p + center))
}

/// The observable an item is about, larger when the item does more.
fn observe(name: &str, sim: &mut Sim) -> f32 {
    match name {
        "Golden Apple" => sim.state.player.max_health(),
        "Honeycomb" | "Spotted Mushroom" => recovered(sim),
        "Acorn" => {
            run(sim, &walk(0.0), 0.5, |_| {});
            hurt(sim, 50.0);
            sim.state.player.health
        }
        "Blightcap" => poisonings(sim),
        "Swallow Feather" => {
            let mut top = 0.0f32;
            for t in 0..150 {
                sim.step(&press(if t % 18 == 0 {
                    Buttons::JUMP
                } else {
                    Buttons::NONE
                }));
                top = top.max(sim.state.player.pos.y);
            }
            top
        }
        "Horseshoe" => {
            give(sim, "Blightcap", 1);
            poisonings(sim)
        }
        "Split Seed" => {
            let mut n = 0;
            run(sim, &press(Buttons::PRIMARY), 100.0, |s| {
                n += count(s, |e| matches!(e, SimEvent::ProjectileSpawned { .. }))
            });
            n as f32
        }
        "Lightning Rod" => {
            let d = dummies(sim, (0..6).map(|i| Vec3::new(i as f32 * 3.0, 0.0, -20.0)));
            for _ in 0..600 {
                sim.damage_enemy(d[0], &blow(1.0, true));
                sim.step(&Input::default());
            }
            sim.state.stats.damage_from(item_source(name)) as f32
        }
        "Rotten Apple" => {
            dummies(sim, ring(2.0, 5).map(|p| p + Vec3::Z * -20.0));
            let c = sim
                .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -20.0))
                .unwrap();
            sim.damage_enemy(c, &blow(1.0e6, false));
            wait(sim, 2.0);
            sim.state.stats.damage_from(item_source(name)) as f32
        }
        "Copper Bell" => {
            dummies(sim, ring(5.0, 6));
            sim.step(&press(Buttons::ABILITY_E));
            wait(sim, 1.0);
            sim.state.stats.damage_from(item_source(name)) as f32
        }
        "Thorn Crown" => {
            dummies(sim, ring(5.0, 12));
            hurt(sim, 10.0);
            wait(sim, 1.0);
            sim.state.stats.damage_from(item_source(name)) as f32
        }
        "Cider Press" => {
            sim.heal_player(40.0, Source::World, ProcChain::root(1.0));
            sim.step(&Input::default());
            sim.state.player.shield
        }
        "Cracked Crock" => {
            dummies(sim, ring(4.0, 4));
            sim.shield_player(5.0);
            hurt(sim, 20.0);
            wait(sim, 0.5);
            sim.state.stats.damage_from(item_source(name)) as f32
        }
        "Pumpkin Lantern" => risen(sim),
        "Glass Orchard" => stat(sim, Stat::Damage) / sim.state.player.max_health(),
        "Autumn Gale" => {
            dummies(sim, (1..5).map(|i| Vec3::new(4.0, 0.0, -6.0 * i as f32)));
            sim.step(&press(Buttons::ABILITY_SHIFT));
            wait(sim, 6.0);
            sim.state.stats.damage_from(item_source(name)) as f32
        }
        "Wild Yeast" => {
            let d = dummies(sim, (0..7).map(|i| Vec3::new(i as f32 * 1.5, 0.0, -20.0)));
            let burn = StatusHit::new(StatusKind::Burn, 5.0, 1.0);
            sim.damage_enemy(
                d[3],
                &pa_sim::combat::Strike {
                    status: Some(burn),
                    ..blow(1.0, false)
                },
            );
            wait(sim, 0.1);
            d.iter()
                .filter(|d| {
                    sim.state
                        .enemies
                        .get(**d)
                        .unwrap()
                        .statuses
                        .has(StatusKind::Burn)
                })
                .count() as f32
        }
        "Clockwork Sparrow" => {
            sim.step(&press(Buttons::PRIMARY));
            let mut echoes = 0;
            run(sim, &Input::default(), 60.0, |s| {
                echoes += count(s, |e| {
                    matches!(e, SimEvent::SkillReleased { echo: true, .. })
                })
            });
            echoes as f32
        }
        "Harvest Scissors" => {
            sim.step(&press(Buttons::ABILITY_R));
            let sure = Buff {
                source: Source::World,
                stat: Stat::CritChance,
                op: StatOp::Add,
                amount: 1.0,
                ticks: 600,
            };
            sim.state.player.buffs.push(sure);
            wait(sim, 0.5);
            let c = sim
                .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -20.0))
                .unwrap();
            sim.damage_enemy(c, &blow(1.0e6, true));
            wait(sim, 0.1);
            -sim.state.player.abilities[3].cooldown
        }
        "Endless Basket" => {
            give(sim, "Golden Apple", 1);
            wait(sim, 242.0);
            sim.state
                .player
                .count_of(items::by_name("Golden Apple").unwrap().id) as f32
        }
        "The Last Leaf" => {
            let mut lives = 0;
            while sim.state.player_alive() {
                hurt(sim, 1.0e6);
                lives += 1;
                sim.step(&Input::default());
            }
            lives as f32
        }
        "Whetstone" => stat(sim, Stat::Damage),
        "Cider Jug" => {
            sim.state.player.health = 10.0;
            slay(sim);
            sim.state.player.health
        }
        "Bellrope" => {
            dummies(sim, ring(2.0, 6));
            sim.teleport(Vec3::Y * 4.0);
            wait(sim, 1.0);
            dealt(name, sim)
        }
        "Crow Feather" => {
            let mut n = 0;
            run(sim, &walk(0.0), 10.0, |s| {
                n += count(s, |e| matches!(e, SimEvent::ProjectileSpawned { .. }))
            });
            n as f32
        }
        "Tallow Candle" => {
            let mut area = 0.0;
            run(sim, &walk(0.0), 30.0, |s| {
                area += field_area(s, FieldKind::FlamePatch)
            });
            area
        }
        "Pitchfork" => {
            dummies(sim, [Vec3::new(0.0, 0.0, -8.0)]);
            run(sim, &press(Buttons::PRIMARY), 60.0, |_| {});
            dealt(name, sim)
        }
        "Pinecone" => {
            dummies(sim, ring(2.0, 6));
            hurt(sim, 20.0);
            wait(sim, 0.5);
            dealt(name, sim)
        }
        "Scythe Handle" => stat(sim, Stat::AttackSpeed),
        "Wool Scarf" => stat(sim, Stat::Armour),
        "Seed Pouch" => {
            dummies(sim, [Vec3::new(0.0, 0.0, -8.0)]);
            for _ in 0..seconds(60.0) {
                sim.state.player.ammo = sim.state.player.max_ammo();
                sim.step(&press(Buttons::PRIMARY));
            }
            dealt(name, sim)
        }
        "Blackberry Jam" => {
            sim.state.player.health = 10.0;
            sim.state.player.resource = 0.0;
            sim.heal_player(40.0, Source::World, ProcChain::root(1.0));
            sim.step(&Input::default());
            sim.state.player.resource
        }
        "Tallow Dip" => {
            sim.state.player.resource = 50.0;
            sim.step(&press(Buttons::ABILITY_Q));
            wait(sim, 0.5);
            sim.state.player.resource
        }
        "Straw Boots" => {
            sim.step(&press(Buttons::ABILITY_SHIFT));
            wait(sim, 1.0);
            stat(sim, Stat::MoveSpeed)
        }
        "Shepherd's Crook" => {
            dummies(sim, ring(2.0, 6));
            wait(sim, 0.5);
            sim.step(&press(Buttons::JUMP));
            wait(sim, 0.5);
            dealt(name, sim)
        }
        "Bramble Wreath" => {
            sim.state.player.health = 10.0;
            wait(sim, 4.0);
            sim.state.player.health
        }
        "Wind Chime" => {
            sim.state.player.health = 10.0;
            give(sim, "Spotted Mushroom", 1);
            wait(sim, 6.0);
            sim.state.player.health
        }
        "Honey Jar" => {
            sim.state.player.health = 10.0;
            sim.gain_coins(50);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Ember Lamp" => {
            sure_crits(sim);
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            for _ in 0..40 {
                sim.damage_enemy(d, &blow(1.0, true));
                sim.step(&Input::default());
            }
            wait(sim, 3.0);
            dealt(name, sim)
        }
        "Cricket Cage" => {
            slay(sim);
            sim.state.player.coins as f32
        }
        "Mulled Wine" => {
            wait(sim, 16.0);
            stat(sim, Stat::Damage)
        }
        "Corn Dolly" => {
            give(sim, "Golden Apple", 1);
            sim.step(&Input::default());
            sim.state.player.shield
        }
        "Pear Preserve" => {
            sim.state.player.health = 10.0;
            sim.shield_player(20.0);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Tin Whistle" => {
            give(sim, "Pumpkin Lantern", 40);
            risen(sim);
            stat(sim, Stat::AllyDamage)
        }
        "Pewter Mug" => {
            sim.state.player.health = 10.0;
            sim.state.player.coins = 100;
            sim.pay(10);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Turnip Lantern" => {
            sim.site_cleared(Vec3::ZERO);
            sim.step(&Input::default());
            sim.state.player.coins as f32
        }
        "Hayrake" => {
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -8.0)])[0];
            dummies(sim, (-2..=2).map(|i| Vec3::new(i as f32, 0.0, -14.0)));
            for _ in 0..200 {
                sim.damage_enemy(d, &blow(1.0, false));
                sim.step(&Input::default());
            }
            dealt(name, sim)
        }
        "Gleaner's Sack" => {
            wait(sim, 13.0);
            sim.state.player.coins as f32
        }
        "Sundial" => {
            wait(sim, 3.5);
            stat(sim, Stat::Armour)
        }
        "Rosehip Tea" => {
            sim.state.player.health = sim.state.player.max_health();
            sim.heal_player(10.0, Source::World, ProcChain::root(1.0));
            sim.step(&Input::default());
            stat(sim, Stat::Damage)
        }
        "Gourd Flask" => {
            sim.state.player.health = 10.0;
            ready_ability(sim, 0);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Sparrow Nest" => {
            sim.state.player.resource = 0.0;
            let c = sim
                .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -30.0))
                .unwrap();
            let by_ally = pa_sim::combat::Strike {
                source: Source::Ally(AllyKind::PumpkinImp),
                ..blow(1.0e6, false)
            };
            sim.damage_enemy(c, &by_ally);
            sim.step(&Input::default());
            sim.state.player.resource
        }
        "Hayloft Torch" => {
            dummies(sim, ring(1.0, 6));
            sim.step(&press(Buttons::ABILITY_SHIFT));
            wait(sim, 1.0);
            dealt(name, sim)
        }
        "Chestnut Roaster" => {
            sim.state.player.health = 10.0;
            sim.explode(
                Vec3::new(0.0, 0.0, -20.0),
                &Blast {
                    radius: 1.0,
                    damage: 0.0,
                    flavour: Flavour::Fire,
                    source: Source::World,
                    chain: ProcChain::root(1.0),
                    status: None,
                    knockback: 0.0,
                    can_crit: false,
                },
            );
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Mulch Heap" => {
            dummies(sim, [Vec3::new(0.0, 0.0, -8.0)]);
            let mut area = 0.0;
            run(sim, &press(Buttons::PRIMARY), 60.0, |s| {
                area += field_area(s, FieldKind::WildBloom)
            });
            area
        }
        "Dried Sunflower" => {
            wait(sim, 20.5);
            sim.state.player.shield
        }
        "Bread Crust" => {
            sim.shield_player(5.0);
            sim.state.player.health = 50.0;
            hurt(sim, 40.0);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Maple Sap" => {
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            afflict(sim, d, StatusKind::Frost);
            for _ in 0..30 {
                sim.damage_enemy(d, &blow(1.0, false));
                sim.step(&Input::default());
            }
            dealt(name, sim)
        }
        "Rosary of Acorns" => {
            sim.state.player.health = 10.0;
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            afflict(sim, d, StatusKind::Burn);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Old Scythe" => {
            dummies(sim, [Vec3::new(0.0, 0.0, -8.0)]);
            run(sim, &press(Buttons::PRIMARY), 60.0, |_| {});
            dealt(name, sim)
        }
        "Spindle Whorl" => {
            sim.state.player.resource = 100.0;
            sim.step(&press(Buttons::ABILITY_Q));
            wait(sim, 1.0);
            stat(sim, Stat::Damage)
        }
        "Mistletoe Bell" => {
            dummies(sim, ring(2.0, 6));
            ready_ability(sim, 0);
            sim.step(&Input::default());
            wait(sim, 2.0);
            dealt(name, sim)
        }
        "Wind Fallen" => {
            sim.teleport(Vec3::Y * 4.0);
            let mut n = 0;
            run(sim, &Input::default(), 1.0, |s| {
                n += count(s, |e| matches!(e, SimEvent::ProjectileSpawned { .. }))
            });
            n as f32
        }
        "Burrowing Mole" => {
            sim.step(&press(Buttons::ABILITY_SHIFT));
            wait(sim, 1.0);
            sim.state.player.shield
        }
        "Tithe Box" => {
            sim.state.player.resource = 0.0;
            sim.gain_coins(50);
            sim.step(&Input::default());
            sim.state.player.resource
        }
        "Kiln Ember" => {
            let mut area = 0.0;
            for _ in 0..200 {
                sim.explode(
                    Vec3::new(0.0, 0.0, -20.0),
                    &Blast {
                        radius: 1.0,
                        damage: 0.0,
                        flavour: Flavour::Fire,
                        source: Source::World,
                        chain: ProcChain::root(1.0),
                        status: None,
                        knockback: 0.0,
                        can_crit: false,
                    },
                );
                sim.step(&Input::default());
                area += field_area(sim, FieldKind::FlamePatch);
            }
            area
        }
        "Weathervane" => {
            give(sim, "Spotted Mushroom", 1);
            let mut n = 0;
            run(sim, &Input::default(), 10.0, |s| {
                n += count(s, |e| matches!(e, SimEvent::ProjectileSpawned { .. }))
            });
            n as f32
        }
        "Hive Brood" => {
            dummies(sim, [Vec3::new(0.0, 0.0, -8.0)]);
            let mut n = 0;
            run(sim, &press(Buttons::PRIMARY), 60.0, |s| {
                n += count(s, |e| matches!(e, SimEvent::AllySpawned { .. }))
            });
            n as f32
        }
        "Thistle Burr" => {
            hurt(sim, 10.0);
            sim.step(&Input::default());
            stat(sim, Stat::Armour)
        }
        "Stone Lantern" => {
            around(sim, Vec3::ZERO, 3.0, 6);
            wait(sim, 6.5);
            dealt(name, sim)
        }
        "Scarecrow Hat" => {
            sim.teleport(Vec3::Y * 120.0);
            let mut n = 0;
            run(sim, &Input::default(), 2.5, |s| {
                n += count(s, |e| matches!(e, SimEvent::ProjectileSpawned { .. }))
            });
            n as f32
        }
        "Hollow Gourd" => {
            sim.shield_player(50.0);
            sim.state.player.resource = 0.0;
            wait(sim, 4.5);
            sim.state.player.resource
        }
        "Tinder Box" => {
            let center = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            around(sim, Vec3::new(0.0, 0.0, -20.0), 3.0, 6);
            afflict(sim, center, StatusKind::Burn);
            for _ in 0..30 {
                sim.damage_enemy(center, &blow(1.0, false));
                sim.step(&Input::default());
            }
            dealt(name, sim)
        }
        "Gravedigger's Spade" => {
            let c = sim
                .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -20.0))
                .unwrap();
            let centre = Vec3::new(0.0, 0.0, -20.0);
            around(sim, centre, 2.0, 4);
            around(sim, centre, 3.25, 8);
            afflict(sim, c, StatusKind::Burn);
            sim.damage_enemy(c, &blow(1.0e6, false));
            sim.step(&Input::default());
            wait(sim, 6.0);
            dealt(name, sim)
        }
        "Harvest Basket" => stat(sim, Stat::PickupRadius),
        "Pumpkin Pie" => {
            sim.state.player.health = sim.state.player.max_health();
            sim.heal_player(10.0, Source::World, ProcChain::root(1.0));
            sim.step(&Input::default());
            sim.state
                .allies
                .iter()
                .map(|(_, a)| a.ticks as f32)
                .sum::<f32>()
        }
        "Wren's Nest" => {
            slay(sim);
            sim.state.player.shield
        }
        "Sowing Bell" => {
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -8.0)])[0];
            for _ in 0..200 {
                sim.damage_enemy(d, &blow(1.0, false));
                sim.step(&Input::default());
            }
            wait(sim, 2.0);
            dealt(name, sim)
        }
        "Tithe of the Fallen" => {
            sim.state.player.health = 10.0;
            let b = sim
                .place_enemy(EnemyKind::HarvestWarden, Vec3::new(0.0, 0.0, -30.0))
                .unwrap();
            sim.damage_enemy(b, &blow(1.0e9, false));
            sim.step(&Input::default());
            wait(sim, 0.5);
            sim.state.player.health + sim.state.player.coins as f32
        }
        "Last Ember" => {
            let c = sim
                .place_enemy(EnemyKind::PumpkinCrawler, Vec3::new(0.0, 0.0, -20.0))
                .unwrap();
            around(sim, Vec3::new(0.0, 0.0, -20.0), 2.0, 6);
            afflict(sim, c, StatusKind::Burn);
            sim.damage_enemy(c, &blow(1.0e6, false));
            sim.step(&Input::default());
            wait(sim, 0.5);
            dealt(name, sim)
        }
        "Mother Vine" => {
            sim.state.player.health = 10.0;
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            let by_ally = pa_sim::combat::Strike {
                source: Source::Ally(AllyKind::PumpkinImp),
                ..blow(1.0, false)
            };
            sim.damage_enemy(d, &by_ally);
            sim.step(&Input::default());
            sim.state.player.health
        }
        "Corn Maiden" => {
            let mut n = 0;
            for _ in 0..200 {
                sim.state.player.shield = 0.0;
                sim.shield_player(5.0);
                sim.step(&Input::default());
                n += count(sim, |e| matches!(e, SimEvent::AllySpawned { .. }));
            }
            n as f32
        }
        "Sower's Hand" => {
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -8.0)])[0];
            around(sim, Vec3::new(0.0, 0.0, -8.0), 3.0, 6);
            for _ in 0..200 {
                sim.damage_enemy(d, &blow(1.0, false));
                sim.step(&Input::default());
            }
            dealt(name, sim)
        }
        "Storm Crow" => {
            around(sim, Vec3::ZERO, 3.0, 6);
            sim.teleport(Vec3::Y * 4.0);
            wait(sim, 1.0);
            dealt(name, sim)
        }
        "Brass Lantern" => {
            sim.state.player.coins = 100;
            sim.pay(10);
            sim.step(&Input::default());
            stat(sim, Stat::Luck)
        }
        "Threshing Flail" => {
            sure_crits(sim);
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            for _ in 0..20 {
                sim.damage_enemy(d, &blow(1.0, true));
                sim.step(&Input::default());
            }
            wait(sim, 2.0);
            dealt(name, sim)
        }
        "Scarecrow King" => {
            let mut n = 0;
            for _ in 0..120 {
                for a in sim.state.player.abilities.iter_mut() {
                    a.charges = a.max_charges;
                    a.cooldown = 0.0;
                }
                sim.step(&press(Buttons::ABILITY_R));
                run(sim, &Input::default(), 1.2, |s| {
                    n += count(s, |e| matches!(e, SimEvent::AllySpawned { .. }))
                });
            }
            n as f32
        }
        "Pruning Shears" => {
            sim.state.player.health = 10.0;
            sim.state.player.resource = 0.0;
            let e = sim
                .spawn_enemy(
                    EnemyKind::HayGolem,
                    Vec3::new(0.0, 0.0, -20.0),
                    pa_sim::enemy::Arrival {
                        elite: Some(EliteKind::Blazing),
                        ..Default::default()
                    },
                )
                .unwrap();
            sim.damage_enemy(e, &blow(1.0, false));
            sim.step(&Input::default());
            sim.state.player.health + sim.state.player.resource
        }
        "Shrike's Spur" => {
            around(sim, Vec3::ZERO, 3.0, 6);
            sim.step(&press(Buttons::ABILITY_SHIFT));
            wait(sim, 1.0);
            dealt(name, sim)
        }
        "Cornucopia" => {
            give(sim, "Golden Apple", 1);
            sim.step(&Input::default());
            sim.state.player.coins as f32
        }
        "Wicker Man" => {
            let e = sim
                .spawn_enemy(
                    EnemyKind::PumpkinCrawler,
                    Vec3::new(0.0, 0.0, -20.0),
                    pa_sim::enemy::Arrival {
                        elite: Some(EliteKind::Blazing),
                        ..Default::default()
                    },
                )
                .unwrap();
            around(sim, Vec3::new(0.0, 0.0, -20.0), 2.0, 6);
            sim.damage_enemy(e, &blow(1.0e6, false));
            sim.step(&Input::default());
            wait(sim, 0.5);
            dealt(name, sim)
        }
        "Cider Barrel" => {
            sim.state.player.health = 10.0;
            sim.heal_player(40.0, Source::World, ProcChain::root(1.0));
            sim.step(&Input::default());
            sim.state.player.shield
        }
        "Gilded Mallet" => {
            around(sim, Vec3::ZERO, 1.0, 6);
            run(sim, &press(Buttons::PRIMARY), 10.0, |_| {});
            dealt(name, sim)
        }
        "Bone Orchard" => {
            let mut n = 0;
            run(sim, &Input::default(), 35.0, |s| {
                n += count(s, |e| matches!(e, SimEvent::AllySpawned { .. }))
            });
            n as f32
        }
        "Harvest Clock" => {
            sim.step(&press(Buttons::ABILITY_R));
            wait(sim, 1.0);
            -sim.state.player.abilities[3].cooldown
        }
        "Equinox Bell" => {
            around(sim, Vec3::ZERO, 6.0, 8);
            wait(sim, 41.0);
            dealt(name, sim)
        }
        "Sun-Ripened Vine" => {
            let c = sim.state.player.pos;
            // Inside the blast at one copy, and at the edge of two copies' blast.
            around(sim, c, 6.0, 6);
            around(sim, c, 13.0, 8);
            wait(sim, 11.0);
            dealt(name, sim)
        }
        "Frostbitten Sickle" => {
            sure_crits(sim);
            sim.step(&Input::default());
            let d = dummies(sim, [Vec3::new(0.0, 0.0, -20.0)])[0];
            sim.damage_enemy(d, &blow(1.0, true));
            sim.step(&Input::default());
            sim.state
                .enemies
                .get(d)
                .unwrap()
                .statuses
                .get(StatusKind::Frost)
                .map_or(0.0, |s| s.ticks as f32)
        }
        "Autumn's Ledger" => stat(sim, Stat::CoinGain),
        "Reaping Hook" => {
            around(sim, Vec3::new(0.0, 0.0, -8.0), 2.0, 6);
            run(sim, &press(Buttons::PRIMARY), 15.0, |_| {});
            dealt(name, sim)
        }
        "King's Baton" => {
            around(sim, Vec3::new(0.0, 0.0, -30.0), 2.5, 6);
            slay(sim);
            wait(sim, 2.0);
            dealt(name, sim)
        }
        "Hollow Crown" => {
            let mut untouchable = 0;
            wait(sim, 0.5);
            run(sim, &press(Buttons::ABILITY_SHIFT), 3.0, |s| {
                untouchable = untouchable.max(s.state.player.invulnerable)
            });
            untouchable as f32
        }
        "The Fifth Season" => {
            sim.state.player.health = 10.0;
            run(sim, &press(Buttons::ABILITY_Q), 0.5, |_| {});
            sim.state.player.health
        }
        "Winter's Heart" => {
            let mut lives = 0;
            while sim.state.player_alive() {
                hurt(sim, 1.0e6);
                lives += 1;
                sim.step(&Input::default());
            }
            lives as f32
        }
        _ => panic!("{name} has no observation here: add one that shows what it does"),
    }
}

#[test]
fn every_item_does_something_and_two_do_more() {
    let mut idle = Vec::new();
    for d in items::all() {
        let with = |copies: u32| {
            let mut sim = alone();
            if copies > 0 {
                give(&mut sim, d.name, copies);
            }
            observe(d.name, &mut sim)
        };
        let (none, one, two) = (with(0), with(1), with(2));
        if !(none < one && one < two) {
            idle.push(format!(
                "{}: without {none}, one copy {one}, two copies {two}",
                d.name
            ));
        }
    }
    assert!(idle.is_empty(), "{idle:#?}");
}

#[test]
fn glass_orchard_costs_health() {
    let mut sim = alone();
    let before = sim.state.player.max_health();
    give(&mut sim, "Glass Orchard", 1);
    assert_eq!(sim.state.player.max_health(), before * 0.5);
    assert!(sim.state.player.health <= sim.state.player.max_health());
}
