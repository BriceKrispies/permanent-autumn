"""Item emblems, uncommon, rare and legendary tiers. Registered into items_art.I with the same @item decorator."""
from items_art import *
from items_art_2 import P, ring, disc, rod, pale, TAN, ASH, STRAW, SACK, NEST, GOURD, PURPLE, BLACKISH, TURNIP, PEAR

WOOD = shade(BROWN, 1.25)
DARKBROWN = shade(BROWN, .6)
IRON = (120, 116, 128)


@item
def bread_crust(c):
    P(c, [(12, 62), (20, 36), (50, 20), (80, 36), (88, 62), (80, 80), (50, 88), (20, 80)], shade(GOLD, .95), 2.4, True)
    for pts in (((30, 40), (38, 50), (34, 60)), ((50, 26), (56, 38), (48, 46)), ((68, 42), (62, 54), (72, 62)), ((30, 70), (44, 66), (52, 76))):
        c.stroke(list(pts), 1.8, INK, curve=True, wob=0, taper=True)
    c.hatch((28, 74), (72, 74), 4, 9, 20, 1.2, shade(GOLD, .55))
    for x, y in ((40, 34), (60, 30), (72, 50), (24, 56)): c.dot(x, y, 1.1, PALE)
    pale(c, [(20, 58), (24, 46)], 2.2)


@item
def maple_sap(c):
    c.stroke([(50, 64), (50, 94)], 3.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(50, 64), (50, 94)], 1.8, BROWN, curve=False, wob=0, taper=False)
    R = [(50, 6), (58, 24), (76, 16), (71, 36), (94, 36), (80, 50), (88, 62), (62, 62), (56, 72), (50, 64)]
    pts = R + [(100 - x, y) for x, y in reversed(R[1:-1])]
    c.shape(pts, RED, INK, 2.0, False, .1)
    for x, y in ((50, 60), (50, 30), (68, 40), (32, 40), (40, 22), (72, 22)):
        c.stroke([(50, 60), (x, y)], 1.4, INK, curve=False, wob=0, taper=False) if x == 50 else c.stroke([(50, 60), (x, y)], 1.2, INK, curve=False, wob=0, taper=False)
    c.shape([(70, 74), (74, 80), (72, 88), (68, 84)], GOLD, INK, 1.6, True, .05)
    c.dot(72, 80, 1.1, PALE)
    pale(c, [(38, 30), (42, 22)], 1.6)


@item
def rosary_of_acorns(c):
    c.stroke([(10 + 80 * i / 60, 30 + 42 * math.sin(math.pi * i / 60)) for i in range(61)], 1.6, BROWN, curve=False, wob=0, taper=False)
    for k in range(7):
        t = k / 6
        x, y = 14 + 72 * t, 30 + 42 * math.sin(math.pi * t)
        disc(c, x, y + 6, 6.5, (196, 132, 64), 1.1, 1.8)
        c.shape([(x - 7, y + 3), (x, y - 1), (x + 7, y + 3), (x + 4, y + 6), (x - 4, y + 6)], BROWN, INK, 1.4, True, .05)
    pale(c, [(18, 44), (22, 52)], 1.6)


@item
def old_scythe(c):
    rod(c, [(18, 92), (56, 28)], 5.6, shade(BROWN, .9))
    c.stroke([(56, 28), (70, 10), (88, 12), (92, 32), (84, 42)], 11.0, INK, curve=True, wob=.05, taper=False)
    c.stroke([(56, 28), (70, 10), (88, 12), (92, 32), (84, 42)], 8.0, shade(IRON, 1.1), curve=True, wob=.05, taper=False)
    for x, y in ((74, 22), (84, 30), (68, 16)): c.dot(x, y, 1.8, shade(RED, .7))
    c.hatch((66, 14), (84, 14), 3, 6, 20, 1.2, INK)
    pale(c, [(70, 14), (84, 14)], 1.4)


@item
def spindle_whorl(c):
    c.stroke([(50, 6), (50, 94)], 3.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(50, 6), (50, 94)], 1.8, BROWN, curve=False, wob=0, taper=False)
    for y in (18, 24, 30, 36):
        c.stroke([(42, y), (58, y + 4)], 2.0, BLUE, curve=False, wob=0, taper=False)
    disc(c, 50, 60, 26, GREY, .42, 2.0)
    c.dot(50, 60, 4.5, INK, sq=.42)
    c.hatch((32, 56), (68, 62), 4, 8, 20, 1.2, shade(GREY, .6))
    pale(c, [(32, 56), (42, 52)], 1.6)


@item
def mistletoe_bell(c):
    bell(c, 50, 36, .8, CREAM)
    rod(c, [(50, 58), (50, 66)], 1.8, RED)
    c.leaf(50, 70, -150, 16, .5, GREEN, INK, INK)
    c.leaf(50, 70, -30, 16, .5, GREEN, INK, INK)
    c.leaf(50, 70, -90, 14, .5, GREEN, INK, INK)
    for x, y in ((40, 74), (60, 74), (50, 80)): c.dot(x, y, 2.6, PALE)
    c.stroke([(38, 46), (50, 62), (62, 46)], 1.6, RED, curve=True, wob=0, taper=False)


@item
def wind_fallen(c):
    c.stroke([(6, 72), (30, 60), (52, 66), (74, 48), (94, 52)], 2.4, GREY, curve=True, wob=.05, taper=True)
    c.stroke([(14, 36), (34, 28), (56, 34)], 1.8, GREY, curve=True, wob=.05, taper=True)
    for x, y, a, k in ((24, 56, -30, ORANGE), (54, 60, 20, GOLD), (78, 38, -60, RED)):
        c.leaf(x, y, a, 26, .46, k, INK, INK)
    c.stroke([(70, 72), (84, 66), (92, 76)], 1.6, BLUE, curve=True, wob=0, taper=True)


