"""Armoured cars and carriers on wheels: BTR-82A, ZBL-08, Tigr-M, CSK-181."""

from tracked import *  # noqa: F401,F403


def big_wheel(x, y, r, w, z=None, lugs=18, hub='paint2', bolts_n=8):
    """A tyre with a deep tread and its rim, outside toward +X."""
    z = r if z is None else z
    with at(x, y, z):
        with surf('rubber'):
            lathe([(-w / 2, r * 0.62), (-w / 2, r * 0.88), (-w / 2 + 0.05, r * 0.985), (w / 2 - 0.05, r * 0.985), (w / 2, r * 0.88), (w / 2 - 0.005, r * 0.62), (w / 2 - 0.18, r * 0.60)], 'X', sides=18)
            with detail():
                for k in range(lugs):
                    a = TAU * k / lugs
                    for s in (-1, 1):
                        b = a + (TAU / lugs / 2 if s > 0 else 0)
                        box((w * 0.46, r * 0.14, 0.05), (s * w * 0.26, r * 0.985 * math.cos(b), r * 0.985 * math.sin(b)), rot=(math.degrees(b) + 90, 0, 0))
        with surf(hub):
            o = w / 2
            lathe([(o - 0.17, r * 0.61), (o - 0.015, r * 0.625), (o - 0.03, r * 0.55), (o - 0.12, r * 0.44), (o - 0.09, r * 0.22), (o - 0.02, r * 0.17), (o + 0.01, r * 0.10)], 'X', sides=14)
            with detail(), surf('steel'):
                for k in range(bolts_n):
                    a = TAU * k / bolts_n
                    cyl(0.018, 0.04, (o - 0.07, r * 0.33 * math.cos(a), r * 0.33 * math.sin(a)), 'X', sides=6)
                torus(r * 0.59, 0.014, (o - 0.015, 0, 0), 'X', sides=26, ring=5)


def hexring(y, belt_z, low_x, belt_x, top_x, low_z, top_z):
    """A carrier's cross-section: narrow below, wide at the belt, narrower at the roof."""
    return [(low_x, y, low_z), (belt_x, y, belt_z), (top_x, y, top_z), (-top_x, y, top_z), (-belt_x, y, belt_z), (-low_x, y, low_z)]


