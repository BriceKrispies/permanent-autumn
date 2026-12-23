"""Item emblems, common tier (items 5-39). Registered into items_art.I with the same @item decorator."""
from items_art import *

TAN = shade(BROWN, 1.5)
ASH = (190, 150, 100)
STRAW = (222, 190, 110)
SACK = (206, 170, 112)
NEST = (176, 130, 80)
GOURD = shade(GOLD, .75)
JAM = (86, 34, 84)
PURPLE = (92, 58, 118)
BLACKISH = (58, 60, 84)
TURNIP = (226, 196, 150)
PEAR = (226, 214, 120)


def P(c, pts, fill, w=2.2, curve=False): return c.shape(pts, fill, INK, w, curve, .12)


def ring(c, x, y, rx, ry, w, col=INK): c.stroke([(x + math.cos(a) * rx, y + math.sin(a) * ry) for a in np.linspace(0, 6.283, 30)], w, col, curve=False, wob=.08, taper=False)


def disc(c, x, y, r, fill, sq=1.0, w=2.0): c.shape([(x + math.cos(a) * r, y + math.sin(a) * r * sq) for a in np.linspace(0, 6.283, 18, endpoint=False)], fill, INK, w, True, .1)


def rod(c, pts, w, col, taper=False):
    c.stroke(pts, w + 2.4, INK, curve=False, wob=.05, taper=taper)
    c.stroke(pts, w, col, curve=False, wob=.08, taper=taper)


def pale(c, pts, w=1.8): c.stroke(pts, w, PALE, curve=False, wob=.05, taper=True)


@item
def whetstone(c):
    P(c, [(10, 60), (90, 60), (92, 80), (84, 88), (16, 88), (8, 80)], GREY, 2.4)
    rod(c, [(38, 60), (42, 42), (58, 42), (62, 60)], 6, BROWN)
    c.hatch((16, 72), (84, 72), 4, 12, 6, 1.6, shade(GREY, .6))
    pale(c, [(16, 66), (42, 66)], 2.4)


@item
def cider_jug(c):
    P(c, [(38, 28), (62, 28), (64, 38), (78, 52), (84, 72), (78, 90), (22, 90), (16, 72), (22, 52), (36, 38)], TAN)
    P(c, [(41, 14), (59, 14), (59, 28), (41, 28)], BROWN, 1.8)
    P(c, [(34, 36), (66, 36), (68, 46), (32, 46)], PALE, 1.6)
    c.stroke([(38, 40), (56, 40)], 1.2, INK, curve=False, wob=0, taper=False)
    c.stroke([(20, 70), (80, 70)], 3.2, BLUE, curve=False, wob=.05, taper=False)
    c.hatch((24, 56), (38, 84), 5, 14, 80, 1.6, shade(TAN, .6))
    pale(c, [(28, 56), (25, 66)], 2.4)


@item
def bellrope(c):
    bell(c, 50, 34, .78, GOLD)
    for i, y in enumerate((70, 78, 86)):
        ring(c, 50, y, 30 - i * 2, 6.5, 7, INK)
        ring(c, 50, y, 30 - i * 2, 6.5, 4.4, BROWN if i % 2 == 0 else shade(BROWN, .7))


@item
def crow_feather(c):
    P(c, [(50, 4), (62, 22), (67, 50), (60, 76), (50, 94), (40, 76), (33, 50), (38, 22)], BLACKISH)
    c.stroke([(50, 96), (50, 6)], 2.4, PALE, curve=False, wob=0, taper=False)
    for y in range(18, 88, 9):
        c.stroke([(50, y), (60, y - 8)], 1.1, INK, curve=False, wob=0, taper=False)
        c.stroke([(50, y), (40, y - 8)], 1.1, INK, curve=False, wob=0, taper=False)
    pale(c, [(44, 26), (42, 46)], 2.2)


@item
def tallow_candle(c):
    P(c, [(36, 44), (64, 44), (66, 88), (34, 88)], PALE)
    c.shape([(50, 4), (60, 20), (58, 34), (50, 40), (42, 34), (40, 20)], GOLD, INK, 2.0, True, .12)
    c.shape([(50, 20), (54, 30), (50, 36), (46, 30)], PALE, curve=False)
    c.stroke([(50, 40), (50, 44)], 2.0, INK, curve=False, wob=0, taper=False)
    c.stroke([(62, 26), (74, 16), (66, 6), (78, 2)], 2.2, GREY, curve=True, wob=.05, taper=True)
    c.stroke([(38, 46), (38, 56)], 2.4, PALE, curve=False, wob=0, taper=False)
    c.hatch((60, 50), (62, 84), 5, 12, 80, 1.5, shade(PALE, .7))


