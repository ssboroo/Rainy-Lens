use crate::{
    skin::{self, State},
    Result,
};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::HGLOBAL,
        Foundation::*,
        Graphics::Gdi::*,
        System::{
            DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard},
            LibraryLoader::GetModuleHandleW,
            Memory::{GlobalLock, GlobalUnlock},
        },
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_CLOSE {
        PostQuitMessage(0);
        return LRESULT(0);
    }
    DefWindowProcW(h, m, w, l)
}

pub struct Panels {
    pub state: State,
    pub main: HWND,
    pub mini: HWND,
    dir: std::path::PathBuf,
    pub store: crate::profile::Store,
    pub last_app: HWND,
    scale: f32,
    pub(crate) opt: resvg::usvg::Options<'static>,
    region: Option<RECT>,
    pub license: crate::license::Service,
}

pub(crate) unsafe fn paint(hwnd: HWND, mut pix: resvg::tiny_skia::Pixmap) -> Result<()> {
    let size = SIZE {
        cx: pix.width() as i32,
        cy: pix.height() as i32,
    };
    for p in pix.data_mut().as_chunks_mut::<4>().0 {
        p.swap(0, 2)
    }
    let mut b = BITMAPINFO::default();
    b.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    b.bmiHeader.biWidth = size.cx;
    b.bmiHeader.biHeight = -size.cy;
    b.bmiHeader.biPlanes = 1;
    b.bmiHeader.biBitCount = 32;
    let mut ptr = std::ptr::null_mut();
    let bmp = CreateDIBSection(None, &b, DIB_RGB_COLORS, &mut ptr, None, 0)?;
    struct Bitmap(HBITMAP);
    impl Drop for Bitmap {
        fn drop(&mut self) {
            unsafe {
                if !self.0.is_invalid() {
                    let _ = DeleteObject(self.0);
                }
            }
        }
    }
    let bmp = Bitmap(bmp);
    if ptr.is_null() {
        return Err("Overlay bitmap unavailable".into());
    }
    std::ptr::copy_nonoverlapping(pix.data().as_ptr(), ptr.cast(), pix.data().len());
    let mem = CreateCompatibleDC(None);
    if mem.is_invalid() {
        return Err("Overlay DC unavailable".into());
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
    let previous = SelectObject(mem, bmp.0);
    let mem = MemoryDc { dc: mem, previous };
    if previous.is_invalid() {
        return Err("Overlay bitmap select failed".into());
    }
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: 1,
    };
    UpdateLayeredWindow(
        hwnd,
        None,
        None,
        Some(&size),
        mem.dc,
        Some(&POINT::default()),
        COLORREF(0),
        Some(&blend),
        ULW_ALPHA,
    )?;
    Ok(())
}

unsafe fn clipboard_text() -> Option<String> {
    if OpenClipboard(None).is_err() {
        return None;
    }
    let text = (|| {
        let handle = GetClipboardData(13).ok()?; // CF_UNICODETEXT
        let mem = HGLOBAL(handle.0);
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            return None;
        }
        let mut len = 0usize;
        let wide = ptr.cast::<u16>();
        while *wide.add(len) != 0 && len < 4096 {
            len += 1;
        }
        let value = String::from_utf16_lossy(std::slice::from_raw_parts(wide, len));
        let _ = GlobalUnlock(mem);
        Some(value)
    })();
    let _ = CloseClipboard();
    text
}

