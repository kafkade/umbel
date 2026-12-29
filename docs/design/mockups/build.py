#!/usr/bin/env python3
"""Generate umbel's Today and plant-page mockups for issue #8, then render them to images.

The chosen world, The Garden Catalogue (DESIGN.md), on one native iOS structure (large
title, list, tab bar, sheet), with a synthetic set of plants and every state. Standard library only, plus Google Chrome to render.

    python3 docs/design/mockups/build.py            # HTML and WebP images
    python3 docs/design/mockups/build.py --no-png   # HTML only
    python3 docs/design/mockups/build.py --sketches DIR   # decision-page sketches

Output: docs/design/mockups/html/garden-catalogue-<screen>-<theme>.html and img/<same>.webp.
Needs Google Chrome and cwebp (`brew install webp`).
The plants, dates and history are illustrative, not anyone's real plants.
"""
import argparse
import base64
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
PHOTOS = HERE.parent / "photos"
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"

LEAF, INK, EMBER, EMBER_DARK, NIGHT, PAPER = "#8FB573", "#282726", "#AF3029", "#D14D41", "#1C1B1A", "#FFFCF0"

# ---------------------------------------------------------------------------- data
# Today is Tuesday 29 December. Days are counted since the last watering.
PLANTS = {
    "peace-lily": dict(name="Peace lily", place="Bedroom", photo="peace-lily"),
    "monstera": dict(name="Monstera", place="Living room", photo="monstera"),
    "pothos": dict(name="Golden pothos", place="Kitchen", photo="pothos"),
    "calathea": dict(name="Calathea", place="Bathroom", photo="calathea"),
    "zz": dict(name="ZZ plant", place="Hallway", photo="zz"),
}
# kind: learned | guess | symptom | earlier | done. since: days since watering;
# window: the expected check window in days; checks: days (since watering) of
# "still damp" checks in this cycle.
ROWS = {
    "due": [
        dict(id="peace-lily", kind="symptom", since=3, window=(4, 6), checks=[],
             reason="Check sooner: droopy yesterday, soil was damp", spec="3 d"),
        dict(id="monstera", kind="learned", since=6, window=(5.5, 7), checks=[4],
             reason="Check soil: watered 6 days ago", spec="6 d"),
        dict(id="pothos", kind="guess", since=4, window=(3, 6), checks=[],
             reason="Check soil: first guess, watered 4 days ago", spec="4 d"),
    ],
    "earlier": [
        dict(id="calathea", kind="earlier", since=8, window=(4, 5), checks=[3],
             reason="Check soil: due since Saturday", spec="8 d"),
    ],
    "done": [
        dict(id="zz", kind="done", since=9, window=(12, 16), checks=[9],
             reason="Still damp: next check Saturday", spec="9 d"),
    ],
}

