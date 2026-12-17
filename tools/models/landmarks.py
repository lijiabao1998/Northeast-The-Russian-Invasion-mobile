"""What Heihe is known by: the statues, the green onion domes and the red bag on
Central Street, the arch over the goods street, the hovercraft on the ice.

Sizes, poses and colours are read off the photographs named with each one
(docs/HEIHE_LOOK_SOURCES.md). Their plinths and steps are stone and drawn with
the town (crates/sim/src/scene/landmarks.rs); every model here stands where the
ground is, at height 0, and what is on a plinth starts at its top.
"""

import os

import bpy
from mathutils.geometry import delaunay_2d_cdt

from kit import *  # noqa: F401,F403
from kit import _emit, _noise
import kit
import people


# ------------------------------------------------------------------ shapes


def limb(path, sizes, n=8, up=(0, 1, 0)):
    """Rings across a line of points, for loft() and cloth(). sizes: a radius for
    each point, or (half width, half depth) with the depth towards `up`."""
    pts = [Vector(p) for p in path]
    ref = Vector(up).normalized()
    rings = []
    for i, p in enumerate(pts):
        d = Vector((0, 0, 0))
        if i > 0:
            d += (p - pts[i - 1]).normalized()
        if i + 1 < len(pts):
            d += (pts[i + 1] - p).normalized()
        d.normalize()
        r = ref if abs(d.dot(ref)) < 0.95 else Vector((1, 0, 0))
        u = d.cross(r).normalized()
        v = u.cross(d).normalized()
        a, b = sizes[i] if isinstance(sizes[i], tuple) else (sizes[i], sizes[i])
        rings.append([tuple(p + u * (a * math.cos(TAU * k / n)) + v * (b * math.sin(TAU * k / n))) for k in range(n)])
    return rings


def cloth(rings, **kw):
    """kit.cloth, its corners put in the order that makes it face outward: the baker
    tells by that which side of it is open to the sky."""
    a = np.array(rings, dtype=float)
    n = np.cross(np.roll(a, -1, 1) - np.roll(a, 1, 1), np.gradient(a, axis=0))
    if (n * (a - a.mean(1, keepdims=True))).sum() < 0:
        rings = [list(r)[::-1] for r in rings]
    kit.cloth(rings, **kw)


def smooth_line(pts, n):
    """n places along a smooth line through the points."""
    ps = [Vector(p) for p in pts]
    out = []
    for i in range(n):
        t = i / (n - 1) * (len(ps) - 1)
        k = min(int(t), len(ps) - 2)
        f = t - k
        p0, p1, p2, p3 = ps[max(k - 1, 0)], ps[k], ps[k + 1], ps[min(k + 2, len(ps) - 1)]
        out.append(0.5 * (2 * p1 + (p2 - p0) * f + (2 * p0 - 5 * p1 + 4 * p2 - p3) * f * f + (3 * p1 - p0 - 3 * p2 + p3) * f ** 3))
    return out


def pierced(outline, holes, y0, y1, to=None, **kw):
    """A plate standing across Y from y0 to y1, cut right through. outline and
    holes: lines of (x, z). to(x, y, z) bends it."""
    loops = [outline] + list(holes)
    flat, edges = [], []
    for line in loops:
        k, n = len(flat), len(line)
        flat += [Vector((x, z)) for x, z in line]
        edges += [(k + i, k + (i + 1) % n) for i in range(n)]

    def within(p, line):
        odd = False
        for (x0, z0), (x1, z1) in zip(line, list(line[1:]) + [line[0]]):
            if (z0 > p.y) != (z1 > p.y) and p.x < x0 + (p.y - z0) / (z1 - z0) * (x1 - x0):
                odd = not odd
        return odd

    # Every triangle between the lines, and of those the ones in the plate.
    pts, _, tris, came, _, _ = delaunay_2d_cdt(flat, edges, [], 0, 1e-5)
    tris = [f for f in tris for m in [sum((pts[i] for i in f), Vector((0, 0))) / len(f)] if within(m, outline) and not any(within(m, h) for h in holes)]
    to = to or (lambda x, y, z: (x, y, z))
    bm = bmesh.new()
    a = [bm.verts.new(to(p.x, y0, p.y)) for p in flat]
    b = [bm.verts.new(to(p.x, y1, p.y)) for p in flat]
    ids = []
    for p, c in zip(pts, came):
        if c:
            ids.append(c[0])
        else:
            ids.append(len(a))
            a.append(bm.verts.new(to(p.x, y0, p.y)))
            b.append(bm.verts.new(to(p.x, y1, p.y)))
    for f in tris:
        f = [ids[i] for i in f]
        if len(set(f)) == len(f):
            bm.faces.new([a[i] for i in f])
            bm.faces.new([b[i] for i in f[::-1]])
    k = 0
    for line in loops:
        n = len(line)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((a[k + i], a[k + j], b[k + j], b[k + i]))
        k += n
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _emit(bm, False, **kw)


def leaf(line, width, n=9):
    """The outline of something long and pointed at both ends along a curve:
    (x, z), as wide as `width` at its middle."""
    ps = smooth_line([(x, z, 0) for x, z in line], n)
    left, right = [], []
    for i, p in enumerate(ps):
        d = (ps[min(i + 1, n - 1)] - ps[max(i - 1, 0)]).normalized()
        t = i / (n - 1)
        w = width * 0.5 * math.sin(math.pi * t) ** 0.7
        s = Vector((-d.y, d.x, 0)) * w
        if 0 < i < n - 1:
            left.append(((p + s).x, (p + s).y))
            right.append(((p - s).x, (p - s).y))
    ends = [(ps[0].x, ps[0].y)], [(ps[-1].x, ps[-1].y)]
    return ends[0] + left + ends[1] + right[::-1]


def scroll(c, r0, r1, turns, start, hand=1, n=14, y=0.0):
    """A spiral in the XZ plane, from radius r0 winding in to r1."""
    out = []
    for i in range(n):
        t = i / (n - 1)
        a = math.radians(start) + hand * TAU * turns * t
        r = r0 + (r1 - r0) * t ** 0.8
        out.append((c[0] + r * math.cos(a), y, c[1] + r * math.sin(a)))
    return out


_FONTS = {}
_TALL = {}


def word(text, size, depth, font='NotoSans-Regular.ttf', bold=0.0, **kw):
    """Real lettering, one solid piece, its middle at the origin, in the XZ plane
    reading from -Y. size: how tall its capitals (or its characters) stand."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'assets', 'fonts', font)
    if font not in _FONTS or _FONTS[font] not in bpy.data.fonts.keys():
        _FONTS[font] = bpy.data.fonts.load(os.path.abspath(path)).name
    cu = bpy.data.curves.new('word', 'FONT')
    cu.font = bpy.data.fonts[_FONTS[font]]
    cu.align_x = 'CENTER'
    cu.align_y = 'CENTER'
    cu.resolution_u = 3
    ob = bpy.data.objects.new('word', cu)
    bpy.context.scene.collection.objects.link(ob)
    if font not in _TALL:
        cu.body = '国' if 'SC' in font else 'Н'
        bpy.context.view_layer.update()
        _TALL[font] = ob.dimensions.y
    cu.body = text
    cu.size = size / _TALL[font]
    cu.extrude = depth / 2
    cu.offset = bold * size
    bpy.context.view_layer.update()
    me = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    bm = bmesh.new()
    bm.from_mesh(me)
    ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh_clear()
    bpy.data.objects.remove(ob)
    bmesh.ops.transform(bm, matrix=Matrix.Rotation(math.radians(90), 4, 'X'), verts=bm.verts)
    _emit(bm, False, **kw)


def rough(p, seed):
    """-1 to 1, smooth."""
    return float(_noise(np.array(p, float), seed)) * 2 - 1


@contextmanager
def repainted(of):
    """What is made inside takes the surface of(x, y, z) says at each face's middle."""
    g = S.group
    first = len(g.faces)
    yield
    back = S.m.inverted()
    for i in range(first, len(g.faces)):
        c = Vector((0, 0, 0))
        for v in g.faces[i]:
            c += Vector(g.verts[v])
        g.surf[i] = of(*(back @ (c / len(g.faces[i]))))


def curls(c, size, n, r, seed, front=0.35, low=-0.25, nape=-0.75):
    """Curly hair: balls all over the upper part of a head and down the back of it,
    none on the face."""
    rng = random.Random(seed)
    for i in range(n):
        z = 1 - (i + 0.5) / n * (1 - nape)
        a = i * 2.39996 + rng.random() * 0.5
        q = math.sqrt(max(0.0, 1 - z * z))
        x, y = q * math.cos(a), q * math.sin(a)
        if (y > front and z < 0.62) or (z < low and y > -0.35):
            continue
        k = 0.8 + 0.45 * rng.random()
        blob((r * 2 * k, r * 2 * k, r * 2 * k), (c[0] + x * size[0], c[1] + y * size[1], c[2] + z * size[2]), lumps=0.0, sub=1, rot=(rng.random() * 70, rng.random() * 70, 0))


