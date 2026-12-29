#!/usr/bin/env python3
"""Measure how well candidate data sources cover the 50-plant benchmark (umbel#7).

Standard library only. Usage, from the repository root:

    python3 docs/research/benchmark/benchmark.py --wfo /path/to/classification.csv

`classification.csv` is in `_DwC_backbone_R.zip` of the WFO Plant List release
(https://zenodo.org/records/25488478, CC0). The script writes `results.csv` next to
itself and prints per-source field counts. It needs the network for Wikidata, GBIF
(the GRIN Taxonomy checklist), Loam and NC State.

Each cell is `present`, `absent` (looked for, not there), `no-match` (the plant
wasn't found in that source) or `unmeasured` (a request failed). Presence says nothing
about accuracy. If any request fails, the results go to `results.partial.csv` and the
checked-in `results.csv` is left alone.
"""

import argparse
import csv
import json
import re
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
UA = "umbel-research/0.1 (https://github.com/kafkade/umbel; research spike #7)"
# USDA PLANTS (705922f7-5ba5-49ab-a75d-722e3090e690) isn't measured: GBIF hosts it,
# but its records aren't indexed for name search (0 results on 2026-12-29).
GBIF_DATASETS = {
    "grin": "66dd0960-2d7d-46ee-a491-87b9adcfe7b1",
}
LOAM_URL = "https://raw.githubusercontent.com/solveitsimply/loam-care-data/main/dist/species.json"
FAILED = object()  # a request that failed after retries, as opposed to a 404
failures = []


def fetch(url, data=None, headers=None, retries=3, missing_ok=False):
    """Return the body, or FAILED once retries are exhausted.

    A 404 means "this record doesn't exist" (None) only with missing_ok, for lookups of
    one plant's page; for an API endpoint or an export it's a failure.
    """
    hdrs = {"User-Agent": UA}
    hdrs.update(headers or {})
    for attempt in range(retries):
        try:
            req = urllib.request.Request(url, data=data, headers=hdrs)
            with urllib.request.urlopen(req, timeout=60) as r:
                return r.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as e:
            if e.code == 404:
                if missing_ok:
                    return None
                break
            time.sleep(2 * (attempt + 1))
        except Exception:
            time.sleep(2 * (attempt + 1))
    failures.append(url)
    return FAILED


def load_plants():
    lines = (HERE / "plants.txt").read_text().splitlines()
    return [l.strip() for l in lines if l.strip() and not l.startswith("#")]


def load_wfo(path):
    """Index every rank by ID, species-rank rows by name, and count synonyms per accepted ID."""
    csv.field_size_limit(sys.maxsize)
    by_name, by_id, syn_count = {}, {}, {}
    with open(path, newline="", encoding="utf-8", errors="replace") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            row = {k: row[k] for k in ("taxonID", "scientificName", "taxonRank", "taxonomicStatus", "acceptedNameUsageID")}
            by_id[row["taxonID"]] = row
            acc = row["acceptedNameUsageID"]
            if acc:
                syn_count[acc] = syn_count.get(acc, 0) + 1
            if row["taxonRank"] == "species":
                by_name.setdefault(row["scientificName"], []).append(row)
    return by_name, by_id, syn_count


def resolve_wfo(name, by_name, by_id):
    """Prefer an accepted species record; otherwise follow a synonym to its accepted taxon, at any rank."""
    rows = by_name.get(name, [])
    if not rows:
        return None
    rank = {"Accepted": 0, "Synonym": 1}
    row = sorted(rows, key=lambda r: rank.get(r["taxonomicStatus"], 2))[0]
    if row["taxonomicStatus"] != "Synonym":
        return {"status": row["taxonomicStatus"].lower(), "id": row["taxonID"],
                "accepted": row["scientificName"], "rank": row["taxonRank"]}
    acc = by_id.get(row["acceptedNameUsageID"])
    if not acc:
        return {"status": "synonym-unresolved", "id": row["taxonID"], "accepted": "", "rank": ""}
    return {"status": "synonym", "id": acc["taxonID"], "accepted": acc["scientificName"], "rank": acc["taxonRank"]}


