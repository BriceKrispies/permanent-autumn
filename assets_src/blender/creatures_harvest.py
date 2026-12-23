"""Harvest enemies and bosses for Permanent Autumn. Origin on the ground under the creature, facing +Z, its right side at -X.

Flyers hover over the simulation's `pos`, which is their feet, so their origin is that hover point and the body rises
from it. Sizes follow the simulation: `height` is the standing height, the body is about 2 x `radius` wide.

Clips: `idle` and `move` loop; `attack_N` lasts 3 with wind-up in [0,1], strike in [1,2] and recovery in [2,3];
`stagger`, `rise` and `death` last 1; bosses also have `transform` (1). Rotations are degrees, applied X, Y, Z:
positive X leans a part forward (its top toward +Z), negative X leans it back, and it swings a hanging limb forward.
"""
from kit import *
from creatures import seq, mix, limb, straw_tuft, cloth_strip
import nature

OAK, STRAW, IRON, BRASS = (.80, .60, .44), (1.6, 1.2, .56), (.62, .56, .56), (1.45, 1.0, .42)
SACK, COAT, RED, GOLD, EYE = (1.0, .82, .60), (.92, .64, .44), (1.12, .24, .20), (1.3, 1.0, .40), (1.0, .80, .10)
APPLE, LEAF, BLACK, LIME = (1.12, .17, .15), (.86, .84, .34), (.30, .30, .36), (1.30, 1.22, .86)
T1, T2 = 1 / 3, 2 / 3


def pose(**k):
    return k


def clipseq(base, *steps):
    """Each (time, pose) step is laid over `base`, so a bone that is not posed keeps its stance."""
    return seq(*[(t, mix(base, p)) for t, p in steps])


def move_cycle(g, name, length, pose_of):
    """One gait cycle. `pose_of(side, mid)` gives the pose with the side's leg forward (+1 right, -1 left)."""
    g.clip(name, length, seq((0, pose_of(1, False)), (.25, pose_of(1, True)), (.5, pose_of(-1, False)), (.75, pose_of(-1, True)), (1, pose_of(1, False))), True)


def attack(g, i, base, wind, strike, recover, extra=()):
    """Three units: wind-up (a large, readable pose), the strike, then recovery back to `base`."""
    steps = [(0, base), (T1 * .7, wind), (T1, wind), (.5, strike)] + list(extra) + [(T2, recover), (1, base)]
    g.clip(f"attack_{i}", 3, clipseq(base, *steps))


def reactions(g, base, stagger, fall, fall_end, get_up):
    """`stagger` is a one-unit flinch, `death` ends on `fall_end` and stays there, `rise` stands back up."""
    g.clip("stagger", 1, clipseq(base, (0, {}), (.25, stagger), (1, {})))
    g.clip("rise", 1, clipseq(base, (0, get_up), (1, {})))
    g.clip("death", 1, clipseq(base, (0, {}), (.3, fall), (1, fall_end)))


def ring_at(y, R, n=18, dz=0.0):
    """Points of a horizontal ring of radius R at height y, for binding wraps round a body."""
    return [(math.sin(a) * R, y, math.cos(a) * R + dz) for a in np.linspace(0, 2 * math.pi, n + 1)]


ROPE, DARK, BRONZE, HUSK = (.50, .34, .22), (.20, .17, .20), (1.2, .9, .5), (1.55, 1.30, .70)


def look(n):
    """Rotation whose Z axis is `n`, for flat parts lying on a surface."""
    return frame(n)[:, [0, 2, 1]] * np.array([1., -1., 1.])


def on(f, p, out=0.0):
    """Points snapped onto the skin of field `f`, then pushed `out` along the normal. Always (n, 3)."""
    p = f.snap(np.atleast_2d(np.asarray(p, float))); return p + f.grad(p) * out


def near(f, P, carves, d):
    """(n, 1) mask of the points within `d` of any carved shape."""
    return (np.min([f.one(P, (None, *q)) for q in carves], 0) < d)[:, None]


def hring(y, rx, rz, n=20, cx=0.0, cz=0.0):
    """A horizontal ellipse of points, closed."""
    return [(cx + math.sin(a) * rx, y, cz + math.cos(a) * rz) for a in np.linspace(0, 2 * math.pi, n + 1)]


def wrap(m, f, bone, pts, r, mat, tint, out=.01, seed=0, lump=.12, sides=6):
    """A band laid on the skin of `f` through `pts`."""
    m.tube(on(f, pts, out), r, sides, mat, tint, 0, lump, seed, bone=bone, caps=False)


def eye(m, f, bone, p, r, tint=(1.0, .80, .10), mat="glow", flat=.5, roll=0.0, sink=.25):
    """A glowing eye pressed into the socket of `f` at `p`, lying flat on the skin."""
    q = on(f, p)[0]; n = f.grad(q[None])[0]
    m.ball(r, q - n * r * sink, mat, tint, 2, squash=(1.25, .75, flat), rot=look(n) @ euler(0, 0, roll), bone=bone, solid=False)


def stitches(m, f, bone, a, b, n, L=.05, r=.004, tint=(.16, .11, .08), mat="cloth", out=.002):
    """Cross stitches along the skin line a -> b."""
    a, b = np.array(a, float), np.array(b, float); d = unit(b - a)
    for p in on(f, [a + (b - a) * t for t in np.linspace(0, 1, n)]):
        nn = f.grad(p[None])[0]; x = unit(np.cross(d, nn)); m.tube([p + x * L / 2 + nn * out, p - x * L / 2 + nn * out], r, 4, mat, tint, bone=bone, caps=False, solid=False)


def seam(m, f, bone, pts, r=.005, tint=(.16, .11, .08), mat="cloth", out=.002):
    """A thread laid along the skin through `pts`."""
    m.tube(on(f, pts, out), r, 4, mat, tint, bone=bone, caps=False, solid=False)


def patch(m, f, bone, p, size, tint, roll=0.0, mat="cloth", out=.004):
    """A flat sewn patch on the skin."""
    q = on(f, p)[0]; n = f.grad(q[None])[0]; m.box((size[0], size[1], .01), q + n * out, look(n) @ euler(0, 0, roll), mat, tint, .003, bone=bone, solid=False)


def feather(m, a, d, L, w, tint, bone, droop=.12, seed=0, mat="finecloth"):
    """One flat blade feather from `a` along `d`, width `w`, drooping a little at the tip."""
    a = np.asarray(a, float); d = unit(d)
    m.tube([a + d * L * t - v(0, droop * L * t * t, 0) for t in (0, .3, .62, .88, 1.0)], w * np.array([.3, .85, 1.0, .75, .12]), 6, mat, tint, 0, 0, seed, oval=.12, bone=bone)


def plait(m, a, b, R, r, bone, tint, strands=3, turns=2.2, mat="pumpkin", k=15, seed=0):
    """A braid of `strands` thick ropes twisting round the axis a -> b."""
    a, b = np.asarray(a, float), np.asarray(b, float); F = frame(b - a)
    for j in range(strands):
        P = []
        for t in np.linspace(0, 1, k):
            ph = 2 * math.pi * (turns * t + j / strands); P.append(a + (b - a) * t + (F[:, 0] * math.cos(ph) + F[:, 2] * math.sin(ph)) * R * (.55 + .45 * math.sin(math.pi * t) ** .5))
        m.tube(P, r * (.8 + .35 * np.sin(np.linspace(0, math.pi, k))), 7, mat, np.asarray(tint) * (1 + .07 * (j - 1)), 0, .06, seed + j, bone=bone)


def bale(m, c, size, rot, bone, tint, ropes=2, seed=0, rope=ROPE):
    """A rectangular straw bale: lumpy bevelled block with rope loops round its short section."""
    c = np.asarray(c, float); rot = np.asarray(rot, float); sx, sy, sz = size; m.box(size, c, rot, "straw", tint, .05, .018, seed, 2, bone=bone)
    t = np.linspace(0, 2 * math.pi, 21); cs, sn = np.cos(t), np.sin(t)
    for xo in np.linspace(-sx * .26, sx * .26, ropes) if ropes > 1 else [0.0]:
        P = np.stack([np.full(21, xo), sy / 2 * 1.04 * np.sign(cs) * np.abs(cs) ** .35, sz / 2 * 1.04 * np.sign(sn) * np.abs(sn) ** .35], 1) @ rot.T + c
        m.tube(P, .017, 5, "leather", rope, 0, .15, seed, bone=bone, caps=False)


def round_bale(m, c, R, half, rot, bone, tint, seed=0):
    """A round straw bale on its side (axis along local Y), wound with twine."""
    rot = np.asarray(rot, float); c = np.asarray(c, float)
    m.lathe([(0, -half), (R * .94, -half), (R, -half * .86), (R, half * .86), (R * .94, half), (0, half)], 14, "straw", tint, c, rot, lump=lambda a, i: 1 + .04 * np.sin(5 * a + seed + i), uscale=4, bone=bone)
    for y in (-half * .55, 0, half * .55):
        P = np.array([(math.sin(a) * R * 1.02, y, math.cos(a) * R * 1.02) for a in np.linspace(0, 2 * math.pi, 15)]) @ rot.T + c
        m.tube(P, .014, 4, "leather", ROPE, 0, .15, seed, bone=bone, caps=False)


def legs2(s, mid, a, k, R="legR", L="legL", sR="shinR", sL="shinL"):
    """Biped legs at one gait key: right leg forward at s = +1. At mid the legs pass and the swinging one folds."""
    if mid: return {R: (0, 0, 0), L: (0, 0, 0), sL if s > 0 else sR: (k, 0, 0)}
    return {R: (-a * s, 0, 0), L: (a * s, 0, 0), sR: (0, 0, 0), sL: (0, 0, 0)}


def dip(L, a, mid):
    """How far the hips must drop so planted feet stay on the ground when the legs of length L open by `a` degrees."""
    return 0.0 if mid else L * (1 - math.cos(math.radians(a)))



