"""The town's surfaces: plaster, brick, asphalt, paving, snow and the rest, as square
pictures that repeat without a seam.

    python -I tools/surfaces/make.py                 all of them, into assets/surfaces
    python -I tools/surfaces/make.py brick asphalt   just these
    python -I tools/surfaces/make.py --sheet out/surfaces.jpg   a look at them, lit

Every picture is made here from noise and arithmetic; nothing is photographed or
downloaded. Each surface is two files:

    <name>.jpg         what the town's colour is multiplied by, half its value: a pixel
                       of middle grey (linear 0.5) leaves the colour alone. The mean of
                       each is one, so the colours measured for data/heihe/look.json
                       stay the colours you see.
    <name>.relief.jpg  green and blue: how high the surface stands there, over the
                       surface's own depth; red: how rough it is.

weather.jpg and runs.jpg are noise the shader weathers everything with. surfaces.json
lists the surfaces in order with their size on the ground and their depth: the same
order and sizes as sim::surface::Surface, which a test there checks. Sizes are real ones: a brick is 240 x 53 mm with 10 mm of
mortar, a footway paver 200 x 100 mm, a roll of roofing felt a metre wide.
"""

import json
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFile

# Room for the noisiest of them in one go.
ImageFile.MAXBLOCK = 1 << 24

N = 1024
HERE = Path(__file__).resolve().parents[2]
OUT = HERE / "assets" / "surfaces"


# --- the tools ---------------------------------------------------------------

def rng(seed):
    return np.random.default_rng(seed)


def grid(n=N):
    a = (np.arange(n) + 0.5) / n
    return np.meshgrid(a, a)  # u across, v down


def spectral(seed, lo, hi, slope=1.0, stretch=(1.0, 1.0), n=N):
    """Noise with waves between `lo` and `hi` across the picture, stronger the longer
    they are (`slope`), stretched along either side. Mean nought, spread one."""
    r = rng(seed)
    fx = np.fft.fftfreq(n, 1.0 / n) * stretch[0]
    fy = np.fft.fftfreq(n, 1.0 / n) * stretch[1]
    gx, gy = np.meshgrid(fx, fy)
    f = np.hypot(gx, gy)
    amp = np.zeros_like(f)
    keep = (f >= lo) & (f <= hi)
    amp[keep] = f[keep] ** -slope
    phase = r.uniform(0, 2 * np.pi, (n, n))
    field = np.fft.ifft2(amp * np.exp(1j * phase)).real
    field -= field.mean()
    return field / max(field.std(), 1e-9)


def level(x):
    """The same shape with every value as common as every other, 0 to 1."""
    flat = np.argsort(np.argsort(x, axis=None), axis=None)
    return (flat / (x.size - 1)).reshape(x.shape)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def blur(x, sigma):
    """A soft blur that wraps round."""
    n = x.shape[0]
    f = np.fft.fftfreq(n)
    g = np.exp(-2 * (np.pi * sigma * f) ** 2)
    return np.fft.ifft2(np.fft.fft2(x) * g[None, :] * g[:, None]).real


def warp(x, du, dv):
    """x looked up at a place moved by du, dv pixels (wrapping, blended)."""
    n = x.shape[0]
    j, i = np.mgrid[0:n, 0:n].astype(float)
    u, v = (i + du) % n, (j + dv) % n
    i0, j0 = np.floor(u).astype(int) % n, np.floor(v).astype(int) % n
    i1, j1 = (i0 + 1) % n, (j0 + 1) % n
    tx, ty = u - np.floor(u), v - np.floor(v)
    return (x[j0, i0] * (1 - tx) + x[j0, i1] * tx) * (1 - ty) + (x[j1, i0] * (1 - tx) + x[j1, i1] * tx) * ty


def cells(seed, across, down=None, jitter=0.8):
    """Distance to the nearest and second nearest of scattered points, and which
    point is nearest. Wraps."""
    down = down or across
    r = rng(seed)
    px = (np.arange(across)[None, :] + 0.5 + jitter * (r.random((down, across)) - 0.5)) / across
    py = (np.arange(down)[:, None] + 0.5 + jitter * (r.random((down, across)) - 0.5)) / down
    u, v = grid()
    ci, cj = np.floor(u * across).astype(int), np.floor(v * down).astype(int)
    f1, f2 = np.full((N, N), 9.0), np.full((N, N), 9.0)
    who = np.zeros((N, N), int)
    for dj in (-1, 0, 1):
        for di in (-1, 0, 1):
            i, j = (ci + di) % across, (cj + dj) % down
            dx = np.abs(px[j, i] - u)
            dy = np.abs(py[j, i] - v)
            dx, dy = np.minimum(dx, 1 - dx), np.minimum(dy, 1 - dy)
            d = np.hypot(dx * across, dy * across)
            near = d < f1
            f2 = np.where(near, f1, np.minimum(f2, d))
            who = np.where(near, j * across + i, who)
            f1 = np.where(near, d, f1)
    return f1, f2, who


