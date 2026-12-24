"""Modelling library run inside Blender. Authoring space equals engine space: metres, Y up, front faces +Z.

A Mesh accumulates parts as numpy arrays with explicit normals, UVs in metres, a painted tint (RGB) and baked
occlusion (A). `export` writes a GLB with one primitive per material.
"""
import json, math, os, struct
import bmesh, bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

def rng(seed): return np.random.default_rng(abs(int(seed)))


def v(*a): return np.array(a, float)
def unit(a): a = np.asarray(a, float); return a / (np.linalg.norm(a, axis=-1, keepdims=True) + 1e-12)


def euler(x=0, y=0, z=0):
    """Degrees, applied X then Y then Z."""
    return np.array(Matrix.Rotation(math.radians(z), 3, "Z") @ Matrix.Rotation(math.radians(y), 3, "Y") @ Matrix.Rotation(math.radians(x), 3, "X"))


def frame(d, up=(0, 1, 0)):
    """Rotation whose Y axis is `d`."""
    d = unit(d); up = np.array(up, float)
    if abs(d @ up) > .97: up = v(0, 0, 1)
    x = unit(np.cross(d, up)); return np.stack([x, d, np.cross(x, d)], 1)


def shade(c, r, amt=.08): return np.clip(np.array(c) * (1 + r.normal(0, amt)) * (1 + r.normal(0, amt * .35, 3)), 0, 1.6)