def pitchfork():
    """A haunted fork held upright by a body of burlap, straw and rags lashed to its shaft; its head is the tines."""
    r = rng(21); m, g = Mesh(), Rig(); B = g.bone; SZ = .13
    B("root", (0, 0, 0)); body = B("body", (0, .62, 0), "root"); head = B("head", (0, 1.44, SZ), "body")
    armR = B("armR", (-.15, 1.20, -.05), "body"); armL = B("armL", (.15, 1.20, -.05), "body")
    B("legR", (-.08, .66, -.03), "body"); B("shinR", (-.11, .40, -.02), "legR"); B("legL", (.08, .66, -.03), "body"); B("shinL", (.11, .40, -.02), "legL")
    s0 = B("scarf0", (.08, 1.30, -.08), "body"); s1 = B("scarf1", (.14, 1.18, -.26), "scarf0")
    CL, RAG, ROPEC = np.array((.60, .46, .34)), (.80, .30, .24), ROPE
    core = [("body", (0, .68, -.03), (0, .82, -.03), .14, .16, (1, 1, .9)), ("body", (0, .82, -.03), (0, 1.02, -.04), .16, .17, (1, 1, .88)), ("body", (0, 1.02, -.05), (0, 1.22, -.06), .17, .14, (1, 1, .85)),
            ("body", (-.15, 1.20, -.06), (.15, 1.20, -.06), .07, .07), ("body", (0, 1.14, -.17), (0, 1.0, -.17), .10, .09),
            ("armR", (-.15, 1.20, -.05), (-.19, 1.08, .04), .062, .052), ("armR", (-.19, 1.08, .04), (-.05, 1.12, .145), .052, .042),
            ("armL", (.15, 1.20, -.05), (.20, 1.02, .03), .062, .054), ("armL", (.20, 1.02, .03), (.05, .96, .145), .054, .042)]
    legs = mirrored([("legL", (.07, .70, -.03), (.105, .42, -.02), .078, .060), ("shinL", (.105, .42, -.02), (.13, .13, 0), .058, .042), ("shinL", (.13, .09, 0), (.13, .06, .08), .05, .042)])
    hole = ((.10, .88, .09), (.11, .85, .13), .04, .045)
    f = Field(core + legs, .035, [hole], .004, 18, 3)
    flesh(m, g, f, .022, "cloth", CL, 1.4, .04, lambda P, N: (1 - .35 * np.clip(-N[:, 1:2], 0, 1)) * np.where(P[:, 1:2] < .5, .78, 1.0) * np.where(near(f, P, [hole], .02), .35, 1.0))
    m.ball(.032, (.10, .86, .03), "ember", (1.0, .52, .08), 2, squash=(1, 1.1, .9), bone=body, solid=False)
    # Torn belly with straw spilling out, a patched chest, stitches, a rope belt and straw bunched at the hem and wrists.
    straw_tuft(m, on(f, (.10, .87, .12))[0], (.2, -.5, 1), .20, 6, r, body, .5, .06)
    patch(m, f, body, (-.10, 1.05, .12), (.08, .09), (.78, .55, .30), 12); patch(m, f, body, (.09, 1.17, .10), (.07, .06), (.45, .46, .56), -20); stitches(m, f, body, (-.14, 1.0, .10), (-.14, 1.1, .10), 5)
    patch(m, f, body, (.12, .70, .11), (.07, .08), (.60, .30, .24), 8)
    wrap(m, f, body, hring(.84, .19, .18, 22, 0, -.03), .016, "leather", ROPEC, .012, 5)
    fur(m, g, f, [((0, 1.26, -.06), .14), ((-.17, 1.2, -.05), .07), ((.17, 1.2, -.05), .07), ((0, .66, -.03), .15), ((-.12, .30, 0), .07), ((.12, .30, 0), .07), ((-.2, 1.0, .03), .06), ((.2, .98, .03), .06)], lambda P: np.tile([0, -1, -.15], (len(P), 1)), 150, .13, .055, STRAW, r, lift=.5, soft=.04)
    # Ragged coat, scarf and its tails.
    cloth_strip(m, [(0, 1.26, -.18), (0, 1.06, -.205), (0, .86, -.20), (0, .68, -.215), (0, .52, -.20)], .26, .34, RAG, [body] * 5, r, (1, 0, 0), folds=.03)
    for s in (-1, 1): cloth_strip(m, [(s * .17, 1.16, -.04), (s * .205, 1.0, -.03), (s * .215, .82, -.02), (s * .19, .64, 0), (s * .17, .50, 0)], .12, .17, np.array(RAG) * (.9 if s < 0 else 1.1), [body] * 5, r, (0, 0, 1), folds=.025)
    m.tube(hring(1.31, .15, .14, 18, 0, -.05), .036, 7, "cloth", (1.1, .28, .22), 0, .14, 4, bone=body, caps=False)
    cloth_strip(m, [(.09, 1.30, -.08), (.15, 1.24, -.18), (.2, 1.14, -.30), (.25, 1.0, -.40)], .10, .16, (1.1, .28, .22), [s0, s0, s1, s1], r, (0, 1, .3), folds=.02)
    cloth_strip(m, [(.05, 1.29, -.09), (.10, 1.2, -.2), (.13, 1.08, -.31)], .07, .11, (.9, .24, .2), [s0, s1, s1], r, (0, 1, .4), folds=.02)
    # The shaft: ash, lashed to the body with rope, shod with an iron ferrule.
    m.tube([(.005 * math.sin(y * 7), y, SZ) for y in np.linspace(.04, 1.50, 10)], .029, 8, "finebark", (.98, .66, .46), 0, .10, 3, bone=body)
    for y in (.80, .88, 1.32): m.tube(hring(y, .046, .046, 10, 0, SZ), .011, 5, "leather", ROPEC, 0, .1, int(y * 10), bone=body, caps=False)
    m.lathe([(.034, 0), (.034, .09), (.026, .12), (.001, .13)], 10, "metal", (.5, .48, .5), (0, .035, SZ), bone=body)
    straw_tuft(m, (0, 1.38, SZ - .03), (0, 1, .1), .22, 9, r, body, .9, .07)
    # Hands: straw fists, fingers curled round the shaft.
    for (hx, hy, b) in ((-.05, 1.115, armR), (.05, .96, armL)):
        m.ball(.042, (hx, hy, .145), "straw", np.array(STRAW) * .85, 2, .01, 5, bone=b)
        for dy in (-.028, 0, .028): m.tube([(hx * .9, hy + dy, .15), (hx * .5, hy + dy, SZ + .048), (0, hy + dy, SZ + .047), (-hx * .55, hy + dy, SZ + .03)], [.013, .012, .011, .006], 5, "straw", STRAW, bone=b)
    # Head of the fork: an iron socket with a dark face plate and two burning eyes, a crossbar and four tines.
    m.lathe([(.032, 0), (.046, .03), (.056, .09), (.052, .14), (.032, .17)], 12, "metal", (.62, .58, .6), (0, 1.42, SZ), bone=head)
    m.ball(.05, (0, 1.495, SZ + .03), "metal", (.20, .18, .22), 2, squash=(1.25, 1, .62), bone=head)
    for s in (-1, 1):
        m.ball(.014, (s * .026, 1.50, SZ + .066), "glow", EYE, 2, squash=(1.3, .8, .6), rot=euler(0, 0, s * 18), bone=head, solid=False)
        m.tube([(s * .05, 1.54, SZ + .056), (s * .016, 1.522, SZ + .07)], .007, 5, "metal", (.34, .3, .34), bone=head)
    m.tube([(x, 1.575 + .025 * (1 - (x / .11) ** 2), SZ) for x in np.linspace(-.11, .11, 7)], .02, 6, "metal", (.62, .58, .6), bone=head)
    for x0, ty, bz, bx in ((-.09, 1.76, 0, -.03), (-.03, 1.92, 0, -.004), (.03, 1.90, .01, .004), (.09, 1.86, .06, .035)):
        ys = [1.57, 1.57 + .35 * (ty - 1.57), 1.57 + .7 * (ty - 1.57), ty]; m.tube([(x0 + bx * t, y, SZ + bz * t * t) for y, t in zip(ys, (0, .3, .7, 1))], [.018, .015, .012, .010 if x0 < -.05 else .003], 6, "metal", np.array([[.5, .46, .46], [.62, .58, .58], [.8, .78, .8], [.95, .93, .97]]), bone=head)
    # Boots: straw cuffs and iron toe caps.
    for s, b in ((-1, g["shinR"]), (1, g["shinL"])):
        m.tube(hring(.20, .062, .062, 10, s * .125, 0), .014, 5, "straw", STRAW, 0, .1, 2, bone=b, caps=False); straw_tuft(m, (s * .125, .20, 0), (0, -1, .2), .12, 5, r, b, .5, .05)
        m.box((.085, .035, .07), (s * .13, .04, .09), mat="metal", tint=(.7, .66, .7), bevel=.01, bone=b)
    stand = pose(head=(-2, 0, 0), armR=(0, 0, 0), armL=(0, 0, 0), scarf0=(0, 0, 0))
    sc1 = pose(scarf0=(0, 10, 8), scarf1=(0, -12, 6)); sc2 = pose(scarf0=(0, -8, -6), scarf1=(0, 14, -8))
    g.clip("idle", 2.0, clipseq(stand, (0, sc1), (.5, mix(sc2, pose(body=(0, 3, 0), head=(4, 8, 0)))), (1, sc1)), True)

    def step(s, mid):
        return mix(stand, legs2(s, mid, 26, 30), pose(body=((3, 0, 2 * s), (0, -dip(.66, 26, mid), 0)), head=(-2, -4 * s, 0), armR=(6 * s, 0, 0), armL=(-6 * s, 0, 0)), sc1 if s > 0 else sc2)
    move_cycle(g, "move", 1.4 / 6.2, step)
    wind = pose(body=((-22, 0, 0), (0, 0, -.06)), head=(-8, 0, 0), legR=(10, 0, 0), legL=(-10, 0, 0), shinR=(20, 0, 0), armR=(-10, 0, 0), armL=(-10, 0, 0), scarf0=(30, 0, 0), scarf1=(30, 0, 0))
    strike = pose(body=((30, 0, 0), (0, -.1, .12)), head=(10, 0, 0), legR=(-38, 0, 0), legL=(34, 0, 0), shinL=(-10, 0, 0), armR=(-16, 0, 0), armL=(-16, 0, 0), scarf0=(-30, 0, 0), scarf1=(-40, 0, 0))
    attack(g, 0, stand, wind, strike, pose(body=(6, 0, 0), legR=(-6, 0, 0), legL=(4, 0, 0)))
    fall = pose(body=((-40, 0, 14), (0, -.1, 0)), head=(-20, 0, 20), armR=(10, 0, -30), armL=(-20, 0, 30)); down = pose(body=((-82, 0, 20), (0, -.55, 0)), head=(-30, 0, 40), armR=(-10, 0, -50), armL=(-40, 0, 40), legR=(-30, 0, 0), legL=(30, 0, 0))
    reactions(g, stand, pose(body=(-18, 0, 10), head=(-14, 8, -12), armR=(20, 0, -20), armL=(20, 0, 20)), fall, down, down)
    m.bake_ao(.5, 14, .9)
    return m, g


def apple_spirit():
    """A carved, bitten apple with a grin, twig arms and a skirt of leaves."""
    r = rng(31); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .62, 0), "root"); head = B("head", (0, 1.0, 0), "body")
    armR = B("armR", (-.30, .76, 0), "body"); foreR = B("foreR", (-.44, .58, .04), "armR"); armL = B("armL", (.30, .76, 0), "body"); foreL = B("foreL", (.44, .58, .04), "armL")
    core = [("body", (0, .60, 0), (0, .66, 0), .34, .33, (1, .92, 1)), ("body", (-.13, .76, .02), (.13, .76, .02), .24, .24, (1, .9, 1)), ("body", (0, .38, 0), (0, .34, 0), .22, .2, (1, .8, 1)), ("body", (0, .50, .2), (0, .55, .22), .14, .14)]
    bite = [((.27, .72, .14), (.27, .72, .14), .10, .10), ((.33, .62, .2), (.33, .62, .2), .07, .07), ((.25, .82, .2), (.25, .82, .2), .07, .07), ((.31, .74, .22), (.31, .74, .22), .06, .06)]
    mouth = [((x, .50 + .08 * (x / .14) ** 2, .33 - .05 * (x / .14) ** 2), (x, .50 + .08 * (x / .14) ** 2, .33 - .05 * (x / .14) ** 2), .024, .024) for x in np.linspace(-.14, .14, 7)]
    sock = [((s * .115, .73, .33), (s * .115, .73, .33), .055, .055) for s in (-1, 1)]
    f = Field(core, .04, bite + mouth + sock + [((0, 1.0, 0), (0, 1.0, 0), .10, .10)], .003, 14, 4)

    def paint(P, N):
        a = np.arctan2(P[:, 0:1], P[:, 2:3]); c = np.array([1., 1, 1]) + np.clip((P[:, 1:2] - .80) / .12, 0, 1) * np.array([-.08, 2.6, .4]) - np.clip((.44 - P[:, 1:2]) / .14, 0, 1) * np.array([.2, .1, .1])
        c = c * (1 - .16 * np.abs(np.sin(a * 6.0 + P[:, 1:2] * 3)))
        return np.where(near(f, P, bite, .02), np.array([1.2, 7.4, 5.2]), np.where(near(f, P, mouth + sock, .02), np.array([.25, .5, .5]), c))
    flesh(m, g, f, .028, "fruit", APPLE, 1.6, .04, paint)
    for s in (-1, 1):
        eye(m, f, head, (s * .115, .73, .30), .036, EYE, "glow", .5, s * 14)
        m.tube([(s * .17, .80, .31), (s * .13, .835, .335), (s * .06, .83, .35)], [.012, .016, .008], 5, "finebark", (.22, .13, .08), bone=head)
    for x in (-.07, 0, .07): m.box((.026, .034, .018), on(f, (x, .52 - .02 * abs(x) / .07, .34))[0], rot=euler(0, 0, 0), mat="plaster", tint=(1.5, 1.4, 1.1), bevel=.004, bone=head, solid=False)
    m.ball(.07, on(f, (-.2, .8, .26))[0], "bark", (.5, .32, .14), 2, squash=(1, 1, .45), rot=look(f.grad(on(f, (-.2, .8, .26))[0][None])[0]), bone=body)
    m.tube([(.31, .66, .2), (.35, .72, .26), (.39, .70, .33), (.42, .77, .36)], [.017, .016, .014, .011], 6, "skin", (1.4, .85, .8), 0, .1, 2, bone=body)
    # Stalk and crown of leaves.
    m.tube([(0, .93, 0), (.015, 1.03, 0), (.05, 1.14, 0), (.10, 1.18, 0)], [.028, .022, .017, .014], 6, "finebark", OAK, 0, .12, 3, bone=head)
    for i in range(6):
        a = i / 6 * 2 * math.pi + .3; right = np.array([math.cos(a), 0, -math.sin(a)]) * .2; up = np.array([math.sin(a) * .6, .26, math.cos(a) * .6])
        m.card(v(0, 1.0, 0) + right * .3, right, up, "leaf_oval" if i % 3 else "leaf_maple", (LEAF[0], LEAF[1] * (.8 + .1 * (i % 2)), LEAF[2]) if i % 3 else nature.ORANGE, .95, normal=unit(v(0, .6, 0) + np.cross(right, up)), bend=.04, seg=2, bone=head)
    # Twig arms with split twig fingers.
    for s, a, fo in ((-1, armR, foreR), (1, armL, foreL)):
        limb(m, (s * .30, .76, 0), (s * .44, .58, .04), .028, .024, a, r, tint=OAK, knots=2); limb(m, (s * .44, .58, .04), (s * .50, .42, .12), .024, .02, fo, r, tint=OAK, knots=1)
        for k in (-1, 0, 1): m.tube([(s * .50, .42, .12), (s * (.51 + .015 * k), .37, .14 + .03 * k), (s * (.52 + .03 * k), .33, .16 + .05 * k)], [.012, .008, .002], 5, "finebark", OAK, bone=fo)
        m.card(v(s * .50, .43, .12), v(s * .12, 0, 0), v(0, -.12, .04), "leaf_maple", nature.GOLD, .95, normal=v(0, .3, 1), seg=1, bone=fo)
    # A skirt of fallen leaves, fading into the ground.
    for ring, (n, rad, ln, sh) in enumerate(((8, .27, .46, 1.0), (10, .40, .40, .75))):
        for i in range(n):
            a = i / n * 2 * math.pi + ring * .3 + r.normal(0, .1); d = v(math.sin(a), 0, math.cos(a)); right = np.cross(d, v(0, 1, 0)) * .18
            m.card(v(0, .46, 0) + d * rad, right, v(0, -ln, 0) + d * .12, "leaf_oval" if i % 2 else "leaf_maple", np.array((nature.RED, nature.ORANGE, nature.GOLD, nature.SCARLET)[(i + ring) % 4]) * sh, .75, normal=unit(d + v(0, .5, 0)), bend=.05, seg=2, bone=body)
    stand = pose(armR=(-16, 0, -10), foreR=(-24, 0, 0), armL=(-16, 0, 10), foreL=(-24, 0, 0))
    g.clip("idle", 2.2, clipseq(stand, (0, {}), (.5, pose(body=(0, 4, 0), head=(4, 0, 0), armL=(-10, 0, 26))), (1, {})), True)
    move_cycle(g, "move", 1.4 / 4.8, lambda s, mid: mix(stand, pose(body=(4 + 3 * (1 if mid else 0), 6 * s, 0), head=(-3, -6 * s, 0))))
    wind = pose(body=(-14, 0, 0), armR=(70, 0, -10), foreR=(-30, 0, 0), armL=(-20, 0, 12)); strike = pose(body=(10, 0, 0), armR=(-150, 0, -20), foreR=(-20, 0, 0), armL=(-30, 0, 10))
    attack(g, 0, stand, wind, strike, pose(body=(4, 0, 0), armR=(-60, 0, -14), foreR=(-10, 0, 0)))
    attack(g, 1, stand, pose(body=(-12, 0, 0), armR=(-160, 0, -10), foreR=(-10, 0, 0), armL=(-160, 0, 10), foreL=(-10, 0, 0)), pose(body=(30, 0, 0), armR=(-80, 0, -30), foreR=(-40, 0, 0), armL=(-80, 0, 30), foreL=(-40, 0, 0)), pose(body=(8, 0, 0), armR=(-50, 0, -20), armL=(-50, 0, 20)))
    attack(g, 2, stand, pose(body=(-6, 0, 0), armR=(20, 0, -40), armL=(20, 0, 40)), pose(body=(-10, 0, 0), armR=(-10, 0, -100), armL=(-10, 0, 100), foreR=(-10, 0, 0), foreL=(-10, 0, 0)), pose(armR=(0, 0, -60), armL=(0, 0, 60)))
    down = pose(body=((-74, 0, 12), (0, -.12, 0)), head=(-30, 0, 30), armR=(-10, 0, -80), armL=(-20, 0, 80))
    reactions(g, stand, pose(body=(-16, 0, 6), head=(-14, 10, -10), armR=(20, 0, -50), armL=(20, 0, 50)), pose(body=(-30, 0, 10), head=(-18, 0, 16), armR=(10, 0, -60), armL=(-10, 0, 60)), down, down)
    m.bake_ao(.5, 14, .85)
    return m, g


