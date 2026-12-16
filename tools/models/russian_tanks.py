"""The T-72's family: T-72B3, T-90M, T-80BVM, T-62M, TOS-1A, BMPT.

Lengths, widths and heights follow the published ones (docs/rust-g1-receipt.md
has both side by side); the rest is by eye, after photographs of the vehicles.
"""

from tracked import *  # noqa: F401,F403
import kit

TW = 0.58  # track width, 2A46 family chassis


def t72_gear(x=1.40, kind='t72'):
    """Tracks and wheels. x: the middle of a track."""
    if kind == 't80':
        wh = [(2.02, 0.335), (1.17, 0.335), (0.46, 0.335), (-0.42, 0.335), (-1.16, 0.335), (-2.02, 0.335)]
        idl, spr = (2.86, 0.72, 0.28), (-2.86, 0.74, 0.31)
    elif kind == 't62':
        wh = [(2.02, 0.405), (1.15, 0.405), (0.28, 0.405), (-0.72, 0.405), (-1.80, 0.405)]
        idl, spr = (2.82, 0.64, 0.30), (-2.80, 0.66, 0.32)
    else:
        wh = [(2.14 - 0.856 * i, 0.375) for i in range(6)]
        idl, spr = (2.92, 0.68, 0.27), (-2.90, 0.70, 0.32)
    tank_gear(wh, idl, spr, x=x, top=0.98 if kind != 't62' else 0.90, holes=8 if kind != 't62' else 5, star=kind == 't62')


def tank_gear(wheels, idl, spr, x=1.40, top=0.98, holes=8, star=False):
    """Tracks, road wheels, idler and sprocket, both sides."""
    path = belt(wheels, idl, spr, ground=0.03, top=top)

    def side(_):
        track(x, TW, path)
        for y, r in wheels:
            road_wheel(x, y, r, w=0.40, z=r + 0.06, holes=holes, star=star)
        idler(x, *idl)
        sprocket(x, *spr)
    both(side)


