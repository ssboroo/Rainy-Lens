# RAINY LENS

**See every application in your own language.**

Rainy Lens is an experimental lightweight, native, offline-first universal screen and application-interface translator, built around a Rust engine. Mongolian is the first-class target language; multilingual input and output are long-term goals.

**Windows 0.6.0 beta** · [Монгол заавар / installation](PREVIEW.md). The per-user installer selects an x86 or x64 core. Auto places Mongolian dictionary labels over recognized controls in the active window. Office ribbon OCR is optional. Hover and Region retain pointer lookup. English has the broadest coverage. Russian, Chinese, Japanese and Korean use a small common-menu glossary. Click the power button to collapse into Rainy Mini. Open settings for OCR, optional English AI on x64 and About. Language, mode, OCR and AI choices persist in `settings.txt`. A tray icon restores the panel. User glossary corrections live in `glossary.txt`, excluded apps in `exclude.txt`, and optional AI results in `cache.txt`. Source language is detected from script when English is selected. Capture pauses while the workstation is locked. Windows runtime, signing and performance qualification are still pending.

RAINY STUDIO · business@rainy.studio · 90220101

## Product requirements

- Translate visible menus, buttons, dialogs, tooltips, documents, web pages and game text without modifying the original application.
- Automatically detect source language, including mixed-script interfaces. Support English, Chinese, Japanese, Korean, Russian and additional languages through verified language packs. Publish an explicit OCR and translation coverage matrix; never claim unsupported languages.
- Preserve layout, colors, alignment, DPI and original interaction. Render a native, click-through overlay that never steals focus. Hide stale overlays during scrolling, window movement or application switching.
- Offer automatic active-window translation, selected region, hover translation, instant toggle, original-text reveal, terminology correction and per-application profiles.
- Work offline after optional model-pack installation, without mandatory API keys, accounts or cloud services.
- Prioritize accurate Mongolian Cyrillic, professional terminology, and concise interface translations. Preserve shortcuts, numbers, variables, file paths and command identifiers.
- Support Windows 10/11 x64 first, with ARM64, Linux and macOS evaluated later.

## Current implementation

The shipping beta is a native Windows host in `src/`, not the proposed multi-crate workspace below. It uses UI Automation, optional Windows OCR, a compiled SQLite lexicon, a click-through layered overlay, and an optional local CTranslate2 worker for English sentences. Build the preview pack with `python scripts/build_pack.py --drafts`. Linux can compile the lookup CLI and unit tests; the overlay, OCR and installer require Windows.

## Architecture

The following workspace remains the long-term target. It is not the current crate layout.

```text
Window events / UI Automation / GPU-assisted capture
       -> dirty-region detection and text extraction
       -> OCR fallback and language identification
       -> terminology lookup / translation cache
       -> local machine translation
       -> layout solver / native click-through overlay
```

Rust stable is the primary implementation language. Use native Windows APIs through windows-rs, Windows Graphics Capture or DXGI Desktop Duplication, UI Automation, Direct2D/DirectWrite and DirectComposition where appropriate. No Electron, browser runtime, mandatory Python installation or background web server.

Proposed workspace:
- lens-core: types, scheduling, cancellation and resource budgets.
- lens-capture: window tracking, capture and dirty-region detection.
- lens-accessibility: UI Automation extraction and event subscriptions.
- lens-ocr: interchangeable OCR backends, evaluating PaddleOCR PP-OCR exported to ONNX and native Windows OCR.
- lens-translate: language detection, terminology, local inference and optional explicitly enabled providers.
- lens-layout: text fitting, bidirectional scripts, geometry and contrast.
- lens-overlay: native rendering, click-through and multi-monitor support.
- lens-storage: SQLite cache, settings and versioned dictionaries.
- lens-app: native tray, settings, hotkeys and onboarding.
- lens-bench: reproducible performance and accuracy evaluation.

Evaluate ONNX Runtime with Rust bindings, CPU INT8 inference and optional DirectML acceleration. Evaluate MADLAD-400 and Mongolian-adapted models against real UI strings; select models only after accuracy, memory, latency and commercial redistribution license checks. Keep model runtimes behind interfaces. No model is approved merely because it is downloadable.

