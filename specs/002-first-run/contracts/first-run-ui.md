# Contract: the first-run screens

What the UI tests and the accessibility audit hold. The wording on screen is final only
once the mockups are chosen ([research R5](../research.md#r5-mockups-before-building-fr-017));
tests find elements by the identifiers and traits below, not by copy that may change.

## Steps

| Step | Shows | Actions | Identifier |
| --- | --- | --- | --- |
| Welcome | umbel's name; what it does in at most two short sentences; the privacy promise in one sentence | one primary button to start | `firstRun.welcome` |
| Hemisphere | "Where are your plants?", Northern and Southern with their winter months, the suggestion note when one is preselected, the note that umbel never asks for location | choose one; Continue (disabled until a choice exists) | `firstRun.hemisphere` |
| Add a plant | spec 001's library search, with "Add without a kind" | search, pick a kind or none, then spec 001's form; "Not now" | `firstRun.addPlant` |

After adding a plant or choosing "Not now", Today appears; the first run doesn't come
back for this library.

## Accessibility

- Each step's title is a header and gets VoiceOver focus when the step appears.
- Northern and Southern are buttons labelled with their name and winter month, with the
  selected trait on the chosen one; the suggestion note ("Suggested from your region
  setting") is read right after the choices (revised in implementation: as part of the
  question's label, the accessibility audit took it for clipped text).
- At accessibility text sizes the choices stack and every screen scrolls; nothing is
  cut off (`app.audit()` at AX5, light and dark).
- With Reduce Motion, steps cross-fade instead of sliding; nothing advances by itself.

## Debug launch arguments

Existing arguments keep working: `-umbel-fresh` gives a new library (so the first run),
and `-umbel-fixture …` gives a library whose first run is done. For region tests, the
system's own `-AppleLocale en_AU` (or `en_US`, `es_EC`, `en_001`) sets the region the app
reads.
