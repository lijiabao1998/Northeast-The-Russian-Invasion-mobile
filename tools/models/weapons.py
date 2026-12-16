"""What people carry in their hands.

A weapon points along +Y with +Z up, and its origin is the middle of the fist
round its pistol grip. The other fist closes on (0, 0.225, 0.064), so there is
something to hold there on all of them. The game puts the origin in the right
hand (crates/sim/src/figure/body.rs, FORE_END).

Overall lengths are published ones, in SIZES; what lies between is drawn to
fit them.
"""

import math

from kit import *  # noqa: F401,F403

# Length over all, barrel, metres: (value, value, where it was read).
SIZES = {
    'ak74m': (0.943, 0.415, 'army-technology.com, AK-74M'),
    'qbz191': (0.95, 0.368, 'Wikipedia, QBZ-191, the stock out'),
    'qbu191': (1.13, 0.550, 'Wikipedia for the barrel; no length is published: the QBZ-191 and the longer barrel'),
    'pkm': (1.160, 0.645, 'modernfirearms.net, PK / PKM'),
    'saiga12': (0.910, 0.430, 'Wikipedia, Saiga-12: the 12K, the stock out'),
    'type81': (0.955, 0.445, 'Small Arms Survey, Type 81'),
    'jammer': (1.02, None, 'drawn after the rifle-shaped jammers seen at the front; no one maker'),
}


def outline(pts, w, bevel=0.0, **kw):
    """A side view [(y, z)], w thick."""
    prism(pts, -w / 2, w / 2, bevel=bevel, **kw)


def pistol_grip(w=0.030, z=0.045, rake=14, l=0.098, surf_name='polymer'):
    with at(0, 0.004, z, rake, 0, 0):
        box((w, 0.040, l), (0, -0.004, -l / 2), bevel=0.008, taper=(1.0, 0.92), surf_name=surf_name)
        with detail():
            for i in range(6):
                box((w + 0.002, 0.026, 0.003), (0, -0.006, -0.026 - i * 0.010), surf_name='strap')


def trigger(z=0.045, y=0.054):
    with surf('gunmetal'):
        tube([(0, y - 0.034, z), (0, y - 0.030, z - 0.026), (0, y + 0.012, z - 0.028), (0, y + 0.024, z)], 0.0032, sides=4)
        with detail():
            tube([(0, y - 0.004, z), (0, y - 0.001, z - 0.012), (0, y + 0.006, z - 0.019)], 0.003, sides=5)


def curved_magazine(y, z, l, w=0.025, d=0.062, bend=26, lean=6, ribs=5, surf_name='polymer'):
    """Hanging from (y, z): a box bent forward as it goes down."""
    n = 4
    rings = []
    cy, cz, a = y, z, math.radians(lean)
    for i in range(n + 1):
        s, c = math.sin(a), math.cos(a)
        # Down is (s, -c) in (y, z); across its depth is (c, s).
        rings.append([(x * w / 2, cy + q * d / 2 * c, cz + q * d / 2 * s) for x, q in ((1, 1), (-1, 1), (-1, -1), (1, -1))])
        a += math.radians(bend / n)
        cy += math.sin(a) * l / n
        cz -= math.cos(a) * l / n
    loft(rings, smooth=False, surf_name=surf_name)
    with detail():
        for i in range(ribs):
            t = (i + 0.5) / ribs * n
            k = min(int(t), n - 1)
            f = t - k
            r = [tuple(Vector(p).lerp(Vector(q), f)) for p, q in zip(rings[k], rings[k + 1])]
            mid = sum((Vector(p) for p in r), Vector()) / 4
            tube([tuple(mid + (Vector(p) - mid) * 1.03) for p in r + r[:1]], 0.0022, sides=4, surf_name=surf_name)


def rail(y0, y1, z, w=0.021, x=0.0, rz=0.0, ry=0.0):
    """A toothed rail."""
    with at(x, 0, z, 0, ry, rz), surf('gunmetal'):
        box((w, y1 - y0, 0.007), (0, (y0 + y1) / 2, 0))
        with detail():
            n = int((y1 - y0) / 0.010)
            for i in range(n):
                box((w * 1.04, 0.0052, 0.004), (0, y0 + (i + 0.5) * (y1 - y0) / n, 0.005))


