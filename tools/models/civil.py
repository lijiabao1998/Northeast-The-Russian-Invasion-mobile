"""What stands at the kerb: cars, vans, the town's motor tricycles, bins.

Two groups each: `body`, and `snow`, which has settled on it since it was last
driven. The game leaves the snow off some, and off all of them in summer. Their
paint is one grey that the game dyes (the mask's blue; see surfaces.py), so a
car comes in every colour from one picture.
"""

from kit import *  # noqa: F401,F403
from kit import _curve
import numpy as np

# Length, width, height over all, wheelbase, metres: (..., where it is from).
SIZES = {
    'sedan': (4.42, 1.71, 1.46, 2.60, 'a compact saloon of the VW Jetta class'),
    'suv': (4.65, 1.86, 1.72, 2.74, 'a family SUV of the Haval H6 class'),
    'van': (4.00, 1.62, 1.90, 2.50, 'a microvan of the Wuling class'),
    'trike': (2.85, 1.16, 1.74, 2.00, 'an enclosed passenger motor tricycle, off street photographs of Heihe'),
}


# ------------------------------------------------------------------ bodies


def shell(st, axles, r, gap=0.055):
    """A body as cross-sections from nose to tail, opened over its wheels.
    st: [(y, low width, widest, shoulder, top, low z, widest z, shoulder z, top z)],
    widths halved, nose first."""
    key = np.array(sorted(st))
    val = lambda y: [float(np.interp(y, key[:, 0], key[:, k])) for k in range(1, 9)]
    R = r + gap
    cut = [(y, None) for y in key[:, 0] if all(abs(y - a) > R + 0.02 for a in axles)]
    for a in axles:
        cut += [(a + s * (R + 0.012), None) for s in (-1, 1)]
        cut += [(a + R * math.cos(math.pi * k / 6), r + R * math.sin(math.pi * k / 6)) for k in range(7)]
    rings = []
    for y, arch in sorted(cut, reverse=True):
        wl, wm, ws, wt, zl, zm, zs, zt = val(y)
        if arch is not None:
            z = max(zl, arch)
            wl += (wm - wl) * min(1.0, (z - zl) / max(zm - zl, 1e-3))
            zl, zm = z, max(zm, z + 0.02)
        half = [(wl, y, zl), (wm, y, zm), (ws, y, zs), (wt, y, zt)]
        rings.append(half + [(-x, q, z) for x, q, z in reversed(half)])
    loft(rings)


def house(rings):
    """The glass and the roof: [[(x, y, z)] of the right side, front to back], upward."""
    loft([half + [(-x, y, z) for x, y, z in reversed(half)] for half in rings], smooth=False, bevel=0.018)


def pane(pts, inset=0.035, lift=0.006, surf_name='glass'):
    """Glass, or a lamp, let into the plate between these corners."""
    p = [Vector(q) for q in pts]
    c = sum(p, Vector()) / len(p)
    n = (p[1] - p[0]).cross(p[2] - p[0]).normalized()
    if n.dot(c - Vector((0, c.y * 0.9, 0.8))) < 0:
        n = -n
    q = [a + (c - a).normalized() * inset * 1.4 for a in p]
    with detail():
        loft([[tuple(a - n * 0.02) for a in q], [tuple(a + n * lift) for a in q]], smooth=False, surf_name=surf_name)


def seam(pts, side=1, width=0.011, surf_name='soot'):
    """The gap round a door: [(y, z)] followed over the body's side."""
    ribbon([((side * 3.0, y, z), (-side, 0, 0)) for y, z in pts], width, lift=0.0, thick=0.003, surf_name=surf_name)


def along(a, b, n):
    return [tuple(Vector(a).lerp(Vector(b), i / n)) for i in range(n + 1)]


