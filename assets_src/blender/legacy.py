"""What the orchard remembers: heirloom plots and trees, the cider cask and the grave lantern."""
from pb import *
import nature
from nature import GOLD, AMBER, ORANGE, RED, SCARLET
from buildings import OAK, DARKOAK, IVORY, BRASS, CRIMSON

STONE = (1.30, 1.16, .98)
EARTH = (.36, .26, .20)
GLINT = (1.58, .62, .20)


def bed(m, seed, R=1.15, stones=14, stake=True):
    """A ring of hand-set stones round dark earth, with a stake and a ribbon."""
    r = rng(seed)
    for i in range(stones):
        a = i / stones * 2 * math.pi + r.normal(0, .05); w = r.uniform(.40, .62); h = r.uniform(.18, .30)
        m.box(size=(w, h, r.uniform(.30, .42)), at=(math.sin(a) * R, h / 2 - .03, math.cos(a) * R), rot=euler(r.normal(0, 4), math.degrees(a) + r.normal(0, 6), r.normal(0, 4)), mat="rock", tint=np.array(STONE) * r.uniform(.78, 1.06), bevel=.07, wob=.025, seed=seed + i)
    m.lathe([(0, .17), (R * .45, .16), (R * .8, .12), (R * .95, .04), (R * .95, -.04)], 20, "bark", EARTH, lump=lambda a, i: 1 + .05 * np.sin(3 * a + i) + .03 * np.sin(7 * a), uscale=3)
    for i in range(7):
        a = r.uniform(0, 6.28); d = r.uniform(.15, .8) * R
        m.ball(r.uniform(.04, .08), (math.sin(a) * d, .17, math.cos(a) * d), mat="rock", tint=np.array(STONE) * .8, sub=1, wob=.02, seed=i, squash=(1, .6, 1))
    if stake:
        x, z = R * .62, -R * .62
        m.beam((x, -.05, z), (x + .03, 1.0, z - .02), .055, mat="wood", tint=DARKOAK, wob=.012, cuts=1, bevel=.012)
        for k in range(4):
            m.box(size=(.11, .09, .012), at=(x + .08 + k * .09, .92 - k * .06, z - .02 + .02 * math.sin(k * 1.6)), rot=euler(0, 12 * k, -14 * k), mat="cloth", tint=CRIMSON, bevel=0, solid=False)
    return m


def heirloom_plot():
    m = Mesh(); bed(m, 31)
    return m.bake_ao(.5, 12)


def heirloom_sprout():
    r = rng(32); m = Mesh(); bed(m, 31)
    m.tube([(0, .12, 0), (.01, .26, 0), (.04, .40, .01), (.07, .48, .02)], [.016, .013, .01, .006], 5, "wood", (.5, .9, .35), seed=1, solid=False)
    for s in (-1, 1):
        m.card((s * .03, .40, 0), (0, 0, .15), (s * .20, .05, -.02), "leaf_single", (.8, 1.5, .55), 1, normal=v(0, 1, 0), bend=-.03, seg=2)
    m.card((.07, .48, .02), (.12, 0, 0), (0, .06, .15), "leaf_single", (.9, 1.5, .5), 1, normal=v(0, 1, 0), bend=-.02, seg=2)
    return m.bake_ao(.5, 12)


def heirloom_sapling():
    """About 1.6 m tall: a slim whip with a few branches and loose gold leaves."""
    r = rng(33); m = Mesh(); bed(m, 31, stake=False)
    trunk = [(0, .1, 0), (.03, .5, .02), (-.02, .95, -.02), (.04, 1.3, .01), (.07, 1.55, .03)]
    m.tube(trunk, [.06, .05, .04, .03, .016], 8, "bark", nature.BARK, .3, .1, 3)
    tips = [np.array(trunk[-1])]
    for i in range(5):
        a = i * 2.4 + .4; y = .62 + .18 * i; d = v(math.cos(a), .55, math.sin(a)); p = [v(0, y, 0), v(0, y, 0) + d * .22, v(0, y, 0) + d * .45 + v(0, .08, 0)]
        m.tube(p, [.022, .016, .008], 5, "bark", nature.BARK, seed=i, caps=False); tips.append(p[-1])
    for i, t in enumerate(tips):
        nature.mass(m, t + v(0, .08, 0), .38, GOLD if i % 2 else AMBER, "leaf_aspen", r, 11, .42, core=False)
    m.bake_ao(.5, 12)
    m.beam((.7, -.05, -.7), (.73, 1.0, -.72), .055, mat="wood", tint=DARKOAK, wob=.012, cuts=1, bevel=.012)
    return m


