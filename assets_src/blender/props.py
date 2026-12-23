"""Interactive things, pickups and projectiles."""
from pb import *
import nature
from buildings import OAK, DARKOAK, IVORY, BRASS, CRIMSON, WARMSTONE, wheel, haybale, banner, grid, roof, plinth, mechanism
from creatures import cloth_strip


def chest(big=False, seed=3):
    r = rng(seed); m, g = Mesh(), Rig(); g.bone("root", (0, 0, 0)); W, D, H = (1.35, .82, .58) if big else (.95, .62, .44); lid = g.bone("lid", (0, H, -D / 2), "root"); wood = (.95, .50, .32) if big else OAK; metal, mt = ("brass", BRASS) if big else ("metal", (.66, .58, .56)); n = 5
    for i in range(n): x = -W / 2 + W * (i + .5) / n; [m.box((W / n * .97, H, .05), (x, H / 2 + .04, s * (D / 2 - .03)), euler(0, 0, r.normal(0, .5)), tint=np.array(wood) * r.uniform(.82, 1.12), bevel=.012) for s in (-1, 1)]
    for s in (-1, 1): m.box((.05, H, D - .06), (s * (W / 2 - .03), H / 2 + .04, 0), tint=np.array(wood) * .9, bevel=.012); [m.box((.09, H + .02, .09), (s * (W / 2 - .02), H / 2 + .03, z * (D / 2 - .02)), mat=metal, tint=mt, bevel=.014) for z in (-1, 1)]; m.box((.13, .06, .13), (s * W * .4, .03, D * .36), tint=DARKOAK); m.box((.13, .06, .13), (s * W * .4, .03, -D * .36), tint=DARKOAK)
    m.box((W - .08, .03, D - .08), (0, .07, 0), tint=DARKOAK, bevel=0); m.ball(.3, (0, H * .5, 0), "straw", (1.6, 1.2, .5), 2, .05, 2, (W * 1.35, .5, D * 1.3)); k = 7; L = Mesh()
    for i in range(k): a = math.pi * (i + .5) / k; L.box((W + .02, .05, D * math.pi / 2 / k * 1.05), (0, H + .04 + math.sin(a) * D * .40, -math.cos(a) * D * .5), euler(-90 + math.degrees(a) , 0, 0), tint=np.array(wood) * r.uniform(.85, 1.1), bevel=.01)
    for s in (-1, 1): P = np.array([[s * (W / 2 - .01), H + .04, -D / 2]] + [[s * (W / 2 - .01), H + .04 + math.sin(a) * D * .40, -math.cos(a) * D * .5] for a in np.linspace(0, math.pi, 9)]); L.add(P, np.tile([s, 0, 0], (len(P), 1)), P[:, [2, 1]], [[0, i, i + 1] if s < 0 else [0, i + 1, i] for i in range(1, 9)], "wood", np.array(wood) * .8); L.add(P - v(s * .02, 0, 0), np.tile([-s, 0, 0], (len(P), 1)), P[:, [2, 1]], [[0, i + 1, i] if s < 0 else [0, i, i + 1] for i in range(1, 9)], "wood", np.array(wood) * .5)
    for x in ((-W * .32, W * .32) if not big else (-W * .4, 0, W * .4)): L.tube([(x, H + .05 + math.sin(a) * D * .425, -math.cos(a) * D * .53) for a in np.linspace(.02, math.pi - .02, 13)], .034, 5, metal, mt, oval=.5); [m.box((.07, H, .02), (x, H / 2 + .04, s * (D / 2 + .005)), mat=metal, tint=mt, bevel=.004) for s in (-1, 1)]
    L.box((.16, .2, .05), (0, H + .03, D / 2 + .03), mat="brass", tint=BRASS, bevel=.02); L.ball(.03, (0, H, D / 2 + .06), "metal", (.2, .15, .15), 1); m.merge(L, bone=lid)
    if big: [m.card((x, H * .55, D / 2 + .03), (.42, 0, 0), (0, .36, .01), "leaf_oval", nature.GOLD if x > 0 else nature.SCARLET, .95, normal=v(0, .2, 1), base=False) for x in (-.42, .42)]
    m.bake_ao(.5, 14); g.clip("open", 1, {"lid": [(0, (0, 0, 0)), (.25, (6, 0, 0)), (.7, (-112, 0, 0)), (1, (-104, 0, 0))]}); return m, g