def car_wheel(x, y, r, w=0.19, spokes=5, hub='alloy', twin=False):
    """twin: seen from both sides, like a tricycle's front wheel."""
    with at(x, y, r):
        # The tyre, hollow on its outer side, and the rim standing in the hollow.
        d = w / 2
        dip = min(0.05, w * 0.3)
        face = [(d / 2, r), (d, r * 0.93), (d, r * 0.69), (d - dip, r * 0.66), (d - dip, 0.001)]
        back = [(-a, b) for a, b in reversed(face)] if twin else [(-d, r * 0.60), (-d, r * 0.94), (-d / 2, r)]
        lathe(back + face, 'X', sides=14, surf_name='tyre')

        def rim(_):
            lathe([(d - dip + 0.005, r * 0.68), (d - 0.004, r * 0.66), (d - 0.018, r * 0.58), (d - dip * 0.68, r * 0.30), (d - 0.012, r * 0.20), (d - 0.010, 0.001)], 'X', sides=12, surf_name=hub)
            with detail():
                for k in range(spokes):
                    a = TAU * (k + 0.5) / spokes
                    with at(d - dip * 0.52, r * 0.43 * math.cos(a), r * 0.43 * math.sin(a), math.degrees(a), 0, 0):
                        box((dip, r * 0.24, r * (1.05 / spokes)), surf_name='soot')
                cyl(r * 0.07, 0.02, (d - 0.006, 0, 0), 'X', sides=8, surf_name='soot')
        both(rim) if twin else rim(1)
        with detail():
            for k in range(20):
                a = TAU * k / 20
                box((w * 0.8, 0.016, 0.014), (0, r * math.cos(a), r * math.sin(a)), rot=(math.degrees(a) + 90, 0, 0), surf_name='soot')


def door_mirror(s, x, y, z, h=0.12):
    """A mirror on its foot, at the front corner of a side window."""
    tube([(s * (x - 0.05), y, z - 0.01), (s * (x + 0.05), y - 0.01, z + 0.035)], 0.026, sides=5)
    box((0.15, 0.075, h), (s * (x + 0.085), y - 0.015, z + 0.02 + h * 0.42), bevel=0.022, rot=(0, 0, s * 8))
    with detail():
        box((0.12, 0.006, h * 0.74), (s * (x + 0.085), y - 0.056, z + 0.02 + h * 0.42), rot=(0, 0, s * 8), surf_name='glass')


def plate(y, z, side, tilt=0.0, text='71604'):
    """The blue number plate."""
    with at(0, y, z, tilt, 0, 0), detail():
        box((0.44, 0.02, 0.14), surf_name='blue')
        letters(text, 0.085, (0.035, side * 0.012, 0), (0, 0, 0 if side < 0 else 180), depth=0.004, bold=0.2, surf_name='white')


# ------------------------------------------------------------------ the cars


