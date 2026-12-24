"""First-person hands made from the CC0 'Hand - Realistic' base mesh (Blender Studio Human Base Meshes).

Canonical hand space: wrist at the origin, fingers along -Z, back of the hand +Y. A right hand has its thumb at -X.
"""
import glob, os
from pb import *

SOURCE = os.environ.get("PA_HAND_BLEND") or next(iter(glob.glob(os.path.expanduser("~/tools/human-base-meshes/extracted/*/human_base_meshes_bundle.blend"))), "")
WRIST = v(.0033, .002, -.004)
# Knuckle and tip of each digit in the source's (x, z).
DIGITS = {"thumb": ((.030, -.028), (.0916, -.1105)), "index": ((.0335, -.108), (.0538, -.1866)), "middle": ((.0107, -.114), (.0188, -.2021)), "ring": ((-.0136, -.111), (-.0129, -.1914)), "pinky": ((-.0325, -.104), (-.0506, -.1644))}
CUTS = (0, .46, .74)
# Which way each nail faces in canonical space, x toward the thumb; read off the source mesh.
NAIL = {"thumb": v(.567, .707, .423), "index": v(.30, .95, 0), "middle": v(.10, .99, 0), "ring": v(-.06, .99, 0), "pinky": v(-.2, .97, 0)}
_cache = {}


def source():
    if "p" not in _cache:
        with bpy.data.libraries.load(SOURCE) as (s, d): d.objects = [n for n in s.objects if n.split() == ["Hand", "-", "Realistic"]]
        o = d.objects[0]; bpy.context.scene.collection.objects.link(o)
        for m in o.modifiers: m.levels = min(1, m.total_levels)
        e = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); e.calc_loop_triangles(); _cache["p"] = np.array([q.co[:] for q in e.vertices]); _cache["n"] = np.array([q.normal[:] for q in e.vertices]); _cache["f"] = np.array([t.vertices[:] for t in e.loop_triangles])
    return _cache["p"], _cache["n"], _cache["f"]


