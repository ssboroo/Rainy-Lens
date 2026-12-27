import os
import pathlib
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "beta"))

import check_imports
import sign_windows
import stage


class AssetDiscovery(unittest.TestCase):
    def test_finds_new_and_old_cargo_layouts(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            exe = root / "release" / "rainy-lens.exe"
            exe.parent.mkdir()
            exe.write_bytes(b"MZ")
            old = root / "release" / "build" / "rainy-lens-abc" / "out"
            new = root / "release" / "build" / "rainy-lens" / "def" / "out"
            old.mkdir(parents=True)
            new.mkdir(parents=True)
            (old / "welcome.bmp").write_bytes(b"old")
            (new / "welcome.bmp").write_bytes(b"new")
            found = stage.find_build_asset(exe, "welcome.bmp")
            self.assertTrue(found.is_file())


class Signing(unittest.TestCase):
    def test_skips_without_certificate(self):
        with patch.dict(os.environ, {}, clear=False):
            os.environ.pop("WINDOWS_CERT_PFX", None)
            os.environ.pop("WINDOWS_CERT_PFX_BASE64", None)
            self.assertFalse(sign_windows.configured())
            self.assertFalse(sign_windows.sign_files(["missing.exe"]))


class ProductionRelease(unittest.TestCase):
    def test_release_workflow_and_docs(self):
        workflow = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
        self.assertIn("tags: ['v*']", workflow)
        self.assertIn("workflow_dispatch:", workflow)
        self.assertIn("default: v1.2.0", workflow)
        self.assertIn("contents: write", workflow)
        self.assertIn("windows-2022", workflow)
        self.assertIn("dist/SHA256SUMS.txt", workflow)
        self.assertIn("gh release create", workflow)
        self.assertIn("Rainy-Lens-Setup.exe", workflow)
        changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        release = (ROOT / "docs/RELEASE.md").read_text(encoding="utf-8")
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        self.assertIn("v1.2.0", changelog)
        self.assertIn("[1.2.0]", changelog)
        self.assertIn("workflow_dispatch", release)
        self.assertIn("SHA256SUMS.txt", release)
        self.assertIn("https://github.com/ssboroo/Rainy-Lens/releases/latest", readme)
        self.assertIn("v1.2.0", release)
        self.assertIn("3-day free trial", readme)
        self.assertIn("RAINY-XXXX-XXXX-XXXX", readme)
        self.assertIn("14 days", readme)
        self.assertIn("hashed machine fingerprint", readme)
        coverage = (ROOT / "docs/COVERAGE.md").read_text(encoding="utf-8")
        self.assertIn("1.2.0", coverage)
        for category in [
            "Office and documents",
            "Web browsers",
            "Communication",
            "Graphic design and photo",
            "Video and audio",
            "Architecture, engineering, and 3D",
            "Software development",
            "File, system, and PC management",
            "Security and antivirus",
            "AI tools",
        ]:
            self.assertIn(category, coverage)
            self.assertIn(category, readme)
        self.assertIn("Hover, Region, or optional OCR", coverage)
        self.assertNotIn("beta release", readme.lower())
        self.assertNotIn("preview release", readme.lower())
        cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        nsi = (ROOT / "beta/setup.nsi").read_text(encoding="utf-8")
        preview = (ROOT / "PREVIEW.md").read_text(encoding="utf-8")
        self.assertIn('version = "1.2.0"', cargo)
        self.assertIn('Name "Rainy Lens 1.2.0"', nsi)
        self.assertIn("RAINY LENS 1.2.0", preview)


class LicenseFiles(unittest.TestCase):
    def test_apache_license_and_notice(self):
        license_text = (ROOT / "LICENSE").read_text(encoding="utf-8")
        notice = (ROOT / "NOTICE").read_text(encoding="utf-8")
        cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        self.assertIn("Apache License", license_text)
        self.assertIn("Version 2.0, January 2004", license_text)
        self.assertIn("Boroo Boldkhuu / ssboroo", license_text)
        self.assertIn("Copyright 2026 Boroo Boldkhuu / ssboroo", notice)
        self.assertIn('license = "Apache-2.0"', cargo)


class ImportCheck(unittest.TestCase):
    def test_flags_mingw_and_msvc_runtime_dlls(self):
        self.assertFalse(check_imports.is_system_dll("libgcc_s_seh-1.dll"))
        self.assertFalse(check_imports.is_system_dll("libwinpthread-1.dll"))
        self.assertFalse(check_imports.is_system_dll("vcruntime140.dll"))
        self.assertTrue(check_imports.is_system_dll("kernel32.dll"))
        self.assertTrue(check_imports.is_system_dll("api-ms-win-crt-runtime-l1-1-0.dll"))
        self.assertTrue(check_imports.is_system_dll("msvcrt.dll"))
        self.assertTrue(check_imports.is_system_dll("winhttp.dll"))


if __name__ == "__main__":
    unittest.main()
