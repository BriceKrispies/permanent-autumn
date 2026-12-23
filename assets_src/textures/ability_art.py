"""Ability plates for Reaper, Huntsman and Scarecrow, registered with interface.ability as ability_<snake>.png.

Heavy solid cream silhouettes on transparent, read at HUD size against the navy tiles: fill 75-85 % of the
plate, no stroke thinner than 5 % of the width (5.5 units), dark cut lines are transparent (CLEAR), and one gold
accent per plate.
"""
from interface import *

W = 6.5  # bar width, units (5 % of the plate is 5 units)


def bar(c, pts, w=W): c.stroke(pts, w, CREAM, curve=False, wob=.04, taper=False)
def cut(c, pts, w=5.6): c.stroke(pts, w, CLEAR, curve=False, wob=0, taper=False)
def poly(c, pts, fill=CREAM): c.shape(pts, fill, curve=False, wob=.06)
def arcp(cx, cy, R, a0, a1, n=32): return [(cx + math.cos(a) * R, cy + math.sin(a) * R) for a in np.linspace(a0, a1, n)]


def shard(c, cx, cy, ang, L, fill=CREAM):
    a = math.radians(ang); r0 = 6
    poly(c, [(cx + math.cos(a - .32) * r0, cy + math.sin(a - .32) * r0), (cx + math.cos(a) * L, cy + math.sin(a) * L), (cx + math.cos(a + .32) * r0, cy + math.sin(a + .32) * r0)], fill)


@ability
def reaping_arc(c):
    poly(c, arcp(58, 50, 46, 3.25, 5.3, 36) + arcp(58, 50, 24, 5.3, 3.25, 36))
    bar(c, [(40, 34), (20, 70), (12, 100)], 8)
    cut(c, arcp(58, 50, 35, 3.6, 5.0, 24), 5.6)
    c.dot(12, 96, 6, GOLD)


@ability
def gather(c):
    for tx in (22, 36, 50, 64, 78):
        bar(c, [(50, 96), (tx, 26)], 7.5)
        c.dot(tx, 20, 7, CREAM, sq=1.5)
    cut(c, [(30, 62), (70, 62)], 6)
    c.dot(50, 62, 5.5, GOLD)
    bar(c, [(4, 30), (22, 46), (4, 62)], 7)
    bar(c, [(96, 30), (78, 46), (96, 62)], 7)


@ability
def furrow(c):
    poly(c, [(4, 60), (30, 52), (60, 60), (96, 48), (96, 96), (4, 96)])
    cut(c, [(10, 74), (90, 64)], 6)
    cut(c, [(10, 88), (90, 80)], 6)
    bar(c, [(6, 22), (64, 36)], 8)
    bar(c, [(64, 36), (76, 56)], 8)
    poly(c, [(72, 52), (92, 68), (78, 72)])
    c.dot(22, 80, 6, GOLD)


@ability
def final_harvest(c):
    c.dot(66, 62, 24, GOLD)
    poly(c, [(2, 70), (98, 70), (98, 98), (2, 98)])
    cut(c, [(2, 80), (98, 80)], 5.6)
    cut(c, [(2, 90), (98, 90)], 5.6)
    bar(c, [(10, 8), (80, 74)], 8)
    poly(c, arcp(26, 24, 22, 3.6, 5.6, 26) + arcp(26, 24, 10, 5.6, 3.6, 26))


@ability
def splintershot(c):
    bar(c, [(4, 88), (42, 52)], 7.5)
    poly(c, [(36, 36), (66, 50), (36, 66)])
    for ang, L in ((-72, 46), (-36, 52), (0, 56), (36, 52), (72, 46)):
        shard(c, 62, 50, ang, L)
    shard(c, 62, 50, 0, 30, GOLD)


