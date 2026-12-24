"""Trees, shrubs, grasses, crops, rocks and pumpkins."""
from pb import *

RED, SCARLET, ORANGE, GOLD, AMBER = (1.42, .56, .38), (1.32, .40, .31), (1.55, .80, .34), (1.6, 1.14, .40), (1.55, .96, .36)
BARK = (.62, .46, .39)


def path(a, d, L, r, k=6, wob=.18, lift=0.0):
    p = [np.array(a, float)]; d = unit(d)
    for _ in range(k): d = unit(d + r.normal(0, wob, 3) + v(0, lift, 0)); p.append(p[-1] + d * L / k)
    return np.array(p)


def mass(m, c, R, tint, card, r, count, size, squash=.8, core=True, sun=(-.5, .8, .3), tone=.5):
    """One rounded foliage mass: a dark core hidden by outward-facing cards with spherical normals."""
    if core: m.ball(R * .40, c, "leafcore", np.array(tint) * tone, 2, R * .2, int(abs(c[0] * 100)) % 97, (1, squash, 1), ao=.45, solid=False)
    for i in range(count):
        y = 1 - 2 * (i + .5) / count; a = i * 2.39996 + r.normal(0, .3); s = math.sqrt(max(0, 1 - y * y)); n = v(math.cos(a) * s, y, math.sin(a) * s); p = c + n * v(1, squash, 1) * R * r.uniform(.74, 1.0)
        f = unit(n * v(1, .45, 1) + r.normal(0, .28, 3)); right = unit(np.cross(v(0, 1, 0), f)); up = unit(np.cross(f, right)); q = r.normal(0, .35); right, up = right * math.cos(q) + up * math.sin(q), up * math.cos(q) - right * math.sin(q); w = size * r.uniform(.8, 1.2)
        lit = .5 + .5 * float(n @ unit(sun)); ao = float(np.clip(.55 + .5 * lit, .45, 1)); hue = np.array(tint) * (1 + np.array([.10, .16, .03]) * (lit - .5) * 2) * (1 + r.normal(0, .05, 3))
        m.card(p, right * w, up * w, card, hue, ao, normal=unit(n + v(0, .25, 0)), base=False)


def tree(seed, H=5.5, spread=3.0, tint=RED, tint2=ORANGE, card="leaf_maple", trunk=.32, boughs=6, fruit=0, card_size=1.25, density=30, gnarl=.22, lean=.12, mass_r=1.15):
    r = rng(seed); m = Mesh(); h0 = H * .36; tp = path((0, -.25, 0), (r.normal(0, lean), 1, r.normal(0, lean)), h0 + .25, r, 6, gnarl * .55, .1)
    m.tube(tp, trunk * np.array([1.55, 1.12, .98, .92, .88, .86, .8]), 10, "bark", BARK, .5, .14, seed)
    for i in range(5): a = i * 1.257 + r.normal(0, .3); d = v(math.cos(a), 0, math.sin(a)); m.tube([v(0, .4, 0) + d * trunk * .5, v(0, .12, 0) + d * trunk * 1.6, v(0, -.12, 0) + d * trunk * 2.9], [trunk * .5, trunk * .34, .03], 6, "bark", BARK, seed=i)
    tips = []
    for i in range(boughs):
        a = i / boughs * 6.283 + r.normal(0, .25); e = r.uniform(.35, .95); d = v(math.cos(a), e, math.sin(a)); L = spread * r.uniform(.7, 1.0); s = tp[-1 - (i % 2)]; bp = path(s, d, L, r, 6, gnarl, .05); m.tube(bp, trunk * np.linspace(.58, .16, 7), 7, "bark", BARK, .8, .16, seed + i); tips += [bp[-1], bp[4]]
        for j in (3, 4):
            d2 = unit(d + r.normal(0, .75, 3) + v(0, .3, 0)); sp = path(bp[j], d2, L * .5, r, 4, gnarl, .08); m.tube(sp, trunk * np.linspace(.26, .07, 5), 5, "bark", BARK, 0, .1, seed + j, caps=False); tips.append(sp[-1])
    top = path(tp[-1], (r.normal(0, .2), 1, r.normal(0, .2)), H * .45, r, 5, gnarl, .1); m.tube(top, trunk * np.linspace(.62, .1, 6), 7, "bark", BARK, .5, .14, seed); tips += [top[-1], top[3]]
    m.bake_ao(.8, 14); keep = []
    for t in sorted(tips, key=lambda q: -q[1]):
        if all(np.linalg.norm(t - k) > mass_r * .72 for k in keep): keep.append(t)
    for t in keep:
        R = mass_r * r.uniform(.8, 1.18); f = r.random(); f = f * f; col_ = np.array(tint) * (1 - f) + np.array(tint2) * f; mass(m, t + v(0, R * .2, 0), R, col_, card, r, int(density * R / mass_r), card_size)
        for _ in range(fruit): n = unit(r.normal(size=3) * v(1, .5, 1) - v(0, .75, 0)); apple(m, t + v(0, R * .2, 0) + n * R * v(1, .8, 1) * .98, .105)
    return m


