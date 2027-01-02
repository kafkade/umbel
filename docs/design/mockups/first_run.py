#!/usr/bin/env python3
"""Mockups of spec 002's first run (task T001): the welcome (options A and B), the
hemisphere question (Southern suggested, Northern suggested, nothing suggested), the
add-plant step with "Not now", and Today after the first plant. Each in light, dark and
the largest accessibility text size (AX5), in the chosen world, The Garden Catalogue,
reusing build.py and batch.py. Then two contact sheets to choose from at a glance.

    python3 docs/design/mockups/first_run.py            # HTML, WebP images and sheets
    python3 docs/design/mockups/first_run.py --no-png   # HTML only

Output: docs/design/mockups/html/first-run-<screen>-<variant>.html, img/<same>.webp,
img/first-run-sheet.webp (light and dark) and img/first-run-sheet-ax5.webp (AX5, full
scroll). Needs Google Chrome and cwebp, like build.py. Plants and dates are illustrative.
"""
import argparse
import re
import subprocess
import sys

import batch as bt
import build as b

D = "garden-catalogue"
TODAY = "Friday 1 January"
RECOMMENDED = "welcome-a"
BRAND = "../../../../brand/assets"  # from html/; the lockups are used as they are (brand guidelines)

# Copy drafted for the maintainer's choice (T002 records the final wording).
WELCOME_A = "umbel helps you look after your house plants. It learns each one's rhythm from what you notice."
WELCOME_B_HEAD = "Care that listens."
WELCOME_B = "umbel learns how fast each plant dries from what you notice, and asks only when it's time to check."
PRIVACY = "No account needed: your plants are encrypted on your device and never sold or shared."

CSS = """
/* first run: one column of calm content, the action at the foot */
.wrap{display:flex;flex-direction:column;min-height:844px}
.screen{flex:1;display:flex;flex-direction:column;padding:0 24px 44px;position:relative;z-index:1}
.grow{flex:1;min-height:32px}
.lockup{display:block;width:170px;margin:64px auto 0}
.lede{font-size:calc(21px*var(--hs));line-height:1.35;margin-top:34px;text-align:center;color:var(--ink)}
.promise{display:flex;gap:12px;align-items:flex-start;border-top:2px solid var(--ink);padding-top:14px;margin-top:36px;font-size:calc(15px*var(--s));line-height:1.4;color:var(--ink)}
.promise svg{flex:none;margin-top:2px}
.wide{font-size:calc(17px*var(--s));min-height:calc(50px*var(--hs));padding:8px 16px;text-align:center}
.wide.off{background:var(--chip);color:var(--ink2)}
.hero-b{width:100%;height:330px;object-fit:cover;display:block}
.lockup-h{display:block;height:34px;margin-top:22px}
.display{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:calc(34px*var(--hs));letter-spacing:-.035em;line-height:1.05;margin-top:16px}
.lede-b{font-size:calc(17px*var(--s));line-height:1.4;color:var(--ink2);margin-top:10px}
.back-only{padding:6px 12px 0;color:var(--accent);display:flex;align-items:center;gap:2px;font-size:17px}
.hero-msg{padding:0}
.hero-msg h2{font-size:calc(30px*var(--hs))}
.hero-msg p,.fine{font-size:calc(15px*var(--s))}
.hemi .h{position:relative}
.hemi .h b{font-size:calc(17px*var(--s))}
.hemi .h span{font-size:calc(13px*var(--s))}
.hemi .tick{position:absolute;top:10px;right:10px}
.ax .hemi{flex-direction:column}
.ax .hemi svg{width:64px;height:64px}
.suggest{display:flex;align-items:center;gap:8px;margin-top:12px;font-size:calc(15px*var(--s));color:var(--ink)}
.suggest svg{flex:none}
.fr-bar{display:flex;justify-content:space-between;align-items:center;padding:8px 16px 4px;font-size:calc(17px*var(--s));color:var(--accent)}
.fr-bar b{font-weight:600}
.search{margin:16px 0 4px;height:auto;min-height:38px;padding:6px 10px;font-size:calc(17px*var(--s))}
.optlabel{font-size:calc(13px*var(--s))}
.match .an{font-size:calc(17px*var(--s))}
.match .mn{font-size:calc(15px*var(--s))}
.match .tox{font-size:calc(13px*var(--s))}
.plainbtn{font-size:calc(17px*var(--s))}
.blk .foot,.foot{font-size:calc(13px*var(--s))}
.ax .title{font-size:58px}
.ax .sub{font-size:calc(15px*var(--s))}
.ax .sec h2{font-size:calc(15px*var(--hs))}
.ax .nav .lobe{top:-10px}
.wrap-tabs{padding-bottom:96px}
/* symbols grow with the text, as SF Symbols do; bar buttons keep their size */
.fr-bar{font-size:17px}
.ax .lede{font-size:50px}
.ax .promise svg,.ax .suggest svg{width:44px;height:44px}
.ax .search svg{width:40px;height:40px}
.ax .match .tox svg{width:36px;height:36px;flex:none}
.ax .reason .state{width:34px;height:34px}
.ax .hemi .tick{width:44px;height:44px}
/* annotations for the maintainer, not part of the design */
.note-tag{position:absolute;z-index:30;top:10px;right:10px;font:700 12px/1 ui-monospace,Menlo,monospace;letter-spacing:.02em;padding:7px 9px;border-radius:3px;transform:rotate(2deg);box-shadow:0 2px 6px rgba(0,0,0,.25)}
.note-tag.rec{background:#FFD84D;color:#1C1B1A}
.note-tag.alt{background:#D9D6CC;color:#1C1B1A}
"""