@ability
def hunting_companion(c):
    c.dot(42, 56, 22, CREAM, sq=.55)
    c.dot(72, 42, 13, CREAM, sq=.95)
    poly(c, [(80, 38), (98, 46), (82, 52)])
    poly(c, [(64, 36), (68, 14), (78, 34)])
    poly(c, [(74, 34), (84, 12), (88, 36)])
    bar(c, [(24, 52), (6, 40)], 14)
    c.dot(6, 38, 6, GOLD)
    bar(c, [(52, 66), (42, 96)], 8)
    bar(c, [(36, 64), (28, 96)], 8)
    bar(c, [(62, 64), (74, 94)], 8)
    bar(c, [(68, 60), (88, 82)], 8)
    c.dot(74, 42, 2.8, CLEAR)


@ability
def hunters_bound(c):
    poly(c, [(28, 4), (60, 4), (62, 50), (88, 58), (94, 78), (78, 92), (24, 92), (20, 60), (30, 44)])
    cut(c, [(24, 40), (62, 40)], 6)
    cut(c, [(36, 14), (52, 14)], 5.6)
    c.dot(44, 24, 6, GOLD)
    bar(c, [(4, 70), (16, 66)], 6)
    bar(c, [(2, 84), (14, 80)], 6)


@ability
def wild_hunt(c):
    bar(c, [(10, 90), (86, 22)], 6.5)
    poly(c, [(96, 14), (92, 32), (78, 24)], GOLD)
    bar(c, [(14, 30), (84, 84)], 6.5)
    poly(c, [(38, 30), (62, 30), (70, 50), (60, 74), (50, 94), (40, 74), (30, 50)])
    bar(c, [(40, 36), (22, 10)], 8)
    bar(c, [(60, 36), (78, 10)], 8)
    bar(c, [(26, 20), (8, 14)], 6)
    bar(c, [(74, 20), (92, 14)], 6)
    c.dot(42, 50, 5.6, CLEAR)
    c.dot(58, 50, 5.6, CLEAR)
    c.dot(50, 70, 3.2, CLEAR)


@ability
def murder(c):
    crow_glyph(c, 28, 36, .62, 1)
    crow_glyph(c, 72, 34, .62, -1)
    crow_glyph(c, 50, 74, .72, 1, GOLD)


@ability
def effigy(c):
    bar(c, [(50, 2), (50, 100)], 7)
    bar(c, [(10, 44), (90, 44)], 7)
    c.dot(50, 28, 12, CREAM)
    poly(c, [(34, 20), (66, 20), (50, 2)])
    bar(c, [(28, 20), (72, 20)], 6)
    c.dot(45, 29, 2.8, CLEAR)
    c.dot(55, 29, 2.8, CLEAR)
    poly(c, [(36, 48), (64, 48), (72, 94), (28, 94)])
    cut(c, [(34, 66), (66, 66)], 5.6)
    c.dot(50, 57, 5, GOLD)
    bar(c, [(10, 44), (2, 62)], 6)
    bar(c, [(90, 44), (98, 62)], 6)


@ability
def scatter(c):
    for k in range(8):
        a = k * math.pi / 4 + .1
        x, y = 50 + math.cos(a) * 6, 50 + math.sin(a) * 6
        c.leaf(x, y, math.degrees(a), 42, .3, CREAM, None, None)
        cut(c, [(x, y), (x + math.cos(a) * 36, y + math.sin(a) * 36)], 5.6)
    c.dot(50, 50, 7, GOLD)


@ability
def terror_of_the_fields(c):
    for k in range(12):
        a = k * 2 * math.pi / 12
        poly(c, [(50 + math.cos(a - .2) * 36, 50 + math.sin(a - .2) * 36), (50 + math.cos(a) * 49, 50 + math.sin(a) * 49), (50 + math.cos(a + .2) * 36, 50 + math.sin(a + .2) * 36)])
    c.dot(50, 50, 38, CREAM)
    c.dot(36, 40, 8, CLEAR, sq=1.2)
    c.dot(64, 40, 8, CLEAR, sq=1.2)
    c.dot(36, 42, 3.6, GOLD)
    c.dot(64, 42, 3.6, GOLD)
    c.dot(50, 70, 13, CLEAR, sq=1.1)
    cut(c, [(22, 58), (34, 64)], 5.6)
    cut(c, [(78, 58), (66, 64)], 5.6)
