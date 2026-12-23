"""Projectiles and allies for Permanent Autumn.

Projectiles: one model per ProjectileKind except Seed (`proj_seed` lives in props.py). Each points along +Z with its
long axis on Z and is about 2 x the radius it is spawned with (the spawn radius is given beside each model). Allies:
the four AllyKind variants, origin on the ground, facing +Z, right side at -X. Ally `move` cycles are sized from the
ally's simulation speed (`cover` metres per cycle divided by `speed`); the effigy has speed 0, so its shuffle is
nominal and lasts one unit.
"""
from kit import *
from creatures import mix, limb, straw_tuft, cloth_strip
from creatures_harvest import pose, clipseq, move_cycle, attack, dip, look, on, near, hring, eye, wrap, stitches, patch, feather, OAK, IRON, BLACK, COAT, SACK, STRAW, ROPE, GOLD
import nature

SNOW, PALE_HOUND = (1.3, 1.2, 1.0), (.9, 1.05, 1.0)


def ring_about_z(z, R, n=16):
    """Points on a circle of radius R in the plane z, centred on the Z axis."""
    return [(R * math.cos(a), R * math.sin(a), z) for a in np.linspace(0, 2 * math.pi, n + 1)]


# Projectiles. Spawn radius in brackets; the model is about twice that across its long axis.

def proj_thorn():  # [0.2]
    m = Mesh()
    m.tube([(0, 0, -.2), (0, 0, .2)], [.03, .003], 6, "finebark", (.62, .8, .36))
    m.ball(.04, (0, 0, -.19), "moss", (.6, .9, .4), sub=1)
    return m


def proj_poison_fragment():  # [0.15]
    m = Mesh()
    m.ball(.1, (0, 0, 0), "moss", (.7, 1.2, .4), sub=2, squash=(.9, .9, 1.5))
    for s in (-1, 1): m.ball(.03, (s * .07, 0, 0), "glow", (.8, 1.2, .4), sub=0)
    return m


def proj_rotten_apple():  # [0.25]
    m = Mesh()
    m.ball(.25, (0, 0, 0), "fruit", (.62, .70, .22), sub=2)
    m.ball(.07, (.1, .05, .2), "bark", (.5, .32, .14), sub=1)
    m.tube([(0, 0, -.24), (0, 0, -.31)], [.02, .016], 5, "finebark", OAK)
    return m


def proj_straw_blade():  # [0.25]
    m = Mesh()
    m.card(at=(0, 0, 0), right=(.1, 0, 0), up=(0, 0, .5), mat="straw_fringe", tint=(1.2, .95, .6), ao=.9, base=False)
    m.tube([(0, 0, -.25), (0, .005, -.12), (0, .01, 0), (0, .005, .12), (0, 0, .25)], [.02, .024, .025, .02, .004], 6, "straw", (1.4, 1.1, .6))
    return m


def proj_hay_bale():  # [0.25]
    m = Mesh()
    m.lathe([(0, -.25), (.17, -.25), (.19, -.2), (.2, 0), (.19, .2), (.17, .25), (0, .25)], 10, "straw", (1.2, .95, .5), rot=euler(90, 0, 0), lump=lambda a, i: 1 + .04 * np.sin(8 * a + i))
    for z in (-.12, 0, .12): m.tube(ring_about_z(z, .205, 8), .014, 5, "leather", (.6, .4, .25), 0, 0, 0, caps=False)
    return m


def proj_pumpkin_bomb():  # [0.25]
    m = Mesh()
    m.lathe([(0, -.22), (.2, -.2), (.25, -.1), (.25, .1), (.2, .2), (0, .22)], 14, "pumpkin", (1.42, .62, .17), rot=euler(90, 0, 0), lump=lambda a, i: 1 + .06 * np.cos(5 * a))
    m.tube([(0, 0, -.2), (0, 0, -.3)], [.035, .03], 6, "finebark", (.66, .64, .34))
    m.ball(.05, (0, 0, .24), "ember", (1.0, .8, .3), sub=1)
    return m


def proj_arrow():  # [0.15]
    m = Mesh()
    m.tube([(0, 0, -.14), (0, 0, 0), (0, 0, .12)], [.008, .008, .008], 6, "finebark", OAK)
    m.tube([(0, 0, .12), (0, 0, .15), (0, 0, .18)], [.016, .008, .001], 6, "metal", IRON)
    for k in range(3):
        a = k * 2 * math.pi / 3
        m.card(at=(0, 0, -.13), right=np.array([math.cos(a), math.sin(a), 0]) * .05, up=(0, 0, .07), mat="straw_fringe", tint=(1.2, .3, .25), base=False)
    return m


def proj_ice_shard():  # [0.2]
    m = Mesh()
    m.lathe([(0, -.2), (.07, -.1), (.085, 0), (.07, .1), (0, .2)], 8, "snow", (.7, 1.1, 1.3), rot=euler(90, 0, 0))
    return m


