"""Parts shared by everything on tracks, and by armoured vehicles in general."""

import math

from kit import *  # noqa: F401,F403
import kit


def belt(wheels, idler, sprocket, ground=0.045, top=None, sag=0.02):
    """The line a track runs along, as (y, z) points, clockwise from the
    front: round the idler, along the ground, round the sprocket, home over
    the top. idler, sprocket: (y, z, r). wheels: [(y, r)], on the ground."""
    iy, iz, ir = idler
    sy, sz, sr = sprocket
    fy, fr = wheels[0]
    ly, lr = wheels[-1]
    pts = []
    # Round the idler from its top to where it leaves for the first wheel.
    for a in (90, 60, 30, 0, -28, -52):
        t = math.radians(a)
        pts.append((iy + ir * math.cos(t), iz + ir * math.sin(t)))
    pts.append((fy + fr * 0.45, ground))
    for k in range(1, 6):
        pts.append((fy + (ly - fy) * k / 6, ground))
    pts.append((ly - lr * 0.45, ground))
    for a in (-128, -152, 180, 150, 120, 90):
        t = math.radians(a)
        pts.append((sy + sr * math.cos(t), sz + sr * math.sin(t)))
    top = top if top is not None else max(iz + ir, sz + sr)
    n = 5
    for k in range(1, n):
        t = k / n
        z = (sz + sr) * (1 - t) + (iz + ir) * t
        z = max(z, top) - sag * math.sin(math.pi * ((t * 3) % 1.0))
        pts.append((sy + (iy - sy) * t, z))
    return pts


def _along(path, step):
    """Points every `step` along a closed line, with the way it runs."""
    out = []
    n = len(path)
    segs = [(path[i], path[(i + 1) % n]) for i in range(n)]
    total = sum(math.dist(a, b) for a, b in segs)
    count = int(total / step)
    step = total / count
    want, have = 0.0, 0.0
    for a, b in segs:
        ln = math.dist(a, b)
        while want < have + ln - 1e-9 and len(out) < count:
            t = (want - have) / ln
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))))
            want += step
        have += ln
    return out


def track(x, width, path, thick=0.05, pitch=0.137, pad=True):
    """One track round `path`, its links baked on."""
    n = len(path)
    with surf('track'):
        rings = []
        for i in range(n):
            (y0, z0), (y1, z1), (y2, z2) = path[i - 1], path[i], path[(i + 1) % n]
            dy, dz = (y2 - y0), (z2 - z0)
            ln = math.hypot(dy, dz)
            ny, nz = -dz / ln, dy / ln  # away from the wheels: the line runs clockwise seen from +X
            # The side away from the middle of the belt is outside.
            cy = sum(p[0] for p in path) / n
            cz = sum(p[1] for p in path) / n
            if (y1 - cy) * ny + (z1 - cz) * nz < 0:
                ny, nz = -ny, -nz
            rings.append([(x - width / 2, y1 + ny * thick / 2, z1 + nz * thick / 2), (x + width / 2, y1 + ny * thick / 2, z1 + nz * thick / 2),
                          (x + width / 2, y1 - ny * thick / 2, z1 - nz * thick / 2), (x - width / 2, y1 - ny * thick / 2, z1 - nz * thick / 2)])
        rings.append(rings[0])
        loft(rings, smooth=False, caps=(False, False))
        with detail():
            for y, z, a in _along(path, pitch):
                with at(x, y, z, a, 0, 0):
                    box((width * 0.98, pitch * 0.62, 0.026), (0, 0, -thick / 2 - 0.010) if False else (0, 0, 0), surf_name='track')
                    for sx in (-1, 1):
                        box((width * 0.40, pitch * 0.40, thick + 0.050), (sx * width * 0.25, 0, 0), surf_name='rubber' if pad else 'track')
                    for sx in (-1, 1):
                        box((0.035, pitch * 0.8, thick + 0.030), (sx * width * 0.49, 0, 0), surf_name='steel')