# ---------------------------------------------------------------------------- the world
# The chosen direction (maintainer, 2026-12-29): the Tool Catalogue's layout with the
# Garden Guide Map's paper, leaf lobe, palette and Bricolage Grotesque. See DESIGN.md.
DIRECTIONS = {
    "garden-catalogue": dict(
        title="The Garden Catalogue",
        fonts="family=Bricolage+Grotesque:opsz,wght@12..96,500..700",
        lobe=True,
        light=dict(bg=PAPER, surface=PAPER, ink=INK, ink2="#5C5A54", rule="#E3DCC6",
                   band=LEAF, band_ink=INK, stroke=INK, accent="#4F6B3B", dot=EMBER,
                   tab="rgba(255,252,240,.88)", sheet="#FFFDF6", chip="#EEF1E2"),
        dark=dict(bg=NIGHT, surface=NIGHT, ink="#EDEBE3", ink2="#A8A59D", rule="#33322F",
                  band="#4F6B3B", band_ink="#EDEBE3", stroke="#EDEBE3", accent=LEAF, dot=EMBER_DARK,
                  tab="rgba(28,27,26,.88)", sheet="#262523", chip="#2C3326"),
        css="""
.title,.sec h2,.plant-name,.spec,.big,.block h4{font-family:'Bricolage Grotesque',sans-serif}
.title{font-weight:650;font-size:40px;letter-spacing:-.04em;position:relative;z-index:1}
.lobe{position:absolute;right:-70px;top:-22px;width:190px;height:96px;z-index:0}
main{position:relative;z-index:1}
.sec h2{display:flex;align-items:center;gap:8px;font-weight:650;font-size:calc(15px*var(--s));color:var(--ink);margin-top:26px}
.sec h2::before,.block h4::before{content:'';width:16px;height:12px;background:var(--band);border-radius:60% 40% 55% 45%/55% 60% 40% 45%}
.row{padding:16px 0;border-bottom:.5px solid var(--rule)}
.photo{border-radius:2px}
.spec{font-weight:600;font-size:calc(22px*var(--s));letter-spacing:-.03em}
.plant-name{font-weight:650;font-size:36px;letter-spacing:-.04em}
.hero{width:calc(100% - 64px);height:300px;margin:8px 32px 0;object-fit:cover;border-radius:2px}
.id{padding-top:22px}
.pill{border-radius:2px;border-color:var(--ink)}
.nextbox{border-top:2px solid var(--ink)}
.big{font-weight:650;letter-spacing:-.03em}
.act{background:transparent;border:1px solid var(--ink);border-radius:4px}
.act.primary{background:var(--band);border-color:var(--band)}
.block h4{display:flex;align-items:center;gap:8px;font-weight:650;font-size:15px;color:var(--ink);border-top:2px solid var(--ink);padding-top:10px;margin-bottom:12px}
.film .crop{border-radius:2px}
""",
    ),
}

