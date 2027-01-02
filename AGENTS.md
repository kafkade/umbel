# Agent instructions

## Start here

Read [PRODUCT.md](PRODUCT.md), then [docs/concept.md](docs/concept.md) (why umbel
exists, what it does better, the v1 scope and the decisions log) and
[docs/roadmap.md](docs/roadmap.md). Then open the roadmap issue
([#55](https://github.com/kafkade/umbel/issues/55)): the order of work. Before a session
ends with loose ends, open a handoff issue (loose ends as a checklist, and a prompt for
the next session), put it first in the roadmap issue, and close the previous one. This
file defines how agents work; keep it consistent with those documents when the
maintainer approves a change. This is the only agent-instruction file; do not add
tool-specific copies such as `.github/copilot-instructions.md`. `CLAUDE.md` exists only
to import this file for Claude Code (`@AGENTS.md`); never add instructions to it.

Do not turn a recommendation into a decision. Ask before resolving choices that
materially affect scope, architecture, privacy, or how people's data is kept or shared.

## Current state

- Building the alpha: spec 001 "v1: daily care"
  ([#1](https://github.com/kafkade/umbel/issues/1)) is accepted and being implemented
  on its tasks ([tasks](specs/001-v1-daily-care/tasks.md)). The architecture
  ([ADR 0001](docs/adr/0001-app-architecture.md)) and data model
  ([ADR 0002](docs/adr/0002-data-model.md)) are accepted. The workspace, the UmbelKit
  package and the Xcode project exist; the app is still an empty window.
- **umbel** is lowercase everywhere: wordmark, display name, docs, and prose, even at
  the start of a sentence. The endorsement line is **by kafkade**. Bundle identifier:
  `com.kafkade.umbel`.
- The files in `brand/` are generated upstream, in kafkade's private brand repository,
  and copied in. Never edit them here; CI checks each against `brand/SHA256SUMS`. Ask the
  maintainer for any change to the mark or icons.
- iPhone first, then iPad and Mac, with a companion Apple Watch app. House plants only
  in v1; the garden comes later.

## Product constraints

1. **Care that listens, calmly.** Reminders adapt to what the person observes and to the
   plant's history; they never nag. No streaks, guilt, or badges that count up. At most
   one notification a day, and only when something is due.
2. **Free, with no account.** No premium tier, upsell, in-app purchase, sign-up, or
   umbel server. Every feature works for everyone.
3. **Private by construction.** No analytics, crash reporting, ads, or third-party SDKs.
   The person's data is never sold or shared with anyone. **All data is encrypted at
   rest through kafkade-core**, photos included; don't build umbel's own encryption,
   backup or sync. Until kafkade-core's encrypted storage lands, use only test data.
   The alpha uses no network at all; any later network use (library updates, weather,
   bring-your-own-key AI) is opt-in, sends nothing identifying, and is stated in the
   privacy notice.
4. **Your data stays yours.** Export in open, documented formats, backups, and deletion,
   through kafkade-core. Sharing care between two people works across different Apple
   accounts with no umbel account ([kafkade-core#48](https://github.com/kafkade/kafkade-core/issues/48)).
5. **Calm, fluid design.** One Today list; done, snooze or skip in one gesture. Show
   rendered mockups to the maintainer before building a screen. VoiceOver, Dynamic Type
   and Reduce Motion from the start.
6. **No copied code or data.** Planta and every other plant app are references for
   behaviour only, never sources of code, text, care data, design, or assets, even where
   a licence would allow it. Care data comes from sources that are free to read, use and
   reference (extension services, papers, open databases); they don't need an open
   licence. umbel writes its own values in its own words and credits every source. It
   never copies a source's text, tables or images, never extracts a database wholesale,
   and never uses another plant app's data. umbel's own library is CC0 and ships inside
   the app, so it works offline. Write new code.
7. **Apple-native.** SwiftUI and platform APIs first. Distributed through the App Store,
   free.
8. **Incremental delivery.** Build the requested slice end to end. No speculative
   servers, sync, garden or AI features ahead of the roadmap.
9. **Open source.** AGPL-3.0-only with the [names policy](TRADEMARKS.md). Outside code
   isn't accepted yet. Keep code and docs public-ready; never commit personal data
   (including real plant photos or a real plant list), secrets, or signing material.

## Working on the maintainer's devices

- UI tests run on their own simulator, never the one other kafkade apps' UI tests use;
  check `ps` for another project's `xcodebuild` UI run before starting one.
- Using the keyboard or mouse during a Mac UI test ends Automation Mode; such failures
  aren't evidence of a bug.
- Never use the maintainer's real plants, photos or history as test data.

## Architecture boundaries

Decided in [ADR 0001](docs/adr/0001-app-architecture.md) (accepted 2026-12-29): a
SwiftUI app over a small pure Rust core bound with UniFFI, on kafkade-core.

- **`umbel-core`** (Rust): pure, no I/O, no clock: the care schedule (next check,
  check-in effects, learned interval, seasons, pinned schedules) and library lookups.
  Dates and the hemisphere are passed in. Property-tested on Linux.
- **`umbel-store`** (Rust): records on kafkade-core's `kafkade-store`, never opened
  without a key; kept out of `umbel-core`.
- **`umbel-ffi`** (UniFFI 0.33) and **`UmbelKit`** (Swift package): the bindings behind
  one serial actor, the only Swift code that talks to Rust.
- **Swift**: all UI, notifications, camera and photos, Keychain and file protection
  through `KafkadeKit`. One multiplatform target (iPhone, iPad, Mac) from XcodeGen,
  floor iOS and macOS 26. Widgets and the Watch (1.2) read a snapshot the app writes to
  an App Group and don't link Rust.
- **Data** ([ADR 0002](docs/adr/0002-data-model.md), accepted 2026-12-29): the person's
  encrypted library (state for plants, places, plans and settings; an append-only event
  log for history; photos inside, metadata stripped) and a separate read-only CC0 care
  library in the bundle. Checks and waterings are separate events; the schedule is
  computed by `umbel-core` and only cached. Never write anything personal to the care
  library.
- **Boundary rules**: Rust is called off the main actor and never per frame; panics
  unwind into errors, never across the boundary; the core returns explanations as data
  and Swift words them.

## Spec-Driven Workflow

umbel uses [Spec Kit](https://github.com/github/spec-kit) v1.5.0 with the kafkade
preset (`presets/kafkade` in `kafkade/agentkit`, v1.4.0, with Spec Kit's Git extension),
adopted 2026-12-29.
`.specify/memory/constitution.md` points back to this file; this file stays
authoritative. The Claude integration's skills in `.claude/skills/` serve both Claude
Code and Copilot CLI.

Choose the lightest layer that is safe:

1. **Release contract:** there is no `docs/release-alpha.md` yet. Until there is,
   requirements are cited by these IDs: **V1-1 to V1-9**, the table in
   [docs/concept.md](docs/concept.md#v1-daily-care). The GitHub milestone is
   "Alpha — v1: daily care". Scope changes need maintainer approval and matching
   updates to the concept and the milestone.
2. **Issue:** the default for one PR-sized change, with scope, requirement IDs, and
   acceptance criteria. The feature form's "Needs a spec?" checklist lists the
   triggers for layer 3; confirm it during triage.
3. **Spec Kit feature** in `specs/NNN-short-name/`, created with `/speckit-specify`,
   `/speckit-plan`, `/speckit-tasks`, and `/speckit-implement`. Required when a change
   touches persisted data or formats (plants, care history, the care library and their
   migrations); encryption, backup, sync or sharing; the network; adds a user journey;
   spans several PRs; or has open decisions with real trade-offs. Issues that need one
   carry the `spec` label.
4. **ADR** in `docs/adr/` for lasting trade-offs found while planning; `Proposed`
   until the maintainer accepts it.

Run one Spec Kit command per maintainer request, then stop. The maintainer accepts the
spec before planning and the plan before tasks, and separately authorizes
implementation. Record an approval in an artifact's Approval table only when the
maintainer states it. Optional `/speckit-clarify`, `/speckit-analyze`, and
`/speckit-checklist` runs do not replace approval.

Each Spec Kit feature lives on its own branch. `/speckit-specify` creates
it through Spec Kit's Git extension, from the default branch, with the same
`NNN-short-name` as its spec directory. Use `/speckit-kafkade-switch` to move
between features: it stashes unfinished work under the branch's name,
switches, fast-forwards, restores that branch's stash, and points
`.specify/feature.json`, which Git ignores, at the branch's spec. The preset
replaces the extension's auto-commit with `/speckit-git-commit`, which stages
the work and proposes a commit without making it. Do not edit
generated files under `.specify/` or `.claude/skills/` by hand; change the
preset in agentkit and update it with `specify preset update`. Spec Kit's
scripts need a Python with PyYAML: if a command reports that PyYAML is
required, set `SPECKIT_PYTHON_EXECUTABLE` as the preset README describes
rather than installing packages into the system Python.

## Specs and releases

A spec is not a release. Specs and issues add user-facing entries under `Unreleased`
in `CHANGELOG.md` as they merge. The maintainer cuts a release when a milestone's
tracking issue (label `release`) is done, or a build is worth installing; umbel has no
release procedure beyond that yet. Every issue carries the bump it implies
(`semver:major`, `semver:minor`, `semver:patch` or `semver:none`); choose the release's
bump from what accumulated:

- Before 1.0: features or incompatible changes bump the minor version; fixes-only
  releases bump the patch.
- From 1.0: Semantic Versioning, with incompatible changes as major.

Release notes name the specs they include and call out persisted format changes that
older builds can't read. The data schema version, once it exists, stays independent of
the app version.

## Git Policy

**Agents never create a commit; the maintainer makes every one.** Within
that rule, agents may:

- read Git state, and `git fetch`;
- stage with `git add`;
- create and switch branches with `git switch`, `/speckit-specify`, and
  `/speckit-kafkade-switch`;
- `git stash push` with a message, and `git stash pop` or `git stash apply`;
- update with `git pull --ff-only`;
- push a feature branch the maintainer has committed to, with
  `git push -u origin <branch>` the first time.

Agents never commit or amend, merge, rebase, cherry-pick, revert, reset,
restore or check out files over changes, clean, tag, drop or clear stashes,
delete branches, force-push, or push the default branch. They don't create or
change pull requests, issues, or milestones unless the maintainer asks.

After each change, stage it and propose a commit as `/speckit-git-commit`
describes: show the staged files and a ready `git commit -m '…'` command with
a message in this repository's commit style, then stop. The maintainer
reviews, edits, and runs it.

Don't use Git worktrees: work in this folder, one feature branch at a time.

## Pull requests and changelog

- PR titles use conventional commits, with a scope when useful: `feat(care): …`,
  `fix(plants): …`, `docs: …`, `test: …`, `refactor: …`, `chore: …`.
- Fill every section of `.github/pull_request_template.md`.
- Add user-facing changes under `## [Unreleased]` in `CHANGELOG.md`.

## CI and branch protection

Repository settings, labels, milestones, and branch protection are managed with
OpenTofu in `kafkade/github-infra` (`repos/umbel/`). `.github/workflows/ci.yml` has
the child jobs `Markdown` (checks `brand/SHA256SUMS`, then lints Markdown), `Rust`
(Linux, `scripts/check-rust.sh`) and `Apple` (Xcode 27: care library, UmbelKit and its
tests, the app's unit tests, then `check-no-network.sh`; never UI tests), and the
aggregate **`CI Pass`**, which needs every child job; add each new job to its `needs`.
`Apple` runs on the maintainer's Mac when the repository variable `MACOS_RUNNER` (a JSON
list of runner labels) is set and the code is this repository's own; otherwise, and for
forks, on GitHub's `macos-latest`, where it fails clearly if Xcode 27 is missing. XcodeGen
is pinned with its checksum in the workflow. `CI Pass` is required in github-infra only after it is proven
([#4](https://github.com/kafkade/umbel/issues/4)). Renaming `CI Pass` later needs the
matching github-infra change, or PRs are blocked. Always flag it. Workflows SHA-pin
actions and use only the allowlist (`actions/checkout`); run tools as shell steps with
locked versions and checksums. Node is pinned in `.node-version`, `package.json` and the
workflow (with its checksum); change all three together. `package.json` overrides
`katex` to `^0.18.2` (a low-severity advisory below 0.18.2) because `markdownlint-cli2`
reaches an older KaTeX through `micromark-extension-math`; remove the override once that
package accepts a patched KaTeX.

## ADRs

Architecture decisions live in `docs/adr/NNNN-short-title.md` with a status
(Proposed, Accepted, Superseded). Only the maintainer accepts an ADR.

## Validate

```sh
shasum -a 256 -c brand/SHA256SUMS
npm ci --ignore-scripts --no-fund --no-audit
npm run lint:markdown
```

The app (Rust 1.100.1 from `rust-toolchain.toml`, Xcode 27, XcodeGen):

```sh
bash scripts/check-rust.sh       # fmt, clippy -D warnings, tests (any host)
bash scripts/build-library.sh    # care-library.db into apple/umbel/Resources/
bash scripts/build-umbelkit.sh   # UniFFI bindings and UmbelFFI.xcframework (--debug for speed)
bash scripts/test-umbelkit.sh    # UmbelKit tests on macOS
bash scripts/test-app.sh         # app unit tests on the "umbel UI" simulator (no UI tests)
bash scripts/test-ui.sh          # UI tests on the "umbel UI" simulator; hands off keyboard and mouse
bash scripts/check-no-network.sh # the Release build links and imports no networking (FR-033)
bash scripts/privacy-scan.sh     # PrivacyUITests, then kafkade-scan over the container and logs
```

`xcodegen --spec apple/project.yml` generates `apple/umbel.xcodeproj` (ignored); the test
scripts run it. Its `Package.resolved` is tracked: it's the kafkade-core pin the app builds
with and kafkade's version check reads. A kafkade-core upgrade changes the version in
`apple/project.yml` and `apple/UmbelKit/Package.swift` and both `Package.resolved` files. Put your team id in the ignored `apple/Config/Local.xcconfig` for device
builds.

### UI tests

- After any Rust change, run `bash scripts/build-umbelkit.sh --debug` before the app or UI
  tests; they use the last built `UmbelFFI.xcframework`.
- Run UI tests only through `scripts/test-ui.sh`. It refuses to start while another
  project's `xcodebuild` test run is active (try again when it ends), uninstalls umbel first
  (so notification permission starts unasked), and passes extra arguments through, for
  example
  `-only-testing:umbelUITests/TodayUITests -resultBundlePath /tmp/run.xcresult`; naming
  tests with `-only-testing` runs only those.
- It runs with `-quiet`, so read results from the bundle:
  `xcrun xcresulttool get test-results tests|activities --path <bundle>` and
  `xcrun xcresulttool export attachments --path <bundle> --output-path <dir>` for
  screenshots and the app's element hierarchy.
- Simulator stand-ins for the device runs: `PerformanceUITests` (SC-007's baseline, read
  with `xcrun xcresulttool get test-results metrics --path <bundle>`), `FlowUITests`
  (SC-001 and SC-002), and `ReminderDeliveryUITests` (about six minutes; only with
  `TEST_RUNNER_UMBEL_DELIVERY=1`). `PrivacyUITests` runs only through
  `scripts/privacy-scan.sh`.
- Debug builds take launch arguments for tests: `-umbel-fresh` (a new, empty library),
  `-umbel-fixture today-mixed|care-due|twenty-plants|two-hundred-plants`,
  `-umbel-today YYYY-MM-DD` (the fixture's day), `-umbel-simulate needs-repair|damaged|locked`,
  `-umbel-appearance dark`, and `-umbel-skip-permission`. A fixture's library has its
  hemisphere (north) and a finished first run, so it opens on Today;
  `XCUIApplication.umbel()` walks a new library's first run (Get started, Northern,
  "Not now"). Set the device's region for the first run's suggestion with the system's
  own `-AppleLocale en_AU` (or `en_US`, `es_EC`, `en_001`).
- The simulator doesn't apply `XCUIDevice.shared.appearance` to the app: use
  `XCUIApplication.umbel(dark: true)`, which passes `-umbel-appearance dark`, and check
  the screenshot.
- `app.audit()` in `apple/umbelUITests/Audit.swift` runs every accessibility check; the
  only findings it skips, and why, are listed there. Audit sheets at the medium detent with
  `auditSheet`.
- `ScreensUITests` walks every main screen in light, dark and AX5; turn its run into
  `docs/design/screens/` with `bash scripts/screens.sh <bundle>`.