def _glow_fruit(m, at, s=.09, tint=None, **kw):
    """Stands in for `nature.apple` while a heirloom tree is built: a glowing red-gold fruit."""
    m.ball(s * 1.05, at, mat="glow", tint=GLINT, sub=1, squash=(1, .92, 1), solid=False)
    q = np.array(at, float)
    m.tube([q + v(0, .85, 0) * s, q + v(.05, 1.2, 0) * s, q + v(.18, 1.5, .04) * s], np.array([.05, .045, .06]) * s, 4, "wood", (.35, .25, .18), solid=False)


def _tree(fruit):
    old = nature.apple; nature.apple = _glow_fruit
    try: m = nature.tree(77, 4.5, 2.3, GOLD, AMBER, "leaf_aspen", .30, 6, fruit, 1.2, 30, .2, .1, 1.05)
    finally: nature.apple = old
    bed(m, 31, 1.7, 16, False)
    m.beam((1.25, -.05, -1.25), (1.28, 1.0, -1.28), .055, mat="wood", tint=DARKOAK, wob=.012, cuts=1, bevel=.012)
    r = rng(5)
    if not fruit:
        for i in range(14):
            a = r.uniform(0, 6.28); d = r.uniform(.6, 2.4)
            m.card((math.sin(a) * d, .06, math.cos(a) * d), (.17, 0, 0), (0, .02, .17), "leaf_single", np.array([GOLD, AMBER, ORANGE][i % 3]) * .9, 1, normal=v(0, 1, 0), base=False)
    return m


def heirloom_tree(): return _tree(4)
def heirloom_tree_bare(): return _tree(0)


def cider_cask():
    """A barrel on its side in a wooden cradle, with a tap, a tin cup and tally marks in chalk."""
    r = rng(41); m = Mesh()
    ys = [.55, .40, .15, 0, -.15, -.40, -.55]; rs = [.30, .38, .43, .45, .43, .38, .30]
    rad = lambda y: float(np.interp(y, ys[::-1], rs[::-1]))
    at, rot = (0, .70, 0), euler(0, 0, 90)
    m.lathe([(0, .55)] + list(zip(rs, ys)) + [(0, -.55)], 48, "wood", np.array(OAK) * 1.05, at, rot, lump=lambda a, i: 1 + .012 * np.cos(24 * a) + .006 * np.sin(5 * a + i), uscale=4)
    for y in (-.46, -.2, .2, .46):
        q = rad(y) + .012
        m.lathe([(q, y + .035), (q + .016, y + .028), (q + .016, y - .028), (q, y - .035)], 48, "metal", (.62, .54, .50), at, rot, uscale=4)
    for s in (-1, 1):
        m.box(size=(.10, .12, 1.15), at=(s * .40, .06, 0), mat="wood", tint=DARKOAK, bevel=.02, wob=.012, seed=s + 5)
        for z in (-1, 1):
            m.box(size=(.10, .48, .16), at=(s * .40, .30, z * .30), rot=euler(z * 32, 0, 0), mat="wood", tint=np.array(DARKOAK) * 1.1, bevel=.02, wob=.012, seed=z + 9)
        m.box(size=(.12, .08, .50), at=(s * .40, .44, 0), mat="wood", tint=DARKOAK, bevel=.015, wob=.01, seed=s + 2)
    q = rad(0) + .01
    m.beam((0, .64, q), (0, .62, q + .17), .055, mat="brass", tint=BRASS, bevel=.012)
    m.beam((0, .62, q + .17), (0, .52, q + .20), .05, mat="brass", tint=BRASS, bevel=.012)
    m.beam((-.07, .66, q + .12), (.07, .66, q + .12), .03, mat="brass", tint=BRASS, bevel=.008)
    m.lathe([(0, .0), (.045, 0), (.055, .09), (.062, .09), (.05, .0)], 14, "metal", (.74, .70, .68), (.55, .04, .62))
    m.tube([(.60, .075, .62), (.67, .07, .62), (.66, .02, .62)], .008, 5, "metal", (.74, .70, .68))
    for k in range(4):
        m.box(size=(.012, .16, .016), at=(.58, .84, -.16 + k * .06), rot=euler(0, 0, 3 * k), mat="plaster", tint=(1.6, 1.55, 1.42), bevel=0, solid=False)
    m.box(size=(.012, .02, .26), at=(.581, .84, -.04), rot=euler(24, 0, 0), mat="plaster", tint=(1.6, 1.55, 1.42), bevel=0, solid=False)
    for k in range(3):
        m.box(size=(.012, .13, .015), at=(.58, .60, .02 + k * .06), mat="plaster", tint=(1.6, 1.55, 1.42), bevel=0, solid=False)
    m.ball(.05, (.0, .98, .0), "metal", (.6, .52, .48), 1, squash=(1, .6, 1))
    return m.bake_ao(.8, 14)


