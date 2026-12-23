"""Builds the browser version into a folder that any static web server can serve.

    python tools/build_web.py [folder]        default: target/web

Needs the wasm32-unknown-unknown target and a wasm-bindgen of the version in Cargo.lock, on the PATH or
installed with: cargo install wasm-bindgen-cli --version <version> --root target/tools
"""
import gzip, hashlib, os, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    out = Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/web").resolve()
    out.mkdir(parents=True, exist_ok=True)
    if any(out.iterdir()):
        sys.exit(f"{out} is not empty")
    # Messages in the program name source files: keep this computer's folders out of them.
    homes = {ROOT: "game", Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo"): "cargo",
             Path(os.environ.get("RUSTUP_HOME") or Path.home() / ".rustup"): "rustup", Path.home(): "home"}
    # The last match wins, so the longest path comes last.
    flags = ["-Ctarget-feature=+simd128"]
    flags += [f"--remap-path-prefix={a}={b}" for a, b in sorted(homes.items(), key=lambda x: len(str(x[0])))]
    # A compiler cache cannot start web-sys's very long command line on Windows.
    env = {**os.environ, "RUSTC_WRAPPER": "", "CARGO_BUILD_RUSTC_WRAPPER": "", "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)}
    target = ROOT / "target/web-build"
    subprocess.run(["cargo", "build", "--profile", "web", "-p", "pa_game", "--target", "wasm32-unknown-unknown",
                    "--target-dir", str(target)], cwd=ROOT, env=env, check=True)
    wasm = target / "wasm32-unknown-unknown/web/permanent-autumn.wasm"
    made = target / "bindgen"
    tool = shutil.which("wasm-bindgen", path=str(ROOT / "target/tools/bin")) or "wasm-bindgen"
    subprocess.run([tool, "--target", "web", "--no-typescript", "--remove-producers-section", "--remove-name-section", "--out-dir", str(made),
                    "--out-name", "game", str(wasm)], check=True)

    subprocess.run(["cargo", "build", "--release", "-p", "pa_game"], cwd=ROOT, check=True)
    exe = ROOT / "target/release" / ("permanent-autumn.exe" if os.name == "nt" else "permanent-autumn")
    raw = target / "pack.bin"
    subprocess.run([str(exe), "pack", str(raw)], cwd=ROOT, check=True)
    pack = gzip.compress(raw.read_bytes(), 9, mtime=0)

    # Names carry their content, so that a browser never mixes two versions.
    tag = lambda b: hashlib.sha256(b).hexdigest()[:12]
    js, code = (made / "game.js").read_text("utf8"), (made / "game_bg.wasm").read_bytes()
    name = f"game-{tag(js.encode() + code)}"
    data = f"data-{tag(pack)}.gz"
    (out / f"{name}.js").write_text(js.replace("game_bg.wasm", f"{name}_bg.wasm"), "utf8", newline="\n")
    (out / f"{name}_bg.wasm").write_bytes(code)
    (out / data).write_bytes(pack)
    page = (ROOT / "web/index.html").read_text("utf8")
    size = str(round((len(pack) + len(gzip.compress(code))) / 1e6))
    for a, b in (("CODE", name), ("PACK", data), ("LENGTH", str(len(pack))), ("SIZE", size)):
        page = re.sub(rf"\b{a}(?=\b|_)", b, page)
    (out / "index.html").write_text(page, "utf8", newline="\n")
    for f in ("web/view.jpg", "web/icon.png", "assets/fonts/title.ttf", "assets/fonts/body.ttf", "assets/credits.txt",
              "assets/licenses/libraries.txt", "assets/licenses/Caudex-OFL.txt"):
        shutil.copy(ROOT / f, out)
    (out / "LICENSE.txt").write_bytes((ROOT / "LICENSE").read_bytes())
    (out / ".nojekyll").write_bytes(b"")
    for f in sorted(out.iterdir()):
        print(f"{f.stat().st_size / 1e6:8.2f} MB  {f.name}")


main()
