"""Painted cumulus cards: overlapping lit spheres, tone quantised into brush planes with noisy edges."""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import *

W, H = 1024, 512


def cloud(seed, lobes, spread, lift):
    r = rng(seed); y, x = np.mgrid[0:H, 0:W].astype(float)
    nx = (noise(seed + 1, 12, 4) - .5)[:H, :W] * 46; ny = (noise(seed + 2, 12, 4) - .5)[:H, :W] * 46; x += nx; y += ny
    z = np.full((H, W), -1e9); lum = np.zeros((H, W)); L = np.array([-.55, -.68, .48]); L /= np.linalg.norm(L)
    balls = []
    for _ in range(lobes):
        u = np.clip(r.normal(0, .4), -1, 1); top = (1 - u * u) ** .8 * lift; v = r.random() ** .8; balls.append((W / 2 + u * spread, H * .8 - v * top * H * .62, r.uniform(26, 82) * (1 - .45 * abs(u)) * (1.15 - .45 * v), r.uniform(-60, 60)))
    for cx, cy, R, cz in sorted(balls, key=lambda b: b[3]):
        d2 = ((x - cx) / R) ** 2 + ((y - cy) / R) ** 2; m = d2 < 1; h = np.sqrt(np.maximum(1 - d2, 0)); zz = cz + h * R; up = m & (zz > z)
        l = ((x - cx) / R * L[0] + (y - cy) / R * L[1] + h * L[2]); z[up] = zz[up]; lum[up] = (l + .55 * (1 - cy / H * 1.35))[up]
    a = z > -1e8; base = step(H * .84 + (noise(seed + 3, 9, 3)[:H, :W] - .5) * 60 - y, 0, 60); t = np.clip(lum * .62 + .22 + (noise(seed + 4, 26, 3)[:H, :W] - .5) * .14, 0, 1)
    q = np.floor(t * 6) / 6 + step(t * 6 % 1, .55, .3) / 6; t = .75 * q + .25 * t
    c = mix(col(.60, .63, .76), col(.80, .75, .80), np.clip(t * 2.4, 0, 1)); c = mix(c, col(1, .93, .84), np.clip(t * 2.2 - .75, 0, 1))
    return np.dstack([c, blur(a * 1.0, 1.2) * base])


if __name__ == "__main__":
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    for i, (n, s, l) in enumerate([(110, 330, 1.0), (90, 380, .62), (60, 260, .85), (70, 420, .34), (130, 300, 1.15), (34, 240, .3)]): save(os.path.join(out, f"cloud{i}.png"), cloud(100 + i * 17, n, s, l))