## Performance-first requirements

Use event-driven capture, region hashing, bounded queues, debouncing, cancellation of obsolete work, reusable buffers, zero-copy paths where feasible, batched inference, lazy model loading, adaptive frame rate, cache-first translation and automatic idle suspension. Never continuously OCR an unchanged screen. Avoid capturing the overlay itself. Keep UI rendering independent of inference.

Initial engineering targets (not measured results), on a Windows 11 reference PC with 4 CPU cores, 8 GB RAM, integrated graphics and a 1080p display:

| Metric | Target |
|---|---|
| Idle CPU | below 1% average |
| Idle resident memory, models unloaded | below 80 MB |
| Cached translation after text extraction | p95 below 50 ms |
| Overlay update after translation available | p95 below 33 ms |
| Changed-region OCR | p95 below 250 ms for small UI regions |
| Uncached short-string local translation | p95 below 1 second in lightweight mode |
| Active lightweight CPU | below 10% average on defined UI workload |
| Core installer excluding models | below 50 MB |

Report total process-tree CPU and memory, including model workers, plus p50/p95/p99 latency, GPU usage and model size. Measure cold and warm starts separately. Larger models may exceed lightweight budgets; expose quality modes and automatically throttle rather than degrade the host application. Zero resource consumption and universal compatibility are not realistic guarantees.

## Seamless experience

Use a transparent, non-activating overlay aligned to the target window. Preserve clickable controls, keyboard navigation, IME, accessibility, z-order and focus. Match background and typography where feasible; use readable fallback labels for complex backgrounds. Support high DPI, mixed-DPI monitors, dark/light themes, CJK and right-to-left text. Do not inject DLLs, hook game internals or bypass protected capture or anti-cheat. Secure desktops and protected surfaces may be unavailable.

## Privacy and security

Local processing by default. Never persist raw screenshots by default. Exclude password fields and user-selected sensitive apps; pause capture on lock or secure desktop. Provide visible capture status, immediate pause and cache deletion. Network access must be opt-in for optional providers and model downloads. Verify model hashes, validate untrusted inputs, use signed releases, minimize unsafe Rust and audit dependencies. Do not collect telemetry without consent.

## Delivery roadmap

- [ ] Phase 0: benchmark capture, OCR and translation candidates; document licenses and language coverage. Design notes exist; measured qualification is still open.
- [x] Phase 1: native Windows window tracking, region/hover lookup, glass panel, tray icon and hotkeys.
- [x] Phase 2: UI Automation, optional OCR, dirty-region refresh and a click-through overlay for recognized controls.
- [x] Phase 3: offline Mongolian dictionary lookup, compiled SQLite pack, user glossary, AI cache and optional English AI pack. Entries remain drafts until human review.
- [ ] Phase 4: broader multilingual support, layout adaptation and resource tuning. RU/ZH/JA/KO use script detection plus a small menu glossary. Per-app exclusions are implemented.
- [ ] Phase 5: accessibility, privacy, regression tests and Windows compatibility. Password fields are skipped; lock-screen pause is implemented; full qualification is pending.
- [ ] Phase 6: signed Windows installer, portable build, model manager and release documentation. An unsigned NSIS beta installer exists.

## Release acceptance criteria

Test real workflows in Office, AutoCAD, Photoshop, Blender, SPSS, browsers and representative games where capture is permitted. Validate menu opening, scrolling, window movement, scaling, multiple monitors, focus and clicks. Build a human-reviewed multilingual UI corpus with Mongolian terminology and measure OCR character error rate, translation adequacy and terminology accuracy by language. Publish benchmark hardware, workloads and results; do not mark a phase complete without reproducible evidence.

CI must run formatting, Clippy, unit and integration tests, dependency/license checks and Windows release builds. Hardware-dependent tests must be separately documented. Release artifacts must be tested on a clean Windows machine.

## Licensing

Project license is pending owner selection. Review every dependency, model, dictionary and redistribution term before commercial distribution. Non-commercial models must not be bundled in commercial releases.

## Product principle

The original application remains responsive and unchanged. Rainy Lens should feel like a native language layer, not a second application competing for resources.