def make_btr82a():
    L, roof = 3.80, 1.90
    wy = [2.55, 1.12, -0.62, -2.12]
    with group('hull'):
        loft([hexring(L - 0.05, 1.16, 0.80, 1.02, 0.92, 1.02, 1.22), hexring(L - 1.15, 1.22, 0.92, 1.40, 1.04, 0.56, 1.74), hexring(L - 1.75, 1.24, 0.95, 1.45, 1.08, 0.48, roof),
              hexring(-L + 1.60, 1.24, 0.95, 1.45, 1.08, 0.48, roof), hexring(-L + 0.30, 1.24, 0.92, 1.38, 1.00, 0.72, roof - 0.06), hexring(-L, 1.22, 0.86, 1.22, 0.92, 0.95, roof - 0.22)], smooth=False)

        def side(_):
            for y in wy:
                big_wheel(1.24, y, 0.58, 0.34)
                with surf('steel'):
                    cyl(0.10, 0.5, (0.95, y, 0.58), 'X', sides=7)
            # Wheel arches: a lip along the belt.
            prism([(L - 0.75, 1.20), (-L + 0.35, 1.20), (-L + 0.35, 1.25), (L - 0.75, 1.25)], 1.36, 1.50)
            # The door between the second and third axles.
            with at(1.27, 0.26, 1.56, 0, -29, 0):
                box((0.05, 0.62, 0.50), (0, 0, 0), bevel=0.01)
                with detail():
                    box((0.07, 0.04, 0.16), (0.01, 0.2, 0.05), surf_name='steel')
            # Firing ports and vision blocks.
            for y in (1.55, 0.95, -0.55, -1.10):
                with at(1.265, y, 1.58, 0, -29, 0):
                    with detail():
                        cyl(0.07, 0.04, (0.01, 0, 0), 'X', sides=10, surf_name='steel')
                        box((0.03, 0.16, 0.08), (0.01, 0, 0.18), surf_name='glass')
            # Exhaust along the stern, and a box.
            with surf('rust'):
                cyl(0.10, 1.15, (1.30, -2.75, 1.56), 'Y', sides=9)
            with surf('paint2'):
                box((0.24, 0.80, 0.26), (1.36, -1.62, 1.44), rot=(0, -20, 0), bevel=0.02)
            handle((1.12, 1.2, 1.84), (1.12, 0.6, 1.84), (0.05, 0, 0.05))
            slat(2.2, 0.60, (1.66, 1.30, 1.34), rot=(0, 0, 90), n=8, posts=4)
            slat(2.2, 0.60, (1.66, -1.45, 1.34), rot=(0, 0, 90), n=8, posts=4)
            with surf('steel'):
                for y in (2.2, 0.4, -0.5, -2.4):
                    box((0.34, 0.03, 0.03), (1.48, y, 1.24))
        both(side)
        # Windscreen visors, lights, trim vane.
        for s in (-1, 1):
            with at(s * 0.48, L - 1.44, 1.825, -15, 0, 0):
                box((0.62, 0.40, 0.05), (0, 0, 0.02), bevel=0.01)
                with detail(), surf('glass'):
                    box((0.42, 0.14, 0.02), (0, 0.06, 0.05))
            lamp((s * 0.88, L - 0.78, 1.60), r=0.09)
            hatch(0.25, (s * 0.50, L - 2.12, roof), h=0.05)
            with surf('steel'):
                box((0.10, 0.18, 0.13), (s * 0.55, L - 0.04, 1.02), bevel=0.02)
        with surf('paint2'):
            with at(0, L - 0.60, 1.485, -25.3, 0, 0):
                box((1.6, 0.80, 0.035), (0, 0, 0.02))
                with detail():
                    for x in (-0.5, 0, 0.5):
                        box((0.05, 0.78, 0.03), (x, 0, 0.045))
        # Roof hatches, engine covers.
        for s in (-1, 1):
            box((0.58, 0.80, 0.045), (s * 0.42, -1.30, roof + 0.015))
            box((0.80, 0.70, 0.05), (s * 0.46, -2.48, roof + 0.005))
        grille(1.5, 0.34, (0, -3.12, roof - 0.020), rot=(-2.6, 0, 0), n=5)
        with surf('paint2'):
            cyl(0.42, 0.06, (0, -L - 0.01, 1.22), 'Y', sides=14)
        cable([(0.95, 1.9, roof + 0.01), (0.98, 0.9, roof + 0.02), (0.98, -0.9, roof + 0.02), (0.90, -2.2, roof + 0.02)])
        bustle_stow([('roll', (1.2, 0.12), (-0.1, -2.95, roof + 0.12), (0, 0, 4)), ('pack', (0.45, 0.4, 0.3), (0.70, -2.2, roof + 0.16), (0, 0, 10)), ('box', (0.5, 0.34, 0.24), (-0.70, -2.15, roof + 0.15), (0, 0, -6))], (0, 0, 0))
        with detail(), surf('white'):
            flanks('Z', 0.40, 2.02, 1.58, out=1.55)
            stamp('052', 0.22, (-0.80, -6, 1.42), (0, 1, 0))
    with group('turret'):
        cyl(0.62, 0.10, (0, 0, 0.05), sides=18)
        half = [(0.0, 0.62), (0.22, 0.62), (0.50, 0.30), (0.56, -0.20), (0.42, -0.62), (0.0, -0.66)]
        slab_turret(half, [(0.08, 1.0, 1.0, 0), (0.28, 0.98, 0.98, 0), (0.48, 0.66, 0.70, -0.03)])
        box((0.34, 0.46, 0.30), (0.0, 0.56, 0.34), bevel=0.04)
        with surf('gunmetal'):
            lathe([(0.70, 0.065), (1.15, 0.060), (1.18, 0.036), (2.72, 0.030), (2.74, 0.050), (2.92, 0.050)], 'Y', c=(0, 0, 0.36), sides=9)
            cyl(0.018, 0.62, (0.16, 0.98, 0.34), 'Y', sides=6)
            with detail(), surf('soot'):
                cyl(0.028, 0.02, (0, 2.925, 0.36), 'Y', sides=10)
        point('muzzle', 0, 2.92, 0.36)
        hatch(0.22, (-0.10, -0.24, 0.47), h=0.05)
        sosna((0.30, 0.10, 0.36))
        lamp((-0.34, 0.40, 0.48), r=0.10, depth=0.12, guard=False)
        smoke_tubes(3, (0.50, -0.20, 0.26), -78, spread=6)
        smoke_tubes(3, (-0.50, -0.20, 0.26), 78, spread=6)
        with surf('canvas'):
            pillow((0.55, 0.26, 0.24), (0, -0.76, 0.22), puff=0.4)
        whip((-0.32, -0.46, 0.42), h=1.5)