@item
def burrowing_mole(c):
    P(c, [(14, 90), (18, 58), (34, 38), (50, 34), (66, 38), (82, 58), (86, 90)], shade(BROWN, .9), 2.2, True)
    c.hatch((22, 70), (78, 74), 5, 9, 30, 1.2, shade(BROWN, .55))
    disc(c, 50, 58, 17, shade(GREY, .9), 1.0, 2.0)
    c.dot(42, 54, 2.0, INK); c.dot(58, 54, 2.0, INK)
    disc(c, 50, 64, 4.4, RED, 1.0, 1.4)
    P(c, [(20, 74), (30, 70), (34, 80), (24, 84)], PALE, 1.6, True)
    P(c, [(80, 74), (70, 70), (66, 80), (76, 84)], PALE, 1.6, True)
    pale(c, [(38, 46), (44, 42)], 1.6)


@item
def tithe_box(c):
    P(c, [(16, 40), (84, 40), (84, 88), (16, 88)], WOOD, 2.2)
    P(c, [(12, 26), (88, 26), (88, 40), (12, 40)], shade(WOOD, 1.15), 2.0)
    for x in (30, 50, 70): c.stroke([(x, 42), (x, 86)], 1.2, INK, curve=False, wob=0, taper=False)
    c.stroke([(14, 56), (86, 56)], 1.2, INK, curve=False, wob=0, taper=False)
    P(c, [(42, 28), (58, 28), (58, 32), (42, 32)], BLACKISH, 1.0)
    disc(c, 72, 35, 6, GOLD, 1.0, 1.6)
    P(c, [(44, 56), (56, 56), (56, 66), (44, 66)], GOLD, 1.6)
    c.dot(50, 60, 1.6, INK)
    pale(c, [(20, 46), (20, 82)], 1.8)


@item
def kiln_ember(c):
    P(c, [(14, 88), (14, 42), (30, 22), (70, 22), (86, 42), (86, 88)], shade(RED, .8), 2.2)
    for y in (46, 62, 78):
        c.stroke([(14, y), (86, y)], 1.4, INK, curve=False, wob=0, taper=False)
    for x in (34, 58): c.stroke([(x, 22), (x, 46)], 1.2, INK, curve=False, wob=0, taper=False)
    c.shape([(32, 88), (32, 60), (50, 48), (68, 60), (68, 88)], BLACKISH, INK, 2.0, True, .08)
    c.shape([(40, 84), (40, 66), (50, 60), (60, 66), (60, 84)], ORANGE, curve=True)
    c.dot(50, 74, 4.4, GOLD)
    c.dot(50, 74, 2.0, PALE)
    pale(c, [(20, 50), (22, 66)], 2.0)


@item
def weathervane(c):
    rod(c, [(50, 96), (50, 46)], 2.8, GREY)
    rod(c, [(10, 46), (90, 46)], 2.0, GREY)
    P(c, [(88, 40), (98, 46), (88, 52)], GREY, 1.6)
    c.shape([(40, 36), (52, 30), (62, 36), (68, 30), (66, 22), (74, 18), (72, 26), (80, 30), (64, 44), (52, 42)], GOLD, INK, 1.8, True, .05)
    c.shape([(70, 18), (76, 12), (78, 20)], RED, INK, 1.4, curve=False)
    c.dot(60, 32, 1.4, INK)
    c.shape([(30, 40), (40, 36), (38, 46)], GOLD, INK, 1.4, curve=False)
    c.hatch((44, 40), (58, 44), 3, 6, 30, 1.1, shade(GOLD, .6))
    pale(c, [(46, 34), (56, 34)], 1.4)


@item
def hive_brood(c):
    P(c, [(20, 90), (14, 62), (26, 34), (50, 18), (74, 34), (86, 62), (80, 90)], STRAW, 2.2, True)
    for y in (46, 60, 74):
        c.stroke([(18, y), (82, y)], 1.4, INK, curve=False, wob=0, taper=False)
    c.hatch((24, 70), (34, 90), 4, 8, 60, 1.1, shade(STRAW, .6))
    P(c, [(10, 88), (90, 88), (88, 96), (12, 96)], shade(STRAW, .85), 1.8)
    for x, y, a in ((18, 22, 20), (82, 20, -20), (84, 46, 30)):
        disc(c, x, y, 5.4, GOLD, .8, 1.4)
        c.stroke([(x - 3, y), (x + 3, y)], 1.4, INK, curve=False, wob=0, taper=False)
        c.dot(x - 6, y - 6, 3.2, PALE)
    pale(c, [(28, 40), (36, 30)], 1.8)


@item
def thistle_burr(c):
    cx, cy = 50, 60
    for k in range(18):
        a = k * math.pi / 9
        c.shape([(cx + math.cos(a - .14) * 24, cy + math.sin(a - .14) * 24), (cx + math.cos(a) * 36, cy + math.sin(a) * 36), (cx + math.cos(a + .14) * 24, cy + math.sin(a + .14) * 24)], shade(GREEN, .75), INK, 1.4, curve=False)
    disc(c, cx, cy, 24, shade(GREEN, .9), 1.0, 2.0)
    for x, y in ((40, 50), (56, 54), (48, 68), (62, 68)): c.stroke([(x - 2, y - 3), (x + 2, y + 3)], 1.4, INK, curve=False, wob=0, taper=False)
    c.shape([(38, 42), (50, 18), (62, 42), (56, 36), (50, 30), (44, 36)], PURPLE, INK, 1.6, True, .05)
    c.stroke([(50, 40), (50, 26)], 1.4, PALE, curve=False, wob=0, taper=False)
    pale(c, [(34, 62), (36, 72)], 1.8)


