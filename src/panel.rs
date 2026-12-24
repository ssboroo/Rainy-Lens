use crate::{
    skin::{self, State},
    Result,
};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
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
    scale: f32,
    opt: resvg::usvg::Options<'static>,
    region: Option<RECT>,
}

unsafe fn paint(hwnd: HWND, mut pix: resvg::tiny_skia::Pixmap) -> Result<()> {
    let size = SIZE {
        cx: pix.width() as i32,
        cy: pix.height() as i32,
    };
    for p in pix.data_mut().chunks_exact_mut(4) {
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
    std::ptr::copy_nonoverlapping(pix.data().as_ptr(), ptr.cast(), pix.data().len());
    let mem = CreateCompatibleDC(None);
    let old = SelectObject(mem, bmp);
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: 1,
    };
    let ok = UpdateLayeredWindow(
        hwnd,
        None,
        None,
        Some(&size),
        mem,
        Some(&POINT::default()),
        COLORREF(0),
        Some(&blend),
        ULW_ALPHA,
    );
    let _ = SelectObject(mem, old);
    let _ = DeleteDC(mem);
    let _ = DeleteObject(bmp);
    ok?;
    Ok(())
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
                let _ = DrawFocusRect(dc, &r);
            }
            if m.message == WM_LBUTTONUP {
                if rc.right - rc.left > 8 && rc.bottom - rc.top > 8 {
                    chosen = Some(rc)
                }
                break;
            }
            let mut local = rc;
            let _ = OffsetRect(&mut local, -ox, -oy);
            let _ = DrawFocusRect(dc, &local);
            last = Some(local);
        }
        let _ = TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    ReleaseDC(h, dc);
    let _ = ReleaseCapture();
    let _ = DestroyWindow(h);
    chosen
}

impl Panels {
    pub unsafe fn open(ai: bool) -> Result<Self> {
        let class = w!("RainyLensGlass03");
        let inst = HINSTANCE(GetModuleHandleW(None)?.0);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hInstance: inst,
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
        let scale = (GetDpiForSystem() as f32 / 96.)
            .min((r.bottom - r.top) as f32 / 704.)
            .min((r.right - r.left) as f32 / 448.);
        let x = (r.left + r.right - (436. * scale) as i32) / 2;
        let y = (r.top + r.bottom - (688. * scale) as i32) / 2;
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
            y + (622. * scale) as i32,
            1,
            1,
            None,
            None,
            inst,
            None,
        )?;
        let ui = Self {
            main,
            mini,
            state: State {
                power: false,
                mode: 0,
                ocr: true,
                ai,
            },
            scale,
            opt: skin::fonts(),
            region: None,
        };
        ui.refresh()?;
        let _ = ShowWindow(main, SW_SHOW);
        let _ = ShowWindow(mini, SW_SHOWNOACTIVATE);
        Ok(ui)
    }
    pub unsafe fn refresh(&self) -> Result<()> {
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
    unsafe fn menu(&mut self) -> Result<()> {
        let menu = CreatePopupMenu()?;
        for (i, t) in [
            "Үндсэн цонх",
            "AI багц суулгах / шалгах",
            "Тусламж",
            "Гарах",
        ]
        .iter()
        .enumerate()
        {
            AppendMenuW(menu, MF_STRING, i + 1, &HSTRING::from(*t))?;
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
    2=>{
      let dir=std::env::current_exe()?.parent().unwrap().to_path_buf();
      if std::process::Command::new(dir.join("runtime/python.exe")).args(["-I","-u"]).arg(dir.join("install_ai.py")).spawn().is_err(){crate::desktop::notice("AI суулгагч олдсонгүй.")}
    }
    3=>crate::desktop::notice("Асаах товчийг дарж эхэлнэ.\nAuto • Мөрийг давтан шалгана.\nHover • Заагч тогтоход нэг удаа орчуулна.\nRegion • Чирж хүрээ сонгоно. Баруун товчоор цуцална.\nCtrl + Alt + J / K • Орчуулах / OCR\nCtrl + Alt + A / Q • Асаах / Гарах"),
    4=>PostQuitMessage(0),_=>{}
  }
        Ok(())
    }
    pub unsafe fn input(&mut self, m: &MSG) -> Result<bool> {
        if m.hwnd != self.main && m.hwnd != self.mini {
            return Ok(false);
        }
        if m.message == WM_RBUTTONDOWN {
            self.menu()?;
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
        if mini {
            if x >= 312 {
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
        } else if (446..506).contains(&y) {
            self.state.ai = !self.state.ai;
            if self.state.ai
                && !std::env::current_exe()?
                    .with_file_name("ai")
                    .join("python.exe")
                    .exists()
            {
                self.state.ai = false;
                crate::desktop::notice(
                    "AI суулгахын тулд ⚙ цэснээс AI багц суулгах гэдгийг сонгоно уу.",
                )
            }
        } else if (506..562).contains(&y) {
            self.state.ocr = !self.state.ocr
        } else {
            drag()
        }
        self.refresh()?;
        Ok(true)
    }
}
