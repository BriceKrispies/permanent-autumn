"""Compose the three captures of view.sh into tmp/view.png."""
import sys
from PIL import Image
d = sys.argv[1]; o = lambda p, w: (lambda i: i.resize((w, i.height * w // i.width), Image.LANCZOS))(Image.open(f"{d}/{p}.png").convert("RGB"))
a, b, c = o("a_0", 1672), o("a_1", 836), o("a_2", 836); s = Image.new("RGB", (1672, a.height + b.height)); s.paste(a, (0, 0)); s.paste(b, (0, a.height)); s.paste(c, (836, a.height)); s.save(f"{d}/view.png")
