# Feature Specification: v1: daily care

**Feature Branch**: `001-v1-daily-care`

**Created**: 2026-12-29

**Status**: Accepted

**Input**: Maintainer request (2026-12-29): spec 001 for [#1](https://github.com/kafkade/umbel/issues/1),
the whole alpha, "v1: daily care", from [docs/concept.md](../../docs/concept.md#v1-daily-care)
(V1-1 to V1-9), with the accepted [architecture](../../docs/adr/0001-app-architecture.md)
and [data model](../../docs/adr/0002-data-model.md), the chosen
[design](../../docs/design/README.md) and the [care science](../../docs/research/plant-care-science.md).

umbel v1 is the maintainer's daily care app for house plants on iPhone: know what needs
a check today, look after it in one gesture, and get a rhythm for each plant that learns
from what the person actually observes. It is the whole alpha; the garden, sharing care,
the Watch and every later stage are out of scope.

Words used here: a **plant** is one plant the person keeps; a **place** is a room; a
**task** is a kind of care (water, feed, check the roots, rotate); a **check** is the
person looking at the plant and saying what they found; the **rhythm** is how often a
task tends to come round for that plant; **due** means a check is suggested today.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Keep my plants in umbel (Priority: P1)

The person adds the plants they have: a name, a photo, the room it lives in and,
if they know it, what kind of plant it is. Picking a kind from the built-in library
(typing "pothos", "Monstera" or a scientific name) fills in sensible starting care.
They can rename, move, archive or delete a plant, and organise rooms.

**Why this priority**: Nothing else works without plants. On its own it already gives
the person a private, tidy list of their plants with photos.

**Independent Test**: Add five plants (three from the library, two without a kind) in
three rooms, edit one, move one, archive one, and confirm the list, the rooms and the
library-filled care are right after relaunching the app.

**Acceptance Scenarios**:

1. **Given** no plants yet, **When** the person adds a plant with only a name, **Then**
   it is saved with general starting care and appears in its room (a new room, "Home",
   if there are none yet; it can be renamed).
2. **Given** the add form, **When** the person types "devil's ivy", **Then** the library
   offers *Epipremnum aureum* (golden pothos) and, if chosen, fills in its care.
3. **Given** a plant from the library, **When** the person views its details, **Then**
   they see where each care value comes from, and its toxicity to cats, dogs and people
   (or "unknown", never "safe" by default).
4. **Given** a plant, **When** the person archives it, **Then** it leaves Today and the
   plant list but keeps its history, and can be restored.
5. **Given** a plant, **When** the person deletes it and confirms, **Then** the plant,
   its care plans, history and photos are removed.
6. **Given** a photo from the camera or library, **When** it is saved, **Then** it is
   resized and keeps no location or other metadata.

---

### User Story 2 - See what needs a check today and look after it (Priority: P1)

Each morning the person opens Today: one calm list of what is due, what is earlier
(overdue), and what is done today, grouped so it can be cleared in a minute. Each row
says why in plain words ("Check soil: watered 6 days ago"). One gesture checks in; the
other gesture snoozes or skips. Every action shows what moved and can be undone.

**Why this priority**: This is the product: the screen opened every day. With story 1
it is a usable alpha even before the rhythm learns.

**Independent Test**: With sample plants due, overdue and not due, clear Today using
only the gestures, undo one action, and confirm each plant's next date and the counts.

**Acceptance Scenarios**:

1. **Given** plants with checks due today, earlier and later, **When** the person opens
   Today, **Then** they see "Due", "Earlier" and "Done today" sections; later checks
   aren't shown; each row has the plant's photo, name, place, a plain reason and its
   rhythm at a glance.
2. **Given** an overdue plant, **When** it is shown, **Then** it reads "due since
   Saturday" in the normal colour: never red, never a count of missed days.
3. **Given** a due plant, **When** the person snoozes it, **Then** they choose a day
   (tomorrow by default), it leaves Today until then, and a message says when it returns.
4. **Given** a due plant, **When** the person skips it (with an optional reason), **Then**
   the next check is set from the plant's rhythm, as if the check were done today.
5. **Given** any action just taken, **When** the person taps Undo, **Then** the plant
   returns to exactly its state before the action.
6. **Given** every due plant handled, **When** Today is empty, **Then** it says all
   plants are looked after and when the next check is. No streaks or praise.
7. **Given** VoiceOver, **When** the person focuses a row, **Then** it reads the plant,
   place and reason in one phrase and offers Check in, Snooze and Skip as actions.

---

### User Story 3 - Check in, and let the plant set the date (Priority: P1)

When a watering check is due, the person feels the soil and says what they found: *dry
enough*, *still damp* or *not sure*, and optionally a symptom (droopy, yellow leaves,
brown tips, pests). "Dry enough" leads straight to "water now". "Still damp" moves the
next check later. A symptom brings the next check sooner but never tells them to water
on its own. umbel says what changed and why.

**Why this priority**: Rigid schedules are the main frustration with plant apps; the
check-in is umbel's answer. It turns Today from a reminder list into care that listens.

**Independent Test**: For one plant, record "still damp", then "dry enough" and water,
then "droopy" with damp soil; confirm each next date, each explanation, and that undo
restores the previous date.

**Acceptance Scenarios**:

1. **Given** a due watering check, **When** the person checks in, **Then** they're asked
   "How does the soil feel, about 5 cm down?" with three answers and optional symptoms.
2. **Given** "dry enough", **When** they confirm "water now", **Then** the check and the
   watering are both recorded and the next check is set from the rhythm.
3. **Given** "still damp", **When** confirmed, **Then** nothing is watered and the next
   check moves later by a short recheck (sooner for plants that like moist soil, later
   for drought-tolerant ones), and the message names the new day.
4. **Given** "not sure", **When** confirmed, **Then** the next check is tomorrow.
5. **Given** "droopy" with soil "still damp", **When** confirmed, **Then** umbel suggests
   checking drainage and the roots, does not suggest watering, and brings the next
   check forward.
6. **Given** a non-watering task (feed, root check, rotate), **When** it's done, **Then**
   it is recorded without a soil question.

---

### User Story 4 - A rhythm that learns each plant (Priority: P2)

Over a few weeks each plant's watering rhythm adapts to how it behaves in this home:
how long it actually takes to become dry enough. The person can see the rhythm and why
("About every 6 days, learned from 4 checks"), or pin a fixed schedule instead. Moving
or repotting a plant tells umbel to be less sure for a while.

**Why this priority**: It's what makes umbel better than a timer, but stories 1 to 3
already work with starting values, so it can follow them.

**Independent Test**: Replay a recorded history of checks and waterings for a plant and
confirm the learned rhythm, its explanation, and its bounds; then pin a schedule and
confirm it stops changing.

**Acceptance Scenarios**:

1. **Given** a new plant, **When** no history exists, **Then** its first check uses a
   starting value for its kind, shown as "first guess".
2. **Given** pairs of "still damp" then "dry enough" within a drying cycle, **When** the
   rhythm is computed, **Then** it moves towards the observed time, gradually, within the
   limits for that kind of plant.
3. **Given** a history with snoozes, skips and late check-ins, **When** the rhythm is
   computed, **Then** those never lengthen the rhythm.
4. **Given** a plant marked as moved, repotted or given new light, **When** its next
   check is set, **Then** umbel checks sooner until new observations settle it, and keeps
   the history.
5. **Given** a pinned schedule of every N days, **When** any check-in happens, **Then**
   the schedule stays every N days.
6. **Given** the plant page, **When** the person opens it, **Then** it shows the next
   check, why, and a picture of recent waterings, checks and expected windows, labelled
   as a sketch of their checks, not a measurement.

---

### User Story 5 - Seasons (Priority: P2)

The person says once which hemisphere they live in. In the darker months, checks come a
little less often, feeding pauses while a plant isn't growing, and plants that truly
rest (some succulents and cacti) are handled by their library entry. A plant under a
grow light can opt out. umbel never uses location.

**Why this priority**: Without it, winter brings early checks that the rhythm then has
to unlearn; it's valuable but builds on story 4.

**Independent Test**: For the same plant and history, compute next checks in midwinter
and midsummer for each hemisphere, and with seasons turned off for that plant.

**Acceptance Scenarios**:

1. **Given** the first launch, **When** setting up, **Then** the person chooses northern
   or southern hemisphere (changeable in settings); umbel doesn't ask for location.
2. **Given** a plant in winter in its hemisphere, **When** its next check is set, **Then**
   it is somewhat later than in summer, and the reason mentions the season.
3. **Given** a plant whose rhythm was learned across seasons, **When** a season adjusts
   it, **Then** the adjustment is not counted twice.
4. **Given** a plant with seasons turned off (a grow light), **When** its next check is
   set, **Then** no seasonal change applies.
5. **Given** feeding care in a resting period for that plant, **When** it would be due,
   **Then** it is paused and the plant page says why.

---

### User Story 6 - A history and photos for every plant (Priority: P2)

Each plant has a care log (what was done, found, skipped or snoozed, when and why) and
a photo timeline. The person can add a progress photo or a note, and correct a wrong
entry.

**Why this priority**: The history is how the person (and umbel) learns; photos make
growth visible. It depends on story 3's records.

**Independent Test**: Log a month of checks, waterings, a skip, a note and three photos
for one plant; correct one entry; confirm the log order, the timeline, and that the
rhythm follows the correction.

**Acceptance Scenarios**:

1. **Given** a plant with history, **When** the person opens the plant page, **Then** the
   log lists entries newest first with date, what happened and any reason or symptom.
2. **Given** the log, **When** the person corrects or removes an entry, **Then** the log
   and the next check reflect the change, and the original is kept as superseded.
3. **Given** the photo timeline, **When** the person adds a photo, **Then** it appears with
   its date, and can be captioned.
4. **Given** a year of history and 50 photos for one plant, **When** the plant page
   opens, **Then** it appears without noticeable delay.

---

### User Story 7 - A calm daily reminder (Priority: P3)

If the person turns reminders on, umbel sends at most one notification a day, at a time
they choose, and only when something is due ("3 plants to check"). Nothing is sent on
days with nothing due.

**Why this priority**: Useful, but the app works fully without it; it's the last piece.

**Independent Test**: Over a simulated fortnight with due and quiet days, confirm exactly
one notification on each day with something due and none otherwise.

**Acceptance Scenarios**:

1. **Given** reminders off (the default), **When** plants are due, **Then** no
   notification permission is asked and none is sent.
2. **Given** the person turns reminders on, **When** they do, **Then** permission is asked
   then, and they pick a time (9:00 by default).
3. **Given** reminders on and three plants due, **When** the time comes, **Then** one
   notification says how many plants need a check, with no plant names.
4. **Given** nothing due, **When** the time comes, **Then** nothing is sent.

### Edge Cases

- **No plants yet**: Today shows a short welcome and one way to add a plant.
- **A plant with no kind**: general starting values, labelled as a first guess; never a
  toxicity claim.
- **A name that matches several library entries or a synonym**: offer each with its
  accepted name and common names; never guess silently.
- **Long breaks**: after weeks away, overdue checks show once under "Earlier", calmly;
  the rhythm isn't changed by the gap.
- **Two actions in quick succession** (check in, then undo, then check in again): the
  final state matches the last action.
- **Time zones and daylight saving**: "days since" counts local calendar days, so
  travelling or a clock change doesn't move dates by a day.
- **Device storage full or the app closed mid-save**: nothing is half saved; the action
  either happened or didn't, and the person is told.
- **The encrypted store can't be opened** (wrong key, damaged): umbel never creates a new
  empty library over it; it explains and offers the options kafkade-core allows.
- **Very many plants** (200) and long histories (two years): Today and the plant page
  stay quick.
- **Large text (accessibility sizes)**: rows reflow; nothing is cut off.

## Requirements *(mandatory)*

### Functional Requirements

#### Plants and places (V1-1)

- **FR-001**: Users MUST be able to add a plant with a name (required), a photo, a place
  and an optional kind from the built-in library.
- **FR-002**: Users MUST be able to edit, move, archive, restore and delete a plant;
  deleting asks for confirmation and removes its plans, history and photos. Moving a
  plant to another place asks whether its light changed (yes by default); if so, it
  counts as moved (FR-019).
- **FR-003**: Users MUST be able to create, rename, reorder and remove places; a place
  with plants (archived ones included) can't be removed until they're moved.
- **FR-004**: Photos MUST be resized and stripped of all metadata, location included,
  before they're stored.

#### Today and gestures (V1-2)

- **FR-005**: Today MUST list due checks in sections Due, Earlier (overdue) and Done
  today, each row with photo, name, place, a plain reason and the rhythm at a glance.
- **FR-006**: Reasons MUST say *check*, never tell the person to water without a check.
- **FR-007**: Overdue MUST never be shown in red, as a count of misses, or with guilt
  wording; there MUST be no streaks or scores anywhere.
- **FR-008**: Users MUST be able to check in, snooze (to a chosen day) and skip (with an
  optional reason) each in one gesture, with a non-gesture route to the same actions.
- **FR-009**: Every action MUST show a short message saying what moved, with Undo that
  restores the exact previous state.

#### Check-ins (V1-3)

- **FR-010**: A watering check-in MUST offer *dry enough*, *still damp* and *not sure*,
  and optional symptoms: droopy, yellow leaves, brown tips, pests.
- **FR-011**: *Dry enough* MUST lead to recording a watering in the same step; the check
  and the watering MUST be recorded as separate entries.
- **FR-012**: *Still damp* MUST move the next check later by a recheck interval that
  depends on the plant's kind; *not sure* MUST move it to tomorrow.
- **FR-013**: A symptom MUST bring the next check forward and MUST NOT, on its own,
  suggest watering; droopy with damp soil MUST suggest checking drainage and roots.
- **FR-014**: Every change to a date MUST be explained in plain words and be reversible
  (undo as in FR-009).

#### The rhythm (V1-4)

- **FR-015**: A plant's watering rhythm MUST start from its kind's starting value (or a
  general one), labelled as a first guess.
- **FR-016**: The rhythm MUST be learned only from observations within a drying cycle
  (still damp, dry enough) and waterings; snoozes, skips and late check-ins MUST NOT
  lengthen it.
- **FR-017**: The rhythm MUST stay within limits set for the plant's kind and change
  gradually.
- **FR-018**: Users MUST be able to pin a fixed schedule; a pinned schedule MUST NOT
  change.
- **FR-019**: Marking a plant moved, repotted or under new light MUST reduce confidence
  and bring checks sooner until new observations settle it, keeping its history.
- **FR-020**: The schedule MUST be recomputable from the plant's history at any time; it
  MUST give the same result for the same history.

#### Seasons (V1-5)

- **FR-021**: Users MUST choose their hemisphere; umbel MUST NOT request or use location.
- **FR-022**: Seasons MUST lengthen intervals moderately in the darker months, pause
  feeding while a plant rests, and MUST NOT double-count a rhythm already learned in that
  season.
- **FR-023**: Users MUST be able to turn seasons off per plant.

#### History and photos (V1-6)

- **FR-024**: Each plant MUST have a care log of checks, care done, snoozes, skips,
  changes and notes, newest first.
- **FR-025**: Users MUST be able to correct or remove a log entry; corrections MUST keep
  the original as superseded and update the schedule.
- **FR-026**: Each plant MUST have a photo timeline; users MUST be able to add and caption
  photos.

#### The care library (V1-7)

- **FR-027**: umbel MUST ship a built-in care library of at least the 50 benchmark plants
  ([benchmark](../../docs/research/benchmark/plants.txt)), found by accepted name,
  synonym, trade name or common name.
- **FR-028**: Each care value MUST credit its sources; toxicity MUST be given separately
  for cats, dogs and people, with "unknown" never shown as safe, and MUST point a
  suspected exposure to a vet or poison service.
- **FR-029**: The person's own values for a plant MUST override the library and MUST
  survive a library update.
- **FR-030**: The library MUST work with no network.

#### Reminders (V1-8)

- **FR-031**: Reminders MUST be off by default; turning them on asks permission then.
- **FR-032**: With reminders on, umbel MUST send at most one notification a day, at the
  chosen time, and only when something is due.

#### Privacy and storage (V1-9)

- **FR-033**: umbel MUST work with no account and make no network requests.
- **FR-034**: Everything the person creates, photos included, MUST be stored encrypted
  at rest through kafkade-core; there MUST be no unencrypted fallback.
- **FR-035**: umbel MUST NOT write anything personal outside the encrypted store,
  logs included.

#### Accessibility and design

- **FR-036**: Every screen MUST work with VoiceOver, Dynamic Type up to the largest
  accessibility sizes, Reduce Motion, and in light and dark appearance, following the
  [chosen design](../../docs/design/README.md).
- **FR-037**: umbel MUST NOT show any state by colour alone.

### Key Entities

- **Plant**: something the person keeps: name, photo, place, optional kind, own care
  overrides, archived or not.
- **Place**: a room the person names and orders.
- **Care plan**: one per task for a plant: learned or pinned, the person's overrides,
  seasons on or off.
- **Care event**: something that happened: a check (soil state, symptoms), care done,
  a snooze, a skip, a change (moved, repotted, new light), a note, or a correction; who
  and when.
- **Photo**: an image of a plant with its date and caption.
- **Schedule**: the computed next check, window, rhythm and its explanation; derived
  from the plan and events, never the source of truth.
- **Library entry**: a kind of plant: accepted name, synonyms and common names, care
  values, toxicity per animal, and the sources for each value.
- **Settings**: hemisphere, reminder on or off and time.
- **Person**: who did something; one local person in the alpha, created with the
  library, so care for two (1.1) needs no change to the records.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A first-time person adds their first plant from the library and sees it in
  Today in under one minute.
- **SC-002**: With 20 plants and 5 due, the morning round (open Today, check in or
  snooze each, close) takes under 2 minutes, and each action takes one gesture.
- **SC-003**: For every recorded test history, the next check and its explanation are the
  same on every run, and a correction or undo returns the exact earlier result.
- **SC-004**: In the test histories, snoozes, skips and late check-ins never lengthen a
  rhythm, and a learned rhythm stays within its kind's limits.
- **SC-005**: Over a simulated fortnight, exactly one notification is sent on each day
  with something due and none on others.
- **SC-006**: Every screen passes VoiceOver, Dynamic Type at the largest accessibility
  size, and contrast checks in light and dark.
- **SC-007**: With 200 plants and two years of history, Today and a plant page appear
  without a noticeable wait on the maintainer's iPhone.
- **SC-008**: The app makes no network request in use, and no plant data, history or
  photo can be read from the device's storage without the key.
- **SC-009**: The maintainer uses umbel daily for two weeks with test data and signs off
  the alpha ([#20](https://github.com/kafkade/umbel/issues/20)).

## Assumptions

- The alpha is for the maintainer's iPhone; iPad and Mac run the same app but their own
  layouts are 1.2.
- Until kafkade-core's format reaches version 1 (its Phase 4), only test data is used.
- Starting values, recheck intervals and seasonal factors are heuristics from the care
  research, labelled as such, and tuned during the alpha.
- One person uses the app in the alpha; records carry who did what so care for two
  (1.1) can follow without changing them.
- English only in the alpha; text is written so it can be translated later.
- The built-in library covers the 50 benchmark plants; others can still be added
  without a kind.

## Traceability *(mandatory)*

- **Release requirements**: V1-1 to V1-9 ([docs/concept.md](../../docs/concept.md#v1-daily-care)).
  Stories: V1-1 → US1; V1-2 → US2; V1-3 → US3; V1-4 → US4; V1-5 → US5; V1-6 → US6;
  V1-7 → US1, US4; V1-8 → US7; V1-9 → all.
- **Issue**: [#1](https://github.com/kafkade/umbel/issues/1); delivered through #9 to #20
  and tracked in [#21](https://github.com/kafkade/umbel/issues/21).
- **Related ADRs**: [0001 app architecture](../../docs/adr/0001-app-architecture.md),
  [0002 data model](../../docs/adr/0002-data-model.md). Design:
  [DESIGN.md](../../DESIGN.md), [docs/design/](../../docs/design/README.md). Research:
  [care data sources](../../docs/research/care-data-sources.md),
  [plant-care science](../../docs/research/plant-care-science.md).

## Current behavior and evidence *(mandatory)*

| Surface | Current behavior | Source |
| --- | --- | --- |
| The app | Doesn't exist yet: no code, no Xcode project | Repository tree; [#5](https://github.com/kafkade/umbel/issues/5) |
| Storage | kafkade-core offers safe opening and migrations (v0.2.x); format version 0, test data only | [kafkade-core](https://github.com/kafkade/kafkade-core) |
| Design | Mockups of Today and the plant page, chosen | [docs/design/](../../docs/design/README.md) |
| Care library | Sources and the 50-plant benchmark researched; no entries written | [care-data-sources.md](../../docs/research/care-data-sources.md) |

## Data, security, and recovery *(mandatory)*

- **Persisted data and migrations**: the person's library as in ADR 0002 (plants, places,
  plans, settings as state; an append-only event log; photos), created with the first
  migration; a separate read-only care library in the app. No existing data to preserve.
- **Encryption, keys, and secrets**: everything the person creates is encrypted through
  kafkade-core, with its key in the Keychain through kafkade-core; the store never opens
  without the key and never falls back to plaintext. The care library is public and holds
  nothing personal.
- **Interruption and recovery**: every action is saved whole or not at all; the schedule
  can be rebuilt from history; a store that can't be opened is never replaced by a new
  empty one. Backup and restore are 1.0 ([#23](https://github.com/kafkade/umbel/issues/23)).
- **Privacy**: no network, no analytics; logs hold no plant names, notes or photos;
  notifications carry only a count, never plant names; photos lose their location and
  other metadata.

## Out of scope

- The garden: beds, outdoor plants, weather, sowing (1.4).
- Own-device sync, care for two, sharing (1.1).
- The Apple Watch, widgets, Shortcuts, and iPad and Mac layouts (1.2).
- Library updates, care-information requests, the enrichment pipeline (1.3).
- Backups, export, delete everything, first-run onboarding beyond adding a plant (1.0).
- Bring-your-own-key AI, Bluetooth sensors (later).
- Any network use, account, analytics or third-party service.

## Decisions

### D1: The starting values and the recheck after "still damp"

- **Options**: A: use the heuristic bands from the care science (first check after
  watering 1–3 days for moisture-loving plants, 3–5 for most foliage, 5–7 for
  drought-tolerant; recheck after still damp 1–2, 2–3 and 3–7 days); B: one value for
  every plant until the rhythm learns.
- **Recommendation**: A, labelled as first guesses and tuned in the alpha; B wastes the
  library and checks drought-tolerant plants far too often.
- **Status**: Decided 2026-12-29: A. The values are tuned in the alpha.

### D2: How quickly the rhythm learns

- **Options**: A: move a fraction of the way towards each new observed cycle (for
  example halfway), bounded by the kind's limits; B: an average of the last few cycles;
  C: replace with the latest cycle.
- **Recommendation**: A: smooth, explainable ("learned from 4 checks") and resistant to
  one odd week; B is close behind; C overreacts.
- **Status**: Decided 2026-12-29: A.

### D3: How strong the seasons are

- **Options**: A: a modest winter lengthening (for example up to a quarter longer at
  midwinter, easing through spring and autumn), off for grow lights; B: none until the
  rhythm learns it; C: a stronger factor.
- **Recommendation**: A: the research calls seasons a weak prior; a modest default helps
  new plants without overriding what the rhythm learns.
- **Status**: Decided 2026-12-29: A, by hemisphere only. May change later: the maintainer
  may add opt-in location and a weather service for more accurate advice (outdoors in
  1.4, possibly indoors too). That would replace FR-021's "never location" and needs its
  own spec, privacy review and network use stated in the privacy notice.

### D4: Snooze choices

- **Options**: A: tomorrow (default), in 2 days, or a chosen day; B: tomorrow only.
- **Recommendation**: A: covers weekends away without a date picker each time.
- **Status**: Decided 2026-12-29: A. May change later: snoozing to a chosen date and time
  when the choices aren't enough.

## Approval

| Date | Gate | Decision |
| --- | --- | --- |
| 2026-12-29 | Spec | Accepted by the maintainer with the recommendations for D1–D4, noting that some may change later (location and weather, snooze to a date and time). Planning may start; implementation isn't authorized yet. |
| 2026-12-29 | Spec amendment | After `/speckit-analyze`, accepted by the maintainer: a name-only plant goes to a new "Home" room when none exists (US1.1); moving a plant asks whether its light changed (FR-002); a place with archived plants can't be removed either (FR-003); FR-014 refers to FR-009's undo; reminders carry counts only, no plant names (US7.3, Privacy); Person added to Key Entities. |
