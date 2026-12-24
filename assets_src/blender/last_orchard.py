"""The Last Orchard: the colossal tree, its roots, floating islands, frost, and the fragments of earlier regions.

Sizes that the generator (crates/pa_world/src/last_orchard.rs) relies on, in metres at unit scale: lo_root_ramp and
lo_root_bridge are 4.4 m wide and 12 m long, the ramp rises 6 m; lo_colossus trunk collider radius 9.5 and 14 m high
(the trunk flares to 11 m at the foot, the buttress roots touch the ground by 12.6 m and creep out to 19 m);
lo_frost_tree radius 0.5, 3 m; lo_mill_broken radius 4.2, 11 m; lo_bell_stump (a square tower 5.2 m wide at the foot,
leaning) radius 2.6, 12 m; lo_mushroom_giant stem radius 1.9, 9 m; lo_abbey_arch piers 1.2 m square, 6 m high, at x = +-2.4;
lo_ice_fall radius 2.2, 9 m.

The colossus lives in model space with +x alive and -x frozen; the generator turns it so that -x faces the frost.
"""
from pb import *
import nature

IVORY = (1.50, 1.36, 1.16)
BARK = (.70, .56, .46)
FROST_BARK = (1.25, 1.32, 1.42)
DARKOAK = (.56, .36, .27)
ROCK = (.92, .90, 1.00)
ICE = (.90, 1.24, 1.60)
GOLD_LEAF = nature.GOLD
AMBER_LEAF = nature.AMBER


