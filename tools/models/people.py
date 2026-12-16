"""People: their bodies, winter clothes and kit.

Everyone is modelled standing with the arms held a little out, on the skeleton
of crates/sim/src/figure/rig.rs: same joints, same numbers (a test there holds
the two together). What each shape hangs on is said with kit.bone(); the game
bends it. Four groups, each baked without the others, because an arm that goes
up must not leave its own shadow on the coat: body, legs, arms, head. A fifth,
`optics`, is only worn by the soldiers who have night vision.

Right is +X here; the game's +X is left (see build.py, export).
"""

import math

from kit import *  # noqa: F401,F403
import kit

HIPS, HEM, SPINE, CHEST, NECK, HEAD = 0, 1, 2, 3, 4, 5
# side: 1 right, -1 left.
THIGH, SHIN, FOOT = {-1: 6, 1: 9}, {-1: 7, 1: 10}, {-1: 8, 1: 11}
UPPER, FORE, HAND = {-1: 12, 1: 15}, {-1: 13, 1: 16}, {-1: 14, 1: 17}
PACK, SCARF = 18, 19

HIP_Z, KNEE_Z, ANKLE_Z = 0.955, 0.505, 0.075
SPINE_Z, CHEST_Z, NECK_Z, HEAD_Z = 1.045, 1.405, 1.495, 1.585
HIP_X, SHO_X, SHO_Z = 0.105, 0.21, 1.415
UPPER_L, FORE_L = 0.27, 0.26
# How far out the arms are held (rig.rs, BIND_ARM).
ARM = math.radians(38)


class Build:
    """How wide this body is: rig.rs narrows a woman's shoulders and hips."""
    k = 1.0


