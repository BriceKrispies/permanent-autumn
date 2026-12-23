"""Rural architecture and farm props of Cider Hill."""
from pb import *
import nature

IVORY, WARMSTONE, OAK, DARKOAK, SLATE, CRIMSON = (1.56, 1.40, 1.20), (1.40, 1.22, 1.02), (.92, .60, .40), (.56, .36, .27), (.80, .76, .86), (1.08, .20, .17)
PLASTER = (1.58, 1.42, 1.18)
BRASS = (1.45, 1.0, .42)


def grid(m, corner, nx, ny, mat, tint, fn=None, thick=0, uvs=1.0, flip=False, **kw):
    """Bilinear patch through 4 corners (bl, br, tl, tr) displaced by fn(u, v)."""
    a, b, c, d = (np.array(q, float) for q in corner); U, V = np.meshgrid(np.linspace(0, 1, nx + 1), np.linspace(0, 1, ny + 1)); u, w = U.ravel()[:, None], V.ravel()[:, None]
    P = (a * (1 - u) + b * u) * (1 - w) + (c * (1 - u) + d * u) * w
    if fn is not None: P = P + fn(u, w)
    s = nx + 1; F = [q for j in range(ny) for i in range(nx) for q in ([j * s + i, j * s + i + 1, j * s + i + s], [j * s + i + 1, j * s + i + s + 1, j * s + i + s])]; F = np.array(F)
    if flip: F = F[:, ::-1]
    N = np.zeros_like(P); fn_ = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); [np.add.at(N, F[:, i], fn_) for i in range(3)]; N = unit(N); W, H = np.linalg.norm(b - a), np.linalg.norm(c - a); uv = np.concatenate([u * W, w * H], 1) * uvs
    m.add(P, N, uv, F, mat, tint, **kw)
    if thick:
        m.add(P - N * thick, -N, uv, F[:, ::-1], mat, np.array(tint) * .55, **kw)
        for ring in (range(s), range(ny * s, (ny + 1) * s), range(0, (ny + 1) * s, s), range(nx, (ny + 1) * s, s)):
            r = list(ring); A, B = P[r], P[r] - N[r] * thick; k = len(r); q = np.concatenate([A, B]); f = [t for i in range(k - 1) for t in ([i, i + 1, i + k], [i + 1, i + 1 + k, i + k])]; e = np.cross(q[1] - q[0], q[k] - q[0]); out = q.mean(0) - P.mean(0)
            if e @ out < 0: f = [t[::-1] for t in f]; e = -e
            m.add(q, np.tile(e, (2 * k, 1)), np.concatenate([uv[r], uv[r] + [0, thick]]), f, mat, np.array(tint) * .75, **kw)


def roof(m, W, D, y, rise, r, tint=SLATE, over=.55, sag=.22, mat="shingles", ridge_=True):
    """Gable roof with the ridge along X, a sagging ridge, flared eaves and proud barge boards."""
    w, d = W / 2 + over, D / 2 + over * .8; ey = y - rise * over * .8 / (D / 2) * .75
    for s in (1, -1):
        c = [(-w, ey, s * d), (w, ey, s * d), (-w, y + rise, 0), (w, y + rise, 0)]
        f = lambda u, v_: np.concatenate([0 * u, -sag * 4 * u * (1 - u) * v_ - .26 * np.sin(v_ * math.pi) + .03 * np.sin(u * 19 + s) * (1 - v_), 0 * u], 1); grid(m, c, 12, 7, mat, tint, f, .13, 1.0, flip=s < 0)
        for e in (-1, 1):
            q = [v(e * (w - .05), ey + (y + rise - ey) * t - .26 * math.sin(t * math.pi) - .02, s * d * (1 - t)) for t in np.linspace(0, 1, 5)]
            for i in range(4): m.beam(q[i], q[i + 1] + (q[i + 1] - q[i]) * .06, .16, .22, tint=DARKOAK, wob=.01)
    if ridge_:
        for i in range(9): u = (i + .5) / 9; m.box((2 * w / 9 * 1.04, .16, .34), (-w + 2 * w * u, y + rise + .05 - sag * 4 * u * (1 - u), 0), euler(r.normal(0, 3), 0, r.normal(0, 2)), mat, np.array(tint) * r.uniform(.85, 1.1), .04, uv="box")


def window(m, at, face, r, w=.62, h=.86, shutters=True, box=True, glow=True, shutter=(.52, .30, .26)):
    R = euler(0, face, 0); t = Mesh(); t.box((w, h, .1), (0, 0, 0), mat="glow" if glow and r.random() < .55 else "canvas", tint=(1.0, .66, .26) if glow else (.2, .22, .3), bevel=0)
    for x in (-w / 2, w / 2): t.box((.09, h + .16, .2), (x, 0, .05), tint=DARKOAK)
    for y in (-h / 2, h / 2): t.box((w + .22, .1, .24), (0, y, .06), tint=DARKOAK)
    t.box((.045, h, .13), (0, 0, .04), tint=DARKOAK, bevel=0); t.box((w, .045, .13), (0, .05, .04), tint=DARKOAK, bevel=0)
    if shutters:
        for s in (-1, 1): t.box((w * .5, h + .04, .06), (s * (w * .78 + .02), 0, .09), euler(0, s * r.uniform(-24, -4), r.normal(0, 1.5)), tint=np.array(shutter) * r.uniform(.9, 1.15))
    if box:
        t.box((w + .2, .2, .24), (0, -h / 2 - .2, .2), tint=OAK)
        for i in range(5): t.card((-w / 2 + w * i / 4, -h / 2 - .16, .22 + r.normal(0, .03)), (.34, 0, r.normal(0, .1)), (0, .32, .08), "leaf_oval" if i % 2 else "leaf_maple", nature.SCARLET if i % 2 else nature.GOLD, .95, normal=unit(v(0, .6, 1)))
    m.merge(t, R, at)


