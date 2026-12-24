"""The High Abbey: honey-stone monastery above a sea of cloud.

Great church with towers, flying buttresses and a lit rose window; cloister arcades with open pointed arches; library,
gatehouse, bell tower; balustrades, stairs, suspension bridges hung with prayer flags; season statues, braziers, the
turning orrery and the seasonal dials; strata outcrops for the cliff faces and cloud banks for the sea below.

Collider sizes in crates/pa_world/src/footprint.rs ("ha_" entries) are the sizes given here; keep them in step.
Asset names start with prefixes that tools/build_assets.py already lists for this module (ha_chapel, ha_library,
ha_tower, ha_a, ha_bu, ha_s, ha_br, ha_o, ha_d, ha_g, ha_m).
"""
from pb import *
import nature
from buildings import DARKOAK, OAK, BRASS, roof, door, quoin, banner, CRIMSON

HONEY = np.array((1.50, 1.30, 1.04))      # warm sunlit stone
PALE = np.array((1.66, 1.52, 1.30))       # trim and mouldings
ROOF = np.array((.58, .68, .94))          # cold slate
SNOW = np.array((.94, 1.0, 1.1))          # clean snow, kept under white
ICE = np.array((.80, .98, 1.22))
BRONZE = np.array((1.0, .70, .42))
GOLD = (1.0, .72, .30)                    # lit glass
FLAGS = [(1.5, .36, .28), (1.6, 1.12, .38), (.42, .62, 1.2), (1.35, 1.35, 1.3), (.5, 1.05, .5)]


# ---------------------------------------------------------------------------------------------------- small parts

def stone(m, size, at, tint=HONEY, bevel=.04, wob=.012, seed=0, rot=np.eye(3), **kw):
    """Dressed ashlar: the masonry material has courses of blocks about 0.35 x 0.7 m, so large faces read as laid stone."""
    return m.box(size, at, rot, "masonry", tint, bevel, wob, seed, **kw)


def courses(m, size, at, y0, y1, step=1.6, tint=None, seed=0):
    """String courses: thin proud bands every `step` metres up the sides of a stone block `size` (x, z footprint) centred at `at`."""
    tint = PALE * .97 if tint is None else tint; y = y0 + step
    while y < y1 - .2:
        stone(m, (size[0] + .12, .09, size[1] + .12), (at[0], y, at[1]), tint, .015, 0, seed); y += step


def arch_path(cx, y0, s, z, n=8):
    """Pointed (equilateral) arch of span `s` springing at height y0, left springing to right springing."""
    f = np.linspace(0, math.pi / 3, n)
    left = [v(cx + s / 2 - s * math.cos(a), y0 + s * math.sin(a), z) for a in f]
    right = [v(cx - s / 2 + s * math.cos(a), y0 + s * math.sin(a), z) for a in f[::-1][1:]]
    return left + right


def pane(m, pts, tint, z=0.0, mat="glow"):
    """Flat polygon facing +Z, counter-clockwise points (x, y), fanned from the middle."""
    pts = np.asarray(pts, float); c = pts.mean(0); k = len(pts)
    P = np.vstack([np.column_stack([pts, np.full(k, z)]), [c[0], c[1], z]])
    m.add(P, np.tile([0, 0, 1.0], (k + 1, 1)), P[:, :2], [[i, (i + 1) % k, k] for i in range(k)], mat, tint)


def lancet(m, at, face, w=1.1, h=2.6, tint=GOLD, sill=True):
    """Tall pointed window with lit glass, a stone surround and one mullion. `at` is the foot centre on the wall."""
    t = Mesh(); arch = arch_path(0, h, w, .04)
    pane(t, [(-w / 2, 0), (w / 2, 0)] + [(p[0], p[1]) for p in arch[::-1]], tint, .03)
    t.tube([v(-w / 2, 0, .06)] + [p + v(0, 0, .02) for p in arch] + [v(w / 2, 0, .06)], .08, 6, "rock", PALE)
    t.box((.07, h + .45, .1), (0, (h + .45) / 2, .05), mat="rock", tint=PALE, bevel=0)
    if sill: t.box((w + .5, .16, .4), (0, -.05, .14), mat="rock", tint=PALE, bevel=.03)
    m.merge(t, euler(0, face, 0), at)


def rose(m, at, face, R, rot=0.0):
    """Rose window: gold, amber and scarlet glass in two rings and a pale heart, stone tracery over it."""
    t = Mesh(); cols = [(1.0, .72, .30), (1.0, .46, .22), (1.0, .60, .24), (.62, .70, 1.0)]; k = 16
    for ring, (r0, r1) in enumerate(((.3 * R, .64 * R), (.64 * R, R))):
        for j in range(k):
            a0, a1 = rot + j * 2 * math.pi / k, rot + (j + 1) * 2 * math.pi / k
            P = [(r0 * math.cos(a0), r0 * math.sin(a0), .02), (r1 * math.cos(a0), r1 * math.sin(a0), .02), (r1 * math.cos(a1), r1 * math.sin(a1), .02), (r0 * math.cos(a1), r0 * math.sin(a1), .02)]
            t.add(P, np.tile([0, 0, 1.0], (4, 1)), np.array(P)[:, :2], [[0, 1, 2], [0, 2, 3]], "glow", cols[3 if j % 8 == 3 else (j + ring * 2) % 3])
    c = [(.3 * R * math.cos(a), .3 * R * math.sin(a), .02) for a in np.linspace(0, 2 * math.pi, 17)[:-1]]
    t.add(c + [(0, 0, .02)], np.tile([0, 0, 1.0], (17, 1)), np.array(c + [(0, 0, .02)])[:, :2], [[i, (i + 1) % 16, 16] for i in range(16)], "glow", (1.0, .86, .55))
    for rr, w in ((.3 * R, .07), (.64 * R, .08), (R, .13), (R * 1.1, .1)):
        t.tube([v(rr * math.cos(a), rr * math.sin(a), .07) for a in np.linspace(0, 2 * math.pi, 49)], w, 6, "rock", PALE, caps=False)
    for j in range(k):
        a = rot + (j + .0) * 2 * math.pi / k
        t.beam(v(.3 * R * math.cos(a), .3 * R * math.sin(a), .07), v(R * math.cos(a), R * math.sin(a), .07), .08, .1, mat="rock", tint=PALE)
    m.merge(t, euler(0, face, 0), at)


def arch_wall(m, x0, x1, y0, ytop, z, th, tint, r, step=.4, seed=0):
    """Wall of stone courses on both sides of a pointed opening between x0 and x1 (springing at y0), solid above the apex."""
    s = x1 - x0; cx = (x0 + x1) / 2; rise = .866 * s; n = max(1, int(math.ceil(rise / step))); d = rise / n
    for i in range(n):
        ya = y0 + i * d; hw = math.sqrt(max(s * s - (i * d) ** 2, 0)) - s / 2
        wl = (cx - hw) - x0
        if wl > .03:
            for sgn, a, b in ((-1, x0, cx - hw), (1, cx + hw, x1)):
                stone(m, (b - a, d * .98, th), ((a + b) / 2, ya + d / 2, z), tint * r.uniform(.92, 1.04), .02, .008, seed + i)
    stone(m, (s, ytop - (y0 + rise), th), (cx, (y0 + rise + ytop) / 2, z), tint, .03, .01, seed + 91)


def spire(m, W, y, rise, tint=ROOF, sides=8, seed=0):
    """Octagonal broach spire on a square base of width W: faceted slate, a snow collar, finial and vane."""
    prof = [(W * .74, y), (W * .60, y + rise * .22), (W * .40, y + rise * .55), (W * .19, y + rise * .82), (0, y + rise)]
    m.lathe(prof, sides, "shingles", tint, flat=True)
    m.lathe([(W * .76, y - .05), (W * .78, y + .12), (W * .64, y + .5), (W * .6, y + .45)], sides, "snow", SNOW)
    for a in range(sides):
        t = a * 2 * math.pi / sides
        m.beam(v(W * .74 * math.cos(t), y + .1, W * .74 * math.sin(t)), v(0, y + rise, 0), .09, .09, mat="rock", tint=PALE)
    m.beam((0, y + rise - .2, 0), (0, y + rise + 2.2, 0), .12, mat="brass", tint=BRONZE)
    m.ball(.24, (0, y + rise + .1, 0), "brass", BRONZE, 1)
    m.beam((-.5, y + rise + 1.6, 0), (.5, y + rise + 1.6, 0), .08, mat="brass", tint=BRONZE)
    m.beam((0, y + rise + 1.1, 0), (0, y + rise + 2.0, 0), .08, mat="brass", tint=BRONZE)


