"""Build the game's models in Blender's background mode.

    . /c/RUST/.toolchain/blender/env.sh
    "$BLENDER" -b --factory-startup --python tools/models/build.py -- [--only t72b3,t90m]
        [--draft] [--shape] [--look out/look] [--out assets/models]

Every model is a function in one of the family files (see FAMILIES) that makes
shapes with kit.py. For each one this writes

    <out>/<name>.nem       the shape: groups of triangles, see export()
    <out>/<name>.jpg       its colours
    <out>/<name>.mask.jpg  where snow lies, how open, how worn (surfaces.py)

--draft bakes small and quick, --shape only counts the triangles. --look also
renders the finished model from the game's height, from four sides, snow on it.
"""

import importlib
import json
import math
import os
import random
import struct
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import bmesh  # noqa: E402
import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402
from mathutils.bvhtree import BVHTree  # noqa: E402

import kit  # noqa: E402
import surfaces  # noqa: E402

FAMILIES = ['russian_tanks', 'russian_light', 'chinese', 'wheeled', 'civil', 'weapons', 'people', 'street', 'landmarks']


def models():
    out = {}
    for f in FAMILIES:
        if not os.path.exists(os.path.join(HERE, f + '.py')):
            continue
        m = importlib.import_module(f)
        for name, spec in m.MODELS.items():
            out[name] = spec
    return out


def args():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    o = {'only': None, 'out': 'assets/models', 'look': None, 'draft': False, 'shape': False}
    i = 0
    while i < len(a):
        k = a[i].lstrip('-')
        if k in ('draft', 'shape'):
            o[k] = True
            i += 1
            continue
        o[k] = a[i + 1].split(',') if k == 'only' else a[i + 1]
        i += 2
    # Blender reads a relative path from the root of the drive.
    for k in ('out', 'look'):
        o[k] = os.path.abspath(o[k]) if o[k] else None
    return o


# ------------------------------------------------------------------ meshes


def mesh_of(name, groups, want_detail):
    """One Blender object from some groups: what the game draws, or what the
    baker looks at."""
    verts, faces, surf, rnd, grp, smooth = [], [], [], [], [], []
    names, skin, shade = [], [], []
    for gi, g in enumerate(groups):
        base = len(verts)
        verts += g.verts
        skin += g.skin
        shade += g.shade
        for f, s, r, d, sm in zip(g.faces, g.surf, g.rnd, g.detail, g.smooth):
            if d == (2 if want_detail else 1):
                continue
            faces.append([base + i for i in f])
            if s not in names:
                names.append(s)
            surf.append(names.index(s))
            rnd.append(r)
            grp.append(gi)
            smooth.append(sm)
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.polygons.foreach_set('material_index', surf)
    me.polygons.foreach_set('use_smooth', smooth)
    a = me.attributes.new('rnd', 'FLOAT', 'FACE')
    a.data.foreach_set('value', rnd)
    a = me.attributes.new('grp', 'INT', 'FACE')
    a.data.foreach_set('value', grp)
    a = me.attributes.new('shade', 'FLOAT', 'POINT')
    a.data.foreach_set('value', shade)
    for k, kind in enumerate(('INT', 'INT', 'FLOAT')):
        a = me.attributes.new(f'bone{k}', kind, 'POINT')
        a.data.foreach_set('value', [s[k] for s in skin])
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    bm = bmesh.new()
    bm.from_mesh(me)
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.calc_face_angle(0.0) > math.radians(42):
            e.smooth = False
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bm.to_mesh(me)
    bm.free()
    return ob, names


def dress(ob, mats):
    """Give an object its materials. Clearing the old ones forgets which face
    had which, so that is put back."""
    me = ob.data
    idx = np.zeros(len(me.polygons), dtype=np.int32)
    me.polygons.foreach_get('material_index', idx)
    me.materials.clear()
    for m in mats:
        me.materials.append(m)
    me.polygons.foreach_set('material_index', idx)


def hemisphere(n=40):
    rng = random.Random(7)
    out = []
    for i in range(n):
        z = (i + 0.5) / n
        a = i * 2.399963 + rng.random() * 0.2
        r = math.sqrt(1 - z * z)
        out.append(Vector((r * math.cos(a), r * math.sin(a), z)))
    return out


