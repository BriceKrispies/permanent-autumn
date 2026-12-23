"""Contact sheet: python tools/sheet.py out.png cell cols img..."""
import sys
from PIL import Image, ImageDraw
out, cell, cols, files = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:]
rows = (len(files) + cols - 1) // cols; w, h = Image.open(files[0]).size; high = cell * h // w if w > h else cell
s = Image.new("RGB", (cell * cols, high * rows), (96, 110, 128)); d = ImageDraw.Draw(s)
for i, f in enumerate(files):
    im = Image.open(f).convert("RGBA"); im.thumbnail((cell, cell)); p = (i % cols * cell, i // cols * high); s.paste(im, p, im if "/c" in f.replace("\\", "/") else None); d.text((p[0] + 4, p[1] + 4), f.replace("\\", "/").split("/")[-1], fill=(255, 0, 255))
s.save(out)