def pinnacle(m, x, y, z, s=.5, h=1.6, seed=0):
    stone(m, (s, .5, s), (x, y + .25, z), PALE, .03, 0, seed)
    m.lathe([(s * .62, y + .5), (s * .5, y + .6), (0, y + .5 + h)], 4, "rock", PALE, (x, 0, z), euler(0, 45, 0))


def snow_lump(m, at, size, rot=np.eye(3), seed=0, sub=1):
    """Drift lying on a surface: an ellipsoid with half-extents `size` (x, y, z)."""
    m.ball(1.0, at, "snow", SNOW, sub, .05, seed, size, rot)


def tower_body(m, r, W, H, spire_h, seed=0, belfry=True):
    """Square stone tower, W wide and H high, origin at the centre of its base. Quoins, string courses, lit lancets, spire."""
    t = Mesh()
    stone(t, (W, H, W), (0, H / 2, 0), HONEY, .05, .02, seed)
    for sx in (-1, 1):
        for sz in (-1, 1): quoin(t, sx * W / 2, sz * W / 2, min(H, 9.5), r, HONEY, .46)
    for y in (H * .3, H * .58, H - 6.9):
        stone(t, (W + .3, .2, W + .3), (0, y, 0), PALE, .03, 0, seed)
    courses(t, (W, W), (0, 0), 0, H - 7.2, 1.3, seed=seed)
    for f in (0, 90, 180, 270):
        R = euler(0, f, 0)
        for y, h in ((H * .16, 1.9), (H * .44, 2.2)):
            lancet(t, R @ v(0, y, W / 2), f, .72, h, GOLD, False)
        if belfry:
            lancet(t, R @ v(0, H - 6.1, W / 2), f, 1.3, 3.1, GOLD)
    stone(t, (W + .6, .45, W + .6), (0, H + .22, 0), PALE, .04, .01, seed)
    for sx in (-1, 1):
        for sz in (-1, 1): pinnacle(t, sx * (W / 2 + .1), H + .45, sz * (W / 2 + .1), .5, 1.5, seed)
    spire(t, W, H + .45, spire_h, seed=seed)
    m.merge(t)


# ---------------------------------------------------------------------------------------------------- the church

def church(seed=21):
    """Great abbey church, front (rose window, portal, two towers) to +Z: nave 10 m wide with aisles, flying buttresses,
    a flèche over the crossing and an apse. Footprint x +-9.5, z -12.5 .. +12.5 (piers reach x +-12.3); ridge 19 m, spires 38 m."""
    r = rng(seed); m = Mesh(); NH = 13.0
    stone(m, (20.2, .5, 26.0), (0, .25, 0), PALE, .05, .015, seed)
    stone(m, (11.0, .34, .6), (0, .17, 13.3), PALE, .03, 0, seed); stone(m, (11.8, .18, .6), (0, .09, 13.85), PALE, .03, 0, seed)
    # nave and aisles
    stone(m, (10.2, NH, 21.4), (0, NH / 2, -1.8), HONEY, .06, .025, seed)
    courses(m, (10.2, 21.4), (0, -1.8), 7.0, NH, 1.5, seed=seed)
    for s in (-1, 1):
        stone(m, (3.6, 7.0, 21.4), (s * 6.8, 3.5, -1.8), HONEY, .06, .025, seed + s)
        courses(m, (3.6, 21.4), (s * 6.8, -1.8), 0, 7.0, 1.4, seed=seed)
        for y in (3.6, 8.2, 11.4): stone(m, (.3, .22, 21.5), (s * 8.62, y, -1.8), PALE, .03, 0, seed)
        for z in (-9.0, -4.5, 0.0, 4.5):
            lancet(m, v(s * 5.1, 8.7, z), 90 * s, 1.3, 3.0)
            lancet(m, v(s * 8.62, 2.4, z), 90 * s, .9, 2.4)
            # flying buttress: pier, arch over the aisle, pinnacle
            x = s * 11.6
            stone(m, (1.2, 8.8, 1.2), (x, 4.4, z), HONEY, .05, .02, seed + int(z * 7))
            stone(m, (1.5, .3, 1.5), (x, .15, z), PALE, .03, 0, seed)
            stone(m, (1.5, .3, 1.5), (x, 8.7, z), PALE, .03, 0, seed)
            pinnacle(m, x, 8.85, z, .8, 2.2, seed + 3)
            A, B = v(x - s * .6, 8.2, z), v(s * 5.15, 11.4, z)
            m.tube([A + (B - A) * t + v(0, 1.1 * math.sin(math.pi * t), 0) for t in np.linspace(0, 1, 11)], .28, 8, "rock", HONEY)
            m.tube([A + v(0, -.85, 0) + (B + v(0, -1.0, 0) - A - v(0, .85, 0)) * t + v(0, 1.35 * math.sin(math.pi * t), 0) for t in np.linspace(0, 1, 11)], .2, 6, "rock", PALE, caps=True)
            stone(m, (.34, 3.2, .34), (s * 5.2, 12.2, z), PALE, .03, 0, seed)
    for z in (-12.3, 9.0):
        for s in (-1, 1): stone(m, (.4, NH, .5), (s * 5.1, NH / 2, z + (.3 if z > 0 else -.3)), HONEY, .04, .01, seed)
    stone(m, (10.7, .45, 22.0), (0, NH + .1, -1.8), PALE, .04, .01, seed)
    # roofs: the nave roof is built with its ridge along X and turned to run along Z
    t = Mesh(); roof(t, 22.0, 10.0, NH + .2, 6.0, r, ROOF, .5); m.merge(t, euler(0, 90, 0), (0, 0, -1.8))
    snow_lump(m, (0, NH + 6.35, -1.8), (.7, .2, 11.4), seed=seed)
    for s in (-1, 1):
        for z in (-9.0, -3.0, 3.0): snow_lump(m, (s * 2.55, NH + 3.2, z), (1.0, .14, 2.2), euler(0, 0, -s * 47), seed + int(z))
        a = math.degrees(math.atan2(1.4, 3.6)); t = Mesh()
        t.box((4.0, .22, 22.0), (0, 0, 0), mat="shingles", tint=ROOF, bevel=.02); m.merge(t, euler(0, 0, -s * a), (s * 6.9, 7.65, -1.8))
        snow_lump(m, (s * 6.9, 7.9, -1.8), (1.5, .1, 10.6), euler(0, 0, -s * a), seed, 1)
    # west front: gable, towers, portal, rose window
    stone(m, (9.4, 13.8, 1.4), (0, 6.9, 9.7), HONEY, .05, .02, seed)
    courses(m, (9.4, 1.4), (0, 9.7), 0, 13.6, 1.6, seed=seed)
    stone(m, (6.6, 6.6, 1.1), (0, 14.1, 9.6), HONEY, .04, .015, seed, euler(0, 0, 45))
    snow_lump(m, (0, 18.8, 9.7), (.3, .35, .9), seed=seed)
    stone(m, (9.8, .24, 1.7), (0, 3.7, 9.75), PALE, .03, 0, seed); stone(m, (9.8, .24, 1.7), (0, 7.9, 9.75), PALE, .03, 0, seed)
    stone(m, (9.8, .3, 1.8), (0, 13.2, 9.75), PALE, .04, 0, seed)
    door(m, (0, .5, 10.45), 0, r, 2.6, 3.8, (.46, .28, .22))
    for k, (s, w) in enumerate(((2.8, .14), (3.5, .16), (4.2, .18))):
        arch = arch_path(0, 4.3, s, 10.55 + k * .04); m.tube([v(-s / 2, .5, 10.55 + k * .04)] + arch + [v(s / 2, .5, 10.55 + k * .04)], w, 6, "rock", PALE)
    pane(m, [(-1.3, 4.3), (1.3, 4.3)] + [(p[0], p[1]) for p in arch_path(0, 4.3, 2.6, 0)[::-1]], (1.0, .62, .24), 10.47)
    rose(m, (0, 9.8, 10.47), 0, 2.4, .2)
    lancet(m, v(0, 14.4, 10.45), 0, .9, 1.6)
    for x in (-4.1, 4.1): banner(m, (x, 7.3, 10.5), 0, .9, 3.4, CRIMSON)
    for x in (-3.0, 3.0): lancet(m, v(x, 4.7, 10.45), 0, .7, 1.6)
    for sx in (-1, 1):
        t = Mesh(); tower_body(t, r, 5.0, 24.0, 12.5, seed + sx)
        m.merge(t, np.eye(3), (sx * 7.0, 0, 10.0))
        banner(m, (sx * 7.0, 17.2, 12.55), 0, .9, 3.8, CRIMSON)
    # flèche over the crossing
    stone(m, (2.4, 1.2, 2.4), (0, NH + 6.4, -1.8), HONEY, .04, .01, seed)
    spire(m, 2.4, NH + 7.0, 8.0, seed=seed)
    # apse
    stone(m, (5.4, 10.5, 1.3), (0, 5.25, -13.0), HONEY, .05, .02, seed)
    for s in (-1, 1): stone(m, (3.4, 10.5, 1.3), (s * 4.0, 5.25, -12.3), HONEY, .05, .02, seed, euler(0, s * -36, 0))
    t = Mesh(); t.box((8.0, .3, 4.0), (0, 0, 0), mat="shingles", tint=ROOF, bevel=.02); m.merge(t, euler(-22, 0, 0), (0, 10.9, -12.6))
    snow_lump(m, (0, 11.2, -12.6), (3.4, .12, 1.6), euler(-22, 0, 0), seed)
    lancet(m, v(0, 3.6, -13.7), 180, 1.1, 2.4); rose(m, (0, 8.6, -13.68), 180, 1.1)
    m.paint(dirt_gradient(1.4)); return m.bake_ao(1.5, 6)


