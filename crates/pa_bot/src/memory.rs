//! What the player remembers: where foes were last seen, since when they have been doing what they do, areas on the
//! ground, things lying about, sites. Fed by percepts, so it is always a reaction time behind.

use std::collections::VecDeque;

use glam::Vec3;
use pa_sim::EntityId;
use pa_sim::enemy::AttackDef;
use pa_sim::math::{flat, flat_distance};
use pa_sim::pickup::PickupKind;

use crate::eyes::{Area, Body, Foe, Loot, MINIMAP, Mark, Percept, Pose, Shot, Stage};

/// Ticks after which a foe neither seen nor on the minimap is forgotten.
const FADE: u64 = 5 * 60;

#[derive(Clone, Copy, Debug)]
pub struct Known {
    pub foe: Foe,
    pub seen: u64,
    /// When the present pose was first noticed.
    pub since: u64,
    /// When its place was last known, by eye or from the minimap.
    pub placed: u64,
    /// Where the player stood when its aim stopped following.
    pub mark: Option<Vec3>,
    /// Health lost since it was first seen, for judging whether fighting it leads anywhere.
    pub life_at_first: f32,
}

impl Known {
    pub fn attack(&self) -> Option<&'static AttackDef> {
        match self.foe.pose {
            Pose::WindUp(i) | Pose::Strike(i) => self.foe.kind.def().attacks.get(i as usize),
            _ => None,
        }
    }

    /// Where it probably is now.
    pub fn at(&self, tick: u64) -> Vec3 {
        let t = (tick - self.placed.min(tick)).min(24) as f32 / 60.0;
        self.foe.pos + self.foe.vel * t
    }

    pub fn in_view(&self, tick: u64, lag: u64) -> bool {
        self.seen + lag + 9 >= tick
    }

    pub fn boss(&self) -> bool {
        self.foe.kind.def().boss
    }
}

#[derive(Default)]
pub struct Memory {
    pub tick: u64,
    pub foes: Vec<Known>,
    /// Dots of the minimap that belong to nobody seen.
    pub strangers: Vec<Vec3>,
    pub areas: Vec<(Area, u64)>,
    pub shots: Vec<Shot>,
    pub seeds: Vec<Vec3>,
    pub loot: Vec<(Loot, u64)>,
    pub sites: Vec<Mark>,
    pub stage: Stage,
    /// When each refuge was first seen.
    pub refuge_since: Vec<(EntityId, u64)>,
    pub noise_at: u64,
    pub wound: Option<(Vec3, u64)>,
    pub kills: u32,
    pub dealt: f32,
    /// The newest percept, for what the display says.
    pub view: Option<Percept>,
    /// Own places of the last seconds.
    trail: VecDeque<(u64, Vec3)>,
}

impl Memory {
    pub fn walk(&mut self, body: &Body) {
        self.trail.push_back((body.tick, body.pos));
        if self.trail.len() > 150 {
            self.trail.pop_front();
        }
    }

    fn stood(&self, tick: u64) -> Option<Vec3> {
        self.trail
            .iter()
            .rev()
            .find(|(t, _)| *t <= tick)
            .or(self.trail.front())
            .map(|t| t.1)
    }

    pub fn take(&mut self, p: Percept, me: Vec3) {
        self.absorb(&p, me);
        self.view = Some(p);
    }

