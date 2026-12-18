"""Smoke, fire and shell bursts as flip books: assets/models/{blast,smoke,flame}.jpg

    python tools/models/puffs.py [blast smoke flame]      (needs numpy, Pillow)

Each is a sheet of frames seen from the game's camera. A burst is a few dozen
lumps thrown up from the ground, ruffled by noise and lit through their own
thickness, worked out on a grid of cubes. In a picture red is how light the
smoke is there, green how thick, blue how hot; the game colours it
(crates/game/src/play/puffs.rs), so one sheet does for snow, soot and brick dust.
"""

import math
import os
import sys

import numpy as np
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'assets', 'models')
# To the light, as seen on screen: x right, y up, z toward the eye.
SUN = np.array([-0.55, 0.75, 0.37])
rng = np.random.default_rng(20310117)


_g = np.random.default_rng(7).normal(size=(1024, 3)).astype(np.float32)
SLOPES = _g / np.linalg.norm(_g, axis=1, keepdims=True)


def noise3(p, seed, again=None):
    """Smooth random values, 0 to 1 and mostly near the middle, at the places p
    (..., 3); the same again `again` cells further up."""
    i = np.floor(p).astype(np.int64)
    f = (p - i).astype(np.float32)
    w = f * f * f * (f * (f * 6 - 15) + 10)
    out = np.zeros(p.shape[:-1], np.float32)
    for c in range(8):
        o = (c & 1, c >> 1 & 1, c >> 2 & 1)
        up = i[..., 1] + o[1] if again is None else (i[..., 1] + o[1]) % again
        h = ((i[..., 0] + o[0]) * 374761393 + up * 668265263 + (i[..., 2] + o[2]) * 2147483647 + seed * 1274126177) & 0xFFFFFFFF
        h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
        g = SLOPES[(h ^ (h >> 16)) & 1023]
        v = sum(g[..., k] * (f[..., k] - o[k]) for k in range(3))
        for k in range(3):
            v = v * (w[..., k] if o[k] else 1 - w[..., k])
        out += v
    return np.clip(0.5 + 0.85 * out, 0, 1)


def turned(k):
    """A turn of its own for each size of ruffle, so that no straight lines show."""
    q, _ = np.linalg.qr(np.random.default_rng(100 + k).normal(size=(3, 3)))
    return q.astype(np.float32)


def billow(p, seed, octaves=4):
    """Rounded heads with sharp creases between them, like a cauliflower: 0 to 1."""
    out, amp, total = 0.0, 1.0, 0.0
    for k in range(octaves):
        out = out + amp * (1.0 - np.abs(noise3(p @ turned(k) * 2.1 ** k + k * 17.0, seed + k) * 2 - 1) * 2.0)
        total += amp
        amp *= 0.55
    return np.clip(out / total, -0.6, 1.0)


def grid(n):
    """Cube middles from -1 to 1: (across, up, toward the eye), up growing with the second index."""
    a = (np.arange(n, dtype=np.float32) + 0.5) / n * 2 - 1
    x, y, z = np.meshgrid(a, a, a, indexing='ij')
    return np.stack([x, y, z], -1)


def through(d, step):
    """How much of the sun's light reaches each cube: layer by layer down from the top."""
    n = d.shape[0]
    sx, sz = SUN[0] / SUN[1], SUN[2] / SUN[1]
    acc = np.zeros((n, n), np.float32)
    out = np.empty_like(d)
    idx = np.arange(n)

    def shift(a, by, axis):
        i = np.floor(idx + by).astype(int)
        f = np.float32((idx + by) - i)
        lo, hi = np.take(a, np.clip(i, 0, n - 1), axis), np.take(a, np.clip(i + 1, 0, n - 1), axis)
        f = f.reshape((-1, 1) if axis == 0 else (1, -1))
        return lo * (1 - f) + hi * f

    for y in range(n - 1, -1, -1):
        out[:, y] = acc
        acc = shift(shift(acc + d[:, y] * step, sx, 0), sz, 1)
    return out