def apple(m, at, s=.09, tint=(1.12, .17, .15), stem=True, leaf=False, sides=12):
    p = [(.0, -.80), (.34, -.92), (.62, -.80), (.90, -.35), (1.0, .12), (.93, .52), (.66, .80), (.34, .82), (.10, .62), (0, .56)]; t = np.array([[.85, .5, .3], [.9, .7, .6], [1, 1, 1], [1, 1, 1], [1, 1, 1], [1.02, 1.1, 1], [1.05, 1.5, 1.05], [1.0, 2.2, 1.1], [.7, 1.8, .8], [.5, 1.2, .6]]) * tint
    m.lathe(np.array(p) * s, sides, "fruit", t, at, lump=lambda a, i: 1 + .035 * np.cos(5 * a) * (1 if i < 4 else .4), uscale=2, solid=False)
    if stem: q = np.array(at); m.tube([q + v(0, .55, 0) * s, q + v(.05, .95, 0) * s, q + v(.2, 1.35, .05) * s], np.array([.05, .045, .07]) * s, 5, "wood", (.35, .25, .18), solid=False)


def hero(seed=77):
    """The great apple tree of the reference: a hollow, twisting bole leaning over the road on long crooked boughs."""
    r = rng(seed); m = Mesh(); B = (.66, .49, .40); bole = [v(.5, -.6, 0), v(.32, .7, .05), v(-.1, 2.1, .1), v(-.22, 3.5, .05), v(.05, 4.9, -.1), v(.3, 6.0, 0)]; t = np.linspace(0, 1, 26); from numpy import interp
    bp = np.stack([interp(t, np.linspace(0, 1, 6), [q[i] for q in bole]) for i in range(3)], 1); bp = np.stack([np.convolve(np.pad(bp[:, i], 2, mode="edge"), np.ones(5) / 5, "valid") for i in range(3)], 1); rad = interp(t, [0, .1, .3, .6, .85, 1], [2.1, 1.65, 1.25, 1.12, 1.2, .95])
    m.tube(bp, rad, 30, "bark", B, .42, .1, 5, flute=7)
    for i in range(9):
        a = i / 9 * 6.283 + r.normal(0, .2); d = v(math.cos(a), 0, math.sin(a)); L = r.uniform(2.4, 4.4); side = v(-d[2], 0, d[0]) * r.normal(0, .5); m.tube([v(.35, 1.5, 0) + d * .8, v(.4, .75, 0) + d * 1.55, v(.45, .28, 0) + d * L * .62 + side, v(.45, -.05, 0) + d * L * .85 + side * 1.6, v(.45, -.45, 0) + d * L * 1.1 + side * 2], [.62, .52, .36, .24, .08], 10, "bark", B, .4, .16, i)
    for y, a in ((2.3, 2.5), (3.6, 3.9), (1.6, .9)): q = v(math.sin(a), 0, math.cos(a)); m.ball(.42, v(0, y, 0) + q * 1.12, "bark", np.array(B) * .9, 2, .12, 3, (1, 1.1, 1)); m.ball(.2, v(0, y, 0) + q * 1.5, "bark", (.09, .06, .06), 1)
    arms = [((-.2, 5.2, .1), (-1, .20, .12), 8.0, .62), ((.1, 5.7, 0), (-.9, .30, -.55), 8.0, .5), ((.3, 5.8, .1), (.2, .75, .9), 7, .5), ((.4, 5.6, 0), (.95, .55, -.1), 6.5, .52), ((.2, 6, -.1), (-.1, 1, -.25), 5.5, .5), ((-.1, 4.7, .3), (-.62, .22, .85), 5.6, .42), ((.3, 5.2, -.3), (.35, .4, -1), 6.8, .46)]; tips = []
    for i, (s, d, L, w) in enumerate(arms):
        q = path(s, d, L, r, 12, .2, -.012); m.tube(q, w * np.linspace(1, .22, 13), 11, "bark", B, .5, .17, i * 3)
        for j in range(3, 13):
            if r.random() < .82:
                d2 = unit(unit(q[min(j + 1, 12)] - q[j - 1]) * .5 + r.normal(0, .7, 3) + v(0, .05 if j % 3 else -.45, 0)); sL = r.uniform(1.2, 2.7); z = path(q[j], d2, sL, r, 6, .24, -.01); m.tube(z, w * np.linspace(.3, .06, 7), 6, "bark", B, .3, .12, j, caps=False); tips.append(z[-1]); tips.append(z[4])
        tips.append(q[-1])
    m.bake_ao(1.4, 16); keep = []
    for t_ in tips:
        if all(np.linalg.norm(t_ - k) > 1.05 for k in keep): keep.append(t_)
    for t_ in keep:
        f = r.random(); c = np.array(ORANGE) * f + np.array(SCARLET) * (1 - f) if r.random() < .6 else np.array(AMBER); R = r.uniform(.55, .95); mass(m, t_, R, c, "leaf_oval" if r.random() < .75 else "leaf_maple", r, 20, 1.15, .7, core=False)
        for _ in range(r.integers(1, 4)): n = unit(r.normal(size=3) * v(1, .3, 1) - v(0, .9, 0)); apple(m, t_ + n * R * .95, .135)
    return m


