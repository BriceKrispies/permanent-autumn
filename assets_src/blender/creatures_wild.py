"""Wild creatures: woodland, mushroom, root, forest, abbey and seasonal enemies, built on the body kit.

Origin on the ground, facing +Z, the creature's right side at -X. Flyers (forest_spirit, seasonal_apparition) keep their
origin at the simulation's position, which sits `hover` metres above the ground, so their hem hangs at that height.
Clips: `idle` and `move` loop; `attack_N` lasts 3 with wind-up in [0,1], strike in [1,2], recovery in [2,3];
`stagger`, `rise` and `death` last 1; ambushers also get `hidden`.
Winter wolf, animated armor and frostbound monk live in `creatures_beasts`.
"""
from kit import *
import nature
from creatures import seq, mix, cloth_strip, straw_tuft

T1, T2 = 1 / 3, 2 / 3
IRON = (.62, .58, .58)
I3 = np.eye(3)
AUTUMN = [nature.RED, nature.SCARLET, nature.ORANGE, nature.GOLD, nature.AMBER]
GREENS = [(.50, .70, .36), (.42, .60, .30), (.62, .78, .40)]


# ---------------------------------------------------------------- shared clip helpers

def strike(g, n, wind, hit, after, rest=None):
    """attack_N: wind-up pose reached before unit 1, strike held in [1,2], recovery back to `rest` by unit 3."""
    q = rest or {}; W, H, A = mix(q, wind), mix(q, hit), mix(q, after)
    g.clip(f"attack_{n}", 3, seq((0, q), (T1 * .7, W), (T1, W), (.5, H), (T2, A), (1, q)))


def basics(g, stag, fall, lying=None, rest=None):
    q = rest or {}; g.clip("stagger", 1, seq((0, q), (.25, mix(q, stag)), (1, q)))
    g.clip("death", 1, seq((0, q), (.3, mix(q, fall[0])), (1, mix(q, fall[1]))))
    g.clip("rise", 1, seq((0, mix(q, fall[1]) if lying is None else lying), (1, q)))


def walk(s, amp, knee):
    """Biped stride; the right leg leads when s is +1."""
    return {"thighR": (-amp * s, 0, 0), "shinR": (6 if s > 0 else knee, 0, 0), "thighL": (amp * s, 0, 0), "shinL": (knee if s > 0 else 6, 0, 0),
            "armR": (.6 * amp * s, 0, -3), "armL": (-.6 * amp * s, 0, 3)}


def biped_gait(g, amp=22, knee=22, length=.6, base=None, drop=()):
    """A stride cycle. `base` is the standing pose, `drop` names the bones the stride must not swing."""
    b = base or {}; w = lambda s: mix(b, {k: q for k, q in walk(s, amp, knee).items() if k not in drop}, {"hips": ((0, 0, 0), (0, -.05, 0))})
    g.clip("move", length, seq((0, w(1)), (.25, b), (.5, w(-1)), (.75, b), (1, w(1))), True)


def frost(k=.3, h=.6):
    """Paint frost into the lower part of a creature: a bluish-white rime that fades upward."""
    return lambda P, N: 1 + k * np.clip(1 - P[:, 1:2] / h, 0, 1) * np.array([.6, .75, 1.0])


# ---------------------------------------------------------------- shared modelling helpers

def carved(blobs, k, make, noise=0.0, freq=9.0, seed=0):
    """A field whose cuts (sockets, grooves, mouths) are placed on its own uncut surface by `make(field)`."""
    f0 = Field(blobs, k, (), noise, freq, seed); return Field(blobs, k, make(f0), noise, freq, seed)


def groove(f, pts, r, deep=0.0):
    """Carve blobs along a polyline laid on the surface of `f`."""
    P = f.snap(np.asarray(pts, float)); P = P - f.grad(P) * deep; return [(P[i], P[i + 1], r, r) for i in range(len(P) - 1)]


def sock(f, p, r, deep=0.0, squash=None):
    P = f.snap([p])[0]; P = P - f.grad(P[None])[0] * deep; return [(P, P, r, r) + ((squash,) if squash else ())]


def eye(m, g, f, bone, p, r, col, mat="glow", lift=.2, flat=.6):
    """A glowing eye sitting in a socket cut at `p`."""
    P = f.snap([p])[0]; n = f.grad(P[None])[0]; m.ball(r, P + n * r * lift, mat, col, 2, squash=(1.15, flat, 1.0), rot=frame(n), bone=g[bone], solid=False)


def rchain(bone, pts, r0, r1):
    """Round-cone blobs chained along a path, tapering from r0 to r1."""
    k = len(pts) - 1; return [(bone, pts[i], pts[i + 1], r0 + (r1 - r0) * i / k, r0 + (r1 - r0) * (i + 1) / k) for i in range(k)]


def own(f, P):
    bones = sorted({q[0] for q in f.b}); d = np.stack([np.min([f.one(P, q) for q in f.b if q[0] == b], 0) for b in bones], 1); return [bones[i] for i in d.argmin(1)]


def leaves(m, g, f, at, flow, n, size, tints, r, mats=("leaf_maple",), lift=.3, spread=.3):
    """Leaf cards laid along the skin of `f`: `at` lists (centre, radius) regions, `flow(P)` the lie of the leaves."""
    A = np.array([q ** 2 for _, q in at]); pick = r.choice(len(at), n, p=A / A.sum())
    P = f.snap(np.array([np.asarray(at[i][0], float) + unit(r.normal(size=3)) * at[i][1] for i in pick])); N = f.grad(P)
    D = np.broadcast_to(np.asarray(flow(P), float), P.shape) + r.normal(0, spread, P.shape); D = unit(D - N * (D * N).sum(1, keepdims=True)); B = own(f, P)
    for i in range(n):
        e = unit(D[i] + N[i] * lift); x = unit(np.cross(e, N[i])); s = size * r.uniform(.7, 1.25); t = np.asarray(tints[int(r.integers(len(tints)))], float) * r.uniform(.85, 1.12)
        m.card(P[i] - N[i] * .012, x * s * .9, e * s, mats[i % len(mats)], t, .95, normal=unit(N[i] + e * .3), bend=-.1 * s, seg=2, bone=g[B[i]])


def spray(m, c, R, n, size, mats, tints, bone, r, lo=-1.0, tilt=.25):
    """Cards on a ball of radius R (the part above height `lo`, -1..1), facing outward: moss, leaf clumps."""
    c = np.asarray(c, float)
    for i in range(n):
        y = lo + (1 - lo) * (i + .5) / n; a = i * 2.39996 + r.normal(0, .25); s = math.sqrt(max(0, 1 - y * y)); d = v(math.cos(a) * s, y, math.sin(a) * s)
        e = unit(d * v(1, .5, 1) + r.normal(0, .28, 3)); x = unit(np.cross(v(0, 1, 0), e)); u = unit(np.cross(e, x)); w = size * r.uniform(.8, 1.2)
        m.card(c + d * R * r.uniform(.78, 1.0), x * w, u * w, mats[i % len(mats)], np.asarray(tints[int(r.integers(len(tints)))], float) * r.uniform(.88, 1.1), .95, normal=unit(d + v(0, tilt, 0)), base=False, bone=bone)


def outn(P, at, rot, rad):
    """Outward normals of an ellipsoid patch's points (`at`, `rot`, `rad` as given to `plate`)."""
    rot = np.asarray(rot); q = (np.asarray(P) - np.asarray(at)) @ rot; return unit(q / np.asarray(rad) ** 2) @ rot.T


def grip(m, bone, c, R=.05, w=.014, tint=(.34, .24, .2)):
    """Four fingers wrapped round a vertical shaft whose axis passes through `c`."""
    for j in range(4):
        y = c[1] + .04 - .027 * j; m.tube([v(c[0] + math.sin(t) * R, y, c[2] + math.cos(t) * R) for t in np.linspace(-2.1, 2.1, 7)], w, 5, "fineleather", tint, bone=bone, caps=False)


def ring(m, bone, c, rx, rz, w, mat, tint, n=20, tilt=0.0):
    m.tube([v(c[0] + math.sin(a) * rx, c[1] + tilt * math.cos(a), c[2] + math.cos(a) * rz) for a in np.linspace(0, 6.2832, n + 1)], w, 6, mat, tint, bone=bone, caps=False)


# ---------------------------------------------------------------- woodland archer