def hay_golem():
    """Hulking stacked bales roped together, thatch drooping off the shoulders, a small sunken face and arms of unequal build."""
    r = rng(41); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); hips = B("hips", (0, 1.05, 0), "root"); chest = B("chest", (0, 1.95, 0), "hips"); B("neck", (0, 2.35, 0), "chest"); head = B("head", (0, 2.5, 0), "neck")
    armR = B("armR", (-.78, 2.25, 0), "chest"); foreR = B("foreR", (-.98, 1.62, 0), "armR"); armL = B("armL", (.78, 2.25, 0), "chest"); foreL = B("foreL", (.98, 1.62, 0), "armL")
    B("legR", (-.42, 1.08, 0), "hips"); shinR = B("shinR", (-.42, .5, 0), "legR"); B("legL", (.42, 1.08, 0), "hips"); shinL = B("shinL", (.42, .5, 0), "legL")
    BALE, OLD, MID = (1.55, 1.2, .58), (1.15, .88, .44), (1.05, .80, .42)
    recess = ((0, 2.61, .38), (0, 2.61, .38), .12, .12, (1.25, .7, 1))
    blobs = [("armR", (-.88, 2.28, 0), (-1.0, 1.72, .05), .22, .20), ("foreR", (-1.0, 1.72, .05), (-1.1, 1.18, .10), .20, .21), ("foreR", (-1.12, 1.06, .14), (-1.14, .96, .16), .25, .25, (1, .9, 1)),
             ("armL", (.88, 2.28, 0), (.96, 1.82, .04), .17, .15), ("foreL", (.96, 1.82, .04), (1.0, 1.42, .08), .15, .15), ("foreL", (1.0, 1.30, .10), (1.0, 1.24, .10), .17, .17),
             ("neck", (0, 2.36, 0), (0, 2.5, .05), .26, .22), ("head", (0, 2.60, .12), (0, 2.63, .12), .25, .23, (1, 1, .95)), ("head", (-.17, 2.72, .28), (.17, 2.72, .28), .065, .065), ("head", (-.19, 2.54, .22), (-.19, 2.54, .22), .08, .08), ("head", (.19, 2.54, .22), (.19, 2.54, .22), .08, .08)]
    blobs += mirrored([("legL", (.45, 1.15, 0), (.46, .72, .02), .26, .2), ("shinL", (.46, .72, .02), (.46, .30, .03), .2, .17)])
    f = Field(blobs, .05, [recess], .008, 12, 5)
    flesh(m, g, f, .052, "straw", MID, 1.4, .06, lambda P, N: (1 - .4 * np.clip(-N[:, 1:2], 0, 1)) * (1 - .45 * near(f, P, [recess], .05)))
    # The torso: a dark straw core wrapped in three bales of different age, each tied with rope.
    m.lathe([(.18, 1.0), (.42, 1.2), (.48, 1.6), (.5, 1.95), (.44, 2.3), (.3, 2.5)], 14, "straw", (.62, .45, .26), lump=lambda a, i: 1 + .06 * np.sin(3 * a + i), bone=chest)
    bale(m, (0, 1.30, 0), (1.1, .56, .8), euler(0, 4, 0), hips, BALE, 2, 1)
    bale(m, (0, 1.88, .02), (1.5, .66, .96), euler(0, -5, 2), chest, (1.5, 1.14, .56), 2, 2)
    bale(m, (-.12, 2.44, -.22), (1.0, .5, .6), euler(4, 8, -6), chest, OLD, 2, 3)
    for s, b in ((-1, armR), (1, armL)): round_bale(m, (s * .86, 2.30, 0), .36 if s < 0 else .31, .26, euler(12 * s, 0, 90), b, BALE if s < 0 else OLD, 4 + s)
    m.tube([(-.62, 2.20, .53), (-.3, 2.0, .57), (0, 1.86, .56), (.3, 1.72, .56), (.62, 1.55, .52)], .032, 6, "leather", ROPE, 0, .12, 3, bone=chest); m.ball(.06, (.0, 1.86, .57), "leather", ROPE, 2, .01, 1, bone=chest)
    m.tube([(.30 + .09 * math.cos(a), 2.06 + .09 * math.sin(a), .50) for a in np.linspace(.5, 5.8, 10)], .014, 5, "metal", (.55, .5, .52), bone=chest)
    # Thatch hanging from the shoulders, the hump and the crown of the head.
    for s, b in ((-1, armR), (1, armL)): straw_tuft(m, (s * .88, 2.60, 0), (s * .45, -.9, .1), .55, 10, r, b, .5, .12, tint=BALE)
    straw_tuft(m, (-.15, 2.66, -.3), (0, -.5, -1), .6, 9, r, chest, .5, .12, tint=BALE); straw_tuft(m, (.3, 2.5, -.3), (.3, -.7, -1), .5, 7, r, chest, .5, .12, tint=OLD)
    fur(m, g, f, [((0, 2.80, .1), .2), ((-.2, 2.7, .08), .1), ((.2, 2.7, .08), .1)], lambda P: np.tile([0, 1, -.5], (len(P), 1)), 60, .26, .09, BALE, r, lift=.7, soft=.05)
    straw_tuft(m, (0, 2.48, .30), (0, -1, .3), .26, 6, r, head, .5, .09, tint=BALE)
    # The face: two embers deep in a recess under a hay brow, a dark gash of a mouth.
    for s in (-1, 1): m.ball(.036, (s * .075, 2.64, .275), "ember", (1.0, .52, .08), 2, squash=(1.3, .7, .6), rot=euler(0, 0, s * 18), bone=head, solid=False)
    m.tube([(-.09, 2.50, .325), (-.03, 2.48, .335), (.04, 2.485, .335), (.09, 2.50, .325)], .012, 5, "finebark", (.16, .1, .06), bone=head, solid=False)
    # Rope bindings at elbow, wrist, knee and ankle; a stuck-in sickle blade and a few autumn leaves.
    for y, x0, b in ((1.72, -1.0, foreR), (1.20, -1.10, foreR), (1.80, .96, foreL), (1.36, 1.0, foreL)): m.tube(hring(y, .22 if x0 < 0 else .17, .22 if x0 < 0 else .17, 12, x0, .06), .03, 5, "leather", ROPE, 0, .12, int(y * 9), bone=b, caps=False)
    for s, a, b in ((-1, .26, shinR), (1, .26, shinL)): m.tube(hring(.72, a, a, 12, s * .46, .02), .03, 5, "leather", ROPE, 0, .1, 3, bone=g["legR" if s < 0 else "legL"], caps=False); m.tube(hring(.26, .18, .18, 12, s * .46, .04), .03, 5, "leather", ROPE, 0, .1, 4, bone=b, caps=False)
    m.box((.06, .5, .02), (.62, 2.0, .46), euler(0, 0, 25), "metal", (.6, .5, .45), .004, bone=chest); m.tube([(.62 - .06, 2.26, .46), (.62 + .02, 2.38, .46), (.62 + .12, 2.42, .46)], [.02, .016, .004], 5, "metal", (.7, .66, .66), bone=chest)
    for x, y, a, c in ((-.5, 1.95, .4, nature.SCARLET), (.4, 1.75, -.6, nature.ORANGE), (.1, 2.2, 1.0, nature.GOLD), (-.3, 1.35, -.3, nature.RED), (.45, 1.3, .8, nature.SCARLET)):
        m.card(v(x, y, .5), v(math.cos(a), math.sin(a), 0) * .17, v(-math.sin(a), math.cos(a), 0) * .17, "leaf_maple", c, .95, normal=v(0, .2, 1), base=False, bone=chest if y > 1.5 else hips)
    for s, b in ((-1, shinR), (1, shinL)):
        x = s * .46; m.box((.34, .15, .5), (x, .075, .12), euler(0, -s * 6, 0), "wood", OAK, .03, bone=b); m.box((.36, .04, .12), (x, .12, .28), mat="metal", tint=IRON, bevel=.01, bone=b)
        for k in range(3): m.ball(.018, (x - .08 + .08 * k, .17, .1), "metal", (.7, .66, .66), 1, bone=b)
    stand = pose(armR=(-14, 0, -10), foreR=(-20, 0, 0), armL=(-8, 0, 16), foreL=(-30, 0, 0), head=(4, 0, 0))
    g.clip("idle", 2.6, clipseq(stand, (0, {}), (.5, pose(chest=(2, 3, 0), head=(-4, -5, 0), armL=(-10, 0, 24))), (1, {})), True)

    def stride(s, mid):
        return mix(stand, legs2(s, mid, 28, 40), pose(hips=((4 * s, 8 * s, 0), (0, -dip(1.08, 28, mid), 0)), chest=(4, -8 * s, 0), armR=(30 * s, 0, -10), foreR=(-14, 0, 0), armL=(-30 * s, 0, 16), foreL=(-14, 0, 0)))
    move_cycle(g, "move", 1.4 / 3.4, stride)
    wind = pose(chest=(-12, 0, 0), head=(-6, 0, 0), armR=(-160, 0, -18), foreR=(-20, 0, 0), armL=(-160, 0, 18), foreL=(-20, 0, 0), legR=(-6, 0, 0))
    slam = pose(hips=((10, 0, 0), (0, -.1, .1)), chest=(34, 0, 0), head=(14, 0, 0), armR=(-82, 0, -14), foreR=(-30, 0, 0), armL=(-82, 0, 14), foreL=(-30, 0, 0), legR=(-20, 0, 0), legL=(-20, 0, 0))
    attack(g, 0, stand, wind, slam, pose(chest=(10, 0, 0), armR=(-40, 0, -14), armL=(-40, 0, 14)))
    attack(g, 1, stand, pose(chest=(-10, 0, 0), armR=(40, 0, -24), foreR=(-40, 0, 0), armL=(-30, 0, 16)), pose(chest=(14, -20, 0), armR=(-120, 0, -20), foreR=(-30, 0, 0), armL=(-40, 0, 10)), pose(chest=(6, 0, 0), armR=(-40, 0, -20), armL=(-30, 0, 10)))
    attack(g, 2, stand, pose(chest=(-4, 0, 0), armR=(-30, 0, -40), foreR=(-100, 0, 0), armL=(-30, 0, 40), foreL=(-100, 0, 0)), pose(chest=(6, 0, 0), armR=(-40, 0, -20), foreR=(-120, 0, 0), armL=(-40, 0, 20), foreL=(-120, 0, 0), head=(6, 0, 0)), pose(armR=(-20, 0, -30), foreR=(-100, 0, 0), armL=(-20, 0, 30), foreL=(-100, 0, 0)))
    down = pose(chest=(-70, 0, 14), hips=((-20, 0, 12), (0, -.7, 0)), head=(-30, 0, 30), armR=(-10, 0, -90), armL=(-10, 0, 90), legR=(-30, 0, 0), legL=(30, 0, 0))
    reactions(g, stand, pose(chest=(-14, 0, 6), head=(-14, 10, -8), armR=(-24, 0, -40), armL=(-10, 0, 40)), pose(chest=(-30, 0, 10), hips=(-14, 0, 6), head=(-20, 0, 14), armR=(-30, 0, -60), armL=(-20, 0, 50)), down, down)
    m.bake_ao(.6, 14, .9)
    return m, g


