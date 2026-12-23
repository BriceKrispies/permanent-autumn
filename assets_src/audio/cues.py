"""How every sound of the game is put together from the CC0 recordings in sources.json.

A variant is a list of layers; a layer is "pack:recording key=value ...":
  p pitch   g gain   d delay (s)   lp/hp filter (Hz)   from/len cut (s)   in/out fades (s)   rev reversed
  room tail of a stone hall (s)
"""

CUES = {}


def cue(name, variants, bus="effects", gain=1.0, reach=45.0, limit=4, gap=0.03, vary=0.06, looped=False):
    CUES[name] = dict(
        variants=[v if isinstance(v, list) else [v] for v in variants],
        bus=bus, gain=gain, reach=reach, limit=limit, gap=gap, vary=vary, looped=looped,
    )


def each(pattern, numbers, tail=""):
    return [pattern.format(n) + tail for n in numbers]


# --- Steps -------------------------------------------------------------------------------------
cue("step_grass", [[f"rustle:rustle{n:02} g=0.5 len=0.28 out=0.12 lp=7000", f"rpg_kenney:footstep0{k} g=0.7 lp=900"]
                   for n, k in ((9, 1), (10, 2), (15, 3), (17, 4), (18, 8))], gain=0.30, reach=22, gap=0.12)
cue("step_leaves", [["steps:leaves01", "rpg_kenney:footstep01 g=0.5 lp=700"], ["steps:leaves02", "rpg_kenney:footstep03 g=0.5 lp=700"],
                    ["rustle:rustle16 len=0.4 out=0.15", "rpg_kenney:footstep04 g=0.6 lp=700"],
                    ["rustle:rustle09", "rpg_kenney:footstep05 g=0.6 lp=700"]], gain=0.36, reach=24, gap=0.12)
cue("step_dirt", [["steps:gravel len=0.3 out=0.15 lp=4000 g=0.6", "rpg_kenney:footstep05"],
                  ["steps:mud02 g=0.5 lp=3500", "rpg_kenney:footstep06"], ["steps:gravel from=0.3 g=0.5 lp=4000", "rpg_kenney:footstep09"]],
    gain=0.34, reach=22, gap=0.12)
cue("step_stone", [[f"rpg_kenney:footstep0{n}", "steps:stone01 g=0.6"] for n in (0, 1, 2, 3, 7, 8)], gain=0.36, reach=26, gap=0.12)
cue("step_snow", each("snow:Corsica_S-Walking_on_snow_covered_gravel_{:02}", (1, 4, 8, 9, 12, 16), " len=0.45 out=0.12"), gain=0.34, reach=22, gap=0.12)
cue("step_wet", [f"water40:splash_{n:02} g=0.7 lp=5000 len=0.35 out=0.15" for n in (3, 9, 10, 14, 15)], gain=0.34, reach=26, gap=0.12)
cue("land_soft", [["rpg_kenney:footstep06 p=0.7", "rustle:rustle16 g=0.5"], ["rpg_art:cloth-heavy p=0.8", "rpg_kenney:footstep05 p=0.7"]], gain=0.6)
cue("land_hard", [["sfx100:slam_03 p=0.8 lp=1500", "rpg80:stones_01 g=0.4"], ["breaking:bfh1_hit_07 p=0.8", "rpg_art:cloth-heavy"]], gain=0.8)
cue("jump", ["rpg_art:cloth p=1.1", "rpg_kenney:cloth4", "rpg_kenney:cloth2 p=1.2"], gain=0.4)
cue("jump_air", [["rustle:rustle09 g=0.6", "battle:swish_3 p=1.2"], ["rustle:rustle10 g=0.6", "battle:swish_4 p=0.9"]], gain=0.5)

# --- Dashes ------------------------------------------------------------------------------------
cue("dash_run", [["battle:swish_3 p=0.6", "rustle:rustle12 g=0.5 len=0.6 out=0.3"]], gain=0.7)
cue("dash_burrow", [["breaking:bfh1_rock_falling_03 p=0.7", "rustle:rustle05 g=0.7", "earth:Earth g=0.5 len=0.8 out=0.4"]], gain=0.8)
cue("dash_flock", [["crow:crow_caw p=0.9 g=0.7", "rpg_kenney:bookFlip2 p=0.7", "rpg_kenney:bookFlip1 p=0.8 d=0.12", "rpg_kenney:bookFlip2 p=0.6 d=0.25"]], gain=0.8)
cue("dash_leap", [["battle:swish_3 p=0.75", "sfx100:spring_07 g=0.25 p=0.7", "rpg_kenney:cloth1"]], gain=0.7)
cue("dash_furrow", [["battle:swish_3 p=0.5", "metalwood:metal_sheet_03 g=0.3 p=0.6", "breaking:bfh1_rock_falling_01 p=0.8 g=0.7"]], gain=0.9)

