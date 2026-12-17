"""What the models are made of.

Every surface is a small Cycles material that only gives off a colour, so a
bake writes it straight to a picture. Two pictures come out of each model:

- colour: paint, camouflage, wear on the edges, dirt from the ground up, dark
  in the hollows;
- mask: red where snow would lie, green how open the place is, blue how worn
  and broken. The game mixes snow, soot and rust with it (models.rs), so one
  bake gives the winter vehicle, the summer one and the burnt-out one. On a
  car blue is over a half where its paint is, for the game to dye, and less under
  dirt; on people red and green are the coat and the trousers.
"""

import bpy


def srgb(h):
    """'#6b7352' or (r, g, b) 0-255 to linear."""
    if isinstance(h, str):
        h = h.lstrip('#')
        h = tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))
    f = lambda c: c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return tuple(f(c / 255.0) for c in h)


# Colour, how much the tone wanders, how worn the edges are and with what,
# how much dirt and snow it takes.
BASE = {
    'paint': dict(col='#5b6142', var=0.16, wear=0.55, dirt=0.75, snow=1.0, camo=True),
    'paint2': dict(col='#4c5238', var=0.18, wear=0.6, dirt=0.7, snow=0.9, camo=True),
    'era': dict(col='#565c3f', var=0.16, wear=0.6, dirt=0.55, snow=0.85, camo=True, part=0.12),
    'canvas': dict(col='#6f6a4c', var=0.22, wear=0.15, dirt=0.5, snow=1.0, part=0.15),
    'steel': dict(col='#3a3c3b', var=0.25, wear=0.7, dirt=0.45, snow=0.5),
    'track': dict(col='#463f37', var=0.4, wear=1.0, dirt=1.0, snow=0.35, wearcol='#8d8a83'),
    'rubber': dict(col='#26272a', var=0.2, wear=0.2, dirt=1.0, snow=0.3),
    'soot': dict(col='#121212', var=0.3, wear=0.0, dirt=0.1, snow=0.0),
    'rust': dict(col='#5d3c28', var=0.4, wear=0.3, dirt=0.4, snow=0.6),
    'wood': dict(col='#7a5f41', var=0.35, wear=0.2, dirt=0.4, snow=0.9),
    'cable': dict(col='#4b4742', var=0.3, wear=0.5, dirt=0.3, snow=0.7),
    'glass': dict(col='#1b2a33', var=0.1, wear=0.0, dirt=0.15, snow=0.2),
    'light': dict(col='#cfd3c8', var=0.05, wear=0.0, dirt=0.3, snow=0.1),
    'lightred': dict(col='#8c1d16', var=0.05, wear=0.0, dirt=0.3, snow=0.1),
    'white': dict(col='#dcdcd4', var=0.12, wear=0.25, dirt=0.35, snow=0.4, wearcol='#5b6142'),
    'red': dict(col='#b02a22', var=0.1, wear=0.2, dirt=0.3, snow=0.2),
    'yellow': dict(col='#c79a2e', var=0.1, wear=0.2, dirt=0.3, snow=0.5),
    'blue': dict(col='#2c6fb4', var=0.08, wear=0.15, dirt=0.25, snow=0.2),
    'orange': dict(col='#a8582a', var=0.1, wear=0.2, dirt=0.3, snow=0.5),
    'gunmetal': dict(col='#2b2c2e', var=0.25, wear=0.6, dirt=0.15, snow=0.2, wearcol='#77797b'),
    'polymer': dict(col='#222326', var=0.15, wear=0.2, dirt=0.15, snow=0.2),
    # Cars. tint 3: the game gives the paint its colour.
    'lacquer': dict(col='#a0a0a0', var=0.04, wear=0.10, dirt=1.2, snow=1.0, tint=3, part=0.02, wearcol='#8a8784'),
    'alloy': dict(col='#9a9da0', var=0.08, wear=0.2, dirt=0.35, snow=0.2),
    'tyre': dict(col='#232427', var=0.2, wear=0.1, dirt=0.40, snow=0.2),
    'snow': dict(col='#dfe6ee', var=0.05, wear=0.0, dirt=0.06, snow=1.0),
    'cover': dict(col='#70744f', var=0.12, wear=0.1, dirt=0.6, snow=0.8, camo='print', wearcol='#a39f84'),
    'bin': dict(col='#2c5a3c', var=0.12, wear=0.25, dirt=0.7, snow=0.8, wearcol='#5c8468'),
    'bin_grey': dict(col='#4b5157', var=0.12, wear=0.25, dirt=0.7, snow=0.8, wearcol='#7d8389'),
    # People. tint: the game gives the cloth its colour (1 the coat's, 2 the
    # trousers'); here it is only light and dark.
    'coat': dict(col='#a0a0a0', var=0.10, wear=0.12, dirt=0.18, tint=1, wearcol='#c4c4c4'),
    'coat_dark': dict(col='#747474', var=0.10, wear=0.10, dirt=0.18, tint=1, wearcol='#a0a0a0'),
    'coat_light': dict(col='#c2c2c2', var=0.10, wear=0.10, dirt=0.18, tint=1, wearcol='#dddddd'),
    'trousers': dict(col='#a0a0a0', var=0.12, wear=0.12, dirt=0.75, tint=2, wearcol='#c8c8c8'),
    'suit': dict(col='#c6cac8', var=0.07, wear=0.10, dirt=0.55, camo='blots', wearcol='#e4e6e4'),
    'nylon': dict(col='#4a513a', var=0.16, wear=0.22, dirt=0.35, part=0.10, wearcol='#7d8068'),
    'strap': dict(col='#33382a', var=0.12, wear=0.2, dirt=0.3, wearcol='#6b6e58'),
    'rig': dict(col='#6a6646', var=0.18, wear=0.25, dirt=0.35, part=0.12, wearcol='#98916c'),
    'shell': dict(col='#50583f', var=0.12, wear=0.35, dirt=0.25, wearcol='#858a6c'),
    'shell_dark': dict(col='#33392f', var=0.12, wear=0.35, dirt=0.25, wearcol='#6b7060'),
    'band_red': dict(col='#b4261e', var=0.08, wear=0.1, dirt=0.25, wearcol='#c8605a'),
    'band_blue': dict(col='#2a78cf', var=0.08, wear=0.1, dirt=0.2, wearcol='#6ea2dc'),
    'skin': dict(col='#c08f72', var=0.10, wear=0.0, dirt=0.0),
    'skin_red': dict(col='#b6735d', var=0.10, wear=0.0, dirt=0.0),
    'lips': dict(col='#8d5146', var=0.05, wear=0.0, dirt=0.0),
    'hair': dict(col='#1c1918', var=0.25, wear=0.0, dirt=0.0),
    'hair_grey': dict(col='#8f8b86', var=0.2, wear=0.0, dirt=0.0),
    'eye': dict(col='#17120f', var=0.0, wear=0.0, dirt=0.0),
    'fur': dict(col='#5e452f', var=0.55, wear=0.35, dirt=0.1, wearcol='#8d6c4a'),
    'fur_pale': dict(col='#9a8a72', var=0.45, wear=0.35, dirt=0.1, wearcol='#c9bca4'),
    'wool': dict(col='#a32a25', var=0.22, wear=0.2, dirt=0.12, wearcol='#c96a5c'),
    'wool_dark': dict(col='#3c4047', var=0.22, wear=0.2, dirt=0.12, wearcol='#6b7078'),
    'greatcoat': dict(col='#59603c', var=0.12, wear=0.14, dirt=0.3, wearcol='#7f8560'),
    'leather': dict(col='#2b2521', var=0.2, wear=0.45, dirt=0.75, wearcol='#6a5c50'),
    'sole': dict(col='#191919', var=0.1, wear=0.2, dirt=0.9),
    'glove': dict(col='#2f302c', var=0.15, wear=0.25, dirt=0.2, wearcol='#5c5d55'),
    'glove_work': dict(col='#8b8371', var=0.18, wear=0.2, dirt=0.3, wearcol='#b5ad99'),
    'mask_cloth': dict(col='#3b3f36', var=0.12, wear=0.1, dirt=0.1, wearcol='#5d6155'),
    'satchel': dict(col='#5d6040', var=0.2, wear=0.4, dirt=0.35, wearcol='#938f68'),
    'brass': dict(col='#b08c3c', var=0.1, wear=0.3, dirt=0.1, wearcol='#e0c478'),
    'lens': dict(col='#101a1c', var=0.1, wear=0.0, dirt=0.05),
    'tan': dict(col='#6b664c', var=0.12, wear=0.35, dirt=0.15, wearcol='#938d70'),
    'bottle': dict(col='#21452a', var=0.1, wear=0.15, dirt=0.05, wearcol='#5f8a68'),
    'rope': dict(col='#b3a583', var=0.15, wear=0.1, dirt=0.4, snow=0.4),
    'rag': dict(col='#9c8f78', var=0.25, wear=0.2, dirt=0.3, wearcol='#c9bda6'),
    # What stands in the street (street.py).
    'sack': dict(col='#8c8165', var=0.20, wear=0.30, dirt=0.55, snow=1.0, part=0.18, wearcol='#b5aa88'),
    'sew': dict(col='#5f553f', var=0.1, wear=0.1, dirt=0.4, snow=0.8),
    'rust_paint': dict(col='#41605a', var=0.30, wear=0.9, dirt=0.5, snow=0.8, wearcol='#7d4b2d'),
    'rust_iron': dict(col='#6a4731', var=0.40, wear=0.5, dirt=0.4, snow=0.7, wearcol='#9c7c64'),
    'burnt_iron': dict(col='#4a3226', var=0.50, wear=0.6, dirt=0.3, snow=0.0, wearcol='#8d5d3e'),
    'char': dict(col='#1b1715', var=0.5, wear=0.3, dirt=0.0, snow=0.0, wearcol='#5a4a3e'),
    'embers': dict(col='#f07a1e', var=0.9, wear=0.0, dirt=0.0, snow=0.0),
    'concrete': dict(col='#918f88', var=0.14, wear=0.35, dirt=0.75, snow=1.0, wearcol='#bab7ae'),
    'concrete_raw': dict(col='#b9b3a6', var=0.2, wear=0.1, dirt=0.2, snow=0.6),
    'hazard': dict(col='#b6382b', var=0.15, wear=0.8, dirt=0.4, snow=0.4, wearcol='#9c9a92'),
    'earth': dict(col='#4e4034', var=0.40, wear=0.2, dirt=0.1, snow=1.0, part=0.15, wearcol='#6f604f'),
    'pit': dict(col='#2c241e', var=0.35, wear=0.0, dirt=0.1, snow=0.35),
    'plank': dict(col='#7e6748', var=0.30, wear=0.3, dirt=0.5, snow=0.9, part=0.25, wearcol='#a78f6e'),
    'log': dict(col='#5b4b39', var=0.35, wear=0.3, dirt=0.4, snow=0.9, part=0.15, wearcol='#8c7454'),
    'tarp': dict(col='#666b50', var=0.14, wear=0.15, dirt=0.3, snow=0.9, camo='quilt', wearcol='#8f927c'),
    'tarp_blue': dict(col='#2f62a3', var=0.14, wear=0.15, dirt=0.3, snow=0.6, wearcol='#7fa3cc'),
    'olive': dict(col='#4f5537', var=0.12, wear=0.45, dirt=0.35, snow=0.9, wearcol='#8d8d70'),
    'carton': dict(col='#a8865c', var=0.12, wear=0.15, dirt=0.2, snow=0.6, part=0.12, wearcol='#c4a47c'),
    'cabbage': dict(col='#a3b880', var=0.25, wear=0.2, dirt=0.05, snow=0.2, part=0.2, wearcol='#dfe6c8'),
    'potato': dict(col='#a68d60', var=0.2, wear=0.1, dirt=0.1, snow=0.2, part=0.2),
    'mandarin': dict(col='#e2842c', var=0.12, wear=0.0, dirt=0.0, snow=0.2, part=0.12),
    # The landmarks (landmarks.py); their colours are look.json's.
    'turf': dict(col='#39532f', var=0.42, wear=0.0, dirt=0.10, snow=0.85, part=0.06, leaf=0.050),
    'turf_light': dict(col='#4f6a38', var=0.42, wear=0.0, dirt=0.10, snow=0.85, part=0.06, leaf=0.050),
    'shrub': dict(col='#34492c', var=0.55, wear=0.25, dirt=0.10, snow=1.0, part=0.20, wearcol='#5f7447', leaf=0.065),
    'granite': dict(col='#85827e', var=0.16, wear=0.25, dirt=0.5, snow=1.0, wearcol='#a9a7a2'),
    'granite_red': dict(col='#7a3a36', var=0.14, wear=0.20, dirt=0.35, snow=1.0, wearcol='#9c6660'),
    'gold': dict(col='#c8a03e', var=0.12, wear=0.35, dirt=0.15, snow=0.4, wearcol='#ecd99a'),
    'bronze': dict(col='#554b41', var=0.30, wear=0.75, dirt=0.15, snow=0.8, part=0.0, wearcol='#8f8068'),
    'bronze_green': dict(col='#36635a', var=0.40, wear=0.60, dirt=0.15, snow=0.8, part=0.0, wearcol='#86aba0'),
    'bag_red': dict(col='#b51f24', var=0.10, wear=0.20, dirt=0.30, snow=0.8, part=0.0, wearcol='#c65a52'),
    'silver': dict(col='#cfd6d4', var=0.08, wear=0.0, dirt=0.15, snow=0.2),
    'board_iron': dict(col='#4c6a70', var=0.16, wear=0.35, dirt=0.25, snow=0.5, part=0.0, wearcol='#8aa2a4'),
    'navy': dict(col='#244d8f', var=0.12, wear=0.35, dirt=0.35, snow=0.6, wearcol='#8fa3bf'),
    'teal': dict(col='#1f6e78', var=0.14, wear=0.45, dirt=0.25, snow=0.8, part=0.03, wearcol='#5f9ca0'),
    # What flies.
    'drone_grey': dict(col='#84888b', var=0.08, wear=0.15, dirt=0.05, snow=0.0),
    'carbon': dict(col='#222326', var=0.12, wear=0.15, dirt=0.05, snow=0.0, wearcol='#55575a'),
    'lancet': dict(col='#9aa0a2', var=0.07, wear=0.15, dirt=0.05, snow=0.0, wearcol='#c8cccc'),
    'green_lamp': dict(col='#3fd46e', var=0.0, wear=0.0, dirt=0.0, snow=0.0),
}


