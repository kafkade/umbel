# Name clearance: umbel

For [#6](https://github.com/kafkade/umbel/issues/6): can **umbel** be used for a free
plant-care app before 1.0 makes it public? Checked 2026-12-29. **This is not legal advice
and not a full clearance search**; it records what was found so the maintainer can decide.

## Summary

- **No live trademark for UMBEL was found in the US.** All three US filings, from the data
  company Umbel Corp., are cancelled or abandoned (confirmed on the USPTO register).
- **The EU, UK and WIPO registers couldn't be searched by script**; those checks are still
  needed by hand (below).
- **One use is in umbel's own field:** [umbel.app](https://umbel.app/) is "Umbel Digital
  Greenhouse", a garden-management web app in early access. Its operator, launch date
  and any trademark filing are unknown. It holds `umbel.app` (registered 2025-10-08).
- **Two App Store apps and one Android app use the name**, none for plant care, though
  one is a garden-themed puzzle game released on 25 December 2026.
- **Domains:** `umbel.co`, `umbel.garden` and `getumbel.app` are free; `umbel.com`,
  `umbel.app`, `umbel.dev`, `umbel.io` and `umbelapp.com` are taken, and `umbel.net` is
  for sale.

## Trademarks

| Register | Mark | Owner | Status | Source |
| --- | --- | --- | --- | --- |
| USPTO 85510364 (reg. 4197741) | UMBEL | U-MVPINDEX LLC (Umbel Corp.) | Cancelled 10 Mar 2023: no Section 8 declaration | [TSDR](https://tsdr.uspto.gov/#caseNumber=85510364&caseSearchType=US_APPLICATION&caseType=DEFAULT&searchType=statusSearch) |
| USPTO 87271903 (reg. 5383667) | UMBEL | U-MVPINDEX LLC (Umbel Corp.) | Cancelled: no Section 8 declaration; data-collection and analysis software | [TSDR](https://tsdr.uspto.gov/#caseNumber=87271903&caseSearchType=US_APPLICATION&caseType=DEFAULT&searchType=statusSearch) |
| USPTO 85121607 | UMBEL | Umbel Corp. | Abandoned: no response to an office action | [TSDR](https://tsdr.uspto.gov/#caseNumber=85121607&caseSearchType=US_APPLICATION&caseType=DEFAULT&searchType=statusSearch) |

Umbel Corp. was an Austin sports and entertainment data company that merged with MVPindex
in 2018 ([TechCrunch](https://techcrunch.com/2018/02/15/mvp-index-umbel-merger/)). The
statuses come from the USPTO's status pages; that no *other* live US mark exists rests
on third-party trademark sites, not an official search.

### Still to check by hand

The official search pages block scripted access. Search **UMBEL**, then **UMBELL**,
**UMBELA** and **UMBELLA**, live and dead, looking at classes 9 and 42 (software), 44
(gardening services), 31 (plants) and 35:

- [USPTO trademark search](https://tmsearch.uspto.gov/), to confirm no other live mark.
- [EUIPO eSearch](https://euipo.europa.eu/eSearch/) and [TMview](https://www.tmdn.org/tmview/)
  (EU and national offices).
- [UK IPO](https://trademarks.ipo.gov.uk/ipo-tmtext/start).
- [WIPO Global Brand Database](https://branddb.wipo.int/).

## Other uses of the name

| Who | What | Overlap with umbel | Source |
| --- | --- | --- | --- |
| Umbel Digital Greenhouse | Garden-management web app, early access ("Request access"), © 2026, built with PayloadCMS and Next.js; operator unknown | **Same field and name**; owns `umbel.app` | [umbel.app](https://umbel.app/) |
| BoMin LEE | "Umbel - Light & Shade Puzzle", an iPhone game about light, shade and growing flowers; released 2026-12-25 | Same name on the App Store; garden theme, not plant care | [App Store](https://apps.apple.com/us/app/umbel-light-shade-puzzle/id6851043934) |
| Andrew Geerdts | "Umbel: Digital Business Card", iPhone; released 2026-11-30; uses `umbel.me` | Same name on the App Store; unrelated | [App Store](https://apps.apple.com/us/app/umbel-digital-business-card/id6826365563) |
| umbelmap.com | "Umbel: Voice to Mind Map", Android | Same name on Google Play; unrelated | [Google Play](https://play.google.com/store/apps/details?id=com.mbbe.umbel) |
| Umbel Nursery | A nursery selling plant starts since 2017 | Plants, but goods, not software | [umbelnursery.com](https://www.umbelnursery.com/) |
| GitHub | `jamiekaren/umbel` ("Plant lovers app", one commit, 2021); the UMBEL RDF vocabulary; several unrelated CLI tools | Dormant or unrelated | [GitHub search](https://github.com/search?q=umbel&type=repositories) |

"Umbel" is a botanical word, a flower cluster whose stalks spread from one point
([Merriam-Webster](https://www.merriam-webster.com/dictionary/umbel)). That makes the name
apt, and also why others in the plant world pick it.

## Domains

Checked with the registries' RDAP services and whois on 2026-12-29.

| Domain | Status |
| --- | --- |
| `umbel.co` | Free |
| `umbel.garden` | Free |
| `getumbel.app` | Free |
| `umbel.app` | Taken (2025-10-08): Umbel Digital Greenhouse |
| `umbel.dev` | Taken (2026-06-08), no site found |
| `umbel.io` | Taken (2023-05-12) |
| `umbel.com` | Taken (2022-08-30), no site found |
| `umbelapp.com` | Taken (2024-11-09), no site found |
| `umbel.net` | Taken, for sale |

The site itself is `umbel.kafkade.com` ([#27](https://github.com/kafkade/umbel/issues/27));
a domain of its own is optional.

## App Store name

App Store Connect needs a unique app name, and the existing apps use "Umbel - Light &
Shade Puzzle" and "Umbel: Digital Business Card", not "Umbel" alone. A descriptive name
such as **"umbel: plant care"** would be distinct; the display name on the home screen
stays **umbel**. Whether plain "umbel" is free can only be confirmed in App Store Connect.

## Decision

**2026-12-29: umbel is kept.** The maintainer first reopened naming, judging that Umbel
Digital Greenhouse, a garden app with the same name, could cause confusion and harm
adoption. Two rounds of candidates followed (below). The same day the maintainer decided
to keep **umbel**: the umbel.app site looks like a placeholder that claims the name rather
than a working product, and umbel will grow on `umbel.kafkade.com` first, with wider
distribution later. **trowel** is the reserve name.

What follows from keeping it:

- On the App Store, use a distinct name such as **"umbel: plant care"**; the home-screen
  name stays **umbel** ([#26](https://github.com/kafkade/umbel/issues/26)).
- Before 1.0 makes the name public, run the remaining register searches by hand (EUIPO or
  TMview, UK IPO, WIPO; see [Still to check by hand](#still-to-check-by-hand)).
- Keep an eye on umbel.app: if it becomes an active product, or files a mark, revisit
  the name before launch.
- No new domain for now; `umbel.co`, `umbel.garden` and `getumbel.app` were free on
  2026-12-29.

## Options considered

1. **Keep umbel.** No live US mark blocks it, and the name is not public yet. Finish the
   manual register searches; use "umbel: plant care" on the App Store and "umbel by
   kafkade" everywhere; optionally register `umbel.garden` or `getumbel.app`. The risk
   to accept: Umbel Digital Greenhouse is in the same field, holds `umbel.app`, and may
   have earlier use; if it grows or files a mark, umbel could be asked to rename after
   launch.
2. **Reopen naming now.** Renaming before anything is public costs the least: the mark,
   brand kit, repository and docs would change, but there are no users, listings or
   links to move.

The finding that would decide it is the Greenhouse: if it is active and public, the
overlap is direct; if it stays a private early-access project, option 1 is reasonable.

## New name: candidates (not used)

Checked on 2026-12-29 the same way: App Store apps whose name starts with the word (US
store), and the `.app` domain. All the common-word `.com` domains are taken.

Ruled out because an App Store app with that name already does plant care or gardening:
sprig, frond, tend, fern, sprout, trug, dibble, sorrel, arbor, tilth, leafy, bud. Also
out: sill (The Sill is a well-known US plant shop), peat (peat cutting harms bogs), loam
(the excluded Loam plant app), and crowded words (twine, pip, drip, mulch).

| Name | Meaning | Same-name App Store apps | `.app` |
| --- | --- | --- | --- |
| **cress** | a fast-growing plant people raise on windowsills | none | taken |
| **pail** | a watering pail | 1, unrelated (a window maker) | taken |
| **trowel** | the gardener's hand tool | 3, unrelated (productivity, calculators) | taken |
| **jug** | a watering jug | games and others, unrelated | taken |
| **cloche** | the glass bell over a seedling | food and lifestyle apps | taken |
| **bough** | a branch | unrelated | taken |

![The shortlist set as wordmarks beside the current mark](naming/candidates.webp)

The current mark (stalks rising to a bud) reads as a seedling, so it could carry over to
cress; the object names would suggest a new mark. Trademark registers still need checking
for whichever name the maintainer picks.

### Round 2: a wider net

The maintainer kept **trowel** in reserve and asked for more directions (2026-12-29).
About 75 more words were checked across six directions: materials and objects, rhythm
and light, places, care, gems and herbs, plant parts, and coined words.

Ruled out by a plant or garden app with the same name: glade, tendril, atrium,
understory, grove, posy, repot, nurture, leaflet, frondly, cultivar, sprout, bloom. Ruled
out by a big namesake: peridot (Niantic's game), noon (noon.com), verge (The Verge), node
(Node.js), lush (Lush cosmetics). Too crowded on the App Store (20 or more same-name
apps): clay, slate, pebble, copper, tide, ebb, dawn, jade, sage, olive, ivy, mint, hush,
canopy, evergreen.

| Name | Direction | Meaning | Same-name App Store apps |
| --- | --- | --- | --- |
| **trowel** | in reserve | the gardener's hand tool | 3, unrelated |
| **jute** | materials and objects | the twine you tie plants up with | 2, unrelated |
| **olla** | materials and objects | a clay pot buried in soil to water plants | 2, unrelated |
| **tin** | materials and objects | a watering tin | 2, unrelated |
| **dial** | rhythm and light | a sundial: care that follows the light | 6, unrelated |
| **orangery** | places | the glasshouse where plants overwinter | 2, unrelated |
| **steward** | care | someone who looks after what's in their care | 10, unrelated |
| **beryl** | gems | a green stone, like opal | 3, unrelated |
| **bulb** | plant parts | a plant bulb and a light bulb | 6, unrelated |

![Round 2 set as wordmarks beside the current mark](naming/candidates-2.webp)

The `.app` and `.com` domains are taken for all of them. None has been through the
trademark registers yet; that comes once the maintainer narrows the list.