@item
def pitchfork(c):
    rod(c, [(50, 42), (50, 96)], 4.6, BROWN)
    P(c, [(38, 36), (62, 36), (62, 43), (38, 43)], GREY, 1.8)
    for x, top in ((30, 8), (50, 2), (70, 8)):
        P(c, [(x - 4, 38), (x - 4, top + 8), (x, top), (x + 4, top + 8), (x + 4, 38)], GREY, 2.0)
    pale(c, [(47, 30), (47, 10)], 1.4)
    c.hatch((34, 40), (66, 40), 3, 6, 90, 1.2, shade(GREY, .6))


@item
def pinecone(c):
    P(c, [(50, 6), (66, 20), (76, 46), (70, 76), (50, 90), (30, 76), (24, 46), (34, 20)], shade(BROWN, 1.35))
    for row, y in enumerate((26, 40, 54, 68)):
        for x in ((36, 50, 64) if row % 2 == 0 else (30, 43, 57, 70)):
            c.stroke([(x - 6, y), (x, y + 7), (x + 6, y)], 1.6, INK, curve=False, wob=0, taper=False)
    rod(c, [(50, 86), (58, 98)], 4.4, BROWN)
    pale(c, [(38, 34), (36, 52)], 2.0)
    c.hatch((68, 34), (74, 70), 4, 10, 70, 1.5, shade(BROWN, .6))


@item
def scythe_handle(c):
    rod(c, [(24, 94), (60, 30)], 4.4, ASH)
    c.stroke([(60, 30), (74, 12), (88, 12), (94, 30), (90, 46)], 9.4, INK, curve=True, wob=.05, taper=True)
    c.stroke([(60, 30), (74, 12), (88, 12), (94, 30), (90, 46)], 6.6, GREY, curve=True, wob=.05, taper=True)
    pale(c, [(70, 16), (84, 16)], 1.5)


@item
def wool_scarf(c):
    pts = [(50 + math.cos(t) * (4 + 32 * t / (2 * math.pi * 2.3)), 50 + math.sin(t) * (4 + 30 * t / (2 * math.pi * 2.3))) for t in np.linspace(0, 2 * math.pi * 2.3, 90)]
    c.stroke(pts, 12.4, INK, curve=False, wob=0, taper=False)
    c.stroke(pts, 9.0, RED, curve=False, wob=.05, taper=False)
    for i in range(0, 90, 6):
        x, y = pts[i]
        c.stroke([(x - 2.4, y - 2.4), (x + 2.4, y + 2.4)], 1.2, DARKRED, curve=False, wob=0, taper=False)
    x, y = pts[-1]
    for dx in (-4, 0, 4): c.stroke([(x + dx, y + 2), (x + dx * .6, y + 9)], 1.8, RED, curve=False, wob=0, taper=False)
    pale(c, [(36, 30), (50, 22), (62, 26)], 1.8)


@item
def seed_pouch(c):
    P(c, [(30, 40), (70, 40), (80, 64), (76, 86), (60, 94), (40, 94), (24, 86), (20, 64)], shade(GOLD, .85))
    P(c, [(34, 34), (66, 34), (68, 44), (32, 44)], BROWN, 1.8)
    c.stroke([(50, 40), (42, 28)], 2.4, BROWN, curve=False, wob=0, taper=False)
    c.stroke([(50, 40), (60, 28)], 2.4, BROWN, curve=False, wob=0, taper=False)
    for x, y in ((12, 84), (16, 94), (86, 88), (92, 78), (30, 99)): c.dot(x, y, 2.8, GOLD)
    c.hatch((30, 60), (72, 84), 5, 12, 40, 1.6, shade(GOLD, .55))
    pale(c, [(34, 54), (30, 70)], 2.2)


