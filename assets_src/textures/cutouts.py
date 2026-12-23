"""Alpha-tested card textures: leaf clusters, grasses, crops, ivy, fringe. Same modulation convention as details.

Leaves are painted back to front from near-black to light, so a card already holds the dark-core, lit-rim structure
of a painted leaf mass; the vertex tint supplies the hue.
"""
import os, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import *
from details import leaf_poly

S = N * 2
DARK, MID, LIGHT, INKC = col(.16, .10, .13), col(.46, .42, .42), col(.92, .92, .74), (24, 14, 16)


class Card:
    def __init__(self):
        self.im = Image.new("RGBA", (S, S), (0, 0, 0, 0)); self.d = ImageDraw.Draw(self.im)

    def poly(self, p, c, ink=0):
        q = [(float(x) * S, float(y) * S) for x, y in p]; self.d.polygon(q, fill=tuple(int(255 * v) for v in np.clip(c, 0, 1)) + (255,))
        if ink: self.d.line(q + [q[0]], fill=INKC + (255,), width=ink)

    def line(self, p, w, c):
        self.d.line([(float(x) * S, float(y) * S) for x, y in p], fill=tuple(int(255 * v) for v in np.clip(c, 0, 1)) + (255,), width=max(1, int(w * S)), joint="curve")

    def done(self):
        a = np.asarray(self.im.resize((N, N), Image.BOX), float) / 255; al = a[..., 3:]
        rgb = np.where(al > 0, a[..., :3] / np.maximum(al, 1e-3), 0)
        idx = distance_transform_edt(al[..., 0] < .5, return_distances=False, return_indices=True)
        return np.dstack([rgb[idx[0], idx[1]], al[..., 0]])


def tone(t):
    t = np.clip(t, 0, 1); return mix(DARK, MID, t / .5) if t < .5 else mix(MID, LIGHT, (t - .5) / .5)


def leaf(card, r, kind, x, y, s, a, t, vein=True):
    """One leaf: shadow half, lit half, outline and midrib."""
    p = leaf_poly(kind) * [s * r.uniform(.8, 1.1), s] - [0, s * .45]; m = len(p) // 2 + (1 if kind == "maple" else 0)
    R = np.array([[np.cos(a), -np.sin(a)], [np.sin(a), np.cos(a)]]); q = p @ R.T + [x, y]
    h = r.normal(0, .05); c = tone(t) * [1 + h, 1 - h * .5, 1 - h]
    card.poly(q, c, 0); tip = int(np.argmax(p[:, 1])); half = np.concatenate([q[:tip + 1], q[:1]]); card.poly(half, c * (.76 if np.cos(a) > 0 else 1.2))
    card.d.line([tuple(v * S) for v in q] + [tuple(q[0] * S)], fill=INKC + (255,), width=3)
    if vein and t > .4: card.line([q[0], q[tip]], .0016, c * .55)


def cluster(kind, seed, count, size, radius=.4):
    """A rounded clump: dense dark centre, separate leaves at the rim, light from the upper left."""
    r = rng(seed); c = Card()
    for a in np.linspace(0, 6.28, 7)[:-1] + r.uniform(-.3, .3, 6):
        c.line([(.5, .5), (.5 + np.cos(a) * .2, .5 + np.sin(a) * .2 + .02), (.5 + np.cos(a) * .4, .5 + np.sin(a) * .4)], .007, (.2, .14, .13))
    lobes = [(.5 + np.cos(a) * d, .5 + np.sin(a) * d, w) for a, d, w in zip(r.uniform(0, 6.28, 9), r.uniform(.1, .27, 9), r.uniform(.13, .22, 9))] + [(.5, .5, .24)]
    for i in range(count):
        f = i / count; lx, ly, lw = lobes[r.integers(len(lobes))]; a = r.uniform(0, 6.28); d = lw * np.sqrt(r.random()) * (1.12 - .25 * f)
        x, y = lx + np.cos(a) * d, ly + np.sin(a) * d
        lit = .5 - ((x - lx) * .55 + (y - ly) * .85) / lw * .42 - (y - .5) * .5
        t = np.clip(.12 + f * .52 + (lit - .5) * (.3 + .6 * f) + r.normal(0, .07), .03, 1)
        s = size * r.uniform(.7, 1.15); x, y = np.clip([x, y], s * .62, 1 - s * .62)
        leaf(c, r, kind, x, y, s, np.arctan2(y - .5, x - .5) - np.pi / 2 + r.normal(0, .8), t)
    return c.done()


