// Capture only a small foreground client region. Pixel data stays in memory.
use crate::Result;
use windows::{
    core::HSTRING,
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*},
};

pub unsafe fn read(pt: POINT, owner: HWND, lang_id: usize) -> Result<Option<String>> {
    let lang = Language::CreateLanguage(&HSTRING::from(crate::terms::LANG[lang_id].2))?;
    if !OcrEngine::IsLanguageSupported(&lang)? {
        return Err(format!("{} OCR unavailable", crate::terms::LANG[lang_id].1).into());
    }
    let engine = OcrEngine::TryCreateFromLanguage(&lang)?;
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
    let Some(result) = recognize(owner, x, y, width, height, &engine)? else {
        return Ok(None);
    };
    for line in result.Lines()? {
        for word in line.Words()? {
            let b = word.BoundingRect()?;
            let dx = (p.x - x) as f32 - b.X;
            let dy = (p.y - y) as f32 - b.Y;
            if dx >= -5.0 && dx <= b.Width + 5.0 && dy >= -3.0 && dy <= b.Height + 3.0 {
                return Ok(Some(line.Text()?.to_string()));
            }
        }
    }
    Ok(None)
}

unsafe fn recognize(
    owner: HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    engine: &OcrEngine,
) -> Result<Option<windows::Media::Ocr::OcrResult>> {
    let Some(data) = pixels(owner, x, y, width, height)? else {
        return Ok(None);
    };
    decode(data, width, height, engine)
}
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
fn decode(
    mut bytes: Vec<u8>,
    width: i32,
    height: i32,
    engine: &OcrEngine,
) -> Result<Option<windows::Media::Ocr::OcrResult>> {
    for a in bytes.iter_mut().skip(3).step_by(4) {
        *a = 255;
    }
    let writer = DataWriter::new()?;
    writer.WriteBytes(&bytes)?;
    let image = SoftwareBitmap::CreateCopyFromBuffer(
        &writer.DetachBuffer()?,
        BitmapPixelFormat::Bgra8,
        width,
        height,
    )?;
    let result = engine.RecognizeAsync(&image)?.get()?;

    Ok(Some(result))
}

pub type RibbonCache = Option<(u64, Vec<(RECT, String)>)>;
pub unsafe fn ribbon(
    cache: &mut RibbonCache,
    owner: HWND,
    lang_id: usize,
    dpi: i32,
) -> Result<Vec<(RECT, String)>> {
    let mut r = RECT::default();
    GetClientRect(owner, &mut r)?;
    let mut origin = POINT::default();
    ClientToScreen(owner, &mut origin).ok()?;
    let mut out = vec![];
    let width = r
        .right
        .min(OcrEngine::MaxImageDimension()? as i32)
        .min(4096);
    let height = r.bottom.min(222 * dpi / 96);
    if width < 40 || height < 40 || GetForegroundWindow() != owner {
        return Ok(out);
    }
    let Some(data) = pixels(owner, 0, 0, width, height)? else {
        return Ok(out);
    };
    let key = crate::layout::fingerprint((
        owner.0 as usize,
        lang_id,
        dpi,
        width,
        height,
        origin.x,
        origin.y,
        &data,
    ));
    if let Some((k, rows)) = cache {
        if *k == key {
            return Ok(rows.clone());
        }
    }
    let lang = Language::CreateLanguage(&HSTRING::from(crate::terms::LANG[lang_id].2))?;
    let engine = OcrEngine::TryCreateFromLanguage(&lang)?;
    let Some(result) = decode(data, width, height, &engine)? else {
        return Ok(out);
    };
    for line in result.Lines()? {
        let mut words = vec![];
        for word in line.Words()? {
            let b = word.BoundingRect()?;
            let x = origin.x + b.X as i32;
            let y = origin.y + b.Y as i32;
            words.push((
                RECT {
                    left: x,
                    top: y,
                    right: x + b.Width as i32,
                    bottom: y + b.Height as i32,
                },
                word.Text()?.to_string(),
            ));
        }
        let mut i = 0;
        while i < words.len() {
            let mut rect = words[i].0;
            let mut text = String::new();
            let mut step = 1;
            let mut best = None;
            for (n, (b, t)) in words.iter().skip(i).take(4).enumerate() {
                if n > 0 && b.left - rect.right > 11 * dpi / 96 {
                    break;
                }
                if n > 0 {
                    text.push(' ')
                }
                text.push_str(t);
                rect.right = b.right;
                rect.top = rect.top.min(b.top);
                rect.bottom = rect.bottom.max(b.bottom);
                if crate::terms::resolve(&text, lang_id)
                    .is_some_and(|s| crate::terms::caption(&s).is_some() || s.len() <= 48)
                    && !crate::terms::user_content(&text)
                {
                    best = Some((rect, text.clone()));
                    step = n + 1;
                }
            }
            if let Some(pair) = best {
                let (mut r, v) = pair;
                let pad = 4 * dpi / 96;
                r.left -= pad;
                r.right += pad;
                r.top -= pad;
                r.bottom += pad;
                out.push((r, v));
            }
            i += step;
        }
    }
    *cache = Some((key, out.clone()));
    Ok(out)
}