def road_wheel(x, y, r, w=0.40, holes=8, z=None, tyre=0.06, side=1, sides=16, hub=0.11, star=False):
    """A double road wheel with a rubber tyre, seen from outside (+X for side 1)."""
    z = r + 0.07 if z is None else z
    hub = min(hub, r * 0.27)
    with at(x, y, z):
        with surf('rubber'):
            lathe([(-w / 2, r - 0.02), (-w / 2 + 0.02, r), (w / 2 - 0.02, r), (w / 2, r - 0.02), (w / 2, r - tyre), (w / 2 - 0.17, r - tyre - 0.004)], 'X', sides=sides)
        with surf('paint2'):
            o = w / 2
            # Closed behind the dish, or its first ring's cap would cover it.
            lathe([(o - 0.16, r - tyre - 0.01), (o - 0.01, r - tyre + 0.004), (o - 0.02, r - tyre - 0.02), (o - 0.12, r * 0.62), (o - 0.10, hub * 1.5), (o - 0.01, hub), (o + 0.02, hub * 0.8)], 'X', sides=sides)
        with detail():
            for k in range(holes):
                a = TAU * k / holes
                q = r * (0.66 if not star else 0.60)
                with at(o - 0.10, q * math.cos(a), q * math.sin(a), math.degrees(a), 0, 0):
                    if star:
                        box((0.07, r * 0.52, 0.07), (0.0, 0, 0), surf_name='paint2')
                    else:
                        cyl(r * 0.115, 0.10, (0.0, 0, 0), 'X', sides=10, surf_name='soot')
            for k in range(10):
                a = TAU * k / 10
                cyl(0.013, 0.03, (o + 0.0, hub * 0.75 * math.cos(a), hub * 0.75 * math.sin(a)), 'X', sides=6, surf_name='steel')
            torus(r - tyre, 0.012, (o - 0.005, 0, 0), 'X', sides=24, ring=5, surf_name='steel')


def sprocket(x, y, z, r, w=0.46, teeth=13):
    with at(x, y, z), surf('paint2'):
        lathe([(w / 2 - 0.12, r * 0.95), (w / 2 - 0.06, r * 0.95), (w / 2 - 0.06, r * 0.70), (w / 2 - 0.02, r * 0.45), (w / 2 + 0.02, r * 0.30)], 'X', sides=14)
        lathe([(-w / 2 + 0.06, r * 0.95), (-w / 2 + 0.10, r * 0.95)], 'X', sides=14)
        with detail(), surf('steel'):
            for k in range(teeth):
                a = TAU * k / teeth
                box((0.045, 0.075, 0.075), (w / 2 - 0.08, r * math.cos(a), r * math.sin(a)), rot=(math.degrees(a), 0, 0))
            for k in range(9):
                a = TAU * k / 9
                cyl(0.016, 0.03, (w / 2 + 0.0, r * 0.38 * math.cos(a), r * 0.38 * math.sin(a)), 'X', sides=6)


def idler(x, y, z, r, w=0.40, spokes=8):
    with at(x, y, z), surf('paint2'):
        lathe([(-w / 2, r), (w / 2, r), (w / 2, r * 0.82), (w / 2 - 0.08, r * 0.7), (w / 2 - 0.05, r * 0.3), (w / 2, r * 0.22)], 'X', sides=14)
        with detail():
            for k in range(spokes):
                a = TAU * k / spokes
                box((0.05, r * 0.6, 0.05), (w / 2 - 0.05, r * 0.5 * math.cos(a), r * 0.5 * math.sin(a)), rot=(math.degrees(a), 0, 0))
                with surf('soot'):
                    b = a + TAU / spokes / 2
                    cyl(r * 0.13, 0.05, (w / 2 - 0.055, r * 0.55 * math.cos(b), r * 0.55 * math.sin(b)), 'X', sides=8)


