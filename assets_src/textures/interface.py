"""Builds assets/ui: frames, emblems, portraits, ability plates and controls. python interface.py <outdir>"""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from woodcut import *
if __name__ == "__main__": sys.modules.setdefault("interface", sys.modules["__main__"])  # one registry when run as a script
A = {}


def art(w=128, h=None):
    def reg(f): A[f.__name__] = lambda: (lambda c: (f(c), c)[1])(Cut(w, h, sum(map(ord, f.__name__)))); return f
    return reg


def frame(c, H, cut=9, inner=True, rough=.5, line=1.5, fill=INK, alpha=255, m=2.5):
    """Notched-corner plate with a ragged outer edge and one cream line."""
    W = 100; e = lambda d, k: [(d + k, d), (W - d - k, d), (W - d - k * .35, d + k * .35), (W - d, d + k), (W - d, H - d - k), (W - d - k * .35, H - d - k * .35), (W - d - k, H - d), (d + k, H - d), (d + k * .35, H - d - k * .35), (d, H - d - k), (d, d + k), (d + k * .35, d + k * .35)]
    c.shape(e(m * .35, cut), (*INK, 255), curve=False, wob=rough); c.shape(e(m, cut), (*fill, alpha), curve=False, wob=rough * .4)
    if inner: q = e(m + 1.6, cut); c.stroke(q + q[:1], line, CREAM, curve=False, wob=rough * .28, taper=False)


@art(192)
def plate(c): frame(c, 100, 10, line=2.2)
@art(192)
def plate_hot(c): frame(c, 100, 10, line=3.4)
@art(192)
def panel(c): frame(c, 100, 7, line=1.2, m=1.6, rough=.35, alpha=250)
@art(128)
def slot(c): frame(c, 100, 13, line=2.8, m=3)
@art(128)
def keycap(c): c.shape([(12, 6), (88, 6), (94, 12), (94, 88), (88, 94), (12, 94), (6, 88), (6, 12)], INK, curve=False, wob=.5); c.shape([(15, 11), (85, 11), (89, 15), (89, 85), (85, 89), (15, 89), (11, 85), (11, 15)], CREAM, curve=False, wob=.4)
@art(64, 96)
def bar_frame_end(c): c.shape([(0, 2), (46, 2), (40, 28), (92, 75), (40, 122), (46, 148), (0, 148), (14, 118), (14, 32)], INK, curve=False, wob=.4); c.stroke([(22, 10), (34, 10), (30, 32), (78, 75), (30, 118), (34, 140), (22, 140)], 7, CREAM, curve=False, wob=.3, taper=False)


def fill_tex(c, base):
    H = c.h / c.w * 100; c.shape([(0, 0), (100, 0), (100, H), (0, H)], base, curve=False, wob=0); c.hatch((0, H * .82), (100, H * .82), 90, H * .5, 78, .5, shade(base, .72)); c.hatch((1, H * .2), (100, H * .2), 60, H * .25, 82, .4, shade(base, 1.25))


@art(256, 24)
def fill_health(c): fill_tex(c, (196, 66, 54))
@art(256, 24)
def fill_resource(c): fill_tex(c, TEAL)
@art(256, 24)
def fill_shield(c): fill_tex(c, (170, 196, 222))
@art(256, 24)
def fill_boss(c): fill_tex(c, (176, 52, 46))


@art(160)
def sun(c):
    for i in range(16): a = i * math.pi / 8; R = 47 if i % 2 == 0 else 37; n = (-math.sin(a), math.cos(a)); b = 5.4 if i % 2 == 0 else 4; c.shape([(50 + math.cos(a) * 25 + n[0] * b, 50 + math.sin(a) * 25 + n[1] * b), (50 + math.cos(a + .10) * R * .72, 50 + math.sin(a + .10) * R * .72), (50 + math.cos(a) * R, 50 + math.sin(a) * R), (50 + math.cos(a - .05) * R * .7, 50 + math.sin(a - .05) * R * .7), (50 + math.cos(a) * 25 - n[0] * b, 50 + math.sin(a) * 25 - n[1] * b)], CREAM, curve=False)
    c.dot(50, 50, 24.5, INK); c.dot(50, 50, 21.5, CREAM); [(c.stroke([(50 + s * 14, 44), (50 + s * 9, 41.5), (50 + s * 4, 44)], 1.8, INK), c.dot(50 + s * 9, 47, 2.1, INK, sq=.8), c.dot(50 + s * 13, 55, 2.6, (222, 176, 130))) for s in (-1, 1)]; c.stroke([(50, 44), (47.5, 53), (51, 54)], 1.5, INK); c.stroke([(42, 59), (46, 62), (50, 60.5), (54, 62), (58, 59)], 1.8, INK); c.stroke([(47, 65.5), (50, 66.5), (53, 65.5)], 1.2, INK); c.hatch((61, 38), (68, 56), 6, 7, 60, 1.0, INK); c.outline(5)