def proj_ember():  # [0.25]
    m = Mesh()
    m.ball(.25, (0, 0, 0), "ember", (1, .52, .08), sub=2)
    m.ball(.07, (0, 0, .2), "ember", (1.0, .8, .3), sub=1)
    return m


def proj_loaf():  # [0.15]
    m = Mesh()
    m.ball(.12, (0, 0, 0), "straw", (1.1, .75, .42), sub=2, squash=(1, .8, 1.25))
    for k in (-1, 0, 1): m.box((.03, .012, .15), (k * .05, .085, 0), mat="snow", tint=SNOW, bevel=0)
    return m


def proj_wisp():  # [0.25]
    m = Mesh()
    m.ball(.25, (0, 0, 0), "glow", (1.2, 1.0, .6), sub=2)
    for a in (0, 2.1, 4.2): m.card(at=(0, 0, -.22), right=np.array([math.cos(a), math.sin(a), 0]) * .12, up=(0, 0, -.3), mat="straw_fringe", tint=(1.4, 1.1, .5), ao=.9, normal=(0, 1, 0), seg=2)
    return m


def proj_petal():  # [0.3]
    m = Mesh()
    m.card(at=(0, 0, 0), right=(.18, 0, 0), up=(0, 0, .6), mat="leaf_single", tint=(1.2, .85, .95), base=False, bend=.05, seg=6)
    m.card(at=(0, 0, 0), right=(0, .16, 0), up=(0, 0, .6), mat="leaf_single", tint=(1.2, .85, .95), base=False, bend=.05, seg=6)
    m.tube([(0, 0, -.3), (0, 0, 0), (0, .004, .15), (0, 0, .3)], [.006, .006, .004, .002], 6, "finebark", (1.1, .9, .9))
    return m


def proj_crescent():  # [0.15]
    m = Mesh()
    arc = [(.12 * (1 - t * t), 0, .15 * t) for t in np.linspace(-1, 1, 9)]
    m.tube(arc, np.linspace(.03, .012, 9), 5, "glow", (.6, 1.1, 1.0))
    m.tube(arc, np.linspace(.06, .02, 9), 5, "glow", (.4, .9, .8))
    return m


def proj_splinter():  # [0.15]
    m = Mesh()
    m.tube([(0, 0, -.15), (0, .002, -.09), (0, .005, 0), (0, .003, .08), (0, 0, .15)], [.025, .027, .03, .016, .003], 6, "finebark", OAK)
    return m


def proj_crow():  # [0.15]
    m = Mesh()
    m.ball(.1, (0, 0, 0), "finecloth", BLACK, sub=1, squash=(.8, .8, 1.4))
    m.ball(.07, (0, .02, .14), "finecloth", BLACK, sub=1)
    m.tube([(0, .02, .18), (0, .01, .22)], [.025, .001], 5, "finecloth", (.1, .1, .12))
    for s in (-1, 1): m.box((.14, .015, .1), (s * .12, .03, -.02), euler(0, 0, s * -14), "finecloth", BLACK, .004)
    for s in (-1, 1): m.ball(.018, (s * .04, .06, .16), "glow", (1.4, .4, .2), sub=0)
    return m


# Allies. Each has idle, move, attack_0 (3 units), stagger and death.