def woodland_archer():
    r = rng(31); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("hips", (0, .95, 0), "root"); B("chest", (0, 1.25, 0), "hips"); B("neck", (0, 1.52, 0), "chest"); B("head", (0, 1.6, .02), "neck")
    for s, x in (("R", -1), ("L", 1)):
        B("arm" + s, (x * .2, 1.47, 0), "chest"); B("fore" + s, (x * .24, 1.21, .02), "arm" + s); B("hand" + s, (x * .265, .97, .05), "fore" + s); B("thigh" + s, (x * .1, .93, 0), "hips"); B("shin" + s, (x * .11, .5, 0), "thigh" + s)
    B("quiver", (.1, 1.35, -.17), "chest"); B("bow", (.265, .97, .06), "handL")
    WOOD, FACE, MOSSY = (.90, .68, .50), (1.28, 1.02, .72), (.45, .66, .39)
    # Twisted wooden body: a lean trunk, long branch limbs and root feet, knotted with noise.
    core = [("hips", (0, .96, 0), (0, 1.1, 0), .10, .11, (1, 1, .85)), ("chest", (0, 1.13, 0), (0, 1.40, 0), .10, .125, (1.05, 1, .8)), ("chest", (-.17, 1.45, 0), (.17, 1.45, 0), .06, .06), ("neck", (0, 1.46, 0), (0, 1.56, .02), .05, .045)]
    side = [("armL", (.2, 1.47, 0), (.24, 1.21, .02), .05, .04), ("foreL", (.24, 1.21, .02), (.265, .99, .05), .04, .032), ("handL", (.265, .98, .05), (.272, .9, .08), .035, .03),
            ("thighL", (.1, .95, 0), (.11, .52, 0), .07, .05), ("shinL", (.11, .52, 0), (.11, .13, 0), .05, .04), ("shinL", (.115, .46, -.03), (.115, .3, -.03), .052, .044), ("shinL", (.11, .09, -.02), (.115, .05, .13), .046, .036, (1, .8, 1))]
    f = Field(core + mirrored(side), .035, noise=.005, freq=13, seed=5)
    flesh(m, g, f, .03, "bark", WOOD, 2.0, .04, lambda P, N: .8 + .3 * np.clip(N[:, 1:2], -.2, 1))
    for s in (-1, 1):  # knuckles and elbow burls
        for p, rr in (((s * .245, 1.2, .0), .05), ((s * .105, .5, .025), .056)): q = f.snap([p])[0]; m.ball(rr * .6, q, "bark", np.array(WOOD) * .9, 1, wob=.01, seed=3, bone=g["foreL" if p[1] > 1 else "shinL"] if s > 0 else g["foreR" if p[1] > 1 else "shinR"])
    wrap = f.snap([v(math.sin(t) * .14, 1.12 + .27 * t / 9.4, math.cos(t) * .11) for t in np.linspace(0, 9.4, 26)]); m.tube(wrap + f.grad(wrap) * .012, .011, 5, "finebark", (.46, .62, .30), bone=g["chest"], caps=False)
    # Carved wooden face inside a leaf-green hood.
    fb = [("head", (0, 1.62, .02), (0, 1.62, .045), .10, .095, (.95, 1.12, 1)), ("head", (0, 1.60, .10), (0, 1.57, .14), .028, .022), ("head", (0, 1.545, .07), (0, 1.54, .095), .05, .04)] + mirrored([("head", (.035, 1.655, .11), (.085, 1.65, .10), .024, .02), ("head", (.075, 1.585, .09), (.085, 1.575, .105), .03, .026)])
    cut = lambda f0: sock(f0, (-.043, 1.632, .15), .027) + sock(f0, (.043, 1.632, .15), .027) + groove(f0, [(-.035, 1.566, .15), (0, 1.561, .155), (.035, 1.566, .15)], .007)
    ff = carved(fb, .025, cut, .003, 16, 3); flesh(m, g, ff, .014, "wood", FACE, 3.0, .03)
    for s in (-1, 1): eye(m, g, ff, "head", (s * .043, 1.632, .15), .025, (2.2, 1.5, .5), lift=.35)
    m.tube([(-.085, 1.668, .12), (-.045, 1.665, .145), (0, 1.658, .15), (.045, 1.665, .145), (.085, 1.668, .12)], .012, 5, "bark", WOOD * np.array([.8, .8, .8]), bone=g["head"], caps=False)
    hb = [("head", (0, 1.65, 0), (0, 1.67, .05), .155, .14), ("head", (0, 1.72, -.03), (0, 1.8, -.17), .10, .03), ("neck", (0, 1.55, -.04), (0, 1.47, -.07), .13, .15), ("chest", (0, 1.47, -.08), (0, 1.30, -.11), .16, .17, (1.15, 1, .75))] + mirrored([("chest", (.12, 1.47, 0), (.17, 1.45, 0), .09, .09)])
    hood = Field(hb, .04, [((0, 1.625, .13), (0, 1.625, .36), .1, .125, (1, 1.1, 1))], .004, 12, 4)
    flesh(m, g, hood, .03, "cloth", MOSSY, 1.4, .04, lambda P, N: np.where(hood.one(P, (None, (0, 1.625, .13), (0, 1.625, .36), .1, .125, (1, 1.1, 1)))[:, None] < .014, .28, 1.0))
    ring(m, g["head"], (0, 1.625, .15), .12, .14, .013, "cloth", MOSSY * np.array([1.25, 1.2, 1.2]), 22)
    # Mantle of autumn leaf cards over the shoulders, back and upper arms, and twig sprigs with leaves.
    leaves(m, g, hood, [((0, 1.46, -.06), .24), ((0, 1.40, -.1), .18), ((-.15, 1.47, 0), .11), ((.15, 1.47, 0), .11), ((0, 1.62, -.12), .12)], lambda P: v(0, -1, -.35), 170, .23, AUTUMN, r, ("leaf_maple", "leaf_maple", "leaf_oval"), .3)
    leaves(m, g, f, [((-.22, 1.38, 0), .07), ((.22, 1.38, 0), .07), ((-.24, 1.2, .02), .05), ((.24, 1.2, .02), .05)], lambda P: v(0, -1, -.2), 22, .09, AUTUMN, r, ("leaf_maple",), .3)
    for s in (-1, 1):
        for k in range(3):
            b0 = v(s * (.2 + .02 * k), 1.5, -.05 - .025 * k); d = unit(v(s * (.7 + .2 * k), .9, -.4 + .2 * k)); pth = [b0, b0 + d * .13 + v(0, .02, 0), b0 + d * .27 + v(0, .07, -.03), b0 + d * .42 + v(0, .14, -.05)]
            m.tube(pth, [.016, .012, .008, .002], 5, "finebark", (.6, .45, .34), 0, .1, k + int(s), caps=False, bone=g["chest"]); m.card(pth[-1], unit(np.cross(d, v(0, 0, 1))) * .1, unit(d + v(0, .5, 0)) * .13, "leaf_maple", AUTUMN[(k + 2) % 5], .95, normal=v(0, 1, .3), bone=g["chest"])
    # Tunic of leaf-green cloth: a belted kilt with a ragged hem and torn tails.
    robe(m, g, [("hips", (0, 1.1, 0), .145, .115), ("hips", (0, .96, 0), .17, .13), ("hips", (0, .82, 0), .2, .16), ("hips", (0, .68, 0), .22, .18)], "cloth", MOSSY, 7, .03, 40, .045, seed=3, hem=(.2, .3, .18), scale=1.3)
    ring(m, g["hips"], (0, 1.1, 0), .152, .122, .02, "fineleather", (.5, .34, .24), 22); m.box((.06, .055, .024), (0, 1.1, .124), mat="brass", tint=(1.1, .95, .55), bevel=.008, bone=g["hips"])
    for x in (-.08, .06, .15): cloth_strip(m, [(x, .7, .2), (x * 1.05, .56, .215), (x * 1.1, .42, .225)], .07, .09, MOSSY * np.array([.9, .95, .9]), [g["hips"]], r, (1, 0, 0), ragged=True)
    for k in range(10): a = k * .63; m.card(v(math.sin(a) * .2, .72, math.cos(a) * .17), v(math.cos(a), 0, -math.sin(a)) * .1, v(0, -.17, 0), "leaf_maple", AUTUMN[k % 5], .95, normal=v(math.sin(a), 0, math.cos(a)), bone=g["hips"])
    # Quiver of fletched arrows on the back and a strap across the chest.
    m.tube([(.11, 1.0, -.2), (.09, 1.25, -.18), (.05, 1.5, -.15)], [.052, .06, .056], 10, "leather", (.6, .4, .26), bone=g["quiver"]); ring(m, g["quiver"], (.05, 1.5, -.15), .06, .06, .012, "fineleather", (.4, .27, .2), 12)
    for k in range(6):
        b0 = v(.05 + .035 * math.cos(k * 1.1), 1.5, -.15 + .035 * math.sin(k * 1.1)); d = unit(v(.15 * math.cos(k * 1.1), 1, .15 * math.sin(k * 1.1) - .05)); m.tube([b0 - d * .06, b0 + d * .2], .005, 4, "finebark", (1.15, 1.0, .75), bone=g["quiver"], caps=False); straw_tuft(m, b0 + d * .17, d, .07, 3, r, g["quiver"], .3, .035, AUTUMN[k % 5])
    st = f.snap([(-.1, 1.44, .08), (-.06, 1.3, .115), (0, 1.2, .12), (.07, 1.12, .112)]); m.tube(st + f.grad(st) * .014, .02, 6, "fineleather", (.5, .34, .24), bone=g["chest"], caps=False)
    # Antler-twig bow, string and a nocked arrow, carried in the left hand.
    u = np.linspace(-1, 1, 11); bp = [v(.265, .97 + .52 * q, .1 + .1 * (1 - q * q)) for q in u]; m.tube(bp, .022 - .014 * np.abs(u), 6, "finebark", (.86, .68, .48), 0, .22, 3, bone=g["bow"])
    for q, d in ((-.5, -1), (.45, 1), (.8, 1)): p0 = bp[int(round((q + 1) * 5))]; m.tube([p0, p0 + v(.05, .04 * d, -.02), p0 + v(.11, .1 * d + .02, -.05)], [.011, .008, .002], 4, "finebark", (.86, .68, .48), bone=g["bow"], caps=False)
    m.tube([bp[0] + v(0, 0, 0), v(.265, .98, -.04), bp[-1]], .0035, 4, "finecloth", (1.3, 1.25, 1.1), bone=g["bow"], caps=False)
    m.tube([v(.265, .99, -.03), v(.265, .99, .74)], [.0045, .004], 4, "finebark", (1.15, 1.0, .75), bone=g["bow"], caps=False); m.lathe([(.011, 0), (.017, .03), (.001, .07)], 8, "metal", IRON, at=(.265, .99, .74), rot=euler(90, 0, 0), bone=g["bow"]); straw_tuft(m, (.265, .99, .0), v(0, .1, 1), .08, 4, r, g["bow"], .25, .04, (1.4, .5, .35))
    spray(m, (.265, .98, .12), .07, 5, .07, ("leaf_aspen",), [(.8, 1.0, .5), (1.2, .8, .4)], g["bow"], r)
    # Poses: the bow stays upright while the arm swings, so its bone counter-rotates.
    ready = {"armL": (-34, 0, 5), "foreL": (-32, 0, 0), "bow": (66, 0, 0), "armR": (-14, 0, -8), "foreR": (-34, 0, 0), "head": (2, 0, 0)}
    g.clip("idle", 2.4, seq((0, ready), (.5, mix(ready, {"chest": (3, 4, 0), "head": (-3, 9, 0), "armR": (-17, 0, -8)})), (1, ready)), True)
    biped_gait(g, 22, 22, .6, ready, ("armL", "foreL"))
    aim = {"armL": (-90, 0, 6), "foreL": (0, 0, 0), "bow": (90, 0, 0)}
    strike(g, 0, mix(aim, {"armR": (-62, 0, -38), "foreR": (-105, 0, 24), "chest": (0, 12, 0), "head": (0, 12, 0)}), mix(aim, {"armR": (-14, 0, -72), "foreR": (-26, 0, 0), "chest": (0, -8, 0), "head": (0, -4, 0)}),
           {"armL": (-62, 0, 6), "foreL": (-10, 0, 0), "bow": (72, 0, 0), "armR": (-20, 0, -30), "foreR": (-40, 0, 0)}, ready)
    hi = {"armL": (-165, 0, 10), "foreL": (0, 0, 0), "bow": (165, 0, 0)}
    strike(g, 1, mix(hi, {"armR": (-160, 0, -18), "foreR": (-40, 0, 0), "chest": (-10, 0, 0), "head": (-12, 0, 0)}), {"armL": (-120, 0, 8), "foreL": (0, 0, 0), "bow": (120, 0, 0), "armR": (-70, 0, -70), "foreR": (-50, 0, 0), "chest": (-14, 0, 0)},
           {"armL": (-70, 0, 8), "foreL": (-10, 0, 0), "bow": (80, 0, 0), "armR": (-30, 0, -20)}, ready)
    basics(g, {"chest": (-14, 0, 4), "head": (-18, 14, 0), "armL": (-60, 0, 24), "bow": (60, 0, 0)},
           ({"chest": (-24, 0, 0), "head": (-30, 0, 0), "hips": ((-10, 0, 0), (0, -.08, 0)), "armL": (-110, 0, 40), "bow": (60, 0, 0), "armR": (-120, 0, -40)},
            {"root": ((-86, 0, 6), (0, .16, 0)), "chest": (4, 0, 0), "head": (10, 0, 10), "armL": (-120, 0, 60), "armR": (-100, 0, -60), "bow": (20, 0, 0), "thighR": (-20, 0, 0), "shinR": (30, 0, 0)}), rest=ready)
    m.bake_ao(.7, 16, .9)
    return m, g


# ---------------------------------------------------------------- mushroom creature (ambusher)

CAP = [(.19, .03), (.32, .012), (.46, -.012), (.58, -.03), (.63, 0), (.62, .04), (.57, .09), (.48, .16), (.37, .23), (.25, .30), (.12, .355), (.001, .385)]


def mushroom_creature():
    r = rng(41); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("body", (0, .3, 0), "root"); B("cap", (0, .82, -.04), "body")
    for s, x in (("R", -1), ("L", 1)): B("arm" + s, (x * .27, .62, .03), "body"); B("leg" + s, (x * .14, .26, 0), "body")
    FLESH, REDC = (1.35, 1.22, .98), (1.42, .42, .30)
    # Stout fleshy stem with a heavy-lidded sulky face, stubby arms and legs.
    stem = [("body", (0, .12, 0), (0, .30, 0), .22, .28, (1, .8, 1)), ("body", (0, .30, 0), (0, .58, .01), .28, .245), ("body", (0, .58, 0), (0, .84, 0), .245, .19)]
    stem += mirrored([("armL", (.2, .64, .02), (.31, .52, .08), .085, .075), ("armL", (.31, .52, .08), (.36, .36, .15), .075, .068), ("legL", (.14, .26, 0), (.16, .12, .01), .105, .09), ("legL", (.16, .08, .05), (.16, .05, .17), .095, .07, (1, .75, 1)),
                      ("body", (.125, .5, .2), (.13, .49, .205), .07, .062), ("body", (.1, .44, .2), (.12, .42, .2), .05, .045), ("body", (.04, .695, .235), (.15, .67, .225), .042, .034), ("body", (.045, .648, .255), (.125, .635, .248), .038, .03), ("armL", (.33, .4, .12), (.34, .38, .13), .09, .09)])
    stem += [("body", (0, .57, .245), (0, .55, .27), .035, .03)]
    cuts = lambda f0: sock(f0, (-.085, .612, .27), .04) + sock(f0, (.085, .612, .27), .04) + groove(f0, [(-.125, .41, .26), (-.065, .45, .28), (0, .462, .285), (.065, .45, .28), (.125, .41, .26)], .02, .006)
    f = carved(stem, .05, cuts, .004, 12, 2)
    flesh(m, g, f, .03, "skin", FLESH, 2.0, .04, lambda P, N: (.62 + .5 * np.clip(P[:, 1:2] / .8, 0, 1)) * np.array([[1.0, .96, .9]]))
    for s in (-1, 1):
        eye(m, g, f, "body", (s * .085, .612, .27), .029, (1.6, 1.1, .35), lift=.3)
        m.ball(.047, (s * .085, .648, .272), "skin", FLESH * np.array([.85, .72, .66]), 2, squash=(1.25, .55, .95), bone=g["body"])
    for x in (-.075, -.04, 0, .04, .075):
        q = f.snap([(x, .452, .29)])[0]; n = f.grad(q[None])[0]; m.tube([q + v(0, -.01, 0), q + v(0, .026, 0) + n * .008], [.0095, .001], 4, "skin", (1.55, 1.5, 1.35), bone=g["body"])
    for x in (-.04, .04): q = f.snap([(x, .474, .29)])[0]; m.tube([q + v(0, .01, 0), q + v(0, -.032, .006)], [.008, .001], 4, "skin", (1.55, 1.5, 1.35), bone=g["body"])
    m.lathe([(.2, .64), (.25, .69), (.3, .75), (.27, .8), (.2, .83)], 40, "skin", (1.25, .95, .72), lump=lambda a, i: 1 + .09 * np.cos(22 * a) * (i > 0), bone=g["body"])
    for s, x in (("R", -1), ("L", 1)):
        for k in range(3): m.ball(.033, (x * .16 + (k - 1) * .052, .036, .238 - .012 * abs(k - 1)), "skin", FLESH * np.array([.9, .8, .72]), 2, squash=(1, .8, 1.15), bone=g["leg" + s])
    m.tube([(-.12, .735, .21), (-.07, .72, .235), (0, .715, .24), (.07, .72, .235), (.12, .735, .21)], .02, 6, "skin", FLESH * np.array([.7, .6, .55]), bone=g["body"], caps=False)
    ring(m, g["body"], (0, .76, 0), .21, .21, .026, "skin", (1.5, 1.4, 1.2), 24)
    for s in (-1, 1):
        for j, y in enumerate((.44, .39, .34)): m.ball(.014, f.snap([(s * .34 + s * .02 * j, y, .22)])[0], "skin", (1.0, .85, .75), 1, bone=g["arm" + ("R" if s < 0 else "L")])
    # The spotted cap, tilted back like a hat: gills hang beneath it.
    R, at, cb = euler(-12, 0, 0), v(0, .82, -.04), g["cap"]
    tint = np.array([(1.1, .8, .58)] * 4 + [(1.0, .3, .22)] + [REDC] * 5 + [(1.55, .5, .34)] * 2)
    m.lathe(CAP, 40, "fruit", tint, at=at, rot=R, lump=lambda a, i: 1 + .03 * np.sin(5 * a + 1) + .02 * np.sin(11 * a), uscale=3, bone=cb)
    ur, uy = np.array([q[0] for q in CAP[:4]]), np.array([q[1] for q in CAP[:4]]); dr, dy = np.array([q[0] for q in CAP[5:]]), np.array([q[1] for q in CAP[5:]])
    for k in range(48):
        a = k * 6.2832 / 48; r1 = .56 if k % 2 else .46; p0, p1 = v(math.sin(a) * .21, np.interp(.21, ur, uy) - .01, math.cos(a) * .21), v(math.sin(a) * r1, np.interp(r1, ur, uy) - .008, math.cos(a) * r1)
        m.beam(R @ p0 + at, R @ p1 + at, .011, .05, "cloth", (1.15, .85, .6) if k % 3 else (1.0, .72, .52), bevel=0, bone=cb)

    def dome(rr, a):
        y = np.interp(rr, dr[::-1], dy[::-1]); y2 = np.interp(rr + .02, dr[::-1], dy[::-1]); nn = unit(v(-(y2 - y), .02, 0)); return v(math.sin(a) * rr, y, math.cos(a) * rr), v(math.sin(a) * nn[0], nn[1], math.cos(a) * nn[0])
    for k, (a, rr, sz) in enumerate(((.3, .5, .075), (1.2, .42, .06), (2.0, .52, .08), (2.9, .34, .05), (3.6, .48, .07), (4.4, .38, .065), (5.2, .5, .075), (5.9, .3, .05), (.9, .22, .04), (4.0, .2, .04))):
        p, n = dome(rr, a); m.ball(sz, R @ (p + n * .004) + at, "cloth", (1.5, 1.45, 1.35), 1, squash=(1, .4, 1), rot=R @ frame(n), bone=cb)

    def shroom(p, n, s, bone, cap_t, stalk=(1.4, 1.3, 1.1)):
        n = unit(n); top = p + n * s * .45; m.tube([p - n * .01, p + n * s * .2, top], [.034 * s, .03 * s, .026 * s], 7, "skin", stalk, bone=bone)
        m.lathe(np.array([(.08, 0), (.14, .015), (.15, .04), (.11, .075), (.06, .10), (.001, .115)]) * s, 12, "fruit", cap_t, at=top, rot=frame(n), bone=bone)
    for p, n, s, t in (((-.12, .62, -.3), (-.2, .3, -1), 1.5, (1.55, .85, .4)), ((.2, .48, -.26), (.5, .1, -1), 1.1, (1.4, 1.3, 1.1)), ((-.22, .3, -.2), (-.6, .3, -1), .9, REDC), ((.3, .66, .0), (1, .8, 0), 1.0, (1.55, .85, .4))):
        q = f.snap([p])[0]; shroom(q, f.grad(q[None])[0] * .6 + unit(n) * .4, s, g["body"], t)
    for a, rr, s, t in ((.5, .3, 1.4, (1.4, 1.3, 1.1)), (2.4, .38, 1.0, (1.55, .85, .4)), (4.6, .22, 1.2, (1.4, 1.3, 1.1))): p, n = dome(rr, a); shroom(R @ p + at, R @ n, s, cb, t)
    m.ball(.25, (0, .03, 0), "moss", (.8, .95, .55), 2, wob=.02, seed=1, squash=(1, .3, 1), bone=0)
    for q, rr in ((v(-.2, .5, -.2), .09), (v(.1, .8, .12), .07), (v(.28, .5, -.06), .08)): p = f.snap([q])[0]; m.ball(rr, p + f.grad(p[None])[0] * .01, "moss", (.75, .95, .5), 2, wob=.015, seed=2, squash=(1, .55, 1), bone=g["body"])
    for k in range(4): a = 1.0 + 1.35 * k; p, n = dome(.46, a); m.card(R @ p + at, R @ v(math.cos(a), 0, -math.sin(a)) * .14, R @ unit(n + v(0, .6, 0)) * .16, "leaf_single", AUTUMN[k % 5], .95, normal=R @ n, bone=cb)
    # Poses.
    rest = {}; sunk = {"body": ((0, 0, 0), (0, -.72, 0))}
    g.clip("idle", 2.2, seq((0, rest), (.5, {"cap": (3, 0, 2), "armL": (0, 0, 4), "armR": (0, 0, -4), "body": ((2, 0, 0), (0, -.01, 0))}), (1, rest)), True)

    def step(s): return {"body": ((0, 0, 7 * s), (0, -.02, 0)), "legL": (-24 * s, 0, 0), "legR": (24 * s, 0, 0), "armL": (22 * s, 0, 6), "armR": (-22 * s, 0, -6), "cap": (0, 0, -4 * s)}
    g.clip("move", .8, seq((0, step(1)), (.25, {"body": ((0, 0, 0), (0, -.01, 0))}), (.5, step(-1)), (.75, {"body": ((0, 0, 0), (0, -.01, 0))}), (1, step(1))), True)
    g.clip("hidden", 1, seq((0, sunk), (1, sunk)), True)
    g.clip("rise", 1, seq((0, sunk), (.6, {"body": ((0, 0, 0), (0, -.12, 0)), "cap": (-12, 0, 0)}), (1, rest)))
    wind = {"body": ((-8, 0, 0), (0, -.08, 0)), "cap": (-20, 0, 0), "armL": (-60, 0, 20), "armR": (-60, 0, -20), "legL": (10, 0, 0), "legR": (10, 0, 0)}; puff = lambda k: {"body": ((10, 0, 4 * k), (0, .0, .05)), "cap": (6, 0, 12 * k), "armL": (-80, 0, 40), "armR": (-80, 0, -40)}
    g.clip("attack_0", 3, seq((0, rest), (T1 * .7, wind), (T1, wind), (.4, puff(1)), (.5, puff(-1)), (.6, puff(1)), (T2, puff(0)), (1, rest)))
    strike(g, 1, {"body": (-14, 0, 0), "cap": (-30, 0, 0), "armL": (-40, 0, 30), "armR": (-40, 0, -30)}, {"body": ((36, 0, 0), (0, -.04, .1)), "cap": (50, 0, 0), "armL": (-70, 0, 20), "armR": (-70, 0, -20), "legL": (-14, 0, 0), "legR": (-14, 0, 0)},
           {"body": (12, 0, 0), "cap": (20, 0, 0)})
    g.clip("stagger", 1, seq((0, rest), (.25, {"body": ((0, 0, 14), (0, 0, 0)), "cap": (-20, 0, 10), "armL": (-30, 0, 40), "armR": (-30, 0, -40)}), (1, rest)))
    g.clip("death", 1, seq((0, rest), (.3, {"body": ((0, 0, 40), (0, -.08, 0)), "cap": (10, 0, 14)}), (1, {"body": ((0, 0, 82), (0, -.14, .0)), "cap": (30, 0, 20), "armL": (-40, 0, 50), "armR": (30, 0, -30)})))
    m.bake_ao(.5, 14, .85)
    return m, g