def laid(seed, across, down, shift, joint):
    """Pieces laid in rows, each row moved along by `shift` of a piece. Returns which
    piece (a number), where in it (0..1 each way), and how far in from its edge in
    metres-of-a-row units given by `joint` = (joint width, piece width, piece height)."""
    u, v = grid()
    row = np.floor(v * down).astype(int)
    x = u * across + (row * shift)
    col = np.floor(x).astype(int) % across
    fu, fv = x - np.floor(x), v * down - row
    _, pw, ph = joint
    edge = np.minimum(np.minimum(fu, 1 - fu) * pw, np.minimum(fv, 1 - fv) * ph)
    return row * across + col, fu, fv, edge


def per(seed, which, lo=0.0, hi=1.0):
    """One random number for each piece."""
    r = rng(seed)
    table = r.uniform(lo, hi, int(which.max()) + 1)
    return table[which]


def walk_cracks(seed, count, length, step=6.0, wander=0.35, branch=0.02, width=1.6, straight=None):
    """Cracks that wander and branch, drawn with wrapping. 1 in the crack."""
    r = rng(seed)
    big = Image.new("L", (N, N), 0)
    d = ImageDraw.Draw(big)
    todo = []
    for _ in range(count):
        a = r.uniform(0, 2 * np.pi) if straight is None else straight[r.integers(len(straight))] + r.normal(0, 0.06)
        todo.append((r.uniform(0, N), r.uniform(0, N), a, length * r.uniform(0.5, 1.3), width * r.uniform(0.7, 1.2)))
    while todo:
        x, y, a, left, w = todo.pop()
        home = a
        while left > 0:
            a += r.normal(0, wander)
            a += (home - a) * 0.25
            s = step * r.uniform(0.6, 1.4)
            nx, ny = x + np.cos(a) * s, y + np.sin(a) * s
            for ox in (-N, 0, N):
                for oy in (-N, 0, N):
                    if -40 < x + ox < N + 40 and -40 < y + oy < N + 40:
                        d.line([(x + ox, y + oy), (nx + ox, ny + oy)], fill=255, width=max(1, int(round(w))))
            x, y = nx % N, ny % N
            left -= s
            w *= 0.997
            if r.random() < branch and left > 60:
                todo.append((x, y, a + r.choice([-1, 1]) * r.uniform(0.5, 1.1), left * r.uniform(0.25, 0.6), w * 0.8))
    img = np.asarray(big, float) / 255
    return np.clip(blur(img, 0.7) * 1.5, 0, 1)


def stamped(seed, count, sizes, turn=0.0):
    """Rectangles laid at random (patches in a road, repairs on a wall): which one is
    on top (0 none) and the distance in from its edge, in pixels. Wraps."""
    r = rng(seed)
    j, i = np.mgrid[0:N, 0:N].astype(float)
    top = np.zeros((N, N), int)
    inside = np.zeros((N, N))
    for k in range(count):
        w, h = r.uniform(*sizes[0]), r.uniform(*sizes[1])
        if r.random() < 0.5:
            w, h = h, w
        cx, cy, a = r.uniform(0, N), r.uniform(0, N), r.normal(0, turn) if turn else 0.0
        dx = (i - cx + N / 2) % N - N / 2
        dy = (j - cy + N / 2) % N - N / 2
        x, y = dx * np.cos(a) + dy * np.sin(a), -dx * np.sin(a) + dy * np.cos(a)
        e = np.minimum(w / 2 - np.abs(x), h / 2 - np.abs(y))
        hit = e > 0
        top[hit] = k + 1
        inside[hit] = e[hit]
    return top, inside


def rgb(r, g=None, b=None):
    g = r if g is None else g
    b = r if b is None else b
    return np.stack([r, g, b], axis=-1)


def tinted(x, colour):
    return x[..., None] * np.asarray(colour)[None, None, :]


def over(base, top, how):
    return base * (1 - how[..., None]) + top * how[..., None]


# --- the surfaces ------------------------------------------------------------
# Each returns (colour factor HxWx3, height 0..1, roughness 0..1).

def plaster():
    """Painted render, some winters old: 5 m across."""
    broad = spectral(11, 1, 9, 1.2)
    mottled = spectral(12, 8, 60, 1.0)
    grain = spectral(13, 90, 420, 0.4)
    c = 1 + 0.035 * broad + 0.028 * mottled + 0.022 * grain
    h = 0.5 + 0.05 * mottled + 0.10 * grain
    col = rgb(c)
    # Made good here and there: another tin of the same paint, its edge feathered.
    which, inside = stamped(14, 5, ((70, 230), (60, 190)), 0.03)
    tone = np.array([1, 0.955, 1.045, 0.94, 1.03, 0.965])[which]
    soft = smooth(0, 5, inside + 2.2 * spectral(15, 20, 160, 0.6))
    col *= (1 + (tone - 1) * soft)[..., None]
    h += 0.05 * soft
    # Hairline cracks, and the places where the paint has let go of the render.
    hair = walk_cracks(16, 10, 330, 5, 0.42, 0.030, 1.0)
    loose = level(spectral(17, 5, 46, 1.1) + 0.35 * spectral(18, 60, 220, 0.6))
    gone = smooth(0.984, 0.990, loose)
    rim = smooth(0.975, 0.984, loose) * (1 - gone)
    col = over(col, rgb(0.80 * c, 0.82 * c, 0.84 * c), gone * 0.85)
    col *= (1 + 0.06 * rim)[..., None]
    col *= (1 - 0.40 * hair * (0.4 + 0.6 * level(broad)))[..., None]
    h -= 0.28 * gone + 0.30 * hair
    h += 0.10 * rim
    rough = 0.86 + 0.04 * mottled
    return col, h, rough