def bricks(n, m, size, gap=0.012, c=(0, 0, 0), rot=(0, 0, 0), jitter=0.0, skip=(), bevel=0.0, slope=0.0, bolt=True):
    """A field of reactive blocks, n across and m up the plate (local X and Y),
    each `size` (w, l, h), a few missing or knocked askew."""
    w, l, h = size
    with at(*c, *rot), surf('era'):
        for j in range(m):
            for i in range(n):
                if (i, j) in skip:
                    with detail(), surf('steel'):
                        for s in (-1, 1):
                            cyl(0.016, 0.05, ((i - (n - 1) / 2) * (w + gap) + s * w * 0.3, (j - (m - 1) / 2) * (l + gap), 0.02), 'Z', sides=6)
                    continue
                jr = (kit.S.rng.random() - 0.5) * jitter
                with at((i - (n - 1) / 2) * (w + gap), (j - (m - 1) / 2) * (l + gap), h / 2, 0, 0, jr * 60):
                    if slope:
                        prism([(-l / 2, -h / 2), (l / 2, -h / 2), (l / 2, h / 2 - slope), (-l / 2, h / 2)], -w / 2, w / 2, bevel=bevel)
                    else:
                        box((w, l, h), (0, 0, 0), bevel=bevel)
                    if bolt:
                        with detail(), surf('steel'):
                            for s in (-1, 1):
                                cyl(0.013, 0.02, (s * w * 0.36, 0, h / 2 - slope / 2 + 0.004), 'Z', sides=6)


def slat(w, h, c, rot=(0, 0, 0), n=6, posts=3, r=0.013, depth=0.035):
    """Bar armour: n flat bars, w wide, standing h high (local X and Z)."""
    with at(*c, *rot), surf('steel'):
        for i in range(n):
            box((w, depth, 0.012), (0, 0, -h / 2 + h * i / (n - 1)))
        for i in range(posts):
            box((0.03, 0.02, h), (-w / 2 + w * i / (posts - 1), -depth * 0.6, 0))


def mesh_roof(w, l, z, posts, legs, bars=(9, 7), c=(0, 0), drape=True):
    """A roof of welded bar and mesh against drones, on posts standing at `legs`."""
    with at(c[0], c[1], 0), surf('steel'):
        for px, py, pz in legs:
            tube([(px, py, pz), (px * 1.0, py, z)], 0.022, sides=5)
        fr = 0.024
        for s in (-1, 1):
            tube([(s * w / 2, -l / 2, z), (s * w / 2, l / 2, z)], fr, sides=5)
            tube([(-w / 2, s * l / 2, z), (w / 2, s * l / 2, z)], fr, sides=5)
        nx, ny = bars
        for i in range(1, nx):
            x = -w / 2 + w * i / nx
            box((0.016, l, 0.012), (x, 0, z))
        for i in range(1, ny):
            y = -l / 2 + l * i / ny
            box((w, 0.016, 0.012), (0, y, z + 0.012))


def drum(c, r=0.29, l=0.90, axis='X'):
    """A fuel drum on the stern."""
    with surf('paint2'):
        h = l / 2
        lathe([(-h, r * 0.3), (-h + 0.02, r * 0.92), (-h + 0.03, r), (-h * 0.35, r), (-h * 0.33, r + 0.015), (-h * 0.30, r), (h * 0.30, r), (h * 0.33, r + 0.015), (h * 0.35, r), (h - 0.03, r), (h - 0.02, r * 0.92), (h, r * 0.3)], axis, c=c, sides=14)


def log(c, l=2.6, r=0.11):
    with surf('wood'):
        tube([(c[0] - l / 2, c[1], c[2]), (c[0] - l * 0.1, c[1] + 0.015, c[2] + 0.01), (c[0] + l / 2, c[1], c[2])], [r, r * 0.96, r * 0.9], sides=8)
        with surf('steel'), detail():
            for s in (-0.6, 0.6):
                torus(r * 1.03, 0.012, (c[0] + s * l / 2, c[1], c[2]), 'X', sides=12, ring=4)


def bustle_stow(items, c, rz=0):
    """Kit tied on behind the turret: rolled tarps, packs, boxes."""
    with at(*c, 0, 0, rz):
        for it in items:
            kind, size, pos, rot = it
            if kind == 'roll':
                with surf('canvas'):
                    lathe([(-size[0] / 2, size[1] * 0.5), (-size[0] / 2 + 0.03, size[1]), (size[0] / 2 - 0.03, size[1]), (size[0] / 2, size[1] * 0.5)], 'X', c=pos, sides=9)
                    with detail(), surf('steel'):
                        for s in (-0.3, 0.3):
                            torus(size[1] * 1.02, 0.012, (pos[0] + s * size[0], pos[1], pos[2]), 'X', sides=12, ring=4)
            elif kind == 'pack':
                with surf('canvas'):
                    pillow(size, pos, rot, puff=0.45)
            elif kind == 'box':
                with surf('wood' if len(it) == 4 else 'paint2'):
                    box(size, pos, rot=rot, bevel=0.01)
                    with detail(), surf('steel'):
                        for s in (-0.3, 0.3):
                            box((0.04, size[1] * 1.02, size[2] * 1.02), (pos[0] + s * size[0], pos[1], pos[2]), rot=rot)