def crow():
    """A black crow of real feathers: layered wings, fanned tail, a hooked beak and clawed feet; eyes burn red."""
    r = rng(51); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .34, 0), "root"); head = B("head", (0, .50, .14), "body")
    wingR = B("wingR", (-.08, .42, 0), "body"); wingL = B("wingL", (.08, .42, 0), "body"); tail = B("tail", (0, .34, -.2), "body")
    INK = np.array((.26, .28, .36))
    core = [("body", (0, .37, -.06), (0, .35, .06), .10, .115, (1, .95, 1.2)), ("body", (0, .36, .02), (0, .43, .10), .09, .075), ("head", (0, .51, .15), (0, .51, .18), .068, .062), ("head", (-.05, .49, .13), (.05, .49, .13), .045, .045)]
    wings = mirrored([("wingL", (.08, .42, 0), (.17, .435, -.02), .05, .042), ("wingL", (.17, .435, -.02), (.24, .43, -.04), .042, .03)])
    sock = [((s * .052, .525, .172), (s * .052, .525, .172), .026, .026) for s in (-1, 1)]
    f = Field(core + wings, .03, sock, .002, 25, 2)
    flesh(m, g, f, .014, "finecloth", INK, 2.5, .03, lambda P, N: (1 + .3 * np.clip(N[:, 1:2], 0, 1) * np.array([.4, .6, 1.0])) * (1 - .25 * np.clip(-N[:, 1:2], 0, 1)))
    fur(m, g, f, [((0, .36, 0), .14), ((0, .38, .1), .10), ((0, .5, .14), .07), ((0, .36, -.1), .10)], lambda P: np.tile([0, -.2, -1], (len(P), 1)), 130, .075, .035, lambda p: INK * (1.35 if p[1] > .38 else .95), r, lift=.35, soft=.03)
    # Wings: coverts over the arm, a row of secondaries, then eight splayed primaries from the wrist.
    for s, b in ((-1, wingR), (1, wingL)):
        for row in range(3):
            for i in range(4): x = .09 + .045 * i + .01 * row; feather(m, (s * x, .445 - .008 * row, -.01 - .02 * row), (s * 1, .02, -.5 - .25 * row), .10 - .01 * row + .01 * i, .026, INK * (1.5 - .17 * row), b, .1, row * 7 + i)
        for i in range(6): x = .10 + .028 * i; feather(m, (s * x, .43, -.035), (s * .45, 0, -1), .20 - .012 * i, .03, INK * .9, b, .14, 20 + i)
        for i in range(8): a = -.15 + .105 * i; feather(m, (s * .235, .43, -.045), (s * math.cos(a), -.02, -math.sin(a)), .235 - .008 * i, .026, INK * (1.05 - .03 * i), b, .16, 40 + i)
    for i in range(7): a = (i - 3) * .15; feather(m, (0, .335, -.21), (math.sin(a), -.06, -math.cos(a)), .31 - .015 * abs(i - 3), .034, INK * (.8 + .1 * (i % 2)), tail, .1, 60 + i)
    # A real beak, hooked, with a lower mandible and nostril.
    m.tube([(0, .507, .205), (0, .50, .255), (0, .478, .305)], [.031, .022, .003], 7, "fineleather", (.14, .13, .15), oval=.85, bone=head)
    m.tube([(0, .487, .205), (0, .48, .25), (0, .466, .29)], [.024, .016, .003], 7, "fineleather", (.10, .10, .12), oval=.7, bone=head)
    m.tube([(0, .50, .31), (0, .492, .318)], [.004, .001], 4, "fineleather", (.14, .13, .15), bone=head)
    for s in (-1, 1):
        eye(m, f, head, (s * .052, .525, .172), .017, (1.5, .35, .15), "glow", .5, 0)
        m.tube([(s * .074, .554, .13), (s * .056, .557, .165), (s * .03, .552, .19)], [.007, .009, .005], 5, "fineleather", (.12, .11, .14), bone=head)
        m.tube([(s * .006, .5, .21), (s * .006, .497, .22)], [.004, .001], 4, "fineleather", (.04, .04, .05), bone=head, solid=False)
    # Scaly legs and feet with three forward toes, a hind toe and a hooked claw on each.
    for s in (-1, 1):
        m.tube([(s * .05, .30, 0), (s * .055, .20, 0), (s * .06, .13, .015)], [.016, .011, .009], 6, "metal", (.20, .19, .23), bone=body)
        for a in (-.4, 0, .4):
            q = v(s * .06, .125, .02); d = v(math.sin(a), 0, math.cos(a)); tip = q + d * .075 + v(0, -.03, 0)
            m.tube([q, q + d * .035 + v(0, -.012, 0), tip], [.0085, .0065, .005], 5, "metal", (.20, .19, .23), bone=body)
            m.tube([tip, tip + d * .02 + v(0, -.012, 0), tip + d * .03 + v(0, -.03, 0)], [.0055, .003, .0006], 5, "metal", (.62, .6, .62), bone=body)
        q = v(s * .06, .125, .02); m.tube([q, q + v(0, -.01, -.025), q + v(0, -.03, -.04)], [.008, .006, .004], 5, "metal", (.20, .19, .23), bone=body); m.tube([q + v(0, -.03, -.04), q + v(0, -.045, -.05), q + v(0, -.065, -.045)], [.005, .003, .0006], 5, "metal", (.62, .6, .62), bone=body)
    stand = pose(wingR=(0, 0, -12), wingL=(0, 0, 12), tail=(0, 0, 0))
    g.clip("idle", 1.4, clipseq(stand, (0, pose(wingR=(0, 0, -30), wingL=(0, 0, 30))), (.5, pose(head=(8, 10, 0), wingR=(0, 0, 8), wingL=(0, 0, -8), tail=(8, 0, 0))), (1, pose(wingR=(0, 0, -30), wingL=(0, 0, 30)))), True)

    def flap(s, mid):
        a = 0 if mid else (46 if s > 0 else -34)
        return mix(stand, pose(body=((-6 + 6 * (1 if mid else 0), 0, 0), (0, .04 if (s > 0 and not mid) else 0, 0)), wingR=(0, 0, -a), wingL=(0, 0, a), tail=(-4 + 6 * (s if not mid else 0), 0, 0)))
    move_cycle(g, "move", 2.0 / 8.2, flap)
    wind = pose(body=(-24, 0, 0), head=(-6, 0, 0), wingR=(0, 0, -75), wingL=(0, 0, 75), tail=(-30, 0, 0))
    dive = pose(body=(74, 0, 0), head=(-20, 0, 0), wingR=(0, -42, -6), wingL=(0, 42, 6), tail=(40, 0, 0))
    attack(g, 0, stand, wind, dive, pose(body=(24, 0, 0), wingR=(0, 0, -20), wingL=(0, 0, 20)))
    reactions(g, stand, pose(body=(-20, 0, 12), wingR=(0, 0, -60), wingL=(0, 0, 20)), pose(body=((-60, 0, 0), (0, -.05, 0)), wingR=(0, 0, -80), wingL=(0, 0, 80)),
              pose(body=((-100, 0, 30), (0, -.12, 0)), head=(-30, 0, 0), wingR=(0, 0, -100), wingL=(0, 0, 100), tail=(-40, 0, 0)), pose(body=((-100, 0, 30), (0, -.12, 0)), head=(-30, 0, 0), wingR=(0, 0, -100), wingL=(0, 0, 100), tail=(-40, 0, 0)))
    m.bake_ao(.3, 12, .8)
    return m, g


def possessed_equipment():
    """A plough crouched like a beast: a hunched beam for a back, an iron share for a snout, burning eyes, raised handles for arms."""
    r = rng(61); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .42, 0), "root"); armR = B("armR", (-.2, .46, -.6), "body"); armL = B("armL", (.2, .46, -.6), "body"); harrow = B("harrow", (0, .18, -.72), "body")
    fR = B("legFR", (-.12, .62, .30), "body"); fL = B("legFL", (.12, .62, .30), "body"); bR = B("legBR", (-.14, .62, -.28), "body"); bL = B("legBL", (.14, .62, -.28), "body")
    DK = np.array(OAK) * .72; LT = (1.25, .95, .66)
    # The beam arches into a hump; it carries a band of iron every so often and a saddle of rag.
    zs = np.linspace(.56, -.56, 11); beam = [(0, .50 + .44 * (1 - (z / .66) ** 2) * (1 - .25 * (z > 0)), z) for z in zs]
    m.tube(beam, .062, 8, "wood", OAK, 0, .08, 4, bone=body)
    for z in (.45, .12, -.22, -.5):
        y = .50 + .44 * (1 - (z / .66) ** 2) * (1 - .25 * (z > 0)); m.tube([(math.cos(a) * .075, y + math.sin(a) * .075, z) for a in np.linspace(0, 2 * math.pi, 11)], .014, 5, "metal", IRON, bone=body, caps=False); m.ball(.02, (0, y + .078, z), "metal", (.8, .76, .78), 1, bone=body)
    cloth_strip(m, [(-.34, .58, -.12), (-.17, .86, -.12), (0, 1.0, -.12), (.17, .88, -.12), (.34, .6, -.12)], .36, .30, RED, [body] * 5, r, (0, 0, 1), folds=.03)
    for x, z, d in ((-.1, -.1, (-.3, 1, -.4)), (.12, -.2, (.3, 1, -.3)), (0, .02, (0, 1, .4)), (.05, -.3, (.2, 1, -.8))): straw_tuft(m, (x, .96, z), d, .30, 7, r, body, .5, .09)
    # Head: an oak block with iron muzzle, burning eyes under iron brows, a glowing seam of a mouth; the coulter is its crest.
    m.box((.2, .22, .26), (0, .54, .62), euler(8, 0, 0), "wood", DK, .03, .01, 5, bone=body); m.box((.23, .09, .10), (0, .45, .745), euler(0, 0, 0), "metal", IRON, .015, bone=body)
    for s in (-1, 1):
        m.ball(.027, (s * .062, .60, .745), "ember", (1.0, .52, .08), 2, squash=(1.3, .8, .55), rot=euler(0, 0, s * 15), bone=body, solid=False); m.tube([(s * .10, .645, .735), (s * .05, .628, .758), (s * .01, .636, .758)], .011, 5, "metal", np.array(IRON) * .7, bone=body)
        m.box((.03, .05, .02), (s * .08, .44, .795), mat="plaster", tint=(1.4, 1.3, 1.0), bevel=.004, bone=body, solid=False)
    m.tube([(-.09, .478, .765), (0, .474, .775), (.09, .478, .765)], .009, 5, "ember", (1.0, .52, .08), bone=body, solid=False)
    m.box((.03, .56, .13), (0, .66, .46), euler(-24, 0, 0), "metal", (.7, .66, .68), .008, bone=body)
    m.box((.26, .5, .06), (0, .13, .46), euler(98, 0, 0), "metal", (.78, .72, .74), .01, taper=.08, bone=body)
    m.box((.05, .07, .16), (-.0, .13, .12), euler(0, 0, 0), "wood", DK, .01, bone=body)
    # Mouldboard and landside: a bent iron plate, a plank, and the braces between them.
    m.box((.03, .30, .58), (.15, .30, .10), euler(0, 0, -34), "metal", (.58, .54, .56), .01, bone=body); m.box((.045, .26, .66), (-.04, .20, .02), mat="wood", tint=DK, bevel=.01, bone=body)
    for z in (.3, -.05, -.38): m.beam((-.02, .62, z), (.16, .26, z + .02), .04, .04, mat="wood", tint=OAK, bone=body)
    for z in (.32, -.0, -.34): m.ball(.018, (.17, .31 - .04 * (z < 0), z), "metal", (.8, .76, .78), 1, bone=body)
    # Four crooked legs for the stance: forelegs braced low, haunches folded up under the hump, iron-shod.
    for s, bf, bb in ((-1, fR, bR), (1, fL, bL)):
        m.tube([(s * .07, .62, .30), (s * .16, .40, .36), (s * .22, .20, .40), (s * .23, .05, .43)], [.05, .04, .034, .03], 7, "wood", OAK, 0, .1, 5 + s, bone=bf); m.box((.1, .05, .14), (s * .235, .03, .46), mat="metal", tint=IRON, bevel=.01, bone=bf)
        m.tube([(s * .10, .64, -.26), (s * .32, .50, -.34), (s * .26, .26, -.40), (s * .28, .05, -.42)], [.06, .05, .04, .032], 7, "wood", OAK, 0, .1, 8 + s, bone=bb); m.ball(.05, (s * .32, .50, -.34), "wood", DK, 2, .01, 3, bone=bb); m.box((.1, .05, .15), (s * .28, .03, -.40), mat="metal", tint=IRON, bevel=.01, bone=bb)
    # Handles raised like arms: crooked oak ending in clawed fists tied with rag.
    for s, b in ((-1, armR), (1, armL)):
        x = s * .2; P = [(x, .46, -.6), (x * 1.3, .84, -.76), (x * 1.55, 1.22, -.88), (x * 1.65, 1.46, -.94)]
        m.tube(P, [.05, .046, .04, .034], 8, "wood", OAK, 0, .12, 20 + s, bone=b); m.tube([(x * 1.62, 1.40, -.93), (x * 1.64, 1.43, -.935)], .052, 8, "metal", IRON, bone=b)
        for k in (-1, 0, 1): m.tube([(x * 1.65, 1.46, -.94), (x * (1.7 + .04 * k), 1.55, -.9 + .05 * k), (x * (1.7 + .09 * k), 1.62, -.84 + .07 * k)], [.016, .012, .004], 5, "wood", np.array(OAK) * 1.1, bone=b)
        cloth_strip(m, [(x * 1.45, 1.18, -.86), (x * 1.5, 1.0, -.84), (x * 1.55, .84, -.8)], .07, .10, RED, [b] * 3, r, (0, 0, 1), folds=.02)
    # The harrow drags behind on a chain: a frame of bars with iron spikes pointing down.
    chain(m, v(0, .30, -.52), v(0, .20, -.44), .04, 4, .028, harrow)
    for z in (-.42, -.78): m.box((1.44, .08, .1), (0, .22, z), mat="wood", tint=OAK, bevel=.012, bone=harrow)
    for x in (-.64, 0, .64): m.box((.09, .07, .42), (x, .22, -.6), mat="wood", tint=DK, bevel=.012, bone=harrow)
    for z in (-.42, -.78):
        for i in range(7): x = -.62 + i * .207; m.tube([(x, .18, z), (x * 1.02, .06, z - .02), (x * 1.04, .005, z - .04)], [.02, .014, .003], 6, "metal", IRON, bone=harrow)
    m.ball(.055, (0, .3, .02), "ember", (1.0, .52, .08), 2, squash=(1.1, 1, .9), bone=body, solid=False)
    stand = pose(armR=(-10, 0, -8), armL=(-10, 0, 8), harrow=(0, 0, 0))
    g.clip("idle", 2.4, clipseq(stand, (0, {}), (.5, pose(body=((0, 0, 2), (0, .015, 0)), armR=(-20, 0, -12), harrow=(2, 0, 0), legFR=(4, 0, 0), legBL=(-4, 0, 0))), (1, {})), True)

    def creep(s, mid):
        if mid: return mix(stand, pose(body=((2 * s, 0, 3 * s), (0, 0, 0)), harrow=(3, 0, 0), legFR=(0, 0, 0), legFL=(0, 0, 0), legBR=(0, 0, 0), legBL=(0, 0, 0)))
        return mix(stand, pose(body=((2 * s, 0, 3 * s), (0, -.05, 0)), harrow=(-3, 0, 0), armR=(6 * s, 0, -8), armL=(-6 * s, 0, 8), legFR=(-22 * s, 0, 0), legBL=(-22 * s, 0, 0), legFL=(22 * s, 0, 0), legBR=(22 * s, 0, 0)))
    move_cycle(g, "move", 1.4 / 3.6, creep)
    wind = pose(body=((-36, 0, 0), (0, .04, 0)), armR=(-40, 0, -14), armL=(-40, 0, 14), harrow=(-10, 0, 0), legFR=(30, 0, 0), legFL=(30, 0, 0))
    stamp = pose(body=((36, 0, 0), (0, -.1, .1)), armR=(30, 0, -10), armL=(30, 0, 10), harrow=(14, 0, 0), legFR=(-30, 0, 0), legFL=(-30, 0, 0))
    attack(g, 0, stand, wind, stamp, pose(body=(8, 0, 0), armR=(-6, 0, -6), armL=(-6, 0, 6)))
    attack(g, 1, stand, pose(body=(0, -42, 0), harrow=(8, 0, 0), armR=(-14, 0, -20)), pose(body=(0, 46, 0), harrow=(-12, 0, 0), armL=(-14, 0, 20)), pose(body=(0, 8, 0), harrow=(0, 0, 0)))
    fall = pose(body=((-30, 0, 20), (0, -.04, 0)), armR=(-30, 0, -40), legFR=(20, 0, 0), legBL=(-20, 0, 0)); down = pose(body=((-20, 0, -78), (0, -.2, 0)), armR=(-30, 0, -60), armL=(-30, 0, 40), harrow=(-30, 0, 0), legFR=(30, 0, 0), legBL=(-30, 0, 0))
    reactions(g, stand, pose(body=(-12, 0, 8), armR=(-20, 0, -30), armL=(-20, 0, 30)), fall, down, down)
    m.bake_ao(.5, 14, .9)
    return m, g


