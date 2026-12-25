# Rainy Lens — Architecture baseline (proposed)

Status: long-term design baseline. Rainy Lens 0.6.0 implements a smaller native Windows host; this workspace split is not the current crate layout. No runtime claims in this document are validated. Windows 10/11 x64 first; offline-first, Mongolian-first. All other platforms and languages require explicit qualification.

## System boundaries

Use a Cargo workspace with crates lens-types, lens-core, lens-platform, lens-capture, lens-accessibility, lens-ocr, lens-language, lens-translate, lens-cache, lens-layout, lens-overlay, lens-app, lens-models, lens-bench. Keep platform-specific code behind traits. Domain types must not depend on Windows or inference libraries. The application is the composition root. No circular dependencies. Use a native Win32 tray/settings UI and DirectWrite/Direct2D overlay; no browser runtime.

## Runtime topology

One native host owns window events, UI, overlay and scheduling. A separate on-demand inference worker isolates native model crashes and permits complete model-memory reclamation. Use a private authenticated local named pipe, versioned length-prefixed messages, strict size limits and timeouts. No TCP listener. Worker runs without administrator privileges; restrict inherited handles and terminate with a job object. Never elevate to capture protected windows.

## Processing pipeline

1. Track foreground HWND, bounds, monitor, DPI and window generation using WinEvent hooks; debounce bursts.
2. Query UI Automation asynchronously with a bounded timeout. Prefer visible semantic text and stable element identifiers. Never invoke target controls.
3. Capture only eligible client regions using Windows Graphics Capture; evaluate DXGI fallback. Exclude own overlay and sensitive surfaces; verify exclusion on supported Windows versions.
4. Hash changed tiles, merge dirty regions and apply OCR only where semantic text is absent or stale. Retain original coordinates and confidence. Avoid duplicate semantic/OCR text by overlap and normalized text.
5. Detect language/script per text span, respecting user overrides and mixed-language content. Resolve protected tokens, glossary and cache before inference.
6. Batch short strings with context; preserve placeholders and validate output. Reject malformed output and fall back to original text.
7. Solve text layout, fit font size within accessibility limits, wrap or show a hover label when translation cannot fit. Never cover unrelated controls.
8. Commit immutable overlay snapshots on the UI thread only when window generation and region revision still match. Hide immediately on window switch, minimize, lock or geometry invalidation.

## Contracts and scheduling

Define WindowKey (HWND plus process identity and generation), FrameId, RegionId, RegionRevision, physical-pixel Rect, TextSpan (source, language, confidence, provenance), TranslationRequest (source/target, context, glossary revision, deadline), TranslationResult (text, model version, quality status), OverlaySnapshot. Normalize coordinates at platform boundary. Every asynchronous result carries generation and revision. Cancel obsolete work; use latest-wins bounded queues and explicit deadlines. Separate UI thread, capture thread, bounded OCR/inference workers and storage worker. Never block the UI thread on I/O or model inference.

State machine: Disabled -> Idle -> Tracking -> Extracting -> Translating -> Presenting; Suspended on lock, protected window, overload or user pause. Errors degrade to original text, not a frozen overlay. Recover worker failures with bounded retries and backoff.

## Resource policy

Three modes: Eco (UIA/cache first, low concurrency), Balanced (adaptive OCR and quantized local model), Quality (larger optional model). Measure process-tree resource usage, not host alone. Use event-driven idle, reusable buffers, GPU staging only when needed, capped queues and cache size, bounded batch lengths and model unload after inactivity. Adapt to CPU load, memory pressure and battery state. Initial budgets are README targets, not guarantees. Do not choose a model until reference-machine benchmarks pass.

## Model and language architecture

Separate OCR, language identification and translation interfaces. Evaluate PaddleOCR ONNX exports, native Windows OCR and alternative lightweight engines on real UI screenshots. Evaluate MADLAD and Mongolian-adapted models, plus smaller multilingual alternatives, for quality, CPU latency, RAM, tokenizer compatibility and commercial redistribution rights. Maintain a versioned manifest per pack: languages/scripts, model and tokenizer hashes, runtime requirements, license, source URL, size, test metrics. Support offline installation, atomic updates and rollback. Do not silently download or transmit screen text. Unsupported languages retain original text and expose a clear status.

## Cache and terminology

SQLite WAL with one writer and bounded readers. Cache key includes normalized source, source/target language, context class, model/tokenizer version and glossary revision. Preserve case and shortcut tokens when relevant. User corrections outrank app glossary, then general glossary, then model. Use LRU/TTL and explicit deletion. Disable persistent caching for sensitive apps; no raw screenshots or plaintext diagnostic payloads by default. Version schema migrations and test rollback/recovery.

## Overlay and interaction

Use non-activating, click-through native windows with per-monitor DPI awareness. Track z-order, clipping and occlusion; hide on invalid geometry. Support RTL shaping, CJK fallback fonts, Mongolian Cyrillic and mixed scripts using DirectWrite. Preserve keyboard shortcuts and focus. Provide hotkey toggle, original reveal, region selection, hover mode, app exclusions and accessible settings. Interactive settings must be separate from click-through overlay. Do not inject DLLs or bypass anti-cheat.

## Security and observability

Threat model: sensitive screen text, untrusted model packs, malformed OCR output, IPC abuse, dependency compromise. Use least privilege, signed release manifests, verified hashes, safe archive extraction, bounded allocations, dependency audits and minimal documented unsafe Rust. Local logs contain timings, error codes and counters only by default. No telemetry without opt-in. Provide pause, clear-cache and uninstall cleanup controls.

## Verification gates before feature expansion

G0: approve architecture, license choice, supported OS matrix, reference hardware and threat model.
G1: benchmark capture/UIA/overlay prototypes; verify click-through, focus, DPI, occlusion, capture exclusion and idle resource targets.
G2: compare OCR candidates by script, CER, latency and memory; approve model licenses.
G3: compare translation candidates using human-reviewed Mongolian UI corpus, terminology accuracy, placeholder preservation and latency; approve language coverage.
G4: integrate pipeline; test cancellation, stale results, worker crash, memory pressure, offline mode and privacy exclusions.
G5: test Office, browsers, AutoCAD, Photoshop, Blender, SPSS and permitted games; publish actual compatibility matrix.
G6: clean-machine installer tests, signed artifacts, SBOM, rollback and release evidence.

CI: cargo fmt --check, clippy with warnings denied, unit/integration tests, dependency/license audit, Windows builds. Hardware-dependent benchmarks run separately on documented machines. Record p50/p95/p99 latency, peak/idle working set, CPU, GPU and model sizes. No release claims without measured evidence.

## Decisions pending evidence

Exact Rust crate versions, inference runtime, model selection, native capture fallback, language count and licensing remain open. Windows-native architecture, isolated worker and offline-first operation are proposed defaults. Do not start production feature implementation until G0 is reviewed.

## Technology selection supplement

See [TECHNOLOGY_SELECTION.md](TECHNOLOGY_SELECTION.md) for native dependency decisions, packaging constraints and benchmark protocol. This supplement governs backend selection before implementation.