def ally_pumpkin_imp():
    """A jack-o'-lantern on stubby vine legs: ribbed lobes, a carved glowing face, a curled stem, vine arms and a curly tail."""
    r = rng(201); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .4, 0), "root"); armR = B("armR", (-.3, .5, 0), "body"); armL = B("armL", (.3, .5, 0), "body"); legR = B("legR", (-.15, .14, 0), "body"); legL = B("legL", (.15, .14, 0), "body")
    PK, VINE = np.array((1.42, .62, .17)), (.60, .56, .34)
    lobes = [("body", (math.sin(i * math.pi / 4) * .17, .27, math.cos(i * math.pi / 4) * .17), (math.sin(i * math.pi / 4) * .17, .53, math.cos(i * math.pi / 4) * .17), .16, .16) for i in range(8)] + [("body", (0, .30, 0), (0, .50, 0), .20, .20)]
    eyes = [((s * .05, .49, .326), (s * .15, .57, .296), .034, .034) for s in (-1, 1)]; zig = [(x, .31 + .05 * (i % 2), .33 - 1.6 * x * x) for i, x in enumerate(np.linspace(-.17, .17, 8))]
    mouth = [(zig[i], zig[i + 1], .028, .028) for i in range(len(zig) - 1)]; nose = ((0, .40, .328), (0, .40, .328), .025, .025)
    f = Field(lobes, .04, eyes + mouth + [nose, ((0, .74, 0), (0, .74, 0), .07, .07)], .003, 16, 2)
    flesh(m, g, f, .024, "pumpkin", PK, 2.0, .04, lambda P, N: (1 - .32 * np.abs(np.sin(4 * np.arctan2(P[:, 0:1], P[:, 2:3]))) ** 2) * (1 + np.clip((P[:, 1:2] - .6) / .12, 0, 1) * np.array([-.15, .25, .5])) * np.where(near(f, P, eyes + mouth + [nose], .03), np.array([.4, .3, .3]), 1.0))
    for s in (-1, 1): m.tube(on(f, [(s * .05, .49, .326), (s * .15, .57, .296)]), .017, 4, "glow", (1.1, .9, .4), bone=body, caps=False, solid=False)
    m.tube(on(f, zig), .017, 4, "glow", (1.1, .9, .4), bone=body, caps=False, solid=False); m.ball(.022, on(f, (0, .40, .328))[0], "glow", (1.1, .9, .4), 1, bone=body, solid=False)
    # Curled stem, twig horns, a leaf and a tendril.
    m.tube([(0, .70, 0), (0, .78, 0), (.04, .86, 0), (.10, .90, .02)], [.042, .032, .026, .03], 7, "finebark", (.66, .64, .34), 0, .12, 3, bone=body)
    for s in (-1, 1): m.tube([(s * .10, .69, -.02), (s * .16, .78, -.04), (s * .17, .88, -.02)], [.02, .014, .002], 5, "finebark", (.7, .62, .4), bone=body)
    m.card(v(0, .70, 0), v(.18, 0, 0), v(.06, .12, .14), "leaf_maple", GOLD, .95, normal=v(0, 1, .3), bend=.04, seg=2, bone=body); m.card(v(0, .70, 0), v(-.15, 0, .02), v(-.1, .1, -.12), "leaf_oval", (.86, .84, .34), .95, normal=v(0, 1, 0), bend=.04, seg=2, bone=body)
    m.tube([v(.06, .76, 0) + v(.05 * math.sin(t * 5), .015 * t, .05 * math.cos(t * 5)) * (1 + .5 * t) + v(.04 * t, 0, .02) for t in np.linspace(0, 2.2, 14)], np.linspace(.008, .002, 14), 5, "finebark", (.7, .74, .36), bone=body, solid=False)
    m.tube([(0, .24, -.3), (0, .18, -.42), (0, .26, -.5), (0, .34, -.45), (0, .33, -.4)], [.03, .024, .02, .014, .006], 6, "finebark", VINE, 0, .1, 6, bone=body)
    # Vine arms with twig fingers, vine legs with half-pumpkin boots.
    for s, a, lg in ((-1, armR, legR), (1, armL, legL)):
        limb(m, (s * .30, .50, 0), (s * .5, .36, .1), .032, .025, a, r, mat="finebark", tint=VINE, knots=1)
        for k in (-1, 0, 1): m.tube([(s * .5, .36, .1), (s * (.52 + .02 * k), .31, .13 + .03 * k), (s * (.53 + .03 * k), .28, .16 + .045 * k)], [.014, .01, .002], 5, "finebark", VINE, bone=a)
        limb(m, (s * .15, .16, 0), (s * .19, .03, .06), .042, .034, lg, r, mat="finebark", tint=VINE, knots=0); m.ball(.07, (s * .19, .04, .1), "pumpkin", (1.3, .6, .2), 2, squash=(1, .55, 1.3), bone=lg)
    stand = pose(armR=(-14, 0, -10), armL=(-14, 0, 10))
    g.clip("idle", 1.6, clipseq(stand, (0, {}), (.5, pose(body=((0, 0, 0), (0, .03, 0)), armR=(-6, 0, -20), armL=(-6, 0, 20))), (1, {})), True)
    move_cycle(g, "move", .8 / 9.0, lambda s, mid: mix(stand, pose(body=((6 * s, 0, 4 * s), (0, .03 if mid else -.02, 0)), legR=(-30 * s, 0, 0), legL=(30 * s, 0, 0), armR=(30 * s, 0, -10), armL=(-30 * s, 0, 10))))
    attack(g, 0, stand, pose(body=((-20, 0, 0), (0, -.1, 0)), armR=(30, 0, -20), armL=(30, 0, 20), legR=(20, 0, 0), legL=(20, 0, 0)), pose(body=((30, 0, 0), (0, 0, .2)), armR=(-70, 0, -20), armL=(-70, 0, 20), legR=(-20, 0, 0), legL=(-20, 0, 0)), pose(body=((6, 0, 0), (0, 0, 0)), armR=(-30, 0, -10), armL=(-30, 0, 10)))
    fall = pose(body=((-60, 0, 20), (0, -.2, 0)), armR=(-40, 0, -40), armL=(-40, 0, 40)); fall_end = pose(body=((-88, 0, 26), (0, -.46, 0)), armR=(-60, 0, -50), armL=(-60, 0, 50), legR=(-40, 0, 0), legL=(-40, 0, 0))
    g.clip("stagger", 1, clipseq(stand, (0, {}), (.3, pose(body=((-16, 0, 10), (0, 0, 0)))), (1, {}))); g.clip("death", 1, clipseq(stand, (0, {}), (.3, fall), (1, fall_end)))
    m.bake_ao(.3, 12, .8)
    return m, g