@item
def blackberry_jam(c):
    P(c, [(24, 40), (76, 40), (78, 88), (22, 88)], JAM)
    P(c, [(16, 24), (84, 24), (86, 40), (14, 40)], PALE, 1.8)
    c.stroke([(22, 42), (78, 42)], 2.0, BROWN, curve=False, wob=0, taper=False)
    disc(c, 50, 14, 12, PURPLE, 1.0, 2.0)
    for x, y in ((44, 9), (52, 8), (58, 14), (46, 18), (54, 19), (40, 15)): c.dot(x, y, 1.9, shade(PURPLE, .6))
    c.dot(43, 6, 1.9, PALE)
    c.hatch((26, 52), (40, 84), 4, 10, 80, 1.4, shade(JAM, 1.6))
    pale(c, [(30, 52), (30, 76)], 2.2)


@item
def tallow_dip(c):
    P(c, [(28, 64), (72, 64), (66, 92), (34, 92)], GREY, 2.2)
    P(c, [(25, 60), (75, 60), (75, 67), (25, 67)], shade(GREY, 1.25), 1.8)
    P(c, [(42, 38), (58, 38), (58, 62), (42, 62)], PALE, 2.0)
    c.shape([(50, 14), (58, 28), (54, 38), (46, 38), (42, 28)], GOLD, INK, 2.0, True, .12)
    c.shape([(50, 26), (53, 32), (50, 36), (47, 32)], PALE, curve=False)
    c.stroke([(44, 40), (44, 48)], 2.0, PALE, curve=False, wob=0, taper=False)
    c.hatch((34, 72), (66, 86), 4, 10, 60, 1.4, shade(GREY, .6))
    pale(c, [(32, 70), (36, 84)], 2.2)


def boot(c, x0, y0, flip):
    p = lambda a, b: (x0 + (-a if flip else a), y0 + b)
    P(c, [p(0, 0), p(22, 0), p(24, 40), p(40, 52), p(44, 66), p(36, 76), p(0, 76), p(0, 58), p(6, 46)], STRAW)
    c.stroke([p(0, 6), p(22, 6)], 2.4, BROWN, curve=False, wob=0, taper=False)
    c.hatch(p(4, 12), p(18, 44), 5, 10, 30, 1.3, shade(STRAW, .6))
    c.stroke([p(5, 20), p(10, 30)], 1.8, PALE, curve=False, wob=0, taper=True)


@item
def straw_boots(c):
    boot(c, 4, 12, False)
    boot(c, 96, 12, True)


@item
def shepherds_crook(c):
    rod(c, [(42, 94), (42, 30)], 5.0, BROWN)
    rod(c, [(42, 30), (42, 16), (54, 8), (68, 14), (70, 28), (60, 38), (50, 34)], 5.0, BROWN)
    c.stroke([(40, 80), (40, 40)], 1.6, shade(BROWN, 1.6), curve=False, wob=.05, taper=True)


@item
def bramble_wreath(c):
    pts = [(50 + math.cos(a) * (30 + 3 * math.sin(7 * a)), 50 + math.sin(a) * (30 + 3 * math.sin(7 * a))) for a in np.linspace(0, 6.283, 80)]
    c.stroke(pts, 6.6, INK, curve=False, wob=0, taper=False)
    c.stroke(pts, 4.2, shade(BROWN, .85), curve=False, wob=.05, taper=False)
    for k, a in enumerate((0.2, 1.3, 2.4, 3.6, 4.7, 5.6)):
        x, y = 50 + math.cos(a) * 30, 50 + math.sin(a) * 30
        c.leaf(x, y, math.degrees(a) + 70 * (1 if k % 2 else -1), 16, .42, GREEN, INK, INK)
    for a in np.linspace(0.6, 6.0, 9):
        x, y = 50 + math.cos(a) * 30, 50 + math.sin(a) * 30
        c.shape([(x + math.cos(a + 1.5) * 1.6, y + math.sin(a + 1.5) * 1.6), (x + math.cos(a) * 7, y + math.sin(a) * 7), (x + math.cos(a - 1.5) * 1.6, y + math.sin(a - 1.5) * 1.6)], PALE, INK, 1.2, curve=False)
    for a in (0.9, 2.9, 4.2, 5.9):
        x, y = 50 + math.cos(a) * 30, 50 + math.sin(a) * 30
        disc(c, x, y, 4.2, PURPLE, 1.0, 1.8)
        c.dot(x - 1.4, y - 1.4, 1.1, PALE)


