"""Generate the umbel brand assets and the preview page.

Run from the repository root (see brand/brand-guidelines.md, "Regenerating"):

    python3 -m venv /tmp/umbel-brand
    /tmp/umbel-brand/bin/pip install -r brand/requirements.txt
    /tmp/umbel-brand/bin/python brand/build.py

The shared tile, wordmark, lockups, app icons, banner, and preview come from the
kafkade_brand package (kafkade/brand); this file holds only umbel's mark, colours, and copy.
"""
import math
import pathlib

from kafkade_brand import App, C, TILE, build, circle_path

C = {**C, "leaf": "#8FB573"}

# The uneven umbel on the 1024 grid: three stalks from one point, the newest is the dot.
SW = 96                      # the family stroke, round caps
H = SW / 2
DOT, CLEAR = 100, 156        # dot radius; clearing round it (the family's 56-unit gap)
DX, DY = 550, 310
LEFT = "M500 796C500 640 320 630 275 500"
RIGHT = "M500 796C510 670 710 690 760 560"
HEADS = [(275, 500, 86), (760, 560, 68)]
MID = ((500, 796), (500, 590), (510, 490), (550, 310))


def _point(t):
    u = 1 - t
    w = (u ** 3, 3 * u * u * t, 3 * u * t * t, t ** 3)
    return tuple(sum(k * p[i] for k, p in zip(w, MID)) for i in (0, 1))


def _offset(t, side):
    """A point half a stroke to one side of the middle stalk."""
    u = 1 - t
    d = [sum(k * (MID[j + 1][i] - MID[j][i]) for j, k in enumerate((u * u, 2 * u * t, t * t)))
         for i in (0, 1)]
    n = math.hypot(*d)
    x, y = _point(t)
    return x - side * H * d[1] / n, y + side * H * d[0] / n


def _edge(side, steps=60):
    """One edge of the middle stalk, from the base to where it meets the clearing."""
    lo, hi = 0.0, 1.0
    for _ in range(40):
        t = (lo + hi) / 2
        x, y = _offset(t, side)
        lo, hi = (t, hi) if math.hypot(x - DX, y - DY) > CLEAR else (lo, t)
    return [_offset(lo * i / steps, side) for i in range(steps + 1)]


def _middle():
    left, right = _edge(-1), _edge(1)
    path = "M" + " L".join(f"{x:.1f} {y:.1f}" for x, y in left)
    path += f" A{CLEAR} {CLEAR} 0 0 0 {right[-1][0]:.1f} {right[-1][1]:.1f}"
    path += " L" + " L".join(f"{x:.1f} {y:.1f}" for x, y in reversed(right[:-1]))
    return path + f" A{H} {H} 0 0 1 {left[0][0]:.1f} {left[0][1]:.1f} Z"


# The stalk ends in a concave arc: the gap is real geometry, not a painted disc.
MIDDLE = _middle()
DOT_PATH = circle_path(DX, DY, DOT)


def stalks(ink, opacity=1.0, style=False):
    paint = (lambda k: f'style="{k}:{ink}"') if style else (lambda k: f'{k}="{ink}"')
    heads = "".join(f'<circle cx="{x}" cy="{y}" r="{r}" {paint("fill")}/>' for x, y, r in HEADS)
    return (f'<g opacity="{opacity}"><path d="{LEFT} {RIGHT}" fill="none" {paint("stroke")} '
            f'stroke-width="{SW}" stroke-linecap="round"/><path d="{MIDDLE}" {paint("fill")}/>{heads}</g>')


def glyph(ink, dot, ink_opacity=1.0, shadow=False):
    """One geometry for every appearance."""
    f = ' filter="url(#lift)"' if shadow else ""
    return f'<g{f}>{stalks(ink, ink_opacity)}<path d="{DOT_PATH}" fill="{dot}"/></g>'