def ifv_turret():
    """The two-man 30 mm turret of the Chinese carriers, a missile on its side."""
    half = [(0.0, 0.92), (0.30, 0.92), (0.72, 0.50), (0.82, -0.20), (0.70, -0.86), (0.0, -0.90)]
    slab_turret(half, [(0.0, 0.96, 0.96, 0), (0.12, 1.0, 1.0, 0), (0.36, 0.95, 0.95, 0), (0.54, 0.72, 0.76, -0.04)])
    box((0.40, 0.50, 0.32), (0.0, 0.82, 0.32), bevel=0.04)
    with surf('gunmetal'):
        lathe([(0.95, 0.070), (1.45, 0.065), (1.48, 0.038), (3.02, 0.032), (3.04, 0.054), (3.22, 0.054)], 'Y', c=(0, 0, 0.34), sides=9)
        cyl(0.02, 0.6, (0.17, 1.22, 0.32), 'Y', sides=6)
        with detail(), surf('soot'):
            cyl(0.03, 0.02, (0, 3.225, 0.34), 'Y', sides=10)
    point('muzzle', 0, 3.22, 0.34)
    hatch(0.24, (-0.34, -0.26, 0.52), h=0.05)
    hatch(0.24, (0.34, -0.26, 0.52), h=0.05)
    sosna((0.42, 0.34, 0.42))
    panoramic((-0.42, 0.24, 0.44), r=0.12, h=0.36)
    # The missile on its rail.
    with surf('steel'):
        box((0.10, 0.9, 0.07), (0.94, 0.0, 0.30))
    with surf('paint2'):
        cyl(0.085, 1.25, (0.98, 0.10, 0.42), 'Y', sides=9)
    with detail(), surf('orange'):
        cyl(0.07, 0.02, (0.98, 0.73, 0.42), 'Y', sides=12)
    smoke_tubes(4, (-0.80, 0.22, 0.32), 80, spread=5)
    basket(1.3, 0.42, 0.28, (0, -1.10, 0.10), n=3)
    with surf('canvas'):
        pillow((0.55, 0.36, 0.28), (-0.30, -1.10, 0.26), puff=0.45)
        pillow((0.45, 0.34, 0.24), (0.32, -1.10, 0.24), puff=0.45)
    whip((-0.55, -0.70, 0.50), h=1.6)


