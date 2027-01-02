# Research: first run

Decisions made while planning [spec 002](spec.md). Each has the decision, why, and what
else was considered. Nothing here was left unresolved.

## R1: Where the first run's state lives

- **Decision**: a new setting, `first_run`, in the person's encrypted library, with the
  values `started` and `done`. It's written `started` together with the hemisphere, in
  one transaction, when the person confirms the hemisphere in the first run, and `done`
  when they add their first plant or choose "Not now". Whether the first run is
  finished is computed by `umbel-core` from that value, whether a hemisphere is chosen
  and whether the library has any plant (see [data-model.md](data-model.md)).
- **Rationale**: settings are already one row per key (spec 001 data-model "setting"),
  so a new key needs only the `setting` table's key check widened. (Revised during
  implementation: that check is in migration step 1, which is unreleased, so
  `first_run` is added to it in place and its fingerprint updated; the schema version
  stays 1. Decided by the maintainer on 2027-01-01.) Keeping it in
  the library, not in the app's preferences, means a restored or synced library never
  shows the first run again (spec FR-011, the edge case "an existing library"). A
  library from before this feature has a hemisphere and no `first_run`, so it counts as
  finished without being changed.
- **Alternatives considered**: deriving it from the hemisphere alone (a library closed
  after the hemisphere step would never show the rest; rejected); a flag in
  `UserDefaults` (outside the encrypted library, lost on restore, and it would describe
  the device rather than the library; rejected); a schema migration with its own table
  (no benefit over a setting).

## R2: Finishing the first run when the first plant is added

- **Decision**: the add-plant step uses spec 001's add flow unchanged; after the plant is
  saved, the app writes `first_run = done`. If that second write is lost (the app is
  killed between them), `umbel-core` still counts the first run as finished because the
  library has a plant.
- **Rationale**: the add flow stays one code path (spec FR-007), and no state can show
  the first run to someone who already has a plant.
- **Alternatives considered**: a new "add the first plant" call that adds the plant and
  marks the first run done in one transaction (atomic, but a second add path through
  the FFI for one screen; rejected as more surface for the same result).

## R3: The hemisphere suggested by the region setting

- **Decision**: the app reads the device's region setting (`Locale.current.region`, the
  region chosen in Language & Region; no permission, not location) and passes its code
  to `umbel-core`, which returns `north`, `south` or nothing from a table umbel owns.
  The region code is used once, to preselect, and is never stored, logged or sent.
- **The rule** (spec Assumptions): a country or territory is one hemisphere when at least
  90% of its land area lies on that side of the equator. Codes that aren't a country or
  territory (world regions such as `001` or `419`, unknown codes, no region) give
  nothing.