CONSTRUCTION = f'''<svg viewBox="0 0 1024 1024" role="img" aria-label="Construction of the umbel glyph">
        <path d="{TILE}" fill="{C["paper2"]}" stroke="{C["hair"]}" stroke-width="3"/>
        {glyph(C["ink2"], C["ember"])}
        <g stroke="{C["ember"]}" stroke-width="2" stroke-dasharray="8 8" fill="none">
          <circle cx="{DX}" cy="{DY}" r="{CLEAR}"/>
          <path d="M180 180H844V844H180Z"/>
        </g>
      </svg>'''

RULES = "\n        ".join([
    "<li><b>The stalks</b><span>Three stalks of the family's 96-unit stroke rise from one point, like an uneven umbel: a living plant, not a diagram.</span></li>",
    "<li><b>The heads</b><span>Two heads of different sizes, radius 86 and 68. The third and newest is the dot.</span></li>",
    "<li><b>The dot</b><span>The kafkade signature: the newest bud. A clearing of radius 156 stops the middle stalk short of it. Ember is over 2.5 : 1 on leaf, so it sits bare.</span></li>",
])

build(App(
    name="umbel",
    root=pathlib.Path(__file__).parent,
    glyph=glyph,
    tile=C["leaf"],
    tile_light=C["leaf"],
    tile_name="leaf",
    light=(C["ink2"], C["ember"]),
    dimensional=("#A3C489", "#7A9F5F", "#2E3A24"),
    lockups=[
        ("horizontal-paper", "light", C["ink"], C["muted"], False),
        ("horizontal-night", "dark", C["paper"], "#878580", False),
        ("stacked-paper", "light", C["ink"], C["muted"], True),
        ("stacked-night", "dark", C["paper"], "#878580", True),
        ("horizontal-leaf", "dark", C["ink"], C["ink2"], False),
    ],
    layers={
        "stalks.svg": stalks(C["ink2"]),
        "dot.svg": f'<path d="{DOT_PATH}" fill="{C["ember"]}"/>',
    },
    tinted_body=(
        stalks("var(--tfg,#D6D4CC)", 0.82, style=True)
        + f'<path d="{DOT_PATH}" style="fill:var(--tfg,#D6D4CC);filter:brightness(1.12)"/>'),
    swatches=[
        ("Leaf", C["leaf"], "Light tile. Glyph on dark", "ink"),
        ("Ink", C["ink2"], "Glyph on leaf", "paper"),
        ("Ember", C["ember"], "The kafkade dot · light", "paper"),
        ("Ember, dark", C["emberDark"], "The kafkade dot · dark", "paper"),
        ("Night", C["night2"], "Dark tile", "paper"),
        ("Paper", C["paper"], "Ground · wordmark on dark", "ink"),
    ],
    tints=[("Graphite", "#D6D4CC", "#2B2A29"), ("Ember", "#E8857B", "#2E1513"),
           ("Blue", "#9BC1E8", "#111C2C"), ("Ochre", "#E8C25A", "#2A2108"), ("Olive", "#B5C46E", "#1E2602")],
    tagline="Care for your house plants and garden. Free and open source.",
    ascender="b",
    descender="umbel",
    hero="An umbel is a flower head whose stalks fan out from one point. Here each stalk is something you tend, and the ember dot is the newest bud.",
    hero_alt="umbel app icon: three ink stalks ending in two heads and an ember dot, on a leaf-green tile",
    hero_shadow="rgba(46,58,36,.28)",
    clear_gradient=("#8FB573", "#AF3029", "#4F6B3B"),
    appear_lead="One mark, four renderings. Light is an ink plant on leaf. Dark turns the tile to night and the stalks to leaf, with the bright ember dot. Tinted is drawn by the system from luminance, so the dot stays the brightest element. Clear sits on the wallpaper as glass.",
    light_caption="leaf tile · ink glyph",
    dark_caption="night tile · leaf glyph",
    sizes_lead="Three stalks and a bud. Sizes in points, from App Store down to the menu bar.",
    construction=CONSTRUCTION,
    rules=RULES,
    palette_lead="Leaf is umbel's own green, lighter than fond's olive and kora's teal. Ink on leaf reads at 6.4 : 1 and ember at 2.75 : 1.",
))