# --- Orchard Witch -----------------------------------------------------------------------------
cue("shot_seed", [[f"sfx100:plop_0{n}", "magical:magical_5 g=0.35 len=0.4 out=0.3 p=1.5", f"rpg80:wood_0{k} g=0.5 p=1.2"]
                  for n, k in ((1, 1), (2, 2), (1, 3), (2, 5))], gain=0.55, gap=0.05, limit=5)
cue("shot_thorns", [["battle:swish_4 p=0.8", "metalwood:wood_cracking_04 g=0.7", "magical:magical_7 g=0.4 len=0.6 out=0.4"]], gain=0.7)
cue("bloom", [["magical:magical_3 p=1.1", "rustle:rustle02 g=0.6", "spells:healing g=0.5 len=1.6 out=0.8 p=1.6"]], gain=0.8)
cue("roots", [["breaking:bfh1_wood_falling_01 p=0.6", "earth:Earth p=0.9", "metalwood:wood_squeak_01 p=0.4 g=0.7"]], gain=0.9)
cue("harvest_storm", [["magical:magical_4 p=0.7", "earth:Earth p=0.7", "rustle:rustle07 g=0.7"]], gain=1.0, reach=80)

# --- Blades, bows, crows -----------------------------------------------------------------------
cue("swing_scythe", [["battle:swish_3 p=0.55", "rpg80:blade_01 p=0.7 g=0.35"], ["battle:swish_2 p=0.4", "rpg80:blade_02 p=0.65 g=0.35"],
                     ["battle:swish_4 p=0.5", "rpg80:blade_03 p=0.7 g=0.35"]], gain=0.75, gap=0.08)
cue("crescent", [["battle:swish_3 p=0.45", "rpg_art:sword-unsheathe2 g=0.4 p=0.7", "magical:magical_5 g=0.4 p=0.8 len=0.8 out=0.5"]], gain=0.8)
cue("bow_draw", [["rpg_kenney:creak1 g=0.7 p=1.2", "rpg_kenney:handleSmallLeather g=0.7"], ["rpg_kenney:creak2 g=0.6 p=1.4", "rpg_kenney:handleSmallLeather"]], gain=0.45, limit=1)
cue("bow_shot", [["battle:Bow p=0.9", "battle:swish_4 p=1.1 g=0.6"], ["battle:Bow", "battle:swish_2 p=1.2 g=0.7"], ["battle:Bow p=1.08", "battle:swish_4 g=0.6"]], gain=0.7, gap=0.05)
cue("bow_heavy", [["battle:Bow p=0.65", "sfx100:spring_05 g=0.4", "battle:swish_3 p=0.8"]], gain=0.9)
cue("crow_send", [["crow:crow_caw p=1.05 g=0.6", "rpg_kenney:bookFlip3 p=0.7"], ["crow2:crow_0 p=1.2 g=0.6", "rpg_kenney:bookFlip2 p=0.9 g=0.6"],
                  ["crow:crow_caw p=1.2 g=0.5", "rpg_kenney:bookFlip3 p=0.8"]], gain=0.55, gap=0.1)
cue("terror", [["creature80:scream_02 p=0.55 room=1.5", "crow:crow_caw p=0.6", "magical:magical_2 p=0.5"]], gain=0.9, reach=80, limit=1)
cue("charge", ["loops30:weird_03 p=0.8 lp=2500"], gain=0.22, looped=True, vary=0)
cue("transform", [["magical:magical_4 p=0.6", "spells:teleport g=0.6 len=2.0 out=1.0", "sfx100:gong_01 p=0.5 g=0.5"]], gain=0.9)