@art(160)
def emblem_bell(c): bell(c, 50, 52, 1.0); c.outline(5)
@art(160)
def emblem_leaf(c): [c.leaf(50, 78, a, 52 if a == -90 else 44, .34) for a in (-150, -120, -60, -30, -90)]; c.stroke([(50, 76), (51, 94)], 4, CREAM); c.outline(5)
@art(160)
def emblem_peak(c): c.shape([(6, 84), (30, 34), (38, 48), (54, 14), (74, 52), (80, 44), (96, 84)], CREAM, curve=False); c.shape([(54, 14), (62, 32), (56, 36), (51, 30), (46, 36), (45, 32)], PALE, curve=False); c.hatch((60, 36), (84, 74), 9, 22, 62, 1.8, INK); c.hatch((34, 46), (24, 74), 5, 14, 66, 1.6, INK); c.outline(5)
@art(160)
def emblem_moon(c): moon(c, 50, 50, 38); c.star(66, 40, 12, 4); c.star(80, 64, 7, 2.4); c.outline(5)


def bell(c, x, y, s, col=CREAM):
    f = lambda a, b: (x + a * s, y + b * s); c.shape([f(-6, -34), f(6, -34), f(15, -24), f(18, -4), f(24, 12), f(33, 22), f(-33, 22), f(-24, 12), f(-18, -4), f(-15, -24)], col, INK, 2 * s); c.dot(*f(0, 29), 6.5 * s, col); c.stroke([f(-25, 14), f(0, 17), f(25, 14)], 2.2 * s, INK); c.stroke([f(-17, -6), f(0, -4), f(17, -6)], 1.8 * s, INK); c.hatch(f(9, -22), f(15, 8), 6, 12 * s, 75, 1.5 * s, INK); c.stroke([f(-7, -34), f(-6, -44), f(6, -44), f(7, -34)], 3.6 * s, col, taper=False)


def moon(c, x, y, R, col=CREAM): c.shape([(x + math.cos(a) * R, y + math.sin(a) * R) for a in np.linspace(.62, 5.66, 24)] + [(x + R * .30 + math.cos(a) * R * .74, y + math.sin(a) * R * .74) for a in np.linspace(5.32, .96, 18)], col, curve=False)


@art(96)
def leaf_sprig(c): c.stroke([(8, 70), (50, 56), (90, 30)], 3.2); [c.leaf(x, y, a, 27, .45) for x, y, a in ((24, 65, -95), (30, 63, 20), (46, 57, -100), (54, 54, 25), (66, 46, -105), (74, 41, 10), (88, 31, -45))]; c.outline(4)
@art(64)
def diamond(c): c.star(50, 50, 40, 24, 2); c.outline(8)
@art(64)
def hourglass(c): [c.shape([(22, y), (78, y), (78, y + 9), (22, y + 9)], CREAM, curve=False) for y in (6, 85)]; c.shape([(29, 17), (71, 17), (68, 34), (54, 50), (68, 66), (71, 83), (29, 83), (32, 66), (46, 50), (32, 34)], CREAM, curve=False); c.shape([(36, 22), (64, 22), (60, 32), (40, 32)], INK, curve=False); c.shape([(40, 66), (50, 56), (60, 66), (62, 76), (38, 76)], INK, curve=False); c.outline(7)
@art(64)
def coin(c): c.dot(50, 50, 40, GOLD); c.stroke([(50 + math.cos(a) * 31, 50 + math.sin(a) * 31) for a in np.linspace(0, 6.283, 20)], 4, shade(GOLD, .6), taper=False); c.leaf(38, 68, -55, 40, .5, shade(GOLD, .55), GOLD); c.outline(7)
@art(64)
def drop(c): c.shape([(50, 6), (68, 38), (76, 62), (62, 88), (38, 88), (24, 62), (32, 38)], TEAL); c.leaf(50, 78, -90, 36, .5, INK, TEAL); c.outline(8)
@art(96)
def seedling(c): c.stroke([(50, 92), (49, 66), (50, 44)], 5.5); c.leaf(50, 48, -155, 40, .55); c.leaf(50, 46, -28, 44, .55); c.shape([(40, 86), (60, 86), (64, 95), (36, 95)], CREAM); c.outline(5)
@art(96)
def laurel(c):
    c.stroke([(20, 96), (62, 78), (86, 36), (84, 6)], 3)
    for i, (x, y) in enumerate(((34, 91), (52, 84), (66, 72), (76, 58), (84, 40), (85, 22))): c.leaf(x, y, -60 - i * 8 - 48, 24, .42); c.leaf(x, y, -60 - i * 8 + 58, 22, .42)
    c.outline(4)
@art(96)
def crosshair(c): [c.leaf(50 + math.cos(math.radians(a)) * 11, 50 + math.sin(math.radians(a)) * 11, a, 34, .46, PALE, None) for a in (0, 90, 180, 270)]; c.outline(4)
@art(96)
def hitmark(c): [c.stroke([(50 + math.cos(math.radians(a)) * 26, 50 + math.sin(math.radians(a)) * 26), (50 + math.cos(math.radians(a)) * 46, 50 + math.sin(math.radians(a)) * 46)], 6, PALE, curve=False) for a in (45, 135, 225, 315)]; c.outline(4)
@art(256)
def map_ring(c):
    c.stroke([(50 + math.cos(a) * 46.4, 50 + math.sin(a) * 46.4) for a in np.linspace(0, 6.283, 60)], 5.6, INK, taper=False); c.stroke([(50 + math.cos(a) * 46.2, 50 + math.sin(a) * 46.2) for a in np.linspace(0, 6.283, 60)], 1.3, CREAM, taper=False, wob=.12); c.stroke([(50 + math.cos(a) * 43.6, 50 + math.sin(a) * 43.6) for a in np.linspace(0, 6.283, 60)], .6, CREAM, taper=False, wob=.06)
    for i in range(48): a = i * math.pi / 24; c.stroke([(50 + math.cos(a) * 46.4, 50 + math.sin(a) * 46.4), (50 + math.cos(a) * 48.6, 50 + math.sin(a) * 48.6)], .6, CREAM, curve=False)
