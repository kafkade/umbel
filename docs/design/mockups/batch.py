#!/usr/bin/env python3
"""The second batch of umbel mockups (spec 001, task T028): every screen the first batch
(build.py) didn't cover, in the chosen world, The Garden Catalogue, so they can be chosen
together. Two screens have two layouts to choose from: the Plants tab (A, B) and Add plant
(A, B).

    python3 docs/design/mockups/batch.py            # HTML and WebP images
    python3 docs/design/mockups/batch.py --no-png   # HTML only

Output: docs/design/mockups/html/batch-<screen>-<theme>.html and img/<same>.webp.
Needs Google Chrome and cwebp, like build.py. Plants, dates and values are illustrative.
"""
import argparse
import sys

import build as b

D = "garden-catalogue"
TODAY = "Tuesday 29 December"

# A few more illustrative plants, reusing the five photos with different crops.
PLANTS = [
    dict(name="Calathea", place="Bathroom", photo="calathea", kind="Goeppertia makoyana", next="Due since Saturday"),
    dict(name="Golden pothos", place="Kitchen", photo="pothos", kind="Epipremnum aureum", next="Check today"),
    dict(name="Herb pothos", place="Kitchen", photo="pothos", kind="Epipremnum aureum", next="Thursday", crop=(1.8, "30% 60%")),
    dict(name="Monstera", place="Living room", photo="monstera", kind="Monstera deliciosa", next="Check today"),
    dict(name="Fern", place="Living room", photo="calathea", kind="No kind chosen", next="Friday", crop=(2.2, "70% 30%")),
    dict(name="Peace lily", place="Bedroom", photo="peace-lily", kind="Spathiphyllum wallisii", next="Check today"),
    dict(name="ZZ plant", place="Hallway", photo="zz", kind="Zamioculcas zamiifolia", next="Saturday"),
]
ROOMS = ["Kitchen", "Living room", "Bedroom", "Bathroom", "Hallway"]