# --- Projectiles and magic ---------------------------------------------------------------------
cue("hit_wood", [["breaking:bfh1_wood_hit_03", "metalwood:wood_hit_03 g=0.5"], ["metalwood:wood_hit_07", "rustle:rustle15 g=0.3"], ["metalwood:wood_hit_08", "metalwood:wood_cracking_02 g=0.4"]], gain=0.55, limit=6)
cue("hit_flesh", [["breaking:bfh1_hit_06", "rustle:rustle10 g=0.4 len=0.2 out=0.1"], ["breaking:bfh1_hit_08", "rpg_art:cloth-heavy g=0.8"], ["rpg80:creature_misc_01 g=0.6", "breaking:bfh1_hit_03 g=0.6"], ["sfx100:hit_04", "rpg80:wood_03 g=0.4"]], gain=0.6, limit=6)
cue("hit_critical", [["breaking:bfh1_hit_01 p=0.8", "metalwood:wood_breaking_01", "sfx100:bell_02 g=0.2 p=0.8"], ["sfx100:hit_03 p=0.8", "metalwood:wood_breaking_02", "rpg80:item_gem_01 g=0.3"]], gain=0.85, limit=3)
cue("weak_point", [["bell:bell_ding2 g=0.5 p=1.3", "breaking:bfh1_glass_breaking_02 g=0.4"]], gain=0.6, limit=2, gap=0.08)
cue("kill", [["rpg80:item_wood_02 p=0.9", "bell:bell_ding1 g=0.35 p=0.75"], ["rpg80:wood_03", "bell:bell_ding1 g=0.35 p=0.8"]], gain=0.45, bus="effects", limit=2, gap=0.05)
cue("block", [["breaking:bfh1_metal_hit_02", "rpg80:metal_01 g=0.4"], ["breaking:bfh1_metal_hit_04", "metalwood:metal_hit_03 g=0.6"]], gain=0.6, gap=0.06)
cue("shield_break", [["ice:LedasLuzta4", "breaking:bfh1_glass_breaking_06 g=0.6"]], gain=0.7)
cue("boom", [["breaking:bfh1_hit_02 p=0.6", "sfx100:explosion p=0.5", "rpg80:stones_02 g=0.5 d=0.05"], ["breaking:bfh1_hit_07 p=0.55", "breaking:bfh1_rock_falling_01 g=0.6", "sfx100:slam_02 p=0.6"]], gain=0.95, reach=80, limit=5, gap=0.05)
cue("boom_fire", [["rpg80:spell_fire_06 p=0.7", "breaking:bfh1_hit_02 p=0.6"], ["rpg80:spell_fire_01 p=0.7", "breaking:bfh1_hit_07 p=0.6"]], gain=0.9, reach=80, gap=0.05)
cue("boom_nature", [["breaking:bfh1_hit_07 p=0.8", "rustle:rustle02 g=0.8", "metalwood:wood_cracking_03 g=0.5"], ["breaking:bfh1_hit_02 p=0.9", "rustle:rustle12 g=0.8"]], gain=0.75, reach=60, gap=0.05)
cue("boom_poison", [["water40:slime_13 p=0.7", "breaking:bfh1_hit_07 g=0.6"], ["water40:slime_10 p=0.7", "water40:bubble_03 g=0.7"]], gain=0.75, gap=0.05)
cue("boom_frost", [["ice:LedasLuzta33 p=0.8", "breaking:bfh1_hit_02 g=0.6"], ["ice:LedasLuzta5 p=0.8", "sfx100:slam_02 g=0.6"]], gain=0.8, reach=70, gap=0.05)
cue("boom_sound", [["sfx100:gong_01 p=0.6 room=1.5", "breaking:bfh1_hit_02"], ["sfx100:gong_01 p=0.5 room=1.5"]], gain=0.8, reach=90, gap=0.1)
cue("boom_wind", [["battle:swish_3 p=0.35", "rustle:rustle04 g=0.7"]], gain=0.8, reach=60, gap=0.05)
cue("lightning", [["spells:electricspell from=0.4 len=0.6 out=0.4", "breaking:bfh1_hit_01 g=0.6"], ["spells:electricspell from=2.2 len=0.5 out=0.3", "sfx100:shot_02 g=0.5"]], gain=0.6, limit=3, gap=0.07)
cue("status_burn", ["rpg80:spell_fire_07", "flame:flame_0"], gain=0.4, limit=2, gap=0.15)
cue("status_poison", ["water40:slime_15", "water40:bubble_01"], gain=0.4, limit=2, gap=0.15)
cue("status_frost", ["ice:LedasLuzta2 p=0.9", "ice:LedasLuzta p=0.9"], gain=0.35, limit=2, gap=0.15)
cue("status_other", ["magical:magical_6 g=0.8 len=0.6 out=0.4"], gain=0.3, limit=2, gap=0.2)
cue("enemy_shot", [["battle:swish_2 p=0.7", "rpg80:creature_misc_04 g=0.3"], ["battle:swish_4 p=0.7", "rpg80:creature_misc_08 g=0.25"]], gain=0.6, gap=0.05)
cue("enemy_shot_magic", [["rpg80:spell_01 p=0.8", "battle:swish_4 g=0.5"], ["rpg_art:magic1 p=0.9"]], gain=0.55, gap=0.06)
cue("field_open", [["earth:Earth p=0.8 len=1.4 out=0.7", "rustle:rustle05 g=0.4"]], gain=0.5, limit=2, gap=0.2)
cue("fire_burning", ["rpg80:spell_fire_03 p=0.6 lp=3000"], gain=0.45, reach=22, looped=True, vary=0)
cue("vortex", ["windloop:wind p=1.3"], gain=0.8, reach=35, looped=True, vary=0)
cue("bubbling", ["loops30:water_boiling p=0.8"], gain=0.4, reach=18, looped=True, vary=0)
cue("fly_by", ["loops30:noise_02 lp=1200 hp=200"], gain=0.12, reach=9, looped=True, vary=0)