def door(m, at, face, r, w=1.05, h=2.0, tint=(.60, .24, .19)):
    t = Mesh(); t.box((w, h, .1), (0, h / 2, 0), tint=tint, bevel=.02)
    for x in (-w / 2 - .06, w / 2 + .06): t.box((.17, h + .2, .24), (x, h / 2, .04), tint=DARKOAK, wob=.01)
    t.box((w + .5, .2, .3), (0, h + .12, .06), tint=DARKOAK, wob=.01)
    for y in (.4, 1.55): t.box((w * .8, .07, .03), (-.05, y, .065), mat="metal", tint=(.5, .46, .5), bevel=0)
    t.ball(.05, (w * .34, h * .48, .09), "brass", BRASS, 1); t.box((w + .5, .16, .55), (0, .02, .3), mat="rock", tint=IVORY, wob=.02); m.merge(t, euler(0, face, 0), at)


def banner(m, at, face, w=.6, h=1.7, tint=CRIMSON):
    t = Mesh(); t.beam((-w * .65, 0, .12), (w * .65, 0, .12), .06, tint=DARKOAK, bevel=.01); f = lambda u, q: np.concatenate([0 * u, 0 * u, .05 * np.sin(q * 7 + u * 3)], 1); grid(t, [(-w / 2, -h, .12), (w / 2, -h, .12), (-w / 2, 0, .12), (w / 2, 0, .12)], 5, 8, "cloth", tint, f, .015, solid=False)
    for s in (-1, 1): grid(t, [(s * w * .44 - .02, -h * .97, .15), (s * w * .44 + .02, -h * .97, .15), (s * w * .44 - .02, 0, .15), (s * w * .44 + .02, 0, .15)], 1, 8, "cloth", (1.4, 1.1, .6), lambda u, q: np.concatenate([0 * u, 0 * u, .05 * np.sin(q * 7 + s * 1.5 + 1.5)], 1), solid=False)
    for i in range(6): a = i * math.pi / 3; t.ball(w * .13, (math.sin(a) * w * .17, -h * .48 + math.cos(a) * w * .17, .15), "cloth", (1.5, 1.3, 1.0), 1, squash=(.62, 1, .16), rot=euler(0, 0, -60 * i), solid=False)
    m.merge(t, euler(0, face, 0), at)


def timber(m, W, y0, y1, z, face, r, bays=4, t=.17, brace=True):
    """Exposed frame on one wall: sills, posts and crossed braces, all slightly out of true."""
    q = Mesh(); H = y1 - y0
    for y in (y0 + t / 2, y1 - t / 2): q.beam((-W / 2 - .05, y + r.normal(0, .02), z), (W / 2 + .05, y + r.normal(0, .02), z), t, .2, tint=DARKOAK, wob=.012, cuts=2)
    xs = np.linspace(-W / 2 + .08, W / 2 - .08, bays + 1)
    for x in xs: q.beam((x + r.normal(0, .02), y0, z), (x + r.normal(0, .02), y1, z), t, .2, tint=np.array(DARKOAK) * r.uniform(.85, 1.15), wob=.012)
    if brace:
        for i in (0, bays - 1): a, b = (xs[i], xs[i + 1]) if i == 0 else (xs[i + 1], xs[i]); q.beam((a, y0 + .1, z - .015), (b, y1 - .1, z - .015), t * .85, .18, tint=DARKOAK, wob=.01)
    m.merge(q, euler(0, face, 0))


def quoin(m, x, z, h, r, tint=IVORY, s=.42):
    y = 0
    while y < h - .1: k = r.uniform(.26, .36); f = r.random() < .5; m.box((s * (1.25 if f else .85), k * .96, s * (.85 if f else 1.25)), (x, y + k / 2, z), euler(0, r.normal(0, 2), 0), "rock", np.array(tint) * r.uniform(.85, 1.06), .035, .012, int(y * 50)); y += k


def chimney(m, x, z, y0, y1, r, w=.72):
    y = y0
    while y < y1: k = r.uniform(.24, .32); m.box((w * r.uniform(.96, 1.04), k * .97, w * r.uniform(.96, 1.04)), (x, y + k / 2, z), euler(0, r.normal(0, 2.5), 0), "masonry", np.array(IVORY) * r.uniform(.8, 1.0), .03); y += k
    m.box((w * 1.25, .16, w * 1.25), (x, y + .06, z), mat="rock", tint=WARMSTONE, wob=.015)
    for s in (-1, 1): m.lathe([(.12, 0), (.14, .06), (.11, .34), (.08, .34), (.08, .1)], 8, "canvas", (1.1, .56, .38), (x + s * .16, y + .12, z))


