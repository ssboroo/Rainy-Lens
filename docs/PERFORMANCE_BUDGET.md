# Performance budget (pre-implementation estimates)

Reference machine: Windows 11 x64, 4 CPU cores, 8 GiB RAM, integrated GPU, 1080p. Record exact hardware before testing. All figures are targets or arithmetic scenarios, not measured results.

## Memory allocation planning
Host core 5–15 MiB; UI 10–20; renderer 10–25; cache 5–20; capture buffers 15–40; OCR 80–200; lightweight translation 300–800. Sum 425–1120 MiB, excluding unallocated runtime overhead; measure total process-tree private bytes and working set, including shared/native allocations and GPU memory separately. Unloaded idle target <80 MiB requires releasing capture buffers and model workers. Larger translation models are optional and may exceed these budgets. INT8 weight storage alone is approximately one byte per parameter: 600M parameters ~572 MiB; 3B ~2.79 GiB, before runtime overhead. Do not assume a model fits a budget without measurements.

## Capture bandwidth
1080p BGRA = 1920*1080*4 = 8,294,400 bytes = 7.91 MiB/frame. At 30 fps = 237.3 MiB/s; 5% dirty area at 10 fps = 3.96 MiB/s of idealized pixel payload. 4K BGRA = 31.64 MiB/frame. Dirty-region savings require actual partial readback or GPU-side detection; full capture may still occur. Use bounded double/triple buffers and measure actual transfer volume.

## Translation work
For N unique/context-sensitive requests and cache hit rate h, inference requests = N*(1-h). At 1000 requests and 95% hits, 50 misses (20x fewer inference requests, not 20x faster end-to-end). Measure cold and warm workloads separately. Cache invalidation includes model and glossary versions.

## Latency and overload
Initial p95 component targets: cached translation <50 ms after extraction, small region OCR <250 ms, uncached short translation <1 s, overlay commit <33 ms. These are separate budgets, not end-to-end percentile guarantees. Instrument end-to-end event-to-visible latency separately. Latest-wins queues, cancellation, adaptive sampling and backpressure prevent backlog. Hide stale results rather than misalign translated labels. Eco mode avoids OCR/inference unless needed; suspend on memory pressure. Idle CPU <1% and active lightweight CPU <10% of total logical CPU capacity are workload-specific targets, not hard guarantees.

## Acceptance
Compare equivalent-quality candidates on identical corpus, measure CPU normalized to total logical cores, p50/p95/p99 latency, peak/idle private bytes and working set, GPU memory, package and installed sizes. Run static idle, scrolling, window switch, 1080p/4K, cold start, warm cache and low-memory scenarios. Report actual results and reject candidates that fail quality, privacy or compatibility gates. No production implementation or validated model selection yet.
