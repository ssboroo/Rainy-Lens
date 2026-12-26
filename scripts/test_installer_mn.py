"""Regression checks for Mongolian setup captions and Windows font coverage."""
import codecs
import os
from pathlib import Path
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "beta" / "setup.nsi"


class MongolianInstaller(unittest.TestCase):
    def test_explicit_utf8_input_and_unicode_output(self):
        # Without the BOM makensis on an English build host used ACP even with
        # Unicode output, corrupting every custom Cyrillic caption.
        raw = SCRIPT.read_bytes()
        self.assertTrue(raw.startswith(codecs.BOM_UTF8))
        text = raw.decode("utf-8-sig")
        self.assertEqual(text.splitlines()[0], "# -*- coding: utf-8 -*-")
        self.assertIn("Unicode true", text.splitlines())
        self.assertIn('SetFont "Segoe UI" 9', text.splitlines())
        self.assertIn('!insertmacro MUI_LANGUAGE "Mongolian"', text)
        for caption in ("Цэс, товчийг", "Өмнөх хувилбар", "бэлэн боллоо",
                        "офлайн толь", "товчлол үүсгэх", "Эхлээд Rainy Lens"):
            self.assertIn(caption, text)
        self.assertFalse(any(c in text for c in "ÐÑÒÓ�"))

    @unittest.skipUnless(os.name == "nt", "Windows GDI font test")
    def test_segoe_ui_covers_mongolian(self):
        import ctypes as c
        from ctypes import wintypes as w

        gdi = c.WinDLL("gdi32", use_last_error=True)

        def function(name, result, *params):
            fn = getattr(gdi, name)
            fn.argtypes = params
            fn.restype = result
            return fn

        create_dc = function("CreateCompatibleDC", w.HDC, w.HDC)
        delete_dc = function("DeleteDC", w.BOOL, w.HDC)
        create_font = function("CreateFontW", w.HANDLE, *([c.c_int] * 13), w.LPCWSTR)
        select = function("SelectObject", w.HANDLE, w.HDC, w.HANDLE)
        delete = function("DeleteObject", w.BOOL, w.HANDLE)
        get_name = function("GetTextFaceW", c.c_int, w.HDC, c.c_int, w.LPWSTR)
        glyphs = function("GetGlyphIndicesW", w.DWORD, w.HDC, w.LPCWSTR, c.c_int,
                          c.POINTER(w.WORD), w.DWORD)
        alphabet = "АБВГДЕЁЖЗИЙКЛМНОӨПРСТУҮФХЦЧШЩЪЫЬЭЮЯ"
        letters = alphabet + alphabet.lower()
        indices = (w.WORD * len(letters))()
        dc = create_dc(None)
        self.assertTrue(dc)
        self.addCleanup(delete_dc, dc)
        for weight in (400, 700):
            font = create_font(-12, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 0, 0, "Segoe UI")
            self.assertTrue(font)
            old = select(dc, font)
            try:
                face = c.create_unicode_buffer(64)
                self.assertGreater(get_name(dc, len(face), face), 0)
                self.assertEqual(face.value, "Segoe UI")
                count = glyphs(dc, letters, len(letters), indices, 1)
                self.assertEqual(count, len(letters))
                self.assertEqual([s for s, g in zip(letters, indices) if g == 0xffff], [])
            finally:
                select(dc, old)
                delete(font)