def harvest_wisp():
    """A corn-dolly cage of knotted wheat stalks and husk round a burning core, plumed with ears and trailing chaff and fire."""
    r = rng(71); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .5, 0), "root"); tail = B("tail", (0, .5, -.14), "body"); plume = B("plume", (0, .76, 0), "body")
    c = v(0, .5, 0)
    m.ball(.125, c, "ember", (1.0, .55, .12), 3, squash=(1, 1.12, 1), bone=body, solid=False); m.ball(.075, c, "glow", (1.6, 1.35, .8), 3, bone=body, solid=False)
    for i in range(6):
        a = i * 1.05; d = v(math.sin(a), 0, math.cos(a)); m.card(c + d * .04 + v(0, .06, 0), np.cross(d, v(0, 1, 0)) * .12, v(0, .24 + .05 * (i % 2), 0) + d * .03, "straw_fringe", (1.6, .85, .2) if i % 2 else (1.7, 1.2, .35), 1.0, normal=unit(d + v(0, .4, 0)), bend=.03, seg=2, bone=body)
    # Cage of bowed stalks, twisting a little as they climb, with knots and ties.
    for k in range(11):
        a = k / 11 * 2 * math.pi + .2 * math.sin(k * 2.3); P = []
        for t in np.linspace(0, 1, 9): ph = math.pi * (.04 + .92 * t); R = .215 * math.sin(ph) ** .9 + .02; aa = a + .9 * t + .12 * math.sin(k + t * 5); P.append((math.sin(aa) * R, .5 - .26 * math.cos(ph), math.cos(aa) * R))
        m.tube(P, .0125, 5, "straw", np.array(STRAW) * (.9 + .04 * (k % 4)), 0, .2, k, bone=body)
    for y, R in ((.5, .24), (.34, .20), (.66, .20)): m.tube(ring_at(y, R, 20), .011, 5, "leather", ROPE, 0, .15, int(y * 20), bone=body, caps=False)
    for a in (.4, 2.2, 4.1): m.ball(.022, (math.sin(a) * .245, .5, math.cos(a) * .245), "leather", ROPE, 1, .004, 1, bone=body); m.tube([(math.sin(a) * .25, .5, math.cos(a) * .25), (math.sin(a) * .28, .44, math.cos(a) * .28), (math.sin(a) * .27, .38, math.cos(a) * .27)], [.007, .006, .002], 4, "leather", ROPE, bone=body)
    # Husk sheaths flaring below, and a plume of wheat ears above the knot.
    for i in range(8):
        a = i / 8 * 2 * math.pi + .2; d = v(math.sin(a), 0, math.cos(a)); m.card(v(0, .30, 0) + d * .06, np.cross(d, v(0, 1, 0)) * .11, v(0, -.30, 0) + d * .15, "straw_fringe", np.array(HUSK) * (.85 + .1 * (i % 3)), .9, normal=unit(d + v(0, .3, 0)), bend=.05, seg=2, bone=body)
    m.ball(.03, (0, .775, 0), "leather", ROPE, 2, .004, 2, bone=plume)
    for i in range(8):
        a = i / 8 * 2 * math.pi + .4; d = unit(v(math.sin(a) * .55, 1.0, math.cos(a) * .55)); p0 = v(0, .775, 0); P = [p0, p0 + d * .04 + v(0, .0, 0), p0 + d * .10 + v(math.sin(a), 0, math.cos(a)) * .01, p0 + d * .15 + v(math.sin(a), 0, math.cos(a)) * .03]
        m.tube(P, [.011, .009, .008, .007], 5, "straw", STRAW, bone=plume); e = P[-1]; m.tube([e - d * .01, e + d * .03, e + d * .07, e + d * .095], [.012, .02, .019, .003], 6, "straw", (1.7, 1.35, .55), 0, .3, i, bone=plume)
        for q in (-1, 1): m.card(e + d * .03, np.cross(d, v(0, 1, 0)) * .05 * q, d * .13 + v(math.sin(a), 0, math.cos(a)) * .03, "straw_fringe", (1.7, 1.4, .6), .95, normal=unit(d + v(math.sin(a), 0, math.cos(a))), seg=1, bone=plume)
    m.card(v(0, .775, 0), v(.16, 0, 0), v(0, .22, 0), "grass_wheat", (1.58, 1.26, .72), .9, normal=v(0, 0, 1), bend=.04, seg=3, bone=plume); m.card(v(0, .775, 0), v(0, 0, .16), v(0, .2, 0), "grass_wheat", (1.5, 1.2, .7), .9, normal=v(1, 0, 0), bend=.04, seg=3, bone=plume)
    # Chaff and flame trailing behind.
    m.tube([(0, .5, -.1), (0, .475, -.28), (0, .43, -.5), (0, .40, -.72)], [.07, .05, .03, .004], 7, "ember", (1.0, .55, .12), bone=tail, solid=False); m.tube([(0, .5, -.1), (0, .48, -.24), (0, .45, -.38)], [.04, .026, .004], 6, "glow", (1.5, 1.2, .6), bone=tail, solid=False)
    for k in range(26):
        t = r.uniform(.05, 1); q = v(r.normal(0, .06 + .08 * t), .48 + r.normal(0, .05 + .06 * t), -.12 - .6 * t); e = unit(v(r.normal(0, .3), .1, -1)); straw_tuft(m, q, e, .14 + .06 * t, 2, r, tail, .6, .045, tint=(1.4, 1.1, .5))
    for k in range(20): t = r.uniform(.1, 1); m.ball(.011, (r.normal(0, .07 + .1 * t), .48 + r.normal(0, .06 + .08 * t), -.15 - .6 * t), "straw" if k % 3 else "ember", (1.6, 1.3, .6) if k % 3 else (1.0, .7, .2), 0, 0, 0, (1, .6, 1.5), bone=tail, solid=False)
    stand = pose(tail=(-8, 0, 0), plume=(0, 0, 0))
    g.clip("idle", 1.8, clipseq(stand, (0, {}), (.5, pose(body=((0, 0, 0), (0, .03, 0)), tail=(-14, 0, 0), plume=(6, 0, 5))), (1, {})), True)
    move_cycle(g, "move", 1.4 / 6.4, lambda s, mid: mix(stand, pose(body=((4 * s, 0, 0), (0, .03 if mid else 0, 0)), tail=(-12 - 6 * s, 0, 0), plume=(-8, 0, 0))))
    attack(g, 0, stand, pose(body=((0, 0, 0), (0, 0, -.08)), tail=(-34, 0, 0), plume=(-20, 0, 0)), pose(body=((0, 0, 0), (0, 0, .26)), tail=(16, 0, 0), plume=(-30, 0, 0)), pose(body=((0, 0, 0), (0, 0, .02))))
    reactions(g, stand, pose(body=((0, 0, 14), (0, 0, 0)), tail=(-24, 0, 0)), pose(body=((0, 0, 40), (0, -.1, 0)), tail=(-40, 0, 0)), pose(body=((0, 0, 70), (0, -.22, 0)), tail=(-60, 0, 0)), pose(body=((0, 0, 70), (0, -.22, 0)), tail=(-60, 0, 0)))
    m.bake_ao(.3, 12, .8)
    return m, g


def festival_puppet():
    """A jointed marionette: big painted wooden head under a belled hat, split motley tunic, striped hose, strings cut short."""
    r = rng(81); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); hips = B("hips", (0, .72, 0), "root"); chest = B("chest", (0, 1.0, 0), "hips"); head = B("head", (0, 1.2, 0), "chest"); jaw = B("jaw", (0, 1.25, -.02), "head")
    armR = B("armR", (-.18, 1.12, 0), "chest"); foreR = B("foreR", (-.28, .9, 0), "armR"); armL = B("armL", (.18, 1.12, 0), "chest"); foreL = B("foreL", (.28, .9, 0), "armL")
    legR = B("legR", (-.1, .72, 0), "hips"); shinR = B("shinR", (-.1, .38, 0), "legR"); legL = B("legL", (.1, .72, 0), "hips"); shinL = B("shinL", (.1, .38, 0), "legL")
    WD, DKW = np.array(LIME), np.array((.5, .38, .26))
    # Head: a big carved face with a pointed nose, brow ridges, cheeks and a hinged chin.
    hb = [("head", (0, 1.335, -.01), (0, 1.34, .02), .15, .14, (1, 1.08, .98)), ("head", (0, 1.31, .15), (0, 1.285, .18), .022, .03), ("head", (-.085, 1.265, .10), (-.085, 1.265, .10), .05, .05), ("head", (.085, 1.265, .10), (.085, 1.265, .10), .05, .05),
          ("head", (-.15, 1.31, 0), (-.15, 1.31, 0), .032, .032), ("head", (.15, 1.31, 0), (.15, 1.31, 0), .032, .032), ("head", (-.11, 1.385, .115), (-.02, 1.40, .13), .022, .02), ("head", (.11, 1.385, .115), (.02, 1.40, .13), .022, .02), ("jaw", (0, 1.225, .075), (0, 1.215, .115), .06, .05)]
    car = [((s * .06, 1.345, .13), (s * .06, 1.345, .13), .04, .04) for s in (-1, 1)] + [((-.075, 1.248, .125), (.075, 1.248, .125), .015, .015)]
    f = Field(hb, .02, car, .002, 20, 6)

    def paint(P, N):
        bl = sum(np.clip(1 - np.linalg.norm(P - np.array((s * .085, 1.262, .13)), axis=1) / .045, 0, 1) for s in (-1, 1))[:, None]
        return (1 - np.clip(bl, 0, 1) * np.array([.05, .72, .75])) * np.where(near(f, P, car[:2], .015), np.array([.2, .2, .22]), 1.0) * np.where(near(f, P, car[2:], .018), np.array([.9, .22, .2]), 1.0)
    flesh(m, g, f, .012, "wood", LIME, 2.0, .02, paint)
    for s in (-1, 1):
        eye(m, f, head, (s * .06, 1.345, .125), .026, EYE, "glow", .5, s * 12)
        m.tube([(s * .105, 1.385, .115), (s * .07, 1.405, .13), (s * .025, 1.395, .14)], [.007, .011, .006], 5, "finebark", (.1, .06, .05), bone=head)
        m.tube([(s * .075, 1.322, .146), (s * .06, 1.318, .15), (s * .045, 1.322, .146)], .005, 4, "finebark", (.1, .06, .05), bone=head, solid=False)
    m.ball(.03, on(f, (0, 1.285, .21))[0] + v(0, 0, .002), "fruit", (1.3, .25, .2), 2, bone=head)
    for x in (-.04, -.013, .013, .04): m.box((.02, .024, .014), (x, 1.249, .13), mat="plaster", tint=(1.5, 1.42, 1.15), bevel=.003, bone=head, solid=False)
    m.tube([(-.1, 1.25, .105), (-.05, 1.236, .14), (0, 1.232, .15), (.05, 1.236, .14), (.1, 1.25, .105)], .008, 5, "fruit", (1.25, .22, .2), bone=jaw, solid=False)
    # Peaked hat in stripes curling back, brass bells at the brim and the tip.
    stripe = np.array([(1.35, .30, .24), (1.5, 1.15, .35)] * 4)
    m.tube([(0, 1.43, -.005), (0, 1.47, -.01), (0, 1.51, -.025), (0, 1.54, -.06), (0, 1.555, -.11), (0, 1.55, -.16), (0, 1.53, -.20), (0, 1.505, -.225)], [.155, .14, .11, .08, .055, .038, .026, .016], 10, "finecloth", stripe, 0, 0, 2, bone=head)
    m.ball(.028, (0, 1.495, -.235), "brass", BRASS, 2, bone=head)
    for k in range(7): a = (k - 3) * .42 + math.pi; m.ball(.017, (math.sin(a) * .158, 1.43 - .005 * abs(k - 3), math.cos(a) * .158), "brass", BRASS, 1, bone=head)
    m.tube(hring(1.432, .158, .158, 16), .014, 5, "finecloth", (.6, .9, 1.1), 0, .1, 4, bone=head, caps=False)
    # Split motley tunic, gold ruffled skirt, ruff collar and buttons.
    rings = [("chest", (0, 1.21, 0), .10, .08), ("chest", (0, 1.14, 0), .17, .12), ("chest", (0, .98, 0), .15, .11), ("hips", (0, .80, 0), .16, .12), ("hips", (0, .66, 0), .22, .17)]
    robe(m, g, rings, "finecloth", (1.3, .34, .26), 5, .02, 26, .02, open_=(90, 90), seed=1, scale=1.5); robe(m, g, rings, "finecloth", (.35, .85, 1.2), 5, .02, 26, .02, open_=(270, 90), seed=2, scale=1.5)
    robe(m, g, [("hips", (0, .76, 0), .18, .14), ("hips", (0, .67, 0), .27, .22), ("hips", (0, .60, 0), .31, .26)], "finecloth", (1.55, 1.2, .38), 14, .03, 40, .035, seed=3, scale=1.5)
    m.tube(hring(1.2, .15, .12, 20), .036, 7, "finecloth", (1.5, 1.45, 1.3), 0, .3, 5, bone=chest, caps=False)
    for i in range(4): m.ball(.014, (0, 1.12 - .1 * i, .125 + .01 * (i == 3)), "brass", BRASS, 1, bone=chest)
    for i, (x, y, c) in enumerate(((.07, .94, (1.5, 1.15, .35)), (-.06, .86, (.35, .85, 1.2)), (.09, 1.06, (.5, 1.0, .5)), (-.08, 1.04, (1.5, 1.15, .35)))): m.box((.06, .06, .01), (x, y, .125), euler(0, 0, 45 + 10 * i), "finecloth", c, .003, bone=chest, solid=False)
    # Limbs: balloon sleeves over wooden arms with hinged elbows and mitten hands; striped hose, knee joints, curled shoes.
    for s in (-1, 1):
        x = s * .18; arm, fore, leg, shin = (armR, foreR, legR, shinR) if s < 0 else (armL, foreL, legL, shinL); sl = np.array([(1.3, .34, .26), (1.5, 1.15, .35)] * 2) if s < 0 else np.array([(.35, .85, 1.2), (1.5, 1.15, .35)] * 2)
        m.tube([(x, 1.14, 0), (x * 1.35, 1.06, 0), (x * 1.55, .93, 0)], [.06, .075, .045], 9, "finecloth", np.array([sl[0], sl[1], sl[2]]), 0, .12, 3 + s, bone=arm); limb(m, (x * 1.55, .93, 0), (x * 1.6, .66, .02), .022, .019, fore, r, mat="wood", tint=LIME, knots=0)
        m.ball(.034, (x * 1.55, .91, 0), "wood", DKW, 2, bone=fore); m.tube(hring(.7, .033, .033, 8, x * 1.6, .02), .015, 4, "finecloth", (1.5, 1.45, 1.3), bone=fore, caps=False)
        m.ball(.036, (x * 1.62, .625, .03), "wood", WD, 2, squash=(1, 1.2, .6), bone=fore)
        for k in (-1, 0, 1): m.tube([(x * 1.62 + .012 * k, .60, .03), (x * 1.62 + .017 * k, .56, .04), (x * 1.62 + .02 * k, .535, .05)], [.009, .007, .003], 5, "wood", WD, bone=fore)
        px = s * .1; hose = np.array([(1.3, .34, .26), (1.5, 1.15, .35)] * 3) if s < 0 else np.array([(.35, .85, 1.2), (1.5, 1.15, .35)] * 3)
        m.ball(.09, (px, .70, 0), "finecloth", (1.5, 1.15, .35) if s < 0 else (.35, .85, 1.2), 2, squash=(1, .85, 1), bone=leg); m.tube([(px, .68, 0), (px, .54, 0), (px, .40, 0)], [.045, .042, .038], 9, "finecloth", hose[:3], bone=leg)
        m.ball(.036, (px, .38, 0), "wood", DKW, 2, bone=shin); m.tube([(px, .40, 0), (px, .22, 0), (px, .08, .005)], [.036, .033, .03], 9, "finecloth", hose[3:], bone=shin)
        m.tube([(px, .07, -.03), (px, .045, .05), (px, .04, .13), (px, .07, .19), (px, .12, .215)], [.04, .045, .04, .03, .012], 8, "fineleather", (.55, .3, .22), bone=shin); m.ball(.018, (px, .125, .225), "brass", BRASS, 1, bone=shin)
    # Strings cut short and frayed above head, hands, shoulders and knees.
    for p, b, d in (((-.07, 1.54, -.02), head, (-.05, 1, 0)), ((.07, 1.54, -.02), head, (.05, 1, 0)), ((-.29, .66, .02), foreR, (-.1, 1, 0)), ((.29, .66, .02), foreL, (.1, 1, 0)), ((-.18, 1.2, 0), chest, (-.1, 1, 0))):
        d = unit(d); L = r.uniform(.28, .42); P = [v(*p) + d * L * t + v(.02 * math.sin(t * 5 + p[0] * 9), 0, 0) for t in (0, .35, .7, 1)]; P[-1] += v(r.normal(0, .02), -.04, 0)
        m.tube(P, .0045, 4, "finecloth", (1.3, 1.2, 1.0), bone=b, solid=False, caps=False)
        for k in range(3): e = unit(r.normal(size=3) * v(1, .3, 1) + v(0, -.7, 0)); m.tube([P[-1], P[-1] + e * .035], [.0025, .001], 4, "finecloth", (1.3, 1.2, 1.0), bone=b, solid=False, caps=False)
    stand = pose(armR=(-16, 0, -22), foreR=(-14, 0, 0), armL=(-16, 0, 22), foreL=(-14, 0, 0), head=(0, 0, 0), jaw=(0, 0, 0))
    g.clip("idle", 1.8, clipseq(stand, (0, {}), (.5, pose(chest=(0, 0, 3), head=(4, 6, 0), armL=(-18, 0, 30), jaw=(10, 0, 0))), (1, {})), True)

    def skip(s, mid):
        return mix(stand, legs2(s, mid, 24, 30), pose(hips=((0, 0, 0), (0, .05 if mid else -dip(.72, 24, False), 0)), armR=(-40 * s, 0, -22), armL=(40 * s, 0, 22), head=(0, 4 * s, 0), jaw=(8, 0, 0) if mid else (0, 0, 0)))
    move_cycle(g, "move", 1.4 / 5.4, skip)
    crouch = pose(hips=((-14, 0, 0), (0, -.2, 0)), legR=(-60, 0, 0), shinR=(90, 0, 0), legL=(-60, 0, 0), shinL=(90, 0, 0), armR=(-150, 0, -40), armL=(-150, 0, 40), head=(-8, 0, 0), jaw=(20, 0, 0))
    leap = pose(hips=((-10, 0, 0), (0, .2, .1)), legR=(-20, 0, 0), legL=(-20, 0, 0), shinR=(20, 0, 0), shinL=(20, 0, 0), armR=(-170, 0, -26), armL=(-170, 0, 26), jaw=(30, 0, 0))
    attack(g, 0, stand, crouch, leap, pose(hips=((10, 0, 0), (0, 0, 0)), legR=(-30, 0, 0), legL=(10, 0, 0), armR=(-60, 0, -12), armL=(-60, 0, 12)))
    attack(g, 1, stand, pose(armR=(-30, 0, -70), armL=(-30, 0, 70)), pose(hips=((0, 180, 0), (0, 0, 0)), armR=(0, 0, -100), armL=(0, 0, 100), legR=(-14, 0, 0), legL=(14, 0, 0), jaw=(25, 0, 0)), pose(hips=((0, 300, 0), (0, 0, 0)), armR=(-10, 0, -40), armL=(-10, 0, 40)))
    down = pose(hips=((-70, 0, 14), (0, -.3, 0)), chest=(-40, 0, 20), head=(-30, 0, 30), armR=(-60, 0, -80), armL=(-60, 0, 80), legR=(-30, 0, 0), legL=(10, 0, 0), jaw=(30, 0, 0))
    reactions(g, stand, pose(chest=(-10, 0, 6), head=(-14, 10, -10), armR=(-30, 0, -40), armL=(-30, 0, 40), jaw=(25, 0, 0)), pose(chest=(-30, 0, 12), head=(-30, 0, 20), armR=(-10, 0, -60), armL=(-10, 0, 60)), down, down)
    m.bake_ao(.4, 14, .85)
    return m, g


