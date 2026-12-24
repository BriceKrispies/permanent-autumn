//! Collision shapes of each model, in model space. Models without an entry are not solid.

pub enum Shape {
    Post {
        x: f32,
        z: f32,
        radius: f32,
        height: f32,
        base: f32,
    },
    Block {
        center: [f32; 3],
        half: [f32; 3],
        turn: f32,
    },
    /// Walkable incline; `a` and `b` are the middle of the top edge at each end.
    Slope {
        a: [f32; 3],
        b: [f32; 3],
        half_width: f32,
        thickness: f32,
    },
}

use Shape::*;

const fn post(radius: f32, height: f32) -> Shape {
    Post {
        x: 0.0,
        z: 0.0,
        radius,
        height,
        base: 0.0,
    }
}

const fn block(hx: f32, h: f32, hz: f32) -> Shape {
    Block {
        center: [0.0, h * 0.5 - 0.3, 0.0],
        half: [hx, h * 0.5 + 0.3, hz],
        turn: 0.0,
    }
}

const fn part(center: [f32; 3], half: [f32; 3]) -> Shape {
    Block {
        center,
        half,
        turn: 0.0,
    }
}

const fn slope(a: [f32; 3], b: [f32; 3], half_width: f32, thickness: f32) -> Shape {
    Slope {
        a,
        b,
        half_width,
        thickness,
    }
}

