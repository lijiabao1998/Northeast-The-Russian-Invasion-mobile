"""The PLA's tracked vehicles: ZTZ-99A, ZTZ-96B, ZTQ-15, ZBD-04A, PGZ-09.

They wear the pixel pattern in its winter colours, a red star, a white number,
and blue panels on the sides and the roof so friends know them from above.
"""

from tracked import *  # noqa: F401,F403
from russian_tanks import t72_hull, gun_125, tank_gear
from russian_light import light_hull


def blue_top(w, l, c, rot=(0, 0, 0)):
    """The panel on the roof that tells our own drones who this is."""
    with surf('blue'):
        box((w, l, 0.012), c, rot=rot)


def flank_marks(y0, y1, z):
    """The blue stripe down each side, and a star ahead of it."""
    stripe(y0, y1, z)
    flanks('*', 0.16, y1 + 0.42, z - 0.02, surf_name='red')


def arrow_turret(front, side, back, h, wedge=0.46):
    """A welded turret whose nose is an arrow of bolted-on blocks. front: how
    far ahead the arrow's point is; side: half its width; back: the bustle."""
    half = [(0.0, front * 0.80), (0.30, front * 0.80), (side * 0.86, front * 0.28), (side * 0.94, -back * 0.45), (side * 0.80, -back), (0.0, -back)]
    slab_turret(half, [(0.0, 0.94, 0.94, 0), (0.14, 1.0, 1.0, 0), (h * 0.66, 0.98, 0.98, 0), (h, 0.80, 0.84, -0.04)])
    with surf('era'):
        for s in (-1, 1):
            # Three blocks from the gun out to the shoulder.
            n = 3
            x0, y0, x1, y1 = 0.36, front, side, front * 0.30
            ang = math.degrees(math.atan2(y0 - y1, x1 - x0))
            ln = math.hypot(x1 - x0, y1 - y0)
            for i in range(n):
                t = (i + 0.5) / n
                with at(s * (x0 + (x1 - x0) * t), y0 + (y1 - y0) * t, 0, 0, 0, -s * ang):
                    prism([(0.10, h * 0.42), (0.04, h * 0.30), (-wedge * 0.9, 0.05), (-wedge, 0.12), (-wedge, h * 0.96), (-wedge * 0.82, h + 0.02)], -ln / n / 2 + 0.008, ln / n / 2 - 0.008)
                    with detail():
                        bolts((-ln / n * 0.36, -wedge * 0.2, h * 0.66), (ln / n * 0.36, -wedge * 0.2, h * 0.66), 3, normal=(0, 0.6, 0.8))
                        bolts((-ln / n * 0.36, -wedge * 0.7, h * 0.92), (ln / n * 0.36, -wedge * 0.7, h * 0.92), 3, normal=(0, 0.6, 0.8))
            # Blocks down the side.
            for i in range(3):
                box((0.12, back * 0.36, h * 0.62), (s * (side * 0.97 - 0.02 * i), front * 0.02 - i * back * 0.38, h * 0.44), rot=(0, s * 6, -s * 2), bevel=0.0)


