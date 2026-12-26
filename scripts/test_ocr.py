"""Exercise the same frame protocol and TSV parser as the installed fallback."""
import io
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "beta"))
import ocr_worker

TSV = """5\t1\t1\t1\t1\t1\t0\t0\t4\t6\t92.6\tSave
5\t1\t1\t1\t1\t2\t5\t0\t2\t6\t85\tAs
5\t1\t1\t1\t2\t1\t1\t6\t4\t6\t78\tPrint
5\t1\t1\t1\t3\t1\t1\t6\t4\t6\t15\tnoise
5\t1\t1\t1\t4\t1\t8\t0\t10\t6\t95\toutside"""


class FakeEngine:
    calls = 0
    resets = 0

    def SetImageBytes(self, data, width, height, channels, stride):
        assert len(data) == width*height and stride == width and channels == 1
        self.calls += 1

    def GetTSVText(self, page):
        return TSV

    def Clear(self):
        self.resets += 1


class OfflineOcr(unittest.TestCase):
    def test_bounded_frames_and_confidence(self):
        api = FakeEngine()
        frame = b"8 12\n" + bytes(range(96))
        out = io.StringIO()
        ocr_worker.serve(api, io.BytesIO(frame*2), out)
        self.assertEqual((api.calls, api.resets), (2, 2))
        replies = [json.loads(row) for row in out.getvalue().splitlines()]
        self.assertEqual(replies, [[[[0, 0, 4, 6, "Save"], [5, 0, 7, 6, "As"]],
                                    [[1, 6, 5, 12, "Print"]]]]*2)

    def test_wrapped_suffix_needs_a_reliable_aligned_first_line(self):
        boxes = [
            (199, 141, 37, 14, 19, "Used"),
            (196, 117, 63, 18, 96, "Recently"),
            (643, 117, 58, 14, 93, "Math"),
            (648, 142, 26, 17, 21, "Trig"),
            (700, 142, 37, 14, 31, "Used"),
            (199, 220, 37, 14, 22, "Used"),
            (199, 141, 37, 14, 45, "Options"),
            (648, 142, 26, 17, 42, "noise"),
        ]
        tsv = "\n".join(f"5\t1\t{i}\t1\t1\t1\t" + "\t".join(map(str, box))
                        for i, box in enumerate(boxes))
        lines = ocr_worker.lines(tsv, 800, 240)
        self.assertCountEqual([w[4] for line in lines for w in line],
                              ["Recently", "Used", "Math", "Trig"])

    def test_high_contrast_button_keeps_ink_coordinates(self):
        w, h = 320, 64
        image = bytearray([235]) * (w*h)
        for y in range(10, 46):
            image[y*w+200:y*w+302] = bytes([85])*102
        for y in range(21, 36):
            image[y*w+232:y*w+235] = bytes([245])*3
        source = bytes(image)
        result = ocr_worker.toolbar_contrast(source, w, h)
        self.assertEqual(len(result), len(source))
        self.assertEqual(result[28*w+230:28*w+236], bytes([255, 255, 0, 0, 0, 255]))
        self.assertEqual(result[28*w:28*w+200], source[28*w:28*w+200])
        self.assertEqual(result[46*w:], source[46*w:])
        for theme in (30, 245):
            blank = bytes([theme]) * (w*h)
            self.assertIs(ocr_worker.toolbar_contrast(blank, w, h), blank)

    def test_never_process_invalid_or_short_buffers(self):
        for raw in (b"4097 1\n", b"0 10\n", b"4096 1024\n", b"10 10\nshort"):
            api = FakeEngine()
            ocr_worker.serve(api, io.BytesIO(raw), io.StringIO())
            self.assertEqual(api.calls, 0)
