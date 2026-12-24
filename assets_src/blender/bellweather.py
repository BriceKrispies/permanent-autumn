"""Bellweather Village: a dusk festival town. Tall timber townhouses in six facade types, shop and market props, a walk-in
bakery, tavern and workshop, a stone bell tower, canal quays, bridges and gallery, and the festival ground. Collider sizes for
every model live in crates/pa_world/src/footprint.rs (the bw_ entries); keep the numbers there in step with the dimensions below.

Facade extents (W2 x D2, metres, front +Z, origin on the ground in the middle of the footprint):
  bw_house_a 7.1 x 5.8   bw_house_b 5.85 x 5.1   bw_house_c 4.25 x 6.1   bw_house_d 7.35 x 5.6 (turret on one side)
  bw_house_e 8.65 x 5.7 (2.8 m passage through the middle)   bw_house_f 5.62 x 6.44
"""
from pb import *
import nature
from buildings import OAK, DARKOAK, IVORY, BRASS, CRIMSON, WARMSTONE, PLASTER, SLATE, grid, roof, door, banner, quoin, chimney, house, wheel, plinth, timber, barrel, wall

STRIPES = [(1.5, .34, .28), (1.6, 1.4, 1.15)]
GREEN = [(.42, 1.0, .62), (1.6, 1.4, 1.15)]
BLUE = [(.46, .66, 1.2), (1.6, 1.4, 1.15)]
METAL = (.42, .38, .40)
GLOW = (1.0, .66, .26)
SHINGLE = (.62, .46, .50)
RED_ROOF = (.78, .36, .30)
WALL_MAKES = {"cream": PLASTER, "ochre": (1.58, 1.22, .74), "rose": (1.5, .98, .84), "sage": (1.1, 1.36, 1.02), "sky": (.98, 1.18, 1.40)}


def tri_uv(m, i0=0, seed=0):
    """World-metre box projection for the parts from index i0, so no face carries a stretched texture."""
    for i in range(i0, len(m.P)):
        p, n = m.P[i], np.abs(m.N[i]); ax = np.argmax(n, 1)
        u = np.where(ax == 0, p[:, 2], p[:, 0]); w = np.where(ax == 1, p[:, 2], p[:, 1])
        m.U[i] = np.stack([u, w], 1) + rng(seed * 131 + i).random(2) * 5


def orient(P, N, F):
    """Flip triangles whose winding disagrees with the vertex normals."""
    F = np.array(F); c = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); bad = (c * N[F[:, 0]]).sum(1) < 0; F[bad] = F[bad][:, ::-1]; return F


def tri(m, a, b, c, mat, tint, normal, **kw):
    """One flat triangle; the winding follows `normal`."""
    P = np.array([a, b, c], float); n = unit(normal)
    m.add(P, np.tile(n, (3, 1)), P[:, [0, 2]] if abs(n[1]) > .7 else (P[:, [0, 1]] if abs(n[2]) > .5 else P[:, [2, 1]]), orient(P, np.tile(n, (3, 1)), [[0, 1, 2]]), mat, tint, **kw)


def awning(m, half, z0, y_top=2.55, y_low=2.1, depth=1.0, n=6, stripes=STRIPES):
    """Striped cloth sloping out from the wall at z0, spanning x in (-half, half), with a hem."""
    for i in range(n):
        x0, x1 = -half + 2 * half * i / n, -half + 2 * half * (i + 1) / n
        grid(m, [(x0, y_low, z0 + depth), (x1, y_low, z0 + depth), (x0, y_top, z0), (x1, y_top, z0)], 1, 3, "cloth", stripes[i % 2], lambda u, w: np.concatenate([0 * u, 0 * u, .03 * np.sin(u * 6 + w * 2)], 1), .015, solid=False)
        m.box((x1 - x0, .13, .04), ((x0 + x1) / 2, y_low - .06, z0 + depth), tint=stripes[i % 2], mat="cloth", bevel=0)


def win(m, at, face, r, w=.6, h=.88, lit=None, shutters=True, box=False, shutter=(.52, .30, .26)):
    """Light window with frame, sill and shutters; lit ones glow warm. Built facing +Z, then turned by `face` degrees."""
    lit = (r.random() < .68) if lit is None else lit
    t = Mesh(); warm = (1.0, .5 + .3 * r.random(), .16 + .14 * r.random())
    t.box((w, h, .08), (0, 0, 0), mat="glow" if lit else "canvas", tint=warm if lit else (.17, .21, .30), bevel=0)
    for x in (-w / 2, w / 2): t.box((.08, h + .14, .18), (x, 0, .05), tint=DARKOAK, bevel=0)
    for y in (-h / 2, h / 2): t.box((w + .2, .09, .2), (0, y, .06), tint=DARKOAK, bevel=0)
    t.box((.04, h, .12), (0, 0, .05), tint=DARKOAK, bevel=0); t.box((w, .04, .12), (0, .08, .05), tint=DARKOAK, bevel=0)
    t.box((w + .3, .09, .3), (0, -h / 2 - .1, .12), mat="rock", tint=IVORY, bevel=0)
    if shutters:
        for s in (-1, 1): t.box((w * .48, h + .02, .05), (s * w * .76, 0, .09), euler(0, s * r.uniform(-26, -4), r.normal(0, 1.2)), "wood", np.array(shutter) * r.uniform(.9, 1.15), 0)
    if box:
        t.box((w + .16, .16, .22), (0, -h / 2 - .26, .17), tint=OAK, bevel=0)
        for i in range(4): t.card((-w / 2 + w * i / 3, -h / 2 - .18, .2 + r.normal(0, .03)), (.34, 0, r.normal(0, .08)), (0, .3, .08), "leaf_oval" if i % 2 else "leaf_maple", nature.SCARLET if i % 2 else nature.GOLD, .95, normal=unit(v(0, .6, 1)))
    m.merge(t, euler(0, face, 0), at)


def lantern(m, at, s=1.0, tint=GLOW, cord=0.0):
    """Hanging paper lantern: a glowing body under a cap, on a cord of length `cord`."""
    x, y, z = at
    m.lathe([(0, 0), (.08 * s, .02 * s), (.11 * s, .13 * s), (.09 * s, .25 * s), (0, .28 * s)], 8, "glow", tint, at=(x, y - .28 * s, z), solid=False)
    m.box((.16 * s, .03 * s, .16 * s), (x, y + .01 * s, z), mat="metal", tint=METAL, bevel=0)
    if cord: m.tube([(x, y, z), (x, y + cord, z)], .01, 4, "wood", DARKOAK, solid=False, caps=False)


def blade_sign(m, x, y, z, tint):
    """Iron arm out from the wall at z with a board hanging from it; the board faces along the street."""
    m.beam((x, y, z), (x, y, z + .95), .06, mat="metal", tint=METAL, bevel=0)
    m.box((.06, .5, .62), (x, y - .33, z + .68), mat="wood", tint=tint, bevel=.01)
    m.ball(.1, (x, y - .68, z + .68), "brass", BRASS, 1, squash=(.5, 1, 1))


def hang_sign(m, at, tint, w=.7):
    x, y, z = at
    m.beam((x, y, z), (x + w, y, z), .05, mat="metal", tint=METAL)
    m.box((.06, .5, .6), (x + w, y - .3, z), mat="wood", tint=tint, bevel=.01)
    m.ball(.07, (x + w, y - .6, z), "brass", BRASS, 1)


def exterior(m, r, W, D, H):
    """Plinth, corner posts and timber frame on the outside of a walk-in shell (the front wall keeps its doorway)."""
    m.box((W + .2, .5, .3), (0, .25, -(D / 2 + .02)), mat="rock", tint=WARMSTONE, bevel=.03)
    for s in (-1, 1):
        m.box((.3, .5, D + .2), (s * (W / 2 + .02), .25, 0), mat="rock", tint=WARMSTONE, bevel=.03)
        for z in (-1, 1): m.beam((s * (W / 2 + .02), 0, z * (D / 2 + .02)), (s * (W / 2 + .02), H + .05, z * (D / 2 + .02)), .24, .24, tint=DARKOAK, wob=.01)
    timber(m, W, .5, H, D / 2 + .02, 180, r, 4)
    for f in (90, 270): timber(m, D, .5, H, W / 2 + .02, f, r, 3)
    m.box((W + .3, .16, D + .3), (0, H + .02, 0), mat="rock", tint=np.array(WARMSTONE) * .95, bevel=.02)


def room(W, D, H, rise, roof_tint, seed, front=True, door_w=1.6, door_h=2.4):
    """Walk-in shell: plaster walls 0.35 m thick, a 1.6 m doorway in the +Z wall, a 3 m ceiling and a pitched roof.
    Wall boxes sit exactly where footprint.rs puts its parts: back at z = -D/2 + 0.175, sides at x = +-(W/2 - 0.175),
    front jambs from the doorway edge to the wall end."""
    r = rng(seed); m = Mesh(); T = .35
    m.box((W, H, T), (0, H / 2, -D / 2 + T / 2), mat="plaster", tint=PLASTER, bevel=.02)
    for s in (-1, 1):
        m.box((T, H, D), (s * (W / 2 - T / 2), H / 2, 0), mat="plaster", tint=PLASTER, bevel=.02)
    if front:
        jw = W / 2 - door_w / 2
        for s in (-1, 1):
            m.box((jw, H, T), (s * (door_w / 2 + jw / 2), H / 2, D / 2 - T / 2), mat="plaster", tint=PLASTER, bevel=.02)
            m.box((.2, door_h + .2, .26), (s * (door_w / 2 + .1), (door_h + .2) / 2, D / 2 - .02), mat="wood", tint=DARKOAK, bevel=.01)
        m.box((door_w, H - door_h, T), (0, door_h + (H - door_h) / 2, D / 2 - T / 2), mat="plaster", tint=PLASTER, bevel=.02)
        m.box((door_w + .6, .16, .26), (0, door_h + .26, D / 2 + .02), mat="wood", tint=DARKOAK, bevel=.01)
        for s in (-1, 1):
            win(m, (s * (door_w / 2 + jw / 2), 1.7, D / 2 + .03), 0, r, .7, .9, box=True)
    m.box((W - 2 * T, .05, D - 2 * T), (0, .025, 0), mat="cobble", tint=(1.25, 1.15, 1.0), bevel=0)
    m.box((W - 2 * T, .1, D - 2 * T), (0, H - .05, 0), mat="plaster", tint=PLASTER, bevel=0)
    for x in np.linspace(-W / 2 + .9, W / 2 - .9, 4):
        m.beam((x, H - .22, -D / 2 + T), (x, H - .22, D / 2 - T), .22, .2, tint=DARKOAK)
    for s in (-1, 1):
        for z in (-D / 4, D / 4):
            win(m, (s * (W / 2 + .03), 1.7, z), 90 * s, r, .7, .9, lit=True, box=True)
    for s in (-1, 1):
        P = np.array([[s * (W / 2 + .03), H, D / 2], [s * (W / 2 + .03), H, -D / 2], [s * (W / 2 + .03), H + rise * .97, 0]], float)
        m.add(P, np.tile([s, 0, 0], (3, 1)), P[:, [2, 1]], [[0, 1, 2]] if s > 0 else [[1, 0, 2]], "plaster", PLASTER)
    roof(m, W, D, H, rise, r, roof_tint, .45, .18)
    chimney(m, -W * .22, -D * .2, H + rise * .25, H + rise + 1.0, r)
    exterior(m, r, W, D, H)
    return m


