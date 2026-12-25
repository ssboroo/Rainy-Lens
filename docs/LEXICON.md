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
the LibreOffice translation source remains blocked pending license review.

Approved localization inputs take priority. The remaining budget can contain
CC0 Wikidata **reference labels**, not reviewed application UI translations.
The reference collector requests at most ten small pages and accepts at most 100 reference candidates per run, retrieves at most
50 entity IDs at a time, and stores each accepted entity's revision. Its
continuation cursor advances only with a successful collection and is committed
with any new rows. On API failure it retains the previous cursor, does not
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
https://www.wikidata.org/wiki/Wikidata:Licensing.