def t72_hull(skirts='rubber', blocks='k5', slats=True, long=0.0, rear='v84', letter='Z', stern='drums', dozer=False):
    """The hull from the belly up. long: metres longer than a T-72 (T-90, T-80)."""
    L = 3.43 + long / 2
    roof = 1.36
    # The tub between the tracks.
    prism([(L - 0.28, 0.86), (L - 1.05, 0.46), (-L + 0.75, 0.46), (-L + 0.22, 0.78), (-L + 0.14, 1.24), (-1.0, roof), (1.72, roof), (1.86, roof - 0.04)], -1.09, 1.09)
    # The glacis plate runs out over the tracks' inner edges.
    prism([(L - 0.22, 0.84), (L - 0.30, 0.78), (1.80, roof - 0.10), (1.74, roof + 0.005)], -1.10, 1.10)

    def side(s):
        # Fender: a shelf the length of the hull, with a lip at each end.
        prism([(L - 0.10, 0.94), (L - 0.36, 1.07), (-L + 0.45, 1.07), (-L + 0.10, 0.90), (-L + 0.08, 0.93), (-L + 0.42, 1.11), (L - 0.34, 1.11), (L - 0.06, 0.97)], 1.08, 1.72)
        with surf('rubber'):
            box((0.60, 0.03, 0.30), (1.40, L - 0.04, 0.80), rot=(-12, 0, 0))
            box((0.60, 0.03, 0.34), (1.40, -L + 0.08, 0.76), rot=(10, 0, 0))
    both(side)

    # Right fender: fuel cells. Left: stowage boxes, then the exhaust.
    for y, l in ((1.05, 1.00), (-0.02, 1.02), (-1.10, 1.02), (-2.10, 0.86)):
        prism([(y - l / 2, 1.10), (y + l / 2, 1.10), (y + l / 2, 1.33), (y + l / 2 - 0.05, 1.37), (y - l / 2 + 0.05, 1.37), (y - l / 2, 1.33)], 1.12, 1.70, bevel=0.0)
        with detail():
            cyl(0.06, 0.03, (1.40, y + 0.2, 1.38), 'Z', sides=12)
            for q in (-0.28, 0.28):
                box((0.60, 0.03, 0.30), (1.41, y + q, 1.23))
    for y, l in ((0.95, 1.30), (-0.45, 1.36)):
        box((0.56, l, 0.27), (-1.41, y, 1.235), bevel=0.02)
        with detail():
            for q in (-0.35, 0.35):
                box((0.05, 0.07, 0.10), (-1.70, y + q, 1.27), surf_name='steel')
            box((0.57, 0.015, 0.02), (-1.41, y, 1.375), surf_name='soot')
    if rear == 'v84':
        # The diesel's exhaust leaves through the left fender.
        with surf('rust'):
            prism([(-1.35, 1.12), (-2.10, 1.12), (-2.10, 1.28), (-1.95, 1.36), (-1.50, 1.36), (-1.35, 1.28)], -1.68, -1.14)
            with detail():
                for i in range(5):
                    box((0.03, 0.10, 0.17), (-1.69, -1.45 - i * 0.14, 1.22), surf_name='soot')
        box((0.54, 0.55, 0.22), (-1.41, -2.50, 1.21), bevel=0.02)

    # The engine deck.
    if rear == 'turbine':
        grille(1.7, 0.50, (0, -1.55, roof - 0.015), n=8)
        box((1.95, 1.05, 0.05), (0, -2.38, roof - 0.065), rot=(-3.3, 0, 0))
        with surf('rust'):
            box((1.05, 0.22, 0.42), (0, -L + 0.08, 1.02), bevel=0.02)
            with surf('soot'):
                box((0.92, 0.02, 0.30), (0, -L - 0.035, 1.02))
            with detail():
                for i in range(5):
                    box((0.94, 0.05, 0.02), (0, -L - 0.04, 0.90 + i * 0.06), rot=(30, 0, 0))
    else:
        grille(1.9, 0.62, (0, -1.90, roof - 0.030), rot=(-2.6, 0, 0), n=9)
        grille(1.9, 0.46, (0, -2.78, roof - 0.075), rot=(-2.6, 0, 0), n=6)
        box((1.5, 0.36, 0.04), (0, -1.32, roof + 0.0), rot=(-1.5, 0, 0))
        with detail():
            cyl(0.14, 0.03, (0.55, -2.33, roof - 0.04), 'Z', sides=14)
            cyl(0.14, 0.03, (-0.55, -2.33, roof - 0.04), 'Z', sides=14)
    bolts((-1.02, -1.12, roof), (-1.02, -3.0, roof - 0.09), 14)
    bolts((1.02, -1.12, roof), (1.02, -3.0, roof - 0.09), 14)

    # The driver's hatch and his vision block.
    with at(0, 1.42, roof):
        hatch(0.27, (0, 0.02, 0.0), h=0.05, oval=0.82)
        periscope((0, 0.30, -0.01), w=0.26, h=0.08)

    # Reactive blocks across the glacis.
    ang = math.degrees(math.atan2(roof - 0.84, (L - 0.22) - 1.74))
    mid = ((L - 0.22) + 1.74) / 2
    zc = (0.84 + roof) / 2
    if blocks == 'k5':
        bricks(8, 2, (0.245, 0.40, 0.09), c=(0, mid - 0.06, zc + 0.02), rot=(-ang, 0, 0), jitter=0.02)
    elif blocks == 'relikt':
        bricks(6, 2, (0.33, 0.46, 0.11), c=(0, mid - 0.04, zc + 0.02), rot=(-ang, 0, 0), slope=0.02)
    elif blocks == 'brow':
        # The T-62M's slab of spaced armour on the nose.
        box((2.0, 1.10, 0.17), (0, mid - 0.02, zc + 0.085), rot=(-ang, 0, 0), bevel=0.02)
        with at(0, mid - 0.02, zc + 0.17, -ang, 0, 0):
            bolts((-0.92, -0.48, 0), (0.92, -0.48, 0), 9)
            bolts((-0.92, 0.48, 0), (0.92, 0.48, 0), 9)
    # Lights, hooks, cables.
    for s in (-1, 1):
        lamp((s * 0.92, L - 0.46, 1.06), r=0.08)
        with surf('steel'):
            box((0.10, 0.20, 0.13), (s * 0.62, L - 0.25, 0.74), bevel=0.02)
            box((0.10, 0.16, 0.13), (s * 0.72, -L + 0.10, 0.80), bevel=0.02)
        with detail():
            box((0.10, 0.02, 0.08), (s * 1.45, -L + 0.07, 1.00), surf_name='lightred')
    cable([(-1.02, L - 0.75, 1.10), (-1.05, 1.6, roof + 0.03), (-1.06, 0.6, roof + 0.02), (-1.05, -0.9, roof + 0.02), (-0.9, -1.6, roof + 0.01), (-1.0, -2.6, roof - 0.04), (-0.8, -L + 0.15, 1.16)])

    # What hangs on the stern.
    if stern == 'drums':
        drum((-0.52, -L - 0.10, 1.28))
        drum((0.52, -L - 0.10, 1.28))
        with surf('steel'):
            for x in (-0.95, -0.1, 0.1, 0.95):
                box((0.04, 0.36, 0.04), (x, -L + 0.08, 1.04), rot=(-14, 0, 0))
        log((0, -L - 0.05, 0.86))
    else:
        # Two exhausts in the stern plate, a box between them, spare links.
        with surf('rust'):
            for s in (-1, 1):
                box((0.46, 0.16, 0.26), (s * 0.70, -L + 0.10, 1.06), bevel=0.02)
                with detail(), surf('soot'):
                    box((0.36, 0.02, 0.17), (s * 0.70, -L + 0.015, 1.06))
        box((0.62, 0.26, 0.34), (0, -L + 0.04, 0.98), bevel=0.02)
        with surf('track'):
            for i in range(4):
                box((0.50, 0.12, 0.045), (-0.60 + i * 0.40, -L + 0.62, roof - 0.075), rot=(-2.6, 0, 90))

    # Skirts.
    def skirt(s):
        if skirts == 'plates':
            # Composite plates over the front, thinner ones behind.
            n = 7
            for i in range(n):
                y = L - 0.80 - 0.90 * i
                thick = 0.10 if i < 4 else 0.03
                with surf('era' if i < 4 else 'paint2'):
                    box((thick, 0.88, 0.56), (1.73 + thick / 2, y, 0.86), bevel=0.012 if i < 4 else 0.0)
                    with detail():
                        bolts((1.73 + thick, y - 0.34, 1.06), (1.73 + thick, y + 0.34, 1.06), 4, normal=(1, 0, 0))
                        bolts((1.73 + thick, y - 0.34, 0.66), (1.73 + thick, y + 0.34, 0.66), 4, normal=(1, 0, 0))
        elif skirts == 'rubber':
            n = 7
            for i in range(n):
                y = 2.62 - 0.89 * i
                with surf('paint2'):
                    box((0.018, 0.87, 0.50), (1.735, y, 0.86), rot=(0, kit.S.rng.uniform(-3, 3), 0))
            with detail():
                bolts((1.745, 2.95, 1.06), (1.745, -3.0, 1.06), 24, normal=(1, 0, 0))
        elif skirts in ('modules', 'relikt'):
            # Big reactive boxes over the front half, rubber and bags behind.
            for i in range(3):
                y = 2.28 - i * 0.80
                with surf('era'):
                    prism([(y - 0.385, 0.52), (y + 0.385, 0.52), (y + 0.385, 1.14), (y - 0.385, 1.14)], 1.73, 1.89, bevel=0.018)
                    with detail():
                        for zz in (0.68, 0.98):
                            box((0.02, 0.70, 0.02), (1.895, y, zz))
                        bolts((1.89, y - 0.30, 1.06), (1.89, y + 0.30, 1.06), 4, normal=(1, 0, 0))
                        bolts((1.89, y - 0.30, 0.60), (1.89, y + 0.30, 0.60), 4, normal=(1, 0, 0))
            with surf('canvas'):
                for i in range(3):
                    for j in range(2):
                        pillow((0.15, 0.50, 0.30), (1.80, -0.22 - i * 0.51, 0.68 + j * 0.31), puff=0.4)
            with surf('paint2'):
                box((0.018, 1.62, 0.52), (1.73, -0.75, 0.84))
            if slats:
                slat(1.50, 0.62, (1.83, -2.42, 0.94), rot=(0, 0, 90), n=8, posts=4)
                with surf('paint2'):
                    box((0.018, 1.50, 0.50), (1.725, -2.42, 0.84))
            else:
                with surf('paint2'):
                    for i in range(2):
                        box((0.018, 0.80, 0.52), (1.735, -2.02 - i * 0.82, 0.84), rot=(0, 2 - 4 * i, 0))
    both(skirt)
    if slats:
        slat(2.5, 0.50, (0, -L - 0.46, 1.02), n=7, posts=4)
        for x in (-1.15, 1.15):
            with surf('steel'):
                box((0.04, 0.50, 0.04), (x, -L - 0.22, 1.20))

    if dozer:
        with surf('paint2'):
            prism([(L + 0.02, 0.30), (L + 0.10, 0.30), (L + 0.22, 0.62), (L + 0.16, 0.95), (L + 0.10, 0.95), (L + 0.14, 0.62)], -1.62, 1.62)
        with surf('steel'):
            for x in (-0.8, 0.8):
                box((0.10, 0.50, 0.10), (x, L - 0.12, 0.60), rot=(-12, 0, 0))

    # The letter sits in the middle of one plate of the skirt.
    if letter:
        with detail(), surf('white'):
            flanks(letter, 0.44, 0.68 if skirts != 'rubber' else 0.84, 0.85, bold=0.16)
    point('driver', 0, 1.42, roof)