def features():
    """Eyes, brows and a mouth cut into a face of people.head, which is at its origin."""
    with detail():
        for s in (1, -1):
            box((0.036, 0.014, 0.012), (s * 0.032, 0.079, 0.117), surf_name='soot')
            box((0.046, 0.020, 0.010), (s * 0.033, 0.082, 0.137), rot=(0, s * 8, 0))
            blob((0.030, 0.014, 0.011), (s * 0.032, 0.083, 0.112), lumps=0.0, sub=1)
        box((0.046, 0.014, 0.006), (0, 0.093, 0.046), surf_name='soot')
        blob((0.050, 0.020, 0.014), (0, 0.092, 0.037), lumps=0.0, sub=1)


def shoe(x, y, z, turn, k=1.0):
    """A shoe with its heel at (x, y), pointing ahead turned by `turn` degrees."""
    rows = [(-0.010, 0.024, 0.010, 0.060), (0.010, 0.038, 0.0, 0.092), (0.075, 0.042, 0.0, 0.098), (0.140, 0.046, 0.0, 0.074), (0.200, 0.049, 0.0, 0.058), (0.250, 0.038, 0.0, 0.048), (0.272, 0.018, 0.006, 0.036)]
    with at(x, y, z, 0, 0, turn):
        rings = []
        for yy, w, z0, z1 in rows:
            zc, h = (z0 + z1) / 2, (z1 - z0) / 2
            rings.append([(w * k * math.cos(TAU * (i + 0.5) / 8), yy * k, (zc + h * math.sin(TAU * (i + 0.5) / 8)) * k) for i in range(8)])
        loft(rings)


# ------------------------------------------------------------------ Central Street


def topiary():
    """A tower of clipped turf with an onion dome on it, a ball and a cross on that,
    in a round bed behind a granite kerb (central-1, ref07)."""
    n = 20

    def turf(rows, seed, surf_name='turf', lump=0.018):
        rings = []
        for z, r in rows:
            rings.append([((r + lump * rough((math.cos(TAU * k / n) * r * 5, math.sin(TAU * k / n) * r * 5, z * 5), seed)) * math.cos(TAU * k / n),
                           (r + lump * rough((math.cos(TAU * k / n) * r * 5, math.sin(TAU * k / n) * r * 5, z * 5), seed + 7)) * math.sin(TAU * k / n), z) for k in range(n)])
        loft(rings, surf_name=surf_name)

    with group('body'):
        # The bed: eight granite kerbs under a coping, earth, dwarf shrubs.
        def ring8(r):
            return [(r * math.cos(TAU * (k + 0.5) / 8), r * math.sin(TAU * (k + 0.5) / 8)) for k in range(8)]
        with surf('granite'):
            plan(ring8(1.50), 0.0, 0.38, bevel=0.01)
        with surf('granite_red'):
            rows = []
            for r, z in ((1.60, 0.38), (1.60, 0.47), (1.28, 0.47), (1.28, 0.36)):
                rows.append([(x, y, z) for x, y in ring8(r)])
            loft(rows, smooth=False, caps=(False, False))
            with detail():
                # The joints between the kerbs.
                for k in range(8):
                    a = TAU * (k + 0.5) / 8
                    box((0.40, 0.012, 0.012), (1.44 * math.cos(a), 1.44 * math.sin(a), 0.470), rot=(0, 0, math.degrees(a)), surf_name='soot')
                    box((0.012, 0.012, 0.36), (1.502 * math.cos(a), 1.502 * math.sin(a), 0.18), surf_name='soot')
        with surf('earth'):
            plan(ring8(1.30), 0.30, 0.40)
        for k in range(17):
            a = TAU * k / 17 + 0.2 * rough((k, 0, 0), 3)
            r = 1.03 + 0.07 * rough((k, 5, 0), 3)
            s = 0.34 + 0.06 * rough((k, 9, 0), 3)
            blob((s, s, s * 0.86), (r * math.cos(a), r * math.sin(a), 0.45), lumps=0.20, sub=2, seed=k, surf_name='shrub')
        # The tower, its collar, the neck.
        turf([(0.38, 0.70), (0.62, 0.665), (1.2, 0.625), (1.8, 0.60), (2.30, 0.585), (2.34, 0.50)], 11)
        turf([(2.28, 0.58), (2.34, 0.685), (2.46, 0.715), (2.58, 0.685), (2.64, 0.56)], 12, 'turf_light')
        turf([(2.60, 0.53), (2.84, 0.50), (2.90, 0.46)], 13)
        # The dome, in eight gores of two greens, drawn in to a point.
        prof = [(2.82, 0.40), (2.94, 0.60), (3.12, 0.735), (3.34, 0.785), (3.58, 0.76), (3.80, 0.66), (3.98, 0.50), (4.10, 0.34), (4.20, 0.225), (4.42, 0.14), (4.66, 0.07), (4.74, 0.045)]
        rows = []
        for z, r in prof:
            row = []
            for k in range(24):
                a = TAU * k / 24
                # Each gore swells a little between its seams.
                q = r * (1 + 0.035 * math.sin(math.pi * (k % 3) / 3)) + 0.010 * rough((math.cos(a) * 4, math.sin(a) * 4, z * 5), 21)
                row.append((q * math.cos(a), q * math.sin(a), z))
            rows.append(row)
        with repainted(lambda x, y, z: 'turf' if int((math.atan2(y, x) % TAU) / TAU * 8) % 2 else 'turf_light'):
            loft(rows, surf_name='turf')
        with surf('gold'):
            lathe([(4.70, 0.05), (4.73, 0.10), (4.80, 0.125), (4.87, 0.10), (4.90, 0.04)], sides=10)
            box((0.045, 0.045, 0.86), (0, 0, 5.30))
            box((0.50, 0.045, 0.045), (0, 0, 5.42))
            box((0.24, 0.045, 0.045), (0, 0, 5.58))
            box((0.30, 0.045, 0.045), (0, 0, 5.14), rot=(0, 24, 0))
    settled([(0.95, 0.55, 0.55, 0.9, 0.8, 0.10), (-0.75, 0.75, 0.55, 0.9, 0.8, 0.11), (0.1, -1.05, 0.55, 1.1, 0.6, 0.10), (-1.05, -0.35, 0.55, 0.6, 0.9, 0.09), (0.95, -0.55, 0.55, 0.7, 0.8, 0.08)], 5)


