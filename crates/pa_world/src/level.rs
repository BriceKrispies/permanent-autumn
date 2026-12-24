//! The generated level: everything the simulation and the renderer need to know about a place.

use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RegionId {
    CiderHill,
    Bellweather,
    Amberwood,
    HighAbbey,
    LastOrchard,
}

impl RegionId {
    pub const ALL: [RegionId; 5] =
        [Self::CiderHill, Self::Bellweather, Self::Amberwood, Self::HighAbbey, Self::LastOrchard];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        ["Cider Hill", "Bellweather Village", "The Amberwood", "The High Abbey", "The Last Orchard"][self as usize]
    }
}

/// Walkable or visible ground material. The discriminant is the splat layer index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Surface {
    Grass,
    Dirt,
    Cobble,
    Rock,
    LeafLitter,
    Crop,
    Moss,
    Snow,
}

/// Regular grid of heights. Sample `(ix, iz)` sits at `origin + (ix, iz) * spacing`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Heightfield {
    pub origin: Vec2,
    pub spacing: f32,
    pub width: u32,
    pub depth: u32,
    pub heights: Vec<f32>,
    /// Weight per `Surface` layer, 0-255, summing to about 255.
    pub splat: Vec<[u8; 8]>,
}

impl Heightfield {
    pub fn flat(half_extent: f32, spacing: f32, y: f32) -> Self {
        let n = (half_extent * 2.0 / spacing) as u32 + 1;
        Heightfield {
            origin: Vec2::splat(-half_extent),
            spacing,
            width: n,
            depth: n,
            heights: vec![y; (n * n) as usize],
            splat: vec![[255, 0, 0, 0, 0, 0, 0, 0]; (n * n) as usize],
        }
    }

    pub fn index(&self, ix: u32, iz: u32) -> usize {
        (iz * self.width + ix) as usize
    }

    pub fn position(&self, ix: u32, iz: u32) -> Vec2 {
        self.origin + Vec2::new(ix as f32, iz as f32) * self.spacing
    }

    pub fn size(&self) -> Vec2 {
        Vec2::new((self.width - 1) as f32, (self.depth - 1) as f32) * self.spacing
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        let p = Vec2::new(x, z) - self.origin;
        p.x >= 0.0 && p.y >= 0.0 && p.x <= self.size().x && p.y <= self.size().y
    }

    /// Height of the triangulated surface (diagonal from (0,0) to (1,1)), clamped at the borders.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let px = ((x - self.origin.x) / self.spacing).clamp(0.0, (self.width - 1) as f32 - 1e-3);
        let pz = ((z - self.origin.y) / self.spacing).clamp(0.0, (self.depth - 1) as f32 - 1e-3);
        let (ix, iz) = (px as u32, pz as u32);
        let (fx, fz) = (px - ix as f32, pz - iz as f32);
        let h = |a, b| self.heights[self.index(ix + a, iz + b)];
        let (h00, h11) = (h(0, 0), h(1, 1));
        if fx >= fz {
            let h10 = h(1, 0);
            h00 + (h10 - h00) * fx + (h11 - h10) * fz
        } else {
            let h01 = h(0, 1);
            h00 + (h01 - h00) * fz + (h11 - h01) * fx
        }
    }

    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = self.spacing;
        let dx = self.height(x + e, z) - self.height(x - e, z);
        let dz = self.height(x, z + e) - self.height(x, z - e);
        Vec3::new(-dx, 2.0 * e, -dz).normalize()
    }

    /// Dominant surface at a point.
    pub fn surface(&self, x: f32, z: f32) -> Surface {
        const S: [Surface; 8] = [
            Surface::Grass, Surface::Dirt, Surface::Cobble, Surface::Rock,
            Surface::LeafLitter, Surface::Crop, Surface::Moss, Surface::Snow,
        ];
        let ix = (((x - self.origin.x) / self.spacing).round().max(0.0) as u32).min(self.width - 1);
        let iz = (((z - self.origin.y) / self.spacing).round().max(0.0) as u32).min(self.depth - 1);
        let w = &self.splat[self.index(ix, iz)];
        let best = (0..8).max_by_key(|&i| (w[i], 8 - i)).unwrap_or(0);
        S[best]
    }
}

/// One placed model. `asset` names a mesh in the asset bundle.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Placement {
    pub asset: String,
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    /// Multiplied into the painted vertex tint.
    pub tint: Vec3,
    /// Dressing (grass, flowers, leaves) may be thinned by the vegetation quality setting.
    pub dressing: bool,
}

/// Solid shapes. All are static.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Collider {
    /// Oriented box: `half` extents, rotated by `yaw` about Y.
    Box { center: Vec3, half: Vec3, yaw: f32 },
    /// Upright cylinder from `base` up by `height`.
    Cylinder { base: Vec3, radius: f32, height: f32 },
    /// Inclined walkable slab from `a` to `b` (centre of the top edge at each end), `half_width` to each side,
    /// `thickness` downward. Bridges, stairs, ramps, rooftops, root paths.
    Ramp { a: Vec3, b: Vec3, half_width: f32, thickness: f32 },
}