BASE_CSS = """
*{box-sizing:border-box;margin:0;padding:0}
html,body{width:390px;height:__H__px;overflow:hidden}
body{position:relative}
body{font-family:-apple-system,BlinkMacSystemFont,'SF Pro Text',sans-serif;background:var(--bg);color:var(--ink);-webkit-font-smoothing:antialiased;font-size:calc(17px*var(--s));line-height:1.29}
.status{height:54px;display:flex;align-items:center;justify-content:space-between;padding:12px 30px 0 46px;font-weight:600;font-size:17px}
.island{position:absolute;left:133px;top:11px;width:124px;height:36px;border-radius:20px;background:#000}
.sys{display:flex;gap:6px;align-items:center}
.nav{padding:6px 16px 4px;position:relative}
.title{line-height:1.05}
.sub{color:var(--ink2);font-size:calc(15px*var(--s));margin-top:4px;position:relative;z-index:1}
main{padding:0 16px}
.sec h2{margin-top:22px;margin-bottom:2px}
.row{display:flex;align-items:center;gap:12px;padding:11px 0;min-height:68px}
.photo{width:48px;height:48px;object-fit:cover;flex:none}
.txt{flex:1;min-width:0}
.name{font-weight:600;font-size:calc(17px*var(--s))}
.name small{font-weight:400;color:var(--ink2);font-size:calc(15px*var(--s))}
.reason{color:var(--ink2);font-size:calc(15px*var(--s));display:flex;align-items:flex-start;gap:6px;margin-top:1px}
.reason .state{margin-top:calc(4px*var(--s))}
.state{flex:none}
.mark{flex:none}
.done .name{color:var(--ink2)}
.tabbar{z-index:5;position:absolute;left:0;right:0;bottom:0;height:83px;background:var(--tab);backdrop-filter:blur(20px);border-top:.5px solid var(--rule);display:flex;justify-content:space-around;padding-top:7px}
.tab{display:flex;flex-direction:column;align-items:center;gap:2px;font-size:10px;font-weight:500;color:var(--ink2);width:90px}
.tab.on{color:var(--accent)}
.home{z-index:10;position:absolute;left:128px;bottom:8px;width:134px;height:5px;border-radius:3px;background:var(--ink)}
.toast{z-index:7;position:absolute;left:16px;right:16px;bottom:96px;background:var(--ink);color:var(--bg);border-radius:14px;padding:13px 16px;display:flex;justify-content:space-between;font-size:15px}
.toast b{color:var(--band)}
.scrim{z-index:8;position:absolute;inset:0;background:rgba(0,0,0,.28)}
.sheet{z-index:9;position:absolute;left:0;right:0;bottom:0;background:var(--sheet);border-radius:16px 16px 0 0;padding:8px 16px 40px;box-shadow:0 -8px 30px rgba(0,0,0,.18)}
.grab{width:36px;height:5px;border-radius:3px;background:var(--rule);margin:0 auto 14px}
.sheet h3{font-size:20px;font-weight:600}
.sheet .q{color:var(--ink2);margin:2px 0 14px;font-size:15px}
.btn{display:flex;align-items:center;justify-content:space-between;min-height:52px;border-radius:12px;padding:0 16px;margin-bottom:8px;background:var(--chip);color:var(--ink);font-weight:600;font-size:17px}
.btn span{font-weight:400;color:var(--ink2);font-size:15px}
.btn.primary{background:var(--band);color:var(--band_ink)}
.btn.primary span{color:var(--band_ink)}
.close{position:absolute;right:14px;top:14px;width:30px;height:30px;border-radius:50%;background:var(--chip);display:flex;align-items:center;justify-content:center;color:var(--ink2);font-size:17px}
.chips{display:flex;gap:8px;flex-wrap:wrap;margin-top:6px}
.chip{border:1px solid var(--rule);border-radius:999px;padding:7px 12px;font-size:15px}
.chips-label{font-size:13px;color:var(--ink2);margin-top:10px}
.empty{text-align:center;padding:60px 24px 0}
.empty p{color:var(--ink2);margin-top:6px}
.empty .next{display:inline-flex;gap:10px;align-items:center;margin-top:22px;border:1px solid var(--rule);border-radius:14px;padding:10px 14px}
/* plant page */
.inline{display:flex;align-items:center;justify-content:space-between;padding:6px 8px 8px;font-size:17px}
.back{color:var(--accent);display:flex;align-items:center;gap:2px}
.hero{width:100%;height:250px;object-fit:cover;display:block}
.id{padding:16px 16px 6px}
.meta{color:var(--ink2);margin-top:4px}
.pill{display:inline-flex;align-items:center;gap:6px;border:1px solid var(--rule);border-radius:999px;padding:5px 11px;font-size:13px;margin-top:10px}
.next{padding:6px 16px 0}
.nextbox{border-top:1px solid var(--rule);padding-top:14px}
.big{font-size:22px;font-weight:600}
.why{color:var(--ink2);margin-top:2px;font-size:15px}
.actions{display:flex;gap:8px;margin-top:14px}
.act{flex:1;min-height:48px;border-radius:12px;background:var(--chip);display:flex;align-items:center;justify-content:center;gap:6px;font-weight:600;font-size:15px}
.act.primary{background:var(--band);color:var(--band_ink)}
.block{padding:22px 16px 0}
.block h4{font-size:13px;color:var(--ink2);font-weight:500;margin-bottom:8px}
.note{font-size:12px;color:var(--ink2);margin-top:6px}
.film{display:flex;gap:8px}
.film figure{flex:1}
.film img{width:100%;height:110px;object-fit:cover;display:block}
.film .crop{border-radius:8px}
.film figcaption{font-size:12px;color:var(--ink2);margin-top:4px;font-variant-numeric:tabular-nums}
.addph{flex:none;width:56px;height:110px;border:1px dashed var(--rule);border-radius:8px;display:flex;align-items:center;justify-content:center;color:var(--accent);font-size:28px}
.log li{list-style:none;display:flex;gap:12px;padding:10px 0;border-bottom:.5px solid var(--rule);font-size:15px}
.log .d{width:96px;color:var(--ink2);font-variant-numeric:tabular-nums;flex:none}
.disclose{display:flex;justify-content:space-between;padding:14px 0;border-bottom:.5px solid var(--rule)}
.disclose span{color:var(--ink2)}
/* accessibility sizes: rows stack */
.ax .row{flex-wrap:wrap;align-items:flex-start}
.ax .photo{width:56px;height:56px}
.ax .txt{flex-basis:calc(100% - 80px)}
.ax .mark{margin-left:68px}
.ax .title{font-size:52px}
"""