def house(seed, W=6.6, D=5.0, H1=2.4, H2=2.2, rise=3.2, jetty=.28, tint=SLATE, bays=4, sign=True):
    r = rng(seed); m = Mesh(); m.box((W, H1 + .5, D), (0, H1 / 2 - .25, 0), mat="masonry", tint=IVORY, bevel=.04)
    for x in (-W / 2, W / 2):
        for z in (-D / 2, D / 2): quoin(m, x, z, H1, r)
    W2, D2 = W + jetty, D + jetty * 2; m.box((W2, H2, D2), (0, H1 + H2 / 2, 0), mat="plaster", tint=PLASTER, bevel=0)
    for z, f in ((D2 / 2 + .02, 0), (D2 / 2 + .02, 180)): timber(m, W2, H1, H1 + H2, z, f, r, bays)
    for f in (90, 270): timber(m, D2, H1, H1 + H2, W2 / 2 + .02, f, r, 3)
    for i in range(9): x = -W / 2 + W * i / 8; [m.box((.16, .18, .6), (x, H1 - .06, s * (D / 2 + .12)), tint=DARKOAK) for s in (-1, 1)]
    top = H1 + H2
    for s in (-1, 1): # gable triangles
        P = v(0, 0, 0) + [[s * W2 / 2, top, D2 / 2], [s * W2 / 2, top, -D2 / 2], [s * W2 / 2, top + rise * .97, 0]]; m.add(P, np.tile([s, 0, 0], (3, 1)), P[:, [2, 1]], [[0, 1, 2]] if s > 0 else [[1, 0, 2]], "plaster", PLASTER); x = s * (W2 / 2 + .03); m.beam((x, top, 0), (x, top + rise * .93, 0), .17, .16, tint=DARKOAK)
        for z in (-1, 1): m.beam((x, top + .05, z * D2 * .42), (x, top + rise * .52, 0), .15, .14, tint=DARKOAK)
        window(m, v(s * (W2 / 2 + .02), top + rise * .3, 0) + v(0, 0, .0), 90 * s, r, .46, .6, False, False)
    roof(m, W2, D2, top, rise, r, tint); chimney(m, W * .3, -D * .18, top + rise * .25, top + rise + .75, r)
    door(m, (-W * .12, 0, D / 2 + .03), 0, r); window(m, (W * .27, H1 * .54, D / 2 + .03), 0, r); window(m, (-W * .36, H1 * .54, D / 2 + .03), 0, r, .5, .7)
    for x in (-.28, .28): window(m, (W * x, H1 + H2 * .5, D2 / 2 + .06), 0, r)
    window(m, (0, H1 + H2 * .5, -D2 / 2 - .06), 180, r); window(m, (W * .25, H1 * .5, -D / 2 - .03), 180, r)
    for s in (-1, 1): window(m, (s * (W2 / 2 + .06), H1 + H2 * .5, D * .02), 90 * s, r)
    if sign: q = v(W * .06, H1 - .05, D / 2 + .3); m.beam(q, q + v(0, 0, .95), .08, mat="metal", tint=(.4, .36, .38), bevel=0); m.box((.05, .5, .66), q + v(0, -.42, .6), tint=OAK); m.ball(.13, q + v(.04, -.42, .6), "brass", BRASS, 1, squash=(.4, 1, 1))
    banner(m, (W * .47, H1 + H2 * .98, D2 / 2 + .1), 0, .5, 1.6); iv = nature.ivy(seed, 1.8, 1.7, nature.RED); m.merge(iv, np.eye(3), (-W * .43, H1 * .8, D / 2 + .06)); m.merge(iv, euler(0, 90, 0), (W / 2 + .06, H1 * .75, -D * .2)); m.paint(dirt_gradient(1.0)); return m.bake_ao(1.5, 16)


def barn(seed=9):
    r = rng(seed); m = Mesh(); W, D, H = 9.4, 7.0, 3.3; m.box((W, 1.2, D), (0, .3, 0), mat="masonry", tint=IVORY); m.box((W - .15, H, D - .15), (0, .9 + H / 2, 0), mat="wood", tint=(1.0, .36, .27), bevel=0); top = .9 + H
    for f, L, z in ((0, W, D / 2), (180, W, D / 2), (90, D, W / 2), (270, D, W / 2)): timber(m, L, .9, top, z, f, r, 5 if L == W else 4)
    for s in (-1, 1): P = np.array([[s * W / 2, top, D / 2], [s * W / 2, top, -D / 2], [s * W / 2, top + 3.6, 0]]); m.add(P, np.tile([s, 0, 0], (3, 1)), P[:, [2, 1]], [[0, 1, 2]] if s > 0 else [[1, 0, 2]], "wood", (1.0, .36, .27)); window(m, (s * (W / 2 + .03), top + 1.1, 0), 90 * s, r, .8, .9, True, False)
    roof(m, W, D, top, 3.7, r, (.92, .74, .62), .7, .35)
    for s in (-1, 1): t = Mesh(); t.box((1.5, 2.9, .12), (0, 1.45, 0), tint=(.86, .30, .23)); t.beam((-.66, .15, .09), (.66, 2.75, .09), .15, .06, tint=PLASTER); [t.box((1.5, .16, .08), (0, y, .09), tint=PLASTER) for y in (.12, 2.78)]; m.merge(t, euler(0, -s * 14, 0), (s * .8, .02, D / 2 + .2))
    for i in range(7): m.merge(haybale(i), euler(0, r.uniform(-20, 20), 0), (-3.4 + (i % 4) * 1.0 - (i > 3) * .1, .66 * (i > 3), D / 2 + 1.0))
    m.paint(dirt_gradient(1.2)); return m.bake_ao(1.6, 16)