def outline(half):
    """A symmetric plan from its right half, front to back: [(x, y)]."""
    left = [(-x, y) for x, y in reversed(half) if x > 1e-6]
    return half + left


def slab_turret(half, levels, **kw):
    """A welded turret: the plan `half` (right side, front to back) at each of
    the levels [(z, scale x, scale y, shift y)], joined by flat plates."""
    pts = outline(half)
    rings = []
    for z, kx, ky, dy in levels:
        rings.append([(x * kx, y * ky + dy, z) for x, y in pts])
    loft(list(reversed(rings)) if levels[0][0] > levels[-1][0] else rings, smooth=False, **kw)


def rws(c, h=0.42, l=1.45, rot=(3, 0, 0)):
    """A remote weapon station: a post, its sight and a heavy gun."""
    with at(*c):
        with surf('paint2'):
            cyl(0.20, 0.10, (0, 0, 0.05), sides=12)
            box((0.16, 0.22, h - 0.06), (0, -0.04, h / 2 + 0.04), bevel=0.02)
            box((0.20, 0.26, 0.20), (-0.22, 0.04, h - 0.02), bevel=0.02)
            with detail(), surf('glass'):
                box((0.13, 0.01, 0.12), (-0.22, 0.175, h))
        machine_gun((0.06, 0.10, h + 0.04), rot=rot, l=l)


def panoramic(c, r=0.15, h=0.42):
    """A commander's sight that turns on its own."""
    with at(*c):
        cyl(r * 1.15, 0.08, (0, 0, 0.04), sides=12)
        lathe([(0.06, r * 0.9), (h * 0.45, r * 0.9), (h * 0.50, r), (h * 0.92, r), (h, r * 0.75)], 'Z', sides=12)
        with detail(), surf('glass'):
            box((r * 1.2, 0.02, h * 0.30), (0, r * 0.98, h * 0.70))


def basket(w, l, h, c, n=4):
    """A stowage basket of bars hung on a turret's back."""
    with at(*c), surf('steel'):
        for i in range(n):
            z = h * i / (n - 1)
            tube([(-w / 2, l / 2, z), (-w / 2, -l / 2, z), (w / 2, -l / 2, z), (w / 2, l / 2, z)], 0.014, sides=4)
        for x in (-w / 2, -w / 6, w / 6, w / 2):
            tube([(x, -l / 2, 0), (x, -l / 2, h)], 0.014, sides=4)
        box((w, l, 0.015), (0, 0, 0.0))


def cupola(c, mg=True, shield=False, mg_rot=(6, 0, -14)):
    with at(*c):
        cyl(0.37, 0.10, (0, 0, 0.04), 'Z', sides=16)
        hatch(0.27, (0, -0.02, 0.09), h=0.05)
        for k in range(5):
            a = math.radians(90 + (k - 2) * 38)
            with at(0.32 * math.cos(a), 0.32 * math.sin(a), 0.08, 0, 0, (k - 2) * 38):
                periscope((0, 0, 0), w=0.13, h=0.07, d=0.08)
        if mg:
            with surf('steel'):
                tube([(0.0, 0.30, 0.10), (0.0, 0.38, 0.30)], 0.030, sides=6)
            machine_gun((0.0, 0.40, 0.40), rot=mg_rot)


def sosna(c):
    """The gunner's thermal sight in its box, with a door."""
    with at(*c):
        box((0.30, 0.40, 0.30), (0, 0, 0.15), bevel=0.02)
        with detail(), surf('glass'):
            box((0.20, 0.01, 0.17), (0, 0.204, 0.17))
        box((0.26, 0.02, 0.22), (0.20, 0.30, 0.17), rot=(0, 0, 70))