# ---------------------------------------------------------------------------------------------------- other buildings

def tower(seed=22):
    """Bell tower, 5 x 21 m with an 11 m spire, buttressed at the foot, a lit belfry and a banner."""
    r = rng(seed); m = Mesh()
    tower_body(m, r, 5.0, 21.0, 11.0, seed)
    for sx in (-1, 1):
        for f in (0, 90, 180, 270):
            R = euler(0, f, 0)
            t = Mesh(); stone(t, (.9, 4.2, .9), (sx * 1.7, 2.1, 3.0), HONEY, .05, .02, seed + f)
            stone(t, (.7, .5, .7), (sx * 1.7, 4.5, 3.0), PALE, .03, 0, seed); m.merge(t, R, np.zeros(3))
    banner(m, (0, 12.0, 2.55), 0, 1.0, 4.4, CRIMSON)
    m.paint(dirt_gradient(1.2)); return m.bake_ao(1.5, 6)


def library(seed=23):
    """Walk-through hall, 18 x 8 x 7 m along X. The end walls are pillars with a 3 m opening, so the hall is open to pass through."""
    r = rng(seed); m = Mesh(); L, W, H = 18.0, 8.0, 7.0
    for z in (-(W / 2 - .3), W / 2 - .3):
        sgn = 1 if z > 0 else -1
        stone(m, (L, H, .6), (0, H / 2, z), HONEY, .04, .015, int(z * 7) + seed)
        for y in (2.2, 5.0): stone(m, (L + .3, .2, .9), (0, y, z + sgn * .1), PALE, .03, 0, seed)
        stone(m, (L + .4, .4, 1.0), (0, H + .05, z + sgn * .1), PALE, .04, .01, seed)
        for x in np.linspace(-7.2, 7.2, 5): stone(m, (.6, H, .5), (x, H / 2, z + sgn * .3), HONEY, .04, .012, seed + int(x * 5))
        for x in (-5.4, -1.8, 1.8, 5.4): lancet(m, v(x, 1.6, z + sgn * .3), 0 if sgn > 0 else 180, 1.5, 3.0)
    for x in (-8.7, 8.7):
        sgn = 1 if x > 0 else -1
        for z in (-2.75, 2.75): stone(m, (.6, H, 2.5), (x, H / 2, z), HONEY, .04, .015, int(x * z) + seed)
        stone(m, (.6, H - 3.4, 3.0), (x, 3.4 + (H - 3.4) / 2, 0), HONEY, .04, .01, seed)
        stone(m, (.9, .26, 3.4), (x + sgn * .12, 3.42, 0), PALE, .03, 0, seed)
        for z in (-1.8, 1.8): stone(m, (.5, 3.3, .45), (x + sgn * .2, 1.65, z), PALE, .03, 0, seed)
        stone(m, (.6, 5.2, 5.2), (x, H + .52, 0), HONEY, .04, .015, seed, euler(45, 0, 0))
        m.lathe([(.6, 0), (.6, .1), (0, .1)], 20, "glow", (1.0, .76, .36), (x + sgn * .34, H + 1.9, 0), euler(0, 0, -90 * sgn))
    for x in np.linspace(-7.0, 7.0, 6):
        for s in (-1, 1): m.box((1.2, H - 1.4, .4), (x, (H - 1.4) / 2 + .2, s * (W / 2 - .9)), mat="wood", tint=DARKOAK, bevel=.02)
    t = Mesh(); roof(t, L, W, H, 4.2, r, ROOF, .5); m.merge(t)
    snow_lump(m, (0, H + 4.45, 0), (9.2, .2, .7), seed=seed)
    for s in (-1, 1):
        for x in (-5.5, 0.0, 5.5): snow_lump(m, (x, H + 2.0, s * 2.0), (1.6, .13, 1.6), euler(s * -43, 0, 0), seed + int(x))
    m.paint(dirt_gradient(1.0)); return m.bake_ao(1.6, 6)


def gate(seed=27):
    """Gatehouse, passage along Z (front +Z): a 5 m wide pointed arch between two round-roofed turrets, 14 m wide, 5 m deep."""
    r = rng(seed); m = Mesh(); H = 9.4
    for s in (-1, 1):
        x = s * 4.75
        stone(m, (4.5, 9.0, 5.0), (x, 4.5, 0), HONEY, .05, .02, seed + s)
        for y in (2.6, 5.4): stone(m, (4.7, .2, 5.2), (x, y, 0), PALE, .03, 0, seed)
        courses(m, (4.5, 5.0), (x, 0), 0, 9.0, 1.1, seed=seed)
        stone(m, (4.9, .45, 5.4), (x, 9.2, 0), PALE, .04, .01, seed)
        for z in (-1, 1):
            f = 0 if z > 0 else 180
            lancet(m, v(x, 3.0, z * 2.5), f, .8, 1.9)
            lancet(m, v(x, 6.3, z * 2.5), f, .7, 1.5)
        t = Mesh(); spire(t, 4.6, 9.45, 6.0, seed=seed + s); m.merge(t, np.eye(3), (x, 0, 0))
    arch_wall(m, -2.5, 2.5, 3.6, 9.4, 0, 5.0, HONEY, r, .5, seed)
    for z in (-1, 1):
        for k, (sp, w) in enumerate(((5.1, .14), (5.7, .16))):
            a = arch_path(0, 3.6, sp, z * (2.58 + k * .03)); m.tube([v(-sp / 2, 3.2, z * 2.6)] + a + [v(sp / 2, 3.2, z * 2.6)], w, 6, "rock", PALE)
    stone(m, (5.4, .4, 5.4), (0, 9.5, 0), PALE, .04, .01, seed)
    for z in (-1, 1): rose(m, (0, 8.7, z * 2.52), 0 if z > 0 else 180, .68)
    m.ball(.26, (0, 5.4, 0), "glow", (1.0, .74, .32), 1)
    m.beam((0, 5.4, 0), (0, 7.4, 0), .05, mat="metal", tint=(.4, .38, .4))
    for x in (-2.0, 2.0): banner(m, (x, 8.2, 2.62), 0, .8, 2.8, CRIMSON)
    snow_lump(m, (0, 9.85, 0), (2.5, .16, 2.5), seed=seed)
    m.paint(dirt_gradient(1.0)); return m.bake_ao(1.4, 6)


def arcade(seed=24):
    """Cloister walk section, 6 m long, 5.2 m to the cornice: two open pointed bays of 2.5 m between piers, a snowy lean roof.
    Front (+Z) faces the garth. Nothing closes the bays, so it can be walked through anywhere."""
    r = rng(seed); m = Mesh(); H = 5.0; y0 = 2.6
    for x, w in ((-2.875, .25), (0.0, .5), (2.875, .25)):
        stone(m, (w, H, .6), (x, H / 2, 0), HONEY, .03, .01, seed + int(x * 9))
        stone(m, (w + .22, .4, .9), (x, .2, 0), PALE, .03, 0, seed)
        stone(m, (w + .24, .22, .85), (x, y0 - .1, 0), PALE, .03, 0, seed)
    for (a, b) in ((-2.75, -.25), (.25, 2.75)):
        arch_wall(m, a, b, y0, H, 0, .5, HONEY, r, .42, seed)
        for z in (-.27, .27):
            cx = (a + b) / 2; m.tube([v(a, y0 - .1, z)] + arch_path(cx, y0, b - a, z) + [v(b, y0 - .1, z)], .1, 6, "rock", PALE)
    stone(m, (6.0, .34, 1.1), (0, H + .15, 0), PALE, .03, .01, seed)
    for s in (-1, 1):
        t = Mesh(); t.box((6.2, .14, 1.55), (0, 0, 0), mat="shingles", tint=ROOF, bevel=.015); m.merge(t, euler(16 * s, 0, 0), (0, H + .62, s * .66))
    snow_lump(m, (0, H + .98, 0), (3.0, .13, .5), seed=seed)
    for s in (-1, 1): snow_lump(m, (0, H + .66, s * .9), (2.9, .1, .55), euler(16 * s, 0, 0), seed)
    m.paint(dirt_gradient(.6)); return m.bake_ao(.8, 8)


