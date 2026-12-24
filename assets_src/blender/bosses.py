"""The five bosses, built on the body kit: Harvest Warden, Festival King, Hollow Stag, Keeper of Seasons, Winter Crown.

Origin on the ground (the Keeper's origin is the simulation's hover point), facing +Z, the creature's right at -X.
Clips: `idle` and `move` loop; `attack_N` lasts 3 (wind-up [0,1], strike [1,2], recovery [2,3]) in the order of the
simulation's attack list; `stagger`, `rise`, `death` and `transform` last 1.
"""
from kit import *
from creatures import seq, mix, cloth_strip, straw_tuft, limb, T1, T2
import nature

I = np.eye(3)
OAK, STRAW, IRON, BRASS = (.80, .60, .44), (1.6, 1.2, .56), (.62, .56, .56), (1.45, 1.0, .42)
BURLAP, RED, GOLD, EYE = (1.18, .94, .66), (1.12, .24, .20), (1.3, 1.0, .40), (1.5, .72, .12)


# ------------------------------------------------------------------ shared helpers

def pose(**k): return k


def clipseq(base, *steps):
    """Each (time, pose) step is laid over `base`, so a bone that is not posed keeps its stance."""
    return seq(*[(t, mix(base, p)) for t, p in steps])


def move_cycle(g, name, length, pose_of):
    """One gait cycle; `pose_of(side, mid)` gives the pose with the side's leg forward (+1 right, -1 left)."""
    g.clip(name, length, seq((0, pose_of(1, False)), (.25, pose_of(1, True)), (.5, pose_of(-1, False)), (.75, pose_of(-1, True)), (1, pose_of(1, False))), True)


def attack(g, i, base, wind, strike, recover, extra=()):
    """Three units: a large readable wind-up, the strike, recovery back to `base`."""
    g.clip(f"attack_{i}", 3, clipseq(base, *([(0, base), (T1 * .7, wind), (T1, wind), (.5, strike)] + list(extra) + [(T2, recover), (1, base)])))


def reactions(g, base, stagger, fall, fall_end, get_up):
    g.clip("stagger", 1, clipseq(base, (0, {}), (.25, stagger), (1, {})))
    g.clip("rise", 1, clipseq(base, (0, get_up), (1, {})))
    g.clip("death", 1, clipseq(base, (0, {}), (.3, fall), (1, fall_end)))


def sym(mid, sides): return list(mid) + mirrored(sides)


def shadow(f, k=.16, reach=.06):
    """Paint: dark where the skin lies against a carved hollow."""
    return lambda P, N: 1 - (1 - k) * np.clip(1 - np.min([f.one(P, (None, *q)) for q in f.carve], 0) / reach, 0, 1)[:, None]


def hoop(m, bone, c, rx, rz, r, mat="metal", tint=IRON, n=26, ph=0.0, wob=0.0):
    """A closed ring round a vertical axis."""
    c = np.asarray(c, float)
    m.tube([c + v(math.sin(a) * rx, wob * math.sin(3 * a + ph), math.cos(a) * rz) for a in np.linspace(0, 2 * math.pi, n + 1)], r, 6, mat, tint, bone=bone, caps=False)


def band(m, bone, c, d, R, r=.03, mat="metal", tint=IRON, n=16, flat=1.0):
    """A ring round a limb: centre c, axis d."""
    X = frame(d); c = np.asarray(c, float)
    m.tube([c + X[:, 0] * math.cos(t) * R * flat + X[:, 2] * math.sin(t) * R for t in np.linspace(0, 2 * math.pi, n + 1)], r, 6, mat, tint, bone=bone, caps=False)


def digit(m, bone, p0, steps, radii, mat="wood", tint=OAK, sides=6):
    """A finger, claw or peg: a tube that bends by each step in turn."""
    pts = [np.asarray(p0, float)]
    for s_ in steps: pts.append(pts[-1] + np.asarray(s_, float))
    m.tube(pts, radii, sides, mat, tint, bone=bone)


def eye(m, bone, p, r, tint=EYE, mat="glow", sq=(1.3, .7, .5), tilt=0.0):
    m.ball(r, p, mat, tint, 2, squash=sq, rot=euler(0, 0, tilt), bone=bone, solid=False)


def ribbon(m, path, widths, up, mat, tint, bone, edge=None, twist=0.0):
    """A flat double-sided blade or banner following `path`, `widths` across along `up`."""
    P = np.asarray(path, float); k = len(P); w = np.broadcast_to(np.asarray(widths, float), (k,)); t = unit(np.gradient(P, axis=0)); up = unit(np.asarray(up, float)); n = unit(np.cross(t, up))
    A = P + up * (w / 2)[:, None]; Bt = P - up * (w / 2)[:, None]; V = np.concatenate([A, Bt]); N = np.concatenate([n, n]); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    U = np.concatenate([np.stack([L, np.zeros(k)], 1), np.stack([L, w], 1)]); F = np.array([f for i in range(k - 1) for f in ([i, i + 1, k + i], [i + 1, k + i + 1, k + i])])
    c = np.tile(np.asarray(tint, float), (2 * k, 1)); c[:k] *= .62; c[k:] *= 1.15
    m.add(V, N, U, F, mat, c, bone=bone); m.add(V, -N, U, F[:, ::-1], mat, c * .8, bone=bone)
    if edge is not None: m.tube(A, edge[0], 6, mat, np.asarray(tint) * .8, bone=bone, caps=False)


def wheel(m, c, R, bone, rot, n_spokes=12, broken=(3, 8), tyre_gap=(2.4, 3.0), wood=OAK, seed=0):
    """A cartwheel in the XY plane turned by `rot`: felloes, a broken iron tyre, spokes, a nave and a rusted axle cap."""
    c = np.asarray(c, float); P = lambda x, y, z=0.0: c + rot @ v(x, y, z); r = rng(seed)
    for i in range(8):
        a0, a1 = i / 8 * 2 * math.pi, (i + 1.12) / 8 * 2 * math.pi
        m.tube([P(R * math.cos(a), R * math.sin(a)) for a in np.linspace(a0, a1, 6)], .075, 7, "wood", np.array(wood) * (.9 + .12 * (i % 3)), bone=bone, oval=1.35, seed=i)
    arc = [a for a in np.linspace(0, 2 * math.pi, 40) if not (tyre_gap[0] < a < tyre_gap[1])]
    m.tube([P(R * 1.02 * math.cos(a), R * 1.02 * math.sin(a), .0) for a in arc], .03, 6, "metal", IRON, bone=bone, caps=False, oval=2.0)
    for i in range(n_spokes):
        a = i / n_spokes * 2 * math.pi + .15; L = R - .05 if i not in broken else R * .55
        pts = [P(.16 * math.cos(a), .16 * math.sin(a), .02), P(L * .5 * math.cos(a), L * .5 * math.sin(a), .02), P(L * math.cos(a), L * math.sin(a), .0)]
        m.tube(pts, [.06, .05, .03 if i not in broken else .012], 7, "wood", np.array(wood) * (1.0 + .1 * r.normal()), bone=bone)
    m.lathe([(.2, -.12), (.23, -.08), (.23, .1), (.2, .15), (.1, .19), (.001, .2)], 14, "wood", np.array(wood) * 1.05, at=c, rot=rot @ euler(90, 0, 0), bone=bone)
    for z in (-.1, .12): m.tube([P(.22 * math.cos(a), .22 * math.sin(a), z) for a in np.linspace(0, 2 * math.pi, 15)], .028, 6, "metal", IRON, bone=bone, caps=False)
    m.ball(.07, P(0, 0, .2), "metal", (.5, .42, .36), 2, bone=bone)
    for k in range(6): m.ball(.022, P(R * 1.02 * math.cos(k * 1.1 + .3), R * 1.02 * math.sin(k * 1.1 + .3), .05), "metal", IRON, 1, bone=bone)


# ------------------------------------------------------------------ the Harvest Warden