def barrel_run(rows, sides=8, surf_name='gunmetal'):
    """rows: (y, radius), at height z."""
    def at_height(z):
        with surf(surf_name):
            lathe(rows, 'Y', (0, 0, z), sides=sides, smooth=True)
            with detail():
                cyl(rows[-1][1] * 0.55, 0.004, (0, rows[-1][0] + 0.001, z), 'Y', sides=12, surf_name='eye')
    return at_height


def post_sight(y, z0, h, guard=True):
    with surf('gunmetal'):
        box((0.014, 0.026, h), (0, y, z0 + h / 2), bevel=0.002, taper=(0.7, 0.7))
        if guard:
            for s in (1, -1):
                tube([(s * 0.005, y, z0 + h * 0.7), (s * 0.013, y, z0 + h + 0.008), (s * 0.008, y, z0 + h + 0.022)], 0.0028, sides=4)


def ak_receiver(stock='polymer', cover_ribs=True):
    """Receiver, dust cover, grip and trigger of the Kalashnikovs."""
    with surf('gunmetal'):
        outline([(-0.060, 0.050), (0.200, 0.050), (0.200, 0.094), (-0.060, 0.094)], 0.032, bevel=0.002)
        # The dust cover.
        loft([[(0.0155 * x, y, 0.092 + h * k) for x, h in ((1, 0.0), (0.82, 0.62), (0.36, 1.0), (-0.36, 1.0), (-0.82, 0.62), (-1, 0.0))] for y, k in ((-0.052, 0.020), (-0.040, 0.030), (0.150, 0.030), (0.158, 0.024))], smooth=False)
        box((0.022, 0.034, 0.022), (0, 0.176, 0.108), bevel=0.003)
        with detail():
            if cover_ribs:
                for i in range(6):
                    tube([(0.0165 * x, -0.020 + i * 0.026, 0.092 + 0.0305 * h) for x, h in ((1, 0.15), (0.82, 0.66), (0.36, 1.0), (-0.36, 1.0), (-0.82, 0.66), (-1, 0.15))], 0.0014, sides=4)
            # The selector, the bolt and its handle, rivets.
            box((0.003, 0.104, 0.012), (0.017, 0.030, 0.080), rot=(-4, 0, 0))
            box((0.004, 0.066, 0.018), (0.0165, 0.108, 0.089), surf_name='steel')
            tube([(0.016, 0.140, 0.092), (0.034, 0.142, 0.094), (0.040, 0.146, 0.094)], 0.0036, sides=6, surf_name='steel')
            for y in (-0.046, 0.012, 0.188):
                for s in (1, -1):
                    cyl(0.0036, 0.002, (s * 0.0165, y, 0.060), 'X', sides=8, surf_name='steel')
    pistol_grip()
    trigger()


def ak_front(gas_to, barrel_to, sight, z=0.094, hand=(0.205, 0.405), surf_name='polymer', brake=None, vents=True):
    """Handguard, gas tube, barrel, front sight."""
    y0, y1 = hand
    with surf(surf_name):
        loft([[(w * x, y, 0.076 + h * q) for x, q in ((1, -0.3), (1, 0.45), (0.5, 1.0), (-0.5, 1.0), (-1, 0.45), (-1, -0.3), (-0.6, -1.0), (0.6, -1.0))] for y, w, h in ((y0, 0.019, 0.026), (y0 + 0.012, 0.023, 0.030), (y1 - 0.03, 0.022, 0.028), (y1, 0.018, 0.023))], smooth=False)
        loft([[(0.0155 * x, y, 0.112 + 0.013 * q) for x, q in ((1, -0.6), (0.8, 0.5), (0, 1.0), (-0.8, 0.5), (-1, -0.6), (0, -1.0))] for y in (y0 + 0.004, y1 - 0.028)], smooth=False)
        with detail():
            for s in (1, -1):
                box((0.002, y1 - y0 - 0.05, 0.007), (s * 0.0235, (y0 + y1) / 2 - 0.004, 0.078), surf_name='eye' if vents else surf_name)
                for i in range(4):
                    box((0.002, 0.016, 0.005), (s * 0.0135, y0 + 0.04 + i * 0.034, 0.1185), rot=(0, s * 38, 0), surf_name='eye')
    barrel_run([(y1 - 0.02, 0.0085), (barrel_to, 0.0082)])(z - 0.008)
    with surf('gunmetal'):
        tube([(0, y1 - 0.03, 0.112), (0, gas_to, 0.110)], 0.0085, sides=7)
        box((0.022, 0.034, 0.044), (0, gas_to + 0.004, z + 0.006), bevel=0.003)
        post_sight(sight, z - 0.004, 0.034)
        box((0.020, 0.032, 0.026), (0, sight, z - 0.006), bevel=0.003)
        tube([(0, sight - 0.05, z - 0.026), (0, y1 - 0.02, z - 0.030)], 0.0028, sides=4)
    if brake:
        barrel_run([(brake[0], 0.0115), (brake[0] + 0.006, 0.0135), (brake[1] - 0.004, 0.0135), (brake[1], 0.012)])(z - 0.008)
        with detail():
            for s in (1, -1):
                box((0.004, 0.026, 0.011), (s * 0.0125, brake[1] - 0.028, z - 0.008), surf_name='eye')