def tile():
    """Small glazed facing tiles, 240 x 60 mm, laid in running bond: 2.4 m across."""
    which, fu, fv, edge = laid(21, 10, 40, 0.5, (0, 0.24, 0.06))
    joint = 1 - smooth(0.0022, 0.0050, edge)
    each = per(22, which, -1, 1)
    warm = per(23, which, -1, 1)
    c = 1 + 0.055 * each + 0.02 * spectral(24, 2, 14, 1.2) + 0.012 * spectral(25, 80, 300, 0.4)
    col = rgb(c * (1 + 0.018 * warm), c, c * (1 - 0.022 * warm))
    crown = np.sqrt(np.clip(edge / 0.018, 0, 1))
    tilt = per(26, which, -1, 1) * (fu - 0.5) * 0.10 + per(27, which, -1, 1) * (fv - 0.5) * 0.10
    h = 0.45 + 0.35 * crown + tilt
    # Two or three to the square metre have come off and left the bed.
    lost = per(28, which) > 0.991
    bed = 0.62 + 0.05 * spectral(29, 60, 300, 0.4)
    col = over(col, rgb(bed * 1.02, bed, bed * 0.97), (lost & (joint < 0.5)).astype(float))
    h = np.where(lost, 0.12 + 0.03 * spectral(30, 60, 260, 0.4), h)
    col = over(col, rgb(0.72 * np.ones_like(c), 0.70 * np.ones_like(c), 0.67 * np.ones_like(c)), joint * 0.85)
    h = h * (1 - joint) + 0.18 * joint
    rough = np.where(lost, 0.92, 0.36 + 0.06 * each) * (1 - joint) + 0.92 * joint
    return col, h, rough


def brick():
    """Red brick, 240 x 53 mm in 10 mm of mortar: 2 m across, 32 courses."""
    which, fu, fv, edge = laid(41, 8, 32, 0.5, (0, 0.25, 0.0625))
    edge = edge + 0.0012 * spectral(42, 40, 300, 0.7)
    joint = 1 - smooth(0.0042, 0.0070, edge)
    each = per(43, which, -1, 1)
    burnt = smooth(0.80, 1.0, per(44, which))
    pale = smooth(0.86, 1.0, per(45, which))
    skin = 0.07 * spectral(46, 30, 200, 0.7) + 0.05 * spectral(47, 160, 480, 0.2)
    c = 1 + 0.13 * each + skin - 0.30 * burnt + 0.16 * pale
    col = rgb(c * 1.02, c * (0.97 + 0.10 * pale), c * (0.95 + 0.14 * pale + 0.10 * burnt))
    mortar = 1 + 0.06 * spectral(48, 60, 320, 0.4)
    col = over(col, rgb(1.16 * mortar, 1.80 * mortar, 1.92 * mortar), joint * 0.9)
    h = 0.62 + 0.08 * each + 0.05 * skin / 0.07 + (fv - 0.5) * 0.05 * per(49, which, -1, 1)
    h = h * (1 - joint) + 0.22 * joint
    # Frost has taken the face off a few.
    shot = per(50, which) > 0.965
    h = np.where(shot & (joint < 0.5), h - 0.22 + 0.05 * spectral(51, 40, 200, 0.5), h)
    rough = 0.90 + 0.03 * skin
    return col, h, rough


def stone():
    """Dressed blocks, 900 x 450 mm, with sunk joints: 3.6 m across."""
    which, fu, fv, edge = laid(61, 4, 8, 0.5, (0, 0.90, 0.45))
    joint = 1 - smooth(0.006, 0.016, edge)
    chamfer = smooth(0.004, 0.030, edge)
    each = per(62, which, -1, 1)
    c = 1 + 0.045 * each + 0.030 * spectral(63, 3, 30, 1.1) + 0.030 * spectral(64, 70, 420, 0.3)
    pits = smooth(0.975, 0.995, level(spectral(65, 60, 260, 0.5)))
    col = rgb(c) * (1 - 0.20 * pits - 0.42 * joint)[..., None]
    h = 0.15 + 0.60 * chamfer + 0.03 * each + 0.04 * spectral(66, 50, 300, 0.4) - 0.15 * pits
    chips = walk_cracks(67, 5, 70, 5, 0.6, 0.02, 1.3)
    col *= (1 - 0.35 * chips)[..., None]
    h -= 0.22 * chips
    return col, h, 0.84 + 0.05 * joint


def concrete():
    """Cement render and cast concrete: 4 m across."""
    broad, mid = spectral(81, 1, 8, 1.2), spectral(82, 8, 60, 1.0)
    grain = spectral(83, 100, 460, 0.2)
    c = 1 + 0.05 * broad + 0.045 * mid + 0.035 * grain
    holes = smooth(0.992, 0.998, level(spectral(84, 70, 220, 0.2)))
    crack = walk_cracks(85, 6, 380, 6, 0.35, 0.02, 1.2)
    # The boards it was cast against, a metre and a third apart.
    u, v = grid()
    lift = np.abs(((v * 3) % 1) - 0.5)
    seam = smooth(0.492, 0.499, lift) * 0.8
    col = rgb(c, c, c * 0.992) * (1 - 0.30 * holes - 0.45 * crack - 0.10 * seam)[..., None]
    h = 0.55 + 0.06 * mid + 0.08 * grain - 0.35 * holes - 0.35 * crack + 0.16 * seam
    return col, h, 0.90 + 0.03 * mid