def conifer(seed, H=9, W=2.1):
    r = rng(seed); m = Mesh(); m.tube([(0, -.2, 0), (0, H * .5, 0), (0, H * .96, 0)], [.24, .14, .03], 7, "bark", BARK, lump=.1); m.ball(1, (0, H * .5, 0), "leafcore", (.16, .24, .2), 2, .1, 1, (W * .42, H * .42, W * .42), ao=.4, solid=False); L = int(H * 1.5)
    for i in range(L):
        t = i / (L - 1); y = H * (.14 + .84 * t); w = W * (1 - t) ** .85 + .22; k = max(4, int(8 * (1 - t)) + 3)
        for j in range(k):
            a = j / k * 6.283 + i * .8 + r.normal(0, .15); d = v(math.cos(a), 0, math.sin(a)); right = v(-d[2], 0, d[0]); up = unit(v(0, .75, 0) - d * .72); s = w * 1.05 + .3; lit = .5 + .5 * float(d @ v(-.7, 0, .5)); m.card(v(0, y - .1, 0) + d * w * .55, right * s, up * s, "leaf_pine", np.array([.42, .60, .46]) * (.8 + .5 * lit) * (1 + r.normal(0, .07)), .5 + .5 * lit, normal=unit(d + v(0, .5, 0)), base=False)
    return m


def shrub(seed, tint, card="leaf_oval", R=.7, k=5):
    r = rng(seed); m = Mesh()
    for i in range(k): a = i / k * 6.28; d = v(math.cos(a), 0, math.sin(a)) * R * .75 * (i > 0); q = R * r.uniform(.65, 1); mass(m, d + v(0, q * .7, 0), q, np.array(tint) * (1 + r.normal(0, .1)), card, r, 15, q * 1.25, .85)
    return m


def tuft(seed, card, tint, w, h, k=3, spread=.12, bend=.18, tip=(1.2, 1.15, 1.0)):
    r = rng(seed); m = Mesh()
    for i in range(k):
        a = i / k * math.pi + r.normal(0, .15); d = v(math.cos(a), 0, math.sin(a)); s = r.uniform(.85, 1.15); c0 = len(m.C); m.card(r.normal(0, spread, 3) * v(1, 0, 1) - v(0, .04, 0), d * w * s, v(0, h * s, 0), card, np.array(tint) * (1 + r.normal(0, .06, 3)), (.72, 1.0), normal=v(0, 1, 0), bend=bend * r.uniform(-1, 1), seg=3); m.C[c0][-4:, :3] *= tip
    return m