def ak_stock(surf_name='polymer', end=-0.272):
    pts = [(-0.058, 0.052), (-0.058, 0.092), (-0.095, 0.092), (end + 0.004, 0.083), (end, 0.078), (end, -0.028), (end + 0.010, -0.036), (-0.200, -0.010), (-0.110, 0.046)]
    outline(pts, 0.032, bevel=0.005, surf_name=surf_name)
    with detail():
        outline([(end - 0.004, 0.076), (end - 0.004, -0.030), (end + 0.006, -0.034), (end + 0.006, 0.080)], 0.033, surf_name='rubber')
        for s in (1, -1):
            box((0.002, 0.110, 0.020), (s * 0.0165, -0.170, 0.044), rot=(4, 0, 0), surf_name='strap')


def sling(y0, z0, y1, z1, sag=0.10, x=0.030):
    """A loose sling, hanging clear of the magazine on the gun's right."""
    n = 6
    pts = []
    for i in range(n + 1):
        t = i / n
        pts.append((x, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t - sag * math.sin(math.pi * t)))
    with surf('strap'):
        rows = [[(p[0] - 0.002, p[1], p[2] - 0.011), (p[0] + 0.002, p[1], p[2] - 0.011), (p[0] + 0.002, p[1], p[2] + 0.011), (p[0] - 0.002, p[1], p[2] + 0.011)] for p in pts]
        loft(rows, smooth=False)


def ak74m():
    with group('gun'):
        ak_receiver()
        ak_stock()
        curved_magazine(0.118, 0.056, 0.215, d=0.060, bend=24, surf_name='polymer')
        ak_front(0.470, 0.590, 0.560, brake=(0.598, 0.671))
        sling(-0.21, -0.004, 0.44, 0.064)
        point('muzzle', 0, 0.671, 0.086)


def type81():
    with group('gun'):
        ak_receiver(cover_ribs=False)
        ak_stock('wood', end=-0.268)
        curved_magazine(0.118, 0.056, 0.225, d=0.064, bend=32, surf_name='gunmetal')
        ak_front(0.430, 0.660, 0.500, hand=(0.205, 0.392), surf_name='wood')
        barrel_run([(0.655, 0.0105), (0.687, 0.0105)])(0.086)
        sling(-0.21, -0.004, 0.42, 0.064)
        point('muzzle', 0, 0.687, 0.086)


def saiga12():
    with group('gun'):
        ak_receiver()
        ak_stock()
        box((0.030, 0.078, 0.190), (0, 0.126, -0.028), rot=(6, 0, 0), bevel=0.004, surf_name='polymer')
        with detail():
            for i in range(5):
                box((0.032, 0.060, 0.004), (0, 0.126 - i * 0.003, 0.030 - i * 0.030), rot=(6, 0, 0), surf_name='strap')
        ak_front(0.440, 0.636, 0.560, hand=(0.205, 0.400))
        barrel_run([(0.400, 0.0125), (0.630, 0.0125), (0.638, 0.0120)])(0.086)
        point('muzzle', 0, 0.638, 0.086)