def grave_lantern():
    """A crooked stick in a small cairn, a scarf knotted on it, a lit lantern, leaves round the foot."""
    r = rng(51); m = Mesh()
    for i in range(11):
        a = i * 2.1 + r.normal(0, .2); d = r.uniform(.1, .5) if i > 2 else .0
        m.ball(r.uniform(.14, .24), (math.sin(a) * d, .08 + .13 * (i > 6), math.cos(a) * d), mat="rock", tint=np.array(STONE) * r.uniform(.7, 1.0), sub=2, wob=.05, seed=i, squash=(1, .72, 1))
    stick = [(0, .1, 0), (.03, .6, .01), (-.03, 1.1, -.01), (.04, 1.5, .01), (.20, 1.74, 0), (.33, 1.68, 0)]
    m.tube(stick, [.05, .045, .04, .035, .028, .02], 7, "wood", np.array(DARKOAK) * 1.15, .2, .14, 7, solid=False)
    m.beam((.04, 1.2, .0), (-.1, 1.38, .05), .022, mat="wood", tint=DARKOAK, wob=.01)
    ring = [(.045 * math.cos(a), 1.02 + .02 * math.sin(a * 2), .045 * math.sin(a)) for a in np.linspace(0, 6.4, 14)]
    m.tube(ring, .017, 5, "cloth", CRIMSON, solid=False)
    for k, (dx, L) in enumerate(((.03, .46), (-.02, .34))):
        p = v(.03, .99, .05)
        for j in range(5):
            m.box(size=(.07, L / 5, .012), at=p + v(dx * j * .7 + .02 * k, -L / 5 * (j + .5), .02 * j), rot=euler(8 * j * (1 - 2 * k), 12 * j, 6 * j), mat="cloth", tint=np.array(CRIMSON) * (1 - .06 * j), bevel=0, solid=False)
    hook = v(.33, 1.66, 0)
    m.tube([hook, hook + v(0, -.07, 0), hook + v(.01, -.14, 0)], .008, 4, "brass", BRASS, solid=False)
    c = hook + v(0, -.16, 0)
    m.lathe([(0, .0), (.10, 0), (.12, .035), (.10, .075), (0, .075)], 14, "brass", BRASS, c + v(0, -.34, 0))
    m.lathe([(0, .08), (.05, .075), (.09, .16), (.105, .26), (.07, .33), (0, .35)], 14, "glow", (1.6, 1.08, .5), c + v(0, -.34, 0), solid=False)
    for k in range(4):
        a = k * math.pi / 2 + .4
        m.beam(c + v(math.sin(a) * .11, -.30, math.cos(a) * .11), c + v(math.sin(a) * .075, -.02, math.cos(a) * .075), .018, mat="brass", tint=BRASS, bevel=.004)
    m.lathe([(0, .0), (.04, 0), (.11, -.035), (.12, -.07), (0, -.07)], 14, "brass", BRASS, c + v(0, .0, 0), solid=False)
    m.tube([c + v(0, .0, 0), c + v(.0, .045, 0)], .01, 4, "brass", BRASS, solid=False)
    m.merge(nature.leafpile(3), np.eye(3), (0, .0, 0), 1.5)
    m.merge(nature.leafpile(4), euler(0, 70, 0), (.2, .0, -.1), 1.1)
    return m.bake_ao(.5, 12)


ASSETS = {"heirloom_plot": heirloom_plot, "heirloom_sprout": heirloom_sprout, "heirloom_sapling": heirloom_sapling, "heirloom_tree": heirloom_tree, "heirloom_tree_bare": heirloom_tree_bare, "cider_cask": cider_cask, "grave_lantern": grave_lantern}
