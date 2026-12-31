# 0003: The care library's format, versions and attribution

**Status**: Accepted (2026-12-31, by the maintainer, with the choices below). Issue
[#42](https://github.com/kafkade/umbel/issues/42).

## Context

[ADR 0002](0002-data-model.md) made the care library a separate, read-only database keyed
by World Flora Online id, CC0, shipped in the app bundle and replaced whole, with the
person's own values kept on their plants (D-01, D-09, D-10). It left the library's format
and update path to this ADR. Milestone 1.3 grows the library: requests from the app
([#43](https://github.com/kafkade/umbel/issues/43)), corrections
([#46](https://github.com/kafkade/umbel/issues/46)), a reviewed enrichment pipeline
([#44](https://github.com/kafkade/umbel/issues/44)) and updates between app releases
([#45](https://github.com/kafkade/umbel/issues/45)), umbel's first network use. This ADR
fixes what those build on; each still gets its own spec.

What exists after the alpha:

- **Source files:** one YAML file per plant in `library/`, named after its accepted name,
  plus `general.yaml`. [library/README.md](../../library/README.md) holds the rules for
  writing them, and `crates/build-library/src/entry.rs` checks each file: values, names,
  toxicity per animal, and sources per field with an evidence level.
- **The built database:** `scripts/build-library.sh` writes `care-library.db` (schema in
  `crates/umbel-store/src/care_library.sql`) into the app's resources. It isn't committed.
  `meta` holds `library_version` (always 1 so far), `built_on`, `licence` (checked to be
  `CC0-1.0` when the app opens it) and an unused `wfo_release`.
- **Overrides:** a plant's own light group, dryness target and rest are columns on the
  plant and its care plans; the schedule is a cache that can be rebuilt
  ([ADR 0002](0002-data-model.md) D-05, D-09).
- **The decisions on sources** ([care data sources](../research/care-data-sources.md#decisions),
  2026-12-29): sources must be free to read, use and reference, with attribution; umbel
  writes its own values in its own words; umbel's library is CC0 and ships whole inside
  the app.
- **Reviews:** an entry carries `reviewed_on` only once the maintainer has reviewed it;
  the build accepts entries without it.

## Decision

| ID | Decision | Status |
| --- | --- | --- |
| D-01 | **The YAML files are the library.** One file per entry in `library/`, in this repository (the maintainer, 2026-12-31), CC0, is the source of truth that people read, review and diff. `care-library.db` is built from them and never edited or committed. The YAML schema is documented in `library/README.md` and enforced by `build-library`; the database schema in `care_library.sql`. Both formats are open and documented, and anyone may read them. | Accepted |
| D-02 | **An entry's identity is its accepted WFO id, and it never disappears.** When a new WFO release renames or merges a species, the entry moves to the new accepted id, and the old id stays as an alias (a new `alias` table: `old_id → species_id`). Lookups by id resolve aliases first, so a plant whose `species_id` is an old id keeps its care values and its toxicity. A published id is never reused for another plant. | Accepted |
| D-03 | **Two version numbers.** `schema_version` (new in `meta`) counts changes to the database's tables; the app reads only the versions it knows. `library_version` counts published libraries, rising by one for each, whatever changed. Neither follows the app's version, as [ADR 0002](0002-data-model.md) D-10 already says for the library. `wfo_release` records the WFO Plant List the names were checked against. | Accepted |
| D-04 | **A library update replaces the database whole** ([ADR 0002](0002-data-model.md) D-09): the person's own values stay on their plants and win, and every cached schedule is recomputed. A plant that follows the library's value takes the new one; nothing is migrated. The person sees it two ways (the maintainer, 2026-12-31): on the plant's care details, a value marked as the library's shows the library version it came from; and after an update that changed a value one of their plants follows, Today shows one quiet note, once, saying how many plants have updated care and opening them, gone when read or dismissed. Never a notification, and nothing when no plant changed. | Accepted |
| D-05 | **Provenance per field.** Each value keeps its sources, as now: citation, URL, access date and evidence level (`strong`, `consensus`, `moderate`, `heuristic`). Added: the source's own licence where it is a dataset (WFO and Wikidata are CC0), and the WFO release for names. `reviewed_on` stays per entry, set only by the maintainer. | Accepted |
| D-06 | **Only reviewed entries are published.** `build-library --release` refuses any entry without `reviewed_on`, and any source without a citation and an evidence level. Drafts may exist in `library/` and build for development, but no published library, bundled or downloaded, contains one. | Accepted |
| D-07 | **One licence per database.** The library umbel writes is CC0, and the app refuses any other `licence` in its `meta`, as now. If a CC BY source (WCVP, Trefle's own data) is ever used, after the maintainer accepts its conditions and the App Store question, it becomes a separate collection with its own database, licence and attribution screen, never mixed into the CC0 entries. | Accepted |
| D-08 | **Attribution, offline.** The app credits sources from the database alone: each plant's care details list its entry's sources, as now, and a new list in Settings › About credits every source the library uses. The repository keeps the same credits in the YAML files. CC0 needs no credit; umbel gives it anyway, so provenance stays visible. | Accepted |
| D-09 | **Published libraries are releases of this repository**, tagged `library-vN`, each with the built database, its SHA-256, a signature, and notes listing what was added, changed or corrected (generated by comparing with the previous release). The app bundles the release it was built with. Downloading later ones is #45's, opt-in and spec'd; the app checks an Ed25519 signature (the maintainer, 2026-12-31) against a public key it ships, keeps the bundled database as a fallback, and uses the newest library it can verify and read. | Accepted |

### Choices made by the maintainer

Decided 2026-12-31, from the options this ADR proposed:

1. **Where the library lives:** in this repository, next to the code that reads it, with
   `library-vN` tags keeping its releases apart from the app's (D-01, D-09). Not a
   sibling repository.
2. **How downloads are verified:** an Ed25519 signature, the key held by the maintainer
   outside the repository and its public half shipped in the app (D-09). A checksum alone
   would prove only that a download is complete.
3. **How the person hears about an update:** both the library version on care details and
   one note on Today after an update that changed any of their plants (D-04).

## Consequences

- Reviewing a library change is reviewing a text diff of YAML files; the database is
  reproducible from them.
- A plant never loses its care values when botanists rename it, at the cost of an
  `alias` table and a lookup through it.
- The app's version, the library's version and the database's schema move
  independently: an app can read a newer library with the same `schema_version`, and a
  new `schema_version` needs a new app.
- Publishing needs every entry reviewed, which keeps the maintainer in the loop for each
  release (#44's pipeline proposes, the maintainer reviews).
- Signing adds a key to keep safe, outside the repository, and a step to each release.
- Nothing about the person ever reaches the library or its releases: updates are a plain
  download, and requests and corrections are separate (#43, #46).
- Today gains one occasional note, so the app must remember which library version each
  plant's values were last shown from; it stays on the device, in the person's library.

## Alternatives considered

- **The database as the source of truth, edited with tools:** no build step, but binary
  diffs can't be reviewed in a pull request.
- **One large JSON or CSV file:** easy to export, but every change touches one file, and
  per-field sources don't fit a table.
- **Incremental updates (patches between versions):** smaller downloads, but more states
  to test; the whole database for 50 plants is well under a megabyte, and a few thousand
  plants would still be a few megabytes.
- **Keying entries by umbel's own ids instead of WFO's:** stable without aliases, but
  every lookup and every source would need a mapping to the names botanists use.

## Follow-ups

- Add `schema_version` and the `alias` table, `build-library --release`, and the
  per-source licence and WFO release (a small change to `build-library` and
  `care_library.sql`, with tests).
- The list of every source in Settings › About (D-08).
- Release notes for `library-vN`, generated from the previous release.
- #45's spec: the download, opt-in, verification and fallback, the note on Today and the
  library version on care details, and the privacy notice.
- #43, #46 and #44's specs: the request and correction channel, and the pipeline.
