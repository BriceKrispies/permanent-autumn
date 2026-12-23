"""Builds the tileable detail layers. Order in LAYERS is the texture array index used by the material table."""
import os, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import *

INK = col(.10, .075, .08)


def daub(seed, lo=.42, hi=.6, f=5):
    """Broad brush patches with a soft but visible edge: the base every material sits on."""
    a = warp(noise(seed, f, 3), seed + 7, f * 2, 26)
    q = (np.floor(a * 4) + step(a * 4 % 1, .5, .55)) / 4
    return lo + (hi - lo) * (.65 * q + .35 * noise(seed + 3, f * 5, 3))


def canvas():
    b = daub(1); return pack(b, .5 + (b - .5))


def bark():
    f = lambda x, y: np.pi / 2 + .35 * np.sin(x / N * 2 * np.pi * 2 + np.sin(y / N * 2 * np.pi) * 1.5)
    ridge = noise(11, 9, 4, stretch=(1.6, .22)); ridge = warp(ridge, 12, 4, 40)
    deep = hatch(13, 170, f, .1, 360, 11, .25); fine = hatch(14, 620, f, .14, 150, 3.6, .3); lite = hatch(15, 800, f, .12, 190, 7, .3)
    c = mix(col(.36, .33, .33), col(.66, .58, .52), ridge)
    c = mix(c, col(.9, .76, .6), lite * .5 * ridge); c = mix(c, INK, np.clip(deep * .85 + fine * .5, 0, 1))
    return pack(c, .25 + .6 * ridge - .35 * blur(deep, 2))