def scope(y, z, l=0.115, r=0.016, big=0.021, surf_name='polymer'):
    """A short prism sight on its mount."""
    with surf(surf_name):
        box((0.026, l * 0.55, 0.020), (0, y, z - 0.016), bevel=0.003)
        lathe([(-l / 2, r * 1.15), (-l * 0.30, r * 1.15), (-l * 0.22, r * 0.9), (l * 0.12, r), (l * 0.26, big), (l / 2, big)], 'Y', (0, y, z), sides=10)
        with detail():
            for d, q in ((l / 2 + 0.001, big * 0.82), (-l / 2 - 0.001, r * 0.95)):
                cyl(q, 0.003, (0, y + d, z), 'Y', sides=14, surf_name='lens')
            cyl(0.008, 0.012, (0, y, z + r + 0.003), 'Z', sides=10)
            cyl(0.008, 0.012, (r + 0.003, y, z), 'X', sides=10)


def type191(barrel, long):
    """QBZ-191 and its long-barrelled QBU-191."""
    tan = 'tan'
    with group('gun'):
        with surf(tan):
            # Lower, upper, magazine well.
            outline([(-0.070, 0.052), (0.075, 0.046), (0.078, 0.030), (0.152, 0.030), (0.160, 0.060), (0.160, 0.078), (-0.070, 0.078)], 0.030, bevel=0.003)
            outline([(-0.070, 0.074), (0.165, 0.074), (0.165, 0.112), (0.155, 0.118), (-0.060, 0.118), (-0.070, 0.108)], 0.031, bevel=0.004)
        pistol_grip(surf_name=tan)
        trigger()
        with detail(), surf('gunmetal'):
            box((0.003, 0.060, 0.016), (0.0165, 0.085, 0.094))
            box((0.004, 0.020, 0.010), (0.017, -0.012, 0.062))
            tube([(-0.015, 0.150, 0.104), (-0.032, 0.152, 0.104)], 0.0038, sides=6)
            for y in (-0.050, 0.010, 0.140):
                cyl(0.003, 0.002, (0.0155, y, 0.056), 'X', sides=8)
        curved_magazine(0.114, 0.040, 0.180 if not long else 0.150, d=0.062, bend=20, lean=4, surf_name=tan)
        # The stock on its tube.
        with surf('gunmetal'):
            tube([(0, -0.068, 0.092), (0, -0.250, 0.092)], 0.0125, sides=7)
        end = -0.300
        outline([(-0.150, 0.112), (end + 0.006, 0.112), (end, 0.106), (end, -0.024), (end + 0.014, -0.030), (-0.205, 0.040), (-0.150, 0.068)], 0.034, bevel=0.005, surf_name=tan)
        with detail():
            box((0.036, 0.010, 0.128), (0, end + 0.002, 0.040), surf_name='rubber')
            box((0.036, 0.060, 0.010), (0, -0.215, 0.070), surf_name='strap')
        # The free-floating handguard with its slots.
        y1 = 0.400 if not long else 0.455
        with surf(tan):
            loft([[(0.0205 * x, y, 0.090 + 0.027 * q) for x, q in ((1, -0.55), (1, 0.55), (0.62, 1.0), (-0.62, 1.0), (-1, 0.55), (-1, -0.55), (-0.62, -1.0), (0.62, -1.0))] for y in (0.164, y1)], smooth=False)
            with detail():
                for i in range(6):
                    y = 0.190 + i * (y1 - 0.200) / 6
                    for s in (1, -1):
                        box((0.002, 0.026, 0.007), (s * 0.0205, y + 0.012, 0.090), surf_name='eye')
                    box((0.007, 0.026, 0.002), (0, y + 0.012, 0.0628), surf_name='eye')
        rail(-0.055, y1, 0.121)
        z = 0.094
        barrel_run([(y1 - 0.01, 0.0085), (barrel - 0.050, 0.0080)])(z)
        barrel_run([(barrel - 0.056, 0.0100), (barrel - 0.050, 0.0118), (barrel - 0.004, 0.0118), (barrel, 0.0105)])(z)
        with detail():
            for a in range(3):
                box((0.0245, 0.030, 0.003), (0, barrel - 0.026, z), rot=(0, 60 * a, 0), surf_name='eye')
        with surf('gunmetal'):
            box((0.018, 0.026, 0.030), (0, y1 + 0.020, z + 0.002), bevel=0.003)
        if long:
            scope(0.052, 0.170, l=0.250, r=0.0165, big=0.024)
            # The bipod, folded along the handguard.
            for s in (1, -1):
                tube([(s * 0.016, y1 - 0.010, 0.058), (s * 0.018, 0.200, 0.050)], 0.0048, sides=5, surf_name='gunmetal')
        else:
            scope(0.060, 0.158)
            with surf('gunmetal'):
                box((0.012, 0.016, 0.036), (0, y1 - 0.018, 0.142), bevel=0.002)
        sling(-0.270, 0.000, y1 - 0.03, 0.060, sag=0.09)
        point('muzzle', 0, barrel, z)


