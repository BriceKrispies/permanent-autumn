"""Bodies: blended flesh, armour plates, draped cloth and fur, on top of `pb`.

A blob is (bone, a, b, ra, rb[, squash]): a round cone from a to b. `flesh` melts blobs into one skin and binds it.
"""
from pb import *


def _cone(P, a, b, ra, rb):
    a, b = np.asarray(a, float), np.asarray(b, float); d = b - a; L = d @ d
    t = np.clip(((P - a) @ d) / L, 0, 1) if L > 1e-9 else np.zeros(len(P))
    return np.linalg.norm(P - (a + t[:, None] * d), axis=1) - (ra + (rb - ra) * t)


def mirrored(blobs):
    """Blobs plus their mirror image; a bone name ending in L becomes R."""
    o = list(blobs)
    for q in blobs: f = lambda p: (-p[0], p[1], p[2]); o.append((q[0][:-1] + "R" if q[0].endswith("L") else q[0], f(q[1]), f(q[2]), *q[3:]))
    return o


class Field:
    """Smooth union of blobs, less `carve` blobs. Distances are in metres."""

    def __init__(self, blobs, k=.05, carve=(), noise=0.0, freq=9.0, seed=0):
        self.b, self.k, self.carve, self.noise, self.freq = blobs, k, carve, noise, freq; r = rng(seed); self.wave = [(unit(r.normal(size=3)) * freq * r.uniform(.6, 1.6), r.uniform(0, 6.28)) for _ in range(7)]

    def one(self, P, q):
        s = np.array(q[5] if len(q) > 5 else (1, 1, 1), float); c = (np.asarray(q[1], float) + q[2]) / 2; return _cone((P - c) / s, (q[1] - c) / s, (q[2] - c) / s, q[3], q[4]) * s.min()

    def __call__(self, P):
        P = np.asarray(P, float); d = np.zeros(len(P))
        for q in self.b: d += np.exp(-np.clip(self.one(P, q) / self.k, -60, 60))
        d = -self.k * np.log(d + 1e-30)
        for q in self.carve: d = np.maximum(d, -self.one(P, (None, *q)))
        if self.noise: d = d + self.noise * sum(np.sin(P @ w + p) for w, p in self.wave) / 2.6
        return d

    def grad(self, P, e=.004): return unit(np.stack([self(P + np.eye(3)[i] * e) - self(P - np.eye(3)[i] * e) for i in range(3)], 1))

    def snap(self, P, n=6):
        """Moves points onto the surface."""
        P = np.asarray(P, float).reshape(-1, 3)
        for _ in range(n): P = P - self.grad(P) * self(P)[:, None]
        return P

    def bounds(self):
        lo = np.min([np.minimum(np.asarray(q[1]) - max(q[3], q[4]) * np.max(q[5] if len(q) > 5 else 1), np.asarray(q[2]) - max(q[3], q[4]) * np.max(q[5] if len(q) > 5 else 1)) for q in self.b], 0); hi = np.max([np.maximum(np.asarray(q[1]) + max(q[3], q[4]) * np.max(q[5] if len(q) > 5 else 1), np.asarray(q[2]) + max(q[3], q[4]) * np.max(q[5] if len(q) > 5 else 1)) for q in self.b], 0); return lo - self.k * 2, hi + self.k * 2


