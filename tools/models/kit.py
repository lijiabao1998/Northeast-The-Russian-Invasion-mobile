"""Shapes for the game's models, run inside Blender in background mode.

Authoring frame (metres): +Y forward, +Z up, +X to the right. The exporter
turns it into the game's model space (+Z forward, +Y up, +X to the left).

A model is a set of *groups* (hull, turret, axle, ...). Every shape made here
is added to the current group with the current *surface* (what it is made of:
paint, steel, rubber, ...; see surfaces.py). Two kinds of shape:

- low: exported, and drawn by the game;
- detail: only there while the textures are baked. Bolts, grille bars, weld
  beads, lettering: they end up in the picture and cost the game nothing.

People add a third, the stand-in: exported, but the baker looks at something
finer in its place (cloth with its folds, see cloth()). And what people wear
bends with them: bone() says what each shape hangs on.

Nothing is shaped by hand in Blender's window: change a number, build again.
"""

import math
import random
from contextlib import contextmanager

import bmesh
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

TAU = math.tau


class Group:
    def __init__(self, name):
        self.name = name
        # One entry per polygon.
        self.verts = []
        self.faces = []
        self.surf = []
        self.rnd = []
        self.detail = []  # 0 low, 1 detail, 2 stand-in
        self.smooth = []
        # One entry per corner point.
        self.skin = []    # (bone, other bone, the other's share): people only
        self.shade = []   # the light a fold catches, against the plain shape's


class State:
    def __init__(self):
        self.groups = {}
        self.group = None
        self.surf = 'paint'
        self.detail = 0
        self.bone = 0
        self.m = Matrix.Identity(4)
        self.rng = random.Random(1)
        self.points = {}


S = State()


def start(seed=1):
    S.__init__()
    S.rng = random.Random(seed)


@contextmanager
def group(name):
    old = S.group
    S.group = S.groups.setdefault(name, Group(name))
    yield S.group
    S.group = old


@contextmanager
def surf(name):
    old = S.surf
    S.surf = name
    yield
    S.surf = old


@contextmanager
def detail():
    old = S.detail
    S.detail = 1
    yield
    S.detail = old


@contextmanager
def stand_in():
    old = S.detail
    S.detail = 2
    yield
    S.detail = old


@contextmanager
def bone(b):
    """What is made inside hangs on this bone: its number, or a function of
    the place that gives (bone, other bone, the other's share)."""
    old = S.bone
    S.bone = b
    yield
    S.bone = old


def _hang(p):
    b = S.bone
    return b(p) if callable(b) else (b, b, 0.0)


def mat(x=0.0, y=0.0, z=0.0, rx=0.0, ry=0.0, rz=0.0):
    """Move to (x, y, z), then turn (degrees, about X, then Y, then Z)."""
    r = Matrix.Rotation(math.radians(rz), 4, 'Z') @ Matrix.Rotation(math.radians(ry), 4, 'Y') @ Matrix.Rotation(math.radians(rx), 4, 'X')
    return Matrix.Translation((x, y, z)) @ r


@contextmanager
def at(x=0.0, y=0.0, z=0.0, rx=0.0, ry=0.0, rz=0.0):
    old = S.m
    S.m = old @ mat(x, y, z, rx, ry, rz)
    yield
    S.m = old


@contextmanager
def scaled(x, y, z):
    old = S.m
    S.m = old @ Matrix.Diagonal((x, y, z, 1.0))
    yield
    S.m = old


@contextmanager
def mirrored():
    """The other side of the vehicle."""
    old = S.m
    S.m = old @ Matrix.Scale(-1.0, 4, (1, 0, 0))
    yield
    S.m = old


def both(fn):
    """Run `fn(side)` for the right side, then again mirrored."""
    fn(1)
    with mirrored():
        fn(-1)


def point(name, x, y, z):
    S.points[name] = tuple(S.m @ Vector((x, y, z)))


def _emit(bm, smooth, surf_name=None, det=None):
    """Add a bmesh to the current group, in the current frame."""
    g = S.group
    flip = S.m.determinant() < 0
    base = len(g.verts)
    bm.verts.index_update()
    for v in bm.verts:
        p = S.m @ v.co
        g.verts.append(tuple(p))
        g.skin.append(_hang(p))
        g.shade.append(0.0)
    r = S.rng.random()
    name = surf_name or S.surf
    det = S.detail if det is None else det
    for f in bm.faces:
        ids = [base + v.index for v in f.verts]
        if flip:
            ids.reverse()
        g.faces.append(ids)
        g.surf.append(name)
        g.rnd.append(r)
        g.detail.append(det)
        g.smooth.append(smooth)
    bm.free()