def gun_125(y0, z, end=6.10, sleeve=True, r=0.095):
    """The 2A46 with its sleeve joints and fume extractor; y0 where it leaves the mantlet."""
    ln = end - y0
    e = y0 + ln * 0.52
    with at(0, 0, z):
        barrel([(y0 - 0.25, r * 1.35), (y0 + 0.10, r * 1.30), (y0 + 0.14, r), (e - 0.02, r * 0.95), (e + 0.03, r * 1.42), (e + 0.62, r * 1.42), (e + 0.68, r * 0.92), (end - 0.16, r * 0.80), (end - 0.15, r * 0.88), (end, r * 0.88)], sides=12)
        with detail():
            for t in (0.16, 0.34, 0.78, 0.90):
                yy = y0 + ln * t
                torus(r * 0.98, 0.012, (0, yy, 0), 'Y', sides=16, ring=5, surf_name='steel')
                box((0.03, 0.05, 0.03), (0, yy, r), surf_name='steel')


def cast_turret(rx=1.12, ry=1.22, h=0.56, yc=-0.02):
    """The round cast turret of the T-72 and T-80."""
    def ring(kx, ky, z, dy=0.0, front=1.0):
        out = []
        for k in range(22):
            a = TAU * k / 22
            x, y = math.cos(a), math.sin(a)
            f = front if y > 0 else 1.0
            out.append((x * rx * kx, yc + dy + y * ry * ky * f, z))
        return out
    loft([ring(0.93, 0.92, 0.0), ring(1.0, 1.0, 0.10, 0, 1.04), ring(0.99, 0.99, 0.24, 0, 1.03), ring(0.88, 0.88, 0.42), ring(0.70, 0.70, h - 0.05, -0.04), ring(0.52, 0.52, h, -0.07)])