CSS = """
/* batch 2: ruled blocks, forms, sheets, menus, alerts */
.inline{padding:6px 12px 8px}
.inline .ttl{font-weight:600;font-size:17px;color:var(--ink)}
.inline .act-r{color:var(--accent);font-weight:600}
.inline .act-l{color:var(--accent)}
.search{display:flex;align-items:center;gap:8px;margin:10px 16px 2px;height:38px;border-radius:10px;background:var(--chip);padding:0 10px;color:var(--ink2);font-size:17px}
.search b{color:var(--ink);font-weight:400}
.scope{display:flex;gap:8px;margin:12px 16px 0}
.scope span{border:1px solid var(--rule);border-radius:999px;padding:6px 12px;font-size:15px;color:var(--ink2)}
.scope span.on{border-color:var(--ink);color:var(--ink)}
.prow{display:flex;align-items:center;gap:12px;min-height:68px;padding:10px 0;border-bottom:.5px solid var(--rule)}
.prow .txt small{display:block;color:var(--ink2);font-size:15px;margin-top:1px}
.prow .txt i{font-style:italic}
.prow .nx{color:var(--ink2);font-size:15px;text-align:right;white-space:nowrap}
.prow .chev{color:var(--ink2);opacity:.6;font-size:20px;margin-left:2px}
.cnt{color:var(--ink2);font-weight:400;font-family:-apple-system,sans-serif;font-size:15px;margin-left:auto}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:22px 14px;padding-top:12px}
.card img,.card .ph{width:100%;height:170px;object-fit:cover;display:block;border-radius:2px}
.card .ph{overflow:hidden}
.card .nm{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:19px;letter-spacing:-.02em;margin-top:8px}
.card .pl{color:var(--ink2);font-size:15px}
.card .due{display:flex;align-items:center;gap:6px;color:var(--ink2);font-size:13px;margin-top:4px;border-top:1px solid var(--rule);padding-top:6px}
.blk{padding:22px 16px 0}
.blk h4{display:flex;align-items:center;gap:8px;font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:15px;color:var(--ink);border-top:2px solid var(--ink);padding-top:10px;margin-bottom:4px}
.blk h4::before{content:'';width:16px;height:12px;background:var(--band);border-radius:60% 40% 55% 45%/55% 60% 40% 45%}
.blk .foot{color:var(--ink2);font-size:13px;margin-top:8px;line-height:1.35}
.f{display:flex;align-items:center;justify-content:space-between;gap:12px;min-height:48px;padding:10px 0;border-bottom:.5px solid var(--rule);font-size:17px}
.f .k{color:var(--ink)}
.f .v{color:var(--ink2);text-align:right}
.f .v.link{color:var(--accent)}
.f input{border:0;font:inherit;color:var(--ink);background:transparent;width:100%}
.f .ph-t{color:var(--ink2)}
.yours{display:inline-block;font-size:12px;border:1px solid var(--ink);border-radius:2px;padding:0 5px;margin-left:6px;color:var(--ink);vertical-align:2px}
.lib{display:inline-block;font-size:12px;border:1px solid var(--rule);border-radius:2px;padding:0 5px;margin-left:6px;color:var(--ink2);vertical-align:2px}
.sv{display:block;color:var(--ink2);font-size:13px;margin-top:2px}
.sw{flex:none;width:51px;height:31px;border-radius:16px;background:var(--rule);position:relative}
.sw::after{content:'';position:absolute;top:2px;left:2px;width:27px;height:27px;border-radius:50%;background:#fff;box-shadow:0 2px 4px rgba(0,0,0,.18)}
.sw.on{background:var(--band)}
.sw.on::after{left:22px}
.seg{display:flex;background:var(--chip);border-radius:9px;padding:2px;font-size:14px;font-weight:500}
.seg span{padding:6px 14px;border-radius:7px;color:var(--ink)}
.seg span.on{background:var(--bg);box-shadow:0 1px 3px rgba(0,0,0,.12)}
.photo-pick{display:flex;align-items:center;gap:14px;padding:14px 0;border-bottom:.5px solid var(--rule)}
.photo-pick .slot{width:72px;height:72px;border:1px dashed var(--ink2);border-radius:2px;display:flex;align-items:center;justify-content:center;color:var(--ink2)}
.photo-pick .opts{display:flex;flex-direction:column;gap:6px;color:var(--accent);font-size:17px}
.match{padding:12px 0;border-bottom:.5px solid var(--rule)}
.match .an{font-size:17px;font-style:italic}
.match .mn{color:var(--ink2);font-size:15px;margin-top:2px}
.match .tox{display:flex;align-items:center;gap:6px;color:var(--ink2);font-size:13px;margin-top:4px}
.match.sel{background:var(--chip);margin:0 -16px;padding:12px 16px}
.plainbtn{color:var(--accent);font-size:17px;padding:14px 0}
.tox-row{padding:12px 0;border-bottom:.5px solid var(--rule)}
.tox-row .who{display:flex;justify-content:space-between;font-size:17px}
.tox-row .st{font-weight:600}
.tox-row p{color:var(--ink2);font-size:15px;margin-top:3px;line-height:1.35}
.callout{border:1px solid var(--ink);border-radius:4px;padding:12px 14px;margin-top:14px;font-size:15px;line-height:1.35}
.callout b{display:block;margin-bottom:2px}
.callout .link{color:var(--accent);font-weight:600;display:block;margin-top:6px}
.src{font-size:13px;color:var(--ink2);padding:8px 0;border-bottom:.5px solid var(--rule);line-height:1.35}
.src b{color:var(--ink);font-weight:500}
.logi{display:flex;gap:12px;padding:11px 0;border-bottom:.5px solid var(--rule);font-size:15px;align-items:flex-start}
.logi .d{width:88px;color:var(--ink2);font-variant-numeric:tabular-nums;flex:none}
.logi .e{flex:1}
.logi .e small{display:block;color:var(--ink2);font-size:13px;margin-top:2px}
.logi.withdrawn .e span{text-decoration:line-through;color:var(--ink2)}
.month{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:15px;margin:18px 0 8px;display:flex;justify-content:space-between}
.month span{font-family:-apple-system,sans-serif;font-weight:400;color:var(--ink2);font-size:13px}
.pgrid{display:grid;grid-template-columns:repeat(3,1fr);gap:4px}
.pgrid .c{position:relative;height:116px;overflow:hidden;border-radius:2px}
.pgrid .c img{width:100%;height:100%;object-fit:cover}
.pgrid .c em{position:absolute;left:0;right:0;bottom:0;font-style:normal;font-size:11px;color:#fff;padding:12px 6px 4px;background:linear-gradient(transparent,rgba(0,0,0,.55))}
.sheet.tall{top:70px;bottom:0;padding-top:0}
.sheet .bar{display:flex;justify-content:space-between;align-items:center;padding:14px 0 6px;font-size:17px}
.sheet .bar .l{color:var(--accent)}
.sheet .bar .r{color:var(--accent);font-weight:600}
.sheet .bar .t{font-weight:600}
.opt{display:flex;align-items:center;justify-content:space-between;min-height:52px;border-radius:12px;padding:0 16px;margin-bottom:8px;background:var(--chip);font-size:17px}
.opt.on{background:var(--band);color:var(--band_ink);font-weight:600}
.opt small{color:var(--ink2);font-size:15px}
.opt.on small{color:var(--band_ink)}
.optlabel{font-size:13px;color:var(--ink2);margin:14px 0 8px}
.wide{display:flex;align-items:center;justify-content:center;min-height:50px;border-radius:4px;font-weight:600;font-size:17px;margin-top:18px}
.wide.primary{background:var(--band);color:var(--band_ink)}
.wide.secondary{border:1px solid var(--ink);color:var(--ink)}
.menu{z-index:9;position:absolute;right:12px;top:96px;width:250px;background:var(--sheet);border-radius:13px;box-shadow:0 10px 40px rgba(0,0,0,.22);overflow:hidden;font-size:17px}
.menu div{display:flex;justify-content:space-between;align-items:center;padding:11px 16px;border-bottom:.5px solid var(--rule)}
.menu div:last-child{border-bottom:0}
.menu .sep{height:8px;padding:0;background:var(--chip);border:0}
.menu .danger{color:#B2312B}
.menu .sub{padding-left:32px;color:var(--ink)}
.menu .hd{color:var(--ink2);font-size:13px;padding:8px 16px 4px;border:0}
.alert{z-index:9;position:absolute;left:52px;right:52px;top:300px;background:var(--sheet);border-radius:14px;box-shadow:0 10px 40px rgba(0,0,0,.25);text-align:center;overflow:hidden}
.alert .in{padding:18px 16px 16px}
.alert h3{font-size:17px;font-weight:600}
.alert p{font-size:13px;color:var(--ink);margin-top:4px;line-height:1.35}
.alert .ab{border-top:.5px solid var(--rule);padding:11px;color:var(--accent);font-size:17px}
.alert .ab.b{font-weight:600}
.dialog{z-index:9;position:absolute;left:8px;right:8px;bottom:30px}
.dialog .grp{background:var(--sheet);border-radius:14px;overflow:hidden;text-align:center}
.dialog .hd{padding:14px 16px;font-size:13px;color:var(--ink2);border-bottom:.5px solid var(--rule);line-height:1.35}
.dialog .hd b{display:block;color:var(--ink);font-size:13px;font-weight:600}
.dialog .o{padding:16px;font-size:19px;color:var(--accent);border-bottom:.5px solid var(--rule)}
.dialog .o:last-child{border-bottom:0}
.dialog .cancel{margin-top:8px;background:var(--sheet);border-radius:14px;padding:16px;text-align:center;font-size:19px;font-weight:600;color:var(--accent)}
.hero-msg{padding:40px 24px 0}
.hero-msg h2{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:30px;letter-spacing:-.03em;line-height:1.1}
.hero-msg p{color:var(--ink2);margin-top:10px;line-height:1.4}
.hemi{display:flex;gap:12px;margin-top:22px}
.hemi .h{flex:1;border:1px solid var(--rule);border-radius:4px;padding:14px 12px}
.hemi .h.on{border:2px solid var(--ink);padding:13px 11px}
.hemi .h b{display:block;font-size:17px;margin-top:10px}
.hemi .h span{display:block;font-size:13px;color:var(--ink2);margin-top:2px;line-height:1.3}
.fine{font-size:13px;color:var(--ink2);line-height:1.4;margin-top:14px}
.err{padding:56px 24px 0}
.err h2{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:28px;letter-spacing:-.03em;line-height:1.12;margin-top:18px}
.err p{color:var(--ink2);margin-top:10px;line-height:1.4}
.err ul{margin-top:16px;padding-left:18px;color:var(--ink);line-height:1.5;font-size:15px}
.handle{color:var(--ink2);font-size:18px;letter-spacing:-1px;margin-left:8px}
.minus{flex:none;width:22px;height:22px;border-radius:50%;background:#B2312B;color:#fff;display:flex;align-items:center;justify-content:center;font-weight:700;font-size:16px;line-height:1}
.stepper{display:flex;border-radius:8px;background:var(--chip);overflow:hidden}
.stepper span{width:46px;height:32px;display:flex;align-items:center;justify-content:center;font-size:20px;color:var(--ink)}
.stepper span+span{border-left:.5px solid var(--rule)}
.bignum{font-family:'Bricolage Grotesque',sans-serif;font-weight:650;font-size:44px;letter-spacing:-.03em;line-height:1}
.bignum small{font-family:-apple-system,sans-serif;font-size:17px;font-weight:400;color:var(--ink2);margin-left:6px;letter-spacing:0}
.cal{display:grid;grid-template-columns:repeat(7,1fr);gap:2px;text-align:center;font-size:15px;margin-top:8px}
.cal .dn{font-size:12px;color:var(--ink2);padding:4px 0}
.cal .dd{padding:8px 0;border-radius:50%;width:36px;height:36px;margin:0 auto;display:flex;align-items:center;justify-content:center}
.cal .dd.on{background:var(--band);color:var(--band_ink);font-weight:600}
.cal .dd.past{color:var(--ink2);opacity:.5}
.cal .dd.today{color:var(--accent);font-weight:600}
"""

