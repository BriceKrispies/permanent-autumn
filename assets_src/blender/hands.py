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

    def __init__(self, m, rig, side, at, parent, glove, skin, bare=.40, tint2=None):
        P, N, F = source(); F = F[P[F][:, :, 2].max(1) < .004]; sx = -1 if side == "R" else 1; self.side, self.at, self.rig = side, np.array(at, float), rig; self.sx = sx
        to = lambda p: (p - WRIST) * v(sx, -1, 1); y_at = lambda x, z: P[np.argsort((P[:, 0] - x) ** 2 + (P[:, 2] - z) ** 2)[:26], 1].mean(); self.joints = {}; W = np.zeros((len(P), 1 + 15)); W[:, 0] = 1; along = np.full(len(P), -1.0); best = np.full(len(P), 9.0); base = len(rig.names); q = P[:, [0, 2]]
        for d, (k, t) in enumerate(DIGITS.values()):
            k, t = np.array(k), np.array(t); ax = t - k; L = np.linalg.norm(ax); ax = ax / L; s = (q - k) @ ax / L; off = np.abs((q - k) @ v(-ax[1], ax[0])); near = off + np.clip(-s, 0, 9) * L; take = (off < .0135) & (s > -.12) & (near < best); best[take] = near[take]; along[take] = s[take]
            w = np.zeros((take.sum(), 16)); st = s[take]; r = lambda c: np.clip((st - c) / .16 + .5, 0, 1); r0, r1, r2 = r(CUTS[0]), r(CUTS[1]), r(CUTS[2]); w[:, 0] = 1 - r0; w[:, 1 + d * 3] = r0 - r1; w[:, 2 + d * 3] = r1 - r2; w[:, 3 + d * 3] = r2; W[take] = w
        for d, (name, (k, t)) in enumerate(DIGITS.items()):
            k, t = np.array(k), np.array(t); par = parent
            for i, c in enumerate(CUTS): p = k + (t - k) * c; h = to(v(p[0], y_at(*p), p[1])); b = f"{name}{i}{side}"; rig.bone(b, self.at + h, par); self.joints[b] = h; par = b
            d2 = to(v(t[0], y_at(*t), t[1])) - self.joints[f"{name}0{side}"]; self.joints[f"{name}_dir"] = unit(d2)
        hand = rig[parent]; ids = np.array([hand] + [base + i for i in range(15)]); order = np.argsort(-W, 1)[:, :4]; w4 = np.take_along_axis(W, order, 1); w4 /= w4.sum(1, keepdims=True); j4 = ids[order]
        gloved = along < bare; X, NN = to(P), N * v(sx, -1, 1); edge = np.clip((bare - along) / .06, 0, 1) * gloved; X = X + NN * (edge * .0022)[:, None]; self.P, self.N, self.F = X, NN, F if sx < 0 else F[:, ::-1]
        g = gloved[self.F].all(1); col_ = np.tile(np.array(skin, float), (len(P), 1)); tipk = np.clip((along - .72) / .28, 0, 1)[:, None]; col_ *= 1 + tipk * (v(1.06, .84, .80) - 1); gl = np.tile(np.array(glove, float), (len(P), 1)); rim = np.exp(-((along - bare + .07) / .035) ** 2)[:, None]; gl *= 1 - .35 * rim
        uv = np.stack([X[:, 0], X[:, 2]], 1); w = np.where(np.abs(NN[:, 0]) > .7); uv[w] = np.stack([X[w][:, 1], X[w][:, 2]], 1)
        for sel, mat, c in ((g, "fineleather", gl), (~g, "skin", col_)): m.add(X + self.at, NN, uv, self.F[sel], mat, c, joints=j4, weights=w4)
        self.tree = BVHTree.FromPolygons([tuple(p) for p in X], [tuple(int(i) for i in f) for f in self.F]); self.bone = hand
        for name in ("index", "middle", "ring", "pinky", "thumb"): # nails
            kd = np.array(DIGITS[name]); t = kd[0] + (kd[1] - kd[0]) * .945; c = to(v(t[0], 0, t[1])); up = v(0, 1, 0) if name != "thumb" else unit(v(-sx * -.35, .85, 0)); hit = self.tree.ray_cast(Vector(c + up * .08), Vector(-up), .2)
            if hit[0]: m.ball(.0052 if name != "pinky" else .0042, np.array(hit[0]) - np.array(hit[1]) * .0016 + self.at, "skin", np.array(skin) * v(1.06, .98, .98), 2, squash=(1, .5, 1.35), rot=frame(np.array(hit[1]), self.joints[f"{name}_dir"]), bone=rig[f"{name}2{side}"])

    def on_back(self, x, z, lift=.001):
        """Point and normal of the back of the hand over canonical (x, z), x measured toward the thumb."""
        h = self.tree.ray_cast(Vector((x * self.sx, .1, z)), Vector((0, -1, 0)), .2); return (np.array(h[0]) + np.array(h[1]) * lift, np.array(h[1])) if h[0] else (v(x * self.sx, .02, z), v(0, 1, 0))

    def curl(self, amounts, spread=0.0, twist=0.0):
        """Joint rotations closing the fingers. amounts: {digit: (knuckle, middle, tip) degrees} toward the palm."""
        out = {}
        for d, a in amounts.items():
            ax = unit(np.cross(self.joints[f"{d}_dir"], v(0, 1, 0))) if d != "thumb" else unit(np.cross(self.joints["thumb_dir"], unit(v(self.sx * -.55, .75, 0))))
            for i in range(3):
                R = np.array(Matrix.Rotation(math.radians(-a[i]), 3, Vector(ax)))
                if i == 0 and spread: R = euler(0, spread * {"index": -1, "middle": -.3, "ring": .4, "pinky": 1.2, "thumb": -1.5}[d] * self.sx, 0) @ R
                out[f"{d}{i}{self.side}"] = R
        return out


FIST = {"index": (74, 78, 42), "middle": (80, 80, 45), "ring": (84, 80, 45), "pinky": (86, 78, 45), "thumb": (24, 38, 30)}
OPEN = {"index": (-10, 6, 5), "middle": (-2, 12, 8), "ring": (4, 14, 10), "pinky": (-4, 14, 10), "thumb": (-4, 4, 6)}
CLAW = {"index": (18, 40, 26), "middle": (24, 42, 28), "ring": (28, 44, 30), "pinky": (26, 46, 30), "thumb": (12, 24, 20)}
