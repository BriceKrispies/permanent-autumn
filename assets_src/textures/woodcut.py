"""Drawing kit for the interface: wobbling hand-cut shapes in cream on ink. Coordinates run 0..100 with y down."""
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

INK, CREAM, RED, TEAL, GOLD, ORANGE, GREEN, BROWN, BLUE, GREY = (24, 26, 44), (243, 227, 195), (190, 62, 52), (84, 192, 172), (222, 164, 62), (222, 118, 44), (112, 146, 74), (128, 82, 54), (92, 128, 178), (142, 138, 146)
DARKRED, PALE, CLEAR = (126, 34, 36), (255, 244, 220), (0, 0, 0, 0)


def shade(c, k): return tuple(int(max(0, min(255, q * k))) for q in c)


class Cut:
    def __init__(self, w=128, h=None, seed=0, ss=4):
        h = h or w; self.w, self.h, self.ss = w, h, ss; self.k = w * ss / 100; self.im = Image.new("RGBA", (w * ss, h * ss), (*INK, 0)); self.d = ImageDraw.Draw(self.im); self.r = np.random.default_rng(seed)

    def _p(self, pts): return [(float(x) * self.k, float(y) * self.k) for x, y in pts]

    def wob(self, pts, amp, step=2.2):
        """Resample a polyline and push it about like a knife in wood."""
        pts = np.asarray(pts, float); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]); n = max(2, int(L[-1] / step)); t = np.linspace(0, L[-1], n); q = np.stack([np.interp(t, L, pts[:, i]) for i in (0, 1)], 1)
        return q + self.r.normal(0, amp, q.shape) if amp else q

    @staticmethod
    def smooth(pts, closed=True, n=9):
        """Catmull-Rom through the points."""
        p = np.asarray(pts, float); m = len(p); out = []; seg = m if closed else m - 1
        for i in range(seg):
            a, b, c, d = (p[(i + j) % m] if closed else p[min(max(i + j, 0), m - 1)] for j in (-1, 0, 1, 2))
            for t in np.linspace(0, 1, n, endpoint=False): out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
        if not closed: out.append(p[-1])
        return np.array(out)

    def shape(self, pts, fill=CREAM, line=None, width=1.6, curve=True, wob=.22):
        q = self.smooth(pts) if curve else np.asarray(pts, float); q = self.wob(np.vstack([q, q[:1]]), wob); self.d.polygon(self._p(q), fill=fill)
        if line: self.stroke(q, width, line, curve=False, wob=0, taper=False)
        return self

    def stroke(self, pts, width=2.0, fill=CREAM, curve=True, wob=.16, taper=True):
        """A cut line: full in the middle, sharp at both ends when tapered."""
        q = self.wob(self.smooth(pts, False) if curve and len(pts) > 2 else pts, wob, 1.0); n = len(q); t = np.linspace(0, 1, n); w = width * (np.clip(np.sin(t * math.pi) * 1.7, .18, 1) if taper else np.ones(n)) * (1 + self.r.normal(0, .06, n))
        for (x, y), a in zip(q, w): self.d.ellipse([(x - a / 2) * self.k, (y - a / 2) * self.k, (x + a / 2) * self.k, (y + a / 2) * self.k], fill=fill)
        return self

    def dot(self, x, y, r, fill=CREAM, wob=.12, sq=1.0): return self.shape([(x + math.cos(a) * r, y + math.sin(a) * r * sq) for a in np.linspace(0, 6.283, 12, endpoint=False)], fill, wob=wob)

    def hatch(self, a, b, n, length, angle, width=1.2, fill=INK):
        """Parallel cuts spaced from a to b."""
        for t in np.linspace(0, 1, n): x, y = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t; L = length * self.r.uniform(.7, 1.1); c, s = math.cos(math.radians(angle)) * L / 2, math.sin(math.radians(angle)) * L / 2; self.stroke([(x - c, y - s), (x + c, y + s)], width, fill, curve=False)
        return self

    def leaf(self, x, y, ang, L, w=.42, fill=CREAM, vein=INK, line=None):
        """Pointed leaf with its base at (x, y)."""
        a = math.radians(ang); u, n = np.array([math.cos(a), math.sin(a)]), np.array([-math.sin(a), math.cos(a)]); o = np.array([x, y]); f = lambda t, s: o + u * L * t + n * L * w * s
        pts = np.vstack([self.smooth([f(0, 0), f(.22, .36), f(.52, .5), f(.82, .24), f(1, 0)], False), self.smooth([f(1, 0), f(.82, -.24), f(.52, -.5), f(.22, -.36), f(0, 0)], False)]); self.shape(pts, fill, line, 1.4, False, .12)
        if vein: self.stroke([f(.02, 0), f(.5, .02), f(.9, 0)], max(.9, L * .035), vein); [self.stroke([f(t, 0), f(t + .13, s * .28)], max(.7, L * .025), vein) for t in (.3, .5, .68) for s in (-1, 1)]
        return self

    def petals(self, x, y, R, n=5, fill=CREAM, w=.55, turn=-90, heart=GOLD, vein=INK):
        for i in range(n):
            a = math.radians(turn + i * 360 / n); u, q = np.array([math.cos(a), math.sin(a)]), np.array([-math.sin(a), math.cos(a)]); o = np.array([x, y]); f = lambda t, s: o + u * R * t + q * R * w * s; self.shape([f(.08, 0), f(.45, .42), f(.85, .46), f(1.0, .10), f(.93, 0), f(1.0, -.12), f(.85, -.46), f(.45, -.42)], fill, INK, 1.4)
            if vein: self.stroke([f(.25, 0), f(.72, .02)], 1.2, vein); self.stroke([f(.3, .1), f(.62, .22)], .9, vein); self.stroke([f(.3, -.1), f(.62, -.22)], .9, vein)
        if heart: self.dot(x, y, R * .19, heart); self.stroke([(x + math.cos(a) * R * .2, y + math.sin(a) * R * .2) for a in np.linspace(0, 6.283, 14)], 1.1, INK, taper=False)
        return self

    def star(self, x, y, R, r, n=4, turn=-90, fill=CREAM): return self.shape([(x + math.cos(math.radians(turn + i * 180 / n)) * (R if i % 2 == 0 else r), y + math.sin(math.radians(turn + i * 180 / n)) * (R if i % 2 == 0 else r)) for i in range(2 * n)], fill, curve=False, wob=.1)

    def outline(self, width=3.0, color=INK):
        """Surround everything drawn so far with a border."""
        a = np.asarray(self.im)[..., 3]; g = Image.fromarray(a).filter(ImageFilter.GaussianBlur(width * self.k * .5)); m = np.clip((np.asarray(g, float) - 26) * 8, 0, 255).astype(np.uint8); base = Image.new("RGBA", self.im.size, (*color, 0)); base.putalpha(Image.fromarray(m)); base.alpha_composite(self.im); self.im = base; self.d = ImageDraw.Draw(self.im); return self

    def grain(self, amount=.10):
        """Uneven printing: fine flecks missing from pale areas."""
        a = np.asarray(self.im).astype(float); n = self.r.random((self.h * 2, self.w * 2)); n = np.asarray(Image.fromarray((n * 255).astype(np.uint8)).resize(self.im.size, Image.BICUBIC), float) / 255; k = 1 - amount * np.clip((n - .55) * 2.4, 0, 1); a[..., :3] = a[..., :3] * k[..., None] + np.array(INK) * (1 - k[..., None]) * .6; self.im = Image.fromarray(a.clip(0, 255).astype(np.uint8), "RGBA"); self.d = ImageDraw.Draw(self.im); return self

    def done(self):
        a = np.asarray(self.im).astype(np.float32) / 255; a[..., :3] *= a[..., 3:]; p = [np.asarray(Image.fromarray(a[..., i]).resize((self.w, self.h), Image.BOX)) for i in range(4)]; al = np.maximum(p[3], 1e-4); return Image.fromarray((np.stack([p[0] / al, p[1] / al, p[2] / al, p[3]], 2) * 255 + .5).clip(0, 255).astype(np.uint8), "RGBA")