def make_ztz99a():
    L2 = 0.50
    with group('hull'):
        tank_gear([(2.36 - 0.93 * i, 0.365) for i in range(6)], (3.16, 0.68, 0.27), (-3.14, 0.70, 0.32), top=0.98)
        t72_hull(skirts='plates', blocks='relikt', slats=False, letter=None, long=L2, stern='plain', rear='flat')
        flank_marks(-2.2, 1.35, 0.90)
        stamp('*', 0.20, (0, 3.12, 4), (0, 0, -1), top=(0, -1, 0), surf_name='red')
    with group('turret'):
        arrow_turret(1.62, 1.30, 1.45, 0.60)
        gun_125(1.40, 0.30, end=6.55, r=0.098)
        box((0.52, 0.40, 0.36), (0, 1.36, 0.30), bevel=0.05)
        # Bustle: boxes and a basket round them.
        box((1.90, 0.66, 0.42), (0, -1.72, 0.30), bevel=0.03)
        with detail():
            for x in (-0.62, 0.0, 0.62):
                box((0.56, 0.02, 0.32), (x, -2.055, 0.30))
        basket(2.1, 0.42, 0.34, (0, -2.28, 0.10), n=4)
        bustle_stow([('pack', (0.50, 0.36, 0.30), (-0.66, -2.28, 0.28), (0, 0, 6)), ('roll', (0.9, 0.13), (0.30, -2.26, 0.28), (0, 0, 0)), ('roll', (1.4, 0.11), (0, -1.72, 0.60), (0, 0, 2))], (0, 0, 0))
        cupola((0.50, -0.30, 0.56))
        hatch(0.27, (-0.50, -0.36, 0.58), h=0.06)
        # The gunner's sight, the commander's, and the laser that blinds others'.
        with at(0.56, 0.42, 0.50):
            box((0.38, 0.46, 0.28), (0, 0, 0.14), bevel=0.03)
            with detail(), surf('glass'):
                box((0.26, 0.01, 0.15), (0, 0.234, 0.16))
        panoramic((-0.18, -0.10, 0.58), r=0.15, h=0.46)
        with at(-0.62, -0.92, 0.56):
            cyl(0.15, 0.10, (0, 0, 0.05), sides=12)
            box((0.26, 0.30, 0.26), (0, 0, 0.24), bevel=0.03)
            with detail(), surf('glass'):
                cyl(0.08, 0.02, (0, 0.155, 0.25), 'Y', sides=14)
        smoke_tubes(5, (-1.26, -0.52, 0.42), 92, spread=5)
        smoke_tubes(5, (1.26, -0.52, 0.42), -92, spread=5)
        whip((-0.86, -1.40, 0.52), h=2.0)
        whip((0.86, -1.40, 0.52), h=2.0, lean=(-0.05, -0.16))
        blue_top(0.80, 0.44, (0.02, -1.02, 0.612))
        flanks('105', 0.30, -1.72, 0.30)


def make_ztz96b():
    with group('hull'):
        tank_gear([(2.10 - 0.86 * i, 0.36) for i in range(6)], (2.86, 0.68, 0.27), (-2.86, 0.70, 0.31), top=0.97)
        t72_hull(skirts='rubber', blocks='k5', slats=False, letter=None, long=-0.10, stern='plain', rear='flat')
        flank_marks(-2.1, 1.30, 0.90)
        stamp('*', 0.19, (0, 2.86, 4), (0, 0, -1), top=(0, -1, 0), surf_name='red')
    with group('turret'):
        arrow_turret(1.46, 1.22, 1.20, 0.56, wedge=0.40)
        gun_125(1.25, 0.28, end=6.05)
        box((0.50, 0.36, 0.34), (0, 1.22, 0.28), bevel=0.05)
        basket(2.0, 0.62, 0.40, (0, -1.52, 0.08), n=5)
        bustle_stow([('pack', (0.55, 0.42, 0.34), (-0.62, -1.50, 0.28), (0, 0, 8)), ('pack', (0.48, 0.40, 0.30), (0.02, -1.52, 0.26), (0, 0, -5)), ('box', (0.50, 0.40, 0.28), (0.64, -1.50, 0.24), (0, 0, 3)), ('roll', (1.5, 0.11), (0, -1.36, 0.50), (0, 0, 0))], (0, 0, 0))
        cupola((0.48, -0.28, 0.52))
        hatch(0.27, (-0.48, -0.30, 0.54), h=0.06)
        with at(0.40, 0.46, 0.48):
            box((0.34, 0.42, 0.24), (0, 0, 0.12), bevel=0.03)
            with detail(), surf('glass'):
                box((0.23, 0.01, 0.13), (0, 0.214, 0.14))
        panoramic((-0.40, 0.18, 0.52), r=0.13, h=0.38)
        smoke_tubes(6, (-1.18, -0.34, 0.38), 94, spread=4)
        smoke_tubes(6, (1.18, -0.34, 0.38), -94, spread=4)
        whip((-0.80, -1.12, 0.48), h=1.9)
        whip((0.80, -1.12, 0.48), h=1.4, lean=(-0.05, -0.12))
        blue_top(0.74, 0.40, (0.0, -0.78, 0.572))
        flanks('318', 0.28, -0.62, 0.30)