def qbz191():
    type191(0.650, False)


def qbu191():
    type191(0.830, True)


def pkm():
    with group('gun'):
        with surf('gunmetal'):
            outline([(-0.080, 0.046), (0.240, 0.046), (0.240, 0.108), (-0.080, 0.108)], 0.040, bevel=0.003)
            outline([(-0.030, 0.106), (0.205, 0.106), (0.190, 0.126), (-0.020, 0.130)], 0.044, bevel=0.004)
            box((0.060, 0.060, 0.034), (0.020, 0.150, 0.096), bevel=0.004)
            with detail():
                for y in (-0.06, 0.0, 0.08, 0.20):
                    cyl(0.004, 0.003, (0.021, y, 0.066), 'X', sides=8, surf_name='steel')
                box((0.046, 0.150, 0.004), (0, 0.090, 0.130), surf_name='steel')
                tube([(0.020, 0.030, 0.080), (0.046, 0.032, 0.080)], 0.005, sides=6, surf_name='steel')
        pistol_grip(surf_name='polymer')
        trigger()
        # The stock with its window.
        e = -0.335
        with surf('polymer'):
            outline([(-0.078, 0.070), (-0.078, 0.103), (e + 0.020, 0.103), (e + 0.020, 0.082), (-0.16, 0.080)], 0.032, bevel=0.004)
            outline([(-0.078, 0.050), (-0.078, 0.072), (-0.150, 0.060), (-0.270, 0.000), (-0.300, -0.030)], 0.030, bevel=0.004)
            outline([(e, 0.104), (e + 0.050, 0.104), (e + 0.052, -0.020), (e + 0.016, -0.040), (e, -0.036)], 0.038, bevel=0.004)
        # Barrel, flutes, gas tube below.
        barrel_run([(0.236, 0.0140), (0.40, 0.0130), (0.56, 0.0105), (0.758, 0.0095)], 8)(0.092)
        barrel_run([(0.753, 0.0125), (0.760, 0.0150), (0.816, 0.0150), (0.825, 0.0125)], 8)(0.092)
        with detail():
            for a in range(4):
                box((0.029, 0.130, 0.004), (0, 0.330, 0.092), rot=(0, 45 * a, 0), surf_name='eye')
        with surf('gunmetal'):
            tube([(0, 0.238, 0.058), (0, 0.560, 0.060)], 0.0105, sides=7)
            box((0.024, 0.030, 0.056), (0, 0.560, 0.076), bevel=0.003)
            post_sight(0.712, 0.098, 0.034, guard=False)
            # The carrying handle and the folded bipod.
            tube([(0.0, 0.262, 0.104), (-0.030, 0.268, 0.134), (-0.034, 0.330, 0.142)], 0.0075, sides=6)
            for s in (1, -1):
                tube([(s * 0.012, 0.600, 0.060), (s * 0.026, 0.260, 0.036)], 0.0062, sides=5)
        # A hundred rounds in a box underneath.
        with surf('shell'):
            box((0.074, 0.165, 0.108), (0.024, 0.115, -0.014), bevel=0.006)
            with detail():
                box((0.078, 0.172, 0.014), (0.024, 0.115, 0.036), bevel=0.003)
        with detail(), surf('brass'):
            for i in range(6):
                cyl(0.0055, 0.056, (0.050 + i * 0.001, 0.140, 0.044 + i * 0.011), 'Y', sides=8)
        sling(-0.30, 0.000, 0.54, 0.050, sag=0.10)
        point('muzzle', 0, 0.825, 0.092)