@art(64)
def map_player(c): c.shape([(50, 8), (80, 86), (50, 68), (20, 86)], RED, curve=False); c.outline(9, CREAM)
@art(64)
def map_objective(c): c.star(50, 50, 42, 17, 4, fill=GOLD); c.outline(9)
@art(64)
def map_boss(c): bell(c, 50, 52, .95, RED); c.outline(8, CREAM)
@art(64)
def map_exit(c): c.shape([(20, 90), (20, 44), (34, 18), (50, 10), (66, 18), (80, 44), (80, 90), (64, 90), (64, 50), (50, 32), (36, 50), (36, 90)], TEAL, curve=False); c.outline(8)
@art(64)
def map_chest(c): c.shape([(12, 44), (22, 24), (78, 24), (88, 44), (88, 84), (12, 84)], GOLD, curve=False); c.stroke([(12, 48), (88, 48)], 6, INK, taper=False); c.dot(50, 54, 9, INK); c.outline(8)
@art(64)
def map_merchant(c): c.shape([(30, 30), (70, 30), (86, 84), (14, 84)], GOLD); c.shape([(34, 12), (66, 12), (60, 28), (40, 28)], GOLD, curve=False); c.stroke([(32, 30), (68, 30)], 6, INK); c.dot(50, 58, 11, INK); c.outline(8)
@art(64)
def map_shrine(c): c.shape([(20, 90), (28, 40), (50, 10), (72, 40), (80, 90)], CREAM); c.star(50, 54, 18, 7, 4, fill=RED); c.outline(8)
@art(64)
def map_mill(c): c.shape([(34, 92), (40, 44), (60, 44), (66, 92)], CREAM, curve=False); [c.shape([(50 + math.cos(a) * 6, 40 + math.sin(a) * 6), (50 + math.cos(a - .1) * 40, 40 + math.sin(a - .1) * 40), (50 + math.cos(a + .3) * 40, 40 + math.sin(a + .3) * 40)], CREAM, curve=False) for a in (.7, 2.27, 3.84, 5.41)]; c.outline(7)
@art(64)
def map_house(c): c.shape([(18, 88), (18, 50), (50, 16), (82, 50), (82, 88)], CREAM, curve=False); c.shape([(42, 88), (42, 64), (58, 64), (58, 88)], INK, curve=False); c.outline(7)


def face(c, skin=CREAM): # profile facing right
    c.shape([(36, 96), (38, 80), (33, 66), (34, 48), (42, 38), (60, 37), (68, 43), (69, 51), (74.5, 60), (69.5, 62), (70, 66), (67.5, 68), (69, 71), (66, 74), (64, 79), (56, 80), (55, 88), (62, 96)], skin, INK, 1.4); c.stroke([(58, 50), (62, 48.5), (66, 50)], 1.8, INK); c.shape([(59, 54), (64, 52.5), (66, 55), (62, 56.5)], INK); c.stroke([(65, 69.6), (68, 69)], 1.3, INK); c.stroke([(69, 61), (67, 62.4)], 1.0, INK)


@art(224)
def portrait_witch(c):
    c.shape([(20, 62), (14, 74), (16, 90), (10, 97), (46, 98), (42, 76), (40, 48), (28, 48)], CREAM, INK, 1.6)
    face(c); [c.dot(x, y, .8, INK) for x, y in ((61, 61), (64, 63.5), (59, 64.5), (62, 66.5), (56, 61))]; c.shape([(32, 44), (48, 40), (60, 42), (52, 48), (48, 58), (46, 70), (38, 76), (30, 66)], CREAM, INK, 1.5)
    for i in range(6): c.stroke([(34 + i * 2.6, 46 + i * .3), (32 + i * 2.5, 58), (34 + i * 1.8, 71)], 1.0, INK)
    for i, (x, y) in enumerate(((38, 76), (41, 82), (39, 88), (42, 94))): c.shape([(x - 6, y - 4), (x + 5, y - 5), (x + 6, y + 2), (x, y + 5), (x - 7, y + 2)], CREAM, INK, 1.4); c.stroke([(x - 4, y - 2), (x + 3, y + 1.5)], 1.1, INK)
    c.shape([(2, 42), (16, 33), (36, 30), (62, 29), (84, 34), (98, 44), (88, 46), (66, 41), (44, 42), (24, 47), (8, 49)], CREAM, INK, 1.8); c.shape([(28, 34), (31, 20), (28, 10), (18, 6), (10, 9), (14, 2), (30, 1), (44, 8), (56, 20), (62, 33), (46, 37)], CREAM, INK, 1.8); c.shape([(28.5, 29), (45, 32), (60, 27.5), (62, 33), (46, 37.5), (28, 35)], INK, curve=False)
    c.hatch((42, 12), (55, 25), 6, 9, 62, 1.1, INK); c.stroke([(18, 7), (26, 8), (31, 14)], 1.2, INK); [c.hatch(a, b, 9, 5.5, q, 1.0, INK) for a, b, q in (((12, 43), (34, 38), 70), ((66, 36), (90, 42), 110))]; c.petals(33, 32, 7.5, 5); c.petals(43, 35, 6.5, 5, turn=-60); c.leaf(26, 34, 165, 12, .45); c.leaf(50, 35, 15, 11, .45); c.outline(4)


