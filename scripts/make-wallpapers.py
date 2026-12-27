"""Draws the built-in wallpapers as small SVG files: python scripts/make-wallpapers.py"""

import math
import random
from pathlib import Path

W, H = 2560, 1600
OUT = Path(__file__).parent.parent / "web/public/wallpapers"


def mix(a, b, t):
    pair = zip(bytes.fromhex(a[1:]), bytes.fromhex(b[1:]))
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in pair)


def ridge(rng, base, height, detail, step=40):
    """A closed hill shape: a few octaves of sine waves, smoothed with quadratic curves."""
    waves = [(rng.uniform(0.7, 1.3) * 2**o, rng.uniform(0, 7), 0.5**o) for o in range(detail)]
    xs = range(-step, W + 2 * step, step)
    points = [(x, base - height * sum(a * math.sin(f * x / W * 6 + p) for f, p, a in waves)) for x in xs]
    path = f"M{points[0][0]} {H}L{points[0][0]} {points[0][1]:.0f}"
    for (x1, y1), (x2, y2) in zip(points[1:], points[2:]):
        path += f"Q{x1} {y1:.0f} {(x1 + x2) / 2:.0f} {(y1 + y2) / 2:.0f}"
    return path + f"L{W + step} {H}Z"


def draw(name, seed, sky, far, near, layers, top, height, detail, extra=""):
    rng = random.Random(seed)
    stops = "".join(f'<stop offset="{i / (len(sky) - 1):.2f}" stop-color="{c}"/>' for i, c in enumerate(sky))
    hills = ""
    for i in range(layers):
        t = i / (layers - 1)
        base = top + (H * 0.97 - top) * t**1.15
        hills += f'<path fill="{mix(far, near, t)}" d="{ridge(rng, base, height * (0.6 + 0.6 * t), detail)}"/>'
    (OUT / f"{name}.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" '
        f'preserveAspectRatio="xMidYMid slice"><linearGradient id="s" x2="0" y2="1">{stops}</linearGradient>'
        f'<rect width="{W}" height="{H}" fill="url(#s)"/>{extra}{hills}</svg>',
        encoding="utf-8", newline="\n",
    )


stars = random.Random(5)
night_sky = '<circle cx="1930" cy="330" r="74" fill="#e9e6da"/><circle cx="1962" cy="312" r="70" fill="#1d2b44"/>'
night_sky += '<g fill="#dfe6f2">' + "".join(
    f'<circle cx="{stars.randrange(W)}" cy="{stars.randrange(850)}" r="{stars.choice([1.4, 1.8, 2.6])}" '
    f'opacity="{stars.uniform(0.25, 0.9):.2f}"/>' for _ in range(110)
) + "</g>"

OUT.mkdir(parents=True, exist_ok=True)
draw("ridge", 11, ["#8fb3c4", "#c9d8d6", "#f3dfc8"], "#b3c8cb", "#17383c", 6, 760, 90, 4,
     '<circle cx="1720" cy="620" r="92" fill="#fbf1df"/>')
draw("dunes", 23, ["#e9c9a4", "#f3dcc0", "#f8e8d3"], "#e8bd90", "#8a4a35", 5, 800, 120, 2,
     '<circle cx="760" cy="520" r="120" fill="#fdf3e2"/>')
draw("tide", 7, ["#0f4a55", "#1a6670", "#3f8f90"], "#3c8b8d", "#062a33", 8, 420, 60, 2)
draw("night", 31, ["#0d1626", "#1d2b44", "#3c4a66"], "#34425c", "#070c15", 6, 860, 95, 4, night_sky)
