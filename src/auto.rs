use crate::{skin::State, terms, Lens, Result};
use resvg::{tiny_skia as sk, usvg};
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
unsafe fn scan(api: &IUIAutomation, db: &Lens, h: HWND, state: State) -> Result<Labels> {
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
        if !matches!(el.CachedIsOffscreen(),Ok(v) if !v.as_bool())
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
        let Some(key) = terms::english(&name.to_string(), state.lang) else {
            continue;
        };
        if key.is_empty() || key.len() > 68 {
            continue;
        }
        let Some(t) = terms::caption(&key)
            .map(str::to_owned)
            .or_else(|| db.lookup(&key, None).ok().flatten())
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
        } else if !tab && width > (key.chars().count() as i32 * 7 + 35) * dpi / 96 {
            r.left += 22 * dpi / 96;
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
    rx: Receiver<(u64, Labels)>,
    owner: HWND,
    area: RECT,
    window: HWND,
    seq: u64,
    next: Option<Instant>,
    busy: bool,
    hooks: Vec<HWINEVENTHOOK>,
    last: Labels,
    last_start: Instant,
}
impl Auto {
    pub unsafe fn new(path: &Path) -> Result<Self> {
        let db = Lens::open(path)?;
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
                while let Ok((seq, id, state)) = requests.recv() {
                    let h = HWND(id as *mut _);
                    let mut rows = if h == GetForegroundWindow() {
                        scan(&api, &db, h, state).unwrap_or_default()
                    } else {
                        vec![]
                    };
                    let mut name = [0u16; 64];
                    let n = GetClassNameW(h, &mut name) as usize;
                    let office = matches!(
                        String::from_utf16_lossy(&name[..n]).as_str(),
                        "OpusApp" | "XLMAIN" | "PPTFrameClass"
                    );
                    if office && state.ocr && h == GetForegroundWindow() {
                        if !rows.is_empty() {
                            let _ = send.send((seq, rows.clone()));
                        }
                        if let Ok(mut words) =
                            crate::ocr::ribbon(h, state.lang, GetDpiForWindow(h).max(96) as i32)
                        {
                            words.append(&mut rows);
                            rows = words;
                        }
                    }
                    if send.send((seq, rows)).is_err() {
                        break;
                    }
                }
            }
            RoUninitialize();
        });
        let mut hooks = vec![];
        for (lo, hi) in [
            (EVENT_OBJECT_REORDER, EVENT_OBJECT_SELECTION),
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
            last_start: Instant::now(),
        })
    }
    unsafe fn clear(&mut self) {
        let _ = ShowWindow(self.window, SW_HIDE);
        self.last.clear();
        self.seq = self.seq.wrapping_add(1);
        self.next = None;
        self.busy = false;
    }
    pub unsafe fn update(&mut self, panels: &crate::panel::Panels, force: bool) -> Result<()> {
        let s = panels.state;
        let h = GetForegroundWindow();
        let mut bounds = RECT::default();
        if !s.power
            || s.mode != 0
            || h.is_invalid()
            || h == panels.main
            || h == panels.mini
            || h == GetShellWindow()
            || IsIconic(h).as_bool()
            || GetWindowRect(h, &mut bounds).is_err()
        {
            if !self.owner.is_invalid() {
                self.clear();
                self.owner = HWND::default()
            }
            return Ok(());
        }
        let dirty = DIRTY.swap(false, Ordering::Relaxed);
        if force || h != self.owner || bounds != self.area {
            self.clear();
            self.owner = h;
            self.area = bounds;
            self.next = Some(Instant::now());
        } else if dirty {
            self.next = Some(
                (Instant::now() + Duration::from_millis(65))
                    .max(self.last_start + Duration::from_millis(240)),
            );
        }
        if self.busy && self.last_start.elapsed() > Duration::from_secs(3) {
            self.clear();
            self.next = Some(Instant::now());
        }
        while let Ok((seq, rows)) = self.rx.try_recv() {
            if seq != self.seq {
                continue;
            }
            self.busy = false;
            if rows == self.last {
                continue;
            }
            if !self.render(&rows, &panels.opt)? {
                let _ = ShowWindow(self.window, SW_HIDE);
            }
            self.last = rows;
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
    unsafe fn render(&self, rows: &Labels, opt: &usvg::Options) -> Result<bool> {
        let mut placed: Vec<(RECT, String)> = vec![];
        let a = self.area;
        let dpi = GetDpiForWindow(self.owner).max(96) as i32;
        let mut boxr = RECT {
            left: a.right,
            right: a.left,
            top: a.bottom,
            bottom: a.top,
        };
        for (r, t) in rows.iter().take(220) {
            if r.left < a.left
                || r.top < a.top
                || r.right > a.right
                || r.bottom > a.bottom
                || r.right <= r.left
                || r.bottom <= r.top
                || t.chars().count() > 48
            {
                continue;
            }
            let mut rect = *r;
            let margin = (dpi / 48).min(5);
            rect.left -= margin;
            rect.right += margin;
            rect.top -= margin;
            rect.bottom += margin;
            if placed.iter().any(|(p, _)| {
                p.left < rect.right - 2
                    && rect.left < p.right - 2
                    && p.top < rect.bottom - 2
                    && rect.top < p.bottom - 2
            }) {
                continue;
            }
            let mid = POINT {
                x: (rect.left + rect.right) / 2,
                y: (rect.top + rect.bottom) / 2,
            };
            if GetAncestor(WindowFromPoint(mid), GA_ROOT) != self.owner {
                continue;
            }
            boxr.left = boxr.left.min(rect.left);
            boxr.top = boxr.top.min(rect.top);
            boxr.right = boxr.right.max(rect.right);
            boxr.bottom = boxr.bottom.max(rect.bottom);
            placed.push((rect, t.clone()));
        }
        let w = boxr.right - boxr.left;
        let h = boxr.bottom - boxr.top;
        if placed.is_empty() || w <= 0 || h <= 0 || i64::from(w) * i64::from(h) > 10_000_000 {
            return Ok(false);
        }
        let Some(mut canvas) = sk::Pixmap::new(w as u32, h as u32) else {
            return Ok(false);
        };
        let dc = GetDC(self.owner);
        let mut origin = POINT::default();
        let _ = ClientToScreen(self.owner, &mut origin);
        for (r, t) in placed {
            let col = GetPixel(dc, r.left - origin.x + 1, r.top - origin.y + 1).0;
            let (red, green, blue) = (
                (col & 255) as u8,
                ((col >> 8) & 255) as u8,
                ((col >> 16) & 255) as u8,
            );
            let fg = if red as u32 * 3 + green as u32 * 6 + blue as u32 > 1400 {
                "#171a20"
            } else {
                "#ffffff"
            };
            let text = t
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="2048" height="80"><text x="2" y="50" font-family="Segoe UI, Arial" font-size="36" fill="{fg}">{text}</text></svg>"#
            );
            let Ok(tree) = usvg::Tree::from_str(&svg, opt) else {
                continue;
            };
            let b = tree.root().abs_bounding_box();
            if b.width() <= 0. || b.height() <= 0. {
                continue;
            }
            let x = (r.left - boxr.left) as f32;
            let y = (r.top - boxr.top) as f32;
            let rw = (r.right - r.left) as f32;
            let rh = (r.bottom - r.top) as f32;
            let sy = ((rh - 2.) / b.height()).min(16. * dpi as f32 / (96. * 36.));
            let sx = ((rw - 2.) / b.width()).min(sy);
            if sx < sy * 0.52 {
                continue;
            }
            let mut paint = sk::Paint::default();
            paint.set_color_rgba8(red, green, blue, 255);
            canvas.fill_rect(
                sk::Rect::from_xywh(x, y, rw, rh).unwrap(),
                &paint,
                sk::Transform::identity(),
                None,
            );
            let transform = sk::Transform::from_row(
                sx,
                0.,
                0.,
                sy,
                x + rw / 2. - (b.x() + b.width() / 2.) * sx,
                y + rh / 2. - (b.y() + b.height() / 2.) * sy,
            );
            resvg::render(&tree, transform, &mut canvas.as_mut());
        }
        ReleaseDC(self.owner, dc);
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