def jammer():
    """The rifle-shaped drone jammer: a stock, a grip, and antennas in a case."""
    with group('gun'):
        with surf('polymer'):
            outline([(-0.090, 0.046), (0.190, 0.046), (0.200, 0.060), (0.200, 0.120), (-0.090, 0.112)], 0.044, bevel=0.006)
            outline([(-0.088, 0.066), (-0.088, 0.104), (-0.290, 0.104), (-0.290, -0.020), (-0.262, -0.026), (-0.240, 0.056)], 0.034, bevel=0.006)
        pistol_grip()
        trigger()
        with surf('tan'):
            # Three antenna fairings side by side, a fourth above.
            for x in (-0.052, 0.0, 0.052):
                box((0.046, 0.520, 0.060), (x, 0.470, 0.080), bevel=0.012)
            box((0.110, 0.300, 0.046), (0, 0.370, 0.134), bevel=0.012)
        with detail(), surf('strap'):
            for y in (0.26, 0.47, 0.68):
                box((0.154, 0.016, 0.064), (0, y, 0.080), bevel=0.004)
            for i in range(9):
                box((0.045, 0.006, 0.010), (0, -0.060 + i * 0.016, 0.118))
        with surf('polymer'):
            # The battery where a magazine would be, the foregrip.
            box((0.046, 0.086, 0.126), (0, 0.122, -0.016), bevel=0.008)
            box((0.030, 0.034, 0.096), (0, 0.225, 0.016), bevel=0.008)
        with detail():
            box((0.048, 0.030, 0.012), (0, 0.122, 0.030), surf_name='band_red')
            box((0.004, 0.050, 0.020), (0.023, 0.060, 0.086), surf_name='light')
        scope(0.050, 0.152, l=0.09)
        point('muzzle', 0, 0.730, 0.080)


def molotov():
    """A beer bottle, rag and all. The fist is round its body."""
    with group('gun'):
        with surf('bottle'):
            lathe([(-0.100, 0.026), (-0.095, 0.0335), (0.060, 0.0335), (0.090, 0.026), (0.118, 0.0145), (0.165, 0.0130)], 'Z', sides=10)
        with surf('rag'):
            turn = [(math.cos(TAU * i / 6), math.sin(TAU * i / 6)) for i in range(6)]
            cloth([[(a * c + x, b * s, z) for c, s in turn] for z, a, b, x in ((0.146, 0.0165, 0.0165, 0.0), (0.170, 0.0185, 0.0185, 0.0), (0.205, 0.014, 0.014, 0.010), (0.236, 0.018, 0.008, 0.026))], fold=0.004, lam=0.02)
        with detail():
            cyl(0.0342, 0.070, (0, 0, -0.020), 'Z', sides=20, surf_name='white')
            cyl(0.0346, 0.030, (0, 0, -0.020), 'Z', sides=20, surf_name='band_red')


def radio():
    """A hand-held radio with its stub antenna."""
    with group('gun'):
        box((0.034, 0.058, 0.150), (0, 0, 0.020), bevel=0.006, surf_name='polymer')
        tube([(0.0, 0.018, 0.092), (0.0, 0.018, 0.150), (0.0, 0.016, 0.262)], [0.0085, 0.0065, 0.0045], sides=6, surf_name='rubber')
        cyl(0.0085, 0.016, (0, -0.014, 0.102), 'Z', sides=8, surf_name='polymer')
        with detail():
            box((0.004, 0.036, 0.024), (-0.0165, 0, 0.064), surf_name='lens')
            for i in range(3):
                for k in range(3):
                    box((0.004, 0.009, 0.007), (-0.0168, -0.013 + 0.013 * k, 0.034 - 0.012 * i), surf_name='steel')
            for i in range(5):
                box((0.004, 0.034, 0.003), (-0.0168, 0, -0.012 - 0.007 * i), surf_name='strap')


def gun(make, **kw):
    kw = dict(dict(pixels=512, samples=32), **kw)
    # A hand's breadth long on the screen: a shade lighter than the real
    # finish, or a rifle is one black stroke.
    lighter = {'gunmetal': {'col': '#3d3f42'}, 'polymer': {'col': '#303236'}}
    return dict(make=make, person=True, size=0.12, floor=0.5, reach=0.008, ground=0.0, surfaces=lighter, **kw)


MODELS = {
    'ak74m': gun(ak74m, seed=41),
    'type81': gun(type81, seed=42),
    'qbz191': gun(qbz191, seed=43),
    'qbu191': gun(qbu191, seed=44),
    'pkm': gun(pkm, seed=45),
    'saiga12': gun(saiga12, seed=46),
    'jammer': gun(jammer, seed=47),
    'molotov': gun(molotov, seed=48, pixels=256),
    'radio': gun(radio, seed=49, pixels=256),
}