# ---------------------------------------------------------------- root strangler (ambusher)

def root_strangler():
    r = rng(51); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("trunk", (0, .2, 0), "root"); B("head", (0, .8, .08), "trunk"); B("jaw", (0, .6, .15), "head")
    for s, x in (("R", -1), ("L", 1)): B("arm" + s, (x * .2, .62, .05), "trunk"); B("fore" + s, (x * .5, .5, .28), "arm" + s); B("hand" + s, (x * .78, .3, .55), "fore" + s)
    BARKC = (.62, .46, .34); mound = (.42, .32, .24)
    # A heaving knot: the trunk mass, coils twisting round it, buttress roots, two long tendril arms and the maw.
    mass = [("trunk", (0, .22, -.02), (0, .5, -.01), .40, .34, (1, .8, 1)), ("trunk", (0, .45, 0), (0, .66, .02), .33, .27), ("head", (0, .78, .03), (0, .93, -.02), .23, .19), ("head", (0, .79, .12), (0, .79, .22), .15, .13, (1.2, 1, 1)), ("jaw", (0, .5, .12), (0, .52, .26), .14, .11, (1.5, .8, 1))]
    for k in range(3):
        a0 = k * 2.09; pts = [(math.sin(a0 + t * 2.2) * (.34 - .08 * t), .16 + .62 * t, math.cos(a0 + t * 2.2) * (.30 - .06 * t)) for t in np.linspace(0, 1, 9)]; mass += rchain("trunk", pts, .1, .06)
    for k in range(8):
        a = k * .785 + r.normal(0, .15); d = v(math.sin(a), 0, math.cos(a)); L = r.uniform(.8, 1.05); w = unit(v(d[2], 0, -d[0])) * r.normal(0, .12)
        mass += rchain("trunk", [tuple(d * .22 + v(0, .28, 0)), tuple(d * L * .5 + v(0, .30, 0) + w * .5), tuple(d * L * .78 + v(0, .13, 0) + w), tuple(d * L + v(0, .04, 0) + w * 1.3)], .15, .035)
    for s, x in (("R", -1), ("L", 1)):
        mass += [("arm" + s, (x * .2, .62, .05), (x * .5, .5, .28), .09, .068), ("fore" + s, (x * .5, .5, .28), (x * .78, .3, .55), .068, .045), ("hand" + s, (x * .78, .3, .55), (x * .88, .2, .74), .045, .026), ("arm" + s, (x * .33, .55, .15), (x * .35, .55, .16), .085, .085)]
    mouth = (v(0, .665, .18), v(0, .665, .44), .14, .17, (1.5, .85, 1))
    f = Field(mass, .05, [mouth], .014, 8, 6)
    flesh(m, g, f, .034, "bark", BARKC, 2.0, .045, lambda P, N: np.where(N[:, 1:2] > .55, np.array([[.72, 1.28, .56]]), 1.0) * (.6 + .45 * np.clip(P[:, 1:2] / .6, 0, 1)))
    m.ball(.085, (0, .665, .11), "glow", (.55, 1.3, .65), 2, squash=(1.5, 1, .8), bone=g["head"], solid=False); m.ball(.04, (0, .66, .2), "glow", (1.1, 1.6, .9), 1, squash=(1.5, 1, .6), bone=g["head"], solid=False)
    for k, a in enumerate(list(np.linspace(.4, 2.74, 8)) + list(np.linspace(-2.74, -.4, 7))):
        up = a > 0; pt = f.snap([v(math.sin(a + 1.5708) * .23, .665 + math.sin(a) * .13, .33)])[0]; d = unit(v(0, .665, .2) - pt + v(0, 0, .03)); L = r.uniform(.06, .1); nn = f.grad(pt[None])[0]
        m.tube([pt - nn * .012, pt + d * L * .5, pt + d * L], [.02, .014, .002], 5, "finebark", (1.3, 1.15, .9), bone=g["head" if up else "jaw"])
    for s, x in (("R", -1), ("L", 1)):
        for j in range(4):
            ang = (j - 1.5) * .55; d = unit(v(x * .25 * math.sin(ang), -.15, 1)); side = unit(v(math.cos(ang), 0, -x * math.sin(ang) * .3)); p0 = v(x * .88, .2, .74)
            m.tube([p0 + side * .02 * (j - 1.5) + d * u * .26 + v(0, -.12 * u * u + .03 * math.sin(j + u * 3), 0) + side * .05 * u * u * (j - 1.5) for u in np.linspace(0, 1, 6)], np.linspace(.03, .005, 6), 5, "finebark", (.5, .42, .26), 1, .1, j + 7, bone=g["hand" + s], caps=False)
    # Earth clods, moss and ivy.
    P = f.snap(np.array([v(r.normal(0, .35), r.uniform(.12, .55), r.normal(0, .35)) for _ in range(16)]))
    for i in range(16): m.ball(r.uniform(.035, .07), P[i] + f.grad(P[i][None])[0] * .01, "rock", np.array((.5, .38, .28)) * r.uniform(.8, 1.1), 1, wob=.015, seed=i, bone=g["trunk"])
    for q in (v(-.18, .72, -.15), v(.2, .88, -.05)): p = f.snap([q])[0]; m.ball(.1, p + f.grad(p[None])[0] * .015, "moss", (.7, .95, .5), 2, wob=.02, seed=4, squash=(1.2, .6, 1.2), bone=g["trunk"])
    spray(m, (0, .95, -.02), .26, 9, .13, ("leaf_ivy", "leaf_oval"), GREENS + [nature.AMBER], g["head"], r, lo=.0); spray(m, (0, .45, -.2), .4, 8, .14, ("leaf_ivy", "grass_fern"), GREENS, g["trunk"], r, lo=-.1)
    m.lathe([(.98, 0), (.92, .04), (.72, .10), (.46, .15), (.001, .17)], 20, "rock", mound, lump=lambda a, i: 1 + .08 * np.sin(3 * a) + .05 * np.sin(7 * a + 1), bone=0)
    for k in range(5): a = 1.2 + k * 1.25; d = v(math.sin(a), 0, math.cos(a)); m.tube([d * .55 + v(0, .1, 0), d * .7 + v(0, .22, 0), d * .88 + v(0, .14, 0)], [.05, .04, .008], 6, "bark", BARKC, 1, .1, k, bone=0)
    # Poses.
    rest = {}; hidden = {"trunk": ((0, 0, 0), (0, -.9, 0))}
    g.clip("idle", 2.2, seq((0, rest), (.5, {"head": (-4, 10, 3), "armL": (0, 0, 6), "armR": (0, 0, -6), "jaw": (6, 0, 0), "trunk": ((0, 0, 0), (0, .02, 0), 1.03)}), (1, rest)), True)
    ca = {"armR": (-50, 0, -10), "foreR": (-40, 0, 0), "armL": (20, 0, 10), "foreL": (-10, 0, 0), "trunk": ((0, 0, 6), (0, -.02, 0)), "jaw": (10, 0, 0)}; cb_ = {"armL": (-50, 0, 10), "foreL": (-40, 0, 0), "armR": (20, 0, -10), "foreR": (-10, 0, 0), "trunk": ((0, 0, -6), (0, -.02, 0)), "jaw": (10, 0, 0)}
    g.clip("move", .8, seq((0, ca), (.5, cb_), (1, ca)), True)
    g.clip("hidden", 1, seq((0, hidden), (1, hidden)), True); g.clip("rise", 1, seq((0, hidden), (1, rest)))
    strike(g, 0, {"trunk": ((0, 0, 0), (0, -.55, 0)), "armR": (-30, 0, 0), "armL": (-30, 0, 0), "jaw": (-4, 0, 0)}, {"trunk": ((0, 0, 0), (0, .15, 0)), "armR": (-150, 0, -20), "armL": (-150, 0, 20), "head": (-20, 0, 0), "jaw": (34, 0, 0)},
           {"trunk": ((0, 0, 0), (0, .05, 0)), "armR": (-60, 0, -10), "armL": (-60, 0, 10), "jaw": (10, 0, 0)})
    strike(g, 1, {"armR": (20, 0, -30), "foreR": (-10, 0, 0), "armL": (20, 0, 30), "foreL": (-10, 0, 0), "head": (-10, 0, 0)}, {"armR": (-80, 0, -20), "foreR": (-50, 0, 0), "armL": (-80, 0, 20), "foreL": (-50, 0, 0), "trunk": ((-6, 0, 0), (0, -.05, 0)), "jaw": (26, 0, 0), "head": (8, 0, 0)},
           {"armR": (-40, 0, -20), "foreR": (-30, 0, 0), "armL": (-40, 0, 20), "foreL": (-30, 0, 0)})
    g.clip("stagger", 1, seq((0, rest), (.25, {"trunk": ((0, 0, 8), (0, 0, 0)), "head": (0, 0, -14), "jaw": (20, 0, 0)}), (1, rest)))
    g.clip("death", 1, seq((0, rest), (.3, {"trunk": ((30, 0, 0), (0, -.1, 0)), "jaw": (30, 0, 0)}), (1, {"trunk": ((70, 0, 0), (0, -.25, 0)), "armR": (-60, 0, -30), "armL": (-60, 0, 30), "jaw": (36, 0, 0)})))
    m.bake_ao(.8, 14, .9)
    return m, g


# ---------------------------------------------------------------- bark knight