def _nets(f, h):
    """Surface nets over a field: vertices and outward triangles."""
    lo, hi = f.bounds(); n = np.ceil((hi - lo) / h).astype(int) + 2; ax = [lo[i] + h * np.arange(n[i]) for i in range(3)]; G = np.stack(np.meshgrid(*ax, indexing="ij"), -1).reshape(-1, 3); D = np.concatenate([f(G[i:i + 200000]) for i in range(0, len(G), 200000)]).reshape(n); S = D < 0
    c = np.zeros(n - 1, int); acc = np.zeros((*(n - 1), 3)); cnt = np.zeros(n - 1)
    cor = [(x, y, z) for x in (0, 1) for y in (0, 1) for z in (0, 1)]; sl = lambda o: tuple(slice(o[i], n[i] - 1 + o[i]) for i in range(3))
    for a in cor:
        for i in range(3):
            if a[i]: continue
            b = tuple(a[j] + (j == i) for j in range(3)); da, db = D[sl(a)], D[sl(b)]; x = (da < 0) != (db < 0); t = np.where(x, da / np.where(x, da - db, 1), 0)
            for j in range(3): acc[..., j] += np.where(x, a[j] + (t if j == i else 0), 0)
            cnt += x
    use = cnt > 0; idx = np.full(n - 1, -1); idx[use] = np.arange(use.sum()); cell = np.argwhere(use); P = lo + h * (cell + acc[use] / cnt[use][:, None]); F = []
    for i in range(3):
        j, k = (i + 1) % 3, (i + 2) % 3; e = np.eye(3, dtype=int); a = S[tuple(slice(0, n[q] - (q == i)) for q in range(3))]; b = S[tuple(slice(int(q == i), n[q]) for q in range(3))]; w = np.argwhere(a != b); w = w[(w[:, j] > 0) & (w[:, k] > 0) & (w[:, j] < n[j] - 1) & (w[:, k] < n[k] - 1)]
        if not len(w): continue
        q = [idx[tuple((w - dj * e[j] - dk * e[k]).T)] for dj, dk in ((1, 1), (0, 1), (0, 0), (1, 0))]; ins = S[tuple(w.T)]; q = np.stack(q, 1); q[~ins] = q[~ins][:, ::-1]; F += [q[:, [0, 1, 2]], q[:, [0, 2, 3]]]
    F = np.concatenate(F); return P, F[(F >= 0).all(1)]


def flesh(m, g, f, h, mat, tint, scale=1.0, soft=.06, paint=None):
    """Skins a field. `h` is the grid step (triangles are about 2 x area / h^2), `soft` how far bones blend,
    `paint(P, N)` multiplies the tint. Returns the field for placing things on the surface."""
    P, F = _nets(f, h); P = f.snap(P, 3); N = f.grad(P); bones = sorted({q[0] for q in f.b}); W = np.stack([np.exp(-np.clip(np.min([f.one(P, q) for q in f.b if q[0] == b], 0) / soft, -30, 60)) for b in bones], 1); o = np.argsort(-W, 1)[:, :4]; w = np.take_along_axis(W, o, 1); w = np.where(w < .04 * w.sum(1, keepdims=True), 0, w); w = w / w.sum(1, keepdims=True); J = np.array([g[b] for b in bones])[o]
    if w.shape[1] < 4: k = 4 - w.shape[1]; w = np.pad(w, ((0, 0), (0, k))); J = np.pad(J, ((0, 0), (0, k)))
    c = np.tile(np.asarray(tint, float), (len(P), 1)) * (paint(P, N) if paint else 1); ax = np.abs(np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]])).argmax(1); i = F.ravel(); q = P[i]; a = np.repeat(ax, 3)
    U = np.where((a == 0)[:, None], q[:, [2, 1]], np.where((a == 1)[:, None], q[:, [0, 2]], q[:, [0, 1]])) * scale; k0 = len(m.C); m.add(q, N[i], U, np.arange(len(i)).reshape(-1, 3), mat, joints=J[i], weights=w[i]); m.C[k0][:, :3] = c[i]; return f


def fur(m, g, f, at, flow, n, L, w, tint, r, seed=0, lift=.35, mat="straw_fringe", spread=.25, soft=.06):
    """Tufts over the skin. `at` lists (centre, radius) regions, `flow(P)` gives the lie of the coat."""
    bones = sorted({q[0] for q in f.b}); at = [(np.asarray(c, float), q) for c, q in at]; A = np.array([q ** 2 for _, q in at]); pick = r.choice(len(at), n, p=A / A.sum()); P = f.snap(np.array([at[i][0] + unit(r.normal(size=3)) * at[i][1] for i in pick])); N = f.grad(P); D = np.asarray(flow(P), float); D = np.broadcast_to(D, P.shape) + r.normal(0, spread, P.shape); D = unit(D - N * (D * N).sum(1, keepdims=True)); own = np.stack([np.min([f.one(P, q) for q in f.b if q[0] == b], 0) for b in bones], 1).argmin(1)
    for i in range(n):
        e = unit(D[i] + N[i] * lift); x = unit(np.cross(e, N[i])); s = r.uniform(.7, 1.25); m.card(P[i] - N[i] * .012, x * w * s, e * L * s, mat, np.asarray(tint(P[i]) if callable(tint) else tint) * r.uniform(.82, 1.14), (.62, 1.0), normal=unit(N[i] + e * .25), uv=(0, 1, .5, 0), bend=-.12 * L, seg=2, bone=g[bones[own[i]]])