@item
def stone_lantern(c):
    P(c, [(26, 90), (74, 90), (70, 96), (30, 96)], GREY, 1.8)
    P(c, [(38, 72), (62, 72), (58, 90), (42, 90)], shade(GREY, .85), 2.0)
    P(c, [(44, 56), (56, 56), (56, 72), (44, 72)], shade(GREY, .8), 1.8)
    P(c, [(34, 36), (66, 36), (62, 46), (38, 46)], shade(GREY, 1.1), 2.0)
    P(c, [(38, 46), (62, 46), (60, 56), (40, 56)], GOLD, 1.8)
    P(c, [(10, 22), (90, 22), (66, 34), (34, 34)], GREY, 2.2)
    disc(c, 50, 20, 4, GREY, 1.0, 1.6)
    c.stroke([(42, 62), (42, 52)], 1.4, INK, curve=False, wob=0, taper=False)
    pale(c, [(30, 40), (34, 30)], 1.8)


@item
def scarecrow_hat(c):
    c.stroke([(50, 44), (50, 96)], 4.2, INK, curve=False, wob=0, taper=False)
    c.stroke([(50, 44), (50, 96)], 2.0, shade(BROWN, 1.1), curve=False, wob=0, taper=False)
    P(c, [(6, 46), (20, 36), (34, 30), (66, 30), (80, 36), (94, 46), (80, 52), (68, 46), (32, 46), (20, 52)], shade(BROWN, .8), 2.0)
    P(c, [(34, 32), (38, 14), (46, 6), (56, 10), (62, 4), (66, 14), (64, 32)], shade(BROWN, .7), 2.0, True)
    c.stroke([(36, 40), (64, 40)], 3.4, RED, curve=False, wob=0, taper=False)
    for x, y in ((18, 48), (46, 46), (78, 48)): c.stroke([(x, y), (x + 4, y + 6)], 1.4, INK, curve=False, wob=0, taper=False)
    c.hatch((36, 14), (58, 26), 4, 8, 60, 1.2, INK)
    pale(c, [(38, 24), (42, 14)], 1.8)


@item
def hollow_gourd(c):
    P(c, [(36, 24), (64, 24), (70, 44), (84, 66), (80, 88), (62, 96), (38, 96), (20, 88), (16, 66), (30, 44)], shade(GOLD, .9), 2.4, True)
    disc(c, 50, 24, 15, shade(GOLD, 1.2), .32, 2.0)
    disc(c, 50, 24, 10, shade(BROWN, .4), .26, 1.0)
    for x, y in ((44, 24), (54, 22), (50, 28)): c.dot(x, y, 1.8, PALE)
    disc(c, 86, 16, 8, shade(GOLD, .7), 1.0, 1.8)
    c.hatch((22, 66), (40, 90), 5, 12, 80, 1.4, shade(GOLD, .5))
    pale(c, [(26, 60), (26, 80)], 2.6)


@item
def tinder_box(c):
    P(c, [(20, 60), (80, 60), (84, 90), (16, 90)], BROWN, 2.2)
    P(c, [(14, 40), (30, 38), (84, 58), (80, 62)], shade(BROWN, 1.3), 2.0)
    c.stroke([(16, 76), (82, 76)], 1.4, INK, curve=False, wob=0, taper=False)
    c.hatch((22, 66), (44, 86), 4, 8, 60, 1.2, INK)
    c.dot(48, 54, 4, PALE, sq=1.0)
    c.star(68, 40, 9, 3.6, 4, fill=GOLD)
    for x, y in ((62, 26), (76, 24), (84, 34)): c.dot(x, y, 1.6, ORANGE)
    pale(c, [(24, 68), (26, 80)], 1.8)


@item
def gravediggers_spade(c):
    rod(c, [(64, 8), (44, 60)], 4.2, ASH)
    disc(c, 66, 10, 4, BROWN, 1.0, 1.8)
    P(c, [(34, 58), (50, 54), (62, 64), (56, 90), (38, 82), (30, 70)], IRON, 2.2, True)
    c.stroke([(34, 66), (44, 62), (56, 66)], 1.4, shade(IRON, .6), curve=True, wob=0, taper=False)
    for x, y in ((64, 84), (72, 92), (80, 80)): c.dot(x, y, 2.2, shade(BROWN, .6))
    pale(c, [(38, 66), (40, 78)], 1.6)


@item
def harvest_basket(c):
    c.stroke([(18, 46), (20, 16), (50, 6), (80, 16), (82, 46)], 5.0, INK, curve=True, wob=0, taper=False)
    c.stroke([(18, 46), (20, 16), (50, 6), (80, 16), (82, 46)], 2.2, BROWN, curve=True, wob=0, taper=False)
    for x, y, k in ((34, 48, RED), (50, 42, GOLD), (66, 48, RED), (42, 60, GOLD), (58, 60, RED)):
        disc(c, x, y, 7.4, k, 1.0, 1.8)
        c.stroke([(x - 2, y - 4), (x + 1, y - 7)], 1.2, BROWN, curve=False, wob=0, taper=False)
    P(c, [(10, 50), (90, 50), (80, 90), (20, 90)], shade(BROWN, 1.1), 2.2)
    for k in range(4):
        c.stroke([(14 + k * 2, 58 + k * 9), (86 - k * 2, 58 + k * 9)], 1.4, INK, curve=False, wob=0, taper=False)
    c.hatch((18, 64), (76, 84), 6, 8, 60, 1.2, shade(BROWN, .55))
    c.leaf(54, 28, -30, 16, .45, GREEN, INK, INK)
    pale(c, [(18, 58), (24, 74)], 1.8)