def make_zbl08():
    L, roof = 3.95, 1.98
    wy = [2.45, 1.10, -0.80, -2.15]
    with group('hull'):
        loft([hexring(L, 1.08, 0.82, 1.02, 0.98, 0.92, 1.16), hexring(L - 1.05, 1.20, 0.90, 1.36, 1.16, 0.52, 1.62), hexring(L - 2.15, 1.22, 0.95, 1.46, 1.22, 0.46, roof),
              hexring(-L + 0.15, 1.22, 0.95, 1.46, 1.22, 0.46, roof), hexring(-L, 1.22, 0.94, 1.42, 1.18, 0.60, roof - 0.04)], smooth=False)

        def side(s):
            for y in wy:
                big_wheel(1.24, y, 0.57, 0.36)
                with surf('steel'):
                    cyl(0.10, 0.5, (0.95, y, 0.57), 'X', sides=7)
            # Bolt-on plates along the side, with the blue stripe our side wears.
            for i in range(6):
                y = 1.32 - i * 0.98
                with at(1.365, y, 1.60, 0, -17.5, 0), surf('era'):
                    box((0.06, 0.94, 0.62), (0, 0, 0), bevel=0.008)
                    with detail():
                        bolts((0.035, -0.38, 0.24), (0.035, 0.38, 0.24), 5, normal=(1, 0, 0))
                        bolts((0.035, -0.38, -0.24), (0.035, 0.38, -0.24), 5, normal=(1, 0, 0))
                        box((0.07, 0.96, 0.07), (0, 0, 0.02), surf_name='blue')
            prism([(L - 1.0, 1.18), (-L + 0.10, 1.18), (-L + 0.10, 1.23), (L - 1.0, 1.23)], 1.38, 1.52)
            with surf('paint2'):
                box((0.30, 0.90, 0.28), (1.36, 0.15, 1.02), bevel=0.02)
            lamp((0.94, L - 0.76, 1.48), r=0.09)
            with surf('steel'):
                box((0.10, 0.18, 0.13), (0.58, L + 0.02, 0.98), bevel=0.02)
                tube([(1.14, L - 1.5, 1.80), (1.42, L - 1.36, 2.02)], 0.012, sides=4)
                box((0.14, 0.03, 0.20), (1.46, L - 1.34, 2.06), surf_name='glass')
        both(side)
        # The engine sits in front on the right, its grilles on the glacis.
        grille(0.95, 0.70, (0.52, L - 1.58, 1.805), rot=(-18.1, 0, 0), n=8)
        hatch(0.26, (-0.56, L - 1.85, 1.885), rot=(-18.1, 0, 0), h=0.05)
        periscope((-0.56, L - 1.50, 1.765), w=0.30)
        with surf('rust'):
            cyl(0.07, 0.70, (1.25, L - 2.3, 1.94), 'Y', sides=8)
        with surf('paint2'):
            with at(0, L - 0.52, 1.395, -23.6, 0, 0):
                box((1.75, 0.78, 0.035), (0, 0, 0.02))
        # Rear: roof hatches and the ramp.
        for s in (-1, 1):
            box((0.62, 1.05, 0.05), (s * 0.52, -2.35, roof + 0.015))
            with detail(), surf('lightred'):
                box((0.10, 0.02, 0.10), (s * 1.20, -L - 0.005, 1.46))
        box((1.35, 0.06, 0.98), (0, -L - 0.01, 1.26), bevel=0.02)
        bustle_stow([('roll', (1.5, 0.12), (0, -1.55, roof + 0.12), (0, 0, 0)), ('pack', (0.42, 0.4, 0.3), (-0.95, -2.9, roof + 0.14), (0, 0, 10)), ('box', (0.6, 0.36, 0.26), (0.85, -3.2, roof + 0.14), (0, 0, 4))], (0, 0, 0))
        cable([(1.05, 0.8, roof + 0.01), (1.08, -0.6, roof + 0.02), (1.05, -2.6, roof + 0.02)])
        with detail():
            flanks('*', 0.17, 2.10, 1.60, surf_name='red')
    with group('turret'):
        ifv_turret()
        with surf('blue'):
            box((0.60, 0.34, 0.014), (0.0, -0.46, 0.545))