def bark_knight():
    r = rng(61); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("hips", (0, 1.0, 0), "root"); B("chest", (0, 1.28, 0), "hips"); B("neck", (0, 1.76, 0), "chest"); B("head", (0, 1.86, 0), "neck")
    for s, x in (("R", -1), ("L", 1)):
        B("arm" + s, (x * .42, 1.72, 0), "chest"); B("fore" + s, (x * .5, 1.42, 0), "arm" + s); B("hand" + s, (x * .5, 1.2, .06), "fore" + s); B("thigh" + s, (x * .18, 1.0, 0), "hips"); B("shin" + s, (x * .19, .54, .02), "thigh" + s)
    B("lance", (-.5, 1.2, .065), "handR"); B("shield", (.5, 1.4, .1), "foreL")
    BK, DK, IR = (.74, .52, .36), (.5, .37, .28), np.array(IRON)
    c, h, k = g["chest"], g["hips"], g["head"]
    # Wooden body under the plates.
    core = [("hips", (0, .98, 0), (0, 1.2, 0), .17, .2, (1.05, 1, .85)), ("chest", (0, 1.3, 0), (0, 1.66, 0), .19, .225, (1.12, 1, .84)), ("chest", (-.3, 1.7, 0), (.3, 1.7, 0), .09, .09, (1, 1, .9)), ("neck", (0, 1.66, 0), (0, 1.84, 0), .1, .09), ("head", (0, 1.9, 0), (0, 1.93, .02), .115, .105)]
    side = [("armL", (.42, 1.72, 0), (.5, 1.43, 0), .088, .072), ("foreL", (.5, 1.42, 0), (.5, 1.22, .06), .072, .062), ("handL", (.5, 1.2, .06), (.5, 1.11, .1), .064, .058), ("thighL", (.18, 1.0, 0), (.19, .56, .02), .115, .088), ("shinL", (.19, .55, .02), (.19, .14, 0), .088, .066), ("shinL", (.19, .09, 0), (.19, .06, .15), .07, .055, (1, .7, 1))]
    f = Field(core + mirrored(side), .04, noise=.004, freq=12, seed=9); flesh(m, g, f, .04, "bark", DK, 2.0, .04)
    # Cuirass: an iron breastplate over bark lames, a bark back plate, three bark faulds and a gorget.
    plate(m, c, (0, 1.52, 0), I3, (.32, .35, .255), (-86, 86), (-52, 54), "metal", IR * 1.1, t=.012, rim=.011, seg=(12, 6), ridge=.026, dents=.003, seed=1, notch=lambda u: .12 * (1 - abs(2 * u - 1)) ** .7)
    plate(m, c, (0, 1.52, -.01), euler(0, 180, 0), (.3, .33, .24), (-86, 86), (-52, 52), "bark", BK, t=.014, rim=.012, seg=(10, 5), dents=.004, seed=2)
    for i in range(3): plate(m, h, (0, 1.19 - .075 * i, 0), I3, (.225 + .02 * i, .11, .195 + .016 * i), (0, 360), (-30, 22), "bark", np.array(BK) * (1 - .06 * i), t=.011, rim=.01, seg=(16, 3), flare=.12, seed=10 + i, dents=.003)
    for y, rr in ((1.72, .125), (1.68, .13)): ring(m, g["neck"], (0, y, 0), rr, rr * .95, .02, "metal", IR * 1.05, 18)
    ring(m, h, (0, 1.27, 0), .215, .185, .022, "fineleather", (.44, .3, .2), 22); m.box((.07, .06, .026), (0, 1.27, .192), mat="brass", tint=(1.2, .86, .4), bevel=.008, bone=h)
    # Pauldrons of bark lames capped in iron, couters, vambraces, gauntlets.
    for s, x in (("R", -1), ("L", 1)):
        A, F_, H = g["arm" + s], g["fore" + s], g["hand" + s]
        for i in range(3): plate(m, A, (x * (.43 + .03 * i), 1.76 - .06 * i, 0), euler(0, 0, -x * (20 + 9 * i)), (.17 - .01 * i, .12, .18 - .012 * i), (x * 90 - 112, x * 90 + 112), (-14, 62 if i == 0 else 28), "metal" if i == 0 else "bark", IR * 1.05 if i == 0 else np.array(BK) * (1.0 - .07 * i), t=.01, rim=.01, seg=(10, 4), flare=.1, rivets=5 if i == 0 else 0, seed=20 + i, dents=.003)
        plate(m, F_, (x * .5, 1.43, -.01), I3, (.095, .095, .095), (0, 360), (-48, 52), "metal", IR, t=.008, rim=.008, seg=(10, 4), ridge=.012, seed=30)
        plate(m, F_, (x * .5, 1.3, .03), euler(-3, 0, x * 2), (.088, .17, .09), (0, 360), (-42, 46), "metal", IR * .95, t=.008, rim=.008, seg=(10, 4), ridge=.012, seed=31)
        m.ball(.062, (x * .5, 1.17, .06), "fineleather", (.34, .24, .2), 2, squash=(1, 1, 1.1), bone=H)
        for j in range(5): m.ball(.026 - .003 * (j % 2), (x * .5 + x * .05 * math.cos(j * 1.3), 1.45 + .015 * j % 2, .09 * math.sin(j * 1.3 + .4)), "moss", (.7, .95, .5), 1, bone=A, solid=False)
    # Legs: bark cuisses, iron knee cops, bark greaves, leather boots with iron toes.
    for s, x in (("R", -1), ("L", 1)):
        T, N = g["thigh" + s], g["shin" + s]
        plate(m, T, (x * .185, .8, .01), euler(0, 0, x * 2), (.135, .24, .14), (0, 360), (-52, 48), "bark", BK, t=.011, rim=.01, seg=(12, 5), flare=.08, seed=40, dents=.003)
        plate(m, N, (x * .19, .56, .05), I3, (.105, .1, .11), (-80, 80), (-50, 50), "metal", IR * 1.05, t=.01, rim=.01, seg=(10, 4), ridge=.016, seed=41)
        plate(m, N, (x * .19, .33, .01), I3, (.098, .23, .104), (0, 360), (-58, 50), "bark", np.array(BK) * .95, t=.01, rim=.01, seg=(12, 5), ridge=.012, flare=.1, seed=42, dents=.003)
        m.tube([(x * .19, .12, -.02), (x * .19, .07, .04), (x * .19, .05, .12), (x * .19, .05, .2)], [.062, .064, .058, .03], 9, "fineleather", (.38, .26, .2), bone=N); m.ball(.045, (x * .19, .055, .2), "metal", IR, 1, squash=(1, .7, 1.2), bone=N)
    # Helm: iron great helm with a visor slit, a bark comb crest, horns and leaves.
    m.lathe([(.135, 1.80), (.14, 1.84), (.133, 1.9), (.12, 1.96), (.092, 2.03), (.05, 2.075), (.001, 2.095)], 20, "metal", IR, lump=lambda a, i: 1 + .04 * np.maximum(0, np.cos(a * 4)) ** 8 * (i < 4), bone=k)
    plate(m, k, (0, 1.9, .0), I3, (.147, .2, .152), (-72, 72), (-48, -6), "metal", IR * 1.05, t=.009, rim=.009, seg=(10, 4), ridge=.03, seed=50)
    plate(m, k, (0, 1.9, .0), I3, (.147, .16, .15), (-76, 76), (6, 34), "metal", IR * 1.05, t=.009, rim=.009, seg=(10, 3), ridge=.02, seed=51)
    m.box((.19, .028, .05), (0, 1.915, .12), mat="finebark", tint=(.2, .16, .14), bevel=.004, bone=k); m.beam((-.085, 1.915, .143), (.085, 1.915, .143), .02, .014, "glow", (1.35, .95, .3), bevel=0, bone=k, solid=False)
    m.tube([(0, 2.06, .1), (0, 2.12, .02), (0, 2.13, -.06), (0, 2.07, -.13)], [.03, .04, .04, .026], 8, "bark", BK, 0, .1, 2, bone=k)
    for s in (-1, 1):
        m.tube([(s * .11, 2.0, 0), (s * .21, 2.08, -.02), (s * .3, 2.2, -.03), (s * .29, 2.3, -.01)], [.045, .04, .028, .006], 7, "finebark", (1.2, .95, .7), 1, .12, 2 + int(s), bone=k)
        m.tube([(s * .1, 1.84, -.02), (s * .16, 1.8, -.1), (s * .17, 1.62, -.14)], [.03, .04, .05], 6, "bark", BK * np.array([.9, .9, .9]), bone=k, caps=False)
    spray(m, (0, 2.1, -.03), .12, 6, .1, ("leaf_maple",), AUTUMN, k, r, lo=.1)
    # Moss mantle over the shoulders and back: moss clumps, leaf cards and hanging moss cloth.
    for s in (-1, 1):
        for q, rr, sub in (((s * .46, 1.86, -.01), .1, 2), ((s * .34, 1.84, -.1), .08, 1), ((s * .5, 1.8, .09), .07, 1)): m.ball(rr, q, "moss", (.7, .95, .5), sub, wob=.02, seed=int(abs(q[0]) * 50), squash=(1.2, .7, 1.1), bone=c)
        spray(m, (s * .44, 1.84, 0), .17, 9, .1, ("leaf_oval", "leaf_ivy", "leaf_maple"), GREENS + [nature.GOLD], c, r, lo=.05)
        cloth_strip(m, [(s * .33, 1.8, -.13), (s * .36, 1.55, -.24), (s * .32, 1.3, -.27), (s * .3, 1.05, -.25), (s * .28, .88, -.22)], .2, .26, (.42, .58, .3), [c, c, h, h, h], r, (1, 0, 0), "moss", folds=.03)
    m.ball(.11, (0, 1.86, -.2), "moss", (.7, .95, .5), 2, wob=.02, seed=7, squash=(1.5, .7, .8), bone=c)
    # Lance: ash shaft through the right fist, an iron vamplate, a long blade and a pennant.
    lb = g["lance"]; qx = v(-.5, 1.2, .065); m.tube([qx + v(0, y, .004 * math.sin(y * 9)) for y in np.linspace(-.55, 1.55, 14)], .027, 8, "finebark", (.84, .6, .42), 1, .05, 3, bone=lb)
    m.lathe([(.075, .0), (.07, .03), (.03, .14), (.028, .17)], 14, "metal", IR, at=qx + v(0, .3, 0), bone=lb); m.lathe([(.034, 1.48), (.05, 1.54), (.028, 1.6)], 10, "metal", IR, at=qx, bone=lb)
    m.box((.075, .55, .03), qx + v(0, 1.88, 0), mat="metal", tint=(1.2, 1.2, 1.3), bevel=.006, taper=.1, bone=lb); m.beam(qx + v(0, 1.6, 0), qx + v(0, 2.12, 0), .014, .045, "metal", IR * 1.3, bevel=.004, bone=lb)
    for j in range(3): m.tube([qx + v(0, -.2 + .15 * j, 0), qx + v(0, -.17 + .15 * j, 0)], .032, 7, "fineleather", (.4, .28, .2), bone=lb, caps=True)
    cloth_strip(m, [qx + v(.02, 1.52, 0), qx + v(.0, 1.4, -.1), qx + v(-.02, 1.32, -.2), qx + v(0, 1.22, -.32)], .06, .12, (.9, .3, .2), [lb], r, (1, 0, 0))
    grip(m, lb, v(-.5, 1.2, .065), .05)
    # Tall kite shield of bark, rimmed and banded in iron, with a boss, on the left forearm.
    sa = v(.66, 1.33, .2); sR = euler(0, -12, 0); srad = (.34, .72, .26)
    mid = plate(m, g["shield"], sa, sR, srad, (-62, 62), (-62, 56), "bark", np.array(BK) * .95, t=.03, rim=.014, seg=(12, 8), ridge=.03, dents=.004, seed=60, power=2.4, notch=lambda u: .34 * abs(2 * u - 1) ** 1.3)
    nm = outn(mid, sa, sR, srad); per = np.vstack([mid[0], mid[1:, -1], mid[-1, ::-1][1:], mid[::-1, 0][1:]]); pn = np.vstack([nm[0], nm[1:, -1], nm[-1, ::-1][1:], nm[::-1, 0][1:]]); m.tube(per + pn * .018, .016, 6, "metal", IR, bone=g["shield"], caps=False)
    for j in (2, 6): m.tube(mid[j] + nm[j] * .018, .014, 6, "metal", IR * .95, bone=g["shield"], caps=False)
    m.tube(mid[:, 6] + nm[:, 6] * .018, .014, 6, "metal", IR * .95, bone=g["shield"], caps=False)
    bn = nm[4, 6]; m.lathe([(.1, 0), (.09, .025), (.05, .07), (.001, .085)], 16, "metal", IR * 1.1, at=mid[4, 6] + bn * .02, rot=frame(bn), bone=g["shield"])
    for j, i in ((2, 3), (2, 9), (6, 3), (6, 9)): m.ball(.014, mid[j, i] + nm[j, i] * .03, "brass", (1.1, .8, .4), 1, bone=g["shield"])
    spray(m, mid[8, 6], .11, 6, .09, ("leaf_ivy", "leaf_oval"), GREENS, g["shield"], r, lo=.0)
    m.bake_ao(.9, 16, .9)
    # Poses: the lance and the shield counter-rotate so they stay level while the arms move.
    ready = {"armR": (-14, 0, -8), "foreR": (-50, 0, 0), "lance": (78, 0, 0), "armL": (-18, 0, 8), "foreL": (-52, 0, 0), "shield": (70, 0, 0)}
    g.clip("idle", 2.4, seq((0, ready), (.5, mix(ready, {"chest": (2, 0, 0), "head": (2, 5, 0), "hips": ((0, 0, 0), (0, -.01, 0))})), (1, ready)), True)
    biped_gait(g, 20, 22, .7, ready, ("armR", "armL"))
    strike(g, 0, {"chest": (-12, -16, 0), "hips": ((0, -14, 0), (0, -.04, -.08)), "armR": (-70, 0, -20), "foreR": (-30, 0, 0), "lance": (105, 0, 0), "thighL": (-26, 0, 4), "shinL": (24, 0, 0), "thighR": (16, 0, -4)},
           {"chest": (22, 8, 0), "hips": ((10, 8, 0), (0, -.1, .18)), "armR": (-50, 0, -14), "foreR": (-60, 0, 0), "lance": (192, 0, 0), "thighL": (-50, 0, 4), "shinL": (30, 0, 0), "thighR": (28, 0, -4), "head": (-10, 0, 0)},
           {"chest": (8, 0, 0), "armR": (-30, 0, -10), "foreR": (-60, 0, 0), "lance": (120, 0, 0)}, ready)
    strike(g, 1, {"armL": (-70, 0, 12), "foreL": (-100, 0, 0), "shield": (170, 0, 0), "chest": (-8, 0, 0)}, {"armL": (-95, 0, 25), "foreL": (-100, 0, 0), "shield": (195, 0, 0), "chest": (-14, 0, 0), "head": (-10, 0, 0), "armR": (-30, 0, -20)},
           {"armL": (-40, 0, 12), "foreL": (-70, 0, 0), "shield": (110, 0, 0)}, ready)
    strike(g, 2, {"hips": ((0, 0, 0), (0, -.1, 0)), "thighR": (-12, 0, -14), "thighL": (-12, 0, 14), "shinR": (24, 0, 0), "shinL": (24, 0, 0), "armR": (-30, 0, -10), "foreR": (-45, 0, 0), "lance": (75, 0, 0), "armL": (-45, 0, 14), "foreL": (-62, 0, 0), "shield": (107, 0, 0)},
           {"hips": ((0, 0, 0), (0, -.16, 0)), "thighR": (-16, 0, -18), "thighL": (-16, 0, 18), "shinR": (32, 0, 0), "shinL": (32, 0, 0), "armR": (-30, 0, -10), "foreR": (-45, 0, 0), "lance": (75, 0, 0), "armL": (-55, 0, 16), "foreL": (-62, 0, 0), "shield": (117, 0, 0), "chest": (4, 0, 0)},
           {"hips": ((0, 0, 0), (0, -.06, 0)), "thighR": (-6, 0, -8), "thighL": (-6, 0, 8), "shinR": (12, 0, 0), "shinL": (12, 0, 0)}, ready)
    basics(g, {"chest": (-14, 0, 6), "head": (-10, 12, 0), "armL": (-40, 0, 30)}, ({"chest": (-20, 0, 0), "hips": ((-12, 0, 0), (0, -.1, 0)), "head": (-20, 0, 0)},
           {"root": ((-86, 0, 6), (0, .2, 0)), "chest": (6, 0, 0), "head": (10, 0, 12), "armR": (-80, 0, -50), "armL": (-60, 0, 60), "thighL": (-10, 0, 8), "shinL": (30, 0, 0)}), rest=ready)
    return m, g


