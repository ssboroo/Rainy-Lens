# RAINY LENS

**Mongolian overlays for supported Windows interface elements.**

Rainy Lens translates supported labels locally. The trial and license checks require connectivity. Accessible controls and dictionary coverage vary by application. It places click-through Mongolian labels directly over menus, ribbons, buttons, tabs, and dialogs so apps feel naturally localized without modifying or injecting into the target program. English is the primary source language, with script detection and common-menu glossary support for Russian, Chinese, Japanese, and Korean.

**Windows 1.2.0** · [Latest release](https://github.com/ssboroo/Rainy-Lens/releases/latest) · [Монгол заавар / Install Guide](PREVIEW.md) · [Changelog](CHANGELOG.md) · [Troubleshooting](docs/TROUBLESHOOTING.md) · [Coverage](docs/COVERAGE.md) · [Release & Signing](docs/RELEASE.md)

RAINY STUDIO · business@rainy.studio · 90220101

---

## Install (Windows 10 / 11)

1. Download `Rainy-Lens-Setup.exe` and `SHA256SUMS.txt` from the [latest GitHub Release](https://github.com/ssboroo/Rainy-Lens/releases/latest).
2. *(Optional)* Verify the SHA-256 checksum in PowerShell:
   ```powershell
   Get-FileHash .\Rainy-Lens-Setup.exe -Algorithm SHA256
   ```
3. Run `Rainy-Lens-Setup.exe`. The per-user installer requires no admin rights, automatically selects the self-contained x64 or x86 binary (zero external runtime DLLs required), and optionally installs the local English→Mongolian AI pack.

## Key Features

- **Native-look overlay blending:** Samples the host window's background once per frame and renders contrast-aware Segoe UI text so labels blend into light, gray, and dark interfaces instead of pasting white boxes.
- **Zero-lag, click-through pipeline:** Overlays are non-activating and click-through (`WS_EX_TRANSPARENT | WS_EX_NOACTIVATE`). UI Automation scanning and color sampling run on a background worker thread with frame diffing and instant hide on window move, resize, or scroll.
- **Smart UI protection:** Leaves password fields, ComboBox/Edit/Spinner value fields (such as Font Name and Font Size), numeric property inputs, canvas/viewport surfaces, icon-only toolbar buttons, user filenames, locked sessions, excluded processes, and Rainy Lens's own windows untouched.
- **Menus, popups, and professional panels:** Auto mode scans the active window together with related popup menus, flyouts, and floating tool panels, then hides those labels as soon as the menu or panel is dismissed. Dockable outliners, property grids, and custom-themed toolbars are labeled without covering the canvas.
- **Consistent typography:** Keeps neighboring Ribbon tabs and toolbar controls at a uniform, readable font size and deduplicates split-button overlays.
- **Offline-first translation:** Normalizes mnemonics (`&File`), trailing `...`/`:`, shortcuts, casing, and whitespace. Resolves in strict precedence: `glossary.txt` → built-in UI captions (including Microsoft Office & Windows UI) → SQLite lexicon → bounded `cache.txt` / optional local CTranslate2 AI pack.
- **Multiple modes & quick peek:** Supports **Auto**, **Hover**, and **Region** modes plus optional Windows OCR and a bundled English OCR fallback on x64. Hold `Ctrl+Alt+O` anytime to temporarily hide overlays and view the original UI.
- **3-day free trial and online license:** First launch starts a 3-day trial after a one-time internet check. Activate a `RAINY-XXXX-XXXX-XXXX` key from **Лиценз / Идэвхжүүлэх...**. An active license keeps working offline for 14 days after the last successful check. CLI lookup (`rainy-lens dist/lexicon.sqlite3 File`) stays available offline without a license.

## Configuration Files

Stored in your per-user Rainy Lens install/data folder:

| File | Purpose |
|---|---|
| `settings.txt` | Persisted app preferences (mode, theme, OCR, AI toggle) |
| `glossary.txt` | Custom user translation overrides (highest priority) |
| `exclude.txt` | Process names to skip completely |
| `cache.txt` | Bounded local AI translation cache |
| `rainy-lens.log` / `ai-install.log` | Local startup and AI-pack status logs (no captured screen text) |

## Build and Test

```bash
python scripts/build_pack.py --drafts
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
./target/release/rainy-lens dist/lexicon.sqlite3 File
python scripts/bench_lookup.py dist/lexicon.sqlite3
```

Windows packaging (MSVC x64 + x86):

```powershell
python beta/stage.py target/release/rainy-lens.exe - target/i686-pc-windows-msvc/release/rainy-lens.exe
makensis beta/setup.nsi
```

Automated GitHub Releases (`.github/workflows/release.yml`) and optional Authenticode code-signing (`WINDOWS_CERT_PFX_BASE64`, `WINDOWS_CERT_PASSWORD`) are documented in [docs/RELEASE.md](docs/RELEASE.md).

## Architecture

- Native Rust/Win32 host in `src/` with static-linked CRT (`x86_64` and `i686`).
- Capture uses Windows UI Automation first. With OCR enabled, Windows OCR runs on a background worker. The x64 installer includes Tesseract Fast for English when the Windows engine is unavailable or returns no words.
- Translation is dictionary-first; the optional isolated Python + CTranslate2 worker (`install_ai.py`, `worker.py`) handles English sentences locally once the AI pack is installed.
- Long-term design notes live in `docs/`.

## Privacy

- Screen pixels stay strictly in memory for single-frame color sampling and optional local OCR.
- Password fields are never read or translated.
- Network access is used to start or refresh the 3-day trial, activate or verify a license key, and optionally download the local AI pack.
- The license server receives only a hashed machine fingerprint and, when you activate, the license key. Screen text, screenshots, glossary entries, and UI Automation names are never sent.
- Diagnostic logs store status events only, never captured screen text.

## Limits

This release focuses on Windows 10/11 (`x64` and `x86`). Built-in captions and the Mongolian lexicon cover common menus, panels, toolbars, settings, and dialogs across ten desktop categories:

- Office and documents
- Web browsers
- Communication
- Graphic design and photo
- Video and audio
- Architecture, engineering, and 3D
- Software development
- File, system, and PC management
- Security and antivirus
- AI tools

Custom-drawn viewports, canvases, and games still rely on Hover, Region, or OCR where UI Automation does not expose elements. See [docs/COVERAGE.md](docs/COVERAGE.md). Linux, macOS, and ARM64 are out of scope.

## License

Copyright 2026 Boroo Boldkhuu / ssboroo.

Rainy Lens is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). Third-party dictionaries, the optional Argos Mongolian model, and crate dependencies keep their own licenses.
