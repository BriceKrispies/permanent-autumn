"""First-person arms and weapons for the Reaper, the Huntsman and the Scarecrow.

View space as in arms.py (arms_witch): the eye is the origin, the view runs along -Z, vertical field of view 50 degrees,
aspect 16:9. Every coordinate below is derived from screen positions with `at(sx, sy, depth)`; `check()` at the end of the
module projects hands, sleeves and weapon tips back to the screen for every pose of every clip and prints the framing
rules, so the numbers can be read without a render. `python arms_cast.py` runs it (plain python, numpy only).

Rig: root, armL/handL, armR/handR (wrists at LW and RW in bind), finger bones from Hand, plus string/arrow for the bow.
A weapon is authored in idle-world coordinates and carried by the bone of the hand that holds it. The other hand is
placed from the weapon, so both hands move with it. The sleeve bone is turned in every pose so that the sleeve runs from
the wrist toward a fixed elbow point below the view; the hand bone then only bends at the wrist by the angle `check()`
reports, and the cuff always sits inside the sleeve mouth.
"""
import math
import numpy as np

try:
    from pb import *
    from hands import Hand, FIST, OPEN, CLAW
    DRY = False
except ImportError:  # no Blender: stand-ins that count triangles and keep the arithmetic runnable
    DRY = True

    def v(*a): return np.array(a, float)
    def unit(a): a = np.asarray(a, float); return a / (np.linalg.norm(a, axis=-1, keepdims=True) + 1e-12)

    def euler(x=0, y=0, z=0):
        def R(i, d):
            c, s = math.cos(math.radians(d)), math.sin(math.radians(d)); m = np.eye(3); j, k = [(1, 2), (2, 0), (0, 1)][i]
            m[j, j] = c; m[j, k] = -s; m[k, j] = s; m[k, k] = c; return m
        return R(2, z) @ R(1, y) @ R(0, x)

    def rng(seed): return np.random.default_rng(abs(int(seed)))

    def frame(d, up=(0, 1, 0)):
        d = unit(d); up = np.array(up, float)
        if abs(d @ up) > .97: up = v(0, 0, 1)
        x = unit(np.cross(d, up)); return np.stack([x, d, np.cross(x, d)], 1)

    FIST = {"index": (74, 78, 42), "middle": (80, 80, 45), "ring": (84, 80, 45), "pinky": (86, 78, 45), "thumb": (24, 38, 30)}
    OPEN = {"index": (-10, 6, 5), "middle": (-2, 12, 8), "ring": (4, 14, 10), "pinky": (-4, 14, 10), "thumb": (-4, 4, 6)}
    CLAW = {"index": (18, 40, 26), "middle": (24, 42, 28), "ring": (28, 44, 30), "pinky": (26, 46, 30), "thumb": (12, 24, 20)}

    class Mesh:
        """Counts what the real Mesh would build."""
        def __init__(self): self.P, self.J, self.W, self.F, self.n, self.bone, self.tris, self.mats = [], [], [], [], 0, 0, 0, {}
        def _reg(self, k, tris, mat, bone):
            b = self.bone if bone is None else bone; self.P.append(np.zeros((k, 3))); self.J.append(np.tile([b, 0, 0, 0], (k, 1))); self.W.append(np.tile([1., 0, 0, 0], (k, 1)))
            self.n += k; self.tris += tris; self.mats[mat] = self.mats.get(mat, 0) + tris
        def add(self, p, n, uv, faces, mat, tint=(1, 1, 1), ao=1.0, bone=None, solid=True, joints=None, weights=None): self._reg(len(p), len(faces), mat, bone)
        def merge(self, o, R=None, T=None, s=1.0, bone=None, tint=None):
            self.P += o.P; self.J += o.J; self.W += o.W; self.n += o.n; self.tris += o.tris
            for k, t in o.mats.items(): self.mats[k] = self.mats.get(k, 0) + t
            return self
        def box(self, size, at=(0, 0, 0), rot=None, mat="wood", tint=(1, 1, 1), bevel=.03, **kw): self._reg(120, 44 if bevel else 12, mat, kw.get("bone")); return self
        def tube(self, path, radii, sides=8, mat="bark", tint=(1, 1, 1), caps=True, **kw):
            k = len(path); r = np.broadcast_to(np.asarray(radii, float), (k,)); self._reg(k * (sides + 1), (k - 1) * sides * 2, mat, kw.get("bone"))
            if caps:
                for e in (0, k - 1):
                    if r[e] >= .004: self._reg(sides + 2, sides, mat, kw.get("bone"))
            return self
        def lathe(self, prof, sides=16, mat="stone", tint=(1, 1, 1), **kw): k = len(prof); self._reg(k * (sides + 1), (k - 1) * sides * 2, mat, kw.get("bone")); return self
        def ball(self, r, at=(0, 0, 0), mat="stone", tint=(1, 1, 1), sub=2, **kw): t = 20 * 4 ** sub; self._reg(t * 3, t, mat, kw.get("bone")); return self
        def card(self, at, right, up, mat, tint=(1, 1, 1), ao=1.0, normal=None, uv=None, bend=0.0, seg=1, base=True, **kw): self._reg(2 * (seg + 1), 2 * seg, mat, kw.get("bone")); return self
        def bake_ao(self, *a, **k): return self

    class Rig:
        def __init__(self): self.names, self.parent, self.head, self.clips = [], [], [], {}
        def bone(self, name, head, parent=None): self.names.append(name); self.parent.append(self.names.index(parent) if parent else -1); self.head.append(np.array(head, float)); return len(self.names) - 1
        def __getitem__(self, n): return self.names.index(n)
        def clip(self, name, length, keys, loop=False): self.clips[name] = (length, keys, loop)

    class Hand:
        D = {"thumb": ((.030, -.028), (.0916, -.1105)), "index": ((.0335, -.108), (.0538, -.1866)), "middle": ((.0107, -.114), (.0188, -.2021)), "ring": ((-.0136, -.111), (-.0129, -.1914)), "pinky": ((-.0325, -.104), (-.0506, -.1644))}
        def __init__(self, m, rig, side, at, parent, glove, skin, bare=.40, tint2=None):
            self.side, self.at, self.sx = side, np.array(at, float), (-1 if side == "R" else 1); self.joints = {}
            for name, (k, t) in self.D.items():
                par = parent
                for i, c in enumerate((0, .46, .74)):
                    p = np.array(k) + (np.array(t) - np.array(k)) * c; h = v(p[0] * self.sx, 0, p[1]); b = f"{name}{i}{side}"; rig.bone(b, self.at + h, par); self.joints[b] = h; par = b
                self.joints[f"{name}_dir"] = unit(v((t[0] - k[0]) * self.sx, 0, t[1] - k[1]))
            m._reg(9000, 6200, "skin", None)  # what the base mesh costs per hand: arms_witch.glb holds 12.4k triangles of hands
        def on_back(self, x, z, lift=.001): return v(x * self.sx, .02 + lift, z), v(0, 1, 0)
        def curl(self, amounts, spread=0.0, twist=0.0): return {f"{d}{i}{self.side}": np.eye(3) for d in amounts for i in range(3)}

# ----------------------------------------------------------------------------------------------------- view geometry
TAN = math.tan(math.radians(25)); ASPECT = 16 / 9
PALM = v(-.004, -.036, -.092)           # wrist to palm centre, hand frame at bind (as in arms_witch)
LW, RW = v(-.3, 0, -.5), v(.3, 0, -.5)  # bind wrists, as in arms_witch
I3 = np.eye(3)
Z3 = v(0, 0, 0)
UP = v(0, 1, 0)


def screen(p):
    """Screen position of a view-space point: x and y run -1 to 1."""
    p = np.asarray(p, float); return np.array([p[0] / -p[2] / TAN / ASPECT, p[1] / -p[2] / TAN])


def at(sx, sy, d):
    """View-space point that appears at screen (sx, sy) at depth d metres in front of the eye."""
    return v(sx * d * TAN * ASPECT, sy * d * TAN, -d)


def hand_frame(axis, side, toward):
    """Hand rotation whose knuckle line (hand X) lies along `axis` and whose forearm runs toward `toward` (wrist to elbow).
    The thumb lies along +axis or -axis, whichever puts the back of the hand upward and outward."""
    a = unit(axis); best = None
    for s in (1.0, -1.0):
        X = (a if side == "L" else -a) * s; Z = unit(toward - X * (X @ toward)); Y = np.cross(Z, X)
        score = Y @ unit(UP + v(1 if side == "R" else -1, 0, .35) * .6) + (.12 if s > 0 else 0)
        if best is None or score > best[0]: best = (score, np.stack([X, Y, Z], 1))
    return best[1]


def arm_rot(d):
    """Sleeve bone rotation: local +Z (up the arm) turned to d, local +Y kept upward."""
    d = unit(d); x = unit(np.cross(UP, d)); return np.stack([x, np.cross(d, x), d], 1)


def free_hand(wrist, elbow, bend=0, roll=0):
    """A hand held free of any weapon: fingers continue the forearm, lifted by `bend` degrees and rolled by `roll` about the fingers."""
    return arm_rot(elbow - wrist) @ euler(bend, 0, roll)


def rot_between(u, w):
    u, w = unit(u), unit(w); c = np.cross(u, w); s = np.linalg.norm(c); d = u @ w
    if s < 1e-9: return I3.copy()
    K = np.array([[0, -c[2], c[1]], [c[2], 0, -c[0]], [-c[1], c[0], 0]]); return I3 + K + K @ K * ((1 - d) / s ** 2)


def about(pivot, Q, tr):
    """Rigid motion: turn by Q about pivot, then move by tr."""
    return lambda p: pivot + Q @ (np.asarray(p, float) - pivot) + tr


