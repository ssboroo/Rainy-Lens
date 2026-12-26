// Capture only a small foreground client region. Pixel data stays in memory.
use crate::local_ocr::{Fallback, Lines};
use crate::Result;
use windows::{
    core::HSTRING,
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*},
};

struct DibBitmap {
    handle: HBITMAP,
    bits: *mut core::ffi::c_void,
}

impl Drop for DibBitmap {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_invalid() {
                let _ = DeleteObject(self.handle);
            }
        }
    }
}

struct MemoryDc {
    dc: HDC,
    previous: HGDIOBJ,
}

impl Drop for MemoryDc {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.is_invalid() {
                if !self.previous.is_invalid() {
                    let _ = SelectObject(self.dc, self.previous);
                }
                let _ = DeleteDC(self.dc);
            }
        }
    }
}

struct WindowDc {
    hwnd: HWND,
    dc: HDC,
}

impl Drop for WindowDc {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.is_invalid() {
                ReleaseDC(self.hwnd, self.dc);
            }
        }
    }
}

unsafe fn dib_bitmap(width: i32, height: i32) -> Result<DibBitmap> {
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut bits = std::ptr::null_mut();
    let handle = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
    Ok(DibBitmap { handle, bits })
}

unsafe fn copy_from_dc(
    source: HDC,
    bitmap: &DibBitmap,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    print_window: Option<HWND>,
) -> Option<Vec<u8>> {
    if source.is_invalid() || bitmap.handle.is_invalid() || bitmap.bits.is_null() {
        return None;
    }
    let mem = CreateCompatibleDC(source);
    if mem.is_invalid() {
        return None;
    }
    let previous = SelectObject(mem, bitmap.handle);
    let selected = MemoryDc { dc: mem, previous };
    if previous.is_invalid() {
        return None;
    }
    let copied = if let Some(owner) = print_window {
        let printed = windows::Win32::Storage::Xps::PrintWindow(
            owner,
            selected.dc,
            windows::Win32::Storage::Xps::PRINT_WINDOW_FLAGS(2),
        );
        printed.as_bool() || BitBlt(selected.dc, 0, 0, width, height, source, 0, 0, SRCCOPY).is_ok()
    } else {
        BitBlt(selected.dc, 0, 0, width, height, source, x, y, SRCCOPY).is_ok()
    };
    let _ = GdiFlush();
    if !copied {
        return None;
    }
    // Top-down 32bpp DIB rows are DWORD aligned without padding.
    Some(
        std::slice::from_raw_parts(bitmap.bits.cast::<u8>(), (width * height * 4) as usize)
            .to_vec(),
    )
}