def wedge_era(n, a0, a1, r, z0, z1, depth=0.34, w=0.36, yc=0.0, rx=1.0):
    """Kontakt-5 wedges round the front of a turret: n each side, from a0 to a1
    degrees off the bow."""
    with surf('era'):
        for s in (-1, 1):
            for i in range(n):
                a = a0 + (a1 - a0) * i / max(1, n - 1)
                t = math.radians(90 - s * a)
                with at(r * math.cos(t) * rx, yc + r * math.sin(t), 0, 0, 0, -s * a):
                    # A wedge: the upper leaf slopes back, the lower one under it.
                    prism([(depth * 0.5, z0 + (z1 - z0) * 0.36), (depth * 0.42, z0 + (z1 - z0) * 0.28), (-depth * 0.3, z0), (-depth * 0.5, z0 + 0.06), (-depth * 0.5, z1 - 0.05), (-depth * 0.42, z1)], -w / 2, w / 2)
                    with detail():
                        bolts((-w * 0.36, depth * 0.28, z0 + (z1 - z0) * 0.50), (w * 0.36, depth * 0.28, z0 + (z1 - z0) * 0.50), 3, normal=(0, 0.5, 0.8))
                        bolts((-w * 0.36, -depth * 0.25, z1 - 0.06), (w * 0.36, -depth * 0.25, z1 - 0.06), 3, normal=(0, 0.5, 0.8))