# --- The player --------------------------------------------------------------------------------
cue("hurt", [["creature80:hurt_05 g=0.5 lp=1500", "breaking:bfh1_hit_07"], ["creature80:hurt_04 g=0.6", "sfx100:hit_04"], ["breaking:bfh1_hit_02 p=1.1", "rpg_art:cloth-heavy"]], gain=0.85, limit=2, gap=0.1)
cue("hurt_shield", [["breaking:bfh1_glass_hit_02 p=0.7", "breaking:bfh1_hit_06"]], gain=0.6, gap=0.1)
cue("heal", ["magical:magical_6 p=1.3 g=0.7 len=0.7 out=0.5"], gain=0.35, limit=1, gap=0.5)
cue("die", [["sfx100:gong_01 p=0.35 room=3", "creature80:breath p=0.6", "rustle:rustle04 g=0.7"]], gain=1.0, limit=1)
cue("spared", [["bell:bell_ding3 p=0.6 room=2", "magical:magical_1 p=0.8"]], gain=0.9, limit=1)
cue("heartbeat", [["breaking:bfh1_wood_hit_02 p=0.5 lp=200", "breaking:bfh1_wood_hit_02 p=0.45 lp=200 d=0.22 g=0.7"]], gain=0.9, limit=1, gap=0.5, vary=0.0)

# --- Voices ------------------------------------------------------------------------------------
def voice(name, wind, hurt, die, idle=None, reach=55, gain=0.7):
    cue(f"{name}_attack", wind, gain=gain, reach=reach, limit=3, gap=0.12, vary=0.1)
    cue(f"{name}_hurt", hurt, gain=gain * 0.75, reach=reach * 0.8, limit=2, gap=0.12, vary=0.12)
    cue(f"{name}_die", die, gain=gain * 1.1, reach=reach, limit=3, gap=0.05, vary=0.1)
    if idle:
        cue(f"{name}_idle", idle, gain=gain * 0.55, reach=reach * 0.7, limit=2, gap=0.6, vary=0.12)


voice("straw", [["rustle:rustle02 p=0.9", "rpg_art:shade14 p=0.8"], ["rustle:rustle12 p=0.9", "rpg_art:shade15 p=0.7"], ["rustle:rustle19", "rpg_art:shade5 p=0.75"]],
      [["rustle:rustle09", "rpg_art:shade1 p=0.9 g=0.7"], ["rustle:rustle17", "rpg_art:shade2 p=0.9 g=0.7"]],
      [["rustle:rustle01", "metalwood:wood_breaking_01 p=0.8", "rpg_art:shade8 p=0.7 g=0.8"], ["rustle:rustle14", "breaking:bfh1_wood_falling_01", "rpg_art:shade7 p=0.7 g=0.8"]],
      [["rustle:rustle11 g=0.6", "rpg_kenney:creak2 p=0.7 g=0.4"], ["rustle:rustle20 g=0.6"]])
voice("bug", ["creature80:bug_02 p=0.7", "creature80:bug_04 p=0.6", "rpg_art:bite-small3 p=0.8"], ["creature80:bug_03 p=0.8", "rpg_art:bite-small"],
      [["water40:slime_08 p=0.8", "metalwood:wood_breaking_02", "creature80:bug_04 p=0.5"], ["water40:slime_02 p=0.7", "breaking:bfh1_hit_08", "creature80:bug_02 p=0.5"]],
      ["creature80:bug_01 p=0.7", "creature80:bug_03 p=0.6 g=0.6"])
voice("wood", [["rpg_kenney:creak1 p=0.7", "rpg_art:ogre2 p=0.7 g=0.6"], ["rpg_kenney:creak2 p=0.8", "rpg_art:ogre4 p=0.7 g=0.6"]],
      ["metalwood:wood_hit_03 p=0.8", "metalwood:wood_cracking_04 p=0.6"],
      [["breaking:bfh1_wood_falling_01 p=0.7", "metalwood:wood_breaking_01 p=0.6", "rpg_art:ogre3 p=0.6"], ["metalwood:wood_falling_05 p=0.7", "metalwood:wood_breaking_02 p=0.6"]],
      ["rpg_kenney:creak3 p=0.7", "metalwood:wood_squeak_01 p=0.5"])
