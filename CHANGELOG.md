# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Concept: why umbel exists, what it does better than today's plant-care apps, and the
  scope of v1 (2026-12-29).
- The umbel mark and brand assets: three uneven stalks with the ember dot as the newest
  bud, on Leaf.
- The app icon: the umbel mark, redrawn as cut paper, on iPhone and Mac in light, dark,
  tinted and clear; system controls take umbel's leaf green.
- AGPL-3.0-only licence and the names policy.
- Spec Kit with the kafkade preset.
- The roadmap (`docs/roadmap.md`), its milestones and issues.
- The app's foundation: a SwiftUI app for iPhone and Mac over a Rust core, with your
  plants kept in a library encrypted on the device through kafkade-core. It never opens
  without its key, never replaces a library it can't open, and asks before repairing one.
- A first run for someone new (spec 002): a short welcome that says what umbel is and
  that your plants are encrypted on your device and never sold or shared, with no
  account; which half of the world your plants are in, suggested from the device's region
  setting (never its location) and yours to change; then straight into your first plant,
  which you see on Today. "Not now" takes you to Today, and the first run never comes
  back.
- Plants: add a plant by searching the care library (by accepted, common or trade name,
  or a synonym), or with just a name; a photo, a room and notes are optional. Plants
  appear as a catalogue of photos, filtered by room. Edit, move (umbel asks whether the
  light changed), archive (and show archived plants to restore them), restore and delete
  with a confirmation.
- Rooms: add, rename, reorder, and remove once empty.
- Photos are resized and re-encoded with every bit of metadata, location included,
  removed before they're stored.
- Care details: each value marked as yours or the library's, with your own values for
  light and dryness kept across library updates; toxicity for cats, dogs and people, with
  unknown never shown as safe and a call to a vet or poison service; every source cited.
- The care library: a general entry and the first 10 plants, every value sourced and
  reviewed, CC0.
- The care library covers all 50 benchmark house plants, from Boston fern to bird's nest
  fern, found by their current, former or common names, every value sourced and reviewed.
  Fiddle-leaf fig is now marked toxic to cats and dogs, and peacock plant and prayer plant
  non-toxic, from the ASPCA's entries for their genus.
- Today: the plants to check, in Due, Earlier (overdue, never red) and Done today, each
  with a plain reason that says *check*, never *water*, and its rhythm mark. A new plant
  shows at once for a first look; archived and later plants stay off it. Swipe or use the
  row menu to snooze (tomorrow, in 2 days, or a day you choose) or skip; every action
  says what moved and can be undone. When everything is checked, Today shows the next
  check.
- Check in: swipe right or use the row menu, then say how the soil feels about 5 cm down.
  *Dry enough* records the watering in the same step; *still damp* names the day of the
  next check, sooner for plants that like moist soil; *not sure* asks again tomorrow. A
  symptom (droopy, yellow leaves, brown tips, pests) brings the next check sooner and
  never tells you to water; droopy with damp soil suggests checking the drainage and the
  roots. Feeding, root checks and turning are marked done without a soil question; a feed
  records what you used and how strong.
- A rhythm that learns each plant: every watering cycle's checks move the rhythm halfway
  towards what they showed, within the kind's limits; snoozes, skips and late checks can
  only shorten it. Moving, repotting or new light make umbel less sure and check sooner
  for a while. Pin a schedule to stop learning; unpin to start again.
- The plant page: the next check and why ("About every 6 days, learned from 4 checks"),
  Check in, Photo and Note, the drying rhythm as a sketch of your checks, the newest
  photos and log entries, and a "…" menu to edit, pin, record a change, archive or
  delete.
- Seasons: once you've chosen your half of the world, checks come a little later in the
  darker months, at most a quarter, without counting a rhythm learned in winter twice.
  Plants whose kind rests aren't fed while they rest. Turn seasons off, or feeding on, for
  each plant in its care details.
- History and photos: each plant's care log, newest first; swipe an entry to correct the
  day it happened or remove it, and the original stays, marked, while the schedule
  follows. Notes, and a photo timeline by month with captions.
- A daily reminder, off until you turn it on: at most one a day at the time you choose,
  9:00 unless you change it, only when something needs a check. It says how many plants,
  never their names, and keeps coming for four weeks even if you don't open umbel. One
  that has already come never comes again that day, whatever you change.