def var_css(t):
    return ";".join(f"--{k}:{v}" for k, v in t.items())


def photo(key, embed):
    if embed:
        return "data:image/jpeg;base64," + base64.b64encode((PHOTOS / f"{key}.jpg").read_bytes()).decode()
    return f"../../photos/{key}.jpg"


# ---------------------------------------------------------------------------- icons
def icon(name, c="currentColor", s=24):
    paths = {
        "today": '<circle cx="12" cy="12" r="8.5" fill="none" stroke="%s" stroke-width="1.8"/><path d="M8 12.2l2.7 2.6L16 9.4" fill="none" stroke="%s" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>',
        "plants": '<path d="M12 21V11M12 11C12 6.5 8.5 4 4.5 4 4.5 8.5 7.5 11 12 11ZM12 14c0-3.5 3-6 7.5-6 0 4-3 6-7.5 6Z" fill="none" stroke="%s" stroke-width="1.8" stroke-linejoin="round"/>',
        "chev": '<path d="M15 5l-7 7 7 7" fill="none" stroke="%s" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>',
        "drop": '<path d="M12 3.5c3 4 5.5 7 5.5 10a5.5 5.5 0 0 1-11 0c0-3 2.5-6 5.5-10Z" fill="none" stroke="%s" stroke-width="1.8"/>',
        "camera": '<rect x="3" y="7" width="18" height="13" rx="3" fill="none" stroke="%s" stroke-width="1.8"/><circle cx="12" cy="13.5" r="3.5" fill="none" stroke="%s" stroke-width="1.8"/><path d="M9 7l1.5-2.5h3L15 7" fill="none" stroke="%s" stroke-width="1.8"/>',
        "note": '<path d="M5 19.5h14M6 15.5l9.5-9.5 2.5 2.5-9.5 9.5H6Z" fill="none" stroke="%s" stroke-width="1.8" stroke-linejoin="round"/>',
        "paw": '<circle cx="7" cy="10" r="1.8" fill="%s"/><circle cx="10.5" cy="6.5" r="1.8" fill="%s"/><circle cx="14.5" cy="6.5" r="1.8" fill="%s"/><circle cx="18" cy="10" r="1.8" fill="%s"/><path d="M12.5 11.5c-3 0-5.5 3.5-5.5 5.5 0 2 2 2.5 3 2 1.5-.8 3.5-.8 5 0 1 .5 3 0 3-2 0-2-2.5-5.5-5.5-5.5Z" fill="%s"/>',
        "more": '<circle cx="6" cy="12" r="1.7" fill="%s"/><circle cx="12" cy="12" r="1.7" fill="%s"/><circle cx="18" cy="12" r="1.7" fill="%s"/>',
    }
    p = paths[name]
    return f'<svg width="{s}" height="{s}" viewBox="0 0 24 24" aria-hidden="true">{p.replace("%s", c)}</svg>'


STATUS = ('<div class="status"><span>9:41</span><span class="island"></span><span class="sys">'
          '<svg width="18" height="12" viewBox="0 0 18 12"><rect x="0" y="8" width="3" height="4" rx="1" fill="var(--ink)"/><rect x="5" y="5.5" width="3" height="6.5" rx="1" fill="var(--ink)"/><rect x="10" y="3" width="3" height="9" rx="1" fill="var(--ink)"/><rect x="15" y="0" width="3" height="12" rx="1" fill="var(--ink)"/></svg>'
          '<svg width="25" height="12" viewBox="0 0 25 12"><rect x=".5" y=".5" width="21" height="11" rx="3.5" fill="none" stroke="var(--ink)" opacity=".4"/><rect x="2" y="2" width="16" height="8" rx="2" fill="var(--ink)"/><rect x="23" y="4" width="1.5" height="4" rx=".7" fill="var(--ink)" opacity=".4"/></svg>'
          '</span></div>')


