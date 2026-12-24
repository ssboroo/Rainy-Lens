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

pub unsafe fn read(pt: POINT, owner: HWND) -> Result<Option<String>> {
    let lang = Language::CreateLanguage(&HSTRING::from("en-US"))?;
    if !OcrEngine::IsLanguageSupported(&lang)? {
        return Err("English OCR unavailable".into());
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
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut ptr = std::ptr::null_mut();
    let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut ptr, None, 0)?;
    let dc = GetDC(owner);
    let mem = CreateCompatibleDC(dc);
    let old = SelectObject(mem, bitmap);
    let copied = BitBlt(mem, 0, 0, width, height, dc, x, y, SRCCOPY);
    let _ = GdiFlush();
    let _ = SelectObject(mem, old);
    let _ = DeleteDC(mem);
    ReleaseDC(owner, dc);
    let pixels = if copied.is_ok() && !ptr.is_null() && !old.is_invalid() {
        // Top-down 32bpp DIB rows are DWORD aligned without padding.
        Some(std::slice::from_raw_parts(ptr.cast::<u8>(), (width * height * 4) as usize).to_vec())
    } else {
        None
    };
    let _ = DeleteObject(bitmap);
    let Some(mut bytes) = pixels else {
        return Ok(None);
    };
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
