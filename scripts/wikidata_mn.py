"""Bounded CC0 Wikidata label discovery, separate from application UI terms.

Walk Mongolian Wikipedia's article IDs via API continuation; obtain labels and
pinned entity revisions from Wikidata. No page text is imported. A successful
caller must persist the cursor together with the imported rows.
"""
import argparse
import datetime
import email.utils
import json
import pathlib
import re
import time
import sys
import urllib.error
import urllib.parse
import urllib.request

from merge_lexicon import ROOT, normalize, read_rows

WIKI = "https://mn.wikipedia.org/w/api.php"
DATA = "https://www.wikidata.org/w/api.php"
UA = "RainyLensLexicon/2.0 (https://github.com/ssboroo/Rainy-Lens)"
MAX_BATCH = 100
MAX_PAGES = 10

# Keep retries bounded and honour Wikimedia's minimum waiting period.
MAX_ATTEMPTS = 4
MAX_RETRY_WAIT = 120
RETRYABLE_CODES = {"maxlag", "ratelimited", "readonly", "internal_api_error"}
RETRYABLE_HTTP = {429, 500, 502, 503, 504}

class ApiError(ValueError):
    """An API failure with its original error category, rather than lost detail."""

def retry_after(headers):
    value = headers.get("Retry-After")
    if not value:
        return 0
    try:
        return max(0, int(value))
    except ValueError:
        try:
            date = email.utils.parsedate_to_datetime(value)
            return max(0, (date - datetime.datetime.now(datetime.timezone.utc)).total_seconds())
        except (TypeError, ValueError, OverflowError):
            return 0

def request(endpoint, params):
    url = endpoint + "?" + urllib.parse.urlencode({
        "format": "json", "formatversion": "2", "maxlag": "5", **params})
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "application/json"})
    action = params.get("action", "unknown")
    for attempt in range(MAX_ATTEMPTS):
        wait = 5 * (2 ** attempt)
        try:
            with urllib.request.urlopen(req, timeout=15) as resp:
                wait = max(wait, retry_after(resp.headers))
                result = json.load(resp)
            if not isinstance(result, dict):
                failure = ApiError(f"{action}: invalid JSON response, expected object")
            elif "error" in result:
                error = result["error"]
                if not isinstance(error, dict):
                    failure = ApiError(f"{action}: malformed API error object")
                else:
                    code = str(error.get("code", "unknown"))
                    detail = f"{code}: {str(error.get('info', ''))[:250]}"
                    if code not in RETRYABLE_CODES and not code.startswith("internal_api_error_"):
                        raise ApiError(f"{action}: {detail}")
                    failure = ApiError(f"{action}: {detail}")
            elif action == "wbgetentities" and not isinstance(result.get("entities"), dict):
                failure = ApiError(f"{action}: missing entities mapping")
            elif action == "query" and not (
                (isinstance(result.get("query"), dict) and
                 isinstance(result["query"].get("pages"), list)) or
                (result.get("query") is None and result.get("batchcomplete") is True
                 and not result.get("continue"))
            ):
                failure = ApiError(f"{action}: missing query.pages")
            else:
                return result
        except urllib.error.HTTPError as exc:
            if exc.code not in RETRYABLE_HTTP:
                raise ApiError(f"{action}: HTTP {exc.code}") from exc
            wait = max(wait, retry_after(exc.headers or {}))
            failure = ApiError(f"{action}: HTTP {exc.code}")
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError) as exc:
            failure = ApiError(f"{action}: {type(exc).__name__}: {exc}")
        if attempt + 1 == MAX_ATTEMPTS or wait > MAX_RETRY_WAIT:
            raise failure
        print(f"Wikimedia retry {attempt + 1}/{MAX_ATTEMPTS - 1}: {failure}; waiting {wait:.0f}s",
              file=sys.stderr)
        time.sleep(wait)
    raise AssertionError("unreachable")

def source_page(cursor, limit):
    if cursor is not None and (
        not isinstance(cursor, dict) or not set(cursor) <= {"continue", "gapcontinue"}
        or not all(isinstance(x, str) for x in cursor.values())):
        raise ValueError("Invalid Wikipedia continuation")
    data = request(WIKI, {"action": "query", "generator": "allpages",
        "gapnamespace": "0", "gapfilterredir": "nonredirects",
        "gaplimit": str(limit), "prop": "pageprops", "ppprop": "wikibase_item",
        **(cursor or {})})
    query = data.get("query")
    if query is None and data.get("batchcomplete") is True and not data.get("continue"):
        return [], None
    if not isinstance(query, dict) or not isinstance(query.get("pages"), list):
        raise ApiError("Unexpected Wikipedia response: missing query.pages")
    pages = query["pages"]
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
    entities = data.get("entities")
    if not isinstance(entities, dict):
        raise ApiError("Unexpected Wikidata response: missing entities mapping")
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