class Mesh:
    def __init__(self):
        self.P, self.N, self.U, self.C, self.F, self.M, self.J, self.W = [], [], [], [], [], [], [], []
        self.n = 0; self.bone = 0; self.solid = []

    def add(self, p, n, uv, faces, mat, tint=(1, 1, 1), ao=1.0, bone=None, solid=True, joints=None, weights=None):
        p = np.asarray(p, float); k = len(p); c = np.ones((k, 4)); c[:, :3] = tint; c[:, 3] = ao
        self.P.append(p); self.N.append(unit(n)); self.U.append(np.asarray(uv, float)); self.C.append(c)
        f = np.asarray(faces, int) + self.n; self.F.append(f); self.M += [mat] * len(f); self.solid += [solid] * len(f)
        b = self.bone if bone is None else bone
        if joints is None: joints = np.tile([b, 0, 0, 0], (k, 1)); weights = np.tile([1., 0, 0, 0], (k, 1))
        self.J.append(joints); self.W.append(weights); self.n += k

    def merge(self, o, R=np.eye(3), T=(0, 0, 0), s=1.0, bone=None, tint=(1, 1, 1)):
        """Append another mesh transformed by p -> R (s p) + T."""
        s = np.ones(3) * s
        for i in range(len(o.P)):
            c = o.C[i].copy(); c[:, :3] *= tint; self.P.append((o.P[i] * s) @ R.T + T); self.N.append(unit((o.N[i] / s) @ R.T)); self.U.append(o.U[i]); self.C.append(c)
            self.J.append(o.J[i] if bone is None else np.tile([bone, 0, 0, 0], (len(c), 1))); self.W.append(o.W[i] if bone is None else np.tile([1., 0, 0, 0], (len(c), 1)))
        for f in o.F: self.F.append(f + self.n if np.linalg.det(R) * np.prod(s) > 0 else (f + self.n)[:, ::-1])
        self.M += o.M; self.solid += o.solid; self.n += o.n; return self

    def bm(self, bm, mat, tint, uv="box", smooth=False, scale=1.0, wob=0, seed=0, **kw):
        """Append a bmesh with box-projected UVs and either flat or auto-smoothed normals."""
        if wob:
            from mathutils import noise as mn
            for q in bm.verts: q.co += Vector(mn.noise_vector(q.co * 1.7 + Vector((seed * 3.1, seed * 1.7, 0)))) * wob
        bmesh.ops.triangulate(bm, faces=bm.faces[:]); bm.normal_update(); P, N, U, F = [], [], [], []
        for f in bm.faces:
            fn = f.normal; ax = max(range(3), key=lambda i: abs(fn[i])); tri = []
            for l in f.loops:
                co = l.vert.co; n = fn
                if smooth:
                    n = Vector((0, 0, 0))
                    for g in l.vert.link_faces:
                        if g.normal.dot(fn) > .5: n = n + g.normal * g.calc_area()
                P.append(co[:]); N.append(n[:] if n.length > 0 else fn[:]); tri.append(len(P) - 1)
                U.append({0: (co[2], co[1]), 1: (co[0], co[2]), 2: (co[0], co[1])}[ax])
            F.append(tri)
        U = np.array(U) * scale
        if uv == "along": U = U[:, ::1]
        self.add(P, N, U, F, mat, tint, **kw); bm.free()

    def box(self, size, at=(0, 0, 0), rot=np.eye(3), mat="wood", tint=(1, 1, 1), bevel=.03, wob=0, seed=0, cuts=0, taper=1.0, **kw):
        """Bevelled box centred on `at`. UVs are taken before rotation so grain follows the piece's longest axis (V)."""
        bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1.0)
        for q in bm.verts:
            k = taper if q.co.y > 0 else 1.0; q.co = Vector((q.co.x * size[0] * k, q.co.y * size[1], q.co.z * size[2] * k))
        if cuts: bmesh.ops.subdivide_edges(bm, edges=[e for e in bm.edges if e.calc_length() > max(size) * .5], cuts=cuts, use_grid_fill=True)
        if bevel: bmesh.ops.bevel(bm, geom=[e for e in bm.edges if e.calc_face_angle(0) > .5], offset=min(bevel, min(size) * .3), segments=1, affect="EDGES", profile=.6)
        t = Mesh(); t.bm(bm, mat, tint, wob=wob, seed=seed + at[0] * 7 + at[1] * 3, smooth=False, **kw); long = int(np.argmax(size))
        r = rng(int(abs(at[0] * 971 + at[1] * 577 + at[2] * 313 + seed * 77)) % 2 ** 31); off = r.random(2) * 3
        for i in range(len(t.U)):
            if long != 1:
                p, n = t.P[i], np.abs(t.N[i]); o = [a for a in range(3) if a != long]; side = np.stack([np.where(n[:, o[0]] > n[:, o[1]], p[:, o[1]], p[:, o[0]]), p[:, long]], 1)
                # End caps and the bevels round them face along the long axis: grain has no direction there, so they keep the box projection in
                # world metres (a constant V would smear them into stripes).
                t.U[i] = np.where((np.argmax(n, 1) == long)[:, None], t.U[i], side)
            t.U[i] = t.U[i] + off
        self.merge(t, np.asarray(rot), at); return self

    def beam(self, a, b, w, d=None, mat="wood", tint=(1, 1, 1), **kw):
        a, b = np.array(a, float), np.array(b, float); self.box((w, np.linalg.norm(b - a), d or w), (a + b) / 2, frame(b - a), mat, tint, **kw); return self

    def tube(self, path, radii, sides=8, mat="bark", tint=(1, 1, 1), twist=0.0, lump=0.0, seed=0, caps=True, vscale=1.0, oval=1.0, flute=0, **kw):
        """Smooth tube along a polyline with parallel-transported frames, optional lumps and flutes."""
        p = np.asarray(path, float); k = len(p); r = np.broadcast_to(np.asarray(radii, float), (k,)); t = unit(np.gradient(p, axis=0)); x = frame(t[0])[:, 0]; R = rng(seed); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        ph = R.random(4) * 6.28; P, U, tin = [], [], []
        for i in range(k):
            x = unit(x - t[i] * (x @ t[i])); y = np.cross(t[i], x); a = np.linspace(0, 2 * math.pi, sides + 1) + twist * L[i]
            rr = r[i] * (1 + lump * (.5 * np.sin(2 * a + ph[0] + L[i] * 3) + .35 * np.sin(3 * a + ph[1] - L[i] * 4) + .3 * np.sin(L[i] * 7 + ph[2])))
            if flute: rr = rr * (1 + .16 * np.cos(flute * a))
            P.append(p[i] + rr[:, None] * (np.cos(a)[:, None] * x + np.sin(a)[:, None] * y * oval)); circ = max(1, round(2 * math.pi * r.max() * 1.0)); U.append(np.stack([np.linspace(0, circ, sides + 1), np.full(sides + 1, L[i] * vscale)], 1))
        P = np.array(P); s = sides + 1; F = []
        du = np.roll(P[:, :-1], -1, 1) - np.roll(P[:, :-1], 1, 1); dv = np.gradient(P[:, :-1], axis=0); n = unit(np.cross(du, dv)); n = np.concatenate([n, n[:, :1]], 1)
        for i in range(k - 1):
            for j in range(sides): q = i * s + j; F += [[q, q + 1, q + s], [q + 1, q + s + 1, q + s]]
        c = tint if np.ndim(tint) == 1 else np.repeat(np.asarray(tint), s, 0); self.add(P.reshape(-1, 3), n.reshape(-1, 3), np.concatenate(U), F, mat, c, **kw)
        if caps:
            for e, sg in ((0, -1), (k - 1, 1)):
                if r[e] < .004: continue
                ring = P[e]; m = np.vstack([ring, ring.mean(0)]); cc = c if np.ndim(c) == 1 else c[0]; f = [[j, j + 1, s] if sg > 0 else [j + 1, j, s] for j in range(sides)]; self.add(m, np.tile(t[e] * sg, (s + 1, 1)), (m - p[e])[:, :2] + .5, f, mat, cc, **kw)
        return self

    def lathe(self, prof, sides=16, mat="stone", tint=(1, 1, 1), at=(0, 0, 0), rot=np.eye(3), lump=None, uscale=None, flat=False, **kw):
        """Revolve (radius, y) points about Y. `lump(angle, i)` multiplies the radius."""
        prof = np.asarray(prof, float); k = len(prof); a = np.linspace(0, 2 * math.pi, sides + 1); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(prof, axis=0), axis=1))]); m = lump or (lambda a, i: 1.0)
        P = np.array([np.stack([np.sin(a) * prof[i, 0] * m(a, i), np.full(sides + 1, prof[i, 1]), np.cos(a) * prof[i, 0] * m(a, i)], 1) for i in range(k)]); circ = uscale or max(1, round(2 * math.pi * prof[:, 0].max())); U = np.array([np.stack([np.linspace(0, circ, sides + 1), np.full(sides + 1, L[i])], 1) for i in range(k)])
        s = sides + 1; F = []
        for i in range(k - 1):
            for j in range(sides): q = i * s + j; F += [[q, q + 1, q + s], [q + 1, q + s + 1, q + s]]
        P, U, F = P.reshape(-1, 3), U.reshape(-1, 2), np.array(F); fn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]])
        if flat: P, U, N, F = P[F].reshape(-1, 3), U[F].reshape(-1, 2), np.repeat(fn, 3, 0), np.arange(len(F) * 3).reshape(-1, 3)
        else:
            N = np.zeros_like(P); [np.add.at(N, F[:, i], fn) for i in range(3)]; g = N.reshape(k, s, 3); g[:, 0] = g[:, -1] = g[:, 0] + g[:, -1]; N = g.reshape(-1, 3)
        c = tint if np.ndim(tint) == 1 else np.repeat(np.asarray(tint), s, 0); self.add(P @ np.asarray(rot).T + at, N @ np.asarray(rot).T, U, F, mat, c, **kw); return self

    def ball(self, r, at=(0, 0, 0), mat="stone", tint=(1, 1, 1), sub=2, wob=0, seed=0, squash=(1, 1, 1), rot=np.eye(3), smooth=True, **kw):
        bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=r)
        for q in bm.verts: q.co = Vector([q.co[i] * squash[i] for i in range(3)])
        t = Mesh(); t.bm(bm, mat, tint, smooth=smooth, wob=wob, seed=seed, **kw); self.merge(t, np.asarray(rot), at); return self

    def card(self, at, right, up, mat, tint=(1, 1, 1), ao=1.0, normal=None, uv=(0, 0, 1, 1), bend=0.0, seg=1, base=True, **kw):
        """Alpha card. `right` and `up` are full extents. `base`: `at` is the middle of the bottom edge, else the centre."""
        at, right, up = (np.asarray(q, float) for q in (at, right, up)); o = at - right / 2 - (0 if base else up / 2); nrm = unit(np.cross(right, up)); P, U, F, A = [], [], [], []
        for i in range(seg + 1):
            t = i / seg; off = nrm * bend * t * t
            P += [o + up * t + off, o + right + up * t + off]; U += [(uv[0], uv[3] + (uv[1] - uv[3]) * t), (uv[2], uv[3] + (uv[1] - uv[3]) * t)]; A += [ao if np.ndim(ao) == 0 else ao[0] + (ao[1] - ao[0]) * t] * 2
            if i: q = 2 * i - 2; F += [[q, q + 1, q + 2], [q + 1, q + 3, q + 2]]
        N = np.tile(nrm if normal is None else normal, (len(P), 1)) if normal is None or np.ndim(normal) == 1 else normal; c0 = len(self.C); self.add(P, N, U, F, mat, tint, solid=False, **kw); self.C[c0][:, 3] = A; return self

    def arrays(self):
        return [np.concatenate(a) for a in (self.P, self.N, self.U, self.C, self.F, self.J, self.W)]

    def bake_ao(self, dist=1.2, rays=20, strength=1.0, ground=True):
        """Multiply hemispherical occlusion into vertex alpha. Cards neither cast nor receive."""
        P, N, U, C, F, J, W = self.arrays(); sol = np.array(self.solid); fs = F[sol]
        polys = [tuple(int(i) for i in f) for f in fs]; pts = [tuple(p) for p in P]
        if ground: b = len(pts); e = 60; pts += [(-e, 0, -e), (e, 0, -e), (e, 0, e), (-e, 0, e)]; polys += [(b, b + 2, b + 1), (b, b + 3, b + 2)]
        tree = BVHTree.FromPolygons(pts, polys); r = rng(3); dirs = unit(r.normal(size=(rays, 3))); use = np.unique(fs); key = {}
        wide = np.zeros(len(P)); e = [np.linalg.norm(P[fs[:, a]] - P[fs[:, b]], axis=1) for a, b in ((0, 1), (1, 2), (2, 0))]; e = np.max(e, 0); [np.maximum.at(wide, fs[:, q], e) for q in range(3)]
        for i in use:
            if wide[i] > 1.6: C[i, 3] *= .88; continue  # corners of large panels sit inside trim and would shade the whole panel
            k = (tuple(np.round(P[i], 3)), tuple(np.round(N[i], 1)))
            if k not in key:
                h = 0.0
                for d in dirs:
                    d = unit(d + N[i] * 1.02); hit = tree.ray_cast(Vector(P[i] + N[i] * .012), Vector(d), dist)
                    if hit[0] is not None: h += 1 - hit[3] / dist * .6
                key[k] = 1 - strength * h / rays
            C[i, 3] *= max(key[k], .3)
        self.P, self.N, self.U, self.C, self.F, self.J, self.W = [P], [N], [U], [C], [F], [J], [W]; return self

    def paint(self, fn):
        """fn(P, N) -> multiplier array (n,3) applied to the tint."""
        for i in range(len(self.P)): self.C[i][:, :3] *= fn(self.P[i], self.N[i])
        return self