def bulwark(seed=25):
    """Low pierced balustrade, 2 m long, 1.1 m high, along X: turned balusters between a plinth and a rail, a newel at one end."""
    r = rng(seed); m = Mesh(); prof = [(.07, .3), (.1, .42), (.055, .55), (.065, .68), (.1, .82), (.06, .92), (.08, 1.0)]
    stone(m, (2.0, .3, .5), (0, .15, 0), HONEY, .03, .008, seed)
    stone(m, (2.0, .14, .36), (0, 1.0, 0), PALE, .03, .005, seed)
    for x in np.linspace(-.7, .8, 7): m.lathe(prof, 6, "rock", PALE * r.uniform(.96, 1.02), (x, 0, 0))
    stone(m, (.26, 1.18, .26), (-.87, .59, 0), HONEY, .03, .006, seed)
    m.ball(.13, (-.87, 1.27, 0), "rock", PALE, 1)
    if r.random() < .7: snow_lump(m, (0, 1.1, 0), (.95, .07, .17), seed=seed)
    return m.bake_ao(.5, 6, ground=False)


def stair(seed=26):
    """Broad stairway: a 16 m run rising 4 m, 3.6 m wide, tread nosings, plinth cheeks with balustrades, newels with lamps."""
    r = rng(seed); m = Mesh(); R, RISE, W = 16.0, 4.0, 3.6
    ang = math.atan2(RISE, R); L = math.hypot(R, RISE); deg = math.degrees(ang)
    m.box((L, .7, W), (0, RISE / 2 - .35 * math.cos(ang), 0), euler(0, 0, deg), "rock", HONEY, .04, seed=seed)
    for k in range(17):
        x = -R / 2 + k * (R / 16); y = RISE * (x + R / 2) / R
        m.box((.26, .12, W - .1), (x, y + .04, 0), mat="rock", tint=PALE * r.uniform(.97, 1.03), bevel=.02)
    sy = lambda x: RISE * (x + R / 2) / R
    for s in (-1, 1):
        z = s * (W / 2 + .2)
        m.box((L, .5, .42), (0, RISE / 2 + .05, z), euler(0, 0, deg), "rock", HONEY, .04)
        m.beam((-R / 2, sy(-R / 2) + 1.15, z), (R / 2, sy(R / 2) + 1.15, z), .14, .2, mat="rock", tint=PALE)
        for x in np.linspace(-R / 2 + .4, R / 2 - .4, 29): m.lathe([(.05, .0), (.07, .12), (.045, .3), (.06, .5), (.04, .62), (.05, .7)], 5, "rock", PALE, (x, sy(x) + .42, z))
        for x in (-R / 2 + .1, R / 2 - .1):
            m.box((.34, 1.5, .34), (x, sy(x) + .75, z), mat="rock", tint=HONEY, bevel=.03)
            m.ball(.16, (x, sy(x) + 1.62, z), "rock", PALE, 1)
        m.box((.5, .2, .5), (R / 2 - .1, sy(R / 2) + 1.52, z), mat="rock", tint=PALE, bevel=.02)
    m.paint(dirt_gradient(.6)); return m.bake_ao(.9, 8)


def bridge(L, seed):
    """Suspension bridge along X: planked deck 4.6 m wide, rails, cables from end towers, hangers and strings of prayer flags."""
    r = rng(seed); m = Mesh(); W, a = 4.6, L / 2 - .6
    n = int(L / .3)
    for i in range(n):
        x = -L / 2 + (i + .5) * L / n
        m.box((L / n * .92, .10, W), (x, -.05, 0), mat="wood", tint=np.array(OAK) * r.uniform(.8, 1.1), bevel=.012, wob=.01, seed=i)
    for z in (-W / 2 + .2, W / 2 - .2): m.beam((-L / 2, -.3, z), (L / 2, -.3, z), .22, .25, mat="wood", tint=DARKOAK)
    for z in (-2.4, 2.4):
        for x in np.linspace(-L / 2 + .5, L / 2 - .5, int(L / 2.5) + 1): m.box((.12, 1.0, .12), (x, .5, z), mat="wood", tint=OAK, bevel=.01)
        m.beam((-L / 2 + .3, 1.02, z), (L / 2 - .3, 1.02, z), .09, .1, mat="wood", tint=OAK)
        for s in (-1, 1):
            m.box((.4, 3.6, .4), (s * a, 1.8, z), mat="wood", tint=DARKOAK, bevel=.02)
            m.ball(.2, (s * a, 3.75, z), "brass", BRONZE, 1)
        cable = [v(x, .9 + 2.5 * (x / a) ** 2, z) for x in np.linspace(-a, a, 28)]
        m.tube(cable, .035, 6, "metal", (.7, .68, .64), caps=False)
        for x in np.linspace(-a * .85, a * .85, 9):
            m.tube([v(x, .04, z), v(x, .9 + 2.5 * (x / a) ** 2, z)], .02, 5, "metal", (.7, .68, .64))
        for i, x in enumerate(np.linspace(-a * .93, a * .93, int(L / 1.25))):
            y = .9 + 2.5 * (x / a) ** 2 - .27
            m.box((.34, .42, .014), (x, y, z), np.eye(3), "cloth", np.array(FLAGS[(i + int(z * 3)) % 5]) * r.uniform(.9, 1.1), 0, solid=False)
    m.bake_ao(1.2, 8, ground=False); return m


def statue(k, seed):
    """Season statue on a stepped plinth, 6.5 m with its emblem: spring (blossom), summer (sun), autumn (harvest), winter (frost staff)."""
    r = rng(seed); m = Mesh(); S = np.array((1.58, 1.50, 1.38)); y0 = 1.77
    stone(m, (2.7, .45, 2.7), (0, .225, 0), HONEY, .05, .01, seed)
    stone(m, (2.1, 1.1, 2.1), (0, 1.0, 0), HONEY, .05, .012, seed + 1)
    stone(m, (2.4, .22, 2.4), (0, 1.66, 0), PALE, .04, .005, seed)
    m.lathe([(.7, y0), (.76, y0 + .15), (.62, y0 + .9), (.52, y0 + 1.7), (.44, y0 + 2.2), (.36, y0 + 2.55), (.22, y0 + 2.72), (.12, y0 + 2.8)], 14, "rock", S, lump=lambda a, i: 1 + .07 * np.sin(a * 6 + i * .8) * (i > 0))
    m.ball(.21, (0, y0 + 3.0, 0), "rock", S, 2)
    m.lathe([(.34, y0 + 2.62), (.32, y0 + 2.95), (.17, y0 + 3.22), (0, y0 + 3.3)], 10, "rock", S * .96, lump=lambda a, i: 1 + .05 * np.sin(a * 5))
    def arm(a, b, c, w=.1): m.tube([a, b, c], [w, w * .85, w * .7], 6, "rock", S, caps=True)
    if k == 0:
        arm(v(.34, y0 + 2.5, 0), v(.6, y0 + 2.7, .3), v(.55, y0 + 3.05, .5)); arm(v(-.34, y0 + 2.5, 0), v(-.62, y0 + 2.3, .3), v(-.5, y0 + 2.4, .62))
        m.lathe([(.0, 0), (.3, .05), (.4, .25), (.0, .25)], 10, "brass", BRONZE, (-.5, y0 + 2.2, .66))
        for i in range(7):
            a = i * .9; m.ball(.13, (.55 + .2 * math.cos(a), y0 + 3.2 + .1 * math.sin(a * 2) + .05 * i, .5 + .2 * math.sin(a)), "cloth", [(1.6, 1.1, 1.2), (1.6, 1.5, 1.4), (1.5, .8, .9)][i % 3], 1)
        for i in range(4): m.ball(.11, (-.5 + .1 * i, y0 + 2.5 + .03 * i, .68), "cloth", (1.5, 1.4, 1.3), 1)
    elif k == 1:
        arm(v(.34, y0 + 2.5, 0), v(.62, y0 + 3.0, 0), v(.3, y0 + 3.55, 0)); arm(v(-.34, y0 + 2.5, 0), v(-.62, y0 + 3.0, 0), v(-.3, y0 + 3.55, 0))
        c = [v(.62 * math.cos(a), y0 + 4.15 + .62 * math.sin(a), 0) for a in np.linspace(0, 2 * math.pi, 33)]
        m.tube(c, .06, 6, "brass", BRONZE, caps=False); m.ball(.38, (0, y0 + 4.15, 0), "glow", (1.0, .76, .3), 2)
        for i in range(12):
            a = i * math.pi / 6; m.beam(v(.7 * math.cos(a), y0 + 4.15 + .7 * math.sin(a), 0), v(1.05 * math.cos(a), y0 + 4.15 + 1.05 * math.sin(a), 0), .07, .05, mat="brass", tint=BRONZE)
    elif k == 2:
        arm(v(.34, y0 + 2.5, 0), v(.62, y0 + 2.6, .35), v(.5, y0 + 2.4, .75)); arm(v(-.34, y0 + 2.5, 0), v(-.62, y0 + 2.8, .2), v(-.7, y0 + 3.2, .3))
        m.ball(.34, (.5, y0 + 2.5, .92), "pumpkin", (1.35, .6, .17), 2, squash=(1, .78, 1))
        for i in range(9):
            a = i * 2.4; m.ball(.15, (-.7 + .2 * math.cos(a), y0 + 3.45 + .15 * math.sin(a), .3 + .2 * math.sin(a * 1.3)), "cloth", [nature.SCARLET, nature.GOLD, nature.ORANGE][i % 3], 1)
        m.tube([v(-.7, y0 + 3.2, .3), v(-.9, y0 + 3.6, .3)], .04, 5, "bark", nature.BARK)
    else:
        arm(v(.34, y0 + 2.5, 0), v(.6, y0 + 2.55, .4), v(.52, y0 + 2.7, .6)); arm(v(-.34, y0 + 2.5, 0), v(-.55, y0 + 2.8, .3), v(-.6, y0 + 3.1, .5))
        m.tube([v(.52, y0 - .2, .6), v(.52, y0 + 4.2, .6)], .05, 6, "wood", DARKOAK)
        for i in range(6):
            a = i * math.pi / 3; m.beam(v(.52, y0 + 4.55, .6), v(.52 + .5 * math.cos(a), y0 + 4.55 + .5 * math.sin(a), .6), .07, .05, mat="snow", tint=ICE)
        m.ball(.14, (.52, y0 + 4.55, .6), "snow", ICE, 1)
        snow_lump(m, (0, y0 + 3.22, 0), (.26, .08, .26), seed=seed)
    snow_lump(m, (0, 1.8, 0), (1.0, .06, 1.0), seed=seed + 5)
    m.paint(dirt_gradient(.8)); return m.bake_ao(.8, 8)