@item
def pumpkin_pie(c):
    c.shape([(22, 66), (22, 80), (50, 92), (78, 80), (78, 66)], shade(GOLD, .75), INK, 2.2, True, .05)
    c.shape([(20, 40), (20, 70), (50, 82), (80, 70), (80, 40)], ORANGE, INK, 2.2, True, .05)
    c.shape([(20, 38), (50, 24), (80, 38), (50, 52)], shade(GOLD, .95), INK, 2.2, True, .05)
    for k in (-18, 0, 18): c.stroke([(50 + k - 14, 40 + k * .3), (50 + k + 14, 40 + k * .3)], 1.4, INK, curve=False, wob=0, taper=False)
    c.stroke([(50 - 16, 46), (50 + 16, 50)], 1.4, INK, curve=False, wob=0, taper=False)
    c.shape([(70, 46), (86, 40), (88, 48), (74, 58)], ORANGE, INK, 2.0, True, .05)
    c.shape([(70, 46), (86, 40), (80, 50)], shade(GOLD, .95), INK, 1.4, curve=False)
    c.hatch((30, 66), (60, 78), 4, 8, 20, 1.2, shade(ORANGE, .6))
    pale(c, [(28, 46), (36, 40)], 1.8)


@item
def wrens_nest(c):
    rod(c, [(2, 30), (50, 52), (98, 22)], 6.4, BROWN)
    P(c, [(24, 44), (76, 44), (86, 66), (72, 88), (28, 88), (14, 66)], GREEN, 2.4, True)
    disc(c, 50, 46, 22, shade(GREEN, 1.2), .3, 2.0)
    disc(c, 50, 46, 17, shade(GREEN, .42), .26, 1.0)
    for x, y in ((30, 62), (68, 64), (48, 78), (36, 74), (62, 76), (24, 74), (76, 74)): c.dot(x, y, 2.2, (150, 200, 110))
    disc(c, 42, 44, 6.2, PALE, 1.3, 1.6); disc(c, 58, 42, 6.2, PALE, 1.3, 1.6)
    c.dot(42, 45, 1.4, shade(BROWN, .6)); c.dot(58, 43, 1.4, shade(BROWN, .6))


@item
def sowing_bell(c):
    bell(c, 50, 36, .9, GOLD)
    c.stroke([(50, 66), (50, 74)], 1.6, INK, curve=False, wob=0, taper=False)
    disc(c, 50, 80, 5.0, BROWN, 1.3, 1.6)
    c.hatch((46, 76), (54, 82), 2, 4, 40, 1.0, INK)
    pale(c, [(38, 20), (38, 44)], 1.8)


@item
def tithe_of_the_fallen(c):
    P(c, [(20, 42), (80, 42), (84, 80), (76, 92), (24, 92), (16, 80)], RED, 2.2, True)
    P(c, [(28, 34), (72, 34), (72, 44), (28, 44)], shade(RED, .8), 1.8)
    c.stroke([(36, 34), (40, 14), (46, 6)], 2.0, INK, curve=True, wob=0, taper=False)
    c.stroke([(64, 34), (60, 14), (54, 6)], 2.0, INK, curve=True, wob=0, taper=False)
    c.hatch((24, 60), (40, 88), 4, 10, 75, 1.2, shade(RED, .55))
    ring(c, 76, 88, 10, 4, 3.4, INK)
    disc(c, 78, 84, 8, GOLD, .5, 1.6)
    c.dot(78, 84, 2.0, shade(GOLD, .6))
    pale(c, [(26, 56), (28, 74)], 2.0)


@item
def last_ember(c):
    c.shape([(50, 4), (62, 22), (66, 40), (60, 52), (50, 58), (40, 52), (34, 40), (38, 22)], ORANGE, INK, 2.0, True, .08)
    c.shape([(50, 26), (56, 40), (52, 50), (48, 50), (44, 40)], GOLD, curve=True)
    c.dot(50, 44, 2.4, PALE)
    for x, y, a in ((26, 70, -150), (38, 64, -115), (62, 64, -65), (74, 70, -30)):
        rod(c, [(x, y), (x + math.cos(math.radians(a)) * 22, y + math.sin(math.radians(a)) * 22)], 6.0, TURNIP)
    P(c, [(22, 74), (40, 62), (60, 62), (78, 74), (72, 96), (28, 96)], TURNIP, 2.2, True)
    c.hatch((34, 82), (66, 86), 4, 8, 20, 1.2, shade(TURNIP, .7))
    pale(c, [(32, 78), (36, 88)], 1.8)


@item
def mother_vine(c):
    rod(c, [(50, 98), (50, 8)], 7.0, BROWN)
    t = np.linspace(0, 1, 90)
    s1 = [(50 + math.sin(u * 2.4 * math.pi) * 17, 92 - u * 84) for u in t]
    s2 = [(50 - math.sin(u * 2.4 * math.pi) * 17, 92 - u * 84) for u in t]
    rod(c, s1, 5.6, GREEN)
    rod(c, s2, 5.6, GREEN)
    for u, side, ang in ((.2, 1, -30), (.45, -1, 210), (.7, 1, -20), (.9, -1, 200)):
        i = int(u * 89); x, y = s1[i] if side > 0 else s2[i]
        c.leaf(x, y, ang, 24, .48, GREEN, INK, INK)
    disc(c, 74, 26, 6, RED, 1.0, 1.8)
    disc(c, 26, 46, 6, RED, 1.0, 1.8)