def shrine(kind):
    r = rng(30 + kind); m = Mesh(); plinth(m, r, 2.0, 1.7); m.box((1.3, .22, 1.0), (0, .36, 0), mat="rock", tint=IVORY, wob=.02)
    if kind == 0: # last fruit: a stone hand of branches over a bowl
        m.lathe([(.16, .46), (.2, .6), (.13, .9), (.2, 1.05), (.44, 1.2), (.48, 1.27), (.4, 1.25), (0, 1.12)], 14, "rock", WARMSTONE); nature.apple(m, (0, 1.3, 0), .15, (1.2, .15, .14), sides=16)
        for i in range(5): a = i / 5 * 6.283; d = v(math.sin(a), 0, math.cos(a)); m.tube([d * .5 + v(0, .4, 0), d * .66 + v(0, .95, 0), d * .60 + v(0, 1.5, 0), d * .28 + v(0, 1.95, 0), d * .05 + v(0, 2.1, 0)], [.08, .065, .05, .035, .01], 7, "finebark", (.8, .54, .42), 2, .14, i)
    else: # threshing stone: standing monolith with crossed flails and a banner
        m.box((.78, 1.9, .42), (0, 1.35, -.1), euler(-3, 0, 1.5), "rock", IVORY, .1, .05, 3, 1); [m.beam((s * -.6, .55, .22), (s * .45, 1.95, .24), .06, tint=OAK, wob=.008) for s in (-1, 1)]; [m.beam((s * .45, 1.95, .26), (s * .72, 1.5, .3), .075, tint=DARKOAK, wob=.01) for s in (-1, 1)]; m.ball(.12, (0, 1.32, .16), "brass", BRASS, 2, squash=(1, 1, .5)); banner(m, (0, 2.1, .06), 0, .5, .7)
    for i in range(6): a = r.uniform(0, 6.28); m.lathe([(.05, 0), (.052, r.uniform(.1, .22)), (.02, .24), (0, .24)], 8, "canvas", (1.6, 1.4, 1.1), (math.sin(a) * .75, .3, math.cos(a) * .6)); m.ball(.022, (math.sin(a) * .75, .57, math.cos(a) * .6), "glow", (1, .7, .2), 1, squash=(.7, 1.5, .7), solid=False)
    return m.bake_ao(.6, 12)


def offering_table():
    r = rng(8); m = Mesh(); m.box((2.0, .09, .8), (0, .82, 0), tint=OAK, wob=.01); [m.beam((x * .85, 0, z * .3), (x * .82, .8, z * .28), .11, tint=DARKOAK, wob=.01) for x in (-1, 1) for z in (-1, 1)]; grid(m, [(-.35, .45, .42), (.35, .45, .42), (-.35, .875, .42), (.35, .875, .42)], 5, 4, "cloth", CRIMSON, lambda u, w: np.concatenate([0 * u, 0 * u, .02 * np.sin(u * 14)], 1), .01, solid=False); m.box((.7, .012, .84), (0, .872, 0), mat="cloth", tint=CRIMSON, bevel=0)
    for x in (-.65, 0, .65): m.lathe([(.05, .87), (.15, .9), (.18, .95), (.15, .94), (0, .91)], 12, "brass", BRASS, (x, 0, 0))
    return m.bake_ao(.5, 12)


def still():
    m = Mesh(); r = rng(9); plinth(m, r, 1.6, 1.4); m.lathe([(.34, .3), (.5, .45), (.55, .8), (.46, 1.1), (.24, 1.3), (.15, 1.5), (.18, 1.6), (0, 1.66)], 18, "brass", (1.45, .74, .44)); m.tube([(0, 1.6, 0), (.12, 1.82, 0), (.42, 1.84, 0), (.68, 1.6, 0), (.78, 1.2, 0)], [.10, .09, .075, .06, .05], 10, "brass", (1.45, .74, .44)); m.tube([(.78 + math.cos(a) * .13, 1.2 - a * .05, math.sin(a) * .13) for a in np.linspace(0, 12.5, 40)], .028, 6, "brass", (1.4, .8, .46)); m.lathe([(.2, .3), (.25, .5), (.22, .72), (.2, .72), (.2, .4)], 12, "wood", OAK, (.8, 0, 0)); [m.ball(.045, (math.sin(a) * .54, .8, math.cos(a) * .54), "brass", BRASS, 1) for a in np.linspace(0, 5.5, 8)]; m.ball(.2, (0, .36, .3), "ember", (1, .45, .1), 1, squash=(1.2, .6, .5)); return m.bake_ao(.6, 12)


