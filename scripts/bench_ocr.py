"""Measure the packaged x64 fallback on fixed synthetic captions, including pipe IO."""
import base64
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import zlib


def samples():
    # Text rendered with ImageMagick, DejaVu Sans, 330x48, #17181b on #f6f7f9.
    # The dark theme is a bytewise inversion of the same raster.
    source = Path(__file__).with_name("ocr-samples.json")
    inverse = bytes(range(255, -1, -1))
    for size, label, data in json.loads(source.read_text(encoding="ascii")):
        pixels = zlib.decompress(base64.b64decode(data, validate=True))
        if len(pixels) != 330*48:
            raise ValueError("Invalid OCR test raster")
        for theme, image in [("light", pixels), ("dark", pixels.translate(inverse))]:
            yield size, theme, label, b"330 48\n" + image


def run(runtime):
    cases = list(samples())
    command = [runtime / "python.exe", "-I", runtime / "ocr_worker.py"]
    start = time.perf_counter()
    result = subprocess.run(command, input=b"".join(c[3] for c in cases),
                            stdout=subprocess.PIPE, check=True, timeout=60,
                            env=dict(os.environ, OMP_THREAD_LIMIT="1"))
    elapsed_ms = (time.perf_counter() - start)*1000
    errors = []
    for (pt, theme, expected, _), row in zip(cases, result.stdout.splitlines(), strict=True):
        text = " ".join(word[4] for line in json.loads(row) for word in line)
        if text.casefold() != expected.casefold():
            errors.append([pt, theme, expected, text])
    print(json.dumps({"engine": "tessdata_fast eng", "frames": len(cases),
                      "exact_ignoring_case": len(cases)-len(errors),
                      "batch_ms": round(elapsed_ms, 1),
                      "mean_ms_including_startup": round(elapsed_ms/len(cases), 2),
                      "misses": errors}, ensure_ascii=True))


if __name__ == "__main__":
    run(Path(sys.argv[1] if len(sys.argv) > 1 else "dist/stage/runtime").resolve())
