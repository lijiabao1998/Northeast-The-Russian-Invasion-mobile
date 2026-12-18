"""What people put up in the street, and what flies over it: sandbags, a barred
gate, a fire barrel, concrete, a trench, a dugout under a tarpaulin, wire;
drones; crates of supplies; a track off its wheels.

The barricades lie along X and are as big as the cover they give in the sim
(survival.rs, BarricadeKind). What has `snow` in it is drawn without that group
in summer.
"""

from kit import *  # noqa: F401,F403
from kit import _noise
from tracked import track


def rough(p, seed=0):
    """Smooth random values about 0, from -1 to 1."""
    return float(_noise(np.array(p, float), seed)) * 2 - 1


# -------------------------------------------------------------- barricades


def bag(c, rz=0.0, l=0.56, w=0.30, h=0.17, tilt=0.0, tied=1):
    """A filled sandbag, flattened by the ones on top of it."""
    r = S.rng
    pillow((l * r.uniform(0.94, 1.05), w * r.uniform(0.94, 1.05), h * r.uniform(0.92, 1.08)), c, (tilt + r.uniform(-3, 3), r.uniform(-3, 3), rz + r.uniform(-7, 7)), puff=0.42)
    with detail():
        a = math.radians(rz)
        for s in (-1, 1):
            e = (c[0] + s * l * 0.49 * math.cos(a), c[1] + s * l * 0.49 * math.sin(a), c[2])
            box((0.012, w * 0.86, 0.030), e, rot=(0, 0, rz))
        if tied:
            box((l * 0.92, 0.008, 0.008), (c[0], c[1], c[2] + h * 0.47), rot=(0, 0, rz), surf_name='sew')


def wall_of_bags(x0, x1, y, rows, l=0.56, w=0.30, h=0.165, z=0.0, deep=2):
    """Bags laid like bricks, the bottom rows deeper."""
    for j in range(rows):
        n = max(1, round((x1 - x0) / (l * 0.94)))
        step = (x1 - x0) / n
        off = 0.5 if j % 2 else 0.0
        for i in range(n + (1 if off else 0)):
            x = x0 + (i + 0.5 - off) * step
            half = off and i in (0, n)
            k = 0.55 if half else 1.0
            if half:
                x += (0.25 if i == 0 else -0.25) * step
            for d in range(deep if j < rows - 1 else 1):
                bag((x, y + (d - (deep - 1) / 2 if j < rows - 1 else 0) * w * 0.92, z + h * (j + 0.5) * 0.94), l=l * k, w=w, h=h)


def sandbags():
    with group('body'), surf('sack'):
        wall_of_bags(-0.84, 0.84, 0.0, 4)
        bag((0.62, -0.46, 0.08), rz=24)
    settled([(-0.30, 0.0, 0.66, 0.95, 0.30, 0.06), (0.52, 0.02, 0.63, 0.50, 0.26, 0.05), (0.0, 0.30, 0.48, 1.3, 0.16, 0.05)], 3)