def brazier(seed=51):
    """Bronze tripod brazier, 2 m: a bowl of glowing coals and a tongue of flame."""
    m = Mesh()
    for i in range(3):
        a = i * 2 * math.pi / 3 + .4; m.beam(v(.45 * math.cos(a), 0, .45 * math.sin(a)), v(.12 * math.cos(a), .95, .12 * math.sin(a)), .06, .06, mat="brass", tint=BRONZE)
    m.lathe([(.08, .92), (.26, .98), (.46, 1.2), (.52, 1.34), (.5, 1.36), (.42, 1.3), (.3, 1.12), (.0, 1.05)], 12, "brass", BRONZE)
    m.ball(.4, (0, 1.3, 0), "ember", (1.5, .62, .22), 2, squash=(1, .4, 1))
    m.lathe([(0, 1.36), (.2, 1.4), (.14, 1.9), (0, 2.4)], 7, "glow", (1.0, .52, .15))
    m.ball(.1, (0, 1.52, 0), "glow", (1.0, .85, .4), 1)
    return m.bake_ao(.4, 6)


def standard(seed=55):
    """Prayer-flag mast, 8 m, with four strings of flags running down to ground stakes 5 m away."""
    r = rng(seed); m = Mesh(); top = v(0, 7.6, 0)
    m.tube([v(0, -.2, 0), v(0, 4.0, 0), top], [.13, .1, .05], 8, "wood", DARKOAK)
    m.ball(.14, top + v(0, .1, 0), "brass", BRONZE, 1)
    for i in range(4):
        a = i * math.pi / 2 + .5; d = v(math.cos(a), 0, math.sin(a)); end = d * 5.0 + v(0, .35, 0)
        pts = [top + (end - top) * t + v(0, -1.4 * t * (1 - t), 0) for t in np.linspace(0, 1, 16)]
        m.tube(pts, .012, 4, "cloth", (1.1, 1.0, .9), caps=False)
        m.box((.1, .7, .1), end + v(0, -.1, 0), mat="wood", tint=DARKOAK, bevel=0)
        yaw = math.degrees(math.atan2(-d[2], d[0]))
        for j in range(3, 15):
            p = pts[j]; m.box((.42, .5, .014), p + v(0, -.27, 0), euler(0, yaw, r.normal(0, 4)), "cloth", np.array(FLAGS[(j + i) % 5]) * r.uniform(.92, 1.1), 0, solid=False)
    return m.bake_ao(.4, 6, ground=False)


def outcrop(seed):
    """Strata outcrop for a cliff face, hung from the origin (top, back, middle): 8 m wide, 7 m deep downward, ledges jutting
    up to 3 m, a snow cap on each, icicles under the overhangs and sometimes a pine leaning out of a crack. +Z is outward."""
    r = rng(seed); m = Mesh(); y = 0.0; k = 0
    tones = [(1.18, 1.04, .86), (1.04, 1.0, .96), (1.28, 1.10, .86), (.92, .93, 1.0)]
    while y > -6.8:
        t = r.uniform(.8, 1.5); w = r.uniform(5.0, 8.2); out = r.uniform(.1, 2.7) * (.6 if k == 0 else 1.0); x = r.uniform(-1.3, 1.3); dz = 2.0 + out
        cool = 1.0 + .05 * (-y / 7)
        tint = np.array(tones[(k + seed) % 4]) * r.uniform(.92, 1.06) * np.array((1.0 / cool, 1.0, cool))
        m.box((w, t, dz), (x, y - t / 2, dz / 2 - 1.0), euler(r.normal(0, 2.0), r.normal(0, 5.0), r.normal(0, 1.5)), "rock", tint, .12, .16, seed * 13 + k, 1)
        if out > .7 or k == 0:
            m.ball(1.0, (x, y - .02, dz / 2 - 1.0 + .1), "snow", SNOW, 1, .05, seed + k, (w * .46, .13 + .05 * r.random(), max(dz * .4, .6)))
        if out > 1.2:
            for j in range(int(r.integers(3, 7))):
                ix = x + r.uniform(-w * .4, w * .4); L = r.uniform(.5, 1.7)
                m.lathe([(0, -L), (.04, -L * .6), (.075, 0)], 5, "snow", ICE, (ix, y - t - .02, dz - 1.0 - .2 - r.uniform(0, .5)))
        y -= t * .82; k += 1
    if seed % 3 == 0:
        p = nature.conifer(seed + 200, 3.8, 1.5); m.merge(p, euler(r.uniform(62, 80), r.uniform(-30, 30), 0), (r.uniform(-2, 2), -2.4, 1.2))
    m.paint(lambda P, N: 1 - .22 * np.clip(-P[:, 1:2] / 7.0, 0, 1) * np.array((1.0, .6, .1)))
    return m.bake_ao(1.0, 6, ground=False)


def mist(seed):
    """Cloud bank, about 60 m across and 12 m high: overlapping flat-bottomed puffs. Unlit by ink lines."""
    r = rng(seed); m = Mesh()
    for i in range(9):
        a = r.uniform(0, 2 * math.pi); d = r.uniform(0, 22) * (i > 0); R = r.uniform(10, 17) * (1.1 if i == 0 else 1.0)
        c = (d * math.cos(a), R * .22, d * math.sin(a))
        m.ball(R, c, "leafcore", np.array((1.18, 1.24, 1.38)) * r.uniform(.96, 1.04), 2, R * .06, seed + i, (1.0, .34, 1.0), ao=1.0, solid=False)
    return m


# ---------------------------------------------------------------------------------------------------- orrery and floor