def sedan():
    L, r = 2.21, 0.305
    axles = (1.34, -1.26)
    with group('body'):
        with surf('lacquer'):
            shell([
                (L, 0.50, 0.58, 0.54, 0.46, 0.30, 0.46, 0.60, 0.63),
                (L - 0.13, 0.72, 0.78, 0.73, 0.62, 0.22, 0.50, 0.68, 0.73),
                (L - 0.42, 0.79, 0.835, 0.80, 0.68, 0.19, 0.56, 0.78, 0.83),
                (1.30, 0.81, 0.85, 0.82, 0.69, 0.19, 0.60, 0.86, 0.905),
                (0.86, 0.82, 0.855, 0.83, 0.71, 0.19, 0.62, 0.90, 0.955),
                (0.0, 0.82, 0.855, 0.835, 0.74, 0.19, 0.62, 0.92, 0.95),
                (-1.00, 0.82, 0.855, 0.83, 0.74, 0.19, 0.64, 0.935, 0.965),
                (-1.52, 0.81, 0.85, 0.81, 0.71, 0.19, 0.66, 0.945, 0.99),
                (-2.02, 0.76, 0.80, 0.76, 0.66, 0.24, 0.66, 0.93, 0.975),
                (-L, 0.62, 0.69, 0.64, 0.58, 0.32, 0.58, 0.86, 0.89),
            ], axles, r)
            a = [(0.70, 0.98, 0.945), (0.755, 0.62, 0.94), (0.76, -0.98, 0.955), (0.66, -1.56, 0.985)]
            b = [(0.53, 0.20, 1.395), (0.575, 0.08, 1.39), (0.575, -0.78, 1.39), (0.51, -0.96, 1.385)]
            house([a, b, [(0.42, 0.06, 1.45), (0.46, -0.02, 1.455), (0.46, -0.68, 1.45), (0.40, -0.82, 1.435)]])
            for s in (-1, 1):
                door_mirror(s, 0.83, 0.62, 0.955)
        fl = lambda p: (-p[0], p[1], p[2])
        pane([a[0], fl(a[0]), fl(b[0]), b[0]], 0.05)
        pane([a[3], fl(a[3]), fl(b[3]), b[3]], 0.05)
        mid = lambda p, q, t: tuple(Vector(p).lerp(Vector(q), t))

        def side(_):
            for t0, t1 in ((0.02, 0.45), (0.50, 0.92)):
                pane([mid(a[1], a[2], t0), mid(a[1], a[2], t1), mid(b[1], b[2], min(t1, 0.98)), mid(b[1], b[2], t0 + 0.02)], 0.032)
            for y in axles:
                car_wheel(0.755, y, r)
            # Two doors, their handles, the sill.
            seam([(0.70, 0.92), (0.80, 0.55), (0.76, 0.27)])
            seam([(-0.16, 0.94), (-0.16, 0.27)])
            seam([(-0.96, 0.95), (-0.80, 0.62), (-0.72, 0.30)])
            seam(along((0.76, 0.265), (-0.72, 0.285), 4))
            with detail():
                for y in (0.02, -0.66):
                    stamp('=', (0.17, 0.030), (3, y, 0.80), (-1, 0, 0), surf_name='alloy', depth=0.03)
            # Lamps wrap the corners.
            for x, s in ((0.56, 1), (0.60, -1)):
                stamp('=', (0.32, 0.12 if s > 0 else 0.15), (x, s * 5, 0.64 if s > 0 else 0.80), (0, -s, 0), surf_name='light' if s > 0 else 'lightred')
            stamp('=', (0.26, 0.10), (3, 1.92, 0.68), (-1, 0, 0), surf_name='light')
            stamp('=', (0.22, 0.13), (3, -2.06, 0.82), (-1, 0, 0), surf_name='lightred')
            stamp('=', (0.22, 0.09), (0.56, 5, 0.36), (0, -1, 0), surf_name='soot')
        both(side)
        stamp('=', (0.72, 0.10), (0, 5, 0.585), (0, -1, 0), surf_name='soot')
        stamp('=', (0.86, 0.12), (0, 5, 0.37), (0, -1, 0), surf_name='soot')
        stamp('=', (0.10, 0.05), (0, 5, 0.60), (0, -1, 0), surf_name='alloy', depth=0.03)
        plate(L + 0.004, 0.48, 1)
        plate(-L - 0.006, 0.70, -1)
        with surf('soot'):
            # The bonnet's and the boot's gaps, the wipers.
            ribbon([((x, 0.86 + 0.05 * (1 - x * x), 4), (0, 0, -1)) for x in (-0.62, -0.3, 0, 0.3, 0.62)], 0.012, lift=0.0, thick=0.003)
            for s in (-1, 1):
                ribbon([((s * 0.67, y, 4), (0, 0, -1)) for y in (0.84, 1.3, 1.78, 1.98)], 0.010, lift=0.0, thick=0.003)
                ribbon([((s * 0.64, y, 4), (0, 0, -1)) for y in (-1.60, -1.9, -2.10)], 0.010, lift=0.0, thick=0.003)
            with detail():
                tube([(0.50, 0.95, 0.975), (0.02, 0.86, 1.045)], 0.009, sides=4)
                tube([(-0.06, 0.95, 0.975), (-0.52, 0.86, 1.035)], 0.009, sides=4)
    settled([(0, -0.38, None, 1.12, 1.12, 0.11), (0, 1.49, None, 1.434, 1.098, 0.11), (0, -1.86, None, 1.344, 0.582, 0.11)], 3)