def windmill():
    r = rng(5); m = Mesh(); prof = [(5.9, -.8), (5.75, 0), (5.45, 1.0), (5.0, 3.6), (4.72, 5.4), (4.62, 5.8), (4.3, 8.0), (3.95, 11.0), (3.7, 14.2), (3.78, 14.5)]; c = [np.array(IVORY) * k for k in (.62, .7, .86, .97, 1, 1, 1, 1, 1, .9)]; m.lathe(prof, 40, "plaster", c, uscale=34, lump=lambda a, i: 1 + .008 * np.sin(5 * a + i) + .006 * np.sin(11 * a - i))
    rad = lambda y: float(np.interp(y, [p[1] for p in prof], [p[0] for p in prof]))
    for i in range(34): a = i / 34 * 6.283; m.box((1.1, r.uniform(.5, .75), .5), (math.sin(a) * 5.8, .22, math.cos(a) * 5.8), euler(0, math.degrees(a) + r.normal(0, 3), 0), "rock", np.array(IVORY) * r.uniform(.74, .95), .06, .03, i)
    for i in range(120): # protruding ashlar
        a, y = r.uniform(0, 6.283), r.uniform(1, 13.6); q = rad(y); m.box((r.uniform(.5, .95), r.uniform(.24, .38), .14), (math.sin(a) * q, y, math.cos(a) * q), euler(-5, math.degrees(a), 0), "rock", np.array(IVORY) * r.uniform(.82, 1.05), .04, .012, i)
    G = 5.9; k = 26; R0, R1 = rad(G) - .1, 7.0
    for i in range(k):
        a, b = i / k * 6.283, (i + 1) / k * 6.283; am = (a + b) / 2; A, B, C = v(math.sin(a), 0, math.cos(a)), v(math.sin(b), 0, math.cos(b)), v(math.sin(am), 0, math.cos(am)); up = v(0, 1, 0)
        for j in range(3): q0, q1 = R0 + (R1 - R0) * j / 3 + .03, R0 + (R1 - R0) * (j + 1) / 3; w_ = 2 * math.sin(math.pi / k) * (q0 + q1) / 2 * 1.02; m.box((w_, .1, q1 - q0), C * (q0 + q1) / 2 + up * (G + r.normal(0, .012)), euler(0, math.degrees(am), 0), tint=np.array(OAK) * r.uniform(.72, 1.0), bevel=.015)
        m.beam(A * (R0 + .02) + up * (G - 1.5), A * (R1 - .25) + up * (G - .1), .2, .2, tint=DARKOAK); m.beam(A * R0 + up * (G - .16), A * (R1 + .12) + up * (G - .16), .2, .24, tint=DARKOAK); m.beam(A * (R1 - .12) + up * G, A * (R1 - .1) + up * (G + 1.12), .14, tint=DARKOAK, wob=.01); m.beam(A * (R1 - .11) + up * (G + 1.08), B * (R1 - .11) + up * (G + 1.08 + r.normal(0, .02)), .14, .12, tint=OAK)
        m.beam(A * (R1 - .11) + up * (G + .58), B * (R1 - .11) + up * (G + .58), .09, .07, tint=OAK); m.beam(A * (R1 - .11) + up * (G + .1), B * (R1 - .11) + up * (G + 1.0), .07, .05, tint=DARKOAK, bevel=.01)
    for a, y in ((0, 9.4), (38, 8.6), (-40, 11.6), (95, 9), (180, 10), (-100, 8.8), (24, 12.2)): q = math.radians(a); window(m, (math.sin(q) * (rad(y) + .02), y, math.cos(q) * (rad(y) + .02)), a, r, .6, 1.0, a in (0, 180), False)
    for a, y in ((-32, 3.4), (34, 3.2), (150, 3), (-120, 3.4)): q = math.radians(a); window(m, (math.sin(q) * (rad(y) + .02), y, math.cos(q) * (rad(y) + .02)), a, r, .7, .9)
    door(m, (0, 0, 5.62), 0, r, 1.5, 2.6); door(m, (0, G + .05, rad(G) + .05), 0, r, 1.0, 1.9); banner(m, (1.9, 5.3, 4.62), 22, 1.05, 3.3); banner(m, (-2.1, 5.3, 4.55), -25, 1.05, 3.0)
    m.lathe([(4.15, 14.3), (4.3, 14.55), (4.3, 14.85), (4.05, 14.95)], 32, "wood", DARKOAK); m.lathe([(4.35, 14.85), (4.1, 15.5), (3.4, 16.8), (2.35, 18.0), (1.1, 18.9), (.25, 19.4), (.12, 20.2), (0, 20.9)], 30, "shingles", [np.array((.62, .46, .50)) * q for q in (.7, .9, 1, 1.05, 1.1, 1.1, 1, 1)], uscale=26, lump=lambda a, i: 1 + .012 * np.sin(9 * a + i * 2)); m.ball(.24, (0, 20.5, 0), "brass", BRASS, 2)
    m.box((1.9, 1.9, 2.6), (0, 15.6, 3.6), tint=DARKOAK, bevel=.1); m.box((2.3, .2, 3.0), (0, 16.6, 3.6), mat="shingles", tint=(.62, .46, .50)); m.tube([(0, 15.4, 4.4), (0, 15.4, 5.7)], [.42, .36], 12, "wood", DARKOAK)
    for s in (-1, 1): m.beam((s * 1.2, 15.2, -3.6), (s * .35, G + 1.2, -7.6), .24, tint=DARKOAK)
    m.beam((0, 15.2, -3.4), (0, G + .6, -8.2), .32, tint=DARKOAK)
    for a, y in ((60, 1.6), (-70, 1.9), (130, 1.5), (200, 1.8), (-22, 1.5)): q = math.radians(a); m.merge(nature.ivy(int(y * 10 + a), 2.6, 2.3, nature.RED if a > 0 else nature.ORANGE), euler(0, a, 0), (math.sin(q) * (rad(y) + .08), y, math.cos(q) * (rad(y) + .08)))
    m.paint(dirt_gradient(2.2)); return m.bake_ao(2.0, 18)