def planks():
    c = np.zeros((N, N, 3)); h = np.zeros((N, N)); r = rng(21); k = 6; w = N // k
    grain = noise(22, 14, 4, stretch=(1.5, .12)); y, x = np.mgrid[0:N, 0:N]
    for i in range(k):
        m = (x // w == i) if i < k - 1 else (x >= i * w)
        t = r.uniform(.42, .6); g = np.roll(grain, r.integers(N), 0)
        c[m] = mix(col(t, t * .96, t * .93), col(t * 1.3, t * 1.2, t * 1.08), g)[m]; h[m] = (.55 + .2 * g + r.uniform(-.06, .06))[m]
    s = Strokes()
    for i in range(k):
        s.stroke([(i * w + 5 * np.sin(j * .9 + i), j * N / 24) for j in range(-1, 26)], lambda t: np.full_like(t, 8) + 4 * np.sin(t * 40))
        yy = r.integers(N); s.stroke([(i * w + 4, yy), (i * w + w * .5, yy + 3), ((i + 1) * w - 3, yy)], 9)
    fine = hatch(23, 900, np.pi / 2, .03, 220, 3.5, .08); lite = hatch(24, 300, np.pi / 2, .03, 200, 4, .08); gaps = s.array()
    c = mix(c, col(.95, .84, .7), lite * .4); c = mix(c, INK, np.clip(gaps + fine * .6, 0, 1))
    return pack(c, h - .5 * gaps - .15 * fine)


def stones(seed, count, aspect, gap, gapcol, brick=False, jitter=.8, chips=1.0, tint=.16):
    ids, e, v = cells(seed, count, jitter, aspect, brick=brick)
    e = e + (noise(seed + 1, 22, 3) - .5) * 14
    r = rng(seed + 2); k = ids.max() + 1
    tone = r.uniform(.5 - tint, .5 + tint * .8, k); warm = r.normal(.006, .013, k)
    body = daub(seed + 3, -.08, .08, 9)
    base = tone[ids] + body
    lit = np.clip((-v[..., 0] - v[..., 1]) / 90, -1, 1) * step(e, 26, 40) * -.05
    inner = step(e, gap + 8, 12)
    rim = inner * (1 - step(e, gap + 20, 12)) * (step(-v[..., 0] - v[..., 1], 10, 60))
    under = (1 - step(e, gap + 24, 22)) * step(v[..., 0] + v[..., 1], 10, 60)
    c = np.stack([base + warm[ids] + lit, base + lit, base - warm[ids] + lit], 2)
    c = mix(c, col(.95, .88, .8), rim * .55); c = mix(c, col(.28, .27, .34), under * .6)
    ang = lambda x, y: .6
    chip = hatch(seed + 5, int(1100 * chips), ang, .5, 42, 3.4, .5); spot = step(noise(seed + 6, 60, 2), .86, .08)
    c = mix(c, INK * 1.8, np.clip(chip * .5 + spot * .3, 0, 1))
    c = mix(gapcol(seed), c, step(e, gap, 5)); line = np.exp(-((e - gap) / 3.2) ** 2)
    c = mix(c, INK, line * .8)
    return pack(c, .15 + .6 * step(e, gap + 7, 22) + .5 * (tone[ids] - .5) + body * .8 - chip * .12)


def masonry(): return stones(31, 60, 2.0, 3, lambda s: np.broadcast_to(col(.33, .28, .28), (N, N, 3)), True, .26, .6, .09)
def cobble():
    g = lambda s: mix(col(.27, .26, .17), col(.50, .46, .29), noise(s + 9, 40, 2))
    return stones(41, 36, 1.7, 8, g, True, .62, .22, .10)


def rock():
    a = noise(51, 5, 5); f = warp(np.abs(noise(52, 4, 4) - .5) * 2, 53, 6, 40)
    crack = 1 - step(f, .045, .05); st = hatch(54, 1200, .9, .25, 110, 5, .3); lt = hatch(55, 500, .9, .3, 90, 7, .3)
    c = mix(col(.38, .37, .42), col(.64, .6, .56), step(a, .5, .5)); c = mix(c, col(.92, .86, .8), lt * .45 * a)
    c = mix(c, INK, np.clip(crack * .8 + st * .42, 0, 1)); return pack(c, .3 + .5 * a - .3 * crack)


def plaster():
    b = daub(61, .47, .56, 4); st = hatch(62, 170, .3, 1.5, 60, 3, .6); f = np.abs(warp(noise(63, 3, 4), 64, 7, 30) - .5)
    crack = (1 - step(f, .006, .008)) * step(noise(65, 4, 2), .72, .1); stain = step(noise(66, 3, 4, stretch=(2, .6)), .7, .4)
    c = mix(np.stack([b, b, b], 2), col(.5, .42, .34), stain * .3); c = mix(c, INK * 2, np.clip(crack * .8 + st * .3, 0, 1))
    return pack(c, b - .15 * crack)


def shingles():
    c = np.zeros((N, N, 3)); h = np.zeros((N, N)); r = rng(71); rows = 10; rh = N / rows; y, x = np.mgrid[0:N, 0:N].astype(float)
    x = x + (noise(75, 14, 2) - .5) * 14; y = y + (noise(76, 14, 2) - .5) * 16
    row = np.floor(y / rh).astype(int) % rows; fy = y / rh % 1; ink = np.zeros((N, N)); g = noise(72, 20, 3, stretch=(1.5, .3))
    for j in range(rows):
        k = 9; edges = np.sort((np.arange(k) + r.uniform(-.24, .24, k) + .5 * (j % 2)) * N / k % N); m = row == j
        i = np.searchsorted(edges, x[m] % N); d = np.min([np.abs((x[m] % N) - edges[(i + q) % k]) for q in (-1, 0)], 0); d = np.minimum(d, N - d)
        t = r.uniform(.38, .62, k + 1); w = r.normal(0, .03, k + 1); lift = r.uniform(-.06, .04, k + 1); i = i % k
        base = t[i] + (g[m] - .5) * .2 + (fy[m] - .5) * .1
        c[m] = np.stack([base + w[i], base, base - w[i]], 1); ff = fy[m] + lift[i]
        ink[m] = np.maximum(1 - step(d, 4, 4), np.maximum(1 - step(ff, .1, .1), step(ff, .985, .02)) * .95); h[m] = .3 + .6 * ff
    st = hatch(73, 700, np.pi / 2, .08, 60, 3.6, .1); lt = step(fy, .87, .07) * step(noise(74, 18, 2), .4, .3)
    c = mix(c, col(.9, .84, .8), lt * .45); c = mix(c, INK, np.clip(ink * .9 + st * .4, 0, 1)); return pack(c, h - ink * .35)


def ground(seed, dark, light, tip, count, length, width):
    a = noise(seed, 6, 4); up = -np.pi / 2
    d = hatch(seed + 1, count, up, .5, length, width, .5); m = hatch(seed + 2, count, up, .55, length, width, .5); l = hatch(seed + 3, count, up, .6, length * .8, width * .8, .5)
    c = mix(col(*dark), col(*light), step(a, .5, .8) * .5); c = mix(c, col(*dark) * .55, d * .8); c = mix(c, col(*light), m * .85); c = mix(c, col(*tip), l * .7 * step(a, .4, .6))
    return pack(c, .25 + .3 * m + .35 * l)


def grass(): return ground(81, (.36, .33, .3), (.55, .53, .46), (.78, .72, .6), 5200, 42, 6)
def crop(): return ground(111, (.4, .34, .28), (.6, .54, .42), (.9, .78, .56), 3600, 80, 6)
def moss(): return ground(171, (.36, .38, .32), (.54, .56, .44), (.74, .74, .54), 9000, 15, 8)


def dirt():
    a = daub(91, .4, .58, 6); ids, e, v = cells(92, 420, 1.0); r = rng(93); on = r.random(ids.max() + 1) < .16; rad = r.uniform(8, 20, ids.max() + 1)
    d = np.hypot(v[..., 0], v[..., 1] * 1.3) + (noise(94, 40, 2) - .5) * 8; p = on[ids] * (1 - step(d, rad[ids], 4)); ring = on[ids] * np.exp(-((d - rad[ids]) / 2.4) ** 2)
    st = hatch(95, 800, .1, .3, 46, 3.6, .4); c = np.stack([a * 1.03, a, a * .96], 2)
    c = mix(c, col(.7, .66, .62), p * .8); c = mix(c, INK * 1.6, np.clip(ring * .7 + st * .35, 0, 1)); return pack(c, a * .7 + p * .35)


def leaf_poly(kind):
    """Closed outline of one leaf, unit length along +y from the stem."""
    if kind == "maple":
        half = [(0, 0), (.06, .12), (.34, .06), (.26, .2), (.52, .3), (.36, .4), (.46, .6), (.22, .54), (.2, .72), (.1, .7), (0, 1)]
    else:
        t = np.linspace(0, 1, 9); half = list(zip(.3 * np.sin(np.pi * t ** .8) ** .8, t))
    return np.array(half + [(-x, y) for x, y in half[-2:0:-1]])


def litter():
    ss = 2; r = rng(101); base = daub(102, .3, .42, 6); im = Image.fromarray((np.stack([base, base * .86, base * .8], 2) * 255).astype(np.uint8)).resize((N * ss, N * ss)); d = ImageDraw.Draw(im)
    pal = [(.82, .36, .22), (.92, .52, .24), (.95, .7, .32), (.66, .28, .2), (.6, .44, .3), (.86, .44, .2)]
    for i in range(620):
        x, y = r.random(2) * N; a = r.random() * 6.28; s = r.uniform(34, 66); sh = .55 + .5 * i / 620; c = np.array(pal[r.integers(6)]) * sh
        p = leaf_poly("maple" if r.random() < .6 else "oval") * [s, s] - [0, s / 2]; rot = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]]); p = p @ rot.T
        for ox in (-N, 0, N):
            for oy in (-N, 0, N):
                q = [((px + x + ox) * ss, (py + y + oy) * ss) for px, py in p]; xs = [z[0] for z in q]; ys = [z[1] for z in q]
                if max(xs) < 0 or min(xs) > N * ss or max(ys) < 0 or min(ys) > N * ss: continue
                d.polygon(q, fill=tuple(int(255 * v) for v in np.clip(c, 0, 1)), outline=(36, 22, 22), width=3); d.line([q[0], q[len(q) // 2]], fill=tuple(int(140 * v) for v in np.clip(c, 0, 1)), width=3)
    c = np.asarray(im.resize((N, N), Image.BOX), float) / 255; return pack(c, blur(c.mean(2), 1.5))


def cloth():
    y, x = np.mgrid[0:N, 0:N]; w = (np.sin(x / N * 2 * np.pi * 110) * .5 + .5) * ((y // 9 + x // 9) % 2) + (np.sin(y / N * 2 * np.pi * 110) * .5 + .5) * ((y // 9 + x // 9 + 1) % 2)
    b = daub(121, .42, .56, 5); st = hatch(122, 520, .8, .12, 70, 3.4, .2); c = b + (w - .5) * .12; return pack(mix(np.stack([c] * 3, 2), INK * 1.5, st * .4), b + w * .15)


def leather():
    ids, e, v = cells(131, 900, 1.0); b = daub(132, .4, .58, 6); st = hatch(133, 360, .5, .5, 70, 4, .5); lt = hatch(134, 260, .5, .5, 60, 5, .5); cr = 1 - step(e, 1.5, 3)
    c = mix(np.stack([b * 1.03, b, b * .97], 2), col(.86, .7, .56), lt * .35); return pack(mix(c, INK, np.clip(cr * .22 + st * .5, 0, 1)), b - cr * .12)


def straw():
    a = hatch(141, 2600, np.pi / 2, .16, 260, 8, .16); b = hatch(142, 2600, np.pi / 2, .2, 220, 7, .16); d = hatch(143, 1500, np.pi / 2, .2, 220, 6, .16); g = noise(144, 5, 3)
    c = mix(col(.3, .25, .22), col(.5, .43, .34), a); c = mix(c, col(.72, .62, .46), b * .8); c = mix(c, col(.92, .8, .58), d * .55 * g); c = mix(c, INK, hatch(145, 900, np.pi / 2, .2, 200, 4, .16) * .75)
    return pack(c, .2 + .3 * a + .3 * b)


def metal():
    b = daub(151, .36, .62, 5); pit = step(noise(152, 40, 3), .8, .1); sc = hatch(153, 260, .4, .7, 120, 2.6, .15); lt = hatch(154, 200, .4, .5, 90, 5, .2)
    c = mix(np.stack([b * 1.02, b, b * .97], 2), col(1, .93, .78), np.clip(lt * .5 + sc * .3, 0, 1)); return pack(mix(c, INK, pit * .5), b - pit * .2)


def fruit():
    st = hatch(161, 1100, np.pi / 2, .06, 210, 4.4, .08); b = daub(162, .44, .54, 3); sp = step(noise(163, 70, 1), .93, .05)
    c = mix(np.stack([b] * 3, 2), col(.9, .66, .36), st * .3); return pack(mix(c, col(1, .86, .6), sp * .5), b)


def snow():
    b = daub(181, .47, .56, 4); st = hatch(182, 260, .15, .3, 80, 4, .3); return pack(mix(np.stack([b * .97, b, b * 1.03], 2), col(.36, .4, .56), st * .3), b)


def skin():
    b = daub(191, .47, .53, 4); st = hatch(192, 120, .8, .3, 40, 2.4, .2); return pack(mix(np.stack([b * 1.02, b, b * .98], 2), col(.46, .26, .24), st * .35), .5 + (b - .5) * .3)


LAYERS = [canvas, bark, planks, masonry, rock, plaster, shingles, cobble, grass, dirt, litter, crop, cloth, leather, straw, metal, fruit, moss, snow, skin]


def neutral(t):
    """Scale so the average, in linear light, is the 0.5 grey that leaves a material's colour unchanged."""
    k = (.5 ** 2.2 / (np.clip(t[..., :3], 0, 1) @ [.2126, .7152, .0722]).__pow__(2.2).mean()) ** (1 / 2.2); t = t.copy(); t[..., :3] *= k; return t


def build(i, out):
    np.seterr(all="ignore"); f = LAYERS[i]; save(os.path.join(out, f"d{i:02}_{f.__name__}.png"), neutral(f())); return f.__name__


if __name__ == "__main__":
    out = sys.argv[1]; os.makedirs(out, exist_ok=True); want = sys.argv[2:]
    todo = [i for i, f in enumerate(LAYERS) if not want or f.__name__ in want]
    with ProcessPoolExecutor(4) as ex: print(*ex.map(build, todo, [out] * len(todo)))