def ally_fox():
    """A russet fox: blended flesh with a fur coat, white bib and tail tip, black stockings, black-tipped ears, burning amber eyes."""
    r = rng(211); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .3, 0), "root"); head = B("head", (0, .42, .24), "body"); B("tail", (0, .32, -.2), "body")
    for n, x, z in (("FR", -.065, .15), ("FL", .065, .15), ("BR", -.07, -.14), ("BL", .07, -.14)): B("leg" + n, (x, .28, z), "body"); B("paw" + n, (x * 1.1, .15 if n[0] == "F" else .17, z - (0 if n[0] == "F" else .03)), "leg" + n)
    RUST, WHITE, DARK = np.array((1.25, .62, .28)), np.array((1.4, 2.2, 4.6)), np.array((.2, .35, .7))
    core = [("body", (0, .31, .12), (0, .30, -.10), .105, .10), ("body", (0, .30, .14), (0, .28, .19), .10, .095), ("body", (0, .31, -.12), (0, .31, -.17), .10, .095), ("head", (0, .36, .17), (0, .43, .24), .07, .07), ("head", (0, .45, .27), (0, .45, .31), .07, .065), ("head", (0, .43, .34), (0, .41, .42), .04, .022),
            ("head", (-.05, .42, .31), (-.05, .42, .31), .04, .04), ("head", (.05, .42, .31), (.05, .42, .31), .04, .04), ("tail", (0, .32, -.2), (0, .30, -.40), .05, .085), ("tail", (0, .30, -.40), (0, .31, -.62), .085, .05)]
    legs = mirrored([("legFL", (.065, .27, .15), (.07, .15, .15), .045, .03), ("pawFL", (.07, .15, .15), (.07, .025, .16), .028, .026), ("legBL", (.07, .27, -.14), (.09, .17, -.10), .065, .04), ("pawBL", (.09, .17, -.10), (.08, .10, -.17), .035, .03), ("pawBL", (.08, .10, -.17), (.07, .025, -.13), .03, .027)])
    sock = [((s * .048, .465, .33), (s * .048, .465, .33), .024, .024) for s in (-1, 1)]
    f = Field(core + legs, .022, sock, .002, 24, 3)

    def tone(P, N):
        white = (((N[:, 1:2] < -.2) & (P[:, 1:2] < .3)) | ((P[:, 2:3] > .12) & (P[:, 1:2] < .34) & (np.abs(P[:, 0:1]) < .08)) | ((P[:, 2:3] > .34) & (P[:, 1:2] < .44)) | (P[:, 2:3] < -.55)); dark = (P[:, 1:2] < .15)
        return np.where(dark, DARK, np.where(white, WHITE, 1.0)) * np.where(near(f, P, sock, .02), np.array([.3, .3, .3]), 1.0)
    flesh(m, g, f, .018, "cloth", RUST, 2.0, .025, tone)
    fur(m, g, f, [((0, .35, z), .1) for z in (-.14, 0, .14)] + [((0, .34, .2), .1), ((0, .31, -.45), .13), ((0, .30, -.58), .1), ((-.06, .42, .3), .05), ((.06, .42, .3), .05)], lambda P: np.tile([0, -.3, -1], (len(P), 1)), 200, .07, .035, lambda p: RUST * (WHITE if (p[2] < -.52 or (p[2] > .12 and p[1] < .3)) else 1.0), r, lift=.35, soft=.03)
    for s in (-1, 1):
        for rot_, tin in ((euler(8, 0, -s * 15), np.array([RUST, RUST, (.3, .2, .2), (.15, .12, .14)])), (euler(4, 0, -s * 13), np.array([(1.5, 1.2, .9)] * 4))): m.lathe([(.032, 0), (.028, .045), (.014, .09), (.0, .125)] if tin[0][0] > 1.4 else [(.034, -.004), (.03, .045), (.015, .09), (.0, .13)], 8, "cloth", tin, (s * .048, .50, .26), rot_, bone=head)
        eye(m, f, head, (s * .048, .465, .325), .017, (1.4, 1.0, .3), "glow", .5, s * 18); m.tube([(s * .068, .495, .30), (s * .05, .50, .33), (s * .028, .488, .35)], [.005, .007, .004], 5, "cloth", (.18, .12, .1), bone=head)
        for k in (-1, 0, 1): m.tube([(s * .03, .41, .395), (s * .09, .415 + .008 * k, .405), (s * .15, .41 + .02 * k, .395)], [.003, .002, .001], 3, "cloth", (1.5, 1.5, 1.4), bone=head, caps=False, solid=False)
    m.ball(.02, (0, .405, .44), "fineleather", (.12, .1, .12), 2, squash=(1.2, .85, .9), bone=head); m.tube([(0, .4, .43), (0, .39, .415), (-.03, .385, .39)], .004, 4, "cloth", (.15, .1, .1), bone=head, solid=False)
    m.bake_ao(.25, 12, .8)
    ALL = ("legFR", "legFL", "legBR", "legBL", "pawFR", "pawFL", "pawBR", "pawBL")
    stand = pose(head=(-4, 0, 0), tail=(10, 0, 0))
    g.clip("idle", 2.0, clipseq(stand, (0, {}), (.5, pose(head=(-8, 12, 0), tail=(24, 0, 0))), (1, {})), True)

    def trot(s, mid):
        if mid:
            o = {n: (0, 0, 0) for n in ALL}; o.update({"pawFL": (50, 0, 0), "pawBR": (50, 0, 0)} if s > 0 else {"pawFR": (50, 0, 0), "pawBL": (50, 0, 0)}); return mix(stand, o, pose(body=((3 * s, 0, 0), (0, 0, 0)), head=(-4, 0, 0)))
        return mix(stand, pose(legFR=(-26 * s, 0, 0), legBL=(-26 * s, 0, 0), legFL=(26 * s, 0, 0), legBR=(26 * s, 0, 0), body=((3 * s, 0, 0), (0, -dip(.28, 26, False), 0)), head=(-4, 0, 0)))
    move_cycle(g, "move", 1.2 / 9.5, trot)
    crouch = pose(body=((-8, 0, 0), (0, -.06, 0)), head=(16, 0, 0), legFR=(20, 0, 0), legFL=(20, 0, 0), tail=(30, 0, 0)); snap = pose(body=((14, 0, 0), (0, 0, .2)), head=(-30, 0, 0), legFR=(-30, 0, 0), legFL=(-30, 0, 0), legBR=(20, 0, 0), legBL=(20, 0, 0), tail=(-20, 0, 0))
    attack(g, 0, stand, crouch, snap, pose(body=((4, 0, 0), (0, 0, 0)), head=(-8, 0, 0)))
    fall = pose(body=((0, 0, -60), (0, -.1, 0)), legFR=(-30, 0, 0), legFL=(20, 0, 0)); fall_end = pose(body=((0, 0, -88), (0, -.16, 0)), legFR=(-40, 0, 0), legFL=(30, 0, 0), legBR=(20, 0, 0), legBL=(-20, 0, 0), head=(0, 0, -20))
    g.clip("stagger", 1, clipseq(stand, (0, {}), (.3, pose(body=((0, 0, 14), (0, 0, 0)), head=(0, -20, 0))), (1, {}))); g.clip("death", 1, clipseq(stand, (0, {}), (.3, fall), (1, fall_end)))
    return m, g