class Hand:
    """Adds a gloved hand, bound to new finger bones, to a mesh and rig."""

    def __init__(self, m, rig, side, at, parent, glove, skin, bare=.40, tint2=None, nails=None):
        P, N, F = source(); F = F[P[F][:, :, 2].max(1) < .004]; sx = -1 if side == "R" else 1; self.side, self.at, self.rig = side, np.array(at, float), rig; self.sx = sx
        to = lambda p: (p - WRIST) * v(sx, -1, 1); y_at = lambda x, z: P[np.argsort((P[:, 0] - x) ** 2 + (P[:, 2] - z) ** 2)[:26], 1].mean(); self.joints = {}; W = np.zeros((len(P), 1 + 15)); W[:, 0] = 1; along = np.full(len(P), -1.0); best = np.full(len(P), 9.0); base = len(rig.names); q = P[:, [0, 2]]
        for d, (k, t) in enumerate(DIGITS.values()):
            k, t = np.array(k), np.array(t); ax = t - k; L = np.linalg.norm(ax); ax = ax / L; s = (q - k) @ ax / L; side_ = (q - k) @ v(-ax[1], ax[0]); off = np.abs(side_)
            # The thumb is thicker than a finger, and widest where it leaves the palm.
            wide = np.where(side_ > 0, .024, .0135 + .0085 * np.clip(1 - np.abs(s - .42) / .26, 0, 1)) if d == 0 else .0135; near = off + np.clip(-s, 0, 9) * L; take = (off < wide) & (s > -.12) & (near < best); best[take] = near[take]; along[take] = s[take]
            w = np.zeros((take.sum(), 16)); st = s[take]; r = lambda c: np.clip((st - c) / .16 + .5, 0, 1); r0, r1, r2 = r(CUTS[0]), r(CUTS[1]), r(CUTS[2]); w[:, 0] = 1 - r0; w[:, 1 + d * 3] = r0 - r1; w[:, 2 + d * 3] = r1 - r2; w[:, 3 + d * 3] = r2; W[take] = w
        # Flesh near the knuckles follows both the palm and the digit; a sharp border there stretches into flat facets.
        E = np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]); E = np.concatenate([E, E[:, ::-1]]); count = np.bincount(E[:, 0], minlength=len(P))[:, None]; soft = np.clip((.45 - along) / .2, 0, 1)[:, None] * .6
        for _ in range(7):
            S = np.zeros_like(W); np.add.at(S, E[:, 0], W[E[:, 1]]); W = W + (S / np.maximum(count, 1) - W) * soft
        for d, (name, (k, t)) in enumerate(DIGITS.items()):
            k, t = np.array(k), np.array(t); par = parent
            for i, c in enumerate(CUTS): p = k + (t - k) * c; h = to(v(p[0], y_at(*p), p[1])); b = f"{name}{i}{side}"; rig.bone(b, self.at + h, par); self.joints[b] = h; par = b
            d2 = to(v(t[0], y_at(*t), t[1])) - self.joints[f"{name}0{side}"]; self.joints[f"{name}_dir"] = unit(d2)
        hand = rig[parent]; ids = np.array([hand] + [base + i for i in range(15)]); order = np.argsort(-W, 1)[:, :4]; w4 = np.take_along_axis(W, order, 1); w4 /= w4.sum(1, keepdims=True); j4 = ids[order]
        # The glove's thumb hole sits where the thumb is a clean tube; lower down its edge would run ragged across the ball of the thumb.
        on_thumb = W[:, 1:4].sum(1) > .5; along = np.where(on_thumb & (along >= 0), along - .17, along)
        gloved = along < bare; X, NN = to(P), N * v(sx, -1, 1); edge = np.clip((bare - along) / .06, 0, 1) * gloved; X = X + NN * (edge * .0022)[:, None]; self.P, self.N, self.F = X, NN, F if sx < 0 else F[:, ::-1]
        g = gloved[self.F].all(1); col_ = np.tile(np.array(skin, float), (len(P), 1)); tipk = np.clip((along - .72) / .28, 0, 1)[:, None]; col_ *= 1 + tipk * (v(1.06, .84, .80) - 1); gl = np.tile(np.array(glove, float), (len(P), 1)); rim = np.exp(-((along - bare + .07) / .035) ** 2)[:, None]; gl *= 1 - .35 * rim
        uv = np.stack([X[:, 0], X[:, 2]], 1); w = np.where(np.abs(NN[:, 0]) > .7); uv[w] = np.stack([X[w][:, 1], X[w][:, 2]], 1)
        for sel, mat, c in ((g, "fineleather", gl), (~g, "skin", col_)): m.add(X + self.at, NN, uv, self.F[sel], mat, c, joints=j4, weights=w4)
        self.tree = BVHTree.FromPolygons([tuple(p) for p in X], [tuple(int(i) for i in f) for f in self.F]); self.bone = hand
        for name in DIGITS: self.nail(m, name, np.array(nails if nails is not None else np.array(skin) * v(1.06, .98, .98)), y_at, to)

    def nail(self, m, name, tint, y_at, to):
        """A nail plate laid on the surface of the last joint, facing the way that digit's nail faces."""
        k, t = (np.array(q) for q in DIGITS[name]); p = k + (t - k) * .915; c = to(v(p[0], y_at(*p), p[1])); up = unit(v(self.sx, 1, 1) * NAIL[name]); d = self.joints[f"{name}_dir"]; d = unit(d - up * (d @ up)); e = np.cross(d, up)
        w, l = {"thumb": (.0070, .0088), "pinky": (.0044, .0066)}.get(name, (.0054, .0080)); n = 9; g = np.linspace(-1, 1, n); X, NN = [], []
        for a in g:
            for b in g:
                x, y = b * math.sqrt(1 - a * a * .42), a * math.sqrt(1 - b * b * .30); h = self.tree.ray_cast(Vector(c + e * x * w + d * y * l + up * .05), Vector(-up), .1)
                q, f = (np.array(h[0]), np.array(h[1])) if h[0] else (c + e * x * w + d * y * l, up); f = unit(f + up); X.append(q + f * (.0009 if max(abs(a), abs(b)) < .99 else -.0004)); NN.append(f)
        F = np.array([q for i in range(n - 1) for j in range(n - 1) for q in ([i * n + j, i * n + j + 1, i * n + j + n], [i * n + j + 1, i * n + j + n + 1, i * n + j + n])]); X, NN = np.array(X), np.array(NN); fn = np.cross(X[F[0, 1]] - X[F[0, 0]], X[F[0, 2]] - X[F[0, 0]])
        m.add(X + self.at, NN, X[:, [0, 2]], F if fn @ up > 0 else F[:, ::-1], "skin", tint, bone=self.rig[f"{name}2{self.side}"])

    def on_back(self, x, z, lift=.001):
        """Point and normal of the back of the hand over canonical (x, z), x measured toward the thumb."""
        h = self.tree.ray_cast(Vector((x * self.sx, .1, z)), Vector((0, -1, 0)), .2); return (np.array(h[0]) + np.array(h[1]) * lift, np.array(h[1])) if h[0] else (v(x * self.sx, .02, z), v(0, 1, 0))

    def curl(self, amounts, spread=0.0, twist=0.0):
        """Joint rotations closing the fingers. amounts: {digit: (knuckle, middle, tip) degrees} toward the palm."""
        out = {}
        for d, a in amounts.items():
            if isinstance(a[0], np.ndarray): out.update({f"{d}{i}{self.side}": q for i, q in enumerate(a)}); continue
            ax = unit(np.cross(self.joints[f"{d}_dir"], v(0, 1, 0))) if d != "thumb" else unit(np.cross(self.joints["thumb_dir"], unit(v(self.sx * -.55, .75, 0))))
            for i in range(3):
                R = np.array(Matrix.Rotation(math.radians(-a[i]), 3, Vector(ax)))
                if i == 0 and spread: R = euler(0, spread * {"index": -1, "middle": -.3, "ring": .4, "pinky": 1.2, "thumb": -1.5}[d] * self.sx, 0) @ R
                out[f"{d}{i}{self.side}"] = R
        return out

    def palm(self, x, z):
        """The palm's surface under canonical (x, z), x measured toward the thumb."""
        h = self.tree.ray_cast(Vector((x * self.sx, -.12, z)), Vector((0, 1, 0)), .2); return np.array(h[0])

    def grasp(self, center, axis, radius, flesh=.0085):
        """Finger angles for `curl` that close every digit round a shaft: each segment turns until its flesh meets the shaft."""
        center, axis, out = np.array(center, float), unit(np.array(axis, float)), {}
        gap = lambda p: np.linalg.norm((p - center) - axis * ((p - center) @ axis)) - radius - flesh
        for d, (k, t) in DIGITS.items():
            if d == "thumb": continue
            J = [self.joints[f"{d}{i}{self.side}"] for i in range(3)]; tip = J[0] + self.joints[f"{d}_dir"] * np.linalg.norm(np.array(t) - np.array(k)); J.append(tip)
            ax = unit(np.cross(self.joints[f"{d}_dir"], v(0, 1, 0))) 
            turn, at, angles = np.eye(3), J[0], []
            for i, most in enumerate((95, 108, 80)):
                seg, best = J[i + 1] - J[i], most
                for q in np.arange(0, most + 1, 1.0):
                    B = np.array(Matrix.Rotation(math.radians(-q), 3, Vector(ax))) @ turn; near = min(gap(at + B @ seg * u) for u in (.35, .6, .85, 1))
                    if near <= 0: best = q; break
                angles.append(best); turn = np.array(Matrix.Rotation(math.radians(-best), 3, Vector(ax))) @ turn; at = at + turn @ seg
            out[d] = tuple(float(q) for q in angles)
        out["thumb"] = self.oppose(center, axis, radius + flesh); return out

    def oppose(self, center, axis, reach):
        """Thumb joint rotations that lay it across the shaft on the side facing away from the palm, over the index finger."""
        a = axis * np.sign(axis[0] * self.sx * -1) * -1; J = [self.joints[f"thumb{i}{self.side}"] for i in range(3)]; J.append(J[0] + self.joints["thumb_dir"] * np.linalg.norm(np.array(DIGITS["thumb"][1]) - np.array(DIGITS["thumb"][0])))
        side = (J[0] - center) @ a; rim = lambda q, x: center + a * x + reach * (v(0, 0, 1) * math.cos(q) + v(0, -1, 0) * math.sin(q)); turn, at, out, nail = np.eye(3), J[0], [], unit(v(self.sx, 1, 1) * NAIL["thumb"])
        for i, most in enumerate((25, 60, 60)):
            seg = J[i + 1] - J[i]; L = np.linalg.norm(seg); x = side * (1 + .30 * (i + 1)); qs = np.radians(np.arange(-40, 200, 1.0)); d = np.array([np.linalg.norm(rim(q, x) - at) for q in qs]); near = int(d.argmin()); ok = np.nonzero(d[near:] >= L)[0]; q = qs[near + (ok[0] if len(ok) else 0)]
            way = unit(rim(q, x) - at); now = unit(turn @ seg); T = np.array(Vector(now).rotation_difference(Vector(way)).to_matrix()) @ turn
            mid = at + way * L / 2 - center; want = mid - a * (mid @ a); want = unit(want - way * (want @ way)); n = T @ nail; n = unit(n - way * (n @ way)); twist = math.degrees(math.atan2(np.cross(n, want) @ way, n @ want))
            T = np.array(Matrix.Rotation(math.radians(np.clip(twist, -most, most)), 3, Vector(way))) @ T; out.append(turn.T @ T); turn = T; at = at + T @ seg
        return tuple(out)


FIST = {"index": (74, 78, 42), "middle": (80, 80, 45), "ring": (84, 80, 45), "pinky": (86, 78, 45), "thumb": (24, 38, 30)}
OPEN = {"index": (-10, 6, 5), "middle": (-2, 12, 8), "ring": (4, 14, 10), "pinky": (-4, 14, 10), "thumb": (-4, 4, 6)}
CLAW = {"index": (18, 40, 26), "middle": (24, 42, 28), "ring": (28, 44, 30), "pinky": (26, 46, 30), "thumb": (12, 24, 20)}


def straighten(arm, hand, limit=12.0, share=.5):
    """Turns forearm and hand toward each other until the wrist bends at most `limit` degrees. share: the hand's part of the turn."""
    a, h = arm @ v(0, 0, 1), hand @ v(0, 0, 1); bend = math.degrees(math.acos(np.clip(a @ h, -1, 1))); over = bend - limit
    if over <= 0: return arm, hand
    ax = Vector(unit(np.cross(a, h))); turn = lambda q: np.array(Matrix.Rotation(math.radians(q), 3, ax)); return turn(over * (1 - share)) @ arm, turn(-over * share) @ hand