def _bevel(bm, width, segs=1, angle=30.0):
    if width <= 0:
        return
    lim = math.radians(angle)
    edges = [e for e in bm.edges if e.is_manifold and e.calc_face_angle(0.0) > lim]
    if edges:
        bmesh.ops.bevel(bm, geom=edges, offset=width, segments=segs, affect='EDGES', clamp_overlap=True, profile=0.5)


# ------------------------------------------------------------------ shapes


def box(size, c=(0, 0, 0), bevel=0.0, rot=(0, 0, 0), taper=None, **kw):
    """A box centred at c. taper=(tx, ty): how wide the top is against the bottom."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for v in bm.verts:
        v.co.x *= size[0]
        v.co.y *= size[1]
        if taper and v.co.z > 0:
            v.co.x *= taper[0]
            v.co.y *= taper[1]
        v.co.z *= size[2]
    bmesh.ops.transform(bm, matrix=mat(*c, *rot), verts=bm.verts)
    _bevel(bm, bevel)
    _emit(bm, False, **kw)


def prism(poly, x0, x1, bevel=0.0, taper=None, **kw):
    """A side profile [(y, z)] extruded across X from x0 to x1.
    taper(y, z) -> factor narrows it where it returns less than 1."""
    _extrude(poly, x0, x1, lambda a, b, t: (t, a, b), bevel, taper, **kw)


def plan(poly, z0, z1, bevel=0.0, taper=None, **kw):
    """A top view [(x, y)] extruded up from z0 to z1.
    taper: how much the top shrinks toward the outline's middle (a number)."""
    bm = bmesh.new()
    cx = sum(p[0] for p in poly) / len(poly)
    cy = sum(p[1] for p in poly) / len(poly)
    k = 1.0 if taper is None else taper
    lo = [bm.verts.new((x, y, z0)) for x, y in poly]
    hi = [bm.verts.new((cx + (x - cx) * k, cy + (y - cy) * k, z1)) for x, y in poly]
    _walls(bm, [lo, hi])
    _bevel(bm, bevel)
    _emit(bm, False, **kw)


def _extrude(poly, a0, a1, to, bevel, taper, **kw):
    bm = bmesh.new()
    f = taper or (lambda a, b: 1.0)
    lo = [bm.verts.new(to(a, b, a0 * f(a, b))) for a, b in poly]
    hi = [bm.verts.new(to(a, b, a1 * f(a, b))) for a, b in poly]
    _walls(bm, [lo, hi])
    _bevel(bm, bevel)
    _emit(bm, False, **kw)


def _walls(bm, rings, caps=(True, True)):
    n = len(rings[0])
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    if caps[0]:
        bm.faces.new(list(reversed(rings[0])))
    if caps[1]:
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)


def loft(rings, smooth=True, caps=(True, True), bevel=0.0, **kw):
    """Join rings of points [(x, y, z)], each with as many points as the next."""
    bm = bmesh.new()
    vs = [[bm.verts.new(p) for p in r] for r in rings]
    _walls(bm, vs, caps)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    _bevel(bm, bevel)
    if not smooth:
        # A twisted plate folds along one line: settle here which, so that the
        # shape drawn, the shape baked and the marks painted on it agree.
        bmesh.ops.connect_verts_nonplanar(bm, angle_limit=math.radians(1.0), faces=bm.faces[:])
    _emit(bm, smooth, **kw)


def lathe(prof, axis='Z', c=(0, 0, 0), sides=16, smooth=True, arc=360.0, **kw):
    """Turn a profile [(along, radius)] about an axis through c."""
    rings = []
    closed = arc >= 360.0
    n = sides if closed else sides + 1
    for a, r in prof:
        r = max(r, 1e-4)
        ring = []
        for k in range(n):
            t = math.radians(arc) * k / sides
            u, v = r * math.cos(t), r * math.sin(t)
            p = {'X': (a, u, v), 'Y': (u, a, v), 'Z': (u, v, a)}[axis]
            ring.append((p[0] + c[0], p[1] + c[1], p[2] + c[2]))
        rings.append(ring)
    bm = bmesh.new()
    vs = [[bm.verts.new(p) for p in r] for r in rings]
    if closed:
        _walls(bm, vs)
    else:
        for r0, r1 in zip(vs, vs[1:]):
            for i in range(n - 1):
                bm.faces.new((r0[i], r0[i + 1], r1[i + 1], r1[i]))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.dissolve_degenerate(bm, dist=2e-4, edges=bm.edges)
    _emit(bm, smooth, **kw)