def harvest_warden():
    r = rng(131); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("hips", (0, 2.0, 0), "root"); B("chest", (0, 2.85, .05), "hips"); B("neck", (0, 4.0, .2), "chest"); B("head", (0, 4.3, .3), "neck"); B("hat", (0, 4.55, .3), "head")
    B("scarf0", (.15, 3.95, -.1), "neck"); B("scarf1", (.4, 3.9, -.7), "scarf0"); B("scarf2", (.65, 3.5, -1.4), "scarf1"); B("scarf3", (.7, 2.9, -2.0), "scarf2")
    for s, x in (("R", -1), ("L", 1)):
        B("arm" + s, (x * 1.15, 3.8, 0), "chest"); B("fore" + s, (x * 1.5, 2.85, .1), "arm" + s); B("hand" + s, (x * 1.58, 2.05, .3), "fore" + s)
        B("thigh" + s, (x * .55, 2.0, 0), "hips"); B("shin" + s, (x * .6, 1.0, .05), "thigh" + s); B("foot" + s, (x * .6, .22, 0), "shin" + s)
    B("scythe", (-1.6, 2.05, .3), "handR"); B("wheel", (1.55, 3.7, .42), "armL"); B("heart", (0, 3.3, .2), "chest"); B("kilt0", (0, 2.2, 0), "hips"); B("kilt1", (0, 1.5, 0), "kilt0")
    c, h_, k_, hat = g["chest"], g["hips"], g["head"], g["hat"]
    # Burlap body stuffed with straw: pelvis, barrel belly, a hunched chest with a hollow in front for the lantern heart, yoke, trousers and arms.
    mid = [("hips", (0, 2.0, 0), (0, 2.25, .02), .62, .60, (1.25, 1, .95)), ("hips", (0, 2.4, .12), (0, 2.8, .14), .60, .62, (1.12, 1, 1)), ("chest", (0, 2.85, 0), (0, 3.55, .05), .64, .72, (1.2, 1, .98)), ("chest", (-.62, 3.85, -.02), (.62, 3.85, -.02), .36, .36), ("chest", (0, 3.9, -.22), (0, 3.98, -.25), .52, .46), ("neck", (0, 3.95, .14), (0, 4.12, .25), .28, .25)]
    sides = [("thighL", (.55, 2.0, 0), (.6, 1.08, .05), .40, .31), ("shinL", (.6, 1.08, .05), (.6, .3, .02), .31, .24), ("armL", (1.08, 3.82, 0), (1.5, 2.9, .1), .36, .29), ("foreL", (1.5, 2.9, .1), (1.58, 2.2, .3), .29, .23), ("handL", (1.58, 2.1, .3), (1.6, 1.88, .38), .27, .24)]
    f = Field(sym(mid, sides), .09, [((0, 3.3, .52), (0, 3.3, .52), .5, .5)], .014, 6, 3); sh = shadow(f, .2, .07)
    flesh(m, g, f, .07, "cloth", BURLAP, 1.2, .1, lambda P, N: sh(P, N) * (.62 + .38 * np.clip((P[:, 1:2] + .3) / 3.0, 0, 1)) * (1 - .3 * np.clip(np.sin(P[:, 0:1] * 5.1 + P[:, 1:2] * 2.3) * np.sin(P[:, 2:3] * 4.7 - P[:, 1:2] * 3.1), 0, 1)))
    down = lambda P: np.tile([0, -1, .3], (len(P), 1))
    fur(m, g, f, [((x, 4.0, .1), .5) for x in (-.9, .9)] + [((0, 4.0, .3), .35), ((0, 2.65, .7), .4), ((-.6, 2.5, .4), .3), ((.6, 2.5, .4), .3), ((-.6, 1.5, .3), .4), ((.6, 1.5, .3), .4), ((-1.55, 2.3, .3), .3), ((1.6, 2.3, .35), .3), ((-.6, .55, .2), .3), ((.6, .55, .2), .3)], down, 520, .36, .13, STRAW, r, lift=.5, soft=.1)
    # Ribcage of plough beams over the stuffing, open at the front so the heart shows; barrel staves hooped round the belly.
    for i, (y, ax, az) in enumerate(((2.85, .9, .78), (3.07, .95, .8), (3.29, .95, .8), (3.51, .92, .78), (3.73, .86, .70), (3.93, .66, .56))):
        for s in (-1, 1): m.tube([v(s * math.sin(a) * ax, y - .22 * (1 - a / 3.0), .05 + math.cos(a) * az) for a in np.linspace(.3, 2.9, 12)], np.linspace(.065, .05, 12), 8, "wood", np.array(OAK) * (1.0 + .08 * ((i + s) % 3)), 0, .05, i * 2 + s, oval=1.3, bone=c)
    m.beam((0, 2.3, -.7), (0, 4.1, -.88), .22, .17, "wood", np.array(OAK) * 1.1, bevel=.03, bone=c); m.box((.08, .95, .5), (0, 3.2, -1.02), euler(-30, 0, 0), mat="metal", tint=IRON, bevel=.015, bone=c)
    for s in (-1, 1):
        m.tube([v(s * .22, 3.7, -.85), v(s * .45, 4.0, -1.15), v(s * .75, 4.5, -1.3), v(s * .95, 4.85, -1.2), v(s * 1.0, 5.05, -1.0)], [.12, .11, .09, .08, .07], 8, "wood", np.array(OAK) * 1.15, 0, .05, 3 + s, bone=c); m.tube([v(s * 1.0, 5.05, -1.0), v(s * 1.0, 5.07, -.7)], .06, 6, "wood", OAK, bone=c)
    for i, a0 in enumerate(range(-90, 90, 20)): plate(m, h_, (0, 2.55, .1), I, (.66, .62, .64), (a0 + 1, a0 + 19), (-48, 46), "wood", np.array(OAK) * (.85 + .1 * (i % 3)), .022, .014, (4, 6), ridge=.02, seed=i, rivets=2)
    for i, a0 in enumerate(range(100, 260, 40)): plate(m, h_, (0, 2.55, .1), I, (.66, .62, .64), (a0 + 1, a0 + 39), (-48, 46), "wood", np.array(OAK) * (.8 + .1 * (i % 3)), .022, .014, (4, 6), seed=20 + i)
    for y in (2.12, 2.55, 2.98): q = math.sqrt(1 - ((y - 2.55) / .62) ** 2); hoop(m, h_, (0, y, .1), .66 * q + .03, .64 * q + .03, .03, "metal", IRON, ph=y)
    # The lantern heart: an iron cage on a chain, glowing through the ribs.
    hb = g["heart"]; chain(m, v(0, 3.8, .3), v(0, 3.5, .26), .04, 4, .025, hb); m.lathe([(.2, 3.1), (.21, 3.13), (.18, 3.17), (.001, 3.18)], 12, "metal", IRON, at=(0, 0, .22), bone=hb); m.lathe([(.2, 3.44), (.2, 3.48), (.12, 3.54), (.03, 3.58)], 12, "metal", IRON, at=(0, 0, .22), bone=hb)
    m.ball(.19, (0, 3.3, .22), "glow", (1.6, 1.0, .35), 2, bone=hb, solid=False); m.ball(.27, (0, 3.3, .22), "ember", (1.3, .6, .12), 2, squash=(1, 1.1, 1), bone=hb, solid=False)
    for k in range(6): a = k * math.pi / 3; m.tube([v(math.sin(a) * .21, 3.14, .22 + math.cos(a) * .21), v(math.sin(a) * .22, 3.48, .22 + math.cos(a) * .22)], .014, 5, "metal", IRON, bone=hb)
    for k in range(9): a = k / 9 * 2 * math.pi; straw_tuft(m, (math.cos(a) * .46, 3.3 + math.sin(a) * .46, .7), (math.cos(a), math.sin(a) * .8 + .1, .6), .3, 3, r, c, .5, .1)
    # Kilt of torn burlap, open at the front over a plough share.
    robe(m, g, [("hips", (0, 2.4, 0), .8, .7), ("hips", (0, 2.1, 0), .92, .8), ("kilt0", (0, 1.7, 0), 1.08, .92), ("kilt1", (0, 1.25, 0), 1.12, .96)], "cloth", np.array(BURLAP) * .7, 8, .05, 60, .12, (0, 38), seed=3, scale=1.2)
    m.box((.9, .9, .08), (0, 1.7, .72), euler(-10, 0, 180), mat="metal", tint=IRON, bevel=.02, taper=.3, bone=h_)
    # Head: a shadowed sack with a glowing glare under the hat, stitched mouth, wooden brows.
    fh = Field([("head", (0, 4.3, .28), (0, 4.32, .34), .40, .38, (1, 1.08, 1)), ("head", (0, 4.24, .66), (0, 4.18, .72), .08, .06), ("neck", (0, 4.02, .25), (0, 4.14, .28), .2, .24)] + [], .05, [((s * .27, 4.43, .60), (s * .1, 4.35, .68), .065, .085) for s in (-1, 1)] + [((-.2, 4.04, .62), (0, 4.09, .66), .04, .05), ((0, 4.09, .66), (.2, 4.04, .62), .05, .04)], .008, 12, 5); sh2 = shadow(fh, .12, .05)
    flesh(m, g, fh, .03, "cloth", np.array(BURLAP) * .72, 2.0, .05, sh2)
    for s in (-1, 1):
        eye(m, k_, (s * .17, 4.38, .62), .09, EYE, "glow", (1.3, .75, .5), s * -24); m.beam((s * .36, 4.55, .56), (s * .07, 4.44, .68), .06, .05, "wood", (.5, .34, .22), bevel=.012, bone=k_)
    for x in np.linspace(-.17, .17, 8): y = 4.09 - 1.25 * x * x; m.tube([v(x, y + .07, .66 - .6 * x * x), v(x + .015, y - .07, .66 - .6 * x * x)], .013, 5, "finebark", (.18, .12, .1), bone=k_, solid=False)
    for p in (v(-.08, 4.27, .78), v(.09, 4.15, .72)): m.tube([p + v(0, .05, 0), p - v(0, .05, 0)], .01, 5, "finebark", (.2, .14, .1), bone=k_, solid=False)
    # The hat: huge, ragged straw, tilted, banded in red, with a crown dented by years of weather.
    Rh = euler(-10, 0, -9); ph = lambda p: v(0, 4.55, .3) + Rh @ p; prof = [(.125, 1.862), (.20, 1.868), (.285, 1.842), (.345, 1.800), (.350, 1.808), (.285, 1.856), (.20, 1.886), (.13, 1.892)]
    m.lathe([(a * 2.7, (b - 1.862) * 2.2) for a, b in prof], 44, "straw", (1.4, 1.02, .5), at=v(0, 4.55, .3), rot=Rh, lump=lambda a, i: 1 + (.07 * np.sin(5 * a + 1) + .05 * np.sin(11 * a) + .03 * np.sin(23 * a)) * (i >= 2), uscale=4, bone=hat)
    m.tube([ph(v(.01 * i, y, -.03 * i)) for i, y in enumerate((-.05, .07, .17, .27, .36, .43, .47))], [.43, .42, .39, .33, .26, .18, .07], 16, "straw", (1.45, 1.05, .52), 2, .1, 5, bone=hat)
    m.tube([ph(v(math.sin(a) * .44, .1, math.cos(a) * .44)) for a in np.linspace(0, 6.283, 25)], .05, 7, "cloth", RED, 3, .08, 2, bone=hat, caps=False)
    for i in range(34): a = i / 34 * 2 * math.pi; d = v(math.sin(a), -.25, math.cos(a)); q = ph(d * .95 * (1 + .05 * math.sin(5 * a + 1)) * v(1, 0, 1)); m.card(q, np.cross(d, v(0, 1, 0)) * .22, d * .38 * r.uniform(.6, 1.2), "straw_fringe", (1.4, 1.02, .5), .95, normal=unit(v(0, 1, 0) + d * .4), uv=(0, 1, .4, .3), bone=hat)
    straw_tuft(m, ph(v(.03, .55, -.05)), (.2, 1, -.1), .4, 8, r, hat, .5, .12)
    # Scarf: thick wraps round the neck and a torn tail streaming behind.
    for kk in (0, 1): hoop(m, g["neck"], (0, 3.93 + .1 * kk, .2), .40 - .02 * kk, .38 - .02 * kk, .105 - .014 * kk, "cloth", np.array(RED) * (1 - .1 * kk), ph=kk, wob=.03)
    m.ball(.14, (.34, 3.95, .42), "cloth", RED, 2, bone=g["neck"])
    sc = [g["scarf0"], g["scarf1"], g["scarf2"], g["scarf3"]]; pth = [(.2, 3.96, -.1), (.3, 3.92, -.45), (.45, 3.8, -.9), (.62, 3.55, -1.35), (.72, 3.2, -1.75), (.76, 2.8, -2.1), (.72, 2.35, -2.35), (.6, 1.95, -2.5)]
    cloth_strip(m, pth, .5, .95, RED, sc, r, (1, 0, .1), folds=.05); cloth_strip(m, [p_ + v(-.35, -.1, .05) for p_ in pth[:6]], .3, .5, np.array(RED) * .82, sc[:3] + sc[2:], r, (1, 0, .1), folds=.04)
    # Right arm: shoulder lames of barrel staves, iron cuffs and a fist round the scythe's snath. Left arm: a wheel for a shoulder, a plank brace and a pegged fist.
    for i in range(3): plate(m, g["armR"], (-1.22 + .02 * i, 3.78 - .17 * i, 0), euler(0, 0, 14 + 8 * i), (.56 - .04 * i, .34, .5 - .03 * i), (0, 360), (-8, 62), "wood", np.array(OAK) * (1.0 - .08 * i), .022, .015, (10, 4), flare=.1, rivets=4 if i == 0 else 0, seed=40 + i)
    band(m, g["armR"], (-1.3, 3.3, .04), (-.2, -1, .05), .38, .035); band(m, g["foreR"], (-1.52, 2.62, .15), (-.1, -1, .25), .31, .035); band(m, g["foreR"], (-1.57, 2.35, .22), (-.1, -1, .25), .29, .035)
    for i, y in enumerate((2.08, 2.2, 2.32, 2.44)): m.tube([v(-1.62 + .13 * math.cos(a), y - .01 * a, .33 + .13 * math.sin(a)) for a in np.linspace(-.5, 3.4, 8)], .05, 7, "fineleather", (.55, .34, .24), bone=g["handR"])
    sn = [v(-1.5 - .09 * t, .9 + 4.2 * t, .3 - .16 * t + .05 * math.sin(t * 5)) for t in np.linspace(0, 1, 9)]; m.tube(sn, np.linspace(.075, .06, 9), 8, "wood", np.array(OAK) * 1.15, 0, .04, 4, bone=g["scythe"])
    for q in (sn[1], sn[4], sn[7]): band(m, g["scythe"], q, (0, 1, 0), .085, .02)
    top = sn[-1]; m.lathe([(.11, -.1), (.12, 0), (.1, .09), (.06, .14)], 10, "metal", IRON, at=top - v(0, .02, 0), bone=g["scythe"])
    blade = [top + v(*q) for q in ((0, 0, 0), (-.5, .0, .28), (-.95, -.05, .75), (-1.2, -.1, 1.3), (-1.25, -.15, 1.85), (-1.2, -.2, 2.2))]
    ribbon(m, blade, [.5, .5, .44, .34, .2, .03], (0, 1, 0), "metal", np.array((.9, .86, .86)), g["scythe"], edge=(.032,))
    for q in blade[1:5]: m.ball(.025, q + v(0, .22, 0), "metal", IRON, 1, bone=g["scythe"])
    a_ = g["armL"]; wheel(m, (1.55, 3.7, .42), .75, g["wheel"], euler(0, 28, 0), seed=3)
    m.beam((1.5, 2.9, .4), (1.6, 2.2, .5), .16, .1, "wood", np.array(OAK) * 1.1, bevel=.03, bone=a_); band(m, g["foreL"], (1.54, 2.65, .17), (.08, -1, .25), .33, .035); band(m, g["foreL"], (1.57, 2.38, .25), (.08, -1, .25), .31, .035)
    for q in ((1.1, 3.82, .3), (1.62, 3.0, .26)): m.ball(.06, q, "metal", IRON, 1, bone=a_)
    for j, (dx, dz) in enumerate(((-.17, .1), (-.06, .16), (.06, .17), (.17, .1))): digit(m, g["handL"], v(1.6 + dx, 1.78, .38 + dz * .6), [v(dx * .2, -.2, dz * .6), v(dx * .15, -.18, dz * .7 + .06), v(0, -.1, .09)], [.075, .065, .05, .02])
    digit(m, g["handL"], v(1.42, 2.0, .4), [v(-.12, -.1, .12), v(-.05, -.12, .1)], [.07, .06, .02])
    for q in ((1.2, 2.2, .15), (1.55, 3.4, -.05)): straw_tuft(m, q, (.4, -.2, .2), .26, 4, r, a_, .5, .1)
    # Legs: barrel-stave greaves over the burlap, iron knees, great planked boots.
    for s, x in (("R", -1), ("L", 1)):
        T_, S_, F_ = g["thigh" + s], g["shin" + s], g["foot" + s]
        plate(m, T_, (x * .58, 1.6, .08), I, (.42, .62, .34), (-75, 75), (-45, 45), "wood", np.array(OAK) * 1.05, .022, .016, (6, 6), ridge=.02, rivets=5, seed=60 + (x > 0)); band(m, T_, (x * .57, 1.75, .02), (0, 1, 0), .42, .032, flat=.9)
        m.ball(.3, (x * .6, 1.03, .1), "metal", np.array(IRON) * .9, 2, squash=(1, .8, 1), bone=S_); band(m, S_, (x * .6, .98, .08), (0, 1, 0), .33, .035)
        plate(m, S_, (x * .62, .62, .1), I, (.34, .5, .30), (-70, 70), (-50, 50), "wood", np.array(OAK) * .95, .02, .014, (6, 6), seed=64 + (x > 0), rivets=3)
        m.box((.62, .36, 1.0), (x * .6, .18, .24), mat="wood", tint=(.72, .54, .38), bevel=.07, taper=.85, bone=F_); m.box((.64, .06, 1.02), (x * .6, .03, .25), mat="metal", tint=np.array(IRON) * .7, bevel=.012, bone=F_)
        plate(m, F_, (x * .6, .22, .64), I, (.31, .22, .34), (-80, 80), (-10, 60), "metal", IRON, .018, .014, (8, 4), rivets=4, seed=66, rmat="brass"); band(m, F_, (x * .6, .48, .02), (0, 1, 0), .3, .04, "straw", STRAW)
        straw_tuft(m, (x * .6, .5, .15), (0, 1, .5), .3, 5, r, F_, .6, .1)
    m.bake_ao(1.2, 14, .9)
    stand = pose(armR=(-14, 0, -8), foreR=(-34, 0, 0), handR=(-6, 0, 0), scythe=(8, 0, 0), armL=(-12, 0, 10), foreL=(-26, 0, 0), head=(6, 0, 0), chest=(2, 0, 0))
    g.clip("idle", 3.2, clipseq(stand, (0, {"scarf1": (0, 6, 3), "scarf2": (0, -6, 3), "scarf3": (0, 8, 4)}), (.5, pose(chest=(4, 4, 2), head=(-4, -8, 0), hat=(0, 0, 3), armL=(-6, 0, 18), heart=(0, 0, 6), scarf1=(0, -8, -3), scarf2=(0, 8, -4), scarf3=(0, -10, -5), wheel=(0, 0, 5))), (1, {"scarf1": (0, 6, 3), "scarf2": (0, -6, 3), "scarf3": (0, 8, 4)})), True)

    def stride(s, mid):
        a, b = ("R", "L") if s > 0 else ("L", "R")
        return mix(stand, pose(hips=((4 * s, 6 * s, 0), (0, .06 if mid else 0, 0)), chest=(6, -8 * s, 3 * s), armR=(-14 + 22 * s, 0, -8), armL=(-12 - 22 * s, 0, 10), head=(-4, 4 * s, 0), ** {"thigh" + a: (-32, 0, 0), "shin" + a: (10, 0, 0), "thigh" + b: (30, 0, 0), "shin" + b: (30 if mid else 8, 0, 0), "foot" + b: (-12 if mid else 0, 0, 0)}, scarf1=(0, 0, 10 * s), scarf2=(0, 0, -14 * s), scarf3=(0, 0, 18 * s)))
    move_cycle(g, "move", .72, stride)
    attack(g, 0, stand, pose(chest=(0, -48, 0), hips=((0, -14, 0), (0, 0, 0)), armR=(-60, 0, -40), foreR=(-40, 0, 0), handR=(-30, 0, 0), thighL=(-10, 0, 0)), pose(chest=(0, 58, 0), hips=((0, 16, 0), (0, 0, .1)), armR=(-76, 0, -30), foreR=(-24, 0, 0), handR=(-20, 0, 0), thighL=(-24, 0, 0)), pose(chest=(0, 10, 0), armR=(-30, 0, -20)))
    attack(g, 1, stand, pose(chest=(-14, 0, 0), armR=(-160, 0, -12), foreR=(-20, 0, 0), armL=(-160, 0, 12), foreL=(-20, 0, 0), head=(-14, 0, 0)), pose(hips=((10, 0, 0), (0, -.14, .1)), chest=(38, 0, 0), head=(14, 0, 0), armR=(-84, 0, -12), foreR=(-14, 0, 0), armL=(-84, 0, 12), foreL=(-14, 0, 0), thighR=(-18, 0, 0), thighL=(-18, 0, 0)), pose(chest=(10, 0, 0), armR=(-40, 0, -14), armL=(-40, 0, 14)))
    attack(g, 2, stand, pose(chest=(-22, 0, 0), armR=(50, 0, -20), armL=(50, 0, 20), thighR=(-8, 0, 0), thighL=(22, 0, 0), shinR=(40, 0, 0)), pose(hips=((12, 0, 0), (0, -.14, .2)), chest=(32, 0, 0), armR=(-40, 0, -14), armL=(-40, 0, 14), thighR=(-46, 0, 0), thighL=(40, 0, 0), shinL=(20, 0, 0)), pose(chest=(12, 0, 0), thighR=(-20, 0, 0), thighL=(10, 0, 0)))
    attack(g, 3, stand, pose(chest=(0, 28, 0), armL=(-60, 0, 20), foreL=(-60, 0, 0), armR=(-10, 0, -10)), pose(chest=(0, -22, 0), armL=(-120, 0, 20), foreL=(-30, 0, 0), armR=(-20, 0, -10)), pose(chest=(0, -6, 0), armL=(-40, 0, 14)))
    attack(g, 4, stand, pose(chest=(-22, 0, 0), armL=(40, 0, 20), foreL=(-60, 0, 0), armR=(40, 0, -20), foreR=(-60, 0, 0), head=(-12, 0, 0)), pose(chest=(-8, 0, 0), armL=(-150, 0, 10), foreL=(-20, 0, 0), armR=(-150, 0, -10), foreR=(-20, 0, 0)), pose(chest=(4, 0, 0), armL=(-50, 0, 14), armR=(-50, 0, -14)))
    attack(g, 5, stand, pose(chest=(-10, 0, 0), armR=(-150, 0, -30), foreR=(-20, 0, 0), handR=(-40, 0, 0), scythe=(-30, 0, 0)), pose(chest=(0, 34, 0), armR=(-40, 0, -84), foreR=(-10, 0, 0), handR=(-10, 0, 0), scythe=(30, 0, 0)), pose(chest=(0, 10, 0), armR=(-30, 0, -40)))
    attack(g, 6, stand, pose(chest=(0, -60, 0), armR=(0, 0, -80), armL=(0, 0, 80), foreR=(0, 0, 0), foreL=(0, 0, 0), thighR=(-10, 0, 0), thighL=(10, 0, 0)), pose(chest=(0, 180, 0), armR=(0, 0, -100), armL=(0, 0, 100)), pose(chest=(0, 360, 0), armR=(-20, 0, -40), armL=(-20, 0, 40)), extra=[(.4, pose(chest=(0, 60, 0), armR=(0, 0, -100), armL=(0, 0, 100))), (.58, pose(chest=(0, 300, 0), armR=(0, 0, -100), armL=(0, 0, 100)))])
    attack(g, 7, stand, pose(chest=(-6, 0, 0), armR=(-130, 0, -60), armL=(-130, 0, 60), foreR=(-20, 0, 0), foreL=(-20, 0, 0), head=(-12, 0, 0)), pose(chest=(8, 0, 0), armR=(-30, 0, -90), armL=(-30, 0, 90), foreR=(-20, 0, 0), foreL=(-20, 0, 0), head=(6, 0, 0)), pose(armR=(-20, 0, -40), armL=(-20, 0, 40)))
    lie = pose(chest=(-80, 0, 20), hips=((-30, 0, 12), (0, -1.1, .2)), head=(-30, 0, 30), armR=(-10, 0, -90), armL=(-10, 0, 90), thighR=(-20, 0, 0), thighL=(20, 0, 0), hat=(0, 0, 20))
    reactions(g, stand, pose(chest=(-14, 0, 10), head=(-12, 12, -10), armR=(-30, 0, -40), armL=(-20, 0, 40)), pose(chest=(-40, 0, 14), hips=((-10, 0, 8), (0, -.2, 0)), head=(-20, 0, 20)), lie, lie)
    g.clip("transform", 1, clipseq(stand, (0, {}), (.3, pose(chest=(-14, 0, 0), armR=(-120, 0, -40), armL=(-120, 0, 40), head=(-14, 0, 0), hat=(0, 0, 6))), (.6, pose(chest=(12, 0, 0), armR=(-40, 0, -20), armL=(-40, 0, 20))), (1, {})))
    g.clip("entrance", 1, clipseq(stand, (0, lie), (.22, mix(lie, pose(armR=(-130, 0, -30), head=(-10, 0, 0)))), (.42, pose(chest=(48, 0, 0), hips=((16, 0, 0), (0, -.6, .1)), armR=(-60, 0, -20), armL=(-70, 0, 24), head=(20, 0, 0))), (.62, pose(chest=(30, 0, -8), hips=((6, 0, 0), (0, -.25, 0)), armR=(-20, 0, -14), armL=(-30, 0, 16))), (.8, pose(chest=(-14, 0, 0), armR=(-120, 0, -40), armL=(-120, 0, 40), head=(-16, 0, 0), hat=(0, 0, 6))), (1, {})))
    return m, g


# ------------------------------------------------------------------ the Festival King

TEAL, CREAM, LIME, PURPLE = (.28, .66, .74), (1.5, 1.42, 1.25), (1.3, 1.22, .86), (.75, .4, .95)


def daub(spots, base=1.0):
    """Paint: soft round spots of colour (centre, radius, multiplier) over the tint."""
    def paint(P, N):
        out = np.ones((len(P), 3)) * base
        for c, rad, col in spots: w = np.exp(-np.sum((P - np.asarray(c)) ** 2, 1) / (rad * rad))[:, None]; out = out * (1 + w * (np.asarray(col, float) - 1))
        return out
    return paint


def bell(m, bone, at, s=1.0, tint=BRASS, hang=True):
    """A small brass bell, mouth down, with a clapper."""
    at = np.asarray(at, float)
    m.lathe([(.1 * s, 0), (.095 * s, .03 * s), (.075 * s, .09 * s), (.05 * s, .14 * s), (.02 * s, .18 * s), (.001, .2 * s)], 10, "brass", tint, at=at - v(0, .2 * s, 0) if hang else at, bone=bone); m.ball(.03 * s, at - v(0, .2 * s, 0), "brass", np.array(tint) * .8, 1, bone=bone)


