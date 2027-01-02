# Feature Specification: First run: your first plant in under a minute

**Feature Branch**: `002-first-run`

**Created**: 2027-01-01

**Status**: Accepted

**Input**: Maintainer request (2027-01-01): `/speckit-specify` for
[#22](https://github.com/kafkade/umbel/issues/22), "first run — your first plant in under
a minute": a short first run for a new person that says what umbel is, states the privacy
promise in one sentence, and leads straight into adding a first plant so it appears in
Today, with no account or sign-up; notification permission asked only when reminders are
turned on; works with VoiceOver, Dynamic Type and Reduce Motion.

1.0 puts umbel in the App Store for people who have never heard of it. Today a new
person meets one question (which hemisphere) and then an empty Today. This spec gives
them a short, calm welcome instead: what umbel is, one sentence on privacy, and a way
straight into adding their first plant, so the first thing they see in Today is a plant
of their own. It builds on [spec 001](../001-v1-daily-care/spec.md) and changes none of
its care behaviour.

Words used here are spec 001's, plus: the **first run** is what a person sees the first
time they open umbel with a new library, until they finish it; the **welcome** is its
first screen; the **privacy promise** is the one sentence about their data.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - From a new install to my first plant in Today (Priority: P1)

A person installs umbel and opens it. A welcome says in a few words what umbel is (care
for house plants that listens to what you notice) and, in one sentence, that their
plants stay theirs: no account, encrypted on this device, never sold or shared. One
button leads on. Then one question, already answered for most people: which half of the
world their plants are in, for the seasons, preselected from the device's region
setting. They confirm it or change it. Then they are adding their first plant: the same
add flow as everywhere else, a search of the care library first, with "Add without a
kind" always there. When they add it, they land on Today and see it there.

**Why this priority**: This is the feature. It decides whether a new person keeps umbel
past the first minute, and it's the acceptance criterion of #22.

**Independent Test**: On a new install, time a person new to umbel from opening the app
to seeing their plant in Today, once choosing a kind from the library and once with a
name only; confirm both take under a minute and no account, sign-up or permission prompt
appears.

**Acceptance Scenarios**:

1. **Given** a new install, **When** the person opens umbel, **Then** the welcome shows
   umbel's name, what it does in one or two short sentences, the privacy promise in one
   sentence, and one primary action to start.
2. **Given** the welcome, **When** the person starts, **Then** they reach the add-plant
   step after one more screen, the hemisphere question, with no account, sign-up, email
   or name asked.
3. **Given** a device whose region is in the southern hemisphere (say, Australia),
   **When** the hemisphere question appears, **Then** "Southern" is already selected,
   and one tap on Continue confirms it.
4. **Given** the hemisphere question with a choice preselected, **When** the person
   picks the other one and continues, **Then** their choice is saved, not the
   preselection, and it can be changed later in Settings.
5. **Given** the add-plant step, **When** the person types "devil's ivy" and picks
   *Epipremnum aureum*, then adds it, **Then** they land on Today and the plant is shown
   there with its first check, as in spec 001.
6. **Given** the add-plant step, **When** the person adds a plant with only a name,
   **Then** it goes to a new room "Home" and appears in Today, as in spec 001 (US1.1).
7. **Given** the first plant added, **When** Today appears, **Then** the first run is
   finished and never shown again on this library.
8. **Given** the first run, **When** the person moves through it, **Then** no
   notification, photo, camera or location permission is asked unless they choose a
   photo, and no reminder step is shown.

---

### User Story 2 - The first run with VoiceOver, large text and Reduce Motion (Priority: P1)

A person who uses VoiceOver, the largest text sizes or Reduce Motion goes through the
same first run as everyone else, just as quickly.

**Why this priority**: #22's acceptance names VoiceOver, and umbel's design promise is
accessibility from the start. It's part of the same flow, not a follow-up.

**Independent Test**: With VoiceOver on, a tester who uses VoiceOver daily goes from a
new install to their plant in Today; then repeat at the largest accessibility text size
and with Reduce Motion on, in light and dark.

**Acceptance Scenarios**:

1. **Given** VoiceOver on, **When** the welcome appears, **Then** focus starts on its
   title, the text reads in a sensible order, and the start action is a labelled button.
2. **Given** VoiceOver on, **When** each step appears, **Then** focus moves to its
   title, and every choice says what it is and whether it's selected.
3. **Given** the largest accessibility text size, **When** any first-run screen shows,
   **Then** all text and buttons can be reached by scrolling and nothing is cut off.
4. **Given** Reduce Motion on, **When** moving between steps, **Then** no sliding or
   zooming transition plays; nothing moves on its own or advances by a timer.

---

### User Story 3 - Not now: add a plant later (Priority: P2)

A person who wants to look around first can leave the add-plant step without adding a
plant. They land on Today's "No plants yet" state from spec 001, which stays the way to
add a plant later.

**Why this priority**: Forcing a plant would be the nagging umbel avoids, but most
people will add one, so it follows story 1.

**Independent Test**: On a new install, go through the welcome, leave the add-plant
step, and confirm Today shows its empty state, the first run doesn't come back on
relaunch, and adding a plant from Today works as in spec 001.

**Acceptance Scenarios**:

1. **Given** the add-plant step, **When** the person leaves it, **Then** they land on
   Today's empty state with one way to add a plant, and no message urges them to.
2. **Given** the person left the first run without a plant, **When** they relaunch,
   **Then** the first run isn't shown again; Today's empty state is.
3. **Given** the person later deletes or archives every plant, **When** they open umbel,
   **Then** the first run isn't shown again; Today's empty state is.

### Edge Cases

- **The app is closed partway through the first run**: next time it starts again from
  the welcome, keeping any choice already saved; nothing is half saved.
- **A region that doesn't say which hemisphere** (no region set, a region that isn't a
  country, or a country that lies across the equator): neither
  hemisphere is preselected, and Continue waits until the person picks one.