def felt():
    """Roofing felt in metre-wide rolls, torched down and patched: 8 m across."""
    u, v = grid()
    wob = 0.012 * spectral(101, 2, 14, 1.2)
    x = (v + wob * 0.25) * 8
    row = np.floor(x).astype(int) % 8
    f = x - np.floor(x)
    tone = per(102, row, -1, 1)
    c = 1 + 0.055 * tone + 0.04 * spectral(103, 2, 18, 1.2) + 0.075 * spectral(104, 160, 500, 0.0)
    lap = np.exp(-((f - 0.055) / 0.030) ** 2)          # the torched edge, run out black
    run = level(spectral(105, 10, 90, 0.7, (1.0, 0.35)))
    lap = np.clip(lap * (0.45 + 0.9 * run), 0, 1)
    ends = (np.arange(8) * 0.37 + 0.11) % 1            # where one roll ends and the next starts
    du = np.abs(((u - ends[row]) + 0.5) % 1 - 0.5) * 8
    butt = np.exp(-(du / 0.035) ** 2) * (0.5 + 0.6 * run)
    tar = np.clip(np.maximum(lap, butt), 0, 1)
    col = rgb(c) * (1 - 0.52 * tar)[..., None]
    # Patches, blacker than what they were laid on, with bitumen squeezed out round them.
    which, inside = stamped(106, 7, ((60, 190), (50, 130)), 0.25)
    on = smooth(0, 3, inside)
    ring = np.exp(-((inside - 3) / 5) ** 2) * (which > 0)
    col *= (1 - on * np.array([0, .20, .13, .26, .10, .22, .16, .24])[which] - 0.28 * ring)[..., None]
    # Where water stands it leaves silt.
    pond = level(spectral(107, 1, 6, 1.4))
    silt = smooth(0.80, 0.93, pond)
    shore = np.exp(-((pond - 0.82) / 0.018) ** 2)
    col = over(col, rgb(1.22 * c, 1.17 * c, 1.08 * c), silt * 0.45)
    col *= (1 - 0.10 * shore)[..., None]
    h = 0.4 + 0.10 * spectral(108, 120, 460, 0.1) + 0.34 * np.exp(-((f - 0.02) / 0.05) ** 2) + 0.18 * on + 0.10 * butt
    h += 0.05 * spectral(109, 3, 20, 1.1) - 0.10 * silt
    rough = 0.93 - 0.35 * tar - 0.10 * silt
    return col, h, rough


def steel():
    """Painted profiled sheet, ribs a quarter of a metre apart running up the picture:
    4 m across."""
    u, v = grid()
    f = (u * 16) % 1
    up = smooth(0.06, 0.16, f) * (1 - smooth(0.34, 0.44, f))
    mid = 0.10 * np.exp(-((f - 0.72) / 0.035) ** 2)
    h = 0.10 + 0.78 * up + mid
    sheet = np.floor(u * 4).astype(int) + 4 * np.floor((v + 0.0) * 2).astype(int)
    tone = per(121, sheet, -1, 1)
    c = 1 + 0.025 * tone + 0.030 * spectral(122, 2, 20, 1.2) + 0.012 * spectral(123, 100, 400, 0.2)
    # Laps, and the screws each side of them with a tear of rust below.
    lap = np.abs(((v * 2) % 1) - 0.5)
    edge = smooth(0.4935, 0.4975, lap)
    r = rng(124)
    rust = np.zeros((N, N))
    img = Image.new("L", (N, N), 0)
    d = ImageDraw.Draw(img)
    heads = Image.new("L", (N, N), 0)
    dh = ImageDraw.Draw(heads)
    for row in range(8):
        y = (row + 0.5) * N / 8
        for k in range(0, 16, 2):
            x = (k + 0.25) * N / 16
            dh.ellipse([x - 3, y - 3, x + 3, y + 3], fill=255)
            if r.random() < 0.42:
                run = r.uniform(10, 85)
                for oy in (0, -N):
                    d.polygon([(x - 2.2, y + oy), (x + 2.2, y + oy), (x + 0.8, y + oy + run), (x - 0.8, y + oy + run)], fill=int(r.uniform(90, 255)))
    rust = blur(np.asarray(img, float) / 255, 1.4)
    head = blur(np.asarray(heads, float) / 255, 0.8)
    scab = smooth(0.965, 0.992, level(spectral(125, 5, 60, 0.9) + 1.2 * edge))
    rust = np.clip(rust * 1.2 + scab * 0.8, 0, 1)
    shade = 1 - 0.16 * (smooth(0.0, 0.07, f) * (1 - smooth(0.07, 0.16, f))) - 0.16 * (smooth(0.36, 0.44, f) * (1 - smooth(0.44, 0.52, f)))
    col = rgb(c * shade)
    col = over(col, rgb(0.92 * c, 0.60 * c, 0.42 * c), rust * 0.75)
    col *= (1 - 0.35 * edge - 0.25 * head)[..., None]
    h = h + 0.10 * head - 0.08 * edge
    return col, h, 0.46 + 0.40 * rust + 0.03 * tone