# ---------------------------------------------------------------- forest spirit (flyer)

def spline(P, n=4):
    """Catmull-Rom curve through the points, n samples per span."""
    P = np.asarray(P, float); k = len(P); out = []
    for i in range(k - 1):
        p0, p1, p2, p3 = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, k - 1)]
        for u in np.linspace(0, 1, n, endpoint=False): out.append(.5 * (2 * p1 + (p2 - p0) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u + (3 * p1 - p0 - 3 * p2 + p3) * u ** 3))
    out.append(P[-1]); return np.array(out)


def twig_hand(m, bone, w, d, tint, L=.1, rr=.008, claw=False, mat="finebark"):
    """A hand of four fingers and a thumb at wrist `w` pointing along `d`; fingers curl toward the palm."""
    d = unit(d); X = frame(d); side, palm = X[:, 0], X[:, 2]
    for j in range(5):
        thumb = j == 4; a = (j - 1.5) * .3 if not thumb else -1.1; ln = L * (1.0 - .12 * abs(j - 1.5)) * (.7 if thumb else 1.0) * (1.3 if claw else 1.0); e = unit(d + side * a)
        pts = [w + side * (j - 1.5) * .016 + e * ln * u - palm * ln * .55 * u * u * (1.5 if claw else 1.0) for u in np.linspace(0, 1, 5)]
        m.tube(pts, [rr * 1.1, rr, rr * .8, rr * .5, rr * .1], 5, mat, tint, 0, .12, j + 3, bone=bone, caps=False)


def forest_spirit():
    r = rng(71); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("body", (0, .55, 0), "root"); B("head", (0, 1.1, .05), "body")
    for s, x in (("R", -1), ("L", 1)): B("arm" + s, (x * .15, .98, 0), "body"); B("fore" + s, (x * .42, .78, .08), "arm" + s); B("hand" + s, (x * .66, .52, .2), "fore" + s)
    SILVER, MOSSG, BARKT, AMB, BONE = (.82, 1.05, .86), (.52, .88, .4), (.86, .66, .44), (1.8, 1.1, .3), (1.4, 1.32, 1.1)
    ax = lambda t: v(.1 * math.sin(t * 5.2 + .4), 1.02 - 1.02 * t, -.02 - .07 * t)
    R_ = lambda t: .06 + .16 * math.sin(math.pi * min(1, t * 1.5) * .9) ** .8
    NW = 7; wisps = []
    for i in range(NW): a = i * 2.4 + .3; p = ax(.42 + .05 * (i % 3)) + v(math.sin(a) * .11, 0, math.cos(a) * .09); wisps.append((a, p)); B(f"wisp{i}", p, "body")
    # A drifting S-curve: layered strips of moss, bark and silver-green cloth around a twig spine, front left open on the ribs.
    for i in range(20):
        a = i * 2.4 + r.normal(0, .2); dd = (a + math.pi) % (2 * math.pi) - math.pi
        if abs(dd) < .7: continue
        t0 = r.uniform(0, .18); t1 = r.uniform(.5, .74); k_ = 1 + .35
        pts = [ax(t) + v(math.sin(a) * R_(t) * (1 + .35 * (t - t0)), 0, math.cos(a) * R_(t) * .8 * (1 + .35 * (t - t0))) for t in np.linspace(t0, t1, 6)]; mat, tn = (("moss", MOSSG), ("cloth", SILVER), ("bark", BARKT))[i % 3]
        cloth_strip(m, pts, .12, .015, np.array(tn) * r.uniform(.9, 1.2), [g["body"]], r, (math.cos(a), 0, -math.sin(a)), mat, True, .025)
    for i in range(34):
        a = r.uniform(-math.pi, math.pi)
        if abs(a) < .6: continue
        t = r.uniform(.04, .5); p = ax(t) + v(math.sin(a) * R_(t) * 1.08, 0, math.cos(a) * R_(t) * .86); out = v(math.sin(a), .2, math.cos(a)); m.card(p, v(math.cos(a), 0, -math.sin(a)) * .12, unit(v(0, -1, 0) + out * .5) * r.uniform(.16, .26), "leaf_aspen", np.array(SILVER) * r.uniform(.9, 1.25), .95, normal=unit(out), bone=g["body"])
    m.tube([ax(t) for t in np.linspace(0, .6, 9)], np.linspace(.026, .012, 9), 6, "finebark", (1.2, 1.0, .75), 0, .15, 3, bone=g["body"])
    for j in range(6):
        c = ax(.1 + .055 * j); Rr = .14 - .012 * abs(j - 1.5); m.tube([c + v(math.sin(q) * Rr, .03 * abs(q) - .05, math.cos(q) * Rr * .75) for q in np.linspace(-2.3, 2.3, 10)], .011, 5, "finebark", (1.3, 1.1, .8), 0, .12, j, bone=g["body"], caps=False)
    m.ball(.06, ax(.22) + v(0, 0, .03), "glow", AMB, 2, bone=g["body"], solid=False); m.ball(.1, ax(.22) + v(0, 0, .03), "glow", (1.2, .75, .22), 2, bone=g["body"], solid=False)
    m.tube([(-.2, .97, 0), (-.1, 1.0, -.02), (.1, 1.0, -.02), (.2, .97, 0)], .017, 6, "finebark", (1.1, .9, .65), bone=g["body"])
    for x in (-.19, .19): m.ball(.075, (x, .99, 0), "moss", MOSSG, 2, wob=.02, seed=2, squash=(1.2, .8, 1), bone=g["body"])
    # The lower third breaks into separate tapering wisps, each on its own bone.
    for i, (a, p) in enumerate(wisps):
        L = .5 + .12 * (i % 3); d = v(math.sin(a), 0, math.cos(a)); pts = [p + d * .1 * u + v(0, -L * u, 0) + v(.07 * math.sin(u * 4 + i), 0, .06 * math.cos(u * 3 + i)) * u + d * .14 * u * u for u in np.linspace(0, 1, 6)]; mat, tn = (("moss", MOSSG), ("cloth", SILVER))[i % 2]; ac = (math.cos(a), 0, -math.sin(a))
        cloth_strip(m, pts, .14, .01, np.array(tn) * r.uniform(.9, 1.15), [g[f"wisp{i}"]], r, ac, mat, True, .02); cloth_strip(m, [q + v(.05, -.03, .03) for q in pts[:5]], .08, .008, BARKT, [g[f"wisp{i}"]], r, ac, "bark", True, .02)
        m.card(pts[3], v(*ac) * .12, v(0, -.2, 0), "leaf_aspen", np.array(SILVER) * 1.1, .92, normal=d, bone=g[f"wisp{i}"])
    for k in range(10): a = k * .63; d = v(math.sin(a), 0, math.cos(a)); m.card(d * .22 + v(0, .02 + .05 * (k % 3), 0), v(d[2], 0, -d[0]) * .16, v(0, .28, 0), "rag", (1.0, 1.25, 1.0), .85, normal=d, bone=g["body"])
    # Deer skull: cranium, long muzzle, cheekbone arches and orbits cut deep; wide branching antlers.
    sk = [("head", (0, 1.14, 0), (0, 1.15, .06), .098, .092, (1, 1.08, 1)), ("head", (0, 1.1, .12), (0, 1.03, .26), .052, .038), ("head", (0, 1.03, .26), (0, 1.01, .31), .038, .032), ("head", (0, 1.0, .14), (0, .985, .27), .03, .022)] + mirrored([("head", (.055, 1.16, .1), (.085, 1.15, .12), .034, .03), ("head", (.085, 1.09, .06), (.07, 1.06, .2), .018, .016), ("head", (.04, 1.0, .1), (.03, .98, .24), .02, .016)])
    sf = Field(sk, .018, [((x, 1.14, .2), (x, 1.14, .07), .036, .03) for x in (-.06, .06)] + [((0, 1.0, .335), (0, 1.01, .27), .014, .014)], .002, 18, 3); flesh(m, g, sf, .012, "skin", BONE, 3.0, .03)
    for s in (-1, 1): m.ball(.03, (s * .06, 1.14, .09), "glow", (1.5, 1.4, .5), 1, squash=(1, 1.2, 1), bone=g["head"], solid=False)
    hf = Field([("head", (0, 1.13, -.05), (0, 1.17, -.08), .16, .13), ("body", (0, 1.02, -.04), (0, .92, -.05), .14, .15)], .04, [((0, 1.12, .07), (0, 1.12, .35), .12, .14)], .004, 12, 2)
    flesh(m, g, hf, .03, "moss", MOSSG, 1.4, .04, lambda P, N: np.where(hf.one(P, (None, (0, 1.12, .07), (0, 1.12, .35), .12, .14))[:, None] < .014, .25, 1.0))
    m.ball(.07, (0, 1.12, -.02), "glow", AMB, 2, squash=(1, 1.2, .8), bone=g["head"], solid=False); spray(m, (0, 1.06, -.06), .18, 14, .11, ("leaf_aspen", "leaf_maple"), [SILVER, SILVER, AUTUMN[2]], g["head"], r, lo=-.2)
    for s in (-1, 1):
        bp = [v(s * .05, 1.2, .02), v(s * .14, 1.27, .0), v(s * .27, 1.31, -.02), v(s * .41, 1.30, -.04), v(s * .52, 1.35, -.05)]; m.tube(spline(bp, 3), np.interp(np.linspace(0, 1, 13), np.linspace(0, 1, 5), [.02, .018, .015, .011, .004]), 6, "skin", BONE, 0, .2, 2 + int(s), bone=g["head"])
        for q, ln in ((1, .1), (2, .12), (3, .1)):
            p0 = bp[q]; e = unit(v(s * .35, 1, .25 * (q - 2))); m.tube([p0, p0 + e * ln * .5 + v(s * .01, 0, 0), p0 + e * ln], [.011, .008, .002], 5, "skin", BONE, 0, .15, q, bone=g["head"], caps=False)
    # Long slender arms of two twigs twined together, with twig fingers.
    for s, x in (("R", -1), ("L", 1)):
        P = spline([v(x * .15, .98, 0), v(x * .42, .78, .08), v(x * .66, .52, .2)], 6); T = unit(np.gradient(P, axis=0)); n = len(P)
        for k in (0, 1):
            pts = [P[i] + (frame(T[i])[:, 0] * math.cos(i * .9 + k * math.pi) + frame(T[i])[:, 2] * math.sin(i * .9 + k * math.pi)) * .016 for i in range(n)]; rad = np.linspace(.013, .008, n)
            m.tube(pts[:7], rad[:7], 5, "finebark", (.95, .78, .55), 0, .1, k, bone=g["arm" + s], caps=False); m.tube(pts[6:], rad[6:], 5, "finebark", (.95, .78, .55), 0, .1, k + 4, bone=g["fore" + s], caps=False)
        for q in (3, 6, 9): m.tube([P[q], P[q] + v(x * .02, .03, .04), P[q] + v(x * .04, .07, .05)], [.007, .005, .001], 4, "finebark", (.95, .78, .55), bone=g["fore" + s if q > 5 else "arm" + s], caps=False)
        m.card(P[6], v(.1, 0, 0), v(0, .12, 0), "leaf_maple", AUTUMN[3], .95, normal=v(0, 0, 1), bone=g["fore" + s]); twig_hand(m, g["hand" + s], P[-1], P[-1] - P[-4] + v(0, 0, .05), (.95, .78, .55), .11, .008)
    for k in range(12): a = k * .62 + .3; d = v(math.cos(a), 0, math.sin(a)); m.card(v(0, .3 + .09 * (k % 5), 0) + d * (.4 + .06 * (k % 3)), np.cross(d, v(0, 1, 0)) * .13, v(0, .17, 0), "leaf_maple" if k % 3 else "leaf_aspen", AUTUMN[k % 5] if k % 3 else SILVER, .9, normal=unit(d + v(0, .3, 0)), base=False, bone=g["body"])
    # Poses: each wisp sways on its own bone.
    wsway = lambda ph, a=11: {f"wisp{i}": (a * math.sin(ph + i * .9), 0, a * .8 * math.cos(ph + i * 1.3)) for i in range(NW)}
    rest = {"head": (6, 0, 0)}
    g.clip("idle", 2.8, seq(*[(t, mix(rest, wsway(6.2832 * t), {"body": ((0, 0, 3 * math.sin(6.2832 * t)), (0, .06 * math.sin(6.2832 * t), 0)), "head": (3 + 4 * math.sin(6.2832 * t), 8 * math.sin(6.2832 * t + 1), 2), "armL": (-6 * math.sin(6.2832 * t), 0, 6), "armR": (6 * math.sin(6.2832 * t), 0, -6)})) for t in np.linspace(0, 1, 5)]), True)
    g.clip("move", 1.2, seq(*[(t, mix(wsway(6.2832 * t * 2, 20), {"body": ((10, 6 * math.sin(6.2832 * t), 0), (0, .04 * math.sin(6.2832 * t), 0)), "head": (2, 0, 0), "armR": (-14, 0, -8), "armL": (-14, 0, 8)})) for t in np.linspace(0, 1, 5)]), True)
    strike(g, 0, mix(wsway(1, 14), {"armR": (-60, 0, -10), "foreR": (-70, 0, 0), "body": ((-4, 0, 0), (0, .05, 0)), "head": (-10, 0, 0)}), mix(wsway(2.5, 26), {"armR": (-90, 0, -10), "foreR": (-20, 0, 0), "body": ((10, -12, 0), (0, .05, .1)), "head": (12, 0, 0)}), {"armR": (-40, 0, -6), "foreR": (-30, 0, 0)}, rest)
    strike(g, 1, mix(wsway(1, 16), {"armR": (-20, 0, -30), "armL": (-20, 0, 30), "body": ((0, 0, 0), (0, .12, 0)), "head": (-14, 0, 0)}), mix(wsway(3, 30), {"armR": (-10, 0, -85), "armL": (-10, 0, 85), "foreR": (0, 0, -20), "foreL": (0, 0, 20), "body": ((0, 180, 0), (0, .15, 0))}), {"armR": (0, 0, -30), "armL": (0, 0, 30), "body": ((0, 330, 0), (0, .05, 0))}, rest)
    basics(g, {"head": (-14, 14, 6), "body": ((0, 0, 8), (0, 0, 0))}, (mix(wsway(1, 20), {"body": ((-16, 0, 0), (0, -.1, 0)), "head": (-20, 0, 0)}), {"body": ((-40, 0, 0), (0, -.5, 0)), "head": (-40, 0, 0), "armR": (0, 0, -40)}), rest=rest)
    m.bake_ao(.5, 14, .7)
    return m, g