def cyl(r, length, c=(0, 0, 0), axis='Z', sides=12, rot=None, bevel=0.0, r2=None, **kw):
    """A cylinder centred at c. r2: the radius at its far end."""
    r2 = r if r2 is None else r2
    h = length / 2
    if bevel > 0:
        prof = [(-h, r - bevel), (-h + bevel, r), (h - bevel, r2), (h, r2 - bevel)]
    else:
        prof = [(-h, r), (h, r2)]
    if rot:
        with at(*c, *rot):
            lathe(prof, axis, sides=sides, **kw)
    else:
        lathe(prof, axis, c=c, sides=sides, **kw)


def tube(pts, r, sides=6, **kw):
    """A round bar through a line of points: rails, cables, guards, antennas.
    r: one radius, or one for each point."""
    pts = [Vector(p) for p in pts]
    rs = r if isinstance(r, (list, tuple)) else [r] * len(pts)
    rings = []
    up = Vector((0.13, 0.27, 0.95)).normalized()
    for i, p in enumerate(pts):
        d = Vector((0, 0, 0))
        if i > 0:
            d += (p - pts[i - 1]).normalized()
        if i + 1 < len(pts):
            d += (pts[i + 1] - p).normalized()
        d.normalize()
        ref = up if abs(d.dot(up)) < 0.95 else Vector((1, 0, 0))
        u = d.cross(ref).normalized()
        v = d.cross(u)
        rings.append([tuple(p + (u * math.cos(TAU * k / sides) + v * math.sin(TAU * k / sides)) * rs[i]) for k in range(sides)])
    loft(rings, smooth=sides > 4, **kw)