def pushkin():
    """Pushkin before the bookstore: a long coat hanging open, one hand in his
    waistcoat, the other behind him (ref05). He starts where his plinth ends."""
    k = 1.43
    with group('body'), at(0, 0, 1.90), surf('bronze'):
        box((1.12, 1.00, 0.17), (0, 0.02, 0.085), bevel=0.012)
        # The plate on his plinth, which the scene draws (sim::scene::landmarks).
        box((0.78, 0.03, 0.42), (0, 0.825, -0.80), bevel=0.008)
        with detail(), surf('gold'):
            for words, size, z, font in (('А.С. ПУШКИН', 0.088, -0.71, 'NotoSans-Regular.ttf'), ('普希金', 0.140, -0.885, 'NotoSansSC-VF.ttf')):
                with at(0, 0.842, z, 0, 0, 180):
                    word(words, size, 0.012, font=font, bold=0.03)
        with at(0, -0.04, 0.17), scaled(k, k, k):
            f = k  # folds are measured in metres, not in his own size
            # Trousers, wide over the shoes.
            cloth(limb(smooth_line([(-0.088, -0.01, 0.98), (-0.100, 0.0, 0.52), (-0.112, -0.05, 0.075)], 8), [0.112, 0.108, 0.100, 0.090, 0.084, 0.080, 0.084, 0.092], 12), fold=0.009 * f, lam=0.16 * f, gather=[0.8, 0.7, 0.8, 1.0, 1.0, 0.9, 1.4, 1.4])
            cloth(limb(smooth_line([(0.088, 0.0, 0.98), (0.128, 0.085, 0.53), (0.150, 0.085, 0.075)], 8), [0.112, 0.108, 0.100, 0.090, 0.084, 0.080, 0.084, 0.092], 12), fold=0.009 * f, lam=0.16 * f, gather=[0.8, 0.7, 0.8, 1.0, 1.0, 0.9, 1.4, 1.4])
            shoe(-0.112, -0.10, 0.0, 12, 1.05)
            shoe(0.150, 0.03, 0.0, -26, 1.05)
            # The waistcoat and its buttons.
            cloth(people.trunk_rings([(0.90, 0.170, 0.122, 0.125), (1.02, 0.152, 0.116, 0.112), (1.12, 0.150, 0.118, 0.112), (1.24, 0.168, 0.130, 0.125), (1.36, 0.185, 0.130, 0.135), (1.45, 0.130, 0.090, 0.110), (1.50, 0.075, 0.070, 0.080)], 14), fold=0.005 * f, lam=0.06 * f, gather=[1.2, 1.4, 1.3, 1.0, 0.6, 0.5, 0.4])
            with detail():
                for j in range(6):
                    cyl(0.010, 0.012, (0.004, 0.124 + 0.006 * math.sin(j), 1.04 + j * 0.055), 'Y', sides=8)

            def open_coat(z, w, front, back, gap, seed, sway, thick=0.020, n=26):
                """A ring of the coat: from one front edge round the back to the other, and
                back on the inside."""
                out = []
                for i in range(n):
                    t = i / (n - 1)
                    a = math.radians(90 - gap - t * (360 - 2 * gap))
                    wave = sway * (math.sin(11.5 * math.pi * t + seed) + 0.5 * math.sin(19 * math.pi * t + seed * 2))
                    c, s = math.cos(a), math.sin(a)
                    out.append((c * (w + wave), s * ((front if s > 0 else back) + wave), z))
                inner = [(x * (1 - thick / max(w, 0.05)), y * (1 - thick / max(back, 0.05)), zz) for x, y, zz in out]
                return out + inner[::-1]
            cloth([open_coat(*r) for r in (
                (0.36, 0.285, 0.180, 0.300, 34, 0.5, 0.030), (0.48, 0.276, 0.182, 0.282, 33, 0.45, 0.029), (0.66, 0.260, 0.182, 0.254, 32, 0.4, 0.024), (0.86, 0.240, 0.172, 0.216, 31, 0.35, 0.016),
                (1.02, 0.224, 0.166, 0.188, 30, 0.3, 0.010), (1.18, 0.222, 0.168, 0.182, 28, 0.3, 0.006), (1.32, 0.230, 0.162, 0.176, 26, 0.3, 0.003), (1.42, 0.206, 0.134, 0.156, 24, 0.0, 0.0), (1.49, 0.128, 0.100, 0.120, 22, 0.0, 0.0))],
                fold=0.006 * f, lam=0.16 * f, gather=[0.4, 0.4, 0.5, 0.8, 1.4, 1.1, 0.7, 0.5, 0.4])
            # The broad collar, turned down, running into the lapels.
            for s in (1, -1):
                cloth(limb(smooth_line([(0, -0.112, 1.535), (s * 0.100, -0.050, 1.540), (s * 0.118, 0.085, 1.465), (s * 0.085, 0.172, 1.330), (s * 0.095, 0.182, 1.160), (s * 0.110, 0.180, 1.02)], 9),
                           [(0.056, 0.022), (0.054, 0.024), (0.052, 0.024), (0.052, 0.020), (0.056, 0.018), (0.054, 0.017), (0.046, 0.016), (0.036, 0.014), (0.020, 0.010)], 8, up=(0.2 * s, 1, 0.3)), fold=0.004 * f, lam=0.05 * f)
            # His right arm bends to the chest, the left goes behind his back.
            thick = [0.050, 0.094, 0.104, 0.098, 0.090, 0.086, 0.088, 0.080, 0.070, 0.062, 0.054]
            bunch = [0.2, 0.4, 0.7, 0.8, 1.0, 1.4, 1.8, 1.6, 1.1, 0.9, 0.9]
            cloth(limb(smooth_line([(0.070, 0.000, 1.452), (0.200, -0.005, 1.405), (0.278, -0.010, 1.27), (0.305, 0.030, 1.125), (0.205, 0.160, 1.135), (0.080, 0.178, 1.205)], 11), thick, 10), fold=0.010 * f, lam=0.15 * f, gather=bunch)
            cloth(limb(smooth_line([(-0.070, -0.010, 1.452), (-0.200, -0.015, 1.405), (-0.285, -0.050, 1.27), (-0.318, -0.110, 1.110), (-0.205, -0.232, 1.010), (-0.060, -0.262, 1.000)], 11), thick, 10), fold=0.010 * f, lam=0.15 * f, gather=bunch)
            # The hand in the waistcoat, and the one that holds the top hat behind him.
            blob((0.085, 0.060, 0.062), (0.052, 0.168, 1.222), lumps=0.1, sub=2, seed=3)
            blob((0.085, 0.060, 0.070), (-0.030, -0.268, 0.998), lumps=0.1, sub=2, seed=4)
            with at(0.045, -0.300, 0.930, 74, 0, 14):
                lathe([(0.0, 0.150), (0.010, 0.152), (0.014, 0.088), (0.120, 0.092), (0.126, 0.080)], sides=14)
            # The bow at his throat.
            for s in (1, -1):
                blob((0.072, 0.030, 0.044), (s * 0.034, 0.098, 1.488), lumps=0.06, sub=2, rot=(0, s * 14, -s * 20))
            # The head, turned a little to his right and bowed.
            with at(0, 0.008, 1.560, -7, 0, -22):
                with at(0, 0, -1.585):
                    people.head('bronze', eyes=False)
                features()
                # A shock of curls.
                blob((0.168, 0.186, 0.130), (0, -0.022, 0.180), lumps=0.06, sub=2, seed=8)
                blob((0.160, 0.110, 0.170), (0, -0.066, 0.090), lumps=0.06, sub=2, seed=9)
                curls((0, -0.020, 0.150), (0.088, 0.100, 0.100), 58, 0.026, 5, low=-0.55, nape=-0.8)
                # Whiskers down to the jaw.
                for s in (1, -1):
                    blob((0.040, 0.060, 0.125), (s * 0.068, 0.026, 0.066), lumps=0.14, sub=2, seed=20, rot=(-16, 0, 0))
                    with detail():
                        for j in range(7):
                            blob((0.026, 0.030, 0.026), (s * (0.084 - 0.003 * j), 0.014 + 0.006 * j, 0.115 - 0.018 * j), lumps=0.2, sub=1, seed=30 + j)


# ------------------------------------------------------------------ the red bag


def walker(seed, bag, tail, k=1.0):
    """A girl out shopping, in mid-stride, facing +Y (central-2)."""
    f = k
    with scaled(k, k, k):
        for s, knee, foot, lift, tip in ((1, 0.13, 0.17, 0.0, 0), (-1, -0.01, -0.24, 0.035, -24)):
            loft(limb(smooth_line([(s * 0.070, 0.0, 0.88), (s * 0.074, knee, 0.50), (s * 0.070, foot + 0.02, 0.07 + lift)], 6), [0.080, 0.066, 0.052, 0.050, 0.040, 0.032], 8))
            with at(s * 0.070, foot - 0.03, lift, tip, 0, -s * 6):
                shoe(0, 0, 0, 0, 0.86)
        cloth(people.trunk_rings([(0.66, 0.205, 0.165, 0.175), (0.78, 0.190, 0.148, 0.160), (0.90, 0.170, 0.128, 0.145), (1.03, 0.130, 0.100, 0.105), (1.17, 0.145, 0.118, 0.108), (1.30, 0.158, 0.118, 0.112), (1.40, 0.140, 0.080, 0.095), (1.47, 0.055, 0.050, 0.055)], 12), fold=0.006 * f, lam=0.10 * f, gather=[1.2, 1.2, 1.0, 1.4, 0.8, 0.6, 0.4, 0.2], drape=(7, 0.014 * f, 3.5), fine=0.010)
        for s in (1, -1):
            if s == bag:
                path = [(s * 0.06, 0, 1.425), (s * 0.150, 0.0, 1.395), (s * 0.205, -0.02, 1.15), (s * 0.215, 0.05, 0.92)]
            else:
                path = [(s * 0.06, 0, 1.425), (s * 0.150, 0.0, 1.395), (s * 0.235, -0.06, 1.17), (s * 0.130, 0.115, 1.20)]
            loft(limb(smooth_line(path, 7), [0.036, 0.048, 0.046, 0.040, 0.037, 0.032, 0.026], 7))
            e = path[-1]
            blob((0.062, 0.070, 0.085), (e[0], e[1], e[2] - 0.035), lumps=0.1, sub=1, seed=seed)
        s = bag
        box((0.11, 0.31, 0.33), (s * 0.222, 0.055, 0.585), bevel=0.006, taper=(1.1, 1.05))
        for x in (0.185, 0.258):
            tube([(s * x, -0.02, 0.75), (s * 0.222, 0.03, 0.885), (s * 0.222, 0.08, 0.885), (s * x, 0.13, 0.75)], 0.008, sides=4)
        with at(0, 0.004, 1.545, -4, 0, seed * 13 % 30 - 12), scaled(0.93, 0.93, 0.95):
            with at(0, 0, -1.585):
                people.head('bronze', eyes=False)
            features()
            blob((0.172, 0.200, 0.170), (0, -0.026, 0.170), lumps=0.07, sub=2, seed=seed)
            blob((0.160, 0.110, 0.200), (0, -0.066, 0.085), lumps=0.07, sub=2, seed=seed + 1)
            if tail:
                loft(limb([(0, -0.10, 0.19), (0, -0.165, 0.17), (0.01, -0.175, 0.05), (0.02, -0.150, -0.08)], [0.030, 0.042, 0.038, 0.012], 7))
            else:
                blob((0.185, 0.130, 0.170), (0, -0.060, 0.030), lumps=0.10, sub=2, seed=seed + 2)