unsafe fn select_region() -> Option<RECT> {
    let ox = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let oy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        w!("STATIC"),
        w!(""),
        WS_POPUP | WINDOW_STYLE(4),
        ox,
        oy,
        GetSystemMetrics(SM_CXVIRTUALSCREEN),
        GetSystemMetrics(SM_CYVIRTUALSCREEN),
        None,
        None,
        None,
        None,
    )
    .ok()?;
    let _ = SetLayeredWindowAttributes(h, COLORREF(0), 65, LWA_ALPHA);
    let _ = ShowWindow(h, SW_SHOW);
    let _ = SetForegroundWindow(h);
    let mut a = POINT::default();
    let mut dragging = false;
    let mut chosen = None;
    let mut last = None;
    let mut m = MSG::default();
    let _ = SetCapture(h);
    let dc = GetDC(h);
    struct RegionDc {
        hwnd: HWND,
        dc: HDC,
    }
    impl Drop for RegionDc {
        fn drop(&mut self) {
            unsafe {
                if !self.dc.is_invalid() {
                    ReleaseDC(self.hwnd, self.dc);
                }
            }
        }
    }
    let dc = RegionDc { hwnd: h, dc };
    if dc.dc.is_invalid() {
        let _ = ReleaseCapture();
        let _ = DestroyWindow(h);
        return None;
    }
    while GetMessageW(&mut m, None, 0, 0).0 > 0 {
        if m.message == WM_RBUTTONDOWN
            || m.message == WM_KEYDOWN
            || m.message == WM_HOTKEY
            || GetCapture() != h
        {
            break;
        }
        if m.message == WM_LBUTTONDOWN {
            dragging = GetCursorPos(&mut a).is_ok();
        }
        if dragging && matches!(m.message, WM_MOUSEMOVE | WM_LBUTTONUP) {
            let mut b = POINT::default();
            let _ = GetCursorPos(&mut b);
            let rc = RECT {
                left: a.x.min(b.x),
                top: a.y.min(b.y),
                right: a.x.max(b.x),
                bottom: a.y.max(b.y),
            };
            if let Some(r) = last {
                let _ = DrawFocusRect(dc.dc, &r);
            }
            if m.message == WM_LBUTTONUP {
                if rc.right - rc.left > 8 && rc.bottom - rc.top > 8 {
                    chosen = Some(rc)
                }
                break;
            }
            let mut local = rc;
            let _ = OffsetRect(&mut local, -ox, -oy);
            let _ = DrawFocusRect(dc.dc, &local);
            last = Some(local);
        }
        let _ = TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    drop(dc);
    let _ = ReleaseCapture();
    let _ = DestroyWindow(h);
    chosen
}