def torus(R, r, c=(0, 0, 0), axis='Z', sides=16, ring=6, **kw):
    bm = bmesh.new()
    vs = []
    for i in range(sides):
        a = TAU * i / sides
        row = []
        for k in range(ring):
            b = TAU * k / ring
            rr = R + r * math.cos(b)
            u, v, w = rr * math.cos(a), rr * math.sin(a), r * math.sin(b)
            p = {'X': (w, u, v), 'Y': (u, w, v), 'Z': (u, v, w)}[axis]
            row.append(bm.verts.new((p[0] + c[0], p[1] + c[1], p[2] + c[2])))
        vs.append(row)
    for i in range(sides):
        for k in range(ring):
            a, b = vs[i], vs[(i + 1) % sides]
            bm.faces.new((a[k], b[k], b[(k + 1) % ring], a[(k + 1) % ring]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    _emit(bm, True, **kw)


def blob(size, c=(0, 0, 0), lumps=0.12, sub=2, seed=0, rot=(0, 0, 0), flat=None, **kw):
    """A soft lump: a kit bag, a rolled tarp end, a snow heap, a rock."""
    from mathutils import noise
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=0.5)
    for v in bm.verts:
        n = noise.noise(v.co * 3.1 + Vector((seed * 7.3, seed * 1.7, seed)))
        v.co *= 1.0 + lumps * n * 2.0
        if flat is not None and v.co.z < flat:
            v.co.z = flat
    for v in bm.verts:
        v.co.x *= size[0]
        v.co.y *= size[1]
        v.co.z *= size[2]
    bmesh.ops.transform(bm, matrix=mat(*c, *rot), verts=bm.verts)
    _emit(bm, True, **kw)


def pillow(size, c=(0, 0, 0), rot=(0, 0, 0), puff=0.5, **kw):
    """A stuffed bag: a box whose faces swell (sandbags, soft ERA packs, packs)."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.subdivide_edges(bm, edges=bm.edges, cuts=2, use_grid_fill=True)
    for v in bm.verts:
        p = v.co * 2
        q = Vector((p.x * math.sqrt(max(0, 1 - p.y * p.y / 2 - p.z * p.z / 2 + p.y * p.y * p.z * p.z / 3)),
                    p.y * math.sqrt(max(0, 1 - p.z * p.z / 2 - p.x * p.x / 2 + p.z * p.z * p.x * p.x / 3)),
                    p.z * math.sqrt(max(0, 1 - p.x * p.x / 2 - p.y * p.y / 2 + p.x * p.x * p.y * p.y / 3))))
        w = p.lerp(q, puff) * 0.5
        v.co = Vector((w.x * size[0], w.y * size[1], w.z * size[2]))
    bmesh.ops.transform(bm, matrix=mat(*c, *rot), verts=bm.verts)
    _emit(bm, True, **kw)


def letters(text, size, c, rot, depth=0.006, bold=0.18, **kw):
    """Block letters and numbers from bars, as a stencil would leave them.
    They lie in the XZ plane (reading from -Y); turn them with rot."""
    L = {
        'Z': [((0, 1), (1, 1)), ((1, 1), (0, 0)), ((0, 0), (1, 0))],
        'V': [((0, 1), (0.5, 0)), ((0.5, 0), (1, 1))],
        'O': [((0, 0), (0, 1)), ((0, 1), (1, 1)), ((1, 1), (1, 0)), ((1, 0), (0, 0))],
        '0': [((0, 0), (0, 1)), ((0, 1), (1, 1)), ((1, 1), (1, 0)), ((1, 0), (0, 0))],
        '1': [((0.5, 0), (0.5, 1)), ((0.5, 1), (0.2, 0.8))],
        '2': [((0, 1), (1, 1)), ((1, 1), (1, 0.5)), ((1, 0.5), (0, 0.5)), ((0, 0.5), (0, 0)), ((0, 0), (1, 0))],
        '3': [((0, 1), (1, 1)), ((1, 1), (1, 0)), ((0.2, 0.5), (1, 0.5)), ((0, 0), (1, 0))],
        '4': [((0, 1), (0, 0.45)), ((0, 0.45), (1, 0.45)), ((0.8, 1), (0.8, 0))],
        '5': [((1, 1), (0, 1)), ((0, 1), (0, 0.5)), ((0, 0.5), (1, 0.5)), ((1, 0.5), (1, 0)), ((1, 0), (0, 0))],
        '6': [((1, 1), (0, 1)), ((0, 1), (0, 0)), ((0, 0), (1, 0)), ((1, 0), (1, 0.5)), ((1, 0.5), (0, 0.5))],
        '7': [((0, 1), (1, 1)), ((1, 1), (0.4, 0))],
        '8': [((0, 0), (0, 1)), ((0, 1), (1, 1)), ((1, 1), (1, 0)), ((1, 0), (0, 0)), ((0, 0.5), (1, 0.5))],
        '9': [((1, 0.5), (0, 0.5)), ((0, 0.5), (0, 1)), ((0, 1), (1, 1)), ((1, 1), (1, 0)), ((1, 0), (0, 0))],
        '-': [((0.1, 0.5), (0.9, 0.5))],
        ' ': [],
    }
    w, h = size * 0.62, size
    pitch = w * 1.45
    with at(*c, *rot):
        for i, ch in enumerate(text):
            ox = (i - (len(text) - 1) / 2) * pitch - w / 2
            for (x0, y0), (x1, y1) in L.get(ch, []):
                a = Vector((ox + x0 * w, 0, (y0 - 0.5) * h))
                b = Vector((ox + x1 * w, 0, (y1 - 0.5) * h))
                d = b - a
                ln = d.length + bold * size * 0.6
                ang = math.degrees(math.atan2(d.z, d.x))
                m = (a + b) / 2
                box((ln, depth, bold * size), tuple(m), rot=(0, -ang, 0), **kw)


def _solid(g):
    """A group's own shape, without what is only baked, for lines to meet."""
    return BVHTree.FromPolygons([Vector(v) for v in g.verts], [f for f, d in zip(g.faces, g.detail) if d != 1])


def settled(spots, seed=0):
    """Snow lying on what is already there: [(x, y, z, width, depth, height)]. A
    ragged patch let down from above, thin at its edge; where there is nothing
    under it at about that height, it stops. z None: on the highest thing there."""
    tree = _solid(S.groups['body'])
    spokes, rings = 18, (0.36, 0.64, 0.86, 1.0)

    def rough(p, k):
        return float(_noise(np.array(p, float), k)) * 2 - 1

    def top(x, y, z):
        hit = tree.ray_cast(Vector((x, y, z + (0.42 if z > 0.15 else 0.16))), Vector((0, 0, -1)))[0]
        if z < 0.15:
            # On the ground, whatever stands over it.
            return hit.z if hit is not None and hit.z < 0.12 else 0.0
        return hit.z if hit is not None and hit.z > z - 0.24 else None

    with group('snow'):
        for i, (x, y, z, w, d, h) in enumerate(spots):
            if z is None:
                z = tree.ray_cast(Vector((x, y, 9.0)), Vector((0, 0, -1)))[0].z
            bm = bmesh.new()
            mid = top(x, y, z)
            if mid is None:
                mid = z
            centre = bm.verts.new((x, y, mid + h))
            rows = []
            for t in rings:
                row = []
                for k in range(spokes):
                    a = math.tau * k / spokes
                    c, s = math.cos(a), math.sin(a)
                    # Squarer than an ellipse, with bays and points.
                    sq = (abs(c) ** 3 + abs(s) ** 3) ** (-1 / 3)
                    rag = 0.80 + 0.28 * rough((c * 1.4 + i * 3, s * 1.4, 0), seed + i) + 0.14 * rough((c * 4.1, s * 4.1, i), seed + i + 50)
                    r = t * sq * (1 + (rag - 1) * t)
                    for back in (1.0, 0.9, 0.8, 0.68, 0.55, 0.4):
                        px, py = x + c * r * back * w / 2, y + s * r * back * d / 2
                        under = top(px, py, z)
                        if under is not None:
                            break
                    else:
                        under = mid
                    high = h * max(0.0, 1 - t ** 2.2) ** 0.6 * (1 + 0.45 * rough((px * 3.3, py * 3.3, i), seed)) if t < 1 else -0.012
                    row.append(bm.verts.new((px, py, under + high)))
                rows.append(row)
            for k in range(spokes):
                j = (k + 1) % spokes
                bm.faces.new((centre, rows[0][k], rows[0][j]))
                for r0, r1 in zip(rows, rows[1:]):
                    bm.faces.new((r0[k], r1[k], r1[j], r0[j]))
            bmesh.ops.dissolve_degenerate(bm, dist=1e-4, edges=bm.edges)
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            if sum(q.normal.z for q in bm.faces) < 0:
                bmesh.ops.reverse_faces(bm, faces=bm.faces)
            _emit(bm, True, surf_name='snow')


def stamp(what, size, eye, aim, top=(0, 0, 1), depth=0.016, bold=0.18, surf_name='white'):
    """Paint a mark on whatever a line from `eye` along `aim` meets first in this
    group: letters, '*' for a star, or '=' for a bar of size (w, h). It lies on
    the plate it meets, its top toward `top`. False when it meets nothing."""
    tree = _solid(S.group)
    d = (S.m.to_3x3() @ Vector(aim)).normalized()
    p, n, _, _ = tree.ray_cast(S.m @ Vector(eye), d)
    if p is None:
        return False
    if n.dot(d) > 0:
        n = -n
    t = Vector(top)
    z = (t - n * t.dot(n)).normalized()
    y = -n
    x = y.cross(z)
    old = S.m
    S.m = Matrix.Translation(p) @ Matrix((x, y, z)).transposed().to_4x4()
    with detail():
        if what == '*':
            star(size, (0, 0, 0), (0, 0, 0), depth=depth, surf_name=surf_name)
        elif what == '=':
            box((size[0], depth, size[1]), surf_name=surf_name)
        else:
            letters(what, size, (0, 0, 0), (0, 0, 0), depth=depth, bold=bold, surf_name=surf_name)
    S.m = old
    return True


def flanks(what, size, y, z, out=4.0, **kw):
    """The same mark on both sides. out: how far from the middle to look from
    (inside the slats, where there are any)."""
    for s in (-1, 1):
        stamp(what, size, (s * out, y, z), (-s, 0, 0), **kw)


def stripe(y0, y1, z, h=0.075, surf_name='blue'):
    """The bar of colour down both flanks, following the plates."""
    n = max(1, round((y1 - y0) / 0.22))
    w = (y1 - y0) / n
    for i in range(n):
        flanks('=', (w * 1.04, h), y0 + w * (i + 0.5), z, surf_name=surf_name, depth=0.012)


def ribbon(rays, width, lift=0.003, closed=False, thick=0.004, surf_name=None):
    """A strap or a seam lying on the group's shape: where the lines
    [(eye, aim)] meet it, one after the other. Only baked."""
    tree = _solid(S.group)
    pts = []
    for eye, aim in rays:
        d = (S.m.to_3x3() @ Vector(aim)).normalized()
        p, n, _, _ = tree.ray_cast(S.m @ Vector(eye), d)
        if p is None:
            continue
        pts.append((p, -n if n.dot(d) > 0 else n))
    if len(pts) < 2:
        return
    old = S.m
    S.m = Matrix.Identity(4)
    rows = []
    k = len(pts)
    for i, (p, n) in enumerate(pts):
        a = pts[i - 1][0] if i > 0 or closed else p
        b = pts[(i + 1) % k][0] if i + 1 < k or closed else p
        s = (b - a).cross(n).normalized() * (width / 2)
        q = p + n * lift
        rows.append([tuple(q - s - n * thick), tuple(q - s * 0.9 + n * thick * 0.5), tuple(q + s * 0.9 + n * thick * 0.5), tuple(q + s - n * thick)])
    if closed:
        rows.append(rows[0])
    with detail():
        loft(rows, smooth=False, caps=(False, False), surf_name=surf_name)
    S.m = old


def star(r, c, rot, depth=0.006, **kw):
    """A five-pointed star in the XZ plane."""
    pts = []
    for k in range(10):
        a = math.radians(90 + 36 * k)
        q = r if k % 2 == 0 else r * 0.40
        pts.append((q * math.cos(a), q * math.sin(a)))
    with at(*c, *rot):
        bm = bmesh.new()
        lo = [bm.verts.new((x, depth / 2, z)) for x, z in pts]
        hi = [bm.verts.new((x, -depth / 2, z)) for x, z in pts]
        _walls(bm, [lo, hi])
        _emit(bm, False, **kw)


# ------------------------------------------------------------------ cloth


def _noise(p, seed):
    """Smooth random values from 0 to 1 at an array of places."""
    i = np.floor(p).astype(np.int64)
    f = p - i
    f = f * f * (3 - 2 * f)
    out = 0.0
    for c in range(8):
        o = np.array([c & 1, c >> 1 & 1, c >> 2 & 1])
        q = i + o
        h = (q[..., 0] * 374761393 + q[..., 1] * 668265263 + q[..., 2] * 2147483647 + seed * 1274126177) & 0xFFFFFFFF
        h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
        h = ((h ^ (h >> 16)) & 0xFFFF) / 65535.0
        out = out + h * np.prod(np.where(o, f, 1 - f), axis=-1)
    return out


def _curve(a, t, closed):
    """A smooth line through the rows of `a`, at t (a row number and a part)."""
    n = len(a)
    i = np.floor(t).astype(int)
    f = (t - i)[:, None, None]
    at = (lambda k: a[k % n]) if closed else (lambda k: a[np.clip(k, 0, n - 1)])
    p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
    return 0.5 * (2 * p1 + (p2 - p0) * f + (2 * p0 - 5 * p1 + 4 * p2 - p3) * f ** 2 + (3 * p1 - p0 - 3 * p2 + p3) * f ** 3)


def _normals(p):
    du = np.roll(p, -1, 1) - np.roll(p, 1, 1)
    dv = np.gradient(p, axis=0)
    n = np.cross(du, dv)
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    out = p - p.mean(1, keepdims=True)
    return n * np.sign((n * out).sum())


def cloth(rings, fold=0.004, lam=0.05, gather=None, puff=None, drape=None, fine=0.007, caps=(True, True), seed=None, surf_name=None):
    """A sleeve, a trouser leg, a coat: rings of points, each a closed line
    round the body. The game gets the rings; the baker a finer skin with the
    folds in it. fold: how deep they go; lam: how far apart they are; gather:
    how bunched the cloth is at each ring (1 as given); puff=(pitch, depth):
    the quilting of a down coat; drape=(how many, how deep, rows): the long
    folds a skirt hangs in, deepest at the first ring and gone by that row."""
    with stand_in():
        loft(rings, caps=caps, surf_name=surf_name)
    seed = S.rng.randrange(1 << 20) if seed is None else seed
    m3 = np.array(S.m)
    a = np.array(rings, dtype=float) @ m3[:3, :3].T + m3[:3, 3]
    rows, n = a.shape[:2]
    gap = np.linalg.norm(np.diff(a, axis=0), axis=-1).mean(1)
    round_ = np.linalg.norm(np.roll(a, -1, 1) - a, axis=-1).mean()
    ts = [np.linspace(k, k + 1, max(1, int(math.ceil(g / fine))), endpoint=False) for k, g in enumerate(gap)]
    t = np.concatenate(ts + [[rows - 1 - 1e-6]])
    p = _curve(a, t, False)
    k = max(1, int(math.ceil(round_ / fine)))
    p = np.swapaxes(_curve(np.swapaxes(p, 0, 1), np.arange(n * k) / k, True), 0, 1)
    n0 = _normals(p)
    along = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=-1).mean(1))])[:, None]
    turn = np.linspace(0, TAU, p.shape[1], endpoint=False)[None, :]
    g = np.interp(t, np.arange(rows), gather if gather is not None else np.ones(rows))[:, None]
    # Folds run round the limb on a slant, wander, and come in patches.
    x = along / lam + turn / TAU * (-1 if seed & 2 else 1) + 3.2 * (_noise(p * 7.0, seed) - 0.5) + 0.3 * np.sin(turn + seed)
    y = along / (lam * 0.6) + turn / TAU * (1 if seed & 1 else -1) + 2.4 * (_noise(p * 15.0, seed + 5) - 0.5)
    patch = np.clip((_noise(p * 6.0, seed + 9) - 0.3) / 0.4, 0, 1)
    d = fold * g * ((np.abs(np.sin(np.pi * x)) ** 0.8 - 0.66) * (0.15 + 1.15 * patch) + 0.4 * (np.abs(np.sin(np.pi * y)) - 0.64))
    if drape:
        many, deep, rows_ = drape
        hang = np.clip(1.0 - t / rows_, 0, 1)[:, None] ** 0.8
        wave = np.sin(many * turn + 2.2 * _noise(p * np.array([5.0, 5.0, 1.2]), seed + 3) + seed) + 0.5 * np.sin((many * 2 - 1) * turn + seed * 1.7)
        d = d + deep * hang * wave * 0.7
    if puff:
        d = d + puff[1] * (np.abs(np.sin(np.pi * along / puff[0])) ** 0.5 - 0.78)
    q = p + n0 * d[..., None]
    lift = (_normals(q) - n0) @ np.array([0.0, 0.25, 0.97])
    shade = np.clip(0.85 * lift, -0.42, 0.42)
    grp = S.group
    base = len(grp.verts)
    h, w = q.shape[:2]
    grp.verts += [tuple(v) for v in q.reshape(-1, 3).tolist()]
    grp.shade += shade.ravel().tolist()
    grp.skin += [(0, 0, 0.0)] * (h * w)
    r = S.rng.random()
    name = surf_name or S.surf
    # Which way round the corners go does not matter to the baker's eye.
    for i in range(h - 1):
        for j in range(w):
            jj = (j + 1) % w
            grp.faces.append([base + i * w + j, base + i * w + jj, base + (i + 1) * w + jj, base + (i + 1) * w + j])
    ends = [(rows_, c) for rows_, c in ((0, caps[0]), (h - 1, caps[1])) if c]
    for row, _ in ends:
        grp.faces.append([base + row * w + j for j in range(w)])
    count = (h - 1) * w + len(ends)
    grp.surf += [name] * count
    grp.rnd += [r] * count
    grp.detail += [1] * count
    grp.smooth += [True] * ((h - 1) * w) + [False] * len(ends)


