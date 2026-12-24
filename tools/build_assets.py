"""Build every model whose source changed. python tools/build_assets.py [module[:prefix,prefix]]... [--all]

Each module runs in its own Blender, a few at a time. PA_BLENDER overrides the Blender executable.
"""
import glob, hashlib, json, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); SRC = os.path.join(ROOT, "assets_src", "blender"); OUT = os.path.join(ROOT, "assets", "models"); STAMP = os.path.join(ROOT, "target", "asset-stamps.json")
BLENDER = os.environ.get("PA_BLENDER") or next(iter(p for p in glob.glob(os.path.expanduser("~/tools/blender-4.5*/blender*")) if os.path.basename(p) in ("blender", "blender.exe")), "blender")
JOBS = {"bellweather": [["bw_house", "bw_t"], ["bw_ba", "bw_w", "bw_f"], ["bw_be", "bw_br", "bw_bu", "bw_g", "bw_l", "bw_p", "bw_q", "bw_s"]], "last_orchard": [["lo_colossus", "lo_w", "lo_s"], ["lo_f", "lo_root", "lo_l"], ["lo_m", "lo_b", "lo_a", "lo_i"]], "abbey": [["ha_chapel", "ha_library"], ["ha_tower", "ha_a", "ha_bu", "ha_s"], ["ha_br", "ha_o", "ha_d", "ha_g", "ha_m"]], "creatures_beasts": [["winter"], ["animated"], ["frost"]], "arms": [["arms_witch"]], "creatures": [["straw_scarecrow"], ["pumpkin_crawler"]], "buildings": [["windmill"], ["cottage", "well"], ["barn", "bridge", "cart", "signpost"], ["wall", "terrace", "fence", "crate", "barrel", "hay", "mill_"]], "nature": [["tree_red"], ["tree_gold", "tree_orange"], ["tree_hero"], ["tree_scarlet", "conifer", "shrub", "grass", "wheat", "reeds", "flowers", "fern", "rock", "pumpkin", "mushroom", "leafpile", "ivy"]]}

# The lists only share out the work: a last job takes whatever no list names.
JOBS = {m: jobs + [["-", *(p for j in jobs for p in j)]] for m, jobs in JOBS.items()}

def run(job):
    mod, pre = job; t = time.time(); r = subprocess.run([BLENDER, "-b", "--factory-startup", "--python-exit-code", "3", "--python", os.path.join(SRC, "build.py"), "--", mod, OUT, *pre], capture_output=True, text=True); lines = [l for l in r.stdout.splitlines() if l.startswith("BUILT")]
    print("\n".join(lines) or "", f"\n[{mod} {' '.join(pre)}] {time.time() - t:.1f}s exit {r.returncode}", flush=True)
    if r.returncode: print(r.stdout[-1500:], r.stderr[-3000:])
    return r.returncode == 0


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]; mods = sorted(os.path.basename(p)[:-3] for p in glob.glob(SRC + "/*.py") if os.path.basename(p) not in ("pb.py", "build.py", "hands.py", "kit.py")); lib = open(SRC + "/pb.py", "rb").read() + open(SRC + "/kit.py", "rb").read(); stamps = json.load(open(STAMP)) if os.path.exists(STAMP) else {}; jobs, mark = [], {}
    for a in args or mods:
        m, _, pre = a.partition(":"); h = hashlib.sha256(lib + open(f"{SRC}/{m}.py", "rb").read()).hexdigest()
        if pre: jobs.append((m, pre.split(","))); continue
        if args or "--all" in sys.argv or stamps.get(m) != h: jobs += [(m, p) for p in JOBS.get(m, [[]])]; mark[m] = h
    with ThreadPoolExecutor(4) as ex: ok = all(list(ex.map(run, jobs)))
    if ok: stamps.update(mark); os.makedirs(os.path.dirname(STAMP), exist_ok=True); json.dump(stamps, open(STAMP, "w"), indent=1)
    sys.exit(0 if ok else 1)


if __name__ == "__main__": main()