def maple(): return cluster("maple", 1, 330, .125)
def oval(): return cluster("oval", 2, 420, .118)
def aspen(): return cluster("oval", 3, 640, .078)


def blade(c, r, x, h, lean, w, colr, y0=1.0, seg=9):
    t = np.linspace(0, 1, seg); px = x + lean * t ** 1.9; py = y0 - h * t * (1 - .12 * abs(lean) * t); ww = w * (1 - t ** 1.6) / 2 + .0006
    c.poly(np.concatenate([np.stack([px - ww, py], 1), np.stack([px + ww, py], 1)[::-1]]), colr, 3); c.poly(np.concatenate([np.stack([px - ww * .7, py], 1), np.stack([px - ww * .05, py], 1)[::-1]]), np.array(colr) * 1.3)
    return px, py


def tuft():
    r = rng(5); c = Card()
    for i in range(125):
        f = i / 125; x = .5 + r.normal(0, .125); h = r.uniform(.35, .95) * (1 - .3 * f) * (1 - abs(x - .5) * .9)
        blade(c, r, x, h, np.clip((x - .5) * 1.1 + r.normal(0, .09), .03 - x, .97 - x), .02, tone(.2 + .55 * f + r.normal(0, .08)))
    return c.done()


def wheat():
    r = rng(6); c = Card()
    for i in range(30):
        f = i / 30; x = .5 + r.uniform(-.3, .3); h = r.uniform(.62, .9) * (1 - .1 * f); lean = np.clip(r.normal(.03, .1), .13 - x, .87 - x); k = tone(.35 + .42 * f)
        px, py = blade(c, r, x, h, lean, .011, k)
        if r.random() < .6: blade(c, r, x, h * .55, np.clip(r.normal(0, .16), .02 - x, .98 - x), .016, k * .85)
        d = np.array([px[-1] - px[-2], py[-1] - py[-2]]); d /= np.linalg.norm(d); nn = np.array([-d[1], d[0]]); base = np.array([px[-1], py[-1]])
        for j in range(9):
            for sgn in (-1, 1):
                o = base + d * (j * .0135 - .03) + nn * sgn * .008; tip = o + d * .034 + nn * sgn * .013; mid = (o + tip) / 2 + nn * sgn * .007
                c.line([tip, tip + d * .055 + nn * sgn * .02], .0016, k * 1.15); c.poly([o, mid, tip, (o + tip) / 2 - nn * sgn * .006], k * (1.28 if sgn < 0 else .92), 3)
    return c.done()


def reeds():
    r = rng(7); c = Card()
    for i in range(46):
        f = i / 46; x = .5 + r.uniform(-.3, .3); h = r.uniform(.5, .97); k = tone(.25 + .45 * f); blade(c, r, x, h, np.clip(r.normal(0, .14), .02 - x, .98 - x), .02, k)
        if r.random() < .2: c.line([(x, 1), (x, 1 - h * .8)], .006, k); c.line([(x, 1 - h * .8), (x, 1 - h * .8 - .13)], .02, (.28, .17, .13))
    return c.done()


def ivy():
    r = rng(8); c = Card()
    for i in range(210):
        f = i / 210; x = r.uniform(.07, .93); y = .06 + .84 * r.random() ** 1.5 * (.55 + .45 * np.sin(x * 9 + 1) ** 2); leaf(c, r, "maple", x, y, r.uniform(.07, .115), r.normal(0, .5), .2 + .55 * f - (y - .4) * .25 + r.normal(0, .07))
    return c.done()


def flowers():
    r = rng(9); c = Card()
    for i in range(46): blade(c, r, .5 + r.normal(0, .16), r.uniform(.2, .55), r.normal(0, .08), .017, np.array([.3, .36, .2]) * r.uniform(.8, 1.3))
    for i in range(17):
        x, h = r.uniform(.13, .87), r.uniform(.4, .88); y = 1 - h; c.line([(.5 + (x - .5) * .5, 1), (x, 1 - h * .5), (x, y)], .006, (.24, .32, .18)); k = r.uniform(.036, .055); n = 6
        for q in range(n):
            a = q / n * 6.28 + r.random(); u = np.array([np.cos(a), np.sin(a) * .8]); v = np.array([-u[1], u[0]]); o = np.array([x, y]); c.poly([o, o + u * k * .6 + v * k * .42, o + u * k * 1.15, o + u * k * .6 - v * k * .42], np.array([.98, .95, .9]) * r.uniform(.8, 1), 3)
        c.d.ellipse([(x - .012) * S, (y - .012) * S, (x + .012) * S, (y + .012) * S], fill=(222, 150, 40, 255), outline=INKC + (255,), width=3)
    return c.done()


