---
name: umbel
description: Care for your house plants and garden. Free and open source.
colors:
  paper: "#FFFCF0"
  ink: "#282726"
  ink-secondary: "#5C5A54"
  rule: "#E3DCC6"
  leaf: "#8FB573"
  leaf-dark: "#4F6B3B"
  leaf-tint: "#EEF1E2"
  ember: "#AF3029"
  night: "#1C1B1A"
  night-ink: "#EDEBE3"
  night-ink-secondary: "#A8A59D"
  night-rule: "#33322F"
  night-leaf-fill: "#4F6B3B"
  night-leaf-tint: "#2C3326"
  ember-bright: "#D14D41"
typography:
  display:
    fontFamily: "Bricolage Grotesque, -apple-system, sans-serif"
    fontSize: "40px"
    fontWeight: 650
    lineHeight: 1.05
    letterSpacing: "-0.04em"
  plant-name:
    fontFamily: "Bricolage Grotesque, -apple-system, sans-serif"
    fontSize: "36px"
    fontWeight: 650
    lineHeight: 1.05
    letterSpacing: "-0.04em"
  heading:
    fontFamily: "Bricolage Grotesque, -apple-system, sans-serif"
    fontSize: "15px"
    fontWeight: 650
    lineHeight: 1.3
    letterSpacing: "0em"
  spec:
    fontFamily: "Bricolage Grotesque, -apple-system, sans-serif"
    fontSize: "22px"
    fontWeight: 600
    lineHeight: 1.1
    letterSpacing: "-0.03em"
  body:
    fontFamily: "-apple-system, SF Pro Text, sans-serif"
    fontSize: "17px"
    fontWeight: 400
    lineHeight: 1.29
    letterSpacing: "0em"
  secondary:
    fontFamily: "-apple-system, SF Pro Text, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.3
    letterSpacing: "0em"
rounded:
  hairline: "2px"
  button: "4px"
  sheet: "16px"
  pill: "999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "26px"
  xl: "32px"
components:
  button-primary:
    backgroundColor: "{colors.leaf}"
    textColor: "{colors.ink}"
    rounded: "{rounded.button}"
    height: "48px"
  button-secondary:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.button}"
    height: "48px"
  check-in-choice:
    backgroundColor: "{colors.leaf-tint}"
    textColor: "{colors.ink}"
    rounded: "12px"
    height: "52px"
  toxicity-pill:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.hairline}"
    padding: "5px 11px"
---

# Design System: umbel