def dirt_gradient(h=.8, c=(.72, .62, .52)):
    """Ground splash: darker and browner toward the base."""
    return lambda P, N: 1 - (1 - np.array(c)) * np.clip(1 - P[:, 1:2] / h, 0, 1) ** 1.5


class Rig:
    """Joint hierarchy plus clips. Bind pose has no rotation, so a joint's local frame is axis-aligned at its head."""

    def __init__(self): self.names, self.parent, self.head, self.clips = [], [], [], {}

    def bone(self, name, head, parent=None):
        self.names.append(name); self.parent.append(self.names.index(parent) if parent else -1); self.head.append(np.array(head, float)); return len(self.names) - 1

    def __getitem__(self, n): return self.names.index(n)

    def clip(self, name, length, keys, loop=False):
        """keys: {bone: [(t, (rx, ry, rz) degrees or a 3x3 matrix[, (dx, dy, dz)[, scale]])]}; missing bones stay in bind pose."""
        self.clips[name] = (length, keys, loop)


def export(path, mesh, rig=None, extras=None):
    P, N, U, C, F, J, W = mesh.arrays(); mats = sorted(set(mesh.M)); M = np.array([mats.index(m) for m in mesh.M]); buf = bytearray(); views, acc = [], []

    def put(a, ct, ty, target=None, mm=False):
        while len(buf) % 4: buf.append(0)
        views.append({"buffer": 0, "byteOffset": len(buf), "byteLength": a.nbytes, **({"target": target} if target else {})}); buf.extend(a.tobytes()); d = {"bufferView": len(views) - 1, "componentType": ct, "count": len(a), "type": ty}
        if a.dtype == np.uint8 and ty == "VEC4" and mm == "norm": d["normalized"] = True
        if mm is True: d["min"] = np.atleast_1d(a.min(0)).tolist(); d["max"] = np.atleast_1d(a.max(0)).tolist()
        acc.append(d); return len(acc) - 1

    bad = ~np.isfinite(P).all(1) | ~np.isfinite(N).all(1)
    if bad.any(): raise ValueError(f"{path}: {bad.sum()} non-finite vertices")
    prims = []
    for mi, m in enumerate(mats):
        f = F[M == mi]; a = P[f]; f = f[np.linalg.norm(np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]), axis=1) > 1e-10]
        if not len(f): continue
        row = np.round(np.concatenate([P, N, U, C, J, W], 1)[f.ravel()], 5).astype(np.float32); _, idx, inv = np.unique(row, axis=0, return_index=True, return_inverse=True); src = f.ravel()[idx]
        at = {"POSITION": put(P[src].astype("<f4"), 5126, "VEC3", 34962, True), "NORMAL": put(N[src].astype("<f4"), 5126, "VEC3", 34962), "TEXCOORD_0": put(U[src].astype("<f4"), 5126, "VEC2", 34962), "COLOR_0": put((np.clip(C[src] / [1.6, 1.6, 1.6, 1], 0, 1) * 255 + .5).astype(np.uint8), 5121, "VEC4", 34962, "norm")}
        if rig: at["JOINTS_0"] = put(J[src].astype(np.uint8), 5121, "VEC4", 34962); at["WEIGHTS_0"] = put(W[src].astype("<f4"), 5126, "VEC4", 34962)
        prims.append({"attributes": at, "indices": put(inv.ravel().astype("<u4"), 5125, "SCALAR", 34963), "material": mi})
    g = {"asset": {"version": "2.0", "generator": "permanent-autumn pb.py"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"name": os.path.basename(path)[:-4], "mesh": 0}], "meshes": [{"primitives": prims, "extras": extras or {}}], "materials": [{"name": m} for m in mats]}
    if rig:
        k = len(rig.names); base = 1; g["nodes"][0]["skin"] = 0
        for i in range(k):
            h = rig.head[i] - (rig.head[rig.parent[i]] if rig.parent[i] >= 0 else 0); n = {"name": rig.names[i], "translation": h.tolist()}; ch = [base + j for j in range(k) if rig.parent[j] == i]
            if ch: n["children"] = ch
            g["nodes"].append(n)
        g["scenes"][0]["nodes"] += [base + i for i in range(k) if rig.parent[i] < 0]; ib = np.tile(np.eye(4), (k, 1, 1)); ib[:, 3, :3] = -np.array(rig.head); g["skins"] = [{"joints": [base + i for i in range(k)], "inverseBindMatrices": put(ib.reshape(k, 16).astype("<f4"), 5126, "MAT4")}]; g["animations"] = []
        for name, (length, keys, loop) in rig.clips.items():
            an = {"name": name, "channels": [], "samplers": [], "extras": {"loop": loop}}
            for b, ks in keys.items():
                i = rig[b]; ks = sorted(ks, key=lambda q: q[0]); T = np.array([q[0] * length for q in ks], "<f4")
                if len(T) == 1: T = np.array([0, length], "<f4"); ks = ks * 2
                ti = put(T, 5126, "SCALAR", None, True); qs = []
                for q in ks:
                    w = Matrix([list(r) for r in (q[1] if np.ndim(q[1]) == 2 else euler(*q[1]))]).to_quaternion(); w = np.array([w.x, w.y, w.z, w.w])
                    if qs and qs[-1] @ w < 0: w = -w
                    qs.append(w)
                def chan(path_, a, ty): an["samplers"].append({"input": ti, "output": put(np.array(a, "<f4"), 5126, ty), "interpolation": "LINEAR"}); an["channels"].append({"sampler": len(an["samplers"]) - 1, "target": {"node": base + i, "path": path_}})
                chan("rotation", qs, "VEC4"); h = np.array(g["nodes"][base + i]["translation"])
                if any(len(q) > 2 for q in ks): chan("translation", [h + np.array(q[2] if len(q) > 2 else (0, 0, 0)) for q in ks], "VEC3")
                if any(len(q) > 3 for q in ks): chan("scale", [np.ones(3) * (q[3] if len(q) > 3 else 1) for q in ks], "VEC3")
            g["animations"].append(an)
    while len(buf) % 4: buf.append(0)
    g.update(bufferViews=views, accessors=acc, buffers=[{"byteLength": len(buf)}]); js = json.dumps(g, separators=(",", ":")).encode(); js += b" " * (-len(js) % 4); os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f: f.write(struct.pack("<4sII", b"glTF", 2, 28 + len(js) + len(buf)) + struct.pack("<I4s", len(js), b"JSON") + js + struct.pack("<I4s", len(buf), b"BIN\0") + buf)
    print("BUILT", os.path.basename(path), "tris", len(F), "size", np.round(P.max(0) - P.min(0), 2).tolist(), flush=True)