def scattered(f, step, most):
    """Places all over a face, about `step` apart, up to its very edges."""
    out = []
    vs = [v.co for v in f.verts]
    for i in range(1, len(vs) - 1):
        a, b, c = vs[0], vs[i], vs[i + 1]
        k = min(40, max(2, math.ceil(max((b - a).length, (c - a).length, (c - b).length) / step)))
        for u in range(k + 1):
            for v in range(k + 1 - u):
                s, t = u / k, v / k
                p = a * (1 - s - t) + b * s + c * t
                out.append(p.lerp((a + b + c) / 3, 0.01))
    random.Random(len(out)).shuffle(out)
    return out[:most]


def drop_hidden(ob, reach=4.0, keep=False):
    """Take away the faces nothing outside can see (inside the hull, behind
    the skirts' plates): they would use up the picture. keep: only note them
    (a sleeve's end inside the coat shows when the arm goes up)."""
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    # A bent face is split first: a point above its middle may lie under its fold.
    bmesh.ops.connect_verts_nonplanar(bm, angle_limit=math.radians(1.0), faces=bm.faces[:])
    bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
    bm.verts.index_update()
    # Each group on its own: the turret turns over the hull.
    lay = bm.faces.layers.int['grp']
    trees = {}
    for gi in {f[lay] for f in bm.faces}:
        fs = [f for f in bm.faces if f[lay] == gi]
        trees[gi] = BVHTree.FromPolygons([v.co.copy() for v in bm.verts], [[v.index for v in f.verts] for f in fs])
    rays = hemisphere()
    # The ways the game's camera can look at it, over every heading.
    eyes = []
    for k in range(16):
        a = math.tau * k / 16
        e = math.radians(36)
        eyes.append(Vector((math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e))))
    view = bm.faces.layers.float.new('view')
    gone = []
    for f in bm.faces:
        n = f.normal
        if n.length < 0.5 or f.calc_area() < 1e-8:
            gone.append(f)
            continue
        c = f.calc_center_median()
        spots = [c] + [c.lerp(v.co, 0.82) for v in f.verts]
        if f.calc_area() > 0.01:
            k = len(f.verts)
            for i in range(k):
                m = f.verts[i].co.lerp(f.verts[(i + 1) % k].co, 0.5)
                spots += [c.lerp(m, 0.9), c.lerp(m, 0.45), c.lerp(f.verts[i].co, 0.45)]
        # A long thin one (a barrel's side) can be inside something at its middle and
        # at both its ends, and bare between.
        long = max(e.calc_length() for e in f.edges)
        if long * long > 5 * f.calc_area():
            spots += [c.lerp(v.co, t) for v in f.verts for t in (0.2, 0.4, 0.6)]
        ref = Vector((0, 0, 1)) if abs(n.z) < 0.9 else Vector((1, 0, 0))
        u = n.cross(ref).normalized()
        v = n.cross(u)
        seen = 0
        tree = trees[f[lay]]
        for p in spots:
            o = p + n * 0.0015
            for r in rays:
                d = u * r.x + v * r.y + n * r.z
                hit = tree.ray_cast(o, d, reach)
                if hit[0] is None:
                    seen += 1
        if seen == 0 and f.calc_area() > 0.003:
            # Most of it may lie under something with a sliver showing: look closer.
            for p in scattered(f, 0.045, 260):
                o = p + n * 0.0015
                if any(d.dot(n) > 0.02 and tree.ray_cast(o, d, reach)[0] is None for d in eyes) or tree.ray_cast(o, n, reach)[0] is None:
                    seen = 1
                    break
        if seen == 0:
            if not keep:
                gone.append(f)
        else:
            best = 0
            for p in spots:
                o = p + n * 0.0015
                best = max(best, sum(1 for d in eyes if d.dot(n) > 0.02 and tree.ray_cast(o, d, reach)[0] is None))
            f[view] = best / len(eyes)
    n0 = len(bm.faces)
    bmesh.ops.delete(bm, geom=gone, context='FACES')
    bm.to_mesh(me)
    bm.free()
    return n0, len(gone)


# 'CONCAVE' fits the pieces into each other's hollows: slower, fuller.
PACK = os.environ.get('PACK', 'CONCAVE')