Chosen on 2026-12-29 for [#8](https://github.com/kafkade/umbel/issues/8): **The Garden
Catalogue**. Mockups and their generator are in [docs/design/](docs/design/README.md).
The brand (mark, tile, wordmark) is in [brand/brand-guidelines.md](brand/brand-guidelines.md);
this file covers the app's interface.

## Overview

**Creative North Star: "The Garden Catalogue"** A plant set like a precise tool in a well-made catalogue, on the paper of a garden guide
map. The layout is spare and exact: hairline rulers, spec numerals, ruled sections, the
plant photo set in white space. The warmth comes from the map: a paper ground, one leaf
lobe under the title, leaf markers on headings, and a grotesk with a little character.
Calm enough for a morning glance, exact enough to trust.

It is a native iOS app first: the layout, navigation and controls are the platform's
(large titles, lists, swipe actions, sheets, a tab bar). The world lends type, palette,
density and one signature mark, the ruler, and never replaces a native control.

**Key Characteristics:**

- Paper ground, ink type, Leaf only as a fill.
- The ruler on every row: time since watering against the check window.
- Bricolage Grotesque for display roles; SF for everything else.
- Hairlines and 2-pt rules, no shadows on content, no card stacks.
- State in shape and words, never colour alone.

## Colors

Restrained: paper and ink carry the screen; Leaf fills the few things worth pressing or
noticing; ember marks a symptom and nothing else.

### Primary

- **Leaf** `#8FB573`: the primary button fill (Check in, Dry enough), the leaf lobe under
  the title, the heading markers. Always with ink on it (6.4 : 1).
- **Dark leaf** `#4F6B3B`: the check window on the ruler, links, the selected tab (5.8 : 1
  on paper).

### Neutral

- **Paper** `#FFFCF0` ground, **ink** `#282726` text and the ruler's stroke, **secondary
  ink** `#5C5A54` (6.7 : 1), **rule** `#E3DCC6` hairlines, **leaf tint** `#EEF1E2` for
  check-in choices.
- Dark: **night** `#1C1B1A` ground, ink `#EDEBE3`, secondary `#A8A59D`, rule `#33322F`,
  Leaf fills become `#4F6B3B` with light text (5.0 : 1), strokes and links become Leaf.

### Signal

- **Ember** `#AF3029` (dark: `#D14D41`): the symptom dot only. Graphic, never text.

### Named Rules

**The Leaf Is a Fill Rule.** Leaf on paper is 2.3 : 1, so it is never text, a thin
stroke or an icon on paper; put ink on Leaf instead.

**The One Signal Rule.** Ember means "something was noticed on this plant". It never
decorates, and overdue is never red.

## Typography

**Bricolage Grotesque** (SIL Open Font License, bundled) for the large title (650, about
40 pt, −0.04em), the plant name, section headings (650, 15 pt) and the spec numerals
(600, 22 pt). In the app every display role is set at SemiBold (600), the nearest
weight SwiftUI offers to 650, so the system can scale it with Dynamic Type. **SF Pro** for body, reasons, controls and everything else, using the system
text styles so Dynamic Type works; display roles scale with it too.

### Hierarchy

Large title → section heading with its leaf marker → plant name (17 pt semibold, SF) →
reason (15 pt, secondary ink) → spec numeral on the right.

### Named Rules

**The Two Voices Rule.** Bricolage speaks in titles, headings and numbers; SF does all
the reading and every control.

## Layout

Native iOS: a large title collapsing on scroll, `List` sections (Due, Earlier, Done
today), a tab bar (Today, Plants), sheets for the check-in. 16-pt side margins; rows at
least 68 pt with a 48-pt photo; 26 pt above each section heading. The plant page sets its
photo inset by 32 pt with white space around it, then ruled blocks: next check, drying
rhythm, photos, care log, care details. At accessibility text sizes the row stacks and
the ruler moves below the text.

The Plants tab is a catalogue: photos two to a row (one at accessibility sizes), each
with the name in Bricolage, the room, and the next check under a hairline; room filters
as chips above. Adding a plant starts with a search of the care library; every matching
kind is offered with its accepted name, and "Add without a kind" is always there. Settings
and care details are ruled blocks with leaf markers, not grouped cards; values from the
library and the person's own carry "Library" and "Yours" tags.

## Elevation & Depth

Flat. Content has no shadows; hierarchy comes from rules and space. Only system layers
lift: the check-in sheet (system shadow), the tab bar (system material).

## Shapes

Near-square: 2-pt corners on photos and pills, 4-pt on buttons, 12 pt on check-in
choices, the system's 16 pt on sheets. The leaf lobe is the one organic shape, under the
title and as the heading marker.

## Components

### Buttons

Primary: Leaf fill, ink label, 4-pt corners, 48 pt tall. Secondary: transparent with a
1-pt ink outline. Icons are SF Symbols.

### Check-in choices

Full-width 52-pt rows on leaf tint: *Dry enough → Water now* (primary, Leaf),
*Still damp → Check again …*, *Not sure → Check tomorrow*; optional symptom chips below
(1-pt rule outline, pill).

### Navigation

System tab bar and navigation bar; the selected tab and back button in dark leaf.

### The ruler (signature component)

On every Today row: day ticks (a longer tick every five days), one ink stroke from the
last watering to now, the expected check window under it in dark leaf (dashed and lighter
for a first guess), an ember dot at now for a symptom, and the interval above it as a spec
numeral ("6 d"). Hidden from VoiceOver; the row's label says it in words.

### The drying rhythm

On the plant page: waterings as filled ink marks, "still damp" checks as hollow marks,
the expected windows as Leaf bands, today as a line, with the note "A sketch of your
checks, not a measurement". Swift Charts.

## Do's and Don'ts

<!-- The canonical DESIGN.md headings end in a colon. -->
<!-- markdownlint-disable MD026 -->
### Do:

- Do say *check*, not *water*, in reminders and reasons.
- Do put ink on Leaf, and keep Leaf to fills.
- Do pair every state with a shape and words.
- Do use native controls, SF Symbols and system text styles.

### Don't:

- Don't use Leaf for text, thin lines or icons on paper.
- Don't use ember for anything but a symptom; don't make overdue red.
- Don't add streaks, badges counting up, shadows on content, or card stacks.
- Don't draw the drying rhythm as if it were measured.
<!-- markdownlint-enable MD026 -->
