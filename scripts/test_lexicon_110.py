import json
import pathlib
import sqlite3
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
DICT = ROOT / "dictionaries/en-mn"
NEW_FILES = [
    "windows-core-110.jsonl",
    "office-suite-110.jsonl",
    "browser-apps-110.jsonl",
    "developer-apps-110.jsonl",
    "desktop-apps-110.jsonl",
    "dialogs-status-110.jsonl",
    "creative-design-110.jsonl",
    "video-audio-110.jsonl",
    "cad-engineering-110.jsonl",
    "three-d-110.jsonl",
    "dev-tools-110.jsonl",
    "files-system-110.jsonl",
    "security-av-110.jsonl",
    "comms-ai-110.jsonl",
]


def load_rows():
    rows = []
    for path in sorted(DICT.glob("*.jsonl")):
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                rows.append(json.loads(line))
    return rows


class Lexicon110(unittest.TestCase):
    def test_new_files_follow_schema_and_grow_the_pack(self):
        before_files = [p for p in DICT.glob("*.jsonl") if p.name not in NEW_FILES]
        before = 0
        for path in before_files:
            before += sum(1 for line in path.read_text(encoding="utf-8").splitlines() if line.strip())
        added = 0
        for name in NEW_FILES:
            path = DICT / name
            self.assertTrue(path.is_file(), name)
            for line in path.read_text(encoding="utf-8").splitlines():
                if not line.strip():
                    continue
                row = json.loads(line)
                for field in ("source", "target", "domain", "source_lang", "target_lang", "status", "provenance"):
                    self.assertTrue(row.get(field), f"{name} missing {field}")
                self.assertEqual(row["source_lang"], "en")
                self.assertEqual(row["target_lang"], "mn")
                self.assertEqual(row["status"], "draft")
                self.assertIn("1.1.0", row["provenance"])
                mongolian = any("\u0400" <= ch <= "\u04FF" for ch in row["target"])
                technical = all(ord(ch) < 128 for ch in row["target"]) and len(row["target"]) <= 32
                self.assertTrue(mongolian or technical, row)
                added += 1
        self.assertGreaterEqual(added, 2500)
        self.assertGreater(before + added, before)

    def test_required_professional_and_category_phrases_exist(self):
        phrases = {
            " ".join(row["source"].split()).casefold()
            for row in load_rows()
        }
        required = [
            "layer mask",
            "render queue",
            "object mode",
            "geometry nodes",
            "start streaming",
            "audio mixer",
            "quick scan",
            "real-time protection",
            "new chat",
            "system prompt",
            "load model",
            "extract files",
            "unattended access",
            "share link",
            "containers",
            "collections",
            "bluetooth & devices",
            "windows update",
            "developer tools",
            "screen share",
        ]
        for phrase in required:
            self.assertIn(phrase, phrases, phrase)

    def test_built_pack_resolves_expanded_labels(self):
        pack = ROOT / "dist/lexicon.sqlite3"
        if not pack.exists():
            self.skipTest("pack not built")
        db = sqlite3.connect(pack)
        self.addCleanup(db.close)
        for phrase, expected in [
            ("layer mask", "Давхаргын маск"),
            ("object mode", "Объектын горим"),
            ("start streaming", "Дамжуулалт эхлүүлэх"),
            ("quick scan", "Шуурхай шалгалт"),
            ("new chat", "Шинэ чат"),
        ]:
            rows = db.execute(
                "SELECT DISTINCT translation FROM terms WHERE phrase=? AND context='' AND domain NOT IN ('reference','emoji')",
                (phrase,),
            ).fetchall()
            self.assertEqual(rows, [(expected,)], phrase)


if __name__ == "__main__":
    unittest.main()
