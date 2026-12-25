"""Bounded CC0 Wikidata label discovery, separate from application UI terms.

Walk Mongolian Wikipedia's article IDs via API continuation; obtain labels and
pinned entity revisions from Wikidata. No page text is imported. A successful
caller must persist the cursor together with the imported rows.
"""
import argparse
import json
import pathlib
import re
import time
import urllib.error
import urllib.parse
import urllib.request

from merge_lexicon import ROOT, normalize, read_rows

WIKI = "https://mn.wikipedia.org/w/api.php"
DATA = "https://www.wikidata.org/w/api.php"
UA = "RainyLensLexicon/2.0 (https://github.com/ssboroo/Rainy-Lens)"
MAX_BATCH = 100
MAX_PAGES = 10

def request(endpoint, params):
    url = endpoint + "?" + urllib.parse.urlencode({
        "format": "json", "formatversion": "2", "maxlag": "5", **params})
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "application/json"})
    for attempt in range(2):
        try:
            with urllib.request.urlopen(req, timeout=15) as resp:
                result = json.load(resp)
            if not isinstance(result, dict) or "error" in result:
                raise ValueError("API returned an error or invalid JSON structure")
            return result
        except (urllib.error.URLError, TimeoutError, ValueError):
            if attempt:
                raise
            time.sleep(5)

def source_page(cursor, limit):
    if cursor is not None and (
        not isinstance(cursor, dict) or not set(cursor) <= {"continue", "gapcontinue"}
        or not all(isinstance(x, str) for x in cursor.values())):
        raise ValueError("Invalid Wikipedia continuation")
    data = request(WIKI, {"action": "query", "generator": "allpages",
        "gapnamespace": "0", "gapfilterredir": "nonredirects",
        "gaplimit": str(limit), "prop": "pageprops", "ppprop": "wikibase_item",
        **(cursor or {})})
    pages = data.get("query", {}).get("pages", [])
    if not pages and data.get("continue"):
        raise ValueError("Unexpected empty Wikipedia page with continuation")
    ids = list(dict.fromkeys(p.get("pageprops", {}).get("wikibase_item") for p in pages))
    return [i for i in ids if isinstance(i, str) and re.fullmatch(r"Q[1-9]\d*", i)], data.get("continue")

def entity_rows(ids):
    if not ids:
        return []
    data = request(DATA, {"action": "wbgetentities", "ids": "|".join(ids),
        "props": "info|labels", "languages": "en|mn"})
    # Wikibase exposes entities as a keyed mapping.
    entities = data["entities"]
    rows = []
    for qid in ids:
        entity = entities.get(qid, {})
        labels = entity.get("labels", {})
        en = labels.get("en", {}).get("value", "").strip()
        mn = labels.get("mn", {}).get("value", "").strip()
        revision = entity.get("lastrevid")
        if not isinstance(revision, int) or revision <= 0:
            continue
        if not re.fullmatch(r"[A-Za-z][A-Za-z '’\-]{1,79}", en):
            continue
        if not re.fullmatch(r"[А-Яа-яЁёӨөҮү][А-Яа-яЁёӨөҮү '’\-]{1,79}", mn):
            continue
        rows.append(dict(source=en, target=mn, source_lang="en", target_lang="mn",
            domain="reference", license="CC0-1.0",
            provenance=f"https://www.wikidata.org/wiki/Special:EntityData/{qid}.json?revision={revision}",
            path=qid, revision=str(revision), status="draft"))
    return rows

def collect(existing, state, limit, max_pages):
    if state.get("complete"):
        return [], state, 0
    cursor = state.get("continuation")
    rows = []
    seen = set(existing)
    pages = 0
    while len(rows) < limit and pages < max_pages:
        ids, next_cursor = source_page(cursor, min(50, limit-len(rows)))
        pages += 1
        for row in entity_rows(ids):
            k = normalize(row["source"])
            if k not in seen:
                rows.append(row)
                seen.add(k)
        if next_cursor is None:
            return rows, {"complete": True, "continuation": None}, pages
        if next_cursor == cursor:
            raise ValueError("Pagination did not advance")
        cursor = next_cursor
    return rows, {"complete": False, "continuation": cursor}, pages

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--directory", type=pathlib.Path, default=ROOT/"dictionaries/en-mn")
    p.add_argument("--state", type=pathlib.Path, required=True)
    p.add_argument("--next-state", type=pathlib.Path, required=True)
    p.add_argument("--output", type=pathlib.Path, required=True)
    p.add_argument("--limit", type=int, default=MAX_BATCH)
    p.add_argument("--max-pages", type=int, default=MAX_PAGES)
    args = p.parse_args()
    if not 1 <= args.limit <= MAX_BATCH or not 1 <= args.max_pages <= MAX_PAGES:
        p.error("limit must be 1..100 and max-pages 1..10")
    state = json.loads(args.state.read_text(encoding="utf-8")) if args.state.exists() else {}
    existing = {normalize(r["source"]) for f in args.directory.glob("*.jsonl") for r in read_rows(f)}
    rows, next_state, pages = collect(existing, state, args.limit, args.max_pages)
    # Nothing is written until every requested page has completed successfully.
    args.output.write_text("".join(json.dumps(r, ensure_ascii=False)+"\n" for r in rows), encoding="utf-8")
    args.next_state.write_text(json.dumps(next_state, indent=2)+"\n", encoding="utf-8")
    print(json.dumps({"source":"Wikidata CC0 reference labels","pages":pages,
                      "candidates":len(rows),"source_exhausted":next_state["complete"]}))

if __name__ == "__main__":
    main()