def gate():
    with group('body'):
        with surf('rust_paint'):
            # Two leaves of a yard gate chained together, on their posts.
            for s in (-1, 1):
                box((0.11, 0.11, 1.86), (s * 1.04, 0, 0.93))
                lathe([(1.86, 0.075), (1.90, 0.075), (1.99, 0.012)], 'Z', c=(s * 1.04, 0, 0), sides=6)
                for z in (0.16, 0.92, 1.52):
                    box((0.96, 0.045, 0.045), (s * 0.51, 0, z))
                box((0.045, 0.045, 1.40), (s * 0.045, 0, 0.85))
                for i in range(6):
                    x = s * (0.16 + 0.155 * i)
                    tube([(x, 0, 0.16), (x, 0, 1.66)], 0.014, sides=4)
                    with detail():
                        lathe([(1.64, 0.014), (1.69, 0.030), (1.78, 0.003)], 'Z', c=(x, 0, 0), sides=6)
                        torus(0.030, 0.008, (x, 0, 0.92), 'Y', sides=10, ring=4)
                # What holds it up from behind.
                tube([(s * 0.80, 0.03, 1.46), (s * 0.80, 0.78, 0.03)], 0.024, sides=4)
                box((0.20, 0.16, 0.04), (s * 0.80, 0.78, 0.02))
            with detail():
                for s in (-1, 1):
                    cyl(0.035, 0.12, (s * 0.985, -0.02, 0.45), 'Z', sides=8)
                    cyl(0.035, 0.12, (s * 0.985, -0.02, 1.35), 'Z', sides=8)
        with surf('steel'):
            tube([(-0.06, -0.05, 0.98), (0.0, -0.08, 0.93), (0.07, -0.05, 0.98), (0.02, 0.05, 1.02), (-0.06, -0.05, 0.98)], 0.014, sides=5)
            box((0.06, 0.03, 0.075), (0.01, -0.085, 0.885), bevel=0.008)
        with surf('plank'):
            box((1.05, 0.03, 0.19), (-0.30, -0.045, 0.62), rot=(0, 5, 0))
            box((0.86, 0.03, 0.17), (0.46, -0.045, 1.18), rot=(0, -7, 0))
    settled([(0.0, 0, 1.55, 1.7, 0.05, 0.025), (0.0, 0.42, 0.02, 1.9, 0.42, 0.09)], 8)