- **How the table was measured** (2027-01-01, for this plan): the land area of each
  country and territory in [Natural Earth](https://www.naturalearthdata.com/)'s 1:50m
  admin-0 countries (public domain), split at the equator and measured on the WGS84
  ellipsoid. Natural Earth is credited as the source; umbel writes its own table from
  the result and copies none of its data. Of 242 features, 181 are northern, 52 southern
  and 9 lie across the equator:

  | Code | Country | Share of land north of the equator |
  | --- | --- | --- |
  | `EC` | Ecuador | 15% |
  | `ID` | Indonesia | 27% |
  | `CD` | Democratic Republic of the Congo | 31% |
  | `GA` | Gabon | 35% |
  | `CG` | Congo | 41% |
  | `KE` | Kenya | 58% |
  | `KI` | Kiribati | 75% |
  | `UG` | Uganda | 77% |
  | `CO` | Colombia | 88% |

  The southern codes (at least 90% south): `AO AQ AR AS AU BI BO BR BW CK CL FJ FK GS HM
  IO KM LS MG MU MW MZ NA NC NF NR NU NZ PE PF PG PN PY RW SB SC SH SZ TF TL TO TV TZ UY
  VU WF WS ZA ZM ZW` (Australia appears as three features). Every other assigned ISO
  3166-1 alpha-2 code is northern, except the nine above and the hand-placed codes
  below. Near the line but decided: Brazil (7% north) is southern; Somalia (95% north) is
  northern. Natural Earth folds some territories into their country (for example
  France's Réunion and Mayotte); ISO codes without their own feature are placed by hand
  from where they are (`RE`, `YT`, `BV`, `CC`, `CX`, `TK` southern; `GF`, `GP`, `MQ` northern) and listed
  in the table with that note.
- **Rationale**: one tap for most people, correct in the southern hemisphere by default
  (spec D1), and honest where a country is split: nothing is preselected and the person
  chooses. The table is pure data, so it belongs in `umbel-core` and is tested on Linux.
- **Alternatives considered**: the time zone (no permission either, but zones such as
  `America/Bogota` don't settle it better, and the region is what people set); location
  (ruled out by spec 001 FR-021 and spec 002 FR-006); population instead of land area
  (closer to where plants are, but no open per-hemisphere population data of the same
  quality; the 90% land rule gives nearly the same answers, and a split country asks);
  a 50% rule (would preselect for Kenya or Colombia, where a wrong season is likely for
  many).

## R4: The first run in the app

- **Decision**: `RootView` shows a new `FirstRunView` instead of `FirstLaunchView`
  whenever the opened library's first run isn't finished. It has three steps in one
  navigation: the welcome, the hemisphere question (today's `FirstLaunchView` content, renamed
  `HemisphereStep`, now with the suggestion and its note) and the add-plant step, which embeds
  `LibrarySearch` and `PlantForm` from the add flow with a "Not now" action in place of
  Cancel. A library whose first run is finished but has no hemisphere shows just the
  hemisphere step. Kept as a defensive state (maintainer, 2027-01-01): since the fixtures
  set the hemisphere, only a damaged library reaches it, and asking the hemisphere alone
  is better than showing the welcome to someone with plants.
- **Transitions**: a push between steps; with Reduce Motion, a cross-fade. Nothing
  advances on a timer (spec FR-016).
- **VoiceOver**: each step's title is a header and takes focus when the step appears
  (`AccessibilityFocusState`); the preselected choice has the selected trait and the
  note "Suggested from your region setting" is part of the question's text.
- **Alternatives considered**: a sheet over Today (the first run would be dismissible
  by a swipe, and Today would flash empty behind it); a paged `TabView` (swipes skip
  steps and page dots read as progress).

## R5: Mockups before building (FR-017)

- **Decision**: mock up the welcome, the hemisphere question (suggested north,
  suggested south, nothing suggested), the add-plant step with "Not now", and Today
  after the first plant, in light, dark and the largest text size, with the generator
  in `docs/design/mockups/` (spec 001's batch), and record the choice in
  `docs/design/README.md` before any of them is built. The welcome's words and the
  privacy sentence are drafted on the mockups and checked against the privacy notice
  (#27).
- **Rationale**: the product constraint "show rendered mockups before building a
  screen", and the maintainer's preference for seeing options rather than reading them.

## R6: Tests

- **Decision**:
  - `umbel-core`: unit tests for the region table (every code in the table, the nine
    across the equator, world regions and unknown codes give nothing) and for the
    finished rule (every combination of `first_run`, hemisphere and plants).
  - `umbel-store`: the setting's values are checked; `started` with the hemisphere is
    one transaction; a library from before this feature reads as finished.
  - UI tests: `FirstRunUITests` walks each path (library kind, name only, "Not now",
    closing partway) and checks no notification prompt appears; the region is set per
    test with the launch arguments `-AppleLocale en_AU`, `en_US`, `es_EC` and
    `en_001` (SC-007); `FlowUITests.testFirstPlantFromTheLibrary` becomes SC-001's
    simulator stand-in through the welcome; `ScreensUITests` adds the first-run screens.
  - The helper `XCUIApplication.umbel(...)` walks the first run for new libraries, and
    the fixtures (`today-mixed` and the others) set the hemisphere to north and
    `first_run` to `done`, so existing tests start where they do today.
- **Rationale**: SC-001 to SC-003 need people (device runs); everything else is
  automated on the simulator and on Linux.