def tinker():
    """Tinker's wagon: a barrel-roofed shop on wheels hung with wares."""
    r = rng(10); m = Mesh(); m.box((1.7, .12, 2.7), (0, .82, 0), tint=OAK); [m.merge(wheel(.58), np.eye(3), (s * 1.0, .58, z)) for s in (-1, 1) for z in (-.85, .85)]; m.box((1.6, 1.25, .08), (0, 1.5, -1.3), tint=(.42, .62, .60)); m.box((.08, 1.25, 2.6), (-.8, 1.5, 0), tint=(.42, .62, .60)); m.box((.08, .5, 2.6), (.8, 1.12, 0), tint=(.42, .62, .60)); [m.beam((.8, .85, z), (.8, 2.15, z), .09, tint=DARKOAK) for z in (-1.28, 0, 1.28)]
    for i in range(9): a, b = (math.pi * (i + k) / 9 for k in (0, 1)); m.box((.05, .39, 2.9), (-math.cos((a + b) / 2) * .98, 2.12 + math.sin((a + b) / 2) * .62, 0), euler(0, 0, 90 - math.degrees((a + b) / 2)), "shingles", (.92, .48, .36), .01)
    m.box((.55, .06, 2.6), (1.05, 1.38, 0), euler(0, 0, -4), tint=OAK); grid(m, [(1.75, 1.92, 1.4), (1.75, 1.92, -1.4), (.86, 2.35, 1.4), (.86, 2.35, -1.4)], 10, 4, "cloth", CRIMSON, lambda u, w: np.concatenate([0 * u, .04 * np.sin(u * 30) * (1 - w), 0 * u], 1), .012, solid=False)
    for i in range(9): z = -1.15 + i * .29; k = i % 4; [lambda: nature.apple(m, (1.1, 1.47, z), .07, (1.2, .3, .15), sides=10), lambda: m.lathe([(.05, 0), (.075, .06), (.07, .14), (.03, .18), (.035, .22), (0, .22)], 10, "fruit", (.5, .9, .95), (1.08, 1.41, z)), lambda: m.box((.16, .12, .14), (1.08, 1.47, z), euler(0, r.uniform(-20, 20), 0), "brass", BRASS, .02), lambda: m.merge(nature.pumpkin(i, .09), np.eye(3), (1.1, 1.40, z))][k]()
    for i in range(6): z = -1.1 + i * .44; m.tube([(1.62, 1.95, z), (1.62, 1.75, z)], .008, 4, "straw", (1.1, .8, .5)); m.lathe([(.0, .16), (.05, .13), (.06, .04), (.045, 0), (0, 0)], 8, "glow" if i % 2 else "brass", (1, .7, .25) if i % 2 else BRASS, (1.62, 1.60, z))
    m.beam((0, .8, 1.3), (0, .45, 2.4), .1, tint=OAK); return m.bake_ao(.9, 14)


def harvest_bell():
    m, g = Mesh(), Rig(); r = rng(11); g.bone("root", (0, 0, 0)); b = g.bone("bell", (0, 3.05, 0), "root"); plinth(m, r, 2.8, 2.0)
    for s in (-1, 1): m.beam((s * 1.15, .2, 0), (s * .95, 3.2, 0), .28, tint=DARKOAK, wob=.02, cuts=1); [m.beam((s * 1.1, .25, z), (s * 1.0, 1.5, 0), .16, tint=DARKOAK) for z in (-.8, .8)]
    roof(m, 2.4, 1.3, 3.2, .8, r, (.86, .58, .46), .35, .06); m.beam((-1.3, 3.1, 0), (1.3, 3.1, 0), .24, tint=DARKOAK); m.lathe([(0, 2.92), (.16, 2.9), (.28, 2.78), (.33, 2.5), (.40, 2.2), (.55, 1.98), (.6, 1.92), (.52, 1.92), (.36, 2.2), (0, 2.6)], 22, "brass", (1.42, .86, .42), bone=b); m.ball(.11, (0, 1.92, 0), "brass", (.9, .6, .3), 1, bone=b); m.tube([(0, 1.9, .05), (.02, 1.4, .1)], .025, 6, "straw", (1.3, 1, .6), bone=b); m.merge(nature.ivy(4, 1.4, 1.6, nature.RED), euler(0, 0, 0), (-1.05, 1.2, .18)); m.bake_ao(.8, 14)
    g.clip("ring", 1.2, {"bell": [(0, (-26, 0, 0)), (.5, (26, 0, 0)), (1, (-26, 0, 0))]}, True); g.clip("still", 1, {"bell": [(0, (0, 0, 0))]}, True); return m, g