def unwrap(ob, margin, floor=0.3):
    """Cut the surface into flat pieces and lay them out, the parts the game's
    camera (always above) sees least getting less of the picture."""
    bpy.context.view_layer.objects.active = ob
    for o in bpy.context.scene.objects:
        o.select_set(o == ob)
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.0, area_weight=0.0, correct_aspect=True, scale_to_bounds=False)
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode='OBJECT')
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    uv = bm.loops.layers.uv.active
    view = bm.faces.layers.float['view']
    # Islands: faces joined by edges whose corners agree in the layout.
    seen = set()
    bm.faces.ensure_lookup_table()
    for f in bm.faces:
        if f.index in seen:
            continue
        stack, isl = [f], []
        seen.add(f.index)
        while stack:
            q = stack.pop()
            isl.append(q)
            for l in q.loops:
                for m in l.edge.link_loops:
                    g = m.face
                    if g.index in seen:
                        continue
                    a0, a1 = l[uv].uv, l.link_loop_next[uv].uv
                    b0, b1 = m[uv].uv, m.link_loop_next[uv].uv
                    if ((a0 - b1).length < 1e-5 and (a1 - b0).length < 1e-5) or ((a0 - b0).length < 1e-5 and (a1 - b1).length < 1e-5):
                        seen.add(g.index)
                        stack.append(g)
        # What no camera over the street can see needs no detail; what it can
        # see from a few sides only, a little less.
        best = max(q[view] for q in isl)
        k = 1.0 if floor >= 1.0 else floor if best == 0 else 0.7 if best < 0.15 else 1.0
        if k != 1.0:
            c = Vector((0.0, 0.0))
            cnt = 0
            for q in isl:
                for l in q.loops:
                    c += l[uv].uv
                    cnt += 1
            c /= cnt
            for q in isl:
                for l in q.loops:
                    l[uv].uv = c + (l[uv].uv - c) * k
    bm.to_mesh(me)
    bm.free()
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method='FRACTION', margin=margin, shape_method=PACK)
    bpy.ops.object.mode_set(mode='OBJECT')
    uvs = np.zeros(len(me.loops) * 2, dtype=np.float32)
    me.uv_layers.active.data.foreach_get('uv', uvs)
    uvs = uvs.reshape(-1, 2)
    # How much of the picture is used, and how many pixels a metre gets.
    area_uv = area = 0.0
    me.calc_loop_triangles()
    for t in me.loop_triangles:
        a, b, c = (uvs[i] for i in t.loops)
        area_uv += abs((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2
        area += t.area
    return area_uv, area


# ------------------------------------------------------------------ baking


def engine(samples):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = samples
    sc.cycles.use_denoising = False
    sc.cycles.use_adaptive_sampling = False
    sc.cycles.max_bounces = 0
    sc.cycles.device = 'CPU'
    sc.view_settings.view_transform = 'Standard'


def bake(low, model, groups, size, samples, reach):
    """Bake each group from its full detail onto the low mesh's picture."""
    engine(samples)
    images = {}
    for stage in ('colour', 'mask'):
        img = bpy.data.images.new(f'bake.{stage}', size, size, alpha=False, float_buffer=True, is_data=True)
        img.pixels.foreach_set(np.full(size * size * 4, BARE, dtype=np.float32))
        images[stage] = img
    # One low object for each group, sharing the layout.
    lows = []
    for gi, g in enumerate(groups):
        me = low.data.copy()
        bm = bmesh.new()
        bm.from_mesh(me)
        lay = bm.faces.layers.int['grp']
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[lay] != gi], context='FACES')
        bm.to_mesh(me)
        bm.free()
        ob = bpy.data.objects.new(f'low.{g.name}', me)
        bpy.context.scene.collection.objects.link(ob)
        ob.hide_render = True
        lows.append(ob)
    low.hide_render = True
    target = bpy.data.materials.new('target')
    target.use_nodes = True
    tn = target.node_tree.nodes.new('ShaderNodeTexImage')
    target.node_tree.nodes.active = tn
    for ob in lows:
        ob.data.materials.clear()
        ob.data.materials.append(target)
        ob.data.polygons.foreach_set('material_index', [0] * len(ob.data.polygons))
    for gi, g in enumerate(groups):
        if not len(lows[gi].data.polygons):
            continue
        high, names = mesh_of(f'high.{g.name}', [g], True)
        for stage in ('colour', 'mask'):
            dress(high, [surfaces.build(n, model, stage) for n in names])
            tn.image = images[stage]
            for o in bpy.context.scene.objects:
                o.select_set(False)
            high.select_set(True)
            lows[gi].select_set(True)
            lows[gi].hide_render = False
            bpy.context.view_layer.objects.active = lows[gi]
            bpy.ops.object.bake(type='EMIT', use_selected_to_active=True, cage_extrusion=reach, max_ray_distance=reach * 2.2, margin=0, use_clear=False)
            lows[gi].hide_render = True
        bpy.data.objects.remove(high)
    for ob in lows:
        bpy.data.objects.remove(ob)
    out = {}
    for stage, img in images.items():
        px = np.empty(size * size * 4, dtype=np.float32)
        img.pixels.foreach_get(px)
        out[stage] = fill_bare(px.reshape(size, size, 4)[..., :3].copy(), max(4, size // 128))
        bpy.data.images.remove(img)
    return out


# What a pixel holds before anything is baked on it.
BARE = -9.0


def fill_bare(px, reach):
    """Carry the colour at the edge of every piece a few pixels over the bare ground
    between them. Over nothing else: groups share the picture, and a margin laid by
    each bake ran white snow into the shapes next to it."""
    bare = px[..., 0] < -1.0
    px[bare] = 0.0
    for _ in range(reach):
        if not bare.any():
            break
        full = (~bare).astype(np.float32)
        total = np.zeros_like(px)
        count = np.zeros(bare.shape, dtype=np.float32)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)):
            total += np.roll(px * full[..., None], (dy, dx), (0, 1))
            count += np.roll(full, (dy, dx), (0, 1))
        near = bare & (count > 0)
        px[near] = total[near] / count[near][:, None]
        bare = bare & ~near
    return px