XCLOSE = '<svg width="12" height="12" viewBox="0 0 12 12"><path d="M2 2l8 8M10 2l-8 8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>'
SEARCH = '<svg width="16" height="16" viewBox="0 0 24 24"><circle cx="10.5" cy="10.5" r="6.5" fill="none" stroke="currentColor" stroke-width="2.2"/><path d="M15.5 15.5L21 21" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/></svg>'
PLUS = '<svg width="22" height="22" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/></svg>'
CLOCK = '<svg width="13" height="13" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.6" fill="none" stroke="currentColor" stroke-width="1.4"/></svg>'
WARN = '<svg width="54" height="54" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5L21.5 20h-19Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M12 10v4.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="17.2" r="1.1" fill="currentColor"/></svg>'
LOCK = '<svg width="54" height="54" viewBox="0 0 24 24" aria-hidden="true"><rect x="5" y="10.5" width="14" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5" fill="none" stroke="currentColor" stroke-width="1.6"/></svg>'


def img(p, embed, cls="photo", style=""):
    z, pos = p.get("crop", (1, "50% 50%"))
    src = b.photo(p["photo"], embed)
    if z == 1:
        return f'<img class="{cls}" src="{src}" style="{style}" alt="">'
    return (f'<div class="{cls}" style="overflow:hidden;{style}"><img src="{src}" alt="" '
            f'style="width:100%;height:100%;object-fit:cover;transform:scale({z});transform-origin:{pos}"></div>')


