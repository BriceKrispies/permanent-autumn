"""Builds assets/sounds from the recordings fetched by fetch_sounds.py and the recipes in assets_src/audio/cues.py.

Needs ffmpeg (with libvorbis) and numpy. `build_sounds.py step_ boom` builds only cues starting so.
"""
import glob, json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RAW = os.path.join(ROOT, "tmp", "sound-src")
OUT = os.path.join(ROOT, "assets", "sounds")
RATE = 44100
sys.path.insert(0, os.path.join(ROOT, "assets_src", "audio"))
from cues import CUES


@lru_cache(None)
def index():
    out = {}
    for f in glob.glob(RAW + "/*/**/*.*", recursive=True):
        f = f.replace("\\", "/")
        if "__MACOSX" not in f and f.lower().endswith((".wav", ".ogg", ".mp3", ".flac")):
            out.setdefault(f[len(RAW) + 1:].split("/")[0], []).append(f)
    return out


def find(ref):
    pack, name = ref.split(":")
    files = index().get(pack, [])
    exact = [f for f in files if os.path.splitext(os.path.basename(f))[0] == name]
    near = [f for f in files if os.path.basename(f).startswith(name)]
    if not (exact or near):
        raise SystemExit(f"no recording {ref}")
    return sorted(exact or near)[0]


@lru_cache(None)
def load(path, start=0.0, length=None):
    cut = ["-ss", str(start)] + (["-t", str(length)] if length else [])
    raw = subprocess.run(["ffmpeg", "-v", "error", *cut, "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, "<f4").astype(np.float64)


def trim(x):
    level = np.abs(x).max()
    on = np.nonzero(np.abs(x) > level * 0.02)[0]
    return x[max(on[0] - 40, 0): on[-1] + 200] if len(on) else x


def band(x, lp, hp):
    f = np.fft.rfft(x, len(x) + 2048)
    hz = np.fft.rfftfreq(len(x) + 2048, 1 / RATE)
    if lp:
        f *= 1 / np.sqrt(1 + (hz / lp) ** 6)
    if hp:
        f *= 1 / np.sqrt(1 + (hp / np.maximum(hz, 1)) ** 6)
    return np.fft.irfft(f)[: len(x)]


def room(x, seconds, seed):
    rng = np.random.default_rng(seed)
    n = int(seconds * RATE)
    t = np.arange(n) / RATE
    tail = band(rng.standard_normal(n), 3500, 120) * np.exp(-t * 6.9 / seconds) * np.minimum(t / 0.012, 1)
    tail /= np.sqrt((tail ** 2).sum())
    size = len(x) + n
    wet = np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(tail, size), size)
    return np.pad(x, (0, n)) + wet * 0.7


def layer(text, looped, seed):
    words = text.split(" ")
    ref = words[0]
    # Names may contain blanks only as prefixes, so everything after the first word is a setting.
    o = {}
    for w in words[1:]:
        k, _, v = w.partition("=")
        o[k] = float(v) if v else True
    x = load(find(ref), o.get("from", 0.0), o.get("len") if ("from" in o or looped) else None)
    if not looped:
        x = trim(x)
        if "len" in o:
            x = x[: int(o["len"] * RATE)]
    x = x / max(np.abs(x).max(), 1e-6)
    if o.get("lp") or o.get("hp"):
        x = band(x, o.get("lp"), o.get("hp"))
    p = o.get("p", 1.0)
    if p != 1.0:
        x = np.interp(np.arange(0, len(x) - 1, p), np.arange(len(x)), x)
    if o.get("rev"):
        x = x[::-1]
    for key, end in (("in", False), ("out", True)):
        n = min(int(o.get(key, 0.004 if end else 0.0005) * RATE), len(x))
        ramp = np.linspace(0, 1, n) ** 1.5
        if not looped and n:
            x = x.copy()
            if end:
                x[-n:] *= ramp[::-1]
            else:
                x[:n] *= ramp
    if "room" in o:
        x = room(x, o["room"], seed)
    return x * o.get("g", 1.0), int(o.get("d", 0) * RATE)


def loud(x):
    """Level of the loudest 80 ms after weighting out the deep bass the ear hardly hears."""
    w = band(x, 9000, 90)
    n = min(int(0.08 * RATE), len(w))
    power = np.convolve(w ** 2, np.ones(n) / n, "valid")
    return np.sqrt(power.max())


def build(name, info):
    files = []
    for i, layers in enumerate(info["variants"]):
        seed = sum(map(ord, name)) + i
        parts = [layer(t, info["looped"], seed) for t in layers]
        x = np.zeros(max(len(p) + d for p, d in parts))
        for p, d in parts:
            x[d: d + len(p)] += p
        if info["looped"]:
            # The end is blended over the beginning, so the seam cannot be heard.
            n = min(int(1.5 * RATE), len(x) // 3)
            t = np.linspace(0, np.pi / 2, n)
            head = x[:n] * np.sin(t) + x[-n:] * np.cos(t)
            x = np.concatenate([head, x[n:-n]])
            x *= 0.12 / max(np.sqrt((band(x, 9000, 90) ** 2).mean()), 1e-6)
        else:
            x *= 0.25 / max(loud(x), 1e-6)
        peak = np.abs(x).max()
        if peak > 0.95:
            x = np.tanh(x / peak * 1.6) / np.tanh(1.6) * 0.95
        file = f"{name}_{i + 1}.ogg"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
                        "-c:a", "libvorbis", "-q:a", "4", os.path.join(OUT, file)], input=x.astype("<f4").tobytes(), check=True)
        files.append(file)
    row = {k: v for k, v in info.items() if k != "variants"}
    row["files"] = files
    return name, row


def main():
    os.makedirs(OUT, exist_ok=True)
    chosen = {k: v for k, v in CUES.items() if len(sys.argv) < 2 or k.startswith(tuple(sys.argv[1:]))}
    table = {}
    listing = os.path.join(OUT, "cues.json")
    if len(sys.argv) > 1 and os.path.exists(listing):
        table = {k: v for k, v in json.load(open(listing)).items() if k in CUES}
    with ThreadPoolExecutor(5) as pool:
        table.update(pool.map(lambda kv: build(*kv), chosen.items()))
    json.dump(dict(sorted(table.items())), open(listing, "w", newline="\n"), indent=1)
    size = sum(os.path.getsize(f) for f in glob.glob(OUT + "/*.ogg"))
    print(f"{len(chosen)} cues built, {len(table)} listed, {size / 1e6:.1f} MB")


main()