def traveller():
    """Someone resting at the end of a bench among the luggage, facing +Y (central-2)."""
    # The bench: a slab on one post.
    box((0.44, 1.02, 0.06), (0, -0.34, 0.455), bevel=0.008)
    box((0.10, 0.10, 0.43), (0, -0.40, 0.215))
    for s in (1, -1):
        cloth(limb(smooth_line([(s * 0.085, -0.10, 0.575), (s * 0.115, 0.34, 0.585), (s * 0.120, 0.46, 0.52), (s * 0.130, 0.62, 0.30), (s * 0.135, 0.78, 0.075)], 9), [0.098, 0.098, 0.090, 0.082, 0.080, 0.074, 0.070, 0.068, 0.070], 9), fold=0.008, lam=0.10, gather=[0.8, 0.8, 1.0, 1.4, 1.6, 1.1, 1.0, 1.2, 1.4], fine=0.010)
        shoe(s * 0.138, 0.73, 0.0, -s * 9, 1.04)
    with at(0, -0.10, 0.50, -9, 0, 0), at(0, 0, -0.95):
        cloth(people.trunk_rings([(0.88, 0.205, 0.160, 0.165), (0.98, 0.195, 0.160, 0.150), (1.10, 0.185, 0.145, 0.140), (1.24, 0.200, 0.145, 0.150), (1.36, 0.205, 0.130, 0.150), (1.44, 0.150, 0.095, 0.125), (1.50, 0.080, 0.075, 0.085)], 14), fold=0.008, lam=0.12, gather=[1.5, 1.5, 1.2, 0.8, 0.6, 0.5, 0.4], fine=0.010)
        for s in (1, -1):
            cloth(limb(smooth_line([(s * 0.07, 0, 1.452), (s * 0.195, -0.005, 1.405), (s * 0.275, 0.03, 1.18), (s * 0.200, 0.26, 1.085), (s * 0.085, 0.36, 1.105)], 9), [0.045, 0.085, 0.092, 0.080, 0.076, 0.070, 0.060, 0.052, 0.044], 9), fold=0.008, lam=0.10, gather=[0.2, 0.6, 0.8, 1.0, 1.6, 1.5, 1.0, 0.8, 0.8], fine=0.010)
        blob((0.15, 0.085, 0.07), (0, 0.385, 1.11), lumps=0.12, sub=2, seed=3)
        with at(0, 0.02, 1.545, -24, 0, 0), at(0, 0, -1.585):
            people.head('bronze', eyes=False)
            with at(0, 0, 1.585):
                features()
                # A peaked cap over short hair.
                blob((0.176, 0.212, 0.150), (0, -0.016, 0.170), lumps=0.04, sub=2, seed=6)
                blob((0.160, 0.130, 0.160), (0, -0.056, 0.085), lumps=0.07, sub=2, seed=7)
                plan([(-0.074, 0.060), (-0.060, 0.125), (0.0, 0.150), (0.060, 0.125), (0.074, 0.060)], 0.142, 0.156)
    # A rucksack on the bench, cases beside it.
    pillow((0.32, 0.24, 0.42), (0.02, -0.62, 0.69), (6, 0, 8), puff=0.5)
    pillow((0.24, 0.10, 0.20), (0.02, -0.76, 0.62), (6, 0, 8), puff=0.6)
    for x, y, w, d, h, turn in ((0.42, -0.62, 0.44, 0.26, 0.60, 12), (-0.40, -0.10, 0.28, 0.20, 0.42, -8), (0.40, 0.06, 0.34, 0.22, 0.34, 20)):
        with at(x, y, 0, 0, 0, turn):
            box((w, d, h), (0, 0, h / 2 + 0.03), bevel=0.028)
            tube([(-w * 0.2, 0, h), (-w * 0.2, 0, h + 0.10), (w * 0.2, 0, h + 0.10), (w * 0.2, 0, h)], 0.011, sides=4)
            with detail():
                for j in range(5):
                    box((w * 1.01, d * 1.02, 0.010), (0, 0, h * (0.2 + 0.15 * j)), surf_name='soot')


def bag():
    """The shopping bag cut out of red steel plate, its cord handles, and the bronze
    people round it (central-1, central-2, ref08). The street runs along Y."""
    W, D, H = 0.95, 0.36, 2.25
    # The cuts, read off the photograph: long leaves sweeping up from the foot.
    cuts = [
        leaf([(-0.60, 2.18), (-0.585, 1.85), (-0.50, 1.52)], 0.055),
        leaf([(-0.87, 1.60), (-0.70, 1.10), (-0.42, 0.78), (-0.10, 0.52)], 0.130, 11),
        leaf([(-0.74, 1.95), (-0.66, 1.45), (-0.42, 1.10), (-0.20, 0.92)], 0.075, 9),
        leaf([(-0.23, 2.15), (-0.10, 1.75), (0.04, 1.40), (0.06, 1.02), (0.10, 0.66)], 0.140, 11),
        leaf([(0.03, 2.16), (0.07, 1.98), (0.05, 1.80)], 0.090),
        leaf([(0.22, 1.95), (0.36, 1.45), (0.33, 1.02), (0.22, 0.70)], 0.120, 10),
        leaf([(-0.18, 1.12), (-0.04, 1.28), (0.02, 1.42)], 0.060),
        leaf([(0.12, 1.30), (0.22, 1.18), (0.27, 1.02)], 0.050),
        leaf([(0.36, 0.20), (0.44, 0.50), (0.60, 0.72), (0.78, 0.86)], 0.095, 9),
        leaf([(0.60, 0.14), (0.60, 0.38), (0.70, 0.56), (0.82, 0.64)], 0.080, 8),
        leaf([(-0.62, 0.18), (-0.56, 0.42), (-0.40, 0.56)], 0.070),
        leaf([(-0.34, 0.16), (-0.22, 0.32), (0.02, 0.44), (0.16, 0.56)], 0.075, 9),
        leaf([(0.06, 0.14), (0.14, 0.30), (0.26, 0.40)], 0.060),
        leaf([(-0.84, 0.98), (-0.72, 0.72), (-0.70, 0.46)], 0.070),
    ]
    outline = [(-W, 0.03), (W, 0.03), (W, H), (-W, H)]
    t = 0.022
    with group('body'):
        with surf('bag_red'):
            for s in (1, -1):
                pierced(outline, cuts, s * D - t, s * D + t)
                box((t * 2, D * 2 - t * 2, H - 0.03), (s * (W - t), 0, (H + 0.03) / 2))
            box((W * 2 - 0.05, D * 2 - 0.05, 0.05), (0, 0, 0.055))
            # A folded rim round its mouth.
            for s in (1, -1):
                box((W * 2 + 0.03, 0.065, 0.075), (0, s * D, H - 0.036))
                box((0.065, D * 2 - 0.04, 0.075), (s * (W - 0.012), 0, H - 0.036))
                # The handle, two cords twisted together.
                line = [(-0.52, s * D, H - 0.03), (-0.54, s * (D - 0.02), H + 0.42), (-0.36, s * (D - 0.05), H + 0.86), (0.0, s * (D - 0.07), H + 1.04), (0.36, s * (D - 0.05), H + 0.86), (0.54, s * (D - 0.02), H + 0.42), (0.52, s * D, H - 0.03)]
                ps = smooth_line(line, 19)
                for j in (0, 1):
                    tube([(p.x + 0.020 * math.cos(math.pi * (i * 0.5 + j)), p.y + 0.020 * math.sin(math.pi * (i * 0.5 + j)), p.z) for i, p in enumerate(ps)], 0.021, sides=5)
        with surf('bronze'):
            with at(1.98, 0.22, 0, 0, 0, 64):
                traveller()
            with at(-1.95, -0.50, 0, 0, 0, 10):
                walker(41, 1, True)
            with at(-2.36, -0.40, 0, 0, 0, -6):
                walker(52, -1, False, 1.03)
    settled([(0.0, 0.0, 0.10, 1.5, 0.5, 0.10), (2.0, 0.55, 0.50, 0.3, 0.5, 0.05)], 6)


# ------------------------------------------------------------------ the Mother


def ring_of(deg, table, col):
    """A value at an angle out of a table of (degrees, ...), going round."""
    ks = [r[0] for r in table] + [table[0][0] + 360]
    vs = [r[col] for r in table] + [table[0][col]]
    d = deg % 360
    i = max(j for j in range(len(ks) - 1) if ks[j] <= d)
    f = (d - ks[i]) / (ks[i + 1] - ks[i])
    f = f * f * (3 - 2 * f)
    return vs[i] + (vs[i + 1] - vs[i]) * f


def pleated(rows, n, deep, many, seed):
    """trunk_rings with folds in them: rows as there, deep[i] metres at each."""
    out = []
    for (r, d) in zip(rows, deep):
        ring = []
        for k, (x, y, z) in enumerate(people.trunk_rings([r], n)[0]):
            a = math.atan2(y, x)
            w = d * (math.sin(many * a + seed) + 0.5 * math.sin((many * 2 - 3) * a + seed * 1.7))
            l = max(math.hypot(x, y), 1e-6)
            ring.append((x + x / l * w, y + y / l * w, z))
        out.append(ring)
    return out