def kind(p):
    """A scientific name in italics; "No kind chosen" isn't one."""
    return p["kind"] if p["kind"] == "No kind chosen" else f'<i>{p["kind"]}</i>'


def lobe(t):
    return (f'<svg class="lobe" viewBox="0 0 300 170" aria-hidden="true"><path d="M40 90C20 40 90 5 160 18s140 10 135 70-70 90-140 70S60 140 40 90Z" fill="{t["band"]}" opacity=".55"/></svg>')


def large(t, title, sub="", trailing=""):
    tr = f'<span style="position:absolute;right:16px;top:8px;color:var(--ink);z-index:2">{trailing}</span>' if trailing else ""
    s = f'<p class="sub">{sub}</p>' if sub else ""
    return f'{b.STATUS}<header class="nav">{lobe(t)}{tr}<h1 class="title">{title}</h1>{s}</header>'


def inline(t, back, title="", right=""):
    return (f'{b.STATUS}<div class="inline"><span class="back">{b.icon("chev", t["accent"], 22)}{back}</span>'
            f'<span class="ttl">{title}</span><span class="act-r">{right}</span></div>')


def sheet_bar(left, title, right):
    return f'<div class="bar"><span class="l">{left}</span><span class="t">{title}</span><span class="r">{right}</span></div>'


def sw(on):
    return f'<span class="sw{" on" if on else ""}" role="switch" aria-checked="{str(on).lower()}"></span>'


def glyph(kind, t):
    return b.state_glyph(kind, t)


# ---------------------------------------------------------------------------- Plants tab
def plants_list(d, t, e, ax=False):
    """A: a ruled list grouped by room, each row with its next check in words."""
    secs = []
    for room in ROOMS:
        rows = [p for p in PLANTS if p["place"] == room]
        if not rows:
            continue
        items = "".join(
            f'<div class="prow">{img(p, e)}<div class="txt" style="flex:1;min-width:0"><div class="name">{p["name"]}</div>'
            f'<small>{kind(p)}</small></div><span class="nx">{p["next"]}</span><span class="chev">›</span></div>'
            for p in rows)
        secs.append(f'<section class="sec"><h2>{room}<span class="cnt">{len(rows)}</span></h2>{items}</section>')
    return (large(t, "Plants", "7 plants in 5 rooms", PLUS) +
            f'<div class="search">{SEARCH}Search your plants</div><main>{"".join(secs)}</main>{b.tabbar("plants")}')


def plants_grid(d, t, e):
    """B: a catalogue of photographs, two to a row, the next check under each."""
    cards = "".join(
        f'<div class="card">{img(p, e, "ph" if p.get("crop") else "", "height:170px;border-radius:2px")}'
        f'<div class="nm">{p["name"]}</div><div class="pl">{p["place"]}</div>'
        f'<div class="due">{CLOCK}{p["next"]}</div></div>'
        for p in PLANTS[:6])
    return (large(t, "Plants", "7 plants in 5 rooms", PLUS) +
            f'<div class="scope"><span class="on">All</span>' + "".join(f"<span>{r}</span>" for r in ROOMS[:3]) + "</div>"
            f'<main><div class="grid">{cards}</div></main>{b.tabbar("plants")}')


def plural(n):
    return f"{n} plant" if n == 1 else f"{n} plants"


def places(d, t, e):
    rows = "".join(
        f'<div class="f"><span class="minus">−</span><span class="k" style="flex:1">{r}</span>'
        f'<span class="v">{plural(sum(1 for p in PLANTS if p["place"] == r))}</span><span class="handle">≡</span></div>'
        for r in ROOMS)
    return (inline(t, "Plants", "Rooms", "Done") +
            f'<main><div class="blk" style="padding:12px 0 0"><h4>Your rooms</h4>{rows}'
            f'<div class="plainbtn">{PLUS.replace("22", "18")} Add a room</div>'
            f'<p class="foot">Drag to reorder. A room with plants can\'t be removed until they\'re moved, archived plants included.</p></div></main>')