def suv():
    L, r = 2.325, 0.355
    axles = (1.42, -1.32)
    with group('body'):
        with surf('lacquer'):
            shell([
                (L, 0.58, 0.68, 0.64, 0.56, 0.38, 0.60, 0.86, 0.90),
                (L - 0.12, 0.80, 0.86, 0.81, 0.70, 0.30, 0.62, 0.93, 0.99),
                (L - 0.45, 0.87, 0.915, 0.88, 0.76, 0.27, 0.70, 0.99, 1.045),
                (1.10, 0.89, 0.93, 0.90, 0.78, 0.27, 0.74, 1.04, 1.09),
                (0.80, 0.89, 0.93, 0.90, 0.79, 0.27, 0.75, 1.06, 1.10),
                (-1.00, 0.89, 0.93, 0.90, 0.80, 0.27, 0.78, 1.09, 1.12),
                (-1.90, 0.87, 0.91, 0.87, 0.78, 0.30, 0.80, 1.10, 1.13),
                (-2.20, 0.80, 0.86, 0.82, 0.74, 0.36, 0.78, 1.08, 1.12),
                (-L, 0.66, 0.74, 0.72, 0.66, 0.42, 0.72, 1.02, 1.07),
            ], axles, r)
            a = [(0.76, 0.98, 1.085), (0.82, 0.60, 1.09), (0.83, -1.72, 1.12), (0.72, -2.20, 1.12)]
            b = [(0.60, 0.26, 1.60), (0.645, 0.12, 1.60), (0.645, -1.62, 1.585), (0.57, -1.84, 1.57)]
            house([a, b, [(0.48, 0.10, 1.66), (0.53, 0.0, 1.67), (0.53, -1.50, 1.655), (0.46, -1.70, 1.635)]])
            for s in (-1, 1):
                door_mirror(s, 0.90, 0.62, 1.105, 0.17)
            # The lip over the rear window.
            box((1.04, 0.26, 0.034), (0, -1.76, 1.625), rot=(7, 0, 0), bevel=0.010)
        with surf('polymer'):
            for s in (-1, 1):
                tube([(s * 0.585, 0.0, 1.655), (s * 0.60, -0.10, 1.715), (s * 0.60, -1.42, 1.700), (s * 0.585, -1.54, 1.635)], 0.018, sides=4)
        fl = lambda p: (-p[0], p[1], p[2])
        mid = lambda p, q, t: tuple(Vector(p).lerp(Vector(q), t))
        pane([a[0], fl(a[0]), fl(b[0]), b[0]], 0.05)
        pane([mid(a[3], b[3], 0.18), fl(mid(a[3], b[3], 0.18)), fl(b[3]), b[3]], 0.05)

        def side(_):
            for t0, t1 in ((0.02, 0.36), (0.39, 0.70), (0.74, 0.95)):
                pane([mid(a[1], a[2], t0), mid(a[1], a[2], t1), mid(b[1], b[2], min(t1, 0.97)), mid(b[1], b[2], t0 + 0.02)], 0.032)
            for y in axles:
                car_wheel(0.80, y, r, w=0.22, spokes=6)
            # Black cladding along the bottom and round the arches.
            with surf('polymer'):
                for k, y in enumerate(axles):
                    ribbon([((3, y + (r + 0.095) * math.cos(t), r + (r + 0.095) * math.sin(t)), (-1, 0, 0)) for t in (math.pi * i / 10 for i in range(11))], 0.07, lift=0.004)
                ribbon([((3, y, 0.335), (-1, 0, 0)) for y in (0.94, 0.4, -0.2, -0.84)], 0.11, lift=0.004)
            seam([(0.74, 1.06), (0.86, 0.66), (0.82, 0.40)])
            seam([(-0.18, 1.08), (-0.18, 0.40)])
            seam([(-1.06, 1.09), (-0.90, 0.80), (-0.80, 0.42)])
            with detail():
                for y in (0.0, -0.80):
                    stamp('=', (0.18, 0.034), (3, y, 0.95), (-1, 0, 0), surf_name='alloy', depth=0.03)
            stamp('=', (0.34, 0.11), (0.62, 5, 0.83), (0, -1, 0), surf_name='light')
            stamp('=', (0.28, 0.09), (3, 2.02, 0.88), (-1, 0, 0), surf_name='light')
            stamp('=', (0.26, 0.16), (0.60, -5, 0.94), (0, 1, 0), surf_name='lightred')
            stamp('=', (0.20, 0.13), (3, -2.16, 0.96), (-1, 0, 0), surf_name='lightred')
            stamp('=', (0.20, 0.10), (0.64, 5, 0.50), (0, -1, 0), surf_name='soot')
        both(side)
        stamp('=', (0.86, 0.22), (0, 5, 0.74), (0, -1, 0), surf_name='soot')
        for z in (0.69, 0.75, 0.81):
            stamp('=', (0.80, 0.018), (0, 5, z), (0, -1, 0), surf_name='alloy', depth=0.03)
        stamp('=', (1.10, 0.10), (0, 5, 0.46), (0, -1, 0), surf_name='polymer')
        stamp('=', (1.20, 0.16), (0, -5, 0.50), (0, 1, 0), surf_name='polymer')
        plate(L + 0.006, 0.60, 1, text='20931')
        plate(-L - 0.006, 0.82, -1, text='20931')
        with surf('soot'):
            ribbon([((x, 1.02, 4), (0, 0, -1)) for x in (-0.70, -0.3, 0.3, 0.70)], 0.012, lift=0.0, thick=0.003)
            for s in (-1, 1):
                ribbon([((s * 0.74, y, 4), (0, 0, -1)) for y in (1.0, 1.5, 1.95)], 0.010, lift=0.0, thick=0.003)
            with detail():
                tube([(0.56, 0.95, 1.12), (0.04, 0.84, 1.20)], 0.010, sides=4)
                tube([(-0.06, 0.95, 1.12), (-0.58, 0.84, 1.19)], 0.010, sides=4)
    settled([(0, -0.76, None, 1.21, 2.016, 0.12), (0, 1.6, None, 1.613, 1.21, 0.12)], 8)