def render(d, heat, thick, soft=1.0):
    """Look through the cubes along z. Returns (light, thickness, heat), each up by across."""
    n = d.shape[0]
    step = 2.0 / n
    # What the smoke scatters reaches further in than the straight light.
    deep = through(d, step) * thick
    sun = 0.66 * np.exp(-deep * 0.50) + 0.34 * np.exp(-deep * 0.10)
    above = np.cumsum(d[:, ::-1], axis=1)[:, ::-1] * step
    sky = np.exp(-above * thick * 0.30)
    lit = 0.16 + 0.58 * sun + 0.28 * sky
    a = 1 - np.exp(-d * step * thick * soft)
    front = np.cumprod(np.concatenate([np.ones_like(a[..., :1]), 1 - a[..., :0:-1]], -1), -1)[..., ::-1]
    w = a * front
    alpha = w.sum(-1)
    light = (w * lit).sum(-1) / np.maximum(alpha, 1e-4)
    hot = (w * heat).sum(-1)
    return [v.T[::-1] for v in (light, alpha, hot)]


def lumps(p, at, r, sharp=14.0, where=lambda c: c):
    """How far inside a heap of balls each cube is: 1 at a middle, 0 at the skin.
    `where` says where in the grid a place is, if the places are turned in it."""
    best = np.full(p.shape[:-1], -9.0, np.float32)
    total = np.zeros_like(best)
    for c, q in zip(at, r):
        if q <= 0.01:
            continue
        # Only the cubes near this ball.
        n = p.shape[0]
        m = where(c)
        lo = np.clip(((m - q * 1.9 + 1) / 2 * n).astype(int), 0, n)
        hi = np.clip(((m + q * 1.9 + 1) / 2 * n).astype(int) + 1, 0, n)
        if (hi <= lo).any():
            continue
        s = tuple(slice(a, b) for a, b in zip(lo, hi))
        v = 1 - np.linalg.norm(p[s] - c.astype(np.float32), axis=-1) / q
        total[s] += np.exp(np.minimum(v, 1) * sharp)
    best = np.where(total > 1e-6, np.log(np.maximum(total, 1e-6)) / sharp, -1.0)
    return best


# The camera looks down at the street by this much (crates/sim/src/cutaway.rs).
TILT = math.radians(36.0)
# Where the ground under the shell is in a picture of a burst, and how far out
# its skirt of smoke has got: puffs.rs stands the picture at its near edge.
FOOT = -0.40


def skirt(t):
    return 0.10 + 0.74 * (1 - math.exp(-3.2 * t))