# ---------------------------------------------------------------------------- Add plant
def add_form(d, t, e):
    """A: one form; the kind is an optional row that opens the library search."""
    return (b.today_body(d, t, e, False) + '<div class="scrim"></div>'
            f'<div class="sheet tall">{sheet_bar("Cancel", "New plant", "Add")}'
            f'<div class="photo-pick"><div class="slot">{b.icon("camera", t["ink2"], 26)}</div><div class="opts"><span>Take a photo</span><span>Choose from your library</span></div></div>'
            f'<div class="f"><input value="Herb pothos" aria-label="Name"></div>'
            f'<div class="f"><span class="k">Room</span><span class="v link">Kitchen ›</span></div>'
            f'<div class="f"><span class="k">Kind</span><span class="v link"><i>Epipremnum aureum</i> ›</span></div>'
            f'<div class="blk" style="padding:20px 0 0"><h4>Starting care</h4>'
            f'<div class="f"><span class="k">First check</span><span class="v">Today, a first look</span></div>'
            f'<div class="f"><span class="k">Then</span><span class="v">3 to 5 days after watering</span></div>'
            f'<div class="f"><span class="k">Light</span><span class="v">Medium</span></div>'
            f'<p class="foot">From umbel\'s care library, labelled a first guess. umbel learns this plant\'s rhythm from your checks.</p></div></div>')


def add_search(d, t, e):
    """B: search first. Every kind that matches is offered; nothing is picked for you."""
    matches = [
        ("Epipremnum aureum", "Devil's ivy · golden pothos", "Toxic to cats and dogs", True),
        ("Hedera helix", "English ivy", "Toxic to cats and dogs", False),
        ("Senecio macroglossus", "Natal ivy, wax vine", "Not known", False),
    ]
    rows = "".join(
        f'<div class="match{" sel" if sel else ""}"><div class="an">{a}</div><div class="mn">{m}</div>'
        f'<div class="tox">{b.icon("paw", t["ink2"], 13)}{x}</div></div>'
        for a, m, x, sel in matches)
    return (b.today_body(d, t, e, False) + '<div class="scrim"></div>'
            f'<div class="sheet tall">{sheet_bar("Cancel", "New plant", "Next")}'
            f'<div class="search" style="margin:6px 0 4px">{SEARCH}<b>ivy</b></div>'
            f'<p class="optlabel">3 kinds match "ivy". Choose one, or add without a kind.</p>{rows}'
            f'<div class="plainbtn">Add without a kind</div>'
            f'<p class="foot" style="font-size:13px;color:var(--ink2)">Names from World Flora Online. Care values written by umbel from the sources shown on each plant.</p></div>')


def edit_move(d, t, e):
    """Moving a plant asks whether its light changed (spec FR-002); Yes is selected."""
    p = PLANTS[3]
    return (inline(t, "Monstera", "Edit", "Save") +
            f'<main><div class="photo-pick" style="padding:14px 0">{img(p, e, "photo", "width:72px;height:72px")}<div class="opts"><span>Change photo</span></div></div>'
            f'<div class="f"><input value="Monstera" aria-label="Name"></div>'
            f'<div class="f"><span class="k">Room</span><span class="v link">Bedroom ›</span></div>'
            f'<div class="f"><span class="k">Kind</span><span class="v link"><i>Monstera deliciosa</i> ›</span></div>'
            f'<div class="f"><span class="k">Notes</span><span class="v">From Ana, 2025</span></div>'
            f'<div class="blk" style="padding:24px 0 0"><h4>Archive or delete</h4>'
            f'<div class="f"><span class="k" style="color:var(--accent)">Archive</span><span class="v">Keeps its history</span></div>'
            f'<div class="f"><span class="k" style="color:#B2312B">Delete</span><span class="v">Asks first</span></div></div></main>'
            '<div class="scrim"></div><div class="dialog"><div class="grp">'
            '<div class="hd"><b>Living room → Bedroom</b>Did its light change? If so, umbel checks it sooner until it learns the new rhythm.</div>'
            '<div class="o" style="font-weight:600">Yes, the light changed</div><div class="o">No, same light</div></div>'
            '<div class="cancel">Cancel</div></div>')