def make_t72b3():
    with group('hull'):
        t72_gear()
        t72_hull(skirts='modules', blocks='k5', slats=True, letter='Z')
    with group('turret'):
        cast_turret()
        gun_125(1.20, 0.30)
        with surf('canvas'):
            box((0.62, 0.34, 0.34), (0, 1.20, 0.30), bevel=0.06)
        wedge_era(4, 19, 68, 1.30, 0.06, 0.52, depth=0.38, w=0.335)
        # Blocks on the roof and round the back quarters.
        bricks(3, 2, (0.25, 0.30, 0.07), c=(-0.02, 0.62, 0.515), rot=(-9, 0, 0), jitter=0.03)
        for s in (-1, 1):
            for i in range(3):
                a = 96 + i * 21
                t = math.radians(90 - s * a)
                with surf('era'):
                    box((0.34, 0.11, 0.30), (1.16 * math.cos(t), -0.02 + 1.24 * math.sin(t), 0.24), rot=(0, 0, -s * a), bevel=0.0)
        cupola((0.46, -0.24, 0.50))
        hatch(0.27, (-0.46, -0.30, 0.50), h=0.06)
        sosna((-0.62, 0.36, 0.40))
        with surf('paint2'):
            box((0.22, 0.30, 0.16), (-0.28, 0.28, 0.58), bevel=0.02)
        # Eight smoke tubes on the left cheek.
        smoke_tubes(4, (-1.12, 0.62, 0.40), 62, spread=4)
        smoke_tubes(4, (-1.28, 0.22, 0.34), 78, spread=4)
        # Boxes and the snorkel behind, bar armour round them.
        box((0.95, 0.40, 0.34), (-0.50, -1.36, 0.28), bevel=0.02)
        box((0.80, 0.40, 0.34), (0.52, -1.36, 0.28), bevel=0.02)
        with detail(), surf('steel'):
            for x in (-0.75, -0.25, 0.30, 0.74):
                box((0.04, 0.02, 0.12), (x, -1.57, 0.34))
        with surf('paint2'):
            cyl(0.12, 1.05, (-1.05, -0.95, 0.42), 'Y', sides=10)
        bustle_stow([('roll', (1.1, 0.13), (-0.2, -1.40, 0.56), (0, 0, 0)), ('pack', (0.42, 0.36, 0.28), (0.62, -1.36, 0.56), (0, 0, 12))], (0, 0, 0))
        slat(2.3, 0.40, (0, -1.78, 0.24), n=6, posts=4)
        for s in (-1, 1):
            slat(0.85, 0.40, (s * 1.28, -1.42, 0.24), rot=(0, 0, s * 70), n=6, posts=2)
        whip((-0.72, -0.86, 0.46), h=1.7)
        whip((0.82, -0.86, 0.42), h=1.2, lean=(0.05, -0.1))
        with surf('steel'):
            tube([(0.0, -1.02, 0.48), (0.0, -1.02, 0.86)], 0.018, sides=5)
            cyl(0.03, 0.08, (0.0, -1.02, 0.90), sides=6)
        with detail(), surf('white'):
            flanks('214', 0.26, -1.10, 0.30)


def welded_turret():
    """The T-90M's welded turret with its wedge of Relikt and its bustle."""
    half = [(0.0, 1.35), (0.34, 1.35), (1.18, 0.72), (1.36, 0.10), (1.22, -0.95), (0.95, -1.15), (0.0, -1.15)]
    slab_turret(half, [(0.0, 0.90, 0.90, 0.0), (0.16, 1.0, 1.0, 0.0), (0.36, 0.98, 0.98, 0.0), (0.60, 0.74, 0.74, -0.05)])


def make_t90m():
    with group('hull'):
        t72_gear()
        t72_hull(skirts='relikt', blocks='relikt', slats=True, letter='V')
    with group('turret'):
        welded_turret()
        gun_125(1.30, 0.30)
        box((0.56, 0.30, 0.36), (0, 1.36, 0.30), bevel=0.05)
        with surf('era'):
            for s in (-1, 1):
                for i in range(3):
                    t = i / 2
                    x, y = 0.52 + 0.56 * t, 1.28 - 0.52 * t
                    with at(s * x, y, 0.0, 0, 0, -s * 38):
                        prism([(0.30, 0.24), (0.24, 0.16), (-0.16, 0.05), (-0.26, 0.12), (-0.30, 0.52), (-0.20, 0.57)], -0.17, 0.17)
                for i in range(3):
                    box((0.10, 0.50, 0.34), (s * (1.36 - 0.045 * i), 0.02 - 0.50 * i, 0.26), rot=(0, 0, s * 6))
        # The bustle box.
        box((1.95, 0.72, 0.44), (0, -1.50, 0.30), bevel=0.03)
        with detail():
            for x in (-0.62, 0, 0.62):
                box((0.58, 0.02, 0.34), (x, -1.865, 0.30))
        bricks(5, 2, (0.24, 0.28, 0.06), c=(0.0, 0.50, 0.535), rot=(-11, 0, 0))
        hatch(0.27, (-0.46, -0.32, 0.60), h=0.06)
        cyl(0.36, 0.09, (0.46, -0.30, 0.62), sides=16)
        hatch(0.27, (0.46, -0.32, 0.66), h=0.05)
        rws((0.46, 0.20, 0.56), h=0.40)
        panoramic((0.08, -0.62, 0.58), r=0.13, h=0.40)
        sosna((-0.60, 0.36, 0.46))
        smoke_tubes(6, (-1.22, 0.30, 0.46), 74, spread=3)
        smoke_tubes(6, (1.22, 0.30, 0.46), -74, spread=3)
        bustle_stow([('roll', (1.3, 0.12), (-0.1, -1.55, 0.62), (0, 0, 0)), ('pack', (0.40, 0.34, 0.26), (0.70, -1.50, 0.62), (0, 0, -8))], (0, 0, 0))
        mesh_roof(2.5, 2.7, 1.62, None, [(-1.15, 0.85, 0.40), (1.15, 0.85, 0.40), (-1.05, -1.25, 0.50), (1.05, -1.25, 0.50)], bars=(8, 8), c=(0, -0.30))
        slat(2.2, 0.46, (0, -1.98, 0.20), n=7, posts=4)
        whip((-0.88, -1.30, 0.52), h=1.8)
        whip((0.88, -1.30, 0.52), h=1.8, lean=(-0.05, -0.16))
        with detail(), surf('white'):
            flanks('611', 0.26, -1.50, 0.30)