# ---------------------------------------------------------------- thorn beast

def thorn_beast():
    r = rng(81); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("body", (0, .8, -.05), "root"); B("chest", (0, .84, .32), "body"); B("hip", (0, .84, -.42), "body"); B("neck", (0, .92, .58), "chest"); B("head", (0, .9, .88), "neck"); B("jaw", (0, .76, .98), "head")
    B("spine", (0, 1.0, -.05), "body"); B("tail", (0, .9, -.62), "hip")
    for s, x in (("L", 1), ("R", -1)): B("fu" + s, (x * .28, .74, .5), "chest"); B("fl" + s, (x * .28, .4, .52), "fu" + s); B("bu" + s, (x * .3, .74, -.44), "hip"); B("bl" + s, (x * .31, .4, -.5), "bu" + s)
    HIDEC = np.array((.56, .40, .31)); BONEC = (1.45, 1.36, 1.2)
    # A heavy boar: forequarter hump, barrel, haunches, thick neck, jowls, a long snout and short legs.
    core = [("chest", (0, .88, .42), (0, .86, .22), .34, .33), ("chest", (0, 1.0, .38), (0, 1.0, .18), .22, .2), ("body", (0, .82, .18), (0, .8, -.22), .34, .32), ("body", (0, .64, .05), (0, .62, -.12), .29, .27), ("hip", (0, .84, -.36), (0, .82, -.5), .31, .27),
            ("neck", (0, .9, .55), (0, .9, .76), .27, .24), ("head", (0, .88, .84), (0, .85, .98), .22, .19), ("head", (0, .83, .98), (0, .77, 1.22), .14, .12), ("head", (0, .77, 1.22), (0, .76, 1.28), .105, .11), ("jaw", (0, .72, .98), (0, .70, 1.18), .085, .065, (1.3, .8, 1))]
    side = [("head", (.14, .82, .94), (.15, .74, 1.06), .10, .075), ("head", (.05, .985, .93), (.15, .99, .9), .045, .04), ("head", (.11, 1.04, .78), (.2, 1.13, .74), .05, .016, (1, .5, 1)),
            ("fuL", (.27, .72, .48), (.28, .42, .5), .16, .105), ("flL", (.28, .42, .5), (.28, .12, .53), .095, .07), ("flL", (.28, .08, .55), (.28, .05, .62), .085, .07, (1, .7, 1)),
            ("buL", (.29, .78, -.42), (.3, .42, -.5), .2, .105), ("blL", (.3, .42, -.5), (.285, .13, -.47), .1, .07), ("blL", (.285, .08, -.46), (.285, .05, -.38), .085, .07, (1, .7, 1))]
    cuts = lambda f0: sock(f0, (-.12, .93, .985), .026) + sock(f0, (.12, .93, .985), .026) + sock(f0, (-.04, .78, 1.335), .018) + sock(f0, (.04, .78, 1.335), .018)
    f = carved(core + mirrored(side), .05, cuts, .005, 10, 7)
    paint = lambda P, N: (.82 + .3 * np.clip(-N[:, 1:2], 0, 1)) * np.where(P[:, 1:2] < .13, .5, 1.0) * np.where(P[:, 2:3] > 1.2, np.array([[1.3, .95, .9]]), np.array([[1.0, 1.0, 1.0]]))
    flesh(m, g, f, .036, "cloth", HIDEC, 1.6, .045, paint)
    for s in (-1, 1): eye(m, g, f, "head", (s * .12, .93, .985), .02, (1.4, .6, .2), "ember")
    m.ball(.02, (0, .8, 1.31), "fineleather", (.2, .16, .14), 1, squash=(2, 1, 1), bone=g["head"])
    # Bristles along the back, hairy flanks, then bramble canes with thorns growing out of the spine.
    coat = lambda p: HIDEC * (.75 + .5 * np.clip((p[1] - .6) / .5, 0, 1)) * r.uniform(.8, 1.1)
    fur(m, g, f, [((0, 1.0, z), .22) for z in np.linspace(-.5, .4, 8)] + [((0, .95, .6), .2), ((0, .93, .72), .17)], lambda P: np.tile([0, .55, -1.0], (len(P), 1)), 260, .17, .075, lambda p: np.array((.36, .27, .2)) * r.uniform(.8, 1.2), r, lift=.55)
    fur(m, g, f, [((x, y, z), .16) for x in (-.3, .3) for y, z in ((.8, .3), (.78, -.1), (.8, -.4))], lambda P: np.tile([0, -.5, -1.0], (len(P), 1)), 90, .1, .06, coat, r, lift=.25)
    sp = g["spine"]
    for k in range(11):
        z = -.5 + .1 * k; q = f.snap([(0, 1.3, z)])[0]; n = f.grad(q[None])[0]; d = unit(n + v(0, 0, -.55 - .05 * math.sin(k))); L = .22 + .1 * math.sin(k * 1.7) ** 2; pth = [q - n * .05, q + d * L * .3, q + d * L * .62 + v(0, .03, -.04 * (k % 3 - 1)), q + d * L + v(0, .04, -.07)]
        m.tube(pth, [.034, .028, .019, .004], 6, "finebark", (.72, .5, .36), 0, .12, k, caps=False, bone=sp)
        for t, side_ in ((.35, 1), (.6, -1), (.85, 1)):
            b0 = pth[0] + (pth[-1] - pth[0]) * t + v(0, .0, 0); e = unit(np.cross(d, v(1, 0, 0)) * side_ + d * .4 + v(0, .3, 0)); m.tube([b0, b0 + e * .03, b0 + e * .062], [.011, .007, .001], 4, "finebark", (1.25, 1.1, .8), bone=sp, caps=False)
    for k in range(7):
        s = 1 if k % 2 else -1; z = -.35 + k * .11; q = f.snap([(s * .5, 1.0, z)])[0]; n = f.grad(q[None])[0]; d = unit(n + v(0, .5, -.5)); m.tube([q - n * .04, q + d * .07, q + d * .16], [.028, .018, .002], 5, "finebark", (1.2, 1.05, .78), bone=sp, caps=False)
    leaves(m, g, f, [((0, .98, z), .22) for z in (-.35, -.05, .2)] + [((x, .75, z), .16) for x in (-.33, .33) for z in (-.3, .2)], lambda P: v(0, -.4, -1), 44, .12, AUTUMN, r, ("leaf_maple", "leaf_oval"), .3)
    # Tusks, brow ridges and a stub of tail.
    for s in (-1, 1):
        m.tube([(s * .1, .7, 1.12), (s * .16, .73, 1.25), (s * .18, .85, 1.32), (s * .15, .97, 1.34)], [.042, .036, .022, .004], 7, "skin", BONEC, 0, .05, 2 + int(s), bone=g["jaw"])
        m.tube([(s * .09, .84, 1.28), (s * .12, .88, 1.36), (s * .1, .93, 1.37)], [.022, .016, .003], 6, "skin", BONEC, bone=g["head"], caps=False)
    m.tube([(0, .92, -.58), (0, .95, -.74), (.05, .93, -.85), (.07, .86, -.92)], [.045, .035, .025, .006], 7, "cloth", HIDEC * .9, 0, .05, 1, bone=g["tail"])
    # Poses.
    def legs(a, b, c, d, fold=1.0):
        """Swing angle of left fore, right fore, left hind and right hind; negative is forward."""
        o = {}
        for s, q in (("L", a), ("R", b)): o["fu" + s] = (q, 0, 0); o["fl" + s] = (max(0, -q) * .9 * fold, 0, 0)
        for s, q in (("L", c), ("R", d)): o["bu" + s] = (q, 0, 0); o["bl" + s] = (max(0, -q) * .8 * fold - max(0, q) * .2, 0, 0)
        return o
    low = {"head": (4, 0, 0), "neck": (2, 0, 0)}
    g.clip("idle", 2.2, seq((0, low), (.5, mix(low, {"head": (10, 8, 0), "neck": (-3, 6, 0), "tail": (0, 14, 0), "body": ((1, 0, 0), (0, -.01, 0))})), (1, low)), True)
    ga = mix(legs(-24, 18, 20, -22), {"body": ((2, 0, 0), (0, -.04, 0)), "head": (-4, 0, 0)}); gm = mix(legs(0, 0, 0, 0), {"body": ((0, 0, 0), (0, -.01, 0))}); gb = mix(legs(18, -24, -22, 20), {"body": ((-2, 0, 0), (0, -.04, 0)), "head": (-4, 0, 0)})
    g.clip("move", .7, seq((0, ga), (.25, gm), (.5, gb), (.75, gm), (1, ga)), True)
    strike(g, 0, mix(legs(8, -10, 6, -6), {"head": (-24, 0, 0), "neck": (-10, 0, 0), "jaw": (22, 0, 0), "body": ((-4, 0, 0), (0, 0, -.04))}), mix(legs(-16, -10, 14, 12), {"head": (50, 0, 0), "neck": (22, 0, 0), "jaw": (-4, 0, 0), "body": ((6, 0, 0), (0, -.05, .12))}), {"head": (14, 0, 0), "neck": (6, 0, 0), "jaw": (8, 0, 0)}, low)
    strike(g, 1, mix(legs(-30, -30, 24, 24, 1.4), {"body": ((10, 0, 0), (0, -.14, -.1)), "head": (22, 0, 0), "neck": (14, 0, 0), "jaw": (6, 0, 0)}), mix(legs(-40, 20, 40, -26, 1.2), {"body": ((-6, 0, 0), (0, .04, .5)), "head": (-12, 0, 0), "neck": (-10, 0, 0)}),
           {"body": ((4, 0, 0), (0, -.02, .1)), "head": (8, 0, 0)}, low)
    strike(g, 2, {"spine": ((0, 0, 0), (0, 0, 0), 1.0), "body": ((-14, 0, 0), (0, .04, -.06)), "head": (-14, 0, 0), "fuL": (-30, 0, 0), "fuR": (-30, 0, 0)}, {"spine": ((0, 0, 0), (0, 0, 0), 1.22), "body": ((8, 0, 0), (0, -.04, .08)), "head": (-12, 0, 0), "jaw": (20, 0, 0), "neck": (-10, 0, 0)},
           {"spine": ((0, 0, 0), (0, 0, 0), 1.0), "body": ((2, 0, 0), (0, 0, 0))}, low)
    g.clip("stagger", 1, seq((0, low), (.25, {"body": ((0, 0, -10), (0, 0, 0)), "head": (-14, 0, 0), "jaw": (20, 0, 0), "neck": (-10, 14, 0)}), (1, low)))
    side_ = mix(legs(-30, -10, 26, 40), {"root": ((0, 0, 86), (.7, .3, 0)), "neck": (-20, 0, 14), "jaw": (22, 0, 0), "tail": (20, 0, 0)})
    g.clip("death", 1, seq((0, low), (.3, mix(legs(-20, -20, -10, -10, 1.6), {"body": ((10, 0, 14), (0, -.12, 0)), "head": (-20, 0, 0), "jaw": (30, 0, 0)})), (1, side_))); g.clip("rise", 1, seq((0, side_), (1, low)))
    m.bake_ao(.9, 16, .9)
    return m, g


# ---------------------------------------------------------------- abbey sentinel

