# RAINY LENS

**See every application in your own language.**

Rainy Lens is a native Windows offline UI translator. It overlays Mongolian labels on menus, buttons and dialogs without changing the original application. English is the primary source language. Russian, Chinese, Japanese and Korean use script detection plus a common-menu glossary.

**Windows 1.0.0 production** · [Монгол заавар / installation](PREVIEW.md) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Coverage](docs/COVERAGE.md) · [Release](docs/RELEASE.md)

Download `Rainy-Lens-Setup.exe` from the GitHub Release `v1.0.0` and verify it with `SHA256SUMS.txt`.

The per-user installer selects an x86 or x64 core. Auto places dictionary labels over recognized controls. Hover and Region keep pointer lookup. Optional OCR and an optional English AI pack stay local. Settings persist in `settings.txt`. Glossary corrections live in `glossary.txt`, excluded apps in `exclude.txt`, and AI results in a bounded `cache.txt`.

RAINY STUDIO · business@rainy.studio · 90220101

## What it does

- Translates visible control captions without injecting into the target app.
- Normalizes mnemonics (`&File`), trailing `...`/`:`, shortcuts, casing and whitespace.
- Prefers user glossary entries, then built-in captions, then the SQLite lexicon, then cache/AI.
- Skips password fields, excluded processes, locked sessions and Rainy Lens own windows.
- Keeps the overlay click-through and hides it while Ctrl+Alt+O is held.

## Build and test

```text
python scripts/build_pack.py --drafts
cargo test --locked
cargo build --release --locked
./target/release/rainy-lens dist/lexicon.sqlite3 File
python scripts/bench_lookup.py dist/lexicon.sqlite3
```

Windows packaging:

```text
python beta/stage.py target/release/rainy-lens.exe - target/i686-pc-windows-msvc/release/rainy-lens.exe
makensis beta/setup.nsi
```

Signed production builds and the `v1.0.0` GitHub Release process are documented in [docs/RELEASE.md](docs/RELEASE.md).

## Architecture

The shipping product is the native host in `src/`. Long-term design notes remain in `docs/`. Capture uses UI Automation first and Windows OCR when enabled. Translation is dictionary-first. The optional CTranslate2 worker handles English sentences after the AI pack is installed.

## Privacy

Screen pixels stay in memory. Password fields are ignored. Network access is used only when the user installs the optional AI pack. Diagnostics in `rainy-lens.log` store status messages, not captured text.

## Limits

This release does not claim universal application or language coverage. See [docs/COVERAGE.md](docs/COVERAGE.md). Dictionary rows remain drafts until human review. Linux, macOS and ARM64 are out of scope.

## License

Copyright 2026 Boroo Boldkhuu / ssboroo.

Rainy Lens is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). Third-party dictionaries, the optional Argos Mongolian model, and crate dependencies keep their own licenses.