voice("metal", [["metalwood:metal_sheet_03 p=0.7", "rpg_art:sword-unsheathe3 g=0.4"], ["rpg_art:chainmail2 p=0.8", "rpg80:metal_02 p=0.7 g=0.4"]],
      ["breaking:bfh1_metal_hit_05", "rpg_art:chainmail1", "breaking:bfh1_metal_hit_03 p=0.8"],
      [["metalwood:metal_falling_01 p=0.8", "breaking:bfh1_metal_falling_02 p=0.7"], ["breaking:bfh1_metal_falling_01 p=0.7", "metalwood:metal_falling_02 p=0.8"]],
      ["rpg_art:armor-light p=0.8", "rpg80:chain_01 p=0.7 g=0.4"])
voice("golem", [["rpg_art:giant2 p=0.6", "earth:Earth g=0.4 len=0.8 out=0.4"], ["rpg_art:giant5 p=0.6", "rustle:rustle05 g=0.5"], ["rpg_art:giant4 p=0.55"]],
      ["rpg_art:giant3 p=0.7", "rpg_art:giant1 p=0.7"],
      [["rpg_art:giant2 p=0.45", "breaking:bfh1_rock_falling_03 p=0.6", "rustle:rustle04"], ["rpg_art:giant5 p=0.45", "breaking:bfh1_rock_falling_01 p=0.6", "sfx100:slam_03 p=0.6"]],
      ["creature80:snore p=0.5", "creature80:monster_04 p=0.9"], reach=75, gain=0.85)
voice("spirit", [["rpg_art:shade12 p=1.1", "magical:magical_7 g=0.3 p=0.8"], ["rpg_art:shade13 p=1.1"], ["rpg_art:shade9 p=1.0"]],
      ["rpg_art:shade14 p=1.3", "rpg_art:shade3 p=1.3"],
      [["rpg_art:shade8 p=1.2 room=1.2", "magical:magical_2 g=0.4 p=1.3"], ["rpg_art:shade6 p=1.1 room=1.2", "magical:magical_1 g=0.4 p=1.3"]],
      ["creature80:breath p=0.7", "rpg_art:shade11 p=0.8 g=0.6"])
voice("bell", [["bell:bell_ding3 p=0.7 room=1.5", "rpg_art:shade12 g=0.4"], ["bell:bell_ding4 p=0.6 room=1.5"]], ["bell:bell_ding2 p=1.1", "bell:bell_ding1 p=0.9"],
      [["sfx100:gong_01 p=0.8 room=1.5", "metalwood:metal_falling_01 g=0.5"]], ["bell:bell_ding4 p=0.8 g=0.4"])
voice("crow", ["crow:crow_caw", "crow2:crow_0", "crow:crow_caw p=0.9"], ["crow:crow_caw p=1.3 len=0.3 out=0.1", "crow2:crow_0 p=1.3 len=0.3 out=0.1"],
      [["crow:crow_caw p=0.8", "rpg_kenney:bookFlip2 p=0.7"], ["crow2:crow_0 p=0.85", "rpg_kenney:bookFlip1 p=0.8"]], ["crow:crow_caw p=0.95", "crow2:crow_0"])
voice("wolf", [["wolf:wolf_monster p=1.1", "rpg_art:mnstr11 p=0.7"], ["rpg_art:mnstr14 p=0.7"], ["rpg_art:mnstr9 p=0.7"]], ["rpg_art:mnstr12 p=0.9", "rpg_art:wolfman p=0.9", "creature80:barking_02 p=0.7"],
      [["rpg_art:mnstr5 p=0.65"], ["creature80:howl p=0.7", "rpg_art:mnstr4 p=0.7"]], ["rpg_art:mnstr6 p=0.6", "rpg_art:mnstr8 p=0.6"], reach=70)
voice("beast", [["rpg_art:mnstr11 p=0.55", "metalwood:wood_cracking_04 p=0.6"], ["rpg_art:mnstr9 p=0.55"], ["rpg80:creature_roar_02"]], ["rpg_art:mnstr10 p=0.7", "rpg_art:mnstr1 p=0.6"],
      [["rpg_art:mnstr5 p=0.5", "sfx100:slam_03 p=0.7 d=0.3"], ["rpg80:creature_die_01", "rpg_art:mnstr14 p=0.5"]], ["creature80:snore p=0.7", "rpg_art:mnstr6 p=0.5"], reach=70)
voice("puppet", [["creature80:cute_05 p=0.6", "rpg80:wood_04"], ["creature80:cute_04 p=0.6", "metalwood:wood_hit_01"], ["creature80:cute_09 p=0.55", "rpg80:wood_01"]], ["rpg80:wood_05", "metalwood:wood_hit_06"],
      [["metalwood:wood_falling_01", "creature80:cute_02 p=0.6"], ["metalwood:wood_falling_06", "creature80:cute_03 p=0.6"]], ["metalwood:wood_misc_05", "creature80:cute_10 p=0.7 g=0.5"])