# ------------------------------------------------------------------ common detail


def bolts(a, b, n, r=0.014, h=0.012, normal=(0, 0, 1)):
    """A row of n bolt heads from a to b."""
    a, b, nv = Vector(a), Vector(b), Vector(normal).normalized()
    with detail(), surf('steel'):
        for i in range(n):
            p = a.lerp(b, i / max(1, n - 1))
            tube([tuple(p), tuple(p + nv * h)], r, sides=6)


def weld(pts, r=0.010, surf_name=None):
    with detail():
        tube(pts, r, sides=5, surf_name=surf_name)


def grille(w, l, c=(0, 0, 0), rot=(0, 0, 0), n=10, along='Y', frame=0.04, h=0.03):
    """An engine grille: a dark pit in a frame with slats across it. The slats
    are only baked."""
    with at(*c, *rot):
        with surf('soot'):
            box((w - frame, l - frame, h * 0.5), (0, 0, 0))
        box((frame, l, h), (-(w - frame) / 2, 0, 0.004))
        box((frame, l, h), ((w - frame) / 2, 0, 0.004))
        box((w, frame, h), (0, -(l - frame) / 2, 0.004))
        box((w, frame, h), (0, (l - frame) / 2, 0.004))
        with detail():
            for i in range(n):
                t = (i + 0.5) / n - 0.5
                if along == 'Y':
                    box((w - frame, l / n * 0.42, 0.012), (0, t * (l - frame), h * 0.45), rot=(28, 0, 0))
                else:
                    box((w / n * 0.42, l - frame, 0.012), (t * (w - frame), 0, h * 0.45), rot=(0, 28, 0))