def mother():
    """The Mother by the river: a woman in a wind-blown skirt holding up a child with
    wings (mother). By the shadows in the photograph, taken at half past nine on an
    August morning, she faces south, the town. She starts where her plinth ends."""
    with group('body'), at(0, 0, 9.22), surf('bronze_green'):
        box((2.30, 1.90, 0.16), (0, 0, 0.08), bevel=0.02)
        with at(0, 0, 0.15):
            # The skirt: from the waist to a hem that the wind lifts on her left.
            hem = [(0, 1.08, 0.00, 0.50), (45, 0.84, 0.60, 0.40), (90, 0.16, 0.80, 0.32), (135, -0.86, 0.64, 0.62), (170, -1.46, 0.22, 1.08), (195, -1.44, -0.14, 1.18), (225, -0.96, -0.68, 0.74), (270, 0.02, -0.90, 0.24), (315, 0.80, -0.66, 0.36)]
            n = 64
            rings = []
            for j in range(18):
                u = 1 - j / 17
                s = u ** 0.92
                ring = []
                for k in range(n):
                    d = 360 * k / n
                    a = math.radians(d)
                    c, q = math.cos(a), math.sin(a)
                    x = 0.50 * c * (1 - s) + ring_of(d, hem, 1) * s
                    y = 0.37 * q * (1 - s) + ring_of(d, hem, 2) * s
                    hip = 0.19 * math.exp(-((u - 0.21) / 0.13) ** 2)
                    # The folds start at her right hip and run down to the left: round
                    # crests, sharp hollows, no two alike.
                    deep = 0.75 + 0.45 * rough((c * 1.3, q * 1.3, 0.4), 31)
                    fold = u ** 0.9 * deep * (0.25 * (abs(math.cos(4.5 * (a - 1.05 * u) + 0.3)) ** 0.75 - 0.68) + 0.07 * (abs(math.cos(9.5 * (a - 0.85 * u) + 1.1)) - 0.6))
                    # Her right knee comes forward under the cloth.
                    leg = 0.17 * math.exp(-((a - math.radians(64)) / 0.34) ** 2) * math.exp(-((u - 0.55) / 0.30) ** 2)
                    out = hip + fold + leg
                    ring.append((x + out * c, y + out * q, 3.62 * (1 - u) + ring_of(d, hem, 3) * u))
                rings.append(ring)
            cloth(rings, fold=0.012, lam=0.40, gather=[0.6] * 9 + [0.9] * 5 + [1.2] * 4, fine=0.020)
            # What shows under it: the petticoat's hem and her feet.
            cloth(pleated([(0.02, 0.66, 0.46, 0.52), (0.50, 0.62, 0.46, 0.50), (1.00, 0.58, 0.44, 0.46), (1.50, 0.50, 0.40, 0.42)], 30, [0.055, 0.05, 0.04, 0.02], 9, 0.7), fold=0.02, lam=0.4, fine=0.022)
            shoe(0.36, 0.32, 0.0, -14, 2.5)
            shoe(-0.22, 0.12, 0.0, 10, 2.5)
            # The skirt of her blouse, the belt, the blouse.
            cloth(pleated([(2.94, 0.80, 0.62, 0.57), (3.10, 0.75, 0.58, 0.53), (3.30, 0.62, 0.48, 0.45), (3.46, 0.50, 0.385, 0.36), (3.54, 0.465, 0.355, 0.335)], 36, [0.060, 0.050, 0.028, 0.008, 0.0], 12, 1.1), fold=0.010, lam=0.24, fine=0.016)
            loft(people.trunk_rings([(3.50, 0.460, 0.350, 0.330, 2.1), (3.52, 0.492, 0.378, 0.356, 2.1), (3.68, 0.492, 0.378, 0.356, 2.1), (3.70, 0.460, 0.350, 0.330, 2.1)], 24))
            cloth(pleated([(3.70, 0.585, 0.450, 0.42), (3.86, 0.585, 0.470, 0.42), (4.12, 0.545, 0.500, 0.385), (4.40, 0.540, 0.560, 0.365), (4.64, 0.555, 0.490, 0.355), (4.84, 0.540, 0.350, 0.325), (4.98, 0.380, 0.250, 0.275), (5.06, 0.200, 0.170, 0.190)], 36, [0.055, 0.046, 0.026, 0.010, 0.006, 0.004, 0.0, 0.0], 11, 2.0), fold=0.012, lam=0.26, gather=[0.9, 1.0, 1.2, 0.6, 0.7, 0.6, 0.4, 0.2], fine=0.016)
            for s in (1, -1):
                # The open collar.
                loft(limb(smooth_line([(0, -0.21, 5.14), (s * 0.20, -0.10, 5.14), (s * 0.235, 0.12, 5.00), (s * 0.13, 0.33, 4.80), (s * 0.02, 0.445, 4.62)], 8), [(0.085, 0.030), (0.085, 0.032), (0.090, 0.032), (0.100, 0.030), (0.105, 0.028), (0.095, 0.026), (0.065, 0.024), (0.020, 0.014)], 8, up=(0.2 * s, 1, 0.5)))
                # The arms go straight up to the child.
                loft(limb(smooth_line([(s * 0.34, -0.02, 4.86), (s * 0.53, 0.00, 5.08), (s * 0.65, 0.04, 5.54), (s * 0.52, 0.07, 5.94), (s * 0.27, 0.10, 6.34)], 10), [0.150, 0.185, 0.182, 0.165, 0.150, 0.146, 0.140, 0.124, 0.106, 0.092], 10))
                loft(limb([(s * 0.28, 0.10, 6.30), (s * 0.235, 0.115, 6.44), (s * 0.185, 0.14, 6.58), (s * 0.130, 0.165, 6.66)], [(0.060, 0.092), (0.052, 0.105), (0.042, 0.095), (0.022, 0.045)], 8))
            # Her cape, open in front: it hangs on one side, the wind has the other.
            low = [(0, 1.00, -0.02, 3.66), (40, 0.66, 0.44, 3.98), (90, 0.10, 0.60, 4.1), (140, -0.66, 0.44, 4.02), (178, -1.50, -0.06, 4.02), (212, -1.14, -0.44, 4.06), (270, -0.04, -0.62, 3.92), (318, 0.72, -0.50, 3.74)]
            high = [(0, 0.54, -0.02, 5.00), (40, 0.36, 0.21, 4.96), (90, 0.0, 0.30, 4.9), (140, -0.36, 0.21, 4.96), (178, -0.54, -0.02, 5.00), (212, -0.36, -0.19, 5.04), (270, 0.0, -0.27, 5.06), (318, 0.36, -0.19, 5.04)]
            rings = []
            for j in range(9):
                u = 1 - j / 8
                outer = []
                for k in range(34):
                    d = 38 - (256 * k / 33)
                    a = math.radians(d)
                    c, q = math.cos(a), math.sin(a)
                    s = u ** 0.85
                    swell = 0.10 * math.sin(math.pi * u) * abs(c)
                    fold = u ** 0.9 * (0.115 * (abs(math.cos(6.5 * a + 0.9 * u + 0.5)) ** 0.75 - 0.66))
                    x, y, z = ((ring_of(d, high, i) * (1 - s) + ring_of(d, low, i) * s) for i in (1, 2, 3))
                    outer.append((x + (swell + fold) * c, y + (swell + fold) * q, z))
                back = [(x * (1 - 0.034 / max(0.3, math.hypot(x, y))), y * (1 - 0.034 / max(0.3, math.hypot(x, y))), z) for x, y, z in outer]
                rings.append(outer + back[::-1])
            cloth(rings, fold=0.010, lam=0.26, gather=[0.8, 0.8, 0.9, 1.0, 1.0, 1.0, 0.8, 0.5, 0.3], fine=0.018)
            # Her head, and the wind in her hair.
            k = 2.5
            with at(0, 0.05, 5.16 - 1.555 * k, 0, 0, 0), scaled(k, k, k):
                people.head('bronze_green', eyes=False)
                with at(0, 0, 1.585):
                    features()
                    blob((0.178, 0.200, 0.150), (-0.006, -0.030, 0.178), lumps=0.10, sub=2, seed=12)
                    blob((0.190, 0.130, 0.200), (-0.016, -0.060, 0.090), lumps=0.12, sub=2, seed=13)
                    curls((-0.010, -0.026, 0.145), (0.092, 0.104, 0.104), 44, 0.030, 9, front=0.30, low=-0.60, nape=-0.8)
                    for j, (x, y, z) in enumerate(((-0.115, -0.05, 0.16), (-0.130, -0.07, 0.10), (-0.120, -0.06, 0.04), (-0.145, -0.09, 0.13))):
                        blob((0.070, 0.055, 0.050), (x, y, z), lumps=0.03, sub=1, seed=60 + j)
            # The child.
            loft(limb([(0, 0.05, 6.40), (0, 0.045, 6.54), (0, 0.02, 6.74), (0, -0.01, 6.94), (0, -0.01, 7.06), (0, 0, 7.14)], [(0.10, 0.09), (0.180, 0.155), (0.180, 0.150), (0.185, 0.130), (0.170, 0.105), (0.065, 0.065)], 12))
            blob((0.300, 0.330, 0.350), (0, 0.020, 7.31), lumps=0.02, sub=3)
            blob((0.200, 0.230, 0.130), (0.015, -0.010, 7.46), lumps=0.16, sub=2, seed=2)
            with at(0, 0.020, 7.31), detail():
                for s in (1, -1):
                    box((0.060, 0.030, 0.018), (s * 0.062, 0.150, 0.030), surf_name='soot')
                box((0.070, 0.030, 0.010), (0, 0.150, -0.085), surf_name='soot')
                blob((0.045, 0.050, 0.045), (0, 0.172, -0.020), lumps=0.0, sub=2)
            for s in (1, -1):
                loft(limb(smooth_line([(s * 0.085, 0.07, 6.50), (s * 0.130, 0.31, 6.66), (s * 0.100, 0.31, 6.40), (s * 0.075, 0.33, 6.22)], 8), [0.105, 0.104, 0.094, 0.086, 0.076, 0.064, 0.052, 0.044], 8))
                blob((0.090, 0.170, 0.065), (s * 0.072, 0.385, 6.185), lumps=0.05, sub=2)
                loft(limb(smooth_line([(s * 0.14, -0.01, 7.02), (s * 0.31, 0.0, 7.13), (s * 0.52, -0.02, 7.39)], 6), [0.060, 0.064, 0.056, 0.050, 0.044, 0.034], 7))
                blob((0.085, 0.070, 0.080), (s * 0.545, -0.02, 7.42), lumps=0.1, sub=1, seed=4)

                # The wing: one plate, its feathers cut at the edge and carved on both faces.
                lead = smooth_line([(0.07, 6.92, 0), (0.24, 7.20, 0), (0.46, 7.47, 0), (0.74, 7.62, 0), (1.14, 7.66, 0)], 10)
                tips = smooth_line([(1.16, 7.52, 0), (1.08, 7.22, 0), (0.92, 6.96, 0), (0.70, 6.74, 0), (0.48, 6.62, 0), (0.28, 6.60, 0)], 9)
                line = [(p.x, p.y) for p in lead]
                for i, p in enumerate(tips):
                    line.append((p.x, p.y))
                    if i + 1 < len(tips):
                        m = (p + tips[i + 1]) / 2
                        line.append((m.x + (0.22 - m.x) * 0.16, m.y + (7.12 - m.y) * 0.16))
                line.append((0.10, 6.76))
                sweep = lambda x, y, z: (s * x, y - 0.06 - 0.16 * x * x + 0.05 * math.sin(math.pi * min(1.0, x)), z)
                pierced(line, [], -0.035, 0.035, to=sweep)
                with detail():
                    for y in (-0.040, 0.040):
                        for i, p in enumerate(tips):
                            q = lead[min(len(lead) - 1, 1 + int((1 - i / (len(tips) - 1)) * 8))]
                            for off, r in ((0.0, 0.014), (0.028, 0.026)):
                                tube([sweep(q.x + (p.x - q.x) * t + off * (1 - t * 0.6), y, q.y + (p.y - q.y) * t) for t in (0.05, 0.35, 0.65, 0.97)], r, sides=5)
                        # The small feathers along its front edge.
                        for i in range(16):
                            t = i / 15
                            q = lead[int(t * 9)]
                            blob((0.13, 0.030, 0.085), sweep(q.x + 0.02, y * 1.05, q.y - 0.075 - 0.05 * (i % 2)), lumps=0.1, sub=2, seed=i, rot=(0, 40 - 50 * t, 0))
                tube([sweep(p.x, 0.0, p.y) for p in lead], [0.055, 0.060, 0.060, 0.056, 0.052, 0.046, 0.040, 0.034, 0.028, 0.018], sides=7)
    # What is written on her plinth, which the scene draws (sim::scene::landmarks).
    with group('body'), surf('bronze_green'):
        for c, z in (('母', 6.35), ('亲', 4.15)):
            with at(0, 1.512, z, 0, 0, 180):
                word(c, 1.60, 0.05, font='NotoSansSC-VF.ttf', bold=0.034)
    # The lamps that light her from the corners of the plinth.
    with group('body'), surf('white'):
        for x in (-1.02, 1.02):
            box((0.26, 0.16, 0.18), (x, 0.86, 9.47), bevel=0.02, rot=(38, 0, 0))