voice("monk", [["rpg_art:shade13 p=0.75 room=2", "ice:LedasLuzta2 g=0.3 p=0.7"], ["rpg_art:shade12 p=0.7 room=2"]], ["rpg_art:shade3 p=0.8", "ice:LedasLuzta p=0.8 g=0.7"],
      [["rpg_art:shade8 p=0.65 room=2", "ice:LedasLuzta4 p=0.8"]], ["rpg_art:shade11 p=0.6 g=0.7 room=2"])
voice("boss", [["rpg80:creature_roar_03 p=0.7", "rpg_art:giant2 p=0.5", "loops30:rolling p=0.6 g=0.4 out=0.4"], ["rpg80:creature_roar_02 p=0.65", "creature80:monster_07 p=0.8"], ["creature80:roar_02 p=0.8", "rpg_art:ogre2 p=0.5"]],
      ["rpg_art:giant3 p=0.55", "rpg_art:giant1 p=0.55"],
      [["rpg80:creature_roar_03 p=0.45 room=3", "breaking:bfh1_rock_falling_03 p=0.5", "sfx100:gong_01 p=0.4 room=3", "rustle:rustle04"]], None, reach=160, gain=1.0)
cue("boss_roar", [["rpg80:creature_roar_03 p=0.5 room=2.5", "creature80:roar_02 p=0.6", "wolf:wolf_monster p=0.6", "sfx100:gong_01 p=0.4"]], gain=1.0, reach=300, limit=1)
cue("boss_phase", [["sfx100:gong_01 p=0.5 room=3", "breaking:bfh1_rock_falling_03 p=0.5", "rpg80:creature_roar_02 p=0.5"]], gain=1.0, reach=300, limit=1)
cue("heavy_step", [["sfx100:slam_03 p=0.6 lp=900", "rpg80:stones_04 g=0.25"], ["breaking:bfh1_hit_07 p=0.6", "rustle:rustle15 g=0.3"], ["sfx100:slam_02 p=0.6 lp=900"]], gain=0.6, reach=50, limit=4, gap=0.1)
cue("light_step", [["rpg_kenney:footstep03 p=1.2", "rustle:rustle15 g=0.3"], ["rpg_kenney:footstep08 p=1.2"], ["rpg_kenney:footstep02 p=1.1", "rustle:rustle10 g=0.25"]], gain=0.24, reach=20, limit=5, gap=0.05)
cue("metal_step", [["breaking:bfh1_metal_hit_05 g=0.5", "rpg_kenney:footstep05"], ["rpg_art:chainmail2 g=0.5", "rpg_kenney:footstep06"]], gain=0.36, reach=26, limit=4, gap=0.08)
cue("wings", ["rpg_kenney:bookFlip3 p=0.6", "rpg_kenney:bookFlip2 p=0.7 len=0.25 out=0.1"], gain=0.26, reach=22, limit=3, gap=0.12)
cue("stagger", [["sfx100:hit_03 p=0.7", "bell:bell_ding2 g=0.3 p=0.8"]], gain=0.6, limit=2, gap=0.1)
cue("rise", [["breaking:bfh1_rock_falling_01 p=0.7", "rustle:rustle13 g=0.8"], ["rpg80:stones_03 p=0.7", "rustle:rustle08 g=0.6"]], gain=0.6, limit=4, gap=0.08)
cue("elite", [["sfx100:gong_02 p=0.6 room=2", "rpg_art:shade12 p=0.6"]], gain=0.7, reach=80, limit=1, gap=1.0)
cue("blow", [["battle:swish_3 p=0.7", "breaking:bfh1_hit_07 d=0.05 g=0.5"], ["battle:swish_2 p=0.55", "sfx100:hit_04 d=0.05 g=0.5"]], gain=0.6, limit=4, gap=0.05)
cue("ally", [["magical:magical_5 p=1.1", "rustle:rustle16 g=0.6"]], gain=0.5, limit=2, gap=0.2)
cue("ally_fox", ["creature80:barking_02 p=1.2", "creature80:cute_07 p=1.0"], gain=0.4, limit=2, gap=0.3)
cue("ally_hound", ["creature80:barking_01", "creature80:barking_01 p=0.85"], gain=0.5, limit=2, gap=0.3)