class Nodes:
    """Shader nodes as plain arithmetic."""

    def __init__(self, mat):
        self.t = mat.node_tree
        self.t.nodes.clear()

    def n(self, kind, **props):
        node = self.t.nodes.new('ShaderNode' + kind)
        for k, v in props.items():
            setattr(node, k, v)
        return node

    def put(self, node, key, v):
        sock = node.inputs[key]
        if isinstance(v, bpy.types.NodeSocket):
            self.t.links.new(v, sock)
        elif isinstance(v, (tuple, list)) and sock.type == 'RGBA':
            sock.default_value = (*v[:3], 1.0)
        else:
            sock.default_value = v

    def m(self, op, a, b=0.0, c=None, clamp=False):
        node = self.n('Math', operation=op, use_clamp=clamp)
        self.put(node, 0, a)
        self.put(node, 1, b)
        if c is not None:
            self.put(node, 2, c)
        return node.outputs[0]

    def vec(self, op, a, b=None, scale=None):
        node = self.n('VectorMath', operation=op)
        self.put(node, 0, a)
        if b is not None:
            self.put(node, 1, b)
        if scale is not None:
            self.put(node, 'Scale', scale)
        return node.outputs['Value'] if op in ('DOT_PRODUCT', 'LENGTH') else node.outputs[0]

    def mix(self, t, a, b, mode='MIX'):
        node = self.n('MixRGB', blend_type=mode)
        self.put(node, 'Fac', t)
        self.put(node, 'Color1', a)
        self.put(node, 'Color2', b)
        return node.outputs[0]

    def step(self, v, lo, hi):
        node = self.n('MapRange', interpolation_type='SMOOTHSTEP')
        self.put(node, 'Value', v)
        node.inputs['From Min'].default_value = lo
        node.inputs['From Max'].default_value = hi
        return node.outputs[0]

    def noise(self, p, scale, detail=4.0, rough=0.55):
        node = self.n('TexNoise')
        self.put(node, 'Vector', p)
        node.inputs['Scale'].default_value = scale
        node.inputs['Detail'].default_value = detail
        node.inputs['Roughness'].default_value = rough
        return node.outputs[0]


