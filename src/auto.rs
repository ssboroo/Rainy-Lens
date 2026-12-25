use crate::layout::{fingerprint, readable, Tiles};
use crate::{skin::State, terms, Lens, Result};
use resvg::tiny_skia as sk;
use std::{collections::HashMap, sync::Arc};
type Frame = Vec<(RECT, u64, Arc<sk::Pixmap>)>;
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{sync_channel, Receiver, SyncSender},
    },
    time::{Duration, Instant},
};
use windows::{
    core::{w, VARIANT},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::WinRT::*,
        UI::{Accessibility::*, HiDpi::*, WindowsAndMessaging::*},
    },
};
type Labels = Vec<(RECT, String)>;
static DIRTY: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn event(_: HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) {
    if !h.is_invalid() && GetAncestor(h, GA_ROOT) == GetForegroundWindow() {
        DIRTY.store(true, Ordering::Relaxed)
    }
}
unsafe fn scan(
    api: &IUIAutomation,
    db: &Lens,
    store: &crate::profile::Store,
    translations: &mut HashMap<String, Option<String>>,
    h: HWND,
    state: State,
) -> Result<Labels> {
    let root = api.ElementFromHandle(h)?;
    let mut condition = api.CreatePropertyCondition(
        UIA_ControlTypePropertyId,
        &VARIANT::from(UIA_TabItemControlTypeId.0),
    )?;
    for kind in [
        UIA_MenuItemControlTypeId,
        UIA_ButtonControlTypeId,
        UIA_SplitButtonControlTypeId,
        UIA_CheckBoxControlTypeId,
        UIA_RadioButtonControlTypeId,
        UIA_ComboBoxControlTypeId,
        UIA_HyperlinkControlTypeId,
        UIA_ListItemControlTypeId,
        UIA_TreeItemControlTypeId,
        UIA_HeaderItemControlTypeId,
        UIA_ToolTipControlTypeId,
    ] {
        let next =
            api.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(kind.0))?;
        condition = api.CreateOrCondition(&condition, &next)?;
    }
    let request = api.CreateCacheRequest()?;
    for prop in [
        UIA_NamePropertyId,
        UIA_ControlTypePropertyId,
        UIA_IsOffscreenPropertyId,
        UIA_IsPasswordPropertyId,
        UIA_BoundingRectanglePropertyId,
    ] {
        request.AddProperty(prop)?;
    }
    let items = root.FindAllBuildCache(TreeScope_Descendants, &condition, &request)?;
    let mut out = vec![];
    let dpi = GetDpiForWindow(h).max(96) as i32;
    for i in 0..items.Length()?.min(500) {
        let Ok(el) = items.GetElement(i) else {
            continue;
        };
        if matches!(el.CachedIsOffscreen(),Ok(v) if v.as_bool())
            || !matches!(el.CachedIsPassword(),Ok(v) if !v.as_bool())
        {
            continue;
        }
        let (Ok(mut r), Ok(name), Ok(kind)) = (
            el.CachedBoundingRectangle(),
            el.CachedName(),
            el.CachedControlType(),
        ) else {
            continue;
        };
        let Some(key) = terms::resolve(&name.to_string(), state.lang) else {
            continue;
        };
        if key.is_empty() || key.len() > 68 {
            continue;
        }
        if translations.len() >= 4096 {
            translations.clear()
        }
        let Some(t) = translations
            .entry(key.clone())
            .or_insert_with(|| store.translate(db, &key))
            .clone()
        else {
            continue;
        };
        let (width, height) = (r.right - r.left, r.bottom - r.top);
        if width < 22 * dpi / 96
            || width > 380 * dpi / 96
            || height < 12 * dpi / 96
            || height > 105 * dpi / 96
        {
            continue;
        }
        let tab = kind == UIA_TabItemControlTypeId;
        if !tab && width < key.chars().count() as i32 * 4 * dpi / 96 {
            continue;
        }
        if height > 46 * dpi / 96 {
            r.top = r.bottom - 31 * dpi / 96;
        }
        let mid = (r.top + r.bottom) / 2;
        let border = (height / 2 - 1).min(10 * dpi / 96);
        r.top = mid - border;
        r.bottom = mid + border;
        if tab {
            r.left += 2;
            r.right -= 2;
        }
        out.push((r, t));
    }
    Ok(out)
}

