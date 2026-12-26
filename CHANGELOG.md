# Changelog

## Unreleased

- Auto mode scans UI Automation nodes after `FindAll` returns, so the 48 ms processing budget no longer drops every label on ordinary desktop windows.
- Auto overlays stay visible during UI Automation refresh events and still paint translated labels when the host window capture is blank or unavailable.
- The Auto worker keeps answering scan requests if UI Automation starts late, and a stuck scan is retried instead of leaving Auto idle.

## [1.2.0] — 2026-12-25

- GitHub Release `v1.2.0` ships `Rainy-Lens-Setup.exe` and `SHA256SUMS.txt`.
- Publish with a `v*` tag or the Release workflow `workflow_dispatch` (`tag` defaults to `v1.2.0`).
- First launch starts a 3-day free trial after a one-time online check. The trial token is stored in `%LOCALAPPDATA%\RainyLens\license.json`, outside the install folder, so uninstall or reinstall does not reset it.
- Activate, verify, or deactivate a `RAINY-XXXX-XXXX-XXXX` key from the tray and gear menu item **Лиценз / Идэвхжүүлэх...**. RainyDive keys are rejected.
- License responses are verified with the embedded Ed25519 public key. Offline use continues through the signed grace window: the trial until it expires, and an active license for 14 days after the last successful check.
- Clock rollback beyond five minutes requires an online refresh. Expired, revoked, or unverified first-run states pause Auto, Hover, Region, OCR, and AI overlays and prompt for a license.
- CLI lookup (`rainy-lens dist/lexicon.sqlite3 File`) stays offline and does not require a license.
- The license server receives only the hashed machine fingerprint and license key, never screen text or screenshots.

## [1.1.0] — 2026-12-25

- GitHub Release `v1.1.0` ships `Rainy-Lens-Setup.exe` and `SHA256SUMS.txt`.
- Publish with a `v*` tag or the Release workflow `workflow_dispatch` (`tag` defaults to `v1.1.0`).
- UI Automation now batch-fetches Name, ControlType, BoundingRectangle, IsOffscreen, IsEnabled, IsPassword, AutomationId, and ClassName with `IUIAutomationCacheRequest`.
- Active popup menus, dropdowns, flyouts, and floating tool panels of the foreground process are scanned with the host window and disappear when dismissed.
- Transient COM errors, dead HWNDs, and huge trees recover through per-frame node and time budgets without leaking overlay state.
- Overlay rectangles clip to the visible client area and skip offscreen, zero-area, scrollbar, numeric-input, and canvas/viewport surfaces.
- Password fields, ComboBox/Edit/Spinner values, icon-only toolbar buttons, filenames, excluded processes, and Rainy Lens windows stay untouched.
- The Mongolian UI lexicon and built-in captions expand across Office, browsers, communication, creative, video/audio, CAD/3D, developer tools, file/system utilities, security, and AI apps.
- Label normalization strips accelerators, ellipses, trailing colons, shortcut suffixes, and menu chevrons without rewriting URLs, paths, or filenames.

## v1.0.0 production — 2026-12-25

- GitHub Release `v1.0.0` ships `Rainy-Lens-Setup.exe` and `SHA256SUMS.txt`.
- Publish with a `v*` tag or the Release workflow `workflow_dispatch` (`tag` defaults to `v1.0.0`).
- Word and Office Ribbon captions resolve as visible labels: File → Файл, Clipboard → Санах ой, Font → Фонт, Paragraph → Догол мөр, Styles → Загварууд, Editing → Засах, Undo → Буцаах, Slides → Слайд, Tables → Хүснэгт, Illustrations → Зураглал, Alignment → Тэгшлэлт, Number → Тоо, Cells → Нүд.
- ComboBox, Edit, Spinner, Document values and icon-only ribbon buttons stay uncovered.
- Frame sampling, overlay painting, and region selection free GDI DCs, bitmaps, and fonts on every path.
- `rainy-lens.log` rotates after 1 MB. Uninstall asks in Mongolian to quit with Ctrl+Alt+Q.

## 1.0.2 — 2026-12-25

- Auto overlays sample the host window once per frame and paint translated labels on the matching background with contrast-aware Segoe UI.
- Overlay placement keeps focus rings and leading icons visible, left-aligns sidebar items, and sizes headings so original English is covered.
- Word Backstage labels such as Blank document, Recent, Name, More, and Pinned resolve through the built-in glossary.
- Overlays hide immediately when the target window moves, resizes, or scrolls.
- Combo boxes, edits, and icon-only ribbon buttons stay uncovered; split-button parents no longer double-paint; ribbon labels share one readable font size.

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