def van():
    L, r = 2.00, 0.29
    axles = (1.32, -1.18)
    with group('body'):
        with surf('lacquer'):
            shell([
                (L, 0.52, 0.62, 0.60, 0.54, 0.32, 0.52, 0.80, 0.84),
                (L - 0.10, 0.70, 0.75, 0.72, 0.64, 0.25, 0.54, 0.88, 0.93),
                (L - 0.40, 0.76, 0.795, 0.77, 0.72, 0.22, 0.60, 0.99, 1.03),
                (1.20, 0.77, 0.805, 0.79, 0.75, 0.22, 0.62, 1.04, 1.06),
                (-1.60, 0.77, 0.805, 0.79, 0.75, 0.22, 0.62, 1.04, 1.06),
                (-L + 0.05, 0.74, 0.78, 0.77, 0.73, 0.26, 0.62, 1.04, 1.06),
                (-L, 0.68, 0.73, 0.73, 0.70, 0.30, 0.62, 1.02, 1.05),
            ], axles, r)
            a = [(0.70, 1.66, 1.02), (0.765, 1.34, 1.05), (0.765, -1.86, 1.05), (0.72, -1.985, 1.04)]
            b = [(0.60, 0.98, 1.72), (0.66, 0.82, 1.74), (0.66, -1.80, 1.74), (0.62, -1.90, 1.72)]
            house([a, b, [(0.48, 0.82, 1.80), (0.54, 0.68, 1.83), (0.54, -1.66, 1.83), (0.50, -1.76, 1.80)]])
            for s in (-1, 1):
                door_mirror(s, 0.79, 1.36, 1.075, 0.19)
        fl = lambda p: (-p[0], p[1], p[2])
        mid = lambda p, q, t: tuple(Vector(p).lerp(Vector(q), t))
        pane([a[0], fl(a[0]), fl(b[0]), b[0]], 0.05)
        pane([mid(a[3], b[3], 0.22), fl(mid(a[3], b[3], 0.22)), fl(mid(a[3], b[3], 0.92)), mid(a[3], b[3], 0.92)], 0.05)

        def side(_):
            for t0, t1 in ((0.01, 0.27), (0.31, 0.62), (0.66, 0.96)):
                pane([mid(a[1], a[2], t0), mid(a[1], a[2], t1), mid(b[1], b[2], t1), mid(b[1], b[2], t0)], 0.045)
            for y in axles:
                car_wheel(0.70, y, r, w=0.17, spokes=8, hub='steel')
            seam([(0.96, 1.04), (0.92, 0.65), (0.90, 0.30)])
            seam([(0.34, 1.05), (0.34, 0.28)])
            # The sliding door and its rail.
            seam([(-0.66, 1.05), (-0.66, 0.28)])
            seam(along((-0.66, 0.86), (-1.76, 0.86), 4), width=0.022)
            seam(along((0.90, 0.285), (-0.66, 0.275), 4))
            with detail():
                for y in (0.46, 0.18):
                    stamp('=', (0.15, 0.035), (3, y, 0.90), (-1, 0, 0), surf_name='polymer', depth=0.03)
            stamp('=', (0.24, 0.17), (0.50, 5, 0.74), (0, -1, 0), surf_name='light')
            stamp('=', (0.12, 0.28), (0.66, -5, 0.86), (0, 1, 0), surf_name='lightred')
        both(side)
        stamp('=', (0.60, 0.09), (0, 5, 0.74), (0, -1, 0), surf_name='soot')
        stamp('=', (1.10, 0.15), (0, 5, 0.44), (0, -1, 0), surf_name='polymer')
        stamp('=', (1.30, 0.15), (0, -5, 0.44), (0, 1, 0), surf_name='polymer')
        plate(L + 0.02, 0.44, 1, text='38512')
        plate(-L - 0.006, 0.70, -1, text='38512')
        with surf('soot'), detail():
            tube([(0.46, 1.62, 1.05), (0.02, 1.50, 1.17)], 0.010, sides=4)
            tube([(-0.08, 1.62, 1.05), (-0.50, 1.50, 1.16)], 0.010, sides=4)
            box((1.28, 0.01, 0.012), (0, -L + 0.004, 0.98))
            for x in (-0.665, 0.665):
                box((0.012, 0.01, 0.62), (x, -L + 0.002, 0.67))
    settled([(0, -0.46, None, 1.254, 2.912, 0.12)], 12)