def tabbar(on="today"):
    def tab(k, label):
        return f'<div class="tab{" on" if k == on else ""}">{icon(k)}<span>{label}</span></div>'
    return f'<nav class="tabbar">{tab("today", "Today")}{tab("plants", "Plants")}</nav><div class="home"></div>'


# ---------------------------------------------------------------------------- the signature marks
def state_glyph(kind, t):
    """Printed state marks: ring due, filled done; the symptom dot is ember; shape and label carry state."""
    if kind == "done":
        return f'<svg class="state" width="12" height="12" viewBox="0 0 12 12"><path d="M1.5 6.4l3 2.9 6-6.2" fill="none" stroke="{t["stroke"]}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>'
    if kind == "symptom":
        return f'<svg class="state" width="12" height="12" viewBox="0 0 12 12"><circle cx="6" cy="6" r="5" fill="{t["dot"]}"/></svg>'
    dash = ' stroke-dasharray="2 2"' if kind == "guess" else ""
    return f'<svg class="state" width="12" height="12" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.6" fill="none" stroke="{t["ink2"]}" stroke-width="1.4"{dash}/></svg>'


def mark(r, t, w=None):
    """The ruler: day ticks, one stroke from watering to now, the check window under it
    in dark leaf (dashed for a first guess), an ember dot for a symptom, and the interval
    as a spec numeral."""
    since, (lo, hi), kind = r["since"], r["window"], r["kind"]
    span = max(hi + 2, since + 1, 8)
    W, H = w or 92, 30
    x = lambda d: 1 + (W - 2) * d / span
    ticks = "".join(f'<line x1="{x(d):.1f}" y1="{8 if d % 5 else 5}" x2="{x(d):.1f}" y2="12" stroke="{t["ink2"]}" stroke-width=".7"/>' for d in range(0, int(span) + 1))
    base = f'<line x1="1" y1="12" x2="{W - 1}" y2="12" stroke="{t["ink2"]}" stroke-width=".7"/>'
    dash = 'stroke-dasharray="3 2"' if kind == "guess" else ""
    window = f'<line x1="{x(lo):.1f}" y1="17" x2="{x(hi):.1f}" y2="17" stroke="{t["accent"]}" stroke-width="3" {dash}/>'
    stroke = f'<line x1="1" y1="12" x2="{x(since):.1f}" y2="12" stroke="{t["stroke"]}" stroke-width="2.6" stroke-linecap="butt"/>'
    sym = f'<circle cx="{x(since):.1f}" cy="12" r="3.2" fill="{t["dot"]}"/>' if kind == "symptom" else ""
    return (f'<div class="mark" style="display:flex;flex-direction:column;align-items:flex-end;gap:2px"><span class="spec">{r["spec"]}</span>'
            f'<svg width="{W}" height="{H - 10}" viewBox="0 0 {W} {H - 10}" aria-hidden="true">{base}{ticks}{window}{stroke}{sym}</svg></div>')


# ---------------------------------------------------------------------------- screens
def row_html(d, r, t, embed, ax):
    p = PLANTS[r["id"]]
    return (f'<div class="row{" done" if r["kind"] == "done" else ""}"><img class="photo" src="{photo(p["photo"], embed)}" alt="">'
            f'<div class="txt"><div class="name">{p["name"]} <small>· {p["place"]}</small></div>'
            f'<div class="reason">{state_glyph(r["kind"], t)}<span>{r["reason"]}</span></div></div>'
            f'{mark(r, t, 150 if ax else None)}</div>')