# ---------------------------------------------------------------------------- care details, log, photos
def care_details(d, t, e):
    p = PLANTS[3]
    vals = [
        ("Light", "Medium", "Bright, indirect; Iowa State Extension", "lib"),
        ("Let it dry", "Half the pot", "You changed this from “top 5 cm”", "yours"),
        ("Checks", "About every 6 days", "Learned from 4 checks, within 3 to 9", "lib"),
        ("After “still damp”", "2 to 3 days", "NC State Extension profile", "lib"),
    ]
    rows = "".join(
        f'<div class="f"><span class="k">{k}<span class="sv">{s}</span></span><span class="v">{v}'
        f'{"<span class=yours>Yours</span>" if who == "yours" else "<span class=lib>Library</span>"}</span></div>'
        for k, v, s, who in vals)
    tox = [
        ("Cats", "Toxic", "Leaves and stems. Calcium oxalate crystals: drooling, mouth irritation, vomiting."),
        ("Dogs", "Toxic", "Leaves and stems. The same irritation as in cats."),
        ("People", "Irritant", "Leaves and sap. Mouth and skin irritation."),
    ]
    trows = "".join(f'<div class="tox-row"><div class="who"><span>{w}</span><span class="st">{s}</span></div><p>{x}</p></div>' for w, s, x in tox)
    return (inline(t, "Monstera", "Care details", "Edit") +
            f'<main><div class="blk" style="padding-top:12px"><h4>Watering</h4>{rows}</div>'
            f'<div class="blk"><h4>Seasons</h4>'
            f'<div class="f"><span class="k">Adjust for the seasons<span class="sv">Checks a little later in winter</span></span>{sw(True)}</div>'
            f'<div class="f"><span class="k">Feeding<span class="sv">Every 21 days while it grows</span></span>{sw(True)}</div>'
            f'<div class="f"><span class="k">Now</span><span class="v">Feeding paused while it rests</span></div></div>'
            f'<div class="blk"><h4>Toxicity</h4>{trows}'
            f'<div class="callout"><b>Think a pet or person ate some?</b>Call a vet or a poison service now; don\'t wait for symptoms. This is not medical advice.<span class="link">Find a poison service ›</span></div></div>'
            f'<div class="blk"><h4>Sources</h4>'
            f'<div class="src"><b>Watering.</b> University of Maryland Extension; NC State Extension. Consensus.</div>'
            f'<div class="src"><b>Toxicity.</b> ASPCA; Poison Control. Strong.</div>'
            f'<div class="src">Reviewed 29 December 2026 · umbel care library, CC0</div></div></main>')


def care_log(d, t, e):
    log = [
        ("Today", "Note", "New leaf unfurling", False),
        ("Sun 27 Dec", "Checked · still damp", "Next check Thursday", False),
        ("Wed 23 Dec", "Checked · dry enough", "", False),
        ("Wed 23 Dec", "Watered", "", False),
        ("Tue 22 Dec", "Watered", "Corrected: it was the 23rd", True),
        ("Mon 21 Dec", "Checked · still damp", "", False),
        ("Fri 18 Dec", "Snoozed to Saturday", "", False),
        ("Thu 17 Dec", "Watered · fed, half strength", "", False),
        ("Mon 14 Dec", "Moved to the Living room", "Light changed: checking sooner", False),
    ]
    rows = "".join(
        f'<div class="logi{" withdrawn" if w else ""}"><span class="d">{a}</span><span class="e"><span>{b_}</span>'
        f'{f"<small>{c}</small>" if c else ""}</span></div>'
        for a, b_, c, w in log)
    return (inline(t, "Monstera", "Care log", "") +
            f'<main><div class="blk" style="padding:12px 0 0"><h4>Newest first</h4>{rows}'
            f'<p class="foot">Swipe an entry to correct or remove it. The original stays, marked as corrected, and the schedule follows the change.</p></div></main>')


def photos(d, t, e):
    p = PLANTS[3]
    crops = [(1, "50% 50%"), (1.25, "45% 55%"), (1.5, "40% 60%"), (1.8, "40% 70%"), (2.2, "55% 75%"), (2.6, "55% 80%")]
    def cell(z, pos, cap=""):
        c = f"<em>{cap}</em>" if cap else ""
        return f'<div class="c"><img src="{b.photo(p["photo"], e)}" style="transform:scale({z});transform-origin:{pos}" alt="">{c}</div>'
    dec = "".join(cell(z, pos, cap) for (z, pos), cap in zip(crops[:4], ["New leaf", "", "", ""]))
    nov = "".join(cell(z, pos) for z, pos in crops[3:6])
    return (inline(t, "Monstera", "Photos", PLUS.replace("22", "20")) +
            f'<main style="padding-top:4px"><div class="month">December<span>4 photos</span></div><div class="pgrid">{dec}</div>'
            f'<div class="month">November<span>3 photos</span></div><div class="pgrid">{nov}</div>'
            f'<p class="fine">Photos stay in umbel\'s encrypted library. Their location and camera details are removed when you add them.</p></main>')


# ---------------------------------------------------------------------------- sheets and menus
def feed_sheet(d, t, e):
    return (b.today_body(d, t, e, False) + '<div class="scrim"></div>'
            f'<div class="sheet"><div class="grab"></div><span class="close" aria-label="Close">{XCLOSE}</span>'
            f'<h3>Feed the Monstera</h3><p class="q">Every 21 days while it grows. Paused in its rest.</p>'
            f'<p class="optlabel">What did you use?</p>'
            f'<div class="opt on">Liquid feed <small>Mixed into water</small></div>'
            f'<div class="opt">Slow-release <small>Granules or sticks</small></div>'
            f'<p class="optlabel">How strong?</p>'
            f'<div class="seg" style="justify-content:space-between"><span class="on">Half</span><span>Quarter</span><span>As the label says</span></div>'
            f'<div class="wide primary">Done</div></div>')


def snooze(d, t, e):
    return (b.today_body(d, t, e, False) + '<div class="scrim"></div><div class="dialog"><div class="grp">'
            '<div class="hd"><b>Snooze the Calathea</b>Its rhythm doesn\'t change. umbel just asks again later.</div>'
            '<div class="o">Tomorrow</div><div class="o">In 2 days, Thursday</div><div class="o">Choose a day…</div></div>'
            '<div class="cancel">Cancel</div></div>')