def blast(n=128, size=256, cols=6, rows=5, only=None):
    """A shell in a frozen street: the flash, the crown of earth it throws up, the
    cloud that rolls out and hangs. 30 frames over 2.4 s, closer together at first."""
    g = grid(n)
    c, s = math.cos(TILT), math.sin(TILT)
    v, w = g[..., 1] - FOOT, g[..., 2] - 0.12
    # Across, up from the street, toward whoever looks.
    p = np.stack([g[..., 0], v * c + w * s, w * c - v * s], -1).astype(np.float32)
    back = lambda q: np.array([q[0], q[1] * c - q[2] * s + FOOT, q[1] * s + q[2] * c + 0.12])
    # The column, the skirt that rolls out along the street, and what stays over the hole.
    k = 34, 30, 12
    kind = np.repeat([0, 1, 2], k)
    k = len(kind)
    az = np.where(kind == 1, np.arange(k) * 2.39996 + rng.uniform(-0.3, 0.3, k), rng.uniform(0, math.tau, k))
    pick = lambda *spans: np.choose(kind, [rng.uniform(a, b, k) for a, b in spans])
    up = pick((0.35, 1.12), (0.03, 0.16), (0.05, 0.50))
    out = pick((0.04, 0.42), (0.40, 0.70), (0.0, 0.22))
    vel = np.stack([np.cos(az) * out, up, np.sin(az) * out], -1) * rng.uniform(0.85, 1.08, k)[:, None]
    r0, grow = pick((0.05, 0.09), (0.05, 0.08), (0.06, 0.09)), pick((0.15, 0.27), (0.13, 0.21), (0.16, 0.24))
    # Spikes of frozen earth, ahead of the smoke: the air stops them and they fall back.
    m = 30
    ja, je, jl = np.arange(m) * 2.39996 + rng.uniform(-0.4, 0.4, m), rng.uniform(0.62, 1.42, m), rng.uniform(4.2, 7.4, m)
    spike = np.stack([np.cos(ja) * np.cos(je), np.sin(je), np.sin(ja) * np.cos(je)], -1) * jl[:, None]
    fat = rng.uniform(0.75, 1.35, m)
    frames = []
    total = cols * rows
    for f in range(total):
        if only is not None and f not in only:
            continue
        t = 0.02 + 2.35 * (f / (total - 1)) ** 1.55
        age = t / 2.4
        drag = (1 - math.exp(-3.2 * t)) / 3.2
        at = vel * drag * 2.75
        at[:, 1] += 0.03 + np.choose(kind, [0.09 * t, 0.02 * t, 0.05 * t])
        at[:, 0] += 0.05 * t * t * at[:, 1]
        r = (r0 + grow * (1 - np.exp(-2.6 * t))) * (1.0 + 0.05 * max(0.0, t - 1.3))
        d = lumps(p, at, r, where=back)
        # The ruffles ride outward with the cloud.
        q = p / np.float32(0.40 + 0.95 * drag)
        b = billow(q * 2.6 + np.array([0, -0.35 * t, 0.2 * t], np.float32), 11)
        gone = max(0.0, age - 0.30) / 0.70
        # It comes apart from the skin inward, its edges softer all the while.
        d = d + (0.66 + 0.35 * gone) * (b - 0.62) + 0.06 - 0.58 * gone ** 1.25
        dens = np.clip(d * (5.0 - 3.4 * gone), 0, 1)
        fade = (1 - gone) ** 1.1
        if t < 1.1:
            balls, sizes = [], []
            for j in range(m):
                long = 0.05 + 0.09 * min(1.0, t * 4)
                for u in np.linspace(0.0, 1.0, 8):
                    h = max(0.0, t - long * u)
                    q2 = spike[j] * (1 - math.exp(-4.2 * h)) / 4.2
                    balls.append((q2[0], q2[1] - 1.55 * h * h + 0.02, q2[2]))
                    sizes.append(fat[j] * (0.020 + 0.030 * u) * math.exp(-1.1 * t))
            e = lumps(p, np.array(balls), np.array(sizes), where=back) + 1.3 * (noise3(p * 23.0, 5) - 0.5)
            dens = np.maximum(dens, np.clip(e * 4.0, 0, 1) * min(1.0, (1.1 - t) * 3.0))
        # Nothing below the street.
        dens = dens * np.clip(p[..., 1] * 26, 0, 1)
        cool = math.exp(-9.0 * t)
        core = np.exp(-np.sum((p - np.array([0, 0.22 + 0.5 * drag, 0], np.float32)) ** 2, -1) / (0.08 + 0.30 * drag))
        heat = np.clip(core * 2.6 * cool + (b - 0.3) * 1.2 * cool, 0, 1.6)
        light, alpha, hot = render(dens, heat, 44.0 * fade ** 1.5 + 2.0)
        alpha = alpha * min(1.0, 2.2 * fade)
        # The flash itself, before there is any smoke to hide it.
        hot = np.clip(hot + (1.2 * math.exp(-38 * t)) * alpha, 0, 1)
        frames.append((light, np.clip(alpha, 0, 1), hot))
        print('blast', f, round(t, 2), flush=True)
    if only is not None:
        return frames
    sheet(frames, size, cols, 'blast')


def smoke(n=96, size=128, kinds=4, ages=8):
    """Single puffs: each row one puff from when it is made till it has gone."""
    p = grid(n)
    frames = []
    for kind in range(kinds):
        k = 14
        az, el = rng.uniform(0, math.tau, k), rng.uniform(-0.5, 1.2, k)
        c = np.stack([np.cos(az) * np.cos(el), np.sin(el) * 0.9, np.sin(az) * np.cos(el)], -1) * rng.uniform(0.15, 0.42, k)[:, None]
        r = rng.uniform(0.26, 0.40, k)
        for a in range(ages):
            t = a / (ages - 1)
            s = 0.80 + 0.42 * t ** 0.7
            d = lumps(p, c * s * 1.25, r * s * (1.05 - 0.05 * t))
            b = billow(p / s * 2.6 + np.array([kind * 9.0, -0.8 * t, 0.5 * t], np.float32), 31 + kind)
            # It comes apart from the skin inward.
            d = d + 0.80 * (b - 0.62) + 0.06 - 0.62 * t ** 1.7
            dens = np.clip(d * (4.2 - 2.2 * t), 0, 1)
            light, alpha, hot = render(dens, np.zeros_like(dens), 30.0 * (1 - t) ** 1.2 + 2.2, 1.0)
            frames.append((light, np.clip(alpha * (1 - 0.55 * t ** 2), 0, 1), hot))
        print('smoke', kind, flush=True)
    sheet(frames, size, ages, 'smoke')


