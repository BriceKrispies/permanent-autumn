"""Enemies. Origin on the ground, facing +Z, a creature's right side at -X.

Clips: `idle` and `move` loop; `attack_N` lasts 3 with wind-up in [0,1], strike in [1,2] and recovery in [2,3];
`stagger`, `rise` and `death` last 1. The game stretches each part to the simulation's timing.
"""
from pb import *
import nature

BURLAP, STRAW, STICK, COAT, SCARF, HAT, EYE = (1.40, 1.02, .66), (1.6, 1.2, .56), (.84, .56, .40), (.92, .64, .44), (.98, .22, .19), (1.36, .96, .50), (1.0, .80, .10)
IRON = (.62, .56, .56)
T1, T2 = 1 / 3, 2 / 3


def seq(*steps):
    """[(time, {bone: key})] -> clip keys; a bone missing from a step returns to rest there."""
    names = {b for _, p in steps for b in p}; return {b: [(t, *(lambda q: q if isinstance(q[0], (tuple, list, np.ndarray)) else (q,))(p.get(b, (0, 0, 0)))) for t, p in steps] for b in names}


def mix(*ps): out = {}; [out.update(p) for p in ps]; return out


def cloth_strip(m, path, w0, w1, tint, bones, r, across=(1, 0, 0), mat="cloth", ragged=True, folds=.02):
    """Hanging strip following `path`, each row bound to the bone of its index."""
    path = np.array(path, float); k = len(path); n = 5; ac = unit(np.array(across, float)); P, U, J = [], [], []
    for i, p in enumerate(path):
        w = w0 + (w1 - w0) * i / (k - 1)
        for j in range(n): x = (j / (n - 1) - .5) * w; d = unit(path[min(i + 1, k - 1)] - path[max(i - 1, 0)]); nn = unit(np.cross(ac, d)); P.append(p + ac * x + nn * folds * math.sin(j * 2.4 + i * .9) + (d * r.uniform(-.06, .05) if ragged and i == k - 1 else 0)); U.append((x, i * .12)); J.append(bones[min(i * len(bones) // k, len(bones) - 1)])
    P = np.array(P); F = np.array([f for i in range(k - 1) for j in range(n - 1) for f in ([i * n + j, i * n + j + 1, i * n + j + n], [i * n + j + 1, i * n + j + n + 1, i * n + j + n])]); fn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); N = np.zeros_like(P); [np.add.at(N, F[:, i], fn) for i in range(3)]; N = unit(N); J = np.stack([J, np.zeros(len(J)), np.zeros(len(J)), np.zeros(len(J))], 1).astype(int); W = np.tile([1., 0, 0, 0], (len(P), 1))
    m.add(P, N, U, F, mat, tint, joints=J, weights=W, solid=False); m.add(P - N * .006, -N, U, F[:, ::-1], mat, np.array(tint) * .6, joints=J, weights=W, solid=False)


def straw_tuft(m, at, d, L, n, r, bone, spread=.5, w=.13, tint=STRAW):
    at, d = np.array(at, float), unit(d)
    for i in range(n): e = unit(d + r.normal(0, spread, 3)); q = unit(np.cross(e, r.normal(size=3))); m.card(at, q * w, e * L * r.uniform(.75, 1.15), "straw_fringe", np.array(tint) * r.uniform(.85, 1.1), .92, normal=unit(e * .3 + np.cross(q, e)), uv=(0, 1, .5, 0), bone=bone)


def limb(m, a, b, r0, r1, bone, r, mat="bark", tint=STICK, knots=2):
    a, b = np.array(a, float), np.array(b, float); t = np.linspace(0, 1, 6); p = a + (b - a) * t[:, None] + r.normal(0, r0 * .35, (6, 3)) * np.sin(t * math.pi)[:, None]; m.tube(p, r0 + (r1 - r0) * t + np.where(np.arange(6) % 3 == 0, r0 * .16, 0), 8, "finebark" if mat == "bark" else mat, tint, 1, .13, int(abs(a[1] * 100)), bone=bone)
    for _ in range(knots): q = a + (b - a) * r.uniform(.2, .8); d = unit(r.normal(size=3)); m.tube([q, q + d * r0 * 1.7, q + d * r0 * 2.6 + v(0, .01, 0)], [r0 * .4, r0 * .25, .002], 5, "finebark", np.array(tint) * .85, bone=bone, caps=False)


def straw_scarecrow():
    r = rng(12); m, g = Mesh(), Rig(); B = lambda n, h, p=None: g.bone(n, h, p)
    root = B("root", (0, 0, 0)); hips = B("hips", (0, .98, 0), "root"); chest = B("chest", (0, 1.22, 0), "hips"); neck = B("neck", (0, 1.62, .02), "chest"); head = B("head", (0, 1.70, .03), "neck"); brim = B("hat", (0, 1.90, 0), "head")
    sc = [B("scarf0", (.10, 1.60, -.10), "chest")]; [sc.append(B(f"scarf{i}", (.10 + .16 * i, 1.60 - .02 * i, -.12 - .10 * i), f"scarf{i - 1}")) for i in (1, 2, 3)]; tail = [B("coat0", (0, 1.00, -.14), "hips"), B("coat1", (0, .72, -.2), "coat0")]; front = B("coat2", (0, 1.0, .13), "hips"); arm = {}
    for s, x in (("R", -1), ("L", 1)): arm[s] = (B("arm" + s, (x * .25, 1.52, 0), "chest"), B("fore" + s, (x * .33, 1.20, 0), "arm" + s), B("hand" + s, (x * .37, .88, .02), "fore" + s)); arm["l" + s] = (B("thigh" + s, (x * .11, .96, 0), "hips"), B("shin" + s, (x * .13, .54, .02), "thigh" + s), B("foot" + s, (x * .13, .10, 0), "shin" + s))
    tool = B("tool", (-.37, .84, .05), "handR")
    # Burlap torso stuffed with straw under a torn coat.
    m.lathe([(.05, .90), (.135, .94), (.165, 1.06), (.15, 1.18), (.20, 1.36), (.215, 1.50), (.13, 1.60), (.05, 1.64)], 16, "cloth", BURLAP, lump=lambda a, i: (1 + .28 * np.cos(2 * a) * -1) * (1 + .05 * np.sin(4 * a + i)), bone=chest)
    for x, y in ((-.02, 1.30), (.03, 1.42), (0, 1.18)): m.beam((x - .035, y - .02, .150 + (y - 1.18) * .06), (x + .035, y + .02, .152 + (y - 1.18) * .06), .009, .006, "cloth", (.30, .2, .16), bevel=0, bone=chest)
    for s in (-1, 1): # coat halves: collar, front panel, shoulders
        m.tube([(s * .04, 1.60, .13), (s * .15, 1.56, .11), (s * .27, 1.50, .02), (s * .31, 1.42, -.01)], [.05, .075, .092, .085], 10, "cloth", COAT, 0, .10, 3 + s, bone=chest, oval=.8); cloth_strip(m, [(s * .13, 1.56, .155), (s * .15, 1.40, .175), (s * .145, 1.22, .165), (s * .15, 1.06, .17), (s * .17, .90, .19), (s * .19, .74, .20)], .16, .24, COAT, [chest, chest, chest, front, front], r, (1, 0, -.35 * s)); cloth_strip(m, [(s * .24, 1.46, .06), (s * .235, 1.28, .07), (s * .20, 1.10, .06), (s * .21, .94, .05), (s * .25, .76, .04)], .2, .30, np.array(COAT) * .92, [chest, chest, chest, hips, hips], r, (-.25 * s, 0, -1))
    cloth_strip(m, [(0, 1.56, -.15), (0, 1.38, -.18), (0, 1.18, -.165), (0, 1.02, -.18), (0, .84, -.23), (0, .66, -.27), (0, .50, -.29)], .42, .58, np.array(COAT) * .95, [chest, chest, chest, tail[0], tail[0], tail[1], tail[1]], r, (-1, 0, 0), folds=.035)
    for x, y, z, b in ((-.12, .96, .18, front), (.16, .84, .21, front), (-.05, .60, -.29, tail[1]), (.14, .70, -.27, tail[1])): m.box((.10, .11, .01), (x, y, z), euler(0, 0, r.uniform(-18, 18)), "cloth", (.62, .30, .26) if x < 0 else (.5, .52, .58), .002, bone=b, solid=False)
    m.tube([(math.sin(a) * .185, .99 + .01 * math.sin(3 * a), math.cos(a) * .15) for a in np.linspace(0, 6.283, 19)], .016, 6, "straw", (1.2, .86, .5), 20, bone=hips); straw_tuft(m, (.05, .98, .16), (.2, -1, .4), .22, 4, r, hips, .3)
    # Scarf: a fat wrap and a long torn tail.
    for k in (0, 1): m.tube([(math.sin(a) * (.145 + .012 * k), 1.585 + .045 * k + .014 * math.sin(2 * a + k), .01 + math.cos(a) * (.13 + .01 * k)) for a in np.linspace(0, 6.283, 21)], .048 - .006 * k, 8, "cloth", np.array(SCARF) * (1 - .1 * k), 3, .12, k, bone=neck)
    tl = np.array([(.10, 1.60, -.11), (.18, 1.60, -.16), (.27, 1.59, -.21), (.36, 1.57, -.27), (.46, 1.56, -.32), (.56, 1.54, -.38), (.68, 1.53, -.44), (.80, 1.50, -.50)]); cloth_strip(m, tl, .13, .24, SCARF, [sc[0], sc[0], sc[1], sc[1], sc[2], sc[2], sc[3], sc[3]], r, (0, 1, .15), folds=.022); cloth_strip(m, tl[:6] * (1, 1, 1) + v(-.01, -.09, -.02), .10, .15, np.array(SCARF) * .86, [sc[0], sc[1], sc[1], sc[2], sc[3]], r, (0, 1, .3), folds=.018)
    # Head: shadowed burlap sack, burning eyes, stitched mouth.
    m.ball(.135, (0, 1.765, .035), "cloth", (.46, .32, .24), 3, .018, 4, (.92, 1.12, .95), bone=head)
    for s in (-1, 1):
        q = v(s * .052, 1.775, .158); m.ball(.030, q, "glow", EYE, 2, squash=(1.15, .62, .35), rot=euler(0, 0, s * 22), bone=head, solid=False); m.beam(q + v(-.045, .020 - s * .012, .008), q + v(.045, .020 + s * .012, .008), .016, .02, "cloth", (.26, .17, .14), bevel=.003, bone=head, solid=False)
    m.tube([(-.07, 1.70, .148), (-.03, 1.688, .163), (.02, 1.694, .164), (.075, 1.71, .146)], .006, 5, "cloth", (.14, .08, .08), bone=head, solid=False)
    for x in np.linspace(-.06, .06, 6): m.beam((x, 1.680, .160 - abs(x) * .15), (x + .004, 1.712, .160 - abs(x) * .15), .006, mat="straw", tint=(1.2, .9, .5), bevel=0, bone=head, solid=False)
    straw_tuft(m, (0, 1.66, .06), (0, -1, .5), .20, 9, r, head, .55); [straw_tuft(m, (s * .11, 1.82, 0), (s * .7, -.8, .1), .24, 6, r, head, .35) for s in (-1, 1)]; straw_tuft(m, (0, 1.80, -.10), (0, -.7, -.6), .24, 7, r, head, .5)
    # Witch-crooked straw hat.
    a = np.linspace(0, 2 * math.pi, 27); brimf = lambda a_, i: 1 + .05 * np.sin(3 * a_ + 1) + .03 * np.sin(7 * a_); m.lathe([(.125, 1.862), (.20, 1.868), (.285, 1.842), (.345, 1.800), (.350, 1.808), (.285, 1.856), (.20, 1.886), (.13, 1.892)], 26, "straw", HAT, lump=brimf, uscale=3, bone=brim); crown = np.array([(0, 1.86, 0), (0, 1.95, -.004), (.01, 2.04, -.015), (.045, 2.12, -.035), (.10, 2.175, -.05), (.165, 2.175, -.05), (.205, 2.14, -.045)]); m.tube(crown, [.142, .128, .100, .070, .046, .028, .010], 14, "straw", HAT, 2, .09, 5, bone=brim); m.tube([(math.sin(q) * .142, 1.915, math.cos(q) * .142) for q in a], .019, 6, "cloth", SCARF, bone=brim)
    for i in range(20): q = i / 20 * 6.283; d = v(math.sin(q), -.25, math.cos(q)); m.card(d * .33 + v(0, 1.885, 0), v(d[2], 0, -d[0]) * .12, d * .10, "straw_fringe", HAT, .95, normal=unit(v(0, 1, 0) + d * .4), uv=(0, 1, .4, .3), bone=brim)
    # Limbs are sticks inside ragged sleeves and trousers.
    for s, x in (("R", -1), ("L", 1)):
        A, F_, H = arm[s]; th, sh, ft = arm["l" + s]; limb(m, (x * .25, 1.52, 0), (x * .33, 1.20, 0), .032, .028, A, r); limb(m, (x * .33, 1.21, 0), (x * .37, .88, .02), .027, .022, F_, r); m.tube([(x * .24, 1.54, 0), (x * .285, 1.38, 0), (x * .335, 1.21, .0)], [.085, .078, .082], 11, "cloth", COAT, 0, .12, 7, bone=A); m.tube([(x * .325, 1.24, 0), (x * .35, 1.08, .01), (x * .365, .985, .015)], [.072, .066, .078], 11, "cloth", COAT, 0, .13, 8, bone=F_); straw_tuft(m, (x * .365, .985, .015), (x * .1, -1, .05), .17, 9, r, F_, .42)
        for j, (dx, dz) in enumerate(((-.035, .035), (-.012, .05), (.015, .045), (.035, .022), (-x * .045, .0))): p0 = v(x * .37, .88, .02); p1 = p0 + v(dx * .8, -.055, dz * .7); p2 = p1 + v(dx * .2 - x * .012, -.055, dz * .1 + .01); m.tube([p0, p1, p2], [.016, .012, .006], 6, "finebark", STICK, 2, .1, j, bone=H)
        m.ball(.030, (x * .37, .875, .02), "finebark", STICK, 1, .005, bone=H); m.tube([(math.sin(q) * .032 + x * .368, .925, .018 + math.cos(q) * .032) for q in np.linspace(0, 6.283, 10)], .009, 5, "straw", (1.2, .9, .5), bone=H)
        limb(m, (x * .11, .97, 0), (x * .13, .54, .02), .042, .036, th, r); limb(m, (x * .13, .55, .02), (x * .13, .10, 0), .036, .030, sh, r, knots=3); m.tube([(x * .10, 1.0, 0), (x * .115, .80, .005), (x * .13, .62, .015), (x * .135, .50, .02)], [.105, .088, .085, .098], 12, "cloth", (.56, .44, .40), 0, .12, 9, bone=th); straw_tuft(m, (x * .13, .52, .02), (0, -1, .05), .16, 8, r, th, .4); m.tube([(math.sin(q) * .045 + x * .13, .40, .015 + math.cos(q) * .045) for q in np.linspace(0, 6.283, 11)], .012, 6, "straw", (1.3, .95, .5), bone=sh); m.beam((x * .13 + .03, .40, .05), (x * .13 + .055, .30, .06), .012, mat="straw", tint=(1.3, .95, .5), bevel=0, bone=sh)
        m.tube([(x * .13, .17, -.01), (x * .13, .10, 0), (x * .13, .055, .07), (x * .13, .045, .17), (x * .13, .055, .215)], [.050, .058, .056, .050, .026], 11, "fineleather", (.62, .40, .30), 0, .06, 4, bone=ft); m.box((.105, .022, .29), (x * .13, .014, .085), mat="fineleather", tint=(.34, .22, .18), bevel=.008, bone=ft); m.tube([(math.sin(q) * .055 + x * .13, .165, -.005 + math.cos(q) * .055) for q in np.linspace(0, 6.283, 11)], .012, 6, "fineleather", (.5, .32, .24), bone=ft)
    # Rake: shaft along Y through the right hand, five iron tines at the top.
    q = v(-.37, .84, .055); m.tube([q + v(0, y, .006 * math.sin(y * 9)) for y in np.linspace(-.42, 1.05, 12)], .017, 8, "finebark", (.98, .66, .46), 1, .08, 1, bone=tool); top = q + v(0, 1.05, 0); m.beam(top - v(.26, 0, 0), top + v(.26, 0, 0), .034, .034, "metal", IRON, bevel=.006, bone=tool); m.tube([top - v(0, .10, 0), top + v(0, .02, 0)], .026, 8, "metal", IRON, bone=tool)
    for i in range(5): x = (i - 2) * .125; m.tube([top + v(x, 0, 0), top + v(x * 1.03, .06, .02), top + v(x * 1.05, .10, .08), top + v(x * 1.06, .09, .15), top + v(x * 1.06, .055, .20)], [.012, .012, .011, .009, .002], 6, "metal", IRON, bone=tool)
    m.bake_ao(.5, 14, .9)
    fly = {"scarf0": (0, 0, 14), "scarf1": (0, 10, 6), "scarf2": (0, -8, -6), "scarf3": (0, 12, 8)}; fly2 = {"scarf0": (0, 12, 22), "scarf1": (0, -12, -10), "scarf2": (0, 12, 12), "scarf3": (0, -16, -10)}
    stand = {"armR": (-20, 0, -16), "foreR": (-58, 0, 0), "tool": (62, 0, 8), "armL": (8, 0, 14), "foreL": (-26, 0, 0), "head": (6, 0, 7), "hips": (4, 0, 0), "thighR": (-6, 0, -4), "thighL": (4, 0, 5), "shinR": (8, 0, 0), "shinL": (6, 0, 0)}
    sway = mix(stand, {"chest": (3, 4, 3), "head": (9, -5, -8), "armL": (3, 0, 18), "foreL": (-34, 0, 0), "hat": (3, 0, 2)}); g.clip("idle", 2.4, seq((0, mix(stand, fly)), (.5, mix(sway, fly2)), (1, mix(stand, fly))), True)
    def stride(s, mid=False):
        a, b = ("R", "L") if s > 0 else ("L", "R"); hip = ((14, 10 * s, -5 * s), (0, .05 if mid else -.03, 0)); up = {"armR": (-58, 0, -34), "foreR": (-62, 0, 0), "tool": (74 + 6 * s, 0, 10)}; base = {"hips": hip, "chest": (10, -16 * s, 4 * s), "head": (-16, 6 * s, 9 * s), "hat": (-6 * s, 0, 0), "coat0": (32 + 8 * s, 0, 0), "coat1": (24, 0, 0), "coat2": (-14 - 10 * s, 0, 0), "armL": (34 * s, 0, 26), "foreL": (-58, 0, 0)}
        legs = {"thigh" + a: (-62, 0, 0), "shin" + a: (38, 0, 0), "foot" + a: (-8, 0, 0), "thigh" + b: (30, 0, 0), "shin" + b: (46, 0, 0), "foot" + b: (30, 0, 0)} if not mid else {"thigh" + a: (-14, 0, 0), "shin" + a: (16, 0, 0), "thigh" + b: (-26, 0, 0), "shin" + b: (92, 0, 0), "foot" + b: (20, 0, 0)}; return mix(base, up, legs, fly if s > 0 else fly2)
    g.clip("move", .62, seq((0, stride(1)), (.25, stride(1, True)), (.5, stride(-1)), (.75, stride(-1, True)), (1, stride(1))), True)
    lead = {"thighR": (-34, 0, -6), "shinR": (40, 0, 0), "thighL": (22, 0, 6), "shinL": (14, 0, 0)}
    wind = mix(lead, {"hips": ((-4, 34, 0), (0, -.06, -.05)), "chest": (-10, 34, -8), "head": (6, -56, 0), "armR": (-30, 0, -112), "foreR": (-34, 0, 0), "tool": (30, 0, -26), "armL": (-60, 0, 20), "foreL": (-50, 0, 0)}, fly); hit = mix(lead, {"hips": ((16, -30, 0), (0, -.14, .16)), "chest": (24, -52, 6), "head": (-18, 60, 0), "armR": (-92, 0, -20), "foreR": (-14, 0, 0), "tool": (104, 0, 40), "armL": (44, 0, 40), "foreL": (-24, 0, 0), "coat0": (30, 0, 0), "coat1": (26, 0, 0)}, fly2)
    after = mix(lead, {"hips": ((20, -38, 0), (0, -.18, .18)), "chest": (30, -64, 8), "head": (-10, 58, 0), "armR": (-64, 0, 20), "foreR": (-20, 0, 0), "tool": (120, 0, 50), "armL": (50, 0, 44)}, fly2); g.clip("attack_0", 3, seq((0, stand), (T1 * .7, wind), (T1, wind), (.5, hit), (T2, after), (1, stand)))
    coil = {"hips": ((-10, 0, 0), (0, -.24, -.16)), "chest": (-6, 14, 0), "head": (14, -10, 0), "thighR": (-70, 0, -8), "shinR": (96, 0, 0), "thighL": (-22, 0, 8), "shinL": (74, 0, 0), "footL": (-30, 0, 0), "armR": (26, 0, -22), "foreR": (-92, 0, 0), "tool": (150, 0, 0), "armL": (-70, 0, 0), "foreL": (-24, 0, 0)}; spear = {"hips": ((44, 0, 0), (0, -.10, .22)), "chest": (20, -12, 0), "head": (-54, 8, 0), "thighR": (-58, 0, 0), "shinR": (28, 0, 0), "thighL": (52, 0, 0), "shinL": (18, 0, 0), "footL": (40, 0, 0), "armR": (-118, 0, -6), "foreR": (-6, 0, 0), "tool": (110, 0, 0), "armL": (50, 0, 40), "coat0": (52, 0, 0), "coat1": (30, 0, 0), "scarf0": (0, 24, 16), "scarf1": (0, 8, 0)}
    trip = mix(spear, {"hips": ((58, 0, 14), (0, -.34, .22)), "chest": (16, 20, 0), "thighR": (-88, 0, 0), "shinR": (74, 0, 0), "armL": (-60, 0, 30), "armR": (-86, 0, 0)}); g.clip("attack_1", 3, seq((0, stand), (T1 * .8, coil), (T1, coil), (T1 + .06, spear), (T2, spear), (T2 + .12, trip), (1, stand)))
    g.clip("stagger", 1, seq((0, stand), (.25, {"hips": ((-22, 10, 6), (0, -.05, -.10)), "chest": (-18, 12, 8), "head": (-30, 20, -22), "armR": (-50, 0, -70), "tool": (30, 0, 0), "armL": (-60, 0, 70), "foreL": (-30, 0, 0), "thighR": (-30, 0, 0), "shinR": (34, 0, 0), "thighL": (18, 0, 0)}), (1, stand)))
    under = mix(stand, {"root": ((0, 0, 0), (0, -2.35, 0)), "armL": (-178, 0, 8), "armR": (-170, 0, -10), "foreL": (0, 0, 0), "foreR": (0, 0, 0), "tool": (0, 0, 0)}); claw_ = mix(stand, {"root": ((0, 0, 0), (0, -1.15, 0)), "armL": (-110, 0, 30), "foreL": (-40, 0, 0), "armR": (-150, 0, -26), "hips": (24, 0, 0), "head": (-30, 0, 18)}); g.clip("rise", 1, seq((0, under), (.35, claw_), (.6, mix(claw_, {"root": ((0, 60, 0), (0, -.9, 0))})), (1, stand)))
    g.clip("death", 1, seq((0, stand), (.22, {"hips": ((-26, 0, 0), (0, .06, -.12)), "chest": (-30, 0, 0), "head": (-46, 0, 24), "armL": (-120, 0, 50), "armR": (-120, 0, -60), "tool": (-40, 0, 0)}), (.6, {"hips": ((-64, 14, 0), (0, -.55, -.30)), "chest": (-14, 0, 10), "head": ((-60, 0, 40), (0, .1, -.1)), "armL": (-150, 0, 80), "armR": (-140, 0, -80), "thighL": (-40, 0, 30), "thighR": (-30, 0, -30), "shinL": (50, 0, 0), "shinR": (70, 0, 0), "tool": (-80, 0, 0)}), (1, {"hips": ((-88, 20, 0), (0, -.86, -.35)), "chest": (4, 0, 12), "head": ((-20, 0, 80), (.06, .14, -.05)), "armL": (-170, 0, 90), "armR": (-160, 0, -90), "thighL": (-4, 0, 40), "thighR": (-6, 0, -34), "tool": (-86, 0, 0)}))); return m, g


def pumpkin_crawler():
    r = rng(5); m, g = Mesh(), Rig(); g.bone("root", (0, 0, 0)); body = g.bone("body", (0, .42, 0), "root"); lid = g.bone("lid", (0, .66, -.06), "body")
    legs = []
    for i in range(8):
        s = 1 if i < 4 else -1; k = i % 4; a = math.radians([52, 20, -14, -46][k]); d = v(s * math.cos(a), 0, math.sin(a)); h0 = v(0, .34, 0) + d * .20; h1 = v(0, .56, 0) + d * .46; h2 = v(0, .22, 0) + d * .70; tip = d * .80; n0 = g.bone(f"leg{i}a", h0, "body"); n1 = g.bone(f"leg{i}b", h1, f"leg{i}a"); n2 = g.bone(f"leg{i}c", h2, f"leg{i}b"); legs.append((s, k, d)); vine = (.60, .56, .34)
        m.tube([h0, (h0 + h1) / 2 + v(0, .05, 0), h1], [.040, .034, .030], 7, "finebark", vine, 3, .16, i, bone=n0); m.tube([h1, (h1 + h2) / 2 + d * .05, h2], [.032, .026, .023], 7, "finebark", np.array(vine) * .94, 3, .16, i + 9, bone=n1); m.tube([h2, (h2 + tip) / 2 + d * .035, tip], [.024, .017, .003], 6, "finebark", np.array(vine) * .8, 3, .14, i + 20, bone=n2)
        for q, b in ((h1, n1), ((h1 + h2) / 2, n1)): e = unit(d + v(0, 1.2, 0) + r.normal(0, .3, 3)); m.tube([q, q + e * .04, q + e * .075], [.012, .008, .001], 5, "finebark", np.array(vine) * .8, bone=b, caps=False)
    R, C = .345, v(0, .43, 0); ribs = 10; P, U = [], []; ns, nv = 60, 20; tint = np.array((1.42, .62, .17)); cols = []
    for j in range(nv + 1):
        ph = math.pi * (.06 + .94 * j / nv)
        for i in range(ns + 1): a = i / ns * 6.283; k = abs(math.cos(a * ribs / 2)); rr = R * (1 - .13 * (1 - k ** .5) * math.sin(ph)); P.append(C + v(math.sin(a) * math.sin(ph) * rr, math.cos(ph) * rr * .80, math.cos(a) * math.sin(ph) * rr)); U.append((i / ns * 2, j / nv)); cols.append(tint * (.62 + .42 * k ** .6) * (.80 + .24 * (1 - j / nv)))
    P = np.array(P); s_ = ns + 1; F = np.array([f for j in range(nv) for i in range(ns) for f in ([j * s_ + i, (j + 1) * s_ + i, j * s_ + i + 1], [j * s_ + i + 1, (j + 1) * s_ + i, (j + 1) * s_ + i + 1])]); fn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); N = np.zeros_like(P); [np.add.at(N, F[:, i], fn) for i in range(3)]; N = unit(N + unit(P - C) * 1e-6); m.add(P, N, U, F, "pumpkin", np.array(cols), bone=body); tree = BVHTree.FromPolygons([tuple(p) for p in P], [tuple(int(i) for i in f) for f in F])
    def cut(shape, depth=.012):
        """A carved hole: glowing flesh a little above the rind inside a dark rim."""
        shape = np.array(shape, float); c = shape.mean(0)
        for k, mat, tn, off in ((1.16, "pumpkin", (.50, .17, .06), .004), (1.0, "ember", (1.0, .52, .08), .008), (.62, "glow", (1.0, .80, .20), .011)):
            pts = [];
            for x, y in np.vstack([c, c + (shape - c) * k]): h = tree.ray_cast(Vector((x, y, 1.0)), Vector((0, 0, -1)), 2); pts.append(np.array(h[0]) + np.array(h[1]) * off if h[0] else v(x, y, .3))
            n = len(shape); f = [[0, i + 1, (i + 1) % n + 1] for i in range(n)]; pts = np.array(pts); nn = np.cross(pts[1] - pts[0], pts[2] - pts[0])
            if nn[2] < 0: f = [q[::-1] for q in f]
            m.add(pts, np.tile([0, 0, 1], (n + 1, 1)), pts[:, :2], f, mat, tn, bone=body, solid=False)
    for s in (-1, 1): cut([(s * .055, .475), (s * .185, .575), (s * .200, .495), (s * .135, .455)])
    cut([(0, .435), (-.030, .395), (.030, .395)])
    top, bot = [], []; xs = np.linspace(-.215, .215, 13); [top.append((x, .345 + .16 * x * x / .046 * .35 + (.030 if i % 2 else 0) * -1)) for i, x in enumerate(xs)]; [bot.append((x, .262 + .46 * x * x / .046 * .20 + (.034 if i % 2 else 0))) for i, x in enumerate(xs)]
    for i in range(12): cut([top[i], top[i + 1], bot[i + 1], bot[i]])
    m.lathe([(.12, .690), (.095, .715), (.055, .720), (.045, .76)], 12, "pumpkin", (1.0, .56, .2), (0, -.005, 0), lump=lambda a, i: 1 + .12 * np.cos(5 * a), bone=lid); m.tube([(0, .70, 0), (.005, .77, -.01), (.03, .84, -.03), (.09, .885, -.04), (.13, .87, -.03)], [.052, .040, .034, .030, .036], 9, "finebark", (.66, .64, .34), 3, .15, 2, bone=lid)
    for a in (30, 150, 265): q = math.radians(a); d = v(math.sin(q), 0, math.cos(q)); m.card(v(0, .73, 0) + d * .05, np.cross(d, v(0, 1, 0)) * .20, d * .22 + v(0, .01, 0), "leaf_single", (.86, .84, .34) if a < 200 else nature.AMBER, .95, normal=v(0, 1, 0), bend=-.05, seg=3, bone=lid)
    m.tube([v(.05, .74, .02) + v(.05 * math.sin(t * 5), .015 * t, .05 * math.cos(t * 5)) * (1 + .5 * t) + v(.10 * t, 0, .03) for t in np.linspace(0, 2.2, 16)], np.linspace(.008, .002, 16), 5, "finebark", (.7, .74, .36), bone=lid, solid=False); m.bake_ao(.4, 14, .85)
    def leg(p, up=0, sp=0): return {f"leg{i}a": (0, p(i) * legs[i][0], up * (legs[i][0]) + sp * legs[i][0]) for i in range(8)}
    rest = {}; g.clip("idle", 1.6, seq((0, rest), (.5, {"body": ((4, 0, 2), (0, -.035, 0)), "lid": (-6, 0, 3)}), (1, rest)), True)
    def gait(ph):
        o = {"body": ((8 * math.cos(ph * 2), 5 * math.sin(ph), 7 * math.sin(ph)), (0, .03 * abs(math.sin(ph)), 0)), "lid": (-10 * abs(math.sin(ph)), 0, 0)}
        for i, (s, k, d) in enumerate(legs): q = ph + (k % 2) * math.pi + (0 if s > 0 else math.pi); lift = max(0, math.sin(q)); o[f"leg{i}a"] = (0, -s * 26 * math.cos(q), s * 30 * lift); o[f"leg{i}b"] = (0, 0, -s * 20 * lift)
        return o
    g.clip("move", .36, seq(*[(t, gait(t * 6.283)) for t in np.linspace(0, 1, 9)]), True)
    crouch = {"body": ((-16, 0, 0), (0, -.17, -.10)), "lid": (-34, 0, 0), **{f"leg{i}a": (0, 0, legs[i][0] * 26) for i in range(8)}, **{f"leg{i}b": (0, 0, legs[i][0] * -14) for i in range(8)}}; leap = {"body": ((-24, 0, 0), (0, .16, .06)), "lid": (-58, 0, 0), **{f"leg{i}a": (0, legs[i][0] * (-34 if legs[i][1] < 2 else 30), legs[i][0] * -4) for i in range(8)}, **{f"leg{i}b": (0, 0, legs[i][0] * 34) for i in range(8)}}
    bite = {"body": ((34, 0, 0), (0, -.08, .10)), "lid": (12, 0, 0), **{f"leg{i}a": (0, 0, legs[i][0] * 30) for i in range(8)}}; g.clip("attack_0", 3, seq((0, rest), (T1 * .75, crouch), (T1, crouch), (T1 + .05, leap), (T2 - .05, leap), (T2, bite), (1, rest)))
    g.clip("stagger", 1, seq((0, rest), (.3, {"body": ((-34, 0, 24), (0, .05, -.08)), "lid": (-50, 0, 20)}), (1, rest))); hide = {"body": ((0, 0, 0), (0, -.17, 0)), **{f"leg{i}a": (0, 0, legs[i][0] * -70) for i in range(8)}, **{f"leg{i}b": (0, 0, legs[i][0] * -80) for i in range(8)}}; g.clip("hidden", 1, seq((0, hide), (1, hide)), True); g.clip("rise", 1, seq((0, mix(hide, {"root": ((0, 0, 0), (0, -.5, 0))})), (.5, hide), (1, rest)))
    burst = lambda k: {"body": ((-20 * k, 40 * k, 60 * k), (0, -.12 * k, 0), 1 + .12 * k), "lid": ((-90 * k, 0, 40 * k), (.1 * k, .5 * k, -.15 * k)), **{f"leg{i}a": (0, 0, legs[i][0] * (50 * k)) for i in range(8)}, **{f"leg{i}c": (0, 0, legs[i][0] * (-70 * k)) for i in range(8)}}; g.clip("death", 1, seq((0, rest), (.4, burst(.7)), (1, burst(1)))); return m, g


ASSETS = {"straw_scarecrow": straw_scarecrow, "pumpkin_crawler": pumpkin_crawler}