@item
def wind_chime(c):
    P(c, [(14, 12), (86, 12), (86, 20), (14, 20)], BROWN, 2.0)
    for x, n, col, bottom in ((32, 6, GREY, 62), (50, 6, shade(GREY, 1.3), 76), (68, 6, GREY, 58)):
        c.stroke([(x, 20), (x, 36)], 1.2, INK, curve=False, wob=0, taper=False)
        P(c, [(x - 4.5, 36), (x + 4.5, 36), (x + 4.5, bottom), (x - 4.5, bottom)], col, 1.8)
        pale(c, [(x - 2, 40), (x - 2, bottom - 4)], 1.4)
    rod(c, [(50, 20), (50, 80)], 1.2, INK)
    disc(c, 50, 84, 7, BROWN, 1.0, 2.0)


@item
def honey_jar(c):
    rod(c, [(56, 44), (80, 6)], 4.0, BROWN)
    c.dot(81, 6, 4.4, BROWN)
    P(c, [(30, 46), (70, 46), (82, 60), (84, 80), (72, 92), (28, 92), (16, 80), (18, 60)], TAN, 2.2, True)
    P(c, [(26, 38), (74, 38), (76, 48), (24, 48)], shade(TAN, 1.12), 2.0)
    P(c, [(18, 58), (82, 58), (82, 64), (76, 70), (70, 64), (64, 74), (58, 64), (50, 66), (44, 62), (38, 70), (32, 62), (24, 66), (18, 62)], GOLD, 1.8)
    c.hatch((24, 72), (40, 88), 4, 10, 70, 1.5, shade(TAN, .6))
    pale(c, [(30, 60), (28, 78)], 2.4)


@item
def ember_lamp(c):
    P(c, [(34, 84), (66, 84), (70, 92), (30, 92)], GREY, 2.0)
    P(c, [(36, 40), (64, 40), (68, 84), (32, 84)], (255, 197, 75))
    c.stroke([(50, 40), (50, 84)], 2.0, INK, curve=False, wob=0, taper=False)
    c.stroke([(36, 62), (64, 62)], 2.0, INK, curve=False, wob=0, taper=False)
    P(c, [(28, 40), (72, 40), (60, 30), (40, 30)], GREY, 2.0)
    disc(c, 50, 25, 4, GREY, 1.0, 1.8)
    c.shape([(50, 50), (56, 60), (52, 70), (48, 70), (44, 60)], ORANGE, INK, 1.6, True, .1)
    for a in np.linspace(0.3, 5.9, 7):
        c.stroke([(50 + math.cos(a) * 40, 60 + math.sin(a) * 40), (50 + math.cos(a) * 46, 60 + math.sin(a) * 46)], 2.4, GOLD, curve=False, wob=.05, taper=False)
    pale(c, [(38, 46), (38, 78)], 2.0)


@item
def cricket_cage(c):
    P(c, [(24, 40), (50, 22), (76, 40), (76, 84), (24, 84)], shade(BROWN, 1.3), 2.2)
    c.shape([(34, 44), (50, 32), (66, 44), (66, 78), (34, 78)], BLACKISH, curve=False)
    c.shape([(36, 74), (50, 60), (64, 74), (62, 84), (38, 84)], (86, 150, 70), INK, 1.8, True, .1)
    c.dot(50, 68, 3.2, PALE)
    c.stroke([(46, 62), (30, 44)], 1.4, INK, curve=False, wob=0, taper=False)
    c.stroke([(54, 62), (70, 44)], 1.4, INK, curve=False, wob=0, taper=False)
    for x in (34, 42, 58, 66): c.stroke([(x, 36), (x, 84)], 1.6, INK, curve=False, wob=0, taper=False)
    for y in (56, 70): c.stroke([(24, y), (76, y)], 1.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(42, 30), (50, 14), (58, 30)], 3.0, GREY, curve=True, wob=0, taper=False)


@item
def mulled_wine(c):
    c.stroke([(72, 46), (84, 48), (84, 70), (72, 74)], 6.0, INK, curve=True, wob=0, taper=False)
    c.stroke([(72, 46), (84, 48), (84, 70), (72, 74)], 2.6, PALE, curve=True, wob=0, taper=False)
    P(c, [(24, 36), (72, 36), (68, 88), (28, 88)], DARKRED)
    c.dot(48, 36, 24, shade(RED, .9), sq=.2)
    rod(c, [(58, 34), (84, 8)], 4.0, BROWN)
    for x in (34, 44): c.stroke([(x, 22), (x - 4, 14), (x + 2, 6)], 2.0, GREY, curve=True, wob=.05, taper=True)
    pale(c, [(32, 48), (32, 74)], 2.4)