def jeep(L_front, L_back, width, roof, hood_z, cab_front, cab_back, wheel_r, axles, doors):
    """A four-wheeled armoured car: hood, cab, what stands behind."""
    w = width / 2
    belt_z = 1.18
    # Frame and belly.
    with surf('steel'):
        box((0.9, L_front + L_back - 0.7, 0.18), (0, (L_front - L_back) / 2, 0.62))
    # Hood.
    loft([[(w - 0.16, L_front - 0.16, 0.74), (w - 0.20, L_front - 0.18, hood_z - 0.16), (-w + 0.20, L_front - 0.18, hood_z - 0.16), (-w + 0.16, L_front - 0.16, 0.74)],
          [(w - 0.14, cab_front + 0.25, 0.74), (w - 0.14, cab_front + 0.25, hood_z + 0.03), (-w + 0.14, cab_front + 0.25, hood_z + 0.03), (-w + 0.14, cab_front + 0.25, 0.74)]], smooth=False, bevel=0.03)

    # Cab: upright lower sides, upper ones leaning in, a sloped screen.
    def ring(y, tx, tz, low=0.62):
        return [(w - 0.03, y, low), (w, y, belt_z), (tx, y, tz), (-tx, y, tz), (-w, y, belt_z), (-w + 0.03, y, low)]
    loft([ring(cab_front + 0.30, w - 0.05, belt_z + 0.06), ring(cab_front - 0.22, w - 0.17, roof - 0.02), ring(cab_back + 0.10, w - 0.17, roof), ring(cab_back, w - 0.12, roof - 0.10)], smooth=False)
    # Windscreen.
    ang = math.degrees(math.atan2(0.52, roof - belt_z - 0.08))
    with at(0, cab_front + 0.05, (roof + belt_z) / 2 + 0.03, ang, 0, 0):
        for s in (-1, 1):
            box((w * 0.78, 0.05, (roof - belt_z) * 0.86), (s * w * 0.41, 0.015, 0.0), bevel=0.01)
            with detail(), surf('glass'):
                box((w * 0.66, 0.02, (roof - belt_z) * 0.66), (s * w * 0.41, 0.045, 0.0))
        with surf('steel'):
            tube([(0.15, 0.06, -0.26), (0.40, 0.07, 0.02)], 0.009, sides=3)
            tube([(-0.40, 0.06, -0.26), (-0.15, 0.07, 0.02)], 0.009, sides=3)

    def side(_):
        lean = math.degrees(math.atan2(0.17, roof - belt_z))
        for (y, l) in doors:
            with at(w + 0.004, y, 0.92):
                box((0.05, l - 0.04, 0.50), (0, 0, 0), bevel=0.01)
                with detail():
                    box((0.07, 0.05, 0.12), (0.01, -l * 0.34, 0.14), surf_name='steel')
                    for z in (-0.15, 0.12):
                        box((0.07, 0.03, 0.08), (0.01, l * 0.46, z), surf_name='steel')
            with at(w - 0.075, y, (belt_z + roof) / 2 - 0.01, 0, -lean, 0):
                box((0.05, l - 0.06, (roof - belt_z) * 0.82), (0, 0, 0), bevel=0.01)
                with detail(), surf('glass'):
                    box((0.02, l * 0.62, (roof - belt_z) * 0.50), (0.026, 0, 0.02))
                with detail(), surf('steel'):
                    cyl(0.05, 0.03, (0.03, 0, -(roof - belt_z) * 0.10), 'X', sides=10)
        for y in axles:
            # Arch over each wheel.
            rings = []
            for k in range(7):
                a = math.radians(8 + 164 * k / 6)
                c, sn = math.cos(a), math.sin(a)
                q, q2 = wheel_r + 0.10, wheel_r + 0.145
                rings.append([(w - 0.26, y + q * c, wheel_r + q * sn), (w + 0.10, y + q * c, wheel_r + q * sn), (w + 0.10, y + q2 * c, wheel_r + q2 * sn), (w - 0.26, y + q2 * c, wheel_r + q2 * sn)])
            with surf('paint2'):
                loft(rings, smooth=False)
            big_wheel(w - 0.08, y, wheel_r, 0.32, hub='steel')
        # Step, mirror.
        with surf('steel'):
            box((0.16, 1.5, 0.03), (w + 0.05, (axles[0] + axles[1]) / 2, 0.50))
            tube([(w - 0.04, cab_front + 0.22, belt_z + 0.12), (w + 0.18, cab_front + 0.34, belt_z + 0.26)], 0.012, sides=4)
            box((0.16, 0.04, 0.26), (w + 0.20, cab_front + 0.35, belt_z + 0.30), bevel=0.01, surf_name='paint2')
    both(side)