@art(224)
def portrait_reaper(c):
    c.shape([(14, 98), (18, 60), (26, 30), (44, 8), (60, 4), (74, 14), (84, 34), (82, 56), (90, 98)], CREAM, INK, 1.8); c.shape([(38, 80), (34, 54), (42, 30), (58, 20), (72, 30), (78, 48), (74, 66), (64, 80)], INK); c.shape([(48, 74), (44, 56), (48, 42), (60, 36), (70, 42), (74, 54), (70, 64), (64, 68), (62, 76)], CREAM); c.shape([(51, 52), (57, 49), (60, 54), (55, 58)], INK); c.shape([(66, 50), (71, 50), (71, 56), (67, 57)], INK); c.shape([(62, 57), (65, 62), (61, 62)], INK, curve=False); [c.stroke([(x, 67), (x - .4, 73)], 1.2, INK, False) for x in (53, 56.5, 60, 63)]; c.hatch((24, 48), (22, 92), 9, 15, 74, 1.3, INK); c.hatch((80, 60), (84, 94), 7, 12, 105, 1.3, INK); c.hatch((40, 18), (30, 40), 6, 9, 120, 1.2, INK); [c.leaf(x, y, a, 13, .46, ORANGE, INK) for x, y, a in ((38, 88, -140), (46, 90, -60), (56, 90, -120), (64, 88, -40))]; c.stroke([(8, 98), (10, 40), (12, 12)], 4, CREAM, taper=False); c.shape([(12, 14), (30, 2), (52, -2), (38, 6), (24, 14), (13, 22)], CREAM, INK, 1.5); c.outline(4)


@art(224)
def portrait_huntsman(c):
    face(c); c.shape([(40, 66), (50, 68), (60, 67), (68, 70), (70, 76), (64, 86), (54, 94), (44, 88), (38, 76)], CREAM, INK, 1.4); [c.stroke([(x, 70), (x + 1, 80), (x - 1, 88)], 1.1, INK) for x in (46, 50, 54, 58, 62)]; c.shape([(30, 98), (28, 86), (40, 82), (54, 90), (66, 84), (76, 98)], CREAM, INK, 1.6); c.shape([(12, 44), (30, 36), (60, 34), (90, 40), (99, 48), (78, 47), (50, 45), (26, 49)], CREAM, INK, 1.8); c.shape([(28, 38), (30, 20), (44, 13), (60, 16), (68, 34), (50, 38)], CREAM, INK, 1.7); c.shape([(28.5, 32), (48, 34), (67, 29), (68, 34), (50, 39), (28, 38)], INK, curve=False); c.stroke([(34, 34), (20, 16), (6, 2)], 2.4); c.shape([(34, 34), (28, 18), (12, 2), (4, 1), (10, 12), (22, 28)], CREAM, INK, 1.3); c.hatch((26, 24), (12, 8), 7, 9, 10, 1.0, INK); c.hatch((52, 18), (63, 30), 5, 8, 60, 1.1, INK); c.stroke([(74, 96), (88, 70), (92, 44)], 3); c.stroke([(74, 96), (80, 66), (92, 44)], 1.1); c.outline(4)


@art(224)
def portrait_scarecrow(c):
    c.shape([(30, 84), (24, 62), (30, 44), (50, 38), (70, 44), (76, 62), (70, 84), (50, 90)], CREAM, INK, 1.8); [(c.shape([(50 + s * 20, 53), (50 + s * 8, 58), (50 + s * 10, 65), (50 + s * 19, 63)], INK), c.dot(50 + s * 14, 60, 2.4, GOLD)) for s in (-1, 1)]; c.shape([(50, 64), (46, 71), (54, 71)], INK, curve=False); c.stroke([(32, 74), (42, 80), (58, 80), (68, 74)], 2.2, INK); [c.stroke([(x, 73.5 + abs(50 - x) * -.12 + 2), (x + .5, 84 - abs(50 - x) * .22)], 1.4, INK, False) for x in (37, 43, 50, 57, 63)]; c.stroke([(60, 42), (63, 50)], 1.3, INK); [c.stroke([(59, 44 + i * 3), (65, 43 + i * 3)], 1, INK, False) for i in range(3)]
    for s in (-1, 1): [c.stroke([(50 + s * 22, 48 + i * 2), (50 + s * (34 + i * 2), 56 + i * 5), (50 + s * (36 + i), 66 + i * 5)], 2.4, GOLD) for i in range(5)]
    c.shape([(2, 46), (20, 36), (50, 32), (80, 36), (98, 46), (80, 47), (50, 43), (20, 48)], CREAM, INK, 1.8); c.shape([(28, 38), (34, 20), (46, 6), (62, 0), (76, 4), (66, 8), (68, 22), (72, 38), (50, 41)], CREAM, INK, 1.8); c.shape([(29, 32), (50, 36), (70.5, 31), (72, 38), (50, 42), (28, 38)], RED, INK, 1.2, curve=False); c.hatch((56, 8), (66, 28), 6, 10, 70, 1.1, INK); [c.stroke([(38 + i * 6, 90), (34 + i * 8, 98)], 2.6, GOLD, False) for i in range(5)]; c.outline(4)


