"""Optional per-user offline model installation. Never downloads during translation."""
import hashlib
import json
import sys
import traceback
from pathlib import Path
import shutil
import subprocess
import tempfile
import urllib.error
import urllib.request

# Embeddable CPython started with -I does not put this script's directory on
# sys.path, so safezip.py next to this file would otherwise fail to import.
ROOT = Path(__file__).resolve().parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from safezip import safe_extract

USER_AGENT = "RainyLens/1.0 (+https://github.com/ssboroo/Rainy-Lens)"
LOG_NAME = "ai-install.log"


def log_path(base: Path) -> Path:
    return base / LOG_NAME


def write_log(base: Path, message: str) -> None:
    line = message.rstrip() + "\n"
    try:
        with log_path(base).open("a", encoding="utf-8") as out:
            out.write(line)
    except OSError:
        pass
    print(message, flush=True)


def fetch(asset, path):
    last_error = None
    for attempt in range(3):
        try:
            print("Downloading", asset["name"], flush=True)
            request = urllib.request.Request(
                asset["url"], headers={"User-Agent": USER_AGENT}
            )
            with urllib.request.urlopen(request, timeout=180) as src, path.open("wb") as out:
                shutil.copyfileobj(src, out)
            with path.open("rb") as f:
                digest = hashlib.file_digest(f, "sha256").hexdigest()
            if digest != asset["sha256"]:
                raise ValueError(
                    f"Unexpected file digest for {asset['name']}: {digest}"
                )
            return
        except (OSError, urllib.error.URLError, TimeoutError, ValueError) as exc:
            last_error = exc
            if attempt == 2:
                raise RuntimeError(
                    f"Could not download {asset['name']} from {asset['url']}: {exc}"
                ) from exc
    raise RuntimeError(f"Could not download {asset['name']}: {last_error}")


def runtime_ready(root: Path) -> bool:
    return (root / "python.exe").is_file() and (root / "python311.dll").is_file()


def install(base):
    destination = base / "ai"
    if not runtime_ready(base / "runtime"):
        raise RuntimeError(
            "Private Python runtime is missing. Reinstall Rainy Lens and try again."
        )
    if destination.exists():
        write_log(base, "AI pack already installed. Checking it now.")
        try:
            check(base, destination)
            return
        except Exception as exc:
            write_log(base, f"Existing AI pack failed check ({exc}); reinstalling.")
            shutil.rmtree(destination, ignore_errors=True)
    assets = json.loads((base / "assets.json").read_text(encoding="utf8"))
    with tempfile.TemporaryDirectory(dir=base) as tmp:
        temp = Path(tmp)
        stage = temp / "runtime"
        shutil.copytree(base / "runtime", stage, ignore=shutil.ignore_patterns(
            "ocr_worker.py", "tesserocr*", "tessdata", "OCR-NOTICE.txt"))
        for asset in assets[1:]:
            path = temp / "asset.zip"
            fetch(asset, path)
            safe_extract(path, stage)
            path.unlink()
        check(base, stage)
        stage.rename(destination)


def check(base, root):
    worker = subprocess.run(
        [str(root / "python.exe"), "-I", "-u", str(base / "worker.py")],
        input=b"Please select a folder.\n",
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=180,
        check=False,
    )
    stdout = worker.stdout.decode("utf-8", "replace")
    stderr = worker.stderr.decode("utf-8", "replace").strip()
    if worker.returncode != 0:
        detail = stderr or stdout or f"exit {worker.returncode}"
        raise RuntimeError(f"AI worker self-test failed: {detail}")
    alphabet = (
        "АБВГДЕЁЖЗИЙКЛМНОӨПРСТУҮФХЦЧШЩЪЫЬЭЮЯ"
        "абвгдеёжзийклмноөпрстуүфхцчшщъыьэюя"
    )
    if not any(c in alphabet for c in stdout):
        raise ValueError(
            "AI translation self-test failed: "
            + (stdout.strip() or stderr or "empty worker output")
        )


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    base = ROOT
    if "--check-imports" in argv:
        import safezip  # noqa: F401

        print("AI installer imports OK")
        return 0
    try:
        if log_path(base).exists():
            log_path(base).unlink()
    except OSError:
        pass
    try:
        write_log(base, "Starting AI pack installation.")
        install(base)
        write_log(base, "AI ready. Return to Rainy Lens.")
        return 0
    except Exception as exc:
        write_log(base, f"AI setup failed: {exc}")
        write_log(base, traceback.format_exc())
        write_log(
            base,
            "Check the network, disk space, and that the private Python runtime is present.",
        )
        if sys.stdin is not None and sys.stdin.isatty():
            try:
                input("Press Enter to close.")
            except EOFError:
                pass
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