def face(L_front, w, hood_z, slots=True):
    """Grille, bumper, winch and lights."""
    y = L_front - 0.16
    with surf('paint2'):
        box((w * 1.96, 0.24, 0.26), (0, L_front - 0.06, 0.64), bevel=0.03)
        box((w * 1.02, 0.06, hood_z - 1.0), (0, y, 0.5 * (hood_z + 0.62)), bevel=0.01)
        with detail(), surf('soot'):
            n = 7
            for i in range(n):
                if slots:
                    box((0.055, 0.02, hood_z - 1.12), ((i - (n - 1) / 2) * w * 0.13, y + 0.035, 0.5 * (hood_z + 0.62)))
                else:
                    box((w * 0.9, 0.02, 0.035), (0, y + 0.035, 0.84 + i * (hood_z - 1.05) / n))
    with surf('steel'):
        cyl(0.07, 0.40, (0, L_front + 0.07, 0.66), 'X', sides=8)
        for s in (-1, 1):
            box((0.07, 0.14, 0.12), (s * w * 0.62, L_front + 0.10, 0.62), bevel=0.02)
            tube([(s * w * 0.55, L_front + 0.06, 0.72), (s * w * 0.55, L_front + 0.08, hood_z - 0.22), (0, L_front + 0.08, hood_z - 0.22)], 0.024, sides=5)
    for s in (-1, 1):
        lamp((s * w * 0.76, y + 0.02, hood_z - 0.32), r=0.085, depth=0.08, guard=False)
        with detail(), surf('yellow'):
            box((0.10, 0.02, 0.05), (s * w * 0.76, y + 0.03, hood_z - 0.47))


def gun_ring():
    """A ring on the roof with plates round the gunner, as field shops weld them."""
    with surf('steel'):
        torus(0.46, 0.035, (0, 0, 0.04), sides=18, ring=6)
        cyl(0.43, 0.03, (0, 0, 0.02), sides=16, surf_name='soot')
    # Front plates with thick glass, sides, and two behind.
    for s in (-1, 1):
        with at(s * 0.30, 0.50, 0.30, 0, 0, -s * 22):
            box((0.36, 0.035, 0.56), (0, 0, 0), bevel=0.008)
            with detail(), surf('glass'):
                box((0.22, 0.05, 0.18), (0, 0, 0.12))
        with at(s * 0.54, 0.08, 0.28):
            box((0.035, 0.66, 0.50), (0, 0, 0), bevel=0.008)
            with detail(), surf('glass'):
                box((0.05, 0.26, 0.18), (0, 0.02, 0.10))
            with detail():
                bolts((s * 0.02, -0.28, -0.18), (s * 0.02, 0.28, -0.18), 5, normal=(s, 0, 0))
        with at(s * 0.40, -0.42, 0.24, 0, 0, s * 42):
            box((0.42, 0.03, 0.42), (0, 0, 0), bevel=0.008)
    with surf('steel'):
        tube([(0, 0.40, 0.05), (0, 0.46, 0.34)], 0.032, sides=6)
    machine_gun((0.0, 0.50, 0.42), rot=(2, 0, 0))
    point('muzzle', 0, 2.05, 0.44)