def ability(f): A["ability_" + f.__name__] = lambda: (lambda c: (f(c), c)[1])(Cut(128, 128, len(f.__name__) * 7)); return f


@ability
def wild_bloom(c): c.petals(50, 50, 42, 5, w=.62); c.leaf(50, 50, 200, 0.1)
@ability
def thorn_ring(c):
    for k, o in ((0, 0), (1, 2.6)): c.stroke([(50 + math.cos(a + o) * (34 + 4 * math.sin(3 * a)), 50 + math.sin(a + o) * (34 + 4 * math.sin(3 * a))) for a in np.linspace(0, 6.0, 30)], 4.6)
    for i in range(12): a = i * .5236; s = 1 if i % 2 else -1; R = 34; c.shape([(50 + math.cos(a - .09) * R, 50 + math.sin(a - .09) * R), (50 + math.cos(a + .05) * (R + s * 13), 50 + math.sin(a + .05) * (R + s * 13)), (50 + math.cos(a + .10) * R, 50 + math.sin(a + .10) * R)], CREAM, curve=False)
    c.leaf(66, 22, -20, 18); c.leaf(28, 72, 140, 18)
@ability
def rootstep(c): c.stroke([(50, 10), (50, 50)], 6, taper=False); c.leaf(50, 28, -150, 34, .5); c.leaf(50, 26, -30, 34, .5); [c.stroke(p, 4.4) for p in ([(50, 48), (40, 62), (24, 66), (10, 82)], [(50, 48), (46, 68), (38, 80), (34, 96)], [(50, 48), (54, 68), (62, 80), (64, 96)], [(50, 48), (60, 62), (76, 66), (90, 82)])]; [c.stroke(p, 2.4) for p in ([(30, 65), (28, 78), (20, 90)], [(70, 65), (72, 78), (80, 90)], [(42, 74), (50, 84), (50, 96)])]; c.stroke([(8, 52), (30, 50), (70, 50), (92, 52)], 2.6)
@ability
def harvest_moon(c): moon(c, 46, 48, 36); [c.leaf(x, y, a, 22, .46) for x, y, a in ((58, 60, -50), (66, 74, -20), (52, 82, 20), (72, 48, -70))]; c.star(80, 24, 10, 3.4)
@art(128)
def lock(c): c.stroke([(30, 48), (30, 26), (50, 14), (70, 26), (70, 48)], 9, taper=False); c.shape([(20, 46), (80, 46), (80, 90), (20, 90)], CREAM, curve=False); c.dot(50, 64, 7, INK); c.shape([(47, 66), (53, 66), (55, 80), (45, 80)], INK, curve=False)


# ---- achievement badges: 128 px, cream on transparent; CLEAR strokes cut the detail ----
def medal(c): c.stroke([(50 + math.cos(a) * 45, 50 + math.sin(a) * 45) for a in np.linspace(0, 6.283, 60)], 3.4, CREAM, curve=False, wob=.05, taper=False)
def arc(cx, cy, R, a0, a1, n=40): return [(cx + math.cos(a) * R, cy + math.sin(a) * R) for a in np.linspace(a0, a1, n)]
def cut(c, pts, w=2.4): c.stroke(pts, w, CLEAR, curve=False, wob=0, taper=False)
def flake(c, x, y, R, w=2.6):
    for k in range(6):
        a = math.radians(k * 60 - 90); c.stroke([(x, y), (x + math.cos(a) * R, y + math.sin(a) * R)], w, CREAM, curve=False, wob=0, taper=False)
        for t in (.55,):
            bx, by = x + math.cos(a) * R * t, y + math.sin(a) * R * t
            for s in (-1, 1):
                b = a + s * .6; c.stroke([(bx, by), (bx + math.cos(b) * R * .3, by + math.sin(b) * R * .3)], w * .8, CREAM, curve=False, wob=0, taper=False)


@art(128)
def badge_first_blood(c):
    medal(c)
    for dx in (-9, -4.5, 0, 4.5, 9):
        c.stroke([(50, 86), (50 + dx * 2.5, 30)], 4.6, CREAM, curve=False, wob=0, taper=False)
        c.dot(50 + dx * 2.5, 26, 5.0, CREAM, sq=1.4)
    c.stroke([(26, 62), (74, 62)], 5.0, CLEAR, curve=False, wob=0, taper=False)
    c.stroke([(14, 24), (86, 94)], 5.6, CLEAR, curve=False, wob=0, taper=False)


@art(128)
def badge_harvest_warden(c):
    medal(c)
    c.shape([(30, 26), (70, 26), (72, 56), (50, 82), (28, 56)], CREAM, curve=False)
    cut(c, [(38, 36), (62, 72)], 3.0); cut(c, [(62, 36), (38, 72)], 3.0)
    c.dot(50, 54, 4, CLEAR)