def soft(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ what hangs on what


def trunk(p):
    """Hips, spine, chest, going up."""
    if p.z < 1.16:
        return (HIPS, SPINE, soft((p.z - 0.98) / 0.14))
    return (SPINE, CHEST, soft((p.z - 1.28) / 0.14))


def skirt(bottom, most=0.8, middle=0.12):
    """A coat below the belt: it swings from the hips, and the thighs push it.
    middle: how far out from between the legs they have it all."""
    def hang(p):
        if p.z >= 0.97:
            if p.z < 1.16:
                return (HEM, SPINE, soft((p.z - 0.97) / 0.15))
            return trunk(p)
        low = soft((0.97 - p.z) / min(0.30, 0.97 - bottom + 0.02))
        # Each knee pulls its own side, the middle least.
        side = soft(abs(p.x) / middle)
        push = most if p.y > 0.02 else most * 0.6
        return (HEM, THIGH[1 if p.x > 0 else -1], low * side * push)
    return hang


def arm_along(side, p):
    d = (side * math.sin(ARM), -math.cos(ARM))
    return (p.x - side * SHO_X * Build.k) * d[0] + (p.z - SHO_Z) * d[1]


def arm_bone(side):
    def hang(p):
        t = arm_along(side, p)
        if t < 0.15:
            return (CHEST, UPPER[side], soft((t + 0.05) / 0.11))
        if t < 0.42:
            return (UPPER[side], FORE[side], soft((t - 0.222) / 0.096))
        return (FORE[side], HAND[side], soft((t - 0.517) / 0.026))
    return hang


def leg_bone(side):
    def hang(p):
        if p.z > 0.74:
            return (HIPS, THIGH[side], soft((1.03 - p.z) / 0.15))
        if p.z > 0.28:
            return (THIGH[side], SHIN[side], soft((0.557 - p.z) / 0.104))
        return (SHIN[side], FOOT[side], soft((0.15 - p.z) / 0.07))
    return hang


def neck_bone(p):
    if p.z < 1.50:
        return (CHEST, NECK, soft((p.z - 1.44) / 0.06))
    return (NECK, HEAD, soft((p.z - 1.53) / 0.06))


# ------------------------------------------------------------------ rings


def oval(w, front, back, n, sq=2.0):
    """Points round an oval, (x, y), from the right side by way of the front."""
    out = []
    for i in range(n):
        a = TAU * i / n
        c, s = math.cos(a), math.sin(a)
        x = w * math.copysign(abs(c) ** (2 / sq), c)
        y = (front if s > 0 else back) * math.copysign(abs(s) ** (2 / sq), s)
        out.append((x, y))
    return out


def trunk_rings(rows, n=14):
    """rows: (z, half width, front, back[, squareness[, shift ahead]])."""
    out = []
    for r in rows:
        z, w, f, b = r[:4]
        sq = r[4] if len(r) > 4 else 2.3
        y0 = r[5] if len(r) > 5 else 0.0
        out.append([(x * Build.k, y + y0, z) for x, y in oval(w, f, b, n, sq)])
    return out


def arm_at(side, t, out=0.0, ahead=0.0):
    """A place along the arm: t from the shoulder, out away from the body."""
    s, c = math.sin(ARM), math.cos(ARM)
    return (side * (SHO_X * Build.k + s * t + c * out), ahead, SHO_Z - c * t + s * out)


def arm_rings(side, rows, n=10):
    """rows: (t, half thickness, half depth[, ahead])."""
    return [[arm_at(side, r[0], x, y + (r[3] if len(r) > 3 else 0.0)) for x, y in oval(r[1], r[2], r[2], n)] for r in rows]


def leg_rings(side, rows, n=10):
    """rows: (z, half width, front, back[, shift ahead])."""
    return [[(side * (HIP_X * Build.k + x), y + (r[4] if len(r) > 4 else 0.0), r[0]) for x, y in oval(r[1], r[2], r[3], n)] for r in rows]


def around(z, dip=0.0, n=28, start=0.0, turn=TAU, lean=0.0):
    """Lines from outside to the body's middle at height z, for kit.ribbon.
    dip lowers the front against the back; lean the right against the left."""
    out = []
    for i in range(n):
        a = start + turn * i / (n if turn == TAU else n - 1)
        out.append(((math.cos(a), math.sin(a), z - dip * math.sin(a) - lean * math.cos(a)), (-math.cos(a), -math.sin(a), 0)))
    return out


def down(x, z0, z1, n=10, back=False, x1=None):
    """Lines from in front (or behind), from z0 to z1."""
    s = -1 if back else 1
    x1 = x if x1 is None else x1
    return [((x + (x1 - x) * i / (n - 1), s, z0 + (z1 - z0) * i / (n - 1)), (0, -s, 0)) for i in range(n)]


# ------------------------------------------------------------------ the body


def coat(rows, bottom, fold=0.006, lam=0.085, gather=None, puff=None, drape=None, surf_name='coat', most=0.8, middle=0.12, n=14):
    with bone(skirt(bottom, most, middle)):
        cloth(trunk_rings(rows, n), fold=fold, lam=lam, gather=gather, puff=puff, drape=drape, surf_name=surf_name)


def sleeves(rows, fold=0.006, lam=0.05, gather=None, puff=None, surf_name='coat'):
    for s in (1, -1):
        with bone(arm_bone(s)):
            cloth(arm_rings(s, rows), fold=fold, lam=lam, gather=gather, puff=puff, surf_name=surf_name)


def cuff(t0, t1, r, surf_name, sides=(1, -1), fold=0.0015, n=10):
    """A band round the sleeve: a cuff, an armband."""
    for s in sides:
        with bone(arm_bone(s)):
            cloth(arm_rings(s, [(t0, r * 0.94, r * 0.94), (t0 + 0.004, r, r), (t1 - 0.004, r, r), (t1, r * 0.94, r * 0.94)], n), fold=fold, lam=0.03, surf_name=surf_name)


def legs(rows, fold=0.006, lam=0.075, gather=None, surf_name='trousers', hips=(0.176, 0.122, 0.135)):
    w, f, b = hips
    with bone(HIPS):
        cloth(trunk_rings([(0.835, w * 0.55, f * 0.55, b * 0.6), (0.865, w * 0.92, f * 0.9, b * 0.92), (0.93, w, f, b), (1.00, w * 0.97, f * 0.97, b * 0.95), (1.04, w * 0.92, f * 0.9, b * 0.9)]), fold=fold * 0.6, lam=lam, surf_name=surf_name)
    for s in (1, -1):
        with bone(leg_bone(s)):
            cloth(leg_rings(s, rows), fold=fold, lam=lam, gather=gather, surf_name=surf_name)


TROUSERS = [(0.99, 0.074, 0.092, 0.105), (0.93, 0.084, 0.104, 0.116), (0.84, 0.088, 0.104, 0.112), (0.74, 0.083, 0.095, 0.100), (0.63, 0.074, 0.084, 0.086),
            (0.555, 0.069, 0.080, 0.077), (0.505, 0.068, 0.080, 0.074), (0.455, 0.067, 0.076, 0.076), (0.37, 0.068, 0.072, 0.085), (0.28, 0.066, 0.068, 0.080), (0.215, 0.064, 0.066, 0.072), (0.19, 0.053, 0.055, 0.060)]
# How bunched each ring is: at the hip, behind the knee, over the boot.
TROUSER_FOLDS = [0.8, 1.1, 0.9, 0.6, 0.7, 1.2, 1.3, 1.1, 0.7, 1.0, 1.5, 1.2]


def boots(top=0.26, surf_name='leather', r=0.056, toe=0.192, laces=True):
    for s in (1, -1):
        x = s * HIP_X * Build.k
        with bone(leg_bone(s)):
            cloth(leg_rings(s, [(top, r * 1.02, r * 1.05, r * 1.1), (0.17, r * 0.96, r, r * 1.08), (0.105, r * 0.92, r * 1.05, r * 1.12), (0.07, r * 0.88, r * 1.1, r * 1.1)], 8), fold=0.0025, lam=0.035, surf_name=surf_name)
        with bone(FOOT[s]):
            # The foot, from the heel to the toe.
            rows = [(-0.086, 0.030, 0.030, 0.060), (-0.070, 0.040, 0.018, 0.100), (-0.010, 0.043, 0.016, 0.118), (0.050, 0.045, 0.016, 0.100), (0.105, 0.051, 0.016, 0.076), (0.155, 0.048, 0.018, 0.066), (toe - 0.012, 0.036, 0.022, 0.056), (toe, 0.020, 0.030, 0.046)]
            rings = []
            for y, w, z0, z1 in rows:
                zc, h = (z0 + z1) / 2, (z1 - z0) / 2
                rings.append([(x + w * math.copysign(abs(math.cos(TAU * (i + 0.5) / 8)) ** 0.8, math.cos(TAU * (i + 0.5) / 8)), y, zc + h * math.copysign(abs(math.sin(TAU * (i + 0.5) / 8)) ** 0.8, math.sin(TAU * (i + 0.5) / 8))) for i in range(8)])
            loft(rings, surf_name=surf_name)
            sole = [(-0.090, 0.030), (-0.075, 0.043), (0.0, 0.043), (0.060, 0.047), (0.110, 0.055), (0.160, 0.051), (toe, 0.030)]
            pts = [(x + w, y) for y, w in sole] + [(x - w, y) for y, w in reversed(sole)]
            plan(pts, 0.0, 0.026, surf_name='sole')
            if laces:
                with detail():
                    for k in range(5):
                        box((0.050, 0.007, 0.006), (x, 0.036 - k * 0.016 + 0.004, 0.112 + k * 0.014), rot=(50, 0, 0), surf_name='strap')


def hands(surf_name='glove', r=1.0):
    """Hands half closed: about a rifle's grip, or hanging at ease."""
    path = [(0.515, 0.000, 0.024, 0.028), (0.545, 0.002, 0.022, 0.036), (0.583, 0.004, 0.020, 0.043), (0.616, 0.000, 0.018, 0.043), (0.640, -0.014, 0.015, 0.041), (0.646, -0.034, 0.013, 0.038), (0.631, -0.050, 0.012, 0.035), (0.611, -0.054, 0.009, 0.031)]
    for s in (1, -1):
        with bone(arm_bone(s)), surf(surf_name):
            rings = []
            for i, (t, u, a, b) in enumerate(path):
                q = path[min(i + 1, len(path) - 1)]
                o = path[max(i - 1, 0)]
                dt, du = q[0] - o[0], q[1] - o[1]
                ln = math.hypot(dt, du)
                # Across the hand's thickness, square to the way it runs.
                nt, nu = -du / ln, dt / ln
                rings.append([arm_at(s, t + nt * x * r, u + nu * x * r, y * r) for x, y in oval(a, b, b, 8, 2.4)])
            loft(rings)
            thumb = [(0.556, -0.004, 0.030, 0.014), (0.590, -0.018, 0.050, 0.0135), (0.618, -0.034, 0.050, 0.012), (0.632, -0.044, 0.042, 0.009)]
            tube([arm_at(s, t, u * r, y * r) for t, u, y, _ in thumb], [q[3] * r for q in thumb], sides=6)
            with detail():
                for y in (-0.021, 0.0, 0.021):
                    tube([arm_at(s, 0.600, 0.017, y), arm_at(s, 0.628, 0.010, y), arm_at(s, 0.650, -0.012, y), arm_at(s, 0.656, -0.036, y), arm_at(s, 0.634, -0.062, y)], 0.0016, sides=4, surf_name='eye')


# ------------------------------------------------------------------ the head

FACE = [(-0.030, 0.030, 0.026, 0.036, 2.0, 0.050), (-0.012, 0.043, 0.040, 0.054, 2.1, 0.050), (0.020, 0.057, 0.050, 0.080, 2.2, 0.044), (0.050, 0.064, 0.058, 0.098, 2.2, 0.035),
        (0.085, 0.070, 0.073, 0.100, 2.2, 0.020), (0.118, 0.0735, 0.080, 0.098, 2.2, 0.007), (0.146, 0.0765, 0.092, 0.098, 2.2, 0.0), (0.182, 0.0755, 0.086, 0.096, 2.2, -0.002),
        (0.210, 0.061, 0.066, 0.078, 2.1, -0.004), (0.227, 0.037, 0.040, 0.048, 2.0, -0.006), (0.234, 0.006, 0.008, 0.008, 2.0, -0.008)]


def head(surf_name='skin', hair=None, beard=None, glasses=False, eyes=True):
    with bone(neck_bone), surf(surf_name):
        loft(trunk_rings([(1.44, 0.064, 0.058, 0.066, 2.0, -0.004), (1.50, 0.058, 0.054, 0.062, 2.0, 0.0), (1.555, 0.057, 0.056, 0.064, 2.0, 0.004), (1.60, 0.054, 0.056, 0.066, 2.0, 0.008)], 10))
    with bone(HEAD), at(0, 0, HEAD_Z):
        k = Build.k
        Build.k = 1.0
        loft(trunk_rings(FACE, 14), surf_name=surf_name)
        with surf(surf_name):
            # The nose: its bridge, its tip and its wings.
            loft([[(-0.006, 0.084, 0.132), (0.006, 0.084, 0.132), (0.004, 0.092, 0.134), (-0.004, 0.092, 0.134)],
                  [(-0.013, 0.080, 0.098), (0.013, 0.080, 0.098), (0.007, 0.108, 0.098), (-0.007, 0.108, 0.098)],
                  [(-0.018, 0.078, 0.080), (0.018, 0.078, 0.080), (0.009, 0.115, 0.084), (-0.009, 0.115, 0.084)],
                  [(-0.014, 0.078, 0.073), (0.014, 0.078, 0.073), (0.006, 0.104, 0.074), (-0.006, 0.104, 0.074)]], smooth=False)
        if eyes:
            for s in (1, -1):
                stamp('=', (0.034, 0.011), (s * 0.032, 1, 0.117), (0, -1, 0), depth=0.004, surf_name='eye')
                stamp('=', (0.038, 0.008), (s * 0.033, 1, 0.138), (0, -1, 0), depth=0.006, surf_name=hair or 'hair')
                stamp('=', (0.030, 0.026), (s * 0.044, 1, 0.080), (0, -1, 0), depth=0.002, surf_name='skin_red')
            stamp('=', (0.046, 0.009), (0, 1, 0.045), (0, -1, 0), depth=0.004, surf_name='lips')
        if beard:
            with detail():
                ribbon(around(0.018, n=11, start=math.radians(25), turn=math.radians(130)), 0.052, lift=0.003, surf_name=beard)
                ribbon(around(0.061, n=7, start=math.radians(62), turn=math.radians(56)), 0.014, lift=0.004, surf_name=beard)
        if hair:
            # The back and sides of the head below the hat.
            with detail():
                ribbon(around(0.085, n=15, start=math.radians(160), turn=math.radians(220)), 0.11, lift=0.004, surf_name=hair)
        if glasses:
            with detail(), surf('gunmetal'):
                for s in (1, -1):
                    torus(0.021, 0.0025, (s * 0.032, 0.100, 0.114), 'Y', sides=14, ring=5)
                tube([(-0.012, 0.102, 0.118), (0.012, 0.102, 0.118)], 0.002, sides=4)
                for s in (1, -1):
                    tube([(s * 0.053, 0.098, 0.118), (s * 0.076, 0.050, 0.120), (s * 0.080, -0.010, 0.120)], 0.002, sides=4)
        Build.k = k


def head_rings(rows, n=14, wave=None):
    """Rings about the head, in its own heights: (z, half width, front, back[, sq[, ahead]]).
    wave(angle) moves the first ring up or down."""
    k = Build.k
    Build.k = 1.0
    out = trunk_rings(rows, n)
    Build.k = k
    if wave:
        out[0] = [(x, y, z + wave(math.atan2(y, x))) for x, y, z in out[0]]
    return out


def ushanka(surf_name='fur', top='coat_dark', flaps=True):
    """The fur hat with flaps, the front one turned up."""
    with bone(HEAD), at(0, 0, HEAD_Z):
        cloth(head_rings([(0.134, 0.090, 0.104, 0.112), (0.150, 0.099, 0.114, 0.121), (0.196, 0.101, 0.115, 0.122), (0.212, 0.092, 0.104, 0.112)]), fold=0.005, lam=0.016, surf_name=surf_name)
        cloth(head_rings([(0.196, 0.088, 0.098, 0.106), (0.236, 0.082, 0.090, 0.098), (0.262, 0.058, 0.064, 0.070), (0.270, 0.018, 0.020, 0.022)]), fold=0.002, lam=0.04, surf_name=top)
        with surf(surf_name):
            # The front flap stands up against the crown.
            cloth([[(x * w, y + d, z) for x, d in ((-1, -0.004), (-0.6, 0.020), (0, 0.028), (0.6, 0.020), (1, -0.004), (0.9, -0.026), (0, -0.004), (-0.9, -0.026))] for z, w, y in ((0.150, 0.070, 0.106), (0.170, 0.076, 0.112), (0.216, 0.074, 0.112), (0.232, 0.060, 0.104))], fold=0.005, lam=0.016)
            if flaps:
                for s in (1, -1):
                    cloth([[(s * (0.079 + x), y + dy, z) for x, y in oval(tx, ty, ty, 8)] for z, tx, ty, dy in ((0.160, 0.020, 0.052, -0.006), (0.105, 0.021, 0.050, -0.002), (0.050, 0.019, 0.040, 0.006), (0.008, 0.014, 0.026, 0.012), (-0.006, 0.006, 0.010, 0.014))], fold=0.005, lam=0.016)
                with detail():
                    tube([(0.080, 0.016, 0.000), (0.060, 0.040, -0.040), (0.0, 0.066, -0.044), (-0.060, 0.040, -0.040), (-0.080, 0.016, 0.000)], 0.0025, sides=4, surf_name='strap')


def knit_cap(surf_name='wool_dark', bobble=False):
    with bone(HEAD), at(0, 0, HEAD_Z):
        cloth(head_rings([(0.126, 0.086, 0.098, 0.108), (0.134, 0.0905, 0.103, 0.112), (0.166, 0.0905, 0.103, 0.112), (0.174, 0.085, 0.098, 0.106)], wave=lambda a: -0.016 if math.sin(a) < 0 else 0.0), fold=0.003, lam=0.010, surf_name=surf_name)
        cloth(head_rings([(0.160, 0.083, 0.096, 0.104), (0.205, 0.078, 0.086, 0.096), (0.242, 0.054, 0.058, 0.066), (0.260, 0.018, 0.020, 0.024)]), fold=0.003, lam=0.012, surf_name=surf_name)
        if bobble:
            blob((0.062, 0.062, 0.058), (0, -0.004, 0.282), lumps=0.1, sub=2, surf_name='fur_pale')


HELMET = [(0.090, 0.117, 0.126, 0.134), (0.100, 0.1235, 0.133, 0.141), (0.140, 0.1245, 0.135, 0.143), (0.185, 0.116, 0.125, 0.133), (0.222, 0.092, 0.098, 0.106), (0.246, 0.056, 0.060, 0.066), (0.256, 0.014, 0.016, 0.018)]


def helmet(shell, cover=None, band=None, ears=True):
    """A modern helmet: cut up over the brow, down over the ears and nape."""
    def rim(a):
        return 0.028 * max(0.0, math.sin(a)) - 0.020 * max(0.0, -math.sin(a)) - 0.004
    with bone(HEAD), at(0, 0, HEAD_Z):
        rows = [list(r) for r in head_rings(HELMET, 16)]
        for k, f in ((0, 1.0), (1, 1.0), (2, 0.45)):
            rows[k] = [(x, y, z + rim(math.atan2(y, x)) * f) for x, y, z in rows[k]]
        if cover:
            cloth(rows, fold=0.0035, lam=0.05, surf_name=cover)
        else:
            loft(rows, surf_name=shell)
            ribbon([((math.cos(a) * 0.4, math.sin(a) * 0.4, 0.115 + rim(a) * 0.9), (-math.cos(a), -math.sin(a), 0)) for a in (TAU * i / 24 for i in range(24))], 0.010, lift=0.002, closed=True, surf_name='strap')
        with detail():
            # The rails at the sides and the bolts.
            for s in (1, -1):
                box((0.008, 0.095, 0.020), (s * 0.126, -0.008, 0.128), bevel=0.003, surf_name='polymer')
                for y in (-0.085, 0.080):
                    cyl(0.006, 0.006, (s * 0.104, y * 1.02, 0.160), 'X', sides=8, surf_name='gunmetal')
        if band:
            ribbon([((math.cos(a) * 0.4, math.sin(a) * 0.4, 0.165), (-math.cos(a), -math.sin(a), 0)) for a in (TAU * i / 24 for i in range(24))], 0.032, lift=0.003, closed=True, surf_name=band)
        if ears:
            for s in (1, -1):
                # Headset cups and the chin strap.
                box((0.030, 0.066, 0.078), (s * 0.094, -0.004, 0.072), bevel=0.012, surf_name='polymer')
        with detail(), surf('strap'):
            for s in (1, -1):
                tube([(s * 0.088, 0.052, 0.095), (s * 0.072, 0.070, 0.030), (s * 0.030, 0.092, -0.016), (0, 0.098, -0.020)], 0.0042, sides=5)


def goggles(z=0.188, y=0.132):
    """Pushed up on the helmet."""
    with bone(HEAD), at(0, 0, HEAD_Z):
        with at(0, y, z, 22, 0, 0):
            box((0.150, 0.034, 0.056), (0, 0.004, 0), bevel=0.012, surf_name='polymer')
            with detail():
                box((0.126, 0.012, 0.038), (0, 0.018, 0), bevel=0.006, surf_name='lens')
        ribbon([((math.cos(a) * 0.4, math.sin(a) * 0.4, z - 0.010), (-math.cos(a), -math.sin(a), 0)) for a in (TAU * i / 24 for i in range(24))], 0.026, lift=0.002, closed=True, surf_name='strap')


def night_vision():
    """Two tubes let down before the eyes."""
    with bone(HEAD), at(0, 0, HEAD_Z), surf('polymer'):
        box((0.040, 0.050, 0.034), (0, 0.152, 0.176), bevel=0.006)
        box((0.104, 0.036, 0.030), (0, 0.166, 0.138), bevel=0.006)
        for s in (1, -1):
            cyl(0.0205, 0.078, (s * 0.033, 0.156, 0.117), 'Y', sides=10)
            with detail():
                cyl(0.0165, 0.004, (s * 0.033, 0.197, 0.117), 'Y', sides=12, surf_name='lens')
                torus(0.0205, 0.003, (s * 0.033, 0.180, 0.117), 'Y', sides=14, ring=5)
        # The battery behind.
        box((0.068, 0.034, 0.050), (0, -0.152, 0.120), bevel=0.008)


def collar(rows, surf_name, fold=0.005, lam=0.03):
    """Round the neck: a fur collar, a rolled scarf, a hood laid back."""
    with bone(lambda p: (CHEST, NECK, 0.35 * soft((p.z - 1.46) / 0.08))):
        cloth(trunk_rings(rows), fold=fold, lam=lam, surf_name=surf_name)


def scarf_tail(surf_name='wool'):
    """The loose end down the back, on a bone of its own."""
    # chest.child([-0.09, 0.084, -0.128], 0.29, 0, 0) in rig.rs, in our axes.
    with bone(SCARF), at(0.09, -0.128, CHEST_Z + 0.084, -math.degrees(0.29), 0, 0):
        cloth([[(x, y, z) for x, y in oval(w, 0.014, 0.014, 8, 2.8)] for z, w in ((0.015, 0.045), (-0.04, 0.058), (-0.14, 0.064), (-0.26, 0.066), (-0.345, 0.064), (-0.352, 0.060))], fold=0.004, lam=0.03, gather=[1.6, 1.2, 0.8, 0.7, 0.6, 0.5], surf_name=surf_name)
        with detail():
            for x in range(-6, 7):
                tube([(x * 0.0095, 0, -0.350), (x * 0.0100, 0.002, -0.382)], 0.0028, sides=4, surf_name=surf_name)
            for z in (-0.300, -0.322):
                box((0.130, 0.031, 0.008), (0, 0, z), surf_name='fur_pale')


# ------------------------------------------------------------------ kit

VEST = [(1.062, 0.190, 0.150, 0.140, 2.6), (1.085, 0.203, 0.168, 0.156, 2.6), (1.22, 0.213, 0.178, 0.166, 2.6), (1.325, 0.205, 0.176, 0.168, 2.6), (1.395, 0.168, 0.158, 0.160, 2.5), (1.438, 0.138, 0.124, 0.142, 2.3), (1.450, 0.118, 0.104, 0.124, 2.2)]


def on_vest(angle, z, rows, off=0.0):
    """A place on the vest at this angle (degrees, 90 is ahead), facing out."""
    for a, b in zip(rows, rows[1:]):
        if a[0] <= z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            w, f, bk = (a[i] + (b[i] - a[i]) * t for i in (1, 2, 3))
            break
    else:
        w, f, bk = rows[2][1:4]
    r = math.radians(angle)
    c, s = math.cos(r), math.sin(r)
    sq = 2 / 2.6
    x = w * math.copysign(abs(c) ** sq, c)
    y = (f if s > 0 else bk) * math.copysign(abs(s) ** sq, s)
    d = math.degrees(math.atan2(y / (f if s > 0 else bk) ** 2, x / w ** 2))
    n = math.radians(d)
    return (x + math.cos(n) * off, y + math.sin(n) * off, z), d - 90


def pouch(angle, z, size, surf_name='nylon', rows=VEST, flap=True, tilt=0.0):
    """A pouch on the vest: size is (width, depth, height)."""
    c, turn = on_vest(angle, z, rows, size[1] / 2 - 0.004)
    with bone(trunk), at(*c, tilt, 0, turn), surf(surf_name):
        box(size, bevel=min(size) * 0.22, taper=(0.94, 0.9))
        if flap:
            with detail():
                box((size[0] * 1.02, size[1] * 1.04, size[2] * 0.36), (0, 0.001, size[2] * 0.33), bevel=0.005)
                box((size[0] * 0.26, 0.006, size[2] * 0.42), (0, size[1] / 2 + 0.002, size[2] * 0.22), surf_name='strap')


def webbing(z0, z1, rows=VEST):
    for i in range(int((z1 - z0) / 0.038) + 1):
        ribbon([((math.cos(a), math.sin(a), z0 + i * 0.038), (-math.cos(a), -math.sin(a), 0)) for a in (TAU * k / 36 for k in range(36))], 0.018, lift=0.001, closed=True, thick=0.003, surf_name='strap')


def pack_bag(size=(0.28, 0.15, 0.36), z=1.245, y=-0.245, roll=True, surf_name='nylon'):
    """An assault pack on its own bone, which bounces."""
    w, d, h = size
    with bone(PACK), surf(surf_name):
        pillow((w * 1.08, d * 1.14, h * 1.06), (0, y, z), puff=0.42)
        pillow((w * 0.76, 0.068, h * 0.48), (0, y - d / 2 - 0.012, z - h * 0.18), puff=0.40)
        with detail():
            for s in (1, -1):
                ribbon([((s * w * 0.28, -1.2, z + h * (0.46 - i * 0.092)), (0, 1, 0)) for i in range(11)], 0.020, lift=0.002, surf_name='strap')
            ribbon([((w * (0.5 - i / 10), -1.2, z + h * 0.16), (0, 1, 0)) for i in range(11)], 0.012, lift=0.002, surf_name='strap')
        if roll:
            cyl(0.052, w * 1.22, (0, y + 0.010, z - h / 2 - 0.040), 'X', sides=10, surf_name='mask_cloth')
            with detail():
                for s in (1, -1):
                    torus(0.053, 0.006, (s * w * 0.36, y + 0.010, z - h / 2 - 0.040), 'X', sides=16, ring=5, surf_name='strap')


def knee_pads(surf_name='polymer'):
    for s in (1, -1):
        x = s * HIP_X * Build.k
        with bone(SHIN[s]):
            loft([[(x + u * w, 0.052 + v, z) for u, v in ((-1, 0.0), (-0.62, d * 0.8), (0, d), (0.62, d * 0.8), (1, 0.0), (0, -0.01))] for z, w, d in ((0.418, 0.034, 0.030), (0.440, 0.060, 0.043), (0.505, 0.068, 0.052), (0.560, 0.060, 0.045), (0.582, 0.036, 0.030))], surf_name=surf_name)
            with detail():
                for z in (0.455, 0.545):
                    torus(0.078, 0.008, (x, 0.0, z), 'Z', sides=20, ring=4, surf_name='strap')


def leg_band(side, z, r, surf_name, h=0.055):
    with bone(leg_bone(side)):
        cloth(leg_rings(side, [(z - h / 2, r * 0.96, r * 1.10, r * 1.12), (z - h / 2 + 0.004, r, r * 1.14, r * 1.16), (z + h / 2 - 0.004, r * 1.02, r * 1.16, r * 1.19), (z + h / 2, r * 0.97, r * 1.12, r * 1.14)]), fold=0.0015, lam=0.03, surf_name=surf_name)


def satchel(surf_name='satchel', side=-1, k=1.0):
    """The canvas bag on the hip, its strap over the other shoulder."""
    x = side * (0.190 + 0.042 * k) * Build.k
    with bone(HEM), at(x, -0.030, 0.935, 0, side * -7, side * 6), scaled(k, k, k):
        box((0.085, 0.26, 0.215), bevel=0.022, surf_name=surf_name)
        with detail():
            box((0.093, 0.272, 0.130), (0, 0, 0.048), bevel=0.016, surf_name=surf_name)
            for y in (-0.075, 0.075):
                box((0.100, 0.020, 0.170), (0, y, 0.010), bevel=0.004, surf_name='strap')
                box((0.104, 0.026, 0.016), (0, y, -0.040), surf_name='brass')
    n = 30
    with bone(trunk):
        rays = []
        for i in range(n):
            a = TAU * i / n
            # High on the far shoulder, low on the bag's side.
            z = 1.235 - side * 0.215 * math.cos(a) * 1.0
            rays.append(((math.cos(a), math.sin(a), z), (-math.cos(a), -math.sin(a), 0)))
        ribbon(rays, 0.034 * k, lift=0.011, thick=0.008, closed=True, surf_name='strap')


# ------------------------------------------------------------------ clothes

# A short padded jacket: rows from the hem up.
JACKET = [(0.842, 0.192, 0.138, 0.140), (0.852, 0.203, 0.149, 0.152), (0.93, 0.203, 0.150, 0.155), (1.02, 0.190, 0.140, 0.134), (1.12, 0.193, 0.147, 0.130), (1.235, 0.204, 0.152, 0.140), (1.34, 0.208, 0.147, 0.145), (1.415, 0.186, 0.118, 0.130, 2.4), (1.465, 0.128, 0.082, 0.096, 2.2), (1.492, 0.084, 0.066, 0.074, 2.0)]
JACKET_FOLDS = [0.3, 0.5, 0.8, 1.6, 0.9, 0.5, 0.5, 0.7, 0.5, 0.3]
SLEEVE = [(-0.085, 0.034, 0.040), (-0.055, 0.058, 0.060), (-0.015, 0.073, 0.073), (0.045, 0.075, 0.075), (0.130, 0.068, 0.068), (0.215, 0.063, 0.063), (0.270, 0.062, 0.063), (0.325, 0.061, 0.060), (0.410, 0.056, 0.055), (0.490, 0.050, 0.049), (0.520, 0.048, 0.047), (0.528, 0.040, 0.040)]
SLEEVE_FOLDS = [0.2, 0.4, 0.9, 1.0, 0.7, 1.2, 1.7, 1.3, 0.8, 1.2, 0.8, 0.3]


def slim(rows, k, dz=0.0):
    return [(r[0] + dz, r[1] * k, r[2] * k, r[3] * k, *r[4:]) for r in rows]


def zip_line(z0, z1, w=0.018, surf_name='coat_light', pockets=True, hem=None):
    with bone(trunk):
        ribbon(down(0, z0, z1, 16), w, lift=0.010, thick=0.008, surf_name=surf_name)
        if pockets:
            for s in (1, -1):
                ribbon(down(s * 0.125, 1.065, 0.985, 5, x1=s * 0.155), 0.012, lift=0.009, thick=0.008, surf_name='coat_dark')


def soldier():
    Build.k = 1.0
    with group('legs'):
        boots(0.25)
        legs(TROUSERS, fold=0.008, gather=TROUSER_FOLDS, surf_name='suit')
        knee_pads()
        leg_band(1, 0.735, 0.0855, 'band_red')
        with bone(THIGH[1]), at(HIP_X + 0.085, -0.01, 0.80, 0, 0, 0):
            box((0.045, 0.105, 0.150), bevel=0.010, surf_name='nylon')
            with detail():
                box((0.050, 0.030, 0.155), bevel=0.004, surf_name='strap')
    with group('body'):
        coat(JACKET, 0.842, fold=0.008, gather=JACKET_FOLDS, surf_name='suit')
        with bone(trunk):
            cloth(trunk_rings(VEST), fold=0.0025, lam=0.06, surf_name='nylon')
        webbing(1.09, 1.36)
        for a, z in ((118, 1.145), (90, 1.145), (62, 1.145)):
            pouch(a, z, (0.082, 0.050, 0.150))
        pouch(90, 1.295, (0.150, 0.032, 0.095))
        pouch(26, 1.135, (0.095, 0.058, 0.120))
        pouch(154, 1.135, (0.095, 0.058, 0.120))
        pouch(-32, 1.150, (0.105, 0.062, 0.160))
        pouch(212, 1.150, (0.085, 0.055, 0.150), surf_name='strap')
        # A radio on the left shoulder blade, a dressing on the belt.
        with bone(trunk):
            tube([(-0.130, -0.175, 1.36), (-0.142, -0.180, 1.50), (-0.160, -0.195, 1.70)], [0.007, 0.006, 0.004], sides=4, surf_name='polymer')
        pack_bag()
        for s in (1, -1):
            with bone(trunk):
                ribbon([((s * 0.112, math.cos(a), 1.33 + math.sin(a) * 1.0), (0, -math.cos(a), -math.sin(a))) for a in (math.radians(-12 + 204 * i / 19) for i in range(20))], 0.052, lift=0.005, thick=0.009, surf_name='nylon')
        # The white suit's hood, laid back round the neck.
        collar([(1.425, 0.112, 0.092, 0.122), (1.450, 0.136, 0.108, 0.154), (1.500, 0.134, 0.106, 0.160), (1.548, 0.108, 0.094, 0.122), (1.558, 0.078, 0.074, 0.084)], 'suit', fold=0.009, lam=0.035)
    with group('arms'):
        sleeves(SLEEVE, fold=0.008, gather=SLEEVE_FOLDS, surf_name='suit')
        cuff(0.115, 0.172, 0.0735, 'band_red', sides=(-1,))
        cuff(0.105, 0.155, 0.0735, 'band_red', sides=(1,))
        cuff(0.490, 0.532, 0.0515, 'glove')
        hands('glove', 1.06)
        for s in (1, -1):
            with bone(FORE[s]), detail():
                # Elbow pads.
                with at(*arm_at(s, 0.285, 0.0, -0.058), 0, 0, 0):
                    pillow((0.09, 0.03, 0.11), puff=0.5, surf_name='nylon')
    with group('head'):
        head('mask_cloth', eyes=False)
        with bone(HEAD), at(0, 0, HEAD_Z):
            # The opening over the eyes.
            ribbon([((math.cos(a), math.sin(a), 0.121), (-math.cos(a), -math.sin(a), 0)) for a in (math.radians(38 + 104 * i / 12) for i in range(13))], 0.036, lift=0.001, thick=0.001, surf_name='skin')
            for s in (1, -1):
                stamp('=', (0.030, 0.011), (s * 0.032, 1, 0.117), (0, -1, 0), depth=0.005, surf_name='eye')
        helmet('shell', cover='suit')
        goggles()
    with group('optics'):
        night_vision()


def militia():
    Build.k = 1.0
    with group('legs'):
        boots(0.27, surf_name='leather')
        legs(TROUSERS, fold=0.008, gather=TROUSER_FOLDS)
        leg_band(1, 0.735, 0.0855, 'band_blue')
    with group('body'):
        coat(JACKET, 0.842, fold=0.008, gather=JACKET_FOLDS)
        zip_line(0.86, 1.46)
        with bone(trunk):
            ribbon(around(1.02, n=32), 0.045, lift=0.011, thick=0.008, closed=True, surf_name='rig')
            # The chest rig's panel and its straps.
            cloth(trunk_rings([(1.085, 0.204, 0.166, 0.144, 2.5), (1.10, 0.212, 0.176, 0.152, 2.5), (1.235, 0.220, 0.180, 0.160, 2.5), (1.250, 0.213, 0.168, 0.153, 2.5)]), fold=0.002, lam=0.05, surf_name='rig')
            for s in (1, -1):
                ribbon([((s * (0.095 - 0.045 * max(0.0, -math.cos(a))), math.cos(a), 1.30 + math.sin(a)), (0, -math.cos(a), -math.sin(a))) for a in (math.radians(-4 + 190 * i / 19) for i in range(20))], 0.042, lift=0.011, thick=0.008, surf_name='rig')
        rows = [(1.085, 0.211, 0.175, 0.151), (1.25, 0.219, 0.179, 0.159), (1.30, 0.21, 0.17, 0.16)]
        for a in (122, 101, 79, 58):
            pouch(a, 1.165, (0.066, 0.046, 0.165), 'rig', rows)
        pouch(22, 1.150, (0.090, 0.050, 0.105), 'rig', rows)
        pouch(158, 1.150, (0.090, 0.050, 0.105), 'rig', rows)
        satchel()
        collar([(1.43, 0.100, 0.082, 0.098), (1.45, 0.116, 0.098, 0.112), (1.50, 0.112, 0.098, 0.110), (1.545, 0.094, 0.088, 0.096), (1.552, 0.078, 0.074, 0.082)], 'wool_dark')
    with group('arms'):
        sleeves(SLEEVE, fold=0.008, gather=SLEEVE_FOLDS)
        cuff(0.090, 0.172, 0.0745, 'band_blue', sides=(-1,))
        cuff(0.496, 0.532, 0.0505, 'coat_dark')
        hands('glove')
    with group('head'):
        head('skin', hair='hair')
        helmet('shell_dark', band='band_blue', ears=False)


def survivor():
    """Whoever the player is: a dark padded jacket, a fur hat, a red scarf."""
    Build.k = 1.0
    with group('legs'):
        boots(0.27)
        legs(TROUSERS, fold=0.008, gather=TROUSER_FOLDS)
    with group('body'):
        coat(JACKET, 0.842, fold=0.006, gather=JACKET_FOLDS, puff=(0.105, 0.010))
        zip_line(0.86, 1.46)
        with bone(trunk):
            # The lighter yoke across the shoulders.
            for z in (1.315, 1.350, 1.385):
                ribbon(around(z, n=17, start=math.radians(192), turn=math.radians(156)), 0.037, lift=0.010, thick=0.008, surf_name='coat_light')
        satchel()
        collar([(1.425, 0.104, 0.092, 0.104), (1.445, 0.128, 0.112, 0.124), (1.485, 0.130, 0.116, 0.126), (1.525, 0.110, 0.102, 0.110), (1.538, 0.084, 0.080, 0.086)], 'wool', fold=0.009, lam=0.035)
        scarf_tail()
    with group('arms'):
        sleeves(SLEEVE, fold=0.006, gather=SLEEVE_FOLDS, puff=(0.095, 0.007))
        cuff(0.492, 0.532, 0.0505, 'coat_dark')
        hands('glove_work')
    with group('head'):
        head('skin', hair='hair')
        ushanka()


# The skirt of a long coat has its rings close together, to go round a knee.
GREATCOAT = [(0.480, 0.242, 0.196, 0.200, 2.1), (0.492, 0.252, 0.206, 0.212, 2.1), (0.555, 0.246, 0.199, 0.205, 2.1), (0.62, 0.240, 0.192, 0.198, 2.1), (0.70, 0.233, 0.182, 0.188, 2.15), (0.78, 0.226, 0.172, 0.178, 2.2),
             (0.85, 0.219, 0.164, 0.169, 2.25), (0.92, 0.212, 0.156, 0.160, 2.3), (1.02, 0.196, 0.144, 0.138), (1.12, 0.198, 0.150, 0.134), (1.235, 0.210, 0.156, 0.145), (1.34, 0.214, 0.152, 0.150), (1.415, 0.190, 0.122, 0.134, 2.4), (1.465, 0.130, 0.086, 0.100, 2.2), (1.492, 0.086, 0.070, 0.078, 2.0)]
GREATCOAT_FOLDS = [0.1, 0.15, 0.18, 0.2, 0.25, 0.3, 0.5, 0.7, 1.4, 0.9, 0.5, 0.5, 0.7, 0.4, 0.3]


def survivor2():
    """The same one in the army greatcoat."""
    Build.k = 1.0
    with group('legs'):
        boots(0.27)
        legs(TROUSERS, fold=0.008, gather=TROUSER_FOLDS)
    with group('body'):
        coat(GREATCOAT, 0.48, fold=0.008, lam=0.11, gather=GREATCOAT_FOLDS, drape=(6, 0.010, 8), surf_name='greatcoat', most=0.85, middle=0.15, n=20)
        with bone(trunk):
            ribbon(down(0.035, 0.50, 1.44, 24), 0.012, lift=0.010, thick=0.008, surf_name='strap')
            with detail():
                for z in (0.98, 1.09, 1.20, 1.31):
                    for x in (-0.062, 0.072):
                        stamp('=', (0.026, 0.026), (x, 1, z), (0, -1, 0), depth=0.012, surf_name='brass')
            ribbon(around(1.03, n=13, start=math.radians(205), turn=math.radians(130)), 0.050, lift=0.011, thick=0.008, surf_name='greatcoat')
        satchel()
        collar([(1.400, 0.130, 0.112, 0.124), (1.425, 0.165, 0.140, 0.150), (1.470, 0.168, 0.138, 0.152), (1.515, 0.136, 0.116, 0.130), (1.530, 0.096, 0.088, 0.096)], 'fur', fold=0.010, lam=0.018)
        with bone(trunk):
            # Its lapels.
            for s in (1, -1):
                ribbon(down(s * 0.040, 1.285, 1.425, 8, x1=s * 0.078), 0.078, lift=0.010, thick=0.008, surf_name='fur')
        scarf_tail()
    with group('arms'):
        sleeves([(t, a * 1.05, b * 1.05) for t, a, b in SLEEVE], fold=0.009, gather=SLEEVE_FOLDS, surf_name='greatcoat')
        cuff(0.440, 0.532, 0.0565, 'greatcoat')
        hands('leather')
    with group('head'):
        head('skin', hair='hair')
        ushanka(top='greatcoat')


LONG_DOWN = [(0.690, 0.205, 0.160, 0.164), (0.702, 0.218, 0.172, 0.178), (0.75, 0.219, 0.172, 0.178), (0.80, 0.219, 0.172, 0.178), (0.86, 0.216, 0.168, 0.173), (0.92, 0.213, 0.164, 0.168), (1.03, 0.205, 0.157, 0.152), (1.13, 0.205, 0.160, 0.145), (1.235, 0.212, 0.162, 0.150), (1.34, 0.214, 0.156, 0.154), (1.415, 0.192, 0.126, 0.138, 2.4), (1.465, 0.134, 0.090, 0.104, 2.2), (1.495, 0.090, 0.074, 0.082, 2.0)]


def man():
    """A long down jacket and a knitted cap."""
    Build.k = 1.0
    with group('legs'):
        boots(0.19, r=0.054)
        legs([(*r[:1], r[1] * 0.95, r[2] * 0.95, r[3] * 0.95) for r in TROUSERS[:-2]] + [(0.17, 0.062, 0.066, 0.070), (0.125, 0.061, 0.067, 0.070), (0.115, 0.055, 0.060, 0.062)], fold=0.007, gather=[0.8, 1.0, 0.8, 0.5, 0.6, 1.1, 1.2, 1.0, 0.6, 0.7, 1.1, 1.6, 1.0])
    with group('body'):
        coat(LONG_DOWN, 0.69, fold=0.004, puff=(0.088, 0.013), most=0.78, n=18)
        zip_line(0.71, 1.46)
        # The hood, laid back.
        with bone(trunk):
            cloth([[(x, y - 0.118, z) for x, y in oval(w, d, d * 1.1, 10, 2.2)] for z, w, d in ((1.375, 0.060, 0.030), (1.400, 0.105, 0.052), (1.450, 0.128, 0.062), (1.500, 0.112, 0.054), (1.522, 0.070, 0.030))], fold=0.006, lam=0.05, surf_name='coat')
        collar([(1.43, 0.098, 0.082, 0.094), (1.45, 0.112, 0.096, 0.108), (1.51, 0.106, 0.092, 0.104), (1.555, 0.092, 0.086, 0.094), (1.562, 0.078, 0.074, 0.082)], 'coat')
    with group('arms'):
        sleeves([(t, a * 1.04, b * 1.04) for t, a, b in SLEEVE], fold=0.004, gather=SLEEVE_FOLDS, puff=(0.078, 0.010))
        cuff(0.498, 0.534, 0.0485, 'coat_dark')
        hands('glove')
    with group('head'):
        head('skin', hair='hair', beard=None)
        knit_cap()


WOMAN = [(0.430, 0.205, 0.172, 0.178, 2.1), (0.442, 0.217, 0.184, 0.190, 2.1), (0.51, 0.217, 0.181, 0.188, 2.1), (0.58, 0.216, 0.178, 0.186, 2.1), (0.66, 0.215, 0.173, 0.183, 2.15), (0.74, 0.214, 0.168, 0.180, 2.2),
         (0.81, 0.211, 0.162, 0.176, 2.25), (0.88, 0.208, 0.156, 0.172), (1.00, 0.188, 0.140, 0.140), (1.08, 0.180, 0.140, 0.126), (1.20, 0.196, 0.160, 0.134), (1.32, 0.200, 0.150, 0.140), (1.405, 0.180, 0.118, 0.128, 2.4), (1.460, 0.126, 0.084, 0.096, 2.2), (1.490, 0.084, 0.068, 0.076, 2.0)]


def woman():
    """A down coat to below the knee, its hood up, trimmed with fur."""
    Build.k = 0.95
    with group('legs'):
        boots(0.33, r=0.054, toe=0.172, laces=False)
        legs([(*r[:1], r[1] * 0.88, r[2] * 0.88, r[3] * 0.88) for r in TROUSERS], fold=0.005, gather=TROUSER_FOLDS, hips=(0.165, 0.112, 0.130))
    with group('body'):
        coat(WOMAN, 0.43, fold=0.004, puff=(0.092, 0.012), most=0.85, n=20)
        zip_line(0.46, 1.45)
        with bone(trunk):
            ribbon(around(1.045, n=32), 0.030, lift=0.011, thick=0.008, closed=True, surf_name='coat_dark')
        collar([(1.42, 0.100, 0.088, 0.098), (1.44, 0.122, 0.108, 0.118), (1.48, 0.124, 0.112, 0.120), (1.52, 0.106, 0.100, 0.106), (1.535, 0.084, 0.080, 0.086)], 'wool', fold=0.008, lam=0.03)
        satchel('leather', side=1, k=0.74)
    with group('arms'):
        sleeves([(t, a * 0.95, b * 0.95) for t, a, b in SLEEVE], fold=0.004, gather=SLEEVE_FOLDS, puff=(0.078, 0.009))
        cuff(0.496, 0.534, 0.0475, 'coat_dark')
        hands('wool_dark', 0.94)
    with group('head'):
        head('skin', hair='hair')
        hood()


def hood(surf_name='coat', trim='fur_pale'):
    """A hood up: open at the face, its edge trimmed."""
    # Rings of the opening, going back over the head.
    rows = [(0.074, 0.112, 0.116, 0.142, -0.006), (0.030, 0.118, 0.138, 0.150, -0.006), (-0.030, 0.116, 0.142, 0.146, -0.004), (-0.085, 0.094, 0.118, 0.124, -0.004), (-0.122, 0.054, 0.066, 0.078, 0.0), (-0.134, 0.012, 0.014, 0.016, 0.0)]
    with bone(lambda p: (CHEST, HEAD, soft((p.z - 1.50) / 0.07))), at(0, 0, HEAD_Z + 0.118):
        def ring(y, w, up, dn, dz):
            out = []
            for i in range(14):
                a = TAU * i / 14
                c, s = math.cos(a), math.sin(a)
                out.append((w * c, y - (0.030 * max(0.0, -s)), dz + (up if s > 0 else dn) * s))
            return out
        rings = [ring(*r) for r in rows]
        cloth(rings, fold=0.004, lam=0.06, puff=(0.085, 0.006), caps=(False, True), surf_name=surf_name)
        # The trim is a thick ring round the opening.
        bmring = [ring(0.078, 0.114, 0.118, 0.146, -0.006), ring(0.096, 0.124, 0.128, 0.156, -0.006), ring(0.112, 0.112, 0.116, 0.142, -0.006), ring(0.104, 0.094, 0.098, 0.120, -0.006), ring(0.078, 0.092, 0.096, 0.118, -0.006)]
        cloth(bmring, fold=0.007, lam=0.016, caps=(False, False), surf_name=trim)
        # Between the trim and the cheeks: hair, or you would look out through the back.
        loft([ring(0.074, 0.106, 0.110, 0.134, -0.006), ring(0.012, 0.074, 0.084, 0.100, -0.004), ring(0.016, 0.062, 0.070, 0.086, -0.004), ring(0.080, 0.094, 0.098, 0.120, -0.006)], caps=(False, False), surf_name='hair')


def elder():
    """A padded cotton jacket with cloth buttons, a fur hat, felt boots."""
    Build.k = 1.0
    with group('legs'):
        boots(0.30, surf_name='mask_cloth', r=0.060, laces=False)
        legs([(*r[:1], r[1] * 1.05, r[2] * 1.05, r[3] * 1.05) for r in TROUSERS], fold=0.009, lam=0.065, gather=TROUSER_FOLDS)
    with group('body'):
        coat(slim(JACKET, 1.03), 0.842, fold=0.008, lam=0.09, gather=JACKET_FOLDS)
        with bone(trunk):
            ribbon(down(0.0, 0.86, 1.46, 16), 0.010, lift=0.010, thick=0.008, surf_name='coat_dark')
            for z in (0.92, 1.03, 1.14, 1.25, 1.36):
                stamp('=', (0.060, 0.013), (0, 1, z), (0, -1, 0), depth=0.012, surf_name='coat_dark')
            for s in (1, -1):
                stamp('=', (0.115, 0.125), (s * 0.108, 1, 0.965), (0, -1, 0), depth=0.007, surf_name='coat_light')
                stamp('=', (0.120, 0.020), (s * 0.108, 1, 1.030), (0, -1, 0), depth=0.010, surf_name='coat_dark')
        collar([(1.43, 0.092, 0.078, 0.090), (1.45, 0.106, 0.092, 0.102), (1.50, 0.100, 0.088, 0.098), (1.525, 0.084, 0.078, 0.086)], 'wool_dark')
    with group('arms'):
        sleeves(SLEEVE, fold=0.009, lam=0.06, gather=SLEEVE_FOLDS)
        cuff(0.500, 0.532, 0.0495, 'coat_dark')
        hands('wool_dark')
    with group('head'):
        head('skin', hair='hair_grey', beard='hair_grey', glasses=True)
        ushanka(top='coat_dark')


def person(make, **kw):
    """Everyone's picture is small, and their cloth takes no snow. Nothing baked
    may stand out further than `reach`."""
    return dict(make=make, person=True, keep=True, pixels=768, size=0.2, floor=0.5, reach=0.016, ground=0.25, **kw)


MODELS = {
    'soldier': person(soldier, seed=21),
    'militia': person(militia, seed=22),
    'survivor': person(survivor, seed=23),
    'survivor2': person(survivor2, seed=24),
    'man': person(man, seed=25),
    'woman': person(woman, seed=26),
    'elder': person(elder, seed=27),
}