pub struct Auto {
    tx: SyncSender<(u64, isize, State)>,
    rx: Receiver<(u64, Frame)>,
    owner: HWND,
    area: RECT,
    window: HWND,
    seq: u64,
    next: Option<Instant>,
    busy: bool,
    hooks: Vec<HWINEVENTHOOK>,
    last: Vec<u64>,
    peek: bool,
    last_start: Instant,
    retry: bool,
    diagnose: bool,
}
impl Auto {
    pub unsafe fn new(path: &Path) -> Result<Self> {
        let db = Lens::open(path)?;
        let dir = path.parent().unwrap_or(path).to_path_buf();
        let (tx, requests) = sync_channel::<(u64, isize, State)>(1);
        let (send, rx) = sync_channel(3);
        std::thread::spawn(move || {
            if RoInitialize(RO_INIT_MULTITHREADED).is_err() {
                return;
            }
            if let Ok(api) = windows::Win32::System::Com::CoCreateInstance::<_, IUIAutomation>(
                &CUIAutomation,
                None,
                windows::Win32::System::Com::CLSCTX_INPROC_SERVER,
            ) {
                let mut translations = HashMap::new();
                let mut tiles = Tiles::default();
                let opt = crate::skin::fonts();
                let mut ribbon = None;
                let mut store = crate::profile::Store::load(&dir);
                while let Ok((seq, id, state)) = requests.recv() {
                    store.reload();
                    translations.clear();
                    let h = HWND(id as *mut _);
                    let mut rows = if h == GetForegroundWindow() {
                        scan(&api, &db, &store, &mut translations, h, state).unwrap_or_default()
                    } else {
                        vec![]
                    };
                    let mut name = [0u16; 64];
                    let n = GetClassNameW(h, &mut name) as usize;
                    let office = matches!(
                        String::from_utf16_lossy(&name[..n]).as_str(),
                        "OpusApp" | "XLMAIN" | "PPTFrameClass"
                    );
                    if (office || rows.is_empty()) && state.ocr && h == GetForegroundWindow() {
                        if let Ok(mut words) = crate::ocr::ribbon(
                            &mut ribbon,
                            h,
                            state.lang,
                            GetDpiForWindow(h).max(96) as i32,
                        ) {
                            rows.append(&mut words);
                        }
                    }
                    let mut frame: Frame = vec![];
                    let mut origin = POINT::default();
                    let mut client = RECT::default();
                    let dpi = GetDpiForWindow(h).max(96) as i32;
                    if ClientToScreen(h, &mut origin).as_bool()
                        && GetClientRect(h, &mut client).is_ok()
                    {
                        for (r, text) in rows.into_iter().take(220) {
                            if GetForegroundWindow() != h {
                                break;
                            }
                            let (x, y, w, hgt) = (
                                r.left - origin.x,
                                r.top - origin.y,
                                r.right - r.left,
                                r.bottom - r.top,
                            );
                            if x < 0
                                || y < 0
                                || x + w > client.right
                                || y + hgt > client.bottom
                                || w < 10
                                || hgt < 9
                                || w > 1600
                                || hgt > 200
                                || text.chars().count() > 48
                            {
                                continue;
                            }
                            if frame.iter().any(|(p, _, _)| {
                                p.left < r.right
                                    && r.left < p.right
                                    && p.top < r.bottom
                                    && r.top < p.bottom
                            }) {
                                continue;
                            }
                            let mid = POINT {
                                x: r.left + w / 2,
                                y: r.top + hgt / 2,
                            };
                            if GetAncestor(WindowFromPoint(mid), GA_ROOT) != h {
                                continue;
                            }
                            let data = crate::ocr::pixels(h, x, y, w, hgt)
                                .ok()
                                .flatten()
                                .unwrap_or_default();
                            let key = fingerprint((&data, &text, w, hgt, dpi));
                            if let Some(pic) = tiles.get(key, || {
                                readable(&data, w as usize, hgt as usize, &text, dpi, &opt)
                            }) {
                                frame.push((r, fingerprint((key, r.left, r.top)), pic))
                            }
                        }
                    }
                    if send.send((seq, frame)).is_err() {
                        break;
                    }
                }
            }
            RoUninitialize();
        });
        let mut hooks = vec![];
        for (lo, hi) in [
            (EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER),
            (EVENT_OBJECT_SELECTION, EVENT_OBJECT_SELECTION),
            (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_SYSTEM_MENUSTART, EVENT_SYSTEM_MENUPOPUPEND),
            (EVENT_SYSTEM_SCROLLINGEND, EVENT_SYSTEM_SCROLLINGEND),
        ] {
            hooks.push(SetWinEventHook(
                lo,
                hi,
                None,
                Some(event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            ));
        }
        let window = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOPMOST,
            w!("STATIC"),
            w!(""),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            None,
            None,
        )?;
        Ok(Self {
            tx,
            rx,
            window,
            owner: HWND::default(),
            area: RECT::default(),
            seq: 0,
            next: None,
            busy: false,
            hooks,
            last: vec![],
            peek: false,
            last_start: Instant::now(),
            retry: true,
            diagnose: false,
        })
    }
    unsafe fn clear(&mut self) {
        let _ = ShowWindow(self.window, SW_HIDE);
        self.last.clear();
        self.diagnose = false;
        self.seq = self.seq.wrapping_add(1);
        self.next = None;
        self.busy = false;
    }
    pub fn diagnose(&mut self) {
        self.diagnose = true;
    }
    pub unsafe fn update(
        &mut self,
        panels: &crate::panel::Panels,
        force: bool,
        peek: bool,
    ) -> Result<()> {
        let s = panels.state;
        let h = GetForegroundWindow();
        let mut bounds = RECT::default();
        let excluded =
            crate::profile::process_name(h).is_some_and(|exe| panels.store.excluded(&exe));
        if crate::settings::locked()
            || !s.power
            || s.mode != 0
            || h.is_invalid()
            || h == panels.main
            || h == panels.mini
            || h == GetShellWindow()
            || excluded
            || IsIconic(h).as_bool()
            || GetWindowRect(h, &mut bounds).is_err()
        {
            if !self.owner.is_invalid() {
                self.clear();
                self.owner = HWND::default()
            }
            return Ok(());
        }
        let mut gui = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        let menu = GetGUIThreadInfo(0, &mut gui).is_ok()
            && (gui.flags.0 & (GUI_INMENUMODE.0 | GUI_POPUPMENUMODE.0 | GUI_INMOVESIZE.0)) != 0;
        let peek = peek || menu;
        let dirty = DIRTY.swap(false, Ordering::Relaxed);
        if force || h != self.owner || bounds != self.area {
            self.clear();
            self.owner = h;
            self.area = bounds;
            self.retry = true;
            self.next = Some(Instant::now());
        } else if dirty && self.next.is_none() {
            self.next = Some(
                (Instant::now() + Duration::from_millis(65))
                    .max(self.last_start + Duration::from_millis(240)),
            );
        }
        if peek {
            if !self.peek {
                let _ = ShowWindow(self.window, SW_HIDE);
            }
            self.peek = true;
            return Ok(());
        }
        if self.peek {
            self.peek = false;
            if !self.last.is_empty() && self.next.is_none() {
                let _ = ShowWindow(self.window, SW_SHOWNOACTIVATE);
            } else {
                self.last.clear();
            }
        }

        while let Ok((seq, rows)) = self.rx.try_recv() {
            if seq != self.seq {
                continue;
            }
            self.busy = false;
            if self.diagnose && !rows.is_empty() {
                self.diagnose = false;
            }
            if self.diagnose && rows.is_empty() && !self.retry {
                self.diagnose = false;
                crate::desktop::notice("Орчуулах боломжтой цэс олдсонгүй. Эх хэлээ шалгаад OCR-ийг асаана уу. Windows-д тухайн хэлний OCR багц хэрэгтэй байж болно.");
                continue;
            }
            if rows.is_empty() && self.retry {
                self.retry = false;
                self.next = Some(Instant::now() + Duration::from_millis(650));
            }
            let keys: Vec<_> = rows.iter().map(|x| x.1).collect();
            if keys == self.last {
                continue;
            }
            if !self.render(&rows)? {
                self.last.clear();
                let _ = ShowWindow(self.window, SW_HIDE);
                continue;
            }
            self.last = keys;
        }
        if !self.busy && self.next.is_some_and(|t| t <= Instant::now()) {
            let seq = self.seq.wrapping_add(1);
            if self.tx.try_send((seq, h.0 as isize, s)).is_ok() {
                self.seq = seq;
                self.busy = true;
                self.next = None;
                self.last_start = Instant::now();
            }
        }
        Ok(())
    }
    unsafe fn render(&self, rows: &Frame) -> Result<bool> {
        let mut boxr = RECT {
            left: self.area.right,
            right: self.area.left,
            top: self.area.bottom,
            bottom: self.area.top,
        };
        for (r, _, _) in rows {
            boxr.left = boxr.left.min(r.left);
            boxr.right = boxr.right.max(r.right);
            boxr.top = boxr.top.min(r.top);
            boxr.bottom = boxr.bottom.max(r.bottom);
        }
        let (w, h) = (boxr.right - boxr.left, boxr.bottom - boxr.top);
        if rows.is_empty() || w <= 0 || h <= 0 || i64::from(w) * i64::from(h) > 10000000 {
            return Ok(false);
        }
        let Some(mut canvas) = sk::Pixmap::new(w as u32, h as u32) else {
            return Ok(false);
        };
        for (r, _, pic) in rows {
            canvas.draw_pixmap(
                r.left - boxr.left,
                r.top - boxr.top,
                pic.as_ref().as_ref(),
                &sk::PixmapPaint::default(),
                sk::Transform::identity(),
                None,
            );
        }
        if GetForegroundWindow() != self.owner {
            return Ok(false);
        }
        SetWindowPos(
            self.window,
            HWND_TOPMOST,
            boxr.left,
            boxr.top,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        )?;
        crate::panel::paint(self.window, canvas)?;
        let _ = ShowWindow(self.window, SW_SHOWNOACTIVATE);
        Ok(true)
    }
}
impl Drop for Auto {
    fn drop(&mut self) {
        unsafe {
            for hook in self.hooks.drain(..) {
                let _ = UnhookWinEvent(hook);
            }
            let _ = DestroyWindow(self.window);
        }
    }
}