@item
def corn_maiden(c):
    def cob(x, y, ang):
        a = math.radians(ang); pts = []
        for t in np.linspace(0, 2 * math.pi, 18, endpoint=False):
            px, py = 5.5 * math.cos(t), 12 * math.sin(t)
            pts.append((x + px * math.cos(a) - py * math.sin(a), y + px * math.sin(a) + py * math.cos(a)))
        P(c, pts, GOLD, 1.8, True)
        for k in (-3, 0, 3): c.stroke([(x + math.sin(math.radians(ang)) * 0 + k * .9 - 2, y - 8), (x + k * .9 - 2, y + 8)], 1.0, shade(GOLD, .55), curve=False, wob=0, taper=False)
    P(c, [(32, 46), (68, 46), (76, 94), (24, 94)], STRAW, 2.4)
    for i in range(5): c.stroke([(30 + i * 9.5, 48), (38 + i * 9.5, 92)], 1.6, INK, curve=False, wob=0, taper=False)
    rod(c, [(34, 58), (14, 70)], 4.6, STRAW)
    rod(c, [(66, 58), (86, 70)], 4.6, STRAW)
    disc(c, 50, 36, 12, STRAW, 1.0, 2.2)
    c.dot(45, 35, 1.8, INK); c.dot(55, 35, 1.8, INK)
    c.stroke([(45, 42), (55, 42)], 1.4, INK, curve=True, wob=0, taper=False)
    cob(30, 22, -40); cob(70, 22, 40); cob(50, 13, 0)
    P(c, [(44, 46), (56, 46), (56, 52), (44, 52)], RED, 1.4)


@item
def sowers_hand(c):
    for x, y, a in ((24, 68, -160), (36, 58, -125), (56, 54, -90), (74, 58, -55)):
        rod(c, [(x, y), (x + math.cos(math.radians(a)) * 24, y + math.sin(math.radians(a)) * 24)], 6.0, TURNIP)
    P(c, [(14, 90), (24, 66), (50, 60), (76, 66), (86, 90)], TURNIP, 2.2, True)
    for x, y in ((40, 24), (56, 12), (72, 24), (30, 40), (64, 40), (84, 44), (50, 34), (20, 30)):
        disc(c, x, y, 2.6, GOLD, 1.0, 1.0)
    c.hatch((20, 80), (80, 84), 4, 7, 15, 1.2, shade(TURNIP, .7))
    pale(c, [(22, 80), (28, 72)], 1.8)


@item
def storm_crow(c):
    P(c, [(20, 60), (36, 40), (58, 36), (74, 42), (84, 40), (94, 46), (84, 50), (76, 56), (72, 74), (60, 88), (48, 80), (36, 82), (22, 74)], BLACKISH)
    c.shape([(70, 46), (50, 46), (40, 62), (48, 70)], shade(BLACKISH, 1.6), INK, 1.4, True, .05)
    c.dot(70, 46, 3.2, GOLD)
    c.dot(70, 46, 1.4, INK)
    c.shape([(44, 42), (56, 36), (48, 50), (60, 48), (42, 66), (48, 56), (38, 56)], GOLD, PALE, 1.6, curve=False)
    c.hatch((30, 60), (48, 74), 3, 8, 40, 1.1, shade(BLACKISH, 1.8))
    pale(c, [(36, 48), (46, 42)], 1.8)


@item
def brass_lantern(c):
    c.stroke([(32, 34), (32, 14), (50, 4), (68, 14), (68, 34)], 4.4, INK, curve=True, wob=0, taper=False)
    c.stroke([(32, 34), (32, 14), (50, 4), (68, 14), (68, 34)], 2.0, GOLD, curve=True, wob=0, taper=False)
    P(c, [(24, 34), (76, 34), (76, 40), (24, 40)], GOLD, 2.0)
    P(c, [(28, 40), (72, 40), (74, 84), (26, 84)], shade(GOLD, .85), 2.2)
    P(c, [(34, 46), (66, 46), (66, 78), (34, 78)], (190, 230, 232), 1.6)
    c.shape([(50, 52), (56, 62), (52, 72), (48, 72), (44, 62)], ORANGE, curve=True)
    c.stroke([(50, 46), (50, 78)], 1.8, INK, curve=False, wob=0, taper=False)
    P(c, [(30, 84), (70, 84), (66, 92), (34, 92)], shade(GOLD, .7), 1.8)
    pale(c, [(38, 50), (38, 72)], 1.6)


@item
def threshing_flail(c):
    rod(c, [(22, 96), (44, 22)], 7.4, ASH)
    disc(c, 44, 22, 5.4, GREY, 1.0, 1.8)
    rod(c, [(44, 22), (74, 10), (88, 34)], 6.4, shade(ASH, .85))
    rod(c, [(74, 26), (96, 42)], 5.8, BROWN)
    rod(c, [(80, 30), (84, 56)], 4.8, BROWN)
    c.stroke([(44, 22), (74, 10)], 1.2, INK, curve=False, wob=0, taper=False)
    pale(c, [(28, 60), (34, 40)], 2.0)


@item
def scarecrow_king(c):
    c.stroke([(50, 40), (50, 96)], 4.2, INK, curve=False, wob=0, taper=False)
    c.stroke([(50, 40), (50, 96)], 2.0, shade(BROWN, 1.2), curve=False, wob=0, taper=False)
    rod(c, [(22, 66), (78, 66)], 4.0, shade(BROWN, 1.2))
    disc(c, 50, 36, 15, shade(STRAW, 1.0), 1.0, 2.0)
    c.dot(44, 34, 1.8, INK); c.dot(56, 34, 1.8, INK)
    c.stroke([(44, 42), (50, 46), (56, 42)], 1.6, INK, curve=True, wob=0, taper=False)
    P(c, [(36, 26), (40, 14), (44, 22), (50, 10), (56, 22), (60, 14), (64, 26)], GOLD, 1.8)
    for x, y in ((40, 16), (50, 10), (60, 16)): c.dot(x, y, 1.2, RED)
    for x in (30, 40, 60, 70): c.stroke([(x, 58), (x - 4, 72)], 1.6, GOLD, curve=False, wob=0, taper=False)
    c.hatch((40, 14), (60, 22), 3, 6, 30, 1.0, INK)
    pale(c, [(38, 30), (40, 40)], 1.6)


