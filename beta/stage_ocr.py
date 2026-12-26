"""Bundle an isolated offline OCR fallback into the x64 embedded runtime."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zlib
import base64

from install_ai import fetch
from safezip import safe_extract

BETA = Path(__file__).resolve().parent
WHEEL = {
    "name": "tesserocr-2.11.0-cp311-cp311-win_amd64.whl",
    "url": "https://github.com/simonflueckiger/tesserocr-windows_build/releases/download/"
           "tesserocr-v2.11.0-tesseract-5.5.3/tesserocr-2.11.0-cp311-cp311-win_amd64.whl",
    "sha256": "f83cbc0d8440cd694a36a7370382554f2ac2bc7ce96721aa71763dd042ec1f5e",
}
ENGLISH = {
    "name": "eng.traineddata",
    "url": "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/"
           "87416418657359cb625c412a48b6e1d6d41c29bd/eng.traineddata",
    "sha256": "7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2",
}


def stage_ocr(runtime):
    with tempfile.TemporaryDirectory() as tmp:
        wheel = Path(tmp) / WHEEL["name"]
        fetch(WHEEL, wheel)
        safe_extract(wheel, runtime)
    data = runtime / "tessdata"
    data.mkdir(exist_ok=True)
    fetch(ENGLISH, data / ENGLISH["name"])
    shutil.copyfile(BETA / "ocr_worker.py", runtime / "ocr_worker.py")
    shutil.copyfile(BETA / "OCR-NOTICE.txt", runtime / "OCR-NOTICE.txt")
    if sys.platform != "win32":
        return
    # Test two frames on the packaged interpreter, without Pillow or network.
    pixels = zlib.decompress(base64.b64decode((BETA / "ocr-fixture.b64").read_bytes()))
    frame = b"260 58\n" + pixels
    assert len(pixels) == 260*58
    proc = subprocess.run([runtime / "python.exe", "-I", runtime / "ocr_worker.py"],
                          input=frame*2, stdout=subprocess.PIPE, check=True, timeout=30)
    replies = [json.loads(line) for line in proc.stdout.splitlines()]
    if len(replies) != 2 or not all(
        "settings" in [w[4].lower() for line in reply for w in line] for reply in replies
    ):
        raise ValueError("Bundled OCR failed the two-frame English label check")
    subprocess.run([sys.executable, BETA.parent / "scripts" / "bench_ocr.py", runtime],
                   check=True, timeout=75)