def abbey_sentinel():
    r = rng(91); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("hips", (0, 1.05, 0), "root"); B("chest", (0, 1.36, 0), "hips"); B("neck", (0, 1.88, 0), "chest"); B("head", (0, 1.95, 0), "neck")
    for s, x in (("R", -1), ("L", 1)):
        B("arm" + s, (x * .42, 1.8, 0), "chest"); B("fore" + s, (x * .46, 1.48, 0), "arm" + s); B("hand" + s, (x * .47, 1.24, .05), "fore" + s); B("thigh" + s, (x * .2, 1.05, 0), "hips"); B("shin" + s, (x * .21, .57, .02), "thigh" + s)
    B("halberd", (-.47, 1.24, .055), "handR"); B("bell", (-.3, 1.13, .22), "hips")
    STONEC, IR = (1.0, .98, .9), np.array(IRON); c, h, k = g["chest"], g["hips"], g["head"]
    # Limestone statue: block-built limbs, a chiselled face, hairline cracks cut across it.
    core = [("hips", (0, 1.02, 0), (0, 1.25, 0), .2, .22, (1.05, 1, .86)), ("chest", (0, 1.36, 0), (0, 1.74, 0), .21, .26, (1.12, 1, .85)), ("chest", (-.32, 1.78, 0), (.32, 1.78, 0), .1, .1), ("neck", (0, 1.72, 0), (0, 1.9, 0), .11, .1),
            ("head", (0, 1.99, 0), (0, 2.0, .03), .125, .115, (.95, 1.1, 1)), ("head", (0, 1.99, .12), (0, 1.93, .145), .026, .02), ("head", (0, 1.88, .06), (0, 1.87, .11), .075, .06, (1.1, 1, 1))]
    side = [("head", (.02, 2.04, .11), (.1, 2.03, .1), .03, .026), ("head", (.08, 1.96, .1), (.09, 1.95, .11), .03, .025), ("armL", (.42, 1.8, 0), (.46, 1.5, 0), .1, .082), ("foreL", (.46, 1.48, 0), (.47, 1.26, .05), .082, .072), ("handL", (.47, 1.24, .05), (.47, 1.13, .09), .078, .07),
            ("thighL", (.2, 1.05, 0), (.21, .58, .02), .128, .098), ("shinL", (.21, .57, .02), (.21, .16, 0), .098, .078), ("shinL", (.21, .11, -.02), (.21, .065, .2), .09, .065, (1, .7, 1))]
    cuts = lambda f0: (sock(f0, (-.055, 2.0, .13), .025) + sock(f0, (.055, 2.0, .13), .025) + groove(f0, [(-.04, 1.9, .15), (0, 1.895, .155), (.04, 1.9, .15)], .006)
                       + groove(f0, [(.035, 2.1, .1), (.015, 2.065, .118), (.05, 2.03, .127), (.03, 1.995, .124), (.06, 1.965, .12)], .0045) + groove(f0, [(.53, 1.72, .03), (.52, 1.62, .05), (.54, 1.55, .03), (.53, 1.48, .05)], .006)
                       + groove(f0, [(.2, .85, .14), (.22, .75, .13), (.2, .66, .12)], .006) + groove(f0, [(-.55, 1.7, .02), (-.53, 1.62, .04), (-.55, 1.52, .02)], .006))
    f = carved(core + mirrored(side), .04, cuts, .006, 15, 11)
    flesh(m, g, f, .036, "masonry", STONEC, 1.0, .04, lambda P, N: (.82 + .22 * np.clip(N[:, 1:2], -.3, 1)) * np.where(P[:, 1:2] < .3, np.array([[.8, .92, .7]]), np.array([[1.0, 1.0, 1.0]])))
    for s in (-1, 1): eye(m, g, f, "head", (s * .055, 2.0, .13), .019, (1.6, 1.0, .3))
    leaves(m, g, f, [((-.5, 1.6, 0), .12), ((.5, 1.55, 0), .1), ((.2, .9, .1), .15), ((-.2, .8, .1), .15), ((0, 2.1, -.05), .1)], lambda P: v(0, -1, 0), 18, .09, GREENS, r, ("leaf_ivy",), .4)
    for q in (v(-.45, 1.92, .0), v(.42, 1.9, .02), v(.2, .1, .22), v(-.22, .08, .2)): p = f.snap([q])[0]; m.ball(.065, p + f.grad(p[None])[0] * .01, "moss", (.75, .95, .5), 2, wob=.015, seed=int(abs(q[0]) * 40), squash=(1.2, .55, 1.1), bone=g["chest" if q[1] > 1 else "shinR"])
    # Iron: cuirass, pauldron lames, gorget, vambraces, knee cops, a sallet with a plume.
    plate(m, c, (0, 1.57, 0), I3, (.32, .35, .255), (-86, 86), (-52, 54), "metal", IR * 1.05, t=.012, rim=.011, seg=(12, 6), ridge=.028, dents=.004, seed=1, rivets=6, notch=lambda u: .12 * (1 - abs(2 * u - 1)) ** .7)
    plate(m, c, (0, 1.57, -.01), euler(0, 180, 0), (.31, .34, .24), (-86, 86), (-52, 52), "metal", IR * .9, t=.012, rim=.01, seg=(10, 5), dents=.004, seed=2)
    for y, rr in ((1.79, .125), (1.75, .135)): ring(m, g["neck"], (0, y, 0), rr, rr * .95, .02, "metal", IR * 1.05, 18)
    ring(m, h, (0, 1.2, 0), .235, .205, .022, "fineleather", (.44, .3, .2), 22); m.box((.07, .06, .026), (0, 1.2, .212), mat="brass", tint=(1.2, .86, .4), bevel=.008, bone=h)
    for s, x in (("R", -1), ("L", 1)):
        A, F_ = g["arm" + s], g["fore" + s]
        for i in range(3): plate(m, A, (x * (.45 + .03 * i), 1.84 - .06 * i, 0), euler(0, 0, -x * (20 + 9 * i)), (.18 - .012 * i, .125, .19 - .012 * i), (x * 90 - 112, x * 90 + 112), (-14, 62 if i == 0 else 28), "metal", IR * (1.05 - .06 * i), t=.01, rim=.01, seg=(10, 4), flare=.1, rivets=5 if i == 0 else 0, seed=20 + i, dents=.003)
        plate(m, F_, (x * .465, 1.36, .02), euler(-3, 0, x * 2), (.1, .17, .1), (0, 360), (-42, 46), "metal", IR * .95, t=.009, rim=.009, seg=(10, 4), ridge=.012, seed=31)
        T, N = g["thigh" + s], g["shin" + s]; plate(m, N, (x * .21, .6, .06), I3, (.115, .105, .12), (-80, 80), (-50, 50), "metal", IR * 1.05, t=.01, rim=.01, seg=(10, 4), ridge=.016, seed=41)
    plate(m, k, (0, 2.0, 0), I3, (.148, .27, .155), (0, 360), (6, 88), "metal", IR * 1.08, t=.01, rim=.01, seg=(20, 5), flare=.1, ridge=.012, seed=50)
    plate(m, k, (0, 2.0, -.01), euler(0, 180, 0), (.15, .25, .15), (-70, 70), (-62, 4), "metal", IR * .95, t=.009, rim=.009, seg=(10, 4), flare=.14, seed=51)
    m.tube([(0, 2.27, .05), (0, 2.32, -.02), (0, 2.31, -.1)], [.016, .02, .016], 6, "metal", IR * 1.1, bone=k, caps=False)
    cloth_strip(m, [(0, 2.3, -.06), (0, 2.34, -.15), (0, 2.22, -.24), (0, 2.02, -.3), (0, 1.84, -.32)], .06, .12, (.74, .22, .18), [k] * 5, r, (1, 0, 0))
    # Tabard front and back, a brass bell sigil, and the bell on its chain from the right hip.
    for z, y0, w in ((.29, 1.78, .38), (-.27, 1.78, .38)):
        sg = 1 if z > 0 else -1; cloth_strip(m, [(0, y0, z), (0, y0 - .2, z + .02 * sg), (0, y0 - .52, z + .045 * sg), (0, y0 - .86, z + .06 * sg), (0, y0 - 1.08, z + .07 * sg)], w, w + .06, (.72, .2, .17), [c, c, h, h, h], r, (1, 0, 0), folds=.03)
        cloth_strip(m, [(0, y0 - .2, z + .02 * sg), (0, y0 - .52, z + .045 * sg), (0, y0 - .86, z + .06 * sg)], .1, .12, (1.35, 1.2, .85), [c, h, h], r, (1, 0, 0), ragged=False, folds=.01)
    m.lathe([(.04, -.03), (.037, -.02), (.026, .01), (.016, .03), (.001, .04)], 10, "brass", (1.2, .86, .4), at=(0, 1.55, .305), rot=euler(90, 0, 0), bone=c)
    chain(m, (-.3, 1.13, .22), (-.3, .9, .22), .02, 5, .016, g["bell"]); m.lathe([(.09, -.075), (.082, -.05), (.062, -.01), (.042, .03), (.03, .06), (.001, .075)], 14, "brass", (1.2, .86, .4), at=(-.3, .83, .22), bone=g["bell"]); m.ball(.022, (-.3, .745, .22), "metal", IR * .8, 1, bone=g["bell"])
    # Halberd of ash with an iron spike, axe blade and hook, banded where the hand holds it.
    hb = g["halberd"]; q = v(-.47, 1.24, .055); m.tube([q + v(0, y, .003 * math.sin(y * 7)) for y in np.linspace(-1.05, 1.5, 14)], .024, 8, "finebark", (.82, .58, .4), 1, .06, 2, bone=hb)
    m.lathe([(.028, 1.46), (.034, 1.5), (.022, 1.56), (.014, 1.74), (.001, 1.86)], 10, "metal", IR, at=q, bone=hb); m.box((.03, .36, .27), q + v(0, 1.25, .15), mat="metal", tint=IR * 1.25, bevel=.006, taper=.3, bone=hb)
    m.tube([q + v(0, 1.06, .02), q + v(0, 1.1, .18), q + v(0, 1.2, .3), q + v(0, 1.35, .36)], [.02, .017, .012, .004], 6, "metal", IR * 1.35, bone=hb, caps=False); m.tube([q + v(0, 1.18, -.01), q + v(0, 1.2, -.12), q + v(0, 1.3, -.2)], [.018, .014, .003], 6, "metal", IR, bone=hb, caps=False)
    for y in (-.2, -.05, .1, 1.0, 1.2): m.tube([q + v(0, y, 0), q + v(0, y + .035, 0)], .032, 8, "fineleather" if y < 1 else "metal", (.4, .28, .2) if y < 1 else IR, bone=hb)
    m.lathe([(.002, -1.12), (.02, -1.07), (.028, -1.03)], 8, "metal", IR, at=q, bone=hb); grip(m, hb, q, .045)
    m.bake_ao(.9, 16, .9)
    # Poses: the halberd keeps its attitude while the arm moves, so its bone counter-rotates.
    ready = {"armR": (-30, 0, -10), "foreR": (-30, 0, 0), "halberd": (60, 0, 0), "armL": (-12, 0, 6), "foreL": (-24, 0, 0), "head": (-2, 0, 0)}
    g.clip("idle", 2.6, seq((0, ready), (.5, mix(ready, {"chest": (1.5, 2, 0), "head": (-3, 4, 0), "bell": (0, 0, 5), "hips": ((0, 0, 0), (0, -.008, 0))})), (1, ready)), True)
    biped_gait(g, 16, 18, .85, mix(ready, {"bell": (0, 0, 0)}), ("armR", "armL"))
    swing = {"armR": (-70, 0, -10), "foreR": (-60, 0, 0), "halberd": (220, 0, 0), "armL": (-40, 0, 16), "foreL": (-50, 0, 0)}
    strike(g, 0, mix(swing, {"chest": (0, -55, 0), "hips": ((0, -20, 0), (0, -.02, 0)), "head": (0, 20, 0), "bell": (0, 0, 14), "thighL": (-14, 0, 0), "thighR": (10, 0, 0)}), mix(swing, {"chest": (0, 58, 0), "hips": ((0, 22, 0), (0, -.04, .06)), "head": (0, -18, 0), "bell": (0, 0, -22), "thighL": (-24, 0, 0), "thighR": (16, 0, 0)}),
           {"chest": (0, 24, 0), "armR": (-50, 0, -10), "foreR": (-45, 0, 0), "halberd": (130, 0, 0)}, ready)
    strike(g, 1, {"armR": (-160, 0, -6), "foreR": (-20, 0, 0), "halberd": (180, 0, 0), "armL": (-120, 0, 10), "foreL": (-30, 0, 0), "chest": (-12, 0, 0), "bell": (0, 0, 20)},
           {"armR": (-30, 0, -8), "foreR": (-20, 0, 0), "halberd": (50, 0, 0), "armL": (-30, 0, 8), "foreL": (-20, 0, 0), "chest": (18, 0, 0), "hips": ((6, 0, 0), (0, -.1, .06)), "bell": (0, 0, -30), "thighL": (-12, 0, 0), "thighR": (-12, 0, 0)},
           {"armR": (-30, 0, -10), "foreR": (-25, 0, 0), "halberd": (55, 0, 0), "chest": (6, 0, 0), "bell": (0, 0, 12)}, ready)
    gd = {"armR": (-60, 0, -14), "foreR": (-70, 0, 0), "halberd": (220, 0, 0), "armL": (-60, 0, 14), "foreL": (-70, 0, 0), "chest": (-4, 0, 0), "thighL": (-10, 0, 6), "thighR": (-10, 0, -6), "shinL": (14, 0, 0), "shinR": (14, 0, 0)}
    strike(g, 2, mix(gd, {"hips": ((0, 0, 0), (0, -.06, 0))}), mix(gd, {"armR": (-70, 0, -10), "armL": (-70, 0, 10), "hips": ((0, 0, 0), (0, -.14, 0)), "thighL": (-16, 0, 8), "thighR": (-16, 0, -8), "shinL": (28, 0, 0), "shinR": (28, 0, 0)}), {"hips": ((0, 0, 0), (0, -.05, 0))}, ready)
    basics(g, {"chest": (-10, 0, 0), "head": (-10, 0, 0), "armR": (-60, 0, -30), "bell": (0, 0, 20)}, ({"chest": (-18, 0, 0), "hips": ((-10, 0, 0), (0, -.1, 0)), "head": (-20, 0, 0)},
           {"root": ((-86, 0, 4), (0, .22, 0)), "chest": (4, 0, 0), "head": (8, 0, 10), "armR": (-80, 0, -40), "armL": (-60, 0, 50), "halberd": (10, 0, 0), "bell": (0, 0, 30)}), rest=ready)
    return m, g


# ---------------------------------------------------------------- seasonal apparition (flyer)