    fn absorb(&mut self, p: &Percept, me: Vec3) {
        self.tick = p.tick;
        for f in &p.foes {
            match self.foes.iter_mut().find(|k| k.foe.id == f.id) {
                Some(k) => {
                    if k.foe.pose != f.pose {
                        k.since = p.tick;
                        if !matches!(f.pose, Pose::Strike(_)) {
                            k.mark = None;
                        }
                    }
                    k.foe = *f;
                    k.seen = p.tick;
                    k.placed = p.tick;
                }
                None => self.foes.push(Known {
                    foe: *f,
                    seen: p.tick,
                    since: p.tick,
                    placed: p.tick,
                    mark: None,
                    life_at_first: f.life,
                }),
            }
        }
        for i in 0..self.foes.len() {
            let k = self.foes[i];
            let Some(a) = k.attack() else { continue };
            let aimed = match k.foe.pose {
                Pose::WindUp(_) => k.since + ((a.anticipation - a.commit) * 60.0) as u64,
                _ => k.since.saturating_sub((a.commit * 60.0) as u64),
            };
            if k.mark.is_none() && p.tick >= aimed {
                self.foes[i].mark = self.stood(aimed);
            }
        }
        self.match_dots(p, me);
        for a in &p.areas {
            match self.areas.iter_mut().find(|k| k.0.id == a.id) {
                Some(k) => *k = (*a, p.tick),
                None => self.areas.push((*a, p.tick)),
            }
        }
        // An area out of view is still believed in for a moment.
        self.areas.retain(|(a, t)| {
            let keep = if a.ring { 20 } else { 70 };
            p.tick - t < keep
        });
        self.shots.clone_from(&p.shots);
        self.seeds.clone_from(&p.seeds);
        for l in &p.loot {
            match self.loot.iter_mut().find(|k| k.0.id == l.id) {
                Some(k) => *k = (*l, p.tick),
                None => self.loot.push((*l, p.tick)),
            }
        }
        // Gone when it is not where it lay although it should be in plain sight; `errands` also crosses out what it
        // has walked over.
        self.loot.retain(|(l, t)| {
            let keep = if matches!(l.kind, PickupKind::Item(_)) {
                7200
            } else {
                1500
            };
            p.tick - t < keep
        });
        self.sites.clone_from(&p.sites);
        self.stage = p.stage.clone();
        let refuges = &self.stage.refuges;
        self.refuge_since
            .retain(|r| refuges.iter().any(|q| q.id == r.0));
        for r in refuges {
            if !self.refuge_since.iter().any(|q| q.0 == r.id) {
                self.refuge_since.push((r.id, p.tick));
            }
        }
        if p.noise {
            self.noise_at = p.tick;
        }
        if let Some(w) = p.wounds.last() {
            self.wound = Some((*w, p.tick));
        }
        self.kills += p.kills;
        self.dealt += p.dealt;
    }

    /// Fits the dots of the minimap to the foes out of view.
    fn match_dots(&mut self, p: &Percept, me: Vec3) {
        let mut free: Vec<Vec3> = p.dots.clone();
        let claim = |free: &mut Vec<Vec3>, at: Vec3, within: f32| {
            let k = (0..free.len()).min_by(|a, b| {
                flat_distance(free[*a], at).total_cmp(&flat_distance(free[*b], at))
            })?;
            (flat_distance(free[k], at) < within).then(|| free.swap_remove(k))
        };
        for k in self.foes.iter().filter(|k| k.seen == p.tick) {
            claim(&mut free, k.foe.pos, 1.5);
        }
        let tick = p.tick;
        self.foes.retain_mut(|k| {
            if k.seen == tick {
                return true;
            }
            let at = k.at(tick);
            if let Some(d) = claim(&mut free, at, 5.0) {
                let step = flat(d - k.foe.pos);
                let t = (tick - k.placed).max(1) as f32 / 60.0;
                k.foe.vel = (step / t).clamp_length_max(12.0);
                k.foe.pos = Vec3::new(d.x, k.foe.pos.y, d.z);
                k.placed = tick;
                // What it does now is unknown.
                if tick - k.seen > 40 && k.foe.pose != Pose::Idle {
                    k.foe.pose = Pose::Idle;
                    k.since = tick;
                    k.mark = None;
                }
                return true;
            }
            // Should be on the minimap and is not: it is gone.
            if flat_distance(at, me) < MINIMAP - 6.0 {
                return tick - k.seen < 20;
            }
            tick - k.placed < FADE
        });
        self.strangers = free;
    }

    /// Crosses out things that are not there any more.
    pub fn picked(&mut self, me: Vec3) {
        self.loot.retain(|(l, t)| {
            // Coins and healing fly over by themselves from a few metres.
            let hand = if matches!(l.kind, PickupKind::Item(_)) {
                1.3
            } else {
                4.5
            };
            !(flat_distance(l.pos, me) < hand && self.tick > t + 30)
        });
    }

    /// Foes close enough to matter, however they are known.
    pub fn near(&self, me: Vec3, within: f32) -> usize {
        let known = self
            .foes
            .iter()
            .filter(|k| flat_distance(k.foe.pos, me) < within)
            .count();
        let dots = self
            .strangers
            .iter()
            .filter(|d| flat_distance(**d, me) < within)
            .count();
        known + dots
    }

    pub fn clear(&mut self) {
        *self = Memory::default();
    }
}