def animated_mask():
    """A carved festival mask hung in the air: gilded rim, painted cheeks, a hinged jaw round a furnace of a mouth, feathered horns and ribbons."""
    r = rng(91); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); face = B("face", (0, .8, 0), "root"); jaw = B("jaw", (0, .62, -.08), "face")
    hornR = B("hornR", (-.26, 1.0, 0), "face"); hornL = B("hornL", (.26, 1.0, 0), "face"); fringe = B("fringe", (0, .46, .2), "face")
    blobs = mirrored([("face", (-.24, .95, .10), (-.06, .99, .12), .05, .045), ("face", (-.22, .68, .09), (-.22, .68, .09), .10, .10)]) + [("face", (0, .80, -.04), (0, .81, 0), .33, .325, (1, 1.12, .5)), ("face", (0, .88, .12), (0, .74, .20), .045, .065), ("face", (0, 1.08, .03), (0, 1.12, .05), .18, .12, (1, .5, .8)), ("jaw", (-.19, .57, .06), (.19, .57, .06), .075, .07), ("jaw", (0, .49, .07), (0, .46, .10), .12, .08)]
    sock = [((s * .09, .87, .17), (s * .18, .92, .17), .05, .055, (1, .9, 1)) for s in (-1, 1)]; cav = ((0, .62, .14), (0, .62, .14), .16, .16, (1.2, .55, .75))
    f = Field(blobs, .03, sock + [cav], .003, 14, 7)
    LIMEC = np.array((1.28, 1.0, .72))

    def paint(P, N):
        sw = sum(np.clip(1 - np.linalg.norm(P - np.array((s * .22, .68, .17)), axis=1) / .075, 0, 1) for s in (-1, 1))[:, None]
        return (1 - np.clip(sw, 0, 1) * np.array([.1, .7, .75])) * np.where(near(f, P, sock, .03), np.array([.28, .22, .25]), 1.0) * np.where(near(f, P, [cav], .02), np.array([.25, .2, .2]), 1.0)
    flesh(m, g, f, .022, "wood", LIMEC, 1.6, .03, paint)
    for s in (-1, 1):
        eye(m, f, face, (s * .13, .89, .145), .038, EYE, "glow", .5, s * 14)
        m.tube([(s * .04, .985, .165), (s * .12, 1.02, .17), (s * .22, .98, .13)], [.012, .018, .008], 6, "finebark", (.13, .08, .06), bone=face)
        wrap(m, f, face, [(s * .22 + .06 * math.cos(a) * (.4 + .12 * a), .68 + .06 * math.sin(a) * (.4 + .12 * a), .17) for a in np.linspace(0, 9, 30)], .007, "brass", BRASS, .002, int(s * 5), .05, 5)
    # Teeth and the furnace behind them.
    for i, x in enumerate(np.linspace(-.15, .15, 7)): m.box((.034, .045, .02), (x, .665 - .008 * abs(x) / .15, .105), mat="plaster", tint=(1.5, 1.42, 1.15), bevel=.004, bone=face, solid=False); m.box((.03, .04, .02), (x * .93, .575 + .01 * abs(x) / .15, .105), mat="plaster", tint=(1.4, 1.3, 1.05), bevel=.004, bone=jaw, solid=False)
    m.ball(.12, (0, .62, .05), "ember", (1.0, .55, .1), 2, squash=(1.7, .7, .6), bone=face, solid=False); m.ball(.06, (0, .62, .08), "glow", (1.5, 1.1, .5), 2, squash=(1.8, .6, .5), bone=face, solid=False)
    wrap(m, f, face, [(.335 * math.cos(a) * 1.0, .81 + .37 * math.sin(a), -.04) for a in np.linspace(0, 2 * math.pi, 40)], .022, "brass", BRASS, 0, 3, .05, 6)
    for i in range(10): a = i / 10 * 2 * math.pi + .1; q = on(f, (.33 * math.cos(a) * .96, .81 + .36 * math.sin(a) * .96, .04))[0]; m.ball(.016, q, "brass", (1.6, 1.25, .6), 1, bone=face)
    # Horns of lacquered wood with a fan of feathers at each tip.
    for s, b in ((-1, hornR), (1, hornL)):
        m.tube([(s * .24, .98, 0), (s * .32, 1.05, 0), (s * .37, 1.13, -.01), (s * .39, 1.24, -.02)], [.045, .036, .026, .014], 8, "wood", np.array([(1.4, .3, .24), (1.5, 1.15, .35)] * 2), 0, .06, 4 + s, bone=b)
        for k in range(7):
            a = (k - 3) * .30; col = ((1.4, .3, .24), (1.5, 1.15, .35), (.35, 1.0, .9))[k % 3]; d = (s * (.22 + .55 * math.sin(a)), math.cos(a), -.1 * abs(k - 3) / 3)
            feather(m, (s * .39, 1.23, -.02), d, .16 - .006 * abs(k - 3), .03, col, b, .08, 10 + k, "finecloth")
    # Ribbons beneath the chin.
    for i, x in enumerate(np.linspace(-.25, .25, 7)): cloth_strip(m, [(x, .50, .20), (x * 1.04, .36, .23), (x * 1.08, .22, .21), (x * 1.1, .06, .18 + .03 * (i % 2))], .07, .09, ((1.3, .28, .22), (.35, 1.0, .5), (1.5, 1.15, .35))[i % 3], [fringe] * 4, r, (1, 0, 0), folds=.014)
    stand = pose(face=(-2, 0, 0), jaw=(4, 0, 0), hornR=(0, 0, -6), hornL=(0, 0, 6), fringe=(0, 0, 0))
    g.clip("idle", 2.0, clipseq(stand, (0, {}), (.5, pose(face=(-3, 6, 3), jaw=(6, 0, 0), hornR=(0, 0, -14), hornL=(0, 0, 14), fringe=(6, 0, 0))), (1, {})), True)
    move_cycle(g, "move", 1.4 / 4.0, lambda s, mid: mix(stand, pose(face=((3 * (1 if mid else -1)), 6 * s, 2 * s), fringe=(6 * s, 0, 0))))
    attack(g, 0, stand, pose(face=(-14, 0, 0), jaw=(10, 0, 0), hornR=(0, 0, -20), hornL=(0, 0, 20)), pose(face=(-6, 0, 0), jaw=(34, 0, 0), hornR=(0, 0, -30), hornL=(0, 0, 30)), pose(face=(2, 0, 0), jaw=(8, 0, 0)))
    attack(g, 1, stand, pose(face=(0, -26, 0), jaw=(8, 0, 0)), pose(face=(0, 0, 0), jaw=(24, 0, 0), fringe=(10, 0, 0)), pose(face=(0, 6, 0), jaw=(6, 0, 0)))
    down = pose(face=((-40, 0, 8), (0, -.1, 0)), jaw=(30, 0, 0), hornR=(0, 0, -60), hornL=(0, 0, 60))
    reactions(g, stand, pose(face=(0, 0, 0), jaw=(28, 0, 0), hornR=(0, 0, -30), hornL=(0, 0, 30)), pose(face=(-14, 0, 0), jaw=(20, 0, 0), hornR=(0, 0, -40), hornL=(0, 0, 40)), down, down)
    m.bake_ao(.4, 14, .85)
    return m, g