def pine():
    r = rng(10); c = Card()
    for i in range(1700):
        f = i / 1700; u = r.random(); row = np.floor(u * 9) / 9; w = .06 + .38 * (row + .11); x0 = .5 + r.uniform(-1, 1) * w; y = .05 + row * .88 + .09 * r.random() + abs(x0 - .5) * .16
        t = .18 + .4 * f - (x0 - .5) * .5 + r.normal(0, .08); a = np.pi / 2 + (x0 - .5) * -1.6 + r.normal(0, .35); L = r.uniform(.03, .06); d = np.array([np.cos(a), np.sin(a)]) * L; n = np.array([-d[1], d[0]]) * .17; o = np.array([x0, min(y, .93)])
        c.poly([o - n, o + d, o + n], tone(t))
    return c.done()


def fern():
    r = rng(12); c = Card()
    for i in range(11):
        x1 = .5 + (i - 5) * .085 + r.normal(0, .02); L = r.uniform(.6, .92); t = np.linspace(0, 1, 18); px = .5 + (x1 - .5) * t ** 1.4; py = 1 - L * np.sin(t * 1.75) / np.sin(1.75) * (1 - abs(x1 - .5) * .7); k = tone(.3 + .4 * r.random()); c.line(list(zip(px, py)), .005, k * .6)
        for j in range(3, 18):
            s = .1 * (1 - (t[j] - .25) ** 2) * (1.05 - t[j])
            for g in (-1, 1): o = np.array([px[j], py[j]]); e = np.clip(o + [g * s, -s * .35], .01, .99); c.poly([o + [0, -.011], e, o + [0, .013]], k * (1.15 if g < 0 else .85), 2)
    return c.done()


def fringe():
    r = rng(13); c = Card()
    for i in range(420):
        f = i / 420; x = r.uniform(.01, .99); L = r.uniform(.45, .97) * (1 - .25 * f); lean = np.clip(r.normal(0, .07), .01 - x, .99 - x); t = np.linspace(0, 1, 6); px = x + lean * t; py = L * t; w = .007 * (1 - t * .7)
        c.poly(np.concatenate([np.stack([px - w, py], 1), np.stack([px + w, py], 1)[::-1]]), tone(.2 + .6 * f + r.normal(0, .08)), 2)
    return c.done()


def rag():
    r = rng(14); c = Card(); k = 15; pts = [(0, 0)]
    for i in range(k): pts += [(i / k + .008, r.uniform(.45, .62)), ((i + .3) / k, r.uniform(.72, .97)), ((i + .62) / k, r.uniform(.6, .9)), ((i + .95) / k, r.uniform(.42, .6))]
    c.poly(pts + [(1, 0)], (.5, .5, .5), 8)
    for i in range(240): x, y = r.random(2) * [1, .8]; c.im.getpixel((min(int(x * S), S - 1), int(y * S)))[3] and c.line([(x, y), (x + r.normal(0, .006), min(y + r.uniform(.03, .12), .9))], .0028, (.24, .2, .22) if r.random() < .7 else (.7, .66, .62))
    a = c.done(); y = np.linspace(0, 1, N)[:, None]; a[..., 3] *= (a[..., 3] > .4); return a


def single():
    r = rng(15); c = Card(); leaf(c, r, "maple", .25, .5, .44, 3.14, .62); leaf(c, r, "oval", .75, .5, .44, 3.14, .62); return c.done()


LAYERS = [maple, oval, aspen, tuft, wheat, reeds, ivy, flowers, pine, fern, fringe, rag, single]


def build(i, out):
    np.seterr(all="ignore"); f = LAYERS[i]; save(os.path.join(out, f"c{i:02}_{f.__name__}.png"), f()); return f.__name__


if __name__ == "__main__":
    out = sys.argv[1]; os.makedirs(out, exist_ok=True); want = sys.argv[2:]
    todo = [i for i, f in enumerate(LAYERS) if not want or f.__name__ in want]
    with ProcessPoolExecutor(4) as ex: print(*ex.map(build, todo, [out] * len(todo)))