def pin_sheet(d, t, e):
    return (b.plant_body(d, t, e) + '<div class="scrim"></div>'
            f'<div class="sheet"><div class="grab"></div>{sheet_bar("Cancel", "Pin a schedule", "Pin")}'
            f'<p class="q" style="margin-top:4px">A pinned schedule never changes. umbel stops learning this plant\'s rhythm until you unpin it.</p>'
            f'<div style="display:flex;align-items:center;justify-content:space-between;margin-top:18px"><div class="bignum">7<small>days</small></div>'
            f'<div class="stepper"><span>−</span><span>+</span></div></div>'
            f'<div class="f" style="margin-top:10px"><span class="k">Counting from</span><span class="v">Last watered, 23 Dec</span></div>'
            f'<div class="f"><span class="k">Next check</span><span class="v">Wednesday 30 December</span></div></div>')


def plant_menu(d, t, e):
    return (b.plant_body(d, t, e) + '<div class="scrim" style="background:rgba(0,0,0,.12)"></div>'
            '<div class="menu"><div>Edit<span></span></div><div>Care details</div><div>Pin a schedule…</div>'
            '<div class="sep"></div><div class="hd">Record a change</div><div class="sub">Moved</div><div class="sub">Repotted</div><div class="sub">New light</div>'
            '<div class="sep"></div><div>Archive</div><div class="danger">Delete…</div></div>')


# ---------------------------------------------------------------------------- settings, first launch, empty, errors
def settings(d, t, e):
    return (inline(t, "Plants", "Settings", "") +
            f'<main><div class="blk" style="padding-top:12px"><h4>Where your plants are</h4>'
            f'<div class="f"><span class="k">Hemisphere</span><div class="seg"><span class="on">North</span><span>South</span></div></div>'
            f'<p class="foot">Sets when winter is, for the seasons. umbel never asks for your location.</p></div>'
            f'<div class="blk"><h4>Reminder</h4>'
            f'<div class="f"><span class="k">Daily reminder</span>{sw(True)}</div>'
            f'<div class="f"><span class="k">Time</span><span class="v link">9:00</span></div>'
            f'<p class="foot">At most one a day, only when something needs a check. It says how many plants, never their names.</p></div>'
            f'<div class="blk"><h4>Your data</h4>'
            f'<div class="f"><span class="k">Stored</span><span class="v">On this iPhone, encrypted</span></div>'
            f'<div class="f"><span class="k">Export and backup</span><span class="v">Coming in 1.0</span></div></div>'
            f'<div class="blk"><h4>About</h4>'
            f'<div class="f"><span class="k">umbel</span><span class="v">0.1.0 alpha</span></div>'
            f'<div class="f"><span class="k">Free and open source</span><span class="v link">AGPL-3.0 ›</span></div>'
            f'<div class="f"><span class="k">Care library</span><span class="v link">Sources and licence ›</span></div></div></main>')


def first_launch(d, t, e):
    globe_n = '<svg width="44" height="44" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" fill="none" stroke="var(--ink)" stroke-width="1.4"/><path d="M3 12h18" stroke="var(--ink2)" stroke-width="1"/><path d="M5 7.5h14A9 9 0 0 0 12 3a9 9 0 0 0-7 4.5Z" fill="var(--band)"/></svg>'
    globe_s = '<svg width="44" height="44" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" fill="none" stroke="var(--ink)" stroke-width="1.4"/><path d="M3 12h18" stroke="var(--ink2)" stroke-width="1"/><path d="M5 16.5h14A9 9 0 0 1 12 21a9 9 0 0 1-7-4.5Z" fill="var(--band)"/></svg>'
    return (f'{b.STATUS}<header class="nav" style="padding-top:30px">{lobe(t)}</header>'
            f'<main><div class="hero-msg" style="padding-top:20px"><h2>Where are your plants?</h2>'
            f'<p>umbel shifts its checks a little with the seasons. Choose your half of the world so it knows when winter is.</p>'
            f'<div class="hemi"><div class="h on">{globe_n}<b>Northern</b><span>Winter in December</span></div>'
            f'<div class="h">{globe_s}<b>Southern</b><span>Winter in June</span></div></div>'
            f'<p class="fine">umbel never asks for your location, and nothing leaves this iPhone. You can change this in Settings.</p>'
            f'<div class="wide primary" style="margin-top:28px">Continue</div></div></main>')


def empty_today(d, t, e):
    return (large(t, "Today", TODAY) +
            f'<main><div class="hero-msg" style="text-align:center;padding-top:70px">'
            f'<svg width="64" height="40" viewBox="0 0 300 170" aria-hidden="true"><path d="M40 90C20 40 90 5 160 18s140 10 135 70-70 90-140 70S60 140 40 90Z" fill="{t["band"]}"/></svg>'
            f'<h2 style="font-size:26px;margin-top:14px">Add your first plant</h2>'
            f'<p>Give it a name; a photo, a room and its kind are optional. umbel takes a first look today and learns its rhythm from there.</p>'
            f'<div class="wide primary">Add a plant</div></div></main>{b.tabbar()}')