def barrel_fire():
    with group('body'):
        with surf('burnt_iron'):
            lathe([(0.0, 0.285), (0.02, 0.292), (0.28, 0.287), (0.295, 0.302), (0.315, 0.302), (0.33, 0.287), (0.57, 0.287), (0.585, 0.302), (0.605, 0.302), (0.62, 0.287), (0.86, 0.287), (0.88, 0.298), (0.88, 0.270), (0.74, 0.268), (0.72, 0.01)], 'Z', sides=18)
            with detail():
                # Air holes knocked through low down, a glow in them.
                for i in range(9):
                    a = TAU * i / 9
                    for z in (0.12, 0.21):
                        cyl(0.028, 0.02, (0.287 * math.cos(a + z), 0.287 * math.sin(a + z), z), rot=(90, 0, math.degrees(a + z) + 90), sides=8, surf_name='embers')
        with surf('char'):
            for i, (x, y, a, t) in enumerate([(-0.07, 0.04, 20, 58), (0.10, -0.03, 130, 64), (0.02, 0.10, 250, 52), (-0.02, -0.10, 310, 66)]):
                with at(x, y, 0.78, 0, t - 90, a):
                    box((0.58, 0.055, 0.055), (0.05, 0, 0), bevel=0.0)
        with surf('embers'):
            blob((0.50, 0.50, 0.16), (0, 0, 0.73), lumps=0.2, sub=2, seed=5)
        with surf('plank'):
            # Somebody's firewood, and what they sit on.
            for i in range(4):
                with at(0.52 + 0.02 * i, -0.10 + 0.085 * (i % 3), 0.045 + 0.075 * (i // 3), 0, 0, 78 + 5 * i):
                    box((0.50, 0.075, 0.075), bevel=0.0)


def concrete():
    with group('body'):
        with surf('concrete'):
            # A road barrier, its foot spread, its corners knocked off.
            side = [(-0.36, 0.0), (0.36, 0.0), (0.36, 0.12), (0.22, 0.30), (0.145, 0.84), (-0.145, 0.84), (-0.22, 0.30), (-0.36, 0.12)]
            rings = []
            for i in range(9):
                x = -1.15 + 2.30 * i / 8
                k = 0.965 if i in (0, 8) else 1.0
                rings.append([(x, y * k + 0.006 * rough((x, y, z), 3), z - (0.035 * max(0, rough((x * 3, y * 4, 0), 9)) if z > 0.8 else 0)) for y, z in side])
            loft(rings, smooth=False)
            with detail():
                for x in (-0.75, 0.75):
                    box((0.26, 0.02, 0.10), (x, -0.335, 0.045), surf_name='soot')
                    box((0.26, 0.02, 0.10), (x, 0.335, 0.045), surf_name='soot')
                # Shots have chipped it.
                for i in range(12):
                    r = S.rng
                    x, z = r.uniform(-1.0, 1.0), r.uniform(0.35, 0.78)
                    y = 0.145 + (0.84 - z) / 0.54 * 0.075
                    blob((r.uniform(0.05, 0.13), 0.03, r.uniform(0.04, 0.10)), (x, -y, z), lumps=0.4, sub=2, seed=i, surf_name='concrete_raw')
            with detail(), surf('hazard'):
                for i in range(5):
                    box((0.16, 0.004, 0.30), (-0.92 + i * 0.46, -0.188, 0.57), rot=(-8, 28, 0))
        with surf('rust_iron'):
            for s in (-1, 1):
                tube([(s * 1.14, -0.05, 0.62), (s * 1.24, -0.05, 0.60), (s * 1.24, 0.05, 0.60), (s * 1.14, 0.05, 0.62)], 0.012, sides=4)
    settled([(-0.2, 0, 0.83, 1.5, 0.26, 0.07), (0.1, 0.34, 0.06, 1.9, 0.30, 0.12)], 13)


def parapet(y, l, h, w, seed):
    """Earth thrown up along a trench, frozen in clods."""
    with surf('earth'):
        rings = []
        n = 12
        for i in range(n + 1):
            x = -l / 2 + l * i / n
            end = min(1.0, min(i, n - i) * 0.55 + 0.35)
            ring = []
            for k in range(7):
                a = math.pi * k / 6
                q = rough((x * 1.7, k * 0.9, seed), seed)
                ring.append((x + 0.05 * q, y + (w / 2) * math.cos(a) * (0.9 + 0.25 * q) * (0.75 + 0.25 * end), h * end * math.sin(a) ** 0.8 * (0.92 + 0.35 * q)))
            rings.append(ring)
        loft(rings, smooth=False)
        with detail():
            for i in range(40):
                r = S.rng
                x, a = r.uniform(-l / 2, l / 2), r.uniform(0.4, 2.7)
                blob((r.uniform(0.06, 0.2), r.uniform(0.06, 0.16), r.uniform(0.05, 0.12)), (x, y + w / 2 * math.cos(a) * 0.95, h * math.sin(a) ** 0.8 * 0.95), lumps=0.35, sub=1, seed=i)


def trench():
    with group('body'):
        with surf('pit'):
            box((4.3, 1.30, 0.03), (0, 0, 0.015))
        for s in (-1, 1):
            parapet(s * 1.02, 4.7, 0.46, 0.74, 4 + s)
            with surf('plank'):
                for j in range(2):
                    for i in range(3):
                        box((1.42, 0.035, 0.17), (-1.43 + 1.43 * i, s * 0.67 + 0.01 * ((i + j) % 2), 0.10 + 0.18 * j), rot=(0, S.rng.uniform(-1.5, 1.5), 0))
                for i in range(5):
                    box((0.07, 0.07, 0.46), (-2.0 + i, s * 0.625, 0.22))
        with surf('plank'):
            # Duckboards to stand on out of the wet.
            for i in range(13):
                box((0.12, 0.62, 0.03), (-1.95 + 0.325 * i, 0, 0.075), rot=(0, 0, S.rng.uniform(-3, 3)))
            for s in (-1, 1):
                box((4.1, 0.06, 0.05), (0, s * 0.22, 0.045))
        with surf('sack'):
            for x in (-1.45, 1.45):
                for i in range(2):
                    bag((x - 0.28 + 0.56 * i, -0.92, 0.50), l=0.54)
                bag((x, -0.92, 0.64), l=0.54)
        with surf('olive'):
            box((0.52, 0.30, 0.20), (0.55, 0.40, 0.19), bevel=0.012, rot=(0, 0, 4))
    settled([(-1.1, 1.06, 0.42, 1.7, 0.42, 0.09), (1.2, 1.04, 0.40, 1.5, 0.40, 0.08), (0.0, -1.10, 0.40, 1.3, 0.36, 0.08), (-2.0, -1.06, 0.30, 0.6, 0.36, 0.07), (2.05, -1.08, 0.30, 0.5, 0.36, 0.07)], 19)


def dugout():
    with group('body'):
        with surf('pit'):
            box((3.3, 1.40, 0.03), (0, 0, 0.015))
        for s in (-1, 1):
            parapet(s * 1.02, 3.7, 0.44, 0.62, 9 + s)
            with surf('plank'):
                for i in range(3):
                    box((1.16, 0.035, 0.18), (-1.14 + 1.14 * i, s * 0.73, 0.12))
        with surf('log'):
            for x in (-1.60, 0.0, 1.60):
                for y, h in ((-0.86, 1.62), (0.86, 1.84)):
                    tube([(x, y, 0), (x + 0.02, y, h)], 0.058, sides=7)
                tube([(x, -1.10, 1.63), (x, 1.10, 1.90)], 0.046, sides=6)
            for y, z in ((-0.86, 1.66), (0.86, 1.87)):
                tube([(-1.80, y, z), (1.80, y, z)], 0.046, sides=6)
        with surf('tarp'):
            # A tarpaulin over the poles, sagging between them, its edge hanging.
            nx, ny = 15, 8
            rows = []
            for j in range(ny):
                v = j / (ny - 1)
                y = -1.18 + 2.36 * v
                row = []
                for i in range(nx):
                    x = -1.90 + 3.80 * i / (nx - 1)
                    sag = 0.085 * abs(math.sin(math.pi * x / 1.60)) * math.sin(math.pi * min(1, max(0, (v - 0.08) / 0.84)))
                    z = 1.715 + 0.27 * v - sag + 0.012 * rough((x * 2, y * 2, 0), 3)
                    if j in (0, ny - 1):
                        z -= 0.20 + 0.05 * rough((x * 3, 0, 0), 5)
                        y2 = y + (0.06 if j else -0.06) * 0.4
                    else:
                        y2 = y
                    row.append((x, y2, z))
                rows.append(row)
            sheet(rows, 0.014)
            with detail():
                for x in (-1.6, -0.8, 0.0, 0.8, 1.6):
                    for s in (-1, 1):
                        torus(0.022, 0.006, (x, s * 1.20, 1.62 if s < 0 else 1.89), 'Y', sides=10, ring=4, surf_name='steel')
        with surf('strap'):
            for x in (-1.85, 1.85):
                for s in (-1, 1):
                    tube([(x, s * 1.18, 1.62 if s < 0 else 1.88), (x * 1.07, s * 1.62, 0.03)], 0.008, sides=3)
        with surf('sack'):
            for i in range(5):
                bag((-1.12 + 0.56 * i, -1.0, 0.50), l=0.54)
    settled([(-0.86, 0.22, 1.76, 1.75, 1.75, 0.045), (0.92, 0.10, 1.76, 1.60, 1.95, 0.04), (0.0, 1.06, 0.40, 2.6, 0.36, 0.08)], 29)


def sheet(rows, thick, **kw):
    """Cloth as a grid of points, with two sides."""
    import bmesh as bm_
    bm = bm_.new()
    up = [[bm.verts.new(p) for p in r] for r in rows]
    lo = [[bm.verts.new((p[0], p[1], p[2] - thick)) for p in r] for r in rows]
    m, n = len(rows), len(rows[0])
    for j in range(m - 1):
        for i in range(n - 1):
            bm.faces.new((up[j][i], up[j][i + 1], up[j + 1][i + 1], up[j + 1][i]))
            bm.faces.new((lo[j][i], lo[j + 1][i], lo[j + 1][i + 1], lo[j][i + 1]))
    rim = [(0, i) for i in range(n)] + [(j, n - 1) for j in range(1, m)] + [(m - 1, i) for i in range(n - 2, -1, -1)] + [(j, 0) for j in range(m - 2, 0, -1)]
    for (a, b), (c, d) in zip(rim, rim[1:] + rim[:1]):
        bm.faces.new((up[a][b], lo[a][b], lo[c][d], up[c][d]))
    from kit import _emit
    _emit(bm, True, **kw)


def wire():
    with group('body'):
        with surf('rust_iron'):
            # Three hedgehogs of angle iron, welded where they cross.
            for x, a in ((-1.45, 10), (0.0, -14), (1.45, 24)):
                with at(x, 0, 0.46, 0, 0, a):
                    for rx, ry, rz in ((48, 0, 0), (-32, 46, 30), (-32, -46, -30)):
                        with at(0, 0, 0, rx, ry, rz):
                            box((0.085, 0.012, 1.34), (0, 0.036, 0))
                            box((0.012, 0.085, 1.34), (-0.036, 0, 0))
                    with detail():
                        blob((0.16, 0.16, 0.16), lumps=0.3, sub=1)
        with surf('steel'):
            # Razor wire in coils, drawn out along it.
            pts = []
            turns = 9
            for k in range(turns * 9 + 1):
                a = TAU * k / 9
                x = -1.85 + 3.70 * k / (turns * 9)
                pts.append((x + 0.05 * math.sin(a * 2), 0.40 * math.cos(a), 0.44 + 0.40 * math.sin(a)))
            tube(pts, 0.0085, sides=3)
            for z, y in ((0.30, -0.10), (0.62, 0.06), (0.88, 0.0)):
                tube([(-1.75, y, z), (-0.7, y + 0.02, z - 0.03), (0.6, y - 0.02, z - 0.03), (1.75, y, z)], 0.006, sides=3)
    settled([(-1.45, 0, 0.02, 0.7, 0.6, 0.08), (0.3, 0.1, 0.0, 1.2, 0.5, 0.06), (1.45, 0, 0.02, 0.6, 0.6, 0.07)], 37)


# ------------------------------------------------------------------ drones


def rotors(places, r, axis='Z'):
    """Propellers seen turning: thin discs the game draws half clear, in a group
    of their own."""
    with group('rotor'), surf('carbon'):
        for c in places:
            cyl(r, 0.003, c, axis, sides=18)


def quad():
    """A bought camera drone with a grenade slung under it. Drawn larger than
    life (1.5 times), or nobody would see it from up here."""
    with group('body'), scaled(1.5, 1.5, 1.5):
        with surf('drone_grey'):
            pillow((0.150, 0.270, 0.085), (0, 0, 0), puff=0.35)
            box((0.10, 0.14, 0.03), (0, -0.04, 0.045), bevel=0.012)
            for sx in (-1, 1):
                for sy in (-1, 1):
                    tube([(sx * 0.055, sy * 0.09, 0.010), (sx * 0.185, sy * 0.170, 0.030)], [0.018, 0.013], sides=5)
                    cyl(0.026, 0.050, (sx * 0.190, sy * 0.172, 0.035), sides=8)
                    tube([(sx * 0.19, sy * 0.172, 0.02), (sx * 0.195, sy * 0.178, -0.06)], 0.009, sides=4)
        with surf('polymer'):
            for sx in (-1, 1):
                for sy in (-1, 1):
                    cyl(0.022, 0.030, (sx * 0.190, sy * 0.172, 0.072), sides=8)
            pillow((0.060, 0.050, 0.050), (0, 0.140, -0.018), puff=0.8)
        with surf('lens'):
            cyl(0.016, 0.012, (0, 0.168, -0.018), 'Y', sides=8)
        # The load: a hand grenade with a printed tail, and its drop.
        with surf('olive'):
            lathe([(-0.075, 0.004), (-0.065, 0.016), (-0.030, 0.026), (0.010, 0.026), (0.030, 0.014), (0.045, 0.012)], 'Y', c=(0, 0.0, -0.085), sides=8)
        with surf('polymer'):
            box((0.030, 0.06, 0.030), (0, 0, -0.052))
            for a in range(4):
                with at(0, 0.070, -0.085, 0, 90 * a + 45, 0):
                    box((0.003, 0.045, 0.034), (0, 0, 0.020))
        with surf('red'):
            blob((0.016, 0.016, 0.016), (-0.05, -0.125, 0.030), sub=1, lumps=0)
        with surf('green_lamp'):
            blob((0.016, 0.016, 0.016), (0.05, -0.125, 0.030), sub=1, lumps=0)
    with scaled(1.5, 1.5, 1.5):
        rotors([(sx * 0.190, sy * 0.172, 0.080) for sx in (-1, 1) for sy in (-1, 1)], 0.120)


def fpv():
    """A racing quad with a rocket's warhead strapped along it, and the reel of
    fibre some of them trail. Larger than life like the other."""
    with group('body'), scaled(1.5, 1.5, 1.5):
        with surf('carbon'):
            box((0.070, 0.240, 0.006), (0, 0, 0))
            box((0.050, 0.180, 0.005), (0, 0, 0.034))
            for s in (-1, 1):
                box((0.022, 0.440, 0.007), (0, 0, 0.004), rot=(0, 0, s * 42))
                for y in (-0.07, 0.07):
                    cyl(0.004, 0.034, (s * 0.020, y, 0.018), sides=5)
        k = 0.200
        ends = [(sx * k * math.sin(math.radians(42)), sy * k * math.cos(math.radians(42))) for sx in (-1, 1) for sy in (-1, 1)]
        with surf('steel'):
            for x, y in ends:
                cyl(0.018, 0.030, (x, y, 0.022), sides=8)
        with surf('polymer'):
            box((0.044, 0.095, 0.034), (0, -0.02, 0.056), bevel=0.004)
            with detail():
                box((0.047, 0.020, 0.036), (0, -0.02, 0.057), surf_name='strap')
            tube([(0, -0.10, 0.03), (0.0, -0.16, 0.085)], 0.004, sides=4)
            blob((0.024, 0.024, 0.016), (0, -0.165, 0.090), sub=1, lumps=0)
        with surf('lens'):
            box((0.026, 0.020, 0.026), (0, 0.112, 0.022))
        with surf('olive'):
            lathe([(-0.14, 0.012), (-0.12, 0.030), (-0.02, 0.036), (0.06, 0.036), (0.16, 0.008), (0.19, 0.005)], 'Y', c=(0, 0.02, -0.046), sides=10)
        with surf('drone_grey'):
            cyl(0.052, 0.13, (0, -0.13, -0.060), 'Y', sides=10)
        with surf('strap'):
            for y in (-0.05, 0.05):
                box((0.084, 0.018, 0.098), (0, y, -0.030), bevel=0.0)
    with scaled(1.5, 1.5, 1.5):
        rotors([(x, y, 0.040) for x, y in ends], 0.092)


def lancet():
    """A loitering munition with two crosses of wings, 1.6 m long."""
    with group('body'):
        with surf('lancet'):
            lathe([(-0.80, 0.012), (-0.78, 0.045), (-0.60, 0.056), (0.40, 0.062), (0.62, 0.062), (0.74, 0.044)], 'Y', sides=12)
            for y, half, chord in ((0.22, 0.50, 0.15), (-0.50, 0.42, 0.13)):
                for a in (45, 135, 225, 315):
                    with at(0, y, 0, 0, a, 0):
                        loft([[(-0.006, -chord / 2, 0.05), (0.006, -chord / 2, 0.05), (0.004, chord / 2, 0.05), (-0.004, chord / 2, 0.05)],
                              [(-0.003, -chord / 2 + 0.01, half), (0.003, -chord / 2 + 0.01, half), (0.002, chord / 2 - 0.05, half), (-0.002, chord / 2 - 0.05, half)]], smooth=False)
            with detail():
                for y in (-0.36, 0.05, 0.38):
                    torus(0.061, 0.004, (0, y, 0), 'Y', sides=16, ring=4, surf_name='soot')
                stamp('3', 0.06, (0.6, -0.15, 0.0), (-1, 0, 0), surf_name='soot')
        with surf('lens'):
            blob((0.085, 0.085, 0.085), (0, 0.755, 0), sub=2, lumps=0)
        with surf('polymer'):
            cyl(0.018, 0.05, (0, -0.82, 0), 'Y', sides=8)
    rotors([(0, -0.81, 0)], 0.16, 'Y')


# ---------------------------------------------------------------- supplies


def crate():
    """A cache: ammunition boxes and a pack under a net, roped."""
    with group('body'):
        with surf('olive'):
            box((0.86, 0.50, 0.30), (0, 0.02, 0.16), bevel=0.012)
            with at(0.03, 0.03, 0.43, 0, 0, 6):
                box((0.74, 0.42, 0.24), bevel=0.012)
                with detail():
                    stamp('7.62', 0.10, (0.0, -4, 0.43), (0, 1, 0), surf_name='white')
        with surf('paint2'):
            for s in (-1, 1):
                box((0.05, 0.53, 0.32), (s * 0.30, 0.02, 0.16))
                with detail():
                    box((0.06, 0.03, 0.08), (s * 0.18, -0.245, 0.27), surf_name='steel')
        with surf('strap'):
            for s in (-1, 1):
                tube([(s * 0.43, -0.10, 0.20), (s * 0.49, -0.04, 0.16), (s * 0.49, 0.08, 0.16), (s * 0.43, 0.14, 0.20)], 0.012, sides=4)
        with surf('canvas'):
            pillow((0.40, 0.32, 0.30), (-0.18, 0.04, 0.69), (4, 6, 18), puff=0.7)
            pillow((0.26, 0.22, 0.20), (0.22, 0.02, 0.65), (0, 0, -10), puff=0.6)
        with surf('strap'):
            for x in (-0.22, 0.24):
                tube([(x, -0.27, 0.03), (x, -0.24, 0.54), (x + 0.02, 0.0, 0.83 if x < 0 else 0.77), (x, 0.27, 0.54), (x, 0.28, 0.03)], 0.010, sides=4)


def pack():
    """What somebody dropped: a rucksack on its side, a mess tin by it."""
    with group('body'):
        with surf('canvas'):
            pillow((0.42, 0.30, 0.20), (0, 0, 0.10), (0, 0, 12), puff=0.6)
            pillow((0.20, 0.10, 0.14), (0.10, -0.17, 0.08), (0, 0, 14), puff=0.6)
            with detail():
                box((0.44, 0.02, 0.21), (0.0, 0.03, 0.10), rot=(0, 0, 12), surf_name='strap')
                box((0.02, 0.31, 0.21), (-0.09, 0, 0.10), rot=(0, 0, 12), surf_name='strap')
        with surf('strap'):
            tube([(-0.14, 0.12, 0.17), (-0.02, 0.24, 0.10), (0.12, 0.22, 0.03), (0.17, 0.15, 0.10)], 0.012, sides=4)
        with surf('steel'):
            cyl(0.06, 0.075, (-0.27, -0.10, 0.038), sides=10)


def grenade():
    """An RGD-5, drawn at twice its size."""
    with group('body'), scaled(2.0, 2.0, 2.0):
        with surf('olive'):
            lathe([(-0.034, 0.006), (-0.030, 0.018), (-0.012, 0.028), (0.012, 0.028), (0.030, 0.018), (0.036, 0.010)], 'Z', sides=10)
        with surf('steel'):
            cyl(0.0085, 0.028, (0, 0, 0.048), sides=6)
            tube([(0.0, 0.010, 0.062), (0.0, 0.026, 0.050), (0.0, 0.031, 0.010)], 0.0035, sides=4)


def stall():
    """A seller's folding table at the morning market: boxes, a scale, a thermos."""
    with group('body'):
        with surf('plank'):
            box((1.60, 0.72, 0.035), (0, 0, 0.74))
        with surf('steel'):
            for x in (-0.66, 0.66):
                tube([(x, -0.32, 0.0), (x, 0.30, 0.73)], 0.014, sides=4)
                tube([(x, 0.32, 0.0), (x, -0.30, 0.73)], 0.014, sides=4)
            tube([(-0.66, 0, 0.37), (0.66, 0, 0.37)], 0.011, sides=4)
        with surf('tarp_blue'):
            rows = []
            for j, (y, z) in enumerate([(-0.375, 0.52), (-0.372, 0.77), (0.0, 0.775), (0.372, 0.77), (0.376, 0.60)]):
                rows.append([(-0.82 + 0.1367 * i, y + 0.012 * rough((i * 0.8, j, 0), 4) * (j in (0, 4)), z + 0.03 * rough((i * 0.6, j, 2), 4) * (j in (0, 4))) for i in range(13)])
            sheet(rows, 0.006)
        with surf('carton'):
            box((0.40, 0.30, 0.24), (-0.50, 0.12, 0.90), rot=(0, 0, 6), bevel=0.004)
            box((0.34, 0.26, 0.20), (-0.48, 0.12, 1.12), rot=(0, 0, -9), bevel=0.004)
            box((0.46, 0.34, 0.30), (0.52, -0.44, 0.15), rot=(0, 0, 14), bevel=0.004)
        for i in range(7):
            with surf(('cabbage', 'cabbage', 'potato', 'potato', 'potato', 'mandarin', 'mandarin')[i]):
                pillow((0.17, 0.15, 0.13) if i < 2 else (0.10, 0.085, 0.075), (-0.10 + 0.135 * i, -0.18 + 0.10 * (i % 2), 0.85 if i < 2 else 0.82), (10 * i, 0, 40 * i), puff=0.9)
        with surf('sack'):
            pillow((0.38, 0.32, 0.42), (0.98, 0.10, 0.21), puff=0.6)
        with surf('red'):
            cyl(0.055, 0.28, (0.62, 0.16, 0.92), sides=10)
        with surf('steel'):
            box((0.24, 0.20, 0.06), (0.34, 0.14, 0.81), bevel=0.01)
            cyl(0.11, 0.012, (0.34, 0.14, 0.87), sides=12)
    settled([(0.60, -0.10, 0.775, 0.40, 0.30, 0.02)], 51)


def loose_track():
    """A length of track off its wheels: one run of links, snaking over the
    street, its far end curled up where it left the sprocket."""
    top = [(-1.95, 0.34), (-1.99, 0.20), (-1.90, 0.10)] + [(-1.75 + 0.25 * k, 0.085) for k in range(15)] + [(1.92, 0.08)]
    low = [(1.93, 0.035)] + [(1.75 - 0.25 * k, 0.03) for k in range(15)] + [(-1.93, 0.04), (-2.05, 0.18), (-2.00, 0.36)]
    with group('body'):
        track(0.0, 0.56, top + low)
        g = S.group
        g.verts[:] = [(x + 0.22 * math.sin(y * 1.5 + 0.4) + 0.05 * y, y, z) for x, y, z in g.verts]


def road_wheel_off():
    """A tank's road wheel, lying where it rolled."""
    from tracked import road_wheel
    with group('body'):
        with at(0, 0, 0.18, 0, -90, 0):
            road_wheel(0, 0, 0.375, w=0.36, z=0.0)


def tyre_off():
    """An armoured car's wheel, torn from its hub."""
    from wheeled import big_wheel
    with group('body'):
        with at(0, 0, 0.18, 0, -90, 0):
            big_wheel(0, 0, 0.55, 0.36, z=0.0)


def spec(make, **kw):
    return dict(dict(make=make, prop=True, ground=0.5, snow=0.9, pixels=512, samples=32), **kw)


MODELS = {
    'sandbags': spec(sandbags, seed=201),
    'gate': spec(gate, seed=202),
    'barrel': spec(barrel_fire, seed=203),
    'concrete': spec(concrete, seed=204),
    'trench': spec(trench, seed=205, pixels=1024),
    'dugout': spec(dugout, seed=206, pixels=1024),
    'wire': spec(wire, seed=207),
    'quad': spec(quad, seed=208, snow=0, pixels=256),
    'fpv': spec(fpv, seed=209, snow=0, pixels=256),
    'lancet': spec(lancet, seed=210, snow=0, pixels=256),
    'crate': spec(crate, seed=211),
    'pack': spec(pack, seed=212, pixels=256),
    'grenade': spec(grenade, seed=213, snow=0, pixels=128),
    'stall': spec(stall, seed=214, pixels=768),
    'loose_track': spec(loose_track, seed=215),
    'road_wheel': spec(road_wheel_off, seed=216, pixels=256),
    'tyre': spec(tyre_off, seed=217, pixels=256),
}