def make_t80bvm():
    with group('hull'):
        t72_gear(kind='t80')
        t72_hull(skirts='rubber', blocks='relikt', slats=False, rear='turbine', letter='Z', long=0.12)
        both(lambda s: [box((0.10, 0.74, 0.50), (1.79, 2.30 - i * 0.80, 0.84), bevel=0.02, surf_name='era') for i in range(4)])
    with group('turret'):
        cast_turret(rx=1.10, ry=1.18, h=0.55)
        gun_125(1.18, 0.30)
        with surf('canvas'):
            box((0.60, 0.32, 0.34), (0, 1.18, 0.30), bevel=0.06)
        # Relikt: two big leaves each side, meeting in an arrow.
        with surf('era'):
            for s in (-1, 1):
                for i in range(4):
                    a = 22 + i * 15.5
                    t = math.radians(90 - s * a)
                    with at(1.34 * math.cos(t), 1.36 * math.sin(t) - 0.05, 0, 0, 0, -s * a):
                        prism([(0.24, 0.28), (0.18, 0.20), (-0.16, 0.06), (-0.22, 0.12), (-0.26, 0.50), (-0.18, 0.55)], -0.175, 0.175)
        bricks(4, 2, (0.24, 0.28, 0.06), c=(0.0, 0.58, 0.50), rot=(-10, 0, 0), jitter=0.03)
        cupola((0.46, -0.24, 0.49))
        hatch(0.27, (-0.46, -0.30, 0.49), h=0.06)
        sosna((-0.60, 0.34, 0.40))
        smoke_tubes(4, (-1.18, 0.10, 0.36), 80, spread=4)
        smoke_tubes(4, (1.18, 0.10, 0.36), -80, spread=4)
        with surf('paint2'):
            cyl(0.22, 1.05, (0.0, -1.34, 0.34), 'X', sides=12)
            box((0.55, 0.34, 0.30), (-0.86, -1.10, 0.28), rot=(0, 0, 28), bevel=0.02)
            box((0.55, 0.34, 0.30), (0.86, -1.10, 0.28), rot=(0, 0, -28), bevel=0.02)
        bustle_stow([('roll', (1.0, 0.12), (0, -1.36, 0.66), (0, 0, 0))], (0, 0, 0))
        slat(2.0, 0.42, (0, -1.72, 0.26), n=6, posts=4)
        for s in (-1, 1):
            slat(0.9, 0.42, (s * 1.30, -1.28, 0.26), rot=(0, 0, s * 58), n=6, posts=3)
        whip((-0.70, -0.80, 0.44), h=1.7)
        with surf('steel'):
            tube([(0.0, -0.98, 0.46), (0.0, -0.98, 0.84)], 0.018, sides=5)
        with detail(), surf('white'):
            flanks('137', 0.26, -0.80, 0.30)


