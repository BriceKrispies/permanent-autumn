"""Gathers the licence texts of every library that ends up in the game.

    python tools/licences.py        writes assets/licenses/libraries.txt
"""
import json, re, subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    seen, texts = {}, {}
    for target in ("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "wasm32-unknown-unknown"):
        meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target],
                                         cwd=ROOT, check=True, capture_output=True).stdout)
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        packages = {p["id"]: p for p in meta["packages"]}
        todo = [p["id"] for p in meta["packages"] if p["name"] == "pa_game"]
        done = set()
        while todo:
            i = todo.pop()
            if i in done:
                continue
            done.add(i)
            todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
        for i in done:
            p = packages[i]
            if p["source"]:
                seen[p["name"], p["version"]] = p
    out = ["Libraries used by Permanent Autumn, with their licences.", ""]
    for (name, version), p in sorted(seen.items()):
        out.append(f"{name} {version}: {p['license'] or 'see its text'}  {p['repository'] or ''}")
        for f in sorted(Path(p["manifest_path"]).parent.iterdir()):
            if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|notice|unlicense)", f.name):
                text = "\n".join(l.rstrip() for l in f.read_text("utf8", "replace").strip().splitlines())
                texts.setdefault(text, []).append(f"{name} {version}")
    for text, users in texts.items():
        out += ["", "=" * 78, ", ".join(users), "=" * 78, "", text]
    (ROOT / "assets/licenses/libraries.txt").write_text("\n".join(out) + "\n", "utf8", newline="\n")
    print(len(seen), "libraries,", len(texts), "texts")


main()