LOCK = '<svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true"><rect x="5" y="10.5" width="14" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5" fill="none" stroke="currentColor" stroke-width="1.8"/></svg>'
TICK = ('<svg class="tick" width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="11" fill="var(--ink)"/>'
        '<path d="M7 12.3l3.2 3L17 8.8" fill="none" stroke="var(--bg)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>')
HINT = ('<svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.8"/>'
        '<path d="M12 11v6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="7.6" r="1.2" fill="currentColor"/></svg>')


def tag(name):
    if name == RECOMMENDED:
        return '<span class="note-tag rec">A · RECOMMENDED</span>'
    if name.startswith("welcome-"):
        return f'<span class="note-tag alt">OPTION {name[-1].upper()}</span>'
    return ""


def lockup(t, shape):
    tone = "night" if t["bg"] == b.NIGHT else "paper"
    cls = "lockup" if shape == "stacked" else "lockup-h"
    return f'<img class="{cls}" src="{BRAND}/umbel-lockup-{shape}-{tone}.svg" alt="umbel">'


def promise():
    return f'<div class="promise">{LOCK}<span>{PRIVACY}</span></div>'


# ---------------------------------------------------------------------------- 1. welcome
def welcome_a(t, e, ax):
    """Text-led: the stacked lockup, two sentences, the promise in a ruled block."""
    return (f'{b.STATUS}<div class="nav" style="height:0">{bt.lobe(t)}</div>'
            f'<div class="screen">{lockup(t, "stacked")}<p class="lede">{WELCOME_A}</p>{promise()}'
            f'<div class="grow"></div><div class="wide primary">Get started</div></div>')


def welcome_b(t, e, ax):
    """Photo-led: a plant photograph, the horizontal lockup, a display line and one sentence."""
    return (f'{b.STATUS}<img class="hero-b" src="{b.photo("monstera", e)}" alt="">'
            f'<div class="screen">{lockup(t, "horizontal")}'
            f'<h1 class="display">{WELCOME_B_HEAD}</h1><p class="lede-b">{WELCOME_B}</p>'
            f'{promise().replace("margin-top:36px", "")}<div class="grow"></div><div class="wide primary">Get started</div></div>')