def today_body(d, t, embed, ax, toast=False):
    lobe = (f'<svg class="lobe" viewBox="0 0 300 170" aria-hidden="true"><path d="M40 90C20 40 90 5 160 18s140 10 135 70-70 90-140 70S60 140 40 90Z" fill="{t["band"]}" opacity=".55"/></svg>'
            if DIRECTIONS[d].get("lobe") else "")
    rows_by = {k: list(v) for k, v in ROWS.items()}
    if toast:  # the Monstera was just logged as watered: it moves to Done today
        m = rows_by["due"].pop(1)
        rows_by["done"].insert(0, dict(m, kind="done", since=0, checks=[], spec="0 d", reason="Watered: next check about Monday"))
    secs = []
    for key, label in (("due", "Due"), ("earlier", "Earlier"), ("done", "Done today")):
        rows = "".join(row_html(d, r, t, embed, ax) for r in rows_by[key])
        secs.append(f'<section class="sec"><h2>{label}</h2>{rows}</section>')
    toast_html = '<div class="toast"><span>Monstera: next check Monday</span><b>Undo</b></div>' if toast else ""
    return (f'{STATUS}<header class="nav">{lobe}<h1 class="title">Today</h1>'
            f'<p class="sub">Tuesday 29 December · {3 if toast else 4} to check</p></header><main>{"".join(secs)}</main>{toast_html}{tabbar()}')


def checkin_body(d, t, embed):
    return (today_body(d, t, embed, False) + '<div class="scrim"></div><div class="sheet"><div class="grab"></div><span class="close" aria-label="Close"><svg width="12" height="12" viewBox="0 0 12 12"><path d="M2 2l8 8M10 2l-8 8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg></span>'
            '<h3>Monstera</h3><p class="q">How does the soil feel, about 5 cm down?</p>'
            '<div class="btn primary">Dry enough <span>Water now</span></div>'
            '<div class="btn">Still damp <span>Check again Thursday</span></div>'
            '<div class="btn">Not sure <span>Check tomorrow</span></div>'
            '<p class="chips-label">Anything else? Optional</p>'
            '<div class="chips"><span class="chip">Droopy</span><span class="chip">Yellow leaves</span><span class="chip">Brown tips</span><span class="chip">Pests</span></div></div>')


def done_body(d, t, embed):
    p = PLANTS["monstera"]
    return (f'{STATUS}<header class="nav"><h1 class="title">Today</h1><p class="sub">Tuesday 29 December · all checked</p></header>'
            f'<main><div class="empty"><svg width="56" height="56" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" fill="{t["band"]}"/><path d="M7.5 12.3l3 2.9 6-6.2" fill="none" stroke="{t["band_ink"]}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>'
            f'<h3 style="font-size:22px;margin-top:14px">All your plants are looked after</h3><p>Nothing else needs a check today.</p>'
            f'<div class="next"><img class="photo" style="width:36px;height:36px" src="{photo(p["photo"], embed)}" alt=""><span>Next: {p["name"]}, Thursday</span></div></div>'
            f'<section class="sec" style="margin-top:40px"><h2>Done today</h2>{"".join(row_html(d, dict(r, kind="done", reason=rs), t, embed, False) for r, rs in ((dict(ROWS["due"][1], since=0, checks=[], spec="0 d"), "Watered: next check about Monday"), (ROWS["done"][0], "Still damp: next check Saturday")))}</section></main>{tabbar()}')


