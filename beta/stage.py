"""Stage the portable core and the private Python runtime for NSIS."""
import json
import sys
from pathlib import Path
import subprocess
import tempfile
import shutil
from install_ai import fetch
from safezip import safe_extract


def find_build_asset(exe, name):
    root = Path(exe).parent / "build"
    matches = [p for p in root.rglob(name) if p.is_file()]
    if not matches:
        raise FileNotFoundError(f"{name} was not produced by build.rs under {root}")
    return max(matches, key=lambda p: p.stat().st_mtime)


def main():
    subprocess.run([sys.executable, "scripts/package_preview.py", sys.argv[1]], check=True)
    stage = Path("dist/stage")
    if stage.exists():
        shutil.rmtree(stage)
    safe_extract("dist/Rainy-Lens-1.0.0-Core.zip", stage)
    asset = json.loads(Path("beta/assets.json").read_text())[0]
    with tempfile.TemporaryDirectory() as tmp:
        archive = Path(tmp) / "py.zip"
        if len(sys.argv) > 2 and sys.argv[2] != "-":
            import hashlib

            shutil.copyfile(sys.argv[2], archive)
            if hashlib.sha256(archive.read_bytes()).hexdigest() != asset["sha256"]:
                raise ValueError("Wrong runtime")
        else:
            fetch(asset, archive)
        safe_extract(archive, stage / "runtime")
    # Cargo writes OUT_DIR as build/rainy-lens-<hash>/out or build/rainy-lens/<hash>/out.
    assets = find_build_asset(sys.argv[1], "welcome.bmp")
    for name in ["rainy.ico", "welcome.bmp"]:
        shutil.copyfile(assets.parent / name, stage.parent / name)
    if len(sys.argv) > 3:
        shutil.copyfile(sys.argv[3], stage.parent / "lens32.exe")


if __name__ == "__main__":
    main()