def wikidata(names):
    values = " ".join(json.dumps(n) for n in names)
    query = f"""
SELECT ?name ?item (COUNT(DISTINCT ?common) AS ?commons) (COUNT(DISTINCT ?lang) AS ?langs) WHERE {{
  VALUES ?name {{ {values} }}
  ?item wdt:P225 ?name .
  OPTIONAL {{ ?item wdt:P1843 ?common . }}
  OPTIONAL {{ ?item rdfs:label ?l . BIND(LANG(?l) AS ?lang) }}
}} GROUP BY ?name ?item"""
    url = "https://query.wikidata.org/sparql?" + urllib.parse.urlencode({"query": query, "format": "json"})
    body = fetch(url, headers={"Accept": "application/sparql-results+json"})
    if body is FAILED or body is None:
        return None
    out = {}
    if body:
        for b in json.loads(body)["results"]["bindings"]:
            n = b["name"]["value"]
            prev = out.get(n, (0, 0))
            out[n] = (max(prev[0], int(b["commons"]["value"])), max(prev[1], int(b["langs"]["value"])))
    return out


def gbif_checklist(dataset, name):
    url = "https://api.gbif.org/v1/species?" + urllib.parse.urlencode({"datasetKey": dataset, "name": name})
    body = fetch(url)
    if body is FAILED:
        return FAILED
    if not body:
        return None
    results = json.loads(body).get("results", [])
    if not results:
        return None
    key = results[0]["key"]
    vern = fetch(f"https://api.gbif.org/v1/species/{key}/vernacularNames?limit=200")
    syn = fetch(f"https://api.gbif.org/v1/species/{key}/synonyms?limit=200")

    def size(b):
        return "unmeasured" if b is FAILED or b is None else len(json.loads(b).get("results", []))

    return {"common_names": size(vern), "synonyms": size(syn)}


def ncstate(name):
    slug = name.lower().replace(" ", "-")
    page = fetch(f"https://plants.ces.ncsu.edu/plants/{slug}/", missing_ok=True)
    if page is FAILED:
        return FAILED
    if not page or "Phonetic Spelling" not in page:
        return None
    fields = {}
    for m in re.finditer(r"<dt[^>]*>(.*?)</dt>\s*<dd[^>]*>(.*?)</dd>", page, re.S):
        key = re.sub(r"<[^>]+>", "", m.group(1)).strip().rstrip(":")
        val = re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", m.group(2))).strip()
        fields.setdefault(key, val)
    prose = " ".join(v for k, v in fields.items() if "Description" in k).lower()
    return {
        "light": "Light" in fields,
        "water": "Soil Drainage" in fields or bool(re.search(r"\bwater", prose)),
        "humidity": "humid" in prose,
        "temperature": bool(re.search(r"temperature|°f|degrees", prose)),
        "rest": bool(re.search(r"dorman|resting|rest period|winter", prose)),
        "toxicity": "Poison Severity" in fields,
        "toxicity_by_animal": bool(re.search(r"Problem for (Cats|Dogs)", fields.get("Problems", ""))),
    }


def first(results):
    """The first match; FAILED only if nothing matched and some lookup failed."""
    failed = False
    for r in results:
        if r is FAILED:
            failed = True
        elif r:
            return r
    return FAILED if failed else None


def state(found, present):
    if found is FAILED:
        return "unmeasured"
    if not found:
        return "no-match"
    return "present" if present else "absent"