def plant_chart(t):
    """30 days of the Monstera: waterings (filled), checks (hollow), learned windows (bands), today."""
    W, H = 358, 120
    start = 30  # days before today shown
    x = lambda dago: 8 + (W - 16) * (start - dago) / (start + 7)
    waterings = [24, 18, 12, 6]          # days ago: 5, 11, 17, 23 December
    damp = [20, 14, 8, 2]                 # still damp checks
    parts = []
    for i, w in enumerate(waterings):
        nxt = waterings[i + 1] if i + 1 < len(waterings) else 0
        # learned window for this cycle: 5.5 to 7 days after watering, narrowing as checks accumulate
        lo, hi = w - 5.5, w - 7
        width = x(hi) - x(lo)
        parts.append(f'<rect x="{x(lo):.1f}" y="18" width="{width:.1f}" height="{H - 46}" fill="{t["band"]}" opacity="{1 if i == len(waterings) - 1 else .35 + .12 * i:.2f}"/>')
        seg_end = nxt
        pts = " ".join(f"{x(w - k):.1f},{22 + (H - 56) * min(1, (k / 6.5) ** .8):.1f}" for k in [j * (w - seg_end) / 20 for j in range(21)])
        parts.append(f'<polyline points="{pts}" fill="none" stroke="{t["ink"]}" stroke-width="1.4"/>')
        parts.append(f'<circle cx="{x(w):.1f}" cy="22" r="3.6" fill="{t["ink"]}"/>')
    for c in damp:
        k = (min([w for w in waterings if w > c] or [24]) - c)
        parts.append(f'<circle cx="{x(c):.1f}" cy="{22 + (H - 56) * min(1, (k / 6.5) ** .8):.1f}" r="3.4" fill="{t["bg"]}" stroke="{t["ink"]}" stroke-width="1.4"/>')
    axis = f'<line x1="8" y1="{H - 24}" x2="{W - 8}" y2="{H - 24}" stroke="{t["ink2"]}" stroke-width=".7"/>'
    ticks = "".join(f'<line x1="{x(dd):.1f}" y1="{H - 24}" x2="{x(dd):.1f}" y2="{H - 20 if dd % 7 else H - 17}" stroke="{t["ink2"]}" stroke-width=".7"/>' for dd in range(-7, start + 1))
    labels = "".join(f'<text x="{x(dd):.1f}" y="{H - 4}" font-size="11" fill="{t["ink2"]}" text-anchor="{'end' if dd == -7 else 'start' if dd == 28 else 'middle'}" style="font-variant-numeric:tabular-nums">{lab}</text>'
                     for dd, lab in ((28, "1 Dec"), (14, "15 Dec"), (0, "Today"), (-7, "5 Jan")))
    today = f'<line x1="{x(0):.1f}" y1="10" x2="{x(0):.1f}" y2="{H - 24}" stroke="{t["ink"]}" stroke-width="1.2"/>'
    return f'<svg width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="Monstera drying rhythm, last 30 days">{axis}{ticks}{"".join(parts)}{today}{labels}</svg>'


def plant_body(d, t, embed):
    p = PLANTS["monstera"]
    log = [("Sun 27 Dec", "Checked · still damp"), ("Wed 23 Dec", "Watered · soil was dry enough"), ("Mon 21 Dec", "Checked · still damp"),
           ("Thu 17 Dec", "Watered · soil was dry enough"), ("Tue 15 Dec", "Checked · still damp"),
           ("Fri 11 Dec", "Watered")]
    # One illustrative photo, cropped tighter for older dates so the strip reads as growth.
    film = "".join(f'<figure><div style="overflow:hidden;border-radius:inherit" class="crop"><img src="{photo(p["photo"], embed)}" style="transform:scale({z});transform-origin:{pos}" alt=""></div><figcaption>{dt}</figcaption></figure>'
                   for z, pos, dt in ((1, "50% 50%", "27 Dec"), (1.7, "40% 70%", "29 Nov"), (2.6, "55% 80%", "31 Oct")))
    return (f'{STATUS}<div class="inline"><span class="back">{icon("chev", t["accent"], 22)}Today</span>{icon("more", t["accent"])}</div>'
            f'<img class="hero" src="{photo(p["photo"], embed)}" alt="Monstera">'
            f'<div class="id"><h1 class="plant-name">{p["name"]}</h1><p class="meta">Living room · <i>Monstera deliciosa</i></p>'
            f'<span class="pill">{icon("paw", t["ink"], 14)}Toxic to cats and dogs</span></div>'
            f'<div class="next"><div class="nextbox"><div class="big">Check the soil today</div>'
            f'<div class="why">About every 6 days, learned from 4 checks. Next window: today to Wednesday.</div>'
            f'<div class="actions"><div class="act primary">{icon("drop", t["band_ink"], 18)}Check in</div><div class="act">{icon("camera", t["ink"], 18)}Photo</div><div class="act">{icon("note", t["ink"], 18)}Note</div></div></div></div>'
            f'<div class="block"><h4>Drying rhythm</h4>{plant_chart(t)}'
            f'<p class="note">Filled: watered. Hollow: still damp. Bands: when umbel expects the soil to be dry enough. A sketch of your checks, not a measurement.</p></div>'
            f'<div class="block"><h4>Photos</h4><div class="film">{film}<div class="addph">+</div></div></div>'
            f'<div class="block"><h4>Care log</h4><ul class="log">{"".join(f"<li><span class=d>{a}</span><span>{b}</span></li>" for a, b in log)}</ul>'
            f'<div class="disclose" style="margin-top:14px">Care details<span>Light, water, toxicity ›</span></div></div>{tabbar("today")}')


