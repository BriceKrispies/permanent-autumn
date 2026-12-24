"""First-person arms and weapons, in view space: the eye at the origin looking along -Z."""
from pb import *
from hands import *
import nature

SKIN = (1.62, 1.20, .92); NAVY = (.36, .42, .74); GOLDTHREAD = (1.55, 1.15, .55); LEATHER = (.80, .50, .38); NAILS = (1.25, .10, .12); BRASS = (1.5, 1.05, .42); APPLEWOOD = (.92, .60, .46)


def sleeve(m, at, bone, prof, mat, tint, sides=22, lump=.012, uvs=1.0):
    """Tube along +Z from the wrist: (z, radius) pairs with folds. Returns surface(angle degrees, z) -> point, normal."""
    prof = np.array(prof, float); a = np.linspace(0, 2 * math.pi, sides + 1); wr = lambda a, z: 1 + lump / prof[:, 1].mean() * (np.sin(3 * a + z * 34) * .5 + np.sin(5 * a - z * 47 + 1) * .4 + np.sin(z * 90 + 2 * a) * .5)
    P = np.array([[[math.sin(q) * R * wr(q, z), math.cos(q) * R * wr(q, z) * .94, z] for q in a] for z, R in prof]); s = sides + 1; k = len(prof); F = np.array([t for i in range(k - 1) for j in range(sides) for t in ([i * s + j, i * s + j + 1, i * s + j + s], [i * s + j + 1, i * s + j + s + 1, i * s + j + s])]); X = P.reshape(-1, 3); fn = np.cross(X[F[:, 1]] - X[F[:, 0]], X[F[:, 2]] - X[F[:, 0]]); out = X - v(0, 0, 1) * X[:, 2:3]
    if (fn[len(fn) // 2] @ out[F[len(fn) // 2, 0]]) < 0: F = F[:, ::-1]; fn = -fn
    N = np.zeros_like(X); [np.add.at(N, F[:, i], fn) for i in range(3)]; g = N.reshape(k, s, 3); g[:, 0] = g[:, -1] = g[:, 0] + g[:, -1]; N = unit(g.reshape(-1, 3)); U = np.stack([np.tile(np.linspace(0, .5, s), k), X[:, 2]], 1) * uvs; m.add(X + at, N, U, F, mat, tint, bone=bone)
    rad = lambda q, z: float(np.interp(z, prof[:, 0], prof[:, 1])) * (1 + lump / prof[:, 1].mean() * (math.sin(3 * q + z * 34) * .5 + math.sin(5 * q - z * 47 + 1) * .4 + math.sin(z * 90 + 2 * q) * .5))

    def surf(deg, z, lift=.001): q = math.radians(deg); r = rad(q, z) + lift; n = v(math.sin(q), math.cos(q), 0); return n * r * v(1, .94, 1) + v(0, 0, z) + at, n
    return surf


def stitch(m, pts, r, tint, bone, mat="finecloth"): m.tube(np.array([p for p, _ in pts]), r, 5, mat, tint, bone=bone, solid=False)


def motif(m, p, n, d, L, w, tint, bone, mat="finecloth", th=.0012):
    """Embroidered petal or leaf: a flat lozenge lying on the surface, pointing along d."""
    d = unit(d - n * (d @ n)); m.ball(1, p + d * L * .5, mat, tint, 1, squash=(w, L * .52, th), rot=np.stack([np.cross(d, n), d, n], 1) if np.linalg.det(np.stack([np.cross(d, n), d, n], 1)) > 0 else np.stack([np.cross(n, d), d, n], 1), bone=bone, solid=False)


def flower(m, surf, a, z, s, bone, k=5, tint=(1.6, 1.5, 1.3)):
    p, n = surf(a, z, .002); e = unit(np.cross(n, v(0, 0, 1))); f = np.cross(n, e)
    for i in range(k): q = i / k * 6.283 + .3; motif(m, p, n, e * math.cos(q) + f * math.sin(q), s, s * .34, tint, bone)
    m.ball(s * .22, p + n * .001, "finecloth", GOLDTHREAD, 1, bone=bone, solid=False)


def vine(m, surf, path, bone, leaf=.017, every=2, seed=1):
    r = rng(seed); path = np.array(path, float); t = np.linspace(0, len(path) - 1, len(path) * 5); sm = lambda c: (lambda q: np.convolve(np.pad(q, 3, mode='edge'), np.ones(7) / 7, 'valid'))(np.interp(t, range(len(path)), c)); a, z = sm(path[:, 0]), sm(path[:, 1]); pts = [surf(*q, .0014) for q in zip(a, z)]; stitch(m, pts, .0014, GOLDTHREAD, bone)
    for i in range(2, len(pts) - 1, every): d = pts[i + 1][0] - pts[i - 1][0]; s = 1 if (i // every) % 2 else -1; motif(m, pts[i][0], pts[i][1], d * .6 + np.cross(pts[i][1], d) * s, leaf * r.uniform(.8, 1.15), leaf * .30, np.array(GOLDTHREAD) * r.uniform(.85, 1.1), bone)


def staff(m, bone, at, axis):
    """Applewood staff: a twisted shaft, a crown of thorns round one apple, a brass sickle and a bell. Grip at y = 0."""
    t = Mesh(); y = np.linspace(-.42, .19, 30); r = rng(6); wob = lambda y, k: v(math.sin(y * 13 + k) * .012, y, math.cos(y * 11 + k * 1.7) * .010)
    core = np.array([wob(q, 0) * v(.6, 1, .6) for q in y]); t.tube(core, .0165 + .003 * np.sin(y * 40) + np.clip(y, 0, 1) * .03, 12, "finebark", APPLEWOOD, 4, .12, 2, flute=0)
    for k in range(3): p = np.array([core[i] + v(math.cos(q * 26 + k * 2.09), 0, math.sin(q * 26 + k * 2.09)) * (.0135 + max(0, q) * .03) for i, q in enumerate(y)]); t.tube(p, .0095 + .0025 * np.sin(y * 31 + k), 8, "finebark", np.array(APPLEWOOD) * (1.12, .86, 1.0)[k], 2, .16, k)
    C = v(-.004, .275, 0); R = .068
    for k, (a0, a1, rr, w) in enumerate(((-1.35, 3.6, R, .0085), (-1.8, -5.9, R * 1.02, .0078), (-1.5, 4.6, R * .93, .0055))):
        q = np.linspace(a0, a1, 26); p = np.array([C + v(math.cos(e) * rr * (1 + .05 * math.sin(e * 5 + k)), math.sin(e) * rr * (1 + .05 * math.cos(e * 4 + k)), .010 * math.sin(e * 3 + k * 2)) for e in q]); p[0] = p[0] * .3 + core[-1] * .7; t.tube(p, w * np.linspace(1.25, .35, 26), 7, "finebark", np.array(APPLEWOOD) * (.86, .7, 1.0)[k], 1, .14, k)
        for i in range(3, 25, 2): d = unit(p[i] - C) * r.choice([1, 1, 1, -.6]) + unit(p[min(i + 1, 25)] - p[i - 1]) * .6 + v(0, 0, r.normal(0, .4)); t.tube([p[i], p[i] + unit(d) * .010, p[i] + unit(d) * .021], [.0036, .002, .0003], 5, "finebark", np.array(APPLEWOOD) * .62, caps=False)
    nature.apple(t, C + v(0, .002, .004), .044, (1.30, .16, .15), sides=20)
    # sickle
    n = 22; inner, outer = [], []; O = C + v(.046, .012, .010)
    for i in range(n + 1): e = -1.75 + 3.35 * i / n; w = .021 * math.sin(math.pi * min(1, .12 + .88 * (1 - i / n))) ** .8; outer.append(O + v(math.cos(e) * .062, math.sin(e) * .062 + .008, 0)); inner.append(O + v(math.cos(e) * (.062 - w), math.sin(e) * (.062 - w) + .008, 0))
    for s in (1, -1):
        P = np.array(outer + inner) ; mid = (P[: n + 1] + P[n + 1:]) / 2 + v(0, 0, .0052 * s); Q = np.concatenate([P[: n + 1], mid, P[n + 1:]]); F = [f for j in (0, 1) for i in range(n) for f in ([j * (n + 1) + i, (j + 1) * (n + 1) + i, j * (n + 1) + i + 1], [j * (n + 1) + i + 1, (j + 1) * (n + 1) + i, (j + 1) * (n + 1) + i + 1])]; F = np.array(F); fn = np.cross(Q[F[:, 1]] - Q[F[:, 0]], Q[F[:, 2]] - Q[F[:, 0]]); flip = fn[:, 2] * s < 0; F[flip] = F[flip][:, ::-1]; fn[flip] *= -1
        t.add(Q[F].reshape(-1, 3), np.repeat(fn, 3, 0), Q[F].reshape(-1, 3)[:, :2] * 3, np.arange(len(F) * 3).reshape(-1, 3), "brass", BRASS)
    t.box((.034, .040, .026), C + v(.050, -.066, .002), euler(0, 0, -34), "brass", np.array(BRASS) * .9, .005); t.tube([core[-2] + v(-.02, 0, 0), C + v(.044, -.070, 0)], [.011, .010], 8, "brass", np.array(BRASS) * .8)
    for q in ((.040, -.060), (.060, -.074)): t.ball(.0042, C + v(q[0], q[1], .016), "brass", np.array(BRASS) * 1.05, 1)
    # bell on its own cord
    B = C + v(.082, -.105, .006); t.tube([C + v(.062, -.072, .004), B + v(0, .022, 0)], .0018, 5, "straw", (1.1, .8, .5)); m.merge(t, axis, at, bone=bone); b = Mesh(); b.lathe([(0, .022), (.007, .021), (.013, .014), (.0155, 0), (.0185, -.013), (.0235, -.021), (.0215, -.0215), (.015, -.014), (0, -.010)], 18, "brass", BRASS, B); b.ball(.0055, B + v(0, -.021, 0), "brass", np.array(BRASS) * .7, 1); b.tube([B + v(-.004, .022, 0), B + v(0, .029, 0), B + v(.004, .022, 0)], .0016, 5, "brass", BRASS); m.merge(b, axis, at, bone=bone + 1)
    l = Mesh()
    for p, d, w, c in ((C + v(-.050, .050, .01), v(-.5, .8, .25), .055, nature.GOLD), (C + v(-.066, .034, .012), v(-1, .15, .3), .060, nature.AMBER), (C + v(.012, .070, -.01), v(.35, 1, 0), .045, nature.ORANGE), (core[-3] + v(.02, 0, .012), v(.7, -.7, .4), .050, nature.AMBER)): d = unit(d); e = unit(np.cross(d, v(0, .1, 1))); l.card(p, e * w * .8, d * w, "leaf_single", c, .95, normal=unit(v(0, .4, 1)), bend=.008, seg=2)
    m.merge(l, axis, at, bone=bone); return axis @ B + at


def arms_witch():
    m, rig = Mesh(), Rig(); rig.bone("root", (0, 0, 0)); L, Rr = v(-.3, 0, -.5), v(.3, 0, -.5); rig.bone("armL", L, "root"); rig.bone("handL", L, "armL"); rig.bone("armR", Rr, "root"); rig.bone("handR", Rr, "armR"); hl = Hand(m, rig, "L", L, "handL", (.86, .54, .42), SKIN, .27, nails=NAILS); hr = Hand(m, rig, "R", Rr, "handR", (.86, .54, .42), SKIN, .24, nails=NAILS); shaft = .0185; grip = hr.palm(0, -.090) - v(0, shaft + .001, 0); HOLD = hr.grasp(grip, (1, 0, 0), shaft); rig.bone("staff", Rr + grip, "handR"); rig.bone("bell", Rr + grip, "staff")
    AL, AR, HL = rig["armL"], rig["armR"], rig["handL"]
    # Left: glove cuff, frayed cream lining and a wide embroidered navy sleeve.
    sleeve(m, L, HL, [(-.012, .0345), (.004, .0355), (.02, .035), (.045, .036), (.05, .032)], "fineleather", (.72, .45, .35), lump=.0015, uvs=1)
    for z in (-.004, .034): m.tube([L + v(math.sin(a) * .0372, math.cos(a) * .035, z) for a in np.linspace(0, 6.283, 25)], .0024, 5, "fineleather", (.56, .34, .27), bone=HL)
    sleeve(m, L, AL, [(.03, .030), (.12, .034)], "skin", SKIN, lump=.0008)
    surf = sleeve(m, L, AL, [(.052, .064), (.058, .069), (.075, .072), (.12, .077), (.18, .083), (.26, .092), (.36, .102), (.50, .112)], "finecloth", NAVY, 32, .0035, 1.0); sleeve(m, L, AL, [(.12, .040), (.056, .062), (.052, .066)], "finecloth", (.9, .74, .6), 28, .002)
    for i in range(46): a = i / 46 * 360; p, n = surf(a, .054, -.002); r = rng(i); m.tube([p + v(0, 0, .006), p + v(0, 0, -.004) + n * .002, p + v(0, 0, -.012 - r.random() * .008) + n * r.normal(.001, .003)], [.0016, .0018, .0006], 4, "finecloth", np.array((1.55, 1.3, 1.0)) * r.uniform(.85, 1.05), bone=AL, solid=False, caps=False)
    for z, w in ((.066, .0020), (.074, .0011)): stitch(m, [surf(a, z, .0012) for a in np.linspace(0, 360, 49)], w, GOLDTHREAD, AL)
    vine(m, surf, [(-70, .10), (-30, .13), (0, .105), (35, .14), (70, .11), (105, .14)], AL, .019, 2, 2); vine(m, surf, [(-80, .27), (-40, .20), (0, .235), (30, .19), (62, .24), (110, .21)], AL, .023, 2, 3); vine(m, surf, [(0, .235), (-15, .30), (12, .36)], AL, .022, 2, 4)
    for a, z, s in ((-18, .155), (40, .175), (78, .155), (-55, .215), (10, .29)) and ((-16, .158, .019), (44, .165, .021), (82, .175, .017), (-52, .165, .018), (14, .285, .022)): flower(m, surf, a, z, s, AL)
    for a, z in ((14, .195), (64, .285)): p, n = surf(a, z, .004); q = Mesh(); nature.apple(q, (0, 0, 0), .015, (1.25, .17, .16), sides=12); m.merge(q, frame(unit(v(.2, .1, -1) - n * (v(.2, .1, -1) @ n)), n) @ np.diag([1, 1, .45]), p, bone=AL)
    for pts in ([(.004, -.028), (.001, -.052), (.006, -.078), (.013, -.096)],): # gold sprig on the glove
        c = [hl.on_back(x, z, .0012) for x, z in np.array([np.array(pts[i]) * (1 - t) + np.array(pts[i + 1]) * t for i in range(3) for t in (0, .33, .66)] + [pts[-1]])]; c = [(p + L, n) for p, n in c]; stitch(m, c, .0012, GOLDTHREAD, HL)
        for i in range(1, 10): s = 1 if i % 2 else -1; d = unit(c[min(i + 1, 9)][0] - c[i - 1][0]); motif(m, c[i][0], c[i][1], d * .75 + np.cross(c[i][1], d) * s * (.9 if i < 9 else 0), .020, .0062, GOLDTHREAD, HL)
    # Right: long leather bracer with straps and buckle over a dark sleeve.
    sr = sleeve(m, Rr, AR, [(-.014, .035), (.0, .0365), (.03, .036), (.08, .041), (.15, .048), (.23, .053), (.25, .056), (.255, .050)], "fineleather", LEATHER, 26, .0016, 1.0); sleeve(m, Rr, AR, [(.24, .050), (.27, .062), (.36, .07), (.5, .078)], "finecloth", (.34, .30, .36), 26, .004)
    for z, w in ((.022, .010), (.112, .011), (.185, .012)):
        a = np.linspace(0, 2 * math.pi, 29); 
        for dz in (-w * .5, 0, w * .5): m.tube([Rr + (sr(math.degrees(q), z + dz, .0022)[0] - Rr) for q in a], w * .32, 5, "fineleather", np.array(LEATHER) * (.62 if dz == 0 else .5), bone=AR)
        p, n = sr(-28, z, .0065); f = frame(v(0, 0, 1), n); 
        for sx, sz, lx, lz in ((-1, 0, .003, .024), (1, 0, .003, .024), (0, -1, .020, .003), (0, 1, .020, .003)): e = unit(np.cross(n, v(0, 0, 1))); m.box((lx, lz, .003), p + e * sx * .009 + v(0, 0, 1) * sz * .011, np.stack([e, v(0, 0, 1), np.cross(e, v(0, 0, 1))], 1), "brass", BRASS, .0008, bone=AR)
    for i in range(14): p0, _ = sr(150 + 12 * (i % 2), .02 + i * .015, .003); p1, _ = sr(150 + 12 * ((i + 1) % 2), .02 + (i + 1) * .015, .003); m.tube([p0, p1], .0014, 4, "straw", (.9, .66, .42), bone=AR, solid=False)
    bell_at = staff(m, rig["staff"], Rr + grip, euler(0, 0, 90) * .80); rig.head[rig["bell"]] = bell_at + v(-.029, 0, 0); m.bake_ao(.10, 18, .85, ground=False)

    # Poses. Rotations are world-space targets for the arm and the hand; children are solved.
    def pose(la, lr, lh, ra, rr, rh, lf=OPEN, rf=None, sp=13):
        al, lh = straighten(euler(*lr), lh); ar, rh = straighten(euler(*rr), rh, 20, 0)
        return {"armL": (al, np.array(la) - L), "handL": (al.T @ lh,), "armR": (ar, np.array(ra) - Rr), "handR": (ar.T @ rh,), **{k: (q,) for k, q in hl.curl(lf, sp).items()}, **{k: (q,) for k, q in hr.curl(rf or HOLD).items()}}
    upL = euler(0, 0, -6) @ euler(70, 0, 0) @ euler(0, 0, 16); gripR = euler(8, 14, 6) @ euler(0, 0, -90); base = dict(la=(-.255, -.140, -.62), lr=(24, -50, 0), lh=upL, ra=(.462, -.215, -.56), rr=(30, 34, 0), rh=gripR); P = lambda **k: pose(**{**base, **k})
    def seq(*steps): d = {}; [d.setdefault(b, []).append((t, *q)) for t, p in steps for b, q in p.items()]; return d
    off = lambda p, *d: tuple(np.array(base[p]) + d); idle = P(); breathe = P(la=off("la", .002, -.006, .002), ra=off("ra", -.002, -.005, 0), rh=euler(1.2, 0, .8) @ gripR); rig.clip("idle", 3.2, seq((0, idle), (.5, breathe), (1, idle)), True)
    throwL = euler(0, 0, -8) @ euler(38, 0, 0) @ euler(0, 0, 4); T = 1 / 3
    rig.clip("primary", 3, seq((0, idle), (T, P(la=off("la", .02, -.02, .07), lh=euler(0, 0, -22) @ euler(88, 0, 0), lf=CLAW)), (.5, P(la=off("la", .075, .045, -.10), lh=throwL, sp=14)), (2 * T, P(la=off("la", .07, .035, -.085), lh=throwL, sp=12)), (1, idle)))
    rig.clip("secondary", 3, seq((0, idle), (T, P(la=off("la", .04, .05, -.05), lh=upL, sp=16)), (.5, P(la=off("la", .05, .01, .01), lh=euler(0, 0, -20) @ euler(80, 0, 0), lf=FIST)), (2 * T, P(la=off("la", .05, .0, .01), lh=euler(0, 0, -20) @ euler(80, 0, 0), lf=FIST)), (1, idle)))
    raise_, slam = P(ra=off("ra", -.06, .10, -.03), rh=euler(-14, 10, 10) @ euler(0, 0, -90), la=off("la", -.03, -.03, .04)), P(ra=off("ra", -.10, -.05, -.12), rh=euler(34, 10, 14) @ euler(0, 0, -90), la=off("la", .05, .03, -.05)); rig.clip("ability_0", 3, seq((0, idle), (T, raise_), (.5, slam), (2 * T, slam), (1, idle)))
    cross = P(ra=off("ra", -.16, .02, -.02), rh=euler(4, 12, 42) @ euler(0, 0, -90), la=off("la", .11, .02, .03), lh=euler(0, 0, -38) @ euler(80, 0, 0), sp=16); rig.clip("ability_1", 3, seq((0, idle), (T, P(la=off("la", -.05, -.04, .05), ra=off("ra", .04, -.05, .03))), (.5, cross), (2 * T, cross), (1, idle)))
    dip = P(la=off("la", -.04, -.15, .06), ra=off("ra", .03, -.13, .05), rh=euler(-30, 6, -8) @ euler(0, 0, -90), lf=CLAW); rig.clip("ability_2", 3, seq((0, idle), (T, dip), (2 * T, dip), (1, idle)))
    high = P(ra=off("ra", -.09, .15, -.05), rh=euler(-8, 0, 4) @ euler(0, 0, -90), la=off("la", .05, .09, -.02), sp=18); rig.clip("ability_3", 3, seq((0, idle), (T, P(ra=off("ra", 0, -.08, .02), la=off("la", 0, -.08, .02), lf=CLAW)), (.5, high), (2 * T, high), (1, idle)))
    low = P(la=off("la", -.02, -.42, .10), ra=off("ra", .02, -.45, .08), rh=euler(30, 10, 0) @ euler(0, 0, -90)); rig.clip("lowered", 1, seq((0, low), (1, low)), True); rig.clip("draw", 1, seq((0, low), (1, idle)))
    # Clips added for the common first-person set; the clips above are unchanged.
    rig.clip("sprint", .7, seq((0, P(la=off("la", 0, -.008, .002))), (.5, P(la=off("la", .004, -.014, .004), lh=upL)), (1, P(la=off("la", 0, -.008, .002)))), True)
    rig.clip("inspect", 3, seq((0, idle), (T, P(la=off("la", .05, .02, .02), lh=euler(0, 0, -30) @ euler(60, 0, 0))), (2 * T, P(la=off("la", 0, .04, 0), lh=euler(0, 0, -60) @ euler(40, 0, 0))), (1, idle)))
    rig.clip("hurt", .4, seq((0, idle), (.45, P(la=off("la", 0, .02, .06), lf=CLAW)), (1, idle)))
    rig.clip("interact", .8, seq((0, idle), (.5, P(la=off("la", .06, -.22, .04), lh=euler(0, 0, -20) @ euler(70, 0, 0))), (1, idle)))
    rig.clip("victory", 2, seq((0, idle), (.4, P(la=off("la", -.02, .12, -.02), lh=upL)), (.8, P(la=off("la", -.02, .12, -.02), lh=upL)), (1, idle)))
    return m, rig, {"muzzle": "handL"}


ASSETS = {"arms_witch": arms_witch}