def handle(a, b, lift, r=0.011, det=True):
    """A grab handle from a to b, standing `lift` off the surface."""
    a, b, up = Vector(a), Vector(b), Vector(lift)
    pts = [tuple(a), tuple(a + up), tuple(b + up), tuple(b)]
    if det:
        with detail():
            tube(pts, r, sides=5)
    else:
        tube(pts, r, sides=4)


def hatch(r, c, rot=(0, 0, 0), h=0.06, sides=14, hinge=True, oval=1.0):
    """A round hatch lid with its rim, hinge, handle and periscope hints."""
    with at(*c, *rot):
        ring = lambda q, z: [(q * math.cos(TAU * k / sides), q * oval * math.sin(TAU * k / sides), z) for k in range(sides)]
        loft([ring(r, 0), ring(r, h * 0.55), ring(r * 0.90, h), ring(r * 0.2, h * 1.12)])
        with detail():
            torus(r * 1.04, 0.012, (0, 0, 0.008), sides=20, ring=5)
            if hinge:
                box((r * 0.7, 0.07, 0.035), (0, -r * oval * 1.02, h * 0.45), surf_name='steel')
        handle((-0.10, r * 0.35, h), (0.10, r * 0.35, h), (0, 0, 0.045))


def periscope(c, rz=0.0, w=0.15, h=0.07, d=0.10):
    """A vision block: a small hood with glass in its face."""
    with at(*c, 0, 0, rz):
        prism([(-d / 2, 0), (d / 2, 0), (d / 2, h * 0.75), (d / 2 - d * 0.25, h), (-d / 2, h)], -w / 2, w / 2)
        with detail(), surf('glass'):
            box((w * 0.74, 0.01, h * 0.55), (0, d / 2 + 0.002, h * 0.40))