SCREENS = {
    "today": (844, lambda d, t, e: today_body(d, t, e, False)),
    "today-undo": (844, lambda d, t, e: today_body(d, t, e, False, toast=True)),
    "checkin": (844, checkin_body),
    "all-done": (844, done_body),
    "today-ax2": (1400, lambda d, t, e: today_body(d, t, e, True)),
    "plant": (1640, plant_body),
}
THEMES_FOR = {"today": ("light", "dark"), "plant": ("light", "dark")}


def page(d, screen, theme, embed=False):
    h, body = SCREENS[screen]
    spec = DIRECTIONS[d]
    t = spec[theme]
    ax = screen.endswith("ax2")
    fonts = f'<link href="https://fonts.googleapis.com/css2?{spec["fonts"]}&display=block" rel="stylesheet">' if spec["fonts"] else ""
    return (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>umbel · {spec["title"]} · {screen} · {theme}</title>{fonts}'
            f'<style>:root{{{var_css(t)};--s:{1.94 if ax else 1}}}{BASE_CSS.replace("__H__", str(h))}{spec["css"]}</style></head>'
            f'<body class="{d} {"ax" if ax else ""}">{body(d, t, embed)}</body></html>\n')


def render(html_path, out_path, h):
    """Screenshot at 2x with Chrome, then store as WebP (cwebp, quality 90) to keep the repository small."""
    png = out_path.with_suffix(".png")
    cmd = [CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=2",
           f"--window-size=390,{h}", "--virtual-time-budget=4000", f"--screenshot={png}", html_path.as_uri()]
    for attempt in range(3):  # headless Chrome occasionally exits early; retry before failing
        if subprocess.run(cmd, capture_output=True).returncode == 0 and png.exists():
            break
    else:
        raise SystemExit(f"Chrome couldn't render {html_path.name}")
    subprocess.run(["cwebp", "-quiet", "-q", "90", str(png), "-o", str(out_path)], check=True)
    png.unlink()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-png", action="store_true")
    ap.add_argument("--sketches", help="write a self-contained Today sketch (images inlined) to this directory")
    args = ap.parse_args()
    if args.sketches:
        out = pathlib.Path(args.sketches)
        for d, card in (("garden-catalogue", "garden-catalogue"),):
            (out / f"{card}.html").write_text(page(d, "today", "light", embed=True))
        return 0
    html_dir, png_dir = HERE / "html", HERE / "img"
    html_dir.mkdir(exist_ok=True)
    png_dir.mkdir(exist_ok=True)
    for d in DIRECTIONS:
        for screen, (h, _) in SCREENS.items():
            for theme in THEMES_FOR.get(screen, ("light",)):
                name = f"{d}-{screen}-{theme}"
                hp = html_dir / f"{name}.html"
                hp.write_text(page(d, screen, theme))
                if not args.no_png:
                    render(hp, png_dir / f"{name}.webp", h)
                    print(name, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