def error_repair(d, t, e):
    return (f'{b.STATUS}<main><div class="err"><span style="color:var(--ink)">{WARN}</span>'
            f'<h2>umbel stopped in the middle of saving</h2>'
            f'<p>Your plants are still there. umbel can finish repairing the last change, which takes a moment.</p>'
            f'<div class="wide primary" style="margin-top:28px">Repair and open</div>'
            f'<div class="wide secondary" style="margin-top:10px">Not now</div>'
            f'<p class="fine">Nothing is deleted or replaced. Repairing needs this iPhone\'s key for your plants, which it has.</p></div></main>')


def error_damaged(d, t, e):
    return (f'{b.STATUS}<main><div class="err"><span style="color:var(--ink)">{LOCK}</span>'
            f'<h2>umbel can\'t open your plants</h2>'
            f'<p>The library on this iPhone doesn\'t open with its key, or it\'s damaged. umbel won\'t replace it with an empty one.</p>'
            f'<ul><li>Restart your iPhone and open umbel again.</li><li>Keep umbel installed: deleting it removes the key.</li><li>Backups and restore arrive in umbel 1.0.</li></ul>'
            f'<div class="wide secondary" style="margin-top:28px">Try again</div>'
            f'<p class="fine">Error: wrong key or damaged. Your library is kept exactly as it is.</p></div></main>')


def storage_full(d, t, e):
    return (b.today_body(d, t, e, False) + '<div class="scrim"></div>'
            '<div class="alert"><div class="in"><h3>Couldn\'t save</h3><p>Your iPhone\'s storage is full, so the check-in wasn\'t recorded. Nothing changed. Free some space and try again.</p></div>'
            '<div class="ab b">OK</div></div>')


def choose_day(d, t, e):
    days = ["M", "T", "W", "T", "F", "S", "S"]
    cells = "".join(f'<div class="dn">{x}</div>' for x in days)
    cells += "".join('<div class="dd"></div>' for _ in range(1))
    for n in range(1, 32):
        cls = "past" if n < 29 else ("today" if n == 29 else ("on" if n == 31 else ""))
        cells += f'<div class="dd {cls}">{n}</div>'
    return (b.today_body(d, t, e, False) + '<div class="scrim"></div>'
            f'<div class="sheet"><div class="grab"></div>{sheet_bar("Cancel", "Snooze until", "Snooze")}'
            f'<p class="q" style="margin-top:2px">The Calathea comes back to Today that morning.</p>'
            f'<div style="font-weight:600;margin-top:10px">December 2026</div><div class="cal">{cells}</div></div>')


SCREENS = {
    "plants-a": (844, plants_list),
    "plants-b": (844, plants_grid),
    "plants-a-ax": (1500, lambda d, t, e: plants_list(d, t, e, True)),
    "rooms": (844, places),
    "add-a": (844, add_form),
    "add-b": (844, add_search),
    "edit-move": (844, edit_move),
    "care-details": (1500, care_details),
    "care-log": (844, care_log),
    "photos": (844, photos),
    "feed": (844, feed_sheet),
    "snooze": (844, snooze),
    "snooze-day": (844, choose_day),
    "plant-menu": (844, plant_menu),
    "pin": (844, pin_sheet),
    "settings": (1100, settings),
    "first-launch": (844, first_launch),
    "empty-today": (844, empty_today),
    "error-repair": (844, error_repair),
    "error-damaged": (844, error_damaged),
    "storage-full": (844, storage_full),
}
THEMES_FOR = {"plants-a": ("light", "dark"), "care-details": ("light", "dark"), "settings": ("light", "dark")}


def page(screen, theme):
    h, body = SCREENS[screen]
    spec = b.DIRECTIONS[D]
    t = spec[theme]
    ax = screen.endswith("-ax")
    fonts = f'<link href="https://fonts.googleapis.com/css2?{spec["fonts"]}&display=block" rel="stylesheet">'
    return (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>umbel · {screen} · {theme}</title>{fonts}'
            f'<style>:root{{{b.var_css(t)};--s:{1.94 if ax else 1}}}{b.BASE_CSS.replace("__H__", str(h))}{spec["css"]}{CSS}</style></head>'
            f'<body class="{D} {"ax" if ax else ""}">{body(D, t, False)}</body></html>\n')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-png", action="store_true")
    ap.add_argument("--only", nargs="*")
    args = ap.parse_args()
    html_dir, png_dir = b.HERE / "html", b.HERE / "img"
    for screen, (h, _) in SCREENS.items():
        if args.only and screen not in args.only:
            continue
        for theme in THEMES_FOR.get(screen, ("light",)):
            name = f"batch-{screen}-{theme}"
            hp = html_dir / f"{name}.html"
            hp.write_text(page(screen, theme))
            if not args.no_png:
                b.render(hp, png_dir / f"{name}.webp", h)
                print(name, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
