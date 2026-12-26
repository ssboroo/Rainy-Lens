"""Stage the portable core and the private Python runtime for NSIS."""
import json
import os
import sys
from pathlib import Path
import subprocess
import tempfile
import shutil
import urllib.request

from install_ai import USER_AGENT, fetch
from safezip import safe_extract
from stage_ocr import stage_ocr

CRT_DLLS = (
    "msvcp140.dll",
    "msvcp140_1.dll",
    "vcruntime140.dll",
    "vcruntime140_1.dll",
    "concrt140.dll",
)
VC_REDIST_URL = "https://aka.ms/vs/17/release/vc_redist.x64.exe"


def find_build_asset(exe, name):
    root = Path(exe).parent / "build"
    matches = [p for p in root.rglob(name) if p.is_file()]
    if not matches:
        raise FileNotFoundError(f"{name} was not produced by build.rs under {root}")
    return max(matches, key=lambda p: p.stat().st_mtime)


def copy_windows_crt(runtime: Path) -> bool:
    system = Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32"
    copied = 0
    for name in CRT_DLLS:
        src = system / name
        if src.is_file():
            shutil.copyfile(src, runtime / name)
            copied += 1
    return copied >= 3 and (runtime / "msvcp140.dll").is_file()


def extract_linux_crt(runtime: Path) -> bool:
    cache = Path("dist/vc_redist.x64.exe")
    cache.parent.mkdir(parents=True, exist_ok=True)
    if not cache.is_file():
        request = urllib.request.Request(VC_REDIST_URL, headers={"User-Agent": USER_AGENT})
        with urllib.request.urlopen(request, timeout=180) as src, cache.open("wb") as out:
            shutil.copyfileobj(src, out)
    cabextract = shutil.which("cabextract")
    seven = shutil.which("7z")
    if not cabextract:
        raise RuntimeError("cabextract is required to bundle the VC++ runtime on Linux")
    with tempfile.TemporaryDirectory() as tmp:
        bundle = Path(tmp) / "bundle"
        payload = Path(tmp) / "crt"
        bundle.mkdir()
        payload.mkdir()
        subprocess.run([cabextract, "-d", str(bundle), str(cache)], check=True)
        cab = None
        for candidate in bundle.iterdir():
            if not candidate.is_file():
                continue
            header = candidate.read_bytes()[:4]
            if header != b"MSCF":
                continue
            listing = subprocess.check_output(["cabextract", "-l", str(candidate)], text=True)
            if "msvcp140.dll_amd64" in listing:
                cab = candidate
                break
        if cab is None:
            raise RuntimeError("Could not find the x64 VC++ runtime CAB in vc_redist")
        subprocess.run([cabextract, "-d", str(payload), str(cab)], check=True)
        copied = 0
        for name in CRT_DLLS:
            src = payload / f"{name}_amd64"
            if src.is_file():
                shutil.copyfile(src, runtime / name)
                copied += 1
        if seven and copied < 3:
            raise RuntimeError("VC++ runtime extraction was incomplete")
    return (runtime / "msvcp140.dll").is_file()


def bundle_crt(runtime: Path) -> None:
    runtime.mkdir(parents=True, exist_ok=True)
    ok = copy_windows_crt(runtime) if sys.platform == "win32" else extract_linux_crt(runtime)
    if not ok:
        raise RuntimeError(
            "Microsoft Visual C++ x64 runtime DLLs are required for the optional AI pack"
        )


def main():
    subprocess.run([sys.executable, "scripts/package_preview.py", sys.argv[1]], check=True)
    stage = Path("dist/stage")
    if stage.exists():
        shutil.rmtree(stage)
    safe_extract("dist/Rainy-Lens-1.2.0-Core.zip", stage)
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
    bundle_crt(stage / "runtime")
    stage_ocr(stage / "runtime")
    # Cargo writes OUT_DIR as build/rainy-lens-<hash>/out or build/rainy-lens/<hash>/out.
    assets = find_build_asset(sys.argv[1], "welcome.bmp")
    for name in ["rainy.ico", "welcome.bmp"]:
        shutil.copyfile(assets.parent / name, stage.parent / name)
    if len(sys.argv) > 3:
        shutil.copyfile(sys.argv[3], stage.parent / "lens32.exe")


if __name__ == "__main__":
    main()
