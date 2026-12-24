"""Forest of the Amberwood: colossal trees, giant mushrooms, undergrowth, mossy ruins, runed shrines and living root walks.

Collider sizes live in pa_world footprint.rs under the aw_ names; the numbers here are copied from there, keep both in step.
"""
import math
import numpy as np
from pb import *
import nature

AMBER, GOLD, COPPER = (1.50, .92, .34), (1.62, 1.18, .42), (1.46, .62, .30)
BARK, DARKBARK = (.50, .38, .32), (.30, .22, .20)
STONE, PALE, MOSS, CAP = (1.22, 1.16, 1.02), (1.36, 1.28, 1.12), (.86, 1.10, .58), (1.25, .74, .40)
SAP, RUNE, FLAME = (1.7, .95, .28), (1.7, 1.15, .45), (1.9, 1.3, .45)
LICHEN, WOOD = (.78, .98, .55), (1.0, .80, .62)
UP = v(0, 1, 0)


def sm(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def horiz(a):
    return v(math.cos(a), 0, math.sin(a))


def moss_patch(m, at, out, size, seed, tint=MOSS):
    """A small lumpy cushion of moss half sunk into a surface whose normal is `out`; several overlap to hug the bark."""
    out = unit(out); r = rng(seed); col = np.array(tint) * np.array((.74, .86, .62)) * (.9 + .2 * ((seed * 37) % 11) / 11)
    m.ball(size, at - out * size * .35, "moss", col, 1, size * .32, seed, (1.3, .8, 1.2), rot=frame(out))
    right = unit(np.cross(UP, out)); up = unit(np.cross(out, right))
    for k in range(3):
        a = k * 2.1 + r.uniform(0, 1); d = right * math.cos(a) + up * math.sin(a)
        m.card(at + d * size * .95 + out * size * .08, d * size * .7 + right * size * .2, out * size * .0 + up * size * .5 + d * size * .1, "leaf_ivy", col * 1.05, .8, normal=out, base=False)


def sap_veins(m, P, rad, n, r, count, scale=1.0):
    """Thin, broken, branching veins of dim amber on the bole, each ending in a pooled drop."""
    dim = np.array(SAP) * .26
    for i in range(count):
        j = int(r.uniform(.05, .5) * (n - 2)); a = r.uniform(0, math.tau); dd = horiz(a); side = unit(np.cross(UP, dd)); y = 0.0; segs = int(r.integers(2, 4))
        for g in range(segs):
            L = r.uniform(.25, .6); a2 = a + (g * .05); o = P[j] + horiz(a2) * (rad[j] * 1.0 + .008) + v(0, y, 0) + side * r.normal(0, .02)
            pts = [o, o + v(0, -L * .5, 0) + side * r.normal(0, .03), o + v(0, -L, 0) + side * r.normal(0, .05)]
            m.tube(pts, [.026 * scale, .022 * scale, .02 * scale], 4, "ember", dim, 0, .2, i * 5 + g)
            if g == 0 and r.random() < .6:
                m.tube([o + v(0, -L * .4, 0), o + v(0, -L * .7, 0) + side * .12, o + v(0, -L * .9, 0) + side * .2], [.02, .02, .02], 4, "ember", dim, 0, .1, i)
            y -= L + r.uniform(.15, .45)
        m.ball(.045 * scale, o + v(0, -L, 0) + dd * .005, "ember", dim * 1.1, 1, 0, 0, (1, 1.4, 1))


def curtain(m, at, r, w=.7, h=1.5, tint=LICHEN):
    """Hanging moss or lichen: an alpha card whose top edge sits at `at`."""
    up = v(0, h, 0); right = horiz(r.uniform(0, math.tau)) * w
    m.card(at - up, right, up, "leaf_ivy", np.array(tint) * (1 + r.normal(0, .08, 3)), (.55, .95), normal=unit(v(r.normal(0, .3), .5, r.normal(0, .3))), bend=r.normal(0, .12), seg=2)


def rune(m, at, out, h=.34, seed=0, tint=RUNE):
    """A glowing carved glyph standing proud of a surface that faces `out`."""
    r = rng(seed); out = unit(out); right = unit(np.cross(UP, out)); R = np.stack([right, UP, out], 1)
    for k in range(3 + int(r.integers(0, 2))):
        x, y = r.uniform(-.5, .5) * h * .8, r.uniform(-.5, .5) * h * .8; L = h * r.uniform(.45, 1.0); ang = float(r.choice([0, 90, 90, 45, -45, 30, -30]))
        m.box((.032, L, .024), at + R @ v(x, y, .012), R @ euler(0, 0, ang), mat="glow", tint=tint, bevel=0)
    m.box((.05, .05, .024), at + R @ v(r.uniform(-.3, .3) * h, r.uniform(-.5, .5) * h, .012), R, mat="glow", tint=tint, bevel=0)


def rune_stone(m, at, yaw, h, w, seed, glyphs=2, d=.4):
    """Standing stone with moss at its foot and a column of glowing runes on both broad faces."""
    R = euler(0, math.degrees(yaw), 0)
    m.box((w, h, d), at + v(0, h / 2, 0), R, mat="masonry", tint=STONE, bevel=.07, wob=.015, seed=seed)
    top = h * .93
    m.box((w * .82, .12, d * .82), at + v(0, top, 0), R @ euler(0, 20, 6), mat="masonry", tint=STONE, bevel=.04, wob=.02, seed=seed + 1)
    for sgn in (1, -1):
        out = R @ v(0, 0, sgn)
        for g in range(glyphs):
            y = h * (.3 + .5 * (g + .5) / glyphs)
            rune(m, at + v(0, y, 0) + out * (d / 2), out, min(w * .5, h * .18), seed * 7 + g * 3 + (sgn > 0))
    moss_patch(m, at + R @ v(w * .2, .12, d * .5), R @ v(0, .3, 1), w * .5, seed + 3)


def candle(m, at, h=.2, rad=.04, fs=1.0):
    at = np.asarray(at, float)
    m.lathe([(rad, 0), (rad * 1.08, h * .5), (rad * .95, h)], 7, "plaster", (1.5, 1.4, 1.15), at=at)
    m.ball(rad * 1.0, at + v(0, h, 0), "plaster", (1.5, 1.4, 1.15), 1, 0, 0, (1, .4, 1))
    m.ball(.03 * fs, at + v(0, h + .05 * fs, 0), "glow", FLAME, 1, 0, 0, (.8, 1.7, .8))
    m.ball(rad * 1.2, at + v(rad * 1.1, h * .55, 0), "plaster", (1.45, 1.35, 1.1), 1, 0, 0, (.5, 1.4, .5))


def garland(m, a, b, sag, seed, flowers=True):
    """Drooping garland of leaf and berry between two points."""
    r = rng(seed); a, b = np.asarray(a, float), np.asarray(b, float); s = np.linspace(0, 1, 9)
    pts = np.array([a + (b - a) * q - v(0, sag * 4 * q * (1 - q), 0) for q in s])
    m.tube(pts, .035, 5, "moss", (.62, .92, .4), 0, .3, seed, caps=False)
    for i in range(1, 8):
        p = pts[i]
        m.card(p, horiz(r.uniform(0, math.tau)) * .26, v(0, .22, 0), "leaf_ivy", np.array(LICHEN) * (1 + r.normal(0, .1, 3)), .9, base=False)
        if flowers and i % 2 == 1:
            m.ball(.05, p + v(0, -.02, 0), "fruit", [(1.6, .3, .22), (1.6, 1.25, .35), (1.5, 1.4, 1.2)][i % 3], 1)


def offering(m, at, seed, kind=0):
    r = rng(seed); at = np.asarray(at, float)
    if kind == 0:
        m.lathe([(.12, 0), (.18, .06), (.2, .1), (.17, .1), (.1, .04)], 9, "wood", (.9, .7, .5), at=at)
        for i in range(3):
            nature.apple(m, at + v(.06 * math.cos(i * 2.1), .09, .06 * math.sin(i * 2.1)), .07, (1.12, .17 + .2 * (i == 1), .15), True)
    elif kind == 1:
        for i in range(3):
            a = i * 2.1 + seed
            m.lathe([(.035, 0), (.025, .06), (.02, .09)], 6, "plaster", (1.3, 1.2, .95), at=at + horiz(a) * .09)
            m.ball(.065, at + horiz(a) * .09 + v(0, .1, 0), "fruit", [(1.55, .28, .2), (1.5, .9, .35), (1.4, .8, .5)][i], 1, 0, 0, (1, .55, 1))
    else:
        m.ball(.14, at + v(0, .08, 0), "pumpkin", (1.4, .65, .2), 2, .01, seed, (1, .7, 1))
        m.tube([at + v(0, .15, 0), at + v(.02, .22, 0)], [.02, .02], 5, "wood", (.4, .3, .2), caps=True)


def thick(x, lo=.05):
    return np.maximum(np.asarray(x, float), lo)


def shelf_group(m, c, dd, size, r, k, seed):
    """Stepped group of shelf fungi, half-discs with thickness and growth rings, set flush into the bark at `c` on the side facing `dd`."""
    side = unit(np.cross(UP, dd)); prof = np.array([(0, -.05), (.55, -.09), (.9, -.07), (1.0, -.01), (.92, .04), (.72, .05), (.64, .075), (.46, .08), (.38, .1), (0, .11)])
    for i in range(k):
        s = size * (1 - .09 * i) * r.uniform(.85, 1.1); at = c + v(0, .3 * size * i, 0) + side * r.normal(0, .08 * size) + dd * (s * .12)
        cream, rust = np.array((1.5, 1.35, 1.0)), np.array((1.3, .68, .32)) * (1 + r.normal(0, .06))
        rows = np.array([cream, cream, cream * .95, rust, rust * 1.1, rust, rust * .9, rust * 1.1, rust * .85, rust * .8])
        m.lathe(prof * s, 14, "fruit", rows, at=at, rot=euler(r.uniform(-4, 4), 0, 0), lump=lambda a, i2: 1 + .04 * np.sin(5 * a + seed + i))


def colossal(seed, H, R0, lean, twist, spread, boughs, mass_r, density, tint=AMBER, tint2=GOLD, card="leaf_aspen", hollow=False, lite=False, crown=.5, span=.42, taper0=.6, fungi=False):
    """Twisting bole with a bell-flared foot, arching roots that sink into the ground and a trunk that tapers into its top boughs.

    R0 is the mid-trunk radius. `lite` is the cheap version used for the middle distance and the skyline.
    """
    r = rng(seed); m = Mesh(); n = 28 if lite else 48; sides = 8 if lite else 12; t = np.linspace(0, 1, n); ang = twist * 2.4 * math.pi * t
    taper = 1 - .9 * sm(taper0, 1.0, t)
    rad = R0 * (.78 + .22 * (1 - t) ** 2) * taper + R0 * .7 * np.exp(-t / .05)
    rad = np.maximum(rad, .05 * R0); rad[-1] = .002
    P = np.stack([lean[0] * H * t ** 2 + .45 * R0 * np.sin(ang) * t, H * t, lean[1] * H * t ** 2 + .45 * R0 * np.cos(ang) * t], 1)
    m.tube(P, rad, sides, "bark", BARK, .35, .09, seed, flute=0 if hollow else 5)
    m.ball(R0 * 1.5, v(0, .15, 0), "bark", np.array(BARK) * .92, 2, R0 * .12, seed, (1, .5, 1))
    for k in range(5 if lite else 9):
        a = k / (5 if lite else 9) * math.tau + r.normal(0, .22); d = horiz(a); side = v(-d[2], 0, d[0]); L = R0 * 1.4 + r.uniform(1.8, 3.4); q = np.linspace(0, 1, 8)
        pts = np.array([d * (R0 * .55 + L * s) + side * math.sin(s * 3 + k) * .1 * L * s + v(0, R0 * 1.15 * (1 - s) ** 2.2 + .22 * R0 * (1 - s) - .85 * s ** 2, 0) for s in q])
        rr = thick(R0 * np.array([.46, .40, .33, .27, .21, .16, .11, .08]), .06)
        m.tube(pts, rr, 7 if lite else 8, "bark", BARK, 0, .2, seed + k)
        if not lite:
            if k % 2 == 0:
                s2 = pts[3]; d2 = unit(d + side * r.choice([-1, 1]) * .9)
                m.tube([s2, s2 + d2 * 1.1 + v(0, -.25, 0), s2 + d2 * 2.2 + v(0, -.7, 0)], thick(R0 * np.array([.14, .1, .06]), .06), 6, "bark", BARK, 0, .15, seed + k + 40)
            for g in range(1, 6):
                for sd_ in (-1, 1):
                    moss_patch(m, pts[g] + v(0, rr[g] * .72, 0) + side * sd_ * rr[g] * .55, unit(UP + side * sd_ * .8), rr[g] * .5, seed + k * 9 + g * 2 + sd_)
    tips = [P[-1]]
    for i in range(boughs):
        f = crown + span * i / max(1, boughs - 1); j = min(n - 1, int(f * (n - 1))); s = P[j]
        a = i / boughs * math.tau + r.normal(0, .3); d = unit(v(math.cos(a), r.uniform(.25, .6), math.sin(a))); L = spread * r.uniform(.7, 1.0)
        bp = nature.path(s, d, L, r, 6, .18, .04); b0 = max(rad[j] * .75, .26 * R0)
        m.tube(bp, thick(b0 * np.linspace(1, .2, 7), .06), 6 if lite else 7, "bark", BARK, .6, .12, seed + i)
        if not lite:
            for q in (3, 4):
                d2 = unit(d + r.normal(0, .6, 3) + v(0, .3, 0)); sp = nature.path(bp[q], d2, L * .45, r, 4, .2, .08)
                m.tube(sp, thick(np.linspace(.22, .05, 5), .07), 5, "bark", BARK, 0, .1, seed + q, caps=False)
                tips.append(sp[-1])
            for _ in range(2):
                curtain(m, bp[int(r.integers(2, 6))] + v(0, -.1, 0), r, r.uniform(.5, .9), r.uniform(1.2, 2.2))
        tips += [bp[-1], bp[4]]
    if not lite:
        a0 = r.uniform(0, math.tau)  # the mossy and fungal side of the bole
        for i in range(4):
            j = int(r.uniform(.1, .5) * (n - 1)); dd = horiz(a0 + r.uniform(-.5, .5))
            m.ball(R0 * r.uniform(.22, .4), P[j] + dd * rad[j] * .92, "bark", np.array(BARK) * .88, 2, R0 * .08, seed + i, (1, .8, 1), rot=frame(dd))
        for i in range(3):
            j = int(r.uniform(.08, .4) * (n - 1)); dd = horiz(a0 + math.pi + r.uniform(-1.3, 1.3)); side = unit(np.cross(UP, dd)); c = P[j] + dd * rad[j] * .93; wx, wy = R0 * .2, R0 * .36
            m.ball(R0 * .3, c - dd * R0 * .035, "bark", np.array(DARKBARK) * .35, 2, 0, 0, (.62, .15, 1.2), rot=frame(dd))
            m.ball(R0 * .07, c - dd * R0 * .05 + v(0, -wy * .3, 0), "ember", np.array(SAP) * .25, 1, 0, 0, (1, 1, 1.4), rot=frame(dd))
            m.tube([c + side * math.cos(a) * wx * 1.25 + v(0, math.sin(a) * wy * 1.25, 0) + dd * .03 for a in np.linspace(0, math.tau, 14)], R0 * .075, 6, "bark", np.array(BARK) * 1.15, 0, .3, seed + i, caps=False)
        top = min(.5, 5.0 / H)  # moss clings low and fades out above 5 m
        for i in range(30):
            j = int((.02 + top * r.random() ** 1.6) * (n - 1)); dd = horiz(a0 + r.uniform(-.8, .8))
            moss_patch(m, P[j] + dd * rad[j] * .9 + v(0, r.normal(0, .12), 0), dd, R0 * r.uniform(.14, .26), seed + 50 + i)
        if fungi:
            for i in range(2):
                j = int(r.uniform(.1, .3) * (n - 1)); dd = horiz(a0 + r.uniform(-1.0, 1.0))
                shelf_group(m, P[j] + dd * rad[j] * .93, dd, R0 * .3, r, int(r.integers(3, 8)), seed + i)
        sap_veins(m, P, rad, n, r, 7 + int(R0 * 3))
    if hollow:
        # A tall lit doorway on the front (+Z) of the bole: a glowing recess, a dark rim and a frame of living root.
        k = 4; zs = P[k][2] + rad[k] * .96; xs = P[k][0]; cy = 2.0
        m.ball(1.0, v(xs, cy, zs), "glow", (1.5, 1.15, .55), 2, 0, 0, (.75, 1.5, .5))
        m.tube([v(xs + math.cos(a) * .76, cy + math.sin(a) * 1.5, zs + .03) for a in np.linspace(0, math.tau, 18)], .1, 6, "bark", DARKBARK, caps=False)
        m.tube([v(xs + math.cos(a) * .98, cy + math.sin(a) * 1.8, zs + .2 + .12 * math.cos(a * 2)) for a in np.linspace(-1.35, math.pi + 1.35, 20)], np.linspace(.2, .12, 20), 7, "bark", BARK, 0, .25, seed + 3)
        m.ball(1.9, v(xs, .03, zs + 1.9), "glow", (.55, .38, .16), 2, 0, 0, (1, .03, 1))
        for sgn in (-1, 1):
            m.tube([v(xs + sgn * 1.0, .1, zs + .5), v(xs + sgn * 1.2, 1.0, zs + .4), v(xs + sgn * .98, 2.0, zs + .24)], [.3, .24, .17], 7, "bark", BARK, 0, .25, seed + 7 + sgn, caps=False)
    keep = []
    for t_ in sorted(tips, key=lambda q: -q[1]):
        if all(np.linalg.norm(t_ - q) > mass_r * .72 for q in keep):
            keep.append(t_)
    for t_ in keep:
        R = mass_r * r.uniform(.8, 1.18); f = r.random() ** 2
        nature.mass(m, t_ + v(0, R * .2, 0), R, np.array(tint) * (1 - f) + np.array(tint2) * f, card, r, int(density * 1.15 * R / mass_r), 1.45, tone=1.0)
    return m.bake_ao(.9, 8 if lite else 14)


def cap_gills(cm, q, sd, gills=34):
    """Radial gill plates hanging under the cap, so the underside reads as gills."""
    for k in range(gills):
        a = k / gills * math.tau + .02 * math.sin(k * 5 + sd)
        cm.box((.6 * q, .09 * q, .012 * q), horiz(a) * .57 * q + v(0, -.12 * q, 0), euler(0, -math.degrees(a), 0), mat="plaster", tint=(1.25, .98, .72), bevel=0)


def toadstool(m, at, s, tint, seed, spots=4, cap_mat="fruit"):
    r = rng(seed); at = np.asarray(at, float); h = s * r.uniform(1.4, 2.0)
    m.lathe([(s * .3, 0), (s * .2, h * .5), (s * .17, h)], 7, "plaster", (1.4, 1.3, 1.05), at=at, rot=euler(r.normal(0, 7), 0, r.normal(0, 7)))
    m.lathe(np.array([(.2, -.02), (.92, -.1), (1.0, .02), (.9, .3), (.62, .56), (.3, .68), (0, .72)]) * s + [0, h], 10, cap_mat, np.array([(1.3, 1.1, .8)] * 2 + [tint] * 5), at=at)
    for j in range(spots):
        a = j * 2.4 + seed; e = r.uniform(.2, .75)
        m.ball(s * .1, at + v(math.cos(a) * s * (.85 * (1 - e) + .1), h + s * (.6 * e + .1), math.sin(a) * s * (.85 * (1 - e) + .1)), "plaster", (1.5, 1.45, 1.3), 1, 0, 0, (1, .45, 1))


def giant_one(m, o, H, Rc, tiers, tint, sd):
    """One giant mushroom with its stem at offset `o`: bulbed foot, ring, slumped gilled caps with spots, and a faint glow beneath."""
    r = rng(sd); sr = Rc * .2; o = np.asarray(o, float)
    cap = np.array([(.2, -.02), (.95, -.14), (1.04, -.03), (.93, .22), (.62, .5), (.3, .66), (0, .7)])
    top = H * (1 - .45 * (tiers - 1)) - .7 * Rc * (1 - .3 * (tiers - 1)) + .1
    stem = np.array([(sr * 1.8, 0), (sr * 1.4, top * .07), (sr * 1.0, top * .3), (sr * .88, top * .6), (sr * .8, top * .85), (sr * .9, top)])
    m.lathe(stem, 14, "plaster", np.array([(.85, .7, .5), (1.05, .9, .68)] + [PALE] * 4), at=o, lump=lambda a, i: 1 + .06 * np.sin(3 * a + sd) + .03 * np.cos(7 * a))
    y0 = top * .62
    m.lathe(np.array([(sr * .84, y0), (sr * 1.5, y0 - .12 * sr), (sr * 1.95, y0 - .3 * sr), (sr * 1.9, y0 - .26 * sr), (sr * 1.5, y0 - .06 * sr), (sr * .84, y0 + .12 * sr)]), 16, "plaster", PALE, at=o, lump=lambda a, i: 1 + .05 * np.cos(11 * a + sd))
    for i in range(tiers):
        q = Rc * (1 - .3 * i); cy = H * (1 - .45 * i) - .7 * q; cm = Mesh()
        ct = np.array(tint) * (1 - .12 * i)
        rows = np.array([(1.2, .95, .7), (1.2, .95, .7), ct * 1.12, ct, ct * .95, ct * .85, ct * .78])
        cm.lathe(cap * q, 20, "fruit", rows, lump=lambda a, i2, s=sd + i: 1 + (.035 * np.cos(7 * a + s) + .04 * np.sin(3 * a - s)) * (i2 > 0))
        cap_gills(cm, q, sd + i)
        for j in range(15 + 5 * (1 - i)):
            rho = r.uniform(.12, .85); a = r.uniform(0, math.tau); y = np.interp(rho, [0, .3, .62, .93], [.7, .66, .5, .22]) * q
            cm.ball(q * r.uniform(.04, .09), v(rho * q * math.cos(a), y + .01 * q, rho * q * math.sin(a)), "plaster", (1.5, 1.45, 1.3), 1, 0, 0, (1, .4, 1))
        cm.ball(.5 * q, v(0, -.15 * q, 0), "glow", (.3, .46, .2), 2, 0, 0, (1, .1, 1))
        for j in range(5):
            cm.ball(.035 * q, horiz(j * 1.26 + sd) * .72 * q + v(0, -.17 * q, 0), "glow", (.4, .62, .24), 1)
        m.merge(cm, euler(r.uniform(3, 8) * (1 if i == 0 else -1), r.uniform(0, 360), r.uniform(-6, 6)), o + v(0, cy, 0))
    for j in range(3):
        moss_patch(m, o + horiz(r.uniform(0, 6)) * sr * 1.6 + v(0, .05, 0), UP, sr * 1.4, sd + j)


def giant(seed, H, Rc, tiers=2, tint=CAP, cluster=()):
    """Giant mushroom cluster: one big stem with gilled, spotted, slumped caps and a few smaller ones leaning in."""
    m = Mesh(); giant_one(m, (0, 0, 0), H, Rc, tiers, tint, seed)
    for i, (dx, dz, h, rc, tn) in enumerate(cluster):
        giant_one(m, (dx, 0, dz), h, rc, tn, np.array(tint) * (1.0 + .1 * (i % 2)) * (.92 if i else 1), seed + 10 + i)
    return m.bake_ao(.25, 10)


def mushroom_patch(seed):
    """Ground cluster of small toadstools in several sizes."""
    r = rng(seed); m = Mesh()
    for i in range(7):
        a = r.uniform(0, math.tau); d = r.uniform(0, .55) * (i > 0)
        toadstool(m, horiz(a) * d, r.uniform(.07, .17) * (1.5 if i == 0 else 1), [(1.5, .3, .2), (1.4, .8, .32), (1.2, .55, .35)][i % 3], seed + i)
    return m.bake_ao(.25, 8)


def toadstool_ring(seed):
    r = rng(seed); m = Mesh()
    for i in range(13):
        a = i / 13 * math.tau + r.normal(0, .08); toadstool(m, horiz(a) * (1.15 + r.normal(0, .06)), r.uniform(.09, .15), [(1.5, .3, .2), (1.45, .75, .3)][i % 2], seed + i)
    for i in range(10):
        m.ball(.4, horiz(r.uniform(0, 6)) * r.uniform(.5, 1.0) + v(0, .01, 0), "moss", np.array(MOSS) * r.uniform(.85, 1.1), 1, .03, i, (1, .08, 1))
    return m.bake_ao(.2, 8)


def glow_mushroom(seed):
    """A cluster of faintly glowing blue-violet toadstools for the rim of a sacred place."""
    r = rng(seed); m = Mesh()
    for i in range(5):
        a = r.uniform(0, math.tau); d = r.uniform(.1, .45) * (i > 0)
        toadstool(m, horiz(a) * d, r.uniform(.1, .22) * (1.3 if i == 0 else 1), (.26, .5, .75) if i % 2 else (.42, .3, .72), seed + i, 0, "glow")
    return m


def root_arch(seed=90):
    """A huge arch of two intertwined living roots, 7 m across and 4.8 m high, sunk into the ground at both feet."""
    r = rng(seed); m = Mesh(); th = np.linspace(0, math.pi, 16)
    for k, (zo, rr) in enumerate(((0, .75), (.35, .5))):
        pts = np.stack([np.cos(th) * 3.2 + .3 * np.sin(th * 3 + k), np.sin(th) * (4.6 - .5 * k) - .5 + .2 * np.sin(th * 5), zo * np.sin(th * 2 + k) + .1 * np.sin(th * 7)], 1)
        m.tube(pts, rr * (.45 + .55 * np.abs(np.cos(th)) ** 1.5) + .1, 9, "bark", BARK, .8 * (k + 1), .22, seed + k, caps=False)
    for sg in (-1, 1):
        m.ball(1.1, v(sg * 3.2, .2, 0), "bark", BARK, 2, .15, seed + sg, (1.2, .6, 1.2))
        for q in range(3):
            a = (q - 1) * .9 + (0 if sg > 0 else math.pi)
            m.tube([v(sg * 3.2, .5, 0), v(sg * 3.2 + math.cos(a) * 1.5, .1, math.sin(a) * 1.5), v(sg * 3.2 + math.cos(a) * 2.7, -.4, math.sin(a) * 2.7)], [.35, .22, .1], 7, "bark", BARK, 0, .3, seed + q + 5 * sg)
        for g in range(8):
            moss_patch(m, v(sg * 3.2 + r.normal(0, .5), .3 + .5 * g, r.normal(0, .3)), v(0, 1, 1), r.uniform(.15, .3), seed + g + 20 * sg)
    for g in range(6):
        curtain(m, v(math.cos(1.0 + g * .25) * 3.2, math.sin(1.0 + g * .25) * 4.4 - .8, .1), r, r.uniform(.5, .9), r.uniform(1.0, 2.0))
    return m.bake_ao(.9, 10)


def antler_shrine(seed=95):
    """A fallen giant 12 m long lying along X, its upturned root plate at the back and antlers of living bough at its head, with a lit hollow, runes, candles and offerings on a dais before it."""
    r = rng(seed); m = Mesh(); xs = np.linspace(-6, 6, 18)
    path = np.stack([xs, 1.7 + .12 * np.sin(xs * .9), .15 * np.sin(xs * .7)], 1)
    m.tube(path, 1.75 - .02 * xs + .05 * np.sin(xs * 2), 12, "bark", BARK, .1, .12, seed, flute=5)
    m.ball(3.2, v(-6.3, 2.4, 0), "bark", np.array(BARK) * .85, 3, .35, seed, (.28, .9, 1.0))
    for k in range(14):
        a = k / 14 * math.tau; d = v(0, math.sin(a), math.cos(a))
        m.tube([v(-6.3, 2.4, 0) + d * .8, v(-7.0, 2.4, 0) + d * 2.6 + v(0, .3, 0), v(-7.8, 2.4, 0) + d * 4.0 + v(-.2, r.uniform(-.3, .8), 0)], [.4, .25, .08], 6, "bark", BARK, 0, .3, seed + k)
    for sg in (-1, 1):
        for t_ in range(2):
            base = v(4.5 + t_ * .8, 3.0, sg * (.5 + t_ * .3)); L = 9.0 - t_ * 1.8
            bp = nature.path(base, unit(v(.25, 1.0, sg * (.55 + .3 * t_))), L, r, 7, .12, .02)
            m.tube(bp, np.linspace(.4 - .08 * t_, .05, 8), 7, "wood", (1.15, 1.0, .8), .3, .15, seed + sg * 3 + t_)
            for q in (3, 4, 5):
                tp = nature.path(bp[q], unit(v(r.normal(0, .3), 1.0, sg * r.uniform(.3, 1.0))), L * .35, r, 4, .1, .05)
                m.tube(tp, np.linspace(.13, .03, 5), 5, "wood", (1.15, 1.0, .8), 0, .12, seed + q + 9 * sg, caps=False)
                m.ball(.14, tp[-1], "glow", (2.0, 1.3, .45), 1)
            m.ball(.2, bp[-1], "glow", (2.0, 1.3, .45), 1)
    m.ball(.7, v(3.0, 1.6, 1.65), "glow", (1.5, 1.15, .55), 2, 0, 0, (.75, 1.3, .45))
    m.tube([v(3.0 + math.cos(a) * .6, 1.6 + math.sin(a) * 1.0, 1.7) for a in np.linspace(0, math.tau, 16)], .1, 6, "bark", np.array(BARK) * 1.1, 0, .3, 4, caps=False)
    for g in range(4):
        rune(m, v(-2.4 + g * 1.6, 1.9 + .3 * (g % 2), 1.72), v(0, 0, 1), .9, seed + g)
    m.box((7.0, .3, 2.4), (0, .15, 3.4), mat="masonry", tint=STONE, bevel=.05, wob=.03, seed=3)
    m.box((5.4, .25, 1.8), (0, .43, 3.4), mat="masonry", tint=PALE, bevel=.05, wob=.03, seed=4)
    for x in (-2.0, 0.0, 2.0):
        candle(m, v(x, .56, 3.0), .22); candle(m, v(x + .3, .56, 3.7), .15)
    for sx in (-1, 1):
        rune_stone(m, v(sx * 2.9, .56, 3.4), sx * .1, 4.6, .9, 97 + sx, 5, .5)
        candle(m, v(sx * 2.9, .56, 4.2), .9, .13, 3.5); candle(m, v(sx * 3.7, .56, 3.9), .6, .1, 3.0)
    offering(m, v(-1.0, .56, 3.4), 3, 0); offering(m, v(1.1, .56, 3.5), 4, 1)
    for g in range(22):
        x = r.uniform(-5.5, 5.5); moss_patch(m, v(x, 3.3 + .1 * math.sin(x * .9), r.normal(0, .5)), UP, r.uniform(.2, .4), seed + g)
    for g in range(3):
        x = r.uniform(-3, 3); m.ball(.45, v(x, 1.5, 1.6), "fruit", (1.35, .85, .42), 2, 0, 0, (1, .2, .8), rot=frame(v(0, .1, 1)))
    for g in range(6):
        curtain(m, v(r.uniform(-4, 4), 3.4, r.uniform(-1.4, 1.4)), r, .8, r.uniform(1.0, 2.2))
    sap_veins(m, path, np.full(18, 1.75), 18, r, 8, 1.4)
    return m.bake_ao(1.0, 10)


def floor_roots(seed=33):
    """Roots lying flush across a clearing floor, 9 m long and half sunk."""
    r = rng(seed); m = Mesh(); xs = np.linspace(-4.5, 4.5, 14)
    path = np.stack([xs, .02 + .05 * np.sin(xs * 1.9), .8 * np.sin(xs * .6 + seed) + .15 * np.sin(xs * 2.3)], 1)
    end = np.clip((4.5 - np.abs(xs)) / 1.6, 0, 1); path[:, 1] -= .16 * (1 - end) ** 2  # both ends taper and go under
    m.tube(path, (.2 + .1 * np.cos(xs / 4.5 * 1.4)) * (.12 + .88 * end ** .7), 7, "bark", BARK, 0, .25, seed, caps=True)
    for g in (3, 9):
        m.tube([path[g], path[g] + v(.5, 0, .8 * (1 if g < 6 else -1)), path[g] + v(1.2, -.08, 1.6 * (1 if g < 6 else -1))], [.12, .09, .02], 6, "bark", BARK, 0, .2, seed + g, caps=True)
    return m


def berry_bush(seed):
    r = rng(seed); m = nature.shrub(seed, (.92, 1.05, .45), "leaf_oval", .62, 4)
    for i in range(26):
        d = unit(r.normal(0, 1, 3)); d[1] = abs(d[1]) * .8 + .15
        m.ball(.04, v(0, .4, 0) + d * v(.8, .6, .8) * r.uniform(.8, 1.0), "fruit", [(1.6, .16, .22), (1.5, .22, .5), (1.6, .45, .2)][i % 3 if i % 5 else 0], 1)
    return m


def bramble(seed):
    """A tangle of thorny arching canes with small leaves and a few berries."""
    r = rng(seed); m = Mesh()
    for i in range(7):
        a = r.uniform(0, math.tau); d = horiz(a); h = r.uniform(.7, 1.3); L = r.uniform(.9, 1.5)
        pts = np.array([d * L * s + v(r.normal(0, .03), h * math.sin(s * 2.4) * (1 - s * .35) + .05 - .5 * s * s * (L / 2), r.normal(0, .03)) for s in np.linspace(0, 1, 7)])
        pts[:, 1] = np.maximum(pts[:, 1], .02)
        m.tube(pts, np.linspace(.035, .012, 7), 5, "bark", (.5, .24, .22), 0, .25, seed + i, caps=False)
        for j in (2, 4, 5):
            m.card(pts[j], horiz(a + 1.2) * .3, v(0, .24, 0), "leaf_maple", np.array((1.15, .55, .3)) * (1 + r.normal(0, .1, 3)), .9, base=False)
        if i % 2 == 0:
            m.ball(.035, pts[4] + v(0, -.03, 0), "fruit", (1.4, .18, .35), 1)
    return m.bake_ao(.3, 8)


def fallen_log(seed=77):
    """Fallen log, 4.2 m long and 0.9 m thick, with moss, shelf fungi and toadstools."""
    r = rng(seed); m = Mesh(); xs = np.linspace(-2.1, 2.1, 12)
    path = np.stack([xs, .42 + .03 * np.sin(xs * 1.7) + .0 * xs, .08 * np.sin(xs * 1.1)], 1)
    m.tube(path, np.array([.46, .47, .45, .46, .44, .45, .47, .45, .44, .46, .43, .4]), 10, "bark", BARK, .1, .12, seed, flute=0)
    m.tube([v(2.0, .42, 0), v(2.1, .42, 0)], [.34, .3], 9, "wood", (1.0, .78, .6), caps=True)
    for i in range(7):
        x = r.uniform(-1.9, 1.7); moss_patch(m, v(x, .84 + .02 * math.sin(x * 1.7), .06 * r.normal()), UP, r.uniform(.25, .45), seed + i)
    for i in range(3):
        x = r.uniform(-1.4, 1.4); s = r.choice([-1, 1]); m.ball(.2, v(x, .55, s * .42), "fruit", (1.35, .85, .42), 2, 0, 0, (1, .18, .8), rot=frame(v(0, .2, s)))
        m.ball(.15, v(x + .05, .7, s * .38), "plaster", (1.5, 1.3, .95), 2, 0, 0, (1, .18, .8), rot=frame(v(0, .2, s)))
    for i in range(4):
        toadstool(m, v(r.uniform(-1.5, 1.5), .82, r.uniform(-.1, .1)), r.uniform(.05, .09), (1.5, .35, .22), seed + i, 3)
    m.tube([v(-1.6, .6, .1), v(-1.9, .2, .4), v(-2.3, .02, .5)], [.14, .1, .04], 6, "bark", BARK, 0, .3, seed + 9)
    return m.bake_ao(.5, 10)


def arch():
    """Moss-covered arch: two piers and a semicircular ring, 2.8 m piers, 1.9 m span."""
    r = rng(7); m = Mesh(); H, W = 2.8, 1.9
    for s in (-1, 1):
        m.box((1.0, H, 1.2), (s * W, H / 2, 0), mat="masonry", tint=STONE, bevel=.05, wob=.04, seed=s + 2)
        m.box((1.2, .16, 1.4), (s * W, .08, 0), mat="masonry", tint=STONE, bevel=.04, wob=.03, seed=s + 5)
        m.box((1.14, .14, 1.3), (s * W, H + .07, 0), mat="masonry", tint=PALE, bevel=.04, wob=.03, seed=s + 8)
    m.tube([v(W * math.cos(a), H + W * math.sin(a), 0) for a in np.linspace(0, math.pi, 17)], .42, 9, "masonry", STONE, 0, .08, 7, caps=False)
    m.box((.5, .55, .95), (0, H + W + .05, 0), mat="masonry", tint=PALE, bevel=.05, wob=.03, seed=11)
    for th in (.5, 1.2, 1.9, 2.6):
        m.ball(.36, v(W * math.cos(th), H + W * math.sin(th), .02), "moss", MOSS, 2, .1, int(th * 10), (1.3, .45, 1.1))
    for s in (-1, 1):
        m.ball(.38, v(s * W, H + .2, 0), "moss", MOSS, 2, .1, 3, (1.4, .35, 1.2))
        m.tube([v(s * W + .35 * s, .1, .62), v(s * W + .1 * s, 1.0, .64), v(s * W + .3 * s, 2.0, .62), v(s * W, 3.0, .6)], [.07, .06, .05, .04], 5, "bark", BARK, 0, .3, 3 + s, caps=False)
        for k in range(4):
            m.card(v(s * W + r.normal(0, .2), H * r.uniform(.4, .8), .64), horiz(r.uniform(0, 3)) * .6, v(0, .8, 0), "leaf_ivy", np.array(LICHEN) * (1 + r.normal(0, .1, 3)), .9, base=False)
    for k in range(6):
        a = r.uniform(.4, 2.7); curtain(m, v(W * math.cos(a), H + W * math.sin(a) - .35, .1), r, .5, r.uniform(.9, 1.6))
    return m.bake_ao(.9, 14)


def column():
    """Broken column: four fluted drums on a plinth, the top drum tilted, with moss and creepers."""
    r = rng(42); m = Mesh(); m.box((1.5, .3, 1.5), (0, .15, 0), mat="masonry", tint=STONE, bevel=.04, wob=.03, seed=1)
    for i in range(4):
        rot = euler(8, 0, 12) if i == 3 else np.eye(3)
        m.lathe(np.array([(.58, 0), (.56, .36), (.6, .7), (.62, .8)]), 14, "masonry", STONE, at=v(r.normal(0, .03), .3 + .78 * i, r.normal(0, .03)), rot=rot, lump=lambda a, i2: 1 + .04 * np.sin(3 * a + i2) + .045 * np.cos(10 * a))
    m.ball(.42, v(.2, .3, .3), "moss", MOSS, 2, .1, 4, (1.2, .35, 1.2))
    m.ball(.36, v(-.1, 3.3, .1), "moss", MOSS, 2, .1, 6, (1.3, .4, 1.2))
    m.tube([v(.5, .2, .3), v(.4, 1.2, .55), v(.1, 2.2, .6), v(-.2, 3.0, .45)], [.06, .05, .045, .035], 5, "bark", BARK, 0, .3, 4, caps=False)
    for k in range(5):
        m.card(v(.1 + r.normal(0, .2), 1.0 + .5 * k, .55), horiz(r.uniform(0, 3)) * .5, v(0, .6, 0), "leaf_ivy", np.array(LICHEN) * (1 + r.normal(0, .1, 3)), .9, base=False)
    return m.bake_ao(.6, 12)


def column_fallen():
    """A stub on its plinth and the drums of a toppled column lying along +X, 4.3 m in all."""
    r = rng(51); m = Mesh(); m.box((1.5, .3, 1.5), (0, .15, 0), mat="masonry", tint=STONE, bevel=.04, wob=.03, seed=2)
    m.lathe(np.array([(.58, 0), (.56, .36), (.6, .6), (.5, .78), (.34, .86)]), 12, "masonry", STONE, at=v(0, .3, 0))
    for i, x in enumerate((1.35, 2.2, 3.1)):
        m.lathe(np.array([(.58, 0), (.56, .36), (.6, .7), (.62, .8)]), 14, "masonry", STONE, at=v(x + r.normal(0, .05), .6, r.normal(0, .12)), rot=euler(0, r.normal(0, 8), -90 + r.normal(0, 3)), lump=lambda a, i2: 1 + .045 * np.cos(10 * a))
    m.lathe(np.array([(.46, 0), (.7, .12), (.8, .26), (.9, .3)]), 12, "masonry", PALE, at=v(3.9, .6, .05), rot=euler(0, 0, -90))
    for x in (1.2, 2.6, 0.1):
        m.ball(.36, v(x, .9, .1), "moss", MOSS, 2, .1, int(x * 9), (1.4, .35, 1.2))
    return m.bake_ao(.6, 12)


def stairs():
    """Five worn steps ascending along +X, 3.6 m long and 4.2 m wide, with cheek walls, moss and root."""
    r = rng(61); m = Mesh()
    for i in range(5):
        m.box((.72, .2 * (i + 1) + .5, 4.0), (-1.8 + .72 * (i + .5), (.2 * (i + 1) - .5) / 2, 0), mat="masonry", tint=STONE, bevel=.03, wob=.025, seed=60 + i)
    for s in (-1, 1):
        m.box((3.7, .9, .4), (0, .0 + .2, s * 2.1), euler(0, 0, 15.5 if True else 0), mat="masonry", tint=PALE, bevel=.05, wob=.04, seed=70 + s)
        x = r.uniform(-1.4, 1.2); m.ball(.4, v(x, .6 + .267 * x, s * 2.1), "moss", MOSS, 2, .1, 4 + s, (1.4, .35, 1.1))
    for i in range(7):
        x = r.uniform(-1.7, 1.7); m.ball(.3, v(x, .2 * (int((x + 1.8) / .72) + 1) + .02, r.uniform(-1.8, 1.8)), "moss", MOSS, 2, .08, 70 + i, (1.3, .15, 1.3))
    m.tube([v(-1.6, .02, -1.0), v(-.6, .3, -.5), v(.3, .55, -.7), v(1.2, .95, -.3), v(1.8, 1.3, .2)], [.1, .09, .08, .06, .04], 6, "bark", BARK, 0, .3, 5, caps=False)
    return m.bake_ao(.7, 12)


def statue():
    """A broken plinth and the robed statue that fell from it, lying along +X, 4 m in all."""
    r = rng(71); m = Mesh()
    m.box((1.3, .8, 1.3), (0, .4, 0), mat="masonry", tint=STONE, bevel=.05, wob=.03, seed=1)
    m.box((.9, .3, 1.0), (.05, .93, 0), euler(0, 15, 4), mat="masonry", tint=STONE, bevel=.05, wob=.04, seed=2)
    body = np.array([v(1.0, .38, .05), v(1.6, .43, .02), v(2.4, .4, .08), v(3.0, .34, .14), v(3.5, .3, .2)])
    m.tube(body, [.28, .4, .38, .3, .2], 9, "masonry", PALE, 0, .05, 3)
    m.ball(.24, v(.8, .5, .05), "masonry", PALE, 2, .01, 2, (1, 1.1, 1))
    m.tube([v(1.8, .55, -.2), v(1.9, .55, -.7), v(2.0, .35, -1.0)], [.1, .09, .08], 6, "masonry", PALE, 0, .05, 9)
    m.tube([v(1.6, .55, .2), v(2.2, .75, .45), v(2.8, .5, .6)], [.1, .09, .07], 6, "masonry", PALE, 0, .05, 12)
    for p in ((1.2, .62, 0), (2.4, .62, .05), (3.1, .5, .12), (.5, .82, .3)):
        m.ball(.3, v(*p), "moss", MOSS, 2, .1, int(p[0] * 10), (1.3, .4, 1.2))
    m.tube([v(.5, .0, .5), v(1.5, .3, .8), v(2.5, .1, .7), v(3.4, .35, .5)], [.06, .05, .05, .04], 5, "bark", BARK, 0, .3, 8, caps=False)
    return m.bake_ao(.6, 12)


def standing_stone():
    """Monolith of the arena ring, 2.6 m tall, with runes that glow on its broad faces."""
    m = Mesh(); rune_stone(m, v(0, 0, 0), 0, 2.6, 1.0, 31, 3, .55)
    return m.bake_ao(.6, 12)


def ruin_wall():
    """Overgrown broken wall of courses, 3.0 m long and 1.6 m high at the tallest, with creepers, moss and a root across the top."""
    r = rng(83); m = Mesh()
    for i, (x, w, h) in enumerate([(-1.0, .8, 1.6), (-.2, .8, 1.2), (.6, .8, 1.45), (1.25, .5, .9)]):
        m.box((w, h, .6), (x, h / 2, 0), mat="masonry", tint=STONE, bevel=.05, wob=.05, seed=40 + i)
        for c in range(int(h / .4)):
            m.box((w + .04, .05, .64), (x, .4 * (c + 1), 0), mat="masonry", tint=PALE, bevel=.01, wob=.01, seed=50 + c)
    m.box((3.0, .2, .8), (0, .1, 0), mat="masonry", tint=STONE, bevel=.04, wob=.03, seed=88)
    for x, h in ((-1.0, 1.6), (.6, 1.45)):
        m.ball(.34, v(x + .1, h + .02, 0), "moss", MOSS, 2, .1, int(x * 10) % 7, (1.4, .35, 1.1))
    m.ball(.7, v(-.2, 1.2, .2), "moss", MOSS, 2, .1, 5, (1.4, .4, .5))
    m.tube([v(-1.4, .0, .36), v(-.9, 1.0, .34), v(-.2, 1.35, .3), v(.6, 1.55, .3), v(1.2, .6, .34)], [.08, .07, .06, .06, .04], 6, "bark", BARK, 0, .3, 6, caps=False)
    for k in range(8):
        m.card(v(r.uniform(-1.3, 1.3), r.uniform(.5, 1.2), .33), horiz(r.uniform(0, 3)) * .5, v(0, .7, 0), "leaf_ivy", np.array(LICHEN) * (1 + r.normal(0, .1, 3)), .9, base=False)
    curtain(m, v(.6, 1.45, -.3), r, .7, 1.1)
    return m.bake_ao(.8, 12)


def shrine_stele():
    """Shrine of the Sporefall: a stepped plinth, a tall carved stele and two low stones with glowing runes, garlands, candles and offerings."""
    r = rng(45); m = Mesh()
    m.box((2.2, .24, 2.2), (0, .12, 0), mat="masonry", tint=STONE, bevel=.05, wob=.03, seed=45)
    m.box((1.8, .22, 1.8), (0, .35, 0), mat="masonry", tint=PALE, bevel=.05, wob=.03, seed=46)
    m.box((.95, 2.2, .42), (0, 1.56, 0), mat="masonry", tint=STONE, bevel=.07, wob=.015, seed=47)
    m.box((.8, .2, .36), (0, 2.76, 0), euler(0, 12, 0), mat="masonry", tint=PALE, bevel=.05, wob=.02, seed=48)
    for sgn in (1, -1):
        out = v(0, 0, sgn)
        for g in range(5):
            rune(m, v(0, .75 + .38 * g, sgn * .22), out, .22, 45 + g * 5 + sgn)
    for s in (-1, 1):
        rune_stone(m, v(s * .7, .46, .2), s * .25, 1.15, .42, 50 + s, 1, .3)
    m.ball(.17, v(0, 3.05, 0), "glow", (1.2, 1.55, 1.0), 2)
    for i in range(14):
        m.ball(.028, v(r.normal(0, .55), r.uniform(1.0, 3.4), r.normal(0, .55)), "glow", (1.0, 1.4, .8), 1)
    garland(m, v(-.45, 2.2, .24), v(.45, 2.2, .24), .5, 3)
    garland(m, v(-.45, 1.5, -.24), v(.45, 1.5, -.24), .4, 4)
    for x, z in ((-.78, -.78), (.78, -.78), (.78, .78), (-.78, .78)):
        candle(m, v(x, .46, z), .2 + .06 * r.random())
    offering(m, v(-.3, .46, .75), 1, 0); offering(m, v(.3, .46, .72), 2, 1)
    for i in range(4):
        toadstool(m, v(r.uniform(-.7, .7), .46, r.choice([-1, 1]) * r.uniform(.55, .8)), r.uniform(.06, .1), (1.5, .35, .22), 45 + i, 3)
    return m.bake_ao(.6, 12)


def shrine_root():
    """Shrine of the Waking Root: a sap-filled stone bowl with roots spiralling up round an amber egg, ringed by three runed stones."""
    r = rng(46); m = Mesh()
    m.lathe(np.array([(1.2, 0), (1.2, .14), (1.12, .18), (1.0, .22)]), 16, "masonry", STONE)
    m.lathe(np.array([(.72, .2), (.82, .36), (.76, .58), (.66, .66), (.6, .62), (.55, .45), (.2, .4)]), 14, "rock", STONE)
    m.ball(.5, v(0, .52, 0), "glow", (1.5, .95, .3), 2, 0, 0, (1, .1, 1))
    for k in range(3):
        pts = [v(.72 * math.cos(k * 2.1 + s * 1.2), .6 + 1.2 * s, .72 * math.sin(k * 2.1 + s * 1.2)) for s in np.linspace(0, 1, 12)]
        m.tube(pts, np.linspace(.12, .05, 12), 6, "bark", BARK, 0, .25, k, caps=False)
    m.ball(.42, v(0, 1.75, 0), "fruit", GOLD, 2, 0, 3, (1, 1.2, 1))
    m.ball(.2, v(0, 1.75, 0), "glow", (1.2, .8, .3), 1, 0, 0, (1, 1.2, 1))
    for k in range(3):
        a = k * 2.094 + .5; rune_stone(m, horiz(a) * 1.0 + v(0, .18, 0), -a + math.pi / 2, 1.45 + .15 * k, .52, 20 + k, 2, .3)
    for k in range(3):
        a0, a1 = k * 2.094 + .5, (k + 1) * 2.094 + .5
        garland(m, horiz(a0) * .92 + v(0, 1.45, 0), horiz(a1) * .92 + v(0, 1.45, 0), .42, 10 + k)
        am = (a0 + a1) / 2
        candle(m, horiz(am) * 1.0 + v(0, .22, 0), .2); candle(m, horiz(am + .18) * 1.02 + v(0, .22, 0), .14)
        offering(m, horiz(am - .2) * .95 + v(0, .22, 0), 7 + k, k)
    return m.bake_ao(.6, 12)


def shrine_altar():
    """Shrine of the Hollow Light: a hollowed stump holding a light, three runed stones, candles and offerings."""
    r = rng(47); m = Mesh()
    m.lathe(np.array([(.82, 0), (.95, .3), (.8, .75), (.72, 1.0), (.95, 1.18), (.9, 1.24), (.64, 1.2), (.52, 1.0)]), 14, "wood", WOOD, lump=lambda a, i: 1 + .05 * np.sin(4 * a + i))
    m.ball(.34, v(0, 1.1, 0), "glow", (1.3, 1.1, .6), 2, 0, 0, (1, .9, 1))
    for k in range(5):
        a = k * 1.26; m.tube([horiz(a) * .88 + v(0, .05, 0), horiz(a) * 1.1 + v(0, .0, 0), horiz(a) * 1.28 + v(0, -.14, 0)], [.14, .1, .06], 6, "bark", BARK, 0, .3, k, caps=False)
    for k in range(3):
        a = k * 2.094 + 1.0; rune_stone(m, horiz(a) * 1.12 + v(0, -.04, 0), -a + math.pi / 2, 1.9 - .2 * k, .5, 30 + k, 2, .3)
    for k in range(3):
        a0, a1 = k * 2.094 + 1.0, (k + 1) * 2.094 + 1.0
        garland(m, horiz(a0) * 1.0 + v(0, 1.8 - .2 * k, 0), horiz(a1) * 1.0 + v(0, 1.8 - .2 * ((k + 1) % 3), 0), .45, 20 + k)
    stones = [k * 2.094 + 1.0 for k in range(3)]
    for k in range(10):
        a = k / 10 * math.tau + .1
        if all(abs((a - s0 + math.pi) % math.tau - math.pi) > .38 for s0 in stones): candle(m, horiz(a) * 1.0 + v(0, .02, 0), .12 + .1 * r.random())
    offering(m, v(.05, 1.2, .72), 9, 0)
    for k in (1, 2):
        offering(m, horiz(k * 2.094 + 2.1) * 1.0 + v(0, .02, 0), 9 + k, k)
    for i in range(3):
        toadstool(m, horiz(i * 2.3 + .4) * 1.0 + v(0, 0, 0), .08, (1.5, .35, .22), 50 + i, 3)
    return m.bake_ao(.6, 12)


def root_walk(xk, yk, hw, piers, floor, seed):
    """A living arched root walk along X: plank deck at ys+.2, roots arching between piers beneath, rails of thin roots above.

    `xk`/`yk` give the deck centre line (it rises by 0.2 to the plank tops); `hw` is the deck half width; `floor` is how deep the roots reach.
    """
    r = rng(seed); m = Mesh(); L = float(xk[-1]); ys = lambda x: float(np.interp(x, xk, yk)); step = .46
    x = -L + step / 2; i = 0
    while x < L:
        y0, y1 = ys(x - .2), ys(x + .2); ang = math.degrees(math.atan2(y1 - y0, .4)); w = 2 * hw * r.uniform(.95, 1.0)
        col = np.array(shade(WOOD, r, .08)) * ((.78, 1.0, .62) if r.random() < .14 else (1, 1, 1))
        m.box((.4, .1, w), (x + r.normal(0, .01), ys(x) + .14 + r.normal(0, .005), r.normal(0, .03)), euler(0, r.normal(0, 1.2), ang + r.normal(0, .8)), mat="wood", tint=col, bevel=.015, wob=.008, seed=i)
        x += step; i += 1
    xs = np.linspace(-L, L, int(L * 4) + 1)
    for z in (-hw + .05, 0, hw - .05):
        path = np.stack([xs, np.array([ys(q) for q in xs]) - .12 + .03 * np.sin(xs * 2.1 + z), np.full_like(xs, z) + .05 * np.sin(xs * 1.3 + z * 3)], 1)
        m.tube(path, .2 + .05 * np.sin(xs * 1.7 + z), 8, "bark", BARK, 0, .2, int(z * 10) + seed, caps=False)
    ps = sorted(piers)
    for x0 in ps:
        for sg in (-1, 1):
            top = ys(x0) - .12
            pts = [v(x0 + .5 * sg, floor, sg * (hw + 1.3)), v(x0 + .2 * sg, floor + (top - floor) * .3, sg * (hw + .8)), v(x0 - .1 * sg, floor + (top - floor) * .65, sg * (hw + .2)), v(x0, top, sg * (hw - .1))]
            m.tube(pts, [.4, .3, .22, .2], 8, "bark", BARK, .2, .22, seed + int(x0 * 3) + sg)
            m.ball(.55, pts[0] + v(0, .35, 0), "bark", BARK, 2, .1, int(x0) + 9, (1.4, .5, 1.2))
    for sg in (-1, 1):
        for x0, x1 in zip(ps[:-1], ps[1:]):
            mid = (x0 + x1) / 2; peak = ys(mid) - .45; th = np.linspace(0, math.pi, 11)
            m.tube(np.stack([mid + np.cos(th + math.pi) * (x1 - x0) / 2 * -1, floor + (peak - floor) * np.sin(th), np.full(11, sg * (hw + .25)) + .12 * np.sin(th * 2)], 1), .15 + .05 * np.sin(th), 7, "bark", BARK, 0, .3, seed + int(mid) + sg, caps=False)
            moss_patch(m, v(mid, peak + .1, sg * (hw + .25)), UP, .35, int(mid) + 3)
    for sg in (-1, 1):
        z = sg * (hw - .08); xp = np.arange(-L + .8, L - .7, 1.9)
        top = lambda q: ys(q) + .2 + 1.05
        for q in xp:
            dz = r.normal(0, .03); y = ys(q) + .2
            m.tube([v(q, y - .05, z), v(q + .06, y + .4, z + dz), v(q - .05, y + .8, z - dz), v(q, y + 1.05, z)], [.07, .06, .05, .04], 5, "bark", BARK, 0, .25, int(q * 7) + sg)
        path = np.stack([xs, np.array([top(q) for q in xs]) + .03 * np.sin(xs * 2.7 + sg), np.full_like(xs, z) + .03 * np.sin(xs * 1.9)], 1)
        m.tube(path, .055 + .015 * np.sin(xs * 3.1), 6, "bark", BARK, 0, .3, seed + 30 + sg, caps=False)
        for a, b in zip(xp[:-1], xp[1:]):
            q = np.linspace(a, b, 6); pts = np.stack([q, np.array([ys(t) + .2 + .6 for t in q]) - .14 * np.sin(np.linspace(0, math.pi, 6)), np.full(6, z)], 1)
            m.tube(pts, .03, 5, "bark", BARK, 0, .3, int(a * 5) + sg, caps=False)
            if r.random() < .5: curtain(m, v((a + b) / 2, ys((a + b) / 2) + 1.2, z), r, .45, r.uniform(.5, .9))
        for q in xp[::4]:
            m.ball(.07, v(q, ys(q) + .2 + 1.2, z), "ember", FLAME, 1)
    for i in range(7):
        x = r.uniform(-L + 2, L - 2); moss_patch(m, v(x, ys(x) + .22, r.uniform(-.8, .8)), UP, r.uniform(.25, .45), seed + i)
    return m.bake_ao(.7, 10)


def root_bridge():
    """Root bridge across the pond: 40 m, deck 1.0 m above its ends, plank deck and thin-root rails on living root arches."""
    return root_walk([-20, -16, 16, 20], [-.22, .78, .78, -.22], 1.5, [-17, -12, -4, 4, 12, 17], -3.0, 5)


def causeway():
    """Elevated root walk, 14 m with a deck 2.3 m above its ends, plank deck, thin-root rails and living root piers into the gully."""
    return root_walk([-7, -3.5, 3.5, 7], [-.22, 2.08, 2.08, -.22], 1.4, [-5.8, -3.5, 0, 3.5, 5.8], -2.9, 7)


MUSH_A = [(2.7, .6, 1.3, .6, 1), (-2.4, 1.6, 1.8, .75, 1), (1.0, -3.0, .9, .45, 1)]
MUSH_B = [(-2.2, .8, 1.0, .5, 1), (2.0, -1.2, 1.5, .62, 1)]

ASSETS = {
    "aw_tree_0": lambda: colossal(10, 23, 1.25, (.10, .06), 1.0, 6.5, 7, 2.2, 38, fungi=True),
    "aw_tree_1": lambda: colossal(11, 27, 1.3, (-.16, .08), 1.4, 7.5, 8, 2.4, 40, COPPER, AMBER, "leaf_maple"),
    "aw_tree_2": lambda: colossal(12, 19, 1.05, (.05, -.12), 2.2, 5.8, 6, 2.0, 34, GOLD, AMBER, "leaf_oval"),
    "aw_tree_hollow": lambda: colossal(13, 28, 1.5, (.02, 0), .6, 8.0, 8, 2.6, 42, hollow=True, fungi=True),
    "aw_tree_mid_0": lambda: colossal(15, 8.5, .6, (.08, .04), 1.2, 3.4, 4, 1.7, 24, AMBER, GOLD, "leaf_aspen", lite=True),
    "aw_tree_mid_1": lambda: colossal(16, 9.5, .65, (-.1, .06), 1.6, 3.8, 4, 1.8, 24, COPPER, AMBER, "leaf_maple", lite=True),
    "aw_tree_far": lambda: colossal(17, 8.0, .5, (.04, -.05), 1.0, 3.0, 3, 1.9, 20, COPPER, GOLD, "leaf_oval", lite=True),
    "aw_tree_slim_0": lambda: colossal(18, 13, .42, (.05, .03), 1.0, 3.4, 5, 2.4, 28, AMBER, GOLD, "leaf_aspen", lite=True, crown=.78, span=.2, taper0=.86),
    "aw_tree_slim_1": lambda: colossal(19, 16, .5, (-.06, .04), 1.3, 3.8, 5, 2.8, 28, COPPER, AMBER, "leaf_maple", lite=True, crown=.8, span=.17, taper0=.88),
    "aw_tree_slim_2": lambda: colossal(20, 17.5, .45, (.03, -.05), 1.6, 3.6, 5, 2.6, 28, GOLD, COPPER, "leaf_oval", lite=True, crown=.8, span=.17, taper0=.9),
    "aw_root_arch": root_arch,
    "aw_antler_shrine": antler_shrine,
    "aw_floor_roots": floor_roots,
    "aw_glow_mushroom": lambda: glow_mushroom(8),
    "aw_sapling": lambda: colossal(14, 6.5, .3, (.2, -.1), 1.5, 2.4, 5, .9, 22, lite=True),
    "aw_mushroom_0": lambda: giant(1, 5.0, 2.3, 2, CAP, MUSH_A),
    "aw_mushroom_1": lambda: giant(2, 2.6, 1.7, 1, (1.45, .5, .32), MUSH_B),
    "aw_mushroom_2": lambda: mushroom_patch(3),
    "aw_toadstool_ring": lambda: toadstool_ring(4),
    "aw_berry_bush": lambda: berry_bush(5),
    "aw_bramble": lambda: bramble(6),
    "aw_fern": lambda: nature.tuft(7, "grass_fern", (.9, 1.1, .5), 1.5, 1.1, 7, .2, .3),
    "aw_log": fallen_log,
    "aw_arch": arch,
    "aw_column": column,
    "aw_column_fallen": column_fallen,
    "aw_stairs": stairs,
    "aw_statue": statue,
    "aw_standing_stone": standing_stone,
    "aw_ruin_wall": ruin_wall,
    "aw_shrine_stele": shrine_stele,
    "aw_shrine_root": shrine_root,
    "aw_shrine_altar": shrine_altar,
    "aw_root_bridge": root_bridge,
    "aw_causeway": causeway,
}