def flame(size=128, count=16, cols=4):
    """A fire that goes round: frame 16 leads back into frame 1."""
    n = size * 2
    x, y = np.meshgrid((np.arange(n) + 0.5) / n * 2 - 1, 1 - (np.arange(n) + 0.5) / n)
    frames = []

    for f in range(count):
        t = f / count

        def ruffle(across, up, cells, seed):
            """Moves up by whole cells in one round, so the last frame meets the first."""
            return noise3(np.stack([x * across + seed * 0.37, y * up - t * cells, np.full_like(x, 0.5)], -1), seed, cells) - 0.5

        sway, curl, lick = ruffle(1.2, 1.5, 2, 71), ruffle(3.1, 2.7, 5, 72), ruffle(7.3, 5.0, 9, 73)
        u = x + (sway * 1.5 + curl * 0.8) * y ** 0.9
        h = np.full_like(x, -1.0)
        # One mass, and tongues drawn to a point out of it.
        for c, w, top in ((0.0, 0.62, 0.50), (-0.36, 0.25, 0.62), (0.04, 0.33, 0.98), (0.38, 0.23, 0.72)):
            lean = u - c * (1 - 0.40 * y)
            wide = w * np.clip(1.06 - y / top, 0.02, 1) ** 0.75
            h = np.maximum(h, np.minimum(1 - (np.abs(lean) / wide) ** 1.5, (1 - y / top) * 1.9))
        # The edges tear, more the higher up.
        h = h + (curl * 2.3 + lick * 2.0) * (0.20 + 1.05 * y) * np.clip(h + 0.75, 0, 1) - 0.06
        # It sits on what burns, not on a line.
        h -= 0.9 * np.clip(0.10 + 0.16 * x ** 2 - y, 0, 1) * 8
        alpha = np.clip(h * 2.6, 0, 1) ** 1.2 * np.clip((1 - np.abs(x)) * 6, 0, 1)
        heat = np.clip(0.30 + h * 0.46 - 0.14 * y, 0, 0.86)
        frames.append((np.ones_like(h), alpha, heat * alpha))
    sheet(frames, size, cols, 'flame')


def sheet(frames, size, cols, name):
    rows = -(-len(frames) // cols)
    out = np.zeros((rows * size, cols * size, 3), np.float32)
    for i, f in enumerate(frames):
        im = np.stack([np.asarray(Image.fromarray(np.float32(c)).resize((size, size), Image.BICUBIC)) for c in f], -1)
        # Where there is nothing the smoke's own lightness goes on, or its rim comes out dark.
        own = (im[..., 0] * im[..., 1]).sum() / max(im[..., 1].sum(), 1e-4)
        im[..., 0] = own + (im[..., 0] - own) * np.clip(im[..., 1] * 9, 0, 1)
        # A frame keeps clear of its neighbours.
        edge = np.minimum(np.arange(size), np.arange(size)[::-1])
        rim = np.clip(np.minimum.outer(edge, edge) / (size * 0.035), 0, 1)
        im[..., 1:] *= rim[..., None]
        y, x = i // cols * size, i % cols * size
        out[y:y + size, x:x + size] = im
    px = (np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)
    path = os.path.join(OUT, name + '.jpg')
    Image.fromarray(px).save(path, quality=90, subsampling=0)
    print(name, px.shape, os.path.getsize(path) // 1024, 'KB')


if __name__ == '__main__':
    for what in sys.argv[1:] or ['blast', 'smoke', 'flame']:
        globals()[what]()