# ---------------------------------------------------------------------------- 2. hemisphere
GLOBE_N = '<svg width="44" height="44" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" fill="none" stroke="var(--ink)" stroke-width="1.4"/><path d="M3 12h18" stroke="var(--ink2)" stroke-width="1"/><path d="M5 7.5h14A9 9 0 0 0 12 3a9 9 0 0 0-7 4.5Z" fill="var(--band)"/></svg>'
GLOBE_S = '<svg width="44" height="44" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" fill="none" stroke="var(--ink)" stroke-width="1.4"/><path d="M3 12h18" stroke="var(--ink2)" stroke-width="1"/><path d="M5 16.5h14A9 9 0 0 1 12 21a9 9 0 0 1-7-4.5Z" fill="var(--band)"/></svg>'


def hemisphere(pick):
    def body(t, e, ax):
        def card(key, globe, name, winter):
            on = pick == key
            return f'<div class="h{" on" if on else ""}">{TICK if on else ""}{globe}<b>{name}</b><span>{winter}</span></div>'
        note = f'<p class="suggest">{HINT}Suggested from your region setting</p>' if pick else ""
        return (f'{b.STATUS}<div class="back-only">{b.icon("chev", t["accent"], 22)}</div>'
                f'<div class="nav" style="height:0">{bt.lobe(t)}</div>'
                f'<div class="screen"><div class="hero-msg" style="padding-top:18px"><h2>Where are your plants?</h2>'
                f'<p>umbel shifts its checks a little with the seasons. Choose your half of the world so it knows when winter is.</p>'
                f'<div class="hemi">{card("north", GLOBE_N, "Northern", "Winter in December")}{card("south", GLOBE_S, "Southern", "Winter in June")}</div>'
                f'{note}<p class="fine">umbel never asks for your location, and nothing leaves this iPhone. You can change this in Settings.</p></div>'
                f'<div class="grow"></div><div class="wide {"primary" if pick else "off"}" aria-disabled="{str(not pick).lower()}">Continue</div></div>')
    return body


# ---------------------------------------------------------------------------- 3. add a plant
def add_plant(t, e, ax):
    """Spec 001's library search first, "Add without a kind" always there; "Not now" in
    place of Cancel leads to Today without a plant."""
    matches = [
        ("Epipremnum aureum", "Devil's ivy · golden pothos", "Toxic to cats and dogs", True),
        ("Hedera helix", "English ivy", "Toxic to cats and dogs", False),
        ("Senecio macroglossus", "Natal ivy, wax vine", "Not known", False),
    ]
    rows = "".join(
        f'<div class="match{" sel" if sel else ""}" style="margin-left:-24px;margin-right:-24px;padding-left:24px;padding-right:24px">'
        f'<div class="an">{a}</div><div class="mn">{m}</div><div class="tox">{b.icon("paw", t["ink2"], 13)}{x}</div></div>'
        for a, m, x, sel in matches)
    return (f'{b.STATUS}<div class="fr-bar"><span>Not now</span><b>Next</b></div>'
            f'<div class="screen"><div class="hero-msg" style="padding-top:8px"><h2>Your first plant</h2>'
            f'<p>Search for its kind to start from its care, or add it with just a name.</p></div>'
            f'<div class="search">{bt.SEARCH}<b>ivy</b></div>'
            f'<p class="optlabel">3 kinds match "ivy". Choose one, or add without a kind.</p>{rows}'
            f'<div class="plainbtn">Add without a kind</div>'
            f'<p class="foot" style="color:var(--ink2)">Names from World Flora Online. Care values written by umbel from the sources shown on each plant.</p></div>')