@art(128)
def badge_festival_king(c):
    medal(c)
    c.shape([(26, 66), (22, 34), (38, 48), (50, 24), (62, 48), (78, 34), (74, 66)], CREAM, curve=False)
    c.shape([(26, 66), (74, 66), (72, 76), (28, 76)], CREAM, curve=False)
    for x in (34, 50, 66): c.dot(x, 71, 2.6, CLEAR)
    for x, y in ((22, 34), (50, 24), (78, 34)): c.dot(x, y, 3.0, CREAM)


@art(128)
def badge_hollow_stag(c):
    medal(c)
    c.shape([(34, 36), (66, 36), (72, 56), (60, 80), (50, 94), (40, 80), (28, 56)], CREAM, curve=True)
    c.stroke([(38, 40), (22, 14)], 6.4, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(26, 22), (8, 16)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(62, 40), (78, 14)], 6.4, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(74, 22), (92, 16)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.dot(42, 56, 5.6, CLEAR); c.dot(58, 56, 5.6, CLEAR)
    c.dot(50, 80, 3.0, CLEAR)


@art(128)
def badge_keeper_of_seasons(c):
    c.dot(50, 50, 33, CREAM)
    cut(c, [(50, 14), (50, 86)], 2.6); cut(c, [(14, 50), (86, 50)], 2.6)
    for x, y in ((32, 32), (68, 32), (68, 68), (32, 68)): c.dot(x, y, 3.2, CREAM)


@art(128)
def badge_winter_crown(c):
    medal(c)
    c.shape([(26, 36), (74, 36), (74, 44), (26, 44)], CREAM, curve=False)
    for x in (30, 40, 50, 60, 70):
        c.shape([(x - 4, 44), (x + 4, 44), (x, 72)], CREAM, curve=False)
    for x in (26, 50, 74): c.shape([(x - 5, 36), (x, 22), (x + 5, 36)], CREAM, curve=False)


@art(128)
def badge_first_win(c):
    medal(c)
    c.dot(76, 28, 12, CREAM)
    c.dot(48, 46, 22, CREAM)
    cut(c, [(46, 50), (46, 88)], 2.4)
    c.shape([(44, 62), (52, 62), (54, 88), (42, 88)], CREAM, curve=False)
    cut(c, arc(76, 28, 17, 3.3, 6.2, 30), 2.4)
    c.stroke([(24, 90), (72, 90)], 3.0, CREAM, curve=False, wob=0, taper=False)


@art(128)
def badge_witch_win(c):
    medal(c)
    c.shape([(50, 12), (34, 62), (66, 62)], CREAM, curve=False)
    c.dot(50, 64, 26, CREAM, sq=.22)
    cut(c, [(38, 54), (62, 54)], 2.8)
    c.dot(50, 54, 3.0, CLEAR)
    c.dot(50, 30, 3.0, CLEAR)


@art(128)
def badge_reaper_win(c):
    medal(c)
    c.stroke([(30, 92), (56, 40)], 4.4, CREAM, curve=False, wob=0, taper=False)
    blade = arc(64, 36, 36, 3.0, 4.5, 24) + arc(64, 36, 24, 4.5, 3.0, 24)
    c.shape(blade, CREAM, curve=False, wob=0)
    cut(c, arc(64, 36, 30, 3.3, 4.2, 20), 1.8)


@art(128)
def badge_huntsman_win(c):
    medal(c)
    c.stroke([(32, 14), (16, 50), (32, 86)], 3.8, CREAM, curve=True, wob=0, taper=False)
    c.stroke([(32, 14), (32, 86)], 1.2, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(34, 50), (84, 50)], 2.6, CREAM, curve=False, wob=0, taper=False)
    c.shape([(92, 50), (76, 42), (78, 50), (76, 58)], CREAM, curve=False)
    c.stroke([(34, 50), (26, 42)], 2.2, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(34, 50), (26, 58)], 2.2, CREAM, curve=False, wob=0, taper=False)


@art(128)
def badge_scarecrow_win(c):
    medal(c)
    c.dot(50, 30, 13, CREAM)
    c.shape([(30, 26), (70, 26), (50, 2)], CREAM, curve=False)
    c.stroke([(24, 26), (76, 26)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(10, 52), (90, 52)], 8.0, CREAM, curve=False, wob=0, taper=False)
    c.shape([(36, 52), (64, 52), (72, 92), (28, 92)], CREAM, curve=False)
    c.dot(45, 30, 2.6, CLEAR); c.dot(55, 30, 2.6, CLEAR)
    c.stroke([(10, 52), (2, 68)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(90, 52), (98, 68)], 5.0, CREAM, curve=False, wob=0, taper=False)


@art(128)
def badge_all_characters(c):
    medal(c)
    c.shape([(20, 42), (48, 42), (34, 12)], CREAM, curve=False)
    c.stroke([(14, 44), (54, 44)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(56, 46), (76, 20)], 4.6, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(68, 16), (92, 18), (84, 34)], 5.4, CREAM, curve=True, wob=0, taper=False)
    c.stroke([(30, 52), (14, 68), (30, 84)], 4.6, CREAM, curve=True, wob=0, taper=False)
    c.stroke([(30, 52), (30, 84)], 1.8, CREAM, curve=False, wob=0, taper=False)
    loc = [(-11, -3), (-3, -4.5), (0, 1), (3, -4.5), (11, -3), (4, 4), (0, 2), (-4, 4)]
    c.shape([(66 + u * 1.5, 70 + v * 1.5) for u, v in loc], CREAM, curve=False)