def sails():
    """Turns about Z at the origin; the hub sits at the end of the windshaft."""
    r = rng(8); m = Mesh(); m.tube([(0, 0, -.35), (0, 0, .5)], [.62, .5], 14, "wood", DARKOAK); m.ball(.36, (0, 0, .5), "brass", BRASS, 2, squash=(1, 1, .7)); L = 9.6
    for i in range(4):
        t = Mesh(); t.beam((0, 0, .12), (0, L, .12), .30, .26, tint=OAK, taper=.55); x0, x1 = .12, 2.15; y0 = 1.9
        f = lambda u, q: np.concatenate([.05 * np.sin(q * 9), 0 * u, .34 * np.sin(u * math.pi) * (.6 + .4 * np.sin(q * math.pi)) + .12 * u + .03 * np.sin(q * 22)], 1); grid(t, [(x0, y0, .16), (x1, y0 + .1, .16), (x0, L - .1, .16), (x1 * .92, L - .35, .16)], 7, 18, "cloth", (1.42, .40, .24), f, .03, solid=False)
        for j in range(9): y = y0 + (L - y0 - .3) * j / 8; t.beam((-.5, y, .1), (x1 + .1, y + r.normal(0, .04), .34), .085, .07, tint=DARKOAK, bevel=.01)
        for x in (x1, x1 * .5, -.45): t.beam((x, y0 - .05, .12 + .1 * (x > 0)), (x * .95, L - .25, .12 + .1 * (x > 0)), .085, .07, tint=DARKOAK, bevel=.01)
        m.merge(t, euler(0, 0, 90 * i), (0, 0, 0))
    return m.bake_ao(.8, 14, ground=False)


def bridge():
    """Hump bridge along X. Deck crown 1.05 above the banks, arch springing from below the water line."""
    r = rng(12); m = Mesh(); L, W = 6.6, 1.95; top = lambda x: 1.05 * (1 - max(0, (abs(x) - 2.6) / 4.0)); arch = lambda x: -2.6 + 3.15 * math.sqrt(max(0, 1 - (x / 3.5) ** 2)); xs = np.linspace(-L, L, 45)
    for s in (-1, 1):
        for i in range(44):
            a, b = xs[i], xs[i + 1]; ya, yb = (arch(q) if abs(q) < 3.5 else -2.8 for q in (a, b)); ta, tb = top(a) + .1, top(b) + .1; P = np.array([[a, ya, s * W], [b, yb, s * W], [a, ta, s * W], [b, tb, s * W]]); m.add(P, np.tile([0, 0, s], (4, 1)), P[:, :2], [[0, 1, 2], [1, 3, 2]] if s > 0 else [[1, 0, 2], [3, 1, 2]], "masonry", IVORY)
        for i in range(15): t = (i + .5) / 15 * math.pi; q = v(-math.cos(t) * 3.72, -2.6 + math.sin(t) * 3.36, s * (W + .03)); m.box((.73, .6, .3), q, euler(0, 0, 90 - math.degrees(t) + r.normal(0, 2)), "rock", np.array(IVORY) * r.uniform(.84, 1.05), .05, .012, i)
        x = -L
        while x < L - .1: # parapet of separate blocks
            k = r.uniform(.6, .95); xm = min(x + k / 2, L - .2); sl = math.degrees(math.atan2(top(xm + .3) - top(xm - .3), .6))
            for j, h in ((0, .46), (1, .42)): m.box((k * .97, h, .42 + .04 * (j == 1)), (xm + (.2 if j else 0), top(xm) + .2 + j * .45, s * (W - .2)), euler(r.normal(0, 1), r.normal(0, 2), sl + r.normal(0, 1)), "rock", np.array(IVORY) * r.uniform(.82, 1.06), .06, .02, int(x * 10) + j)
            x += k
        for x in (-L, L): m.box((.8, 1.7, .8), (x, .55, s * (W - .15)), euler(0, r.normal(0, 4), 0), "rock", IVORY, .08, .03, int(x)); m.box((1.0, .22, 1.0), (x, 1.48, s * (W - .15)), mat="rock", tint=np.array(IVORY) * 1.04, wob=.02)
    n = 24; t = np.linspace(0, math.pi, n + 1); P = np.array([[-math.cos(q) * 3.5, -2.6 + math.sin(q) * 3.15, z] for q in t for z in (-W, W)]); N = np.array([[math.cos(q), -math.sin(q), 0] for q in t for _ in (0, 1)]); U = np.array([[z, q * 3.3] for q in t for z in (-W, W)]); F = [f for i in range(n) for f in ([2 * i, 2 * i + 2, 2 * i + 1], [2 * i + 1, 2 * i + 2, 2 * i + 3])]; m.add(P, N, U, [f[::-1] for f in F], "masonry", np.array(IVORY) * .8)
    P = np.array([[x, top(x) + .02, z] for x in xs for z in (-W, W)]); F = [f for i in range(44) for f in ([2 * i, 2 * i + 1, 2 * i + 2], [2 * i + 1, 2 * i + 3, 2 * i + 2])]; m.add(P, np.tile([0, 1, 0], (len(P), 1)), P[:, [0, 2]], F, "cobble", (1.6, 1.42, 1.22)); m.paint(lambda P, N: 1 - (1 - v(.55, .58, .48)) * np.clip((-.6 - P[:, 1:2]) / 1.2, 0, 1))
    for s, xs_ in ((1, (-3.4, 4.9)), (-1, (-4.4, 2.4))):
        for x in xs_: m.merge(nature.ivy(int(x * 7), 2.0, .9, nature.ORANGE if x < 0 else nature.RED), euler(0, 0 if s > 0 else 180, 0), (x, top(x) - .1, s * (W + .06)))
    return m.bake_ao(1.2, 16, ground=False)