def trike():
    """The enclosed motor tricycle that carries two passengers behind the rider."""
    r = 0.245
    with group('body'):
        with surf('lacquer'):
            house([
                [(0.36, 0.50, 0.32), (0.50, 0.28, 0.32), (0.50, -1.14, 0.32), (0.44, -1.24, 0.32)],
                [(0.42, 0.66, 0.46), (0.555, 0.42, 0.46), (0.56, -1.22, 0.46), (0.50, -1.33, 0.46)],
                a := [(0.42, 0.74, 0.90), (0.555, 0.50, 0.90), (0.56, -1.25, 0.90), (0.50, -1.35, 0.90)],
                b := [(0.37, 0.42, 1.50), (0.485, 0.22, 1.50), (0.49, -1.20, 1.50), (0.44, -1.30, 1.50)],
                [(0.28, 0.24, 1.64), (0.38, 0.10, 1.655), (0.38, -1.08, 1.655), (0.33, -1.17, 1.64)],
            ])
            # The fender over the front wheel, the nose that carries the lamp.
            prism([(0.60, 0.50), (0.86, 0.56), (0.92, 0.78), (0.76, 0.90), (0.58, 0.92)], -0.20, 0.20, bevel=0.04, taper=lambda y, z: 0.7 if y > 0.8 else 1.0)
            arc = lambda q, n: [(1.05 + q * math.cos(math.radians(t)), r + q * math.sin(math.radians(t))) for t in (20 + 140 * k / n for k in range(n + 1))]
            prism(arc(r + 0.075, 6) + list(reversed(arc(r + 0.045, 6))), -0.085, 0.085, bevel=0.012)
            for s in (-1, 1):
                arc = lambda q, n: [(-0.92 + q * math.cos(math.radians(t)), r + q * math.sin(math.radians(t))) for t in (12 + 156 * k / n for k in range(n + 1))]
                prism(arc(r + 0.085, 6), s * 0.50, s * 0.645, bevel=0.015)
                door_mirror(s, 0.53, 0.48, 1.00, 0.13)
        with surf('steel'):
            for s in (-1, 1):
                tube([(s * 0.115, 1.05, r), (s * 0.12, 0.86, 0.72)], 0.020, sides=5)
            cyl(0.03, 0.26, (0, 1.05, r), 'X', sides=6)
            box((0.80, 0.05, 0.06), (0, -1.37, 0.40))
            tube([(0.20, -0.2, 0.26), (0.20, -1.1, 0.26)], 0.03, sides=5)
        car_wheel(0, 1.05, r, w=0.11, spokes=8, hub='steel', twin=True)
        lamp((0, 0.90, 0.74), r=0.075, depth=0.08, guard=False)
        # Windows: the screen, the rider's door, the passengers', the back.
        fl = lambda p: (-p[0], p[1], p[2])
        mid = lambda p, q, t: tuple(Vector(p).lerp(Vector(q), t))
        pane([a[0], fl(a[0]), fl(b[0]), b[0]], 0.045)
        pane([mid(a[3], b[3], 0.08), fl(mid(a[3], b[3], 0.08)), fl(b[3]), b[3]], 0.06)

        def side(_):
            car_wheel(0.49, -0.92, r, w=0.12, spokes=8, hub='steel')
            for t0, t1 in ((0.02, 0.33), (0.36, 0.68), (0.71, 0.97)):
                pane([mid(a[1], a[2], t0), mid(a[1], a[2], t1), mid(b[1], b[2], t1), mid(b[1], b[2], t0)], 0.035)
            seam([(0.44, 0.88), (0.40, 0.50)])
            seam([(-0.12, 1.50), (-0.12, 0.38)])
            seam([(-0.68, 1.50), (-0.68, 0.62)])
            stamp('=', (0.10, 0.035), (3, -0.02, 0.80), (-1, 0, 0), surf_name='steel', depth=0.03)
            stamp('=', (1.56, 0.05), (3, -0.40, 0.66), (-1, 0, 0), surf_name='white')
            stamp('=', (0.09, 0.14), (0.42, -5, 0.62), (0, 1, 0), surf_name='lightred')
        both(side)
        plate(-1.348, 0.70, -1, text='50817')
    settled([(0, -0.46, None, 0.806, 1.434, 0.1)], 15)


