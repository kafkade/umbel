# The care library

umbel's built-in care library: one YAML file per plant, written by umbel from cited
sources and published under CC0. `bash scripts/build-library.sh` checks every file and
builds `care-library.db`, which ships inside the app and works offline. The evidence
behind the values is in [plant-care-science.md](../docs/research/plant-care-science.md),
and the sources in [care-data-sources.md](../docs/research/care-data-sources.md).

## An entry

Each file is named after the plant's accepted name and holds, as `crates/build-library/src/entry.rs`
defines and checks:

- **The plant:** `species_id` (its accepted World Flora Online id), `accepted_name` and
  `rank`. A plant usually sold under an older name keeps that name as a synonym, and the
  file says "Usually sold as …".
- **Care:** `light_group` (low, medium or high), `dryness_target` (top, half or full),
  `first_check`, `recheck` and `limits` in days, and `rest`.
- **Names:** the accepted name, synonyms from WFO, trade names, and common names that the
  cited source uses.
- **Toxicity** for cats, dogs and people: `toxic`, `non_toxic` or `unknown`, with the
  part and the effects where a source gives them.
- **Sources** for every value, each with its evidence level (strong, consensus, moderate
  or heuristic).
- **`reviewed_on`**, the date of the maintainer's review.

`general.yaml` holds the starting values for a plant added without a kind.

## Rules

- **Own words.** Write values and notes in umbel's own words and cite where they come
  from. Never copy a source's text, tables or images, never extract a database
  wholesale, and never use another plant app's data (AGENTS.md, constraint 6).
- **Check bands** follow the plant's group in plant-care-science.md, with their limits:
  likes to stay moist 1–3 and 1–2 days (limits 1–10), most foliage plants 3–5 and 2–3
  (2–14), drought-tolerant 5–7 and 3–7 (4–30).
- **Dryness** follows the cited profile: kept evenly moist or watered when the top dries
  is `top`; dry between waterings is `half`; dry completely, as for most succulents, is
  `full`.
- **Rest:** `rest: winter` only where a source says the plant goes dormant or truly rests,
  not where it only says to water less in winter.
- **Toxicity** for cats and dogs only where ASPCA lists the species, a WFO synonym of it,
  its genus, or the genus of its former WFO name, or where an NC State Extension species
  or genus profile flags cats or dogs. Another species in the same genus doesn't count.
  People stay `unknown`. Anything else stays `unknown`, which umbel never shows as safe.
  `serious` is kept for sources that say to see a vet at once, such as lilies for cats.
- **Review:** new entries arrive without `reviewed_on`; only the maintainer sets it,
  after reviewing the entry against its sources.
- **Never** write anything personal into the library.

`crates/build-library/tests/library.rs` checks that each plant in the 50-plant benchmark
([docs/research/benchmark](../docs/research/benchmark/)) is found by the name it is sold
under.