# ------------------------------------------------------------------ the goods street


def at_photo(x, z):
    """A place on goods-street, in metres: the arch stands 11.5 m from foot to foot."""
    return (x - 868) / 111, (1150 - z) / 111


def through(pts, n):
    return [tuple(p[:2]) for p in smooth_line([(*at_photo(x, z), 0) for x, z in pts], n)]


def goods_arch():
    """The arch over the Russian goods street, all leaves and tendrils in painted
    iron: a broad leg with a round board, a flat band with the name of the street, a
    column of twisted stems that runs out into a spire (goods-street, ref10)."""
    m = at_photo
    with group('body'), surf('teal'):
        # The broad leg, the band and the rib over it: one plate, cut through.
        edge = through([(108, 1104), (100, 1010), (80, 910), (78, 840), (88, 770), (100, 728)], 9)
        edge += through([(100, 728), (140, 752), (190, 764), (240, 756), (278, 722), (298, 668), (296, 612), (276, 566), (244, 532), (212, 520)], 14)[1:]
        edge += through([(212, 520), (238, 504), (266, 468), (290, 436), (298, 412), (286, 392)], 7)[1:]
        edge += through([(286, 392), (340, 356), (400, 321), (465, 294), (535, 276), (610, 267), (680, 268), (750, 279), (820, 298), (886, 300)], 15)[1:]
        edge += through([(892, 312), (960, 330), (1040, 358), (1120, 393), (1200, 435), (1280, 474), (1360, 502), (1440, 520), (1492, 530)], 12)
        edge += through([(1492, 566), (1420, 553), (1340, 541), (1270, 526), (1200, 500), (1130, 464), (1060, 432), (980, 407), (900, 391), (820, 382), (740, 382), (650, 390), (560, 409), (480, 438), (420, 470), (384, 504), (366, 540)], 22)
        edge += through([(366, 540), (364, 620), (352, 676), (326, 722), (288, 772), (256, 812), (238, 850), (234, 890), (242, 935), (262, 985), (280, 1040), (288, 1104)], 16)[1:]
        holes = []
        # The lattice between the rib and the band: slanted cells.
        rib = lambda x: np.interp(x, [300, 345, 400, 465, 535, 610, 680, 750, 820, 886], [398, 368, 337, 310, 292, 283, 284, 294, 306, 312])
        band = lambda x: np.interp(x, [300, 345, 400, 465, 535, 610, 680, 750, 820, 886], [420, 402, 384, 356, 334, 318, 310, 306, 307, 312])
        xs = [352, 398, 452, 506, 562, 618, 672, 722]
        for i, (a, b) in enumerate(zip(xs, xs[1:])):
            lean = 16 if i % 2 else -8
            top, low = rib, band
            cell = [(a + 8 + lean, top(a + 8 + lean) + 5), ((a + b) / 2 + lean, top((a + b) / 2 + lean) + 2), (b - 6 + lean, top(b - 6 + lean) + 5), (b - 9, low(b - 9) - 5), ((a + b) / 2, low((a + b) / 2) - 9), (a + 5, low(a + 5) - 5)]
            holes.append([m(x, z) for x, z in cell])
        # The shell at the shoulder.
        for k in range(5):
            a = math.radians(38 + 26 * k)
            c, s = math.cos(a), math.sin(a)
            holes.append(leaf([m(302 + 20 * c, 540 - 20 * s), m(302 + 62 * c, 540 - (58 if k != 2 else 66) * s)], 0.115, 6))
        # Drops down the limb, bubbles in the hip.
        for x, z, w, h in ((338, 566, 8, 13), (322, 588, 7, 11), (344, 606, 8, 14), (326, 628, 8, 12), (342, 652, 8, 13), (320, 672, 8, 12), (318, 706, 10, 12), (296, 734, 9, 9),
                           (118, 776, 8, 11), (142, 790, 10, 12), (172, 796, 10, 10), (204, 790, 11, 10), (236, 776, 11, 11), (262, 758, 9, 8), (106, 812, 8, 13), (132, 826, 9, 13), (162, 830, 9, 12), (194, 824, 10, 12), (104, 856, 8, 14), (214, 822, 6, 8)):
            holes.append([m(x + w * math.cos(TAU * k / 7 + z), z + h * math.sin(TAU * k / 7 + z)) for k in range(7)])
        # Tall flames between the stems of the foot.
        for line, w in (([(120, 1086), (112, 980), (122, 900), (140, 862)], 0.20), ([(158, 1086), (150, 1000), (150, 920), (172, 856)], 0.22), ([(196, 1086), (190, 1010), (188, 930), (206, 866)], 0.21), ([(234, 1086), (224, 1020), (214, 960), (220, 900)], 0.18), ([(262, 1086), (254, 1040), (244, 1000)], 0.11)):
            holes.append(leaf([m(x, z) for x, z in line], w, 9))
        pierced(edge, holes, -0.17, 0.17)
        # Raised edges along the stems and the band: only in the picture.
        with detail():
            for line, r in (((([(80, 910), (78, 840), (88, 770)]), 0.03)), ([(290, 396), (400, 329), (535, 284), (680, 276), (820, 303)], 0.035), ([(440, 378), (560, 340), (680, 318), (800, 316), (930, 333), (1080, 384), (1230, 458), (1360, 512)], 0.028), ([(430, 460), (560, 402), (680, 381), (800, 375), (930, 388), (1080, 432), (1230, 506), (1360, 538)], 0.028), ([(352, 540), (350, 640), (320, 712), (262, 788)], 0.028), ([(236, 890), (250, 950), (278, 1060)], 0.03), ([(90, 910), (112, 1030), (118, 1100)], 0.03)):
                for y in (-0.172, 0.172):
                    tube([(x, y, z) for x, z in through(line, 14)], r, sides=5)
        # The name of the street, on both faces of the band.
        text = 'Улица российских товаров'
        mid = [(436, 420), (520, 388), (620, 360), (720, 348), (820, 346), (920, 358), (1020, 382), (1120, 420)]
        path = smooth_line([(*at_photo(x, z), 0) for x, z in mid], 120)
        run = [0.0]
        for a, b in zip(path, path[1:]):
            run.append(run[-1] + (b - a).length)
        # How wide the letters are, against one another.
        wide = [0.42 if c == ' ' else 1.18 if c in 'шщюмжУ' else 0.92 if c in 'ртвсзг' else 1.0 for c in text]
        with detail(), surf('silver'):
            for face in (1, -1):
                at_s = 0.0
                for c, w in zip(text, wide):
                    s = (at_s + w / 2) / sum(wide) * run[-1]
                    at_s += w
                    if c == ' ':
                        continue
                    if face < 0:
                        s = run[-1] - s
                    i = min(len(path) - 2, next((j for j in range(len(run)) if run[j] >= s), len(run) - 1))
                    d = path[i + 1] - path[i]
                    turn = math.degrees(math.atan2(d.y, d.x))
                    if face > 0:
                        with at(path[i].x, -0.178, path[i].y, 0, -turn, 0):
                            word(c, 0.36, 0.03, bold=0.012)
                    else:
                        with at(path[i].x, 0.178, path[i].y, 0, turn, 180):
                            word(c, 0.36, 0.03, bold=0.012)
        # The board in the crook of the leg.
        c = m(192, 645)
        with at(c[0], 0, c[1]):
            shield = []
            for k in range(32):
                a = TAU * k / 32
                r = 0.80 + 0.05 * math.cos(8 * a) + (0.10 if k in (8,) else 0.0)
                shield.append((r * math.cos(a), r * 0.98 * math.sin(a)))
            with surf('board_iron'):
                pierced(shield, [], -0.045, 0.045)
            for y, turn in ((-0.050, 0), (0.050, 180)):
                with detail(), surf('gold'), at(0, y, 0, 0, 0, turn):
                    with at(0, 0, 0.20):
                        word('俄罗斯', 0.33, 0.02, font='NotoSansSC-VF.ttf', bold=0.03)
                    with at(0, 0, -0.22):
                        word('商品街', 0.33, 0.02, font='NotoSansSC-VF.ttf', bold=0.03)
                    with at(0, 0, -0.55):
                        word('Russian Goods Street', 0.062, 0.02)
            for x, z in ((0.72, 0.36), (0.78, -0.30), (0.20, -0.78), (-0.5, -0.64)):
                tube([(x, 0, z), (x * 1.18, 0, z * 1.22)], 0.03, sides=5)
        # Its tendrils.
        def tendril(line, curl, r0, r1=0.018, flat=1.5):
            pts = [(*q, 0.0) for q in through(line, 8)]
            pts = [(x, 0.0, z) for x, z, _ in pts]
            if curl:
                (cx, cz), q0, q1, turns, start, hand = curl
                pts += scroll(m(cx, cz), q0 / 111, q1 / 111, turns, start, hand, 12)
            k = len(pts)
            loft(limb(pts, [((r0 + (r1 - r0) * i / (k - 1)), (r0 + (r1 - r0) * i / (k - 1)) * flat) for i in range(k)], 6))
            blob((r1 * 6, r1 * 5, r1 * 6), pts[-1], lumps=0.0, sub=1)
        tendril([(292, 402), (256, 428), (226, 424)], ((214, 410), 16, 5, 1.0, -60, -1), 0.075)
        tendril([(300, 420), (270, 440), (252, 432)], None, 0.06, 0.02)
        tendril([(222, 524), (176, 528), (134, 512)], None, 0.08, 0.02)
        tendril([(200, 526), (172, 506), (168, 480)], ((186, 468), 18, 5, 0.9, 190, -1), 0.06)
        tendril([(102, 734), (70, 722), (52, 700)], ((62, 690), 12, 4, 0.8, 200, -1), 0.06)
        tendril([(96, 744), (70, 748), (56, 738)], None, 0.05, 0.018)
        tendril([(800, 292), (850, 296), (892, 300)], None, 0.07, 0.03)
        tendril([(770, 284), (808, 280), (820, 262)], ((804, 248), 18, 5, 0.9, -20, 1), 0.06)
        tendril([(780, 286), (768, 274), (764, 266)], ((770, 258), 9, 3, 0.8, 200, -1), 0.04)
        tendril([(1250, 488), (1300, 474), (1380, 466), (1440, 440), (1458, 400)], ((1400, 396), 58, 12, 1.25, -5, 1), 0.085)
        tendril([(1290, 490), (1280, 462), (1276, 440)], ((1260, 432), 18, 5, 0.9, -10, 1), 0.055)
        tendril([(1330, 496), (1390, 490), (1452, 470)], None, 0.07, 0.03)
        # The bracket on the far side, with its own board.
        tendril([(1512, 552), (1580, 530), (1660, 530), (1740, 552), (1782, 566)], ((1776, 548), 18, 5, 0.9, -80, 1), 0.085)
        tendril([(1600, 528), (1640, 510), (1648, 486)], ((1622, 480), 27, 7, 1.1, 5, 1), 0.065)
        tendril([(1700, 540), (1740, 530), (1756, 510)], ((1742, 500), 16, 5, 0.9, 30, 1), 0.05)
        c = m(1650, 652)
        with at(c[0], 0, c[1]):
            with surf('board_iron'):
                pierced([((0.72 + 0.05 * math.cos(8 * TAU * k / 28)) * math.cos(TAU * k / 28), (0.56 + 0.04 * math.cos(8 * TAU * k / 28)) * math.sin(TAU * k / 28)) for k in range(28)], [], -0.04, 0.04)
            for y, turn in ((-0.045, 0), (0.045, 180)):
                with detail(), surf('gold'), at(0, y, 0, 0, 0, turn):
                    with at(0, 0, 0.10):
                        word('Улица российских', 0.095, 0.02, bold=0.01)
                    with at(0, 0, -0.10):
                        word('товаров', 0.095, 0.02, bold=0.01)
            for x in (-0.34, 0.34):
                tube([(x, 0, 0.50), (x * 0.9, 0, 0.98)], 0.018, sides=4)
        # The column: stems wound about each other, drawn together into a spire.
        cx = m(1507, 0)[0]
        # Foot, belly, neck, the knot where the band meets it, and the point.
        prof = [(0.60, 0.44), (1.2, 0.55), (2.1, 0.585), (3.1, 0.50), (4.2, 0.375), (5.1, 0.31), (5.9, 0.335), (6.6, 0.365), (7.3, 0.265), (8.0, 0.150), (8.8, 0.075), (9.5, 0.035), (10.15, 0.008)]
        zs, rs = [p[0] for p in prof], [p[1] for p in prof]
        for k in range(9):
            broad = k % 3 == 0
            end = 10.15 if broad else 8.9 + 0.2 * (k % 3)
            pts, size = [], []
            steps = 26
            for i in range(steps + 1):
                z = 0.60 + (end - 0.60) * i / steps
                r = float(np.interp(z, zs, rs)) * (1.0 if broad else 0.62)
                a = TAU * k / 9 + 1.50 * math.pi * (z - 0.6) / 4.6 * (1.0 if broad else 0.86)
                pts.append((cx + r * math.cos(a), r * math.sin(a), z))
                w = float(np.interp(z, zs, rs))
                size.append((max(0.012, w * (0.34 if broad else 0.15)), max(0.010, w * (0.17 if broad else 0.14))))
            # Flat stems lie round the column: their thin way is outward.
            rings = []
            for i, p in enumerate(pts):
                q = Vector(p)
                d = (Vector(pts[min(i + 1, steps)]) - Vector(pts[max(i - 1, 0)])).normalized()
                out = Vector((q.x - cx, q.y, 0))
                out = (out - d * out.dot(d)).normalized() if out.length > 1e-5 else Vector((1, 0, 0))
                side = d.cross(out).normalized()
                n = 6 if broad else 5
                rings.append([tuple(q + side * (size[i][0] * math.cos(TAU * j / n)) + out * (size[i][1] * math.sin(TAU * j / n))) for j in range(n)])
            loft(rings)
        for i, (z, a, w) in enumerate(((8.1, 20, 0.5), (8.5, 200, 0.34), (8.9, 70, 0.42), (9.2, 240, 0.26), (7.7, 160, 0.55), (7.5, 330, 0.6))):
            with at(cx, 0, z, 0, 0, a):
                tube([(0.04, 0, 0), (w * 0.5, 0, 0.16), (w, 0, 0.14)], [0.016, 0.013, 0.008], sides=4)
                for t in (0.55, 0.8, 1.0):
                    blob((0.15, 0.075, 0.035), (w * t, 0.05 * (1 if t < 0.9 else 0), 0.17), lumps=0.0, sub=1, rot=(0, -30, 30 * (t - 0.8)))
        lathe([(0.0, 0.80), (0.12, 0.80), (0.14, 0.745), (0.28, 0.745), (0.31, 0.70), (0.34, 0.725), (0.42, 0.725), (0.46, 0.66), (0.58, 0.64), (0.63, 0.52)], c=(cx, 0, 0), sides=20)
        lx = m(220, 0)[0]
        for w, d, z0, z1 in ((1.22, 0.62, 0.0, 0.13), (1.14, 0.54, 0.13, 0.28), (1.08, 0.48, 0.28, 0.42)):
            plan([(lx + w * math.copysign(abs(math.cos(TAU * k / 16)) ** 0.55, math.cos(TAU * k / 16)), d * math.copysign(abs(math.sin(TAU * k / 16)) ** 0.55, math.sin(TAU * k / 16))) for k in range(16)], z0, z1)