def orrery():
    """Gantry for the great orrery: two 15 m pylons (stone foot, bronze shaft), a lintel and a crown, and a fixed meridian
    ring 6 m in radius about the hub at (0, 9.5, 0). The turning rings are a separate model."""
    m = Mesh()
    for s in (-1, 1):
        x = s * 7.2
        stone(m, (2.8, .9, 2.8), (x, .45, 0), HONEY, .05, .015, 41 + s)
        stone(m, (2.2, .5, 2.2), (x, 1.15, 0), PALE, .04, .01, 43)
        m.lathe([(.95, 1.4), (.85, 1.8), (.74, 5.2), (.8, 5.45), (.7, 5.6), (0, 5.6)], 10, "rock", HONEY, (x, 0, 0))
        m.lathe([(.56, 5.6), (.5, 6.0), (.46, 14.2), (.56, 14.5), (.66, 14.8), (0, 14.9)], 10, "brass", BRONZE, (x, 0, 0))
        for y in (7.5, 10.5, 13.0): m.lathe([(.52, y), (.62, y + .08), (.62, y + .22), (.52, y + .3)], 10, "brass", BRONZE * 1.15, (x, 0, 0))
        m.ball(.4, (x, 15.2, 0), "brass", BRONZE, 2)
        m.beam((x, 9.5, 0), (s * 6.0, 9.5, 0), .34, .34, mat="brass", tint=BRONZE)
    m.beam((-7.2, 14.5, 0), (7.2, 14.5, 0), .5, .6, mat="brass", tint=BRONZE)
    m.tube([v(7.2 * math.cos(a), 14.8 + 3.0 * math.sin(a), 0) for a in np.linspace(0, math.pi, 25)], .16, 8, "brass", BRONZE, caps=False)
    m.tube([v(6.0 * math.cos(a), 9.5 + 6.0 * math.sin(a), 0) for a in np.linspace(0, 2 * math.pi, 73)], .2, 8, "brass", BRONZE, caps=False)
    for i in range(24):
        a = i * math.pi / 12; m.ball(.15, v(6.0 * math.cos(a), 9.5 + 6.0 * math.sin(a), 0), "brass", (1.45, 1.14, .42), 1)
    m.paint(dirt_gradient(1.2)); return m.bake_ao(1.2, 6)


def rings():
    """Armillary rings of the orrery, centred on the hub at the origin; they turn about Z. Outer ring 5.2 m, a gold sun."""
    m = Mesh(); GL = np.array((1.45, 1.14, .42))

    def ring(R, tilt, k=72, w=.12):
        t = np.linspace(0, 2 * math.pi, k + 1); P = np.stack([R * np.cos(t), R * np.sin(t), 0 * t], 1) @ euler(tilt, 0, 0).T
        m.tube(P, w, 8, "brass", BRONZE, caps=False)
    ring(5.2, 0, 96, .17); ring(4.5, 62, 90, .12); ring(3.7, 118, 80, .12); ring(2.9, 90, 70, .1); ring(2.1, 35, 60, .09)
    for i in range(36):
        a = i * math.pi / 18; m.box((.1, .5 if i % 3 == 0 else .3, .1), (5.2 * math.cos(a), 5.2 * math.sin(a), 0), euler(0, 0, math.degrees(a) - 90), "brass", GL, bevel=0)
    for a in (0, math.pi / 4, math.pi / 2, 3 * math.pi / 4): m.beam(v(-5.2 * math.cos(a), -5.2 * math.sin(a), 0), v(5.2 * math.cos(a), 5.2 * math.sin(a), 0), .07, .07, mat="brass", tint=BRONZE)
    m.ball(.95, (0, 0, 0), "glow", (1.0, .76, .3), 3)
    for R, tilt, a, rad, tint in ((4.5, 62, .8, .42, (1.2, .45, .35)), (3.7, 118, 2.4, .36, (.5, .75, 1.3)), (2.9, 90, 4.0, .3, GL), (2.1, 35, 5.5, .24, (1.3, 1.3, 1.25)), (5.2, 0, 3.2, .5, (1.45, .9, .4))):
        p = v(R * math.cos(a), R * math.sin(a), 0) @ euler(tilt, 0, 0).T; m.ball(rad, p, "brass", tint, 2)
    return m.bake_ao(.5, 6, ground=False)


def dial():
    """Seasonal dial, 3.5 m tall, readable from 25 m: a three-step plinth, a drum with an engraved bronze ring, twelve hour
    studs and a day ring, a great gnomon blade, two bronze arches carrying a lit sun at the top and a lit ring at the foot.
    The glow parts are white so the placement tint colours the light for each season. Footprint: post radius 1.3."""
    m = Mesh()
    stone(m, (4.2, .22, 4.2), (0, .11, 0), PALE, .04, .01, 1); stone(m, (3.4, .26, 3.4), (0, .35, 0), HONEY, .04, .01, 2); stone(m, (2.7, .3, 2.7), (0, .63, 0), PALE, .04, .01, 3)
    m.lathe([(1.18, .78), (1.1, 1.0), (.96, 1.55), (1.04, 1.7), (1.08, 1.82), (0, 1.82)], 20, "masonry", HONEY, uscale=6)
    m.lathe([(1.14, .86), (1.2, .9), (1.2, .96), (1.12, 1.0)], 20, "glow", (1.0, 1.0, 1.0))
    m.lathe([(1.1, 1.82), (1.14, 1.9), (0, 1.9)], 28, "brass", BRASS)
    for R, w in ((1.0, .035), (.72, .03), (.4, .03)):
        m.tube([v(R * math.cos(a), 1.915, R * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 49)], w, 5, "brass", BRONZE * 1.2, caps=False)
    for i in range(12):
        a = i * 2 * math.pi / 12; ang = math.degrees(a)
        m.box((.1, .05, .26), (math.sin(a) * .86, 1.94, math.cos(a) * .86), euler(0, ang, 0), "brass", BRONZE * 1.3, bevel=0)
        m.ball(.07, (math.sin(a) * 1.04, 1.95, math.cos(a) * 1.04), "glow", (1.0, 1.0, 1.0), 1)
    # the gnomon: a triangular blade and its brace
    m.box((.1, 2.3, 1.7), (0, 3.0, -.1), euler(32, 0, 0), "brass", BRONZE, .02)
    m.box((.2, .3, 1.2), (0, 2.0, 0), mat="brass", tint=BRONZE, bevel=.03)
    m.beam((0, 1.9, .7), (0, 2.5, -.2), .09, .09, mat="brass", tint=BRONZE)
    # armillary arches and the sun
    for yaw in (0, 90):
        m.tube([v(0, 1.9, 0) + euler(0, yaw, 0) @ v(1.25 * math.cos(a), 1.5 * math.sin(a) * 1.05, 0) for a in np.linspace(0, math.pi, 25)], .06, 6, "brass", BRONZE, caps=False)
    m.ball(.38, (0, 3.3, 0), "glow", (1.0, 1.0, 1.0), 2)
    for i in range(8):
        a = i * math.pi / 4; m.beam(v(.46 * math.cos(a), 3.3 + .46 * math.sin(a), 0), v(.78 * math.cos(a), 3.3 + .78 * math.sin(a), 0), .05, .05, mat="glow", tint=(1.0, 1.0, 1.0))
    m.paint(dirt_gradient(.8)); return m.bake_ao(.6, 8)


def planter(m, at, size=1.7, h=.7, seed=0):
    stone(m, (size, h, size), (at[0], h / 2, at[1]), HONEY, .05, .02, seed); stone(m, (size + .2, .12, size + .2), (at[0], h, at[1]), PALE, .03, 0, seed)
    m.box((size - .3, .06, size - .3), (at[0], h + .02, at[1]), mat="wood", tint=(.42, .32, .26), bevel=0)


def fountain(frozen, seed=91):
    """Round basin 3.8 m across on two steps, a tiered bowl and a plume: falling water, or ice spikes and a frozen sheet."""
    r = rng(seed + frozen); m = Mesh()
    m.lathe([(2.0, 0), (2.05, .5), (1.9, .62), (1.7, .55), (1.7, .2), (0, .2)], 22, "masonry", HONEY, uscale=8)
    surf = (.8, .98, 1.22) if frozen else (.46, .92, 1.45)
    m.lathe([(1.7, .5), (0, .5)], 22, "snow" if frozen else "glow", surf)
    m.lathe([(.5, .2), (.38, .6), (.34, 1.4), (.7, 1.55), (.9, 1.75), (.6, 1.72), (.2, 1.62), (0, 1.62)], 14, "masonry", PALE, uscale=4)
    if frozen:
        for i in range(14):
            a = r.uniform(0, 6.28); d = r.uniform(.1, .8); L = r.uniform(.5, 1.6)
            m.lathe([(.12, 0), (.05, L * .6), (0, L)], 5, "snow", ICE, (d * math.cos(a), 1.7 if d < .5 else 1.6, d * math.sin(a)))
        for i in range(9):
            a = i * 2 * math.pi / 9; m.lathe([(.07, 0), (.03, -.4), (0, -.7)], 5, "snow", ICE, (.9 * math.cos(a), 1.7, .9 * math.sin(a)))
    else:
        for i in range(10):
            a = i * 2 * math.pi / 10
            m.tube([v(0, 1.7, 0), v(.55 * math.cos(a), 2.3, .55 * math.sin(a)), v(1.25 * math.cos(a), 1.5, 1.25 * math.sin(a))], [.05, .045, .03], 5, "glow", (.6, 1.0, 1.4), caps=False)
        m.lathe([(.12, 1.7), (.06, 2.7), (0, 3.2)], 6, "glow", (.7, 1.05, 1.4))
    return m.bake_ao(.7, 8)