def asphalt():
    """A street that has been through many winters: 12 m across."""
    fine = spectral(141, 190, 512, -0.2)
    stones = level(spectral(142, 120, 420, 0.1))
    broad, mid = spectral(143, 1, 7, 1.3), spectral(144, 7, 50, 1.0)
    c = 1 + 0.065 * broad + 0.045 * mid + 0.075 * fine + 0.12 * smooth(0.93, 0.99, stones)
    h = 0.55 + 0.13 * fine + 0.03 * mid
    col = rgb(c, c, c * 1.005)
    # Squares dug up and laid again, some newer and blacker, some older and paler.
    which, inside = stamped(145, 6, ((90, 300), (60, 150)), 0.02)
    on = smooth(0, 2.5, inside)
    tone = np.array([1, 0.80, 1.10, 0.74, 0.90, 1.13, 0.84])[which]
    col *= (1 + (tone - 1) * on)[..., None]
    seam = np.exp(-((inside - 1.5) / 2.2) ** 2) * (which > 0)
    h += on * np.array([0, .10, -.08, .12, .06, -.06, .10])[which]
    # Frost cracks: across the road, along it, and crazed where the bed has gone.
    long = walk_cracks(146, 7, 820, 8, 0.30, 0.016, 1.9, straight=(0.0, np.pi / 2))
    short = walk_cracks(147, 10, 260, 6, 0.5, 0.035, 1.2)
    f1, f2, _ = cells(148, 46)
    web = 1 - smooth(0.02, 0.10, warp(f2 - f1, 5 * spectral(149, 6, 40, 0.8), 5 * spectral(150, 6, 40, 0.8)))
    tired = smooth(0.80, 0.90, level(spectral(151, 2, 11, 1.2)))
    web *= tired
    # Some of the long ones were run with tar, which dried in a ribbon.
    tar = np.clip(blur(walk_cracks(152, 3, 900, 9, 0.22, 0.004, 4.5, straight=(0.0, np.pi / 2)), 0.6), 0, 1)
    crack = np.clip(np.maximum(np.maximum(long, short * 0.8), web * 0.85), 0, 1)
    col *= (1 - 0.58 * crack * (1 - tar))[..., None]
    col = over(col, rgb(0.46 * c, 0.46 * c, 0.48 * c), np.clip(tar + 0.7 * seam, 0, 1) * 0.85)
    # The lips of a crack are worn pale.
    lips = np.clip(blur(crack, 3.0) * 1.6 - crack, 0, 1)
    col *= (1 + 0.13 * lips)[..., None]
    h -= 0.42 * crack * (1 - tar)
    h = h * (1 - 0.7 * tar) + 0.62 * 0.7 * tar
    # Oil and grit.
    stain = smooth(0.88, 0.97, level(spectral(153, 4, 26, 1.1)))
    col *= (1 - 0.14 * stain)[..., None]
    rough = 0.90 - 0.30 * tar - 0.10 * stain + 0.02 * mid
    return col, h, rough


def pavers():
    """Footway pavers, 200 x 100 mm, in basket pairs: 2.4 m across."""
    u, v = grid()
    s = 12
    bu, bv = np.floor(u * s).astype(int), np.floor(v * s).astype(int)
    fu, fv = u * s - bu, v * s - bv
    turn = (bu + bv) % 2 == 0
    a, b = np.where(turn, fu, fv), np.where(turn, fv, fu)   # a along the paver, b across the pair
    half = (b > 0.5).astype(int)
    fb = (b * 2) % 1
    which = (bv * s + bu) * 2 + half
    edge = np.minimum(np.minimum(a, 1 - a) * 0.20, np.minimum(fb, 1 - fb) * 0.10)
    edge = edge + 0.0006 * spectral(161, 60, 300, 0.5)
    joint = 1 - smooth(0.0018, 0.0042, edge)
    chamfer = smooth(0.001, 0.010, edge)
    each = per(162, which, -1, 1)
    pale = smooth(0.82, 0.90, per(163, which))
    dark = smooth(0.80, 0.95, per(164, which))
    c = 1 + 0.10 * each + 0.05 * spectral(165, 90, 460, 0.2) + 0.05 * spectral(166, 2, 14, 1.2)
    col = rgb(c * (1 + 0.16 * pale - 0.20 * dark), c * (1 + 0.40 * pale - 0.18 * dark), c * (1 + 0.46 * pale - 0.14 * dark))
    col = over(col, rgb(0.62 * np.ones_like(c), 0.66 * np.ones_like(c), 0.66 * np.ones_like(c)), joint * 0.85)
    # None of them has stayed quite level.
    tilt = per(167, which, -1, 1) * (a - 0.5) * 0.30 + per(168, which, -1, 1) * (fb - 0.5) * 0.22
    sunk = 0.10 * per(169, which, -1, 1)
    h = (0.55 + tilt + sunk + 0.03 * spectral(170, 100, 420, 0.2)) * chamfer + 0.12 * (1 - chamfer)
    broken = walk_cracks(171, 10, 46, 5, 0.3, 0.0, 1.3)
    col *= (1 - 0.35 * broken)[..., None]
    h -= 0.22 * broken
    rough = 0.86 + 0.06 * joint
    return col, h, rough