# ------------------------------------------------------------------ on the ice


def hovercraft():
    """The hovercraft that keep the crossing open while the ice comes and goes: a
    white cabin on a black skirt, two ducted propellers behind. 11.2 m by 4.6 m."""
    def deck(w, y0, y1, r, n=6):
        """Seen from above: square behind, round at the bow."""
        pts = [(w, y0 + 0.25), (w - 0.25, y0), (-w + 0.25, y0), (-w, y0 + 0.25)]
        pts += [(-w, y1 - r)]
        for k in range(1, n):
            a = math.pi * k / n
            pts.append((-w * math.cos(a), y1 - r + r * math.sin(a)))
        pts += [(w, y1 - r)]
        return pts
    with group('body'):
        with surf('rubber'):
            rows = []
            for z, g in ((0.0, -0.06), (0.10, 0.02), (0.34, 0.12), (0.58, 0.10), (0.76, -0.02)):
                rows.append([(x, y, z) for x, y in deck(2.18 + g, -5.45 - g, 5.50 + g, 1.75)])
            loft(rows)
            # The fingers of the skirt.
            base = deck(2.20, -5.47, 5.52, 1.75)
            with detail():
                for (x0, y0), (x1, y1) in zip(base, base[1:] + base[:1]):
                    l = math.hypot(x1 - x0, y1 - y0)
                    n = max(1, round(l / 0.30))
                    for i in range(n):
                        t = (i + 0.5) / n
                        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
                        blob((0.22, 0.22, 0.40), (x * 1.012, y * 1.005, 0.16), lumps=0.0, sub=2)
        with surf('white'):
            plan(deck(2.16, -5.42, 5.46, 1.70), 0.74, 1.12, bevel=0.03)
            plan(deck(2.02, -5.30, 5.20, 1.55), 1.12, 1.20)
            # The cabin: leaning glass before, a long row of windows.
            prism([(-2.30, 1.18), (3.55, 1.18), (3.62, 1.78), (2.86, 2.70), (2.50, 2.80), (-2.20, 2.80), (-2.36, 2.62)], -1.58, 1.58, bevel=0.06, taper=lambda y, z: 1.0 if z < 2.0 else 0.90)
            box((1.5, 1.3, 0.10), (0, -0.6, 2.86), bevel=0.03)
        with surf('navy'), detail():
            for s in (1, -1):
                box((0.02, 8.6, 0.16), (s * 2.165, -0.95, 0.96))
                box((0.02, 5.7, 0.10), (s * 1.585, 0.55, 1.34))
        with surf('glass'):
            for s in (1, -1):
                for i in (0, 1, 2, 3, 5):
                    with detail():
                        box((0.03, 0.66, 0.52), (s * 1.535, -1.80 + i * 0.80, 2.12), bevel=0.04, rot=(0, -s * 10, 0))
                with detail():
                    box((0.03, 0.44, 0.52), (s * 1.535, 1.40, 2.12), bevel=0.04, rot=(0, -s * 10, 0))
                with detail():
                    box((0.03, 0.54, 0.46), (s * 1.53, 2.92, 2.06), bevel=0.04, rot=(0, -s * 10, 0))
            with detail():
                for x in (-0.94, 0.0, 0.94):
                    box((0.86, 0.03, 0.88), (x, 3.25, 2.25), bevel=0.04, rot=(39.6, 0, 0))
        with surf('rubber'), detail():
            for x in (-0.47, 0.47):
                tube([(x - 0.2, 3.62, 1.82), (x + 0.22, 3.22, 2.36)], 0.014, sides=4)
            for s in (1, -1):
                # The door: its seal all round, a handle.
                for y in (1.03, 1.77):
                    box((0.02, 0.028, 0.80), (s * 1.588, y, 1.62))
                    box((0.02, 0.028, 0.60), (s * 1.535, y, 2.28), rot=(0, -s * 10, 0))
                for z in (1.23, 2.56):
                    box((0.06, 0.76, 0.028), (s * (1.588 if z < 2 else 1.50), 1.40, z))
                box((0.03, 0.14, 0.03), (s * 1.600, 1.64, 1.70))
        # The name, on both sides.
        for s in (1, -1):
            with detail(), surf('navy'), at(s * 1.590, -1.10, 1.62, 0, 0, s * 90):
                word('黑 河', 0.36, 0.02, font='NotoSansSC-VF.ttf', bold=0.03)
        # Two propellers in their rings, rudders behind them, the engines before.
        for s in (1, -1):
            with at(s * 1.06, -4.05, 2.18):
                with surf('navy'):
                    ring = [(-0.30, 0.92), (-0.34, 0.97), (-0.20, 1.03), (0.28, 1.06), (0.38, 1.00), (0.34, 0.94), (0.10, 0.89), (-0.30, 0.92)]
                    lathe(ring[:-1] + [ring[0]], 'Y', sides=20)
                    for a in (45, 135, 225, 315):
                        r = math.radians(a)
                        tube([(0, 0.05, 0), (0.95 * math.cos(r), 0.05, 0.95 * math.sin(r))], 0.030, sides=4)
                    box((0.20, 0.50, 0.50), (0, 0.0, -1.15))
                with surf('steel'):
                    lathe([(-0.28, 0.02), (-0.22, 0.10), (0.10, 0.13), (0.30, 0.10), (0.42, 0.02)], 'Y', sides=10)
                    for k in range(5):
                        with at(0, -0.08, 0, 0, 72 * k + 11 * s, 0):
                            box((0.17, 0.035, 0.74), (0, 0, 0.49), rot=(0, 0, 32), taper=(0.7, 1))
                with surf('red'):
                    for x in (-0.36, 0.36):
                        box((0.035, 0.48, 1.62), (x, -0.62, 0.0), bevel=0.01)
            with surf('white'):
                box((1.20, 1.30, 0.86), (s * 1.06, -2.98, 1.62), bevel=0.06)
            with at(s * 1.06, -2.98, 2.055):
                with surf('navy'):
                    grille(0.80, 0.80, n=9)
        with surf('steel'):
            # Rails along the side decks, a mast with its radar, bollards.
            for s in (1, -1):
                for z in (1.50, 1.80):
                    tube([(s * 2.02, -2.2, z), (s * 2.02, 3.6, z), (s * 1.55, 4.60, z), (s * 0.5, 5.02, z)], 0.018, sides=4)
                for x, y in [(2.02, -2.2 + 0.97 * i) for i in range(7)] + [(1.55, 4.60), (0.5, 5.02)]:
                    tube([(s * x, y, 1.18), (s * x, y, 1.80)], 0.018, sides=4)
                cyl(0.06, 0.22, (s * 1.2, 4.72, 1.30), sides=8)
            tube([(0, -0.9, 2.88), (0, -0.9, 4.05)], 0.035, sides=6)
            tube([(-0.5, -0.9, 3.55), (0.5, -0.9, 3.55)], 0.02, sides=4)
            box((1.10, 0.16, 0.12), (0, -0.62, 3.20), bevel=0.02, rot=(0, 0, 16))
            tube([(0.62, -1.7, 2.80), (0.66, -1.9, 4.60)], [0.014, 0.005], sides=4)
        with surf('orange'):
            for s in (1, -1):
                with at(s * 0.95, -1.35, 3.02):
                    cyl(0.24, 0.90, axis='Y', sides=12, bevel=0.05)
                with detail():
                    torus(0.30, 0.055, (s * 1.60, -2.05, 1.95), 'X', sides=16, ring=6)
        with surf('light'):
            for x in (-0.9, -0.3, 0.3, 0.9):
                cyl(0.09, 0.08, (x, 2.62, 2.88), 'Y', sides=8)
    settled([(0.0, 1.2, 2.82, 2.6, 2.4, 0.14), (0.0, -1.6, 2.82, 1.6, 1.0, 0.10), (0.2, 4.3, 1.22, 2.6, 1.0, 0.16), (1.82, 1.2, 1.22, 0.34, 4.2, 0.10), (-1.82, 0.6, 1.22, 0.34, 4.6, 0.10)], 9)


def spec(make, **kw):
    return dict(dict(make=make, prop=True, ground=0.0, snow=0.9, pixels=1024, samples=32), **kw)


MODELS = {
    'topiary': spec(topiary, seed=301, ground=0.25),
    'pushkin': spec(pushkin, seed=302, size=0.45),
    'bag': spec(bag, seed=303, size=0.5),
    'mother': spec(mother, seed=304, size=1.1),
    'goods_arch': spec(goods_arch, seed=305, pixels=1536, size=0.8, ground=0.4),
    'hovercraft': spec(hovercraft, seed=306, pixels=1024, ground=0.6),
}