# ---------------------------------------------------------------------------- 4. Today
def today_first(t, e, ax):
    """Today after the first plant: one row, a first look with no watering yet."""
    row = dict(id="pothos", kind="guess", since=0, window=(3, 6), checks=[],
               reason="Check soil: a first look at a new plant", spec="–")
    return (bt.large(t, "Today", f"{TODAY} · 1 to check") +
            f'<main><section class="sec"><h2>Due</h2>{b.row_html(D, row, t, e, ax)}</section></main>{b.tabbar()}')


SCREENS = {
    "welcome-a": ("Welcome, option A", "text-led", welcome_a),
    "welcome-b": ("Welcome, option B", "photo-led", welcome_b),
    "hemisphere-south": ("Hemisphere", "Southern suggested", hemisphere("south")),
    "hemisphere-north": ("Hemisphere", "Northern suggested", hemisphere("north")),
    "hemisphere-none": ("Hemisphere", "nothing suggested", hemisphere(None)),
    "add-plant": ("Add a plant", "search first, Not now", add_plant),
    "today": ("Today", "after the first plant", today_first),
}
VARIANTS = ("light", "dark", "ax")


def page(screen, variant, h=844):
    body = SCREENS[screen][2]
    spec = b.DIRECTIONS[D]
    t = spec["dark" if variant == "dark" else "light"]
    ax = variant == "ax"
    fonts = f'<link href="https://fonts.googleapis.com/css2?{spec["fonts"]}&display=block" rel="stylesheet">'
    measure = ("<script>addEventListener('load',()=>document.fonts.ready.then(()=>document.documentElement"
               ".setAttribute('data-h',Math.ceil(document.querySelector('.wrap').getBoundingClientRect().bottom))))</script>")
    wrap = "wrap wrap-tabs" if screen == "today" else "wrap"
    return (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>umbel · first run · {screen} · {variant}</title>{fonts}'
            f'<style>:root{{{b.var_css(t)};--s:{3.12 if ax else 1};--hs:{2.07 if ax else 1}}}'
            f'{b.BASE_CSS.replace("__H__", str(h))}{spec["css"]}{bt.CSS}{CSS}</style>{measure}</head>'
            f'<body class="{D} {"ax" if ax else ""}"><div class="{wrap}">{body(t, False, ax)}</div>{tag(screen)}</body></html>\n')


def measure(html_path):
    """The content's height, so the accessibility sizes render their whole scroll."""
    out = subprocess.run([b.CHROME, "--headless=new", "--disable-gpu", "--window-size=390,844",
                          "--virtual-time-budget=4000", "--dump-dom", html_path.as_uri()],
                         capture_output=True, text=True).stdout
    m = re.search(r'data-h="(\d+)"', out)
    return int(m.group(1)) if m else 844