pub fn shapes(asset: &str) -> &'static [Shape] {
    match asset {
        "tree_hero" => const { &[post(1.55, 7.0)] },
        "tree_scarlet_0" => const { &[post(0.5, 4.0)] },
        a if a.starts_with("tree_") => const { &[post(0.42, 3.0)] },
        a if a.starts_with("conifer_") => const { &[post(0.4, 5.0)] },
        "rock_0" => const { &[post(0.8, 0.9)] },
        "rock_1" => const { &[post(0.6, 0.7)] },
        "rock_2" => const { &[post(1.1, 1.2)] },
        "pumpkin_0" | "pumpkin_2" => const { &[post(0.42, 0.6)] },
        "windmill" => const { &[post(5.6, 24.0)] },
        "cottage_0" => const { &[block(4.1, 6.5, 3.1)] },
        "cottage_1" => const { &[block(3.6, 5.5, 2.9)] },
        "barn" => const { &[block(5.1, 7.0, 3.9)] },
        "wall_stone_0" | "wall_stone_1" | "wall_stone_2" => const { &[block(1.0, 1.05, 0.28)] },
        "terrace_wall_0" | "terrace_wall_1" => const { &[block(1.0, 1.5, 0.3)] },
        "fence_0" | "fence_1" => const { &[block(1.25, 1.15, 0.1)] },
        "crate_apples" | "crate_empty" => const { &[block(0.46, 0.62, 0.36)] },
        "barrel" => const { &[post(0.36, 0.95)] },
        "haybale" => const { &[block(0.75, 0.8, 0.5)] },
        "haystack" => const { &[post(1.5, 2.6)] },
        "cart" => const { &[block(0.85, 1.35, 1.6)] },
        "well" => const { &[post(0.95, 1.1)] },
        "signpost" => const { &[post(0.12, 2.2)] },
        "bridge_stone" => {
            const {
                &[
                    slope([-6.6, 0.0, 0.0], [-2.6, 1.05, 0.0], 1.6, 1.2),
                    slope([-2.6, 1.05, 0.0], [2.6, 1.05, 0.0], 1.6, 0.9),
                    slope([2.6, 1.05, 0.0], [6.6, 0.0, 0.0], 1.6, 1.2),
                    part([0.0, 1.1, 1.75], [6.6, 0.95, 0.2]),
                    part([0.0, 1.1, -1.75], [6.6, 0.95, 0.2]),
                ]
            }
        }
        "mill_gear" | "mill_sluice" | "mill_brake" => const { &[post(0.8, 1.6)] },
        // Amberwood. Sizes are copied from assets_src/blender/amberwood.py: keep both in step.
        "aw_tree_0" | "aw_tree_1" | "aw_tree_2" => const { &[post(1.3, 3.0)] },
        "aw_tree_hollow" => const { &[post(1.6, 3.0)] },
        "aw_tree_mid_0" | "aw_tree_mid_1" => const { &[post(0.6, 3.0)] },
        "aw_tree_slim_0" | "aw_tree_slim_1" | "aw_tree_slim_2" => const { &[post(0.5, 3.0)] },
        "aw_root_arch" => const { &[part([-3.2, 1.5, 0.0], [0.7, 1.5, 0.7]), part([3.2, 1.5, 0.0], [0.7, 1.5, 0.7])] },
        "aw_antler_shrine" => const { &[part([0.0, 1.8, 0.0], [6.4, 1.8, 1.9])] },
        "aw_sapling" => const { &[post(0.35, 1.6)] },
        "aw_log" => const { &[part([0.0, 0.45, 0.0], [2.1, 0.5, 0.5])] },
        "aw_mushroom_0" => const { &[post(0.45, 4.6)] },
        "aw_mushroom_1" => const { &[post(0.35, 2.3)] },
        "aw_arch" => const { &[part([-1.9, 1.4, 0.0], [0.5, 1.4, 0.6]), part([1.9, 1.4, 0.0], [0.5, 1.4, 0.6])] },
        "aw_column" => const { &[post(0.6, 3.4)] },
        "aw_column_fallen" => const { &[part([1.8, 0.45, 0.0], [2.5, 0.65, 0.75])] },
        "aw_stairs" => const { &[slope([-1.8, 0.0, 0.0], [1.8, 1.0, 0.0], 2.0, 0.6)] },
        "aw_statue" => const { &[part([0.0, 0.5, 0.0], [0.7, 0.6, 0.7]), part([2.2, 0.4, 0.0], [1.3, 0.45, 0.5])] },
        "aw_standing_stone" => const { &[post(0.6, 2.6)] },
        "aw_ruin_wall" => const { &[part([0.0, 0.8, 0.0], [1.5, 0.8, 0.3])] },
        "aw_shrine_stele" => const { &[part([0.0, 0.6, 0.0], [1.1, 0.6, 1.1])] },
        "aw_shrine_root" => const { &[post(1.25, 1.6)] },
        "aw_shrine_altar" => const { &[post(1.3, 1.5)] },
        "aw_root_bridge" => const { &[
            slope([-20.0, 0.0, 0.0], [-16.0, 1.0, 0.0], 1.5, 0.9),
            slope([-16.0, 1.0, 0.0], [16.0, 1.0, 0.0], 1.5, 0.9),
            slope([16.0, 1.0, 0.0], [20.0, 0.0, 0.0], 1.5, 0.9),
        ] },
        "aw_causeway" => const { &[
            slope([-7.0, 0.0, 0.0], [-3.5, 2.3, 0.0], 1.4, 0.9),
            slope([-3.5, 2.3, 0.0], [3.5, 2.3, 0.0], 1.4, 0.9),
            slope([3.5, 2.3, 0.0], [7.0, 0.0, 0.0], 1.4, 0.9),
        ] },
        // The High Abbey: sizes match assets_src/blender/abbey.py.
        "ha_chapel_abbey" => const { &[
            part([0.0, 6.3, 0.1], [9.5, 6.5, 12.4]), part([0.0, 5.0, -13.0], [3.0, 5.0, 0.7]),
            part([-11.6, 4.4, -9.0], [0.7, 4.4, 0.7]), part([-11.6, 4.4, -4.5], [0.7, 4.4, 0.7]), part([-11.6, 4.4, 0.0], [0.7, 4.4, 0.7]), part([-11.6, 4.4, 4.5], [0.7, 4.4, 0.7]),
            part([11.6, 4.4, -9.0], [0.7, 4.4, 0.7]), part([11.6, 4.4, -4.5], [0.7, 4.4, 0.7]), part([11.6, 4.4, 0.0], [0.7, 4.4, 0.7]), part([11.6, 4.4, 4.5], [0.7, 4.4, 0.7]),
        ] },
        "ha_tower" => const { &[block(2.5, 21.0, 2.5)] },
        "ha_gate" => const { &[part([-4.75, 4.5, 0.0], [2.25, 4.5, 2.5]), part([4.75, 4.5, 0.0], [2.25, 4.5, 2.5])] },
        "ha_library" => const { &[
            part([0.0, 3.5, 3.7], [9.0, 3.5, 0.3]), part([0.0, 3.5, -3.7], [9.0, 3.5, 0.3]),
            part([-8.7, 3.5, 2.75], [0.3, 3.5, 1.25]), part([-8.7, 3.5, -2.75], [0.3, 3.5, 1.25]),
            part([8.7, 3.5, 2.75], [0.3, 3.5, 1.25]), part([8.7, 3.5, -2.75], [0.3, 3.5, 1.25]),
        ] },
        "ha_arcade" => const { &[part([-2.875, 2.5, 0.0], [0.125, 2.5, 0.3]), part([0.0, 2.5, 0.0], [0.25, 2.5, 0.3]), part([2.875, 2.5, 0.0], [0.125, 2.5, 0.3])] },
        "ha_bulwark" => const { &[block(1.0, 1.3, 0.22)] },
        "ha_stair" => const { &[
            slope([-8.0, 0.0, 0.0], [8.0, 4.0, 0.0], 1.8, 0.6),
            part([0.0, 2.8, 2.0], [8.0, 2.8, 0.15]), part([0.0, 2.8, -2.0], [8.0, 2.8, 0.15]),
        ] },
        "ha_bridge_short" => const { &[
            slope([-8.0, 0.0, 0.0], [8.0, 0.0, 0.0], 2.2, 0.5),
            part([0.0, 0.6, 2.4], [8.0, 0.6, 0.06]), part([0.0, 0.6, -2.4], [8.0, 0.6, 0.06]),
        ] },
        "ha_bridge_long" => const { &[
            slope([-17.0, 0.0, 0.0], [17.0, 0.0, 0.0], 2.2, 0.5),
            part([0.0, 0.6, 2.4], [17.0, 0.6, 0.06]), part([0.0, 0.6, -2.4], [17.0, 0.6, 0.06]),
        ] },
        "ha_orrery" => const { &[part([-7.2, 7.0, 0.0], [0.95, 7.0, 0.95]), part([7.2, 7.0, 0.0], [0.95, 7.0, 0.95])] },
        "ha_dial" => const { &[post(1.3, 2.4)] },
        "ha_dec_fountain_0" | "ha_dec_fountain_1" => const { &[post(1.95, 1.2)] },
        "ha_dec_blossom" => const { &[block(0.95, 1.0, 0.95)] },
        "ha_dec_wheat" => const { &[block(1.7, 0.5, 0.8)] },
        "ha_dec_canopy" => const { &[
            part([-2.1, 1.65, -2.1], [0.12, 1.65, 0.12]), part([2.1, 1.65, -2.1], [0.12, 1.65, 0.12]),
            part([-2.1, 1.65, 2.1], [0.12, 1.65, 0.12]), part([2.1, 1.65, 2.1], [0.12, 1.65, 0.12]),
        ] },
        "ha_dec_press" => const { &[block(1.5, 1.2, 1.1)] },
        "ha_dec_bare" => const { &[post(0.35, 3.0)] },
        "ha_dec_bench" => const { &[block(1.1, 0.9, 0.35)] },
        "ha_dec_lectern" => const { &[post(0.4, 1.3)] },
        "ha_dec_wall" => const { &[block(2.0, 1.3, 0.35)] },
        "ha_garden_bed" => const { &[block(1.2, 0.36, 0.7)] },
        "ha_maple_0" | "ha_maple_1" | "ha_maple_2" => const { &[post(0.5, 3.0)] },
        a if a.starts_with("ha_statue_") => const { &[post(1.0, 5.5)] },
        "ha_brazier" => const { &[post(0.55, 1.2)] },
        "ha_standard" => const { &[post(0.2, 8.0)] },
        // Bellweather. Sizes mirror assets_src/blender/bellweather.py (house() footprints are (W + jetty) and (D + 2 jetty) plus 0.1 of clearance).
        "bw_house_a" => const { &[block(3.65, 4.7, 3.0)] },
        "bw_house_b" => const { &[block(3.03, 4.2, 2.65)] },
        "bw_watermill" => const { &[block(2.73, 4.3, 2.55)] },
        "bw_house_c" => const { &[block(2.35, 5.0, 3.15)] },
        "bw_house_f" => const { &[block(3.02, 5.0, 3.32)] },
        "bw_house_d" => {
            const {
                &[
                    block(3.8, 5.0, 2.9),
                    Post {
                        x: 2.2,
                        z: 1.38,
                        radius: 1.45,
                        height: 6.0,
                        base: 0.0,
                    },
                ]
            }
        }
        "bw_house_e" => {
            const {
                &[
                    part([-2.975, 1.5, 0.0], [1.575, 1.5, 2.95]),
                    part([2.975, 1.5, 0.0], [1.575, 1.5, 2.95]),
                ]
            }
        }
        "bw_tower" => const { &[block(4.55, 24.0, 4.55)] },
        "bw_fountain" => const { &[post(2.6, 1.0)] },
        "bw_tent" => const { &[post(3.3, 3.0)] },
        "bw_gwall" => const { &[block(2.1, 4.4, 0.7)] },
        "bw_podium" => const { &[block(3.0, 0.9, 2.2)] },
        "bw_gate" => {
            const {
                &[
                    Post {
                        x: -4.0,
                        z: 0.0,
                        radius: 0.45,
                        height: 6.0,
                        base: 0.0,
                    },
                    Post {
                        x: 4.0,
                        z: 0.0,
                        radius: 0.45,
                        height: 6.0,
                        base: 0.0,
                    },
                ]
            }
        }
        "bw_banner" => const { &[post(0.18, 9.0)] },
        "bw_stall_a" | "bw_stall_b" | "bw_stall_c" => const { &[block(1.6, 2.2, 1.0)] },
        "bw_barrels" => const { &[block(0.8, 1.9, 0.45)] },
        "bw_planter" => const { &[block(0.65, 0.5, 0.25)] },
        "bw_table" => const { &[block(1.1, 0.9, 0.45)] },
        "bw_lamp" => const { &[post(0.14, 3.2)] },
        "bw_quay" => const { &[block(1.02, 1.3, 0.45)] },
        "bw_stand" => const { &[block(2.6, 2.0, 1.25)] },
        "bw_pole" => const { &[post(0.2, 8.0)] },
        "bw_bell_frame" => {
            const {
                &[
                    Post {
                        x: -0.9,
                        z: 0.0,
                        radius: 0.16,
                        height: 3.2,
                        base: 0.0,
                    },
                    Post {
                        x: 0.9,
                        z: 0.0,
                        radius: 0.16,
                        height: 3.2,
                        base: 0.0,
                    },
                ]
            }
        }
        // Walk-in shells: wall parts leave a 1.6 m doorway in the front wall (+Z).
        "bw_bakery" => {
            const {
                &[
                    part([0.0, 1.5, -2.325], [3.2, 1.5, 0.175]),
                    part([-3.025, 1.5, 0.0], [0.175, 1.5, 2.5]),
                    part([3.025, 1.5, 0.0], [0.175, 1.5, 2.5]),
                    part([2.0, 1.5, 2.325], [1.2, 1.5, 0.175]),
                    part([-2.0, 1.5, 2.325], [1.2, 1.5, 0.175]),
                    part([0.0, 0.6, -1.6], [0.8, 0.6, 0.5]),
                    part([2.1, 0.5, 0.0], [0.4, 0.5, 1.1]),
                ]
            }
        }
        "bw_tavern" => {
            const {
                &[
                    part([0.0, 1.5, -2.825], [4.0, 1.5, 0.175]),
                    part([-3.825, 1.5, 0.0], [0.175, 1.5, 3.0]),
                    part([3.825, 1.5, 0.0], [0.175, 1.5, 3.0]),
                    part([2.4, 1.5, 2.825], [1.6, 1.5, 0.175]),
                    part([-2.4, 1.5, 2.825], [1.6, 1.5, 0.175]),
                    part([-2.9, 0.55, 0.0], [0.45, 0.55, 2.0]),
                    part([1.2, 0.45, -1.2], [0.5, 0.45, 0.5]),
                    part([1.2, 0.45, 1.3], [0.5, 0.45, 0.5]),
                ]
            }
        }
        "bw_workshop" => {
            const {
                &[
                    part([0.0, 1.4, -2.325], [3.0, 1.4, 0.175]),
                    part([-2.825, 1.4, 0.0], [0.175, 1.4, 2.5]),
                    part([2.825, 1.4, 0.0], [0.175, 1.4, 2.5]),
                    part([-1.8, 0.5, -1.5], [0.9, 0.5, 0.45]),
                ]
            }
        }
        // Upper walkway over the canal: deck at 3.6 m, stairs of 31 degrees at each end, railings along the deck.
        "bw_gallery" => {
            const {
                &[
                    slope([0.0, 3.6, -4.4], [0.0, 3.6, 4.4], 1.3, 0.3),
                    part([1.25, 4.1, 0.0], [0.05, 0.5, 4.4]),
                    part([-1.25, 4.1, 0.0], [0.05, 0.5, 4.4]),
                ]
            }
        }
        "bw_stair" => const { &[slope([0.0, 0.0, 0.0], [0.0, 3.6, 6.0], 1.3, 0.3)] },
        "bw_bridge" => {
            const {
                &[
                    slope([-3.2, 0.0, 0.0], [-1.0, 1.0, 0.0], 1.4, 0.5),
                    slope([-1.0, 1.0, 0.0], [1.0, 1.0, 0.0], 1.4, 0.5),
                    slope([1.0, 1.0, 0.0], [3.2, 0.0, 0.0], 1.4, 0.5),
                ]
            }
        }
        _ => &[],
    }
}