def blossom(seed=92):
    """A blossom tree in a stone planter: pink and white, 4.4 m."""
    m = Mesh(); planter(m, (0, 0), 1.9, .7, seed)
    m.merge(nature.tree(seed, H=4.2, spread=1.9, tint=(1.62, 1.0, 1.2), tint2=(1.62, 1.5, 1.52), card="leaf_oval", trunk=.2, boughs=5, card_size=.9, density=26, gnarl=.28, lean=.1, mass_r=.85), np.eye(3), (0, .75, 0))
    return m


def wheat(seed=93):
    """Wheat bed 3.4 x 1.6 m: a stone trough of dense golden stalks with heavy ears."""
    r = rng(seed); m = Mesh()
    m.box((3.4, .4, 1.6), (0, .2, 0), mat="masonry", tint=HONEY, bevel=.04, wob=.02, seed=seed); m.box((3.1, .06, 1.3), (0, .4, 0), mat="wood", tint=(.42, .32, .24), bevel=0)
    for i in range(110):
        x, z = r.uniform(-1.45, 1.45), r.uniform(-.6, .6); h = r.uniform(.8, 1.15); lean = r.normal(0, .08)
        m.tube([v(x, .4, z), v(x + lean, .4 + h * .6, z), v(x + lean * 2.4, .4 + h, z + r.normal(0, .05))], [.014, .012, .01], 3, "straw", np.array((1.62, 1.28, .55)) * r.uniform(.9, 1.1), caps=False)
        m.ball(.05, (x + lean * 2.5, .4 + h + .04, z), "straw", (1.7, 1.3, .5), 0, squash=(1, 2.6, 1), solid=False)
    return m.bake_ao(.5, 8)


def canopy(seed=94):
    """Sun canopy 4.6 m square on four posts at 3.3 m, a scalloped cloth roof with a golden sun, ropes and a bench of cushions."""
    r = rng(seed); m = Mesh()
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.box((.2, 3.3, .2), (sx * 2.1, 1.65, sz * 2.1), mat="wood", tint=DARKOAK, bevel=.02); m.ball(.13, (sx * 2.1, 3.38, sz * 2.1), "brass", BRONZE, 1)
    for s in (-1, 1):
        m.beam((-2.1, 3.25, s * 2.1), (2.1, 3.25, s * 2.1), .16, .16, mat="wood", tint=DARKOAK); m.beam((s * 2.1, 3.25, -2.1), (s * 2.1, 3.25, 2.1), .16, .16, mat="wood", tint=DARKOAK)
    for k in range(10):
        x = -2.25 + k * .5; col = (1.6, 1.2, .4) if k % 2 == 0 else (1.5, 1.45, 1.3)
        m.box((.5, .04, 4.7), (x + .25, 3.45 + .22 * (1 - abs(x + .25) / 2.25), 0), euler(0, 0, 0), "cloth", col, 0, solid=False)
        m.ball(.22, (x + .25, 3.3, 2.4), "cloth", col, 1, squash=(1, .5, .4), solid=False)
    m.lathe([(1.2, 3.62), (0, 3.7)], 20, "glow", (1.0, .85, .4))
    m.paint(dirt_gradient(.6)); return m.bake_ao(.6, 6, ground=False)