def lamp(c, r=0.075, depth=0.09, guard=True, rot=(0, 0, 0)):
    """A headlight facing +Y, with a wire guard baked over it."""
    with at(*c, *rot):
        cyl(r, depth, (0, 0, 0), 'Y', sides=10)
        with detail(), surf('light'):
            cyl(r * 0.82, 0.01, (0, depth / 2 + 0.004, 0), 'Y', sides=14)
        if guard:
            with surf('steel'):
                s = r * 1.35
                tube([(-s, depth * 0.3, -s * 0.9), (-s, depth * 0.95, -s * 0.1), (-s * 0.6, depth * 0.95, s), (s * 0.6, depth * 0.95, s), (s, depth * 0.95, -s * 0.1), (s, depth * 0.3, -s * 0.9)], 0.011, sides=4)


def smoke_tubes(n, c, rz, spread=0.0, r=0.045, l=0.21, pitch=0.115, elev=35.0, rows=1):
    """Smoke launchers: a fan of short tubes on a bracket."""
    with at(*c, 0, 0, rz):
        for row in range(rows):
            with at(0, -row * 0.10, row * 0.10):
                with surf('steel'):
                    box((pitch * n, 0.04, 0.05), (0, -0.02, 0.02))
                for i in range(n):
                    t = i - (n - 1) / 2
                    with at(t * pitch, 0, 0.05, elev, 0, -t * spread):
                        cyl(r, l, (0, l * 0.35, 0), 'Y', sides=8)
                        with detail(), surf('rubber'):
                            cyl(r * 0.8, 0.012, (0, l * 0.85 + 0.004, 0), 'Y', sides=10)