def living_lantern():
    """An iron storm lantern: a cast base, a bulging cage of bars with a few glass shards left in it, a face of flame inside, chains below and wire arms."""
    r = rng(101); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .6, 0), "root"); armR = B("armR", (-.2, 1.0, 0), "body"); armL = B("armL", (.2, 1.0, 0), "body")
    IR, DKI = (.50, .46, .50), (.30, .28, .32)
    Rc = lambda y: .21 + .075 * math.sin(math.pi * np.clip((y - .49) / .51, 0, 1)) ** .8
    m.lathe([(.10, .30), (.20, .31), (.27, .36), (.285, .42), (.255, .47), (.215, .485)], 16, "metal", IR, lump=lambda a, i: 1 + .02 * np.sin(6 * a), bone=body)
    m.tube(hring(.488, .225, .225, 20), .02, 6, "metal", (.7, .66, .7), 0, .06, 2, bone=body, caps=False)
    for k in range(12): a = k / 12 * 2 * math.pi; m.ball(.014, (math.sin(a) * .274, .395, math.cos(a) * .274), "metal", (.78, .74, .78), 1, bone=body)
    m.lathe([(.06, .48), (.075, .50), (.058, .52)], 10, "brass", BRASS, bone=body)
    # Cage: ten bars on the bulge, three hoops, a few jagged panes of glass still in the back.
    ys = np.linspace(.49, 1.0, 9)
    for k in range(10): a = k / 10 * 2 * math.pi + .1; m.tube([(math.sin(a) * Rc(y), y, math.cos(a) * Rc(y)) for y in ys], .0135, 5, "metal", IR if k % 2 else DKI, 0, .1, k, bone=body)
    for y in (.60, .75, .90): m.tube(hring(y, Rc(y) + .004, Rc(y) + .004, 20), .012, 5, "metal", (.62, .58, .62), 0, .08, int(y * 9), bone=body, caps=False)
    for k, (a, y, w, h) in enumerate(((math.pi + .3, .68, .10, .17), (math.pi - .5, .86, .10, .12), (math.pi + 1.4, .80, .09, .2), (math.pi - 1.3, .62, .09, .12))): m.box((w, h, .006), (math.sin(a) * (Rc(y) - .01), y, math.cos(a) * (Rc(y) - .01)), euler(0, math.degrees(a), 0), "snow", (.75, 1.1, 1.3), .002, .004, k, taper=.5, bone=body, solid=False)
    # Flame with a face; a curl of fire at the tip.
    fl = [(0, .50), (.075, .515), (.125, .57), (.14, .65), (.12, .75), (.085, .84), (.045, .91), (.012, .97)]
    m.lathe(fl, 14, "ember", (1.0, .55, .12), lump=lambda a, i: 1 + .06 * np.sin(3 * a + i), bone=body, solid=False); m.lathe([(x * .62, y + .02 * (i > 0)) for i, (x, y) in enumerate(fl)], 12, "glow", (1.6, 1.3, .7), bone=body, solid=False)
    m.tube([(0, .93, 0), (.02, .99, .0), (.055, 1.03, 0)], [.02, .012, .002], 5, "ember", (1.0, .55, .12), bone=body, solid=False)
    for s in (-1, 1): m.ball(.03, (s * .055, .69, .122), "finebark", (.12, .04, .02), 2, squash=(1.4, .7, .35), rot=euler(0, 0, s * 25), bone=body, solid=False)
    m.tube([(-.07, .585, .105), (-.04, .61, .125), (-.02, .575, .13), (0, .612, .134), (.02, .575, .13), (.04, .61, .125), (.07, .585, .105)], .008, 4, "finebark", (.12, .04, .02), bone=body, solid=False)
    # Cap, chimney and the bail.
    m.lathe([(.20, .99), (.255, 1.0), (.25, 1.03), (.19, 1.08), (.12, 1.115), (.075, 1.13)], 18, "metal", (.55, .5, .55), lump=lambda a, i: 1 + .02 * np.sin(5 * a), bone=body); m.lathe([(.055, 1.125), (.062, 1.16), (.095, 1.18), (.09, 1.195), (.04, 1.205)], 12, "metal", (.62, .58, .62), bone=body)
    m.tube(hring(1.005, .25, .25, 20), .014, 5, "brass", BRASS, 0, .06, 3, bone=body, caps=False)
    m.tube([(math.cos(a) * .135, 1.1 + math.sin(a) * .11, 0) for a in np.linspace(math.pi, 0, 9)], .013, 6, "metal", (.7, .66, .7), bone=body)
    for s in (-1, 1): m.ball(.022, (s * .135, 1.1, 0), "metal", (.7, .66, .7), 1, bone=body)
    # Chains hanging from the base, each ending in a weight.
    for a, b in (((-.1, .31, .08), (-.12, .09, .1)), ((.1, .31, .06), (.13, .12, .07)), ((0, .31, -.1), (.02, .07, -.12))): chain(m, v(*a), v(*b), .02, 5, .028, body); m.ball(.035, b, "metal", DKI, 2, squash=(1, 1.3, 1), bone=body)
    # Wire arms from the cap, ending in hooked claws.
    for s, b in ((-1, armR), (1, armL)):
        m.tube([(s * .22, .98, 0), (s * .34, .95, .02), (s * .45, .84, .07), (s * .48, .68, .12)], [.017, .015, .013, .011], 6, "metal", (.6, .56, .6), 0, .08, 3 + s, bone=b)
        for k in (-1, 0, 1): m.tube([(s * .48, .68, .12), (s * (.50 + .015 * k), .62, .15 + .03 * k), (s * (.50 + .03 * k), .58, .19 + .045 * k)], [.009, .007, .0015], 5, "metal", (.8, .76, .8), bone=b)
    stand = pose(armR=(-10, 0, -20), armL=(-10, 0, 20))
    g.clip("idle", 2.2, clipseq(stand, (0, {}), (.5, pose(body=((0, 0, 0), (0, .04, 0)), armR=(-6, 0, -26), armL=(-6, 0, 26))), (1, {})), True)
    move_cycle(g, "move", 1.4 / 3.2, lambda s, mid: mix(stand, pose(body=((3 * s, 0, 2 * s), (0, .04 if mid else 0, 0)), armR=(8 * s, 0, -20), armL=(-8 * s, 0, 20))))
    attack(g, 0, stand, pose(body=((-6, 0, 0), (0, -.06, 0)), armR=(20, 0, -24), armL=(20, 0, 24)), pose(body=((12, 0, 0), (0, .05, 0)), armR=(-30, 0, -20), armL=(-30, 0, 20)), pose(body=((4, 0, 0), (0, 0, 0))))
    attack(g, 1, stand, pose(body=((-4, 0, 0), (0, -.03, 0)), armR=(-20, 0, -40), armL=(-20, 0, 40)), pose(body=((0, 0, 0), (0, .1, 0)), armR=(-30, 0, -50), armL=(-30, 0, 50)), pose(body=((0, 0, 0), (0, .03, 0))))
    down = pose(body=((-30, 0, 26), (0, -.42, 0)), armR=(-40, 0, -60), armL=(-40, 0, 60))
    reactions(g, stand, pose(body=((-10, 0, 8), (0, -.03, 0)), armR=(-30, 0, -40), armL=(-30, 0, 40)), pose(body=((-16, 0, 14), (0, -.1, 0)), armR=(-20, 0, -50), armL=(-20, 0, 50)), down, down)
    m.bake_ao(.4, 12, .8)
    return m, g


def bread_golem():
    """Cracked loaves for a body, heat glowing in the cracks, plaited arms, a cottage-loaf head, flour, an apron and iron straps."""
    r = rng(111); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); hips = B("hips", (0, .95, 0), "root"); chest = B("chest", (0, 1.6, 0), "hips"); head = B("head", (0, 1.95, 0), "chest")
    armR = B("armR", (-.7, 1.75, 0), "chest"); foreR = B("foreR", (-.85, 1.1, .1), "armR"); armL = B("armL", (.7, 1.75, 0), "chest"); foreL = B("foreL", (.85, 1.1, .1), "armL")
    B("legR", (-.35, .9, 0), "hips"); shinR = B("shinR", (-.36, .4, 0), "legR"); B("legL", (.35, .9, 0), "hips"); shinL = B("shinL", (.36, .4, 0), "legL")
    CRUST, FLOUR, HEAT = np.array((1.2, .78, .42)), (1.6, 1.55, 1.42), (1.0, .52, .08)
    blobs = [("hips", (0, 1.10, 0), (0, 1.18, 0), .46, .46, (1.15, .9, 1.0)), ("hips", (0, 1.0, .12), (0, 1.05, .16), .30, .30), ("chest", (0, 1.72, -.04), (0, 1.82, -.06), .52, .46, (1.25, .95, .95)), ("chest", (0, 1.45, 0), (0, 1.3, 0), .40, .45), ("chest", (0, 2.0, -.35), (0, 1.95, -.4), .28, .25),
             ("armR", (-.72, 1.82, 0), (-.76, 1.74, 0), .32, .30), ("armL", (.72, 1.82, 0), (.76, 1.74, 0), .28, .26),
             ("head", (0, 1.98, .06), (0, 2.0, .06), .31, .29, (1.12, .85, 1.0)), ("head", (0, 2.27, 0), (0, 2.30, 0), .20, .19), ("head", (-.17, 2.12, .26), (.17, 2.12, .26), .055, .055),
             ("foreR", (-.88, .98, .16), (-.89, .90, .18), .25, .25, (1, .95, 1)), ("foreL", (.88, .98, .16), (.89, .90, .18), .22, .22, (1, .95, 1))]
    blobs += mirrored([("legL", (.35, 1.0, 0), (.36, .6, .02), .27, .22), ("shinL", (.36, .6, .02), (.36, .24, .04), .22, .19)])
    fb = Field(blobs, .06, [], .006, 10, 8)
    # Cracks in the crust: jagged chains of cuts laid on the skin, each glowing along its floor.
    cracks = []
    for p0, d in (((-.35, 2.05, .40), (.5, -.7, .2)), ((.30, 1.95, .40), (-.3, -.8, .2)), ((-.1, 1.4, .45), (.4, -.9, .1)), ((.28, 1.25, .42), (.2, -.9, 0)), ((-.3, 1.1, .40), (.1, -1, 0)), ((-.12, 2.30, .19), (.5, -.5, .5)), ((-.75, 2.0, .2), (.2, -.7, .4)), ((.7, 1.95, .2), (-.3, -.6, .4)), ((.35, .9, .27), (0, -1, .1)), ((-.35, .85, .27), (.1, -1, .1)), ((-.9, .98, .38), (.5, -.3, .2))):
        d = unit(d); raw = [np.array(p0) + d * .085 * i + r.normal(0, .03, 3) * (i > 0) for i in range(7)]; cracks.append(fb.snap(raw))
    carve = [(c[i], c[i + 1], .02, .02) for c in cracks for i in range(len(c) - 1)]
    eyec = [((s * .115, 2.04, .335), (s * .115, 2.04, .335), .06, .06) for s in (-1, 1)]; mouthc = [((x, 1.865 + .06 * (x / .15) ** 2, .315 - .03 * (x / .15) ** 2), (x, 1.865 + .06 * (x / .15) ** 2, .315 - .03 * (x / .15) ** 2), .028, .028) for x in np.linspace(-.15, .15, 9)]
    f = Field(blobs, .06, carve + eyec + mouthc, .006, 10, 8)

    def paint(P, N):
        fl = (np.clip(N[:, 1:2], 0, 1) ** 2) * (.55 + .45 * np.sin(P[:, 0:1] * 7 + P[:, 2:3] * 5 + P[:, 1:2] * 3)); c = (1 + fl * np.array([.35, 1.0, 2.3])) * (1 - .35 * np.clip(-N[:, 1:2], 0, 1))
        return c * np.where(near(f, P, carve, .05), np.array([.62, .5, .4]), 1.0) * np.where(near(f, P, eyec + mouthc, .02), np.array([.3, .25, .2]), 1.0)
    flesh(m, g, f, .052, "plaster", CRUST, 1.4, .06, paint)
    for c in cracks:
        y, x = c[:, 1].mean(), c[:, 0].mean(); cb = g["legL" if x > 0 else "legR"] if y < .95 else (foreL if x > 0 else foreR) if (y < 1.2 and abs(x) > .8) else (armL if x > 0 else armR) if (abs(x) > .6 and y > 1.6) else head if y > 2.1 else chest if y > 1.45 else hips
        m.tube(on(f, c), .011, 4, "ember", HEAT, bone=cb, caps=False, solid=False)
    for s in (-1, 1): eye(m, f, head, (s * .115, 2.04, .31), .042, HEAT, "ember", .5, s * 16, .3)
    m.tube(on(f, [(x, 1.865 + .06 * (x / .15) ** 2, .315 - .03 * (x / .15) ** 2) for x in np.linspace(-.15, .15, 9)]), .012, 4, "ember", (1.5, .9, .3), bone=head, caps=False, solid=False)
    # Plaited arms of dough, a scored fist at each end.
    plait(m, (-.72, 1.74, 0), (-.86, 1.14, .10), .10, .088, armR, CRUST * .95, seed=1, mat="plaster"); plait(m, (-.86, 1.14, .10), (-.89, .98, .16), .10, .08, foreR, CRUST, 3, 1.2, "plaster", 9, 4)
    plait(m, (.72, 1.74, 0), (.86, 1.14, .10), .085, .075, armL, CRUST * 1.05, seed=7, mat="plaster"); plait(m, (.86, 1.14, .10), (.89, .98, .16), .085, .07, foreL, CRUST, 3, 1.2, "plaster", 9, 10)
    # Iron straps holding the loaves together, with buckles and rivets.
    for y, rx, rz, b in ((1.0, .56, .50, hips), (1.36, .5, .48, chest), (1.82, .68, .5, chest)):
        wrap(m, f, b, hring(y, rx, rz, 26), .034, "metal", IRON, .022, int(y * 7), .03, 6)
        for a in (-.6, 0.9, 2.2): q = on(f, (math.sin(a) * rx, y, math.cos(a) * rz))[0]; m.ball(.026, q + f.grad(q[None])[0] * .04, "metal", (.85, .8, .85), 1, bone=b)
    m.box((.1, .12, .035), on(f, (.2, 1.0, .52))[0] + v(0, 0, .05), mat="brass", tint=BRASS, bevel=.01, bone=hips)
    # Flour: dust and drifts on the shoulders, hump and head, handprints on the apron.
    fur(m, g, f, [((-.7, 2.1, 0), .28), ((.7, 2.05, 0), .25), ((0, 2.3, -.3), .28), ((0, 2.58, 0), .16), ((0, 2.0, -.2), .35), ((-.9, 1.1, .2), .2), ((.9, 1.1, .2), .2)], lambda P: np.tile([0, -1, -.1], (len(P), 1)), 130, .09, .06, FLOUR, r, lift=.6, soft=.05)
    for k in range(14): q = on(f, (r.uniform(-.7, .7), r.uniform(1.0, 2.3), r.uniform(-.2, .45)))[0]; n = f.grad(q[None])[0]; m.ball(r.uniform(.04, .08), q, "plaster", FLOUR, 1, .01, k, (1, 1, .3), look(n), bone=chest if q[1] > 1.45 else hips)
    # Sackcloth apron with a tie and patches.
    cloth_strip(m, [(0, 1.62, .50), (0, 1.35, .58), (0, 1.05, .60), (0, .78, .56), (0, .62, .50)], .80, .92, (1.1, .95, .72), [chest, chest, hips, hips, hips], r, (1, 0, 0), folds=.04)
    m.tube(hring(1.02, .56, .52, 22), .028, 6, "cloth", (.75, .6, .42), 0, .1, 3, bone=hips, caps=False)
    m.box((.3, .26, .02), (.18, .90, .625), euler(0, 0, 4), "cloth", (.95, .8, .55), .005, bone=hips, solid=False); m.box((.12, .14, .01), (-.2, 1.2, .62), euler(0, 0, -10), "plaster", FLOUR, .004, bone=hips, solid=False)
    # Clogs on the feet.
    for s, b in ((-1, shinR), (1, shinL)):
        lx = s * .35; m.box((.36, .16, .5), (lx, .08, .12), euler(0, -s * 5, 0), "wood", OAK, .03, bone=b); m.box((.38, .04, .14), (lx, .13, .30), mat="metal", tint=IRON, bevel=.01, bone=b)
        for k in range(3): m.ball(.02, (lx - .1 + .1 * k, .17, .1), "metal", (.7, .66, .66), 1, bone=b)
    stand = pose(armR=(-14, 0, -10), foreR=(-20, 0, 0), armL=(-14, 0, 10), foreL=(-20, 0, 0), head=(4, 0, 0))
    g.clip("idle", 2.6, clipseq(stand, (0, {}), (.5, pose(chest=(2, 0, 0), head=(-4, -4, 0), armL=(-10, 0, 22))), (1, {})), True)

    def lumber(s, mid):
        return mix(stand, legs2(s, mid, 22, 36), pose(hips=((4 * s, 6 * s, 0), (0, -dip(.95, 22, mid), 0)), chest=(6, -6 * s, 0), armR=(24 * s, 0, -10), armL=(-24 * s, 0, 10)))
    move_cycle(g, "move", 1.4 / 3.0, lumber)
    attack(g, 0, stand, pose(chest=(-12, 0, 0), head=(-6, 0, 0), armR=(-160, 0, -18), foreR=(-20, 0, 0), armL=(-160, 0, 18), foreL=(-20, 0, 0)), pose(hips=((8, 0, 0), (0, -.08, .08)), chest=(34, 0, 0), head=(14, 0, 0), armR=(-84, 0, -12), foreR=(-30, 0, 0), armL=(-84, 0, 12), foreL=(-30, 0, 0)), pose(chest=(10, 0, 0), armR=(-40, 0, -12), armL=(-40, 0, 12)))
    attack(g, 1, stand, pose(chest=(0, -26, 0), armR=(0, 0, 70), foreR=(-40, 0, 0)), pose(chest=(0, 30, 0), armR=(0, 0, -96), foreR=(-10, 0, 0), armL=(-20, 0, 10)), pose(chest=(0, 6, 0), armR=(-20, 0, -30), foreR=(-10, 0, 0)))
    attack(g, 2, stand, pose(chest=(-10, 0, 0), armR=(0, 0, -50), armL=(0, 0, 50), foreR=(0, 0, 0), foreL=(0, 0, 0)), pose(chest=(-6, 0, 0), armR=(0, 0, -84), armL=(0, 0, 84), foreR=(0, 0, 0), foreL=(0, 0, 0)), pose(armR=(0, 0, -40), armL=(0, 0, 40)))
    down = pose(chest=(-72, 0, 14), hips=((-20, 0, 12), (0, -.75, 0)), head=(-30, 0, 30), armR=(-10, 0, -90), armL=(-10, 0, 90), legR=(-30, 0, 0), legL=(30, 0, 0))
    reactions(g, stand, pose(chest=(-16, 0, 6), head=(-14, 10, -8), armR=(-24, 0, -40), armL=(-10, 0, 40)), pose(chest=(-30, 0, 10), hips=(-14, 0, 6), head=(-20, 0, 14), armR=(-30, 0, -60), armL=(-20, 0, 50)), down, down)
    m.bake_ao(.6, 14, .9)
    return m, g