@item
def corn_dolly(c):
    P(c, [(34, 46), (66, 46), (74, 92), (26, 92)], STRAW)
    for i in range(5):
        c.stroke([(32 + i * 8, 46), (42 + i * 8, 92)], 1.4, INK, curve=False, wob=0, taper=False)
        c.stroke([(42 + i * 8, 46), (32 + i * 8, 92)], 1.0, shade(STRAW, .7), curve=False, wob=0, taper=False)
    rod(c, [(34, 56), (14, 66)], 3.2, STRAW)
    rod(c, [(66, 56), (86, 66)], 3.2, STRAW)
    disc(c, 50, 30, 15, STRAW, 1.0, 2.0)
    c.stroke([(38, 26), (50, 22), (62, 26)], 1.2, INK, curve=True, wob=0, taper=False)
    P(c, [(50, 46), (42, 40), (42, 52)], RED, 1.4)
    P(c, [(50, 46), (58, 40), (58, 52)], RED, 1.4)


@item
def pear_preserve(c):
    P(c, [(26, 36), (74, 36), (74, 88), (26, 88)], (196, 226, 224), 2.2)
    P(c, [(22, 22), (78, 22), (80, 34), (20, 34)], shade(TAN, 1.1), 2.0)
    c.stroke([(34, 34), (30, 88)], 1.4, BROWN, curve=False, wob=0, taper=False)
    c.stroke([(66, 34), (70, 88)], 1.4, BROWN, curve=False, wob=0, taper=False)
    for x, y, s in ((40, 52, 1.0), (60, 58, 1.0)):
        P(c, [(x - 6 * s, y - 8 * s), (x + 4 * s, y - 9 * s), (x + 8 * s, y - 2 * s), (x + 6 * s, y + 8 * s), (x, y + 14 * s), (x - 7 * s, y + 6 * s)], PEAR, 1.6, True)
        c.stroke([(x - 2, y - 10), (x - 1, y - 16)], 1.8, BROWN, curve=False, wob=0, taper=False)
        c.dot(x, y + 2, 1.6, shade(PEAR, .6))
    pale(c, [(31, 50), (31, 78)], 2.2)


@item
def tin_whistle(c):
    d = np.array([72.0, -40.0]); d /= np.linalg.norm(d); n = np.array([-d[1], d[0]]) * 7
    p0 = np.array([12.0, 70.0]); p1 = np.array([84.0, 30.0])
    P(c, [tuple(p0 + n), tuple(p1 + n), tuple(p1 - n), tuple(p0 - n)], GREY, 2.4)
    P(c, [(2, 62), (14, 52), (20, 76), (8, 84)], shade(GREY, 1.3), 2.2)
    for t in (.4, .55, .7): c.dot(12 + 72 * t, 70 - 40 * t, 3.0, INK)
    c.stroke([(92, 26), (88, 16), (96, 14)], 2.2, BROWN, curve=True, wob=0, taper=False)
    ring(c, 90, 22, 9, 9, 3.2, BROWN)
    pale(c, [(20, 64), (76, 36)], 2.2)


@item
def pewter_mug(c):
    P(c, [(26, 30), (68, 30), (70, 88), (28, 88)], shade(GREY, 1.2))
    c.stroke([(26, 44), (69, 44)], 1.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(27, 76), (70, 76)], 1.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(68, 38), (84, 40), (84, 70), (68, 72)], 7.0, INK, curve=True, wob=0, taper=False)
    c.stroke([(68, 38), (84, 40), (84, 70), (68, 72)], 4.0, shade(GREY, 1.2), curve=True, wob=0, taper=False)
    c.stroke([(26, 32), (68, 32)], 3.2, shade(GREY, 1.4), curve=False, wob=0, taper=False)
    c.hatch((36, 50), (40, 84), 6, 12, 80, 1.4, shade(GREY, .6))
    pale(c, [(32, 38), (32, 80)], 2.6)