# --- Rewards and places ------------------------------------------------------------------------
cue("coin", ["rpg80:item_coins_01", "rpg80:item_coins_03 len=0.3 out=0.15", "rpg_kenney:handleCoins2"], gain=0.4, limit=2, gap=0.06)
cue("coins_spent", ["rpg_kenney:handleCoins"], gain=0.5, limit=1)
cue("pick_heal", [["rpg_art:bubble p=1.2 g=0.6", "magical:magical_6 p=1.4 g=0.6 len=0.6 out=0.4"]], gain=0.5, limit=1, gap=0.1)
cue("item_common", [["rpg_kenney:cloth3", "rpg80:item_wood_01 g=0.7", "bell:bell_ding2 p=1.2 g=0.4"]], gain=0.7, limit=2)
cue("item_uncommon", [["rpg_kenney:cloth3", "bell:bell_ding2 g=0.5", "bell:bell_ding2 p=1.5 g=0.4 d=0.13"]], gain=0.75, limit=2)
cue("item_rare", [["bell:bell_ding3 g=0.6", "bell:bell_ding3 p=1.5 g=0.4 d=0.14", "magical:magical_6 g=0.5"]], gain=0.8, limit=2)
cue("item_legendary", [["bell:bell_ding3 p=0.75 g=0.7 room=2", "bell:bell_ding3 p=1.12 g=0.5 d=0.16 room=2", "bell:bell_ding3 p=1.5 g=0.5 d=0.32 room=2", "magical:magical_4 g=0.6"]], gain=0.95, limit=1)
cue("item_trigger", ["rpg80:item_gem_01 p=1.1", "rpg80:item_gem_03"], gain=0.25, limit=2, gap=0.25)
cue("chest", [["rpg_kenney:metalLatch", "rpg_kenney:doorOpen_1 p=0.9 d=0.05", "rpg80:item_coins_02 g=0.4 d=0.45"]], gain=0.8)
cue("chest_large", [["metalwood:lock_open_01 p=0.8", "rpg_kenney:doorOpen_2 p=0.7 d=0.2", "magical:magical_1 g=0.5 d=0.5"]], gain=0.9)
cue("shrine", [["sfx100:gong_01 p=0.7 room=2", "magical:magical_2 p=0.8 g=0.6"]], gain=0.8, reach=70)
cue("lever", [["metalwood:metal_slam_01 p=0.8", "metalwood:wood_slam_02", "rpg_kenney:creak1 d=0.15 p=0.7"]], gain=0.9, reach=70)
cue("denied", [["metalwood:wood_hit_05", "metalwood:wood_hit_09 d=0.09"]], gain=0.5, limit=1, gap=0.2)
cue("breakable", [["breaking:bfh1_wood_falling_01", "metalwood:wood_breaking_01", "breaking:bfh1_glass_falling_01 g=0.2"], ["metalwood:wood_falling_05", "metalwood:wood_breaking_02"]], gain=0.8, gap=0.05)
cue("secret", [["bell:bell_ding4 p=0.8 g=0.6 room=2", "bell:bell_ding4 p=1.2 g=0.5 d=0.2 room=2"]], gain=0.8, limit=1)
cue("merchant", [["bell:bell_ding2 p=1.1 g=0.6", "bell:bell_ding1 p=1.4 g=0.5 d=0.15"]], gain=0.6, limit=1)
cue("objective_run", ["loops30:machine_08 p=0.7 lp=2500"], gain=0.5, reach=40, looped=True, vary=0)
cue("objective_done", [["bell:bell_ding3 p=0.5 room=2.5", "sfx100:gong_01 p=0.75 g=0.6 room=2", "metalwood:metal_slam_01 g=0.5"]], gain=0.9, limit=1)
cue("great_bell", [["sfx100:gong_01 p=0.42 room=4", "bell:bell_ding3 p=0.28 g=0.8 room=4", "bell:bell_ding4 p=0.45 g=0.35 room=4"]], gain=1.0, reach=600, limit=2, vary=0.0)
cue("exit_open", [["magical:magical_4 p=0.8 room=2", "sfx100:door_02 p=0.6 g=0.6", "bell:bell_ding3 p=0.75 g=0.4 room=2"]], gain=0.9, reach=200)
cue("arena_seal", [["breaking:bfh1_rock_falling_03 p=0.45", "earth:Earth p=0.6", "sfx100:door_01 p=0.5 g=0.6"]], gain=0.9, reach=200)
cue("victory", [["bell:bell_ding3 p=0.5 room=4", "bell:bell_ding3 p=0.75 d=0.4 room=4 g=0.8", "bell:bell_ding3 d=0.8 room=4 g=0.7", "magical:magical_4 p=0.7 g=0.6"]], gain=1.0, limit=1)
cue("ready", [["rpg80:item_gem_01 p=1.3 g=0.6", "rustle:rustle15 g=0.4"]], gain=0.35, limit=2, gap=0.1)
cue("achievement", [["bell:bell_ding2 g=0.7", "bell:bell_ding2 p=1.33 d=0.15 g=0.6", "rpg_kenney:bookPlace1 g=0.6"]], gain=0.7, bus="interface", limit=1)

