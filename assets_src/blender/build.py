"""blender -b --factory-startup --python build.py -- <module> <outdir> [name-prefix...]"""
import importlib, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pb
a = sys.argv[sys.argv.index("--") + 1:]; mod = importlib.import_module(a[0])
for name, fn in mod.ASSETS.items():
    if a[2:] and not any(name.startswith(p) for p in a[2:]): continue
    r = fn(); m, rig, extra = (*r, None)[:3] if isinstance(r, tuple) else (r, None, None); pb.export(os.path.join(a[1], name + ".glb"), m, rig, extra)