def slabs():
    """Flamed granite, 600 x 300 mm: 4.8 m across."""
    which, fu, fv, edge = laid(181, 8, 16, 0.5, (0, 0.60, 0.30))
    joint = 1 - smooth(0.0025, 0.0065, edge)
    each = per(182, which, -1, 1)
    warm = per(183, which, -1, 1)
    speck = spectral(184, 220, 512, -0.3)
    mica = smooth(0.90, 0.99, level(spectral(185, 170, 480, 0.0)))
    c = 1 + 0.085 * each + 0.085 * speck - 0.24 * mica + 0.025 * spectral(186, 2, 16, 1.2)
    col = rgb(c * (1 + 0.02 * warm), c, c * (1 - 0.02 * warm)) * (1 - 0.50 * joint)[..., None]
    tilt = per(187, which, -1, 1) * (fu - 0.5) * 0.20 + per(188, which, -1, 1) * (fv - 0.5) * 0.14
    h = 0.60 + tilt + 0.05 * speck
    crack = walk_cracks(189, 6, 110, 6, 0.25, 0.0, 1.4)
    col *= (1 - 0.40 * crack)[..., None]
    h = h * (1 - joint) + 0.16 * joint - 0.25 * crack
    return col, h, 0.74 + 0.12 * joint


def yard():
    """Concrete laid in bays of three metres and left to crack: 12 m across."""
    u, v = grid()
    s = 4
    bu, bv = np.floor(u * s).astype(int), np.floor(v * s).astype(int)
    fu, fv = u * s - bu, v * s - bv
    which = bv * s + bu
    edge = np.minimum(np.minimum(fu, 1 - fu), np.minimum(fv, 1 - fv)) * 3.0 + 0.006 * spectral(201, 10, 120, 0.8)
    joint = 1 - smooth(0.010, 0.026, edge)
    each = per(202, which, -1, 1)
    c = 1 + 0.055 * each + 0.05 * spectral(203, 1, 10, 1.2) + 0.04 * spectral(204, 12, 90, 0.9) + 0.045 * spectral(205, 180, 512, 0.0)
    crack = np.maximum(walk_cracks(206, 9, 420, 7, 0.35, 0.02, 1.5), 0.7 * walk_cracks(207, 12, 150, 6, 0.5, 0.03, 1.1))
    spall = smooth(0.955, 0.975, level(spectral(208, 5, 60, 1.0) + 2.2 * np.exp(-(edge / 0.10) ** 2)))
    col = rgb(c, c * 0.998, c * 0.985) * (1 - 0.50 * joint - 0.50 * crack * (1 - joint))[..., None]
    col = over(col, rgb(0.82 * c, 0.79 * c, 0.74 * c), spall * 0.7)
    h = 0.62 + 0.10 * each + 0.05 * spectral(209, 160, 500, 0.0) - 0.40 * joint - 0.35 * crack - 0.22 * spall
    stain = smooth(0.84, 0.95, level(spectral(210, 3, 18, 1.1)))
    col *= (1 - 0.13 * stain)[..., None]
    return col, h, 0.90 - 0.06 * stain


def snow():
    """Snow as it fell and has settled since: soft lumps, a wind-worked skin: 14 m across."""
    soft = spectral(221, 1, 6, 1.6)
    lumps = spectral(222, 5, 28, 1.5)
    skin = spectral(223, 28, 120, 1.25)
    # Low steps the wind has cut, one side steeper than the other.
    wave = spectral(224, 4, 40, 1.4, (0.75, 1.3))
    step = np.roll(wave, 5, 1) - wave
    grain = spectral(225, 220, 512, -0.3)
    h = 0.45 + 0.10 * soft + 0.095 * lumps + 0.030 * skin + 0.030 * step / max(step.std(), 1e-9) * smooth(0.35, 0.8, level(soft)) + 0.010 * grain
    hollow = level(-(h - blur(h, 16)))
    c = 1.0 + 0.012 * grain - 0.050 * (hollow - 0.5) + 0.010 * soft
    col = rgb(c - 0.016 * (hollow - 0.5), c, c + 0.020 * (hollow - 0.5))
    # Clods, and what the wind has dropped on it.
    clods = smooth(0.9935, 0.9975, level(spectral(226, 40, 120, 0.6)))
    h += 0.11 * blur(clods, 1.6)
    specks = smooth(0.9975, 0.9992, level(spectral(227, 120, 400, 0.2)))
    col *= (1 - 0.35 * specks)[..., None]
    return col, h, 0.80 + 0.03 * grain


