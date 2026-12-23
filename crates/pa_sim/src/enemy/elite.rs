//! Elite affixes: one twist on top of any archetype.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::{Enemy, GroundHazard};
use crate::chain::Source;
use crate::events::{Flavour, Side};
use crate::field::FieldKind;
use crate::ids::EntityId;
use crate::math::{forward, ticks};
use crate::projectile::{Projectile, ProjectileKind};
use crate::sim::Sim;
use crate::status::{StatusHit, StatusKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EliteKind {
    Blazing,
    Rimed,
    Thorned,
    Gilded,
    Rotting,
}

pub struct EliteDef {
    pub name: &'static str,
    pub description: &'static str,
    pub health: f32,
    pub damage: f32,
    pub speed: f32,
    /// Shield as a share of health.
    pub shield: f32,
    /// Added to blows that carry no status of their own.
    pub on_hit: Option<StatusHit>,
    /// Dropped while it moves, every this many seconds. Damage is a coefficient.
    pub trail: Option<(f32, GroundHazard)>,
    /// Left where it dies.
    pub on_death: Option<GroundHazard>,
    /// Throws this many thorns when hurt, at most once a second.
    pub thorns: u32,
}

const PLAIN: EliteDef = EliteDef {
    name: "",
    description: "",
    health: 2.6,
    damage: 1.35,
    speed: 1.0,
    shield: 0.0,
    on_hit: None,
    trail: None,
    on_death: None,
    thorns: 0,
};

static BLAZING: EliteDef = EliteDef {
    name: "Blazing",
    description: "Sets you alight and leaves burning ground behind.",
    on_hit: Some(StatusHit::new(StatusKind::Burn, 3.0, 4.0)),
    trail: Some((
        0.9,
        GroundHazard {
            kind: FieldKind::FlamePatch,
            radius: 1.2,
            seconds: 2.5,
            damage: 0.35,
            delay: 0.4,
            flavour: Flavour::Fire,
            status: None,
        },
    )),
    ..PLAIN
};

static RIMED: EliteDef = EliteDef {
    name: "Rimed",
    description: "Slows with every blow and bursts into frost when it falls.",
    on_hit: Some(StatusHit::new(StatusKind::Frost, 2.5, 2.0)),
    on_death: Some(GroundHazard {
        kind: FieldKind::FrostPatch,
        radius: 4.0,
        seconds: 1.0,
        damage: 0.8,
        delay: 1.0,
        flavour: Flavour::Frost,
        status: Some(StatusHit::new(StatusKind::Frost, 3.0, 3.0)),
    }),
    ..PLAIN
};

static THORNED: EliteDef = EliteDef {
    name: "Thorned",
    description: "Throws thorns in every direction when hurt.",
    thorns: 8,
    ..PLAIN
};

static GILDED: EliteDef = EliteDef {
    name: "Gilded",
    description: "Plated in gold: half as tough again behind a shield, and quick.",
    speed: 1.2,
    shield: 0.5,
    ..PLAIN
};

static ROTTING: EliteDef = EliteDef {
    name: "Rotting",
    description: "Dies in a cloud of poison that lingers.",
    health: 3.2,
    on_death: Some(GroundHazard {
        kind: FieldKind::PoisonCloud,
        radius: 4.5,
        seconds: 6.0,
        damage: 0.4,
        delay: 0.8,
        flavour: Flavour::Poison,
        status: None,
    }),
    ..PLAIN
};

impl EliteKind {
    pub const ALL: [EliteKind; 5] = [
        Self::Blazing,
        Self::Rimed,
        Self::Thorned,
        Self::Gilded,
        Self::Rotting,
    ];

    pub fn def(self) -> &'static EliteDef {
        match self {
            EliteKind::Blazing => &BLAZING,
            EliteKind::Rimed => &RIMED,
            EliteKind::Thorned => &THORNED,
            EliteKind::Gilded => &GILDED,
            EliteKind::Rotting => &ROTTING,
        }
    }
}

impl Sim {
    pub(super) fn elite_tick(&mut self, id: EntityId, e: &Enemy) {
        let Some((every, hazard)) = e.elite.and_then(|k| k.def().trail) else {
            return;
        };
        if (e.age + id.slot * 7).is_multiple_of(ticks(every)) && e.vel.length() > 1.0 {
            let ground = self.place.ground(e.pos, 0.2, 0.5).y;
            let at = Vec3::new(e.pos.x, ground, e.pos.z);
            self.spawn_hazard(at, &hazard.scaled(e.damage), Source::Enemy(e.kind));
        }
    }

    pub(crate) fn elite_hurt(&mut self, id: EntityId) {
        let Some(e) = self.state.enemies.get_mut(id) else {
            return;
        };
        let thorns = e.elite.map_or(0, |k| k.def().thorns);
        if thorns == 0 || e.retort > 0 {
            return;
        }
        e.retort = ticks(1.0);
        let e = *e;
        for i in 0..thorns {
            let dir = forward(e.yaw + (i as f32 + 0.5) / thorns as f32 * std::f32::consts::TAU);
            let from = e.center() + dir * e.def().radius;
            let mut p = Projectile::new(
                ProjectileKind::Thorn,
                Side::Enemy,
                from,
                dir * 9.0,
                Source::Enemy(e.kind),
            );
            p.damage = e.damage * 0.5;
            p.flavour = Flavour::Nature;
            p.ticks = ticks(2.0);
            self.spawn_projectile(p);
        }
    }

    pub(crate) fn elite_died(&mut self, e: &Enemy, kind: EliteKind) {
        if let Some(h) = kind.def().on_death {
            let at = Vec3::new(e.pos.x, self.place.ground(e.pos, 0.2, 0.5).y, e.pos.z);
            self.spawn_hazard(at, &h.scaled(e.damage), Source::Enemy(e.kind));
        }
    }
}