def wall(seed, L=2.0, H=1.0, D=.5, tint=IVORY, cap=True):
    r = rng(seed); m = Mesh(); y = -.25; j = 0
    while y < H - .12:
        h = r.uniform(.27, .38); x = -L / 2 - (j % 2) * .22
        while x < L / 2 - .08: k = r.uniform(.42, .78); xm = x + k / 2; m.box((k * .97, h * .96, D * r.uniform(.88, 1.08)), (xm, y + h / 2, r.normal(0, .015)), euler(r.normal(0, 1.5), r.normal(0, 3), r.normal(0, 1.5)), "rock", np.array(tint) * r.uniform(.78, 1.06) * (1 + r.normal(0, .025, 3)), .055, .025, int(x * 31) + j * 7); x += k
        y += h; j += 1
    if cap:
        x = -L / 2
        while x < L / 2 - .1: k = r.uniform(.5, .85); m.box((k * .96, .2, D * 1.2), (x + k / 2, y + .08, r.normal(0, .02)), euler(r.normal(0, 2), r.normal(0, 3), r.normal(0, 2)), "rock", np.array(tint) * r.uniform(.92, 1.08), .05, .025, int(x * 13)); x += k
    m.paint(dirt_gradient(.5, (.7, .66, .5))); return m.bake_ao(.5, 12)


def fence(seed):
    r = rng(seed); m = Mesh(); L = 2.5
    for x in (-L / 2, 0): m.beam((x, -.3, 0), (x + r.normal(0, .03), 1.2 + r.normal(0, .06), r.normal(0, .03)), .17, .16, tint=np.array(OAK) * .8, wob=.02, bevel=.03, cuts=1)
    for y in (.38, .72, 1.03): m.beam((-L / 2 - .08, y + r.normal(0, .05), .1), (L / 2 + .08, y + r.normal(0, .05), .1), .13, .07, tint=np.array(OAK) * r.uniform(.75, 1.0), wob=.02, cuts=2)
    return m.bake_ao(.4, 10)


def crate(apples=True):
    r = rng(3); m = Mesh(); W, H, D = .84, .56, .62
    for x in (-1, 1):
        for z in (-1, 1): m.box((.08, H + .04, .08), (x * (W / 2 - .02), H / 2, z * (D / 2 - .02)), tint=DARKOAK)
    for i in range(4):
        y = .08 + i * .138
        for s in (-1, 1): m.box((W, .118, .035), (0, y, s * D / 2), euler(0, 0, r.normal(0, .8)), tint=np.array(OAK) * r.uniform(.8, 1.1), bevel=.01); m.box((.035, .118, D), (s * W / 2, y, 0), euler(r.normal(0, .8), 0, 0), tint=np.array(OAK) * r.uniform(.8, 1.1), bevel=.01)
    m.box((W - .05, .04, D - .05), (0, .04 if not apples else .34, 0), tint=np.array(DARKOAK) * (.6 if apples else 1), bevel=0)
    if apples:
        for i in range(34): x, z = r.uniform(-.34, .34), r.uniform(-.23, .23); nature.apple(m, (x, .46 + .13 * (1 - (x / .4) ** 2) * (1 - (z / .3) ** 2) * r.uniform(.4, 1.1), z), .072, np.array((1.12, .17, .15)) * r.uniform(.85, 1.15), sides=8)
    return m.bake_ao(.4, 12)