def exit_gate():
    r = rng(12); m = Mesh()
    for s in (-1, 1):
        for i in range(9): m.box((.72, .36, .72), (s * 1.75, .18 + i * .36, 0), euler(0, r.normal(0, 3), 0), "rock", np.array(IVORY) * r.uniform(.8, 1.05), .06, .02, i)
    for i in range(11): t = (i + .5) / 11 * math.pi; m.box((.5, .62, .7), (-math.cos(t) * 1.75, 3.25 + math.sin(t) * 1.75, 0), euler(0, 0, 90 - math.degrees(t)), "rock", np.array(IVORY) * r.uniform(.82, 1.06), .05, .02, i)
    [m.merge(nature.ivy(i, 1.5, 1.8, nature.ORANGE if i else nature.RED), euler(0, 0, 0), (s * 1.75, 2.6, .4)) for i, s in enumerate((-1, 1))]; m.ball(.2, (0, 4.7, .35), "brass", BRASS, 2, squash=(1, 1, .5)); return m.bake_ao(.8, 14)


def item_lantern():
    """Pickup: a small glass lantern whose light carries the rarity colour."""
    m = Mesh(); m.lathe([(0, .02), (.13, .02), (.15, .05), (.13, .08)], 8, "brass", BRASS); m.lathe([(.05, .09), (.095, .16), (.10, .27), (.06, .36), (0, .38)], 12, "glow", (1, 1, 1)); [m.beam((math.sin(a) * .125, .06, math.cos(a) * .125), (math.sin(a) * .115, .40, math.cos(a) * .115), .018, mat="brass", tint=BRASS, bevel=0) for a in np.arange(.4, 6.3, 1.047)]; m.lathe([(.15, .39), (.14, .43), (.06, .50), (.03, .52), (0, .53)], 8, "brass", BRASS); m.tube([(math.cos(a) * .05, .55 + math.sin(a) * .05, 0) for a in np.linspace(0, 6.283, 13)], .009, 5, "brass", BRASS); return m


def seed():
    m = Mesh(); m.ball(.055, (0, 0, 0), "fruit", (1.15, .74, .34), 2, squash=(.8, .8, 1.35)); [m.card((s * .01, .02, -.02), (0, 0, .07), (s * .13, .075, -.03), "leaf_single", (.75, 1.5, .62), 1, normal=v(0, 1, 0), bend=-.015, seg=2) for s in (-1, 1)]; m.tube([(0, .01, -.02), (0, .04, -.05)], .010, 5, "ember", (.4, 1, .4)); return m


def coin(): m = Mesh(); m.lathe([(0, .014), (.085, .014), (.1, .018), (.1, -.018), (.085, -.014), (0, -.014)], 14, "brass", (1.55, 1.12, .40), rot=euler(90, 0, 0)); return m


def heart(): m = Mesh(); nature.apple(m, (0, .1, 0), .11, (.72, 1.25, .40), leaf=True, sides=14); return m


ASSETS = {"chest": chest, "chest_large": lambda: chest(True, 5), "shrine_sacrifice": lambda: shrine(0), "shrine_challenge": lambda: shrine(1), "offering_table": offering_table, "cider_still": still, "tinker_wagon": tinker, "harvest_bell": harvest_bell, "exit_gate": exit_gate, "item_lantern": item_lantern, "proj_seed": seed, "coin": coin, "healing_apple": heart}