def plate(m, bone, at, rot, rad, az, el, mat, tint, t=.012, rim=.012, seg=(12, 6), flare=0.0, ridge=0.0, notch=None, rivets=0, rmat="brass", rtint=(1.1, .8, .4), dents=0.0, seed=0, power=2.0):
    """Curved armour plate: a patch of an ellipsoid with radii `rad`, azimuth range `az` (0 = +Z, 90 = +X) and elevation
    range `el` in degrees, thickness `t`, and a rolled rim. `flare` widens the lower edge, `ridge` raises a middle keel,
    `power` > 2 squares the section, `notch(u)` pulls the lower edge up (0..1 across)."""
    rot = np.asarray(rot, float); at = np.asarray(at, float); rad = np.asarray(rad, float); nu, nv = seg; R = rng(seed); ph = R.random(6) * 6.28; wrap = abs(az[1] - az[0]) >= 359
    def pt(u, k, out=0.0):
        a = math.radians(az[0] + (az[1] - az[0]) * u); e0 = el[0] + (el[1] - el[0]) * (notch(u) if notch else 0); e = math.radians(e0 + (el[1] - e0) * k); c = math.cos(e); s = lambda q: math.copysign(abs(q) ** (2 / power), q); w = 1 + flare * (1 - k) ** 2; q = np.array([s(math.sin(a)) * c * w, math.sin(e), s(math.cos(a)) * c * w]); n = unit(q / rad); d = dents * (math.sin(a * 5 + ph[0] + e * 3) * math.sin(e * 6 + ph[1]) + .5 * math.sin(a * 11 + ph[2])) + ridge * max(0, 1 - abs(u - .5) * 7); return q * rad + n * (out + d)
    P = np.array([[pt(i / nu, j / nv, t) for i in range(nu + 1)] for j in range(nv + 1)]); Q = np.array([[pt(i / nu, j / nv) for i in range(nu + 1)] for j in range(nv + 1)]); L = np.linalg.norm(np.diff(P[nv // 2], axis=0), axis=1).sum(); H = np.linalg.norm(np.diff(P[:, nu // 2], axis=0), axis=1).sum()
    def sheet(A, sg, shade_):
        du = np.gradient(A, axis=1); dv = np.gradient(A, axis=0); n = unit(np.cross(du, dv)) * sg; out = (n * (A / rad ** 2)).sum(-1).mean() * sg; n = n if out > 0 else -n; fl = 1 if (np.cross(A[nv // 2, nu // 2 + 1] - A[nv // 2, nu // 2], A[nv // 2 + 1, nu // 2] - A[nv // 2, nu // 2]) @ n[nv // 2, nu // 2]) > 0 else -1; s = nu + 1; F = np.array([q for j in range(nv) for i in range(nu) for q in ([j * s + i, j * s + i + 1, (j + 1) * s + i], [j * s + i + 1, (j + 1) * s + i + 1, (j + 1) * s + i])]); U = np.array([[(i / nu * L, j / nv * H) for i in range(nu + 1)] for j in range(nv + 1)]); e = np.minimum(np.linspace(0, 1, nv + 1), np.linspace(1, 0, nv + 1))[:, None] * np.ones(nu + 1); c = np.asarray(tint) * (shade_ * np.clip(.80 + e * .8, 0, 1.05))[..., None]
        m.add(A.reshape(-1, 3) @ rot.T + at, n.reshape(-1, 3) @ rot.T, U.reshape(-1, 2), F if fl > 0 else F[:, ::-1], mat, c.reshape(-1, 3), bone=bone)
    sheet(P, 1, 1.0); sheet(Q, -1, .5); mid = (P + Q) / 2 @ rot.T + at
    if rim:
        for path in ([mid[0], mid[-1]] if wrap else [np.vstack([mid[0], mid[1:, -1], mid[-1, ::-1][1:], mid[::-1, 0][1:]])]):
            if np.linalg.norm(np.diff(path, axis=0), axis=1).sum() > .02: keep = np.r_[True, np.linalg.norm(np.diff(path, axis=0), axis=1) > 1e-4]; m.tube(path[keep], rim, 6, mat, np.asarray(tint) * 1.12, bone=bone, caps=False)
    for i in range(rivets): u = (i + .5) / rivets; p = pt(u, .14, t + .002) @ rot.T + at; m.ball(max(rim, .008) * .9, p, rmat, rtint, 1, bone=bone)
    return mid


def robe(m, g, rings, mat, tint, folds=9, depth=.035, seg=54, ragged=.0, open_=None, seed=0, inside=.55, hem=None, scale=1.0):
    """Cloth hung over a body. `rings` lists (bone, (x, y, z), rx, rz) from top to bottom; folds deepen downward.
    `open_` = (centre, half width) in degrees leaves a gap; neighbouring rings share weights."""
    R = rng(seed); ph = R.random(5) * 6.28; k = len(rings); rows = (k - 1) * 3 + 1; a0, a1 = (0, 2 * math.pi) if not open_ else (math.radians(open_[0] + open_[1]), math.radians(open_[0] - open_[1]) + 2 * math.pi); A = np.linspace(a0, a1, seg + 1); C = np.array([q[1] for q in rings], float); X = np.array([q[2] for q in rings], float); Z = np.array([q[3] for q in rings], float); P, J, W, T = [], [], [], []
    cr = lambda Y, t: (lambda i, u: (lambda p0, p1, p2, p3: .5 * (2 * p1 + (p2 - p0) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u + (3 * p1 - p0 - 3 * p2 + p3) * u ** 3))(Y[max(i - 1, 0)], Y[i], Y[min(i + 1, k - 1)], Y[min(i + 2, k - 1)]))(min(int(t), k - 2), t - min(int(t), k - 2))
    for j in range(rows):
        t = j / 3; c, x, z = cr(C, t), cr(X, t), cr(Z, t); s = j / (rows - 1); w = np.cos(A * folds + ph[0] + .7 * np.sin(A * 2 + ph[1]) + s * .5) * .6 + np.cos(A * (folds * 2 + 1) + ph[2]) * .25 + np.cos(A * 3 + ph[3]) * .3; d = depth * s ** .8 * w; y = np.zeros_like(A)
        if j == rows - 1 and ragged: y = ragged * (np.sin(A * 13 + ph[4]) * .5 + np.sin(A * 29 + ph[1]) * .5)
        P.append(np.stack([c[0] + np.sin(A) * (x + d), c[1] + y, c[2] + np.cos(A) * (z + d)], 1)); i = min(int(t), k - 2); u = t - i; J.append(np.tile([g[rings[i][0]], g[rings[i + 1][0]], 0, 0], (len(A), 1))); W.append(np.tile([1 - u, u, 0, 0], (len(A), 1))); T.append(np.asarray(tint) * np.clip(.80 + .26 * w, .5, 1.12)[:, None] * (1.05 - .15 * s))
    P = np.array(P); du = np.gradient(P, axis=1); dv = np.gradient(P, axis=0); n = unit(np.cross(dv, du))
    if not open_: n[:, 0] = n[:, -1] = unit(n[:, 0] + n[:, -1])
    s = seg + 1; F = np.array([q for j in range(rows - 1) for i in range(seg) for q in ([j * s + i, (j + 1) * s + i, j * s + i + 1], [j * s + i + 1, (j + 1) * s + i, (j + 1) * s + i + 1])]); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P[:, 0], axis=0), axis=1))]); U = np.array([[(A[i] * X.mean(), L[j]) for i in range(s)] for j in range(rows)]).reshape(-1, 2) * scale; J, W = np.concatenate(J), np.concatenate(W); T = np.concatenate(T); p, n = P.reshape(-1, 3), n.reshape(-1, 3)
    k0 = len(m.C); m.add(p, n, U, F, mat, joints=J, weights=W); m.C[k0][:, :3] = T; k0 = len(m.C); m.add(p - n * .008, -n, U, F[:, ::-1], mat, joints=J, weights=W, solid=False); m.C[k0][:, :3] = T * inside
    if hem is not None: m.tube(P[-1], .012, 5, mat, hem, bone=g[rings[-1][0]], caps=False)
    return P


def chain(m, a, b, sag, n, r, bone, mat="metal", tint=(.7, .66, .66)):
    a, b = np.asarray(a, float), np.asarray(b, float)
    for i in range(n): t = (i + .5) / n; p = a + (b - a) * t - v(0, sag * 4 * t * (1 - t), 0); d = unit((b - a) - v(0, sag * 4 * (1 - 2 * t), 0)); x = frame(d); x = x[:, [2, 1, 0]] * (1, 1, -1) if i % 2 else x; q = np.linspace(0, 6.283, 9); m.tube([p + x @ v(math.cos(s) * r, math.sin(s) * r * 1.5, 0) for s in q], r * .3, 4, mat, tint, bone=bone, caps=False)