def make_tigr_m():
    with group('hull'):
        roof = 2.00
        jeep(2.75, 2.75, 2.16, roof, 1.46, 1.15, -2.55, 0.50, (1.72, -1.60), ((0.52, 0.98), (-0.62, 0.98)))
        face(2.75, 1.08, 1.46, slots=False)
        # Rear: spare wheel, doors, lights.
        with at(0.42, -2.68, 1.28, 0, 0, -90):
            big_wheel(0, 0, 0.46, 0.26, z=0, hub='steel')
        with detail():
            box((0.02, 0.02, 1.10), (0, -2.56, 1.22), surf_name='soot')
            for s in (-1, 1):
                box((0.10, 0.02, 0.16), (s * 0.98, -2.56, 1.02), surf_name='lightred')
        with surf('steel'):
            box((1.9, 0.16, 0.14), (0, -2.66, 0.60), bevel=0.02)
        for s in (-1, 1):
            hatch(0.20, (s * 0.48, -1.15, roof - 0.005), h=0.04)
        with surf('paint2'):
            box((1.2, 0.60, 0.12), (0, 1.80, 1.47), rot=(-6, 0, 0), bevel=0.03)
        # Rails with kit on the roof's back.
        basket(1.7, 0.80, 0.18, (0, -2.02, roof + 0.02), n=2)
        bustle_stow([('pack', (0.60, 0.40, 0.30), (-0.45, -2.05, roof + 0.18), (0, 0, 8)), ('roll', (1.0, 0.11), (0.2, -2.30, roof + 0.14), (0, 0, 0)), ('box', (0.42, 0.32, 0.24), (0.50, -1.92, roof + 0.15), (0, 0, -10))], (0, 0, 0))
        jerrycan((-1.17, -2.28, 0.98), (0, 0, 0))
        whip((0.86, -2.45, roof - 0.12), h=1.9)
        whip((-0.86, 1.3, 1.46), h=1.5, lean=(-0.05, -0.2))
        with detail(), surf('white'):
            flanks('Z', 0.36, -0.62, 0.92)
            stamp('Z', 0.44, (0, 1.80, 4), (0, 0, -1), top=(0, -1, 0))
    with group('turret'):
        gun_ring()


def make_csk181():
    with group('hull'):
        roof = 2.02
        jeep(2.70, 2.75, 2.20, roof, 1.40, 1.05, -2.62, 0.50, (1.76, -1.62), ((0.46, 0.94), (-0.62, 0.94)))
        face(2.70, 1.10, 1.40, slots=True)
        with at(-0.40, -2.76, 1.26, 0, 0, -90):
            big_wheel(0, 0, 0.46, 0.26, z=0, hub='steel')
        with detail():
            box((0.02, 0.02, 1.10), (0, -2.63, 1.22), surf_name='soot')
            for s in (-1, 1):
                box((0.10, 0.02, 0.16), (s * 1.0, -2.63, 1.02), surf_name='lightred')
        with surf('steel'):
            box((1.95, 0.16, 0.14), (0, -2.72, 0.60), bevel=0.02)
            # A snorkel up the screen's right edge.
            tube([(0.98, 1.72, 1.34), (1.10, 1.46, 1.36), (1.03, 0.92, 2.00), (1.03, 0.96, 2.16)], 0.045, sides=6)
        basket(1.8, 1.10, 0.20, (0, -1.90, roof + 0.02), n=2)
        bustle_stow([('pack', (0.60, 0.42, 0.30), (0.45, -1.80, roof + 0.18), (0, 0, 8)), ('roll', (1.2, 0.12), (0, -2.28, roof + 0.15), (0, 0, 0)), ('box', (0.50, 0.36, 0.26), (-0.48, -1.75, roof + 0.16), (0, 0, -6))], (0, 0, 0))
        whip((0.90, -2.5, roof - 0.12), h=2.0)
        stripe(-1.05, 0.90, 1.08)
        flanks('*', 0.14, -0.62, 0.88, surf_name='red')
        with surf('blue'):
            box((0.60, 0.44, 0.014), (0, 1.90, 1.375), rot=(-8, 0, 0))
    with group('turret'):
        gun_ring()


# Mud reaches the hubs, not the glass.
MODELS = {
    'btr82a': dict(make=make_btr82a, camo='wash', mount=1.90, seed=31, ground=0.5),
    'zbl08': dict(make=make_zbl08, camo='digital_winter', mount=1.98, seed=33, ground=0.5),
    'tigr_m': dict(make=make_tigr_m, camo='green', mount=2.00, seed=35, ground=0.5, surfaces={'paint': {'col': '#5d6246'}, 'paint2': {'col': '#555a40'}}),
    'csk181': dict(make=make_csk181, camo='digital_winter', mount=2.02, seed=37, ground=0.5),
}
