# Rainy Lens coverage matrix

This matrix describes Rainy Lens 1.0.0. It is not a claim of universal application or language support.

| Surface | Status | Notes |
|---|---|---|
| English UI labels | Supported | Built-in captions plus compiled SQLite lexicon |
| Russian, Chinese, Japanese, Korean menus | Partial | Small common-menu glossary; other strings stay original |
| Mixed-script labels with English selected | Partial | Script detection chooses EN/RU/ZH/JA/KO lookup |
| Auto overlay | Supported | UI Automation names for buttons, menus, tabs, lists, trees, headers, tooltips, links, and short glossary text |
| Office ribbon OCR | Optional | Top band only, known captions |
| Hover / Region | Supported | Pointer lookup; OCR fallback when enabled |
| Documents, web pages, games | Partial | Hover/Region/OCR only; no injection or protected capture |
| Password fields | Excluded | Skipped by UI Automation checks |
| User exclusions | Supported | `exclude.txt` process names |
| User terminology | Supported | `glossary.txt` overrides captions and lexicon |
| Offline English AI | Optional x64 | Local CTranslate2 worker after pack install |
| Mongolian traditional vertical script | Unsupported | Requires separate validation |
| Linux / macOS / ARM64 | Unsupported | Evaluated later |

OCR requires the matching Windows language pack. Translation quality depends on draft lexicon entries and optional model output.