def to_srgb(a):
    a = np.clip(a, 0.0, 1.0)
    return np.where(a <= 0.0031308, a * 12.92, 1.055 * np.power(a, 1 / 2.4) - 0.055)


def save_jpg(path, rgb, quality):
    """rgb: what goes in the file, 0 to 1, bottom row first."""
    h, w = rgb.shape[:2]
    img = bpy.data.images.new('save', w, h, alpha=False)
    px = np.ones((h, w, 4), dtype=np.float32)
    px[..., :3] = rgb
    img.colorspace_settings.name = 'sRGB'
    img.pixels.foreach_set(px.ravel())
    img.update()
    img.file_format = 'JPEG'
    img.filepath_raw = path
    img.save(filepath=path, quality=quality)
    bpy.data.images.remove(img)


# ------------------------------------------------------------------ the file


def export(path, low, groups, points, model):
    """The shape as the game reads it (crates/sim/src/model.rs):

    'NEM1', the length of a JSON head (u32), the head, then for each group its
    vertices and its triangles. A vertex is 16 bytes: x, y, z as u16 across the
    group's box, the two bones it hangs on as u8, the normal as three i8 and
    the second bone's share (0 to 127), u and v as u16. A triangle is three u16
    (groups stay under 65,536 vertices).

    The authoring frame (+Y ahead, +Z up, +X right) becomes the game's (+Z
    ahead, +Y up, +X left): (x, y, z) -> (-x, z, y).
    """
    me = low.data
    me.calc_loop_triangles()
    uv = np.zeros(len(me.loops) * 2, dtype=np.float32)
    me.uv_layers.active.data.foreach_get('uv', uv)
    uv = uv.reshape(-1, 2)
    nor = np.zeros(len(me.loops) * 3, dtype=np.float32)
    me.corner_normals.foreach_get('vector', nor)
    nor = nor.reshape(-1, 3)
    co = np.zeros(len(me.vertices) * 3, dtype=np.float32)
    me.vertices.foreach_get('co', co)
    co = co.reshape(-1, 3)
    grp = np.zeros(len(me.polygons), dtype=np.int32)
    me.attributes['grp'].data.foreach_get('value', grp)
    hang = []
    for k, kind in enumerate((np.int32, np.int32, np.float32)):
        a = np.zeros(len(me.vertices), dtype=kind)
        me.attributes[f'bone{k}'].data.foreach_get('value', a)
        hang.append(a)
    head = {'groups': [], 'points': {k: [round(-p[0], 4), round(p[2], 4), round(p[1], 4)] for k, p in points.items()}}
    blob = b''
    stats = {}
    for gi, g in enumerate(groups):
        seen, verts, tris = {}, [], []
        for t in me.loop_triangles:
            if grp[t.polygon_index] != gi:
                continue
            tri = []
            for li in t.loops:
                v = me.loops[li].vertex_index
                p = co[v]
                n = nor[li]
                w = uv[li]
                q = (-p[0], p[2], p[1])
                m = (-n[0], n[2], n[1])
                key = (v, round(m[0] * 100), round(m[1] * 100), round(m[2] * 100), round(w[0] * 60000), round(w[1] * 60000))
                i = seen.get(key)
                if i is None:
                    i = seen[key] = len(verts)
                    # The picture's first row is its top.
                    verts.append((q, m, (w[0], 1.0 - w[1]), (int(hang[0][v]) | int(hang[1][v]) << 8, float(hang[2][v]))))
                tri.append(i)
            tris.append(tri)
        if not tris:
            continue
        assert len(verts) < 65536, f'{g.name}: {len(verts)} vertices'
        pos = np.array([v[0] for v in verts], dtype=np.float64)
        lo, hi = pos.min(0), pos.max(0)
        span = np.maximum(hi - lo, 1e-6)
        rec = np.zeros(len(verts), dtype=[('p', '<u2', 4), ('n', 'i1', 4), ('t', '<u2', 2)])
        rec['p'][:, :3] = np.round((pos - lo) / span * 65535)
        rec['p'][:, 3] = [v[3][0] for v in verts]
        rec['n'][:, 3] = [round(v[3][1] * 127) for v in verts]
        nn = np.array([v[1] for v in verts], dtype=np.float64)
        nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-9)
        rec['n'][:, :3] = np.round(nn * 127)
        rec['t'] = np.round(np.clip(np.array([v[2] for v in verts]), 0, 1) * 65535)
        idx = np.array(tris, dtype='<u2')
        head['groups'].append({'name': g.name, 'verts': len(verts), 'tris': len(tris), 'lo': [round(float(x), 5) for x in lo], 'hi': [round(float(x), 5) for x in hi]})
        blob += rec.tobytes() + idx.tobytes()
        stats[g.name] = (len(tris), len(verts), lo, hi)
    text = json.dumps(head, separators=(',', ':')).encode()
    text += b' ' * (-len(text) % 4)
    with open(path, 'wb') as f:
        f.write(b'NEM1' + struct.pack('<I', len(text)) + text + blob)
    return stats


