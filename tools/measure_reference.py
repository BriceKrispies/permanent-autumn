"""Measure palette, value and colour-temperature structure of an image, region by region."""
import sys
import numpy as np
from PIL import Image
import colorsys

REGIONS = {  # fractions of width/height: x0,y0,x1,y1
    "sky_blue": (0.33, 0.02, 0.36, 0.10), "cloud": (0.38, 0.13, 0.45, 0.22),
    "far_mountain": (0.37, 0.25, 0.42, 0.29), "mid_mountain": (0.60, 0.25, 0.66, 0.30),
    "red_tree": (0.12, 0.29, 0.18, 0.36), "yellow_tree": (0.01, 0.24, 0.09, 0.31),
    "mill_wall_lit": (0.205, 0.13, 0.225, 0.20), "mill_wall_shade": (0.26, 0.24, 0.28, 0.28),
    "road_lit": (0.40, 0.72, 0.50, 0.80), "road_shadow": (0.66, 0.66, 0.74, 0.72),
    "water": (0.05, 0.64, 0.18, 0.70), "wheat": (0.86, 0.90, 0.95, 0.98),
    "bark": (0.87, 0.25, 0.93, 0.35), "sleeve": (0.05, 0.80, 0.12, 0.84),
    "roof": (0.60, 0.33, 0.63, 0.36), "hud_ink": (0.372, 0.03, 0.378, 0.05),
}

def main(path):
    im = Image.open(path).convert("RGB"); a = np.asarray(im).astype(float) / 255
    h, w, _ = a.shape
    print("size", w, h)
    lum = a @ [0.2126, 0.7152, 0.0722]
    print("luma pct 1/10/25/50/75/90/99", np.percentile(lum, [1, 10, 25, 50, 75, 90, 99]).round(3))
    sat = a.max(2) - a.min(2)
    print("mean chroma", sat.mean().round(3), "mean rgb", a.mean((0, 1)).round(3))
    for k, (x0, y0, x1, y1) in REGIONS.items():
        r = a[int(y0*h):int(y1*h), int(x0*w):int(x1*w)].reshape(-1, 3)
        m = np.median(r, 0); lo, hi = np.percentile(r, 10, 0), np.percentile(r, 90, 0)
        f = lambda c: "#%02x%02x%02x" % tuple(int(v*255) for v in c)
        hsv = colorsys.rgb_to_hsv(*m)
        print(f"{k:16} med {f(m)} p10 {f(lo)} p90 {f(hi)} hue {hsv[0]*360:5.0f} sat {hsv[1]:.2f} val {hsv[2]:.2f}")

main(sys.argv[1])
