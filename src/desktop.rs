use super::{Lens, Result};
use std::{
    path::PathBuf,
    sync::mpsc::sync_channel,
    time::{Duration, Instant},
};
use windows::{
    core::{w, Interface, HSTRING},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::*, Threading::*},
        UI::{
            Accessibility::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
            WindowsAndMessaging::*,
        },
    },
};

pub fn notice(text: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            w!("RAINY LENS"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let message = format!("Алдаа • {info}");
        crate::settings::log_startup(&message);
        notice(&message);
    }));
}

struct InstanceLock(HANDLE);

impl Drop for InstanceLock {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

unsafe fn claim_instance() -> Result<Option<InstanceLock>> {
    let handle = CreateMutexW(None, true, w!("Local\\RainyLens.SingleInstance"))?;
    if GetLastError() == ERROR_ALREADY_EXISTS {
        let existing = FindWindowW(None, w!("RAINY LENS")).unwrap_or_default();
        if !existing.is_invalid() {
            let _ = ShowWindow(existing, SW_RESTORE);
            let _ = ShowWindow(existing, SW_SHOW);
            let _ = SetForegroundWindow(existing);
        } else {
            notice("RAINY LENS аль хэдийн ажиллаж байна.");
        }
        let _ = CloseHandle(handle);
        return Ok(None);
    }
    Ok(Some(InstanceLock(handle)))
}

unsafe fn hover_cache(api: &IUIAutomation) -> windows::core::Result<IUIAutomationCacheRequest> {
    let request = api.CreateCacheRequest()?;
    for prop in [
        UIA_NamePropertyId,
        UIA_ControlTypePropertyId,
        UIA_BoundingRectanglePropertyId,
        UIA_IsOffscreenPropertyId,
        UIA_IsEnabledPropertyId,
        UIA_IsPasswordPropertyId,
        UIA_AutomationIdPropertyId,
        UIA_ClassNamePropertyId,
    ] {
        request.AddProperty(prop)?;
    }
    Ok(request)
}

fn com_skip(err: &windows::core::Error) -> bool {
    crate::uia::transient_com(err.code().0)
}

// Read only a named UI control. Never ask for document content or editable values.
unsafe fn label(api: &IUIAutomation, point: POINT) -> windows::core::Result<Option<String>> {
    let request = hover_cache(api)?;
    let el = match api.ElementFromPointBuildCache(point, &request) {
        Ok(el) => el,
        Err(err) if com_skip(&err) => return Ok(None),
        Err(err) => return Err(err),
    };
    let kind = match el.CachedControlType() {
        Ok(kind) => kind,
        Err(err) if com_skip(&err) => return Ok(None),
        Err(err) => return Err(err),
    };
    let allowed = [
        UIA_ButtonControlTypeId,
        UIA_MenuItemControlTypeId,
        UIA_TabItemControlTypeId,
        UIA_CheckBoxControlTypeId,
        UIA_RadioButtonControlTypeId,
        UIA_SplitButtonControlTypeId,
        UIA_HyperlinkControlTypeId,
        UIA_ListItemControlTypeId,
        UIA_TreeItemControlTypeId,
        UIA_HeaderItemControlTypeId,
        UIA_HeaderControlTypeId,
        UIA_ToolTipControlTypeId,
        UIA_TextControlTypeId,
        UIA_CustomControlTypeId,
        UIA_DataItemControlTypeId,
    ];
    if !allowed.contains(&kind)
        || crate::layout::value_control(kind.0)
        || el.CachedIsPassword().map(|v| v.as_bool()).unwrap_or(true)
        || el.CachedIsOffscreen().map(|v| v.as_bool()).unwrap_or(true)
    {
        return Ok(None);
    }
    if let Ok(class) = el.CachedClassName() {
        if crate::uia::skip_class(&class.to_string()) {
            return Ok(None);
        }
    }
    if let Ok(id) = el.CachedAutomationId() {
        if crate::uia::skip_automation_id(&id.to_string()) {
            return Ok(None);
        }
    }
    let name = match el.CachedName() {
        Ok(name) => name.to_string(),
        Err(err) if com_skip(&err) => return Ok(None),
        Err(err) => return Err(err),
    };
    if crate::terms::user_content(&name) || crate::uia::numeric_value(&name) {
        return Ok(None);
    }
    let rect = match el.CachedBoundingRectangle() {
        Ok(rect) => rect,
        Err(err) if com_skip(&err) => return Ok(None),
        Err(err) => return Err(err),
    };
    if point.x < rect.left || point.x >= rect.right || point.y < rect.top || point.y >= rect.bottom
    {
        return Ok(None);
    }
    let dpi = GetDpiForWindow(GetForegroundWindow()).max(96) as i32;
    if crate::layout::icon_only(
        kind.0,
        rect.right - rect.left,
        rect.bottom - rect.top,
        &name,
        dpi,
    ) {
        return Ok(None);
    }
    Ok(Some(name))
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
    let height = if text.chars().count() > 38 { 138 } else { 48 } * dpi / 96;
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
        WS_POPUP | WS_BORDER | WINDOW_STYLE(0x0001 | 0x0080 | 0x4000),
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
    if font.is_invalid() {
        let _ = DestroyWindow(window);
        return Err("Popup font unavailable".into());
    }
    SendMessageW(window, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    Ok(Popup(window, font))
}

pub fn run(path: PathBuf) -> Result<()> {
    crate::settings::log_startup("startup");
    let db = Lens::open(&path).map_err(|e| {
        crate::settings::log_startup(&format!("lexicon: {e}"));
        e
    })?;
    let dir = path.parent().ok_or("Install directory")?.to_path_buf();
    crate::settings::log(&dir, "lexicon opened");
    let installed = dir.join("ai/python.exe").is_file();
    let saved = crate::settings::load(
        &dir,
        crate::skin::State {
            power: false,
            lang: 0,
            mode: 0,
            ocr: true,
            ai: installed,
        },
    );
    let (tx, rx) = sync_channel::<(u64, POINT, isize, bool, crate::skin::State)>(1);
    let (send, receive) = sync_channel(2);
    let (ready, init) = sync_channel(1);
    let worker_dir = dir.clone();
    std::thread::spawn(move || unsafe {
        let dir = worker_dir;
        use windows::Win32::System::WinRT::*;
        if RoInitialize(RO_INIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(api) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        {
            if let Ok(timeouts) = api.cast::<IUIAutomation2>() {
                let _ = timeouts.SetTransactionTimeout(1800);
                let _ = timeouts.SetConnectionTimeout(1800);
            }
            let _ = ready.send(());
            let mut ai = None;
            let mut ocr = crate::ocr::Reader::default();
            let mut store = crate::profile::Store::load(&dir);
            while let Ok((id, pt, handle, force, settings)) = rx.recv() {
                let owner = HWND(handle as *mut _);
                let hit = (|| -> Option<String> {
                    if GetForegroundWindow() != owner
                        || GetAncestor(WindowFromPoint(pt), GA_ROOT) != owner
                    {
                        return None;
                    }
                    let request = hover_cache(&api).ok()?;
                    let el = api.ElementFromPointBuildCache(pt, &request).ok()?;
                    if el.CachedIsPassword().ok()?.as_bool()
                        || el.CachedControlType().ok()? == UIA_EditControlTypeId
                        || el.CachedIsOffscreen().ok()?.as_bool()
                    {
                        return None;
                    }
                    if store.refresh() {
                        ocr.invalidate();
                    }
                    if crate::profile::process_name(owner).is_some_and(|exe| store.excluded(&exe)) {
                        return None;
                    }
                    let ui = if force {
                        None
                    } else {
                        label(&api, pt)
                            .ok()
                            .flatten()
                            .filter(|s| !s.trim().is_empty())
                    };
                    let optical = ui.is_none();
                    let text = match ui {
                        Some(t) => t,
                        None if !settings.ocr => return None,
                        None => match ocr.read(pt, owner, settings.lang) {
                            Ok(t) => t?,
                            Err(_) => {
                                return Some(format!(
                                    "Windows {} OCR тохиргоог шалгана уу",
                                    crate::terms::LANG[settings.lang].1
                                ))
                            }
                        },
                    };
                    if crate::terms::user_content(&text) || crate::uia::numeric_value(&text) {
                        return None;
                    }
                    let key = crate::terms::resolve(&text, settings.lang)?;
                    if let Some(t) = store.translate(&db, &key) {
                        return Some(t);
                    }
                    if optical {
                        if let Some(t) = store.optical(&db, &text, settings.lang) {
                            return Some(t);
                        }
                    }
                    if !text.chars().any(|c| c.is_ascii_alphabetic()) {
                        return None;
                    }
                    if !settings.ai || settings.lang != 0 {
                        return None;
                    }
                    if !dir.join("ai/python.exe").is_file() {
                        return Some("AI багц суулгаагүй байна".into());
                    }
                    if ai.is_none() {
                        ai = crate::ai::Worker::launch(&dir).ok();
                    }
                    match ai.as_mut()?.translate(&text) {
                        Ok(t) => {
                            if let Some(value) = t.as_deref() {
                                store.remember(&key, value);
                            }
                            t
                        }
                        Err(_) => {
                            ai = None;
                            Some("AI багцын шалгалтыг дахин ажиллуулна уу".into())
                        }
                    }
                })();
                if send.send((id, hit)).is_err() {
                    break;
                }
            }
        }
        RoUninitialize()
    });
    unsafe {
        let Some(_instance) = claim_instance()? else {
            crate::settings::log(&dir, "already running");
            return Ok(());
        };
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let license = crate::license::Service::start();
        let mut panels = crate::panel::Panels::open(saved, dir.clone(), license)?;
        crate::settings::log(&dir, "panel opened");
        if init.recv_timeout(Duration::from_secs(8)).is_err() {
            crate::settings::log(&dir, "UI Automation did not start");
            notice("RAINY LENS нээгдлээ. UI Automation эхэлсэнгүй тул зарим орчуулга ажиллахгүй.");
        }
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        let mut hotkey_failed = false;
        for (i, key) in b"JQKA".iter().enumerate() {
            if RegisterHotKey(None, i as i32 + 1, mods, *key as u32).is_err() {
                hotkey_failed = true;
                crate::settings::log(
                    &dir,
                    &format!("hotkey Ctrl+Alt+{} unavailable", *key as char),
                );
            }
        }
        let original_key = RegisterHotKey(None, 5, mods, b'O' as u32).is_ok();
        if hotkey_failed {
            notice("Зарим Ctrl+Alt товчлол өөр програмд бүртгэлтэй байна. Цонх болон tray-ээр үргэлжлүүлнэ үү.");
        }
        let mut peek = false;
        if let Err(e) = add_tray(panels.main) {
            crate::settings::log(&dir, &format!("tray: {e}"));
        }
        let mut overlay = crate::auto::Auto::new(&path)?;
        let license_timer = SetTimer(None, 0, 1000, None);
        let mut msg = MSG::default();
        let mut generation = 0u64;
        let mut point = POINT::default();
        let mut owner = HWND::default();
        let mut area = RECT::default();
        let mut shown: Option<Popup> = None;

        let mut pending = false;
        let mut tick = Instant::now();
        let mut due = None;
        let mut timer = 0;
        loop {
            match GetMessageW(&mut msg, None, 0, 0).0 {
                -1 => return Err(windows::core::Error::from_win32().into()),
                0 => break,
                _ => {}
            }
            let hot = msg.message == WM_HOTKEY;
            let tray = msg.message == WM_APP + 1;
            if tray {
                match msg.lParam.0 as u32 {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => panels.toggle_main(),
                    WM_RBUTTONUP => {
                        panels.open_menu()?;
                    }
                    _ => {}
                }
            }
            let changed = panels.input(&msg)? || tray;
            let active = GetForegroundWindow();
            if !active.is_invalid() && active != panels.main && active != panels.mini {
                let second = msg.message == WM_TIMER && msg.wParam.0 == license_timer;
                if active != panels.last_app || second {
                    panels.store.refresh();
                }
                panels.last_app = active;
            }
            if let Some(text) = panels.license.take_notice() {
                notice(&text);
            }
            if !(changed
                || hot
                || msg.message == WM_TIMER
                    && (timer != 0 && msg.wParam.0 == timer
                        || license_timer != 0 && msg.wParam.0 == license_timer))
            {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
                continue;
            }
            if hot && msg.wParam.0 == 2 {
                break;
            }
            if !panels.license.allowed() && panels.state.power {
                panels.state.power = false;
                overlay.update(&panels, true, true)?;
                drop(shown.take());
                panels.refresh()?;
            }
            if hot && msg.wParam.0 == 4 {
                panels.state.power = !panels.state.power;
                if panels.state.power && !panels.license.allowed() {
                    panels.state.power = false;
                    notice("Орчуулгыг ашиглахын тулд лицензээ шалгах эсвэл идэвхжүүлнэ үү.");
                    crate::license::show_dialog(panels.main, &panels.license);
                } else if panels.state.power {
                    panels.collapse();
                }
                panels.refresh()?;
            }
            if crate::settings::locked() {
                overlay.update(&panels, true, true)?;
                drop(shown.take());
                pending = false;
                due = None;
                if panels.state.power && timer == 0 {
                    timer = SetTimer(None, 0, 85, None);
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
                continue;
            }
            let auto = panels.state.power && panels.license.allowed();
            let original = hot && msg.wParam.0 == 5;
            if original && !(auto && panels.state.mode == 0) {
                continue;
            }
            peek = (original || peek)
                && auto
                && panels.state.mode == 0
                && GetAsyncKeyState(b'O' as i32) < 0;
            overlay.update(&panels, changed || (hot && !original), peek)?;
            if auto && panels.state.mode == 0 {
                if hot && msg.wParam.0 == 1 {
                    overlay.diagnose();
                }
                drop(shown.take());
                pending = false;
                due = None;
                owner = HWND::default();
                if timer == 0 {
                    timer = SetTimer(None, 0, 85, None);
                    if timer == 0 {
                        return Err("Timer unavailable".into());
                    }
                }
                continue;
            }
            let repeat = auto && panels.state.mode != 1;
            let active = GetForegroundWindow();
            let mut pos = POINT::default();
            let mut bounds = RECT::default();
            let valid = auto
                && active != panels.main
                && active != panels.mini
                && !active.is_invalid()
                && GetCursorPos(&mut pos).is_ok()
                && panels.allows(pos)
                && GetWindowRect(active, &mut bounds).is_ok()
                && !IsIconic(active).as_bool()
                && GetAncestor(WindowFromPoint(pos), GA_ROOT) == active;
            if changed || hot || !valid || pos != point || active != owner || bounds != area {
                generation = generation.wrapping_add(1);
                drop(shown.take());
                point = pos;
                owner = active;
                area = bounds;
                pending = false;
                due = if valid && hot && msg.wParam.0 != 4 {
                    Some(Instant::now())
                } else if auto {
                    Some(Instant::now() + Duration::from_millis(140))
                } else {
                    None
                };
            }
            while let Ok((id, hit)) = receive.try_recv() {
                if id == generation && valid && pending {
                    pending = false;
                    if hit.is_some() || !auto {
                        shown = Some(popup(
                            point,
                            hit.as_deref().unwrap_or("Тохирох орчуулга олдсонгүй"),
                        )?);
                    }
                    tick = Instant::now();
                    if repeat {
                        due = Some(tick + Duration::from_secs(6));
                    }
                }
            }
            if shown.is_some() && tick.elapsed() > Duration::from_secs(5) {
                drop(shown.take());
            }
            if pending && tick.elapsed() > Duration::from_secs(15) {
                pending = false;
                generation = generation.wrapping_add(1);
                if auto {
                    due = Some(Instant::now() + Duration::from_secs(2));
                }
            }
            if valid && due.is_some_and(|d| d <= Instant::now()) {
                due = None;
                tick = Instant::now();
                if tx
                    .try_send((
                        generation,
                        point,
                        owner.0 as isize,
                        hot && msg.wParam.0 == 3,
                        panels.state,
                    ))
                    .is_ok()
                {
                    pending = true;
                } else if auto {
                    due = Some(tick + Duration::from_millis(140));
                }
            }
            if auto || pending || shown.is_some() {
                if timer == 0 {
                    timer = SetTimer(None, 0, 65, None);
                    if timer == 0 {
                        return Err("Timer unavailable".into());
                    }
                }
            } else if timer != 0 {
                let _ = KillTimer(None, timer);
                timer = 0;
            }
        }
        if timer != 0 {
            let _ = KillTimer(None, timer);
        }
        if license_timer != 0 {
            let _ = KillTimer(None, license_timer);
        }
        if original_key {
            let _ = UnregisterHotKey(None, 5);
        }
        for i in 1..=4 {
            let _ = UnregisterHotKey(None, i);
        }
        remove_tray(panels.main);
    }
    Ok(())
}

unsafe fn add_tray(hwnd: HWND) -> Result<()> {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_APP + 1,
        hIcon: LoadIconW(
            HINSTANCE(windows::Win32::System::LibraryLoader::GetModuleHandleW(None)?.0),
            windows::core::PCWSTR(std::ptr::dangling::<u8>() as *const u16),
        )
        .unwrap_or_default(),
        ..Default::default()
    };
    let tip: Vec<u16> = "RAINY LENS".encode_utf16().chain(Some(0)).collect();
    let mut tip_buf = [0u16; 128];
    let n = tip.len().min(tip_buf.len());
    tip_buf[..n].copy_from_slice(&tip[..n]);
    data.szTip = tip_buf;
    if !Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
        return Err("Tray icon unavailable".into());
    }
    Ok(())
}

unsafe fn remove_tray(hwnd: HWND) {
    let data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    };
    let _ = Shell_NotifyIconW(NIM_DELETE, &data);
}