def make_ztq15():
    with group('hull'):
        # A T-72's layout, narrower and longer: the wheels stand wider apart and stay round.
        with scaled(0.92, 1.0, 0.98):
            tank_gear([(2.25 - 0.92 * i, 0.34) for i in range(6)], (3.06, 0.68, 0.27), (-3.06, 0.70, 0.31), top=0.97)
        with scaled(0.92, 1.07, 0.98):
            t72_hull(skirts='plates', blocks='k5', slats=False, letter=None, stern='plain', rear='flat')
            flank_marks(-2.1, 1.35, 0.90)
            stamp('*', 0.19, (0, 2.95, 4), (0, 0, -1), top=(0, -1, 0), surf_name='red')
    with group('turret'):
        # A boxy turret, its loader in the bustle.
        half = [(0.0, 1.10), (0.30, 1.10), (0.98, 0.62), (1.04, -0.40), (0.98, -1.52), (0.0, -1.52)]
        slab_turret(half, [(0.0, 0.94, 0.95, 0), (0.12, 1.0, 1.0, 0), (0.40, 0.98, 1.0, 0), (0.58, 0.82, 0.92, -0.03)])
        with surf('era'):
            for s in (-1, 1):
                for i in range(2):
                    t = i / 1.0
                    with at(s * (0.50 + 0.36 * t), 1.06 - 0.26 * t, 0, 0, 0, -s * 35):
                        prism([(0.16, 0.24), (0.10, 0.16), (-0.12, 0.06), (-0.18, 0.12), (-0.18, 0.50), (-0.10, 0.55)], -0.20, 0.20)
                for i in range(4):
                    box((0.09, 0.44, 0.36), (s * 1.07, 0.34 - i * 0.47, 0.27), bevel=0.0)
        # The 105 mm gun.
        with at(0, 0, 0.28):
            barrel([(0.90, 0.14), (1.30, 0.13), (1.34, 0.085), (3.05, 0.080), (3.10, 0.118), (3.62, 0.118), (3.66, 0.076), (5.28, 0.072), (5.30, 0.082), (5.45, 0.082)], sides=12)
            with detail():
                for yy in (1.9, 2.5, 4.2, 4.7):
                    torus(0.082, 0.010, (0, yy, 0), 'Y', sides=16, ring=5, surf_name='steel')
        box((0.46, 0.32, 0.34), (0, 1.12, 0.28), bevel=0.05)
        basket(1.9, 0.48, 0.38, (0, -1.80, 0.08), n=5)
        bustle_stow([('pack', (0.55, 0.36, 0.32), (-0.55, -1.80, 0.26), (0, 0, 6)), ('pack', (0.45, 0.34, 0.28), (0.05, -1.80, 0.24), (0, 0, -4)), ('box', (0.46, 0.34, 0.26), (0.60, -1.80, 0.24), (0, 0, 0))], (0, 0, 0))
        hatch(0.26, (-0.44, -0.26, 0.57), h=0.06)
        cyl(0.34, 0.08, (0.44, -0.24, 0.58), sides=16)
        hatch(0.26, (0.44, -0.26, 0.61), h=0.05)
        rws((0.44, 0.14, 0.54), h=0.36)
        panoramic((-0.06, -0.06, 0.56), r=0.13, h=0.42)
        with at(-0.46, 0.42, 0.50):
            box((0.32, 0.40, 0.24), (0, 0, 0.12), bevel=0.03)
            with detail(), surf('glass'):
                box((0.22, 0.01, 0.13), (0, 0.204, 0.14))
        smoke_tubes(4, (-1.06, 0.52, 0.42), 78, spread=5)
        smoke_tubes(4, (1.06, 0.52, 0.42), -78, spread=5)
        whip((-0.76, -1.40, 0.52), h=2.0)
        whip((0.76, -1.40, 0.52), h=2.0, lean=(-0.05, -0.14))
        blue_top(0.80, 0.44, (0.0, -1.02, 0.592))
        flanks('527', 0.28, -0.60, 0.28)


