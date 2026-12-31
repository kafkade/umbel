# Care data sources

Research spike for [#7](https://github.com/kafkade/umbel/issues/7): which plant-care data
umbel can ship in its built-in library ([#15](https://github.com/kafkade/umbel/issues/15),
V1-7) and grow later ([#42](https://github.com/kafkade/umbel/issues/42) to
[#46](https://github.com/kafkade/umbel/issues/46)). The evidence behind the care values
themselves is in [plant-care-science.md](plant-care-science.md).

Status: research, 2026-12-29. Sources accessed 2026-12-29. **This is not legal advice**;
the licence readings below are a starting point for the maintainer, not clearance.

## Summary

- **This review found no open-licensed source of house-plant care data that umbel can
  ship.** Open botanical databases are strong on names and weak or silent on indoor care.
  The one open house-plant care dataset found, Loam, is the database of another plant app,
  which AGENTS.md rules out as a source whatever its licence.
- **Names are covered under CC0:** the World Flora Online Plant List resolves all 50
  benchmark plants, and Wikidata and GRIN Taxonomy add common names in many languages.
  CC0 brings no attribution or share-alike conditions.
- **Care values would have to be written by umbel**, field by field, from cited evidence:
  the extension services and papers in [plant-care-science.md](plant-care-science.md).
  Facts aren't protected by copyright, but prose, tables and substantial database extracts
  can be, so umbel would write its own values and wording and cite where they come from.
- **Decided 2026-12-29:** sources don't need an open licence, but must be free to read,
  use and reference with proper attribution. umbel writes its own values and credits them,
  publishes its library under CC0 and bundles it in the app, where it works offline (see
  [Decisions](#decisions)); AGENTS.md constraint 6 now says so.

## What the library needs

For each plant: accepted scientific name and synonyms, common names (in several
languages), light, how dry the medium gets before watering, humidity, temperature
(minimum and range), fertilising, rest or dormancy, growth habit, and toxicity to cats,
dogs and people, kept separate. Later, for the garden: frost hardiness, sowing windows
and harvest.

## Sources

Verdicts are for umbel's use: bundling in an AGPL-3.0 app distributed free on the App
Store, with the data also published in the repository.

- **Ship:** can be bundled under its licence.
- **Conditional:** usable only after a specific condition is met (attribution,
  provenance review, or an App Store licence question).
- **Reference only:** a source for umbel-written values, credited; never imported, copied
  or systematically extracted. It must be free to read; where its terms limit reuse
  (ASPCA, Perenual), umbel only states facts in its own words and links to it.

"Verified" means the licence was read at its source on 2026-12-29 (dataset metadata,
licence file or terms page).

### Names and taxonomy

| Source | What it has | Licence | Verdict |
| --- | --- | --- | --- |
| [World Flora Online Plant List](https://zenodo.org/records/25488478) | Accepted names and synonyms for all plants; bulk files; about twice a year (December 2026 release published 2026-12-21) | CC0, verified in the Zenodo record. Covers the plant list, not all text and images on the WFO portal | **Ship.** The backbone for names |
| [Wikidata](https://www.wikidata.org/wiki/Wikidata:Data_access) | Common names in many languages, taxon links to other databases; API and dumps | Structured data CC0 ([copyright page](https://www.wikidata.org/wiki/Wikidata:Copyright)) | **Ship** for names; check quality per entry |
| [GRIN Taxonomy](https://npgsweb.ars-grin.gov/gringlobal/taxon/taxonomysearch) | Cultivated and economic plants: names, synonyms, common names in several languages | CC0, verified in its [GBIF dataset metadata](https://api.gbif.org/v1/dataset/66dd0960-2d7d-46ee-a491-87b9adcfe7b1) | **Ship** |
| [ITIS](https://www.itis.gov/about_itis.html) | Names and taxonomy; full download | CC0, verified on its about and policy pages ("the entire database is available for download and use under CC0") | **Ship** |
| [USDA PLANTS](https://plants.usda.gov/) | US names, synonyms and distribution; few tropical house plants | CC0, verified in its [GBIF dataset metadata](https://api.gbif.org/v1/dataset/705922f7-5ba5-49ab-a75d-722e3090e690) (hosted by GBIF for USDA NRCS); photos have their own licences | **Ship** for names. Not measured: GBIF's copy isn't indexed for name search |
| [WCVP / POWO (Kew)](https://powo.science.kew.org/) | Global checklist of vascular plants, native ranges | CC BY 4.0, verified in its [GBIF dataset metadata](https://api.gbif.org/v1/dataset/f382f0ce-323a-4091-bb9f-add557f3a9a2) | **Conditional:** attribution, and the CC BY App Store question below. WFO covers the same need under CC0 |
| [GBIF](https://www.gbif.org/) | Name matching, occurrences | Per dataset (CC0, CC BY, CC BY-NC) | **Conditional:** keep each dataset's licence |

### Care data

| Source | What it has | Licence | Verdict |
| --- | --- | --- | --- |
| [Loam Care Data](https://github.com/solveitsimply/loam-care-data) | 358 plants (`dist/species.json`, generated 2026-07-20): light, humidity, moisture bands, care notes, some toxicity notes | ODbL 1.0, verified in its licence file. Its README says the Loam iOS app bundles this export; values written by its author "from general horticultural knowledge", with no source per value | **Excluded:** another plant app's care data (AGENTS.md constraint 6). Measured below only as a comparison |
| [Trefle](https://trefle.io/) | Names, distribution and sparse growth fields: its site reports growth data for about 1.5% of species | Current service: its own data CC BY 4.0 ([terms](https://trefle.io/terms)); the [2020 dump](https://github.com/treflehq/dump) is archived and says ODbL | **Conditional,** and too sparse for care |
| [OpenPlantDB](https://github.com/cwfrazier1/openplantdb) | About 300 garden crops: germination, sowing windows relative to frost, sun, water | CC0, verified in its licence file. Active (pushed 2026-12-29) | **Conditional** for the garden (1.4): validate against extension sources first |
| [EIVE 1.0](https://zenodo.org/records/7534792) | European indicator values (light, moisture, temperature) for wild plants | CC BY 4.0, verified in the Zenodo record | **Reference only** for umbel: wild-habitat indicators don't translate into indoor care |
| [TRY](https://www.try-db.org/) | Measured plant traits | Public data CC BY; the site was down on 2026-12-29, so not verified | **Reference only** until verified; traits aren't care advice |
| [NC State Extension Plant Toolbox](https://plants.ces.ncsu.edu/) | 46 of the 50 benchmark plants: structured light, drainage and poison fields; water, humidity, temperature and rest in prose | Photos carry individual CC licences; no open licence found for the text and fields | **Reference only.** The best single evidence source for house-plant care, cited, never copied |
| [Missouri Botanical Garden Plant Finder](https://www.missouribotanicalgarden.org/plantfinder/plantfindersearch.aspx), [RHS](https://www.rhs.org.uk/) | Growing conditions, hardiness | No open licence found | **Reference only** |
| [Practical Plants](https://practicalplants.org/) | Cultivation and uses, mostly outdoor | CC BY-SA 3.0, with some CC BY-NC-SA and imported PFAF text | **Reference only** |
| [Plants For A Future](https://pfaf.org/) | Cultivation, uses, mostly outdoor | Text copyrighted; older database CC BY-NC-SA | **Reference only** (non-commercial) |
| [Perenual](https://perenual.com/) | 10,000+ plants with care fields, by API | Terms restrict redistribution and data extraction | **Reference only;** proprietary |
| [FloraDB sample](https://github.com/FloraaDB/houseplants-botanical-floradb) | House-plant care sample, full set sold | Sample CC BY-NC 4.0; full set commercial | **Reference only** (non-commercial) |
| OpenFarm | Garden crops | Shut down in April 2025 ([README](https://raw.githubusercontent.com/openfarmcc/OpenFarm/mainline/README.md)) | Gone |

Planta and other plant apps are excluded by AGENTS.md (constraint 6), whatever their terms.

### Toxicity

No toxicity database is open-licensed. All are **reference only**: cite them, link
to them, and write umbel's own entries.

| Source | Notes |
| --- | --- |
| [ASPCA Animal Poison Control list](https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants) | Species lists for cats, dogs and horses; says it isn't exhaustive. Its [terms](https://www.aspca.org/about-us/legal-information) forbid copying or reuse without written permission |
| [Pet Poison Helpline](https://www.petpoisonhelpline.com/) | Exposure descriptions; no open licence found |
| Peer-reviewed reviews | [Siroka and Svobodova, 2023](https://doi.org/10.3390/toxins15050346) (house plants and pets); [Bertero et al., 2020](https://doi.org/10.3389/fvets.2020.00487) (companion-animal poisoning by plants in Europe). Cite; check each article's licence before reusing text |
| [Poison Control (US)](https://www.poison.org/) | Human exposures; not exhaustive |
| FDA Poisonous Plant Database | Reported decommissioned in 2022 ([AHPA](https://www.ahpa.org/blog_home.asp?display=66), not confirmed by FDA); a bibliography, never a list of risks. Don't use |

What umbel's toxicity data must keep apart, from the reviews above: cats, dogs and people
separately; the plant part and the effect the sources describe; and **unknown, which never
means safe**. A genus-wide entry is used only where a source gives one: an entry records a
status for cats or dogs where ASPCA lists the species, a WFO synonym of it, its genus
("Dracaena spp."), or the genus of its former WFO name ("Calathea spp." for *Goeppertia
makoyana*), or where an NC State species or genus profile flags cats or dogs. Another
species in the same genus isn't enough, and people stay unknown (decided 2026-12-31; the
rules for entries are in [library/README.md](../../library/README.md)). Present it as information that sends any suspected
exposure to a vet or poison service, never as advice on whether to wait. The Merck
Veterinary Manual is still to be cross-checked (its pages didn't load for this review).
Details in [plant-care-science.md](plant-care-science.md#toxicity).

## Licences and the App Store

Two questions are separate here. **umbel's own code:** kafkade holds its copyright, so
kafkade can license it for the App Store, but anything AGPL-covered that kafkade doesn't
own (a dependency) brings its own obligations, such as offering the Corresponding Source
and adding no further restrictions. **Outside data:** kafkade-core's
[licensing](https://github.com/kafkade/kafkade-core/blob/main/docs/licensing.md#what-it-costs)
already says outside code needs a rule before it can ship on the App Store, and outside
data with conditions raises the same question. Both are **release gates** for 1.0, to be
settled against Apple's actual terms and the protection applied to the app, not findings
of this review:

- **CC BY 4.0 and CC BY-SA 4.0**, §2(a)(5)(B): "You may not offer or impose any
  additional or different terms or conditions on, or apply any Effective Technological
  Measures to, the Licensed Material if doing so restricts exercise of the Licensed Rights
  by any recipient" ([CC BY](https://creativecommons.org/licenses/by/4.0/legalcode.en)).
  App Store distribution comes with Apple's terms and protection. Apple's
  [standard licence](https://www.apple.com/legal/internet-services/itunes/dev/stdeula/)
  makes an exception for open-source component licences, and publishing the same data
  openly in the repository may help, but neither is a clearance. Creative
  Commons names App Store distribution as a known risk in its
  [discussion of technological measures](https://wiki.creativecommons.org/4.0/Technical_protection_measures).
- **ODbL 1.0**, §4.4 to 4.7 ([licence](https://opendatacommons.org/licenses/odbl/1-0/)):
  a public derivative database (one built from ODbL data) must stay under ODbL, with a
  machine-readable copy offered; a collective database that only keeps ODbL data alongside
  separately licensed data doesn't make the rest ODbL.
  §4.7 allows distribution with technological measures only alongside an unrestricted
  copy that is "at least as accessible to the recipient as a practical matter". The
  repository could serve as that copy, but it's a condition to meet, not a given.
- **Non-commercial (NC)** licences define non-commercial as "not primarily intended for or
  directed towards commercial advantage or monetary compensation"
  ([CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/legalcode.en)). A free
  app may qualify, but NC data would also bind anyone who forks umbel. Reference only.
- **Facts versus expression.** In the US, facts aren't protected; original selection,
  arrangement and wording can be ([*Feist v. Rural*, 1991](https://www.law.cornell.edu/supremecourt/text/499/340)).
  In the EU, the database right ([Directive 96/9/EC](https://eur-lex.europa.eu/eli/dir/1996/9/oj/eng))
  protects a database against extracting a substantial part, or repeated systematic
  extraction of small parts. So umbel can state that a plant tolerates low light and cite
  where that's documented, but must not copy a source's text or table, or rebuild a
  database row by row from it.
- **API terms are separate from data licences.** An API being open to call doesn't grant
  the right to store or redistribute what it returns (Perenual, Trefle's API terms).

CC0 data brings no attribution, share-alike or protection conditions, though each verdict
covers only the named release (the WFO Plant List file, not the WFO portal's text or
images). Data umbel writes itself would be kafkade's own.

## The 50-plant benchmark

Issue #7 asks for coverage of the 50 most common house plants. This review found no
public, dated ranking of house-plant popularity, so the list is a **representative
benchmark**, not a market ranking: common plants named across extension guides and the
sources above, spread across the main groups (aroids, succulents and cacti, ferns, palms,
prayer plants, flowering plants). It lives in
[`benchmark/plants.txt`](benchmark/plants.txt), under the names plants are usually sold
by.

| | | | | |
| --- | --- | --- | --- | --- |
| *Monstera deliciosa* | *Epipremnum aureum* | *Dracaena trifasciata* | *Ficus lyrata* | *Zamioculcas zamiifolia* |
| *Spathiphyllum wallisii* | *Chlorophytum comosum* | *Goeppertia makoyana* | *Phalaenopsis amabilis* | *Pilea peperomioides* |
| *Nephrolepis exaltata* | *Aloe vera* | *Crassula ovata* | *Echeveria elegans* | *Haworthiopsis attenuata* |
| *Schlumbergera truncata* | *Ficus elastica* | *Ficus benjamina* | *Philodendron hederaceum* | *Monstera adansonii* |
| *Rhaphidophora tetrasperma* | *Scindapsus pictus* | *Syngonium podophyllum* | *Dieffenbachia seguine* | *Aglaonema commutatum* |
| *Anthurium andraeanum* | *Alocasia macrorrhizos* | *Dracaena marginata* | *Dracaena fragrans* | *Dracaena sanderiana* |
| *Beaucarnea recurvata* | *Yucca gigantea* | *Chamaedorea elegans* | *Dypsis lutescens* | *Howea forsteriana* |
| *Pachira aquatica* | *Schefflera arboricola* | *Hedera helix* | *Hoya carnosa* | *Ceropegia woodii* |
| *Curio rowleyanus* | *Maranta leuconeura* | *Fittonia albivenis* | *Peperomia obtusifolia* | *Peperomia argyreia* |
| *Tradescantia zebrina* | *Saintpaulia ionantha* | *Kalanchoe blossfeldiana* | *Aspidistra elatior* | *Asplenium nidus* |

### Names against WFO

All 50 resolve in the [WFO Plant List, December 2026](https://zenodo.org/records/25488478):
42 are accepted names, and 8 are synonyms. 46 have synonyms recorded. The library must
store the accepted name and find a plant by any synonym or trade name:

| Sold as | Accepted in WFO, December 2026 |
| --- | --- |
| *Dracaena sanderiana* (lucky bamboo) | *Dracaena braunii* |
| *Dypsis lutescens* (areca palm) | *Chrysalidocarpus lutescens* |
| *Schefflera arboricola* (dwarf umbrella tree) | *Heptapleurum arboricola* |
| *Curio rowleyanus* (string of pearls) | *Kleinia rowleyana* |
| *Peperomia argyreia* (watermelon peperomia) | *Peperomia argyraea* |
| *Saintpaulia ionantha* (African violet) | *Streptocarpus ionanthus* |
| *Dracaena marginata* (dragon tree) | *Dracaena reflexa* var. *angustifolia* (a variety) |
| *Ceropegia woodii* (string of hearts) | *Ceropegia linearis* subsp. *woodii* (a subspecies) |

Match rule: an exact match on the species-rank name, preferring an accepted record over a
synonym, then following a synonym to its accepted taxon at any rank (two resolve to a
variety or subspecies, so the library needs infraspecific names too). Per-plant IDs are in
[`benchmark/results.csv`](benchmark/results.csv).

### Coverage

Measured on 2026-12-29 by [`benchmark/benchmark.py`](benchmark/benchmark.py), which looks
each plant up under its listed and accepted names. "Present" means the field is there and
not empty; it says nothing about accuracy. Cells are counts out of 50. No request failed
in this run (the script reports failures as "unmeasured" and then doesn't overwrite
`results.csv`).

| Field | WFO (CC0) | Wikidata (CC0) | GRIN (CC0) | NC State (reference only) | Loam (excluded; comparison) |
| --- | --- | --- | --- | --- | --- |
| Plant found | 50 | 50 | 45 | 46 | 49 |
| Synonyms | 46 | not measured | 26 | not measured | 0 |
| Common names | none | 49 (labels in 10+ languages: 50) | 43 | not measured | 49 |
| Light | none | none | none | 46 | 49 |
| Water | none | none | none | 46 (drainage field, and prose) | 49 (sensor bands) |
| Humidity | none | none | none | 32 (prose mentions) | 49 |
| Temperature | none | none | none | 31 (prose mentions) | none |
| Rest or dormancy | none | none | none | 27 (prose mentions, including "winter") | none |
| Toxicity | none | none | none | 24 (poison fields); 10 name cats or dogs | 35, not by animal |
| A cited source per value | n/a | n/a | n/a | n/a | 0 |

Not found: GRIN lacks *Dracaena trifasciata*, *Pilea peperomioides*, *Haworthiopsis
attenuata*, *Rhaphidophora tetrasperma* and *Yucca gigantea*; NC State lacks
*Spathiphyllum wallisii*, *Phalaenopsis amabilis*, *Aglaonema commutatum* and *Alocasia
macrorrhizos* by these names (it has genus pages for some). NC State's prose counts are
keyword matches, an upper bound on usable values. USDA PLANTS and ITIS weren't measured.

Release cadence: WFO about twice a year (December 2026 seen); Wikidata continuous; GRIN's
GBIF checklist was republished in December 2026; NC State pages are updated individually,
with no published cadence; Loam had one commit (July 2026).

The open sources cover names only. No open source measured here covers the care fields,
and the reference source that does (NC State) can be cited, not copied. The care fields
are what umbel would write.

## Recommendation

### Alpha (#15)

1. **Names:** a pinned WFO Plant List release (CC0) for accepted names and synonyms, and
   Wikidata and GRIN (CC0) for common names in several languages. Store the accepted name;
   find plants by any synonym or trade name.
2. **Care values written by umbel** for the 50 plants above, in its own words,
   each field recording its sources (with access dates), the evidence level from
   [plant-care-science.md](plant-care-science.md), who reviewed it, and when. Values are
   broad, evidence-shaped bands ("let the top 5 cm dry", "low to medium light") rather
   than false precision. Unknown stays unknown.
3. **Publish the library** in the repository under CC0, and bundle it in the app, where
   it works offline.
4. **Don't import** anything else in the alpha: no CC BY, BY-SA, ODbL or NC data, and
   nothing from another plant app.
5. **Toxicity** per animal and person, with sources, reviewed against the veterinary
   reviews (and the Merck Veterinary Manual) before any wording ships.

### 1.3: the library grows (#42 to #46)

- The format ADR (#42) adds per-field provenance: source, version or access date,
  licence, evidence level, reviewer.
- The enrichment pipeline (#44) reconciles names against WFO, researches the open and
  reference sources above, and proposes umbel-written values with
  citations for review. It quarantines anything from NC, proprietary, plant-app or unclear
  sources.
- CC BY sources (WCVP, Trefle's own data) enter only after the maintainer accepts their
  conditions, including the App Store question. Kept as separate collections, they don't
  change the licence of umbel's own entries.
- For the garden (1.4): OpenPlantDB (CC0) for sowing windows, checked against extension
  calendars, with local frost dates rather than hardiness zones.
- Rerun [`benchmark/benchmark.py`](benchmark/benchmark.py) against each new WFO release.

### An attribution example

How one entry would credit its sources, offline in the app (Settings › About › Data
sources) and in the repository:

> **Golden pothos** (*Epipremnum aureum*). Names: World Flora Online Plant List,
> December 2026 (CC0); common names from Wikidata (CC0). Care values written by umbel from:
> NC State Extension Gardener Plant Toolbox, *Epipremnum aureum* (accessed 2026-12-29);
> University of Minnesota Extension, "Watering houseplants" (reviewed 2026); toxicity:
> Siroka and Svobodova, *Toxins* 2023, doi:10.3390/toxins15050346. Reviewed by the
> maintainer, 2027-01-…. umbel's library is published under [licence].

CC0 needs no credit, but giving it keeps the provenance visible.

## Decisions

Decided by the maintainer, 2026-12-29:

1. **Sources:** care data doesn't need to come from openly licensed sources, but every
   source must be free to read, use and reference with proper attribution. umbel writes
   its own values in its own words and credits each source; it never copies a source's
   text, tables or images, never extracts a database wholesale, and never uses another
   plant app's data (AGENTS.md constraint 6). This makes the recommendation above the
   alpha's approach.
2. **umbel's own library is CC0.** Anyone may copy, bundle and reuse it, with no
   conditions, so it raises no App Store or fork questions. umbel still credits its
   sources, in the app and in the repository.
3. **The whole library ships inside the app.** It works offline and reads locally, with
   no network (V1-9). "Never copies" applies to other people's sources, not to umbel's
   own library, which is copied onto every device and can be copied anywhere.

Together these settle #7's acceptance: the alpha's library takes names from the pinned WFO
Plant List (CC0), with Wikidata and GRIN common names, and care values written by umbel
from credited sources.