def seasonal_apparition():
    r = rng(131); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); B("body", (0, 1.1, 0), "root"); B("head", (0, 1.62, 0), "body"); B("crown", (0, 1.74, 0), "head"); B("tail", (0, .9, -.2), "body")
    for s, x in (("R", -1), ("L", 1)): B("arm" + s, (x * .24, 1.45, 0), "body"); B("fore" + s, (x * .4, 1.2, .1), "arm" + s); B("hand" + s, (x * .5, .95, .22), "fore" + s); B("wing" + s + "1", (x * .22, 1.47, -.14), "body"); B("wing" + s + "2", (x * .8, 1.3, -.3), "wing" + s + "1")
    FROSTC = (1.35, 1.4, 1.5); PORC, ICEB, FIRE = (1.5, 1.48, 1.4), (.65, .95, 1.5), (1.6, .62, .28)
    # Gaunt body: a thin ribbed torso and long arms, warm on the autumn side and pale blue on the frost side.
    core = [("body", (0, 1.0, 0), (0, 1.42, -.01), .085, .1, (1, 1, .7)), ("head", (0, 1.45, 0), (0, 1.57, .03), .04, .035), ("body", (-.2, 1.45, 0), (.2, 1.45, 0), .03, .03)]
    side = [("armL", (.22, 1.47, 0), (.4, 1.2, .1), .032, .027), ("foreL", (.4, 1.2, .1), (.5, .96, .22), .027, .022), ("handL", (.5, .96, .22), (.52, .9, .27), .03, .024)]
    f = Field(core + mirrored(side), .02, noise=.002, freq=20, seed=1); flesh(m, g, f, .02, "skin", (1, 1, 1), 2.0, .03, lambda P, N: np.where(P[:, 0:1] > 0, np.array([[1.3, .8, .55]]), np.array([[.8, 1.0, 1.35]])))
    for j in range(5): y = 1.36 - .075 * j; m.tube([v(math.sin(q) * (.1 - .006 * j), y - .03 * abs(q), math.cos(q) * .075) for q in np.linspace(-1.9, 1.9, 9)], .008, 5, "skin", (1.2, 1.15, 1.05), bone=g["body"], caps=False)
    # The cloak: two halves of one huge billowing robe, deep folds, blown to the creature's right and trailing back.
    cl = [("body", (0, 1.55, -.02), .17, .15), ("body", (0, 1.42, -.05), .30, .24), ("body", (0, 1.15, -.12), .46, .38), ("tail", (-.12, .8, -.25), .62, .55), ("tail", (-.28, .42, -.4), .78, .7), ("tail", (-.5, .1, -.55), .9, .82), ("tail", (-.7, 0, -.7), .85, .8)]
    Pl = robe(m, g, cl, "cloth", FIRE, 7, .11, 30, .14, open_=(-82.5, 97.5), seed=3, scale=1.3); Pr = robe(m, g, cl, "cloth", ICEB, 7, .11, 30, .14, open_=(82.5, 97.5), seed=5, scale=1.3)
    for P_, side_ in ((Pl, 1), (Pr, -1)):
        rows, cols = P_.shape[0], P_.shape[1]
        for k in range(7):
            c0 = int(cols * (.12 + .13 * k)); p = P_[-1, min(c0, cols - 1)]; e = v(-.3, -.14, -.22); pth = [p, p + e * .4 + v(0, -.05, 0), p + e * 1.0 + v(-.05, -.12, -.04), p + e * 1.8 + v(-.1, -.1, -.1)]
            cloth_strip(m, pth, .18, .01, np.array(FIRE if side_ > 0 else ICEB) * r.uniform(.85, 1.15), [g["tail"]], r, (0, 0, 1), "cloth", True, .04)
        for k in range(90 if side_ > 0 else 50):
            row = int(r.integers(2, rows - 1)); col = int(r.integers(0, cols)); p = P_[row, col]; out = unit(v(p[0] - P_[row].mean(0)[0], .15, p[2] - P_[row].mean(0)[2])); bn = g["body"] if row < 7 else g["tail"]; tg = unit(np.cross(out, v(0, 1, 0)))
            if side_ > 0: m.card(p + out * .02, tg * .17, v(0, -.25, 0) + out * .06, "leaf_maple", np.array(AUTUMN[k % 5]) * 1.1, .95, normal=out, bone=bn)
            else: m.tube([p, p + out * .05 + v(0, .08 + .05 * (k % 3), 0), p + out * .1 + v(0, .2 + .06 * (k % 3), 0)], [.028, .02, .001], 4, "snow", np.array(ICEB) * r.uniform(.95, 1.25), bone=bn, caps=False)
        for k in range(16 if side_ > 0 else 24):
            row = int(r.integers(2, rows - 1)); col = int(r.integers(0, cols)); p = P_[row, col]; out = unit(v(p[0] - P_[row].mean(0)[0], .3, p[2] - P_[row].mean(0)[2])); bn = g["body"] if row < 7 else g["tail"]
            if side_ > 0: m.ball(.014, p + out * .02, "ember", (1.8, .8, .2), 1, bone=bn, solid=False)
            else: m.ball(.045 + .03 * (k % 3), p + out * .03, "snow", (1.2, 1.3, 1.5), 1, wob=.01, seed=k, squash=(1.3, .55, 1.2), bone=bn)
    # Wings: three layers of bent, tapering feathers, leaves on the autumn side and ice shards on the frost side.
    for s, x in (("R", -1), ("L", 1)):
        for l in range(3):
            for j in range(7):
                el = math.radians(58 - j * 16 - 4 * l); L = (1.25 - .17 * l) * (1 - .22 * abs(math.sin(el))); s0 = v(x * (.2 + .06 * l), 1.46 - .05 * l, -.15 - .06 * l); d = unit(v(x * math.cos(el), math.sin(el), -.32 - .05 * l)); bn = g[f"wing{s}{1 if l == 0 else 2}"]
                if x > 0: right = unit(np.cross(d, v(0, 0, 1))) * .34 * (1 - .1 * l); m.card(s0, right, d * L, "leaf_maple", np.array(AUTUMN[(j + l) % 5]) * (1.12 - .14 * l), .95, normal=unit(np.cross(right, d)), bend=.16 * L, seg=4, bone=bn)
                else: m.tube([s0 + d * L * u + v(0, -.16 * u * u, -.22 * u * u) for u in np.linspace(0, 1, 6)], [.02, .024, .022, .015, .008, .001], 4, "snow", np.array(ICEB) * (1.1 - .1 * l), 0, 0, j + l * 7, oval=2.8, bone=bn)
    # Porcelain mask with carved brows, almond eyes, nose, lips and cheekbones, in a dark cowl; a crown of branches and icicles.
    mk = [("head", (0, 1.64, .05), (0, 1.62, .08), .105, .095, (.88, 1.3, .62)), ("head", (0, 1.55, .1), (0, 1.5, .12), .075, .06, (.85, 1, .6)), ("head", (0, 1.495, .1), (0, 1.46, .13), .04, .035), ("head", (0, 1.64, .13), (0, 1.55, .17), .02, .017)]
    mk += mirrored([("head", (.015, 1.69, .12), (.085, 1.68, .105), .022, .018), ("head", (.065, 1.585, .1), (.075, 1.57, .12), .03, .025), ("head", (0, 1.525, .15), (.025, 1.52, .145), .016, .013)])
    cuts = lambda f0: (groove(f0, [(-.06, 1.645, .12), (-.042, 1.656, .13), (-.022, 1.646, .134)], .011) + groove(f0, [(.06, 1.645, .12), (.042, 1.656, .13), (.022, 1.646, .134)], .011) + groove(f0, [(-.03, 1.512, .15), (0, 1.507, .155), (.03, 1.512, .15)], .004)
                       + sock(f0, (-.012, 1.553, .17), .006) + sock(f0, (.012, 1.553, .17), .006))
    mf = carved(mk, .02, cuts, .001, 20, 4); flesh(m, g, mf, .012, "fruit", PORC, 3.0, .03)
    for s in (-1, 1): eye(m, g, mf, "head", (s * .042, 1.656, .13), .011, (.7, 1.4, 1.5), flat=.7)
    m.tube([(.07, 1.69, .08), (.085, 1.62, .1), (.078, 1.56, .1), (.05, 1.51, .12)], .003, 4, "brass", (1.3, .95, .45), bone=g["head"], caps=False)
    hf = Field([("head", (0, 1.64, -.04), (0, 1.67, -.06), .16, .14, (1, 1.2, 1)), ("body", (0, 1.5, -.05), (0, 1.4, -.06), .14, .15)], .04, [((0, 1.62, .06), (0, 1.62, .3), .11, .13, (1, 1.25, 1))], .004, 12, 3)
    flesh(m, g, hf, .03, "cloth", (.55, .62, .85), 1.4, .04, lambda P, N: np.where(hf.one(P, (None, (0, 1.62, .06), (0, 1.62, .3), .11, .13, (1, 1.25, 1)))[:, None] < .014, .25, 1.0))
    m.ball(.07, (0, 1.62, -.02), "glow", (.8, 1.4, 1.5), 2, squash=(1, 1.3, .8), bone=g["head"], solid=False)
    for k in range(10):
        a = -1.4 + k * .31; warm = a >= 0; d = unit(v(math.sin(a) * .8, 1.0, -.15 + .1 * math.cos(a))); b0 = v(0, 1.72, -.03); L = .15 + .05 * (k % 3); pth = [b0, b0 + d * L * .4 + v(0, 0, 0), b0 + d * L * .75 + v(math.sin(a) * .02, .0, 0), b0 + d * L]; tn = (.9, .66, .44) if warm else FROSTC
        m.tube(pth, [.02, .016, .011, .003], 5, "finebark", tn, 0, .15, k, caps=False, bone=g["crown"]); p1 = pth[1]; e = unit(d + v(math.cos(a + 1.2) * .7, .1, math.sin(a + 1.2) * .7)); m.tube([p1, p1 + e * .06, p1 + e * .11], [.011, .008, .002], 4, "finebark", tn, bone=g["crown"], caps=False)
        if warm: m.card(pth[-1], v(.08, 0, 0), unit(d + v(0, .4, 0)) * .1, "leaf_maple", AUTUMN[k % 5], .95, normal=v(0, 0, 1), bone=g["crown"])
        else:
            for q in (pth[-1], p1 + e * .1): m.tube([q, q + v(0, -.07, 0), q + v(0, -.17 - .03 * (k % 3), 0)], [.012, .009, .001], 4, "snow", ICEB, bone=g["crown"], caps=False)
    # Long clawed hands on bone-thin arms; ragged sleeves of cloak cloth.
    for s, x in (("R", -1), ("L", 1)):
        cloth_strip(m, [(x * .26, 1.47, 0), (x * .36, 1.36, .03), (x * .44, 1.2, .08), (x * .5, 1.02, .16), (x * .52, .86, .22)], .2, .06, np.array(FIRE if x > 0 else ICEB), [g["arm" + s], g["arm" + s], g["fore" + s], g["fore" + s], g["fore" + s]], r, (0, 0, 1), "cloth", True, .03)
        twig_hand(m, g["hand" + s], v(x * .515, .9, .26), v(x * .05, -.8, .6), (1.2, .85, .6) if x > 0 else (.8, 1.0, 1.3), .2, .012, True, "skin")
    for q, rr in ((v(-.26, 1.55, -.02), .09), (v(.26, 1.55, -.02), .09)): m.ball(rr, q, "snow" if q[0] < 0 else "rock", (1.15, 1.2, 1.3) if q[0] < 0 else (.7, .35, .25), 2, wob=.015, seed=int(abs(q[0]) * 40), squash=(1.3, .55, 1.1), bone=g["body"])
    m.bake_ao(.5, 14, .7)
    # Poses.
    rest = {}
    def flap(k, spread=0.0): return {"wingR1": (0, 0, -9 * k), "wingL1": (0, 0, 9 * k), "wingR2": (0, 0, -8 * k - spread), "wingL2": (0, 0, 8 * k + spread)}
    g.clip("idle", 2.4, seq((0, mix(flap(0), rest)), (.5, mix(flap(1), {"body": ((0, 0, 0), (0, .07, 0)), "head": (3, 8, 0), "tail": (6, 0, 0)})), (1, rest)), True)
    g.clip("move", 1.4, seq((0, mix(flap(-1), {"body": ((10, 4, 0), (0, .03, 0)), "tail": (14, 0, 0)})), (.5, mix(flap(1), {"body": ((10, -4, 0), (0, -.03, 0)), "tail": (20, 0, 0)})), (1, mix(flap(-1), {"body": ((10, 4, 0), (0, .03, 0)), "tail": (14, 0, 0)}))), True)
    strike(g, 0, mix(flap(1.6), {"armR": (-150, 0, -24), "armL": (-150, 0, 24), "foreR": (-10, 0, 0), "foreL": (-10, 0, 0), "body": ((-6, 0, 0), (0, .06, 0)), "head": (-14, 0, 0)}), mix(flap(-2), {"armR": (-165, 0, -10), "armL": (-165, 0, 10), "body": ((4, 0, 0), (0, .1, 0)), "head": (6, 0, 0), "crown": ((0, 0, 0), (0, .03, 0))}),
           {"armR": (-70, 0, -20), "armL": (-70, 0, 20)})
    strike(g, 1, mix(flap(1.3), {"armR": (-70, 0, -40), "armL": (-70, 0, 40), "foreR": (-60, 0, 0), "foreL": (-60, 0, 0), "body": ((-8, 0, 0), (0, .12, 0)), "head": (-12, 0, 0)}), mix(flap(-1.4), {"armR": (-120, 0, -12), "armL": (-120, 0, 12), "foreR": (-10, 0, 0), "foreL": (-10, 0, 0), "body": ((14, 0, 0), (0, -.1, .06)), "head": (10, 0, 0)}),
           {"armR": (-50, 0, -20), "armL": (-50, 0, 20)})
    gust = lambda y, z: {"wingR1": (0, y, -z), "wingL1": (0, -y, z), "wingR2": (0, y * .6, -z), "wingL2": (0, -y * .6, z)}
    strike(g, 2, mix(gust(-50, 30), {"body": ((-10, 0, 0), (0, .04, -.1)), "armR": (-30, 0, -50), "armL": (-30, 0, 50), "tail": (-10, 0, 0)}), mix(gust(46, -10), {"body": ((12, 0, 0), (0, -.12, .12)), "armR": (-80, 0, -10), "armL": (-80, 0, 10), "tail": (30, 0, 0)}), {"wingR1": (0, 14, -6), "wingL1": (0, -14, 6), "armR": (-30, 0, -20), "armL": (-30, 0, 20)})
    basics(g, {"head": (-10, 12, 0), "body": ((0, 0, 8), (0, 0, 0)), "armR": (-50, 0, -30), "armL": (-50, 0, 30)}, ({"body": ((-16, 0, 0), (0, -.2, 0)), "head": (-20, 0, 0)}, {"body": ((-40, 0, 0), (0, -.8, 0)), "head": (-40, 0, 0), "wingR1": (0, 0, 40), "wingL1": (0, 0, -40), "wingR2": (0, 0, 30), "wingL2": (0, 0, -30), "armR": (-60, 0, -40), "armL": (-60, 0, 40)}))
    return m, g


ASSETS = {
    "woodland_archer": woodland_archer,
    "mushroom_creature": mushroom_creature,
    "root_strangler": root_strangler,
    "bark_knight": bark_knight,
    "forest_spirit": forest_spirit,
    "thorn_beast": thorn_beast,
    "abbey_sentinel": abbey_sentinel,
    "seasonal_apparition": seasonal_apparition,
}