pub unsafe fn pixels(
    owner: HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<Option<Vec<u8>>> {
    if width <= 0 || height <= 0 || i64::from(width) * i64::from(height) > 10000000 {
        return Ok(None);
    }
    let bitmap = dib_bitmap(width, height)?;
    let dc = WindowDc {
        hwnd: owner,
        dc: GetDC(owner),
    };
    Ok(copy_from_dc(dc.dc, &bitmap, x, y, width, height, None))
}

pub struct Capture {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

/// One composited snapshot of the target window. PrintWindow keeps the overlay
/// from contaminating samples; BitBlt is the fallback for classic GDI surfaces.
pub unsafe fn capture_window(owner: HWND) -> Result<Option<Capture>> {
    capture_hwnd(owner, owner)
}

/// Capture a host window or a related popup. The foreground window must still
/// be `foreground` so a dismissed menu cannot paint a stale sample.
pub unsafe fn capture_hwnd(hwnd: HWND, foreground: HWND) -> Result<Option<Capture>> {
    if hwnd.is_invalid() || !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
        return Ok(None);
    }
    let mut wr = RECT::default();
    GetWindowRect(hwnd, &mut wr)?;
    let width = wr.right - wr.left;
    let height = wr.bottom - wr.top;
    if width < 10
        || height < 10
        || i64::from(width) * i64::from(height) > 10000000
        || GetForegroundWindow() != foreground
    {
        return Ok(None);
    }
    let bitmap = dib_bitmap(width, height)?;
    let window_dc = WindowDc {
        hwnd,
        dc: GetWindowDC(hwnd),
    };
    Ok(
        copy_from_dc(window_dc.dc, &bitmap, 0, 0, width, height, Some(hwnd)).map(|pixels| {
            Capture {
                x: wr.left,
                y: wr.top,
                width,
                height,
                pixels,
            }
        }),
    )
}
type Hit = (RECT, String, String);

#[derive(Default)]
pub struct Reader {
    engine: Option<(usize, OcrEngine)>,
    fallback: Fallback,
    ribbon: Option<(u64, Vec<Hit>)>,
    hover: Option<(u64, Lines)>,
}

impl Reader {
    pub fn invalidate(&mut self) {
        self.ribbon = None;
        self.hover = None;
    }

    fn native(&mut self, data: &[u8], width: i32, height: i32, lang: usize) -> Result<Lines> {
        if self.engine.as_ref().is_none_or(|(id, _)| *id != lang) {
            let code = HSTRING::from(crate::terms::LANG[lang].2);
            let language = Language::CreateLanguage(&code)?;
            self.engine = Some((lang, OcrEngine::TryCreateFromLanguage(&language)?));
        }
        let engine = &self.engine.as_ref().ok_or("Missing OCR engine")?.1;
        let writer = DataWriter::new()?;
        writer.WriteBytes(data)?;
        let image = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            width,
            height,
        )?;
        let result = engine.RecognizeAsync(&image)?.get()?;
        let mut lines = vec![];
        for line in result.Lines()? {
            let mut words = vec![];
            for word in line.Words()? {
                let b = word.BoundingRect()?;
                words.push((
                    b.X as i32,
                    b.Y as i32,
                    (b.X + b.Width) as i32,
                    (b.Y + b.Height) as i32,
                    word.Text()?.to_string(),
                ));
            }
            if !words.is_empty() {
                lines.push(words);
            }
        }
        Ok(lines)
    }

    fn recognize(&mut self, mut data: Vec<u8>, w: i32, h: i32, lang: usize) -> Result<Lines> {
        for alpha in data.iter_mut().skip(3).step_by(4) {
            *alpha = 255;
        }
        let result = self.native(&data, w, h, lang);
        if lang == 0 && !matches!(&result, Ok(lines) if !lines.is_empty()) {
            return self.fallback.read(&data, w, h).or(result);
        }
        result
    }

    pub unsafe fn read(&mut self, pt: POINT, owner: HWND, lang: usize) -> Result<Option<String>> {
        let mut p = pt;
        ScreenToClient(owner, &mut p).ok()?;
        let mut r = RECT::default();
        GetClientRect(owner, &mut r)?;
        let x = (p.x - 500).max(0);
        let y = (p.y - 68).max(0);
        let width = (r.right - x).min(1000);
        let height = (r.bottom - y).min(136);
        if width < 10
            || height < 10
            || p.x < x
            || p.y < y
            || p.x >= x + width
            || p.y >= y + height
            || GetForegroundWindow() != owner
        {
            return Ok(None);
        }
        let Some(data) = pixels(owner, x, y, width, height)? else {
            return Ok(None);
        };
        let key = crate::layout::fingerprint((owner.0 as usize, lang, width, height, &data));
        if self.hover.as_ref().is_none_or(|(k, _)| *k != key) {
            self.hover = Some((key, self.recognize(data, width, height, lang)?));
        }
        let (_, lines) = self.hover.as_ref().ok_or("Missing OCR capture")?;
        for line in lines {
            for (left, top, right, bottom, _) in line {
                if (left - 5..=right + 5).contains(&(p.x - x))
                    && (top - 3..=bottom + 3).contains(&(p.y - y))
                {
                    let words: Vec<_> = line.iter().map(|w| w.4.as_str()).collect();
                    let separator = if matches!(lang, 2 | 3) { "" } else { " " };
                    return Ok(Some(words.join(separator)));
                }
            }
        }
        Ok(None)
    }

    pub unsafe fn ribbon(
        &mut self,
        owner: HWND,
        lang: usize,
        dpi: i32,
        mut translate: impl FnMut(&str) -> Option<String>,
    ) -> Result<Vec<Hit>> {
        let mut r = RECT::default();
        GetClientRect(owner, &mut r)?;
        let mut origin = POINT::default();
        ClientToScreen(owner, &mut origin).ok()?;
        let mut out = vec![];
        let max = OcrEngine::MaxImageDimension().unwrap_or(4096) as i32;
        let width = r.right.min(max).min(4096);
        let height = r.bottom.min(222 * dpi / 96).min(512);
        if width < 40 || height < 40 || GetForegroundWindow() != owner {
            return Ok(out);
        }
        let Some(data) = pixels(owner, 0, 0, width, height)? else {
            return Ok(out);
        };
        let key = crate::layout::fingerprint((
            owner.0 as usize,
            lang,
            dpi,
            width,
            height,
            origin.x,
            origin.y,
            &data,
        ));
        if let Some((k, rows)) = &self.ribbon {
            if *k == key {
                return Ok(rows.clone());
            }
        }
        for words in self.recognize(data, width, height, lang)? {
            let mut i = 0;
            while i < words.len() {
                let mut end = i + 1;
                while end < words.len() && end - i < 6 {
                    let gap = words[end].0 - words[end - 1].2;
                    if gap > 11 * dpi / 96 {
                        break;
                    }
                    end += 1;
                }
                let parts = words[i..end].iter().map(|w| w.4.as_str());
                let Some((step, source, text)) = crate::recognition::longest(parts, &mut translate)
                else {
                    i += 1;
                    continue;
                };
                let span = &words[i..i + step];
                let pad = 2 * dpi / 96;
                let rect = RECT {
                    left: origin.x + span[0].0 - pad,
                    right: origin.x + span[step - 1].2 + pad,
                    top: origin.y + span.iter().map(|w| w.1).min().unwrap_or(0) - pad,
                    bottom: origin.y + span.iter().map(|w| w.3).max().unwrap_or(0) + pad,
                };
                out.push((rect, source, text));
                i += step;
            }
        }
        self.ribbon = Some((key, out.clone()));
        Ok(out)
    }
}