@item
def pruning_shears(c):
    rod(c, [(10, 80), (48, 56)], 3.6, GREY)
    rod(c, [(12, 40), (56, 60)], 3.6, shade(GREY, 1.2))
    P(c, [(58, 52), (74, 42), (86, 48), (74, 64), (60, 64)], RED, 2.0)
    P(c, [(56, 62), (74, 70), (88, 88), (76, 92), (54, 74)], RED, 2.0)
    disc(c, 56, 60, 4.6, GOLD, 1.0, 1.8)
    rod(c, [(20, 56), (54, 58)], 4.4, BROWN)
    c.hatch((30, 56), (44, 60), 3, 6, 70, 1.1, INK)
    pale(c, [(14, 40), (30, 52)], 1.4)


@item
def shrikes_spur(c):
    c.stroke([(12, 40), (50, 26), (88, 40)], 7.0, INK, curve=True, wob=0, taper=False)
    c.stroke([(12, 40), (50, 26), (88, 40)], 4.4, BROWN, curve=True, wob=0, taper=False)
    c.star(50, 66, 26, 12, 8, fill=GREY)
    disc(c, 50, 66, 8, shade(GREY, 1.2), 1.0, 1.8)
    c.dot(50, 66, 2.6, INK)
    rod(c, [(50, 36), (50, 52)], 2.6, IRON)
    c.hatch((32, 56), (68, 74), 3, 6, 30, 1.0, INK)
    pale(c, [(16, 36), (30, 32)], 1.6)


@item
def cornucopia(c):
    c.shape([(10, 88), (8, 62), (22, 40), (50, 26), (74, 22), (92, 28), (92, 40), (80, 36), (62, 42), (40, 54), (28, 70), (30, 88)], BROWN, INK, 2.4, True, .08)
    c.hatch((16, 66), (26, 84), 5, 10, 60, 1.2, shade(BROWN, .55))
    for k in range(4): c.stroke([(14 + k * 3, 40 + k * 6), (44 - k * 4, 58 + k * 6)], 1.2, shade(BROWN, .5), curve=False, wob=0, taper=False)
    for x, y, r, k in ((58, 30, 9, RED), (76, 22, 8, GOLD), (84, 36, 8, RED), (66, 44, 7, GOLD)):
        disc(c, x, y, r, k, 1.0, 1.8)
        c.stroke([(x, y - r), (x + 2, y - r - 3)], 1.4, BROWN, curve=False, wob=0, taper=False)
    for x, y in ((22, 92), (36, 94), (50, 90)):
        c.stroke([(x, y), (x + 4, y - 14)], 2.4, GOLD, curve=False, wob=0, taper=False)
        disc(c, x + 4, y - 14, 2.6, GOLD, 1.2, 1.0)
    pale(c, [(18, 46), (30, 36)], 1.8)


@item
def wicker_man(c):
    WICK = (196, 146, 96)
    rod(c, [(36, 36), (14, 58)], 7.0, WICK)
    rod(c, [(64, 36), (86, 58)], 7.0, WICK)
    rod(c, [(42, 64), (38, 96)], 8.0, WICK)
    rod(c, [(58, 64), (62, 96)], 8.0, WICK)
    P(c, [(34, 30), (66, 30), (68, 68), (32, 68)], WICK, 2.4)
    disc(c, 50, 18, 11, WICK, 1.0, 2.2)
    for y in (38, 48, 58): c.stroke([(34, y), (66, y + 3)], 1.4, DARKBROWN, curve=False, wob=0, taper=False)
    for x in (42, 50, 58): c.stroke([(x, 32), (x + 1, 66)], 1.2, DARKBROWN, curve=False, wob=0, taper=False)
    c.shape([(44, 56), (50, 40), (56, 56), (52, 66), (48, 66)], ORANGE, INK, 1.4, True, .05)
    c.shape([(47, 58), (50, 50), (53, 58), (50, 62)], GOLD, curve=False)
    c.dot(46, 16, 1.6, DARKBROWN); c.dot(54, 16, 1.6, DARKBROWN)
    pale(c, [(38, 36), (38, 60)], 1.6)


@item
def cider_barrel(c):
    P(c, [(20, 22), (80, 22), (88, 50), (86, 80), (80, 92), (20, 92), (14, 80), (12, 50)], shade(BROWN, 1.3), 2.4, True)
    for x in (34, 50, 66): c.stroke([(x, 26), (x, 88)], 1.2, INK, curve=True, wob=0, taper=False)
    for y in (32, 60, 82):
        c.stroke([(14, y), (86, y)], 3.4, IRON, curve=False, wob=0, taper=False)
        c.stroke([(14, y - .8), (86, y - .8)], 1.2, shade(IRON, 1.5), curve=False, wob=0, taper=False)
    c.shape([(42, 16), (58, 16), (58, 22), (42, 22)], BROWN, INK, 1.4, curve=False)
    P(c, [(46, 70), (58, 70), (58, 76), (46, 76)], GOLD, 1.6)
    c.stroke([(52, 74), (54, 84)], 3.2, GOLD, curve=False, wob=0, taper=False)
    c.hatch((20, 40), (28, 80), 4, 10, 80, 1.2, INK)
    pale(c, [(22, 36), (22, 60)], 2.2)


@item
def gilded_mallet(c):
    rod(c, [(40, 94), (66, 36)], 5.2, BROWN)
    c.shape([(20, 18), (56, 10), (72, 30), (36, 40)], GOLD, INK, 2.2, True, .08)
    c.stroke([(26, 26), (50, 18)], 1.6, shade(GOLD, 1.3), curve=False, wob=0, taper=True)
    c.stroke([(38, 34), (58, 26)], 1.2, shade(GOLD, .6), curve=False, wob=0, taper=False)
    c.hatch((24, 26), (46, 36), 3, 6, 40, 1.0, shade(GOLD, .6))
    pale(c, [(60, 40), (66, 52)], 1.6)