@art(128)
def badge_early_frost(c):
    medal(c)
    for k in range(6):
        a = math.radians(k * 60 - 90)
        c.stroke([(50, 50), (50 + math.cos(a) * 32, 50 + math.sin(a) * 32)], 3.0, CREAM, curve=False, wob=0, taper=False)
        for s in (-1, 1):
            b = a + s * .7; bx, by = 50 + math.cos(a) * 18, 50 + math.sin(a) * 18
            c.stroke([(bx, by), (bx + math.cos(b) * 10, by + math.sin(b) * 10)], 2.2, CREAM, curve=False, wob=0, taper=False)
    c.dot(50, 50, 4.4, CREAM)


@art(128)
def badge_hard_winter(c):
    medal(c)
    c.stroke([(22, 30), (78, 30)], 6.0, CREAM, curve=False, wob=0, taper=False)
    for x, L in ((30, 40), (50, 56), (70, 34)):
        c.shape([(x - 5, 32), (x + 5, 32), (x, 32 + L)], CREAM, curve=False)
    c.dot(42, 22, 4, CREAM); c.dot(62, 22, 4, CREAM)


@art(128)
def badge_last_leaf(c):
    medal(c)
    c.stroke([(14, 96), (28, 88)], 3.0, CREAM, curve=False, wob=0, taper=False)
    c.leaf(28, 88, -60, 68, .42, CREAM, None, None)
    cut(c, [(30, 84), (60, 30)], 1.8)


def ring_of_leaves(c, n, R, L, w=.42, off=0.0):
    for k in range(n):
        a = k * 2 * math.pi / n + off
        c.leaf(50 + math.cos(a) * R, 50 + math.sin(a) * R, math.degrees(a), L, w, CREAM, None, None)


@art(128)
def badge_endless(c):
    medal(c)
    ring_of_leaves(c, 10, 22, 18)


@art(128)
def badge_endless_deep(c):
    medal(c)
    ring_of_leaves(c, 12, 30, 14, .4)
    ring_of_leaves(c, 6, 10, 8, .4, .3)


@art(128)
def badge_hundred_kills(c):
    medal(c)
    c.stroke([(28, 92), (46, 32)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(46, 32), (70, 22), (88, 40)], 4.0, CREAM, curve=True, wob=0, taper=False)
    c.dot(46, 32, 4.4, CREAM)
    for x, y in ((62, 40), (74, 46), (82, 56)): c.stroke([(x, y), (x + 4, y + 4)], 2.0, CREAM, curve=False, wob=0, taper=False)


@art(128)
def badge_five_hundred_kills(c):
    medal(c)
    c.shape([(6, 94), (94, 94), (70, 60), (30, 60)], CREAM, curve=False)
    for x in (14, 34, 54, 74, 94):
        c.stroke([(x, 94), (50 + (x - 50) * .25, 60)], 5.0, CLEAR, curve=False, wob=0, taper=False)
    c.stroke([(50, 60), (50, 30)], 6.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(50, 40), (38, 26)], 5.0, CREAM, curve=False, wob=0, taper=False)
    c.stroke([(50, 36), (62, 22)], 5.0, CREAM, curve=False, wob=0, taper=False)


@art(128)
def badge_elites(c):
    medal(c)
    c.dot(50, 58, 34, CREAM, sq=.85)
    for dx in (-18, 0, 18): cut(c, [(50 + dx + math.cos(a) * 12 * (1 if dx == 0 else .7), 58 + math.sin(a) * 26) for a in np.linspace(-1.5, 1.5, 20)], 2.0)
    c.shape([(46, 26), (54, 26), (56, 36), (44, 36)], CREAM, curve=False)
    c.leaf(54, 30, -40, 18, .45, CREAM, None, None)


@art(128)
def badge_big_hit(c):
    medal(c)
    c.shape([(14, 80), (60, 46), (66, 58), (20, 92)], CREAM, curve=False)
    c.dot(72, 34, 20, CREAM, sq=1.0)
    for r in (13, 7): cut(c, arc(72, 34, r, 0, 6.283, 30), 2.0)


@art(128)
def badge_ten_stack(c):
    medal(c)
    for y in (84, 72, 60, 48):
        c.dot(50, y, 22, CREAM, sq=.32)
        cut(c, arc(50, y, 22, 0.1, 3.0, 20), 1.8)


@art(128)
def badge_twenty_stack(c):
    medal(c)
    for y in (84, 76, 68, 60, 52, 44, 36):
        c.dot(50, y, 22, CREAM, sq=.34)
        cut(c, arc(50, y, 22, 0.1, 3.0, 20), 1.6)
    c.star(50, 22, 9, 4, 5, fill=CREAM)


@art(128)
def badge_thirty_items(c):
    medal(c)
    c.stroke([(24, 54), (30, 26), (50, 18), (70, 26), (76, 54)], 3.6, CREAM, curve=True, wob=0, taper=False)
    c.shape([(20, 54), (80, 54), (72, 88), (28, 88)], CREAM, curve=False)
    for x in (34, 50, 66):
        for y in (60, 76): cut(c, [(x, y), (x, y + 8)], 1.4)
    c.dot(36, 44, 6.4, CREAM); c.dot(56, 40, 6.4, CREAM); c.dot(70, 46, 6.4, CREAM)