def barrel():
    m = Mesh(); y = np.linspace(0, .95, 9); m.lathe(np.stack([.30 + .065 * np.sin(y / .95 * math.pi), y], 1), 18, "wood", OAK, uscale=2, lump=lambda a, i: 1 - .025 * np.abs(np.sin(9 * a)) ** 8); m.lathe([(.29, .9), (0, .9)], 18, "wood", np.array(OAK) * .8)
    for q in (.1, .3, .66, .86): k = .304 + .065 * math.sin(q / .95 * math.pi); m.lathe([(k, q - .025), (k + .014, q - .02), (k + .014, q + .02), (k, q + .025)], 18, "metal", (.62, .52, .5))
    return m.bake_ao(.5, 12)


def haybale(seed=1):
    r = rng(seed); m = Mesh(); m.box((1.4, .66, .86), (0, .33, 0), mat="straw", tint=(1.6, 1.2, .56), bevel=.09, wob=.05, seed=seed, cuts=2)
    for x in (-.36, .36): m.box((.05, .7, .9), (x, .33, 0), mat="wood", tint=(.7, .46, .28), bevel=.01)
    for i in range(14): a = r.random() * 6.28; s = r.choice([-1, 1]); m.card((r.uniform(-.6, .6), .62, s * .42), (.5, 0, 0), (0, -.4, s * .1), "straw_fringe", (1.5, 1.15, .55), .9, normal=v(0, .5, s), uv=(0, 0, .4, .6))
    return m.bake_ao(.5, 12)


def haystack():
    r = rng(4); m = Mesh(); m.lathe([(1.42, -.1), (1.55, .3), (1.5, .9), (1.2, 1.6), (.7, 2.2), (.25, 2.55), (0, 2.65)], 18, "straw", [np.array((1.6, 1.2, .56)) * q for q in (.6, .75, .9, 1, 1.05, 1.1, 1.1)], uscale=6, lump=lambda a, i: 1 + .05 * np.sin(4 * a + i) + .03 * np.sin(9 * a)); m.beam((0, 2.3, 0), (.04, 3.1, .02), .09, tint=DARKOAK)
    for j, (y, q) in enumerate(((.55, 1.6), (1.15, 1.45), (1.75, 1.12), (2.3, .66))):
        for i in range(13): a = i / 13 * 6.283 + j; d = v(math.sin(a), 0, math.cos(a)); m.card(d * q * .93 + v(0, y + .2, 0), v(d[2], 0, -d[0]) * .95, v(0, -.8, 0) + d * .16, "straw_fringe", np.array((1.6, 1.2, .56)) * r.uniform(.85, 1.1), (1, .8), normal=unit(d + v(0, .5, 0)))
    return m.bake_ao(.8, 12)


def wheel(R=.62, k=8):
    m = Mesh(); n = 18
    for i in range(n): a, b = i / n * 6.283, (i + 1) / n * 6.283; m.beam((0, math.sin(a) * R, math.cos(a) * R), (0, math.sin(b) * R, math.cos(b) * R), .09, .1, tint=OAK, bevel=.01)
    for i in range(k): a = i / k * 6.283; m.beam((0, 0, 0), (0, math.sin(a) * R, math.cos(a) * R), .055, tint=DARKOAK, bevel=.01)
    m.tube([(-.13, 0, 0), (.13, 0, 0)], .11, 8, "wood", DARKOAK); return m


def cart():
    r = rng(6); m = Mesh(); m.box((1.25, .08, 2.2), (0, .72, 0), tint=OAK)
    for s in (-1, 1): m.box((.06, .42, 2.2), (s * .64, .96, 0), euler(0, 0, -s * 9), tint=(.86, .36, .26)); m.merge(wheel(), np.eye(3), (s * .82, .62, -.15)); m.beam((s * .42, .7, 1.0), (s * .4, .34, 2.6), .1, tint=OAK, wob=.01)
    m.box((1.25, .42, .06), (0, .96, -1.1), tint=(.86, .36, .26)); m.beam((-.9, .62, -.15), (.9, .62, -.15), .1, tint=DARKOAK)
    for i in range(9): m.merge(nature.pumpkin(i, r.uniform(.2, .34)), euler(r.uniform(-20, 20), r.uniform(0, 360), 0), (r.uniform(-.38, .38), .76 + .22 * (i > 5), -.85 + .22 * i))
    for i in range(10): m.card((r.uniform(-.5, .5), .9, r.uniform(-.9, .9)), (.9, 0, .2), (0, .5, 0), "straw_fringe", (1.5, 1.15, .55), .9, normal=v(0, 1, .3), uv=(0, 1, 1, 0))
    return m.bake_ao(.8, 14)


def well():
    r = rng(7); m = Mesh()
    for j in range(4):
        for i in range(11): a = (i + .5 * (j % 2)) / 11 * 6.283; m.box((.52, .25, .34), (math.sin(a) * .82, .1 + j * .25, math.cos(a) * .82), euler(0, math.degrees(a), 0), "rock", np.array(IVORY) * r.uniform(.8, 1.05), .05, .02, i + j * 11)
    m.lathe([(.66, .5), (0, .5)], 14, "canvas", (.10, .16, .22))
    for s in (-1, 1): m.beam((s * .86, 0, 0), (s * .8, 2.2, 0), .16, tint=DARKOAK, wob=.015)
    roof(m, 1.7, 1.3, 2.05, .85, r, (.95, .56, .44), .25, .08); m.tube([(-.85, 1.62, 0), (.85, 1.62, 0)], .09, 8, "wood", OAK); m.tube([(0, 1.6, 0), (.02, 1.15, 0)], .02, 5, "straw", (1.3, 1, .6)); m.lathe([(.13, .85), (.16, 1.14), (.14, 1.14), (.11, .9)], 10, "wood", OAK); return m.bake_ao(.8, 12)


