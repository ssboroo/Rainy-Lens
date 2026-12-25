use crate::layout::{
    crop, dedupe_hits, fingerprint, frames_equal, label_fits, leading_icon_width, place, role_for,
    row_font_px, same_row, sample_background, seamless, skip_overlay, text_band, OverlayHit, Role,
    Tiles,
};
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
        System::WinRT::*,
        UI::{Accessibility::*, HiDpi::*, WindowsAndMessaging::*},
    },
};
#[derive(Clone)]
struct Label {
    rect: RECT,
    text: String,
    source: String,
    kind: i32,
    role: Role,
}
static DIRTY: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn event(
    _: HWINEVENTHOOK,
    ev: u32,
    h: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if h.is_invalid() {
        return;
    }
    let root = GetAncestor(h, GA_ROOT);
    if root != GetForegroundWindow() {
        return;
    }
    if ev == EVENT_OBJECT_LOCATIONCHANGE && h != root {
        return;
    }
    DIRTY.store(true, Ordering::Relaxed)
}

fn allowed_kind(kind: UIA_CONTROLTYPE_ID) -> bool {
    [
        UIA_TabItemControlTypeId,
        UIA_MenuItemControlTypeId,
        UIA_ButtonControlTypeId,
        UIA_SplitButtonControlTypeId,
        UIA_CheckBoxControlTypeId,
        UIA_RadioButtonControlTypeId,
        UIA_HyperlinkControlTypeId,
        UIA_ListItemControlTypeId,
        UIA_TreeItemControlTypeId,
        UIA_HeaderItemControlTypeId,
        UIA_HeaderControlTypeId,
        UIA_ToolTipControlTypeId,
        UIA_TextControlTypeId,
        UIA_CustomControlTypeId,
        UIA_DataItemControlTypeId,
    ]
    .contains(&kind)
}