# --- Surroundings ------------------------------------------------------------------------------
cue("wind_field", ["park:park_ambience_wind from=5 len=24 lp=3500"], bus="ambience", gain=0.5, looped=True, vary=0)
cue("wind_high", ["windloop:wind p=0.9"], bus="ambience", gain=0.55, looped=True, vary=0)
cue("birds_day", ["park:park_ambience_birds from=20 len=30 hp=500"], bus="ambience", gain=0.32, looped=True, vary=0)
cue("crickets", ["crickets:crickets_1"], bus="ambience", gain=0.16, looped=True, vary=0)
cue("forest_deep", ["loops30:ambient_01 p=0.8"], bus="ambience", gain=0.35, looped=True, vary=0)
cue("cold_drone", ["loops30:ambient_03 p=0.7"], bus="ambience", gain=0.3, looped=True, vary=0)
cue("stream", ["park:park_ambience_river from=10 len=16"], bus="ambience", gain=0.75, reach=38, looped=True, vary=0)
cue("mill", [["loops30:machine_11 p=0.6 lp=1200"]], bus="ambience", gain=0.8, reach=60, looped=True, vary=0)
cue("mill_creak", ["rpg_kenney:creak2 p=0.45", "rpg_kenney:creak1 p=0.4", "rpg_kenney:doorOpen_2 p=0.4"], bus="ambience", gain=0.5, reach=60, limit=1, gap=1.5)
cue("hearth", ["fireplace:fire from=2 len=14 hp=80"], bus="ambience", gain=0.8, reach=16, looped=True, vary=0)
cue("bird_call", ["chirps:birdchirping", "birds:birds from=1 len=2.5 out=0.5", "birds:birds from=9 len=2.5 out=0.5", "birds:birds from=18 len=2.5 out=0.5"], bus="ambience", gain=0.35, reach=70, limit=2, gap=2.0)
cue("crow_far", ["crow:crow_caw p=0.95 room=1.5", "crow2:crow_0 room=1.5"], bus="ambience", gain=0.5, reach=90, limit=1, gap=3.0)
cue("leaves_gust", ["rustle:rustle04 p=0.7 in=0.5 out=0.8", "rustle:rustle07 p=0.6 in=0.5 out=0.8 lp=6000", "rustle:rustle03 p=0.6 in=0.6 out=0.9 lp=6000"], bus="ambience", gain=0.42, reach=45, limit=2, gap=1.0)
cue("branch_creak", ["metalwood:wood_squeak_01 p=0.35", "rpg_kenney:creak3 p=0.5", "rpg_kenney:creak1 p=0.45"], bus="ambience", gain=0.35, reach=50, limit=1, gap=2.0)
cue("wolf_far", ["creature80:howl p=0.45 room=3 lp=1200"], bus="ambience", gain=0.45, reach=140, limit=1, gap=8.0)
cue("bell_far", [["bell:bell_ding3 p=0.4 room=4 lp=900"]], bus="ambience", gain=0.5, reach=400, limit=1, gap=4.0)
cue("ice_far", ["ice:LedasLuzta33 p=0.45 room=2 lp=2500", "ice:LedasLuzta5 p=0.5 room=2 lp=2500"], bus="ambience", gain=0.35, reach=90, limit=1, gap=3.0)

# --- Interface ---------------------------------------------------------------------------------
cue("ui_move", ["ui_kenney:rollover4 g=0.8", "ui_kenney:rollover5 g=0.8"], bus="interface", gain=0.3, limit=2, gap=0.03)
cue("ui_press", [["rpg_kenney:bookPlace1", "ui_kenney:click2 g=0.6"], ["rpg_kenney:bookPlace3", "ui_kenney:click2 g=0.6"]], bus="interface", gain=0.6, limit=2, gap=0.03)
cue("ui_adjust", ["ui_kenney:switch11", "ui_kenney:switch25"], bus="interface", gain=0.35, limit=1, gap=0.05)
cue("ui_open", ["rpg_kenney:bookOpen", "rpg_kenney:bookFlip2"], bus="interface", gain=0.5, limit=1)
cue("ui_close", ["rpg_kenney:bookClose"], bus="interface", gain=0.6, limit=1)
cue("ui_page", ["rpg_kenney:bookFlip1", "rpg_kenney:bookFlip3"], bus="interface", gain=0.45, limit=1)