def bell_spirit():
    """A bronze bell tilted forward so its face looks out of the mouth: engraved bands, studs, canons on the crown and swept feathered wings."""
    r = rng(121); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); bell = B("bell", (0, .66, 0), "root"); wingR = B("wingR", (-.27, .76, -.02), "bell"); wingL = B("wingL", (.27, .76, -.02), "bell")
    Rb, C = euler(-50, 0, 0), v(0, .66, 0)
    t = Mesh(); outer = [(.455, -.455), (.46, -.43), (.435, -.395), (.385, -.335), (.335, -.25), (.29, -.14), (.26, -.02), (.24, .10), (.22, .21), (.185, .31), (.125, .375), (.05, .41), (0.0, .415)]
    Rof = lambda y: float(np.interp(y, [p[1] for p in outer], [p[0] for p in outer])); k = len(outer)
    tint = np.array([np.array(BRONZE) * (1 - w) + np.array((.75, 1.1, .95)) * w for w in np.linspace(0, 1, k) ** 3 * .6])
    t.lathe(outer, 26, "brass", tint, lump=lambda a, i: 1 + .012 * np.sin(5 * a + i), bone=bell)
    inner = [(0.0, .385), (.03, .38), (.09, .345), (.15, .295), (.19, .205), (.205, .10), (.225, -.02), (.25, -.14), (.295, -.25), (.34, -.335), (.39, -.395), (.425, -.43), (.435, -.455)]
    t.lathe(inner, 26, "brass", (.45, .30, .17), bone=bell)
    ring = lambda y, R, n=30, wave=0.0, ph=0: [(math.sin(a) * R, y + wave * math.sin(a * 9 + ph), math.cos(a) * R) for a in np.linspace(0, 2 * math.pi, n + 1)]
    RAISED = (1.6, 1.25, .62)
    t.tube(ring(-.455, .445), .024, 7, "brass", RAISED, 0, .05, 1, bone=bell, caps=False)
    for y, rr in ((-.395, .006), (-.345, .008), (-.275, .008), (-.19, .007), (.05, .008), (.15, .008), (.265, .008), (.33, .009)): t.tube(ring(y, Rof(y) + .006), rr * 1.6, 5, "brass", RAISED, 0, .06, int(y * 50), bone=bell, caps=False)
    t.tube(ring(-.235, Rof(-.235) + .006, 60, .016, 0), .008, 5, "brass", RAISED, bone=bell, caps=False); t.tube(ring(-.105, Rof(-.105) + .006, 60, .014, 2), .007, 5, "brass", (1.45, 1.1, .55), bone=bell, caps=False)
    for i in range(30):
        a = i / 30 * 2 * math.pi; y = -.31; R = Rof(y) + .004; t.merge(Mesh().box((.026, .02 + .016 * ((i * 7) % 3), .008), (0, 0, 0), euler(0, 0, 0), "brass", RAISED, .002), euler(0, math.degrees(a), 0), (math.sin(a) * R, y, math.cos(a) * R), bone=bell)
    for i in range(8): a = i / 8 * 2 * math.pi + .2; y = .20; t.ball(.019, (math.sin(a) * (Rof(y) + .006), y, math.cos(a) * (Rof(y) + .006)), "brass", RAISED, 1, bone=bell)
    t.lathe([(.05, .405), (.07, .425), (.055, .455), (.0, .465)], 12, "brass", BRONZE, bone=bell)
    for k_ in range(3):
        ang = k_ * 2 * math.pi / 3 + .3; t.tube([(math.cos(ang) * .085 * math.cos(q), .43 + .095 * math.sin(q), math.sin(ang) * .085 * math.cos(q)) for q in np.linspace(0, math.pi, 9)], .017, 6, "brass", np.array(BRONZE) * .9, 0, .05, k_, bone=bell)
    t.tube([(0, .5, 0), (0, .56, 0)], .02, 6, "metal", (.5, .46, .5), bone=bell); t.tube([(math.cos(a) * .05, .59 + math.sin(a) * .045, 0) for a in np.linspace(0, 2 * math.pi, 12)], .012, 5, "metal", (.5, .46, .5), bone=bell, caps=False)
    # The face in the mouth: a bronze visage on a clapper stem, looking out along the bell's axis.
    fbl = [("bell", (0, -.255, 0), (0, -.27, 0), .25, .24, (1, .38, 1)), ("bell", (-.13, -.325, .09), (.13, -.325, .09), .04, .04), ("bell", (0, -.325, .02), (0, -.37, -.03), .035, .05), ("bell", (-.14, -.31, -.065), (-.14, -.31, -.065), .07, .07), ("bell", (.14, -.31, -.065), (.14, -.31, -.065), .07, .07), ("bell", (0, -.31, -.15), (0, -.32, -.15), .075, .065)]
    cv = [((s * .1, -.345, .05), (s * .1, -.345, .05), .045, .045) for s in (-1, 1)] + [((-.1, -.36, -.095), (.1, -.36, -.095), .028, .028)]
    ff = Field(fbl, .025, cv, .003, 16, 3)
    flesh(t, g, ff, .018, "brass", (1.35, 1.02, .55), 1.4, .03, lambda P, N: np.where(near(ff, P, cv[:2], .03), np.array([.35, .3, .3]), np.where(near(ff, P, cv[2:], .02), np.array([.3, .25, .2]), 1.0)))
    for s in (-1, 1):
        eye(t, ff, bell, (s * .1, -.345, .05), .036, (1.3, 1.1, .8), "glow", .5, s * 14)
        t.tube([(s * .17, -.37, .115), (s * .11, -.385, .125), (s * .04, -.375, .11)], [.011, .016, .009], 5, "brass", RAISED, bone=bell)
    t.tube(on(ff, [(x, -.36, -.095) for x in np.linspace(-.1, .1, 7)]), .01, 4, "ember", (1.0, .52, .08), bone=bell, caps=False, solid=False)
    t.tube([(0, .38, 0), (0, .0, 0), (0, -.17, 0)], .03, 8, "metal", (.5, .46, .5), bone=bell)
    m.merge(t, Rb, C, bone=bell)
    # Wings of layered feathers swept back from the shoulders.
    wb = mirrored([("wingL", (.27, .76, -.02), (.34, .79, -.06), .07, .06), ("wingL", (.34, .79, -.06), (.44, .82, -.10), .06, .04)]); wf = Field(wb, .03, [], .002, 20, 2)
    flesh(m, g, wf, .02, "finecloth", (1.35, 1.25, 1.1), 1.8, .03)
    FE = np.array((1.45, 1.35, 1.2))
    for s, b in ((-1, wingR), (1, wingL)):
        for row in range(3):
            for i in range(5): x = .29 + .035 * i + .01 * row; feather(m, (s * x, .80 - .008 * row, -.04 - .02 * row), (s * (.7 - .12 * row), .08, -.7 - .2 * row), .12 + .012 * i - .01 * row, .035, FE * (1.0 - .06 * row), b, .1, row * 7 + i)
        for i in range(6): x = .30 + .028 * i; feather(m, (s * x, .78, -.07), (s * .6, .02, -1), .24 - .01 * i, .04, FE * .92, b, .14, 20 + i)
        for i in range(7): a = .5 + .13 * i; feather(m, (s * .43, .81, -.10), (s * math.cos(a), .06, -math.sin(a)), .30 - .012 * i, .036, FE * (1 - .035 * i), b, .16, 40 + i)
    stand = pose(wingR=(0, 0, -8), wingL=(0, 0, 8))
    g.clip("idle", 2.0, clipseq(stand, (0, {}), (.5, pose(bell=((0, 0, 4), (0, .03, 0)), wingR=(0, 0, -22), wingL=(0, 0, 22))), (1, {})), True)
    move_cycle(g, "move", 1.4 / 4.2, lambda s, mid: mix(stand, pose(bell=((0, 0, 6 * s), (0, .03 if mid else 0, 0)), wingR=(0, 0, -(30 if mid else -10)), wingL=(0, 0, 30 if mid else -10))))
    attack(g, 0, stand, pose(bell=((0, 0, -14), (0, 0, 0)), wingR=(0, 0, -10), wingL=(0, 0, 10)), pose(bell=((0, 0, 16), (0, 0, 0)), wingR=(0, 0, -4), wingL=(0, 0, 4)), pose(bell=((0, 0, 0), (0, 0, 0))))
    attack(g, 1, stand, pose(bell=((0, 0, 0), (0, .04, 0)), wingR=(0, 0, -14), wingL=(0, 0, 14)), pose(bell=((0, 0, 0), (0, .08, 0)), wingR=(0, 0, 80), wingL=(0, 0, -80)), pose(bell=((0, 0, 0), (0, .02, 0)), wingR=(0, 0, 30), wingL=(0, 0, -30)))
    attack(g, 2, stand, pose(bell=((-10, 0, 0), (0, 0, 0))), pose(bell=((14, 0, 0), (0, 0, 0))), pose(bell=((0, 0, 0), (0, 0, 0))), extra=[(.56, pose(bell=((-14, 0, 0), (0, 0, 0)))), (.62, pose(bell=((8, 0, 0), (0, 0, 0))))])
    down = pose(bell=((-70, 0, 20), (0, -.24, 0)), wingR=(0, 0, -80), wingL=(0, 0, 80))
    reactions(g, stand, pose(bell=((0, 0, 18), (0, 0, 0)), wingR=(0, 0, -30), wingL=(0, 0, 30)), pose(bell=((-30, 0, 16), (0, -.06, 0)), wingR=(0, 0, -50), wingL=(0, 0, 50)), down, down)
    m.bake_ao(.4, 14, .85)
    return m, g


def ring_xy(c, R, n=24):
    """Points on a circle of radius R in the XY plane about c (a wheel facing +Z)."""
    return [(c[0] + R * math.cos(a), c[1] + R * math.sin(a), c[2]) for a in np.linspace(0, 2 * math.pi, n + 1)]


def cartwheel(m, c, R, bone, r):
    """Oak rim, iron tyre, eight spokes and a hub, facing +Z."""
    m.tube(ring_xy(c, R), .05, 8, "wood", OAK, 0, 0, 0, caps=False, bone=bone)
    m.tube(ring_xy(c, R * 1.02), .018, 6, "metal", IRON, 0, 0, 0, caps=False, bone=bone)
    for i in range(8):
        a = i / 8 * 2 * math.pi + .2
        m.tube([(c[0], c[1], c[2] + .01), (c[0] + R * math.cos(a), c[1] + R * math.sin(a), c[2] + .01)], [.02, .018], 5, "wood", OAK, bone=bone, caps=False)
    m.ball(.1, (c[0], c[1], c[2] + .02), "metal", IRON, sub=3, bone=bone)




ASSETS = {
    "pitchfork": pitchfork, "apple_spirit": apple_spirit, "hay_golem": hay_golem, "crow": crow,
    "festival_puppet": festival_puppet, "animated_mask": animated_mask, "living_lantern": living_lantern,
    "bread_golem": bread_golem, "bell_spirit": bell_spirit,}
