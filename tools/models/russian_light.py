"""BMP-3 and BMD-4M: light hulls with the same turret (a 100 mm gun and a
30 mm beside it)."""

from tracked import *  # noqa: F401,F403


def bakhcha():
    """The two-man turret of both."""
    half = [(0.0, 1.02), (0.36, 1.00), (0.80, 0.62), (0.98, 0.0), (0.84, -0.62), (0.44, -0.98), (0.0, -1.02)]
    slab_turret(half, [(0.0, 0.98, 0.98, 0), (0.12, 1.0, 1.0, 0), (0.30, 0.95, 0.95, 0), (0.46, 0.72, 0.74, -0.02)])
    with at(0, 0, 0.28):
        box((0.62, 0.46, 0.30), (0.06, 0.98, 0.0), bevel=0.05)
        with surf('paint2'):
            lathe([(1.05, 0.10), (1.35, 0.10), (1.38, 0.072), (3.55, 0.066), (3.58, 0.075), (3.66, 0.075)], 'Y', c=(0, 0, 0), sides=11)
        with surf('gunmetal'):
            lathe([(1.05, 0.052), (1.45, 0.052), (1.48, 0.032), (3.10, 0.028), (3.12, 0.044), (3.26, 0.044)], 'Y', c=(0.21, 0, 0.02), sides=8)
        with surf('steel'):
            box((0.34, 0.05, 0.16), (0.10, 2.30, 0.0))
            box((0.34, 0.05, 0.16), (0.10, 3.00, 0.0))
        with detail(), surf('soot'):
            cyl(0.05, 0.02, (0, 3.665, 0), 'Y', sides=12)
        point('muzzle', 0, 3.66, 0)
    hatch(0.26, (0.40, -0.30, 0.44), h=0.06)
    hatch(0.26, (-0.40, -0.30, 0.44), h=0.06)
    for s in (-1, 1):
        for i in range(3):
            with at(s * 0.40, -0.30, 0.45, 0, 0, (i - 1) * 45):
                periscope((0, 0.34, 0), w=0.13, h=0.07, d=0.08)
    sosna((-0.46, 0.40, 0.38))
    panoramic((0.46, 0.22, 0.40), r=0.12, h=0.36)
    smoke_tubes(3, (-0.92, 0.36, 0.30), 66, spread=6)
    smoke_tubes(3, (0.92, 0.36, 0.30), -66, spread=6)
    with surf('canvas'):
        pillow((0.90, 0.34, 0.30), (0, -1.12, 0.22), puff=0.4)
    whip((-0.62, -0.70, 0.40), h=1.7)
    whip((0.62, -0.70, 0.40), h=1.7, lean=(-0.06, -0.12))


def light_hull(L, half_w, roof, wheels, r, track_x, tw, nose, letter, skirt=True):
    """A boat-fronted hull. L: half its length; nose: how far back the glacis runs."""
    in_x = track_x - tw / 2 - 0.02
    prism([(L - 0.30, 0.95), (L - 0.95, 0.42), (-L + 0.40, 0.42), (-L + 0.10, 0.62), (-L + 0.04, roof - 0.10), (-L + 0.12, roof), (L - nose, roof), (L - 0.22, 1.06)], -in_x, in_x)

    def side(s):
        # The sponson over the track, its outer plate leaning in.
        loft([[(in_x - 0.02, L - 0.34, 0.92), (half_w - 0.05, L - 0.42, 0.92), (half_w - 0.20, L - nose + 0.10, roof - 0.04), (in_x - 0.02, L - nose + 0.06, roof)],
              [(in_x - 0.02, -L + 0.10, 0.92), (half_w - 0.05, -L + 0.14, 0.92), (half_w - 0.20, -L + 0.18, roof - 0.04), (in_x - 0.02, -L + 0.14, roof)]], smooth=False)
        path = belt([(y, r) for y in wheels], (L - 0.55, 0.72, 0.25), (-L + 0.50, 0.72, 0.27), ground=0.03, top=0.96)
        track(track_x, tw, path, pitch=0.12)
        for y in wheels:
            road_wheel(track_x, y, r, w=tw * 0.72, z=r + 0.06, holes=6)
        idler(track_x, L - 0.55, 0.72, 0.25, w=tw * 0.7)
        sprocket(track_x, -L + 0.50, 0.72, 0.27, w=tw * 0.8, teeth=12)
        if skirt:
            with surf('paint2'):
                n = 6
                w = (2 * L - 0.9) / n
                for i in range(n):
                    box((0.016, w - 0.02, 0.30), (half_w - 0.02, L - 0.45 - w * (i + 0.5), 0.80))
            with detail():
                bolts((half_w, L - 0.6, 0.90), (half_w, -L + 0.6, 0.90), 22, normal=(1, 0, 0))
        # Side vision blocks and firing ports.
        for y in (0.9, 0.1, -0.7):
            with detail():
                cyl(0.07, 0.03, (half_w - 0.10, y, roof - 0.18), 'X', sides=10, surf_name='steel')
                box((0.03, 0.16, 0.07), (half_w - 0.14, y - 0.3, roof - 0.10), surf_name='glass')
        with surf('rubber'):
            box((tw, 0.03, 0.24), (track_x, L - 0.36, 0.84), rot=(-20, 0, 0))
    both(side)
    # Trim vane folded on the nose.
    with surf('paint2'):
        with at(0, L - nose * 0.50, (roof + 1.06) / 2 + 0.035, -math.degrees(math.atan2(roof - 1.06, nose - 0.22)), 0, 0):
            box((in_x * 1.9, (nose - 0.22) * 0.72, 0.04), (0, 0.06, 0), bevel=0.0)
            with detail():
                for x in (-0.6, 0.0, 0.6):
                    box((0.04, (nose - 0.22) * 0.7, 0.03), (x, 0.06, 0.03))
    for s in (-1, 1):
        lamp((s * (in_x - 0.10), L - 0.46, 1.06 + (roof - 1.06) * 0.24 / (nose - 0.22) + 0.07), r=0.08)
        with surf('steel'):
            box((0.09, 0.18, 0.12), (s * 0.60, L - 0.28, 0.86), bevel=0.02)
            box((0.09, 0.14, 0.12), (s * 0.75, -L + 0.02, 0.72), bevel=0.02)
    # Driver and the two beside him.
    hatch(0.25, (0, L - nose - 0.34, roof), h=0.05)
    for s in (-1, 1):
        hatch(0.22, (s * 0.74, L - nose - 0.42, roof), h=0.05)
        periscope((s * 0.74, L - nose - 0.12, roof - 0.01), w=0.14)
    periscope((0, L - nose - 0.04, roof - 0.01), w=0.22)
    with detail(), surf('white'):
        if letter:
            flanks(letter, 0.36, -L * 0.42, (0.92 + roof - 0.04) / 2 + 0.02, bold=0.16)