def whip(c, h=1.9, lean=(0.06, -0.14), r=0.011):
    """A radio antenna with its spring base."""
    with surf('steel'):
        cyl(0.030, 0.12, (c[0], c[1], c[2] + 0.06), 'Z', sides=7)
        tube([(c[0], c[1], c[2] + 0.10), (c[0] + lean[0] * 0.3, c[1] + lean[1] * 0.3, c[2] + h * 0.5), (c[0] + lean[0], c[1] + lean[1], c[2] + h)], [r, r * 0.8, r * 0.55], sides=3)


def jerrycan(c, rot=(0, 0, 0)):
    with at(*c, *rot):
        box((0.17, 0.34, 0.46), (0, 0, 0.23), bevel=0.025)
        with detail():
            box((0.18, 0.05, 0.34), (0, 0, 0.23), rot=(38, 0, 0))
            box((0.18, 0.05, 0.34), (0, 0, 0.23), rot=(-38, 0, 0))


def cable(pts, r=0.018):
    """A tow cable lying over the armour."""
    with surf('cable'):
        tube(pts, r, sides=5)


def machine_gun(c, rot=(0, 0, 0), l=1.55, heavy=True, box_side=1):
    """A heavy machine gun (NSVT, Kord, QJC-88 and the like) pointing +Y from its cradle."""
    k = 1.0 if heavy else 0.72
    with at(*c, *rot), surf('steel'):
        box((0.10 * k, 0.52 * k, 0.13 * k), (0, 0.02, 0), bevel=0.012)
        box((0.07 * k, 0.16 * k, 0.07 * k), (0, -0.30 * k, 0.0))
        cyl(0.030 * k, 0.40 * l, (0, 0.28 * k + 0.20 * l, 0.02), 'Y', sides=8)
        cyl(0.019 * k, 0.42 * l, (0, 0.28 * k + 0.60 * l, 0.02), 'Y', sides=7)
        cyl(0.034 * k, 0.11, (0, 0.28 * k + 0.82 * l, 0.02), 'Y', sides=8)
        handle((-0.05, -0.34 * k, 0.03), (0.05, -0.34 * k, 0.03), (0, -0.09, 0), det=False)
        with surf('paint2'):
            box((0.17 * k, 0.30 * k, 0.21 * k), (box_side * 0.15 * k, 0.04, -0.05), bevel=0.015)
        box((0.08, 0.10, 0.22), (0, 0.06, -0.16))
        with detail():
            for i in range(7):
                box((0.072 * k, 0.018, 0.072 * k), (0, 0.34 * k + i * 0.065 * l, 0.02))


def barrel(prof, c=(0, 0, 0), sides=14):
    """A gun barrel along +Y: [(distance from the mount, radius)], and its dark muzzle."""
    with at(*c):
        lathe([(a, r) for a, r in prof], 'Y', sides=sides)
        end, r = prof[-1]
        with detail(), surf('soot'):
            cyl(r * 0.62, 0.02, (0, end + 0.002, 0), 'Y', sides=14)
        point('muzzle', 0, end, 0)