def ring3(m, bone, c, R, z, r, mat="brass", tint=BRASS, n=28, rx=1.0):
    """A ring in the XY plane at depth z."""
    c = np.asarray(c, float); m.tube([c + v(R * rx * math.cos(a), R * math.sin(a), z) for a in np.linspace(0, 2 * math.pi, n + 1)], r, 6, mat, tint, bone=bone, caps=False)


def festival_king():
    r = rng(141); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("hips", (0, 2.0, 0), "root"); B("chest", (0, 2.9, 0), "hips"); B("neck", (0, 3.6, 0), "chest"); B("head", (0, 3.95, 0), "neck"); B("crown", (0, 4.2, 0), "head")
    for s, x in (("R", -1), ("L", 1)):
        B("arm" + s, (x * .85, 3.4, 0), "chest"); B("fore" + s, (x * 1.0, 2.4, .12), "arm" + s); B("hand" + s, (x * 1.05, 1.38, .3), "fore" + s)
        B("thigh" + s, (x * .4, 2.0, 0), "hips"); B("shin" + s, (x * .42, 1.1, .06), "thigh" + s); B("foot" + s, (x * .42, .2, .02), "shin" + s)
        B("rib" + s + "0", (x * .9, 3.5, -.15), "chest"); B("rib" + s + "1", (x * 1.0, 2.6, -.5), "rib" + s + "0"); B("banner" + ("0" if x < 0 else "1"), (x * .45, 2.4, -.62), "chest")
    B("sceptre", (-1.05, 1.4, .3), "handR"); B("trumpet", (1.05, 1.4, .3), "handL"); B("drum", (0, 2.25, .75), "chest"); B("bell", (0, 3.4, .8), "chest"); B("skirt0", (0, 1.5, 0), "hips"); B("skirt1", (0, .95, 0), "skirt0")
    c, h_, hd = g["chest"], g["hips"], g["head"]
    # Body: puppet limbs in striped hose and gloves under the robe.
    mid = [("hips", (0, 2.0, 0), (0, 2.3, 0), .5, .5), ("chest", (0, 2.6, 0), (0, 3.3, 0), .5, .5), ("neck", (0, 3.4, 0), (0, 3.75, 0), .17, .16)]
    sides = [("thighL", (.4, 2.05, 0), (.42, 1.12, .06), .2, .15), ("shinL", (.42, 1.1, .06), (.42, 1.1, .06), .17, .17), ("shinL", (.42, 1.08, .06), (.42, .3, .02), .15, .1), ("footL", (.42, .28, .02), (.42, .2, .1), .11, .1),
             ("armL", (.85, 3.4, 0), (1.0, 2.42, .12), .15, .12), ("foreL", (1.0, 2.4, .12), (1.0, 2.4, .12), .16, .16), ("foreL", (1.0, 2.36, .12), (1.05, 1.45, .3), .12, .1), ("handL", (1.05, 1.42, .3), (1.06, 1.22, .36), .15, .13)]
    f = Field(sym(mid, sides), .06, [], .0, 9, 2)
    stripe = lambda P: np.where(np.sin(P[:, 1:2] * 26) > 0, np.array([[1.4, .35, .3]]), np.array([[1.5, 1.45, 1.3]]))
    arm_ = lambda P: np.where(np.sin(P[:, 1:2] * 20) > 0, np.array([[.35, .9, 1.0]]), np.array([[1.3, 1.0, .4]]))
    def paint(P, N):
        leg = (np.abs(P[:, 0:1]) < .7) & (P[:, 1:2] < 2.1); glove = (np.abs(P[:, 0:1]) > .8) & (P[:, 1:2] < 1.52)
        return np.where(glove, np.array([[1.55, 1.5, 1.4]]), np.where(leg, stripe(P), arm_(P)))
    flesh(m, g, f, .045, "cloth", (1, 1, 1), 1.5, .1, paint)
    for s, x in (("R", -1), ("L", 1)):
        A_, F_, H_, T_, S_, O_ = (g[q + s] for q in ("arm", "fore", "hand", "thigh", "shin", "foot"))
        m.ball(.27, (x * .86, 3.42, 0), "finecloth", GOLD if x < 0 else CREAM, 3, squash=(1, .9, 1), bone=A_); m.ball(.17, (x * 1.0, 2.38, .12), "wood", LIME, 2, bone=F_); m.ball(.18, (x * .42, 1.1, .08), "wood", LIME, 2, bone=S_)
        m.lathe([(.07, 0), (.17, .1), (.2, .16), (.15, .18), (.1, .14)], 14, "finecloth", GOLD if x > 0 else RED, at=(x * 1.05, 1.62, .3), bone=H_)
        for j, (dx, dz) in enumerate(((-.07, .05), (-.025, .075), (.025, .075), (.07, .05))): digit(m, H_, v(x * 1.05 + dx, 1.2, .36 + dz * .5), [v(dx * .3, -.14, dz * .6), v(dx * .2, -.12, dz * .7 + .03), v(0, -.08, .05)], [.032, .03, .026, .014], "finecloth", (1.5, 1.45, 1.35))
        digit(m, H_, v(x * 1.05 - x * .1, 1.3, .38), [v(-x * .08, -.06, .1), v(-x * .04, -.06, .07)], [.036, .03, .014], "finecloth", (1.5, 1.45, 1.35))
        band(m, H_, (x * 1.05, 1.62, .3), (0, 1, 0), .15, .03, "brass", BRASS)
        m.tube([(x * .42, .24, -.18), (x * .42, .1, -.1), (x * .42, .1, .22), (x * .42, .2, .55), (x * .42, .42, .75), (x * .42, .62, .72), (x * .42, .7, .62)], [.13, .15, .13, .1, .07, .045, .02], 10, "fineleather", (.9, .32, .55) if x < 0 else (.3, .7, .8), bone=O_); m.box((.34, .05, .75), (x * .42, .03, .2), mat="fineleather", tint=(.3, .2, .2), bevel=.01, bone=O_); bell(m, O_, (x * .42, .72, .62), 1.2)
        m.ball(.11, (x * .42, 1.35, .22), "cloth", RED if x < 0 else GOLD, 2, bone=S_); band(m, S_, (x * .42, .62, .04), (0, 1, 0), .14, .025, "brass", BRASS)
    # Robe: two halves of motley, patched with diamonds, belled hem; an ermine mantle with black tails.
    rg = [("chest", (0, 3.5, 0), .45, .38), ("chest", (0, 3.32, 0), .78, .6), ("chest", (0, 2.95, 0), .78, .66), ("hips", (0, 2.45, 0), .8, .72), ("hips", (0, 2.05, 0), .88, .78), ("skirt0", (0, 1.5, 0), .98, .88), ("skirt1", (0, .95, 0), 1.08, .98), ("skirt1", (0, .72, 0), 1.1, 1.0)]
    cols = ((RED, GOLD, 90), (TEAL, RED, 270))
    for base, patch, ctr in cols:
        PA = robe(m, g, rg, "cloth", base, 9, .05, 34, .05, (ctr, 88), seed=5, hem=GOLD, scale=1.3)
        for j in (5, 8, 11, 14, 17):
            for i in range(3 + (j % 2), 33, 7):
                p = PA[j, i]; n = unit(v(p[0], 0, p[2])); bn = h_ if p[1] > 1.8 else g["skirt0"] if p[1] > 1.2 else g["skirt1"]
                m.box((.26 - .01 * (j // 5), .012, .26 - .01 * (j // 5)), p + n * .016, frame(n) @ euler(0, 45, 0), mat="cloth", tint=np.array(patch) * (.9 + .15 * ((i + j) % 3)), bevel=0, bone=bn, solid=False)
        for i in range(2, 33, 5): bell(m, g["skirt1"], PA[-1, i], 1.0)
    PM = robe(m, g, [("chest", (0, 3.65, 0), .36, .32), ("chest", (0, 3.55, 0), .55, .46), ("chest", (0, 3.38, 0), .88, .68), ("chest", (0, 3.05, 0), .92, .72), ("chest", (0, 2.78, 0), .84, .68)], "cloth", (1.55, 1.52, 1.48), 13, .06, 60, .04, None, seed=8, scale=1.2)
    for i in range(0, 60, 2): p = PM[-1, i]; n = unit(v(p[0], 0, p[2])); m.tube([p, p + n * .03 - v(0, .2, 0), p + n * .04 - v(0, .26, 0)], [.045, .04, .012], 5, "cloth", (.12, .1, .12), bone=c, caps=False)
    for i in range(18): p = PM[r.integers(2, 12), r.integers(0, 60)]; n = unit(v(p[0], 0, p[2])); m.card(p + n * .01, unit(np.cross(n, v(0, 1, 0))) * .09, v(0, -.1, 0) + n * .02, "straw_fringe", (.14, .12, .14), 1, normal=n, base=False, bone=c)
    for k in range(2): hoop(m, g["neck"], (0, 3.6 + .08 * k, 0), .4 - .03 * k, .36 - .03 * k, .12 - .02 * k, "cloth", (1.55, 1.52, 1.48), ph=k, wob=.03)
    for k in range(9): a = k / 9 * 6.283; bell(m, g["neck"], (math.sin(a) * .42, 3.55, math.cos(a) * .38), .8)
    # Drum belly: leather barrel, brass rims, lacing, a taut skin; a great brass bell on a chain.
    dr, c0 = g["drum"], v(0, 2.25, .75)
    m.lathe([(.6, -.24), (.64, -.2), (.64, .2), (.6, .24), (.53, .25)], 28, "leather", (.95, .5, .28), at=c0, rot=euler(90, 0, 0), bone=dr); m.lathe([(.53, .245), (.3, .255), (.001, .26)], 24, "canvas", (1.55, 1.45, 1.25), at=c0, rot=euler(90, 0, 0), bone=dr)
    for z in (-.22, .22): ring3(m, dr, c0, .66, z, .04, "brass", BRASS)
    for k in range(24): a = k / 24 * 6.283; m.tube([c0 + v(.65 * math.cos(a), .65 * math.sin(a), -.2), c0 + v(.65 * math.cos(a + .131), .65 * math.sin(a + .131), .2), c0 + v(.65 * math.cos(a + .262), .65 * math.sin(a + .262), -.2)], .014, 4, "fineleather", (1.3, 1.1, .8), bone=dr, caps=False)
    for k in range(5): a = k / 5 * 6.283 + .3; m.beam(c0 + v(0, 0, .27), c0 + v(.28 * math.cos(a), .28 * math.sin(a), .27), .035, .015, "plaster", (1.5, .4, .3), bevel=.003, bone=dr, solid=False)
    bl = g["bell"]; chain(m, v(0, 3.5, .45), v(0, 3.4, .8), .05, 4, .02, bl); m.lathe([(.24, 0), (.23, .04), (.19, .13), (.13, .22), (.06, .3), (.001, .34)], 16, "brass", BRASS, at=v(0, 3.02, .8), bone=bl); m.ball(.05, (0, 3.03, .8), "brass", np.array(BRASS) * .7, 1, bone=bl)
    # The mask: lime wood, painted, a grin of teeth; a second, weeping face behind it. Eyes glow in their sockets.
    hb = []
    for z in (1, -1):
        hb += [("head", (-.22, 4.08, .17 * z), (-.05, 4.1, .27 * z), .055, .06), ("head", (.22, 4.08, .17 * z), (.05, 4.1, .27 * z), .055, .06), ("head", (0, 4.0, .27 * z), (0, 3.85, .36 * z), .06, .05), ("head", (0, 3.7, .2 * z), (0, 3.68, .24 * z), .11, .09)] + [("head", (s * .18, 3.88, .22 * z), (s * .2, 3.84, .19 * z), .1, .09) for s in (-1, 1)]
    hb += [("head", (0, 3.95, 0), (0, 3.97, 0), .30, .31, (1.0, 1.25, .95)), ("neck", (0, 3.5, 0), (0, 3.72, 0), .15, .17)]
    base = Field(hb, .03); S = lambda *p: base.snap([p])[0]; car = []
    for z in (1, -1):
        for s in (-1, 1): car.append((S(s * .21, 4.0, .2 * z), S(s * .08, 3.95, .28 * z), .05, .06))
        cy, my = (3.82, 3.72) if z > 0 else (3.68, 3.77)
        car += [(S(-.22, cy, .22 * z), S(-.11, my + (cy - my) * .25, .27 * z), .03, .038), (S(-.11, my + (cy - my) * .25, .27 * z), S(.11, my + (cy - my) * .25, .27 * z), .038, .038), (S(.11, my + (cy - my) * .25, .27 * z), S(.22, cy, .22 * z), .038, .03)]
    f = Field(hb, .03, car, .0, 9, 3)
    spots = [(S(s * .18, 3.86, .2), .07, (1.0, .3, .25)) for s in (-1, 1)] + [(S(0, 4.12, .22), .06, (1.1, .9, .3)), (S(0, 3.74, .3), .13, (1.1, .32, .26))] + [(S(s * .15 + t * .07 * s, 4.07 - t * .02, .17), .03, (.15, .12, .1)) for s in (-1, 1) for t in (0, 1, 2)] + [(S(s * .12, 3.88, -.2), .06, (.7, .9, 1.7)) for s in (-1, 1)]
    paint2 = daub(spots); sh2 = shadow(f, .15, .04)
    flesh(m, g, f, .022, "wood", LIME, 2.0, .05, lambda P, N: paint2(P, N) * np.where(P[:, 2:3] < 0, np.array([[.74, .88, 1.2]]), 1.0) * sh2(P, N))
    for z in (1, -1):
        for s in (-1, 1): eye(m, hd, S(s * .15, 3.98, .21 * z) + v(0, 0, .01 * z), .035, (1.5, 1.1, .4) if z > 0 else (.5, 1.2, 1.5), "glow", (1.3, .8, .5), s * -20)
    for x in np.linspace(-.16, .16, 7): m.box((.03, .036, .02), S(x, 3.72 + .1 * (x / .22) ** 2, .3) + v(0, .012, .0), mat="plaster", tint=(1.6, 1.5, 1.3), bevel=.004, bone=hd, solid=False)
    for s in (-1, 1): bell(m, hd, (s * .33, 3.82, 0), 1.1); m.tube([(s * .3, 3.93, 0), (s * .33, 3.92, 0), (s * .335, 3.84, 0)], .012, 4, "brass", BRASS, bone=hd)
    # Crown of bells with feathers.
    cr = g["crown"]; hoop(m, cr, (0, 4.2, 0), .27, .26, .035, "brass", BRASS, ph=1)
    for k in range(7):
        a = k / 7 * 6.283; hh = (.18, .3, .2, .32, .22, .28, .17)[k]; d = v(math.sin(a), 0, math.cos(a)); tip = v(0, 4.2 + hh, 0) + d * .36
        m.tube([v(0, 4.2, 0) + d * .26, v(0, 4.2 + hh * .5, 0) + d * .3, tip], [.04, .03, .02], 6, "brass", BRASS, bone=cr); bell(m, cr, tip + v(0, .06, 0), 1.0)
    for k in range(6): a = (k + .5) / 6 * 6.283; d = v(math.sin(a), 0, math.cos(a)); m.card(v(0, 4.2, 0) + d * .3, np.cross(d, v(0, 1, 0)) * .13, v(0, .34, 0) + d * .06, "leaf_single", [(1.4, .5, .3), (.4, .9, 1.0), (1.4, 1.1, .4)][k % 3], .95, normal=unit(d + v(0, .4, 0)), bend=.08, seg=2, bone=cr)
    # Banners on poles at the back, ribbons from the shoulders.
    for s, x in (("0", -1), ("1", 1)):
        bn = g["banner" + s]; m.tube([v(x * .45, 2.4, -.62), v(x * .62, 3.4, -.85), v(x * .85, 4.4, -1.05)], [.06, .05, .045], 8, "wood", np.array(OAK) * 1.1, bone=bn); m.tube([v(x * .45, 4.34, -1.05), v(x * 1.5, 4.34, -1.05)], .035, 6, "brass", BRASS, bone=bn); m.ball(.07, (x * .85, 4.5, -1.05), "brass", BRASS, 2, bone=bn)
        for q, w, t_, dz in ((.95, .72, RED if x < 0 else TEAL, 0), (.95, .46, GOLD, .012)): cloth_strip(m, [(x * 1.1 - x * .15 * j / 4, 4.3 - j * .5, -1.05 - dz) for j in range(5)], w, w * .92, t_, [bn] * 5, r, (1, 0, 0), folds=.03)
        for j in range(5): m.ball(.035, (x * (1.1 - .06 * 2) + (j - 2) * .1, 2.32, -1.07), "brass", BRASS, 1, bone=bn)
    for s, x in (("R", -1), ("L", 1)):
        b0, b1 = g["rib" + s + "0"], g["rib" + s + "1"]
        for q, t_, dx in ((0, RED, 0), (1, GOLD, .14), (2, TEAL, -.12)): cloth_strip(m, [(x * (.92 + dx), 3.5, -.2), (x * (1.0 + dx), 3.2, -.35), (x * (1.1 + dx), 2.8, -.55), (x * (1.15 + dx * 1.4), 2.3, -.75), (x * (1.18 + dx * 1.6), 1.8, -.85), (x * (1.2 + dx * 2), 1.3, -.8)], .2, .3, t_, [b0, b0, b0, b1, b1, b1], r, (0, 0, 1), folds=.03)
    # Sceptre and trumpet.
    sc = g["sceptre"]; m.tube([v(-1.05 - .02 * t, .7 + 2.7 * t, .3 + .08 * t) for t in np.linspace(0, 1, 7)], .04, 8, "brass", BRASS, 0, .02, 3, bone=sc); m.ball(.14, (-1.1, 3.55, .38), "wood", LIME, 3, bone=sc); band(m, sc, (-1.09, 3.3, .37), (0, 1, 0), .06, .02)
    for s in (-1, 1): eye(m, sc, (-1.1 + s * .05, 3.58, .51), .025, (1.5, 1.1, .4), "glow", (1.2, .8, .5)); m.tube([(-1.1 + s * .1, 3.64, .38), (-1.1 + s * .26, 3.8, .38), (-1.1 + s * .3, 3.7, .38)], [.04, .03, .015], 6, "cloth", GOLD if s > 0 else RED, bone=sc); bell(m, sc, (-1.1 + s * .3, 3.7, .38), .7)
    cloth_strip(m, [(-1.1, 3.4, .3), (-1.08, 3.0, .28), (-1.06, 2.6, .26), (-1.05, 2.3, .26)], .08, .1, TEAL, [sc] * 4, r, (1, 0, 0), folds=.02)
    tp = g["trumpet"]; m.tube([v(1.05, 1.4, .3), v(1.05, 1.15, .6), v(1.05, .95, 1.05), v(1.05, .85, 1.5)], [.03, .035, .06, .24], 12, "brass", BRASS, bone=tp); band(m, tp, (1.05, 1.2, .62), (0, -.3, 1), .06, .02); m.tube([v(1.05, 1.4, .3), v(1.2, 1.5, .4), v(1.25, 1.3, .6), v(1.1, 1.18, .62)], .025, 6, "brass", BRASS, bone=tp)
    m.bake_ao(1.2, 14, .9)
    stand = pose(armR=(-10, 0, -6), foreR=(-14, 0, 0), handR=(-6, 0, 0), armL=(-12, 0, 8), foreL=(-30, 0, 0), handL=(-10, 0, 0), sceptre=(6, 0, 0), trumpet=(20, 0, 0), ribR0=(0, 0, 8), ribL0=(0, 0, -8), bell=(0, 0, 0))
    g.clip("idle", 3.0, clipseq(stand, (0, {}), (.5, pose(chest=(2, 5, 1), head=(-4, -10, 2), neck=(0, -4, 0), armL=(-18, 0, 20), ribR0=(0, 0, 18), ribL0=(0, 0, -18), ribR1=(0, 0, 10), ribL1=(0, 0, -10), banner0=(0, 0, 4), banner1=(0, 0, -4), crown=(0, 0, 6), bell=(6, 0, 4))), (1, {})), True)

    def stride(s, mid):
        a, b = ("R", "L") if s > 0 else ("L", "R")
        return mix(stand, pose(hips=((3 * s, 8 * s, 2 * s), (0, .06 if mid else 0, 0)), chest=(4, -10 * s, 3 * s), head=(-3, 6 * s, 0), armR=(-10 + 18 * s, 0, -6), armL=(-12 - 18 * s, 0, 8), foreL=(-30 - 10 * s, 0, 0), ribR0=(10 * s, 0, 14), ribL0=(-10 * s, 0, -14), bell=(8 * s, 0, 0), crown=(0, 0, 5 * s), ** {"thigh" + a: (-28, 0, 0), "shin" + a: (8, 0, 0), "thigh" + b: (26, 0, 0), "shin" + b: (36 if mid else 8, 0, 0), "foot" + b: (-14 if mid else 0, 0, 0)}))
    move_cycle(g, "move", .88, stride)
    attack(g, 0, stand, pose(chest=(0, -20, 0), armR=(0, 0, -78), armL=(0, 0, 78), ribR0=(0, 0, 38), ribL0=(0, 0, -38), ribR1=(0, 0, 20), ribL1=(0, 0, -20), head=(-6, 0, 0)), pose(chest=(0, 42, 0), armR=(-18, 0, -112), armL=(-18, 0, 112), ribR0=(0, 0, 76), ribL0=(0, 0, -76), ribR1=(0, 0, 40), ribL1=(0, 0, -40)), pose(chest=(0, 10, 0), armR=(-10, 0, -40), armL=(-10, 0, 40)))
    attack(g, 1, stand, pose(chest=(-8, 0, 0), armR=(-140, 0, -20), foreR=(-30, 0, 0), handR=(-20, 0, 0), thighL=(-30, 0, 0), shinL=(40, 0, 0), drum=(-6, 0, 0)), pose(hips=((6, 0, 0), (0, -.1, .1)), chest=(24, 0, 0), head=(10, 0, 0), armR=(-72, 0, -20), foreR=(-20, 0, 0), thighL=(12, 0, 0), shinL=(4, 0, 0), drum=(10, 0, 0)), pose(chest=(8, 0, 0), armR=(-30, 0, -10)))
    attack(g, 2, stand, pose(chest=(-6, 0, 0), armL=(-140, 0, 30), foreL=(-40, 0, 0), handL=(-20, 0, 0)), pose(chest=(-4, -10, 0), armL=(-172, 0, 40), foreL=(-10, 0, 0), handL=(-40, 0, 0), head=(-10, 0, 0)), pose(chest=(0, -6, 0), armL=(-60, 0, 20)))
    attack(g, 3, stand, pose(banner0=(0, 0, 40), banner1=(0, 0, -40), armR=(0, 0, -90), armL=(0, 0, 90), chest=(0, -20, 0)), pose(banner0=(-10, 0, 70), banner1=(-10, 0, -70), armR=(-20, 0, -80), armL=(-20, 0, 80), chest=(0, 30, 0)), pose(armR=(-10, 0, -40), armL=(-10, 0, 40)), extra=[(.72, pose(banner0=(-10, 0, 70), banner1=(-10, 0, -70), armR=(-10, 0, -60), armL=(-10, 0, 60), chest=(0, -20, 0)))])
    attack(g, 4, stand, pose(chest=(-16, 0, 0), armL=(-100, 0, 30), foreL=(-60, 0, 0), handL=(-30, 0, 0), trumpet=(-30, 0, 0), thighR=(-18, 0, 0), thighL=(8, 0, 0)), pose(hips=((8, 0, 0), (0, -.06, .1)), chest=(26, 0, 0), armL=(-96, 0, 8), foreL=(-16, 0, 0), handL=(-10, 0, 0), trumpet=(-50, 0, 0), thighR=(-30, 0, 0), thighL=(20, 0, 0)), pose(chest=(10, 0, 0), armL=(-40, 0, 10)))
    attack(g, 5, stand, pose(chest=(0, 20, 0), armR=(-60, 0, -60), armL=(-60, 0, 60), foreR=(-30, 0, 0), foreL=(-30, 0, 0), head=(0, 20, 0)), pose(chest=(0, -20, 0), armR=(-130, 0, -90), armL=(-130, 0, 90), foreR=(-10, 0, 0), foreL=(-10, 0, 0), head=(0, -30, 0)), pose(armR=(-40, 0, -30), armL=(-40, 0, 30)))
    attack(g, 6, stand, pose(armR=(36, 0, -20), armL=(36, 0, 20), foreR=(-30, 0, 0), foreL=(-30, 0, 0), chest=(-10, 0, 0)), pose(armR=(-170, 0, -20), armL=(-170, 0, 20), foreR=(-10, 0, 0), foreL=(-10, 0, 0), chest=(-4, 0, 0), head=(-14, 0, 0)), pose(armR=(-60, 0, -20), armL=(-60, 0, 20)))
    attack(g, 7, stand, pose(chest=(-12, 0, 0), armR=(-110, 0, -20), foreR=(-30, 0, 0), armL=(-110, 0, 20), foreL=(-30, 0, 0), head=(-8, 0, 0), bell=(-40, 0, 0)), pose(chest=(38, 0, 0), armR=(-70, 0, -30), foreR=(-20, 0, 0), armL=(-70, 0, 30), foreL=(-20, 0, 0), drum=(14, 0, 0), head=(12, 0, 0), bell=(70, 0, 0)), pose(chest=(10, 0, 0), armR=(-30, 0, -20), armL=(-30, 0, 20), bell=(10, 0, 0)))
    lie = pose(chest=(-62, 0, 16), hips=((-20, 0, 8), (0, -1.0, .1)), head=(-30, 0, 24), armR=(-10, 0, -90), armL=(-10, 0, 90), ribR0=(0, 0, 70), ribL0=(0, 0, -70), thighR=(-20, 0, 0), thighL=(10, 0, 0), crown=(0, 0, 20))
    reactions(g, stand, pose(chest=(-14, 0, 8), head=(-12, 10, -8), armR=(-30, 0, -40), armL=(-20, 0, 40), crown=(0, 0, 10)), pose(chest=(-30, 0, 10), hips=((-8, 0, 4), (0, -.2, 0)), head=(-20, 0, 14), armR=(-30, 0, -50), armL=(-30, 0, 50)), lie, lie)
    g.clip("transform", 1, clipseq(stand, (0, {}), (.35, pose(chest=((-10, 0, 0), (0, .15, 0)), head=(-8, 0, 0), armR=(-120, 0, -40), armL=(-120, 0, 40), crown=(0, 0, 10))), (.7, pose(chest=((6, 0, 0), (0, .05, 0)), armR=(-40, 0, -20), armL=(-40, 0, 20))), (1, {})))
    g.clip("entrance", 1, clipseq(stand, (0, pose(armR=(-20, 0, -80), armL=(-20, 0, 80), head=(20, 0, 0), thighR=(-16, 0, 0), thighL=(12, 0, 0))), (.7, pose(armR=(-20, 0, -70), armL=(-20, 0, 70), head=(10, 0, 0), bell=(14, 0, 0))), (.8, pose(chest=(14, 0, 0), hips=((6, 0, 0), (0, -.3, 0)), armR=(-20, 0, -40), armL=(-20, 0, 40), bell=(-20, 0, 0))), (.9, pose(chest=(34, 0, 0), head=(16, 0, 0), armR=(-30, 0, -60), armL=(-60, 0, -10), bell=(10, 0, 0))), (1, {})))
    return m, g


# ------------------------------------------------------------------ the Hollow Stag

BARK, MOSS, BONE, ANT = (.75, .58, .48), (.74, .92, .46), (1.4, 1.32, 1.15), (1.18, 1.02, .82)
SPORE = (.8, 1.5, .5)


def hoof(m, bone, x, z):
    for d in (-1, 1): m.box((.075, .17, .21), (x + d * .042, .09, z + .03), mat="fineleather", tint=(.3, .24, .22), bevel=.02, taper=.8, bone=bone)
    for d in (-1, 1): digit(m, bone, v(x + d * .06, .36, z - .05), [v(d * .02, -.05, -.04)], [.018, .008], "fineleather", (.3, .24, .22), 5)


def antler(m, bone, s, r, canopy, seed):
    """One antler: a beam sweeping back with brow, bez and crown tines, twigs on the tines, and a leaf mass at each tip."""
    pts = [(.17, 3.58, 1.42), (.4, 3.78, 1.34), (.78, 3.93, 1.12), (1.2, 4.0, .86), (1.62, 3.98, .55), (1.95, 3.9, .22)]; beam = [v(s * a, b, c) for a, b, c in pts]
    m.tube(beam, [.085, .075, .06, .048, .035, .02], 8, "finebark", ANT, 0, .14, seed, bone=bone); tips = [beam[-1]]
    for i, d, L in ((1, (.1, .5, 1.0), .62), (2, (.0, 1, .2), .4), (2, (.5, .6, .2), .55), (3, (.0, 1, -.1), .36), (3, (.4, .7, .5), .5), (4, (.1, 1, -.2), .36), (4, (.5, .6, .5), .5)):
        d = unit(v(s * d[0], d[1], d[2])); a = beam[i]; mid = a + d * L * .55 + v(s * .03, .02, 0); end = a + d * L; m.tube([a, mid, end], [.042 - .004 * i, .03, .008], 6, "finebark", ANT, 0, .1, seed + i, bone=bone)
        e = unit(d + r.normal(0, .5, 3) + v(s * .4, 0, 0)); m.tube([mid, mid + e * .2, mid + e * .3], [.022, .015, .004], 5, "finebark", ANT, bone=bone, caps=False); tips.append(end)
    for t in tips:
        R = .36 * r.uniform(.85, 1.15); col = [nature.RED, nature.ORANGE, nature.GOLD, nature.SCARLET][r.integers(4)]
        nature.mass(canopy, t - v(0, .26, 0), R, col, ["leaf_maple", "leaf_oval", "leaf_aspen"][r.integers(3)], r, 22, .46, .8, True)
    return tips


def hollow_stag():
    r = rng(201); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("body", (0, 2.25, 0), "root"); B("chest", (0, 2.25, .6), "body"); B("hip", (0, 2.35, -.8), "body"); B("neck0", (0, 2.65, .85), "chest"); B("neck1", (0, 3.0, 1.2), "neck0"); B("head", (0, 3.3, 1.5), "neck1"); B("jaw", (0, 3.1, 1.75), "head"); B("tail", (0, 2.4, -1.3), "hip")
    B("antlerR", (-.17, 3.6, 1.42), "head"); B("antlerL", (.17, 3.6, 1.42), "head")
    for s, x in (("L", 1), ("R", -1)):
        B("ear" + s, (x * .16, 3.5, 1.35), "head"); B("sh" + s, (x * .42, 2.35, .85), "chest"); B("el" + s, (x * .42, 1.7, .72), "sh" + s); B("wr" + s, (x * .42, 1.1, .82), "el" + s); B("fe" + s, (x * .42, .32, .9), "wr" + s)
        B("th" + s, (x * .45, 2.45, -.95), "hip"); B("k" + s, (x * .45, 1.75, -.62), "th" + s); B("hk" + s, (x * .45, 1.1, -1.05), "k" + s); B("pw" + s, (x * .45, .32, -.85), "hk" + s)
    c, bd, hp, hd = g["chest"], g["body"], g["hip"], g["head"]
    # Hide body: a deep chest, withers, barrel, tucked belly, croup, long legs with true joints; a tunnel carved through the flanks.
    mid = [("chest", (0, 2.2, .72), (0, 2.2, .35), .55, .53), ("chest", (0, 2.62, .58), (0, 2.72, .42), .30, .28), ("body", (0, 2.28, .3), (0, 2.3, -.35), .52, .5), ("body", (0, 2.02, .1), (0, 2.05, -.45), .40, .34), ("hip", (0, 2.42, -.6), (0, 2.47, -.95), .5, .52), ("hip", (0, 2.32, -1.0), (0, 2.06, -1.28), .44, .34),
           ("neck0", (0, 2.6, .85), (0, 2.95, 1.15), .4, .32), ("neck1", (0, 2.98, 1.15), (0, 3.26, 1.44), .31, .24), ("tail", (0, 2.35, -1.25), (0, 2.0, -1.5), .1, .07)]
    sides = [("shL", (.38, 2.45, .85), (.4, 1.78, .72), .27, .17), ("shL", (.34, 2.6, .65), (.4, 2.3, .85), .2, .22), ("elL", (.4, 1.75, .72), (.42, 1.12, .82), .17, .11), ("wrL", (.42, 1.12, .82), (.42, .36, .9), .11, .07), ("feL", (.42, .36, .9), (.42, .13, .95), .07, .062),
             ("thL", (.38, 2.5, -.95), (.45, 1.82, -.62), .33, .2), ("thL", (.34, 2.3, -1.15), (.4, 1.95, -1.05), .22, .17), ("kL", (.45, 1.8, -.62), (.45, 1.12, -1.05), .2, .1), ("hkL", (.45, 1.12, -1.05), (.45, .36, -.85), .1, .07), ("pwL", (.45, .36, -.85), (.45, .13, -.8), .07, .062)]
    tun = [((-.8, 2.28, -.05), (.8, 2.28, -.05), .3, .3, (1, .8, 1.6))]
    f = Field(sym(mid, sides), .09, tun, .012, 6, 4); sh = shadow(f, .18, .1)
    flesh(m, g, f, .065, "cloth", (.66, .5, .38), 1.4, .1, lambda P, N: sh(P, N) * (.78 + .5 * np.clip((P[:, 1:2] - 1.6) / 1.3, 0, 1) ** .7) * (1 + .35 * np.clip(-N[:, 1:2], 0, 1)) * (1 - .25 * np.clip(np.sin(P[:, 0:1] * 4 + P[:, 2:3] * 6) * np.sin(P[:, 1:2] * 5), 0, 1)))
    # Coat of cards: thick over the back and haunch, a shaggy mane, a tail flag.
    back = lambda P: np.tile([0, -.3, -1.0], (len(P), 1)); drop = lambda P: np.tile([0, -1.0, -.3], (len(P), 1)); coat = lambda p: np.array((1.0, .72, .5)) * (1.0 if p[1] > 2.1 else .8) * (1.25 if p[1] < 1.9 else 1)
    fur(m, g, f, [((0, 2.5, z), .4) for z in np.linspace(-1.0, .5, 6)] + [((0, 2.2, -1.2), .35), ((.5, 2.3, 0), .3), ((-.5, 2.3, 0), .3)], back, 420, .24, .1, coat, r, lift=.35, soft=.08)
    fur(m, g, f, [((0, 2.75, .95), .3), ((0, 3.05, 1.2), .3), ((0, 3.2, 1.38), .22), ((.25, 2.8, .95), .2), ((-.25, 2.8, .95), .2), ((0, 2.35, .85), .3), ((0, 2.55, 1.0), .3)], drop, 340, .36, .12, lambda p: np.array((.95, .66, .44)) * 1.05, r, lift=.5, soft=.08)
    fur(m, g, f, [((0, 2.2, -1.4), .12), ((0, 2.0, -1.5), .1)], lambda P: np.tile([0, -1, -.4], (len(P), 1)), 70, .3, .12, lambda p: np.array((1.5, 1.4, 1.25)), r, lift=.5)
    fur(m, g, f, [((x, 1.0, z), .22) for x, z in ((.42, .85), (-.42, .85), (.45, -.95), (-.45, -.95))] + [((x, .45, z), .12) for x, z in ((.42, .9), (-.42, .9), (.45, -.85), (-.45, -.85))], drop, 150, .16, .07, lambda p: np.array((.8, .56, .4)), r, lift=.3)
    # Bark plates grown over the hide: along the spine, over the shoulders and the haunches.
    for i, (z, yc, bn) in enumerate(((.62, 2.48, c), (.3, 2.3, bd), (-.02, 2.3, bd), (-.34, 2.3, bd), (-.7, 2.45, hp), (-1.0, 2.4, hp))): plate(m, bn, (0, yc, z), euler(r.normal(0, 3), r.normal(0, 8), r.normal(0, 3)), (.52, .5, .46), (0, 360), (50, 84), "bark", np.array(BARK) * (.9 + .1 * (i % 2)), .02, .014, (8, 4), ridge=.02, dents=.004, seed=i, rivets=0)
    for s, x in (("L", 1), ("R", -1)):
        for i in range(2): plate(m, g["sh" + s], (x * .42, 2.15 - .1 * i, .82 - .08 * i), euler(0, 0, -x * 12), (.3 + .03 * i, .45, .3 + .03 * i), (x * 90 - 70, x * 90 + 70), (-20 + 15 * i, 55), "bark", np.array(BARK) * (1 - .1 * i), .02, .014, (8, 5), ridge=.015, dents=.004, seed=20 + i)
        plate(m, g["th" + s], (x * .45, 2.1, -.8), euler(0, 0, -x * 10), (.36, .55, .4), (x * 90 - 75, x * 90 + 75), (-30, 55), "bark", np.array(BARK) * 1.05, .022, .014, (8, 5), ridge=.02, dents=.004, seed=30 + (x > 0)); plate(m, g["th" + s], (x * .46, 1.75, -.9), euler(0, 0, -x * 6), (.28, .42, .3), (x * 90 - 70, x * 90 + 70), (-30, 45), "bark", BARK, .02, .012, (8, 5), seed=33 + (x > 0))
        hoof(m, g["fe" + s], x * .42, .95); hoof(m, g["pw" + s], x * .45, -.8)
        for q, bn in (((x * .42, 1.12, .82), g["wr" + s]), ((x * .45, 1.12, -1.05), g["hk" + s])): m.ball(.11, q, "bark", np.array(BARK) * 1.1, 2, .02, int(abs(q[0] * 10)), (1, 1.2, 1), bone=bn)
    # The hollow: carved ribs arch across the tunnel and spores glow inside.
    for s in (-1, 1):
        for z in np.linspace(-.38, .3, 6): m.tube([v(s * .46, 2.66, z), v(s * .58, 2.5, z + .02), v(s * .6, 2.28, z + .04), v(s * .56, 2.06, z + .06), v(s * .46, 1.94, z + .07)], [.045, .04, .04, .037, .03], 6, "plaster", np.array(BONE) * (.95 + .08 * (int(z * 10) % 2)), bone=bd)
    m.ball(.14, (0, 2.28, -.05), "glow", SPORE, 2, bone=bd, solid=False); m.ball(.24, (0, 2.28, -.05), "ember", (.5, 1.1, .3), 2, bone=bd, solid=False)
    for i in range(46): p = v(r.uniform(-.55, .55), r.uniform(2.05, 2.55), r.uniform(-.45, .35)); m.ball(r.uniform(.015, .04), p, "glow", np.array(SPORE) * r.uniform(.8, 1.2), 1, bone=bd, solid=False)
    # Moss and bracket growths snapped to the hide.
    pm = f.snap([v(r.uniform(-.3, .3), r.uniform(2.6, 3.0), r.uniform(-1.1, .8)) for _ in range(12)] + [v(x * .45, 2.3, .85) for x in (-1, 1)]); [m.ball(r.uniform(.1, .2), q + f.grad(q[None])[0] * .02, "moss", np.array(MOSS) * r.uniform(1.0, 1.3), 2, .01, i, (1.3, .45, 1.0), bone=bd) for i, q in enumerate(pm)]
    # Skull face: bare bone with hollow glowing sockets, brow ridges, a long muzzle, teeth, and a heavy jaw.
    hb = [("head", (0, 3.33, 1.46), (0, 3.37, 1.4), .19, .2), ("head", (0, 3.28, 1.7), (0, 3.1, 2.18), .125, .08), ("neck1", (0, 3.2, 1.3), (0, 3.3, 1.42), .26, .24), ("jaw", (0, 3.1, 1.68), (0, 2.98, 2.1), .085, .055)] + [("head", (s * .2, 3.43, 1.6), (s * .11, 3.46, 1.7), .055, .05) for s in (-1, 1)] + [("head", (s * .15, 3.26, 1.58), (s * .1, 3.2, 1.8), .065, .05) for s in (-1, 1)] + [("jaw", (s * .08, 3.1, 1.66), (s * .065, 3.0, 1.95), .04, .035) for s in (-1, 1)]
    base = Field(hb, .03); S = lambda *p: base.snap([p])[0]; car = [(S(s * .15, 3.4, 1.62), S(s * .1, 3.4, 1.66), .062, .07) for s in (-1, 1)] + [(S(s * .03, 3.17, 2.14), S(s * .03, 3.15, 2.16), .028, .028) for s in (-1, 1)]
    fh = Field(hb, .03, car, .004, 18, 6); sh2 = shadow(fh, .14, .05)
    flesh(m, g, fh, .026, "plaster", BONE, 2.0, .05, lambda P, N: sh2(P, N) * np.where(P[:, 2:3] < 1.45, np.array([[.45, .33, .25]]), 1.0))
    for s in (-1, 1):
        eye(m, hd, S(s * .13, 3.4, 1.62) + v(0, 0, -.015), .045, (1.5, 1.15, .35), "glow", (1.2, .9, .7), s * -10)
        for z in np.linspace(1.9, 2.1, 4): p = S(s * .055, 3.06, z); m.tube([p + v(0, .01, 0), p - v(0, .055, 0)], [.014, .003], 5, "plaster", (1.5, 1.4, 1.2), bone=hd, caps=False)
        for z in np.linspace(1.85, 2.02, 3): p = S(s * .045, 3.1, z); m.tube([p - v(0, .01, 0), p + v(0, .05, 0)], [.012, .003], 5, "plaster", (1.5, 1.4, 1.2), bone=g["jaw"], caps=False)
        q = v(s * .16, 3.5, 1.38); tip = q + v(s * .5, .55, -.15); ear = [q, q + v(s * .2, .2, -.05), q + v(s * .42, .38, -.1), tip]
        ribbon(m, ear, [.12, .22, .2, .03], (0, 0, 1), "cloth", np.array((.66, .5, .38)) * 1.1, g["ear" + ("L" if s > 0 else "R")]); ribbon(m, [p_ + v(-s * .015, .0, .01) for p_ in ear[:3]], [.08, .15, .12], (0, 0, 1), "cloth", (1.2, .7, .6), g["ear" + ("L" if s > 0 else "R")])
    m.ball(.045, S(0, 3.1, 2.19) + v(0, 0, .01), "fineleather", (.15, .12, .12), 2, bone=hd)
    for k in range(5): a = (k - 2) * .22; m.tube([v(0, 3.5, 1.35) + v(math.sin(a) * .2, 0, 0), v(math.sin(a) * .26, 3.36, 1.35 - math.cos(a) * .06), v(math.sin(a) * .3, 3.2, 1.3)], [.03, .02, .006], 5, "finebark", (.5, .5, .3), bone=g["neck1"], caps=False)
    # Antlers and the leaf canopy; ivy and moss trail from them.
    canopy = {1: Mesh(), -1: Mesh()}; tips = {1: antler(m, g["antlerL"], 1, r, canopy[1], 5), -1: antler(m, g["antlerR"], -1, r, canopy[-1], 15)}
    m.merge(canopy[1], bone=g["antlerL"]); m.merge(canopy[-1], bone=g["antlerR"])
    for s in (-1, 1):
        for i, tp in enumerate(tips[s][1:6]): m.card(tp - v(0, .12, 0), v(.34, 0, 0), v(0, -.7 - .15 * (i % 3), 0), "leaf_ivy", np.array((.9, 1.1, .5)) * r.uniform(.85, 1.15), .9, normal=v(0, .3, 1), base=False, bone=g["antlerL" if s > 0 else "antlerR"], bend=.1, seg=2)
        for i in range(4): p = v(s * (.2 + .3 * i), 3.6 + .1 * i, 1.3 - .25 * i); m.ball(.07, p, "moss", MOSS, 2, .01, i, (1.3, .6, 1.0), bone=g["antlerL" if s > 0 else "antlerR"])
        for i in range(10): p = tips[s][r.integers(0, len(tips[s]))] + r.normal(0, .3, 3) - v(0, .4, 0); m.ball(r.uniform(.015, .035), p, "glow", np.array(SPORE) * 1.1, 1, bone=g["antlerL" if s > 0 else "antlerR"], solid=False)
    m.bake_ao(1.2, 14, .9)
    # ----- poses: positive X swings a hanging limb back; legs fold at every joint when lifted.
    def fore(s, ang, lift=0.0): return {"sh" + s: (ang, 0, 0), "el" + s: (55 * lift, 0, 0), "wr" + s: (85 * lift, 0, 0), "fe" + s: (20 * lift, 0, 0)}
    def hind(s, ang, lift=0.0): return {"th" + s: (ang, 0, 0), "k" + s: (30 * lift, 0, 0), "hk" + s: (-50 * lift, 0, 0), "pw" + s: (30 * lift, 0, 0)}
    def legs(fl, fr, hl, hr): return mix(fore("L", fl[0], fl[1]), fore("R", fr[0], fr[1]), hind("L", hl[0], hl[1]), hind("R", hr[0], hr[1]))
    rest = mix(legs((0, 0), (0, 0), (0, 0), (0, 0)), pose(neck0=(-6, 0, 0), neck1=(8, 0, 0), head=(-4, 0, 0), tail=(10, 0, 0)))
    g.clip("idle", 3.2, clipseq(rest, (0, {}), (.5, pose(body=((1.5, 0, 0), (0, -.02, 0)), neck0=(-2, 8, 0), neck1=(10, 10, 0), head=(-8, 10, 3), earL=(0, 0, -14), tail=(6, 12, 0), antlerL=(0, 0, 2), antlerR=(0, 0, -2))), (1, {})), True)

    def trot(ph):
        o = {"body": ((2 * math.sin(2 * ph), 0, 3 * math.sin(ph)), (0, -.17 * math.sin(ph) ** 2, 0)), "neck1": (6 * math.sin(2 * ph), 0, 0), "head": (-6 * math.sin(2 * ph + 1), 0, 0), "tail": (14 * math.sin(2 * ph), 8 * math.sin(ph), 0), "antlerL": (0, 0, 3 * math.sin(2 * ph)), "antlerR": (0, 0, -3 * math.sin(2 * ph))}
        for k, (kind, s, off) in enumerate((("f", "L", 0), ("f", "R", math.pi), ("h", "L", math.pi), ("h", "R", 0))):
            a = 24 * math.sin(ph + off); lf = max(0, -math.cos(ph + off)); o.update((fore if kind == "f" else hind)(s, a, lf ** .8))
        return mix(rest, o)
    g.clip("move", .5, seq(*[(t, trot(t * 6.283)) for t in np.linspace(0, 1, 9)]), True)
    attack(g, 0, rest, mix(legs((10, 0), (-10, 0), (10, 0), (-10, 0)), pose(neck0=(18, -40, 0), neck1=(26, -30, 0), head=(30, -12, 0), body=((2, -10, 0), (0, -.1, 0)), antlerL=(0, 0, 10), antlerR=(0, 0, -10))), mix(legs((10, 0), (-10, 0), (10, 0), (-10, 0)), pose(neck0=(22, 48, 0), neck1=(28, 40, 0), head=(32, 22, 0), body=((2, 14, 0), (0, -.14, .1)), antlerL=(0, 0, -6), antlerR=(0, 0, 6))), pose(neck0=(6, 10, 0), neck1=(10, 8, 0)))
    attack(g, 1, rest, mix(legs((0, 0), (-82, 1.0), (0, 0), (0, 0)), pose(neck0=(-12, 0, 0), neck1=(0, 0, 0), body=((-4, 0, 0), (0, .04, 0)))), mix(legs((0, 0), (8, 0), (0, 0), (0, 0)), pose(body=((6, 0, 0), (0, -.14, .08)), neck1=(14, 0, 0), head=(10, 0, 0))), pose(shR=(-8, 0, 0)))
    attack(g, 2, rest, pose(neck0=(-26, 0, 0), neck1=(-30, 0, 0), head=(-34, 0, 0), jaw=(10, 0, 0), body=((-5, 0, 0), (0, 0, 0))), pose(neck0=(-36, 0, 0), neck1=(-42, 0, 0), head=(-56, 0, 0), jaw=(30, 0, 0), antlerL=(0, 0, -22), antlerR=(0, 0, 22), body=((-8, 0, 0), (0, .06, 0))), pose(neck0=(-12, 0, 0), neck1=(-14, 0, 0), head=(-20, 0, 0)), extra=[(.42, pose(neck0=(-36, 0, 0), neck1=(-42, 0, 0), head=(-56, 0, 0), jaw=(30, 0, 0), antlerL=(0, 0, 22), antlerR=(0, 0, -22))), (.58, pose(neck0=(-34, 0, 0), neck1=(-40, 0, 0), head=(-52, 0, 0), antlerL=(0, 0, -18), antlerR=(0, 0, 18)))])
    attack(g, 3, rest, mix(legs((16, 0), (16, 0), (-24, .3), (-24, .3)), pose(body=((12, 0, 0), (0, -.34, -.1)), neck0=(26, 0, 0), neck1=(34, 0, 0), head=(26, 0, 0), jaw=(10, 0, 0), tail=(-30, 0, 0))), mix(legs((-44, .4), (-44, .4), (40, .2), (40, .2)), pose(body=((20, 0, 0), (0, -.4, .35)), neck0=(30, 0, 0), neck1=(34, 0, 0), head=(34, 0, 0), tail=(-20, 0, 0))), pose(body=((8, 0, 0), (0, -.15, .5)), neck1=(10, 0, 0)))
    attack(g, 4, rest, pose(neck0=(-14, 0, 0), neck1=(-18, 0, 0), head=(-14, 0, 0), antlerL=(0, 0, 8), antlerR=(0, 0, -8), body=((-3, 0, 0), (0, 0, 0))), pose(neck0=(14, 0, 0), neck1=(18, 0, 0), head=(18, 0, 0), antlerL=(0, 0, -36), antlerR=(0, 0, 36), body=((4, 0, 0), (0, -.06, 0))), pose(neck1=(4, 0, 0), antlerL=(0, 0, -8), antlerR=(0, 0, 8)), extra=[(.45, pose(neck0=(14, 0, 0), neck1=(18, 0, 0), head=(18, 0, 0), antlerL=(0, 0, 20), antlerR=(0, 0, -20)))])
    attack(g, 5, rest, mix(legs((-50, 1.0), (-50, 1.0), (0, 0), (0, 0)), pose(neck1=(-10, 0, 0), body=((-6, 0, 0), (0, .06, 0)))), mix(legs((6, 0), (6, 0), (0, 0), (0, 0)), pose(body=((8, 0, 0), (0, -.16, .1)), neck0=(12, 0, 0), neck1=(16, 0, 0))), pose(neck1=(4, 0, 0)))
    up = mix(legs((-62, 1.0), (-62, 1.0), (26, 0), (26, 0)), pose(neck0=(-12, 0, 0), jaw=(16, 0, 0)))
    attack(g, 6, rest, mix(up, pose(body=((-30, 0, 0), (0, .3, -.2)))), mix(up, pose(body=((-30, 240, 0), (0, .3, -.2)), antlerL=(0, 0, -20), antlerR=(0, 0, 20))), pose(body=((-6, 360, 0), (0, 0, 0))), extra=[(.4, mix(up, pose(body=((-30, 110, 0), (0, .3, -.2))))), (.6, mix(up, pose(body=((-30, 350, 0), (0, .2, -.1)))))])
    attack(g, 7, rest, pose(neck0=(-20, 0, 0), neck1=(-24, 0, 0), head=(-24, 0, 0), jaw=(8, 0, 0), antlerL=(0, 0, 6), antlerR=(0, 0, -6)), pose(neck0=(-32, 0, 0), neck1=(-40, 0, 0), head=(-44, 0, 0), jaw=(24, 0, 0), antlerL=(0, 0, -14), antlerR=(0, 0, 14), body=((-6, 0, 0), (0, .05, 0))), pose(neck0=(-10, 0, 0), neck1=(-12, 0, 0)))
    flat = mix(legs((-40, 1.0), (-30, 1.2), (-50, 1.0), (-44, 1.2)), pose(body=((6, 0, 18), (0, -1.05, 0)), neck0=(34, 0, 0), neck1=(30, 0, 0), head=(26, 0, 0), jaw=(14, 0, 0), tail=(30, 0, 0)))
    reactions(g, rest, pose(body=((-6, 0, 4), (0, -.04, -.1)), neck0=(-20, 10, 0), neck1=(-26, 16, 0), head=(-20, 10, 8), antlerL=(0, 0, 14), antlerR=(0, 0, -14)), mix(legs((-20, .6), (-10, .4), (10, .6), (20, .8)), pose(body=((4, 0, 14), (0, -.4, 0)), neck0=(20, 0, 0))), flat, flat)
    g.clip("transform", 1, clipseq(rest, (0, {}), (.5, pose(neck0=(-24, 0, 0), neck1=(-30, 0, 0), head=(-30, 0, 0), body=((-8, 0, 0), (0, .1, 0)), antlerL=(0, 0, 20), antlerR=(0, 0, -20), jaw=(12, 0, 0))), (1, {})))
    return m, g


# ------------------------------------------------------------------ the Keeper of Seasons

LAC, SILK_R, SILK_G, SILK_B = (.36, .40, .64), (1.4, .42, .30), (1.45, 1.15, .42), (.55, .85, 1.4)


def armillary(m, bone, c, R, rot, tint=BRASS, wide=.11, n=144):
    """An astrolabe ring: a flat engraved band between twin rims, set with gems; it turns about its own normal."""
    c = np.asarray(c, float); rot = np.asarray(rot, float); P = lambda rr, a, z=0.0: c + rot @ v(rr * math.cos(a), rr * math.sin(a), z)
    A = np.linspace(0, 2 * math.pi, n + 1); V = np.concatenate([[P(R - wide, a) for a in A], [P(R, a) for a in A]]); nn = unit(rot @ v(0, 0, 1)); N = np.tile(nn, (2 * (n + 1), 1))
    col = np.array([np.asarray(tint, float) * (1.15 if (i // 2) % 3 else .55) for i in range(n + 1)]); col = np.concatenate([col, col])
    F = np.array([f for i in range(n) for f in ([i, i + 1, n + 1 + i], [i + 1, n + 2 + i, n + 1 + i])]); U = np.concatenate([np.stack([A * R, np.zeros(n + 1)], 1), np.stack([A * R, np.full(n + 1, wide)], 1)])
    m.add(V, N, U, F, "brass", col, bone=bone); m.add(V, -N, U, F[:, ::-1], "brass", col * .8, bone=bone)
    for dz in (-.03, .03): m.tube([P(R, a, dz) for a in A], .026, 6, "brass", np.asarray(tint) * 1.1, bone=bone, caps=False)
    m.tube([P(R - wide, a) for a in A], .02, 6, "brass", np.asarray(tint) * .9, bone=bone, caps=False)
    for k in range(12): a = k / 12 * 2 * math.pi + .1; m.ball(.034, P(R - wide * .5, a, .0), "glow" if k % 3 == 0 else "brass", (1.5, 1.2, .5) if k % 3 == 0 else tint, 1, squash=(1, 1, .8), rot=rot, bone=bone)


def emblem(m, bone, pos, n, kind, r):
    """A season's badge on a brass boss, turned to face along `n`."""
    F = frame(n); pos = np.asarray(pos, float); L = lambda x, y, z: pos + F @ v(x, y, z)
    m.lathe([(.21, 0), (.22, .02), (.19, .045), (.001, .05)], 18, "brass", BRASS, at=pos, rot=F, bone=bone)
    if kind == 0:
        for k in range(6): a = k / 6 * 2 * math.pi; m.ball(.065, L(.11 * math.cos(a), .075, .11 * math.sin(a)), "fruit", (1.5, .75, .95), 2, squash=(1, .6, 1), bone=bone)
        m.ball(.05, L(0, .09, 0), "glow", (1.6, 1.3, .4), 2, bone=bone, solid=False)
    elif kind == 1:
        m.ball(.1, L(0, .07, 0), "glow", (1.6, 1.25, .4), 2, squash=(1, .6, 1), bone=bone, solid=False)
        for k in range(12): a = k / 12 * 2 * math.pi; d = v(math.cos(a), 0, math.sin(a)); m.tube([L(*(d * .12 + v(0, .05, 0))), L(*(d * .3 + v(0, .06, 0)))], [.025, .004], 5, "brass", (1.6, 1.25, .45), bone=bone, caps=False)
    elif kind == 2:
        m.card(L(0, .08, 0), F[:, 0] * .5, F[:, 2] * .5, "leaf_maple", (1.5, .6, .3), 1, normal=n, base=False, bone=bone)
    else:
        for k in range(6):
            a = k / 6 * 2 * math.pi; d = v(math.cos(a), 0, math.sin(a)); m.tube([L(0, .07, 0), L(*(d * .15 + v(0, .07, 0))), L(*(d * .3 + v(0, .07, 0)))], [.03, .02, .004], 5, "snow", (1.2, 1.4, 1.65), bone=bone)
            for sgn in (-1, 1): e = unit(d + v(-d[2], 0, d[0]) * sgn * .8); m.tube([L(*(d * .19 + v(0, .07, 0))), L(*(d * .19 + e * .09 + v(0, .07, 0)))], [.014, .003], 4, "snow", (1.2, 1.4, 1.65), bone=bone, caps=False)


def keeper_of_seasons():
    r = rng(211); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("body", (0, 1.75, 0), "root"); B("chest", (0, 2.3, 0), "body"); B("head", (0, 3.0, .02), "chest"); B("crest", (0, 3.5, -.06), "head"); B("skirt0", (0, 1.5, 0), "body"); B("skirt1", (0, .95, 0), "skirt0")
    for s, x in (("R", -1), ("L", 1)): B("arm" + s, (x * .7, 2.75, 0), "chest"); B("fore" + s, (x * .95, 2.1, .15), "arm" + s); B("hand" + s, (x * 1.05, 1.45, .3), "fore" + s)
    B("ringA", (0, 2.1, 0), "body"); B("ringB", (0, 2.1, 0), "body"); B("ringC", (0, 2.1, 0), "body")
    for s, x in (("R", -1), ("L", 1)): B("stream" + s + "0", (x * .35, 1.85, -.2), "body"); B("stream" + s + "1", (x * .4, 1.0, -.28), "stream" + s + "0")
    c, bd, hd, cr, s0, s1 = g["chest"], g["body"], g["head"], g["crest"], g["skirt0"], g["skirt1"]
    # Core: dark under-armour; everything visible is plate over it.
    mid = [("chest", (0, 2.2, 0), (0, 2.62, 0), .30, .34, (1.35, 1, .95)), ("body", (0, 1.78, 0), (0, 2.15, 0), .22, .27), ("chest", (-.62, 2.78, 0), (.62, 2.78, 0), .15, .15), ("chest", (0, 2.78, 0), (0, 2.95, .02), .14, .12), ("head", (0, 3.0, .02), (0, 3.15, .02), .18, .18), ("skirt0", (0, 1.5, 0), (0, 1.1, 0), .28, .2), ("skirt1", (0, 1.1, 0), (0, .8, 0), .2, .07)]
    sides = [("armL", (.7, 2.75, 0), (.95, 2.12, .15), .11, .09), ("foreL", (.95, 2.1, .15), (1.05, 1.5, .3), .09, .085)]
    flesh(m, g, Field(sym(mid, sides), .06), .05, "metal", (.3, .32, .5), 1.5, .08)
    # Breast and back plates, medallion with a glowing core, gorget, belt.
    plate(m, c, (0, 2.32, .02), I, (.40, .42, .34), (-82, 82), (-48, 52), "metal", LAC, .014, .012, (16, 8), ridge=.03, dents=.003, seed=1, rivets=8, notch=lambda u: .12 * (1 - abs(2 * u - 1)) ** .7)
    plate(m, c, (0, 2.32, -.01), euler(0, 180, 0), (.38, .4, .30), (-82, 82), (-48, 50), "metal", np.array(LAC) * .85, .013, .011, (14, 7), dents=.003, seed=2)
    plate(m, c, (0, 2.0, .0), I, (.30, .2, .26), (0, 360), (-30, 30), "metal", np.array(LAC) * .95, .012, .01, (24, 3), flare=.08, seed=3); hoop(m, bd, (0, 1.88, 0), .30, .26, .035, "brass", BRASS); hoop(m, c, (0, 2.78, 0), .21, .19, .03, "brass", BRASS)
    for i in range(3): plate(m, bd, (0, 1.78 - .09 * i, 0), I, (.24 + .02 * i, .09, .22 + .02 * i), (0, 360), (-28, 24), "metal", np.array(LAC) * (1 - .06 * i), .01, .009, (24, 3), flare=.12, seed=5 + i)
    m.lathe([(.15, 0), (.16, .02), (.13, .045), (.1, .05), (.001, .055)], 20, "brass", BRASS, at=(0, 2.4, .335), rot=euler(90, 0, 0), bone=c); m.ball(.065, (0, 2.4, .39), "glow", (1.5, 1.15, .5), 2, bone=c, solid=False); m.ball(.1, (0, 2.4, .37), "ember", (1.3, .8, .3), 2, squash=(1, 1, .5), bone=c, solid=False)
    for k in range(8): a = k / 8 * 2 * math.pi; m.ball(.018, (.17 * math.cos(a), 2.4 + .17 * math.sin(a), .345), "brass", BRASS, 1, bone=c)
    # Skirt: four tiers of overlapping lacquered lames that taper to a floating point, brass-rimmed.
    for t, (y, R_) in enumerate(((1.52, .40), (1.22, .38), (.92, .30))):
        for k in range(12):
            a0 = k * 30 + (15 if t % 2 else 0); plate(m, s0 if t < 2 else s1, (0, y, 0), I, (R_, .22, R_), (a0 - 19, a0 + 19), (-42, 18), "metal", np.array(LAC) * (.88 + .12 * ((k + t) % 2)), .011, .009, (4, 3), flare=.15, seed=t * 20 + k, rivets=1 if t == 0 else 0)
        hoop(m, s0 if t < 2 else s1, (0, y + .035, 0), R_ + .02, R_ + .02, .018, "brass", BRASS, n=24)
    m.lathe([(.001, .72), (.05, .8), (.1, .9), (.15, 1.0)], 12, "brass", BRASS, bone=s1)
    # Helm: tall, ribbed, a glowing slit, aventail lames, a brass crest with silk tails, frost on the rim.
    m.lathe([(.2, 2.88), (.225, 2.95), (.228, 3.15), (.195, 3.35), (.125, 3.5), (.055, 3.58), (.001, 3.63)], 30, "metal", np.array(LAC) * 1.1, lump=lambda a, i: 1 + .07 * np.maximum(0, np.cos(a * 12)) ** 2, bone=hd)
    m.tube([v(x, 3.1, math.sqrt(.226 ** 2 - x * x) + .008) for x in np.linspace(-.14, .14, 9)], .018, 5, "glow", (1.7, 1.35, .5), bone=hd, caps=False, solid=False); m.tube([v(x, 3.16, math.sqrt(.226 ** 2 - x * x) + .004) for x in np.linspace(-.15, .15, 9)], .014, 5, "metal", np.array(LAC) * .4, bone=hd, caps=False)
    for i in range(3): hoop(m, hd, (0, 3.0 + .17 * i, 0), .232 - .018 * i, .232 - .018 * i, .02, "brass", BRASS, n=24)
    for i, (y, ry) in enumerate(((2.9, .13), (2.82, .12))): plate(m, hd, (0, y, 0), I, (.27 + .03 * i, ry, .26 + .03 * i), (0, 360), (-40, 15), "metal", np.array(LAC) * (.9 - .05 * i), .01, .009, (26, 3), flare=.22, seed=40 + i)
    for s in (-1, 1): m.ball(.017, (s * .06, 2.99, .222), "metal", (.1, .1, .15), 1, squash=(1, 1.4, .5), bone=hd); m.ball(.017, (s * .06, 2.95, .22), "metal", (.1, .1, .15), 1, squash=(1, 1.4, .5), bone=hd)
    m.box((.03, .5, .46), (0, 3.4, -.1), euler(8, 0, 0), mat="brass", tint=BRASS, bevel=.008, taper=.4, bone=cr); m.tube([v(0, 3.62, -.02), v(0, 3.75, -.2), v(0, 3.7, -.38)], [.03, .025, .01], 6, "brass", BRASS, bone=cr)
    for i in range(14): a = r.uniform(0, 6.283); p = v(math.sin(a) * .23, 2.9 + r.uniform(0, .08), math.cos(a) * .23); e = unit(v(math.sin(a) * .8, .5, math.cos(a) * .8) + r.normal(0, .25, 3)); m.tube([p, p + e * .05, p + e * r.uniform(.07, .13)], [.015, .01, .001], 5, "snow", (1.2, 1.4, 1.65), bone=hd)
    cloth_strip(m, [(0, 3.5, -.1), (0, 3.2, -.3), (0, 2.8, -.45), (0, 2.3, -.5), (0, 1.8, -.5)], .12, .2, SILK_G, [cr, cr, hd, c, c], r, (1, 0, 0), folds=.02)
    # Shoulders, gauntlets, silk.
    for s, x in (("R", -1), ("L", 1)):
        A_, F_, H_ = g["arm" + s], g["fore" + s], g["hand" + s]
        for i in range(4): plate(m, A_, (x * (.64 + .045 * i), 2.84 - .09 * i, 0), euler(0, 0, -x * (18 + 7 * i)), (.21 - .014 * i, .15, .22 - .015 * i), (x * 90 - 118, x * 90 + 118), (-14, 62 if i == 0 else 28), "metal", np.array(LAC) * (1.1 - .06 * i), .011, .01, (14, 5 if i == 0 else 3), flare=.1, rivets=5 if i in (0, 3) else 0, seed=20 + i, dents=.002)
        m.ball(.1, (x * .95, 2.1, .15), "brass", BRASS, 2, bone=F_)
        plate(m, F_, (x * .95, 2.12, .15), I, (.13, .13, .13), (0, 360), (-48, 48), "metal", np.array(LAC) * 1.05, .01, .01, (16, 5), ridge=.02, seed=31)
        for j in range(3): plate(m, F_, (x * (.985 + .03 * j), 1.95 - .2 * j, .18 + .05 * j), euler(-14, 0, x * 3), (.12 - .012 * j, .17, .12 - .012 * j), (0, 360), (-58, 58), "metal", np.array(LAC) * (1.0 - .05 * j), .01, .01, (18, 4), ridge=.012, seed=32 + j, flare=-.06, rivets=0); band(m, F_, (x * (.985 + .03 * j), 1.86 - .2 * j + .04, .18 + .05 * j), (x * .12, -1, .3), .125 - .012 * j, .02, "brass", BRASS)
        plate(m, H_, (x * 1.06, 1.45, .32), euler(-8, 0, x * 4), (.1, .12, .1), (0, 360), (-30, 55), "metal", LAC, .009, .009, (14, 4), ridge=.014, seed=36); m.ball(.03, (x * 1.06, 1.5, .43), "glow", (1.5, 1.2, .5), 2, bone=H_, solid=False)
        for j, (dx, dz) in enumerate(((-.06, .03), (-.02, .05), (.02, .05), (.06, .03))):
            b0 = v(x * 1.06 + dx, 1.38, .34 + dz); digit(m, H_, b0, [v(dx * .2, -.11, dz * .6 + .02), v(dx * .15, -.1, dz * .6 + .04), v(0, -.08, .05)], [.028, .026, .022, .008], "metal", np.array(LAC) * 1.1, 6); m.ball(.03, b0 + v(0, -.11, dz * .6 + .02), "brass", BRASS, 1, bone=H_)
        digit(m, H_, v(x * 1.0, 1.4, .36), [v(-x * .06, -.07, .08), v(-x * .03, -.06, .06)], [.03, .026, .008], "metal", np.array(LAC) * 1.1, 6)
        s0_, s1_ = g["stream" + s + "0"], g["stream" + s + "1"]
        for q, (t_, dx) in enumerate(((SILK_R if x < 0 else SILK_B, 0), (SILK_G, .12), (SILK_B if x < 0 else SILK_R, -.1))): cloth_strip(m, [(x * (.35 + dx), 1.85, -.2 + .05 * q), (x * (.4 + dx), 1.4, -.26), (x * (.44 + dx * 1.3), .9, -.32), (x * (.46 + dx * 1.5), .45, -.36), (x * (.45 + dx * 2), .05, -.34)], .16, .26, t_, [s0_, s0_, s1_, s1_, s1_], r, (1, 0, 0), folds=.03)
        cloth_strip(m, [(x * .78, 2.78, -.06), (x * .86, 2.4, -.2), (x * .9, 2.0, -.36), (x * .9, 1.6, -.46)], .14, .22, SILK_G if x < 0 else SILK_R, [A_, A_, F_, F_], r, (0, 0, 1), folds=.03)
    # Three astrolabe rings about the figure, four season badges on the middle one, leaves caught in the outer.
    cc = v(0, 2.1, 0); armillary(m, g["ringA"], cc, 1.5, I); armillary(m, g["ringB"], cc, 1.35, euler(0, 90, 0)); armillary(m, g["ringC"], cc, 1.2, euler(90, 0, 0))
    for k in range(4): a = (k * 90 + 45) * math.pi / 180; n_ = v(0, math.sin(a), -math.cos(a)); emblem(m, g["ringB"], cc + n_ * 1.35, n_, k, r)
    for k in range(10): a = k * 2.2; y = 1.5 + .13 * k; d = v(math.cos(a), 0, math.sin(a)); m.card(cc + d * (1.05 + .1 * (k % 3)) + v(0, y - 2.1, 0), np.cross(d, v(0, 1, 0)) * .16, v(0, .26, 0) + d * .04, "leaf_maple", (1.5, .6, .3) if k % 2 else (1.5, 1.0, .4), .95, normal=unit(d + v(0, .3, 0)), base=False, bone=g["ringC"])
    m.bake_ao(1.2, 14, .9)
    spin = lambda t, k=1: {"ringA": ((0, 0, 360 * t * k), (0, 0, 0)), "ringB": ((360 * t * k, 0, 0), (0, 0, 0)), "ringC": ((0, 360 * t * k, 0), (0, 0, 0))}
    stand = pose(armR=(-10, 0, -22), foreR=(-14, 0, 0), armL=(-10, 0, 22), foreL=(-14, 0, 0), head=(2, 0, 0))
    g.clip("idle", 2.4, seq(*[(t, mix(stand, spin(t), pose(body=((1.5 * math.sin(t * 6.283), 0, 2 * math.sin(t * 6.283)), (0, .07 * math.sin(t * 6.283), 0)), streamR0=(8 * math.sin(t * 6.283), 0, 3), streamL0=(-8 * math.sin(t * 6.283), 0, -3), streamR1=(10 * math.sin(t * 6.283 + 1), 0, 0), streamL1=(10 * math.sin(t * 6.283 + 2), 0, 0), crest=(6 * math.sin(t * 6.283), 0, 0), skirt1=(4 * math.sin(t * 6.283 + 2), 0, 0)))) for t in np.linspace(0, 1, 7)]), True)
    g.clip("move", 1.2, seq(*[(t, mix(stand, spin(t, 2), pose(body=((12 + 3 * math.sin(t * 6.283), 0, 3 * math.sin(t * 6.283)), (0, .05 * math.sin(t * 12.566), 0)), streamR0=(-30, 0, 3), streamL0=(-30, 0, -3), streamR1=(-18, 0, 0), streamL1=(-18, 0, 0), crest=(-24, 0, 0), skirt1=(-16, 0, 0), armR=(-22, 0, -30), armL=(-22, 0, 30)))) for t in np.linspace(0, 1, 7)]), True)
    attack(g, 0, stand, pose(armR=(0, 0, -34), armL=(0, 0, 34), chest=(-4, 0, 0)), pose(armR=(0, 0, -100), armL=(0, 0, 100), chest=(-6, 0, 0), head=(-6, 0, 0), streamR0=(0, 0, -30), streamL0=(0, 0, 30), crest=(-30, 0, 0)), pose(armR=(0, 0, -44), armL=(0, 0, 44)))
    attack(g, 1, stand, pose(armR=(-34, 0, -22), armL=(-34, 0, 22)), pose(armR=(-130, 0, -62), armL=(-130, 0, 62), foreR=(-20, 0, 0), foreL=(-20, 0, 0), head=(-8, 0, 0)), pose(armR=(-60, 0, -30), armL=(-60, 0, 30)))
    attack(g, 2, stand, pose(armR=(-60, 0, -20), armL=(-60, 0, 20), chest=(-4, 0, 0)), pose(armR=(-82, 0, -14), armL=(-82, 0, 14), handR=(-70, 0, 0), handL=(-70, 0, 0), chest=(8, 0, 0), body=((6, 0, 0), (0, -.1, 0))), pose(armR=(-36, 0, -20), armL=(-36, 0, 20)))
    spinr = lambda d: {"ringA": ((0, 0, d), (0, 0, 0)), "ringB": ((d, 0, 0), (0, 0, 0)), "ringC": ((0, d, 0), (0, 0, 0))}; low = lambda y: pose(body=((0, 0, 0), (0, y, 0)), armR=(-50, 0, -50), armL=(-50, 0, 50))
    attack(g, 3, stand, mix(pose(body=((0, 0, 0), (0, -.2, 0)), armR=(-30, 0, -40), armL=(-30, 0, 40)), spinr(0)), mix(low(-.5), spinr(290)), mix(pose(body=((0, 0, 0), (0, -.2, 0))), spinr(600)), extra=[(.4, mix(low(-.4), spinr(110))), (.46, mix(low(-.45), spinr(220))), (.56, mix(low(-.5), spinr(400))), (.62, mix(low(-.4), spinr(510)))])
    attack(g, 4, stand, pose(armL=(-60, 0, 10), foreL=(-30, 0, 0), chest=(0, -16, 0), head=(0, 12, 0)), pose(armL=(-100, 0, 10), foreL=(-6, 0, 0), chest=(0, 22, 0), head=(0, -10, 0), handL=(-10, 0, 0)), pose(armL=(-60, 0, 10), foreL=(-20, 0, 0), chest=(0, 8, 0)))
    attack(g, 5, stand, pose(armR=(-130, 0, -24), armL=(-130, 0, 24), foreR=(-20, 0, 0), foreL=(-20, 0, 0), head=(-6, 0, 0)), pose(armR=(-154, 0, -10), armL=(-154, 0, 10), head=(-12, 0, 0), crest=(-14, 0, 0)), pose(armR=(-96, 0, -20), armL=(-96, 0, 20)))
    up = {"ringA": ((0, 0, 0), (0, 1.0, 0)), "ringB": ((0, 0, 0), (0, 1.0, 0)), "ringC": ((0, 0, 0), (0, 1.0, 0))}
    attack(g, 6, stand, mix(pose(armR=(-150, 0, -30), armL=(-150, 0, 30)), up), mix(pose(armR=(-170, 0, -20), armL=(-170, 0, 20)), {"ringA": ((0, 0, 0), (0, -.1, 0)), "ringB": ((0, 0, 0), (0, -.1, 0)), "ringC": ((0, 0, 0), (0, -.1, 0))}), pose(armR=(-50, 0, -20), armL=(-50, 0, 20)))
    squeeze = {"ringA": ((0, 0, 180), (0, 0, 0), .7), "ringB": ((180, 0, 0), (0, 0, 0), .7), "ringC": ((0, 180, 0), (0, 0, 0), .7)}
    attack(g, 7, stand, pose(body=((-18, 0, 0), (0, .15, -.1)), armR=(-30, 0, -50), armL=(-30, 0, 50)), mix(pose(body=((70, 0, 0), (0, -.4, .5)), armR=(-120, 0, -20), armL=(-120, 0, 20), head=(-30, 0, 0)), squeeze), pose(body=((20, 0, 0), (0, 0, .1))))
    lie = pose(body=((0, 0, 40), (0, -1.1, 0)), head=(0, 0, 22), armR=(-20, 0, -60), armL=(-20, 0, 60), ringA=((0, 0, 40), (0, -.5, 0)), ringB=((30, 0, 0), (0, -.5, 0)), ringC=((0, 0, 20), (0, -.5, 0)))
    reactions(g, stand, pose(body=((0, 0, 8), (0, 0, 0)), head=(0, 0, -8), armR=(-30, 0, -50), armL=(-30, 0, 50)), pose(body=((0, 0, 20), (0, -.3, 0))), lie, lie)
    g.clip("transform", 1, clipseq(stand, (0, {}), (.5, mix(pose(armR=(0, 0, -50), armL=(0, 0, 50)), {"ringA": ((0, 0, 180), (0, .4, 0)), "ringB": ((180, 0, 0), (0, .4, 0)), "ringC": ((0, 180, 0), (0, .4, 0))})), (1, {})))
    g.clip("entrance", 1, clipseq(stand, (0, pose(head=(26, 0, 0), armR=(-40, 0, 10), armL=(-40, 0, -10))), (.3, mix(pose(head=(22, 0, 0), armR=(-40, 0, 6), armL=(-40, 0, -6)), {"ringA": ((0, 0, 60), (0, 0, 0))})), (.6, mix(pose(head=(8, 0, 0), armR=(-20, 0, -30), armL=(-20, 0, 30)), {"ringA": ((0, 0, 170), (0, .2, 0)), "ringB": ((90, 0, 0), (0, .2, 0)), "ringC": ((0, 90, 0), (0, .2, 0))})), (.85, mix(pose(head=(-8, 0, 0), armR=(0, 0, -60), armL=(0, 0, 60)), {"ringA": ((0, 0, 330), (0, .3, 0)), "ringB": ((250, 0, 0), (0, .3, 0)), "ringC": ((0, 250, 0), (0, .3, 0))})), (1, {"ringA": ((0, 0, 360), (0, 0, 0)), "ringB": ((360, 0, 0), (0, 0, 0)), "ringC": ((0, 360, 0), (0, 0, 0))})))
    return m, g


# ------------------------------------------------------------------ the Winter Crown

ICE, BLK, SNOWC, FACE = (.78, .94, 1.14), (.2, .27, .44), (1.35, 1.4, 1.55), (1.45, 1.42, 1.4)


def shard(m, bone, base, d, L, r0, mat="metal", tint=ICE, bend=0.0):
    """A jagged ice spike, tapering to a point."""
    d = unit(np.asarray(d, float)); base = np.asarray(base, float); m.tube([base, base + d * L * .5 + v(0, bend, 0), base + d * L], [r0, r0 * .55, .003], 5, mat, tint, bone=bone)


def vine(m, bone, a, b, turns, R, r, tint=(.55, .42, .32), n=14, seed=0):
    """A root winding in a helix about the line from a to b."""
    a, b = np.asarray(a, float), np.asarray(b, float); X = frame(b - a); pts = [a + (b - a) * t + R * (math.cos(t * turns * 6.283 + seed) * X[:, 0] + math.sin(t * turns * 6.283 + seed) * X[:, 2]) for t in np.linspace(0, 1, n)]
    m.tube(pts, np.linspace(r, r * .5, n), 5, "finebark", tint, 0, .25, int(seed * 10), bone=bone)


def winter_crown():
    r = rng(221); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("hips", (0, 2.7, 0), "root"); B("chest", (0, 3.6, 0), "hips"); B("neck", (0, 4.45, .1), "chest"); B("head", (0, 4.78, .12), "neck"); B("hood", (0, 4.9, -.1), "head"); B("crown", (0, 5.05, 0), "head"); B("shards", (0, 5.1, 0), "crown")
    B("skirt0", (0, 1.9, 0), "hips"); B("skirt1", (0, .9, 0), "skirt0"); B("cloakM", (0, 4.3, -.45), "chest"); B("cloakM1", (0, 2.6, -.8), "cloakM")
    for s, x in (("R", -1), ("L", 1)):
        B("arm" + s, (x * .7, 4.2, 0), "chest"); B("fore" + s, (x * 1.4, 3.45, .22), "arm" + s); B("hand" + s, (x * 1.82, 2.6, .52), "fore" + s); B("cloak" + s, (x * .8, 4.2, -.35), "chest")
        B("thigh" + s, (x * .3, 2.7, 0), "hips"); B("shin" + s, (x * .3, 1.45, .12), "thigh" + s); B("foot" + s, (x * .3, .28, .12), "shin" + s)
    c, hd, hdn, cr, sh_, ch0, ch1 = g["chest"], g["head"], g["hood"], g["crown"], g["shards"], g["cloakM"], g["cloakM1"]
    rime = lambda k=.45: (lambda P, N: 1 + k * np.clip(N[:, 1:2], 0, 1) ** 1.5 * np.array([[.8, 1.0, 1.3]]))
    # Body: a gaunt black-ice frame, long stilt legs and spar arms, frosted on every upward face.
    mid = [("chest", (0, 3.4, 0), (0, 4.2, 0), .26, .30, (1.2, 1, .8)), ("hips", (0, 2.5, 0), (0, 3.0, 0), .26, .24), ("hips", (-.3, 2.65, 0), (.3, 2.65, 0), .14, .14), ("neck", (0, 4.2, 0), (0, 4.5, .1), .12, .12), ("chest", (-.62, 4.22, 0), (.62, 4.22, 0), .12, .12)]
    sides = [("armL", (.7, 4.2, 0), (1.4, 3.45, .22), .11, .08), ("foreL", (1.4, 3.45, .22), (1.82, 2.6, .52), .08, .055), ("handL", (1.82, 2.6, .52), (1.9, 2.4, .6), .07, .05), ("thighL", (.3, 2.7, 0), (.3, 1.48, .12), .16, .11), ("shinL", (.3, 1.45, .12), (.3, .3, .15), .11, .08), ("footL", (.3, .28, .12), (.3, .08, .5), .09, .05)]
    f = Field(sym(mid, sides), .06, [], .01, 12, 4); flesh(m, g, f, .05, "rock", BLK, 1.6, .1, rime(.5))
    # Ribs of ice round a glowing heart, with roots and red leaves frozen between them.
    for i, y in enumerate((3.35, 3.55, 3.75, 3.95, 4.12)):
        for s in (-1, 1): m.tube([v(s * math.sin(a) * (.4 - .02 * i), y - .12 * (1 - a / 3.0), math.cos(a) * .32) for a in np.linspace(.4, 2.8, 10)], np.linspace(.04, .028, 10), 6, "metal", np.array(ICE) * (.9 + .1 * ((i + s) % 2)), 0, .1, i * 3 + s, bone=c)
    m.ball(.1, (0, 3.75, .1), "glow", (.55, 1.4, 1.7), 2, bone=c, solid=False); m.ball(.17, (0, 3.75, .1), "ember", (.35, .8, 1.1), 2, bone=c, solid=False)
    for k in range(7): a = k / 7 * 6.283; shard(m, c, v(math.cos(a) * .1, 3.75 + math.sin(a) * .1, .1), v(math.cos(a), math.sin(a), .6), .22, .025)
    vine(m, c, v(-.2, 4.25, .3), v(.18, 3.2, .3), 2.2, .06, .028, seed=.5); vine(m, c, v(.15, 4.2, .25), v(-.12, 3.3, .28), 1.8, .05, .022, seed=2.0)
    for p, rr, col in (((-.12, 3.9, .3), .2, (1.5, .5, .3)), ((.14, 3.55, .3), .18, (1.55, 1.0, .35)), ((.0, 4.1, .27), .16, (1.4, .45, .3))): m.card(v(*p), v(rr, 0, 0), v(0, rr, 0), "leaf_maple", col, 1, normal=v(0, .1, 1), base=False, bone=c, bend=.03)
    # The cloak of snow, open in front, ragged at the hem; a mantle of black ice with a ridge of shards; trains behind.
    PS = robe(m, g, [("chest", (0, 4.5, 0), .32, .30), ("chest", (0, 4.3, 0), .62, .46), ("chest", (0, 3.8, 0), .62, .48), ("hips", (0, 3.0, 0), .72, .56), ("skirt0", (0, 2.0, 0), .95, .78), ("skirt1", (0, 1.0, 0), 1.25, 1.0), ("skirt1", (0, .15, 0), 1.55, 1.3)], "snow", SNOWC, 10, .09, 56, .16, (0, 20), seed=2, scale=1.4)
    PM = robe(m, g, [("chest", (0, 4.55, 0), .35, .3), ("chest", (0, 4.42, 0), .82, .56), ("chest", (0, 4.0, 0), .95, .66), ("chest", (0, 3.55, 0), .88, .66)], "rock", BLK, 7, .06, 48, .1, (0, 26), seed=6, scale=1.4)
    for i in range(0, 49, 3): p = PM[-1, i]; n = unit(v(p[0], 0, p[2])); shard(m, c, p, n * .3 - v(0, 1, 0), r.uniform(.25, .55), .05, tint=np.array(ICE) * r.uniform(.85, 1.1))
    for i in range(0, 57, 4): p = PS[-1, i]; n = unit(v(p[0], 0, p[2])); shard(m, g["skirt1"], p, n * .2 + v(0, .5, 0), r.uniform(.2, .5), .06, "rock", np.array(BLK) * 1.1)
    for i in range(14): j = r.integers(1, 5); k = r.integers(4, 44); p = PM[j, k]; n = unit(v(p[0], .4, p[2])); shard(m, c, p, n, r.uniform(.4, 1.0), r.uniform(.06, .11), tint=np.array(ICE) * r.uniform(.9, 1.15))
    for i in range(16):
        j = r.integers(3, 16); k = r.integers(3, 54); p = PS[j, k]; n = unit(v(p[0], 0, p[2])); up = unit(np.cross(n, unit(r.normal(size=3)))) * r.uniform(.14, .24); m.card(p + n * .02, unit(np.cross(n, up)) * .2, up, "leaf_maple", [(1.5, .5, .3), (1.55, 1.0, .35), (1.4, .45, .3)][i % 3], 1, normal=n, base=False, bone=g["skirt0"] if j < 11 else g["skirt1"])
    for i in range(8): j = r.integers(4, 15); k = r.integers(3, 54); p = PS[j, k]; n = unit(v(p[0], 0, p[2])); vine(m, g["skirt0"], p + n * .02, p + n * .02 + v(r.normal(0, .3), -r.uniform(.5, 1.0), 0), 1.5, .04, .02, seed=i)
    for q, bn, x in ((0, ch0, 0), (1, g["cloakL"], 1), (2, g["cloakR"], -1)):
        pth = [(x * .3, 4.4, -.4), (x * .55, 3.5, -.75), (x * .9, 2.4, -1.0), (x * 1.3, 1.3, -1.2), (x * 1.6, .35, -1.5), (x * 1.9, .06, -2.2), (x * 2.1, .05, -3.0)] if x else [(0, 4.4, -.45), (0, 3.5, -.72), (0, 2.5, -.98), (0, 1.5, -1.25), (0, .6, -1.6), (0, .08, -2.1), (0, .05, -2.9)]
        cloth_strip(m, pth, .8, 1.5 if x == 0 else 1.0, (1.3, 1.36, 1.5) if q == 0 else (1.2, 1.26, 1.4), [ch0, ch0, ch1, ch1, ch1, ch1, ch1] if x == 0 else [bn, bn, bn, bn, ch1, ch1, ch1], r, (1, 0, 0), "snow", folds=.06)
    # Arms: long spar limbs with knuckle joints, shards along the edges, frozen roots and leaves, ice claws.
    for s, x in (("R", -1), ("L", 1)):
        A_, F_, H_ = g["arm" + s], g["fore" + s], g["hand" + s]; sp = lambda a, b, t: np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t
        sh0, el, wr = v(x * .7, 4.2, 0), v(x * 1.4, 3.45, .22), v(x * 1.82, 2.6, .52)
        for q, (bn, a, b) in enumerate(((A_, sh0, el), (F_, el, wr))):
            for t in (.2, .4, .6, .8): shard(m, bn, sp(a, b, t) + v(x * .06, .06, .0), v(x, 1.0, .2) + r.normal(0, .3, 3), r.uniform(.22, .4), .028, tint=np.array(ICE) * r.uniform(.85, 1.1), bend=-.03)
            vine(m, bn, a, b, 2.4, .1, .024, seed=q + (x > 0) * 3); band(m, bn, sp(a, b, .5), b - a, .125 - .02 * q, .02, "metal", ICE)
        for q, p in ((0, sh0), (1, el), (2, wr)):
            m.ball(.15 - .03 * q, p, "metal", np.array(ICE) * .9, 2, .03, q + (x > 0) * 5, bone=(A_, F_, H_)[q])
            for k in range(5): a = k / 5 * 6.283 + q; shard(m, (A_, F_, H_)[q], p + v(math.cos(a) * .1, math.sin(a) * .1, 0), v(math.cos(a), math.sin(a), .4), .22 - .04 * q, .022)
        plate(m, A_, (x * .74, 4.28, 0), euler(0, 0, -x * 20), (.28, .2, .26), (x * 90 - 100, x * 90 + 100), (-10, 62), "rock", np.array(BLK) * 1.15, .015, .013, (10, 5), flare=.1, dents=.012, ridge=.02, seed=60 + (x > 0))
        for j, (dx, dz) in enumerate(((-.07, .0), (-.02, .07), (.04, .08), (.09, .02))):
            b0 = wr + v(dx * 1.2, -.04, dz); digit(m, H_, b0, [v(dx * .3 + x * .02, -.22, dz * .5 + .06), v(dx * .2, -.2, dz * .6 + .1), v(0, -.13, .08)], [.036, .03, .024, .004], "metal", np.array(ICE) * (.95 + .05 * j), 5)
        digit(m, H_, wr + v(-x * .06, -.03, .06), [v(-x * .12, -.1, .1), v(-x * .05, -.08, .06)], [.04, .03, .004], "metal", ICE, 5)
        for t in (.3, .6): m.card(sp(el, wr, t) + v(x * .1, 0, .08), v(.16, 0, 0), v(0, .22, 0), "leaf_maple", (1.5, .5, .3), 1, normal=v(x * .5, 0, 1), base=False, bone=F_)
        cloth_strip(m, [sh0 + v(0, -.1, -.05), sp(sh0, el, .5) + v(0, 0, -.12), el + v(0, 0, -.1), sp(el, wr, .5) + v(0, -.3, -.18), wr + v(-x * .1, -.5, -.2)], .3, .45, (1.2, 1.26, 1.4), [A_, A_, F_, F_, F_], r, (0, 0, 1), "snow", folds=.04)
        T_, S_, O_ = g["thigh" + s], g["shin" + s], g["foot" + s]
        for t in (.2, .45, .7, .9): shard(m, T_ if t < .6 else S_, v(x * .3, 2.7 - 2.4 * t, .1) + v(x * .12, 0, .03), v(x, .3, .5), r.uniform(.18, .32), .03, "rock", np.array(BLK) * 1.2)
        m.ball(.14, (x * .3, 1.45, .12), "metal", np.array(ICE) * .9, 2, .03, 7 + (x > 0), bone=S_)
        for k in range(4): shard(m, O_, v(x * .3 + (k - 1.5) * .05, .1, .4 + .05 * k), v(0, .1, 1), .25 + .05 * k, .035, "rock", np.array(BLK) * 1.3)
        vine(m, S_, v(x * .3, 1.45, .12), v(x * .3, .35, .15), 2, .1, .02, seed=3 + (x > 0))
    # The face, deep in the hood: gaunt bone-white, sockets lit pale, a thin mouth; the hood of dark rimed cloth around it.
    hb = [("head", (0, 4.82, .0), (0, 4.86, -.02), .2, .21, (.95, 1.3, 1)), ("head", (0, 4.6, .1), (0, 4.5, .14), .1, .08), ("head", (0, 4.8, .17), (0, 4.66, .22), .04, .05), ("neck", (0, 4.5, .05), (0, 4.65, .06), .12, .1)] + [("head", (s * .12, 4.74, .12), (s * .14, 4.68, .13), .07, .06) for s in (-1, 1)] + [("head", (s * .11, 4.92, .14), (s * .04, 4.93, .17), .045, .045) for s in (-1, 1)]
    base = Field(hb, .03); S = lambda *p: base.snap([p])[0]
    car = [(S(s * .11, 4.84, .17), S(s * .06, 4.81, .21), .05, .06) for s in (-1, 1)] + [(S(s * .02, 4.62, .2), S(s * .02, 4.6, .21), .02, .02) for s in (-1, 1)] + [(S(-.08, 4.54, .17), S(0, 4.52, .19), .02, .022), (S(0, 4.52, .19), S(.08, 4.54, .17), .022, .02)]
    ff = Field(hb, .03, car, .0, 9, 3); sf = shadow(ff, .22, .04)
    flesh(m, g, ff, .022, "plaster", FACE, 2.0, .05, lambda P, N: sf(P, N) * (.9 + .1 * np.array([[.8, .95, 1.2]])))
    for s in (-1, 1): eye(m, hd, S(s * .09, 4.83, .185) + v(0, 0, -.01), .036, (.55, 1.5, 1.75), "glow", (1.3, .8, .6), s * -18)
    for x in np.linspace(-.06, .06, 5): p = S(x, 4.53, .18); m.tube([p + v(0, .01, 0), p - v(0, .025, 0)], [.007, .002], 4, "plaster", (1.5, 1.5, 1.45), bone=hd, caps=False)
    fd = Field([("hood", (0, 4.78, -.1), (0, 4.84, -.14), .44, .43, (1, 1.12, 1)), ("hood", (0, 4.4, -.08), (0, 4.62, -.1), .4, .42), ("hood", (0, 5.0, -.2), (0, 5.12, -.5), .3, .07)], .05, [((0, 4.78, .5), (0, 4.76, .1), .27, .27, (.95, 1.3, 1))], .008, 11, 5); sd = shadow(fd, .1, .06)
    flesh(m, g, fd, .035, "cloth", (.5, .58, .8), 1.6, .06, lambda P, N: sd(P, N) * (1 + .6 * np.clip(N[:, 1:2], 0, 1) ** 1.2 * np.array([[.8, 1.0, 1.3]])))
    pr = fd.snap([v(math.sin(a) * .3, 4.78 + math.cos(a) * .36, .38) for a in np.linspace(.3, 5.98, 20)], 4)
    for i, p in enumerate(pr): n = fd.grad(p[None])[0]; shard(m, hdn, p, n * .3 - v(0, 1, 0), r.uniform(.1, .26), .018, "snow", (1.4, 1.5, 1.7))
    # Crown: a black-ice circlet and a tall array of icicles; shards drift in a halo around it.
    hoop(m, cr, (0, 5.04, -.12), .39, .4, .05, "rock", np.array(BLK) * 1.4, ph=2, wob=.04); hoop(m, cr, (0, 5.12, -.12), .37, .38, .028, "metal", ICE, ph=1, wob=.05)
    for k in range(15):
        a = k / 15 * 6.283 + .2; L = (.55, .38, .5, .3, .52, .42, .56, .34, .48, .36, .54, .4, .5, .32, .46)[k]; d = v(math.sin(a), 0, math.cos(a)); b0 = v(0, 5.05, -.12) + d * v(.39, 0, .4); m.tube([b0, b0 + d * .04 + v(0, L * .5, 0), b0 + d * .09 * (1 + L) + v(0, L * .95, 0)], [.055, .035, .003], 6, "metal", np.array(ICE) * (1.0 + .12 * (k % 3)), 0, .06, k, bone=cr)
        if k % 5 == 0: m.ball(.035, b0 + v(0, .05, 0), "glow", (.55, 1.4, 1.7), 1, bone=cr, solid=False)
    for k in range(12): a = k / 12 * 6.283; d = v(math.cos(a), 0, math.sin(a)); p = v(0, 5.12 + .1 * math.sin(k * 2.1), 0) + d * .85; shard(m, sh_, p - d * .05, unit(v(-d[2], 0, d[0]) + v(0, .2, 0)), .26, .035, tint=np.array(ICE) * 1.1)
    m.bake_ao(1.3, 14, .9)
    # ----- poses
    stand = pose(armR=(-8, 0, -10), foreR=(-18, 0, 0), handR=(-6, 0, 0), armL=(-8, 0, 10), foreL=(-18, 0, 0), handL=(-6, 0, 0), head=(6, 0, 0), neck=(4, 0, 0))
    g.clip("idle", 2.8, clipseq(stand, (0, {}), (.5, pose(chest=((2, 0, 1), (0, .03, 0)), head=(2, 8, 0), cloakM=(5, 0, 0), cloakM1=(8, 0, 0), cloakL=(0, 0, 6), cloakR=(0, 0, -6), armL=(-14, 0, 14), armR=(-12, 0, -14), crown=((0, 6, 0), (0, 0, 0), 1.03), shards=(0, 30, 0), skirt1=(4, 0, 3))), (1, {"shards": (0, 60, 0)})), True)

    def glide(s, mid):
        a, b = ("R", "L") if s > 0 else ("L", "R")
        return mix(stand, pose(hips=((3 * s, 6 * s, 0), (0, .08 if mid else 0, 0)), chest=(3, -8 * s, 2 * s), head=(-2, 4 * s, 0), armR=(-8 + 14 * s, 0, -10), armL=(-8 - 14 * s, 0, 10), cloakM=(14, 0, 0), cloakM1=(22, 0, 2 * s), cloakL=(0, 0, 8 + 4 * s), cloakR=(0, 0, -8 + 4 * s), skirt1=(10, 0, 3 * s), ** {"thigh" + a: (-22, 0, 0), "shin" + a: (8, 0, 0), "thigh" + b: (20, 0, 0), "shin" + b: (30 if mid else 8, 0, 0)}))
    move_cycle(g, "move", .9, glide)
    big = lambda k: ((0, 0, 0), (0, 0, 0), k)
    attack(g, 0, stand, pose(head=(-12, 0, 0), crown=((-16, 0, 0), (0, 0, 0), 1.15), shards=(0, 0, 0)), pose(head=(20, 0, 0), crown=((34, 0, 0), (0, 0, 0), 1.35), neck=(10, 0, 0), armR=(-30, 0, -30), armL=(-30, 0, 30)), pose(crown=((10, 0, 0), (0, 0, 0), 1.0)))
    attack(g, 1, stand, pose(armL=(-40, 0, 36), foreL=(-10, 0, 0), chest=(0, -24, 0), hips=((4, -10, 0), (0, 0, 0))), pose(armL=(-84, 0, 64), foreL=(-30, 0, 0), chest=(0, 46, 0), hips=((8, 18, 0), (0, -.1, .1))), pose(armL=(-60, 0, 40), chest=(0, 22, 0)))
    attack(g, 2, stand, pose(crown=((4, 0, 0), (0, 0, 0), 1.05), hips=((0, 0, 0), (0, -.1, 0)), armR=(-30, 0, -50), armL=(-30, 0, 50)), pose(crown=((4, 0, 0), (0, 0, 0), 1.16), hips=((0, 0, 0), (0, -.25, 0)), armR=(-60, 0, -70), armL=(-60, 0, 70), shards=(0, 120, 0)), pose(crown=((0, 0, 0), (0, 0, 0), 1.0)))
    attack(g, 3, stand, pose(cloakL=(0, 0, 14), cloakR=(0, 0, -14), armR=(0, 0, -60), armL=(0, 0, 60)), pose(hips=((0, 180, 0), (0, 0, 0)), cloakL=(0, 0, 44), cloakR=(0, 0, -44), skirt1=(0, 0, 0), armR=(0, 0, -90), armL=(0, 0, 90)), pose(hips=((0, 360, 0), (0, 0, 0)), cloakL=(0, 0, 22), cloakR=(0, 0, -22)), extra=[(.4, pose(hips=((0, 100, 0), (0, 0, 0)), cloakL=(0, 0, 40), cloakR=(0, 0, -40), armR=(0, 0, -90), armL=(0, 0, 90))), (.58, pose(hips=((0, 280, 0), (0, 0, 0)), cloakL=(0, 0, 44), cloakR=(0, 0, -44), armR=(0, 0, -90), armL=(0, 0, 90)))])
    attack(g, 4, stand, pose(hips=((-10, 0, 0), (0, -.9, -.2)), chest=(-20, 0, 0), thighR=(-70, 0, 0), thighL=(-70, 0, 0), shinR=(100, 0, 0), shinL=(100, 0, 0), armR=(-60, 0, -20), armL=(-60, 0, 20), cloakM=(14, 0, 0)), pose(hips=((30, 0, 0), (0, .3, 1.0)), chest=(20, 0, 0), thighR=(-30, 0, 0), thighL=(30, 0, 0), armR=(-120, 0, -20), armL=(-120, 0, 20)), pose(hips=((10, 0, 0), (0, -.1, 1.2)), chest=(6, 0, 0)))
    attack(g, 5, stand, pose(armR=(-160, 0, -30), armL=(-160, 0, 30), crown=((0, 0, 0), (0, 0, 0), .9), shards=((0, 0, 0), (0, 0, 0), .5)), pose(armR=(-170, 0, -60), armL=(-170, 0, 60), crown=((0, 0, 0), (0, .4, 0), 1.25), shards=((0, 240, 0), (0, 0, 0), 1.8), head=(-10, 0, 0)), pose(armR=(-120, 0, -30), armL=(-120, 0, 30), crown=((0, 0, 0), (0, 0, 0), 1.0), shards=((0, 360, 0), (0, 0, 0), 1.0)), extra=[(.42, pose(armR=(-170, 0, -60), armL=(-170, 0, 60), shards=((0, 120, 0), (0, 0, 0), 1.3)))])
    attack(g, 6, stand, pose(head=(-30, 0, 0), neck=(-14, 0, 0), chest=(-8, 0, 0)), pose(head=(-62, 0, 0), neck=(-24, 0, 0), chest=(-16, 0, 0), armR=(-20, 0, -60), armL=(-20, 0, 60), cloakL=(0, 0, 30), cloakR=(0, 0, -30)), pose(head=(-20, 0, 0), neck=(-8, 0, 0)))
    attack(g, 7, stand, pose(armR=(-170, 0, -10), foreR=(-160, 0, 0), armL=(-170, 0, 10), foreL=(-160, 0, 0), chest=(-10, 0, 0)), pose(armR=(-62, 0, -12), foreR=(-30, 0, 0), armL=(-62, 0, 12), foreL=(-30, 0, 0), chest=(14, 0, 0), head=(10, 0, 0)), pose(armR=(-40, 0, -10), foreR=(-20, 0, 0), armL=(-40, 0, 10), foreL=(-20, 0, 0)))
    attack(g, 8, stand, pose(cloakR=(0, 0, -20), cloakL=(0, 0, 20), crown=((0, 0, 0), (0, 0, 0), .9), armR=(0, 0, -30), armL=(0, 0, 30)), pose(cloakR=(0, 0, -72), cloakL=(0, 0, 72), cloakM=(-14, 0, 0), armR=(0, 0, -100), armL=(0, 0, 100), crown=((0, 0, 0), (0, 0, 0), .8), head=(-8, 0, 0)), pose(cloakR=(0, 0, -40), cloakL=(0, 0, 40), crown=((0, 0, 0), (0, 0, 0), 1.0)))
    lie = pose(hips=((0, 0, 30), (0, -1.6, 0)), chest=(0, 0, 20), crown=((0, 0, 40), (0, -.2, 0)), head=(10, 0, 20), armR=(-10, 0, -90), armL=(-10, 0, 90), thighR=(-20, 0, 0), thighL=(30, 0, 0), skirt1=(0, 0, 0))
    reactions(g, stand, pose(chest=(-10, 0, 0), head=(-8, 0, 0), crown=((0, 0, 8), (0, 0, 0)), armR=(-30, 0, -40), armL=(-30, 0, 40)), pose(hips=((0, 0, 20), (0, -.7, 0)), crown=((0, 0, 20), (0, 0, 0)), chest=(0, 0, 10)), lie, lie)
    g.clip("transform", 1, clipseq(stand, (0, {}), (.5, pose(crown=((0, 0, 0), (0, .4, 0), 1.15), armR=(-30, 0, -30), armL=(-30, 0, 30), cloakM=(-6, 0, 0), shards=((0, 180, 0), (0, 0, 0), 1.4))), (1, {})))
    g.clip("entrance", 1, clipseq(stand, (0, pose(hips=((0, 0, 0), (0, -.8, 0)), chest=(40, 0, 0), head=(34, 0, 0), armR=(-10, 0, 10), armL=(-10, 0, -10))), (.35, pose(hips=((0, 0, 0), (0, -.6, 0)), chest=(30, 0, 0), head=(26, 0, 0))), (.65, pose(chest=(-8, 0, 0), head=(-10, 0, 0), armR=(-60, 0, -50), armL=(-60, 0, 50), crown=((0, 0, 0), (0, .3, 0), 1.1))), (.85, pose(chest=(-4, 0, 0), armR=(-20, 0, -60), armL=(-20, 0, 60), shards=((0, 180, 0), (0, 0, 0), 1.3))), (1, {})))
    return m, g


ASSETS = {"harvest_warden": harvest_warden, "festival_king": festival_king, "hollow_stag": hollow_stag, "keeper_of_seasons": keeper_of_seasons, "winter_crown": winter_crown}
