import io
import pathlib
import sys
import tempfile
import unittest
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "beta"))

import safezip
import worker


class SafeZip(unittest.TestCase):
    def test_rejects_parent_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            archive = root / "slip.zip"
            with zipfile.ZipFile(archive, "w") as bundle:
                bundle.writestr("../escape.txt", "nope")
            with self.assertRaises(ValueError):
                safezip.safe_extract(archive, root / "out")
            self.assertFalse((root / "escape.txt").exists())

    def test_extracts_normal_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            archive = root / "ok.zip"
            with zipfile.ZipFile(archive, "w") as bundle:
                bundle.writestr("pkg/readme.txt", "ok")
            safezip.safe_extract(archive, root / "out")
            self.assertEqual((root / "out/pkg/readme.txt").read_text(), "ok")


class WorkerRules(unittest.TestCase):
    def test_rejects_protected_and_short_text(self):
        for text in ["", "A", "Save {name}", "https://example.com", "C:\\Windows"]:
            self.assertFalse(worker.allowed(text))
        self.assertTrue(worker.allowed("Please select a folder."))

    def test_requires_mongolian_and_same_digits(self):
        self.assertTrue(worker.accept("Open 2 files", "2 файл нээх"))
        self.assertFalse(worker.accept("Open 2 files", "Open 2 files"))
        self.assertFalse(worker.accept("Open 2 files", "3 файл нээх"))


class InstallerFiles(unittest.TestCase):
    def test_installer_ships_safezip(self):
        nsi = (ROOT / "beta/setup.nsi").read_text(encoding="utf-8")
        self.assertIn('File "safezip.py"', nsi)
        self.assertIn("Rainy-Lens-Setup.exe", nsi)
        self.assertTrue((ROOT / "beta/safezip.py").is_file())
        self.assertIn("ai-install.log", nsi)
        self.assertIn('"$INSTDIR"', nsi)

    def test_isolated_python_can_import_ai_installer(self):
        script = ROOT / "beta" / "install_ai.py"
        result = __import__("subprocess").run(
            [sys.executable, "-I", str(script), "--check-imports"],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertIn("AI installer imports OK", result.stdout)

    def test_stage_bundles_ai_runtime_dlls(self):
        stage = (ROOT / "beta/stage.py").read_text(encoding="utf-8")
        self.assertIn("msvcp140.dll", stage)
        self.assertIn("bundle_crt", stage)


if __name__ == "__main__":
    unittest.main()
