"""Measure pack open and lookup latency for the release CLI."""
import statistics
import subprocess
import sys
import time
from pathlib import Path

pack = Path(sys.argv[1] if len(sys.argv) > 1 else "dist/lexicon.sqlite3")
exe = Path("target/release/rainy-lens")
if not exe.exists():
    exe = Path("target/release/rainy-lens.exe")
phrases = ["File", "Save", "Save As", "&File...", "Home", "Open"]
samples = []
for phrase in phrases:
    start = time.perf_counter()
    subprocess.check_output([str(exe), str(pack), phrase])
    samples.append((time.perf_counter() - start) * 1000)
p95 = sorted(samples)[max(0, int(len(samples) * 0.95) - 1)]
print(
    {
        "lookups": len(samples),
        "p50_ms": round(statistics.median(samples), 2),
        "p95_ms": round(p95, 2),
        "max_ms": round(max(samples), 2),
    }
)
if p95 > 250:
    raise SystemExit(f"lookup p95 {p95:.1f} ms exceeds 250 ms budget")