@item
def bone_orchard(c):
    rod(c, [(50, 98), (50, 56)], 6.0, BROWN)
    for pts in (((50, 60), (30, 40), (14, 30)), ((50, 56), (70, 36), (86, 26)), ((50, 50), (50, 26), (44, 8))):
        rod(c, list(pts), 3.4, BROWN)
    for x, y in ((22, 42), (74, 30), (40, 24)):
        disc(c, x, y, 8.4, PALE, 1.0, 1.8)
        c.dot(x - 3, y - 1, 2.2, INK); c.dot(x + 3, y - 1, 2.2, INK)
        c.stroke([(x - 3, y + 4), (x + 3, y + 4)], 1.2, INK, curve=False, wob=0, taper=False)
    disc(c, 62, 66, 7.0, PALE, 1.0, 1.6)
    c.dot(59, 65, 1.8, INK); c.dot(65, 65, 1.8, INK)
    c.hatch((30, 84), (70, 92), 3, 8, 20, 1.2, shade(BROWN, .6))
    pale(c, [(18, 36), (20, 30)], 1.4)


@item
def harvest_clock(c):
    c.stroke([(44, 14), (50, 6), (56, 14)], 3.6, INK, curve=True, wob=0, taper=False)
    c.stroke([(44, 14), (50, 6), (56, 14)], 1.8, GOLD, curve=True, wob=0, taper=False)
    disc(c, 50, 52, 38, GOLD, 1.0, 2.2)
    disc(c, 50, 52, 30, PALE, 1.0, 1.6)
    for a in np.linspace(0, 2 * math.pi, 12, endpoint=False):
        c.stroke([(50 + math.cos(a) * 24, 52 + math.sin(a) * 24), (50 + math.cos(a) * 27, 52 + math.sin(a) * 27)], 1.6, INK, curve=False, wob=0, taper=False)
    c.stroke([(50, 52), (50, 34)], 2.2, INK, curve=False, wob=0, taper=False)
    c.stroke([(50, 52), (64, 58)], 1.8, INK, curve=False, wob=0, taper=False)
    c.leaf(20, 20, -30, 14, .5, ORANGE, INK, INK)
    c.leaf(82, 22, -150, 14, .5, RED, INK, INK)
    c.leaf(84, 84, -100, 14, .5, GOLD, INK, INK)
    c.leaf(16, 82, 20, 14, .5, GREEN, INK, INK)
    pale(c, [(30, 36), (34, 30)], 1.6)


@item
def equinox_bell(c):
    rod(c, [(10, 12), (90, 12)], 5.0, BROWN)
    rod(c, [(18, 12), (18, 94)], 4.4, BROWN)
    rod(c, [(82, 12), (82, 94)], 4.4, BROWN)
    rod(c, [(14, 94), (86, 94)], 4.4, BROWN)
    c.stroke([(50, 12), (50, 20)], 2.0, INK, curve=False, wob=0, taper=False)
    bell(c, 50, 46, 1.02, GOLD)
    c.hatch((28, 80), (72, 84), 3, 6, 80, 1.1, shade(GOLD, .6))
    pale(c, [(32, 30), (34, 40)], 1.8)


@item
def sun_ripened_vine(c):
    disc(c, 70, 26, 18, GOLD, 1.0, 2.0)
    for a in np.linspace(0, 6.283, 12, endpoint=False):
        c.stroke([(70 + math.cos(a) * 22, 26 + math.sin(a) * 22), (70 + math.cos(a) * 28, 26 + math.sin(a) * 28)], 2.2, GOLD, curve=False, wob=0, taper=False)
    pts = [(8 + 80 * t, 80 - 30 * math.sin(math.pi * t)) for t in np.linspace(0, 1, 60)]
    c.stroke(pts, 4.4, INK, curve=False, wob=0, taper=False)
    c.stroke(pts, 2.2, GREEN, curve=False, wob=.05, taper=False)
    c.leaf(40, 66, -120, 16, .45, GREEN, INK, INK)
    c.leaf(66, 56, -60, 16, .45, GREEN, INK, INK)
    for x, y in ((30, 60), (38, 74), (46, 62), (54, 76), (62, 66), (68, 80), (76, 70)):
        disc(c, x, y, 4.0, PURPLE, 1.0, 1.4)
        c.dot(x - 1.2, y - 1.2, 1.0, shade(PURPLE, 1.8))
    pale(c, [(14, 76), (22, 72)], 1.4)


@item
def frostbitten_sickle(c):
    c.stroke([(14, 36), (40, 16), (70, 16), (86, 34), (84, 52), (68, 40), (46, 42), (30, 56)], 5.0, INK, curve=True, wob=0, taper=False)
    c.shape([(14, 36), (40, 16), (70, 16), (86, 34), (84, 52), (68, 40), (46, 42), (30, 56)], shade(BLUE, 1.5), INK, 2.0, True, .05)
    rod(c, [(30, 56), (16, 92)], 5.0, BROWN)
    for x, y in ((36, 22), (60, 20), (80, 40), (50, 36)):
        c.star(x, y, 4.2, 1.4, 3, fill=PALE)
    c.hatch((40, 26), (62, 22), 3, 6, 10, 1.0, shade(BLUE, .6))
    pale(c, [(26, 30), (42, 22)], 1.6)