def make_t62m():
    with group('hull'):
        t72_gear(kind='t62')
        t72_hull(skirts='rubber', blocks='brow', slats=False, letter='Z', long=-0.24)
    with group('turret'):
        cast_turret(rx=1.06, ry=1.16, h=0.60)
        # The 115 mm gun, its extractor well forward.
        with at(0, 0, 0.32):
            barrel([(0.90, 0.13), (1.25, 0.125), (1.30, 0.085), (4.35, 0.082), (4.40, 0.125), (4.92, 0.125), (4.97, 0.080), (6.00, 0.075)], sides=12)
        box((0.46, 0.30, 0.36), (0, 1.12, 0.32), bevel=0.08)
        # The "eyebrows": two curved boxes of plate and filler.
        with surf('paint2'):
            for s in (-1, 1):
                ring = []
                for (q, z) in ((1.10, 0.10), (1.46, 0.14), (1.46, 0.44), (1.14, 0.50)):
                    ring.append((q, z))
                rings = []
                for i in range(7):
                    a = math.radians(90 - s * (14 + i * 11))
                    rings.append([(q * math.cos(a), q * math.sin(a) - 0.04, z) for q, z in ring])
                loft(rings if s > 0 else rings[::-1], smooth=False)
                with detail():
                    for i in range(6):
                        a = math.radians(90 - s * (18 + i * 11))
                        for z in (0.22, 0.36):
                            cyl(0.018, 0.03, (1.47 * math.cos(a), 1.47 * math.sin(a) - 0.04, z), 'Z', sides=6, surf_name='steel')
        cupola((-0.40, -0.18, 0.54), mg=False)
        hatch(0.27, (0.44, -0.16, 0.54), h=0.06)
        machine_gun((0.44, 0.22, 0.86), rot=(6, 0, 10))
        with surf('steel'):
            tube([(0.44, 0.10, 0.56), (0.44, 0.18, 0.78)], 0.03, sides=6)
        box((0.40, 0.26, 0.20), (0.10, 1.05, 0.62), bevel=0.02)
        lamp((0.52, 1.02, 0.62), r=0.13, depth=0.14, guard=False)
        with surf('paint2'):
            box((0.80, 0.36, 0.32), (-0.46, -1.26, 0.28), bevel=0.02)
            box((0.70, 0.36, 0.32), (0.44, -1.26, 0.28), bevel=0.02)
        bustle_stow([('roll', (1.2, 0.13), (0, -1.28, 0.56), (0, 0, 4)), ('box', (0.40, 0.26, 0.20), (0.60, -0.70, 0.64), (0, 0, 20))], (0, 0, 0))
        # A home-made roof of mesh on posts.
        mesh_roof(2.5, 2.5, 1.50, None, [(-1.10, 0.75, 0.40), (1.10, 0.75, 0.40), (-1.0, -1.0, 0.40), (1.0, -1.0, 0.40)], bars=(10, 10), c=(0, -0.15))
        smoke_tubes(4, (1.10, -0.20, 0.40), -84, spread=4)
        smoke_tubes(4, (1.06, -0.62, 0.40), -100, spread=4)
        whip((-0.66, -0.72, 0.50), h=1.6)
        # The dome is too round for a number: it goes on the bins behind.
        stamp('408', 0.22, (-0.46, -4.0, 0.28), (0, 1, 0))


def make_tos1a():
    with group('hull'):
        t72_gear()
        t72_hull(skirts='rubber', blocks=None, slats=False, letter='V')
        with surf('steel'):
            for s in (-1, 1):
                # The jacks it stands on to fire, drawn up against the back plate.
                box((0.20, 0.34, 0.40), (s * 0.86, -3.36, 0.72), bevel=0.02)
                tube([(s * 0.86, -3.56, 1.00), (s * 0.86, -3.56, 0.46)], 0.065, sides=8)
                box((0.24, 0.12, 0.14), (s * 0.86, -3.52, 0.86), bevel=0.02)
                box((0.44, 0.32, 0.05), (s * 0.86, -3.56, 0.44), bevel=0.0)
    with group('turret'):
        # The turntable, its cradle, and the pod of 24 tubes lying a little nose up.
        cyl(1.12, 0.20, (0, 0, 0.10), sides=20)
        box((1.90, 1.90, 0.26), (0, -0.10, 0.30), bevel=0.04)
        for s in (-1, 1):
            prism([(-0.80, 0.40), (0.55, 0.40), (0.25, 0.92), (-0.45, 0.92)], s * 0.98 - 0.09, s * 0.98 + 0.09, bevel=0.02)
        with at(0, -0.10, 0.98, 6, 0, 0):
            w, l, h = 2.46, 3.70, 0.98
            box((w, l - 0.30, h), (0, 0, 0), bevel=0.025)
            # The frame stands out round each end.
            for y in (-l / 2 + 0.12, l / 2 - 0.12):
                box((w + 0.10, 0.10, h + 0.10), (0, y, 0), bevel=0.0)
            for y in (-0.9, 0.0, 0.9):
                box((w + 0.07, 0.07, h + 0.07), (0, y, 0))
            p = (w - 0.10) / 8
            for j in range(3):
                for i in range(8):
                    x, z = (i - 3.5) * p, (j - 1) * 0.315
                    with surf('paint2'):
                        cyl(0.138, 0.12, (x, l / 2 - 0.02, z), 'Y', sides=10)
                    with detail():
                        cyl(0.112, 0.02, (x, l / 2 + 0.045, z), 'Y', sides=14, surf_name='soot' if (i * 5 + j * 3) % 7 == 0 else 'orange')
                        cyl(0.112, 0.02, (x, -l / 2 + 0.055, z), 'Y', sides=14, surf_name='soot')
            point('muzzle', 0, l / 2, 0)
            with detail(), surf('white'):
                flanks('V', 0.50, 0.45, 0)
        sosna((-1.12, 0.55, 0.36))
        hatch(0.26, (-0.60, 0.98, 0.32), h=0.05)
        smoke_tubes(4, (1.12, 0.62, 0.34), -70, spread=4)
        smoke_tubes(4, (-1.12, 0.10, 0.34), 90, spread=4)
        whip((0.85, -0.95, 0.42), h=1.9)


