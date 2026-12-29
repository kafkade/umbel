# umbel — Brand Guidelines

umbel is a kafkade app. It shares the kafkade app system with its siblings
[brega](https://github.com/kafkade/brega/blob/main/brand/brand-guidelines.md),
[toku](https://github.com/kafkade/toku/blob/main/brand/brand-guidelines.md),
[fond](https://github.com/kafkade/fond/blob/main/brand/brand-guidelines.md),
[ldgr](https://github.com/kafkade/ldgr/blob/main/brand/brand-guidelines.md),
[rook](https://github.com/kafkade/rook/blob/main/brand/brand-guidelines.md),
[kento](https://github.com/kafkade/kento/blob/main/brand/brand-guidelines.md),
[cork](https://github.com/kafkade/cork/blob/main/brand/brand-guidelines.md),
[kora](https://github.com/kafkade/kora/blob/main/brand/brand-guidelines.md) and
[beret](https://github.com/kafkade/beret/blob/main/brand/brand-guidelines.md): Space
Grotesk and IBM Plex, a mark on the rounded tile, and the ember dot as the family
signature. Each app owns one colour; umbel's is leaf. The family rules are in
[kafkade/brand](https://github.com/kafkade/brand/blob/main/docs/app-system.md).

Open [preview.html](preview.html) in a browser to see every variation side by side.

## The mark

The uneven umbel. An umbel is a flower head whose stalks fan out from one point; here
each stalk is something you tend, and the ember dot is the newest bud.

- **The stalks:** three, in the family's 96-unit stroke with round caps, rising from one
  point at (500, 796). The left and right stalks curve out to heads of different sizes,
  radius 86 at (275, 500) and radius 68 at (760, 560). The unevenness is the point: a
  living plant, not a diagram.
- **The dot** (radius 100) at (550, 310) is the third and newest head. The middle stalk
  stops at a clearing of radius 156, the family's 56-unit gap, cut as real geometry
  rather than painted over. Ember is 2.75 : 1 on leaf, so the dot sits bare, with no
  ring.
- The mark fits the 180–844 bounds of the 1024 grid. It comes from concept "12b, Uneven,
  bare"; the final geometry raised the base to fit the bounds and widened the gap round
  the dot to the family's 56 units.

## Name

- Always lowercase: **umbel**, including the wordmark, the app's display name, and the
  start of a sentence.
- The endorsement line is **by kafkade**, set in IBM Plex Mono.
- On the web and in the README, pair it with what it does: "umbel — care for your house
  plants and garden". The tagline is "Care for your house plants and garden. Free and
  open source."

## Colour

| Name | Hex | Role |
| --- | --- | --- |
| Leaf | `#8FB573` | Light tile, and the glyph on the dark tile. umbel's own colour. |
| Ink | `#282726` | The glyph on leaf. |
| Ember | `#AF3029` | The dot on leaf, and in lockups on paper. |
| Ember, bright | `#D14D41` | The dot on night. |
| Night | `#1C1B1A` | Dark tile; wordmark on light backgrounds. |
| Paper | `#FFFCF0` | Ground; wordmark on dark backgrounds. |

Ink on leaf is 6.4 : 1 and ember on leaf 2.75 : 1, above the family's 2.5 : 1 for a bare
dot (bright ember would be 1.9 : 1, so the light icon keeps ember). Paper on leaf would
be only 2.3 : 1, which is why umbel's glyph is ink.

**Dark appearance: leaf on night (7.4 : 1)**, with the bright ember dot (4.0 : 1).

Leaf is a custom green, not a Flexoki colour. It is lighter than fond's olive and kora's
teal; its nearest siblings are cork's stone (OKLab ΔE 10.0) and brega's yellow (10.4),
both of which it differs from in hue. Figures come from `tools/contrast.py` in
kafkade/brand; every app's tile colour and measured contrast are in the
[colour registry](https://github.com/kafkade/brand/blob/main/docs/colour-registry.md).

## Typography

- **Wordmark:** Space Grotesk SemiBold, outlined in the SVGs so it renders without the
  font installed.
- **Display:** Space Grotesk. **Body:** IBM Plex Sans. **Labels and code:** IBM Plex Mono.
- In the app, use the platform system fonts for interface text and keep the brand faces
  for marketing surfaces.

## Variations

| Use | File |
| --- | --- |
| App icon, light (default) | `assets/umbel-icon-light.svg` |
| App icon, dark | `assets/umbel-icon-dark.svg` |
| App icon, tinted | `assets/umbel-icon-tinted.svg` |
| App icon, dimensional finish (marketing only) | `assets/umbel-icon-dimensional.svg` |
| Single-colour glyph (templates, favicons on busy backgrounds) | `assets/umbel-glyph.svg` |
| Wordmark only | `assets/umbel-wordmark.svg` |
| Horizontal lockup, light / dark backgrounds | `assets/umbel-lockup-horizontal-paper.svg`, `assets/umbel-lockup-horizontal-night.svg` |
| Horizontal lockup, on leaf | `assets/umbel-lockup-horizontal-leaf.svg` |
| Stacked lockup, light / dark | `assets/umbel-lockup-stacked-paper.svg`, `assets/umbel-lockup-stacked-night.svg` |
| GitHub social preview | `social/banner-github-1280x640.png` (upload in repository settings) |

`umbel-icon-*.svg` include the rounded tile and are for documents, websites, and
presentations. Use the full-bleed sources below for the real app icon.

## App icon

`assets/app-icon/` holds full-bleed squares with no rounded corners and no transparency;
iOS, iPadOS, watchOS and macOS apply the mask:

- `umbel-appicon-{light,dark,tinted}-1024.svg` and `.png`: one 1024×1024 image per
  appearance.
- `layers/stalks.svg` and `layers/dot.svg`: separate foreground layers for Icon Composer
  (`.icon`), with leaf `#8FB573` as the background fill. Let the system add the Liquid
  Glass highlights; don't bake shadows or gradients into the layers.
- Tinted is drawn by the system from luminance, so the dot stays the brightest element.

## Clear space and minimum size

- Keep at least one dot diameter clear around the icon and around any lockup.
- The icon holds down to 16 px, where the heads merge into the stalks and the mark reads
  as a sprig and a dot. Below 24 px in a lockup, drop "by kafkade".

## Don't

- Ring the dot, put it on a paper seat, or recolour it.
- Join the middle stalk to the dot, or narrow the clearing round it.
- Even out the stalks or the heads: the umbel is uneven on purpose.
- Use paper for the glyph on leaf; it fails contrast.
- Use another app's tile: brega's yellow, toku's havana, fond's olive, ldgr's navy,
  rook's blue, kento's sumi, cork's stone, kora's teal or beret's velvet.
- Set the wordmark in another typeface, in capitals, or with a capital U.
- Stretch, rotate, outline, or add effects to any asset.

## Rollout

Still to do ([#28](https://github.com/kafkade/umbel/issues/28)): the app icon in the
asset catalog when the Xcode project exists ([#18](https://github.com/kafkade/umbel/issues/18)),
the lowercase display name, the social preview upload in repository settings, umbel and
leaf in the kafkade/brand registry and app system, archiving the concept rounds in
`kafkade/brand`, leaf in kafkade.com's colour table, and the website in
[kafkade/app-sites](https://github.com/kafkade/app-sites). Rules shared by every kafkade
app live in [kafkade/brand](https://github.com/kafkade/brand).

## Regenerating

Every SVG, `preview.html`, and `fonts/` are generated by [build.py](build.py). It holds
umbel's mark, colours, and copy; the tile, wordmark, lockups, app icons, banner, and
preview come from the shared
[`kafkade_brand`](https://github.com/kafkade/brand/tree/main/kafkade_brand) generator,
pinned by commit in `requirements.txt`. Edit `build.py` rather than the outputs, then run
from the repository root:

```sh
python3 -m venv /tmp/umbel-brand
/tmp/umbel-brand/bin/pip install -r brand/requirements.txt
/tmp/umbel-brand/bin/python brand/build.py
```

Two runs produce identical files. Export the PNGs from the SVGs at their native size
with `rsvg-convert` (librsvg):

```sh
cd brand
for m in light dark tinted; do
  rsvg-convert -w 1024 -h 1024 -b "#000000" \
    "assets/app-icon/umbel-appicon-$m-1024.svg" -o "assets/app-icon/umbel-appicon-$m-1024.png"
done
rsvg-convert -w 1280 -h 640 social/banner-github-1280x640.svg -o social/banner-github-1280x640.png
```

Check each PNG has no alpha channel (`sips -g hasAlpha <file>`) before adding it to an
asset catalog.

## Licensing

- The umbel name, mark, wordmark, lockups and app icon identify kafkade's app. They
  aren't part of the code's licence (AGPL-3.0-only, see [`LICENSE`](../LICENSE)); the
  [names policy](../TRADEMARKS.md) says how they may be used.
- The fonts in `fonts/` are distributed under the SIL Open Font License 1.1
  (`fonts/OFL-*.txt`).