def loam(species, names):
    for n in names:
        if n in species:
            return species[n]
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--wfo", required=True, help="WFO classification.csv")
    args = ap.parse_args()

    plants = load_plants()
    print(f"Loading WFO backbone from {args.wfo} …", file=sys.stderr)
    by_name, by_id, syn_count = load_wfo(args.wfo)
    loam_body = fetch(LOAM_URL)
    loam_species = None if loam_body in (FAILED, None) else {s["latinName"]: s for s in json.loads(loam_body)["species"]}

    resolved = {p: resolve_wfo(p, by_name, by_id) for p in plants}
    lookup_names = sorted({p for p in plants} | {r["accepted"] for r in resolved.values() if r and r["accepted"]})
    wd = wikidata(lookup_names)

    rows = []
    for p in plants:
        r = resolved[p]
        names = [p] + ([r["accepted"]] if r and r["accepted"] and r["accepted"] != p else [])
        row = {
            "plant": p,
            "wfo_id": r["id"] if r else "",
            "wfo_status": r["status"] if r else "no-match",
            "wfo_accepted": r["accepted"] if r else "",
            "wfo_accepted_rank": r["rank"] if r else "",
            "wfo_synonyms": syn_count.get(r["id"], 0) if r else "",
        }
        if wd is None:
            row["wikidata_common_names"] = row["wikidata_label_languages"] = "unmeasured"
        else:
            w = next((wd[n] for n in names if n in wd), None)
            row["wikidata_common_names"] = w[0] if w else "no-match"
            row["wikidata_label_languages"] = w[1] if w else "no-match"
        for src, ds in GBIF_DATASETS.items():
            g = first(gbif_checklist(ds, n) for n in names)
            for f in ("synonyms", "common_names"):
                row[f"{src}_{f}"] = "unmeasured" if g is FAILED else (g[f] if g else "no-match")
        n = first(ncstate(n) for n in names)
        for f in ["light", "water", "humidity", "temperature", "rest", "toxicity", "toxicity_by_animal"]:
            row[f"ncstate_{f}"] = state(n, n and n is not FAILED and n[f])
        l = FAILED if loam_species is None else loam(loam_species, names)
        loam_map = {"common_names": "commonNames", "light": "light", "water": "bandLowPct",
                    "humidity": "humidity", "toxicity": "toxicityNote"}
        for f, k in loam_map.items():
            row[f"loam_{f}"] = state(l, l and l is not FAILED and l.get(k) not in (None, "", []))
        row["loam_cited_source"] = state(l, l and l is not FAILED and (l.get("provenance") or {}).get("sourceRef"))
        rows.append(row)
        print(p, file=sys.stderr)
        time.sleep(0.3)

    out = HERE / ("results.partial.csv" if failures else "results.csv")
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0].keys()), lineterminator="\n")
        w.writeheader()
        w.writerows(rows)

    def count(col, test):
        return sum(1 for r in rows if test(r[col]))

    present = lambda v: v == "present"
    matched = lambda v: v not in ("no-match", "unmeasured")
    unmeasured = lambda col: count(col, lambda v: v == "unmeasured")
    positive = lambda v: isinstance(v, int) and v > 0
    print(f"\nWFO matched: {count('wfo_status', lambda v: v != 'no-match')}/{len(rows)}; "
          f"synonyms: {count('wfo_status', lambda v: v == 'synonym')}; "
          f"unresolved synonyms: {count('wfo_status', lambda v: v == 'synonym-unresolved')}; "
          f"with synonyms: {count('wfo_synonyms', positive)}")
    print(f"Wikidata: matched {count('wikidata_common_names', matched)}, unmeasured {unmeasured('wikidata_common_names')}; "
          f"common names (P1843) {count('wikidata_common_names', positive)}; "
          f"labels in 10+ languages {count('wikidata_label_languages', lambda v: isinstance(v, int) and v >= 10)}")
    for src in GBIF_DATASETS:
        syn, com = src + "_synonyms", src + "_common_names"
        # The plant was found unless the lookup said no-match or failed outright (both fields unmeasured).
        found = sum(1 for r in rows if r[syn] != "no-match" and not (r[syn] == r[com] == "unmeasured"))
        print(f"{src}: matched {found}; synonyms {count(syn, positive)} (unmeasured {unmeasured(syn)}); "
              f"common names {count(com, positive)} (unmeasured {unmeasured(com)})")
    print(f"NC State: matched {count('ncstate_light', matched)}, unmeasured {unmeasured('ncstate_light')}; " + "; ".join(
        f"{f} {count('ncstate_' + f, present)}" for f in ["light", "water", "humidity", "temperature", "rest", "toxicity", "toxicity_by_animal"]))
    print(f"Loam: matched {count('loam_light', matched)}, unmeasured {unmeasured('loam_light')}; " + "; ".join(
        f"{f} {count('loam_' + f, present)}" for f in ["common_names", "light", "water", "humidity", "toxicity", "cited_source"]))
    if failures:
        print(f"\n{len(failures)} request(s) failed; their cells are 'unmeasured':", file=sys.stderr)
        for u in failures:
            print("  " + u, file=sys.stderr)
    print(f"\nWrote {out.relative_to(Path.cwd()) if out.is_relative_to(Path.cwd()) else out}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
