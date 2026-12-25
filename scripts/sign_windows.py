"""Authenticode-sign Windows binaries and the installer when a certificate is configured.

Secrets:
  WINDOWS_CERT_PFX_BASE64  Base64-encoded PFX
  WINDOWS_CERT_PASSWORD    PFX password
  WINDOWS_CERT_PFX         Optional local PFX path instead of base64

If no certificate is configured, the script logs a skip line and exits 0.
"""
from __future__ import annotations

import argparse
import base64
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

TIMESTAMP_URL = "http://timestamp.digicert.com"


def configured():
    return bool(os.environ.get("WINDOWS_CERT_PFX") or os.environ.get("WINDOWS_CERT_PFX_BASE64"))


def find_signtool():
    override = os.environ.get("SIGNTOOL")
    if override and Path(override).is_file():
        return override
    found = shutil.which("signtool") or shutil.which("signtool.exe")
    if found:
        return found
    kits = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / "Windows Kits" / "10" / "bin"
    if kits.is_dir():
        matches = sorted(kits.glob("*/x64/signtool.exe"), reverse=True)
        if matches:
            return str(matches[0])
    raise FileNotFoundError("signtool.exe was not found")


def write_pfx(directory: Path) -> Path:
    target = directory / "codesign.pfx"
    local = os.environ.get("WINDOWS_CERT_PFX")
    if local:
        shutil.copyfile(local, target)
        return target
    raw = os.environ.get("WINDOWS_CERT_PFX_BASE64", "")
    target.write_bytes(base64.b64decode(raw))
    return target


def sign_files(paths):
    if not configured():
        print("Signing skipped: WINDOWS_CERT_PFX or WINDOWS_CERT_PFX_BASE64 is not configured.")
        return False
    password = os.environ.get("WINDOWS_CERT_PASSWORD", "")
    signtool = find_signtool()
    tmp = Path(tempfile.mkdtemp(prefix="rainy-sign-"))
    try:
        pfx = write_pfx(tmp)
        for path in paths:
            file = Path(path)
            if not file.is_file():
                raise FileNotFoundError(file)
            subprocess.run(
                [
                    signtool,
                    "sign",
                    "/fd",
                    "sha256",
                    "/td",
                    "sha256",
                    "/tr",
                    TIMESTAMP_URL,
                    "/f",
                    str(pfx),
                    "/p",
                    password,
                    str(file),
                ],
                check=True,
            )
            subprocess.run([signtool, "verify", "/pa", str(file)], check=True)
            print("Signed", file)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="+")
    args = parser.parse_args()
    sign_files(args.files)


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print("Signing failed:", exc, file=sys.stderr)
        raise SystemExit(1)