/// Where a fight can be staged.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncounterArea {
    pub center: Vec3,
    pub radius: f32,
    /// Points the director may spawn at, checked by validation to be standable and reachable.
    pub spawn_points: Vec<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SiteKind {
    /// Part of the region objective (mill mechanism, village bell, shrine, seasonal dial, root heart).
    Objective,
    Chest,
    LargeChest,
    /// Hidden treasure; not on the map until found.
    Secret,
    Merchant,
    /// Pay health or items for a reward.
    SacrificeShrine,
    /// Start an optional timed fight for a reward.
    ChallengeShrine,
    /// Turn an item into another of the same rarity.
    Recycler,
    /// Choose one of three items.
    ItemChoice,
    /// Breakable prop with coins.
    Breakable,
    /// Starts the boss once the objective is done.
    BossGate,
    /// Leads to the next region once the boss is dead.
    Exit,
    /// A planting plot of the orchard that remembers; what grows there depends on the profile.
    Heirloom,
    /// Cider cask where coins are kept for later runs.
    Cask,
    /// Lantern left where an earlier run ended.
    Grave,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Site {
    pub kind: SiteKind,
    pub position: Vec3,
    pub yaw: f32,
    /// Shown on the map and in prompts, for example "Sluice gate".
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Landmark {
    pub name: String,
    pub icon: String,
    pub position: Vec3,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WaterBody {
    /// Axis-aligned bounds in x/z; the visible shoreline is where the terrain rises above `level`.
    pub min: Vec2,
    pub max: Vec2,
    pub level: f32,
    /// Flow direction and speed in metres per second.
    pub flow: Vec2,
}

/// Coarse navigation grid over the heightfield. Cost 0 is blocked.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NavGrid {
    pub origin: Vec2,
    pub cell: f32,
    pub width: u32,
    pub depth: u32,
    pub cost: Vec<u8>,
    /// Standing height per cell; higher than the terrain on bridges.
    pub floor: Vec<f32>,
}

impl NavGrid {
    pub fn cell_of(&self, x: f32, z: f32) -> Option<(u32, u32)> {
        let p = (Vec2::new(x, z) - self.origin) / self.cell;
        (p.x >= 0.0 && p.y >= 0.0 && (p.x as u32) < self.width && (p.y as u32) < self.depth)
            .then(|| (p.x as u32, p.y as u32))
    }

    pub fn walkable(&self, x: f32, z: f32) -> bool {
        self.cell_of(x, z).is_some_and(|(i, j)| self.cost[(j * self.width + i) as usize] > 0)
    }

    pub fn center(&self, ix: u32, iz: u32) -> Vec3 {
        let p = self.origin + (Vec2::new(ix as f32, iz as f32) + 0.5) * self.cell;
        Vec3::new(p.x, self.floor[(iz * self.width + ix) as usize], p.y)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Level {
    pub region: RegionId,
    pub seed: u64,
    /// Which authored layout configuration was used.
    pub layout: u32,
    pub ground: Heightfield,
    pub water: Vec<WaterBody>,
    pub placements: Vec<Placement>,
    pub colliders: Vec<Collider>,
    pub nav: NavGrid,
    pub player_start: Vec3,
    pub player_yaw: f32,
    pub encounters: Vec<EncounterArea>,
    pub boss_arena: EncounterArea,
    pub sites: Vec<Site>,
    pub landmarks: Vec<Landmark>,
    /// Polylines of paths, for the map.
    pub paths: Vec<Vec<Vec2>>,
    /// Falling below this height puts the player back on safe ground.
    pub kill_height: f32,
}

impl Level {
    /// Flat square with four pillars: for tests and the developer sandbox.
    pub fn sandbox(half_extent: f32) -> Level {
        let ground = Heightfield::flat(half_extent, 2.0, 0.0);
        let mut colliders = Vec::new();
        for (x, z) in [(-12.0, -12.0), (12.0, -12.0), (-12.0, 12.0), (12.0, 12.0)] {
            colliders.push(Collider::Cylinder { base: Vec3::new(x, 0.0, z), radius: 1.0, height: 4.0 });
        }
        let n = (half_extent * 2.0) as u32;
        let mut nav = NavGrid {
            origin: Vec2::splat(-half_extent),
            cell: 1.0,
            width: n,
            depth: n,
            cost: vec![1; (n * n) as usize],
            floor: vec![0.0; (n * n) as usize],
        };
        for i in 0..n {
            for j in 0..n {
                let c = nav.center(i, j);
                let blocked = colliders.iter().any(|k| match k {
                    Collider::Cylinder { base, radius, .. } => {
                        Vec2::new(c.x - base.x, c.z - base.z).length() < radius + 0.6
                    }
                    _ => false,
                });
                if blocked {
                    nav.cost[(j * n + i) as usize] = 0;
                }
            }
        }
        let ring = |r: f32, k: usize| -> Vec<Vec3> {
            (0..k)
                .map(|i| {
                    let a = i as f32 / k as f32 * std::f32::consts::TAU;
                    Vec3::new(a.cos() * r, 0.0, a.sin() * r)
                })
                .collect()
        };
        let area = |r: f32| EncounterArea { center: Vec3::ZERO, radius: r, spawn_points: ring(r * 0.8, 12) };
        Level {
            region: RegionId::CiderHill,
            seed: 0,
            layout: 0,
            ground,
            water: vec![],
            placements: vec![],
            colliders,
            nav,
            player_start: Vec3::ZERO,
            player_yaw: 0.0,
            encounters: vec![area(half_extent * 0.6)],
            boss_arena: area(half_extent * 0.7),
            sites: vec![],
            landmarks: vec![],
            paths: vec![],
            kill_height: -50.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_interpolates_and_is_continuous() {
        let mut h = Heightfield::flat(4.0, 1.0, 0.0);
        let i = h.index(4, 4);
        h.heights[i] = 2.0;
        assert!((h.height(0.0, 0.0) - 2.0).abs() < 1e-2);
        assert!((h.height(0.5, 0.0) - 1.0).abs() < 1e-2);
        assert!((h.height(0.5, 0.4999) - h.height(0.5, 0.5001)).abs() < 1e-2);
    }
}
