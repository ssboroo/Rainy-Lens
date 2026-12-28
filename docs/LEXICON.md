# RAINY Lexicon
The current pack contains tens of thousands of draft English–Mongolian entries compiled from `dictionaries/en-mn/*.jsonl`. The original editorial seed is 93 entries in `dictionaries/en-mn/seed.jsonl`, still marked draft and not independently reviewed. Target 300,000 unique contextual entries, not current coverage. Collect legally reusable localization resources with per-entry provenance and license; no unlicensed proprietary strings wholesale. Domain-aware exact phrase matching before AI, preserve placeholders and case, use context to disambiguate, never blindly replace words inside sentences. Reviewed user corrections take precedence. Build reproducible SQLite WITHOUT ROWID indexed by language, normalized source and domain; optional compact read-only trie after benchmark. Keep source JSONL editable and compiled database separate. Use schema validation, duplicate checks, placeholder integrity, Mongolian human review, held-out app coverage, size and lookup benchmarks. Draft entries are not production-approved. Rainy Lens 1.0.0 compiles these JSONL files into a read-only `lexicon.sqlite3` pack used by the Windows runtime. Preview builds include draft rows; production review is still required.

## Scheduled collection

The GitHub Actions workflow runs every four hours (00:17, 04:17, 08:17, 12:17, 16:17, 20:17
in Ulaanbaatar) and on manual dispatch. A committed daily budget limits
automatically accepted new unique contextual drafts to **10,000 per
Ulaanbaatar calendar day** across scheduled and manual runs. Output files
contain at most 100 entries each; existing translations are never overwritten. The
existing 300,000-entry ceiling is still enforced. Data sources in
`dictionaries/sources.json` require a reviewed license and pinned revision;
the LibreOffice translation source remains blocked pending license review. The pinned
Django Mongolian PO catalogs are enabled after reviewing their package-license
headers and matching the BSD-3-Clause notice already bundled in dictionaries/licenses.

Approved localization inputs take priority. The remaining budget can contain
CC0 Wikidata **reference labels**, not reviewed application UI translations.
The reference collector requests at most ten small pages and accepts at most 100 reference candidates per run, retrieves at most
50 entity IDs at a time, and stores each accepted entity's revision. Its
continuation cursor advances only with a successful collection and is committed
with any new rows. Transient HTTP/API failures (including rate limits and maxlag)
use bounded exponential backoff and honor Retry-After; persistent errors
report the actual API code or invalid response shape. On API failure it retains the previous cursor, does not
import a partial reference batch, and reports failure. Duplicate-only and
end-of-source batches are valid; the workflow does not invent entries to
reach 100. A failed push leaves the main-branch cursor and daily budget unchanged.
The workflow checks out current main within its serialized collection job so
queued runs cannot reuse a stale budget.

The report artifact includes before/new/total unique, remaining, duplicates,
conflicts, rejected, reviewed, draft, reference and non-reference counts, batch count/size and the daily budget.
Non-reference is not the same as reviewed UI coverage (it includes CLDR and
other data). After all available source pages have been exhausted, additional
growth requires new reviewed-license sources. No guarantee of 10,000 additions
per day or commercial suitability of unreviewed translations is implied.

Run regression tests locally with
`python -m unittest discover -s scripts -p 'test_*.py'`; preview counts
without writing with `python scripts/merge_lexicon.py`. Reference API
documentation: https://www.mediawiki.org/wiki/API:Allpages and
https://www.wikidata.org/wiki/Wikidata:Licensing and
https://www.mediawiki.org/wiki/Manual:Maxlag_parameter.

## Offline desktop recognition

The short-label index is built once per GUI connection from the installed pack. It
accepts context-free entries in the UI domains listed in `src/recognition.rs`.
The Auto text, custom and data-item paths consult this index and the local UI
glossaries. They skip names, emoji, arbitrary AI cache entries, paths and numeric
values. Conflicting normalized keys have no index hit. Explicit user glossary
entries retain priority. The original SQLite schema is unchanged.

The six `software-captions-mn-*.jsonl` files add 566 English captions with
draft Mongolian translations. To exercise every new caption through the label and
optical lookup paths, build the draft pack before running `cargo test --locked`.
These are lookup tests using known text. They do not measure screen capture,
rendering or linguistic accuracy.

Ribbon OCR takes up to six neighboring words and selects the longest known
caption within the gap limit. OCR alone can repair a missing space or one
confusion between i and l in an otherwise unique 5–48 letter key. Numbers and
paths are excluded. Profile changes invalidate cached results.

The x64 installer stages the English model (4,113,088 bytes) and a pinned
tesserocr build with the private Python runtime. Packaging checks two frames,
then runs `python scripts/bench_ocr.py dist/stage/runtime` on 120 synthetic
English captions. To repeat on a Windows installation, pass the installed
runtime directory instead. The benchmark compares raw recognized words ignoring
case. Its mean includes subprocess startup, raster transfer and shutdown.
Samples are 20 fixed DejaVu Sans labels at 12, 15 and 19 points in light and
inverted dark themes. It does not use the Windows OCR engine, glossary
correction or overlay rendering. The image fixtures are excluded from the installer.