@item
def turnip_lantern(c):
    P(c, [(20, 58), (26, 42), (40, 30), (60, 30), (74, 42), (80, 58), (74, 80), (56, 92), (44, 92), (26, 80)], TURNIP, 2.2, True)
    P(c, [(26, 42), (74, 42), (62, 30), (38, 30)], PURPLE, 1.6)
    rod(c, [(50, 92), (54, 100)], 2.6, BROWN)
    c.leaf(50, 32, -115, 22, .45, GREEN, INK, INK)
    c.leaf(50, 32, -65, 22, .45, GREEN, INK, INK)
    c.shape([(34, 54), (44, 58), (38, 64)], GOLD, INK, 1.2, curve=False)
    c.shape([(56, 58), (66, 54), (62, 64)], GOLD, INK, 1.2, curve=False)
    c.shape([(36, 72), (44, 68), (50, 76), (56, 68), (64, 72), (60, 80), (40, 80)], GOLD, INK, 1.4, curve=False)
    c.hatch((64, 60), (74, 80), 4, 10, 70, 1.4, shade(TURNIP, .7))
    pale(c, [(28, 60), (30, 74)], 2.4)


@item
def hayrake(c):
    rod(c, [(50, 60), (50, 8)], 4.0, ASH)
    P(c, [(14, 54), (86, 54), (86, 62), (14, 62)], BROWN, 2.0)
    P(c, [(45, 50), (55, 50), (55, 62), (45, 62)], GREY, 1.6)
    for x in (26, 42, 58, 74):
        rod(c, [(x, 62), (x + 1, 78), (x - 1, 92)], 2.6, GREY)
    pale(c, [(18, 56), (42, 56)], 1.4)


@item
def gleaners_sack(c):
    P(c, [(34, 30), (66, 30), (72, 42), (84, 70), (78, 90), (22, 90), (16, 70), (28, 42)], SACK)
    c.stroke([(32, 36), (68, 36)], 2.6, BROWN, curve=False, wob=0, taper=False)
    c.stroke([(36, 30), (50, 40), (64, 30)], 1.2, shade(BROWN, 1.3), curve=False, wob=0, taper=False)
    c.hatch((24, 58), (40, 86), 4, 12, 80, 1.4, shade(SACK, .6))
    for x, y in ((12, 92), (22, 97), (8, 84), (30, 96)): c.dot(x, y, 2.6, GOLD)
    pale(c, [(36, 54), (34, 72)], 2.4)


@item
def sundial(c):
    P(c, [(40, 62), (60, 62), (64, 90), (36, 90)], GREY, 2.0)
    P(c, [(26, 88), (74, 88), (78, 95), (22, 95)], shade(GREY, .85), 1.8)
    disc(c, 50, 52, 34, shade(GREY, 1.3), .5, 2.2)
    for a in np.linspace(0, 2 * math.pi, 12, endpoint=False):
        c.stroke([(50 + math.cos(a) * 26, 52 + math.sin(a) * 13), (50 + math.cos(a) * 31, 52 + math.sin(a) * 15.5)], 1.6, INK, curve=False, wob=0, taper=False)
    P(c, [(45, 54), (50, 16), (55, 54)], GOLD, 1.6)
    P(c, [(50, 54), (76, 62), (52, 58)], BLACKISH, 1.2)
    pale(c, [(32, 46), (42, 40)], 1.8)


@item
def rosehip_tea(c):
    c.shape([(10, 84), (50, 78), (90, 84), (50, 92)], BLUE, INK, 2.0, True, .1)
    P(c, [(26, 46), (74, 46), (70, 80), (60, 86), (40, 86), (30, 80)], PALE)
    c.dot(50, 46, 24, shade(BROWN, 1.2), sq=.2)
    c.stroke([(72, 54), (84, 56), (82, 72), (70, 72)], 4.0, INK, curve=True, wob=0, taper=False)
    c.stroke([(72, 54), (84, 56), (82, 72), (70, 72)], 1.6, PALE, curve=True, wob=0, taper=False)
    disc(c, 20, 26, 8, RED, 1.2, 2.0)
    c.star(20, 14, 5, 2.2, 4, fill=GREEN)
    for x in (42, 56): c.stroke([(x, 34), (x - 4, 26), (x + 2, 18)], 2.0, GREY, curve=True, wob=.05, taper=True)