def carry(p, ref, now):
    """A point fixed in a hand: ref = (wrist, rotation) at idle, now = (wrist, rotation) in the pose."""
    return now[0] + now[1] @ (ref[1].T @ (np.asarray(p, float) - ref[0]))


# ----------------------------------------------------------------------------------------------------- rig and clips
def fit(m, t, P0, W, R, bone):
    """Add mesh `t`, built in idle-world coordinates, to `m` on `bone`, bind-posed for a hand whose bind wrist is P0 and idle wrist W at rotation R."""
    m.merge(t, R.T, P0 - R.T @ W, bone=bone); return m


def rig_base():
    m, rig = Mesh(), Rig()
    rig.bone("root", (0, 0, 0)); rig.bone("armL", LW, "root"); rig.bone("handL", LW, "armL"); rig.bone("armR", RW, "root"); rig.bone("handR", RW, "armR")
    return m, rig


def spec(wl, rl, wr, rr, El, Er, lf=None, rf=None, sp=13, bones=None):
    """One pose: wrist positions and hand rotations in view space, the elbow points the sleeves run toward, finger curls, extra bone transforms."""
    return dict(wl=np.asarray(wl, float), rl=rl, wr=np.asarray(wr, float), rr=rr, El=np.asarray(El, float), Er=np.asarray(Er, float), lf=lf or OPEN, rf=rf or FIST, sp=sp, bones=bones or {})


def converter(hl, hr):
    """Pose spec -> {bone: (rotation[, translation])}. The sleeve bones point at the pose's elbows."""
    def conv(s):
        Al, Ar = arm_rot(s["El"] - s["wl"]), arm_rot(s["Er"] - s["wr"])
        d = {"armL": (Al, s["wl"] - LW), "handL": (Al.T @ s["rl"],), "armR": (Ar, s["wr"] - RW), "handR": (Ar.T @ s["rr"],)}
        d.update({k: (q,) for k, q in hl.curl(s["lf"], s["sp"]).items()}); d.update({k: (q,) for k, q in hr.curl(s["rf"]).items()}); d.update(s["bones"]); return d
    return conv


def emit(rig, conv, idle, breathe, low, skills, extras):
    """skills: name -> (wind-up, strike, recovery) poses at units 1, 1.5 and 2 of 3 (a charge holds the wind-up).
    extras: name -> (length, loop, [(fraction, pose)]). Returns the clips as pose lists for check()."""
    T = 1 / 3; clips = {"idle": (3.2, True, [(0, idle), (.5, breathe), (1, idle)])}
    for name, (w, s, r) in skills.items(): clips[name] = (3, False, [(0, idle), (T, w), (.5, s), (2 * T, r), (1, idle)])
    clips["lowered"] = (1, True, [(0, low), (1, low)]); clips["draw"] = (1, False, [(0, low), (1, idle)])
    for name in ("sprint", "inspect", "hurt", "interact", "victory"): clips[name] = extras[name]
    for name, (length, loop, steps) in clips.items():
        keys = {}
        for t, p in steps:
            for b, q in conv(p).items(): keys.setdefault(b, []).append((t, *q))
        rig.clip(name, length, keys, loop)
    return clips


# ----------------------------------------------------------------------------------------------------- cloth and small parts
def sleeve(m, at, bone, prof, mat, tint, sides=24, lump=.004, uvs=1.0):
    """Tube along +Z from the wrist: (z, radius) pairs with folds. Returns surface(angle degrees, z, lift) -> point, normal."""
    prof = np.array(prof, float); a = np.linspace(0, 2 * math.pi, sides + 1); k = len(prof); s = sides + 1; mean = prof[:, 1].mean()
    wob = lambda q, z: 1 + lump / mean * (np.sin(3 * q + z * 34) * .5 + np.sin(5 * q - z * 47 + 1) * .4 + np.sin(z * 90 + 2 * q) * .5)
    X = np.array([[[math.sin(q) * R * wob(q, z), math.cos(q) * R * wob(q, z) * .94, z] for q in a] for z, R in prof]).reshape(-1, 3)
    F = np.array([t for i in range(k - 1) for j in range(sides) for t in ([i * s + j, i * s + j + 1, i * s + j + s], [i * s + j + 1, i * s + j + s + 1, i * s + j + s])])
    fn = np.cross(X[F[:, 1]] - X[F[:, 0]], X[F[:, 2]] - X[F[:, 0]]); out = X - v(0, 0, 1) * X[:, 2:3]; mid = len(fn) // 2
    if (fn[mid] @ out[F[mid, 0]]) < 0: F = F[:, ::-1]; fn = -fn
    N = np.zeros_like(X); [np.add.at(N, F[:, i], fn) for i in range(3)]; g = N.reshape(k, s, 3); g[:, 0] = g[:, -1] = g[:, 0] + g[:, -1]; N = unit(g.reshape(-1, 3))
    U = np.stack([np.tile(np.linspace(0, .5, s), k), X[:, 2]], 1) * uvs; m.add(X + at, N, U, F, mat, tint, bone=bone)
    rad = lambda q, z: float(np.interp(z, prof[:, 0], prof[:, 1])) * wob(q, z)

    def surf(deg, z, lift=.001):
        q = math.radians(deg); n = v(math.sin(q), math.cos(q), 0); return n * (rad(q, z) + lift) * v(1, .94, 1) + v(0, 0, z) + at, n
    return surf


def orient(P, N, F):
    """Faces turned so that their winding agrees with the vertex normals."""
    F = np.array(F, int); fn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); flip = (fn * N[F[:, 0]]).sum(1) < 0; F[flip] = F[flip][:, ::-1]; return F


def dashes(m, pts, bone, tint, r=.0011, mat="finecloth", L=.0075, skip=1):
    """Small running stitches along a polyline of (point, normal): short dashes lying on the surface."""
    for i in range(0, len(pts) - 1, skip + 1):
        p, n = pts[i]; q = pts[i + 1][0]; d = unit(q - p); m.tube([p + d * L * -.3, p + d * L * .7], r, 4, mat, tint, bone=bone, caps=False, solid=False)


def thread(m, pts, bone, tint, r=.0013, mat="finecloth"): m.tube(np.array([p for p, _ in pts]), r, 4, mat, tint, bone=bone, caps=False, solid=False)


def motif(m, p, n, d, L, w, tint, bone, mat="finecloth", th=.0012):
    """Embroidered leaf: a flat lozenge lying on the surface, pointing along d."""
    d = unit(d - n * (d @ n)); e = unit(np.cross(d, n)); lift = n * th
    P = np.array([p + lift, p + d * L * .38 + e * w + lift, p + d * L * .38 - e * w + lift, p + d * L + lift]); N = np.tile(n, (4, 1))
    m.add(np.vstack([P, P]), np.vstack([N, -N]), np.tile(P[:, :2] * 40, (2, 1)), [[0, 1, 2], [1, 3, 2], [4, 6, 5], [5, 6, 7]], mat, tint, bone=bone, solid=False)