unsafe fn scan(
    api: &IUIAutomation,
    db: &Lens,
    store: &crate::profile::Store,
    translations: &mut HashMap<String, Option<String>>,
    h: HWND,
    state: State,
) -> Result<Vec<Label>> {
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
        UIA_HyperlinkControlTypeId,
        UIA_ListItemControlTypeId,
        UIA_TreeItemControlTypeId,
        UIA_HeaderItemControlTypeId,
        UIA_HeaderControlTypeId,
        UIA_ToolTipControlTypeId,
        UIA_TextControlTypeId,
        UIA_CustomControlTypeId,
        UIA_DataItemControlTypeId,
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
    let mut window = RECT::default();
    let _ = GetWindowRect(h, &mut window);
    let window_width = window.right - window.left;
    let budget = items.Length()?.min(700);
    for i in 0..budget {
        let Ok(el) = items.GetElement(i) else {
            continue;
        };
        if matches!(el.CachedIsOffscreen(),Ok(v) if v.as_bool())
            || !matches!(el.CachedIsPassword(),Ok(v) if !v.as_bool())
        {
            continue;
        }
        let (Ok(r), Ok(name), Ok(kind)) = (
            el.CachedBoundingRectangle(),
            el.CachedName(),
            el.CachedControlType(),
        ) else {
            continue;
        };
        if !allowed_kind(kind) {
            continue;
        }
        let raw = name.to_string();
        if terms::user_content(&raw) {
            continue;
        }
        let Some(key) = terms::resolve(&raw, state.lang) else {
            continue;
        };
        if key.is_empty() || key.len() > 68 {
            continue;
        }
        if [
            UIA_TextControlTypeId,
            UIA_CustomControlTypeId,
            UIA_DataItemControlTypeId,
        ]
        .contains(&kind)
            && terms::caption(&key).is_none()
            && store.glossary_hit(&key).is_none()
        {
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
        if width < 18 * dpi / 96
            || width > 980 * dpi / 96
            || height < 11 * dpi / 96
            || height > 280 * dpi / 96
        {
            continue;
        }
        if skip_overlay(kind.0, width, height, &key, dpi) {
            continue;
        }
        let (left, top, right, bottom) = text_band(kind.0, r.left, r.top, r.right, r.bottom, dpi);
        let role = role_for(
            kind.0,
            right - left,
            bottom - top,
            left - window.left,
            window_width,
        );
        out.push(Label {
            rect: RECT {
                left,
                top,
                right,
                bottom,
            },
            text: t,
            source: key,
            kind: kind.0,
            role,
        });
        if out.len() >= 220 {
            break;
        }
    }
    let hits = dedupe_hits(
        out.iter()
            .map(|label| OverlayHit {
                left: label.rect.left,
                top: label.rect.top,
                right: label.rect.right,
                bottom: label.rect.bottom,
                kind: label.kind,
                text: label.text.clone(),
            })
            .collect(),
    );
    out.retain(|label| {
        hits.iter().any(|hit| {
            hit.left == label.rect.left
                && hit.top == label.rect.top
                && hit.right == label.rect.right
                && hit.bottom == label.rect.bottom
                && hit.text == label.text
        })
    });
    Ok(out)
}

fn overlaps(a: RECT, b: RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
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
                    let h = HWND(id as *mut _);
                    let mut window = RECT::default();
                    let _ = GetWindowRect(h, &mut window);
                    let window_width = window.right - window.left;
                    let dpi = GetDpiForWindow(h).max(96) as i32;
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
                        if let Ok(words) = crate::ocr::ribbon(&mut ribbon, h, state.lang, dpi) {
                            for (rect, source) in words {
                                if rows.iter().any(|row| overlaps(row.rect, rect)) {
                                    continue;
                                }
                                if terms::user_content(&source) {
                                    continue;
                                }
                                let Some(key) = terms::resolve(&source, state.lang) else {
                                    continue;
                                };
                                if translations.len() >= 4096 {
                                    translations.clear();
                                }
                                let Some(text) = translations
                                    .entry(key.clone())
                                    .or_insert_with(|| store.translate(&db, &key))
                                    .clone()
                                else {
                                    continue;
                                };
                                if skip_overlay(
                                    50000,
                                    rect.right - rect.left,
                                    rect.bottom - rect.top,
                                    &key,
                                    dpi,
                                ) {
                                    continue;
                                }
                                let role = role_for(
                                    50000,
                                    rect.right - rect.left,
                                    rect.bottom - rect.top,
                                    rect.left - window.left,
                                    window_width,
                                );
                                rows.push(Label {
                                    rect,
                                    text,
                                    source: key,
                                    kind: 50000,
                                    role,
                                });
                            }
                        }
                    }
                    let mut frame: Frame = vec![];
                    let capture = crate::ocr::capture_window(h).ok().flatten();
                    if let Some(surface) = capture {
                        let mut prepared = vec![];
                        for label in rows.into_iter().take(220) {
                            if GetForegroundWindow() != h {
                                break;
                            }
                            let r = label.rect;
                            let (width, height) = (r.right - r.left, r.bottom - r.top);
                            if width < 10 || height < 9 || label.text.chars().count() > 48 {
                                continue;
                            }
                            if skip_overlay(label.kind, width, height, &label.source, dpi) {
                                continue;
                            }
                            if prepared.iter().any(
                                |(_, _, placed, _): &(Label, _, crate::layout::Placement, _)| {
                                    overlaps(
                                        RECT {
                                            left: placed.left,
                                            top: placed.top,
                                            right: placed.right,
                                            bottom: placed.bottom,
                                        },
                                        r,
                                    )
                                },
                            ) {
                                continue;
                            }
                            let mid = POINT {
                                x: r.left + width / 2,
                                y: r.top + height / 2,
                            };
                            if GetAncestor(WindowFromPoint(mid), GA_ROOT) != h {
                                continue;
                            }
                            let cx = r.left - surface.x;
                            let cy = r.top - surface.y;
                            let Some(tile) = crop(
                                &surface.pixels,
                                surface.width as usize,
                                surface.height as usize,
                                cx,
                                cy,
                                width,
                                height,
                            ) else {
                                continue;
                            };
                            let bg = sample_background(
                                &surface.pixels,
                                surface.width as usize,
                                surface.height as usize,
                                cx,
                                cy,
                                width,
                                height,
                            );
                            let icon =
                                if matches!(label.role, Role::Sidebar | Role::List | Role::Menu) {
                                    leading_icon_width(&tile, width as usize, height as usize, bg)
                                        as i32
                                } else {
                                    0
                                };
                            let Some(placed) =
                                place(label.role, r.left, r.top, r.right, r.bottom, dpi, icon)
                            else {
                                continue;
                            };
                            prepared.push((label, bg, placed, tile));
                        }
                        let mut index = 0;
                        while index < prepared.len() {
                            let top = prepared[index].2.top;
                            let bottom = prepared[index].2.bottom;
                            let heading = prepared[index].0.role == Role::Heading;
                            let mut members = vec![];
                            if !heading {
                                for item in prepared.iter() {
                                    if item.0.role != Role::Heading
                                        && same_row(top, bottom, item.2.top, item.2.bottom)
                                    {
                                        members.push((
                                            item.2.right - item.2.left,
                                            item.0.text.as_str(),
                                        ));
                                    }
                                }
                            }
                            let font = if heading {
                                prepared[index].2.font_px
                            } else {
                                row_font_px(&members, dpi)
                            };
                            prepared[index].2.font_px = font;
                            index += 1;
                        }
                        for (label, bg, placed, _) in prepared {
                            let pw = (placed.right - placed.left) as usize;
                            let ph = (placed.bottom - placed.top) as usize;
                            if !label_fits(&label.text, pw as i32, placed.font_px) {
                                continue;
                            }
                            let key = fingerprint((
                                &label.text,
                                bg,
                                pw,
                                ph,
                                dpi,
                                placed.font_px,
                                placed.align as u8,
                            ));
                            if let Some(pic) =
                                tiles.get(key, || seamless(pw, ph, &label.text, bg, placed, &opt))
                            {
                                let overlay = RECT {
                                    left: placed.left,
                                    top: placed.top,
                                    right: placed.right,
                                    bottom: placed.bottom,
                                };
                                frame.push((
                                    overlay,
                                    fingerprint((
                                        key,
                                        overlay.left,
                                        overlay.top,
                                        overlay.right,
                                        overlay.bottom,
                                    )),
                                    pic,
                                ))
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
        const EVENT_OBJECT_CONTENTSCROLLED: u32 = 0x8015;
        for (lo, hi) in [
            (EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER),
            (EVENT_OBJECT_SELECTION, EVENT_OBJECT_SELECTION),
            (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
            (EVENT_OBJECT_CONTENTSCROLLED, EVENT_OBJECT_CONTENTSCROLLED),
            (EVENT_SYSTEM_MENUSTART, EVENT_SYSTEM_MENUPOPUPEND),
            (EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_SCROLLINGSTART, EVENT_SYSTEM_SCROLLINGEND),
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
        } else if dirty {
            let _ = ShowWindow(self.window, SW_HIDE);
            self.last.clear();
            self.next = Some(Instant::now().max(self.last_start + Duration::from_millis(90)));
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
            if frames_equal(&keys, &self.last) {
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