def covered():
    """A car put away for the winter under a quilted cover, tied at the hems."""
    with group('body'):
        w = [(0.0, 0.12), (0.87, 0.10), (0.89, 0.55), (0.84, 0.90), (0.62, 1.40), (0.0, 1.47)]
        rows = []
        for y, k, top in ((2.28, 0.80, 0.52), (2.16, 0.93, 0.60), (1.40, 1.0, 0.70), (0.90, 1.0, 0.76), (0.15, 1.0, 1.0), (-0.75, 1.0, 1.0), (-1.50, 1.0, 0.78), (-2.12, 0.94, 0.72), (-2.28, 0.80, 0.60)):
            ring = []
            for x, z in w[1:]:
                z2 = z if z <= 0.5 else 0.5 + (z - 0.5) * (top - 0.5 / 1.47) / (1 - 0.5 / 1.47)
                ring.append((x * k if z < 1.3 or top > 0.9 else x * k * 1.15, y, max(z2, 0.10)))
            rows.append(ring + [(-x, y0, z) for x, y0, z in reversed(ring[:-1])])
        # The game's shape is the curve itself, sampled: the fine cloth then lies
        # within a finger of it.
        a = np.array(rows)
        a = _curve(a, np.linspace(0, len(rows) - 1 - 1e-6, 17), False)
        n = a.shape[1]
        a = np.swapaxes(_curve(np.swapaxes(a, 0, 1), np.arange(n * 2) / 2, True), 0, 1)
        a[..., 2] = np.maximum(a[..., 2], 0.08)
        cloth([[tuple(p) for p in r] for r in a.tolist()], fold=0.022, lam=0.24, gather=[1.3] * 4 + [0.8] * 9 + [1.3] * 4, fine=0.03, surf_name='cover')
        # Tied down with rope, over the top and under the sills.
        with surf('rope'), detail():
            for y in (1.45, 0.42, -0.95, -1.72):
                row = a[int(np.argmin(np.abs(a[:, 0, 1] - y)))]
                tube([tuple(p) for p in (row * np.array([1.012, 1.0, 1.0]) + np.array([0, 0, 0.012])).tolist()], 0.014, sides=5)
    settled([(0, -0.31, None, 1.344, 1.366, 0.13), (0, 1.525, None, 1.478, 1.176, 0.13), (0, -1.775, None, 1.434, 0.728, 0.13)], 19)