def ss(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def bez(a, b, c, d, k=14):
    """Cubic Bezier through four points, k samples."""
    t = np.linspace(0, 1, k)[:, None]
    a, b, c, d = (np.asarray(q, float) for q in (a, b, c, d))
    return (1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * b + 3 * (1 - t) * t ** 2 * c + t ** 3 * d


def surf(m, P, mat, tint, out=None, flip=False, solid=True, both=False):
    """A quad grid P of shape (rows, cols, 3) as one smooth sheet. `out` is a direction the sheet faces (the winding is
    turned to match); `both` adds the back as well."""
    R, C = P.shape[:2]
    Q = P.reshape(-1, 3)
    idx = np.arange(R * C).reshape(R, C)
    a, b, c, d = idx[:-1, :-1].ravel(), idx[:-1, 1:].ravel(), idx[1:, :-1].ravel(), idx[1:, 1:].ravel()
    F = np.concatenate([np.stack([a, b, d], 1), np.stack([a, d, c], 1)])
    fn = np.cross(Q[F[:, 1]] - Q[F[:, 0]], Q[F[:, 2]] - Q[F[:, 0]])
    if out is not None and float(fn.sum(0) @ np.asarray(out, float)) < 0:
        flip = not flip
    N = np.zeros_like(Q)
    for k in range(3):
        np.add.at(N, F[:, k], fn)
    uv = np.stack([Q[:, 0] + Q[:, 2], Q[:, 1]], 1)
    if flip:
        F, N = F[:, ::-1], -N
    m.add(Q, N, uv, F, mat, tint, solid=solid)
    if both:
        m.add(Q, -N, uv, F[:, ::-1], mat, tint, solid=solid)
    return m


def root(L, rise, thick=1.4, crown=0.45):
    """A root deck from z = 0 to z = L, its top climbing by `rise`, moss on top and bark beneath, a rolled root along
    each edge. The Rust generator scales this model to each span, so the top of the deck meets the ground at z = 0 and
    the raised ground at z = L. Bridges use rise 0 and no crown so the deck is flat."""
    W = 4.4
    Z, X = np.meshgrid(np.linspace(0, L, 13), np.linspace(-W / 2, W / 2, 9), indexing="ij")
    wobble = .06 * np.sin(Z * .9 + X * 2.0) if crown else 0.0
    Yt = rise * Z / L + crown * (1 - (2 * X / W) ** 2) ** .7 + wobble
    Yb = Yt - thick * (.7 + .3 * (1 - (2 * X / W) ** 2))
    top, bot = np.stack([X, Yt, Z], -1), np.stack([X, Yb, Z], -1)
    m = Mesh()
    surf(m, top, "moss", (1.25, 1.14, .66), out=(0, 1, 0))
    surf(m, bot, "bark", BARK, out=(0, -1, 0))
    surf(m, np.stack([top[:, 0], bot[:, 0]], 1), "bark", BARK, out=(-1, 0, 0))
    surf(m, np.stack([top[:, -1], bot[:, -1]], 1), "bark", BARK, out=(1, 0, 0))
    surf(m, np.stack([top[0], bot[0]]), "bark", BARK, out=(0, 0, -1))
    surf(m, np.stack([top[-1], bot[-1]]), "bark", BARK, out=(0, 0, 1))
    if not crown:
        for sx in (-1, 1):
            for k in range(6):
                m.box((.45, .8, 1.9), (sx * 2.0, .35, 1.0 + 2.0 * k), mat="masonry", tint=IVORY, bevel=.04, seed=k)
            for z in (.3, L - .3):
                lamp(m, (sx * 2.0, .75, z))
    for k, e in enumerate((0, -1)):
        edge = top[:, e] + v(0, -.04, 0)
        m.tube(edge, np.full(len(edge), .42) * (.9 + .1 * np.sin(np.arange(len(edge)) * 1.7 + k)), 7, "bark", BARK, 0, .22, seed=k + 3)
    return m.bake_ao(1.2, 12, 1.0, False)


def lamp(m, at, h=1.2):
    """A lantern post: a slim stone post carrying a small iron frame with four bars, a roof and an amber flame."""
    x, y, z = at
    iron = (.36, .32, .34)
    m.box((.2, h, .2), (x, y + h / 2, z), mat="masonry", tint=IVORY, bevel=.03)
    m.box((.3, .07, .3), (x, y + h + .035, z), mat="rock", tint=IVORY, bevel=.02)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.box((.03, .3, .03), (x + sx * .085, y + h + .22, z + sz * .085), mat="metal", tint=iron, bevel=0)
    m.box((.1, .16, .1), (x, y + h + .2, z), mat="glow", tint=(1.1, .62, .2), bevel=0)
    m.box((.24, .035, .24), (x, y + h + .385, z), mat="metal", tint=iron, bevel=0)
    m.box((.1, .1, .1), (x, y + h + .45, z), mat="metal", tint=iron, bevel=0)


def stairs(L=12.0, rise=6.0):
    """Broad stone steps 4.4 m wide with a wall and lantern posts along each side. Same line as the old root ramp:
    the generator scales it to the real rise and run."""
    r = rng(71)
    m = Mesh()
    n = 15
    dz, dy = L / n, rise / n
    for i in range(n):
        top = dy * (i + 1) - .2
        m.box((3.7, top + .6, dz * 1.04), (0, (top - .6) / 2, dz * (i + .5)), euler(0, r.normal(0, .8), 0), "masonry", shade(IVORY, r, .05), .03, .01, i)
        if i % 2 == 0:
            for s in (-1, 1):
                m.box((.6, top + .6 + .7, dz * 2.04), (s * 2.15, (top - .6 + .7) / 2 + .0, dz * (i + 1.0)), np.eye(3), "rock", shade(IVORY, r, .06), .05, .015, i + 40 * s)
    for s in (-1, 1):
        for i in (1, n - 7):
            lamp(m, (s * 2.15, dy * (i + 1) + .5, dz * (i + .5)))
        P = np.array([(s * 2.45, dy * (k + 1) - .2, dz * (k + .5)) for k in range(0, n, 2)] + [(s * 2.45, rise - .2, L)])
        m.tube(P, .26, 6, "bark", BARK, 0, .2, seed=s + 3)
        m.ball(.5, (s * 2.1, .2, -.1), "moss", (1.2, 1.1, .6), 1, .1, 4, (1.3, .5, 1.1))
    return m.bake_ao(1.0, 10, 1.0, False)


def cliff(frozen):
    """A terrace's vertical face, 5.5 m wide and 7 m tall, front on +z: courses of dressed stone with ragged joints and
    a broken top, moss and roots hanging over it; snow on the ledges, sheets and icicles over the stone when frozen."""
    r = rng(75 + frozen)
    m = Mesh()
    stone = np.array(IVORY) * (np.array([.8, .88, 1.0]) if frozen else 1.0)
    for c in range(7):
        y0 = c * 1.0 + .5
        x = -2.9
        while x < 2.9:
            w = r.uniform(.8, 1.7)
            w = min(w, 2.9 - x + .1)
            top = 1.0 + (r.uniform(-.08, .1) if c < 6 else r.uniform(-.7, -.1))
            if c == 6 and r.random() < .35:
                x += w
                continue
            m.box((w - .05, top, .7), (x + w / 2, y0 - .5 + top / 2 - .5 + .5, -.1 + r.uniform(-.1, .12)), euler(0, r.normal(0, 1.5), 0), "masonry", shade(tuple(stone), r, .08), .035, .012, c * 11 + int(x * 3))
            if not frozen and r.random() < .22:
                m.ball(.5, (x + w / 2, y0 + .3, .3), "moss", (1.2, 1.1, .6), 1, .15, c, (1.0, .45, .5))
            x += w
        if frozen:
            m.ball(1.0, (r.uniform(-1.5, 1.5), y0 + .55, .15), "snow", (1.55, 1.6, 1.75), 1, .1, c, (r.uniform(1.4, 2.6), .22, .75))
    if frozen:
        for k in range(4):
            x = r.uniform(-2.3, 2.3)
            m.box((r.uniform(1.0, 1.8), r.uniform(1.6, 3.0), .08), (x, r.uniform(1.6, 5.0), .3), euler(0, 0, r.normal(0, 3)), "fruit", ICE, .02, .01, k)
        for k in range(10):
            x = r.uniform(-2.6, 2.6)
            y0 = r.choice([1.5, 3.5, 5.5, 6.9])
            L = r.uniform(.9, 2.8)
            for j in range(2):
                xx = x + (j - .5) * .3
                m.tube(np.array([(xx, y0, .38), (xx, y0 - L * .5, .4), (xx, y0 - L * (.8 + .1 * j), .4)]), [.14, .09, .015], 5, "fruit", ICE, seed=k * 3 + j)
        m.paint(facets)
    else:
        for k in range(5):
            x = r.uniform(-2.4, 2.4)
            y0 = r.uniform(5.2, 7.0)
            m.tube(bez((x, y0, .35), (x + .4, y0 - 1.8, .6), (x - .3, y0 - 3.8, .55), (x + .2, y0 - r.uniform(4.5, 6.5), .6), 9), np.linspace(.3, .05, 9), 6, "bark", BARK, 0, .15, seed=k)
        m.merge(nature.ivy(95, 2.2, 3.4, nature.RED), np.eye(3), (-1.0, 3.2, .45))
        m.merge(nature.ivy(96, 1.8, 2.8, nature.ORANGE), np.eye(3), (1.5, 2.4, .45))
    return m.bake_ao(.8, 8, 1.0, False)


def brazier():
    """A large iron-legged stone bowl, rim at 1.8 m and 1.9 m across, with a crown of flame tongues up to 3.6 m. The generator
    tints the flame warm or icy blue. Collider 0.8 by 1.8."""
    r = rng(78)
    m = Mesh()
    iron = (.4, .36, .38)
    for k in range(3):
        a = k * 2.094 + .4
        m.beam(v(math.cos(a) * 1.1, 0, math.sin(a) * 1.1), v(math.cos(a) * .45, 1.55, math.sin(a) * .45), .15, mat="metal", tint=iron)
    m.lathe([(.3, 1.2), (.7, 1.38), (.98, 1.72), (.86, 1.8)], 16, "masonry", (1.3, 1.2, 1.05))
    m.lathe([(.86, 1.8), (.0, 1.7)], 16, "rock", (.3, .28, .3))
    m.lathe([(.9, 1.78), (.86, 1.8)], 16, "metal", iron)
    for k in range(7):
        a = k / 7 * math.tau + r.uniform(-.2, .2)
        d = .45 * (k % 2) + .15
        H = r.uniform(1.4, 2.0) if k % 2 else r.uniform(1.0, 1.4)
        P = np.array([(math.cos(a) * d, 1.7, math.sin(a) * d), (math.cos(a) * d * 1.1, 1.7 + H * .45, math.sin(a) * d * 1.1), (math.cos(a) * d * .55, 1.7 + H * .8, math.sin(a) * d * .55), (math.cos(a) * d * .2, 1.7 + H, math.sin(a) * d * .2)])
        m.tube(P, [.3, .26, .15, .015], 6, "glow", (1.3, 1.1, .9), seed=k, solid=False)
    m.ball(.45, (0, 2.05, 0), "glow", (1.5, 1.3, 1.0), 1, .1, 2, (1, 1.4, 1), solid=False)
    return m.bake_ao(.5, 8)


def statue():
    """A robed figure broken off at the shoulders on a plinth, its head and its crown fallen at the foot. Collider 1.1 by 3.6."""
    r = rng(77)
    m = Mesh()
    m.box((2.4, .7, 2.4), (0, .35, 0), mat="rock", tint=IVORY, bevel=.06)
    m.box((1.8, .5, 1.8), (0, .95, 0), mat="masonry", tint=IVORY, bevel=.05)
    m.lathe([(.85, 1.2), (.8, 2.2), (.62, 3.0), (.55, 3.5), (.4, 3.6)], 14, "masonry", IVORY, lump=lambda a, i: 1 + .05 * np.sin(5 * a + i))
    for i in range(6):
        a = i / 6 * math.tau
        h = r.uniform(.1, .4)
        m.box((.3, h, .25), (math.cos(a) * .4, 3.6 + h / 2 - .05, math.sin(a) * .4), euler(0, math.degrees(a), 0), "rock", IVORY, .02)
    m.ball(.38, (-1.5, .35, 1.5), "rock", IVORY, 1, .05, 3, (1, 1.15, 1))
    ring = np.array([(math.cos(t) * .75 + 1.3, .12, math.sin(t) * .75 + 1.4) for t in np.linspace(0, math.tau, 17)])
    m.tube(ring, .07, 5, "brass", (1.45, 1.0, .42))
    for i in range(8):
        t = i / 8 * math.tau
        p = v(math.cos(t) * .75 + 1.3, .12, math.sin(t) * .75 + 1.4)
        m.tube(np.array([p, p + v(0, .25, 0), p + v(0, .5, 0)]), [.07, .05, .01], 4, "brass", (1.45, 1.0, .42))
    m.merge(nature.ivy(97, 1.0, 2.2, nature.RED), np.eye(3), (0, 1.5, .9))
    return m.bake_ao(.8, 10)


def root_arch():
    """Visual only: three roots arching over a road, twisted round each other, their feet either side of the path and
    the crown 12 m above it, with rootlets and golden apples hanging from it."""
    r = rng(51)
    m = Mesh()
    t = np.linspace(0, 1, 24)
    for k, (z, peak, w, s) in enumerate(((-.7, 12.5, 1.0, 1), (.7, 11.2, .85, -1), (0.0, 13.4, .6, 1))):
        P = bez((-5.0 * s, -.9, z), (-5.6 * s, peak * 1.28, z * 1.6), (5.6 * s, peak * 1.28, -z * 1.6), (5.0 * s, -.9, z), 24)
        rad = w * (.85 + .95 * (1 - np.sin(np.pi * t)) ** 1.5)
        m.tube(P, rad, 10, "bark", BARK, .08 * (k - 1), .1, seed=k, flute=3)
    for i, x in enumerate(np.linspace(-3.4, 3.4, 8)):
        y = 10.2 * (1 - (abs(x) / 5.4) ** 2)
        L = r.uniform(1.6, 3.4)
        m.tube(np.array([(x, y, .2), (x + .15, y - L * .5, .2), (x, y - L, .2)]), [.13, .09, .015], 5, "bark", BARK, seed=20 + i)
        if i % 3 == 1:
            nature.apple(m, (x, y - L - .2, .2), .17, (1.5, 1.0, .3))
    for i, x in enumerate((-5.0, 5.0)):
        m.ball(1.9, (x, -.2, 0), "bark", BARK, 2, .1, i, (1, .75, 1))
        for j in range(3):
            a = math.radians(r.uniform(-50, 50)) + (math.pi if x < 0 else 0)
            m.tube(bez((x, .3, 0), (x + math.cos(a) * 1.6, .35, math.sin(a) * 1.6), (x + math.cos(a) * 3.2, .1, math.sin(a) * 3.2), (x + math.cos(a) * 4.8, -.2, math.sin(a) * 4.8), 7), np.linspace(.6, .05, 7), 6, "bark", BARK, 0, .15, seed=30 + i * 3 + j)
    return m.bake_ao(1.4, 12)


def root_heart():
    """An objective: an amber heart held in a cage of roots wrapped round it, on a root-bound stone, with three tall
    horns of root and a thin beam of light above, so that the silhouette reads from far off."""
    r = rng(61)
    m = Mesh()
    m.lathe([(2.3, 0), (2.2, .3), (1.8, .42), (0, .46)], 20, "rock", IVORY, lump=lambda a, i: 1 + .04 * np.sin(5 * a + i))
    m.ball(.62, (0, 1.9, 0), "glow", (1.45, .82, .28), 2, .03, 3, (.9, 1.2, .9))
    for i in range(9):
        a = i / 9 * math.tau + r.normal(0, .06)
        t = np.linspace(0, 1, 11)
        P = np.stack([np.cos(a) * 1.6 * (1 - t ** 2.2), .3 + 3.6 * np.sin(np.pi * t * .5), np.sin(a) * 1.6 * (1 - t ** 2.2)], 1)
        m.tube(P, np.linspace(.22, .06, len(t)), 6, "bark", BARK, .2, .06, seed=i)
    for i in range(3):
        a = i / 3 * math.tau + .4
        P = bez((math.cos(a) * 2.0, .0, math.sin(a) * 2.0), (math.cos(a) * 2.6, 4.0, math.sin(a) * 2.6), (math.cos(a + .5) * 1.0, 7.0, math.sin(a + .5) * 1.0), (math.cos(a + .9) * .3, 8.6, math.sin(a + .9) * .3), 12)
        m.tube(P, np.linspace(.34, .05, 12), 7, "bark", BARK, 0, .1, seed=20 + i)
    m.tube(np.array([(0, 2.3, 0), (0, 8, 0), (0, 16, 0)]), [.07, .05, .012], 5, "glow", (1.3, .8, .3), solid=False)
    return m.bake_ao(.8, 12)


def mill_broken():
    """A windmill broken off at the cap: a tower of stone courses with a jagged top, an arched door, glowing windows,
    a snapped shaft with the stumps of its sails, rubble, and roots climbing the wall and swallowing the foot."""
    r = rng(121)
    m = Mesh()
    Rf = lambda y: 4.45 - .075 * y
    prof = [(4.9, -.4), (4.6, .3)]
    for j in range(12):
        y = j * .9
        prof += [(Rf(y) + .08, y + .02), (Rf(y) + .08, y + .78), (Rf(y + .9) - .02, y + .86)]
    m.lathe(prof, 32, "masonry", IVORY, lump=lambda a, i: 1 + .03 * np.sin(5 * a + i * 1.7) + .018 * np.sin(11 * a + i * .7))
    for i in range(16):
        a = i / 16 * math.tau + r.normal(0, .06)
        gap = .35 + .65 * ss(.3, 1.2, abs(math.sin(a / 2 - .4)))
        h = r.uniform(.5, 2.3) * gap
        m.box((1.35, h, .95), (math.sin(a) * 3.75, 10.5 + h / 2 - .3, math.cos(a) * 3.75), euler(0, math.degrees(a), 0), "rock", shade(IVORY, r, .06), .05, .02, i)
    # arched door in the front
    m.box((1.5, 2.5, .3), (0, 1.25, 4.3), tint=(.12, .10, .14), bevel=0)
    for s in (-1, 1):
        m.box((.42, 2.8, .7), (s * 1.0, 1.4, 4.2), mat="rock", tint=IVORY, bevel=.04)
    for i in range(7):
        a = math.pi * (i + .5) / 7
        m.box((.5, .55, .7), (math.cos(a) * 1.0, 2.5 + math.sin(a) * 1.0, 4.15), euler(0, 0, math.degrees(a)), "rock", shade(IVORY, r, .05), .03, .01, i)
    for k, (al, y) in enumerate(((.9, 5.0), (-.9, 5.6), (1.9, 8.0), (-2.0, 7.4), (3.6, 4.0))):
        p = v(math.sin(al) * Rf(y), y, math.cos(al) * Rf(y))
        R = euler(0, math.degrees(al), 0)
        m.box((.95, 1.3, .16), p, R, "rock", IVORY, .03)
        m.box((.5, .9, .2), p + R @ v(0, 0, .05), R, "glow", (1.0, .66, .26), 0)
    # the snapped shaft, sail stumps and the cap's timber
    hub = v(0, 9.7, 6.4)
    m.beam(v(0, 9.3, 2.2), hub, .5, mat="wood", tint=DARKOAK)
    for k, (b, L) in enumerate(((.3, 4.4), (2.45, 3.2), (4.4, 1.7))):
        tip = hub + v(math.sin(b) * L, math.cos(b) * L, 0)
        m.beam(hub, tip, .26, mat="wood", tint=DARKOAK)
        for q in (.35, .55, .75):
            c = hub + (tip - hub) * q
            m.beam(c + v(math.cos(b) * .55, -math.sin(b) * .55, 0), c - v(math.cos(b) * .55, -math.sin(b) * .55, 0), .09, mat="wood", tint=DARKOAK)
    for s in (-1, 1):
        m.beam(v(s * 3.3, 10.3, 0), v(s * .6, 12.2, .6), .3, mat="wood", tint=DARKOAK)
    # roots climbing the tower
    for i in range(5):
        a0 = r.uniform(0, math.tau)
        turn = r.choice((-1, 1)) * r.uniform(.5, 1.1)
        h1 = r.uniform(4.5, 9.0)
        ts = np.linspace(0, 1, 16)
        Y = -.2 + h1 * ts ** .9
        A = a0 + turn * ts
        Rr = Rf(Y) + .28 + 1.8 * (1 - ts) ** 3
        P = np.stack([np.sin(A) * Rr, Y, np.cos(A) * Rr], 1)
        m.tube(P, np.linspace(.62, .12, 16), 7, "bark", BARK, 0.0, .14, seed=i)
    for k, al in enumerate((-.7, 2.2)):
        p = v(math.sin(al) * (Rf(3.5) + .05), 3.9, math.cos(al) * (Rf(3.5) + .05))
        m.merge(nature.ivy(7 + k, 2.2, 3.4, nature.RED if k else nature.ORANGE), euler(0, math.degrees(al), 0), p)
    for i in range(22):
        a = r.uniform(0, math.tau)
        d = r.uniform(5.2, 8.2)
        s = r.uniform(.45, 1.35)
        m.box((s, s * r.uniform(.5, .9), s * r.uniform(.6, 1.0)), (math.sin(a) * d, s * .25, math.cos(a) * d), euler(r.uniform(-18, 18), r.uniform(0, 360), r.uniform(-18, 18)), "rock", shade(IVORY, r, .08), .05, .02, i)
    return m.bake_ao(1.4, 12)


def bell_stump():
    """A bell tower on the lean: 13 courses of stone with quoins, an arched door, slit windows, an open belfry with its
    bell still hanging, bare rafters, and roots hugging three of its faces. Leans eight degrees."""
    r = rng(131)
    t = Mesh()
    W = lambda y: 5.2 - .07 * y
    for j in range(13):
        y0 = j * .9
        w = W(y0)
        t.box((w, .88, w), (0, y0 + .44, 0), euler(0, r.normal(0, 1.2), 0), "masonry", shade(IVORY, r, .06), .04, .015, j)
        for sx in (-1, 1):
            for sz in (-1, 1):
                o = .1 * ((j + (sx > 0)) % 2)
                t.box((.78 + o, .88, .78 + o), (sx * (w / 2 - .3), y0 + .44, sz * (w / 2 - .3)), mat="rock", tint=np.array(IVORY) * 1.06, bevel=.04, wob=.01, seed=j)
    f = W(0) / 2
    t.box((1.7, 2.7, .3), (0, 1.35, f + .02), tint=(.12, .10, .14), bevel=0)
    for k in range(7):
        a = math.pi * (k + .5) / 7
        t.box((.5, .55, .6), (math.cos(a) * 1.0, 2.7 + math.sin(a) * 1.0, f + .05), euler(0, 0, math.degrees(a)), "rock", IVORY, .03, .01, k)
    for face in (0, 90, 180, 270):
        R = euler(0, face, 0)
        for y in (4.3, 7.2, 9.6):
            ff = W(y) / 2 + .02
            t.box((.5, 1.2, .2), R @ v(0, y, ff), R, "glow" if (y + face) % 3 < 1.5 else "canvas", (1.0, .66, .26) if y < 9 else (.14, .14, .2), 0)
    # belfry
    wb = W(11.7)
    for sx in (-1, 1):
        for sz in (-1, 1):
            t.box((.95, 2.9, .95), (sx * (wb / 2 - .5), 13.15, sz * (wb / 2 - .5)), mat="masonry", tint=IVORY, bevel=.05, wob=.01, seed=sx + 2 * sz)
    for sz in (-1, 1):
        t.box((wb - .2, .6, .95), (0, 14.85, sz * (wb / 2 - .5)), mat="rock", tint=IVORY, bevel=.04)
    t.box((.95, .6, wb - .2), (wb / 2 - .5, 14.85, 0), mat="rock", tint=IVORY, bevel=.04)
    t.beam(v(-wb / 2 + .4, 14.2, 0), v(wb / 2 - .4, 14.2, 0), .34, mat="wood", tint=DARKOAK)
    t.lathe([(.46, 12.1), (.43, 12.22), (.34, 12.55), (.26, 12.95), (.2, 13.1), (.05, 13.18), (0, 13.2)], 16, "brass", (1.45, 1.0, .42))
    t.tube([(0, 13.15, 0), (0, 13.7, 0), (0, 14.1, 0)], .05, 5, "metal", (.5, .46, .5))
    t.beam(v(-wb / 2 + .6, 15.1, .5), v(-.4, 17.4, .1), .3, mat="wood", tint=DARKOAK)
    t.beam(v(wb / 2 - .6, 15.1, -.5), v(1.0, 16.6, -.2), .28, mat="wood", tint=DARKOAK)
    for k, (nx, nz) in enumerate(((1, 0), (-1, 0), (0, -1))):
        ts = np.linspace(0, 1, 14)
        z0 = r.uniform(-1.2, 1.2)
        Y = -.2 + r.uniform(3.5, 8.0) * ts ** .9
        off = W(Y) / 2 + .32 + 1.6 * (1 - ts) ** 3
        tg = z0 + .5 * np.sin(ts * 5 + k)
        P = np.stack([nx * off - nz * tg, Y, nz * off + nx * tg], 1)
        t.tube(P, np.linspace(.6, .12, 14), 7, "bark", BARK, 0.0, .14, seed=k)
    for k, (face, y) in enumerate(((90, 3.0), (270, 6.0))):
        t.merge(nature.ivy(11 + k, 2.0, 3.0, nature.ORANGE if k else nature.RED), euler(0, face, 0), euler(0, face, 0) @ v(0, y, W(y) / 2 + .06))
    m = Mesh()
    m.merge(t, euler(0, 0, -8))
    for i in range(18):
        a = r.uniform(0, math.tau)
        d = r.uniform(4.0, 7.2)
        s = r.uniform(.4, 1.2)
        m.box((s, s * r.uniform(.5, .9), s * r.uniform(.6, 1.0)), (math.sin(a) * d, s * .25, math.cos(a) * d), euler(r.uniform(-18, 18), r.uniform(0, 360), r.uniform(-18, 18)), "rock", shade(IVORY, r, .08), .05, .02, i)
    return m.bake_ao(1.2, 12)


def abbey_arch():
    """A pair of abbey piers with the springers of a pointed arch, most of it fallen, a stub of aisle wall either side,
    an altar stone, roots crossing the opening and the stones of the vault lying about."""
    r = rng(151)
    m = Mesh()
    for x in (-2.4, 2.4):
        m.box((1.5, .4, 1.5), (x, .2, 0), mat="rock", tint=IVORY, bevel=.04)
        for j in range(5):
            m.box((1.2, 1.2, 1.2), (x, .6 + 1.2 * j + .05, 0), euler(0, r.normal(0, 1.5), 0), "masonry", shade(IVORY, r, .05), .04, .015, j + int(x))
        m.box((1.5, .35, 1.5), (x, 6.17, 0), mat="rock", tint=IVORY, bevel=.05)
        m.ball(.8, (x + r.normal(0, .2), 6.4, 0), "moss", (1.2, 1.1, .6), 1, .15, int(x), (1.2, .5, 1.1))
    for sgn, count in ((1, 7), (-1, 3)):
        cx = 1.8 * sgn
        for i in range(count):
            th = 180 - 60 * (i + .5) / 8 if sgn > 0 else 60 * (i + .5) / 8
            a = math.radians(th)
            m.box((.9, .56, 1.1), (cx + 4.05 * math.cos(a), 6.35 + 4.05 * math.sin(a), 0), euler(0, 0, th), "rock", shade(IVORY, r, .05), .04, .012, i + 20 * sgn)
    for i in range(4):
        h = 3.8 - .8 * i + r.uniform(-.2, .3)
        m.box((1.35, h, .9), (-3.7 - 1.35 * i, h / 2, 0), euler(0, r.normal(0, 2), 0), "masonry", shade(IVORY, r, .06), .04, .02, 30 + i)
    for i in range(2):
        h = 2.4 - 1.0 * i
        m.box((1.35, h, .9), (3.7 + 1.35 * i, h / 2, 0), euler(0, r.normal(0, 2), 0), "masonry", shade(IVORY, r, .06), .04, .02, 40 + i)
    m.box((1.3, .8, .8), (0, .4, -1.8), mat="rock", tint=IVORY, bevel=.05)
    m.ball(.5, (0, .85, -1.8), "moss", (1.2, 1.1, .6), 1, .1, 3, (1.4, .3, 1.0))
    P = bez((5.2, -.2, 1.2), (3.8, 3.0, 1.5), (2.7, 5.8, 1.3), (.9, 6.5, .9), 14)
    m.tube(P, np.linspace(.55, .12, 14), 7, "bark", BARK, 0, .14, seed=1)
    P = bez((-5.2, -.2, -.9), (-3.6, 2.5, -1.3), (-2.8, 5.0, -1.1), (-3.2, 7.6, -.8), 14)
    m.tube(P, np.linspace(.6, .1, 14), 7, "bark", BARK, 0, .14, seed=2)
    P = bez((1.6, -.1, 2.6), (.6, .5, 1.4), (-.6, .2, 1.0), (-2.2, .1, 2.0), 10)
    m.tube(P, np.linspace(.4, .08, 10), 6, "bark", BARK, 0, .16, seed=3)
    m.merge(nature.ivy(9, 1.8, 2.8, nature.ORANGE), np.eye(3), (-2.5, 1.8, .66))
    m.merge(nature.ivy(10, 1.6, 2.4, nature.RED), euler(0, 180, 0), (2.5, 2.2, -.66))
    for i in range(14):
        a = r.uniform(0, math.tau)
        d = r.uniform(2.0, 6.5)
        s = r.uniform(.35, .9)
        m.box((s, s * .6, s * .7), (math.cos(a) * d, s * .2, math.sin(a) * d * .7 + 1.0), euler(r.uniform(-15, 15), r.uniform(0, 360), r.uniform(-15, 15)), "rock", shade(IVORY, r, .08), .04, .015, 50 + i)
    return m.bake_ao(1.2, 12)


def mushroom_giant():
    """A mushroom as tall as a house: a plaster stem with a skirt, a window and a door lit from inside, shelf fungi up
    its side, a red cap spotted with white and gilled underneath, and a ring of small ones round the foot."""
    r = rng(141)
    m = Mesh()
    m.lathe([(2.3, -.1), (1.95, .3), (1.8, 1.0), (1.55, 3.0), (1.45, 6.0), (1.3, 8.6)], 20, "plaster", (1.28, 1.2, 1.06), lump=lambda a, i: 1 + .03 * np.sin(3 * a + i) + .02 * np.sin(8 * a))
    m.lathe([(2.4, 5.5), (2.2, 5.8), (1.7, 6.0)], 20, "plaster", (1.4, 1.3, 1.15))
    m.lathe([(0, 8.5), (1.4, 8.6), (4.2, 8.9), (6.8, 9.3), (8.2, 9.8), (8.4, 10.2), (7.6, 10.8), (4.0, 11.2), (0, 11.3)], 32, "fruit", (1.2, .3, .24),
            lump=lambda a, i: 1 + (.04 * np.cos(56 * a) if i <= 3 else .035 * np.sin(6 * a + i)))
    m.lathe([(.6, 8.52), (4.2, 8.82), (7.4, 9.1)], 32, "plaster", (1.45, 1.28, .98), lump=lambda a, i: 1 + .03 * np.cos(72 * a))
    for i in range(22):
        a = r.uniform(0, math.tau)
        rr = r.uniform(.8, 7.0)
        h = float(np.interp(rr, [0, 4.0, 7.6, 8.4], [11.3, 11.2, 10.8, 10.2]))
        m.ball(r.uniform(.22, .5), (math.cos(a) * rr, h - .05, math.sin(a) * rr), "plaster", (1.5, 1.45, 1.3), 1, squash=(1, .45, 1))
    m.box((1.0, 1.7, .22), (0, .95, 1.78), mat="wood", tint=DARKOAK, bevel=.03)
    m.box((.6, .8, .2), (.1, 4.2, 1.5), mat="glow", tint=(1.0, .66, .26), bevel=0)
    for k in range(4):
        a = k * 2.3 + .5
        y = 2.2 + k * 1.4
        m.ball(.62, (math.cos(a) * 1.7, y, math.sin(a) * 1.7), "fruit", (1.0, .55, .32), 1, .05, k, (1.0, .28, 1.0))
    for k in range(7):
        a = k / 7 * math.tau + r.normal(0, .15)
        P = bez((math.cos(a) * 1.5, 1.0, math.sin(a) * 1.5), (math.cos(a) * 2.6, .4, math.sin(a) * 2.6), (math.cos(a) * 3.4, .2, math.sin(a) * 3.4), (math.cos(a) * 4.4, -.1, math.sin(a) * 4.4), 8)
        m.tube(P, np.linspace(.4, .06, 8), 6, "bark", BARK, 0, .14, seed=k)
    for k in range(5):
        a = k * 1.3 + .3
        d = r.uniform(3.0, 4.6)
        m.merge(nature.mushroom(k + 3, r.uniform(.5, .9), (1.2, .22, .16)), euler(0, r.uniform(0, 360), 0), (math.cos(a) * d, 0, math.sin(a) * d))
    return m.bake_ao(.8, 12)


def island(seed, R=16.0, depth=19.0, trees=3, falls=2):
    """A floating piece of the lowland. A golden top with grass at its edge and trees; strata of rock below, banded
    light and dark and lit warm so that it reads from underneath; roots and glowing crystals hanging from it; thin
    waterfalls off its rim that fall past the tip into the air. Visual only."""
    r = rng(seed)
    m = Mesh()
    rimf = lambda ap: 1 + .07 * np.sin(3 * ap + seed) + .04 * np.sin(5 * ap + 2 * seed)
    a = np.linspace(0, math.tau, 33)
    rows = []
    for ri in np.linspace(0, 1, 8):
        rad = ri * R * rimf(a)
        rows.append(np.stack([rad * np.cos(a), .7 * (1 - ri ** 2) + .22 * np.sin(2 * a + ri * 4) * ri - .25 * ri ** 6, rad * np.sin(a)], 1))
    surf(m, np.stack(rows), "moss", (1.3, 1.12, .6), out=(0, 1, 0))
    ys = np.array([-depth, -depth * .84, -depth * .66, -depth * .48, -depth * .31, -depth * .17, -.4])
    rs = np.array([0, .10, .30, .50, .70, .88, .99]) * R
    prof, tint = [(0.0, ys[0])], [(1.1, .9, .8)]
    for j in range(1, 7):
        band = (1.4, 1.14, 1.0) if j % 2 else (.98, .82, .82)
        prof += [(rs[j] * .9, ys[j] - (ys[j] - ys[j - 1]) * .12), (rs[j], ys[j])]
        tint += [band, band]
    sides = 28
    k = len(prof)
    m.lathe(prof, sides, "rock", np.array(tint), lump=lambda a_, i: rimf(math.pi / 2 - a_) * (1 + (.12 * np.sin(4 * a_ + i) + .07 * np.sin(9 * a_ - i * 1.3)) * (1 - i / (k - 1))))
    ring = []
    for ap in np.linspace(0, math.tau, 41):
        ring.append((math.cos(ap) * R * rimf(ap), -.1 + .12 * math.sin(2 * ap + 1), math.sin(ap) * R * rimf(ap)))
    m.tube(np.array(ring), .55, 6, "moss", (1.25, 1.1, .6), 0, .3, seed=seed)
    surface_y = lambda rad: float(np.interp(rad, rs, ys))
    for i in range(7):
        ang = r.uniform(0, math.tau)
        rad = R * r.uniform(.25, .8)
        y0 = surface_y(rad) + .6
        d = r.uniform(7, 15)
        s = v(math.cos(ang) * rad, y0, math.sin(ang) * rad)
        P = bez(s, s + v(math.cos(ang) * 1.0, -d * .3, math.sin(ang) * 1.0), s + v(r.normal(0, 1.0), -d * .65, r.normal(0, 1.0)), s + v(r.normal(0, 1.4), -d, r.normal(0, 1.4)), 9)
        m.tube(P, np.linspace(.5, .03, 9), 6, "bark", BARK, 0, .2, seed=seed + i)
    for i in range(5):
        ang = r.uniform(0, math.tau)
        rad = R * r.uniform(.05, .22)
        s = v(math.cos(ang) * rad, surface_y(rad) + .3, math.sin(ang) * rad)
        d = unit(v(r.normal(0, .15), -1, r.normal(0, .15)))
        L = r.uniform(1.8, 3.6)
        m.tube(np.array([s, s + d * L * .7, s + d * L]), [.34, .3, .03], 6, "glow", (.55, 1.1, 1.5), seed=i, solid=False)
    pos = [(.35, 0.0), (.62, 2.1), (.5, 4.2)]
    for k in range(trees):
        rf, ang = pos[k]
        at = (math.cos(ang) * R * rf, .7 * (1 - rf ** 2) - .1, math.sin(ang) * R * rf)
        tr = nature.tree(20 + (seed + k) % 3, 5.6 + .5 * k, 2.9, nature.GOLD if k % 2 == 0 else nature.ORANGE, nature.AMBER, "leaf_aspen" if k % 2 == 0 else "leaf_maple", .32, 6)
        m.merge(tr, euler(0, r.uniform(0, 360), 0), at, r.uniform(.9, 1.25))
    tufts = [nature.tuft(70 + q, "grass_tuft", [(1.42, 1.12, .60), (1.5, 1.2, .68), (1.22, 1.04, .56)][q], .95, .62 + .1 * q) for q in range(3)]
    for i in range(26):
        ap = i / 26 * math.tau + r.normal(0, .08)
        rr_ = R * rimf(ap) * r.uniform(.84, .97)
        m.merge(tufts[i % 3], euler(0, r.uniform(0, 360), 0), (math.cos(ap) * rr_, -.15, math.sin(ap) * rr_), r.uniform(.9, 1.4))
    for i in range(3):
        ang = i * 2.1 + .7
        m.merge(nature.rock(seed + i, (.9, .6, .8)), euler(0, math.degrees(ang), 0), (math.cos(ang) * R * .72, .1, math.sin(ang) * R * .72))
    for f in range(falls):
        af = 1.0 + f * math.pi * .9 + seed % 5
        out = v(math.cos(af), 0, math.sin(af))
        tg = v(-math.sin(af), 0, math.cos(af))
        base = out * R * rimf(af) * .99 + v(0, -.2, 0)
        pale = (1.15, 1.4, 1.5)
        for q in range(5):
            x0 = (q - 2) * .45
            L = min(depth + 4, 15.0) * r.uniform(.7, 1.0)
            n = 10
            P = np.zeros((n, 2, 3))
            for i in range(n):
                t_ = i / (n - 1)
                w = .42 * (1 - .65 * t_)
                c = base + tg * (x0 + .35 * math.sin(t_ * 5 + q * 1.7)) + out * (.4 + 1.2 * t_ * t_ + .2 * math.sin(t_ * 7 + q)) + v(0, -L * t_, 0)
                P[i, 0], P[i, 1] = c - tg * w, c + tg * w
            surf(m, P, "cloth", pale, solid=False, both=True)
            for k2 in range(5):
                t_ = 1 + .12 * (k2 + 1) + r.uniform(0, .06)
                c = base + tg * (x0 + r.normal(0, .2)) + out * (.4 + 1.2 + .3 * k2) + v(0, -L * t_, 0)
                m.ball(.1, c, "cloth", pale, 1, 0, q * 7 + k2, (.7, 1.6, .7), solid=False)
    return m.bake_ao(1.2, 10, .6, False)


def stone_float():
    return nature.rock(401, (1.4, 1.0, 1.1), (.95, .95, 1.02))


def leaf_hang():
    """A cluster of leaves on a short twig, hanging still."""
    r = rng(81)
    m = Mesh()
    m.tube([(0, .3, 0), (.02, 0, 0), (.04, -1.0, .02)], [.06, .05, .03], 5, "wood", DARKOAK, solid=False)
    for i in range(16):
        th = r.uniform(0, math.tau)
        at = (r.normal(0, .4), -.5 - r.random() * 1.9, r.normal(0, .35))
        tint = np.array([GOLD_LEAF, AMBER_LEAF, nature.SCARLET][i % 3]) * r.uniform(.9, 1.1)
        m.card(at, (math.cos(th) * .42, 0, math.sin(th) * .42), (0, .5, 0), "leaf_maple", tint, .95, normal=v(0, 0, 1), base=False)
    return m.bake_ao(.5, 10)


def frost_tree():
    """A bare tree rimed with frost: a pale trunk and branches, a few clumps of frosted twigs."""
    r = rng(91)
    m = Mesh()
    tp = nature.path((0, -.2, 0), (.05, 1, .03), 3.6, r, 5, .06, 0.0)
    m.tube(tp, np.linspace(.56, .42, len(tp)), 8, "bark", FROST_BARK, .4, .08, seed=1)
    tips = []
    for i in range(7):
        a = i * 2.3 + r.normal(0, .3)
        d = v(math.cos(a), r.uniform(.35, .8), math.sin(a))
        bp = nature.path(tp[-1 - (i % 2)], d, r.uniform(3.2, 4.6), r, 5, .12, .03)
        m.tube(bp, np.linspace(.22, .05, len(bp)), 6, "bark", FROST_BARK, seed=i)
        for j in (2, 3):
            sp = nature.path(bp[j], unit(bp[j + 1] - bp[j] + r.normal(0, .5, 3) + v(0, .4, 0)), r.uniform(1.4, 2.2), r, 3, .15, .05)
            m.tube(sp, np.linspace(.09, .02, len(sp)), 4, "bark", FROST_BARK, seed=10 + i)
        tips.append(bp[-1])
    for t in tips[:4]:
        nature.mass(m, t, .9, (1.45, 1.5, 1.6), "leaf_oval", r, 22, .75, core=False)
    m.paint(lambda P, N: 1 + np.clip(-P[:, :1] / 3, 0, 1) * np.array([.1, .1, .12]))
    return m.bake_ao(.8, 12)


def facets(P, N):
    """Colour multiplier for ice: bands of lighter and darker facets, bright where the surface faces up."""
    f = .78 + .42 * np.abs(np.sin(P[:, 0:1] * 1.9 + P[:, 1:2] * 1.3 + P[:, 2:3] * 1.1 + 1.7 * np.sin(P[:, 1:2] * .7)))
    f = f + .4 * np.clip(N[:, 1:2], 0, 1)
    return f * np.array([.94, 1.0, 1.06])


def cracks(m, r, at, rad, n, length=1.4, squash=(1, 1, 1)):
    """Dark blue cracks and white frost edges wandering over an ellipsoid of ice."""
    for i in range(n):
        d = unit(r.normal(size=3) + v(0, .5, 0))
        t = unit(np.cross(d, r.normal(size=3)))
        pts = []
        q = d
        for k in range(5):
            pts.append(at + unit(q) * rad * np.array(squash) * 1.01)
            q = unit(q + t * length / 5 / rad + r.normal(0, .12, 3))
        m.tube(np.array(pts), [.05, .04, .035, .025, .01], 4, "rock", (.15, .3, .55) if i % 3 else (1.8, 1.9, 2.0), seed=i)


def crystals(m, r, n, spread, size, at=(0, 0, 0)):
    """Hexagonal ice crystals fanning out of one spot, each ending in a point."""
    for i in range(n):
        a = r.uniform(0, math.tau)
        d0 = spread * r.random() ** .6
        b = v(at[0] + math.cos(a) * d0, at[1] - .1, at[2] + math.sin(a) * d0)
        d = unit(v(math.cos(a) * .35, 1, math.sin(a) * .35) + r.normal(0, .18, 3))
        L = size * r.uniform(.5, 1.0) * (1.4 - .5 * d0 / (spread + 1e-6))
        w = L * r.uniform(.11, .17)
        m.tube(np.array([b, b + d * L * .78, b + d * L]), [w, w * .92, .02], 6, "fruit", np.array(ICE) * r.uniform(.8, 1.2), seed=i)
        sd = unit(np.cross(d, v(0, 0, 1)) + 1e-3)
        m.tube(np.array([b + sd * w * .8, b + d * L * .5 + sd * w * .8, b + d * L * .82]), [.03, .03, .01], 4, "snow", (1.8, 1.9, 2.0), seed=i + 50)
        m.tube(np.array([b - sd * w * .6 + d * L * .1, b + d * L * .4 - sd * w * .8]), [.025, .02], 4, "rock", (.15, .3, .55), seed=i + 80, caps=False)


def ice_crystal():
    """A cluster of ice crystals standing in a drift."""
    r = rng(171)
    m = Mesh()
    m.ball(1.0, (0, 0, 0), "snow", (1.55, 1.6, 1.75), 1, .1, 4, (1.7, .45, 1.5))
    crystals(m, r, 8, 1.1, 3.4, (0, .1, 0))
    m.paint(facets)
    return m.bake_ao(.5, 10)


def ice_fall():
    """A frozen waterfall: a rock face with the water standing still down it in lumps and ribs, icicles along the lip,
    and a frozen pool with crystals at its foot. Collider radius 2.2, 9 m."""
    r = rng(172)
    m = Mesh()
    for seed, size, turn, at in ((172, (6.2, 9.0, 2.6), 0, (0, -.4, -2.2)), (173, (3.0, 5.5, 2.4), 20, (-4.6, 0, -1.2)), (174, (2.6, 4.0, 2.2), -30, (4.4, 0, -1.0))):
        m.merge(nature.rock(seed, (1, 1, 1), (.92, .9, 1.0)), euler(0, turn, 0), at, np.array(size))
    n, c = 14, 13
    P = np.zeros((n, c, 3))
    for i in range(n):
        y = 11.5 * (1 - i / (n - 1)) + .1
        zf = -2.6 + 2.6 * math.sqrt(max(.02, 1 - ((y - 4.55) / 9.0) ** 2)) * .95 + .45
        for j, x in enumerate(np.linspace(-2.6, 2.6, c)):
            P[i, j] = (x * (1 + .05 * (1 - y / 11.5)), y, zf + .3 * (.5 + .5 * math.cos(x * 4.5)) + .12 * math.sin(y * 2.0 + x))
    surf(m, P, "fruit", ICE, out=(0, 0, 1))
    for i, x in enumerate(np.linspace(-2.7, 2.7, 11)):
        L = r.uniform(1.0, 3.2)
        m.tube(np.array([(x, 11.4, P[0, 6, 2] + .1), (x + .04, 11.4 - L * .5, P[0, 6, 2] + .12), (x, 11.4 - L, P[0, 6, 2] + .12)]), [.2, .14, .02], 5, "fruit", ICE, seed=i)
    m.ball(3.2, (0, .1, 1.7), "fruit", ICE, 2, .2, 5, (1.0, .22, .6))
    crystals(m, r, 7, 2.6, 3.0, (0, .1, 2.0))
    m.paint(facets)
    return m.bake_ao(.8, 10, .7)


def leaf_ice():
    """Autumn leaves caught in a block of ice, with a few more frozen into the snow round it."""
    r = rng(181)
    m = Mesh()
    m.ball(.8, (0, .55, 0), "fruit", ICE, 1, .22, 3, (1.15, .85, .9), smooth=False)
    cracks(m, r, v(0, .55, 0), .8, 7, 1.4, (1.15, .85, .9))
    for i in range(9):
        n = unit(r.normal(size=3) * v(1, .8, 1) + v(0, .7, 0))
        p = v(0, .55, 0) + n * v(.92, .68, .74)
        t1 = unit(np.cross(n, v(0, 1, .3)))
        t2 = np.cross(n, t1)
        tint = np.array([GOLD_LEAF, AMBER_LEAF, nature.SCARLET][i % 3])
        m.card(p, t1 * .6, t2 * .6, "leaf_maple", tint, .95, normal=n, base=False)
    for i in range(6):
        a = r.uniform(0, math.tau)
        d = r.uniform(1.0, 1.9)
        q = r.uniform(0, math.tau)
        m.card((math.cos(a) * d, .04, math.sin(a) * d), (math.cos(q) * .4, 0, math.sin(q) * .4), (-math.sin(q) * .4, 0, math.cos(q) * .4), "leaf_maple", np.array([GOLD_LEAF, nature.SCARLET, AMBER_LEAF][i % 3]), .95, normal=v(0, 1, 0), base=False)
    crystals(m, r, 3, .5, 1.2, (-1.0, 0, .6))
    m.paint(facets)
    return m.bake_ao(.5, 10)


def drift():
    """A snow drift: a long soft mound with a smaller one beside it."""
    m = Mesh()
    m.ball(1.0, (0, .05, 0), "snow", (1.55, 1.6, 1.75), 2, .12, 6, (2.8, .62, 1.8))
    m.ball(1.0, (1.9, .0, .6), "snow", (1.5, 1.56, 1.7), 1, .1, 7, (1.5, .42, 1.1))
    return m


def fallen_log():
    """A fallen frost-killed trunk 8 m long lying in a drift, snow along its back, a broken root plate at one end and
    snapped stubs of limbs."""
    r = rng(191)
    m = Mesh()
    P = np.array([(-4.2 + 8.4 * k / 7, .38 + .08 * math.sin(k * 1.3), .25 * math.sin(k * .9)) for k in range(8)])
    m.tube(P, np.linspace(.62, .34, 8), 8, "bark", FROST_BARK, .1, .12, seed=3)
    m.tube(P + v(0, .3, 0), (np.linspace(.62, .34, 8) * .6) * np.sin(np.linspace(.1, math.pi - .1, 8)) ** .5 + .02, 7, "snow", (1.7, 1.75, 1.85), 0, .3, seed=4)
    m.ball(1.2, (-4.3, .9, 0), "bark", FROST_BARK, 2, .25, 5, (.45, 1.0, 1.0))
    for k in range(5):
        a = r.uniform(0, math.tau)
        b = P[1 + k % 5] + v(0, .4, 0)
        d = unit(v(math.cos(a) * .6, 1, math.sin(a) * .6))
        m.tube(np.array([b, b + d * .7, b + d * 1.2]), [.1, .07, .03], 4, "bark", FROST_BARK, seed=k)
    m.ball(1.0, (-1.0, 0, .0), "snow", (1.55, 1.6, 1.75), 1, .12, 8, (4.2, .5, 1.4))
    m.ball(1.0, (3.2, 0, .3), "snow", (1.5, 1.56, 1.7), 1, .12, 9, (2.6, .4, 1.1))
    return m.bake_ao(.5, 8)


def heart_fruit():
    """The heart of the Last Tree: a golden fruit as big as a head, glowing, cradled chest-high in roots that rise from the
    ground, with rays of light, a stem and two leaves. Stands in the exit gate; no collider."""
    r = rng(193)
    m = Mesh()
    c = v(0, 1.35, 0)
    for k in range(7):
        a = k / 7 * math.tau + r.normal(0, .12)
        d = v(math.cos(a), 0, math.sin(a))
        P = bez(d * 1.5 + v(0, -.1, 0), d * 1.25 + v(0, .35, 0), d * .75 + v(0, .75, 0), d * .5 + v(0, 1.15 + .15 * (k % 2), 0), 8)
        m.tube(P, np.linspace(.2, .06, 8), 6, "bark", BARK, 0, .15, seed=k)
    m.ball(.7, v(0, 0, 0) + v(0, .1, 0), "moss", (1.1, 1.1, .6), 1, .15, 3, (1.8, .3, 1.8))
    m.ball(.42, c, "glow", (1.6, 1.0, .32), 3, .02, 5, (1, .94, 1))
    m.ball(.2, c + v(0, .22, 0), "glow", (1.9, 1.5, .8), 2, 0, 6, (1, .6, 1))
    m.tube(np.array([c + v(0, .38, 0), c + v(.03, .6, 0), c + v(.1, .72, 0)]), [.035, .03, .02], 5, "bark", BARK)
    for sx in (-1, 1):
        m.card(c + v(sx * .06, .62, 0), v(sx * .5, .12, 0), v(0, .1, .3), "leaf_single", (.9, 1.5, .5), 1, normal=v(0, 1, 0), base=False)
    for k in range(9):
        a = k / 9 * math.tau
        d = unit(v(math.cos(a), .35 * (k % 3 - 1), math.sin(a)))
        m.tube(np.array([c + d * .5, c + d * 1.1, c + d * 1.7]), [.05, .035, .005], 4, "glow", (1.5, 1.0, .4), seed=k, solid=False)
    return m


def lantern():
    """A bough that comes out of a trunk at 2.3 m and carries a lit lantern on a chain, 1.3 m out along +x."""
    m = Mesh()
    m.tube([(0, 2.3, 0), (.5, 2.46, 0), (1.0, 2.5, 0), (1.35, 2.42, 0)], [.1, .085, .06, .035], 5, "wood", DARKOAK)
    m.tube([(1.3, 2.4, 0), (1.3, 2.06, 0)], .012, 4, "metal", (.6, .55, .55))
    m.box((.26, .36, .26), (1.3, 1.85, 0), mat="glow", tint=(1.4, .9, .38), bevel=0)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.box((.035, .4, .035), (1.3 + sx * .13, 1.85, sz * .13), mat="metal", tint=(.4, .36, .38), bevel=0)
    m.box((.34, .05, .34), (1.3, 2.05, 0), mat="metal", tint=(.4, .36, .38), bevel=0)
    m.box((.3, .04, .3), (1.3, 1.65, 0), mat="metal", tint=(.4, .36, .38), bevel=0)
    m.lathe([(.22, 2.07), (.0, 2.24)], 8, "metal", (.4, .36, .38))
    return m


def basket():
    """A wicker basket heaped with apples."""
    r = rng(161)
    m = Mesh()
    m.lathe([(.2, 0), (.31, .03), (.4, .2), (.44, .36), (.42, .4)], 16, "straw", (1.2, .86, .46), lump=lambda a, i: 1 + .035 * np.cos(14 * a) * (i > 0))
    m.lathe([(.42, .38), (0, .38)], 16, "straw", (1.0, .72, .4))
    m.tube(bez((-.42, .38, 0), (-.4, 1.1, 0), (.4, 1.1, 0), (.42, .38, 0), 10), .03, 5, "wood", (.6, .4, .25))
    for i in range(10):
        a = i * 2.4
        rr = .26 * math.sqrt(i / 10)
        tint = (1.12, .17, .15) if i % 3 else (1.5, 1.0, .3)
        nature.apple(m, (math.cos(a) * rr, .45 + .09 * (1 - rr / .26), math.sin(a) * rr), .13, tint)
    return m


def apples():
    """Fallen apples in the grass."""
    r = rng(162)
    m = Mesh()
    for i in range(6):
        a = r.uniform(0, math.tau)
        d = r.uniform(.1, .7)
        s = r.uniform(.1, .14)
        tint = (1.12, .17, .15) if i % 2 else (1.5, 1.0, .3)
        nature.apple(m, (math.cos(a) * d, .9 * s, math.sin(a) * d), s, tint)
    return m


def rubble():
    """A heap of fallen stones."""
    r = rng(163)
    m = Mesh()
    for i in range(12):
        a = r.uniform(0, math.tau)
        d = r.uniform(0, 1.3) ** 1.2
        s = r.uniform(.3, .8) * (1.2 - d * .4)
        m.box((s, s * r.uniform(.5, .9), s * r.uniform(.6, 1.0)), (math.cos(a) * d, s * .25 + .2 * (1 - d / 1.4), math.sin(a) * d), euler(r.uniform(-20, 20), r.uniform(0, 360), r.uniform(-20, 20)), "rock", shade(IVORY, r, .08), .05, .02, i)
    m.ball(.5, (.2, .5, -.1), "moss", (1.2, 1.1, .6), 1, .12, 2, (1.4, .4, 1.1))
    return m.bake_ao(.5, 10)


def tendril():
    """A root creeping over the ground, half buried, with two side shoots."""
    m = Mesh()
    x = np.linspace(-4, 4, 14)
    P = np.stack([x, -.18 + .22 * np.abs(np.sin(x * .7 + 1)), .9 * np.sin(x * .55)], 1)
    rr = .46 * np.sin(np.linspace(.08, math.pi - .08, 14)) ** .5 + .03
    m.tube(P, rr, 7, "bark", BARK, 0.0, .16, seed=2, flute=3)
    for k, (i, s) in enumerate(((4, 1), (9, -1))):
        q = P[i]
        m.tube(bez(q, q + v(.5, .1, s * .8), q + v(1.1, .0, s * 1.6), q + v(1.4, -.1, s * 2.6), 7), np.linspace(.24, .03, 7), 5, "bark", BARK, 0, .14, seed=5 + k)
    return m.bake_ao(.5, 8)


def ring_root():
    """One 9 m arc of the ring of roots that rounds the arena: low, half buried, no higher than 0.6 m."""
    m = Mesh()
    x = np.linspace(-4.5, 4.5, 10)
    P = np.stack([x, np.full(10, -.05), .15 * np.sin(x * .6)], 1)
    rr = .6 * np.sin(np.linspace(.05, math.pi - .05, 10)) ** .6 + .04
    m.tube(P, rr, 7, "bark", BARK, 0.0, .2, seed=4, flute=3)
    return m


def colossus_trunk_c(h):
    return v(1.6 * math.sin(h / 17.0), h, 1.1 * (math.cos(h / 21.0 + 1.0) - math.cos(1.0)))


TREE_H = 66.0


def colossus_trunk_r(h):
    hh = max(h, 0.0)
    return (6.6 + 4.8 * math.exp(-hh / 6.5)) * (1 - .22 * min(hh, 50.0) / 50.0) * (1 - .93 * min(max((hh - 44.0) / 22.0, 0.0), 1.0) ** 1.6)


def colossus():
    """The last living tree, about 85 m tall: a smooth trunk massively fluted and gently spiralled, seven buttress roots
    the size of houses, eight great boughs that branch into limbs and twigs, a glowing heart in the trunk and veins of
    light up it. Half the crown (+x) is a dense blaze of gold and amber foliage; the other half (-x) is bare, pale and
    sheathed in ice, with icicles hanging from its limbs. Collider 9.5 m radius."""
    r = rng(401)
    m = Mesh()
    up = v(0, 1, 0)
    hs = np.linspace(-3.0, TREE_H, 46)
    tp = np.array([colossus_trunk_c(h) for h in hs])
    rad = np.array([colossus_trunk_r(h) * (1 + .018 * math.sin(1.3 * h)) for h in hs])
    m.tube(tp, rad, 48, "bark", BARK, .008, .03, seed=1, flute=12)

    def trunk_paint(P, N):
        """Lighter bark on the flute crests, darker in the valleys, moss in patches low on the trunk."""
        c = np.array([colossus_trunk_c(h) for h in np.clip(P[:, 1], -3, TREE_H)])
        d = np.hypot(P[:, 0] - c[:, 0], P[:, 2] - c[:, 2])
        e = np.array([colossus_trunk_r(h) for h in np.clip(P[:, 1], -3, TREE_H)])
        near = np.clip(2.2 - np.abs(d / e - 1.0) * 6, 0, 1)
        ridge = np.clip((d / e - 1.0) / .16, -1, 1) * near
        k = 1.12 + .7 * ridge
        moss = np.clip(np.sin(P[:, 1] * .9 + np.arctan2(P[:, 2], P[:, 0]) * 5) * .8 + .1, 0, 1) * np.clip(1 - P[:, 1] / 22, 0, 1) * near * (1 - np.clip(ridge, 0, 1) * .6)
        out = np.stack([k * (1 - .35 * moss), k * (1 + .35 * moss), k * (1 - .5 * moss)], 1)
        return out
    m.paint(trunk_paint)
    for i, deg in enumerate((20, 66, 122, 168, 214, 326)):
        a = math.radians(deg + r.normal(0, 4))
        c, s = math.cos(a), math.sin(a)
        reach = r.uniform(11.0, 12.6)
        top = r.uniform(15, 21)
        P = bez((c * 3.0, top + 4, s * 3.0), (c * 6.2, top - 1, s * 6.2), (c * reach * .95, 6, s * reach * .95), (c * reach, -.8, s * reach), 16)
        m.tube(P, np.linspace(3.4, 2.1, 16), 14, "bark", BARK, .02, .06, seed=10 + i, flute=4)
        Q = bez((c * reach, -.8, s * reach), (c * (reach + 2.5), -.9, s * (reach + 2.5)), (c * (reach + 4.5), -.8, s * (reach + 4.5)), (c * (reach + 7), -.9, s * (reach + 7)), 8)
        m.tube(Q, np.linspace(1.8, .12, 8), 10, "bark", BARK, 0, .12, seed=20 + i)
        # the tail forks into long surface roots that flow out toward the arena rim
        for f, da in enumerate((-.16, .15)):
            c2, s2 = math.cos(a + da), math.sin(a + da)
            R0 = reach + 3.0
            Rf = R0 + r.uniform(25, 31)
            F = bez((c * R0, -.1, s * R0), (c2 * (R0 + 5), 0.0, s2 * (R0 + 5)), (c2 * (Rf - 5), -.1, s2 * (Rf - 5)), (c2 * Rf, -.45, s2 * Rf), 10)
            m.tube(F, np.linspace(1.15, .12, 10), 8, "bark", BARK, 0, .15, seed=30 + 2 * i + f)
        P2 = np.array([P[3] + v(0, 2.4, 0), P[6] + v(0, 2.6, 0), P[9] + v(0, 1.8, 0)])
        m.tube(P2, [.1, .1, .08], 4, "glow", (1.45, .85, .3), solid=False)
    # boughs
    limbs, ice_limbs, alive_tips = [], [], []
    for i, deg in enumerate((305, 345, 25, 65, 115, 155, 200, 245)):
        a = math.radians(deg + r.normal(0, 5))
        u = v(math.cos(a), 0, math.sin(a))
        side = v(-u[2], 0, u[0])
        h0 = 38 + 3.2 * (i % 3) + r.uniform(-1, 1)
        s0 = colossus_trunk_c(h0) + u * colossus_trunk_r(h0) * .55
        Lh = r.uniform(32, 44)
        Zr = r.uniform(24, 34)
        bow = side * r.normal(0, 5)
        P = bez(s0, s0 + u * Lh * .30 + v(0, Zr * .30, 0), s0 + u * Lh * .72 + v(0, Zr * .62, 0) + bow, s0 + u * Lh + v(0, Zr, 0) + bow, 18)
        rr = 3.1 * (1 - np.linspace(0, 1, 18)) ** .8 + .45
        limbs.append((P, rr, 14, P[-1][0] < -1.5))
        for q, frac in enumerate((.32, .5, .68)):
            j = int(frac * (len(P) - 1))
            tg = unit(P[j + 1] - P[j - 1])
            sd = unit(np.cross(tg, up)) * (1 if (i + q) % 2 else -1)
            d = unit(tg * .55 + sd * .75 + v(0, .45, 0))
            L2 = r.uniform(14, 22) * (1.1 - .4 * frac)
            S = bez(P[j], P[j] + d * L2 * .35 + up * L2 * .04, P[j] + d * L2 * .7 + up * L2 * .14, P[j] + d * L2 + up * L2 * .22, 12)
            srr = np.linspace(rr[j] * .55 + .2, .22, 12)
            frozen = S[-1][0] < -1.5
            limbs.append((S, srr, 10, frozen))
            if not frozen:
                alive_tips += [(S[-1], 4.8), (S[8] + v(0, 1.5, 0), 4.0)]
            for q2, f2 in enumerate((.4, .62, .85)):
                j2 = int(f2 * (len(S) - 1))
                tg2 = unit(S[min(j2 + 1, len(S) - 1)] - S[j2 - 1])
                d3 = unit(tg2 * .5 + r.normal(0, .6, 3) + v(0, .3, 0))
                L3 = r.uniform(7, 10)
                T = bez(S[j2], S[j2] + d3 * L3 * .35, S[j2] + d3 * L3 * .7 + up * 1.0, S[j2] + d3 * L3 + up * 1.5, 8)
                trr = np.linspace(.5, .08, 8)
                tf = T[-1][0] < -1.5
                limbs.append((T, trr, 6, tf))
                if not tf:
                    alive_tips.append((T[-1], 3.6))
                    alive_tips.append((T[4] + v(0, 1.0, 0), 3.2))
        if P[-1][0] > -1.5:
            alive_tips.append((P[-1], 5.5))
    for P, rr, sides, frozen in limbs:
        m.tube(P, rr, sides, "bark", BARK, 0.02, .08, seed=len(m.P))
    m.paint(lambda P, N: 1 + np.clip(-P[:, :1] / 6, 0, 1) * np.array([.8, 1.35, 2.1]))
    m.bake_ao(2.0, 8)
    # ice: a glassy sheath and icicles on every frozen limb thick enough to carry them
    for P, rr, sides, frozen in limbs:
        if not frozen or sides < 10:
            continue
        m.tube(P, rr * 1.1 + .06, 8, "fruit", ICE, 0, .3, seed=len(m.P))
        win = np.sin(np.linspace(.04, math.pi - .04, len(P))) ** .5 * (.7 + .3 * np.sin(np.arange(len(P)) * 1.9 + len(m.P)))
        m.tube(P + up * (rr[:, None] * .5), (rr * .7 + .08) * win + .01, 7, "snow", (1.7, 1.75, 1.85), 0, .3, seed=len(m.P) + 1)
        for f in (.25, .5, .75):
            j = int(f * (len(P) - 3))
            sd = unit(np.cross(P[j + 2] - P[j], up))
            m.tube(np.array([P[j] + sd * rr[j] * 1.12, P[j + 1] + sd * rr[j + 1] * 1.14 + up * .1, P[j + 2] + sd * rr[j + 2] * 1.1]), [.05, .045, .02], 4, "rock", (.15, .3, .55), seed=j)
        for f in np.linspace(.12, .95, 8):
            j = int(f * (len(P) - 1))
            b = P[j] + v(0, -rr[j] * .8, 0)
            L = r.uniform(1.2, 4.2) * (.5 + rr[j] / 3)
            m.tube(np.array([b, b + v(.05, -L * .5, 0), b + v(0, -L, .04)]), [.17, .11, .015], 5, "fruit", ICE, seed=j)
    m.paint(lambda P, N: 1 + (facets(P, N) - 1) * np.clip(-P[:, :1] / 4, 0, 1))
    # the living crown
    top = colossus_trunk_c(TREE_H - 3) + v(0, 3, 0)
    if top[0] > -1.5:
        alive_tips.append((top, 6.5))
    keep = []
    for c, R in sorted(alive_tips, key=lambda q: -q[0][1]):
        if all(np.linalg.norm(c - k) > .68 * max(R, Rk) for k, Rk in keep):
            keep.append((c, R))
    for c, R in keep:
        f = r.random()
        base = np.array(GOLD_LEAF) if c[1] > 62 else (np.array(AMBER_LEAF) if f < .45 else (np.array(nature.ORANGE) if f < .8 else np.array(nature.SCARLET)))
        tint = base * r.uniform(.92, 1.06)
        nature.mass(m, c, R, tint, "leaf_aspen" if r.random() < .6 else "leaf_maple", r, int(62 * R / 5.0), 3.1, squash=.8, core=False)
    # bark plates standing proud of the flutes, and moss on the lower trunk
    for k in range(320):
        h = r.uniform(1.5, 46.0)
        a = r.uniform(0, math.tau)
        c = colossus_trunk_c(h)
        rr0 = colossus_trunk_r(h)
        u = v(math.cos(a), 0, math.sin(a))
        w = r.uniform(.9, 1.7)
        m.box((.45, r.uniform(1.2, 2.6), w), c + u * rr0 * 1.04, euler(0, -math.degrees(a), r.normal(0, 4)), "bark", np.array(BARK) * r.uniform(1.1, 1.6), .08, .05, k)
    for k in range(70):
        h = r.uniform(.5, 20.0)
        a = r.uniform(0, math.tau)
        u = v(math.cos(a), 0, math.sin(a))
        m.ball(1.0, colossus_trunk_c(h) + u * colossus_trunk_r(h) * 1.0, "moss", (1.1, 1.2, .6), 1, .2, k, (.35, r.uniform(.5, 1.0), r.uniform(.7, 1.3)), rot=euler(0, -math.degrees(a), 0))
    # wide glowing cracks: the heart's light shines out of splits in the bark, framed by raised lips
    for q, deg in enumerate((10, 70, 130, 190, 250, 310)):
        a0 = math.radians(deg + r.normal(0, 8))
        for h in np.arange(3.0 + 2.0 * (q % 3), 34.0 + 3 * q, 3.1):
            a = a0 + .05 * h + .1 * math.sin(h * .4 + q)
            u = v(math.cos(a), 0, math.sin(a))
            tg = v(-math.sin(a), 0, math.cos(a))
            base = colossus_trunk_c(h) + u * colossus_trunk_r(h) * .99
            wd = r.uniform(.28, .5) * (1.2 - h / 60)
            m.ball(1.0, base, "glow", (1.5, .85, .28), 1, .05, q * 50 + int(h), (.25, 1.9, wd), rot=euler(0, -math.degrees(a), 0))
            for sg in (-1, 1):
                m.box((.5, 3.3, .45), base + tg * sg * (wd + .35) + u * .15, euler(0, -math.degrees(a), 0), "bark", np.array(BARK) * 1.5, .08, .06, q + int(h) + sg)
    # the heart: glowing seams in the trunk, three of them round it, and light running up the bark
    for deg in (270, 30, 150, 90):
        a = math.radians(deg)
        u = v(math.cos(a), 0, math.sin(a))
        tg = v(-math.sin(a), 0, math.cos(a))
        base = colossus_trunk_c(13.0) + u * colossus_trunk_r(13.0)
        m.ball(1.0, base, "glow", (1.5, .85, .28), 2, .05, deg, (1.7, 5.5, 1.7))
        for sg in (-1, 1):
            lip = np.array([base + tg * sg * (2.3 * math.sqrt(max(0, 1 - q * q)) + .3) + u * 1.0 + v(0, 5.8 * q, 0) for q in np.linspace(-1, 1, 11)])
            m.tube(lip, np.linspace(.15, .6, 11) * np.sin(np.linspace(.15, math.pi - .15, 11)) ** .5 + .1, 6, "bark", BARK, 0, .1, seed=deg + sg)
    for i in range(4):
        a0 = math.radians(i * 90 + 30 + r.normal(0, 6))
        hv = np.linspace(1.0 + 3 * (i % 3), 40.0 + 3.5 * i, 30)
        ang = a0 + hv * .02 + .12 * np.sin(hv * .5 + i)
        P = np.array([colossus_trunk_c(h) + v(math.cos(an), 0, math.sin(an)) * colossus_trunk_r(h) * 1.03 for h, an in zip(hv, ang)])
        m.tube(P, np.linspace(.2, .07, 30), 4, "glow", (1.45, .85, .3), solid=False, caps=False)
    return m


ASSETS = {
    "lo_colossus": colossus,
    "lo_frost_tree": frost_tree,
    "lo_root_ramp": lambda: stairs(12.0, 6.0),
    "lo_root_bridge": lambda: root(12.0, 0.0, .9, 0.0),
    "lo_root_arch": root_arch,
    "lo_root_heart": root_heart,
    "lo_mill_broken": mill_broken,
    "lo_bell_stump": bell_stump,
    "lo_abbey_arch": abbey_arch,
    "lo_mushroom_giant": mushroom_giant,
    "lo_island_float_0": lambda: island(301),
    "lo_island_float_1": lambda: island(302, 12.5, 24.0, 2, 1),
    "lo_island_float_2": lambda: island(303, 8.0, 12.0, 1, 1),
    "lo_stone_float": stone_float,
    "lo_leaf_hang": leaf_hang,
    "lo_ice_crystal": ice_crystal,
    "lo_ice_fall": ice_fall,
    "lo_leaf_ice": leaf_ice,
    "lo_drift": drift,
    "lo_lantern": lantern,
    "lo_heart_fruit": heart_fruit,
    "lo_fallen_log": fallen_log,
    "lo_basket": basket,
    "lo_apples": apples,
    "lo_rubble": rubble,
    "lo_tendril": tendril,
    "lo_ring_root": ring_root,
    "lo_cliff_warm": lambda: cliff(0),
    "lo_cliff_cold": lambda: cliff(1),
    "lo_brazier": brazier,
    "lo_statue": statue,
}