# ---------------------------------------------------------------------------- contact sheets
SHEET_CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{background:#F2EEE0;color:#282726;font-family:-apple-system,BlinkMacSystemFont,sans-serif;padding:36px 40px;width:__W__px}
h1{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:34px;letter-spacing:-.03em}
.lead{color:#5C5A54;font-size:16px;margin-top:6px;max-width:1400px;line-height:1.4}
.groups{display:flex;gap:28px;margin-top:28px;align-items:flex-start}
.group{border-top:3px solid #282726;padding-top:10px}
.group h2{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:20px;margin-bottom:10px}
.cols{display:flex;gap:16px;align-items:flex-start}
.col{width:__C__px;position:relative}
.col h3{font-size:14px;font-weight:600;min-height:68px;line-height:1.25}
.col h3 span{display:block;font-weight:400;color:#5C5A54}
.col img{width:100%;display:block;border-radius:22px;border:1px solid #D8D2BE;margin-bottom:14px}
.col.rec img{outline:4px solid #FFD84D;outline-offset:3px}
.badge{display:inline-block;background:#FFD84D;font:700 12px/1 ui-monospace,Menlo,monospace;padding:5px 7px;border-radius:3px;margin:2px 0}
.row-label{font:600 12px/1 ui-monospace,Menlo,monospace;color:#5C5A54;letter-spacing:.06em;margin:2px 0 6px}
"""
GROUPS = [("1 · Welcome: choose A or B", ["welcome-a", "welcome-b"]),
          ("2 · Hemisphere question", ["hemisphere-south", "hemisphere-north", "hemisphere-none"]),
          ("3 · Add a plant", ["add-plant"]),
          ("4 · Today", ["today"])]


def sheet(variants, title, lead, col_w):
    n = sum(len(s) for _, s in GROUPS)
    width = 80 + n * col_w + (n - len(GROUPS)) * 16 + (len(GROUPS) - 1) * 28
    groups = []
    for label, screens in GROUPS:
        cols = []
        for s in screens:
            name, state, _ = SCREENS[s]
            badge = '<br><span class="badge">RECOMMENDED</span>' if s == RECOMMENDED else ""
            imgs = "".join(f'<div class="row-label">{"AX5" if v == "ax" else v.upper()}</div>'
                           f'<img src="../img/first-run-{s}-{v}.webp" alt="{name}, {state}, {v}">' for v in variants)
            cols.append(f'<div class="col{" rec" if s == RECOMMENDED else ""}"><h3>{name}{badge}<span>{state}</span></h3>{imgs}</div>')
        groups.append(f'<div class="group"><h2>{label}</h2><div class="cols">{"".join(cols)}</div></div>')
    css = SHEET_CSS.replace("__W__", str(width)).replace("__C__", str(col_w))
    html = (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{title}</title>'
            f'<link href="https://fonts.googleapis.com/css2?{b.DIRECTIONS[D]["fonts"]}&display=block" rel="stylesheet">'
            f'<style>{css}</style><script>addEventListener("load",()=>document.documentElement.setAttribute("data-h",'
            f'Math.ceil(document.body.getBoundingClientRect().bottom)))</script></head>'
            f'<body><div class="wrap"><h1>{title}</h1><p class="lead">{lead}</p><div class="groups">{"".join(groups)}</div></div></body></html>\n')
    return width, html


def render_sheet(html_path, out_path, w):
    h = measure(html_path) + 36
    png = out_path.with_suffix(".png")
    cmd = [b.CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1.5",
           f"--window-size={w},{h}", "--virtual-time-budget=6000", f"--screenshot={png}", html_path.as_uri()]
    for _ in range(3):
        if subprocess.run(cmd, capture_output=True).returncode == 0 and png.exists():
            break
    else:
        raise SystemExit(f"Chrome couldn't render {html_path.name}")
    subprocess.run(["cwebp", "-quiet", "-q", "85", str(png), "-o", str(out_path)], check=True)
    png.unlink()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-png", action="store_true")
    ap.add_argument("--only", nargs="*")
    args = ap.parse_args()
    html_dir, img_dir = b.HERE / "html", b.HERE / "img"
    for screen in SCREENS:
        if args.only and screen not in args.only:
            continue
        for v in VARIANTS:
            name = f"first-run-{screen}-{v}"
            hp = html_dir / f"{name}.html"
            hp.write_text(page(screen, v))
            if not args.no_png:
                h = max(844, measure(hp))
                hp.write_text(page(screen, v, h))
                b.render(hp, img_dir / f"{name}.webp", h)
                print(name, h, file=sys.stderr)
    lead = ("Spec 002's first run in the Garden Catalogue. Welcome: option A is recommended (yellow). "
            "No reminder step, progress dots or timers; plants and dates are illustrative.")
    for name, variants, title, col_w in (
            ("first-run-sheet", ("light", "dark"), "umbel · first run (spec 002, T001)", 230),
            ("first-run-sheet-ax5", ("ax",), "umbel · first run at AX5, whole scroll", 230)):
        w, html = sheet(variants, title, lead, col_w)
        hp = html_dir / f"{name}.html"
        hp.write_text(html)
        if not args.no_png:
            render_sheet(hp, img_dir / f"{name}.webp", w)
            print(name, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