- **A region that doesn't match where the plants are** (a traveller, or a phone set to
  another country): the preselection is only a suggestion; the person changes it with
  one tap, and their choice is what's saved.
- **The device's region changes later**: the saved hemisphere doesn't change; only the
  person changes it, in Settings.
- **VoiceOver on the hemisphere question**: the preselected choice reads as selected,
  and the screen says it was suggested from the device's region setting.
- **An existing library** (the alpha's, with a hemisphere already chosen, or restored):
  the first run never shows; the person goes straight to Today.
- **The library can't be opened** (needs repair, damaged, device locked): spec 001's
  error screens show, never the first run; the first run never creates a new library
  over one that exists.
- **After deleting everything on the device** ([#25](https://github.com/kafkade/umbel/issues/25)):
  the library is new, so the first run shows again.
- **Saving the first plant fails** (storage full): the person is told, stays on the
  add-plant step with what they typed, and the first run isn't marked finished.
- **Adding a photo during the first plant**: the camera or photo permission is asked
  only then, as in spec 001; refusing it still lets them add the plant.
- **iPad and Mac**: the same first run, in the same order; their own layouts are 1.2.
- **Dark appearance**: every first-run screen follows the chosen design in light and
  dark.

## Requirements *(mandatory)*

### Functional Requirements

#### The first run

- **FR-001**: umbel MUST show the first run when it opens a library whose first run
  isn't finished (a new library, or one closed partway through it), and at no other
  time.
- **FR-002**: The first run MUST begin with a welcome that says what umbel is in at
  most two short sentences and states the privacy promise in exactly one sentence.
- **FR-003**: The privacy promise MUST be true of the release it ships in and agree with
  the privacy notice ([#27](https://github.com/kafkade/umbel/issues/27)): no account,
  the person's data encrypted on their device, never sold or shared.
- **FR-004**: The first run MUST NOT ask for an account, sign-up, email, name or any
  other detail about the person, and MUST make no network request.
- **FR-005**: The first run MUST reach the add-plant step after exactly two screens: the
  welcome and the hemisphere question.
- **FR-006**: The first run MUST ask spec 001's hemisphere question (FR-021) as its
  second step. It MUST preselect the hemisphere the device's region setting implies,
  say that it was suggested from that setting, and save only what the person confirms.
  When the region doesn't imply one hemisphere, it MUST preselect neither and wait for
  the person's choice. It MUST NOT request or use location, and the region MUST NOT be
  stored or leave the device.
- **FR-007**: The add-plant step MUST be spec 001's add flow (library search first,
  "Add without a kind" always there), with no extra required fields.
- **FR-008**: Adding the first plant MUST lead straight to Today with that plant shown,
  and MUST finish the first run.
- **FR-009**: The person MUST be able to leave the add-plant step without adding a
  plant; doing so MUST finish the first run and show Today's empty state.
- **FR-010**: The first run MUST NOT offer or add a sample plant; every plant in the
  person's library MUST be one they added.
- **FR-011**: Once finished, the first run MUST NOT show again for that library, even
  with no plants left.

#### Permissions and reminders

- **FR-012**: The first run MUST NOT ask for notification permission; notification
  permission MUST be asked only when the person turns reminders on (spec 001, FR-031).
- **FR-013**: The first run MUST NOT include a reminder step or prompt; reminders MUST
  stay off by default and be turned on only in Settings, as in spec 001.
- **FR-014**: Camera and photo permissions MUST be asked only when the person chooses to
  add a photo.

#### Design and accessibility

- **FR-015**: Every first-run screen MUST work with VoiceOver, Dynamic Type up to the
  largest accessibility sizes, Reduce Motion, and light and dark appearance, following
  the [chosen design](../../DESIGN.md).
- **FR-016**: The first run MUST have no timed or auto-advancing content, no streaks,
  badges, progress scores or urging copy.
- **FR-017**: Rendered mockups of every first-run screen, in light, dark and the
  largest text size, MUST be shown to the maintainer and chosen before they're built.

### Key Entities

- **First run state**: whether this library has finished its first run. Kept with the
  person's settings in their encrypted library, so a restored or existing library never
  shows it again.
- **Settings** (spec 001): hemisphere, reminder on or off and time; this spec adds the
  first run state.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Each of at least three people new to umbel goes from opening a new install
  to seeing their first plant in Today in under one minute, without help.
- **SC-002**: A tester who uses VoiceOver daily does the same with VoiceOver on in under
  one minute.
- **SC-003**: After the welcome, each tester can say in their own words what umbel does
  and that it needs no account and keeps their plants private.
- **SC-004**: On every path through the first run (library kind, name only, leaving
  without a plant, closing partway), no notification permission is asked and no network
  request is made.
- **SC-005**: Every first-run screen passes the accessibility checks spec 001 uses
  (SC-006) at the largest accessibility size and in light and dark, with nothing cut
  off.
- **SC-006**: A library that has finished its first run, or existed before this feature,
  never shows it again across relaunches.
- **SC-007**: With the device's region set to a northern country, a southern country,
  a country across the equator and no region, the hemisphere question preselects
  Northern, Southern, neither and neither; no location permission is asked in any case,
  and the saved hemisphere is always the one the person confirmed.

## Assumptions

- The first run ships in 1.0 ([#30](https://github.com/kafkade/umbel/issues/30)), on
  iPhone first; iPad and Mac run the same flow.
- The welcome's wording, and the privacy sentence, are written with the mockups and
  checked against the privacy notice (#27) and the features 1.0 ships (backups #23,
  export #24, delete everything #25); a likely shape is "No account. Your plants stay on
  your device, encrypted, and are never sold or shared."
- "Under a minute" is counted from the app opening to the plant shown in Today, for one
  plant with a name and, optionally, a kind from the library; adding a photo or a room
  may take longer and isn't counted.
- The add flow, Today, the empty state and reminders behave as in spec 001; this spec
  changes only what happens before Today the first time.
- The device's region setting is the country or region chosen in the system's language
  and region settings, not the device's location; reading it needs no permission. Which
  hemisphere a region implies is decided on the device from the region alone; a country
  is treated as one hemisphere when at least 90% of its land area lies on one side of the
  equator (research R3).
- English only, written so it can be translated later.
- Test data only; no real plants or photos in tests or mockups.

## Traceability *(mandatory)*

- **Release requirements**: 1.0 has no release contract with IDs yet; this is the "first
  run" of the 1.0 stage in [docs/concept.md](../../docs/concept.md#roadmap). It keeps
  V1-1 (adding a plant), V1-2 (Today), V1-5 (the hemisphere), V1-8 (reminders off,
  permission when turned on) and V1-9 (no account, no network) from
  [spec 001](../001-v1-daily-care/spec.md).
- **Issue**: [#22](https://github.com/kafkade/umbel/issues/22); ships in 1.0.0
  ([#30](https://github.com/kafkade/umbel/issues/30)); `semver:minor`.
- **Related ADRs**: [0001 app architecture](../../docs/adr/0001-app-architecture.md),
  [0002 data model](../../docs/adr/0002-data-model.md) (settings as state). Design:
  [DESIGN.md](../../DESIGN.md), [docs/design/](../../docs/design/README.md).

## Current behavior and evidence *(mandatory)*

| Surface | Current behavior | Source |
| --- | --- | --- |
| First launch | One screen, "Where are your plants?": choose northern or southern hemisphere, with a note that umbel never asks for location; Continue goes to Today | [FirstLaunchView.swift](../../apple/umbel/App/FirstLaunchView.swift) |
| When it shows | Whenever the opened library has no hemisphere; choosing one makes the app ready | [AppModel.swift](../../apple/umbel/App/AppModel.swift) |
| Today, no plants | "Add your first plant", a short line on what's optional, and one "Add a plant" button | [TodayView.swift](../../apple/umbel/Today/TodayView.swift) (`NoPlantsYet`) |
| Plants, no plants | An empty state with "Add a plant" | [PlantListView.swift](../../apple/umbel/Plants/PlantListView.swift) |
| Add a plant | Library search first, "Add without a kind" always there; a new plant shows in Today at once | spec 001 US1; [FlowUITests.swift](../../apple/umbelUITests/FlowUITests.swift) |
| Reminders | Off by default; permission asked when turned on in Settings | [ReminderSettingsSection.swift](../../apple/umbel/Settings/ReminderSettingsSection.swift); spec 001 FR-031 |
| Timing | SC-001's simulator stand-in: new install, Continue, Add a plant, search, match, Add, under 60 s; no welcome or privacy line today | [FlowUITests.swift](../../apple/umbelUITests/FlowUITests.swift) (`testFirstPlantFromTheLibrary`) |
| Mockups | The first-launch hemisphere screen and the empty Today are mocked up and chosen; no welcome screen exists | [docs/design/](../../docs/design/README.md#settings-first-launch-and-errors) |

## Data, security, and recovery *(mandatory)*

- **Persisted data and migrations**: one new setting, whether the first run is finished,
  in the person's encrypted library. Existing libraries that already have a hemisphere
  are treated as finished, so the alpha's library never sees the first run. No other
  data changes.
- **Encryption, keys, and secrets**: unchanged; the first plant and the setting are
  stored through kafkade-core like everything else, and the first run never opens or
  creates a library any other way.
- **Interruption and recovery**: each saved choice is saved whole or not at all; closing
  the app partway starts the first run again from the welcome with saved choices kept;
  a failed save keeps the person on the step with their input.
- **Privacy**: no account, no network, no analytics of how people move through the first
  run (the timing checks are tests, not measurement in the app); logs hold no plant
  names; no permission is asked before the person chooses a feature that needs it. The
  device's region setting is read on the device only to preselect the hemisphere; it is
  never stored, logged or sent, and location is never requested.

## Out of scope

- Tutorials, feature tours, tips or coach marks beyond the welcome.
- Restoring a backup from the first run; decided in the backups spec
  ([#23](https://github.com/kafkade/umbel/issues/23)).
- Importing plants from another app.
- Joining someone's shared library (care for two, 1.1).
- Suggesting a kind from a photo (1.3).
- Any account, sign-up, analytics or network use.
- Changes to the add flow, Today or reminders themselves.

## Decisions

### D1: How the first run relates to spec 001's hemisphere question

- **Options**: A: keep it as the second step, after the welcome and before the first
  plant, preselected "Northern" as today; B: as A, but preselected from the device's
  region setting (read on the device, never location, nothing sent), still confirmed
  by the person; C: ask after the first plant is in Today, defaulting until then; D:
  don't ask; set it from the region setting, changeable in Settings.
- **Recommendation**: B: one tap for most people, right for the southern hemisphere by
  default, and still the person's choice; C and D risk a wrong season on the first
  check without the person knowing.
- **Status**: Decided 2027-01-01: B. The hemisphere is the first run's second step,
  preselected from the device's region setting and confirmed by the person; no location
  is used and nothing is sent. Where the region doesn't imply one hemisphere, nothing is
  preselected (FR-006).

### D2: A sample plant

- **Options**: A: no sample plant; the first plant is always the person's own; B: offer
  "Try with a sample plant" that they can delete; C: add a sample automatically.
- **Recommendation**: A: a sample would sit in the person's own library and history,
  and adding a real plant already takes under a minute; B and C add cleanup.
- **Status**: Decided 2027-01-01: A. No sample plant; the first plant is always the
  person's own (FR-010).

### D3: Reminders in the first run

- **Options**: A: not in the first run; reminders stay in Settings, off by default, as
  in spec 001; B: after the first plant is added, one optional "Remind me when something
  is due" choice, off unless turned on, asking permission only then; C: a single quiet
  note in Today after the first plant, pointing to Settings.
- **Recommendation**: A: fewest steps and the calmest start; a person who wants
  reminders finds them in Settings. B is the alternative if reminders should be easier
  to find.
- **Status**: Decided 2027-01-01: A. No reminder step in the first run; reminders stay
  in Settings, off by default (FR-013).

## Approval

| Date | Gate | Decision |
| --- | --- | --- |
| 2027-01-01 | Spec | Accepted by the maintainer, with D1–D3 as decided (the hemisphere preselected from the region setting and confirmed; no sample plant; no reminder step). Planning may start; implementation isn't authorized yet. |
| 2027-01-01 | Spec amendment | After `/speckit-analyze`, accepted by the maintainer: FR-001 shows the first run for a library whose first run isn't finished (a new library, or one closed partway); Assumptions state the 90% land rule for a region's hemisphere (research R3). |