# ------------------------------------------------------------------ a look at it


def look(name, low, groups, pics, path, model, quick, snow=True):
    """Render the finished model the way the game sees it."""
    sc = bpy.context.scene
    for o in list(sc.objects):
        if o != low:
            bpy.data.objects.remove(o)
    low.hide_render = False
    col, mask = pics['colour'], pics['mask']
    if snow and not model.get('person'):
        s = mask[..., :1]
        white = np.array([0.80, 0.84, 0.90])[None, None]
        col = col * (1 - s) + white * (0.55 + 0.45 * mask[..., 1:2]) * s
    size = col.shape[0]
    img = bpy.data.images.new('look', size, size, alpha=False, float_buffer=True, is_data=True)
    px = np.ones((size, size, 4), dtype=np.float32)
    px[..., :3] = col
    img.pixels.foreach_set(px.ravel())
    img.update()
    mat = bpy.data.materials.new('look')
    mat.use_nodes = True
    nt = mat.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    b.inputs['Roughness'].default_value = 0.8
    t = nt.nodes.new('ShaderNodeTexImage')
    t.image = img
    nt.links.new(t.outputs[0], b.inputs['Base Color'])
    low.data.materials.clear()
    low.data.materials.append(mat)
    low.data.polygons.foreach_set('material_index', [0] * len(low.data.polygons))
    lo = np.array([min(v.co[i] for v in low.data.vertices) for i in range(3)])
    hi = np.array([max(v.co[i] for v in low.data.vertices) for i in range(3)])
    mid = (lo + hi) / 2
    span = float(np.linalg.norm(hi - lo))
    bpy.ops.mesh.primitive_plane_add(size=200, location=(0, 0, 0 if lo[2] > -0.03 else lo[2]))
    floor = bpy.context.object
    fm = bpy.data.materials.new('floor')
    fm.use_nodes = True
    next(n for n in fm.node_tree.nodes if n.type == 'BSDF_PRINCIPLED').inputs['Base Color'].default_value = (0.62, 0.66, 0.72, 1)
    floor.data.materials.append(fm)
    sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
    sun.data.energy = 3.2
    sun.data.angle = math.radians(1.5)
    sun.data.color = (1.0, 0.88, 0.74)
    sun.rotation_euler = (math.radians(66), 0, math.radians(28))
    sc.collection.objects.link(sun)
    w = bpy.data.worlds.new('w')
    w.use_nodes = True
    w.node_tree.nodes['Background'].inputs[0].default_value = (0.55, 0.68, 0.95, 1)
    w.node_tree.nodes['Background'].inputs[1].default_value = 0.75
    sc.world = w
    cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam'))
    cam.data.type = 'ORTHO'
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = 5 if quick else 14
    sc.cycles.max_bounces = 3
    sc.cycles.use_denoising = True
    sc.render.resolution_x, sc.render.resolution_y = 1000, 680
    sc.view_settings.view_transform = 'AgX'
    # Wide enough for something long, high enough for something tall.
    tall = (hi[2] - lo[2]) * math.cos(math.radians(36)) + math.hypot(hi[0] - lo[0], hi[1] - lo[1]) * math.sin(math.radians(36))
    cam.data.ortho_scale = max(span * 0.98, tall * 1.05 * 1000 / 680) if tall > span * 0.75 else span * 0.98
    tiles = []
    for az in (35, 215, 125, 300):
        a = math.radians(az)
        el = math.radians(36)
        d = Vector((math.sin(a) * math.cos(el), math.cos(a) * math.cos(el), math.sin(el)))
        cam.location = Vector(mid) + d * 60
        cam.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
        f = f'{path}.{az}.png'
        sc.render.filepath = f
        bpy.ops.render.render(write_still=True)
        im = bpy.data.images.load(f)
        p = np.empty(im.size[0] * im.size[1] * 4, dtype=np.float32)
        im.pixels.foreach_get(p)
        tiles.append(p.reshape(im.size[1], im.size[0], 4))
        bpy.data.images.remove(im)
        os.remove(f)
    sheet = np.concatenate([np.concatenate(tiles[2:], 1), np.concatenate(tiles[:2], 1)], 0)
    save_jpg(path + '.jpg', sheet[..., :3], 90)