def make_zbd04a():
    L, roof = 3.55, 1.55
    with group('hull'):
        light_hull(L, 1.60, roof, [2.16 - 0.84 * i for i in range(6)], 0.32, 1.36, 0.40, 1.85, None)
        # The engine is in front on the right: its grilles and exhaust.
        grille(0.95, 0.62, (0.66, L - 1.46, 1.425), rot=(-16.8, 0, 0), n=7)
        with surf('rust'):
            box((0.12, 0.60, 0.12), (1.40, L - 2.2, roof - 0.08))
        # Bolt-on plates down the side.
        def side(_):
            with surf('era'):
                for i in range(6):
                    y = 1.70 - i * 0.90
                    with at(1.535, y, 1.23, 0, -14, 0):
                        box((0.06, 0.86, 0.56), (0, 0, 0), bevel=0.0)
                        with detail():
                            bolts((0.035, -0.36, 0.22), (0.035, 0.36, 0.22), 5, normal=(1, 0, 0))
                            bolts((0.035, -0.36, -0.22), (0.035, 0.36, -0.22), 5, normal=(1, 0, 0))
                            box((0.07, 0.88, 0.07), (0, 0, 0.0), surf_name='blue')
        both(side)
        # The troop door, roof hatches, kit.
        box((1.10, 0.08, 0.80), (0, -L - 0.02, 1.02), bevel=0.02)
        with detail(), surf('lightred'):
            for s in (-1, 1):
                box((0.12, 0.03, 0.10), (s * 1.12, -L - 0.005, 1.28))
        for s in (-1, 1):
            box((0.60, 0.95, 0.05), (s * 0.40, -2.35, roof + 0.015))
            box((0.32, 1.10, 0.28), (s * 1.18, -2.60, roof + 0.10), bevel=0.02)
        bustle_stow([('roll', (1.4, 0.12), (0, -3.10, roof + 0.12), (0, 0, 0)), ('pack', (0.50, 0.40, 0.30), (0.45, -1.62, roof + 0.16), (0, 0, 12))], (0, 0, 0))
        stamp('*', 0.18, (0.32, L - 0.80, 4), (0, 0, -1), top=(0, -1, 0), surf_name='red')
    with group('turret'):
        half = [(0.0, 1.05), (0.34, 1.05), (0.94, 0.60), (1.04, -0.10), (0.92, -0.92), (0.0, -0.95)]
        slab_turret(half, [(0.0, 0.95, 0.95, 0), (0.12, 1.0, 1.0, 0), (0.38, 0.97, 0.97, 0), (0.56, 0.74, 0.78, -0.04)])
        with surf('era'):
            for s in (-1, 1):
                with at(s * 0.66, 0.88, 0, 0, 0, -s * 37):
                    prism([(0.10, 0.22), (0.04, 0.14), (-0.10, 0.06), (-0.14, 0.12), (-0.16, 0.46), (-0.08, 0.50)], -0.36, 0.36)
        with at(0, 0, 0.30):
            box((0.64, 0.44, 0.32), (0.06, 1.00, 0.0), bevel=0.05)
            lathe([(1.10, 0.10), (1.42, 0.10), (1.45, 0.072), (3.70, 0.066), (3.72, 0.075), (3.80, 0.075)], 'Y', sides=11)
            with surf('gunmetal'):
                lathe([(1.10, 0.052), (1.52, 0.052), (1.55, 0.032), (3.20, 0.028), (3.22, 0.044), (3.36, 0.044)], 'Y', c=(0.21, 0, 0.02), sides=8)
            with surf('steel'):
                box((0.34, 0.05, 0.16), (0.10, 2.60, 0.0))
            with detail(), surf('soot'):
                cyl(0.05, 0.02, (0, 3.805, 0), 'Y', sides=12)
            point('muzzle', 0, 3.80, 0)
        hatch(0.26, (0.42, -0.30, 0.54), h=0.06)
        hatch(0.26, (-0.42, -0.30, 0.54), h=0.06)
        with at(0.46, 0.36, 0.46):
            box((0.32, 0.40, 0.26), (0, 0, 0.13), bevel=0.03)
            with detail(), surf('glass'):
                box((0.22, 0.01, 0.14), (0, 0.204, 0.15))
        panoramic((-0.40, 0.20, 0.52), r=0.14, h=0.44)
        smoke_tubes(4, (-1.02, 0.08, 0.34), 86, spread=5)
        smoke_tubes(4, (1.02, 0.08, 0.34), -86, spread=5)
        basket(1.6, 0.44, 0.32, (0, -1.18, 0.10), n=4)
        with surf('canvas'):
            pillow((0.60, 0.36, 0.30), (-0.38, -1.18, 0.26), puff=0.45)
            pillow((0.52, 0.34, 0.26), (0.34, -1.18, 0.24), puff=0.45)
        whip((-0.64, -0.78, 0.50), h=1.8)
        whip((0.64, -0.78, 0.50), h=1.8, lean=(-0.05, -0.14))
        blue_top(0.60, 0.34, (0.0, -0.62, 0.565))
        flanks('241', 0.26, -0.50, 0.28)