@item
def autumns_ledger(c):
    P(c, [(14, 30), (48, 26), (48, 88), (14, 84)], PALE, 2.0)
    P(c, [(52, 26), (86, 30), (86, 84), (52, 88)], PALE, 2.0)
    c.stroke([(48, 26), (52, 26), (52, 88), (48, 88)], 3.0, BROWN, curve=False, wob=0, taper=False)
    for y in (40, 50, 60, 70):
        c.stroke([(20, y), (42, y - 2)], 1.2, INK, curve=False, wob=0, taper=False)
        c.stroke([(58, y), (80, y - 2)], 1.2, INK, curve=False, wob=0, taper=False)
    disc(c, 70, 74, 8.4, GOLD, 1.0, 1.8)
    c.dot(70, 74, 3.6, shade(GOLD, .7))
    c.hatch((14, 80), (48, 84), 3, 6, 10, 1.0, shade(PALE, .7))
    pale(c, [(18, 36), (44, 32)], 1.6)


@item
def reaping_hook(c):
    rod(c, [(30, 94), (44, 50)], 6.0, WOOD)
    blade = [(40, 54), (30, 34), (40, 14), (62, 8), (84, 20), (92, 44), (80, 32), (64, 24), (52, 32), (50, 50)]
    c.shape(blade, IRON, INK, 2.4, True, .06)
    c.stroke([(42, 38), (48, 22), (64, 16), (82, 26)], 2.0, PALE, curve=True, wob=.05, taper=True)
    ring(c, 44, 52, 7, 4, 4.0, GOLD)
    for a, x, y in ((-20, 58, 52), (10, 62, 64), (40, 56, 76)):
        c.leaf(x, y, a, 26, .34, GOLD, INK, INK)
    c.hatch((34, 80), (40, 60), 4, 5, 10, 1.0, DARKBROWN)


@item
def kings_baton(c):
    rod(c, [(22, 92), (60, 40)], 6.0, PURPLE)
    for t in (.18, .5, .82):
        x, y = 22 + 38 * t, 92 - 52 * t
        c.stroke([(x - 5, y - 3), (x + 5, y + 4)], 3.0, GOLD, curve=False, wob=0, taper=False)
    disc(c, 22, 92, 5.4, GOLD, 1.0, 1.8)
    for k, a in enumerate(np.linspace(0, 6.283, 12, endpoint=False)):
        r = 32 if k % 2 == 0 else 24
        x, y = 64 + math.cos(a) * r, 34 + math.sin(a) * r
        col = (RED, GOLD, BLUE)[k % 3]
        c.stroke([(64 + math.cos(a) * 13, 34 + math.sin(a) * 13), (x, y)], 3.4, INK, curve=False, wob=0, taper=False)
        c.stroke([(64 + math.cos(a) * 13, 34 + math.sin(a) * 13), (x, y)], 1.8, col, curve=False, wob=0, taper=False)
        disc(c, x, y, 3.4, col, 1.0, 1.4)
    c.star(64, 34, 15, 6.5, 6, fill=GOLD)
    disc(c, 64, 34, 5.0, PALE, 1.0, 1.6)


@item
def hollow_crown(c):
    for s in (-1, 1):
        x = lambda v: 50 + s * v
        for pts in ([(16, 56), (30, 42), (30, 22), (22, 8)], [(30, 40), (42, 30), (44, 14)], [(24, 48), (40, 46), (47, 36)]):
            q = [(x(a), b) for a, b in pts]
            c.stroke(q, 6.4, INK, curve=True, wob=0, taper=False)
            c.stroke(q, 3.6, TAN, curve=True, wob=.05, taper=False)
    P(c, [(22, 56), (78, 56), (74, 76), (26, 76)], BLACKISH, 2.4)
    for x0 in (36, 50, 64):
        c.leaf(x0, 74, -90, 20, .5, shade(GREY, .8), INK, INK)
    for y in (84, 91):
        c.stroke([(12, y), (32, y - 4), (52, y + 1), (72, y - 4), (90, y)], 2.6, PALE, curve=True, wob=.05, taper=True)
    for x0 in (42, 58):
        disc(c, x0, 66, 3.4, GOLD, 1.0, 1.4)


@item
def the_fifth_season(c):
    for k, col in enumerate((GREEN, GOLD, RED, BLUE)):
        a0 = k * math.pi / 2 - math.pi / 4
        arc = [(50 + math.cos(a) * 42, 50 + math.sin(a) * 42) for a in np.linspace(a0, a0 + math.pi / 2, 10)]
        P(c, [(50, 50)] + arc, col, 2.2)
    c.leaf(50, 38, -90, 22, .5, PALE, INK, INK)
    c.star(76, 50, 8, 3.4, 8, fill=PALE)
    c.leaf(50, 62, 90, 22, .6, GOLD, INK, INK)
    for a in (0, 60, 120):
        u, v = math.cos(math.radians(a)) * 9, math.sin(math.radians(a)) * 9
        c.stroke([(24 - u, 50 - v), (24 + u, 50 + v)], 2.2, PALE, curve=False, wob=0, taper=False)
    disc(c, 50, 50, 12, PURPLE, 1.0, 2.2)
    c.star(50, 50, 8, 3.4, 5, fill=GOLD)
    ring(c, 50, 50, 43, 43, 3.4, INK)


@item
def winters_heart(c):
    heart = [(50, 90), (24, 66), (12, 44), (18, 24), (34, 18), (50, 32), (66, 18), (82, 24), (88, 44), (76, 66)]
    c.shape(heart, shade(BLUE, 1.35), INK, 2.6, True, .06)
    for pts in ([(50, 32), (42, 50), (52, 62), (50, 88)], [(42, 50), (22, 46)], [(52, 62), (72, 54), (84, 42)]):
        c.stroke(pts, 1.8, INK, curve=False, wob=.05, taper=True)
    c.leaf(50, 72, -90, 30, .6, ORANGE, INK, INK)
    for x, y in ((26, 32), (72, 30), (68, 68)):
        c.star(x, y, 5.4, 1.8, 6, fill=PALE)
    pale(c, [(20, 42), (26, 26), (36, 24)], 2.2)