def vine(m, surf, path, bone, col, leaf=.017, every=2, seed=1, r=.0013):
    """A stitched stem with leaves, wandering through (angle, z) waypoints."""
    rg = rng(seed); path = np.array(path, float); t = np.linspace(0, len(path) - 1, len(path) * 5)
    sm = lambda c: np.convolve(np.pad(np.interp(t, range(len(path)), c), 3, mode="edge"), np.ones(7) / 7, "valid")
    pts = [surf(a, z, .0014) for a, z in zip(sm(path[:, 0]), sm(path[:, 1]))]; thread(m, pts, bone, col, r)
    for i in range(2, len(pts) - 1, every):
        d = pts[i + 1][0] - pts[i - 1][0]; s = 1 if (i // every) % 2 else -1
        motif(m, pts[i][0], pts[i][1], d * .6 + np.cross(pts[i][1], d) * s, leaf * rg.uniform(.8, 1.15), leaf * .30, np.array(col) * rg.uniform(.85, 1.1), bone)


def band(m, surf, z, bone, mat, tint, r=.004, n=22, a0=0, a1=360, lift=.003):
    """A ring (or arc) round a sleeve at height z."""
    m.tube([surf(a, z, lift)[0] for a in np.linspace(a0, a1, n)], r, 4, mat, tint, bone=bone, caps=False, solid=False)


def buckle(m, surf, a, z, bone, tint=(1.5, 1.05, .42), s=1.0):
    """A small brass buckle frame lying on a sleeve."""
    p, n = surf(a, z, .006 * s); e = unit(np.cross(n, v(0, 0, 1))); f = np.cross(n, e)
    m.tube([p + e * x * s + f * y * s for x, y in ((-.009, -.011), (.009, -.011), (.009, .011), (-.009, .011), (-.009, -.011))], .0022 * s, 4, "brass", tint, bone=bone, caps=False)
    m.tube([p - e * .006 * s, p + e * .006 * s], .0018 * s, 4, "brass", tint, bone=bone, caps=False)


def tuft(m, p, d, n, L, bone, tint, seed=0, spread=.35, r=.0013, mat="straw"):
    """Loose ends of straw (or thread) pointing along d from p."""
    rg = rng(seed)
    for i in range(n):
        e = unit(unit(d) + rg.normal(0, spread, 3)); q = p + e * L * rg.uniform(.6, 1.2); m.tube([p, p + (q - p) * .5 + rg.normal(0, .002, 3), q], [r, r * .8, r * .4], 4, mat, np.array(tint) * rg.uniform(.82, 1.12), bone=bone, caps=False, solid=False)


def rope(m, pts, r, bone, tint, turns=3, mat="straw"):
    """Two strands twisted about a path."""
    pts = np.asarray(pts, float); n = len(pts); t = unit(np.gradient(pts, axis=0)); x = unit(np.cross(t, UP + v(.1, 0, .2))); y = np.cross(t, x)
    for k in range(2):
        ph = k * math.pi; m.tube([pts[i] + (x[i] * math.cos(ph + i / (n - 1) * turns * 6.283) + y[i] * math.sin(ph + i / (n - 1) * turns * 6.283)) * r * .55 for i in range(n)], r * .62, 5, mat, np.array(tint) * (1 if k == 0 else .88), bone=bone, caps=False, solid=False)


def crescent(t, S, e1, e2, nb, R, sweep, width, mat, tint, edge, spine, n=30, thick=.0028, rib=.0):
    """A hooked blade: from socket S it leaves along e1 and curls toward e2 on an arc of radius R, its plane normal nb.
    The outer arc is the spine and the inner arc the cutting edge, which carries the highlight."""
    C = S + R * e2; th = np.linspace(0, sweep, n); outer, inner, mid = [], [], []
    for q in th:
        w = .008 + width * np.sin(np.pi * np.clip(q / (sweep * 1.04), 0, 1)) ** .75; d = -math.cos(q) * e2 + math.sin(q) * e1
        outer.append(C + R * d); inner.append(C + (R - w) * d); mid.append(C + (R - w * .45) * d)
    for A_, B_, tin in ((outer, mid, spine), (mid, inner, tint)):
        A_, B_ = np.asarray(A_), np.asarray(B_); k = len(A_)
        P = np.vstack([A_ + nb * thick, B_ + nb * thick, A_ - nb * thick, B_ - nb * thick]); F = []
        for i in range(k - 1):
            a, b, a2, b2 = i, k + i, i + 1, k + i + 1; F += [[a, b, b2], [a, b2, a2]]
            c, d_, c2, d2 = 2 * k + i, 3 * k + i, 2 * k + i + 1, 3 * k + i + 1; F += [[c, d2, d_], [c, c2, d2]]
        N = np.vstack([np.tile(nb, (2 * k, 1)), np.tile(-nb, (2 * k, 1))]); t.add(P, N, P[:, :2] * 3, orient(P, N, F), mat, tin)
    t.tube(outer, np.linspace(.0045, .0025, n), 5, mat, spine * np.array(.8), caps=False)
    t.tube(inner, np.full(n, .0022), 5, mat, edge, caps=False)
    return np.array(outer), np.array(inner)


# ----------------------------------------------------------------------------------------------------- the check
LAYOUT = {}  # name -> dict filled by each builder: poses, sleeve profiles, marker points


def _hull(P):
    P = sorted(map(tuple, P))
    if len(P) < 3: return P
    cross = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]); lo, hi = [], []
    for p in P:
        while len(lo) >= 2 and cross(lo[-2], lo[-1], p) <= 0: lo.pop()
        lo.append(p)
    for p in reversed(P):
        while len(hi) >= 2 and cross(hi[-2], hi[-1], p) <= 0: hi.pop()
        hi.append(p)
    return lo[:-1] + hi[:-1]


def _clip_square(poly):
    for axis, sgn in ((0, 1), (0, -1), (1, 1), (1, -1)):
        out = []; inside = lambda p: sgn * p[axis] <= 1
        for i, p in enumerate(poly):
            q = poly[i - 1]
            if inside(p) != inside(q):
                t = (sgn - q[axis]) / (p[axis] - q[axis]); out.append(tuple(np.array(q) + t * (np.array(p) - np.array(q))))
            if inside(p): out.append(p)
        poly = out
        if not poly: return []
    return poly


def _area(poly): return .5 * abs(sum(poly[i - 1][0] * poly[i][1] - poly[i][0] * poly[i - 1][1] for i in range(len(poly)))) if len(poly) > 2 else 0.0


def sleeve_cover(wrist, elbow, prof):
    """Share of the screen covered by a sleeve (convex outline of its rings, clipped to the screen) and the nearest point to the eye."""
    R = arm_rot(elbow - wrist); pts, near = [], 9.0
    for z, r in prof:
        for q in np.linspace(0, 2 * math.pi, 16, endpoint=False):
            p = wrist + R @ v(math.sin(q) * r, math.cos(q) * r * .94, z); near = min(near, np.linalg.norm(p))
            if -p[2] > .04: pts.append(screen(p))
    return _area(_clip_square(_hull(pts))) / 4, near


def flex(spec_, side):
    """Bend of the wrist: angle between the hand's back-along-the-forearm axis and the sleeve axis."""
    w, R, E = (spec_["wl"], spec_["rl"], spec_["El"]) if side == "L" else (spec_["wr"], spec_["rr"], spec_["Er"]); return math.degrees(math.acos(np.clip(R[:, 2] @ unit(E - w), -1, 1)))


def check(names=None):
    """Prints, per character, the screen positions of hands, sleeve ends and weapon points, the sleeve coverage, the wrist bend and the
    nearest approach to the eye for every pose of every clip, then the rules that failed."""
    fmt = lambda p: f"({p[0]:+.2f},{p[1]:+.2f})"; bad = []
    for name, L in LAYOUT.items():
        if names and name not in names: continue
        print(f"== {name}  triangles {L['tris']}  materials {sorted(L['mats'])}")
        for k, p in L["idle_points"].items():
            sc = screen(p); mid = abs(sc[0]) < .35 and sc[1] > -.35 and "butt" not in k
            print(f"   idle {k:16s} screen {fmt(sc)}  depth {-p[2]:.2f}   {'IN THE CLEAR MIDDLE' if mid else ''}")
            if mid: bad.append((name, "middle not clear", k, fmt(sc)))
        idle = L["clips"]["idle"][2][0][1]
        for side, prof in (("L", L["profL"]), ("R", L["profR"])):
            w = idle["wl" if side == "L" else "wr"]; c, near = sleeve_cover(w, idle["El" if side == "L" else "Er"], prof)
            print(f"   idle {side} hand wrist {fmt(screen(w))} sleeve covers {c * 100:.1f}% nearest {near:.2f} m   {'' if c < .09 and near >= .35 else 'FAIL'}")
            if c >= .09 or near < .35: bad.append((name, "idle sleeve", side, round(c, 3), round(near, 2)))
        for cn, (length, loop, steps) in L["clips"].items():
            worst = {"flexL": 0, "flexR": 0, "cover": 0, "near": 9}
            for t, s in steps:
                worst["flexL"] = max(worst["flexL"], flex(s, "L")); worst["flexR"] = max(worst["flexR"], flex(s, "R"))
                for side, prof in (("L", L["profL"]), ("R", L["profR"])):
                    c, near = sleeve_cover(s["wl" if side == "L" else "wr"], s["El" if side == "L" else "Er"], prof); worst["cover"] = max(worst["cover"], c); worst["near"] = min(worst["near"], near)
                for hw in (s["wl"], s["wr"]): worst["near"] = min(worst["near"], np.linalg.norm(hw))
            ok = worst["flexL"] <= 42 and worst["flexR"] <= 42 and worst["near"] >= .35
            print(f"   clip {cn:10s} wrist bend L {worst['flexL']:3.0f} R {worst['flexR']:3.0f}  sleeve max {worst['cover'] * 100:4.1f}%  nearest {worst['near']:.2f}   {'' if ok else 'FAIL'}")
            if not ok: bad.append((name, cn, {k: round(float(x), 2) for k, x in worst.items()}))
        for cn in L["marker_clips"]:
            for t, s in L["clips"][cn][2]:
                print(f"   {cn:9s} t={t:.2f} " + "  ".join(f"{k} {fmt(screen(f(s)))}" for k, f in L["markers"].items()))
    print("FAILED:", bad if bad else "none"); return bad


# ----------------------------------------------------------------------------------------------------- shared hands
def digit_tip(hand, name):
    """Bind-pose fingertip of a digit (absolute) and its direction."""
    j = hand.joints; s = hand.side; h0, h2 = j[f"{name}0{s}"], j[f"{name}2{s}"]; return hand.at + h0 + (h2 - h0) / .74, j[f"{name}_dir"]


def hand_bone(rig, hand, name, i): return rig[f"{name}{i}{hand.side}"]


def claws(m, rig, hand, tint, length=.016, r=.0048):
    """Long dark nails: an almond plate on the back of each fingertip and a short point beyond it."""
    for name in ("index", "middle", "ring", "pinky", "thumb"):
        tip, d = digit_tip(hand, name); b = hand_bone(rig, hand, name, 2); up = UP if name != "thumb" else unit(v(hand.sx * .35, .85, 0))
        m.ball(r * (1.0 if name != "pinky" else .8), tip - d * .012 + up * .0052, "skin", tint, 0, squash=(1, 2.1, .42), rot=frame(d, up), bone=b)
        m.tube([tip - d * .004 + up * .0045, tip + d * length + up * .0025], [r * .8, r * .12], 4, "skin", tint, bone=b, caps=False)


def twigs(m, rig, hand, tint, seed=0, extra=.040):
    """Fingertips of bundled twigs: a main twig continuing each digit and a forked side twig, bound to the last finger bone."""
    rg = rng(seed)
    for name in ("index", "middle", "ring", "pinky", "thumb"):
        tip, d = digit_tip(hand, name); b = hand_bone(rig, hand, name, 2); side = unit(np.cross(d, UP)) * rg.choice([-1, 1]); L = extra * rg.uniform(.85, 1.25)
        p0 = tip - d * .020 + UP * .004; mid = tip + d * L * .5 + side * .004; end = tip + d * L + side * .010 + UP * .004 * rg.uniform(-1, 1)
        m.tube([p0, mid, end], [.0050, .0034, .0009], 5, "finebark", np.array(tint) * rg.uniform(.85, 1.1), bone=b, lump=.2, seed=int(rg.integers(99)))
        f0 = mid; m.tube([f0, f0 + unit(d + side * 1.4) * .016, f0 + unit(d + side * 2.0) * .026], [.0024, .0017, .0005], 4, "finebark", np.array(tint) * .8, bone=b, caps=False)
        tuft(m, tip - d * .014, d, 3, .028, b, (.92, .68, .42), int(rg.integers(999)), .5, .0011)