def signpost():
    r = rng(8); m = Mesh(); m.beam((0, -.3, 0), (.04, 2.35, 0), .15, tint=DARKOAK, wob=.02, cuts=2)
    for y, a, L in ((1.95, 12, .95), (1.55, -152, .85), (1.2, 70, .7)): m.box((L, .24, .05), v(math.cos(math.radians(a)) * L * .42, y, -math.sin(math.radians(a)) * L * .42), euler(0, a, r.normal(0, 3)), tint=OAK)
    m.ball(.14, (.04, 2.42, 0), "pumpkin", (1.3, .6, .2), 2, squash=(1, .8, 1)); return m.bake_ao(.4, 10)


def gear(m, at, R, teeth, tint, axis=np.eye(3), mat="wood", th=.18):
    t = Mesh(); n = teeth
    for i in range(n): a = i / n * 6.283; b = a + 6.283 / n; t.beam((math.cos(a) * R, math.sin(a) * R, 0), (math.cos(b) * R, math.sin(b) * R, 0), .2, th, mat, tint, bevel=.015); t.box((.13, .2, th * .8), (math.cos(a) * (R + .15), math.sin(a) * (R + .15), 0), euler(0, 0, math.degrees(a) - 90), mat, np.array(tint) * .85, .015)
    for i in range(6): a = i / 6 * 6.283; t.beam((0, 0, 0), (math.cos(a) * R, math.sin(a) * R, 0), .12, th * .7, mat, np.array(tint) * .8, bevel=.01)
    t.tube([(0, 0, -th), (0, 0, th)], .2, 10, "brass", BRASS); m.merge(t, axis, at)


def plinth(m, r, W=1.7, D=1.3):
    for i in range(12): m.box((.62, .34, .5), ((i % 4 - 1.5) * W / 4, .1, (i // 4 - 1) * D / 3), euler(0, r.normal(0, 4), 0), "rock", np.array(IVORY) * r.uniform(.8, 1.05), .05, .02, i)


def mechanism(kind):
    r = rng(20 + kind); m = Mesh(); plinth(m, r)
    if kind == 0: [m.beam((s * .75, .2, 0), (s * .55, 1.7, 0), .2, tint=DARKOAK, wob=.015) for s in (-1, 1)]; m.beam((-.8, 1.62, 0), (.8, 1.62, 0), .16, tint=DARKOAK); gear(m, (0, 1.2, .16), .62, 14, OAK); m.beam((.1, 1.2, .3), (.75, 1.85, .34), .1, tint=(.9, .3, .22))
    elif kind == 1: [m.beam((s * .72, .2, 0), (s * .72, 2.1, 0), .2, tint=DARKOAK, wob=.015) for s in (-1, 1)]; m.beam((-.9, 2.05, 0), (.9, 2.05, 0), .2, tint=DARKOAK); m.box((1.2, 1.1, .1), (0, .85, 0), tint=(.7, .54, .46)); [m.box((1.2, .1, .14), (0, y, 0), mat="metal", tint=(.6, .5, .5)) for y in (.5, 1.2)]; m.tube([(0, 1.3, 0), (0, 2.6, 0)], .05, 8, "metal", (.7, .6, .58)); gear(m, (0, 2.45, 0), .34, 9, BRASS, euler(90, 0, 0), "brass", .1)
    else: m.beam((0, .2, -.1), (0, 1.9, -.1), .3, tint=DARKOAK, wob=.015); gear(m, (0, 1.35, .14), .66, 15, BRASS, mat="brass"); gear(m, (.82, .82, .14), .34, 9, OAK); m.beam((0, 1.35, .3), (-.5, 2.05, .36), .09, tint=(.9, .3, .22)); m.ball(.1, (-.5, 2.05, .36), "brass", BRASS, 1)
    return m.bake_ao(.6, 12)


ASSETS = {
    "windmill": windmill, "windmill_sails": sails, "cottage_0": lambda: house(1, 7.4, 5.4, 2.5, 2.3, 3.6), "cottage_1": lambda: house(2, 6.3, 5.0, 2.3, 1.5, 3.3, tint=(.86, .74, .76), bays=3), "barn": barn, "bridge_stone": bridge,
    **{f"wall_stone_{i}": (lambda i=i: wall(30 + i)) for i in range(3)}, **{f"terrace_wall_{i}": (lambda i=i: wall(40 + i, 2.0, 1.15, .5, (1.5, 1.34, 1.14))) for i in range(2)}, "fence_0": lambda: fence(1), "fence_1": lambda: fence(2),
    "crate_apples": crate, "crate_empty": lambda: crate(False), "barrel": barrel, "haybale": haybale, "haystack": haystack, "cart": cart, "well": well, "signpost": signpost, "mill_brake": lambda: mechanism(0), "mill_sluice": lambda: mechanism(1), "mill_gear": lambda: mechanism(2),
}