@art(128)
def badge_legendary(c):
    medal(c)
    c.star(50, 52, 38, 17, 5, fill=CREAM)
    c.star(50, 52, 19, 8, 5, fill=CLEAR)


@art(128)
def badge_three_legendary(c):
    medal(c)
    for x, y in ((50, 26), (28, 62), (72, 62)):
        c.star(x, y, 18, 8, 5, fill=CREAM)


@art(128)
def badge_rich(c):
    medal(c)
    c.stroke([(38, 40), (40, 26), (50, 22), (60, 26), (62, 40)], 3.0, CREAM, curve=True, wob=0, taper=False)
    c.shape([(34, 40), (66, 40), (80, 70), (74, 88), (26, 88), (20, 70)], CREAM, curve=True)
    cut(c, [(30, 52), (70, 52)], 2.0)
    c.dot(50, 70, 7, CLEAR)
    c.dot(50, 70, 3.2, CREAM)


@art(128)
def badge_fast_win(c):
    medal(c)
    c.shape([(26, 12), (66, 12), (66, 20), (26, 20)], CREAM, curve=False)
    c.shape([(26, 80), (66, 80), (66, 88), (26, 88)], CREAM, curve=False)
    c.stroke([(32, 20), (40, 50), (32, 80)], 3.0, CREAM, curve=True, wob=0, taper=False)
    c.stroke([(60, 20), (52, 50), (60, 80)], 3.0, CREAM, curve=True, wob=0, taper=False)
    c.shape([(44, 72), (52, 72), (58, 80), (38, 80)], CREAM, curve=False)
    flake(c, 80, 26, 12, 2.4)


@art(128)
def badge_half_collection(c):
    medal(c)
    c.stroke([(50 + math.cos(a) * 30, 50 + math.sin(a) * 30) for a in np.linspace(0, 6.283, 40)], 3.2, CREAM, curve=False, wob=0, taper=False)
    c.shape(arc(50, 50, 24, -1.5708, 1.5708, 24) + [(50, 50)], CREAM, curve=False)


@art(128)
def badge_full_collection(c):
    medal(c)
    for x in (26, 50, 74):
        for y in (26, 50, 74):
            c.shape([(x - 11, y - 11), (x + 11, y - 11), (x + 11, y + 11), (x - 11, y + 11)], CREAM, curve=False)


# ---- ammunition icons for the HUD: 128 px cream on transparent, judged at 64 px ----
@art(128)
def ammo_seed(c):
    c.dot(50, 54, 32, CREAM, sq=1.2)
    c.stroke([(50, 22), (50, 86)], 6.0, CLEAR, curve=True, wob=0, taper=False)
    c.stroke([(18, 30), (4, 14)], 5.6, CREAM, curve=False, wob=0, taper=False)
    c.dot(4, 12, 4.0, CREAM)


@art(128)
def ammo_scythe(c):
    blade = [(50 + math.cos(a) * 46, 50 + math.sin(a) * 46) for a in np.linspace(3.4, 5.4, 30)] + [(50 + math.cos(a) * 22, 50 + math.sin(a) * 22) for a in np.linspace(5.4, 3.4, 30)]
    c.shape(blade, CREAM, curve=False, wob=.05)
    c.stroke([(48, 42), (26, 104)], 8.0, CREAM, curve=False, wob=.04, taper=False)
    c.stroke([(40, 60), (34, 74)], 5.6, CLEAR, curve=False, wob=0, taper=False)


@art(128)
def ammo_arrow(c):
    c.stroke([(10, 88), (78, 32)], 7.0, CREAM, curve=False, wob=.04, taper=False)
    c.shape([(98, 16), (72, 24), (86, 40)], CREAM, curve=False)
    c.shape([(10, 88), (4, 66), (26, 82)], CREAM, curve=False)
    c.shape([(10, 88), (30, 102), (18, 110)], CREAM, curve=False)


def crow_glyph(c, x, y, s=1.0, flip=1, fill=CREAM):
    """A crow in profile: body, head and beak, a swept wing and tail. Eye is a transparent cut."""
    f = lambda u, v: (x + flip * u * s, y + v * s)
    c.dot(x, y, 17 * s, fill, sq=.55)
    c.dot(*f(-16, -8), 9 * s, fill)
    c.shape([f(-22, -12), f(-36, -5), f(-22, -3)], fill, curve=False)
    c.shape([f(-4, -4), f(30, -18), f(22, 6), f(-2, 8)], fill, curve=False)
    c.shape([f(12, 2), f(36, 16), f(28, 20), f(8, 10)], fill, curve=False)
    c.dot(*f(-18, -10), 2.4 * s, CLEAR)


@art(128)
def ammo_crow(c):
    crow_glyph(c, 50, 50, 1.2, 1)



def main():
    import ability_art  # noqa: F401  (registers the ability plates into A)
    out = sys.argv[1]; only = sys.argv[2:]; os.makedirs(out, exist_ok=True)
    for n, f in A.items():
        if not only or n in only: f().grain().done().save(os.path.join(out, n + ".png"))


if __name__ == "__main__": main()
