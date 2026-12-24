# Technology selection — performance-first baseline

Status: design decision, not benchmark results. Supplements ARCHITECTURE.md.

## Dependency decisions
- PaddleOCR (https://github.com/PaddlePaddle/PaddleOCR): evaluate mobile detection and recognition models exported to ONNX. Ship only qualified script packs; no Python runtime.
- FlaUI (https://github.com/FlaUI/FlaUI): reference/test tooling only. Production uses windows-rs UI Automation COM interfaces.
- OpenCV (https://github.com/opencv/opencv): reference benchmark only initially. Implement necessary pixel operations in Rust; add a minimal native module only if measured benefit outweighs footprint.
- DXcam (https://github.com/ra1nty/DXcam): reference only. Native Windows Graphics Capture and DXGI duplication adapters.
- CTranslate2 (https://github.com/OpenNMT/CTranslate2): optional native C++ worker candidate for supported translation architectures. Compare INT8 CPU performance against ONNX; do not bundle both by default.
- ONNX Runtime (https://github.com/microsoft/onnxruntime): preferred initial inference candidate through ort. Evaluate reduced operator builds, CPU INT8, optional DirectML with validated operator coverage. No mandatory GPU.
- SQLite via rusqlite: persistent bounded translation cache; in-memory hot cache first.
- Avalonia (https://github.com/AvaloniaUI/Avalonia): not a production dependency for Windows-first build. Native Win32 settings/tray and Direct2D/DirectWrite overlay.
- Candle, Lingua, tokenizers, Rayon and xxHash: optional candidates, not automatic dependencies. Measure language detector footprint and use script hints first. Bound thread pools to avoid oversubscription.

## Fast path
UIA events -> semantic text -> protected-token parsing -> hot cache -> SQLite/glossary -> inference only on misses. OCR fallback processes changed regions only, with GPU-side or sampled tile change detection and bounded staging buffers. Hashes are change hints, not security checks. Avoid full-frame readback when feasible. Preserve geometry and cancel stale work. No continuous OCR on static screens.

## Packaging
Native core installer target under 50 MB excluding model packs; report installed size and download size separately. Core must function in dictionary/cache mode without model runtimes. Lazy-load one qualified inference backend per profile. Optional language packs and GPU acceleration separately installed. Release builds evaluate LTO, stripping, codegen settings and size/speed tradeoffs; retain private debug symbols for diagnostics. Never sacrifice correctness or security for size.

## Benchmark protocol
Reference: Windows 11, 4 CPU cores, 8 GB RAM, integrated GPU, 1080p. Add low-end 4 GB stress case and modern GPU case. Record exact CPU, OS, runtime versions, power mode and workload. Compare UIA vs OCR, native capture backends, Rust pixel operations vs OpenCV, ONNX vs CTranslate2 where model conversion is supported. Use identical corpus and comparable model quality. Measure cold/warm latency p50/p95/p99, process-tree CPU, private bytes, working set, GPU memory, installer size, OCR CER, human-reviewed Mongolian adequacy and terminology. Include static idle, scrolling, menus, 4K/mixed DPI, worker crash and memory pressure. At least three repeated runs per scenario; publish raw results. Select Pareto-efficient candidates subject to quality and privacy gates, not speed alone.

Targets: idle CPU <1%, unloaded idle RAM <80 MB, active lightweight CPU <10%, cache p95 <50 ms, small-region OCR p95 <250 ms, short uncached translation p95 <1 s, overlay update p95 <33 ms. These are unverified targets. Define CPU normalization and measurement windows in benchmark reports.

## License and compatibility gate
Verify pinned upstream versions, dependency and model licenses independently, redistribution terms, tokenizer compatibility, supported scripts, Windows versions and security advisories. Do not claim universal language support; publish a tested coverage matrix. Do not ship noncommercial weights in commercial releases. No production implementation until design gate review; prototypes and benchmarks precede backend lock-in.