def make_pgz09():
    L, roof = 3.40, 1.55
    with group('hull'):
        light_hull(L, 1.62, roof, [2.05 - 0.82 * i for i in range(6)], 0.32, 1.38, 0.42, 1.60, None)
        grille(1.0, 0.60, (0.66, L - 1.28, 1.43), rot=(-19, 0, 0), n=7)
        with surf('rust'):
            box((0.12, 0.60, 0.12), (1.42, L - 2.0, roof - 0.08))
        box((1.10, 0.08, 0.80), (0, -L - 0.02, 1.02), bevel=0.02)
        for s in (-1, 1):
            box((0.34, 1.40, 0.26), (s * 1.20, -2.35, roof + 0.08), bevel=0.02)
        flank_marks(-2.2, 1.2, 1.18)
        stamp('*', 0.18, (0.32, L - 0.72, 4), (0, 0, -1), top=(0, -1, 0), surf_name='red')
    with group('turret'):
        half = [(0.0, 1.10), (0.52, 1.10), (0.86, 0.66), (0.90, -0.90), (0.72, -1.42), (0.0, -1.42)]
        slab_turret(half, [(0.0, 0.98, 0.98, 0), (0.10, 1.0, 1.0, 0), (0.62, 0.98, 0.98, 0), (0.86, 0.84, 0.90, -0.05)])
        for s in (-1, 1):
            # A gun in its housing on each side, laid a little up.
            with at(s * 1.12, 0.10, 0.50, 11, 0, 0):
                box((0.36, 1.50, 0.46), (0, -0.10, 0), bevel=0.04)
                with detail():
                    box((0.37, 0.60, 0.28), (0, -0.30, 0.02))
                lathe([(0.62, 0.115), (1.20, 0.105), (1.24, 0.062), (3.10, 0.050), (3.12, 0.085), (3.42, 0.080)], 'Y', sides=11)
                with surf('steel'), detail():
                    for k in range(6):
                        torus(0.070, 0.012, (0, 1.35 + k * 0.14, 0), 'Y', sides=14, ring=5)
                with detail(), surf('soot'):
                    cyl(0.05, 0.02, (0, 3.425, 0), 'Y', sides=12)
            box((0.30, 0.50, 0.40), (s * 0.92, 0.0, 0.46), bevel=0.03)
        point('muzzle', 1.12, 3.4, 1.15)
        # The tracking radar between them, the search radar on its mast behind.
        with at(0.0, 0.86, 0.90):
            box((0.40, 0.34, 0.30), (0, -0.10, 0.10), bevel=0.04)
            with surf('canvas'):
                lathe([(0.04, 0.30), (0.10, 0.30), (0.15, 0.22), (0.17, 0.08)], 'Y', c=(0, 0, 0.16), sides=16)
        with at(-0.52, 0.66, 0.84):
            box((0.28, 0.34, 0.30), (0, 0, 0.15), bevel=0.03)
            with detail(), surf('glass'):
                box((0.18, 0.01, 0.16), (0, 0.174, 0.17))
        with surf('paint2'):
            box((0.50, 0.40, 0.22), (0, -1.02, 0.94), bevel=0.03)
            cyl(0.10, 0.50, (0, -1.02, 1.22), sides=10)
        with at(0, -1.02, 1.70, -8, 0, 0):
            box((1.90, 0.14, 0.62), (0, 0, 0), bevel=0.04)
            with detail():
                for i in range(9):
                    box((0.03, 0.02, 0.56), ((i - 4) * 0.21, 0.075, 0))
        hatch(0.26, (0.40, -0.20, 0.85), h=0.06)
        hatch(0.26, (-0.40, -0.20, 0.85), h=0.06)
        smoke_tubes(4, (-0.62, 1.10, 0.30), 18, spread=5)
        smoke_tubes(4, (0.62, 1.10, 0.30), -18, spread=5)
        whip((-0.66, -1.28, 0.78), h=1.8)
        blue_top(0.70, 0.36, (0.0, -0.58, 0.868))
        flanks('604', 0.30, -0.95, 0.40)


MODELS = {
    'ztz99a': dict(make=make_ztz99a, camo='digital_winter', mount=1.36, seed=41),
    'ztz96b': dict(make=make_ztz96b, camo='digital', mount=1.36, seed=43),
    'ztq15': dict(make=make_ztq15, camo='digital_winter', mount=1.33, seed=45),
    'zbd04a': dict(make=make_zbd04a, camo='digital', mount=1.55, seed=47),
    'pgz09': dict(make=make_pgz09, camo='digital_winter', mount=1.55, seed=49),
}
