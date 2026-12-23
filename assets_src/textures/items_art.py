"""Item emblems, one function per item, named by the item's name in snake_case. python items_art.py <outdir> [name...]"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
if __name__ == "__main__": sys.modules.setdefault("items_art", sys.modules["__main__"])  # one registry when run as a script
from interface import *
I = {}


def item(f): I[f.__name__] = lambda: (lambda c: (f(c), c.outline(3.4, CREAM), c)[2])(Cut(128, 128, sum(map(ord, f.__name__)))); return f


def apple(c, x=50, y=54, s=1.0, col=RED, leaf=True):
    f = lambda a, b: (x + a * s, y + b * s); c.shape([f(0, -22), f(14, -30), f(30, -24), f(36, -4), f(30, 20), f(14, 35), f(0, 31), f(-14, 35), f(-30, 20), f(-36, -4), f(-30, -24), f(-14, -30)], col, INK, 2.2 * s); c.shape([f(-26, -14), f(-18, -22), f(-14, -18), f(-22, -4)], shade(col, 1.45)); c.hatch(f(20, -14), f(16, 24), 7, 15 * s, 70, 1.6 * s, shade(col, .55)); c.stroke([f(0, -20), f(2, -32), f(8, -42)], 5 * s, BROWN)
    if leaf: c.leaf(*f(4, -32), -10, 28 * s, .5, GREEN, INK, INK)


@item
def golden_apple(c): apple(c, col=GOLD)
@item
def honeycomb(c):
    for i, (x, y) in enumerate(((50, 27), (30, 39), (70, 39), (50, 51), (30, 63), (70, 63), (50, 75))): h = [(x + math.cos(math.radians(a)) * 13.2, y + math.sin(math.radians(a)) * 13.2) for a in range(30, 390, 60)]; c.shape(h, GOLD if i % 3 else shade(GOLD, .8), INK, 2.2, curve=False); c.shape([(x + (a - x) * .55, y + (b - y) * .55) for a, b in h], shade(GOLD, 1.25) if i % 2 else shade(GOLD, .6), curve=False)
    c.shape([(46, 86), (54, 86), (55, 94), (50, 98), (45, 94)], GOLD)
@item
def acorn(c): c.shape([(26, 46), (74, 46), (72, 66), (60, 84), (50, 95), (40, 84), (28, 66)], (196, 132, 64), INK, 2.2); c.shape([(18, 46), (22, 30), (38, 20), (62, 20), (78, 30), (82, 46), (50, 52)], BROWN, INK, 2.2); [c.hatch((26 + j * 4, 28 + j * 7), (74 - j * 2, 28 + j * 7), 8, 7, 55, 1.6, INK) for j in range(3)]; c.stroke([(50, 20), (52, 11), (58, 5)], 5, BROWN); c.stroke([(36, 56), (38, 70), (46, 82)], 3, (236, 186, 120))
@item
def spotted_mushroom(c): c.shape([(40, 50), (60, 50), (64, 84), (58, 92), (42, 92), (36, 84)], CREAM, INK, 2.2); c.shape([(8, 52), (14, 30), (34, 13), (66, 13), (86, 30), (92, 52), (70, 57), (30, 57)], RED, INK, 2.2); [c.dot(x, y, r, CREAM) for x, y, r in ((34, 28, 6), (56, 22, 5), (72, 36, 6.5), (50, 42, 5), (22, 43, 4.5))]; c.hatch((42, 62), (58, 62), 4, 16, 88, 1.5, INK)
@item
def blightcap(c): c.shape([(42, 46), (58, 46), (66, 88), (50, 94), (34, 88)], (206, 208, 170), INK, 2.2); c.shape([(14, 58), (22, 30), (42, 8), (58, 8), (78, 30), (86, 58), (66, 52), (50, 58), (34, 52)], GREEN, INK, 2.2); [c.dot(x, y, r, (196, 214, 120)) for x, y, r in ((42, 24, 5), (62, 32, 6), (34, 40, 5))]; [c.dot(x, y, r, GREEN) for x, y, r in ((14, 74, 3.4), (84, 76, 4), (22, 86, 2.6), (78, 90, 2.6))]
@item
def endless_basket(c): c.stroke([(20, 48), (24, 18), (50, 8), (76, 18), (80, 48)], 6, BROWN, taper=False); [apple(c, x, 42, .36, k, False) for x, k in ((32, RED), (50, GOLD), (68, RED))]; c.shape([(12, 48), (88, 48), (78, 92), (22, 92)], (186, 130, 72), INK, 2.2, curve=False); [c.hatch((20 + j, 56 + j * 11), (80 - j, 56 + j * 11), 8, 9, 90 if (j % 2) else 0, 3, BROWN) for j in range(4)]
@item
def the_last_leaf(c): c.stroke([(50, 96), (52, 74), (48, 58)], 4.5, BROWN); [c.leaf(50, 66, a, L, .42, RED, INK, INK) for a, L in ((-170, 40), (-10, 40), (-135, 48), (-45, 48), (-90, 58))]
@item
def pumpkin_lantern(c): c.shape([(50, 26), (70, 24), (90, 42), (90, 66), (72, 88), (50, 90), (28, 88), (10, 66), (10, 42), (30, 24)], ORANGE, INK, 2.2); [c.stroke([(50 + s * 8, 27), (50 + s * 22, 56), (50 + s * 10, 88)], 2, shade(ORANGE, .55)) for s in (-1, 1)]; c.stroke([(50, 26), (48, 14), (58, 6)], 7, GREEN); [c.shape([(50 + s * 30, 44), (50 + s * 12, 54), (50 + s * 26, 58)], (255, 226, 120), INK, 1.6, curve=False) for s in (-1, 1)]; c.shape([(24, 66), (34, 72), (42, 67), (50, 73), (58, 67), (66, 72), (76, 66), (66, 80), (50, 83), (34, 80)], (255, 226, 120), INK, 1.6, curve=False)
@item
def glass_orchard(c): c.shape([(50, 4), (84, 38), (72, 90), (28, 90), (16, 38)], (168, 206, 222), INK, 2.2, curve=False); [c.stroke(p, 1.8, INK, False) for p in ([(50, 4), (38, 40), (16, 38)], [(50, 4), (62, 40), (84, 38)], [(38, 40), (62, 40)], [(38, 40), (28, 90)], [(62, 40), (72, 90)])]; c.stroke([(50, 84), (50, 60)], 4, BROWN); [c.dot(x, y, 7, RED) for x, y in ((42, 58), (58, 58), (50, 49))]; c.stroke([(24, 42), (28, 62)], 3, PALE)
@item
def autumn_gale(c): [c.stroke(p, 5.5, BLUE) for p in ([(8, 40), (40, 42), (66, 34), (64, 18), (50, 20)], [(6, 58), (50, 60), (88, 54), (90, 34), (76, 34)], [(16, 76), (48, 78), (68, 82), (62, 94), (52, 90)])]; [c.leaf(x, y, a, 21, .5, k, INK, INK) for x, y, a, k in ((20, 28, -30, ORANGE), (74, 76, 20, RED), (30, 90, 160, GOLD))]
@item
def wild_yeast(c): c.shape([(34, 12), (66, 12), (64, 30), (82, 52), (80, 86), (66, 94), (34, 94), (20, 86), (18, 52), (36, 30)], (184, 208, 190), INK, 2.2); c.shape([(21, 58), (50, 54), (79, 58), (77, 84), (64, 91), (36, 91), (23, 84)], GOLD); [c.dot(x, y, r, PALE) for x, y, r in ((36, 68, 5), (56, 64, 4), (64, 78, 6), (44, 82, 4), (50, 46, 4), (56, 36, 3))]; c.shape([(36, 4), (64, 4), (62, 16), (38, 16)], BROWN, INK, 1.8, curve=False)
@item
def clockwork_sparrow(c): c.shape([(14, 44), (30, 28), (52, 32), (76, 48), (96, 44), (84, 60), (62, 74), (38, 74), (24, 60)], GOLD, INK, 2.2); c.shape([(2, 48), (16, 40), (18, 50)], BROWN, INK, 1.6, curve=False); c.dot(27, 42, 4, INK); c.shape([(40, 46), (62, 46), (84, 24), (62, 28)], shade(GOLD, .72), INK, 2); c.dot(50, 60, 9, BROWN); [c.stroke([(50, 60), (50 + math.cos(a) * 12, 60 + math.sin(a) * 12)], 3, BROWN, False) for a in np.arange(0, 6.2, .785)]; c.dot(50, 60, 3.4, GOLD); [c.stroke([(x, 74), (x + 2, 90)], 3, BROWN, False) for x in (42, 54)]; c.stroke([(70, 66), (80, 78), (92, 72), (88, 88), (76, 84)], 3.4, GREY)
@item
def harvest_scissors(c): c.shape([(46, 56), (56, 50), (78, 8), (72, 6)], GREY, INK, 2, curve=False); c.shape([(54, 56), (44, 50), (22, 8), (28, 6)], shade(GREY, 1.25), INK, 2, curve=False); [c.stroke([(50 + s * 4 + (math.cos(a) * 12 + s * 18), 76 + math.sin(a) * 14) for a in np.linspace(0, 6.283, 16)], 6, RED, taper=False) for s in (-1, 1)]; [c.stroke([(50 - s * 2, 54), (50 + s * 14, 66)], 6, RED, False) for s in (-1, 1)]; c.dot(50, 53, 4.4, GOLD)
@item
def swallow_feather(c): c.shape([(20, 92), (22, 66), (38, 34), (66, 10), (88, 6), (84, 34), (64, 62), (38, 82)], (222, 226, 232), INK, 2.2); c.stroke([(12, 98), (40, 62), (80, 14)], 3.2, INK); [c.stroke([(30 + i * 8, 74 - i * 10), (40 + i * 8.5, 72 - i * 10)], 1.7, INK, False) for i in range(6)]; [c.stroke([(28 + i * 8, 76 - i * 10.5), (27 + i * 8, 62 - i * 9)], 1.7, INK, False) for i in range(6)]; c.shape([(46, 70), (52, 58), (60, 62), (54, 68)], BLUE)
@item
def horseshoe(c): c.stroke([(26, 90), (18, 60), (22, 30), (50, 12), (78, 30), (82, 60), (74, 90)], 20, INK, taper=False); c.stroke([(26, 88), (19, 60), (23, 31), (50, 14), (77, 31), (81, 60), (74, 88)], 15, GREY, taper=False); [c.dot(x, y, 2.8, INK) for x, y in ((22, 72), (20, 52), (28, 32), (42, 20), (58, 20), (72, 32), (80, 52), (78, 72))]
@item
def split_seed(c): [c.shape([(50 + s * 5, 24), (50 + s * 26, 34), (50 + s * 30, 58), (50 + s * 16, 80), (50 + s * 5, 84)], (190, 130, 72), INK, 2.2) for s in (-1, 1)]; [c.hatch((50 + s * 14, 40), (50 + s * 16, 68), 4, 12, 90 + s * 20, 1.6, INK) for s in (-1, 1)]; c.stroke([(50, 90), (50, 54), (50, 26)], 4.6, GREEN); c.leaf(50, 30, -140, 28, .5, GREEN, INK, INK); c.leaf(50, 28, -40, 28, .5, GREEN, INK, INK)
@item
def lightning_rod(c): c.stroke([(50, 98), (50, 34)], 5, GREY, taper=False); c.star(50, 28, 15, 5, 4, fill=GOLD); c.shape([(82, 2), (60, 26), (72, 28), (58, 48), (88, 22), (76, 20)], (255, 230, 130), INK, 1.8, curve=False); c.shape([(18, 10), (36, 28), (26, 30), (40, 48), (12, 28), (22, 26)], (255, 230, 130), INK, 1.8, curve=False); c.shape([(30, 98), (36, 82), (64, 82), (70, 98)], BROWN, INK, 2, curve=False); c.stroke([(38, 62), (62, 62)], 5, GOLD, taper=False)
@item
def rotten_apple(c): apple(c, 50, 54, 1, (128, 110, 62), False); c.dot(62, 58, 11, (76, 62, 44)); c.dot(62, 58, 6.5, INK); c.dot(34, 70, 6, (76, 62, 44)); c.stroke([(62, 58), (74, 52), (82, 60), (92, 54)], 6, (206, 196, 120)); [c.stroke([(x, 14), (x + 4, 6), (x - 1, -1)], 2, GREEN) for x in (30, 70)]
@item
def copper_bell(c): bell(c, 50, 54, 1.12, (206, 124, 74)); [c.stroke([(50 + s * 38, 30), (50 + s * 46, 44), (50 + s * 44, 60)], 2.6, GOLD) for s in (-1, 1)]
@item
def thorn_crown(c):
    for o in (0, 1): c.stroke([(12 + 76 * t, 60 + 9 * math.sin(t * 12.5 + o * 3.14)) for t in np.linspace(0, 1, 20)], 6, BROWN if o else shade(BROWN, 1.3), taper=False)
    [c.shape([(x - 4, 58), (x + (x - 50) * .12, 20 + abs(x - 50) * .25), (x + 4, 58)], shade(BROWN, 1.3), INK, 1.6, curve=False) for x in (18, 34, 50, 66, 82)]; [c.dot(x, y, 4.4, RED) for x, y in ((34, 76), (58, 80), (74, 74))]
@item
def cider_press(c): [c.shape([(x, 24), (x + 9, 24), (x + 9, 92), (x, 92)], BROWN, INK, 1.8, curve=False) for x in (12, 79)]; c.shape([(8, 16), (92, 16), (92, 27), (8, 27)], BROWN, INK, 1.8, curve=False); c.shape([(28, 50), (72, 50), (70, 82), (30, 82)], (186, 130, 72), INK, 2, curve=False); [c.stroke([(x, 52), (x, 81)], 1.8, INK, False) for x in (39, 50, 61)]; c.stroke([(50, 8), (50, 44)], 6, GREY, taper=False); c.stroke([(32, 8), (68, 8)], 5, GREY, taper=False); c.shape([(30, 42), (70, 42), (70, 49), (30, 49)], GREY, INK, 1.6, curve=False); c.shape([(60, 84), (66, 84), (68, 95), (58, 95)], GOLD)
@item
def cracked_crock(c): c.shape([(28, 22), (72, 22), (68, 32), (86, 54), (78, 86), (62, 94), (38, 94), (22, 86), (14, 54), (32, 32)], (196, 142, 100), INK, 2.2); c.shape([(24, 14), (76, 14), (76, 24), (24, 24)], shade((196, 142, 100), .8), INK, 1.8, curve=False); c.stroke([(56, 24), (48, 40), (58, 52), (46, 66), (54, 80)], 3.4, INK, False); c.stroke([(48, 40), (36, 46)], 2.4, INK, False); c.stroke([(58, 52), (70, 56)], 2.4, INK, False); c.stroke([(24, 60), (28, 76)], 3, (236, 196, 160))


import items_art_2, items_art_3  # noqa: E402  (register the remaining 78 emblems)

if __name__ == "__main__":
    out = sys.argv[1]; only = sys.argv[2:]; os.makedirs(out, exist_ok=True)
    for n, f in I.items():
        if not only or n in only: f().grain().done().save(os.path.join(out, "item_" + n + ".png"))