def rock(seed, s=(1, .7, .8), tint=(.98, .93, .88)):
    r = rng(seed); bm = bmesh.new(); pts = unit(r.normal(size=(26, 3))) * r.uniform(.72, 1, (26, 1)) * np.array(s); [bm.verts.new(p + v(0, s[1] * .55, 0)) for p in pts]; bmesh.ops.convex_hull(bm, input=bm.verts[:]); bmesh.ops.delete(bm, geom=[q for q in bm.verts if not q.link_faces], context="VERTS")
    bmesh.ops.bevel(bm, geom=bm.edges[:], offset=.07 * max(s), segments=2, affect="EDGES", profile=.7); m = Mesh(); m.bm(bm, "rock", tint, smooth=True, wob=.04 * max(s), seed=seed); m.paint(lambda P, N: 1 - np.array([.38, .42, .4]) * np.clip(.4 - N[:, 1:2], 0, 1)); m.paint(dirt_gradient(.35)); return m.bake_ao(.6, 14)


def pumpkin(seed, s=.4, tint=(1.35, .60, .17), ribs=10, squash=.78, solid=True):
    r = rng(seed); m = Mesh(); k = 11; t = np.linspace(-.97, .97, k); prof = np.stack([np.sqrt(1 - t * t) ** .8 * s, (t * squash - .16 * (t > .6) * (t - .6) * 2.4 + squash * .93) * s], 1); prof[-1, 0] *= .6
    c = np.array([np.array(tint) * (.62 + .5 * (i / (k - 1)) ** .7) for i in range(k)]); m.lathe(prof, ribs * 4, "pumpkin", c, uscale=4, lump=lambda a, i: 1 - .13 * np.abs(np.cos(ribs * a / 2)) ** 3 + .02 * np.sin(2 * a + seed), solid=solid)
    for i in range(len(m.P)): a = np.arctan2(m.P[i][:, 0], m.P[i][:, 2]); m.C[i][:, :3] *= (1 - .42 * np.abs(np.cos(ribs * a / 2)) ** 6)[:, None]
    top = prof[-1, 1]; m.tube([(0, top - .05 * s, 0), (.03 * s, top + .22 * s, 0), (.16 * s, top + .42 * s, .05 * s), (.32 * s, top + .46 * s, .1 * s)], np.array([.2, .11, .09, .11]) * s, 7, "wood", (.42, .44, .24), flute=5, solid=solid); return m


def mushroom(seed, s=.16, cap=(1.2, .22, .16), dots=True, k=3):
    r = rng(seed); m = Mesh()
    for i in range(k):
        q = s * (1 - .28 * i) * r.uniform(.85, 1.1); at = v(*(r.normal(0, s * .9, 2) * (i > 0)), 0)[[0, 2, 1]]; h = q * r.uniform(1.5, 2.1); m.lathe([(q * .32, 0), (q * .22, h * .4), (q * .2, h * .95)], 9, "skin", (1.25, 1.12, .92), at); m.lathe(np.array([(.2, -.02), (.92, -.1), (1.0, .02), (.9, .3), (.62, .56), (.3, .69), (0, .73)]) * q + [0, h * .95], 14, "fruit", np.array([[1.0, .85, .65]] * 2 + [cap] * 5), at)
        if dots:
            for j in range(9): a = j * 2.4; e = .25 + .6 * (j / 9); m.ball(q * r.uniform(.07, .13), at + v(math.cos(a) * math.cos(e) * .93, h / q * .95 + math.sin(e) * .68 + .04, math.sin(a) * math.cos(e) * .93) * q, "plaster", (1.5, 1.45, 1.3), 1, squash=(1, .5, 1))
    return m.bake_ao(.2, 10)