def packed():
    """Snow driven and trodden hard, with the ice coming through: 9 m across."""
    broad = spectral(241, 1, 8, 1.2)
    lump = spectral(242, 12, 70, 0.8)
    grit = spectral(243, 120, 480, 0.1)
    # Soles: a few hundred prints, pressed in at every angle.
    r = rng(244)
    img = Image.new("L", (N, N), 0)
    d = ImageDraw.Draw(img)
    px = N / 9.0
    for _ in range(420):
        x, y, a = r.uniform(0, N), r.uniform(0, N), r.uniform(0, 2 * np.pi)
        s = r.uniform(0.85, 1.1) * px
        ca, sa = np.cos(a), np.sin(a)
        for ox in (-N, 0, N):
            for oy in (-N, 0, N):
                cx, cy = x + ox, y + oy
                if not (-60 < cx < N + 60 and -60 < cy < N + 60):
                    continue
                for (along, wide, deep) in ((0.075, 0.048, 0.085), (-0.085, 0.036, 0.05)):
                    pts = []
                    for k in range(14):
                        t = k * 2 * np.pi / 14
                        lx, ly = along + np.cos(t) * deep, np.sin(t) * wide
                        pts.append((cx + (lx * ca - ly * sa) * s, cy + (lx * sa + ly * ca) * s))
                    d.polygon(pts, fill=int(r.uniform(90, 230)))
    prints = blur(np.asarray(img, float) / 255, 0.9)
    icy = level(broad + 0.55 * spectral(245, 6, 34, 1.0))
    ice = smooth(0.74, 0.84, icy)
    prints *= 1 - ice
    muck = level(spectral(246, 2, 22, 1.1) + 0.4 * lump)
    soil = smooth(0.62, 0.95, muck) * (1 - 0.5 * ice)
    c = 1 + 0.035 * broad + 0.045 * lump + 0.045 * grit - 0.16 * prints
    col = rgb(c)
    col = over(col, rgb(0.80 * c, 0.74 * c, 0.66 * c), soil * 0.55)
    col = over(col, rgb(0.74 * c, 0.80 * c, 0.86 * c), ice * 0.80)
    scratch = walk_cracks(247, 26, 170, 9, 0.05, 0.0, 1.0) * ice
    col *= (1 + 0.14 * scratch)[..., None]
    specks = smooth(0.988, 0.996, level(spectral(248, 110, 420, 0.1)))
    col *= (1 - 0.42 * specks)[..., None]
    h = 0.52 + 0.10 * lump + 0.05 * grit - 0.42 * prints
    h = h * (1 - ice) + (0.42 + 0.02 * lump - 0.05 * scratch) * ice
    rough = 0.82 * (1 - ice) + 0.20 * ice + 0.10 * specks
    return col, h, rough


def grass():
    """Mown verge with clover, bare patches and last year's straw: 7 m across."""
    blades = spectral(261, 90, 420, 0.25)
    blades = warp(blades, 7 * spectral(262, 4, 30, 0.9), 7 * spectral(263, 4, 30, 0.9))
    tuft = spectral(264, 14, 90, 0.7)
    broad = spectral(265, 1, 9, 1.2)
    c = 1 + 0.15 * blades + 0.11 * tuft + 0.07 * broad
    dry = level(broad * 0.6 + 0.8 * spectral(266, 5, 40, 0.9))
    col = rgb(c * (1 + 0.16 * (dry - 0.5)), c, c * (1 - 0.10 * (dry - 0.5)))
    bare = smooth(0.90, 0.965, level(spectral(267, 2, 16, 1.1) + 0.45 * tuft))
    earth = 0.95 + 0.07 * spectral(268, 50, 400, 0.4)
    col = over(col, rgb(1.36 * earth, 0.92 * earth, 0.88 * earth), bare * 0.80)
    h = 0.45 + 0.16 * blades + 0.12 * tuft - 0.25 * bare
    flowers = smooth(0.9988, 0.9994, level(spectral(269, 70, 240, 0.1))) * (1 - bare)
    col = over(col, rgb(1.9 * np.ones_like(c), 1.6 * np.ones_like(c), 1.2 * np.ones_like(c)), flowers)
    return col, h, 0.93 + 0.02 * tuft


def wood():
    """Planks side by side, painted once: 2 m across, ten boards."""
    u, v = grid()
    f = (u * 10) % 1
    which = np.floor(u * 10).astype(int)
    gap = 1 - smooth(0.012, 0.035, np.minimum(f, 1 - f))
    grain = spectral(281, 3, 260, 0.75, (1.0, 14.0))
    c = 1 + 0.09 * per(282, which, -1, 1) + 0.075 * grain + 0.02 * spectral(283, 100, 400, 0.1)
    split = smooth(0.975, 0.992, level(grain + 0.2 * spectral(284, 4, 20, 1.0)))
    col = rgb(c, c * 0.99, c * 0.97) * (1 - 0.62 * gap - 0.35 * split)[..., None]
    h = 0.6 + 0.07 * per(285, which, -1, 1) + 0.07 * grain - 0.45 * gap - 0.25 * split
    return col, h, 0.82 + 0.05 * grain


def weather():
    """Not a surface: four kinds of noise the shader weathers everything with. Broad
    blotches, hand-sized patches, fine grain, and streaks that run down the picture."""
    broad = level(spectral(301, 1, 7, 1.3))
    patch = level(spectral(302, 7, 48, 0.9))
    fine = level(spectral(303, 48, 300, 0.4))
    runs = level(spectral(304, 2, 300, 0.8, (1.0, 9.0)))
    return broad, patch, fine, runs


