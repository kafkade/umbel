# Design: Today and the plant page

Mockups for [#8](https://github.com/kafkade/umbel/issues/8). **Chosen by the maintainer on
2026-12-29: The Garden Catalogue.** The other screens of the alpha follow
[below](#the-remaining-screens-second-batch). The visual system is recorded in
[DESIGN.md](../../DESIGN.md); these mockups are the reference for spec 001
([#1](https://github.com/kafkade/umbel/issues/1)), and the build under #10 and #14.

The plants, dates and history are illustrative (see [photos/CREDITS.md](photos/CREDITS.md)).

## The Garden Catalogue

The Tool Catalogue's layout (hairline rulers with spec numerals, ruled rows, the plant
photo set in white space, outlined buttons) with the Garden Guide Map's paper ground, leaf
lobe under the title, palette and Bricolage Grotesque, and leaf lobe markers on headings.

| Today | Today, dark | Check-in | Plant page | Plant page, dark |
| --- | --- | --- | --- | --- |
| ![Today, light](mockups/img/garden-catalogue-today-light.webp) | ![Today, dark](mockups/img/garden-catalogue-today-dark.webp) | ![Check-in sheet](mockups/img/garden-catalogue-checkin-light.webp) | ![Plant page, light](mockups/img/garden-catalogue-plant-light.webp) | ![Plant page, dark](mockups/img/garden-catalogue-plant-dark.webp) |

| Undo toast | All done | Today at AX2 text size |
| --- | --- | --- |
| ![Undo toast](mockups/img/garden-catalogue-today-undo-light.webp) | ![All done](mockups/img/garden-catalogue-all-done-light.webp) | ![Today at AX2](mockups/img/garden-catalogue-today-ax2-light.webp) |

## The remaining screens (second batch)

Rendered for spec 001's task T028, in the same world, so every screen of the alpha could be
chosen together and stay cohesive. Generator: [mockups/batch.py](mockups/batch.py), which
reuses [mockups/build.py](mockups/build.py). **Chosen by the maintainer on 2026-12-29:** the
Plants tab as a catalogue of photos (over a ruled list), Add plant as a search of the
library first (over one form with the kind as an optional row), and every other screen as
shown. Identifying a plant from a photo is for a later version
([roadmap](../roadmap.md#13-the-care-library-grows)).

| Plants | Plants, dark | Plants at AX2 (one column) | Add plant: search first |
| --- | --- | --- | --- |
| ![Plants](mockups/img/batch-plants-light.webp) | ![Plants, dark](mockups/img/batch-plants-dark.webp) | ![Plants at AX2](mockups/img/batch-plants-ax-light.webp) | ![Add plant](mockups/img/batch-add-light.webp) |

### Rooms and editing

| Rooms | Edit: did its light change? |
| --- | --- |
| ![Rooms](mockups/img/batch-rooms-light.webp) | ![Edit, moved](mockups/img/batch-edit-move-light.webp) |

### The plant

| Care details | Care details, dark | Care log | Photos |
| --- | --- | --- | --- |
| ![Care details](mockups/img/batch-care-details-light.webp) | ![Care details, dark](mockups/img/batch-care-details-dark.webp) | ![Care log](mockups/img/batch-care-log-light.webp) | ![Photos](mockups/img/batch-photos-light.webp) |

| More menu | Pin a schedule | Feed (done sheet) |
| --- | --- | --- |
| ![Plant menu](mockups/img/batch-plant-menu-light.webp) | ![Pin a schedule](mockups/img/batch-pin-light.webp) | ![Feed](mockups/img/batch-feed-light.webp) |

### Today's other moments

| No plants yet | Snooze | Snooze to a day | Storage full |
| --- | --- | --- | --- |
| ![Empty Today](mockups/img/batch-empty-today-light.webp) | ![Snooze](mockups/img/batch-snooze-light.webp) | ![Snooze to a day](mockups/img/batch-snooze-day-light.webp) | ![Storage full](mockups/img/batch-storage-full-light.webp) |

### Settings, first launch and errors

| Settings | Settings, dark | First launch | Needs repair | Can't open |
| --- | --- | --- | --- | --- |
| ![Settings](mockups/img/batch-settings-light.webp) | ![Settings, dark](mockups/img/batch-settings-dark.webp) | ![First launch](mockups/img/batch-first-launch-light.webp) | ![Needs repair](mockups/img/batch-error-repair-light.webp) | ![Can't open](mockups/img/batch-error-damaged-light.webp) |

What carries over from the first batch: paper and ink, Leaf only as a fill, ruled blocks
with leaf markers in Bricolage, SF for reading and controls, native sheets, menus, alerts,
switches and segmented controls. New here: "Yours" and "Library" tags on care values, a
correction shown struck through in the log, and errors that never offer to start over.

### How it was chosen

The direction round followed the impeccable skill's new-work flow (seed
`seed:332ce1245b594531`, Operate mode). Four candidates were rendered at equal fidelity on
one layout: the Care Almanac (the roll), the Tool Catalogue (impeccable's pick), the Garden
Guide Map (a dealt challenger) and the category standard. The maintainer chose the Tool
Catalogue's layout with the Garden Guide Map's background, colour and type; the other
candidates weren't kept. The plan and the mockups were reviewed independently by Gemini 4 Neon, ending with
no blocking issues.

## Layout

**Today**: a large title and a quiet date and count; sections *Due*, *Earlier* (overdue,
neutral, never red) and *Done today*; a tab bar with Today and Plants.

Each row: a 48-pt photo, the name and place, a plain reason, and the rhythm mark. The
reason says *check*, never *water*: "Check soil: watered 6 days ago", "Check sooner:
droopy yesterday, soil was damp", "Check soil: first guess". A small state mark leads
the reason, and state is never colour alone: a ring when due, a dashed ring for a first
guess, an ember dot for a symptom, a check mark when done.

**Gestures**: swipe right (leading) to check in; swipe left (trailing) for Snooze and
Skip; tap the row for the plant page. The check-in sheet asks "How does the soil feel,
about 5 cm down?" with *Dry enough → Water now*, *Still damp → Check again Thursday*,
*Not sure → Check tomorrow*, and optional symptom chips. Every action shows a toast that
says what moved, with Undo.

**All done**: a short confirmation, the next check, and what was done today. No streaks,
counts or praise.

**Plant page**, top to bottom: photo; name, place, species and a toxicity pill; the next
check and why ("About every 6 days, learned from 4 checks"), with Check in, Photo and
Note; the drying rhythm; the photo timeline; the care log; care details (collapsed).

**The row mark** is the ruler: day ticks, one ink stroke from the last watering to now,
the expected check window under it in dark leaf (dashed for a first guess), an ember dot
for a symptom, and the interval as a spec numeral ("6 d").

**The drying rhythm** is a sketch of the person's checks, not a measurement: umbel has
no sensor. Waterings are filled marks, "still damp" checks hollow marks, the bands are
when umbel expects the soil to be dry enough, and a first guess draws its band dashed and
lighter. The chart says so in a note under it. This follows
[plant-care-science.md](../research/plant-care-science.md#what-this-means-for-umbel).

## Colour and contrast

Tokens are in [DESIGN.md](../../DESIGN.md). Ink on paper and on Leaf, secondary text on
paper and on the button fill, dark leaf for the check window, and the ember dot all pass
WCAG in light and dark (text ≥ 4.5 : 1, graphics ≥ 3 : 1). Leaf on paper is only
2.3 : 1, so Leaf is a fill under ink, never text, a thin stroke or an icon on paper.

## Accessibility contract (for the build)

- **Dynamic Type**: system text styles. At accessibility sizes the row stacks: name and
  place wrap, the reason wraps under them, and the rhythm mark moves below the text
  (see the `today-ax2` images).
- **VoiceOver**: each row is one element, for example "Monstera, living room. Check
  soil, watered 6 days ago. Usual check window today to Wednesday." Swipe actions are
  also custom actions (Check in, Snooze, Skip), and the plant page's Check in button means
  a swipe is never the only way. The rhythm mark is hidden; the chart on the plant page has a
  plain-language summary.
- **Reduce Motion**: the sheet and toast cross-fade.
- **Colour**: every state has a shape and words as well as a colour.

## SwiftUI mapping

`TabView` (Today, Plants) · `NavigationStack` with a large title · `List` with sections,
`.swipeActions(edge: .leading)` and `.trailing` · a `.sheet` with
`.presentationDetents([.medium])` for the check-in · a `Canvas` for the row mark (cheap
inside a scrolling list) · Swift Charts (`RectangleMark`, `LineMark`, `PointMark`) for
the plant page's drying rhythm · `ScrollView(.horizontal)` for the photo timeline · SF
Symbols for icons. The mockups draw simple stand-in icons; the app uses SF Symbols.

**Type.** Bricolage Grotesque (SIL Open Font License) sets the large title, section
headings, the plant name and the spec numerals; all other text is SF with Dynamic Type.
The app bundles Bricolage Grotesque for those display roles only.

## First run (spec 002)

Mockups for [#22](https://github.com/kafkade/umbel/issues/22) (spec 002, task T001), from
[mockups/first_run.py](mockups/first_run.py). **Chosen by the maintainer on 2027-01-01:**
welcome option A (text-led, with the stacked lockup), the hemisphere question with its
three states, the add-plant step with "Not now", and Today after the first plant. Option B
(photo-led) was not chosen.

| Welcome (A) | Welcome, dark | Southern suggested | Nothing suggested | Add a plant | Today |
| --- | --- | --- | --- | --- | --- |
| ![Welcome](mockups/img/first-run-welcome-a-light.webp) | ![Welcome, dark](mockups/img/first-run-welcome-a-dark.webp) | ![Southern suggested](mockups/img/first-run-hemisphere-south-light.webp) | ![Nothing suggested](mockups/img/first-run-hemisphere-none-light.webp) | ![Add a plant](mockups/img/first-run-add-plant-light.webp) | ![Today](mockups/img/first-run-today-light.webp) |

Every screen in light and dark: [first-run-sheet.webp](mockups/img/first-run-sheet.webp);
at AX5: [first-run-sheet-ax5.webp](mockups/img/first-run-sheet-ax5.webp).

The words, as chosen:

- **Welcome**: "umbel helps you look after your house plants. It learns each one's rhythm
  from what you notice." Button: "Get started".
- **Privacy promise**: "No account needed: your plants are encrypted on your device and
  never sold or shared." Chosen over "stay on your device", which backups (#23) and
  syncing your own devices (1.1) would make untrue. Checked against PRODUCT.md and 1.0's
  scope; to be checked against the privacy notice
  ([#27](https://github.com/kafkade/umbel/issues/27)) when it exists (spec FR-003).
- **Hemisphere**: "Where are your plants?", with "Suggested from your region setting"
  under a preselected choice, and Continue disabled when nothing is suggested.
- **Add a plant**: "Your first plant", library search first, "Add without a kind", and
  "Not now" in place of Cancel.

## Screens as built

[screens/](screens/) holds the app as built, from `ScreensUITests`: every main screen in
light, dark and at the largest accessibility text size (AX5). Regenerate them with
`scripts/screens.sh` after a UI test run with a result bundle.

## Regenerating

[mockups/build.py](mockups/build.py) writes every HTML file and image (standard library,
plus Google Chrome and `cwebp` from `brew install webp`):

```sh
python3 docs/design/mockups/build.py
```

The HTML files open in any browser at phone size (390 × 844 points).