def leafpile(seed):
    r = rng(seed); m = Mesh()
    for i in range(16): a = r.random() * 6.28; at = v(*r.normal(0, .55, 2), 0)[[0, 2, 1]] + v(0, .025 + .01 * i / 16, 0); s = r.uniform(.12, .2); d = v(math.cos(a), r.normal(0, .15), math.sin(a)); m.card(at, d * s, np.cross(unit(d), v(0, 1, 0)) * -s + v(0, r.normal(0, .03), 0), "leaf_single", np.array([SCARLET, ORANGE, GOLD, RED][r.integers(4)]) * .95, 1, normal=v(0, 1, 0), uv=(0, 0, .5, 1) if r.random() < .7 else (.5, 0, 1, 1), base=False)
    return m


def ivy(seed, w=1.6, h=1.4, tint=RED):
    r = rng(seed); m = Mesh()
    for i in range(9): m.card(v(r.uniform(-w, w) * .4, h * r.uniform(-.25, .15), .05 + .012 * i), v(w * .55, 0, r.normal(0, .06)), v(0, h * r.uniform(.6, .9), r.normal(0, .1)), "leaf_ivy", np.array(tint) * (1 + r.normal(0, .12)), r.uniform(.65, 1), normal=unit(v(r.normal(0, .3), .4, 1)), base=False)
    return m


ASSETS = {
    **{f"tree_red_{i}": (lambda i=i: tree(10 + i, 5.6 + .5 * i, 2.9, RED, ORANGE, "leaf_oval", .34, 6, 2)) for i in range(3)},
    **{f"tree_gold_{i}": (lambda i=i: tree(20 + i, 5.8, 2.9, GOLD, AMBER, "leaf_aspen", .32, 6)) for i in range(2)},
    **{f"tree_orange_{i}": (lambda i=i: tree(30 + i, 6.2, 3.1, ORANGE, AMBER, "leaf_maple", .34, 6)) for i in range(2)},
    "tree_scarlet_0": lambda: tree(40, 7.4, 3.6, SCARLET, RED, "leaf_maple", .42, 7, density=32, mass_r=1.35, card_size=1.5), "tree_hero": hero,
    **{f"conifer_{i}": (lambda i=i: conifer(50 + i, 8 + 3 * i, 1.9 + .4 * i)) for i in range(3)},
    "shrub_red": lambda: shrub(60, RED), "shrub_gold": lambda: shrub(61, GOLD, "leaf_aspen"), "shrub_orange": lambda: shrub(62, ORANGE, "leaf_maple"),
    **{f"grass_{i}": (lambda i=i: tuft(70 + i, "grass_tuft", [(1.42, 1.12, .60), (1.50, 1.20, .68), (1.22, 1.04, .56)][i], .95, .62 + .1 * i)) for i in range(3)},
    **{f"wheat_{i}": (lambda i=i: tuft(80 + i, "grass_wheat", (1.58, 1.26, .72), 1.15, 1.2 + .12 * i, 3, .16, .22)) for i in range(3)},
    "reeds": lambda: tuft(90, "grass_reeds", (1.15, .95, .5), 1.1, 1.5), "flowers_white": lambda: tuft(91, "grass_flowers", (1.6, 1.6, 1.6), .7, .6, 2), "fern": lambda: tuft(92, "grass_fern", (1.2, .72, .32), 1.0, .7, 4),
    **{f"rock_{i}": (lambda i=i: rock(100 + i, [(1.1, .7, .9), (.75, .6, .8), (1.6, .9, 1.1), (.4, .28, .36)][i])) for i in range(4)},
    "pumpkin_0": lambda: pumpkin(1, .42).bake_ao(.5, 12), "pumpkin_1": lambda: pumpkin(2, .3, (1.4, .7, .2), 9, .9).bake_ao(.5, 12), "pumpkin_2": lambda: pumpkin(3, .56, (1.3, .56, .16), 12, .66).bake_ao(.5, 12),
    "mushroom_red": lambda: mushroom(1), "mushroom_brown": lambda: mushroom(2, .13, (.86, .52, .3), False, 4), "leafpile_0": lambda: leafpile(1), "leafpile_1": lambda: leafpile(2), "ivy_red": lambda: ivy(1), "ivy_orange": lambda: ivy(2, tint=ORANGE),
}