def make_bmpt():
    with group('hull'):
        t72_gear()
        t72_hull(skirts='relikt', blocks='relikt', slats=True, letter='V')
        # Grenade launchers on the front of the fenders.
        for s in (-1, 1):
            box((0.40, 0.70, 0.26), (s * 1.40, 2.05, 1.24), bevel=0.03)
            with surf('gunmetal'):
                cyl(0.035, 0.42, (s * 1.40, 2.55, 1.26), 'Y', sides=8)
    with group('turret'):
        half = [(0.0, 1.05), (0.42, 1.05), (0.98, 0.45), (1.05, -0.30), (0.88, -1.05), (0.0, -1.05)]
        slab_turret(half, [(0.0, 0.95, 0.95, 0), (0.12, 1.0, 1.0, 0), (0.30, 0.94, 0.94, 0), (0.42, 0.70, 0.74, 0)])
        # The twin 30 mm guns in their cradle.
        with at(0, 0, 0.62):
            box((0.62, 1.15, 0.36), (0, 0.05, 0.02), bevel=0.03)
            with surf('gunmetal'):
                for s in (-1, 1):
                    lathe([(0.55, 0.060), (1.00, 0.060), (1.05, 0.040), (2.95, 0.034), (3.00, 0.055), (3.18, 0.055)], 'Y', c=(s * 0.17, 0, 0), sides=9)
                    with detail(), surf('soot'):
                        cyl(0.03, 0.02, (s * 0.17, 3.185, 0), 'Y', sides=10)
                box((0.40, 0.06, 0.07), (0, 1.60, 0), bevel=0.0)
            point('muzzle', 0.17, 3.18, 0)
        # Two pairs of Ataka tubes.
        for s in (-1, 1):
            with at(s * 1.18, -0.05, 0.48):
                box((0.12, 0.60, 0.44), (-s * 0.18, 0.0, 0.0), bevel=0.02)
                with surf('paint2'):
                    for z in (-0.13, 0.14):
                        cyl(0.105, 1.85, (s * 0.02, 0.10, z), 'Y', sides=10)
                        cyl(0.120, 0.10, (s * 0.02, 1.00, z), 'Y', sides=10)
                        cyl(0.120, 0.10, (s * 0.02, -0.78, z), 'Y', sides=10)
                        with detail(), surf('orange'):
                            cyl(0.09, 0.02, (s * 0.02, 1.055, z), 'Y', sides=12)
                # The armoured cover over the tubes.
                with surf('era'):
                    box((0.05, 1.50, 0.62), (s * 0.18, 0.10, 0.0), bevel=0.0)
        panoramic((0.30, -0.42, 0.42), r=0.17, h=0.52)
        sosna((-0.46, 0.02, 0.42))
        hatch(0.25, (-0.42, -0.60, 0.40), h=0.05)
        smoke_tubes(6, (0.70, 0.72, 0.30), -42, spread=4)
        smoke_tubes(6, (-0.70, 0.72, 0.30), 42, spread=4)
        bustle_stow([('roll', (1.2, 0.12), (0, -1.12, 0.40), (0, 0, 0))], (0, 0, 0))
        whip((0.70, -0.85, 0.40), h=1.8)


MODELS = {
    't72b3': dict(make=make_t72b3, camo='wash', mount=1.36, seed=3),
    't90m': dict(make=make_t90m, camo='green', mount=1.36, seed=5, surfaces={'paint': {'col': '#515a3d'}, 'era': {'col': '#4c5339'}}),
    't80bvm': dict(make=make_t80bvm, camo='wash_light', mount=1.36, seed=8),
    't62m': dict(make=make_t62m, camo='green', mount=1.36, seed=11, surfaces={'paint': {'col': '#6a6a4c', 'var': 0.22}, 'paint2': {'col': '#595b41'}}),
    'tos1a': dict(make=make_tos1a, camo='wash_light', mount=1.36, seed=13),
    'bmpt': dict(make=make_bmpt, camo='green', mount=1.36, seed=17, surfaces={'paint': {'col': '#59613f'}, 'era': {'col': '#4d5439'}}),
}