def dormer(m, at, face, r, wall, tint, s=1.0):
    """Gabled dormer with a window, built facing +Z with its sill at y = 0 and turned by `face` degrees."""
    t = Mesh(); t.box((1.1, 1.3, 1.4), (0, .4, 0), mat="plaster", tint=wall, bevel=0)
    win(t, (0, .42, .72), 0, r, .46, .66, shutters=False)
    for e in (-1, 1): t.box((.78, .07, 1.7), (e * .31, 1.33, 0), euler(0, 0, -e * 38), "shingles", tint, 0)
    tri(t, (-.62, 1.05, .72), (.62, 1.05, .72), (0, 1.53, .72), "plaster", wall, (0, 0, 1))
    for e in (-1, 1): t.beam((e * .62, 1.05, .74), (0, 1.55, .74), .08, .08, tint=DARKOAK)
    m.merge(t, euler(0, face, 0), at, s)


def roof_at(W2, D2, top, rise, x, t, over=.55, sag=.22):
    """Point on the front slope of roof() at lateral x and fraction t from the eave (0) to the ridge (1): (z, y)."""
    w, d = W2 / 2 + over, D2 / 2 + over * .8; ey = top - rise * over * .8 / (D2 / 2) * .75; u = (x + w) / (2 * w)
    return d * (1 - t), ey + (top + rise - ey) * t - sag * 4 * u * (1 - u) * t - .26 * math.sin(t * math.pi)


def gables_x(m, W2, D2, top, rise, wall, r):
    for s in (-1, 1):
        P = v(0, 0, 0) + [[s * W2 / 2, top, D2 / 2], [s * W2 / 2, top, -D2 / 2], [s * W2 / 2, top + rise * .97, 0]]
        m.add(P, np.tile([s, 0, 0], (3, 1)), P[:, [2, 1]], [[0, 1, 2]] if s > 0 else [[1, 0, 2]], "plaster", wall); x = s * (W2 / 2 + .03)
        m.beam((x, top, 0), (x, top + rise * .93, 0), .17, .16, tint=DARKOAK)
        for z in (-1, 1): m.beam((x, top + .05, z * D2 * .42), (x, top + rise * .52, 0), .15, .14, tint=DARKOAK)
        win(m, (s * (W2 / 2 + .04), top + rise * .3, 0), 90 * s, r, .46, .6, shutters=False)


def gables_z(m, W2, D2, top, rise, wall, r):
    """Front and back gables of a roof whose ridge runs front to back, with a tie beam, king post, braces and attic window."""
    for s in (-1, 1):
        z = s * (D2 / 2)
        tri(m, (-W2 / 2, top, z), (W2 / 2, top, z), (0, top + rise * .97, z), "plaster", wall, (0, 0, s))
        z = s * (D2 / 2 + .03); m.beam((-W2 / 2, top + .06, z), (W2 / 2, top + .06, z), .16, .14, tint=DARKOAK)
        m.beam((0, top, z), (0, top + rise * .93, z), .15, .14, tint=DARKOAK)
        for e in (-1, 1): m.beam((e * W2 * .26, top + .06, z), (0, top + rise * .52, z), .12, .12, tint=DARKOAK)
        win(m, (0, top + rise * .3, z + s * .02), 0 if s > 0 else 180, r, .5, .72, shutters=False)
    m.beam((0, top + rise * .66, D2 / 2 + .02), (0, top + rise * .66, D2 / 2 + 1.05), .12, .12, tint=DARKOAK)
    m.tube([(0, top + rise * .66, D2 / 2 + 1.0), (0, top + rise * .66 - 1.2, D2 / 2 + 1.0)], .015, 4, "wood", DARKOAK, solid=False, caps=False)


def roof_z(m, W2, D2, top, rise, r, tint, over=.5):
    """Gable roof with the ridge running front to back: a roof() turned a quarter."""
    t = Mesh(); roof(t, D2, W2, top, rise, r, tint, over); m.merge(t, euler(0, 90, 0))


