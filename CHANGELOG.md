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
- AGPL-3.0-only licence and the names policy.
- Spec Kit with the kafkade preset.
- The roadmap (`docs/roadmap.md`), its milestones and issues.
- The app's foundation: a SwiftUI app for iPhone and Mac over a Rust core, with your
  plants kept in a library encrypted on the device through kafkade-core. It never opens
  without its key, never replaces a library it can't open, and asks before repairing one.
- The first launch asks which half of the world your plants are in, so it knows when
  winter is; umbel never asks for your location.
- Plants: add a plant by searching the care library (by accepted, common or trade name,
  or a synonym), or with just a name; a photo, a room and notes are optional. Plants
  appear as a catalogue of photos, filtered by room. Edit, move (umbel asks whether the
  light changed), archive, restore and delete with a confirmation.
- Rooms: add, rename, reorder, and remove once empty.
- Photos are resized and re-encoded with every bit of metadata, location included,
  removed before they're stored.
- Care details: each value marked as yours or the library's, with your own values for
  light and dryness kept across library updates; toxicity for cats, dogs and people, with
  unknown never shown as safe and a call to a vet or poison service; every source cited.
- The care library: a general entry and the first 10 plants, every value sourced, CC0.