impl Panels {
    pub unsafe fn open(
        state: State,
        dir: std::path::PathBuf,
        license: crate::license::Service,
    ) -> Result<Self> {
        let class = w!("RainyLensGlass03");
        let inst = HINSTANCE(GetModuleHandleW(None)?.0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hInstance: inst,
            hIcon: LoadIconW(
                inst,
                windows::core::PCWSTR(std::ptr::dangling::<u8>() as *const u16),
            )
            .unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(windows::core::Error::from_win32().into());
        }
        let mut r = RECT::default();
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut r as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )?;
        let scale = (GetDpiForSystem() as f32 / 96. * 0.76)
            .min((r.bottom - r.top) as f32 / 560.)
            .min((r.right - r.left) as f32 / 448.);
        let x = (r.left + r.right - (436. * scale) as i32) / 2;
        let y = (r.top + r.bottom - (542. * scale) as i32) / 2;
        let main = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_APPWINDOW,
            class,
            w!("RAINY LENS"),
            WS_POPUP | WS_SYSMENU,
            x,
            y,
            1,
            1,
            None,
            None,
            inst,
            None,
        )?;
        let mini = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Rainy Mini"),
            WS_POPUP,
            x + (22. * scale) as i32,
            y + (476. * scale) as i32,
            1,
            1,
            None,
            None,
            inst,
            None,
        )?;
        let store = crate::profile::Store::load(&dir);
        store.ensure_files();
        let ui = Self {
            main,
            mini,
            dir,
            store,
            last_app: HWND::default(),
            state: State {
                power: false,
                lang: state.lang,
                mode: if state.mode == 2 { 0 } else { state.mode },
                ocr: state.ocr,
                ai: state.ai,
            },
            scale,
            opt: skin::fonts(),
            region: None,
            license,
        };
        ui.refresh()?;
        let _ = ShowWindow(main, SW_SHOW);
        let _ = ShowWindow(mini, SW_SHOWNOACTIVATE);
        let _ = SetForegroundWindow(main);
        Ok(ui)
    }
    pub unsafe fn refresh(&self) -> Result<()> {
        crate::settings::save(&self.dir, self.state);
        for h in [self.main, self.mini] {
            paint(
                h,
                skin::draw(self.state, h == self.mini, self.scale, &self.opt),
            )?
        }
        Ok(())
    }
    pub fn allows(&self, p: POINT) -> bool {
        self.state.mode != 2
            || self
                .region
                .is_some_and(|r| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom)
    }
    pub unsafe fn toggle_main(&self) {
        self.toggle();
    }
    pub unsafe fn open_menu(&mut self) -> Result<()> {
        self.menu()?;
        self.refresh()
    }
    unsafe fn toggle(&self) {
        if IsWindowVisible(self.main).as_bool()
            && !IsIconic(self.main).as_bool()
            && GetForegroundWindow() == self.main
        {
            let _ = ShowWindow(self.main, SW_HIDE);
        } else {
            let _ = ShowWindow(self.main, SW_RESTORE);
            let _ = SetForegroundWindow(self.main);
        }
    }
    pub unsafe fn collapse(&self) {
        let _ = ShowWindow(self.main, SW_HIDE);
    }
    unsafe fn language(&mut self) -> Result<()> {
        let menu = CreatePopupMenu()?;
        for (i, (_, name, _)) in crate::terms::LANG.iter().enumerate() {
            let t = if i == 0 {
                format!("{name} · Толь + AI")
            } else {
                format!("{name} · Үндсэн цэс")
            };
            AppendMenuW(
                menu,
                if self.state.lang == i {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                i + 1,
                &HSTRING::from(t),
            )?;
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt)?;
        let owner = if IsWindowVisible(self.main).as_bool() {
            self.main
        } else {
            self.mini
        };
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            owner,
            None,
        )
        .0;
        DestroyMenu(menu)?;
        if id > 0 {
            self.state.lang = id as usize - 1;
        }
        Ok(())
    }
    unsafe fn menu(&mut self) -> Result<()> {
        let menu = CreatePopupMenu()?;
        let status = self.license.snapshot().status_line;
        let items = [
            "Үндсэн цонх".to_string(),
            "AI багц суулгах / шалгах".into(),
            "Тусламж".into(),
            "Гарах".into(),
            "AI Translation · EN".into(),
            "OCR".into(),
            "Эх хэл".into(),
            "Програмын тухай".into(),
            "Одоогийн программыг хасах".into(),
            "Хассан програмуудыг цэвэрлэх".into(),
            "Нэр томьёоны файл нээх".into(),
            "Санах ойгоос нэр томьёо нэмэх".into(),
            "Орчуулгын кэш цэвэрлэх".into(),
            status,
            "Лиценз / Идэвхжүүлэх...".into(),
        ];
        for (i, t) in items.iter().enumerate() {
            AppendMenuW(
                menu,
                if (i == 4 && self.state.ai) || (i == 5 && self.state.ocr) {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                i + 1,
                &HSTRING::from(t.as_str()),
            )?;
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt)?;
        let _ = SetForegroundWindow(self.main);
        let choice = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            self.main,
            None,
        )
        .0;
        DestroyMenu(menu)?;
        match choice{
    1=>self.toggle(),
    2 if cfg!(target_pointer_width="32")=>crate::desktop::notice("AI багц зөвхөн Windows x64 дээр ажиллана."),2=>{
      if std::process::Command::new(self.dir.join("runtime/python.exe")).args(["-I","-u"]).arg(self.dir.join("install_ai.py")).spawn().is_err(){crate::desktop::notice("AI суулгагч олдсонгүй.")}
    }
    3=>crate::desktop::notice("Асаах товчийг дарж эхэлнэ.\nAuto • Идэвхтэй цонхны цэсийг орчуулна.\nHover • Заагч тогтоход нэг удаа орчуулна.\nRegion • Чирж хүрээ сонгоно. Баруун товчоор цуцална.\nCtrl + Alt + J / K • Орчуулах / OCR\nCtrl + Alt + O • Дарж байхдаа эхийг харна (Auto)\nCtrl + Alt + A / Q • Асаах / Гарах\nНэр томьёо: glossary.txt файлд English=Монгол гэж бичнэ."),
    4=>PostQuitMessage(0),
    5=>{self.state.ai = !self.state.ai;if self.state.ai&&!self.dir.join("ai").join("python.exe").exists(){self.state.ai=false;crate::desktop::notice("Эхлээд AI багц суулгана уу.")}},
    6=>self.state.ocr = !self.state.ocr,7=>self.language()?,8=>crate::desktop::notice("RAINY LENS   •   1.2.0\n\nRAINY STUDIO\n\nbusiness@rainy.studio\n90220101"),
    9=>{
      self.store.reload();
      if let Some(exe) = crate::profile::process_name(self.last_app) {
        self.store.exclude(&exe);
        crate::desktop::notice(&format!("{exe} программыг орчуулгын жагсаалтаас хаслаа."));
      } else {
        crate::desktop::notice("Хасах программ олдсонгүй. Эхлээд орчуулах цонхыг идэвхжүүлнэ үү.");
      }
    }
    10=>{self.store.clear_exclusions();crate::desktop::notice("Хассан програмуудыг цэвэрлэлээ.");}
    11=>{
      self.store.ensure_files();
      let _ = std::process::Command::new("notepad.exe").arg(self.dir.join("glossary.txt")).spawn();
    }
    12=>{
      if let Some(text) = clipboard_text() {
        self.store.reload();
        let mut added = 0usize;
        for line in text.lines() {
          if let Some((source, target)) = line.split_once('=').or_else(|| line.split_once('\t')) {
            if self.store.add_glossary(source, target) { added += 1; }
          }
        }
        crate::desktop::notice(&format!("{added} нэр томьёо нэмлээ."));
      } else {
        crate::desktop::notice("Санах ойд English=Монгол мөр хуулна уу.");
      }
    }
    13=>{self.store.clear_cache();crate::desktop::notice("Орчуулгын кэшийг цэвэрлэлээ.");}
    14 | 15 => crate::license::show_dialog(self.main, &self.license),
    _=>{}
  }
        Ok(())
    }
    pub unsafe fn input(&mut self, m: &MSG) -> Result<bool> {
        if m.hwnd != self.main && m.hwnd != self.mini {
            return Ok(false);
        }
        if m.message == WM_RBUTTONDOWN {
            self.store.reload();
            self.menu()?;
            self.refresh()?;
            return Ok(true);
        }
        if m.message != WM_LBUTTONDOWN {
            return Ok(false);
        }
        let x = ((m.lParam.0 as u16) as f32 / self.scale) as i32;
        let y = (((m.lParam.0 >> 16) as u16) as f32 / self.scale) as i32;
        let mini = m.hwnd == self.mini;
        let drag = || {
            let _ = ReleaseCapture();
            SendMessageW(
                m.hwnd,
                WM_NCLBUTTONDOWN,
                WPARAM(HTCAPTION as usize),
                LPARAM(0),
            );
        };
        let was = self.state.power;
        if mini {
            if (98..245).contains(&x) {
                self.language()?
            } else if x >= 312 {
                self.toggle()
            } else if (245..312).contains(&x) {
                self.state.power = !self.state.power
            } else {
                drag()
            }
        } else if y < 70 && x >= 363 {
            self.menu()?
        } else if (x - 218).pow(2) + (y - 178).pow(2) <= 74 * 74 {
            self.state.power = !self.state.power
        } else if (303..361).contains(&y) {
            self.language()?
        } else if (375..424).contains(&y) && (29..407).contains(&x) {
            let mode = ((x - 29) / 126) as usize;
            if mode == 2 {
                let _ = ShowWindow(self.main, SW_HIDE);
                let _ = ShowWindow(self.mini, SW_HIDE);
                let r = select_region();
                let _ = ShowWindow(self.mini, SW_SHOWNOACTIVATE);
                if r.is_some() {
                    self.region = r;
                    self.state.mode = 2;
                    self.state.power = true;
                } else {
                    let _ = ShowWindow(self.main, SW_SHOW);
                }
            } else {
                self.state.mode = mode;
            }
        } else {
            drag()
        }
        if !was && self.state.power && !self.license.allowed() {
            self.state.power = false;
            crate::desktop::notice(
                "Орчуулгыг ашиглахын тулд лицензээ шалгах эсвэл идэвхжүүлнэ үү.",
            );
            crate::license::show_dialog(self.main, &self.license);
        }
        if !was && self.state.power {
            self.collapse();
        }
        self.refresh()?;
        Ok(true)
    }
}