def bins():
    """Two wheeled rubbish bins, one with its lid not quite down."""
    with group('body'):
        for k, (x, turn, lid) in enumerate(((-0.36, 4, 0), (0.36, -7, 24))):
            with at(x, 0, 0, 0, 0, turn):
                with surf('bin' if k == 0 else 'bin_grey'):
                    plan([(-0.26, -0.30), (0.26, -0.30), (0.26, 0.28), (-0.26, 0.28)], 0.10, 0.98, bevel=0.03, taper=1.10)
                    box((0.60, 0.05, 0.05), (0, 0.33, 0.94))
                    with at(0, -0.33, 0.99, lid, 0, 0):
                        box((0.60, 0.68, 0.06), (0, 0.33, 0.03), bevel=0.025)
                    tube([(-0.24, -0.37, 0.97), (0.24, -0.37, 0.97)], 0.018, sides=5)
                    with detail():
                        for s in (-0.17, 0, 0.17):
                            box((0.03, 0.02, 0.62), (s, 0.315, 0.52), rot=(-2, 0, 0))
                        stamp('=', (0.22, 0.16), (x, 5, 0.70), (0, -1, 0), surf_name='white')
                with surf('rubber'):
                    for s in (-1, 1):
                        cyl(0.10, 0.05, (s * 0.25, -0.28, 0.10), 'X', sides=10)
                if lid:
                    with surf('strap'):
                        blob((0.42, 0.40, 0.26), (0.02, 0.06, 0.99), lumps=0.3, sub=1, seed=4)
    settled([(-0.36, 0.01, None, 0.582, 0.65, 0.09)], 23)


def car(make, **kw):
    return dict(dict(make=make, paint=True, ground=0.80, snow=0.85, pixels=1024, samples=32), **kw)


MODELS = {
    'sedan': car(sedan, seed=61),
    'suv': car(suv, seed=62),
    'van': car(van, seed=63),
    'trike': car(trike, seed=64, pixels=768),
    'covered': car(covered, seed=65, pixels=768, reach=0.06),
    'bins': car(bins, seed=66, pixels=512, size=0.5, ground=0.4),
}