def wrist_wraps(m, hand_bone_, at_, zs, tint, r=.0385, n=14, rr=.0024, mat="fineleather"):
    for z in zs: m.tube([at_ + v(math.sin(a) * r, math.cos(a) * r * .95, z) for a in np.linspace(0, 6.283, n)], rr, 4, mat, tint, bone=hand_bone_, caps=False)


CUFF = [(-.012, .0345), (.004, .0355), (.02, .035), (.045, .036), (.05, .032)]


# ----------------------------------------------------------------------------------------------------- the Reaper
GREY = (.95, .99, 1.05); NAIL = (.14, .11, .13); ROBE = (.15, .14, .17); CRIMSON = (1.35, .40, .30); LINING = (.60, .12, .10)
LEATH_D = (.34, .23, .18); ASH = (.52, .42, .35); STEEL = (.78, .80, .86); SPINE = (.34, .35, .40); EDGE = (1.85, 1.75, 1.5); BRASS_T = (1.5, 1.05, .42)


def reaper():
    m, rig = rig_base(); PIV = v(0, -.25, .10); FOLLOW = .9  # how far the elbows go with the weapon
    # Layout: the great snath rises away from the lower right; the right hand holds the grip, the left hand a side nib higher up.
    a = unit(v(.40, .55, -.73)); GR = at(.54, -.75, .55); dR = unit(v(.58, -.58, .50)); dL = unit(v(-.22, -.62, .74))
    Rr = hand_frame(a, "R", dR); WR = GR - Rr @ PALM
    Qn = GR + .14 * a; nd = unit(v(-1, -.10, 0) - a * (a @ v(-1, -.10, 0))); GLc = Qn + nd * .09
    Rl = hand_frame(nd, "L", dL); WL = GLc - Rl @ PALM
    ER, EL = WR + .55 * dR, WL + .55 * dL
    profR = profL = [(.03, .070), (.06, .082), (.12, .086), (.22, .090), (.31, .094), (.40, .098)]
    hl = Hand(m, rig, "L", LW, "handL", LEATH_D, GREY, -1.01); hr = Hand(m, rig, "R", RW, "handR", LEATH_D, GREY, -1.01)
    for hnd in (hl, hr): claws(m, rig, hnd, NAIL)
    surfs = []
    for side, hnd, bone, hb, at_ in (("L", hl, rig["armL"], rig["handL"], LW), ("R", hr, rig["armR"], rig["handR"], RW)):
        sleeve(m, at_, hb, CUFF, "fineleather", LEATH_D, 24, .0015)                                  # wrist bracer over the grey wrist
        wrist_wraps(m, hb, at_, (-.004, .010, .024, .038), np.array(LEATH_D) * .7)
        sleeve(m, at_, bone, [(.004, .040), (.022, .053), (.040, .074)], "finecloth", LINING, 24, .003)  # lining funnel closes the mouth round the wrist
        surf = sleeve(m, at_, bone, profL, "finecloth", ROBE, 32, .006, 1.0); surfs.append(surf)
        band(m, surf, .031, bone, "finecloth", CRIMSON, .0042, 36, 0, 360, .001); band(m, surf, .050, bone, "finecloth", CRIMSON, .0026, 36, 0, 360, .001)
        dashes(m, [surf(a_, .0405, .002) for a_ in np.linspace(0, 360, 61)], bone, np.array(CRIMSON) * 1.1)          # running stitches between the hem lines
        for k in range(15):  # leaf border round the mouth
            p, n = surf(k * 24 + 6, .062, .002); motif(m, p, n, v(0, 0, 1) * (1 if k % 2 else .5) + np.cross(n, v(0, 0, 1)) * (.7 if k % 2 else -.7), .020, .0065, CRIMSON, bone)
        rg = rng(5 if side == "L" else 8)
        for k in range(18):  # ragged hem: tattered cloth hanging toward the hand, and loose threads
            ang = k * 20 + rg.uniform(-6, 6); p, n = surf(ang, .033, .0); tg = unit(np.cross(n, v(0, 0, 1))); Ln = rg.uniform(.04, .085)
            m.card(p, tg * rg.uniform(.034, .05), v(0, 0, -Ln), "rag", np.array(ROBE) * rg.uniform(.9, 1.35), normal=n, bend=-.012, seg=2, bone=bone)
        for k in range(10):
            ang = rg.uniform(0, 360); p, n = surf(ang, .034, .001); m.tube([p, p + n * .008 + v(0, 0, -.03), p + n * .012 + v(rg.normal(0, .006), rg.normal(0, .006), -.062)], [.0017, .0012, .0004], 4, "finecloth", np.array(ROBE) * 1.5, bone=bone, caps=False, solid=False)
        for z0 in (.17, .30):  # leather strap and buckle
            band(m, surf, z0, bone, "fineleather", LEATH_D, .0065, 36, 0, 360, .003); buckle(m, surf, -20, z0, bone)
            dashes(m, [surf(a_, z0 + .009, .002) for a_ in np.linspace(0, 360, 49)], bone, (1.3, 1.0, .7))
    vine(m, surfs[0], [(-70, .12), (-30, .17), (0, .14), (35, .18), (70, .15), (105, .19)], rig["armL"], CRIMSON, .022, 2, 2)
    vine(m, surfs[0], [(20, .24), (-10, .29), (-40, .33), (-20, .39)], rig["armL"], CRIMSON, .022, 2, 12)
    vine(m, surfs[1], [(-80, .21), (-40, .16), (0, .20), (30, .15), (62, .20), (110, .17)], rig["armR"], CRIMSON, .023, 2, 3)
    vine(m, surfs[1], [(-10, .27), (20, .33), (50, .30), (30, .38)], rig["armR"], CRIMSON, .022, 2, 13)
    # The snath, in idle-world coordinates on the right hand: gnarled ash, leather grips, a side nib, brass, a leaf charm and the blade.
    t = Mesh(); t.bone = rig["handR"]; xs = np.linspace(-.36, 1.04, 26); p1 = unit(np.cross(a, UP)); p2 = np.cross(a, p1)
    spine = np.array([GR + a * x + p1 * .011 * math.sin(x * 5.3) + p2 * .009 * math.sin(x * 4.1) for x in xs])
    t.tube(spine, np.interp(xs, [-.36, 0, .4, 1.04], [.0125, .0165, .0140, .0112]), 9, "finebark", ASH, lump=.12, seed=3)
    rg = rng(11)
    for x in (.16, .43, .58, .83):
        p = GR + a * x; t.ball(.0185, p, "finebark", np.array(ASH) * .82, 1, squash=(1, 1.5, 1), rot=frame(a, UP), seed=int(x * 90))  # knots
    t.tube([GR + a * x for x in np.linspace(-.085, .085, 7)], .0215, 9, "fineleather", LEATH_D, caps=False)  # right grip wrap
    for k in range(9): t.tube([GR + a * (-.08 + k * .02) + p1 * .021, GR + a * (-.08 + k * .02 + .012) - p1 * .021 + p2 * .004], .0016, 4, "finecloth", (1.3, 1.0, .7), caps=False)
    t.tube([GR - a * .37, GR - a * .33], .0150, 9, "brass", BRASS_T, caps=False); t.ball(.0152, GR - a * .37, "brass", BRASS_T, 1, squash=(1, .6, 1), rot=frame(a, UP))
    t.tube([GR + a * .99, GR + a * 1.05], .0185, 9, "brass", BRASS_T, caps=False)
    for k in range(4): t.ball(.0042, GR + a * 1.02 + (p1 * math.cos(k * 1.57) + p2 * math.sin(k * 1.57)) * .0185, "brass", BRASS_T * np.array(1.1), 1)
    t.tube([Qn - nd * .012, Qn + nd * .20], [.0135, .0120], 8, "finebark", ASH, lump=.08, seed=5)  # the nib
    t.tube([Qn + nd * .03, Qn + nd * .15], .0195, 9, "fineleather", LEATH_D, caps=False); t.ball(.0165, Qn + nd * .205, "brass", BRASS_T, 1)
    t.tube([Qn - nd * .005, Qn + nd * .010], .0200, 9, "brass", BRASS_T, caps=False)
    P0 = GR + a * .68 + p1 * .006; t.tube([P0, P0 + v(0, -.04, 0)], .0022, 4, "straw", (.9, .66, .42), caps=False)  # leaf charm hanging from a cord
    for k, (dx, dy, c) in enumerate(((-.03, -.085, (1.45, .50, .28)), (.0, -.105, (1.55, .75, .30)), (.03, -.08, (1.30, .38, .25)))):
        t.card(P0 + v(dx * .3, -.04, 0), v(.06, 0, 0), v(dx * .8, dy, 0), "leaf_maple", c, normal=v(0, .2, 1), bend=.004, seg=2, base=False)
    S = GR + a * 1.02; nb = unit(a * .40 + v(0, 0, -1) * .60); e1 = v(1, .45, 0) - nb * (nb @ v(1, .45, 0)); e1 = unit(e1)
    e2 = v(0, -1, 0) - nb * (nb @ v(0, -1, 0)); e2 = unit(e2 - e1 * (e1 @ e2))
    Rb, sweepb = .29, 1.56; outer, inner = crescent(t, S, e1, e2, nb, Rb, sweepb, .092, "metal", STEEL, EDGE, SPINE, 26)
    t.tube([S - a * .03, S + e1 * .10], [.012, .008], 7, "metal", SPINE * np.array(1.2), caps=False)  # tang
    for k in range(3): t.ball(.0052, S + e1 * (.024 + k * .026) + nb * .0035, "brass", BRASS_T, 1)
    for k in range(6):  # engraved fuller: a row of small hammered nicks along the blade
        q = outer[3 + k * 3] * .55 + inner[3 + k * 3] * .45; t.ball(.0045, q + nb * .003, "metal", SPINE, 1, squash=(1.4, 1, .4))
    fit(m, t, RW, WR, Rr, rig["handR"])
    # Poses: the whole weapon moves rigidly about a point in front of the chest; both hands ride it.
    def P(Q=I3, tr=Z3, lf=FIST, rf=FIST, sp=13):
        f = about(PIV, Q, tr); El, Er = EL + FOLLOW * (f(EL) - EL), ER + FOLLOW * (f(ER) - ER)
        return spec(f(GLc) - Q @ Rl @ PALM, Q @ Rl, f(GR) - Q @ Rr @ PALM, Q @ Rr, El, Er, lf, rf, sp)
    E = euler
    idle = P(tr=v(0, .004, 0)); breathe = P(E(0, 0, 1), v(0, .012, .01)); low = P(E(0, 0, -30), v(.04, -.42, .02))
    skills = {
        "primary": (P(E(0, -10, 8), v(.04, .03, -.04)), P(E(0, 46, -16), v(-.05, -.06, -.08)), P(E(0, 16, -4), v(-.02, 0, -.02))),
        "primary_1": (P(E(0, 34, -12), v(-.08, .03, .02)), P(E(0, -18, 8), v(.04, -.05, -.08)), P(E(0, -6, 4), v(.02, 0, -.02))),
        "secondary": (P(E(-8, -6, 8), v(.02, .04, -.02)), P(E(8, 20, 0), v(-.02, .03, -.26)), P(E(3, 6, 0), v(0, 0, -.05))),
        "ability_0": (P(E(-22, 0, -14), v(.05, .10, .02)), P(E(22, 16, 30), v(-.10, -.06, -.10)), P(E(8, 6, 12), v(-.03, -.02, -.03))),
        "ability_1": (P(E(0, -20, 0), v(.12, .02, -.16), CLAWF, CLAWF), P(E(0, 22, 0), v(-.10, .04, .05), CLAWF, CLAWF), P(E(0, 6, 0), v(-.04, .02, .0))),
        "ability_2": (P(E(12, 0, 0), v(.04, -.08, .08)), P(E(-6, 0, 0), v(-.02, -.02, -.28)), P(E(0, 0, 0), v(-.01, -.01, -.08))),
        "ability_3": (P(E(-28, 0, -6), v(.02, .10, .02)), P(E(30, 0, 0), v(0, -.08, -.16)), P(E(12, 0, 0), v(0, -.03, -.05))),
    }
    extras = {
        "sprint": (.7, True, [(0, P(tr=v(0, -.05, .05))), (.5, P(E(0, 0, 4), v(0, -.07, .09))), (1, P(tr=v(0, -.05, .05)))]),
        "inspect": (3, False, [(0, idle), (1 / 3, P(E(0, -34, 8), v(.12, .06, .04))), (2 / 3, P(E(0, 32, -8), v(-.08, .04, 0))), (1, idle)]),
        "hurt": (.4, False, [(0, idle), (.45, P(E(-12, 0, 0), v(0, .02, .12))), (1, idle)]),
        "interact": (.8, False, [(0, idle), (.5, P(E(24, 0, 0), v(.12, -.22, .02))), (1, idle)]),
        "victory": (2, False, [(0, idle), (.4, P(E(-16, 0, -6), v(0, .14, -.06))), (.8, P(E(-16, 0, -6), v(0, .14, -.06))), (1, idle)]),
    }
    conv = converter(hl, hr); clips = emit(rig, conv, idle, breathe, low, skills, extras)
    mark = lambda p, side="R": (lambda s: carry(p, (WR, Rr), (s["wr"], s["rr"])))
    LAYOUT["reaper"] = dict(clips=clips, profL=profL, profR=profR, EL=EL, ER=ER, tris=getattr(m, "tris", None), mats=getattr(m, "mats", {}), marker_clips=("primary", "primary_1", "secondary"),
                            idle_points={"right grip": GR, "left grip": GLc, "snath top": S, "blade tip": outer[-1], "blade mid": outer[len(outer) // 2], "blade apex": outer[int(np.argmax(outer[:, 1]))], "snath butt": GR - a * .37, "right wrist": WR, "left wrist": WL},
                            markers={"blade tip": mark(outer[-1]), "blade mid": mark(outer[len(outer) // 2]), "snath top": mark(S), "right hand": mark(GR)})
    m.bake_ao(.12, 14, .8, ground=False)
    return m, rig, {"muzzle": "handR"}


CLAWF = {"index": (30, 50, 30), "middle": (36, 52, 32), "ring": (40, 54, 34), "pinky": (40, 54, 34), "thumb": (14, 26, 20)}  # hands closing slowly on the shaft



# ----------------------------------------------------------------------------------------------------- the Huntsman
GREEN = (.30, .44, .24); GREEN_D = (.20, .31, .17); FUR = (1.25, 1.12, .92); HIDE = (.66, .45, .30); HIDE_D = (.42, .28, .19); BOW_W = (.78, .52, .30); BOW_D = (.34, .21, .13)
FEATHER = ((1.55, 1.45, 1.25), (.95, .62, .38), (1.45, .45, .30)); SKIN_H = (1.50, 1.12, .88)


def huntsman():
    m, rig = rig_base(); FOLLOW = .9
    # Layout: bow upright left of centre at arm's length, the arrow nocked on a string drawn back toward the lower left; a full draw goes to the lower right.
    B = at(-.50, -.25, 1.0); ub = unit(v(.15, 1, 0)); dL = unit(v(-.42, -.42, .80)); dRr = unit(v(.35, -.45, .82))
    RLm = hand_frame(ub, "L", dL); WL = B - RLm @ PALM
    Rest = B + v(.024, .012, -.012); N1 = at(.40, -.82, .46); N0 = Rest + unit(at(-.36, -.66, .80) - Rest) * .27; aA = unit(Rest - N0)
    Rr0 = hand_frame(ub, "R", dRr); WR0 = N0 - Rr0 @ PALM; EL, ER = WL + .55 * dL, WR0 + .55 * dRr
    nockb = LW + RLm.T @ (N0 - WL)  # the nock in the bow hand's bind frame
    rig.bone("string", nockb, "handL"); rig.bone("arrow", nockb, "string")
    prof = [(.03, .060), (.06, .062), (.12, .064), (.22, .067), (.31, .071), (.40, .075)]; profL = profR = prof
    hl = Hand(m, rig, "L", LW, "handL", HIDE, SKIN_H, .24); hr = Hand(m, rig, "R", RW, "handR", HIDE, SKIN_H, .24)
    rg = rng(21)
    # Finger tab on the drawing hand: leather bands round the first two joints of the three drawing fingers, with a stitched pad between them.
    for name in ("index", "middle", "ring"):
        h0 = hr.at + hr.joints[f"{name}0R"]; d = hr.joints[f"{name}_dir"]; x = unit(np.cross(d, UP)); y = np.cross(d, x)
        for off in (.010, .024, .040):
            m.tube([h0 + d * off + (x * math.cos(q) + y * math.sin(q)) * .0108 for q in np.linspace(0, 6.283, 11)], .0020, 4, "fineleather", HIDE_D, bone=rig[f"{name}0R"], caps=False)
        m.tube([h0 + d * .006 + y * -.0100 + x * -.002, h0 + d * .046 + y * -.0105], .0042, 4, "fineleather", HIDE, bone=rig[f"{name}0R"], caps=False)
    for side, hnd, bone, hb, at_ in (("L", hl, rig["armL"], rig["handL"], LW), ("R", hr, rig["armR"], rig["handR"], RW)):
        sleeve(m, at_, hb, CUFF, "fineleather", HIDE_D, 24, .0015); wrist_wraps(m, hb, at_, (.004, .030), HIDE_D)
        sleeve(m, at_, bone, [(.006, .040), (.024, .048), (.042, .058)], "finecloth", GREEN_D, 24, .002)  # inner lining closes the mouth
        surf = sleeve(m, at_, bone, prof, "finecloth", GREEN, 32, .004, 1.0)
        for k in range(26):  # fur trim round the cuff: a thick cream band and tufts hanging toward the hand
            ang = k * 360 / 26 + rg.uniform(-4, 4); p, n = surf(ang, .040, .0); tg = unit(np.cross(n, v(0, 0, 1)))
            m.card(p, tg * rg.uniform(.026, .036), v(0, 0, -rg.uniform(.03, .048)), "straw_fringe", np.array(FUR) * rg.uniform(.9, 1.1), normal=n, bend=-.008, seg=2, bone=bone)
        band(m, surf, .046, bone, "finecloth", FUR, .0100, 30, 0, 360, .001); band(m, surf, .060, bone, "finecloth", np.array(FUR) * .9, .0075, 30, 0, 360, .001)
        for z0, w in ((.09, .0016), (.098, .0011)): thread(m, [surf(a_, z0, .0012) for a_ in np.linspace(0, 360, 43)], bone, (1.3, 1.2, .8), w)
        vine(m, surf, [(-60, .14), (-20, .19), (20, .16), (60, .21), (95, .17)], bone, (1.2, 1.05, .55), .016, 2, 4 if side == "L" else 6, .0011)
        # feather and leaf ornaments on a thong from a buckle
        band(m, surf, .30, bone, "fineleather", HIDE_D, .0058, 34, 0, 360, .003); buckle(m, surf, 10, .30, bone)
        pb, nb_ = surf(10, .30, .008); th = pb + nb_ * .012
        m.tube([pb, th, th + v(0, -.03, -.012)], .0016, 4, "fineleather", HIDE_D, bone=bone, caps=False)
        for k, c in enumerate(FEATHER[:2]): m.card(th + v(0, -.03, -.012), v(.014, 0, 0), unit(v((k - .5) * .5, -1, -.35)) * .075, "leaf_single", c, normal=v(0, .3, 1), bend=.004, seg=2, base=True, bone=bone)
        m.card(th + v(0, -.025, -.01), v(.03, 0, 0), v(.01, -.035, 0), "leaf_maple", (1.45, .55, .28), normal=v(0, .3, 1), bend=.004, seg=2, base=True, bone=bone)
    # Leather bracer over the bow arm, tooled, laced and riveted.
    surfL = sleeve(m, LW, rig["armL"], [(.070, .069), (.10, .071), (.16, .074), (.24, .077)], "fineleather", HIDE, 32, .0012, 1.0)
    for z in (.072, .180, .238): band(m, surfL, z, rig["armL"], "fineleather", HIDE_D, .0052, 34, 0, 360, .002)
    for j in range(6):  # lacing: crossed stitches up the outer edge
        for q in (-1, 1):
            p0, _ = surfL(-8 + q * 12, .08 + j * .026, .003); p1, _ = surfL(-8 - q * 12, .08 + (j + 1) * .026, .003); m.tube([p0, p1], .0012, 4, "fineleather", (1.2, 1.0, .75), bone=rig["armL"], caps=False, solid=False)
    for a_ in (-70, -110, 70, 110):
        for z in (.09, .21): m.ball(.0034, surfL(a_, z, .005)[0], "brass", BRASS_T, 1, bone=rig["armL"])
    vine(m, surfL, [(-50, .10), (-20, .14), (10, .12), (40, .17), (60, .21)], rig["armL"], (.56, .38, .24), .018, 2, 9, .0014)
    # The bow, in idle-world coordinates on the bow hand: carved recurve limbs, a wrapped grip, brass tips, a served string and the arrow.
    t = Mesh(); t.bone = rig["handL"]; h = .31; zlimb = lambda s: .11 * s - 1.1 * max(0, s - .78) ** 2
    limb = lambda sg, s: B + ub * sg * (.115 + (h - .115) * s) + v(0, 0, 1) * zlimb(s) * sg ** 2
    t.tube([B - ub * .12, B + ub * .12], [.0205, .0205], 10, "fineleather", HIDE_D, caps=True, lump=.02)
    t.tube([B + ub * .075, B + ub * .12], .0235, 10, "finebark", BOW_W, caps=False); t.tube([B - ub * .12, B - ub * .075], .0235, 10, "finebark", BOW_W, caps=False)
    for k in range(7): t.tube([B + ub * (-.055 + k * .016) + v(0, 0, .021), B + ub * (-.045 + k * .016) + v(.021, 0, 0) * -1 + v(0, 0, -.004)], .0012, 4, "finecloth", (1.3, 1.0, .65), caps=False)
    t.ball(.011, B + v(0, 0, .0215), "brass", BRASS_T, 1, squash=(1, 1.4, .5), rot=frame(ub, v(0, 0, 1)))  # medallion
    t.box((.014, .030, .012), Rest + v(-.004, -.010, .006), frame(ub, v(0, 0, 1)), "finebark", BOW_D, .003)  # arrow shelf
    for sg in (1, -1):
        pts = [limb(sg, s) for s in np.linspace(0, 1, 13)]; t.tube(pts, np.linspace(.0150, .0055, 13), 8, "finebark", BOW_W, caps=False, lump=.05, seed=2 + sg)
        t.tube([limb(sg, s) + v(0, 0, .0072) for s in np.linspace(.08, .96, 13)], .0020, 4, "finebark", BOW_D, caps=False)  # carved centre line
        for s in (.25, .45, .65, .85):  # brass inlay leaves
            p = limb(sg, s) + v(0, 0, .0105); d = unit(limb(sg, s + .02) - limb(sg, s - .02)); motif(t, p, v(0, 0, 1), d * sg, .028, .0075, BRASS_T, t.bone, "brass", .0012)
        t.tube([limb(sg, .965), limb(sg, 1.0) + ub * sg * .012], [.0075, .0055], 7, "brass", BRASS_T, caps=False); t.ball(.0066, limb(sg, 1.0) + ub * sg * .014, "brass", BRASS_T, 1)
    tu, td = limb(1, 1.0) + ub * .014 + v(0, 0, .0), limb(-1, 1.0) - ub * .014
    wup = np.linspace(0, 1, 7); wdn = np.linspace(1, 0, 7)[1:]; up = [tu + (N0 - tu) * f for f in wup]; dn = [N0 + (td - N0) * f for f in 1 - wdn]
    t.tube(up + dn, .0010, 4, "finecloth", (1.55, 1.5, 1.35), caps=False)
    t.J[-1] = np.tile([rig["string"], rig["handL"], 0, 0], (len(t.P[-1]), 1)); wt = np.concatenate([wup, wdn]); t.W[-1] = np.tile(np.array([1., 0, 0, 0]), (len(t.P[-1]), 1)); t.W[-1][:, 0] = np.repeat(wt, 5); t.W[-1][:, 1] = 1 - t.W[-1][:, 0]
    t.tube([N0 + aA * .035, N0 - aA * .035], .0024, 5, "finecloth", (1.4, .55, .35), caps=False, bone=rig["string"])  # serving at the nock
    AB = rig["arrow"]; tipA = N0 + aA * .80; p1_ = unit(np.cross(aA, UP)); p2_ = np.cross(aA, p1_)
    t.tube([N0, N0 + aA * .40, tipA], [.0036, .0034, .0030], 6, "finebark", (.84, .66, .44), caps=False, bone=AB)
    t.tube([tipA - aA * .004, tipA + aA * .055], [.0050, .0004], 6, "metal", STEEL, bone=AB, caps=False)
    for k in range(2): t.tube([tipA + aA * .008, tipA + aA * .035 + (p1_ if k else -p1_) * .016], [.0016, .0004], 4, "metal", STEEL, bone=AB, caps=False)
    for z0, c in ((.22, (1.45, .40, .28)), (.235, (1.5, 1.4, 1.1)), (.25, (1.45, .40, .28))): t.tube([N0 + aA * z0, N0 + aA * (z0 + .008)], .0039, 6, "finecloth", c, bone=AB, caps=False)
    for k in range(3):  # three fletchings
        e = p1_ * math.cos(k * 2.094) + p2_ * math.sin(k * 2.094); t.card(N0 + aA * .075 + e * .002, e * .024, aA * .105, "leaf_single", FEATHER[k % 3] if k < 2 else (1.4, 1.35, 1.1), normal=unit(np.cross(e * .024, aA * .105)), seg=2, bend=.003, base=False, bone=AB)
    t.ball(.0045, N0 - aA * .004, "brass", BRASS_T, 1, bone=AB)
    th0 = B - ub * .115  # a thong of feathers and a leaf under the grip
    t.tube([th0, th0 + v(.004, -.03, .010), th0 + v(.008, -.062, .018)], .0017, 4, "fineleather", HIDE_D, caps=False); t.ball(.0045, th0 + v(.008, -.062, .018), "brass", BRASS_T, 1)
    for k, c in enumerate(FEATHER): t.card(th0 + v(.008 + (k - 1) * .008, -.064, .018), v(.012, 0, 0), unit(v((k - 1) * .35, -1, .2)) * (.085 - k * .012), "leaf_single", c, normal=v(0, .2, 1), seg=2, bend=.004, base=True)
    t.card(th0 + v(.014, -.045, .014), v(.034, 0, 0), v(.012, -.045, 0), "leaf_maple", (1.5, .6, .3), normal=v(0, .2, 1), bend=.004, seg=2, base=False)
    fit(m, t, LW, WL, RLm, None)
    # Poses: the bow moves as one with the left hand; the right hand follows the nock along the draw.
    def P(s=0., Q=I3, tr=Z3, lf=FIST, rf=CLAW, sp=13, right=None):
        f = about(B, Q, tr); Nl = N0 + s * (N1 - N0); Nw = f(Nl); wl = f(B) - Q @ RLm @ PALM; El = EL + FOLLOW * (f(EL) - EL)
        if right is None:
            rr = hand_frame(Q @ ub, "R", dRr); wr = Nw - rr @ PALM; Er = ER + (f(Nl) - f(N0)) * .85
        else: wr = right[0]; Er = wr + unit(ER - wr) * .55; rr = free_hand(wr, Er, *right[1:]); rf = rf if rf is not CLAW else OPEN
        return spec(wl, Q @ RLm, wr, rr, El, Er, lf, rf, sp, {"string": (I3, RLm.T @ (Nl - N0)), "arrow": (RLm.T @ rot_between(aA, Rest - Nl) @ RLm,)})
    E = euler; idle = P(0, I3, v(0, .004, 0)); breathe = P(0, I3, v(0, -.004, 0)); low = P(0, I3, v(0, -.42, 0))
    call_a, call_b = (at(.34, -.50, .52), 24, -60), (at(.50, -.22, .72), 8, -80)  # the whistle: right hand raised, then flung out; (wrist, finger lift, roll)
    skills = {
        "primary": (P(1.0), P(-.06, I3, v(0, .01, -.03)), P(0)),
        "secondary": (P(.62, I3, v(.01, .015, .02)), P(-.06, I3, v(0, .01, -.03)), P(0)),
        "ability_0": (P(1.0, I3, v(0, .02, 0)), P(-.06, I3, v(0, .03, -.03)), P(0)),
        "ability_1": (P(0, I3, Z3, FIST, OPEN, 13, call_a), P(0, E(0, 4, 0), v(-.01, .01, -.02), FIST, OPEN, 13, call_b), P(0)),
        "ability_2": (P(0, I3, v(0, -.14, 0)), P(0, I3, v(0, .12, 0)), P(0)),
        "ability_3": (P(1.0, I3, v(0, .12, 0)), P(-.06, I3, v(0, .13, -.03)), P(0)),
    }
    extras = {
        "sprint": (.7, True, [(0, P(0, I3, v(0, -.05, .04))), (.5, P(0, I3, v(0, -.07, .07))), (1, P(0, I3, v(0, -.05, .04)))]),
        "inspect": (3, False, [(0, idle), (1 / 3, P(.2, E(0, -14, 6), v(.10, .08, 0))), (2 / 3, P(.2, E(0, 12, -4), v(-.06, .06, 0))), (1, idle)]),
        "hurt": (.4, False, [(0, idle), (.45, P(0, I3, v(0, 0, .08))), (1, idle)]),
        "interact": (.8, False, [(0, idle), (.5, P(0, I3, v(.10, -.22, 0))), (1, idle)]),
        "victory": (2, False, [(0, idle), (.4, P(-.06, I3, v(0, .14, 0))), (.8, P(-.06, I3, v(0, .14, 0))), (1, idle)]),
    }
    conv = converter(hl, hr); clips = emit(rig, conv, idle, breathe, low, skills, extras)
    mk = lambda p: (lambda s: carry(p, (WL, RLm), (s["wl"], s["rl"])))
    LAYOUT["huntsman"] = dict(clips=clips, profL=profL, profR=profR, tris=getattr(m, "tris", None), mats=getattr(m, "mats", {}), marker_clips=("primary", "secondary", "ability_1"),
                              idle_points={"bow grip": B, "bow top tip": tu, "bow bottom tip": td, "nock idle": N0, "nock full draw": N1, "arrow tip": tipA, "left wrist": WL, "right wrist": WR0},
                              markers={"top tip": mk(tu), "bottom tip": mk(td), "arrow tip": mk(tipA), "bow grip": mk(B)})
    m.bake_ao(.12, 14, .8, ground=False)
    return m, rig, {"muzzle": "string"}



# ----------------------------------------------------------------------------------------------------- the Scarecrow
BURLAP = (.70, .56, .36); OCHRE = (.80, .56, .30); PATCH_T = ((.46, .30, .18), (.52, .40, .24), (.36, .38, .26)); STRAW_T = (1.0, .74, .42); TWIG = (.56, .40, .28)
CROW = (.09, .09, .11); BONE_T = (1.30, 1.24, 1.08); PUMPKIN = (1.55, .78, .24); BECKON = {"index": (8, 26, 18), "middle": (14, 34, 22), "ring": (22, 40, 26), "pinky": (26, 44, 28), "thumb": (4, 12, 10)}


def patch(m, surf, a0, a1, z0, z1, bone, tint, n=3, border=(.30, .22, .14)):
    """A stitched cloth patch: a quilted grid on the sleeve with running stitches round its edge."""
    g = [[surf(a0 + (a1 - a0) * j / n, z0 + (z1 - z0) * i / n, .0035 + .0012 * ((i + j) % 2)) for j in range(n + 1)] for i in range(n + 1)]; P = np.array([q[0] for r in g for q in r]); N = np.array([q[1] for r in g for q in r]); F = []
    for i in range(n):
        for j in range(n): q = i * (n + 1) + j; F += [[q, q + 1, q + n + 1], [q + 1, q + n + 2, q + n + 1]]
    m.add(P, N, P[:, :2] * 8, orient(P, N, F), "finecloth", tint, bone=bone, solid=False)
    edge = [g[0][j] for j in range(n + 1)] + [g[i][n] for i in range(1, n + 1)] + [g[n][j] for j in range(n - 1, -1, -1)] + [g[i][0] for i in range(n - 1, -1, -1)]
    dashes(m, [(p + nn * .0015, nn) for p, nn in edge], bone, border, .0010, "finecloth", .009)


def scarecrow():
    m, rig = rig_base(); FOLLOW = .9; PIV = v(0, -.30, .10)
    # Layout: the right hand holds a crooked crow-perch staff rising to the upper right; the left hand is spread in a beckoning claw at the lower left.
    a = unit(v(.38, .54, -.75)); GR = at(.64, -.66, .55); dR = unit(v(.50, -.62, .50)); dL = unit(v(-.50, -.50, .70))
    Rr = hand_frame(a, "R", dR); WR = GR - Rr @ PALM; WL = at(-.56, -.52, .62); EL, ER = WL + .55 * dL, WR + .55 * dR
    profL = profR = [(.03, .062), (.06, .066), (.12, .070), (.22, .073), (.31, .076), (.40, .078)]
    hl = Hand(m, rig, "L", LW, "handL", BURLAP, STRAW_T, .92); hr = Hand(m, rig, "R", RW, "handR", BURLAP, STRAW_T, .92)
    for k, hnd in enumerate((hl, hr)): twigs(m, rig, hnd, TWIG, 31 + k)
    rg = rng(41)
    for side, hnd, bone, hb, at_ in (("L", hl, rig["armL"], rig["handL"], LW), ("R", hr, rig["armR"], rig["handR"], RW)):
        sleeve(m, at_, hb, CUFF, "finecloth", BURLAP, 24, .002)
        for z in (-.002, .014, .030): m.tube([at_ + v(math.sin(q) * .0385, math.cos(q) * .0365, z) for q in np.linspace(0, 6.283, 14)], .0026, 4, "straw", (.95, .72, .45) if z else (.8, .6, .38), bone=hb, caps=False)  # rope at the wrist
        for k in range(6): p = at_ + v(math.sin(k * 1.05) * .039, math.cos(k * 1.05) * .037, .012); m.tube([p, p + v(math.sin(k * 1.05) * .012, math.cos(k * 1.05) * .01, -.028 + rg.normal(0, .004))], [.0017, .0006], 4, "straw", (.95, .72, .45), bone=hb, caps=False)
        for q in range(7):  # stitched seams across the back of the glove
            for j in range(5):
                if q % 2: continue
                p, n = hnd.on_back(-.03 + q * .012, -.040 - j * .012, .0014); p = p + at_; m.tube([p, p + v(.0, 0, -.006)], .0010, 4, "finecloth", (.28, .20, .13), bone=hb, caps=False, solid=False)
        sleeve(m, at_, bone, [(.006, .040), (.024, .052), (.042, .064)], "straw", STRAW_T, 20, .003)  # straw packing in the mouth
        surf = sleeve(m, at_, bone, profL, "finecloth", OCHRE, 32, .005, 1.0)
        band(m, surf, .046, bone, "straw", (.95, .72, .45), .0065, 24, 0, 360, .003); band(m, surf, .060, bone, "straw", (.85, .64, .40), .0050, 24, 0, 360, .003)  # rope tied round the sleeve
        for k in range(14):  # straw bursting from the mouth
            ang = k * 360 / 14 + rg.uniform(-5, 5); p, n = surf(ang, .034, .0); tuft(m, p + n * .004, n * .5 + v(0, 0, -1), 3, rg.uniform(.05, .095), bone, STRAW_T, int(rg.integers(999)), .42, .0013)
        for a0, a1, z0, z1, tn in ((20, 90, .12, .19, 0), (200, 270, .17, .25, 1), (-80, -20, .26, .34, 2), (130, 190, .30, .37, 0)):
            patch(m, surf, a0, a1, z0, z1, bone, PATCH_T[tn])
        for aa in (150, 300):  # tears with straw pushed out
            p, n = surf(aa, .22, .003); tuft(m, p, n + v(0, 0, -.3), 9, .05, bone, STRAW_T, aa, .5, .0014)
            m.tube([p + unit(np.cross(n, v(0, 0, 1))) * -.012, p + unit(np.cross(n, v(0, 0, 1))) * .012], .0035, 4, "finecloth", (.12, .08, .05), bone=bone, caps=False, solid=False)
        for z0 in (.14, .27):
            band(m, surf, z0, bone, "fineleather", (.42, .27, .17), .0050, 32, 0, 360, .003); buckle(m, surf, -30, z0, bone, (1.2, .9, .45), .9)
    # A black feather charm tied to the left wrist.
    for k in range(4): d = unit(v(-.4 + k * .28, -1, .25)); m.card(LW + v(-.03, -.012, -.01) + d * .01, v(.010, 0, 0), d * (.060 - .006 * k), "leaf_single", CROW, normal=v(0, 0, 1), bend=.004, seg=2, base=True, bone=rig["handL"])
    # The staff, in idle-world coordinates on the right hand: crooked wood with a hook, a crow skull perched on the bend, a lantern pumpkin on a cord.
    t = Mesh(); t.bone = rig["handR"]; Sx = .97; xs = np.linspace(-.46, Sx, 22); p1 = unit(np.cross(a, UP)); p2 = np.cross(a, p1)
    c_ = v(-1, .25, 0) - a * (a @ v(-1, .25, 0)); c_ = unit(c_); Rk = .085; Cc = GR + a * Sx + Rk * c_
    shaft = [GR + a * x + p1 * .014 * math.sin(x * 6.1) + p2 * .012 * math.sin(x * 4.6) for x in xs]
    hook = [Cc + Rk * (-math.cos(f) * c_ + math.sin(f) * a) for f in np.linspace(.12, 3.85, 14)]
    path = shaft + hook; k0 = len(shaft); rad = np.concatenate([np.interp(xs, [-.46, 0, .6, Sx], [.0140, .0170, .0145, .0125]), np.linspace(.0120, .0070, len(hook))])
    t.tube(path, rad, 9, "finebark", TWIG, lump=.16, seed=7)
    for k in range(2):  # a vine twisting up the shaft
        ph = k * math.pi; vp = [GR + a * x + (p1 * math.cos(x * 17 + ph) + p2 * math.sin(x * 17 + ph)) * .0185 for x in np.linspace(.12, .92, 26)]
        t.tube(vp, .0055, 4, "finebark", np.array(TWIG) * (.7 if k else .85), caps=False)
    for x, sg in ((.30, 1), (.52, -1), (.75, 1)):  # side twigs with a dry leaf
        q0 = GR + a * x; d = unit(p1 * sg * .8 + a * .5 + p2 * .3); t.tube([q0, q0 + d * .03, q0 + d * .062], [.0058, .0036, .0010], 5, "finebark", TWIG, caps=False)
        t.card(q0 + d * .06, v(.026, 0, 0), unit(d + v(0, .2, .2)) * .05, "leaf_single", (1.35, .78, .30), normal=v(0, .2, 1), bend=.004, seg=2, base=True)
    for z0 in (-.075, -.04, -.005, .03, .065, .095):  # leather grip wrap, studded
        t.tube([GR + a * z0 + (p1 * math.cos(q) + p2 * math.sin(q)) * .0225 for q in np.linspace(0, 6.283, 11)], .0035, 4, "fineleather", (.44, .28, .18), caps=False)
    for k in range(6): t.ball(.0036, GR + a * (-.06 + k * .026) + (p1 * math.cos(k * 1.0) + p2 * math.sin(k * 1.0)) * .0235, "metal", (.62, .6, .6), 1)
    for x in (.84, .865, .89): rope(t, [GR + a * x + (p1 * math.cos(q) + p2 * math.sin(q)) * .0175 for q in np.linspace(0, 6.283, 11)], .0045, t.bone, (.95, .72, .45))
    tuft(t, GR + a * .885 + p1 * .016, p1 * .4 + a * .6, 10, .045, t.bone, STRAW_T, 5, .55, .0014)
    tuft(t, GR + a * .885 - p1 * .016, -p1 * .4 + a * .6, 8, .04, t.bone, STRAW_T, 6, .55, .0014)
    ap = hook[len(hook) // 2 - 1]; bd = unit(v(-.45, -.05, .9)); sk = ap + a * .017 - c_ * .0; t.ball(.0185, sk, "plaster", BONE_T, 2, squash=(1.0, 1.0, 1.15), rot=frame(bd, UP))  # skull
    t.tube([sk + bd * .010, sk + bd * .034 + v(0, -.003, 0), sk + bd * .060 + v(0, -.012, 0)], [.0105, .0072, .0012], 7, "plaster", BONE_T * np.array(.96), caps=False)
    ex = unit(np.cross(bd, UP))
    for sg in (1, -1): t.ball(.0062, sk + bd * .014 + ex * sg * .0125 + UP * .004, "finecloth", (.06, .05, .05), 1, squash=(1, 1, .7), rot=frame(bd, UP))
    t.tube([ap - bd * .004, ap + a * .008], .0120, 7, "finebark", TWIG * np.array(.8), caps=False)
    Pe = hook[-1]; cord = [Pe, Pe + v(.002, -.025, 0), Pe + v(0, -.055, 0)]; t.tube(cord, .0026, 4, "straw", (.9, .66, .4), caps=False)
    Pc = Pe + v(0, -.083, 0); t.ball(.030, Pc, "pumpkin", PUMPKIN, 2, squash=(1, .82, 1)); t.tube([Pc + v(0, .024, 0), Pc + v(.004, .038, 0)], .0045, 5, "finebark", (.40, .5, .2), caps=False)
    for sg in (-1, 1): t.ball(.0052, Pc + v(sg * .0105, .004, .0255), "glow", (1.5, 1.1, .35), 1, squash=(1, .8, .5))
    t.tube([Pc + v(-.011, -.010, .0268), Pc + v(0, -.0145, .0285), Pc + v(.011, -.010, .0268)], .0024, 4, "glow", (1.5, 1.1, .35), caps=False)
    for sg, L_ in ((-1, .07), (1, .055)): t.card(Pe + v(sg * .004, -.012, 0), v(.010, 0, 0), unit(v(sg * .3, -1, .1)) * L_, "leaf_single", CROW, normal=v(0, .2, 1), bend=.003, seg=2, base=True)
    fit(m, t, RW, WR, Rr, rig["handR"])
    # Poses: the staff moves as one with the right hand; the left hand is placed freely.
    def P(Q=I3, tr=Z3, trL=Z3, bend=26, roll=172, lf=BECKON, rf=FIST, sp=20):
        f = about(PIV, Q, tr); wr = f(GR) - Q @ Rr @ PALM; Er = ER + FOLLOW * (f(ER) - ER); wl = WL + trL; El = EL + FOLLOW * trL
        return spec(wl, free_hand(wl, El, bend, roll), wr, Q @ Rr, El, Er, lf, rf, sp)
    E = euler; idle = P(tr=v(0, .004, 0)); breathe = P(E(0, 0, 1), v(0, .010, .01), v(0, .006, 0)); low = P(E(0, 0, -30), v(.04, -.42, .02), v(0, -.36, 0))
    skills = {
        "primary": (P(tr=v(.02, 0, .04), trL=v(.06, .10, .14), bend=40, lf=CLAW, sp=8), P(tr=v(-.02, .02, -.06), trL=v(.10, .14, -.26), bend=10, lf=OPEN, sp=26), P(trL=v(.02, .02, -.04))),
        "secondary": (P(E(0, -12, 8), v(.05, .03, .02), v(.04, .06, .08), lf=CLAW, sp=8), P(E(0, 40, -14), v(-.04, -.05, -.08), v(.12, .02, -.10), bend=14, lf=CLAW), P(E(0, 12, -4), v(-.01, 0, -.02))),
        "ability_0": (P(E(-22, 0, -8), v(.02, .08, .0), v(.10, .18, .04), bend=40, lf=CLAW, sp=10), P(E(14, 0, 0), v(0, .02, -.10), v(.10, .12, -.24), bend=8, lf=OPEN, sp=28), P(tr=v(0, .01, -.02))),
        "ability_1": (P(E(-12, 0, 0), v(.04, .10, 0), v(.06, .12, .02), bend=36, lf=CLAW), P(E(16, 0, -8), v(0, -.12, -.12), v(.14, .04, -.16), bend=0, roll=120, lf=OPEN, sp=10), P(tr=v(0, -.06, -.04))),
        "ability_2": (P(tr=v(-.04, .02, .04), trL=v(.22, .06, .06), bend=40, lf=CLAW, sp=8), P(tr=v(.08, .02, .02), trL=v(-.14, .14, -.14), bend=0, lf=OPEN, sp=30), P(trL=v(-.04, .02, 0))),
        "ability_3": (P(E(-30, 0, -14), v(.02, .12, .02), v(.08, .22, .04), bend=40, lf=CLAW, sp=14), P(E(-14, 0, 10), v(-.02, .14, -.04), v(.08, .24, -.04), bend=38, lf=OPEN, sp=30), P(E(-30, 0, -14), v(.02, .12, .02), v(.08, .22, .04), bend=40, lf=CLAW, sp=14)),
    }
    extras = {
        "sprint": (.7, True, [(0, P(tr=v(0, -.05, .05), trL=v(0, -.03, .04))), (.5, P(E(0, 0, 4), v(0, -.07, .09), v(0, -.05, .06))), (1, P(tr=v(0, -.05, .05), trL=v(0, -.03, .04)))]),
        "inspect": (3, False, [(0, idle), (1 / 3, P(E(0, -30, 8), v(.10, .06, .04), v(.10, .10, .04))), (2 / 3, P(E(0, 32, -8), v(-.08, .04, 0), v(-.06, .06, -.04))), (1, idle)]),
        "hurt": (.4, False, [(0, idle), (.45, P(E(-12, 0, 0), v(0, .02, .10), v(.08, -.02, .02))), (1, idle)]),
        "interact": (.8, False, [(0, idle), (.5, P(E(24, 0, 0), v(.10, -.20, .0), v(-.04, -.10, -.08))), (1, idle)]),
        "victory": (2, False, [(0, idle), (.4, P(E(-16, 0, -6), v(0, .14, -.06), v(.02, .16, -.04))), (.8, P(E(-16, 0, -6), v(0, .14, -.06), v(.02, .16, -.04))), (1, idle)]),
    }
    conv = converter(hl, hr); clips = emit(rig, conv, idle, breathe, low, skills, extras)
    mk = lambda p: (lambda s: carry(p, (WR, Rr), (s["wr"], s["rr"])))
    LAYOUT["scarecrow"] = dict(clips=clips, profL=profL, profR=profR, EL=EL, ER=ER, tris=getattr(m, "tris", None), mats=getattr(m, "mats", {}), marker_clips=("secondary", "primary"),
                               idle_points={"right grip": GR, "staff crook top": hook[len(hook) // 2], "crook end": Pe, "pumpkin": Pc, "skull": sk, "right wrist": WR, "left wrist": WL},
                               markers={"crook": mk(hook[len(hook) // 2]), "pumpkin": mk(Pc), "right hand": mk(GR), "left wrist": lambda s: s["wl"]})
    m.bake_ao(.12, 14, .8, ground=False)
    return m, rig, {"muzzle": "handR"}


ASSETS = {"arms_reaper": reaper, "arms_huntsman": huntsman, "arms_scarecrow": scarecrow}

if __name__ == "__main__":
    import sys
    for fn in ASSETS.values(): fn()
    check(sys.argv[1:])