# name, metres across, depth of the relief in metres, how it is made
SURFACES = [
    ("plaster", 5.0, 0.006, plaster),
    ("tile", 2.4, 0.004, tile),
    ("brick", 2.0, 0.010, brick),
    ("stone", 3.6, 0.018, stone),
    ("concrete", 4.0, 0.008, concrete),
    ("felt", 8.0, 0.022, felt),
    ("steel", 4.0, 0.045, steel),
    ("asphalt", 12.0, 0.018, asphalt),
    ("pavers", 2.4, 0.010, pavers),
    ("slabs", 4.8, 0.009, slabs),
    ("yard", 12.0, 0.022, yard),
    ("snow", 14.0, 0.130, snow),
    ("packed", 9.0, 0.035, packed),
    ("grass", 7.0, 0.060, grass),
    ("wood", 2.0, 0.008, wood),
]


def to_srgb(x):
    x = np.clip(x, 0, 1)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.power(x, 1 / 2.4) - 0.055)


def bytes_of(x):
    return (np.clip(x, 0, 1) * 255 + 0.5).astype(np.uint8)


def save(path, data, quality):
    Image.fromarray(data, "RGB").save(path, quality=quality, subsampling=0, optimize=True)


def make(name, build):
    colour, height, rough = build()
    # More than once, because cutting off what is over the top moves the mean a little.
    for _ in range(3):
        colour = np.clip(colour / colour.mean(axis=(0, 1), keepdims=True), 0, 2)
    save(OUT / f"{name}.jpg", bytes_of(to_srgb(colour / 2)), 90)
    rough = np.broadcast_to(rough, height.shape)
    save(OUT / f"{name}.relief.jpg", bytes_of(np.stack([rough, height, height], axis=-1)), 92)
    return f"{name:9} colour {colour.min():.2f}..{colour.max():.2f}  height {height.min():.2f}..{height.max():.2f}  rough {rough.min():.2f}..{rough.max():.2f}"


def one(name):
    """One of them, by name (each is made in a process of its own)."""
    if name == "weather":
        broad, patch, fine, runs = weather()
        save(OUT / "weather.jpg", bytes_of(np.stack([broad, patch, fine], -1)), 92)
        Image.fromarray(bytes_of(runs), "L").save(OUT / "runs.jpg", quality=92, optimize=True)
        return name
    return make(name, next(b for n, _, _, b in SURFACES if n == name))


def lit(colour, height, metres, depth, base=(0.42, 0.40, 0.38)):
    """A piece of it as the sun from the left would show it."""
    px = metres / N
    gx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * depth / (2 * px)
    gy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * depth / (2 * px)
    n = np.stack([-gx, -gy, np.ones_like(gx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    sun = np.array([-0.62, -0.42, 0.66])
    sun = sun / np.linalg.norm(sun)
    light = np.clip(n @ sun, 0, 1) * 1.25 + 0.30
    return to_srgb(colour * np.asarray(base) * light[..., None])


def sheet(path, names):
    tiles = []
    for name, metres, depth, build in SURFACES:
        if names and name not in names:
            continue
        c = (np.asarray(Image.open(OUT / f"{name}.jpg"), float) / 255)
        c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4) * 2
        h = np.asarray(Image.open(OUT / f"{name}.relief.jpg"), float)[..., 1] / 255
        base = {"brick": (0.36, 0.13, 0.09), "grass": (0.12, 0.17, 0.05), "asphalt": (0.12, 0.12, 0.125), "snow": (0.72, 0.76, 0.82),
                "packed": (0.50, 0.52, 0.55), "pavers": (0.30, 0.15, 0.12), "steel": (0.36, 0.08, 0.06), "plaster": (0.55, 0.40, 0.12),
                "felt": (0.22, 0.22, 0.22), "wood": (0.22, 0.12, 0.06)}.get(name, (0.42, 0.40, 0.37))
        img = Image.fromarray(bytes_of(lit(c, h, metres, depth, base)), "RGB")
        if len(names) != 1:
            img = img.resize((512, 512), Image.LANCZOS)
        ImageDraw.Draw(img).text((8, 6), f"{name}  {metres} m", fill=(255, 255, 255))
        tiles.append(img)
    w, h = tiles[0].size
    cols = min(4, len(tiles))
    rows = (len(tiles) + cols - 1) // cols
    out = Image.new("RGB", (cols * w, rows * h))
    for k, t in enumerate(tiles):
        out.paste(t, ((k % cols) * w, (k // cols) * h))
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    out.save(path, quality=90)


def main():
    args = sys.argv[1:]
    show = None
    if "--sheet" in args:
        k = args.index("--sheet")
        show = args[k + 1]
        del args[k:k + 2]
    only_show = "--show" in args
    args = [a for a in args if a != "--show"]
    OUT.mkdir(parents=True, exist_ok=True)
    if not only_show:
        wanted = [n for n, _, _, _ in SURFACES if not args or n in args]
        if not args or "weather" in args:
            wanted.append("weather")
        with Pool() as pool:
            for line in pool.imap(one, wanted):
                print(line, flush=True)
        table = {
            "_about": "Made by tools/surfaces/make.py, in the order of sim::surface::Surface. metres: how much of the world one picture covers. depth: how far its relief goes from its lowest to its highest, in metres.",
            "surfaces": [{"name": n, "metres": m, "depth": d} for n, m, d, _ in SURFACES],
        }
        (OUT / "surfaces.json").write_text(json.dumps(table, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    if show:
        sheet(show, args)


if __name__ == "__main__":
    main()