# Camouflage: what the hull is painted in.
CAMO = {
    'green': None,
    # Russian green under a winter whitewash brushed on and rubbing off.
    'wash': dict(kind='wash', col='#c4c6bd', amount=0.53),
    'wash_light': dict(kind='wash', col='#c4c6bd', amount=0.60),
    # The PLA's pixel pattern, in its winter greys and greens.
    'digital': dict(kind='digital', cols=['#4a5a41', '#7c8264', '#2f3a33', '#a9ab97'], cell=0.085),
    'digital_winter': dict(kind='digital', cols=['#59654f', '#b9bdb3', '#39443c', '#8d9484'], cell=0.085),
    # Printed tarpaulin.
    'quilt': dict(kind='blots', cols=['#5b6650', '#8c8f7c'], amount=0.55),
    # The quilted cotton covers cars are wrapped in for the winter, printed in
    # soldiers' greens and browns.
    'print': dict(kind='blots', cols=['#39452f', '#5c4a37', '#a29c79'], amount=0.555, scale=2.7),
    # A white winter suit with broken patches of green and grey.
    'blots': dict(kind='blots', cols=['#5f6850', '#8b9189'], amount=0.60),
}


def build(surface, model, stage):
    """The material of `surface` on this model. stage: 'colour' or 'mask'."""
    spec = dict(BASE[surface])
    spec.update(model.get('surfaces', {}).get(surface, {}))
    name = f'{surface}.{stage}'
    old = bpy.data.materials.get(name)
    if old:
        bpy.data.materials.remove(old)
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    g = Nodes(mat)
    tc = g.n('TexCoord').outputs['Object']
    geo = g.n('NewGeometry')
    nor = geo.outputs['Normal']
    xyz = g.n('SeparateXYZ')
    g.put(xyz, 0, tc)
    nz = g.n('SeparateXYZ')
    g.put(nz, 0, nor)
    z, up = xyz.outputs[2], nz.outputs[2]
    rnd = g.n('Attribute', attribute_name='rnd').outputs['Fac']
    size = model.get('size', 1.0)  # 1 for a vehicle, about 0.2 for a man or a gun

    near = g.n('AmbientOcclusion', samples=8)
    near.inputs['Distance'].default_value = 0.10 * size
    ao_near = near.outputs['AO']
    far = g.n('AmbientOcclusion', samples=8)
    far.inputs['Distance'].default_value = 0.55 * size
    ao_far = far.outputs['AO']
    bev = g.n('Bevel', samples=6)
    bev.inputs['Radius'].default_value = 0.022 * size
    edge = g.m('SUBTRACT', 1.0, g.vec('DOT_PRODUCT', bev.outputs[0], nor))
    edge = g.m('MULTIPLY', edge, ao_near)  # an outer edge, not a corner between parts

    fine = g.noise(tc, 34.0 / size, 5)
    mid = g.noise(tc, 5.5 / size, 5)
    big = g.noise(tc, 1.1 / size, 3)

    def slush():
        """How thick the road's dirt lies: most of it low down."""
        low = g.m('ADD', g.m('SUBTRACT', 1.0, g.m('DIVIDE', z, 1.05 * model.get('ground', 0.8))), g.m('MULTIPLY', g.m('SUBTRACT', mid, 0.5), 1.1))
        return g.m('MULTIPLY', g.step(low, 0.05, 0.95), 0.72 * spec['dirt'])

    if stage == 'mask' and model.get('person'):
        c = g.n('CombineXYZ')
        g.put(c, 0, 1.0 if spec.get('tint') == 1 else 0.0)
        g.put(c, 1, 1.0 if spec.get('tint') == 2 else 0.0)
        out = c.outputs[0]
    elif stage == 'mask':
        # Snow: flat, open to the sky, and patchy; it stays in the corners.
        lie = g.step(up, 0.62, 0.90)
        patch = g.step(g.m('ADD', g.m('ADD', g.m('MULTIPLY', big, 0.75), g.m('MULTIPLY', mid, 0.55)), g.m('MULTIPLY', g.m('SUBTRACT', 1.0, ao_far), 0.42)), 0.60, 0.74)
        snow = g.m('MULTIPLY', g.m('MULTIPLY', lie, patch), spec.get('snow', 0.5) * model.get('snow', 1.0))
        snow = g.m('MULTIPLY', snow, g.step(ao_far, 0.10, 0.38))
        # Broad patches, and a little grain in them.
        slow = g.noise(g.vec('ADD', tc, (5.3, 17.1, 2.9)), 0.62 / size, 4, 0.55)
        worn = g.m('ADD', g.m('MULTIPLY', g.step(slow, 0.30, 0.70), 0.76), g.m('ADD', g.m('MULTIPLY', mid, 0.16), g.m('MULTIPLY', fine, 0.08)), clamp=True)
        c = g.n('CombineXYZ')
        g.put(c, 0, snow)
        g.put(c, 1, g.m('ADD', g.m('MULTIPLY', ao_near, 0.4), g.m('MULTIPLY', ao_far, 0.6)))
        if not model.get('paint'):
            g.put(c, 2, worn)
        elif spec.get('tint') == 3:
            # Less of it where the dirt is: dirt is the same on every car.
            bare = g.m('SUBTRACT', 1.0, g.step(slush(), 0.06, 0.56))
            g.put(c, 2, g.m('MULTIPLY', bare, g.m('ADD', 0.5, g.m('MULTIPLY', worn, 0.5))))
        else:
            g.put(c, 2, 0.0)
        out = c.outputs[0]
    else:
        col = srgb(spec['col'])
        out = col
        # True: whatever the whole model is painted in; a name: this cloth's own.
        camo = spec.get('camo')
        camo = CAMO[model.get('camo', 'green') if camo is True else camo] if camo else None
        if camo and camo['kind'] == 'digital':
            snap = g.n('VectorMath', operation='SNAP')
            g.put(snap, 0, tc)
            snap.inputs[1].default_value = (camo['cell'],) * 3
            n1 = g.noise(snap.outputs[0], 0.85, 3, 0.6)
            n2 = g.noise(g.vec('ADD', snap.outputs[0], (13.1, 4.7, 9.3)), 1.25, 3, 0.65)
            cs = [srgb(c) for c in camo['cols']]
            out = g.mix(g.m('GREATER_THAN', n1, 0.53), cs[0], cs[1])
            out = g.mix(g.m('GREATER_THAN', n2, 0.565), out, cs[2])
            out = g.mix(g.m('GREATER_THAN', g.noise(g.vec('ADD', snap.outputs[0], (-7.9, 21.0, 2.2)), 1.5, 2, 0.6), 0.61), out, cs[3])
        elif camo and camo['kind'] == 'wash':
            brush = g.noise(g.vec('MULTIPLY', tc, (1.0, 1.0, 0.45)), 1.5, 8, 0.72)
            t = g.step(brush, camo['amount'] - 0.025, camo['amount'] + 0.035)
            t = g.m('MULTIPLY', t, g.m('SUBTRACT', 1.0, g.m('MULTIPLY', edge, 3.0), clamp=True))
            t = g.m('MULTIPLY', t, g.m('ADD', 0.55, g.m('MULTIPLY', fine, 0.6)), clamp=True)
            out = g.mix(g.m('MULTIPLY', t, 0.88), out, srgb(camo['col']))
        elif camo and camo['kind'] == 'blots':
            for i, c in enumerate(camo['cols']):
                n = g.noise(g.vec('ADD', g.vec('MULTIPLY', tc, (1.0, 1.0, 1.5)), (3.7 * i, 11.0 * i, 1.0)), camo.get('scale', 8.0), 6, 0.6)
                out = g.mix(g.step(n, camo['amount'] - 0.012, camo['amount'] + 0.012), out, srgb(c))
        # The tone wanders from place to place and from part to part.
        tone = g.m('ADD', g.m('MULTIPLY', g.m('SUBTRACT', mid, 0.5), spec['var'] * 2.0), g.m('MULTIPLY', g.m('SUBTRACT', fine, 0.5), spec['var'] * 1.2))
        tone = g.m('ADD', tone, g.m('MULTIPLY', g.m('SUBTRACT', rnd, 0.5), spec.get('part', 0.07) * 2.0))
        if spec.get('leaf'):
            # Plants set close together: each tuft its own tone, the gaps between dark.
            cell = g.n('TexVoronoi')
            g.put(cell, 'Vector', tc)
            cell.inputs['Scale'].default_value = 1.0 / spec['leaf']
            own = g.n('SeparateXYZ')
            g.put(own, 0, cell.outputs['Color'])
            tone = g.m('ADD', tone, g.m('MULTIPLY', g.m('SUBTRACT', own.outputs[0], 0.5), 0.75))
            tone = g.m('SUBTRACT', tone, g.m('MULTIPLY', g.step(cell.outputs['Distance'], 0.30, 0.62), 0.48))
        bright = g.m('MULTIPLY', g.m('ADD', 1.0, tone), g.m('ADD', 1.0, g.n('Attribute', attribute_name='shade').outputs['Fac']))
        sc = g.n('VectorMath', operation='SCALE')
        g.put(sc, 0, out)
        g.put(sc, 'Scale', bright)
        out = sc.outputs[0]
        # Rain and melt streaks down upright faces.
        streak = g.noise(g.vec('MULTIPLY', tc, (9.0 / size, 9.0 / size, 0.7 / size)), 1.0, 3)
        upright = g.m('SUBTRACT', 1.0, g.m('ABSOLUTE', up))
        st = g.m('MULTIPLY', g.m('MULTIPLY', g.step(streak, 0.56, 0.74), upright), 0.28 * spec['dirt'])
        out = g.mix(st, out, srgb('#3a332a'))
        # Dirt thrown up from the road: grey-brown slush, thickest low down.
        if model.get('ground', 0.8) > 0:
            out = g.mix(slush(), out, g.mix(g.step(big, 0.40, 0.62), srgb('#6d6355'), srgb('#8e8a82')))
        # Dust settles in the corners.
        dust = g.m('MULTIPLY', g.m('MULTIPLY', g.step(g.m('SUBTRACT', 1.0, ao_near), 0.25, 0.8), g.m('SUBTRACT', 1.0, g.step(up, -0.4, -0.1))), 0.30 * spec['dirt'])
        out = g.mix(dust, out, srgb('#5c5546'))
        # Bare metal and primer where the edges are knocked.
        w = g.m('MULTIPLY', g.step(g.m('MULTIPLY', edge, g.m('ADD', 0.35, g.m('MULTIPLY', mid, 1.5))), 0.03, 0.16), spec['wear'])
        out = g.mix(w, out, srgb(spec.get('wearcol', '#8c8a7c')))
        # Scratches and chips.
        chip = g.m('MULTIPLY', g.step(g.m('ADD', g.m('MULTIPLY', fine, 0.62), g.m('MULTIPLY', mid, 0.38)), 0.62, 0.68), 0.45 * spec['wear'])
        out = g.mix(chip, out, srgb('#37342d'))
        # Dark in the hollows: small parts read from far above.
        dark = g.m('MULTIPLY', g.m('ADD', 0.30, g.m('MULTIPLY', g.m('POWER', ao_near, 1.1), 0.70)), g.m('ADD', 0.42, g.m('MULTIPLY', ao_far, 0.58)))
        sc = g.n('VectorMath', operation='SCALE')
        g.put(sc, 0, out)
        g.put(sc, 'Scale', dark)
        out = sc.outputs[0]

    em = g.n('Emission')
    g.put(em, 'Color', out)
    o = g.n('OutputMaterial')
    g.t.links.new(em.outputs[0], o.inputs[0])
    return mat
