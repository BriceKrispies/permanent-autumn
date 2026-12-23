"""Painting primitives for tileable, hand-inked looking textures.

Detail textures are a modulation: 0.5 grey leaves the material's base colour unchanged. Alpha is height, which the
renderer turns into a normal and an ink weight.
"""
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree

N = 1024


def rng(seed):
    return np.random.default_rng(seed)


def noise(seed, freq, octaves=4, n=N, stretch=(1, 1)):
    """Tileable fractal noise in [0,1]. `stretch` multiplies the frequency in x and y."""
    r = rng(seed)
    out = np.zeros((n, n)); amp = 1.0; tot = 0.0
    for o in range(octaves):
        fx = max(1, int(round(freq * stretch[0] * 2 ** o))); fy = max(1, int(round(freq * stretch[1] * 2 ** o)))
        if max(fx, fy) > n // 2: break
        g = r.random((fy, fx))
        ys = (np.arange(n) / n * fy)[:, None].repeat(n, 1); xs = (np.arange(n) / n * fx)[None, :].repeat(n, 0)
        out += amp * map_coordinates(g, [ys, xs], order=3, mode="grid-wrap"); tot += amp; amp *= 0.5
    out /= tot
    lo, hi = np.percentile(out, [1, 99])
    return np.clip((out - lo) / (hi - lo + 1e-9), 0, 1)


def blur(a, s):
    return gaussian_filter(a, s, mode="wrap")


def warp(a, seed, freq, amount):
    n = a.shape[0]
    dx = (noise(seed, freq, 3, n) - .5) * 2 * amount; dy = (noise(seed + 1, freq, 3, n) - .5) * 2 * amount
    y, x = np.mgrid[0:n, 0:n]
    if a.ndim == 2: return map_coordinates(a, [y + dy, x + dx], order=1, mode="grid-wrap")
    return np.stack([map_coordinates(a[..., c], [y + dy, x + dx], order=1, mode="grid-wrap") for c in range(a.shape[2])], 2)


def step(a, e, w):
    t = np.clip((a - e) / w + .5, 0, 1)
    return t * t * (3 - 2 * t)


class Strokes:
    """Tapered brush or pen strokes on a tileable mask, drawn supersampled."""

    def __init__(self, n=N, ss=2):
        self.n, self.ss = n, ss
        self.im = Image.new("L", (n * ss, n * ss), 0); self.d = ImageDraw.Draw(self.im)

    def stroke(self, pts, width, value=255):
        s, m = self.ss, self.n
        p = np.asarray(pts, float)
        if len(p) < 2: return
        t = np.gradient(p, axis=0); t /= np.linalg.norm(t, axis=1, keepdims=True) + 1e-9
        nrm = np.stack([-t[:, 1], t[:, 0]], 1)
        w = np.asarray(width(np.linspace(0, 1, len(p)))) if callable(width) else width * np.sin(np.linspace(.06, .97, len(p)) * np.pi) ** .7
        poly = np.concatenate([p + nrm * w[:, None] / 2, (p - nrm * w[:, None] / 2)[::-1]])
        lo, hi = poly.min(0), poly.max(0)
        for ox in (-m, 0, m):
            for oy in (-m, 0, m):
                if hi[0] + ox < 0 or lo[0] + ox > m or hi[1] + oy < 0 or lo[1] + oy > m: continue
                self.d.polygon([((x + ox) * s, (y + oy) * s) for x, y in poly], fill=int(value))

    def array(self):
        return np.asarray(self.im.resize((self.n, self.n), Image.BOX), float) / 255


def curve(r, x, y, ang, length, wob=.25, k=9):
    pts = [(x, y)]
    for _ in range(k):
        ang += r.normal(0, wob) / k * 3
        x += np.cos(ang) * length / k; y += np.sin(ang) * length / k
        pts.append((x, y))
    return pts


def hatch(seed, count, ang, spread, length, width, wob=.2, mask=None, n=N):
    """A field of roughly parallel tapered strokes; `mask` (0..1) gives local density."""
    r = rng(seed); s = Strokes(n)
    for _ in range(count):
        x, y = r.random(2) * n
        if mask is not None and r.random() > mask[int(y) % n, int(x) % n]: continue
        a = ang(x, y) if callable(ang) else ang
        s.stroke(curve(r, x, y, a + r.normal(0, spread), length * r.uniform(.5, 1.5), wob), width * r.uniform(.5, 1.4))
    return s.array()


def cells(seed, count, jitter=.8, aspect=1.0, n=N, brick=False):
    """Tileable Voronoi: returns cell index, distance to the border in pixels, and vector from the cell centre."""
    r = rng(seed)
    ny = max(2, int(round(np.sqrt(count * aspect)))); nx = max(2, int(round(count / ny)))
    p = []
    for j in range(ny):
        for i in range(nx):
            off = .5 * (j % 2) if brick else 0
            p.append(((i + .5 + off + r.uniform(-.5, .5) * jitter) / nx % 1, (j + .5 + r.uniform(-.5, .5) * jitter) / ny))
    p = np.array(p) * n
    tiles = np.concatenate([p + [ox * n, oy * n] for ox in (-1, 0, 1) for oy in (-1, 0, 1)])
    ids = np.tile(np.arange(len(p)), 9)
    y, x = np.mgrid[0:n, 0:n]
    q = np.stack([x, y], -1).reshape(-1, 2) + .5
    sc = np.array([1.0, aspect])
    d, k = cKDTree(tiles * sc).query(q * sc, k=3)
    a, b = tiles[k[:, 0]] * sc, tiles[k[:, 1]] * sc; c = tiles[k[:, 2]] * sc
    def border(u, v):
        m = (u + v) / 2; dirn = v - u; dirn /= np.linalg.norm(dirn, axis=1, keepdims=True) + 1e-9
        return np.abs(((q * sc - m) * dirn).sum(1))
    e1, e2 = border(a, b), border(a, c)
    h = 14.0  # smooth minimum rounds the corners of every stone
    edge = -np.log(np.exp(-e1 / h) + np.exp(-e2 / h)) * h
    vec = (q - tiles[k[:, 0]])
    return ids[k[:, 0]].reshape(n, n), edge.reshape(n, n), vec.reshape(n, n, 2)


def col(*v):
    return np.array(v, float)


def mix(a, b, t):
    a, b = np.asarray(a, float), np.asarray(b, float)
    t = np.asarray(t)[..., None] if np.ndim(t) == 2 else t
    return a + (b - a) * t


def pack(rgb, h):
    if rgb.ndim == 2: rgb = np.repeat(rgb[..., None], 3, 2)
    return np.clip(np.dstack([rgb, h]), 0, 1)


def save(path, rgba):
    Image.fromarray((np.clip(rgba, 0, 1) * 255 + .5).astype(np.uint8), "RGBA").save(path, compress_level=3)