@item
def gourd_flask(c):
    P(c, [(40, 36), (60, 36), (63, 44), (78, 54), (88, 68), (84, 86), (70, 96), (30, 96), (16, 86), (12, 68), (22, 54), (37, 44)], GOURD)
    P(c, [(42, 8), (58, 8), (58, 22), (42, 22)], BROWN, 2.0)
    c.stroke([(38, 34), (62, 34)], 2.0, BROWN, curve=False, wob=0, taper=False)
    c.hatch((22, 64), (40, 90), 5, 12, 80, 1.4, shade(GOLD, .5))
    pale(c, [(28, 62), (26, 78)], 2.4)


@item
def sparrow_nest(c):
    disc(c, 50, 62, 38, NEST, .55, 2.2)
    c.dot(50, 56, 30, shade(BROWN, .6), sq=.4)
    for x, y in ((38, 50), (50, 46), (62, 50)):
        disc(c, x, y, 6, PALE, 1.3, 1.6)
        c.dot(x - 1, y + 1, 1.1, INK)
    c.hatch((16, 64), (84, 52), 9, 10, 32, 1.4, INK)
    pale(c, [(22, 62), (30, 72)], 2.4)


@item
def hayloft_torch(c):
    rod(c, [(26, 94), (60, 30)], 6.0, BROWN)
    P(c, [(50, 34), (60, 22), (70, 26), (68, 40), (56, 44)], shade(BROWN, .5))
    c.shape([(56, 26), (64, 10), (72, 4), (78, 12), (74, 24), (66, 30)], ORANGE, INK, 1.8, True, .1)
    c.shape([(62, 24), (68, 14), (72, 20), (68, 26)], GOLD, curve=False)
    c.dot(70, 12, 2.0, PALE)
    c.dot(86, 6, 1.8, GOLD)
    c.dot(90, 20, 1.6, GOLD)
    c.hatch((22, 84), (46, 50), 4, 8, 70, 1.4, INK)
    pale(c, [(34, 80), (46, 62)], 1.6)


@item
def chestnut_roaster(c):
    P(c, [(14, 72), (86, 72), (78, 90), (22, 90)], GREY, 2.2)
    c.stroke([(84, 78), (96, 72)], 3.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(84, 78), (96, 72)], 1.6, BROWN, curve=False, wob=0, taper=False)
    P(c, [(26, 58), (38, 36), (54, 30), (70, 40), (76, 60), (66, 74), (42, 74)], shade(BROWN, 1.1), 2.2, True)
    c.shape([(34, 52), (54, 46), (68, 54), (54, 64), (40, 64)], (236, 206, 170), INK, 1.6, True, .1)
    c.stroke([(54, 46), (56, 64)], 1.4, INK, curve=False, wob=0, taper=False)
    c.hatch((30, 48), (72, 70), 5, 10, 35, 1.4, INK)
    for x, y in ((36, 26), (50, 18), (64, 26)): c.stroke([(x, y + 6), (x - 3, y), (x + 2, y - 6)], 1.8, GREY, curve=True, wob=0, taper=True)


@item
def mulch_heap(c):
    P(c, [(8, 88), (14, 66), (30, 48), (46, 40), (58, 44), (74, 58), (90, 84), (86, 90), (12, 90)], shade(BROWN, .9))
    c.hatch((20, 76), (80, 80), 6, 8, 20, 1.2, INK)
    for x, y, k in ((24, 70, ORANGE), (70, 74, RED), (58, 62, GOLD), (36, 60, RED)): c.leaf(x, y, (x * 7) % 180 - 90, 9, .45, k, None, None)
    c.stroke([(50, 44), (50, 22)], 3.2, GREEN, curve=False, wob=0, taper=False)
    c.leaf(50, 26, -150, 18, .5, GREEN, INK, INK)
    c.leaf(50, 24, -30, 18, .5, GREEN, INK, INK)
    pale(c, [(30, 60), (40, 50)], 1.8)


@item
def dried_sunflower(c):
    c.petals(50, 46, 38, 12, fill=(206, 140, 60), w=.36, turn=-90, heart=shade(BROWN, .8))
    for a in np.linspace(0, 6.283, 12, endpoint=False): c.dot(50 + math.cos(a) * 6, 46 + math.sin(a) * 6, 1.1, INK)
    c.stroke([(50, 82), (46, 98)], 3.4, BROWN, curve=False, wob=0, taper=False)
    c.leaf(49, 88, -20, 18, .45, GREEN, INK, INK)