def ally_hound():
    """A spectral hound: lean flesh in pale fur, deep chest and tucked waist, long ears, burning cyan eyes, a collar with a broken chain."""
    r = rng(221); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .6, 0), "root"); head = B("head", (0, .72, .42), "body"); B("tail", (0, .62, -.34), "body")
    for n, x, z in (("FR", -.12, .22), ("FL", .12, .22), ("BR", -.12, -.30), ("BL", .12, -.30)): B("leg" + n, (x, .60 if n[0] == "F" else .64, z), "body"); B("paw" + n, (x, .34 if n[0] == "F" else .38, z - (.01 if n[0] == "F" else -.04)), "leg" + n)
    PALE, GL = np.array((.95, 1.08, 1.05)), (.55, 1.3, 1.2)
    core = [("body", (0, .64, .14), (0, .62, -.2), .14, .11), ("body", (0, .58, .2), (0, .58, .24), .155, .15), ("body", (0, .64, -.2), (0, .64, -.3), .095, .095), ("body", (0, .66, -.32), (0, .66, -.36), .115, .11), ("head", (0, .66, .28), (0, .76, .38), .095, .085), ("head", (0, .78, .42), (0, .78, .46), .095, .085),
            ("head", (0, .75, .52), (0, .72, .62), .055, .04), ("tail", (0, .64, -.36), (0, .58, -.52), .045, .035), ("tail", (0, .58, -.52), (0, .50, -.68), .035, .012)]
    ears = mirrored([("head", (.08, .81, .41), (.125, .68, .40), .035, .026), ("head", (.125, .68, .40), (.13, .60, .395), .026, .014)])
    legs = mirrored([("legFL", (.11, .58, .22), (.12, .34, .21), .065, .04), ("pawFL", (.12, .34, .21), (.12, .045, .23), .036, .03), ("pawFL", (.12, .045, .23), (.12, .04, .29), .034, .03),
                     ("legBL", (.11, .64, -.32), (.14, .40, -.26), .085, .05), ("pawBL", (.14, .40, -.26), (.13, .27, -.34), .045, .035), ("pawBL", (.13, .27, -.34), (.12, .045, -.30), .035, .03), ("pawBL", (.12, .045, -.30), (.12, .04, -.24), .033, .03)])
    sock = [((s * .06, .795, .50), (s * .06, .795, .50), .03, .03) for s in (-1, 1)]
    f = Field(core + ears + legs, .03, sock, .003, 18, 4)
    flesh(m, g, f, .022, "cloth", PALE, 1.6, .035, lambda P, N: (1 - .3 * np.clip(-N[:, 1:2], 0, 1) * np.array([1, .8, .5])) * np.where(near(f, P, sock, .025), np.array([.3, .4, .4]), 1.0))
    fur(m, g, f, [((0, .70, z), .12) for z in np.linspace(-.3, .2, 5)] + [((0, .72, .34), .1), ((0, .6, -.45), .08), ((0, .54, -.6), .07)], lambda P: np.tile([0, -.3, -1], (len(P), 1)), 220, .12, .05, lambda p: PALE * (1.35 if p[1] > .66 else 1.05), r, lift=.4, soft=.03)
    for s in (-1, 1):
        eye(m, f, head, (s * .06, .795, .49), .024, GL, "glow", .5, s * 16); m.tube([(s * .09, .835, .45), (s * .065, .84, .485), (s * .035, .825, .51)], [.007, .01, .005], 5, "cloth", (.4, .5, .55), bone=head)
    m.ball(.026, (0, .745, .63), "fineleather", (.2, .24, .28), 2, squash=(1.3, .85, .9), bone=head)
    c0 = v(0, .71, .33); F = frame(v(0, .1, .1)); m.tube([c0 + F[:, 0] * math.cos(a) * .125 + F[:, 2] * math.sin(a) * .125 for a in np.linspace(0, 2 * math.pi, 17)], .018, 6, "metal", (.6, .56, .6), 0, .08, 2, bone=head, caps=False)
    chain(m, c0 + v(0, -.12, .02), c0 + v(0, -.25, .05), .02, 3, .022, head, "metal", (.6, .56, .6)); m.tube([c0 + v(0, -.26, .05), c0 + v(.02, -.29, .06)], [.01, .004], 4, "metal", (.6, .56, .6), bone=head)
    for k, x in enumerate((-.1, 0, .1)): m.card(v(x, .66, -.42), v(.1, 0, 0), v(0, .34, -.28), "rag", (.7, 1.0, 1.0), .9, normal=v(0, 1, 0), seg=2, bone=body)
    m.bake_ao(.3, 12, .8)
    ALL = ("legFR", "legFL", "legBR", "legBL", "pawFR", "pawFL", "pawBR", "pawBL")
    stand = pose(head=(-4, 0, 0), tail=(12, 0, 0))
    g.clip("idle", 2.0, clipseq(stand, (0, {}), (.5, pose(head=(-6, 10, 0), tail=(22, 0, 0))), (1, {})), True)

    def gallop(s, mid):
        if mid:
            o = {n: (0, 0, 0) for n in ALL}; o.update({"pawFL": (55, 0, 0), "pawBR": (55, 0, 0)} if s > 0 else {"pawFR": (55, 0, 0), "pawBL": (55, 0, 0)}); return mix(stand, o, pose(body=((-6, 0, 0), (0, .03, 0)), head=(-6, 0, 0), tail=(18, 0, 0)))
        return mix(stand, pose(legFR=(-34 * s, 0, 0), legFL=(-28 * s, 0, 0), legBR=(30 * s, 0, 0), legBL=(34 * s, 0, 0), body=((-4 * s, 0, 0), (0, -dip(.6, 34, False), 0)), head=(-6, 0, 0), tail=(18, 0, 0)))
    move_cycle(g, "move", 1.8 / 13.0, gallop)
    attack(g, 0, stand, pose(head=(-22, 0, 0), body=((-8, 0, 0), (0, -.03, 0)), tail=(30, 0, 0)), pose(head=(-36, 0, 0), body=((12, 0, 0), (0, 0, .34)), legFR=(-30, 0, 0), legFL=(-30, 0, 0)), pose(head=(-8, 0, 0), body=((2, 0, 0), (0, 0, .06))))
    fall = pose(body=((0, 0, -60), (0, -.2, 0)), legFR=(-20, 0, 0), legFL=(20, 0, 0)); fall_end = pose(body=((0, 0, -88), (0, -.36, 0)), legFR=(-40, 0, 0), legFL=(30, 0, 0), legBR=(10, 0, 0), legBL=(-20, 0, 0), head=(0, 0, -25))
    g.clip("stagger", 1, clipseq(stand, (0, {}), (.3, pose(body=((0, 0, 12), (0, 0, 0)), head=(-10, 20, 0))), (1, {}))); g.clip("death", 1, clipseq(stand, (0, {}), (.3, fall), (1, fall_end)))
    return m, g


