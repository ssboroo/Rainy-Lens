# Changelog

## 1.0.1 — 2026-12-25

- Fixed AI pack installation under isolated embeddable Python (`safezip` import).
- Core Windows binaries no longer depend on MinGW or MSVC redistributable DLLs.
- Launch shows the main window, restores an existing instance, and reports startup errors in a dialog and `rainy-lens.log`.
- Optional AI install writes `ai-install.log` and bundles the VC++ runtime DLLs needed by CTranslate2.

## 1.0.0 — 2026-12-25

- Licensed under Apache License 2.0. Copyright 2026 Boroo Boldkhuu / ssboroo.
- Optional Authenticode signing for application binaries and the Windows installer.

- Production Windows release of the offline UI translator.
- Normalized UI labels: mnemonics (`&File`), trailing ellipsis/colon, shortcuts, casing and whitespace.
- Glossary precedence, per-app exclusions, bounded AI cache, script detection and settings schema version 1 with atomic writes.
- Tray restore, lock-screen pause, safer zip extraction, complete uninstall and SHA-256 release checksums.
- Windows CI layout rendering now loads fallback system fonts and accepts production overlay fitting.

## 0.6.0 — 2026-12-25

- Settings persistence, glossary, exclusions, cache, tray icon and bounded lexicon collection.

## 0.5.1 — 2026-12-24

- Active-window overlay, hover/region lookup, optional OCR and English AI pack.