def build(name, spec, o):
    t0 = time.time()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit.start(spec.get('seed', 1))
    spec['make']()
    groups = list(kit.S.groups.values())
    low, _ = mesh_of('low', groups, False)
    n0, gone = drop_hidden(low, keep=spec.get('keep', False))
    size = spec.get('pixels', 1536)
    used, area = unwrap(low, 1.6 / size, spec.get('floor', 0.3))
    tris = sum(len(p.vertices) - 2 for p in low.data.polygons)
    print(f'MODEL {name}: {tris} triangles ({gone} of {n0} faces hidden), {area:.0f} m2, {used * 100:.0f}% of the picture, {math.sqrt(used * size * size / area):.0f} px/m')
    if o['shape']:
        return
    bake_size = size // 2 if o['draft'] else size
    samples = 12 if o['draft'] else spec.get('samples', 32)
    pics = bake(low, spec, groups, bake_size, samples, spec.get('reach', 0.035))
    t1 = time.time()
    os.makedirs(o['out'], exist_ok=True)
    stats = export(os.path.join(o['out'], name + '.nem'), low, groups, kit.S.points, spec)
    save_jpg(os.path.join(o['out'], name + '.jpg'), to_srgb(pics['colour']), 88)
    m = pics['mask']
    half = m.reshape(bake_size // 2, 2, bake_size // 2, 2, 3).mean((1, 3))
    save_jpg(os.path.join(o['out'], name + '.mask.jpg'), np.clip(half, 0, 1), 85)
    for g, (nt, nv, lo, hi) in stats.items():
        print(f'  {g}: {nt} triangles, {nv} vertices, x {lo[0]:.2f}..{hi[0]:.2f}  y {lo[1]:.2f}..{hi[1]:.2f}  z {lo[2]:.2f}..{hi[2]:.2f}')
    if o['look']:
        os.makedirs(o['look'], exist_ok=True)
        turret = spec.get('mount')
        if turret:
            # Put the turret where the game puts it.
            lay = low.data.attributes['grp']
            ids = [i for i, g in enumerate(groups) if g.name == 'turret']
            moved = set()
            for p in low.data.polygons:
                if lay.data[p.index].value in ids:
                    moved.update(p.vertices)
            for v in moved:
                low.data.vertices[v].co.z += turret
        look(name, low, groups, pics, os.path.join(o['look'], name), spec, o['draft'])
    print(f'  bake {t1 - t0:.0f} s, all {time.time() - t0:.0f} s')


def main():
    o = args()
    all_models = models()
    for name, spec in all_models.items():
        if o['only'] and name not in o['only']:
            continue
        build(name, spec, o)


main()