def press(seed=95):
    """Cider press: a plank bed on a stone base, two oak posts, a crossbeam and a threaded screw, with barrels and a crate of apples."""
    r = rng(seed); m = Mesh()
    stone(m, (3.0, .4, 2.2), (0, .2, 0), HONEY, .04, .01, seed)
    m.box((2.2, .3, 1.6), (0, .55, 0), mat="wood", tint=OAK, bevel=.03)
    for s in (-1, 1): m.box((.3, 3.2, .3), (s * 1.1, 2.0, 0), mat="wood", tint=DARKOAK, bevel=.03)
    m.box((2.8, .36, .4), (0, 3.5, 0), mat="wood", tint=DARKOAK, bevel=.03)
    m.lathe([(.1, 3.7), (.14, 2.0), (.1, 1.6), (0, 1.6)], 8, "metal", (.5, .48, .45), (0, 0, 0))
    m.beam((-1.2, 3.1, 0), (1.2, 3.1, 0), .1, .1, mat="wood", tint=OAK); m.box((1.6, .22, 1.2), (0, 1.5, 0), mat="wood", tint=OAK, bevel=.02)
    for i, (x, z) in enumerate(((-2.1, .8), (-2.3, -.6), (2.2, .6))):
        m.lathe([(.42, 0), (.5, .35), (.52, .65), (.5, .95), (.42, 1.1), (0, 1.1)], 12, "wood", OAK, (x, 0, z))
        for y in (.25, .85): m.lathe([(.5, y), (.54, y + .05), (.54, y + .1), (.5, y + .14)], 12, "metal", (.4, .38, .36), (x, 0, z))
    m.box((1.2, .5, .8), (2.1, .25, -.9), mat="wood", tint=OAK, bevel=.02)
    for i in range(10): m.ball(.13, (1.75 + .18 * (i % 4), .58, -1.1 + .2 * (i // 4)), "fruit", (1.45, .3, .2), 1)
    return m.bake_ao(.6, 8)


def bare(seed=96):
    """Bare winter tree, 5.5 m: black boughs with snow along them and frost on the tips."""
    r = rng(seed); m = Mesh(); H = 5.5
    tp = nature.path((0, -.25, 0), (r.normal(0, .1), 1, r.normal(0, .1)), H * .5, r, 6, .12, .1)
    m.tube(tp, .3 * np.array([1.5, 1.1, .95, .9, .85, .8, .7]), 9, "bark", (.5, .42, .4), .5, .14, seed)
    for i in range(9):
        a = i * 2.4 + r.normal(0, .3); d = v(math.cos(a), r.uniform(.4, 1.0), math.sin(a)); s0 = tp[3 + i % 4]
        bp = nature.path(s0, d, r.uniform(1.8, 3.0), r, 5, .25, .08); m.tube(bp, .13 * np.linspace(1, .3, 6), 6, "bark", (.5, .42, .4), .5, .1, seed + i)
        rb = .13 * np.linspace(1, .3, 6); m.tube(bp + v(0, 1, 0) * (rb * .55)[:, None], rb * np.array([.2, .8, .9, .85, .8, .3]), 6, "snow", SNOW, 0, .25, seed + i)  # snow lies along the top of the bough
        sp = nature.path(bp[3], unit(d + r.normal(0, .8, 3)), 1.2, r, 3, .3, .05); m.tube(sp, .05 * np.linspace(1, .3, 4), 5, "bark", (.5, .42, .4), 0, .1, seed, caps=False)
    return m.bake_ao(.7, 10)


def bench(seed=97):
    """Stone bench 2.2 m long with a carved back rest and a dusting of snow."""
    m = Mesh()
    for s in (-1, 1): stone(m, (.3, .45, .7), (s * .85, .22, 0), HONEY, .03, .01, seed)
    stone(m, (2.2, .14, .6), (0, .5, 0), PALE, .03, .01, seed); stone(m, (2.2, .5, .12), (0, .85, -.28), HONEY, .03, .01, seed)
    snow_lump(m, (0, .6, 0), (.9, .05, .22), seed=seed)
    return m.bake_ao(.4, 6)


def lectern(seed=98):
    """Book stand: a turned stone shaft with a slanted desk and an open book."""
    m = Mesh()
    m.lathe([(.4, 0), (.3, .12), (.14, .3), (.12, .9), (.2, 1.05), (.0, 1.05)], 10, "masonry", HONEY, uscale=2)
    m.box((.9, .06, .7), (0, 1.22, 0), euler(24, 0, 0), "wood", OAK, .01); m.box((.74, .03, .52), (0, 1.27, .01), euler(24, 0, 0), "canvas", (1.5, 1.45, 1.3), 0, solid=False)
    return m.bake_ao(.4, 6)


def low_wall(seed=99):
    """Cover wall 4 m long and 1.2 m high, ashlar with a coping and snow on top."""
    m = Mesh()
    stone(m, (4.0, 1.2, .6), (0, .6, 0), HONEY, .04, .015, seed); stone(m, (4.2, .14, .8), (0, 1.27, 0), PALE, .03, 0, seed); courses(m, (4.0, .6), (0, 0), 0, 1.2, .4, seed=seed)
    snow_lump(m, (0, 1.4, 0), (1.9, .1, .32), seed=seed)
    return m.bake_ao(.5, 6)


def far_chapel(seed=101):
    """Small distant chapel 8 m long with a bell turret, for the free pillars."""
    r = rng(seed); m = Mesh(); H = 4.2
    stone(m, (4.4, H, 7.0), (0, H / 2, 0), HONEY, .05, .02, seed); courses(m, (4.4, 7.0), (0, 0), 0, H, 1.0, seed=seed)
    t = Mesh(); roof(t, 7.4, 4.6, H, 2.6, r, ROOF, .4); m.merge(t, euler(0, 90, 0), (0, 0, 0))
    stone(m, (1.5, 6.5, 1.5), (0, 3.25, -3.6), HONEY, .04, .015, seed); t = Mesh(); spire(t, 1.5, 6.5, 3.6, seed=seed); m.merge(t, np.eye(3), (0, 0, -3.6))
    lancet(m, v(0, 1.2, 3.52), 0, .7, 1.8); lancet(m, v(0, 1.2, -3.52), 180, .7, 1.8)
    snow_lump(m, (0, H + 2.7, 0), (.4, .14, 3.4), seed=seed)
    return m.bake_ao(.8, 6)


def span(seed=102):
    """Small stone-and-rope footbridge, 12 m long and 1.4 m wide, with prayer flags, for the distance."""
    r = rng(seed); m = Mesh(); L = 12.0
    for i in range(int(L / .4)):
        m.box((.36, .08, 1.4), (-L / 2 + (i + .5) * .4, -.04, 0), mat="wood", tint=np.array(OAK) * r.uniform(.8, 1.1), bevel=.01)
    for z in (-.7, .7):
        m.beam((-L / 2, .9, z), (L / 2, .9, z), .06, .06, mat="wood", tint=OAK)
        for x in (-L / 2, L / 2): m.box((.2, 1.6, .2), (x, .8, z), mat="wood", tint=DARKOAK, bevel=.01)
        for i in range(10):
            x = -L / 2 + .6 + i * (L - 1.2) / 9; m.box((.3, .38, .012), (x, .72, z), euler(0, 0, 0), "cloth", np.array(FLAGS[i % 5]), 0, solid=False)
    return m.bake_ao(.5, 6, ground=False)


def waterfall(seed=103):
    """Waterfall ribbon 24 m high, hung from the origin down +Y, front +Z: white sheets with a pale mist at the foot."""
    r = rng(seed); m = Mesh()
    for k in range(3):
        w = r.uniform(.8, 1.4); x = (k - 1) * .9
        pts = [v(x + .2 * math.sin(t * 5 + k), -t * 24, .35 * t * t + .2 * t) for t in np.linspace(0, 1, 14)]
        m.tube(pts, [w * .5, w * .55, w * .6, w * .7, w * .6, w * .6, w * .66, w * .7, w * .62, w * .7, w * .8, w * .9, w, w * 1.1], 6, "glow", np.array((1.0, 1.06, 1.12)) * (.9 + .1 * k), caps=False, oval=.35, solid=False)
    m.ball(5.0, (0, -24, .8), "leafcore", (1.2, 1.26, 1.4), 2, .3, seed, (1.0, .45, .8), ao=1.0, solid=False)
    return m


def inlay(R=24.0, seg=72):
    """Circular terrace inlay, 24 m radius, flush with the ground: concentric bands, a seasonal ring in four colours,
    a brass ring at 8 m and a twelve-point brass star."""
    m = Mesh(); radii = [0, 3.0, 5.6, 8.0, 8.2, 10.5, 13.0, 16.0, 18.5, 21.0, 22.6, R]
    t = np.linspace(0, 2 * math.pi, seg + 1); n = seg + 1
    seasons = [(.8, 1.3, .72), (1.55, 1.25, .5), (1.4, .55, .38), (.92, 1.1, 1.45)]
    for i in range(len(radii) - 1):
        r0, r1 = radii[i], radii[i + 1]
        P = np.concatenate([np.stack([r0 * np.cos(t), 0 * t + .01, r0 * np.sin(t)], 1), np.stack([r1 * np.cos(t), 0 * t + .01, r1 * np.sin(t)], 1)])
        F = [f for j in range(seg) for f in ([j, j + 1, n + j + 1], [j, n + j + 1, n + j])]
        if 16.0 <= r0 < 18.5:
            for q in range(4):
                a, b = q * seg // 4, (q + 1) * seg // 4
                Fq = [f for j in range(a, b) for f in ([j, j + 1, n + j + 1], [j, n + j + 1, n + j])]
                m.add(P, np.tile([0, 1, 0], (len(P), 1)), P[:, [0, 2]], Fq, "cobble", seasons[q])
            continue
        tint = BRASS if 8.0 <= r0 < 8.2 else ((1.5, 1.46, 1.36) if i % 2 == 0 else (1.16, 1.12, 1.06))
        m.add(P, np.tile([0, 1, 0], (len(P), 1)), P[:, [0, 2]], F, "cobble", tint)
    for i in range(96):
        a = i * math.pi / 48; r0, r1 = (3.0, 8.0) if i % 2 else (10.5, 16.0)
        m.box((.07, .03, r1 - r0), (math.sin(a) * (r0 + r1) / 2, .03, math.cos(a) * (r0 + r1) / 2), euler(0, math.degrees(a), 0), "metal", (.34, .3, .3), bevel=0, solid=False)
    for i in range(12):
        a = i * math.pi / 6; L = 21.0 if i % 3 == 0 else 14.0
        m.box((.22, .03, L), (math.sin(a) * L / 2 + 0, .05, math.cos(a) * L / 2), euler(0, math.degrees(a), 0), "brass", BRASS, bevel=0, solid=False)
    return m.bake_ao(.5, 6)


def garden_bed(seed=61):
    """Monastic herb bed: a stone trough 2.4 x 0.36 x 1.4 m with soil and seven sage bushes."""
    r = rng(seed); m = Mesh()
    m.box((2.4, .36, 1.4), (0, .18, 0), mat="rock", tint=HONEY, bevel=.03, wob=.02, seed=seed)
    m.box((2.16, .06, 1.16), (0, .35, 0), mat="wood", tint=(.46, .34, .26), bevel=0)
    for i in range(7):
        x = -.9 + .3 * i + r.normal(0, .04); m.merge(nature.shrub(seed + i, (.78, 1.05, .72)), np.eye(3), (x, .38, r.normal(0, .22)), s=.42)
    return m.bake_ao(.6, 12)


def maple(seed, H, spread, tint, tint2, card, lean, gnarl, mass):
    """Wind-bent maple: a leaning trunk with long boughs and autumn foliage."""
    return nature.tree(seed, H=H, spread=spread, tint=tint, tint2=tint2, card=card, trunk=.34, boughs=6, card_size=1.3, density=30, gnarl=gnarl, lean=lean, mass_r=mass)


ASSETS = {
    "ha_chapel_abbey": church, "ha_tower": tower, "ha_library": library, "ha_gate": gate, "ha_arcade": arcade, "ha_bulwark": bulwark, "ha_stair": stair,
    "ha_bridge_short": lambda: bridge(16.0, 31), "ha_bridge_long": lambda: bridge(34.0, 32),
    **{f"ha_statue_{k}": (lambda k=k: statue(k, 80 + k)) for k in range(4)},
    "ha_brazier": brazier, "ha_standard": standard,
    **{f"ha_outcrop_{i}": (lambda i=i: outcrop(i + 1)) for i in range(3)},
    **{f"ha_mist_{i}": (lambda i=i: mist(i + 5)) for i in range(3)},
    "ha_orrery": orrery, "ha_orrery_rings": rings, "ha_dial": dial,
    "ha_dec_fountain_0": lambda: fountain(0), "ha_dec_fountain_1": lambda: fountain(1), "ha_dec_blossom": blossom, "ha_dec_wheat": wheat,
    "ha_dec_canopy": canopy, "ha_dec_press": press, "ha_dec_bare": bare, "ha_dec_bench": bench, "ha_dec_lectern": lectern, "ha_dec_wall": low_wall,
    "ha_dec_chapel": far_chapel, "ha_dec_span": span, "ha_dec_fall": waterfall, "ha_arena_inlay": inlay, "ha_garden_bed": garden_bed,
    "ha_maple_0": lambda: maple(71, 6.4, 3.2, nature.SCARLET, nature.GOLD, "leaf_maple", .32, .34, 1.2),
    "ha_maple_1": lambda: maple(72, 5.6, 2.9, nature.ORANGE, nature.RED, "leaf_oval", .4, .36, 1.05),
    "ha_maple_2": lambda: maple(73, 8.6, 4.4, nature.SCARLET, nature.RED, "leaf_maple", .22, .3, 1.45),
}
