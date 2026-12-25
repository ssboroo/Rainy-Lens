# RAINY Lexicon
Initial editorial seed: 93 English–Mongolian entries in dictionaries/en-mn/seed.jsonl, draft and not independently reviewed. Target 300,000 unique contextual entries, not current coverage. Collect legally reusable localization resources with per-entry provenance and license; no unlicensed proprietary strings wholesale. Domain-aware exact phrase matching before AI, preserve placeholders and case, use context to disambiguate, never blindly replace words inside sentences. Reviewed user corrections take precedence. Build reproducible SQLite WITHOUT ROWID indexed by language, normalized source and domain; optional compact read-only trie after benchmark. Keep source JSONL editable and compiled database separate. Use schema validation, duplicate checks, placeholder integrity, Mongolian human review, held-out app coverage, size and lookup benchmarks. Draft entries are not production-approved. No runtime integration or compiled database yet.

## Scheduled collection

The GitHub Actions workflow runs daily at 02:17 UTC (10:17 in Ulaanbaatar)
and on manual dispatch. Each successful run imports **at most 100** new
unique contextual drafts, never overwriting an existing translation. The
existing 300,000-entry ceiling is still enforced. Data sources in
`dictionaries/sources.json` require a reviewed license and pinned revision;
the LibreOffice translation source remains blocked pending license review.

Approved localization inputs take priority. The remaining batch can contain
CC0 Wikidata **reference labels**, not reviewed application UI translations.
The reference collector requests at most ten small pages, retrieves at most
50 entity IDs at a time, and stores each accepted entity's revision. Its
continuation cursor advances only with a successful collection and is committed
with any new rows. On API failure it retains the previous cursor, does not
import a partial reference batch, and reports failure. Duplicate-only and
end-of-source batches are valid; the workflow does not invent entries to
reach 100. A failed push leaves the former main-branch cursor unchanged.

The report artifact includes before/new/total unique, remaining, duplicates,
conflicts, rejected, reviewed, draft, reference and non-reference counts.
Non-reference is not the same as reviewed UI coverage (it includes CLDR and
other data). After all available source pages have been exhausted, additional
growth requires new reviewed-license sources. No guarantee of 100 additions
per day or commercial suitability of unreviewed translations is implied.

Run regression tests locally with
`python -m unittest discover -s scripts -p 'test_*.py'`; preview counts
without writing with `python scripts/merge_lexicon.py`. Reference API
documentation: https://www.mediawiki.org/wiki/API:Allpages and
https://www.wikidata.org/wiki/Wikidata:Licensing.