def ally_effigy():
    """A small straw scarecrow on a stake: burlap stuffed with straw, a stitched sack head with burning eyes, a straw hat, a red scarf."""
    r = rng(231); m, g = Mesh(), Rig(); B = g.bone
    B("root", (0, 0, 0)); body = B("body", (0, .9, 0), "root"); head = B("head", (0, 1.52, 0), "body"); armR = B("armR", (-.4, 1.35, 0), "body"); armL = B("armL", (.4, 1.35, 0), "body"); legR = B("legR", (-.14, .85, 0), "body"); legL = B("legL", (.14, .85, 0), "body")
    sc0 = B("scarf0", (.10, 1.40, -.10), "body"); sc1 = B("scarf1", (.22, 1.36, -.2), "scarf0")
    BUR, TROU, COATC, SCARF = np.array((1.3, .96, .62)), .5, .75, (1.0, .24, .2)
    blobs = [("body", (0, .98, 0), (0, 1.18, 0), .20, .22, (1, 1, .85)), ("body", (0, 1.18, 0), (0, 1.36, 0), .22, .17, (1, 1, .8)), ("body", (-.22, 1.38, 0), (.22, 1.38, 0), .08, .08), ("head", (0, 1.42, 0), (0, 1.47, 0), .09, .08), ("head", (0, 1.55, 0), (0, 1.585, .01), .18, .17, (1, 1.05, .95)),
             ("armR", (-.24, 1.38, 0), (-.34, 1.2, 0), .075, .068), ("armR", (-.34, 1.2, 0), (-.40, .98, .04), .068, .06), ("armL", (.24, 1.38, 0), (.35, 1.22, 0), .075, .068), ("armL", (.35, 1.22, 0), (.38, 1.0, .06), .068, .06)]
    blobs += mirrored([("legL", (.10, .92, 0), (.13, .5, 0), .10, .085), ("legL", (.13, .5, 0), (.14, .12, .02), .085, .075), ("legL", (.14, .09, .02), (.14, .06, .1), .08, .07)])
    sock = [((s * .068, 1.58, .155), (s * .068, 1.58, .155), .042, .042) for s in (-1, 1)]; nose = ((0, 1.535, .17), (0, 1.535, .17), .02, .02)
    f = Field(blobs, .04, sock + [nose], .006, 12, 4)

    def paint(P, N):
        c = np.where(P[:, 1:2] < .93, TROU, np.where((np.abs(P[:, 0:1]) > .25) & (P[:, 1:2] < 1.42), COATC, np.where(P[:, 1:2] > 1.43, .55, 1.0)))
        return c * (1 - .25 * np.clip(-N[:, 1:2], 0, 1)) * np.where(near(f, P, sock, .02), .25, 1.0)
    flesh(m, g, f, .026, "cloth", BUR, 1.4, .04, paint)
    for s in (-1, 1): eye(m, f, head, (s * .068, 1.58, .15), .028, (1.0, .52, .08), "ember", .5, s * 22); m.tube([(s * .125, 1.635, .13), (s * .07, 1.655, .155), (s * .02, 1.64, .16)], [.008, .012, .006], 5, "cloth", (.22, .14, .1), bone=head)
    m.tube(on(f, [(-.09, 1.48, .145), (-.045, 1.455, .16), (.0, 1.45, .165), (.045, 1.455, .16), (.09, 1.48, .145)], .002), .006, 4, "cloth", (.12, .07, .06), bone=head, solid=False); stitches(m, f, head, (-.08, 1.475, .15), (.08, 1.475, .15), 6, .03, .004, (.12, .07, .06))
    patch(m, f, body, (-.1, 1.12, .17), (.09, .1), (.6, .3, .26), 14); patch(m, f, body, (.12, .9, .16), (.08, .09), (.45, .46, .56), -10); stitches(m, f, body, (.08, 1.3, .17), (.08, 1.18, .18), 5, .04)
    fur(m, g, f, [((0, 1.0, 0), .2), ((0, 1.4, .05), .17), ((-.4, .98, .04), .07), ((.38, 1.0, .06), .07), ((-.14, .1, 0), .07), ((.14, .1, 0), .07), ((-.15, 1.58, 0), .06), ((.15, 1.58, 0), .06)], lambda P: np.tile([0, -1, .1], (len(P), 1)), 170, .14, .06, STRAW, r, lift=.5, soft=.04)
    # Straw hat, scarf and the stake behind.
    m.lathe([(.10, 1.69), (.2, 1.695), (.28, 1.665), (.30, 1.67), (.24, 1.71), (.16, 1.725), (.1, 1.73)], 20, "straw", (1.36, .96, .5), lump=lambda a, i: 1 + .05 * np.sin(3 * a + 1), uscale=3, bone=head); m.tube([(0, 1.69, 0), (0, 1.76, -.005), (.01, 1.82, -.02), (.04, 1.86, -.03)], [.12, .095, .06, .02], 12, "straw", (1.36, .96, .5), 2, .09, 5, bone=head)
    m.tube(hring(1.725, .105, .105, 14), .016, 5, "cloth", SCARF, bone=head, caps=False)
    m.tube(hring(1.40, .12, .11, 16, 0, .0), .04, 7, "cloth", SCARF, 0, .14, 3, bone=body, caps=False)
    cloth_strip(m, [(.1, 1.40, -.08), (.18, 1.38, -.14), (.27, 1.34, -.2), (.36, 1.30, -.27)], .09, .14, SCARF, [sc0, sc0, sc1, sc1], r, (0, 1, .2), folds=.02)
    m.tube([(0, 0, -.14), (0, .8, -.14), (0, 1.6, -.14)], .03, 7, "wood", OAK, bone=body); m.beam((-.5, 1.42, -.14), (.5, 1.42, -.14), .04, .04, mat="wood", tint=OAK, bone=body)
    for s, a in ((-1, armR), (1, armL)): straw_tuft(m, (s * .39, .98, .05), (s * .15, -1, .1), .15, 8, r, a, .4, .06); m.tube(hring(1.02, .07, .07, 10, s * .385, .05), .012, 4, "leather", ROPE, bone=a, caps=False)
    for s, a in ((-1, legR), (1, legL)): straw_tuft(m, (s * .14, .16, .04), (0, -1, .3), .16, 7, r, a, .5, .06); m.box((.17, .05, .22), (s * .14, .03, .09), mat="fineleather", tint=(.4, .26, .2), bevel=.012, bone=a)
    m.tube(hring(.88, .21, .185, 18), .018, 6, "leather", ROPE, 0, .1, 2, bone=body, caps=False)
    m.bake_ao(.4, 14, .85)
    stand = pose(armR=(-10, 0, -10), armL=(-10, 0, 10), scarf0=(0, 0, 0))
    g.clip("idle", 2.4, clipseq(stand, (0, pose(scarf0=(0, 8, 6), scarf1=(0, -8, 4))), (.5, pose(body=((0, 0, 2), (0, 0, 0)), head=(0, 6, 2), armR=(-14, 0, -18), scarf0=(0, -6, -4), scarf1=(0, 10, -4))), (1, pose(scarf0=(0, 8, 6), scarf1=(0, -8, 4)))), True)
    move_cycle(g, "move", 1.0, lambda s, mid: mix(stand, pose(body=((3 * s, 0, 2 * s), (0, .02 if mid else -.007, 0)), legR=(-12 * s, 0, 0), legL=(12 * s, 0, 0), armR=(10 * s, 0, -10), armL=(-10 * s, 0, 10), scarf0=(0, 10 * s, 0))))
    attack(g, 0, stand, pose(armR=(30, 0, -40), armL=(30, 0, 40), body=((-8, 0, 0), (0, 0, 0))), pose(armR=(-100, 0, -30), armL=(-100, 0, 30), body=((14, 0, 0), (0, 0, .04))), pose(armR=(-40, 0, -10), armL=(-40, 0, 10)))
    fall = pose(body=((-40, 0, 6), (0, 0, 0)), armR=(-30, 0, -30)); fall_end = pose(body=((-88, 0, 10), (0, -.7, 0)), armR=(-30, 0, -60), armL=(-30, 0, 60), head=(-20, 0, 20))
    g.clip("stagger", 1, clipseq(stand, (0, {}), (.3, pose(body=((-10, 0, 6), (0, 0, 0)))), (1, {}))); g.clip("death", 1, clipseq(stand, (0, {}), (.3, fall), (1, fall_end)))
    return m, g


ASSETS = {
    "proj_thorn": proj_thorn, "proj_poison_fragment": proj_poison_fragment, "proj_rotten_apple": proj_rotten_apple,
    "proj_straw_blade": proj_straw_blade, "proj_hay_bale": proj_hay_bale, "proj_pumpkin_bomb": proj_pumpkin_bomb,
    "proj_arrow": proj_arrow, "proj_ice_shard": proj_ice_shard, "proj_ember": proj_ember, "proj_loaf": proj_loaf,
    "proj_wisp": proj_wisp, "proj_petal": proj_petal, "proj_crescent": proj_crescent, "proj_splinter": proj_splinter,
    "proj_crow": proj_crow,
    "ally_pumpkin_imp": ally_pumpkin_imp, "ally_fox": ally_fox, "ally_hound": ally_hound, "ally_effigy": ally_effigy,
}