def make_bmp3():
    L, roof = 3.40, 1.50
    with group('hull'):
        light_hull(L, 1.62, roof, [2.05 - 0.80 * i for i in range(6)], 0.31, 1.38, 0.38, 1.75, 'Z')
        # The engine lies flat in the stern, under grilles; the troops climb out over it.
        grille(1.05, 0.95, (0.62, -2.30, roof + 0.005), n=10)
        box((0.62, 1.50, 0.05), (-0.42, -2.35, roof + 0.01))
        box((0.62, 1.50, 0.05), (-1.00, -2.35, roof - 0.005), rot=(0, 5, 0))
        with surf('rust'):
            box((0.10, 0.62, 0.12), (1.50, -2.05, roof - 0.10))
        for s in (-1, 1):
            box((0.42, 0.10, 0.56), (s * 0.62, -L - 0.01, 1.08), bevel=0.02)
            with detail():
                box((0.02, 0.06, 0.20), (s * 0.45, -L - 0.07, 1.10), surf_name='steel')
            with surf('paint2'):
                cyl(0.20, 0.10, (s * 1.15, -L - 0.02, 0.86), 'Y', sides=12)
        bustle_stow([('box', (0.70, 0.36, 0.26), (-0.75, -2.85, roof + 0.16), (0, 0, 3)), ('roll', (1.0, 0.11), (0.45, -2.98, roof + 0.13), (0, 0, 0))], (0, 0, 0))
        cable([(-1.22, L - 1.9, roof + 0.0), (-1.26, 0.6, roof + 0.01), (-1.24, -1.2, roof + 0.01), (-1.20, -2.9, roof)])
        slat(2.6, 0.42, (0, -L - 0.30, 1.14), n=6, posts=4)
    with group('turret'):
        bakhcha()


def make_bmd4m():
    L, roof = 3.05, 1.42
    with group('hull'):
        light_hull(L, 1.56, roof, [1.78 - 0.89 * i for i in range(5)], 0.30, 1.34, 0.36, 1.50, 'V', skirt=False)
        box((1.60, 0.95, 0.05), (0, -1.72, roof + 0.01))
        grille(1.55, 0.50, (0, -2.45, roof - 0.005), n=7)
        for s in (-1, 1):
            hatch(0.24, (s * 0.45, -1.62, roof + 0.03), h=0.05)
            with surf('paint2'):
                cyl(0.18, 0.10, (s * 0.95, -L - 0.02, 0.82), 'Y', sides=12)
                box((0.30, 0.90, 0.22), (s * 1.20, -1.45, roof + 0.05), bevel=0.03)
        bustle_stow([('roll', (1.3, 0.12), (0, -2.82, roof + 0.12), (0, 0, 0))], (0, 0, 0))
        log((0, -L - 0.12, 1.10), l=2.2, r=0.09)
    with group('turret'):
        bakhcha()


MODELS = {
    'bmp3': dict(make=make_bmp3, camo='wash', mount=1.50, seed=21),
    'bmd4m': dict(make=make_bmd4m, camo='green', mount=1.42, seed=23, surfaces={'paint': {'col': '#535c3c'}}),
}