def arch(m, cx, cy, R, depth, zs, n=9, tint=IVORY, r=None, th=.4, rot_y=0):
    """Ring of separate voussoirs of inner radius R, centred (cx, cy), on the planes z in zs."""
    r = r or rng(7)
    for z in zs:
        for i in range(n):
            a = math.pi * (i + .5) / n; rr = R + th / 2
            wd = (math.pi * (R + th / 2) / n) * 1.04 * (1.2 if i == n // 2 else 1)
            m.box((wd, th * (1.25 if i == n // 2 else 1), depth), (cx + math.cos(a) * rr, cy + math.sin(a) * rr, z), euler(0, 0, math.degrees(a) + 90), "rock", np.array(tint) * r.uniform(.85, 1.05), .02, .008, i)


def townhouse(seed, W=5.6, D=5.0, floors=(2.6, 2.3), rise=3.6, wall=PLASTER, roof_t=SLATE, jetty=.28, timbered=True, bays=3, dormers=1, gable_front=False, door_x=0.0, door_t=(.60, .24, .19),
              sign=None, awn=None, passage=0.0, stone=IVORY, chim=(.3, -.3), extra=None, shift=0.0, back_wins=2, flower=True):
    """Timber townhouse: stone ground floor on a deep plinth, jettied upper floors with string courses and corbels, steep roof,
    dormers, chimneys of different heights. Front +Z. Extents W + jetty by D + 2 jetty."""
    r = rng(seed); m = Mesh(); h0 = floors[0]; W2, D2 = W + jetty, D + 2 * jetty
    m.box((W + .24, 1.6, D + .24), (0, -.75, 0), mat="rock", tint=np.array(stone) * .78, bevel=.05)
    if passage:
        pw = passage / 2; side = (W - passage) / 2; ah = h0 - .55
        for s in (-1, 1):
            m.box((side, h0 + .5, D), (s * (pw + side / 2), h0 / 2 - .25, 0), mat="masonry", tint=stone, bevel=.04)
            for z in (-1, 1): m.beam((s * pw, 0, z * (D / 2 + .02)), (s * pw, ah - pw, z * (D / 2 + .02)), .3, .22, mat="rock", tint=stone, bevel=.03)
        m.box((passage, .55, D), (0, h0 - .275, 0), mat="masonry", tint=stone, bevel=0)
        P, N = [], []
        for a in np.linspace(0, math.pi, 13):
            for z in (-D / 2, D / 2): P.append([pw * math.cos(a), (ah - pw) + pw * math.sin(a), z]); N.append([-math.cos(a), -math.sin(a), 0])
        P = np.array(P, float); N = np.array(N, float); F = [[2 * i, 2 * i + 1, 2 * i + 2] for i in range(12)] + [[2 * i + 1, 2 * i + 3, 2 * i + 2] for i in range(12)]
        m.add(P, N, np.stack([P[:, 2], P[:, 0] + P[:, 1]], 1), orient(P, N, F), "masonry", np.array(stone) * .8)
        arch(m, 0, ah - pw, pw, .3, (D / 2 + .05, -D / 2 - .05), 9, stone, r, .34)
    else:
        m.box((W, h0 + .5, D), (0, h0 / 2 - .25, 0), mat="masonry", tint=stone, bevel=.04)
    for x in (-W / 2, W / 2):
        for z in (-D / 2, D / 2): quoin(m, x, z, h0, r, stone, .42)
    for i in range(9):
        x = -W / 2 + W * i / 8
        for s in (-1, 1): m.box((.16, .18, .6), (x, h0 - .06, s * (D / 2 + .12)), tint=DARKOAK, bevel=0)
    y = h0; fl = []
    for k, h in enumerate(floors[1:]):
        m.box((W2, h, D2), (0, y + h / 2, 0), mat="plaster", tint=wall, bevel=0)
        m.box((W2 + .12, .17, D2 + .12), (0, y + .03, 0), mat="rock", tint=np.array(stone) * .92, bevel=.02)
        if timbered:
            for z, f in ((D2 / 2 + .02, 0), (D2 / 2 + .02, 180)): timber(m, W2, y, y + h, z, f, r, bays)
            for f in (90, 270): timber(m, D2, y, y + h, W2 / 2 + .02, f, r, 3)
        fl.append((y, h)); y += h
    top = y
    m.box((W2 + .22, .2, D2 + .22), (0, top + .02, 0), mat="rock", tint=np.array(stone) * .92, bevel=.02)
    for k, (y0, h) in enumerate(fl):
        for i in range(bays):
            x = -W2 / 2 + W2 * (i + .5) / bays
            win(m, (x, y0 + h * .52, D2 / 2 + .07), 0, r, .6, .86, box=flower and k == 0)
        for e in range(back_wins): win(m, ((e - (back_wins - 1) / 2) * W2 * .4, y0 + h * .52, -D2 / 2 - .07), 180, r, .56, .8)
        for s in (-1, 1):
            for z in (-D2 * .2, D2 * .2): win(m, (s * (W2 / 2 + .07), y0 + h * .52, z), 90 * s, r, .56, .8)
    if not passage:
        for x in (-W * .3, W * .3):
            if abs(x - door_x) > 1.3: win(m, (x, h0 * .55, D / 2 + .04), 0, r, .6, .9, box=flower)
        door(m, (door_x, 0, D / 2 + .03), 0, r, 1.05, 2.0, door_t)
    for s in (-1, 1): win(m, (s * (W2 / 2 + .07), h0 * .55, D * .15), 90 * s, r, .5, .8, shutters=False)
    if gable_front:
        gables_z(m, W2, D2, top, rise, wall, r); roof_z(m, W2, D2, top, rise, r, roof_t)
    else:
        gables_x(m, W2, D2, top, rise, wall, r); roof(m, W2, D2, top, rise, r, roof_t)
        for i in range(dormers):
            xs = [0.0] if dormers == 1 else np.linspace(-W2 * .24, W2 * .24, dormers)
            x = float(xs[i]); z, yy = roof_at(W2, D2, top, rise, x, .42); dormer(m, (x, yy - .15, z - .12), 0, r, wall, roof_t)
    for k, cx in enumerate(chim):
        chimney(m, cx * W, (-.1 - .1 * k) * D if not gable_front else cx * 0, top + rise * .2, top + rise + r.uniform(.5, 2.5), r, r.uniform(.62, .8))
    if awn: awning(m, W * .42, D2 / 2 + .04, h0 * .98, h0 * .8, .95, 6, awn)
    if sign is not None: blade_sign(m, W2 * .36, h0 + .1, D2 / 2 + .06, sign)
    banner(m, (-W2 * .45 if W2 > 5 else W2 * .4, h0 + fl[0][1] * .96, D2 / 2 + .1), 0, .5, 1.5, CRIMSON if seed % 2 else (.3, .5, .9))
    iv = nature.ivy(seed, 1.8, 1.7, nature.RED); m.merge(iv, np.eye(3), (-W * .43, h0 * .8, D / 2 + .06))
    if extra: extra(m, r, W2, D2, top)
    m.paint(dirt_gradient(1.0))
    if shift:
        o = Mesh(); o.merge(m, np.eye(3), (shift, 0, 0)); m = o
    return m.bake_ao(1.5, 16)


def shophouse():
    """Two-storey timber house with a striped awning and counter over its shop front (7.1 x 5.8)."""
    m = house(21, 6.8, 5.2, 2.5, 2.2, 3.4, .3, SLATE, 4)
    r = rng(22); m.box((7.0, 1.4, 5.4), (0, -.8, 0), mat="rock", tint=np.array(IVORY) * .78, bevel=.05)
    awning(m, 3.0, 2.92)
    m.box((2.0, .9, .6), (1.6, .45, 3.2), mat="wood", tint=OAK, bevel=.02)
    for i in range(3):
        m.ball(.12, (1.1 + i * .5, 1.0, 3.2), "pumpkin" if i % 2 else "fruit", (1.2, .5, .2) if i % 2 else (1.1, .2, .17), 1)
    chimney(m, -2.0, .6, 5.2, 8.9, r, .66)
    return m


def lean_house():
    """Gabled house leaning 1.6 degrees off true, the whole model turned together (5.85 x 5.1)."""
    h = house(23, 5.6, 4.6, 2.2, 2.0, 3.0, .25, (.66, .40, .36), 3, False)
    m = Mesh()
    m.merge(h, euler(0, 0, 1.6))
    r = rng(24); m.box((5.8, 1.4, 4.8), (0, -.8, 0), mat="rock", tint=np.array(IVORY) * .78, bevel=.05)
    chimney(m, -1.5, .5, 4.4, 8.6, r, .6)
    z, y = roof_at(5.85, 5.1, 4.2, 3.0, 0, .42); dormer(m, (0, y - .15, z - .12), 0, r, PLASTER, (.66, .40, .36))
    return m


def tall_house():
    """Tall narrow gabled house: three storeys under a steep front gable with a hoist beam (4.5 x 6.1)."""
    return townhouse(41, 4.0, 5.6, (2.8, 2.5, 2.3), 4.2, wall=WALL_MAKES["ochre"], roof_t=RED_ROOF, jetty=.25, bays=2, dormers=0, gable_front=True, door_x=0.0, door_t=(.25, .45, .35), sign=OAK, chim=(.34,), back_wins=1)


def guild_house():
    """Merchants' house with a crow-stepped front gable (5.62 x 6.45)."""
    def steps(m, r, W2, D2, top):
        for i in range(6):
            w = W2 * (1 - i * .165)
            m.box((w, .56, .34), (0, top + .28 + i * .56, D2 / 2 - .12), mat="masonry", tint=np.array(IVORY) * r.uniform(.9, 1.02), bevel=.03)
            m.box((w + .1, .08, .4), (0, top + .58 + i * .56, D2 / 2 - .12), mat="rock", tint=WARMSTONE, bevel=.015)
        m.ball(.18, (0, top + 3.55, D2 / 2 - .12), "brass", BRASS, 1)
        win(m, (0, top + 1.3, D2 / 2 + .06), 0, r, .5, .8, lit=True, shutters=False)
    return townhouse(43, 5.4, 6.0, (2.8, 2.5, 2.2), 3.7, wall=WALL_MAKES["sage"], roof_t=(.5, .42, .56), jetty=.22, bays=3, dormers=0, gable_front=True, door_x=1.0, door_t=(.5, .3, .5), awn=GREEN, chim=(-.3,), extra=steps)


def turret_house():
    """Corner house with a round turret under a tall conical roof on its right-hand corner (7.35 x 5.6, turret included)."""
    W, D, jet = 5.4, 5.0, .28; W2, D2 = W + jet, D + 2 * jet; R = 1.45; cx, cz = W2 / 2 + .2, D2 / 2 - R + .03

    def tur(m, r, W2_, D2_, top):
        wall = WALL_MAKES["rose"]; yt = top + .9
        m.lathe([(R + .12, -1.5), (R + .12, .0), (R, .0), (R, yt)], 14, "plaster", wall, at=(cx, 0, cz), uscale=10)
        for y in (2.6, 5.0):
            m.lathe([(R, y), (R + .13, y + .05), (R + .13, y + .17), (R, y + .22)], 14, "rock", IVORY, at=(cx, 0, cz), uscale=10)
        for k, y in enumerate((1.5, 3.9, 6.2)):
            for a in (-.9, 0.0, .9): win(m, (cx + (R + .02) * math.sin(a + .45), y, cz + (R + .02) * math.cos(a + .45)), math.degrees(a + .45), r, .36, .62, shutters=False)
        for i in range(14):
            a = i / 14 * math.tau
            m.box((.5, .3, .4), (cx + math.sin(a) * (R + .12), yt - .12, cz + math.cos(a) * (R + .12)), euler(0, math.degrees(a), 0), mat="rock", tint=WARMSTONE, bevel=.02)
        tints = [(.80, .36, .30), (.70, .30, .27), (.80, .36, .30), (.62, .28, .26), (.80, .36, .30), (.70, .30, .27)]
        m.lathe([(R + .6, yt), (R + .38, yt + .32), (R * .8, yt + 1.7), (R * .46, yt + 3.5), (.2, yt + 5.0), (0, yt + 5.4)][:6], 14, "shingles", [tints[i % 6] for i in range(6)], at=(cx, 0, cz), uscale=14)
        m.tube([(cx, yt + 5.3, cz), (cx, yt + 6.6, cz)], .04, 5, "brass", BRASS); m.ball(.13, (cx, yt + 5.35, cz), "brass", BRASS, 1)
        m.card((cx + .35, yt + 6.2, cz), (.7, 0, 0), (0, .4, 0), "cloth", CRIMSON, normal=v(0, 0, 1))
        m.card((cx + .35, yt + 6.2, cz), (-.7, 0, 0), (0, .4, 0), "cloth", CRIMSON, normal=v(0, 0, -1))
    return townhouse(45, W, D, (2.7, 2.4, 2.1), 3.4, wall=WALL_MAKES["sky"], roof_t=(.46, .40, .52), jetty=jet, bays=3, dormers=1, door_x=-.9, door_t=(.7, .5, .2), sign=CRIMSON, chim=(-.3,), extra=tur, shift=-(cx + R + (-W2 / 2)) / 2, back_wins=2)


def arcade_house():
    """House with a 2.8 m arched passage through its ground floor, a stone arcade front and two jettied floors (8.65 x 5.7)."""
    def shop(m, r, W2, D2, top):
        for s in (-1, 1):
            win(m, (s * 3.05, 1.7, D2 / 2 - .22), 0, r, .9, 1.4, lit=True, box=True)
            m.box((.5, 3.0, .6), (s * 4.0, 1.4, D2 / 2 - .3), mat="rock", tint=IVORY, bevel=.04)
        for s in (-1, 1):
            t = Mesh(); awning(t, .95, 0, 2.75, 2.35, .85, 3, STRIPES); m.merge(t, np.eye(3), (s * 3.05, 0, D2 / 2 - .2))
        lantern(m, (0, 2.95, D2 / 2 + .1), 1.2, cord=.4)
    return townhouse(47, 8.4, 5.2, (3.4, 2.5, 2.2), 3.8, wall=WALL_MAKES["cream"], roof_t=(.74, .40, .34), jetty=.25, bays=4, dormers=2, door_x=0, passage=2.8, sign=OAK, chim=(.34, -.34), extra=shop, flower=True)


def tower_window(m, at, face, r, w=.9, h=2.6, lit=True):
    """Pointed window with a dressed stone surround, facing +Z before `face`."""
    t = Mesh(); t.box((w, h, .12), (0, 0, 0), mat="glow" if lit else "canvas", tint=(1.0, .6, .22) if lit else (.17, .21, .30), bevel=0)
    for s in (-1, 1): t.box((.22, h + .1, .34), (s * (w / 2 + .1), 0, .1), mat="rock", tint=IVORY, bevel=.02)
    for e in (-1, 1):
        t.box((w * .66, .2, .34), (e * w * .25, h / 2 + .22, .1), euler(0, 0, -e * 36), "rock", IVORY, .02)
        t.box((.04, h, .14), (0, 0, .05), tint=DARKOAK, bevel=0)
    tri(t, (-w / 2 - .02, h / 2, .08), (w / 2 + .02, h / 2, .08), (0, h / 2 + w * .7, .08), "glow" if lit else "canvas", (1.0, .6, .22) if lit else (.17, .21, .30), (0, 0, 1))
    t.box((w + .6, .16, .46), (0, -h / 2 - .1, .16), mat="rock", tint=IVORY, bevel=.02)
    t.box((.05, h + w * .7, .14), (0, w * .35, .06), tint=DARKOAK, bevel=0)
    m.merge(t, euler(0, face, 0), at)


def clock_face(m, at, face, R=1.9):
    """Painted clock dial with a brass ring, twelve ticks and two hands."""
    t = Mesh(); R0 = euler(90, 0, 0)
    t.lathe([(R, 0), (0, 0)], 28, "canvas", (1.6, 1.52, 1.3), rot=R0, at=(0, 0, .02))
    t.lathe([(R + .02, -.02), (R + .16, .02), (R + .16, .13), (R + .02, .16)], 28, "brass", BRASS, rot=R0, at=(0, 0, 0))
    for i in range(12):
        a = i / 12 * math.tau; q = R * .83
        t.box((.1 if i % 3 else .16, .3 if i % 3 else .4, .05), (math.sin(a) * q, math.cos(a) * q, .08), euler(0, 0, -math.degrees(a)), "metal", (.12, .1, .12), 0)
    for ang, L, wd in ((-50, R * .52, .16), (115, R * .8, .1)):
        a = math.radians(ang); t.box((wd, L, .06), (math.sin(a) * L / 2, math.cos(a) * L / 2, .12), euler(0, 0, -ang), "metal", (.1, .08, .1), 0)
    t.ball(.14, (0, 0, .15), "brass", BRASS, 1)
    m.merge(t, euler(0, face, 0), at)


BELL_OUT = [(.70, 0), (.69, .05), (.60, .16), (.54, .42), (.44, .78), (.35, 1.12), (.31, 1.32), (.24, 1.48), (.12, 1.56), (0, 1.59)]
BELL_IN = [(0, 1.40), (.2, 1.38), (.28, 1.2), (.36, .86), (.45, .45), (.55, .10)]
BRONZE = (.80, .50, .26)
PATINA = (.36, .64, .52)


def bell(m, at=(0, 0, 0), s=1.0):
    """Cast bronze bell hanging with its rim at `at`: flared body with a rolled lip and sound bands, a verdigris shoulder, a dark
    hollow with a clapper, a crown with loops. Profiles run upward on the outside and downward on the inside. No glow."""
    x, y, z = at
    hs = [h for _, h in BELL_OUT]; rs = [r for r, _ in BELL_OUT]
    m.lathe([(rr * s, hh * s) for rr, hh in BELL_OUT], 20, "brass", BRONZE, at=at)
    m.lathe([((rr + .014) * s, hh * s) for rr, hh in BELL_OUT if hh >= .95] + [(0, 1.605 * s)], 20, "brass", PATINA, at=at)
    m.lathe([(rr * s, hh * s) for rr, hh in BELL_IN], 20, "brass", np.array(BRONZE) * .4, at=at, solid=False)
    m.lathe([(.62 * s, 0), (.74 * s, .02 * s), (.77 * s, .07 * s), (.73 * s, .12 * s), (.64 * s, .14 * s)], 20, "brass", np.array(BRONZE) * 1.1, at=at)
    for yy in (.3, .62, 1.0):
        rr = float(np.interp(yy, hs, rs))
        m.lathe([((rr + .005) * s, (yy - .035) * s), ((rr + .035) * s, yy * s), ((rr + .005) * s, (yy + .035) * s)], 20, "brass", np.array(BRONZE) * 1.15, at=at)
    m.beam((x, y + 1.25 * s, z), (x, y + .26 * s, z), .05 * s, .05 * s, mat="metal", tint=METAL, bevel=0)
    m.ball(.1 * s, (x, y + .2 * s, z), "metal", METAL, 1)
    for a in (0, 90):
        m.beam((x - .16 * s * (a == 0), y + 1.6 * s, z - .16 * s * (a == 90)), (x + .16 * s * (a == 0), y + 1.6 * s, z + .16 * s * (a == 90)), .07 * s, .07 * s, mat="metal", tint=METAL, bevel=0)
    m.box((.3 * s, .12 * s, .12 * s), (x, y + 1.7 * s, z), mat="metal", tint=METAL, bevel=0)


def tower():
    """Bell tower: a stone plinth and shaft with string courses, angle buttresses and ashlar relief, a clock stage, an open
    belfry with a great bell, and a steep four-sided shingled spire with eight dormers, pinnacles and a vane.
    9.2 m square at the base (collider 4.55 half width), 54 m tall."""
    r = rng(31); m = Mesh(); S = 3.6
    m.box((9.2, .7, 9.2), (0, .2, 0), mat="rock", tint=WARMSTONE, bevel=.06)
    m.box((8.3, .6, 8.3), (0, .85, 0), mat="rock", tint=np.array(WARMSTONE) * 1.04, bevel=.05)
    m.box((2 * S, 16.0, 2 * S), (0, 9.0, 0), mat="masonry", tint=IVORY, bevel=.05, wob=.012, seed=4)
    m.box((6.7, 7.2, 6.7), (0, 20.2, 0), mat="masonry", tint=IVORY, bevel=.05, wob=.012, seed=5)
    for y, w_ in ((5.4, 7.7), (11.0, 7.7), (16.9, 7.6)):
        m.box((w_, .3, w_), (0, y, 0), mat="rock", tint=WARMSTONE, bevel=.03)
        m.box((w_ + .25, .12, w_ + .25), (0, y + .2, 0), mat="rock", tint=np.array(WARMSTONE) * .94, bevel=.02)
    for sx in (-1, 1):
        for sz in (-1, 1):
            for (y0, h, wd, off) in ((.9, 6.0, 1.45, .33), (6.9, 5.2, 1.2, .24), (12.1, 4.6, .98, .14)):
                c = (sx * (S + off - .05), sz * (S + off - .05))
                m.box((wd, h, wd), (c[0], y0 + h / 2, c[1]), mat="masonry", tint=np.array(IVORY) * r.uniform(.94, 1.02), bevel=.04)
                m.box((wd + .22, .2, wd + .22), (c[0], y0 + h + .1, c[1]), mat="rock", tint=WARMSTONE, bevel=.03)
    for i in range(110):
        f = int(r.integers(4)); y = r.uniform(1.4, 16.0); lat = r.uniform(-2.6, 2.6); a = (S + .05) if y < 16.9 else 3.38
        t = Mesh(); t.box((r.uniform(.55, 1.0), r.uniform(.26, .4), .14), (0, 0, 0), mat="rock", tint=np.array(IVORY) * r.uniform(.8, 1.04), bevel=.03, wob=.01, seed=i)
        R = euler(0, 90 * f, 0); m.merge(t, euler(0, 90 * f + r.normal(0, 1), 0), tuple(R @ np.array([lat, y, a])))
    for k, (top_, wd_) in enumerate(((.95, 3.4), (.65, 3.2), (.35, 3.0))):
        m.box((wd_, top_ + .2, .6), (0, (top_ - .2) / 2, 4.5 + .6 * k), mat="rock", tint=np.array(WARMSTONE) * r.uniform(.95, 1.04), bevel=.03)
    door(m, (0, 1.1, S + .04), 0, r, 1.7, 3.0, (.42, .2, .16))
    arch(m, 0, 4.1, 1.15, .5, (S + .08,), 11, IVORY, r, .5)
    for sx in (-1, 1): m.box((.5, 3.0, .5), (sx * 1.4, 2.6, S + .06), mat="rock", tint=IVORY, bevel=.03)
    lamp_ = Mesh(); lantern(lamp_, (0, 0, 0), 1.6); m.merge(lamp_, np.eye(3), (0, 5.9, S + .5))
    m.beam((0, 5.9, S + .05), (0, 5.9, S + .5), .08, mat="metal", tint=METAL, bevel=0)
    for f in range(4):
        R = euler(0, 90 * f, 0); put = lambda p, R=R: tuple(R @ np.array(p, float))
        for e in (-1, 1): tower_window(m, put((e * 1.6, 8.0, S + .08)), 90 * f, r, .8, 2.3, e < 0 or f % 2 == 0)
        tower_window(m, put((0, 14.2, S + .08)), 90 * f, r, 1.0, 2.9, True)
        clock_face(m, put((0, 20.2, 3.36)), 90 * f)
        for e in (-1, 1): banner(m, put((e * 2.55, 11.7, S + .12)), 90 * f, .8, 3.3, CRIMSON if (f + e) % 2 else (.34, .52, 1.0))
    m.box((7.6, .5, 7.6), (0, 24.2, 0), mat="rock", tint=WARMSTONE, bevel=.04)
    for f in range(4):
        R = euler(0, 90 * f, 0)
        for i in range(11): m.merge(_corbel(r), R, tuple(R @ np.array([-3.4 + 6.8 * i / 10, 23.7, 3.62])))
    m.box((7.5, .6, 7.5), (0, 24.65, 0), mat="masonry", tint=np.array(IVORY) * .95, bevel=.03)
    m.box((6.6, .34, 6.6), (0, 24.9, 0), mat="wood", tint=OAK, bevel=.02)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.box((1.4, 6.4, 1.4), (sx * 2.35, 28.2, sz * 2.35), mat="masonry", tint=IVORY, bevel=.04)
            m.box((1.65, .3, 1.65), (sx * 2.35, 25.1, sz * 2.35), mat="rock", tint=WARMSTONE, bevel=.03)
    for f in range(4):
        R = euler(0, 90 * f, 0); t = Mesh()
        t.box((3.4, 1.05, .5), (0, 25.85, 2.82), mat="masonry", tint=IVORY, bevel=.03)
        for i in range(7): t.box((.18, .75, .2), (-1.2 + i * .4, 25.9, 3.12), mat="rock", tint=WARMSTONE, bevel=.02)
        t.box((3.7, .16, .6), (0, 26.45, 2.85), mat="rock", tint=WARMSTONE, bevel=.02)
        arch(t, 0, 29.1, 1.7, .5, (3.05,), 11, IVORY, r, .46)
        t.box((6.6, 1.0, .55), (0, 31.55, 3.05), mat="masonry", tint=np.array(IVORY) * .98, bevel=.03)
        for i in range(8): t.ball(.17, (-2.8 + i * .8, 32.2, 3.05), "rock", WARMSTONE, 1)
        m.merge(t, R)
    m.box((7.4, .38, 7.4), (0, 32.25, 0), mat="rock", tint=WARMSTONE, bevel=.04)
    m.beam((-2.5, 30.6, 0), (2.5, 30.6, 0), .46, .46, tint=DARKOAK, wob=.01)
    bell(m, (0, 27.0, 0), 1.9)
    m.tube([(0, 29.8, 0), (0, 30.6, 0)], .13, 8, "metal", METAL)
    m.merge(wheel(1.15, 10), np.eye(3), (1.5, 28.4, 0)); m.beam((0, 29.6, 0), (1.5, 29.2, 0), .1, .1, tint=OAK)
    ys = [32.4, 33.2, 35.4, 39.2, 43.8, 48.0, 50.6, 51.4]; rs = [6.25, 5.85, 5.1, 3.9, 2.55, 1.35, .45, 0.0]
    bands = [(.80, .36, .30), (.64, .28, .26), (.80, .36, .30), (.44, .42, .56), (.80, .36, .30), (.64, .28, .26), (.80, .36, .30), (.64, .28, .26)]
    m.lathe(list(zip(rs, ys)), 4, "shingles", bands, rot=euler(0, 45, 0), uscale=18)
    for i in range(4):
        a = math.radians(45 + 90 * i); d = v(math.sin(a), 0, math.cos(a))
        m.beam(d * rs[1] + v(0, ys[1], 0), d * rs[6] + v(0, ys[6], 0), .3, .26, mat="rock", tint=WARMSTONE, bevel=.03)
        for j in range(5):
            yy = ys[1] + (ys[6] - ys[1]) * (j + .5) / 5; rr = float(np.interp(yy, ys[::1], rs))
            m.ball(.2, tuple(d * rr + v(0, yy, 0)), "rock", WARMSTONE, 1)
    face_r = lambda y: float(np.interp(y, ys, rs)) / math.sqrt(2)
    for f in range(4):
        R = euler(0, 90 * f, 0)
        for yd, sc in ((37.2, 1.15), (44.0, .8)): dormer(m, tuple(R @ np.array([0, yd, face_r(yd) - .1])), 90 * f, r, IVORY, SHINGLE, sc)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.lathe([(.62, 0), (.5, .35), (.5, 1.5), (.34, 1.7), (.3, 3.1), (0, 4.4)], 4, "rock", WARMSTONE, at=(sx * 3.1, 32.4, sz * 3.1), rot=euler(0, 45, 0), uscale=4)
            m.ball(.14, (sx * 3.1, 36.9, sz * 3.1), "brass", BRASS, 1)
    m.tube([(0, 50.8, 0), (0, 54.2, 0)], [.14, .05], 6, "brass", BRASS); m.ball(.34, (0, 51.4, 0), "brass", BRASS, 2)
    m.beam((-.9, 53.3, 0), (1.1, 53.3, 0), .07, .07, mat="brass", tint=BRASS, bevel=0)
    tri(m, (1.1, 53.3, .02), (1.8, 53.3, .02), (1.1, 53.75, .02), "brass", BRASS, (0, 0, 1)); tri(m, (1.1, 53.3, -.02), (1.8, 53.3, -.02), (1.1, 53.75, -.02), "brass", BRASS, (0, 0, -1))
    m.card((-.9, 53.0, 0), (.9, 0, 0), (0, .8, 0), "cloth", CRIMSON, normal=v(0, 0, 1)); m.card((-.9, 53.0, 0), (-.9, 0, 0), (0, .8, 0), "cloth", CRIMSON, normal=v(0, 0, -1))
    return m.bake_ao(2.0, 18)


def _corbel(r):
    t = Mesh(); t.box((.34, .34, .62), (0, 0, 0), mat="rock", tint=WARMSTONE, bevel=.03); t.box((.28, .5, .36), (0, -.24, -.13), mat="rock", tint=IVORY, bevel=.03); return t


def bakery():
    """Walk-in bakery: brick oven at the back, a counter on the right, loaves and an awning over the door."""
    m = room(6.4, 5.0, 3.0, 2.6, (.80, .42, .30), 51)
    m.box((1.6, 1.2, 1.0), (0, .6, -1.6), mat="masonry", tint=IVORY, bevel=.04)
    m.lathe([(.8, 1.2), (.6, 1.5), (.25, 1.68), (0, 1.72)], 14, "masonry", WARMSTONE, at=(0, 0, -1.6))
    m.box((.7, .45, .06), (0, .42, -1.09), mat="glow", tint=(1.0, .6, .25), bevel=0)
    m.box((.8, 1.0, 2.2), (2.1, .5, 0), mat="wood", tint=OAK, bevel=.02)
    for i in range(5):
        m.ball(.13, (2.0 + .05 * (i % 2), 1.1, -.8 + i * .4), "straw", (1.5, 1.15, .6), 1, squash=(1.2, .7, 1))
    for y in (1.1, 1.6):
        m.box((.3, .08, 2.4), (-2.7, y, .6), mat="wood", tint=OAK, bevel=.01)
    awning(m, 1.9, 2.55, 2.75, 2.35, 1.0, 6)
    blade_sign(m, -1.9, 2.75, 2.58, OAK)
    return m.bake_ao(1.4, 16)


def tavern():
    """Walk-in tavern: a long bar on the left, two tables, a sign over the door, larger than the bakery."""
    m = room(8.0, 6.0, 3.0, 3.6, (.62, .36, .30), 52)
    m.box((.9, 1.1, 4.0), (-2.9, .55, 0), mat="wood", tint=DARKOAK, bevel=.02)
    m.box((.5, .08, 4.1), (-2.55, 1.12, 0), mat="wood", tint=OAK, bevel=.01)
    for z in (-1.2, 1.3):
        m.box((1.0, .08, 1.0), (1.2, .92, z), mat="wood", tint=OAK, bevel=.01)
        for x, zz in ((.75, z - .4), (1.65, z + .4), (.75, z + .4), (1.65, z - .4)):
            m.beam((x, 0, zz), (x, .9, zz), .08, tint=DARKOAK)
        m.lathe([(0, 0), (.06, .02), (.07, .12), (0, .12)], 8, "brass", BRASS, at=(1.2 + .2, .92, z - .1))
    blade_sign(m, -1.3, 2.95, 3.05, CRIMSON)
    awning(m, 1.3, 3.05, 2.9, 2.5, .9, 4, STRIPES)
    for i in range(3):
        m.ball(.14, (3.0, 2.2, -2.2 + i * .45), "ember", (1.0, .45, .1), 1, solid=False)
    lantern(m, (-1.0, 2.55, 3.2), 1.0, cord=.35); lantern(m, (1.0, 2.55, 3.2), 1.0, cord=.35)
    return m.bake_ao(1.4, 16)


def workshop():
    """Open-fronted workshop: a bench and a wheel against the back wall; the front has only a lintel."""
    m = room(6.0, 5.0, 2.8, 2.4, (.86, .56, .40), 53, front=False)
    m.box((6.0, .3, .3), (0, 2.65, 2.5), mat="wood", tint=DARKOAK, bevel=.01)
    m.box((1.8, 1.0, .9), (-1.8, .5, -1.5), mat="wood", tint=OAK, bevel=.02)
    m.merge(wheel(.9, 8), euler(0, 0, 0), (2.2, 1.1, -1.9))
    for x, y in ((-2.6, 1.6), (-2.2, 1.7), (-0.6, 1.4)):
        m.box((.16, .5, .06), (x, y, -2.1), mat="wood", tint=DARKOAK, bevel=.01)
    for s in (-1, 1): m.beam((s * 2.9, 0, 2.55), (s * 2.9, 2.7, 2.55), .24, .24, tint=DARKOAK, wob=.01)
    blade_sign(m, 2.0, 2.45, 2.7, OAK)
    return m.bake_ao(1.4, 16)


def table():
    """Abandoned festival table: oak top, crimson cloth hanging to one side, a brass jug and a pumpkin."""
    m = Mesh()
    m.box((2.2, .08, .9), (0, .9, 0), tint=OAK, bevel=.01)
    for x in (-1, 1):
        for z in (-1, 1):
            m.beam((x * .95, 0, z * .35), (x * .95, .88, z * .35), .09, tint=DARKOAK)
    grid(m, [(-1.1, .95, .46), (1.1, .95, .46), (-1.1, .25, .5), (1.1, .25, .5)], 6, 2, "cloth", CRIMSON, lambda u, w: np.concatenate([0 * u, 0 * u, .03 * np.sin(u * 14)], 1), .012, solid=False)
    m.lathe([(.05, 0), (.1, .12), (.12, .26), (.06, .34), (0, .36)], 10, "brass", BRASS, at=(-.6, .94, .1))
    m.lathe([(0, 0), (.05, 0), (.06, .1), (0, .1)], 8, "fruit", (1.5, 1.4, 1.2), at=(.2, .94, -.2))
    m.merge(nature.pumpkin(7, .16), np.eye(3), (.55, .94, -.1))
    return m.bake_ao(.6, 12)


def fountain():
    """Market fountain: stone steps, a ring of coping stones round a teal pool, a tiered column with four spouts and a brass finial."""
    r = rng(75); m = Mesh()
    m.lathe([(2.55, 0), (2.5, .22), (2.3, .22)], 24, "rock", WARMSTONE)
    m.lathe([(2.15, 0), (2.2, .35), (2.04, .8), (1.9, .9), (1.84, 1.0), (1.75, 1.0)], 24, "rock", WARMSTONE)
    i0 = len(m.P)
    for i in range(20):
        a = i / 20 * math.tau
        m.box((.62, .22, .52), (math.sin(a) * 1.98, .95, math.cos(a) * 1.98), euler(0, math.degrees(a), 0), "rock", np.array(IVORY) * r.uniform(.88, 1.05), .03, .01, i)
    tri_uv(m, i0)
    m.lathe([(1.75, 1.0), (1.55, .9)], 24, "rock", IVORY)
    m.lathe([(1.82, .9), (0, .9)], 24, "masonry", (.6, 1.0, 1.05))
    m.lathe([(.5, .9), (.5, 1.0), (.36, 1.08), (.3, 1.2), (.24, 1.5), (.2, 1.62), (.62, 1.7), (.7, 1.82), (.55, 1.88), (.0, 1.9)], 16, "rock", WARMSTONE)
    m.lathe([(.18, 1.9), (.22, 2.4), (.14, 2.7), (.28, 2.86), (0, 3.05)], 12, "rock", WARMSTONE)
    for k in range(4):
        a = k * math.pi / 2; m.tube([(math.sin(a) * .5, 1.75, math.cos(a) * .5), (math.sin(a) * .8, 1.85, math.cos(a) * .8)], .05, 5, "brass", BRASS)
    m.ball(.2, (0, 3.15, 0), "brass", BRASS, 1, squash=(1, .6, 1))
    return m.bake_ao(.8, 14)


def festoon_mesh(span, hi, sag, flags, lamps, seed=0):
    """A sagging rope of pennants and lanterns spanning x in (-span, span), anchored at height `hi`."""
    m = Mesh(); f = lambda x: hi - sag * (1 - (x / span) ** 2); r = rng(seed + 3)
    m.tube([(x, f(x), 0) for x in np.linspace(-span, span, 17)], .022, 5, "wood", DARKOAK, solid=False)
    cols = [(1.5, .25, .2), (1.6, 1.45, 1.2), (1.6, 1.2, .5), (.7, .8, 1.1)]
    for i in range(flags):
        x = -span + (i + .5) * 2 * span / flags; y = f(x); c = cols[i % 4]
        for s in (-1, 1): tri(m, (x - .15, y, 0), (x + .15, y, 0), (x, y - .42, 0), "cloth", c, (0, 0, s), solid=False)
    for x in lamps: lantern(m, (x, f(x) - .55, 0), 1.2, cord=.55)
    return m


def bunting():
    """Pennants and lanterns strung across a street between two eaves, 7.9 m wide (no collider)."""
    return festoon_mesh(3.95, 5.0, 1.15, 13, (-1.7, 0.0, 1.7))


def festoon():
    """Garland between two festival poles, 10.4 m wide, anchored at the pole arms (no collider)."""
    return festoon_mesh(5.2, 7.2, 1.7, 17, (-3.4, -1.7, 0.0, 1.7, 3.4), 9)


def lamp():
    """Street lamp: a stone plinth, a fluted iron standard with a scroll arm and a glowing lantern."""
    m = Mesh()
    m.box((.5, .3, .5), (0, .15, 0), mat="rock", tint=IVORY, bevel=.04)
    m.tube([(0, .25, 0), (0, 3.0, 0)], [.1, .06], 8, "metal", METAL)
    m.lathe([(.12, 1.0), (.14, 1.08), (.08, 1.2), (.06, 1.3)], 8, "metal", METAL)
    m.lathe([(0, 2.98), (.18, 3.02), (.1, 3.12), (0, 3.14)], 8, "metal", METAL)
    m.lathe([(0, 3.0), (.15, 3.04), (.17, 3.28), (.11, 3.4), (0, 3.42)], 8, "glow", (1.0, .74, .36), solid=False)
    m.lathe([(.2, 3.4), (.09, 3.55), (0, 3.66)], 8, "metal", METAL)
    m.beam((0, 2.5, 0), (.5, 2.7, 0), .04, mat="metal", tint=METAL, bevel=0); m.ball(.07, (.5, 2.7, 0), "metal", METAL, 1)
    return m.bake_ao(.5, 10)


def quay():
    """Canal quay: 2 m of wall built from separate dressed stones in bonded courses with a coping of long stones, 2.3 m high.
    Every top and face takes its texture from world metres, so no stone is stretched."""
    r = rng(70); m = Mesh(); D = .7; y = -1.65; j = 0; tint = (1.4, 1.3, 1.1)
    while y < .5:
        h = r.uniform(.3, .4); x = -1.0 - (j % 2) * r.uniform(.2, .5)
        while x < 1.0:
            k = r.uniform(.55, .95); a, b = max(x, -1.02), min(x + k, 1.02)
            if b - a > .15:
                m.box((b - a - .02, h * .97, D * r.uniform(.94, 1.06)), ((a + b) / 2, y + h / 2, r.normal(0, .015)), euler(r.normal(0, 1), r.normal(0, 2), r.normal(0, 1)), "rock", np.array(tint) * r.uniform(.78, 1.05) * (1 + r.normal(0, .025, 3)), .035, .012, int(x * 31) + j * 7)
            x += k
        y += h; j += 1
    x = -1.04
    while x < 1.0:
        k = r.uniform(.6, .95); a, b = max(x, -1.04), min(x + k, 1.04)
        if b - a > .2: m.box((b - a - .02, .22, D * 1.28), ((a + b) / 2, y + .06, r.normal(0, .015)), euler(r.normal(0, 1.2), r.normal(0, 2), r.normal(0, 1.2)), "rock", np.array(tint) * r.uniform(.92, 1.08), .05, .015, int(x * 13))
        x += k
    tri_uv(m, 0, 70)
    m.paint(dirt_gradient(.5, (.7, .66, .5))); return m.bake_ao(.5, 12)


def bridge():
    """Stone footbridge over the canal: a crowned cobbled deck 3 m wide on a segmental arch, spandrel walls and parapets of
    separate stones, corner piers with lanterns. 6.4 m long (3.2 each side of the canal centre)."""
    r = rng(60); m = Mesh(); W, L = 1.5, 3.2
    top = lambda x: 1.0 if abs(x) <= 1.0 else (L - abs(x)) / (L - 1.0)
    R_, cy = 3.25, -2.75; ar = lambda x: cy + math.sqrt(max(R_ * R_ - x * x, 0)) if abs(x) < 2.6 else -1.2
    xs = np.linspace(-L, L, 17); i0 = len(m.P)
    for x0, x1 in zip(xs[:-1], xs[1:]):
        ya, yb = top(x0), top(x1); mid = ((x0 + x1) / 2, (ya + yb) / 2); ang = math.degrees(math.atan2(yb - ya, x1 - x0))
        m.box((x1 - x0 + .03, .24, 2 * W), (mid[0], mid[1] - .12, 0), euler(0, 0, ang), "cobble", np.array((1.5, 1.34, 1.14)) * r.uniform(.92, 1.05), .02)
        for s in (-1, 1):
            m.box((x1 - x0 + .03, .5, .34), (mid[0], mid[1] + .3, s * (W - .2)), euler(0, 0, ang), "rock", np.array(IVORY) * r.uniform(.85, 1.05), .035, .01, int(x0 * 9))
            m.box((x1 - x0 + .05, .12, .5), (mid[0], mid[1] + .6, s * (W - .2)), euler(0, 0, ang), "rock", np.array(WARMSTONE) * r.uniform(.9, 1.05), .02)
    for s in (-1, 1):
        for x in np.arange(-L + .25, L - .1, .5):
            lo = max(ar(x), -1.2) if abs(x) < 2.6 else -1.2
            hi = top(x) - .25
            if hi - lo > .2: m.box((.5, hi - lo, .34), (x, (hi + lo) / 2, s * (W - .17)), mat="masonry", tint=np.array(IVORY) * r.uniform(.84, 1.04), bevel=.03, wob=.008, seed=int(x * 7))
        for k in range(11):
            a = math.radians(-50 + 100 * (k + .5) / 11); q = v(math.sin(a) * (R_ + .22), cy + math.cos(a) * (R_ + .22), s * (W - .1))
            m.box((.62, .44, .42), tuple(q), euler(0, 0, -math.degrees(a)), "rock", np.array(IVORY) * r.uniform(.85, 1.05), .03, .01, k)
        for x in (-L + .1, L - .1):
            m.box((.7, 1.5, .7), (x, top(x) + .35, s * (W - .1)), euler(0, r.normal(0, 3), 0), "rock", IVORY, .05, .015, int(x))
            m.box((.84, .16, .84), (x, top(x) + 1.18, s * (W - .1)), mat="rock", tint=WARMSTONE, bevel=.03)
            l_ = Mesh(); lantern(l_, (0, 0, 0), 1.3); m.merge(l_, np.eye(3), (x, top(x) + 1.66, s * (W - .1)))
    tri_uv(m, i0, 60)
    P = []; N = []
    for a in np.linspace(-1, 1, 15):
        x = a * 2.6
        for z in (-W, W): P.append([x, ar(x), z]); N.append([-x / R_, -math.sqrt(max(1 - (x / R_) ** 2, 0)), 0])
    P = np.array(P, float); N = np.array(N, float); F = [[2 * i, 2 * i + 1, 2 * i + 2] for i in range(14)] + [[2 * i + 1, 2 * i + 3, 2 * i + 2] for i in range(14)]
    m.add(P, N, np.stack([P[:, 2], P[:, 0]], 1), orient(P, N, F), "masonry", np.array(IVORY) * .78)
    m.paint(lambda P, N: 1 - (1 - v(.55, .58, .48)) * np.clip((-.6 - P[:, 1:2]) / 1.2, 0, 1))
    return m.bake_ao(1.0, 12, ground=False)


def gallery():
    """Upper walkway across the canal: a plank deck at 3.6 m with rails, carried on piles in the water."""
    m = Mesh()
    m.box((2.6, .3, 8.8), (0, 3.45, 0), mat="wood", tint=OAK, bevel=.02)
    for s in (-1, 1):
        for z in (-4.2, -2.1, 0.0, 2.1, 4.2):
            m.box((.12, 1.0, .12), (s * 1.25, 4.1, z), mat="wood", tint=DARKOAK, bevel=.01)
        m.box((.1, .1, 8.8), (s * 1.25, 4.6, 0), mat="wood", tint=DARKOAK, bevel=.01)
        for z in (-3.6, 3.6):
            m.box((.3, 5.1, .3), (s * 1.1, 1.05, z), mat="wood", tint=DARKOAK, bevel=.02)
    for z in (-3.6, 0, 3.6): lantern(m, (0, 4.4, z), 1.0, cord=.5)
    return m.bake_ao(1.0, 12, ground=False)


def stair():
    """Outside stair of twelve steps rising 3.6 m over 6 m (31 degrees): each step a riser of coursed stone under two separate
    tread stones with a nosing, stone cheek walls with ball finials on both sides; the bottom is at z = 0. World-metre UVs."""
    r = rng(62); m = Mesh()
    for k in range(12):
        z0 = k * .5; h = .3 * (k + 1)
        for x0, x1 in ((-1.3, -.2), (-.2, 1.3)):
            m.box((x1 - x0 - .03, h - .1, .46), ((x0 + x1) / 2, (h - .1) / 2, z0 + .25), mat="rock", tint=np.array(WARMSTONE) * r.uniform(.82, 1.0), bevel=.025, wob=.01, seed=k * 3 + int(x0 * 7))
            m.box((x1 - x0 - .03, .1, .6), ((x0 + x1) / 2, h - .05, z0 + .29), mat="rock", tint=np.array(WARMSTONE) * r.uniform(.95, 1.12), bevel=.02, wob=.008, seed=k * 5 + int(x1 * 3))
    for s in (-1, 1):
        for k in range(6):
            m.beam((s * 1.5, .3 + k * 1.0 * .6, k * 1.0), (s * 1.5, .3 + (k + 1) * 1.0 * .6 + .02, (k + 1) * 1.0 + .02), .34, .34, mat="rock", tint=np.array(WARMSTONE) * r.uniform(.8, .98))
        m.ball(.22, (s * 1.5, .6, -.12), "rock", WARMSTONE, 1)
        m.box((.46, .3, .46), (s * 1.5, .15, .05), mat="rock", tint=np.array(WARMSTONE) * .85, bevel=.03)
    tri_uv(m, 0, 62)
    return m.bake_ao(1.0, 12)


def stand():
    """Festival stand: four bleacher tiers, a striped canopy on four posts with a hem and pennants, a banner at the back, facing +Z."""
    m = Mesh()
    for t in range(4):
        y, zc = .45 * (t + 1), .6 - .55 * t
        m.box((5.2, .12, .56), (0, y, zc), mat="wood", tint=OAK, bevel=.01)
        m.box((5.2, y, .08), (0, y / 2, zc - .28), mat="wood", tint=DARKOAK, bevel=.01)
    for x in (-2.5, 2.5):
        for z in (-1.2, .8):
            m.box((.14, 2.4 if z < 0 else 2.0, .14), (x, 1.2 if z < 0 else 1.0, z), mat="wood", tint=DARKOAK, bevel=.01)
    m.box((5.2, 1.6, .06), (0, 1.8, -1.35), mat="cloth", tint=CRIMSON, bevel=0)
    awning(m, 2.8, -1.3, 3.0, 2.25, 2.3, 8, STRIPES)
    for x in (-2.5, 0, 2.5): lantern(m, (x, 2.15, .95), 1.0, cord=.15)
    m.beam((-2.5, 2.4, .8), (2.5, 2.4, .8), .06, .06, tint=DARKOAK, bevel=0)
    for i in range(10):
        x = -2.3 + i * .5
        for s in (-1, 1): tri(m, (x - .12, 2.38, .8), (x + .12, 2.38, .8), (x, 2.0, .8), "cloth", [(1.5, .3, .2), (1.6, 1.4, 1.1), (.5, .7, 1.2)][i % 3], (0, 0, s), solid=False)
    return m.bake_ao(.8, 14)


def tent(seed=1, stripes=STRIPES):
    """Round festival tent, 3.35 m radius: striped cloth walls and cone roof with a scalloped valance, a pole with a pennant,
    guy ropes, and a wide open front facing +Z with a dark interior and tied-back curtains."""
    r = rng(seed); m = Mesh(); n = 12; R = 3.0
    ring = [(3.35, 2.15), (3.15, 2.5), (2.6, 3.25), (1.45, 4.4), (0, 5.5)]
    for i in range(n):
        a0, a1 = i / n * math.tau, (i + 1) / n * math.tau; mid = (a0 + a1) / 2; c = stripes[i % 2]; out = v(math.sin(mid), 0, math.cos(mid))
        for k in range(len(ring) - 1):
            (r0, y0), (r1, y1) = ring[k], ring[k + 1]
            P = np.array([[math.sin(a0) * r0, y0, math.cos(a0) * r0], [math.sin(a1) * r0, y0, math.cos(a1) * r0], [math.sin(a0) * r1, y1, math.cos(a0) * r1], [math.sin(a1) * r1, y1, math.cos(a1) * r1]], float)
            nn = unit(np.cross(P[1] - P[0], P[2] - P[0]))
            if nn @ (out + v(0, .3, 0)) < 0: nn = -nn
            nn = np.tile(nn, (4, 1)); m.add(P, nn, P[:, [0, 1]], orient(P, nn, [[0, 1, 2], [1, 3, 2]]), "cloth", c, solid=False)
        if i not in (0, n - 1):
            m.box((2 * R * math.sin(math.pi / n) + .02, 2.0, .05), tuple(out * R * math.cos(math.pi / n) + v(0, 1.0, 0)), euler(0, math.degrees(mid), 0), "cloth", c, 0)
        tri(m, (math.sin(a0) * 3.35, 2.15, math.cos(a0) * 3.35), (math.sin(a1) * 3.35, 2.15, math.cos(a1) * 3.35), (math.sin(mid) * 3.35, 1.75, math.cos(mid) * 3.35), "cloth", stripes[(i + 1) % 2], tuple(out), solid=False)
    m.box((3.0, 1.9, .06), (0, .95, 2.2), mat="canvas", tint=(.18, .12, .1), bevel=0)
    for s in (-1, 1): m.box((.4, 1.9, .08), (s * 1.5, .95, 2.78), euler(0, s * 25, s * 3), "cloth", CRIMSON, 0)
    m.tube([(0, 0, 0), (0, 6.4, 0)], [.12, .06], 8, "wood", DARKOAK); m.ball(.16, (0, 6.5, 0), "brass", BRASS, 1)
    m.card((0, 5.8, 0), (1.3, 0, 0), (0, .5, 0), "cloth", CRIMSON, normal=v(0, 0, 1)); m.card((0, 5.8, 0), (-1.3, 0, 0), (0, .5, 0), "cloth", CRIMSON, normal=v(0, 0, -1))
    for i in range(n):
        a = (i + .5) / n * math.tau
        m.tube([(math.sin(a) * 3.3, 2.1, math.cos(a) * 3.3), (math.sin(a) * 4.3, .1, math.cos(a) * 4.3)], .018, 4, "wood", DARKOAK, solid=False, caps=False)
        m.box((.1, .5, .1), (math.sin(a) * 4.3, .1, math.cos(a) * 4.3), euler(25, math.degrees(a), 0), "wood", DARKOAK, 0)
    lantern(m, (0, 2.2, 3.1), 1.2, cord=.4)
    return m.bake_ao(.8, 14)


def pole():
    """Festival pole: a tapered pole painted in red and ivory bands with a pennant arm, two pennants, a lantern and a brass finial."""
    m = Mesh()
    for k in range(10):
        m.tube([(0, k * .8, 0), (0, (k + 1) * .8, 0)], [.14 - .006 * k, .14 - .006 * (k + 1)], 8, "wood", CRIMSON if k % 2 else (1.6, 1.45, 1.2))
    m.beam((-.7, 7.4, 0), (.7, 7.4, 0), .08, tint=DARKOAK)
    m.ball(.14, (0, 8.1, 0), "brass", BRASS, 1)
    for s in (-1, 1):
        m.card((0.0, 6.4, .05 * s), (.9 * s, 0, 0), (0, .9, 0), "cloth", CRIMSON if s > 0 else (1.6, 1.4, 1.1), normal=v(0, 0, s))
    lantern(m, (.7, 7.4, 0), 1.2, cord=.0)
    return m.bake_ao(.5, 10)


def banner_pole():
    """Tall festival banner: a 9 m pole with a cross spar, two long swallow-tail banners and a brass finial."""
    m = Mesh()
    m.tube([(0, 0, 0), (0, 9.2, 0)], [.18, .08], 8, "wood", DARKOAK)
    m.beam((-.9, 8.5, 0), (.9, 8.5, 0), .08, tint=DARKOAK)
    m.ball(.16, (0, 9.3, 0), "brass", BRASS, 1)
    banner(m, (0, 8.45, .05), 0, 1.5, 4.8, CRIMSON); banner(m, (0, 8.45, -.05), 180, 1.5, 4.8, (.34, .5, .95))
    for k in range(3): m.box((.5, .3, .5), (0, .15 + k * .3, 0), mat="rock", tint=np.array(WARMSTONE) * (1 - .04 * k), bevel=.03)
    return m.bake_ao(.5, 10)


def bell_frame():
    """Objective bell in a timber frame with a small roof, the bell hung on a yoke, a stone plinth, a rope, and a tall pennant mast
    with a lantern so it reads from far away."""
    r = rng(64); m = Mesh(); plinth(m, r, 2.0, 1.4)
    for s in (-1, 1):
        m.beam((s * .9, .2, 0), (s * .9, 3.2, 0), .2, tint=DARKOAK, wob=.015)
        m.beam((s * .9, .3, .4), (s * .9, 2.2, 0), .12, .12, tint=DARKOAK)
        m.beam((s * .9, .3, -.4), (s * .9, 2.2, 0), .12, .12, tint=DARKOAK)
    m.beam((-1.05, 3.0, 0), (1.05, 3.0, 0), .2, tint=DARKOAK)
    roof(m, 2.4, 1.6, 3.15, .9, r, (.7, .38, .32), .25, .05)
    bell(m, (0, 1.55, 0), .95); m.beam((0, 3.0, 0), (0, 3.0 - .22, 0), .1, .1, tint=OAK)
    m.tube([(.0, 1.6, .3), (.0, .4, .5)], .02, 5, "straw", (1.3, 1, .6), solid=False, caps=False); m.ball(.07, (0, .38, .5), "brass", BRASS, 1)
    m.tube([(1.2, 0, -.4), (1.2, 6.5, -.4)], [.1, .05], 7, "wood", DARKOAK)
    m.card((1.2, 5.4, -.4), (1.3, 0, 0), (0, .9, 0), "cloth", CRIMSON, normal=v(0, 0, 1)); m.card((1.2, 5.4, -.4), (-1.3, 0, 0), (0, .9, 0), "cloth", CRIMSON, normal=v(0, 0, -1))
    lantern(m, (1.2, 6.2, -.4), 1.4, cord=.0)
    return m.bake_ao(.8, 14)


def watermill():
    """Timber mill on a masonry-looking base, with the axle and struts that carry the wheel on its front."""
    m = house(63, 5.0, 4.4, 2.4, 1.9, 2.8, .25, (1.0, .9, .78), 3, False)
    m.box((5.2, 1.4, 4.6), (0, -.8, 0), mat="rock", tint=np.array(IVORY) * .78, bevel=.05)
    m.beam((0, 2.9, 2.4), (0, 2.9, 3.2), .2, tint=DARKOAK)
    for s in (-1, 1):
        m.beam((s * .6, 1.6, 2.5), (0, 2.9, 3.0), .16, tint=DARKOAK)
    m.tube([(0, 2.9, 3.1), (0, 2.9, 3.4)], .22, 10, "brass", BRASS)
    return m


def waterwheel(R=2.1, k=18):
    """Overshot wheel in the XY plane about its hub at the origin, which the scenery turns about Z (see scenery.rs PARTS)."""
    m = Mesh()
    for i in range(k):
        a, b = i / k * 2 * math.pi, (i + 1) / k * 2 * math.pi
        m.beam((R * math.cos(a), R * math.sin(a), 0), (R * math.cos(b), R * math.sin(b), 0), .2, .2, tint=OAK)
    for i in range(8):
        a = i / 8 * 2 * math.pi
        m.beam((0, 0, 0), (R * math.cos(a), R * math.sin(a), 0), .12, .12, tint=DARKOAK)
    for i in range(12):
        a = i / 12 * 2 * math.pi
        m.box((.8, .42, .26), ((R + .12) * math.cos(a), (R + .12) * math.sin(a), 0), euler(0, 0, math.degrees(a) - 90), tint=OAK, bevel=.02)
    m.tube([(0, 0, -.22), (0, 0, .22)], .2, 10, "brass", BRASS)
    return m.bake_ao(.6, 10, ground=False)


def stall(seed, stripes, goods):
    """Market stall 3.2 x 2.2 m: four posts, a counter with goods, a back cloth, a striped canopy with a hem and a hanging lantern.
    Customers stand on the +Z side."""
    r = rng(seed); m = Mesh()
    for x in (-1.45, 1.45):
        m.beam((x, 0, .9), (x, 2.3, .9), .1, tint=DARKOAK, bevel=.01); m.beam((x, 0, -.9), (x, 2.95, -.9), .1, tint=DARKOAK, bevel=.01)
    m.box((2.9, .9, .7), (0, .45, .5), mat="wood", tint=OAK, bevel=.02); m.box((3.1, .07, .9), (0, .93, .5), mat="wood", tint=np.array(OAK) * 1.1, bevel=.01)
    m.box((3.0, 1.9, .06), (0, 1.5, -.95), mat="cloth", tint=(1.4, 1.2, .9), bevel=0)
    for y in (.8, 1.4): m.box((2.9, .06, .45), (0, y, -.72), mat="wood", tint=OAK, bevel=.01)
    awning(m, 1.65, -1.0, 2.95, 2.3, 2.3, 8, stripes)
    lantern(m, (-1.0, 2.3, 1.0), 1.0, cord=.2); lantern(m, (1.0, 2.3, 1.0), 1.0, cord=.2)
    if goods == "apples":
        for i in range(30):
            x, z = r.uniform(-1.3, 1.3), r.uniform(.2, .75); nature.apple(m, (x, 1.0 + .1 * (1 - (x / 1.4) ** 2), z), .075, np.array((1.12, .17, .15)) * r.uniform(.85, 1.15), sides=8)
        for x in (-1.0, 1.0): m.box((.6, .4, .5), (x, .2, -.4), mat="wood", tint=OAK, bevel=.02)
    elif goods == "pumpkins":
        for i in range(7): m.merge(nature.pumpkin(i + seed, r.uniform(.14, .24)), euler(0, r.uniform(0, 360), 0), (-1.2 + i * .4, .96, .45 + r.uniform(-.15, .15)))
        for i in range(3): m.merge(nature.pumpkin(i + 20, .3), np.eye(3), (-1.4 + i * 1.4, 0, -.5))
    else:
        for i in range(9):
            x = -1.3 + i * .32; m.lathe([(.1, 0), (.12, .2), (.09, .22)], 8, "wood", OAK, at=(x, .96, .5)); m.card((x, 1.15, .5), (.45, 0, 0), (0, .55, .06), "grass_flowers", (1.6, 1.6 if i % 2 else 1.2, 1.6 if i % 3 else .8), .9, normal=v(0, .3, 1))
    return m.bake_ao(.6, 12)


def barrels():
    """Stacked barrels: two on the ground, one across them, with a crate beside (about 1.5 x 0.9 m)."""
    m = Mesh(); b = barrel()
    for x, z, a in ((-.38, 0, 0), (.38, .04, 40)): m.merge(b, euler(0, a, 0), (x, 0, z))
    m.merge(b, euler(0, 12, 0), (0, .88, .02))
    m.box((.62, .44, .5), (1.05, .22, .05), mat="wood", tint=OAK, bevel=.02); m.merge(nature.pumpkin(3, .13), np.eye(3), (1.05, .44, .05))
    return m.bake_ao(.5, 10)


def pumpkins():
    """Stone doorstep with a cluster of pumpkins and one lit jack-o'-lantern (no collider)."""
    m = Mesh(); r = rng(11)
    m.box((1.5, .2, .8), (0, .1, 0), mat="rock", tint=WARMSTONE, bevel=.03)
    for i, (x, z, s) in enumerate(((-.5, .0, .26), (.0, .12, .2), (.45, -.05, .16), (-.2, -.22, .14))): m.merge(nature.pumpkin(i + 1, s), euler(0, r.uniform(0, 360), 0), (x, .2, z))
    m.merge(nature.pumpkin(9, .24), np.eye(3), (.62, .2, .2))
    for e in (-1, 1): m.box((.07, .09, .04), (.62 + e * .09, .2 + .33, .2 + .22), mat="glow", tint=(1.0, .55, .2), bevel=0)
    m.box((.2, .06, .04), (.62, .2 + .22, .2 + .23), mat="glow", tint=(1.0, .55, .2), bevel=0)
    return m.bake_ao(.4, 10)


def washline():
    """Washing line 3.2 m long strung between two walls at 4.7 m with sheets and shirts hanging from it (no collider)."""
    m = Mesh(); r = rng(13); L = 1.6; rope = lambda x: 4.75 - .22 * (1 - (x / L) ** 2)
    m.tube([(x, rope(x), 0) for x in np.linspace(-L, L, 9)], .012, 4, "wood", DARKOAK, solid=False, caps=False)
    for s in (-1, 1): m.beam((s * L, 4.75, 0), (s * (L - .25), 4.75, 0), .04, mat="metal", tint=METAL, bevel=0)
    cols = [(1.6, 1.5, 1.3), (1.5, .4, .3), (.5, .7, 1.2), (1.5, 1.2, .5), (.6, 1.1, .6)]
    x = -L + .3; i = 0
    while x < L - .35:
        wd = r.uniform(.3, .55); h = r.uniform(.5, .9); yt = rope(x)
        grid(m, [(x - wd / 2, yt - h, 0), (x + wd / 2, yt - h, 0), (x - wd / 2, yt, 0), (x + wd / 2, yt, 0)], 2, 3, "cloth", cols[i % 5], lambda u, w: np.concatenate([0 * u, 0 * u, .04 * np.sin(u * 5 + w * 3)], 1), .012, solid=False)
        x += wd + .12; i += 1
    return m


def planter():
    """Wooden planter trough with autumn foliage and flowers, 1.3 m long."""
    r = rng(17); m = Mesh()
    m.box((1.3, .36, .4), (0, .18, 0), mat="wood", tint=OAK, bevel=.02); m.box((1.2, .05, .3), (0, .36, 0), mat="bark", tint=(.4, .3, .22), bevel=0)
    for x in (-.55, .55): m.box((.1, .12, .44), (x, .06, 0), mat="wood", tint=DARKOAK, bevel=.01)
    for i in range(9):
        x = -.55 + i * .14; m.card((x, .36, r.uniform(-.08, .08)), (.4, 0, r.normal(0, .08)), (0, .5 + r.uniform(0, .25), .06), "leaf_oval" if i % 2 else "leaf_maple", [nature.SCARLET, nature.GOLD, nature.ORANGE][i % 3], .95, normal=unit(v(0, .5, 1)))
    for i in range(4): m.card((-.4 + i * .27, .36, 0), (.35, 0, 0), (0, .5, .05), "grass_flowers", (1.6, 1.6, 1.6), .9, normal=v(0, .3, 1))
    return m.bake_ao(.4, 10)


def town_wall():
    """Town wall section 4 m long, 3.6 m of coursed stone 1.1 m thick with a coping, three merlons and a buttress on the outside (+Z)."""
    m = wall(90, 4.0, 3.6, 1.1, (1.36, 1.26, 1.1)); r = rng(91)
    for k in range(3):
        m.box((.9, .8, 1.0), (-1.35 + k * 1.35, 4.15, 0), mat="rock", tint=np.array((1.36, 1.26, 1.1)) * r.uniform(.9, 1.05), bevel=.04, wob=.01, seed=k)
    m.box((.7, 2.6, .7), (-1.9, 1.0, .85), mat="rock", tint=(1.2, 1.12, .98), bevel=.04)
    m.box((.7, 2.6, .7), (1.9, 1.0, .85), mat="rock", tint=(1.2, 1.12, .98), bevel=.04)
    tri_uv(m, 0, 90)
    return m


def festival_gate():
    """Festival gate, 8 m between its posts and 6 m tall: two banded posts on stepped stone feet with brass finials, a curved lintel,
    a lettered crimson board, hanging banners and four lanterns. Front +Z."""
    m = Mesh()
    for s in (-1, 1):
        x = s * 4.0
        for k in range(3): m.box((1.2 - .14 * k, .35, 1.2 - .14 * k), (x, .175 + k * .35, 0), mat="rock", tint=WARMSTONE, bevel=.03)
        m.tube([(x, 1.0, 0), (x, 5.3, 0)], [.34, .26], 8, "wood", DARKOAK)
        for k in range(6): m.tube([(x, 1.3 + k * .7, 0), (x, 1.65 + k * .7, 0)], [.375 - .015 * k] * 2, 8, "wood", CRIMSON if k % 2 else (1.6, 1.45, 1.2))
        m.ball(.3, (x, 5.55, 0), "brass", BRASS, 1)
    pts = [(x, 5.0 + .95 * (1 - (x / 4.0) ** 2), 0) for x in np.linspace(-4.0, 4.0, 9)]
    for a, b2 in zip(pts[:-1], pts[1:]): m.beam(a, b2, .34, .3, tint=DARKOAK)
    m.box((5.0, .85, .14), (0, 5.45, .0), mat="wood", tint=CRIMSON, bevel=.02)
    for x in np.linspace(-2.0, 2.0, 7): m.box((.3, .4, .05), (x, 5.45, .1), mat="brass", tint=BRASS, bevel=0)
    for x, t in ((-2.4, CRIMSON), (-.8, (.34, .5, .95)), (.8, CRIMSON), (2.4, (.34, .5, .95))): banner(m, (x, 4.85, .1), 0, 1.0, 2.2, t)
    for x in (-3.4, -1.6, 1.6, 3.4): lantern(m, (x, 4.5, 0), 1.3, cord=.5)
    return m.bake_ao(.8, 12)


def podium():
    """King's dais, 6 x 4.4 m and 0.9 m high in three stone tiers with steps on the front (+Z), a carved throne, four posts with a striped
    canopy and lanterns, and a crimson banner behind."""
    m = Mesh(); r = rng(95)
    for k, (w, d) in enumerate(((6.0, 4.4), (5.4, 3.6), (4.8, 2.8))):
        m.box((w, .3, d), (0, .15 + k * .3, -2.2 + d / 2 if k else 0), mat="rock", tint=np.array(WARMSTONE) * (1 - .04 * k), bevel=.03, wob=.01, seed=k)
    m.box((.9, .5, .8), (0, 1.15, -1.5), mat="wood", tint=DARKOAK, bevel=.04); m.box((.9, 1.7, .16), (0, 1.9, -1.86), mat="wood", tint=DARKOAK, bevel=.04)
    for e in (-1, 1): m.ball(.1, (e * .4, 2.8, -1.86), "brass", BRASS, 1)
    m.box((.5, .1, .5), (0, 1.45, -1.5), mat="cloth", tint=CRIMSON, bevel=.02)
    for x in (-2.5, 2.5):
        for z in (-1.9, .4): m.tube([(x, .9, z), (x, 4.0 if z < 0 else 3.8, z)], [.11, .09], 7, "wood", DARKOAK)
    awning(m, 2.7, -1.9, y_top=4.1, y_low=3.7, depth=2.5, n=8)
    banner(m, (0, 3.8, -2.05), 0, 2.4, 2.7, CRIMSON)
    for x in (-2.5, 2.5): lantern(m, (x, 3.5, .45), 1.2, cord=.0)
    tri_uv(m, 0, 95)
    return m.bake_ao(.8, 12)


def pavement():
    """Dance floor, 14 m across: worn courses of separate stones laid in rings of muted ochre, brick, moss, slate and cream round a
    gold medallion, each course of stones 0.5 m deep with irregular lengths like the street cobbles (no collider). Cobbles outside."""
    m = Mesh(); r = rng(97)
    cols = [(1.34, 1.04, .62), (1.12, .62, .50), (.82, .95, .64), (.70, .74, .84), (1.38, 1.26, 1.04)]
    rad, ri = 1.9, 0
    while rad < 6.9:
        col = cols[(ri // 2) % 5]; x = 0.0; circ = 2 * math.pi * rad
        while x < circ - .3:
            k = min(r.uniform(.42, .72), circ - x); a = 2 * math.pi * (x + k / 2) / circ
            m.box((k * .94, .06 + r.uniform(0, .02), .47), (math.sin(a) * rad, .03, math.cos(a) * rad), euler(r.normal(0, .8), math.degrees(a) + r.normal(0, 2.5), r.normal(0, .8)), mat="rock", tint=np.array(col) * r.uniform(.72, 1.05) * (1 + r.normal(0, .03, 3)), bevel=.025, wob=.01, seed=int(x * 17) + ri * 5)
            x += k + .02
        rad += .5; ri += 1
    for i in range(18):
        a = 2 * math.pi * i / 18
        m.box((.62, .06, .5), (math.sin(a) * .9, .03, math.cos(a) * .9), euler(0, math.degrees(a), 0), mat="rock", tint=np.array((1.5, 1.15, .6)) * r.uniform(.85, 1.0), bevel=.025)
    return m


def punt():
    """Flat-bottomed canal punt, 4.2 m long along X with its bottom at y = 0: planked sides, thwarts, barrels and pumpkins aboard,
    a bow post with a lantern."""
    m = Mesh(); r = rng(99)
    m.box((3.5, .07, .7), (0, .035, 0), mat="wood", tint=OAK, bevel=.02)
    for s in (-1, 1):
        for k in range(3):
            y = .12 + k * .15; hw = .38 + .08 * k
            m.beam((-1.8, y, s * hw), (1.3, y, s * hw), .16, .05, mat="wood", tint=np.array(OAK) * (.85 + .08 * k))
            m.beam((1.3, y, s * hw), (2.1, y + .16, 0), .16, .05, mat="wood", tint=np.array(OAK) * (.85 + .08 * k))
    for x in (-.8, .3): m.box((.12, .05, 1.0), (x, .36, 0), mat="wood", tint=DARKOAK, bevel=.01)
    m.beam((2.0, .2, 0), (2.0, 1.25, 0), .08, .08, tint=DARKOAK)
    lantern(m, (2.0, 1.1, 0), 1.0, cord=.0)
    m.merge(barrel(), euler(0, 20, 0), (-1.2, .07, 0))
    for i, (x, z) in enumerate(((.5, .1), (.9, -.12), (.2, -.15))): m.merge(nature.pumpkin(i + 2, .2), np.eye(3), (x, .07, z))
    return m.bake_ao(.4, 8)


def mooring_post():
    """Stone-capped timber mooring post with a coil of rope and a brass ring, 1.1 m tall."""
    m = Mesh()
    m.tube([(0, 0, 0), (0, 1.0, 0)], [.17, .13], 8, "wood", DARKOAK)
    m.ball(.15, (0, 1.04, 0), "wood", np.array(DARKOAK) * 1.1, 1)
    m.tube([(.19 * math.cos(t), .55 + .015 * k, .19 * math.sin(t)) for k, t in enumerate(np.linspace(0, 6.28, 13))], .03, 5, "straw", (1.3, 1, .6), solid=False, caps=False)
    m.tube([(.15 * math.cos(t), .85, .15 * math.sin(t)) for t in np.linspace(0, 6.28, 11)], .02, 5, "brass", BRASS, solid=False, caps=False)
    return m


def finer(m, k=2.0):
    """Halve the scale of the masonry and rock texture: UVs double on every part with those materials."""
    i = 0
    for c in range(len(m.P)):
        n = len(m.F[c])
        if n and m.M[i] in ("masonry", "rock"): m.U[c] = m.U[c] * k
        i += n
    return m


COARSE = ("bw_quay", "bw_bridge", "bw_stair", "bw_gwall", "bw_podium", "bw_pavement", "bw_fountain")
ASSETS = {
    "bw_house_a": shophouse, "bw_house_b": lean_house, "bw_house_c": tall_house, "bw_house_d": turret_house, "bw_house_e": arcade_house, "bw_house_f": guild_house,
    "bw_tower": tower, "bw_bakery": bakery, "bw_tavern": tavern, "bw_workshop": workshop,
    "bw_table": table, "bw_fountain": fountain, "bw_bunting": bunting, "bw_festoon": festoon, "bw_lamp": lamp, "bw_quay": quay, "bw_bridge": bridge,
    "bw_gallery": gallery, "bw_stair": stair, "bw_stand": stand, "bw_tent": tent, "bw_pole": pole, "bw_banner": banner_pole, "bw_bell_frame": bell_frame,
    "bw_watermill": watermill, "bw_waterwheel": waterwheel, "bw_stall_a": lambda: stall(81, STRIPES, "apples"), "bw_stall_b": lambda: stall(82, GREEN, "pumpkins"),
    "bw_stall_c": lambda: stall(83, BLUE, "flowers"), "bw_gwall": town_wall, "bw_gate": festival_gate, "bw_podium": podium, "bw_pavement": pavement, "bw_punt": punt, "bw_post": mooring_post, "bw_barrels": barrels, "bw_pumpkins": pumpkins, "bw_washline": washline, "bw_planter": planter,
}
ASSETS = {k: (f if k in COARSE else (lambda f=f: finer(f()))) for k, f in ASSETS.items()}
