use super::{Lens, Result};
use std::{
    path::PathBuf,
    sync::mpsc::sync_channel,
    time::{Duration, Instant},
};
use windows::{
    core::{w, HSTRING},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::Com::*,
        UI::{Accessibility::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

pub fn notice(text: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            w!("RAINY LENS  •  Preview"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

// Read only a named UI control. Never ask for document content or editable values.
unsafe fn label(api: &IUIAutomation, point: POINT) -> windows::core::Result<Option<String>> {
    let el = api.ElementFromPoint(point)?;
    let kind = el.CurrentControlType()?;
    let allowed = [
        UIA_ButtonControlTypeId,
        UIA_MenuItemControlTypeId,
        UIA_TabItemControlTypeId,
        UIA_CheckBoxControlTypeId,
        UIA_RadioButtonControlTypeId,
        UIA_SplitButtonControlTypeId,
        UIA_HyperlinkControlTypeId,
    ];
    if !allowed.contains(&kind)
        || el.CurrentIsPassword()?.as_bool()
        || el.CurrentIsOffscreen()?.as_bool()
    {
        return Ok(None);
    }
    let rect = el.CurrentBoundingRectangle()?;
    if point.x < rect.left || point.x >= rect.right || point.y < rect.top || point.y >= rect.bottom
    {
        return Ok(None);
    }
    Ok(Some(el.CurrentName()?.to_string()))
}

struct Popup(HWND, HFONT);
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
            if !self.1.is_invalid() {
                let _ = DeleteObject(self.1);
            }
        }
    }
}

unsafe fn popup(point: POINT, text: &str) -> Result<Popup> {
    let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    GetMonitorInfoW(monitor, &mut info).ok()?;
    let area = info.rcWork;
    let dpi = GetDpiForWindow(GetForegroundWindow()).max(96) as i32;
    let width = ((text.chars().count() as i32 * 13 + 36) * dpi / 96)
        .clamp(160, 640 * dpi / 96)
        .min(area.right - area.left);
    let height = 48 * dpi / 96;
    let x = point
        .x
        .clamp(area.left, (area.right - width).max(area.left));
    let y = if point.y + height + 26 <= area.bottom {
        point.y + 26
    } else {
        (point.y - height - 12).max(area.top)
    };
    // STATIC: centered, no accelerator interpretation, ellipsis for long labels.
    let window = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
        w!("STATIC"),
        &HSTRING::from(text),
        WS_POPUP | WS_BORDER | WINDOW_STYLE(0x0001 | 0x0080 | 0x0200 | 0x4000),
        x,
        y,
        width,
        height,
        None,
        None,
        None,
        None,
    )?;
    if let Err(e) = SetLayeredWindowAttributes(window, COLORREF(0), 252, LWA_ALPHA) {
        let _ = DestroyWindow(window);
        return Err(e.into());
    }
    let font = CreateFontW(
        -18 * dpi / 96,
        0,
        0,
        0,
        500,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        w!("Segoe UI"),
    );
    if !font.is_invalid() {
        SendMessageW(window, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    }
    let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    Ok(Popup(window, font))
}

pub fn run(path: PathBuf) -> Result<()> {
    let db = Lens::open(&path)?;
    let (tx, rx) = sync_channel::<(u64, POINT)>(1);
    let (send, receive) = sync_channel(2);
    let (ready, init) = sync_channel(1);
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(api) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        {
            let _ = ready.send(());
            while let Ok((id, pt)) = rx.recv() {
                let hit = label(&api, pt)
                    .ok()
                    .flatten()
                    .and_then(|s| db.lookup(&s, None).ok().flatten());
                if send.send((id, hit)).is_err() {
                    break;
                }
            }
        }
        CoUninitialize()
    });
    init.recv_timeout(Duration::from_secs(5))
        .map_err(|_| "UI Automation эхэлсэнгүй")?;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        RegisterHotKey(None, 1, mods, b'J' as u32)?;
        RegisterHotKey(None, 2, mods, b'Q' as u32)?;
        notice("Англи товч эсвэл цэс дээр хулганаа байрлуулаад Ctrl + Alt + J дарна уу.\nCtrl + Alt + Q дарж гарна.\n\nОрчуулга хяналтын шатанд байна. Интернэт шаардлагагүй.");
        let mut msg = MSG::default();
        let mut generation = 0u64;
        let mut point = POINT::default();
        let mut owner = HWND::default();
        let mut area = RECT::default();
        let mut shown = None;
        let mut timer = 0;
        let mut start = Instant::now();
        loop {
            match GetMessageW(&mut msg, None, 0, 0).0 {
                -1 => return Err(windows::core::Error::from_win32().into()),
                0 => break,
                _ => {}
            }
            if msg.message == WM_HOTKEY {
                if let Some(w) = shown.take() {
                    drop(w);
                }
                if timer != 0 {
                    let _ = KillTimer(None, timer);
                    timer = 0;
                }
                if msg.wParam.0 == 2 {
                    break;
                }
                owner = GetForegroundWindow();
                if owner.is_invalid()
                    || GetCursorPos(&mut point).is_err()
                    || GetWindowRect(owner, &mut area).is_err()
                    || GetAncestor(WindowFromPoint(point), GA_ROOT) != owner
                {
                    continue;
                }
                generation += 1;
                start = Instant::now();
                if tx.try_send((generation, point)).is_ok() {
                    timer = SetTimer(None, 0, 40, None);
                    if timer == 0 {
                        return Err("Timer unavailable".into());
                    }
                }
            } else if msg.message == WM_TIMER && timer != 0 && msg.wParam.0 == timer {
                let mut now = POINT::default();
                let mut bounds = RECT::default();
                if start.elapsed() > Duration::from_secs(3)
                    || GetCursorPos(&mut now).is_err()
                    || now != point
                    || GetForegroundWindow() != owner
                    || GetWindowRect(owner, &mut bounds).is_err()
                    || bounds != area
                    || IsIconic(owner).as_bool()
                {
                    if let Some(w) = shown.take() {
                        drop(w);
                    }
                    let _ = KillTimer(None, timer);
                    timer = 0;
                    continue;
                }
                while let Ok((id, hit)) = receive.try_recv() {
                    if id == generation
                        && start.elapsed() < Duration::from_secs(1)
                        && GetAncestor(WindowFromPoint(point), GA_ROOT) == owner
                    {
                        shown = Some(popup(
                            point,
                            hit.as_deref().unwrap_or("Тохирох орчуулга олдсонгүй"),
                        )?);
                    }
                }
            } else {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if timer != 0 {
            let _ = KillTimer(None, timer);
        }
        let _ = UnregisterHotKey(None, 1);
        let _ = UnregisterHotKey(None, 2);
    }
    Ok(())
}
