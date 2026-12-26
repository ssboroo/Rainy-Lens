use crate::layout::{
    crop, dedupe_hits, fallback_background, fingerprint, frames_equal, label_fits,
    leading_icon_width, place, role_for, row_font_px, same_row, sample_background, seamless,
    skip_overlay, solid_tile, text_band, OverlayHit, Role, Tiles,
};
use crate::uia::{
    auto_mode_active, belongs_to_host_or_popup, clip_rect, inset_scrollbars, related_popup,
    scan_budget_exhausted, scan_limits_reached, scan_total_exhausted, skip_automation_id,
    skip_class, skip_geometry, transient_com, Rect as URect, LABEL_BUDGET, POPUP_LIMIT,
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
    core::{w, Interface, VARIANT},
    Win32::{
        Foundation::*,
        Graphics::Gdi::ClientToScreen,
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

fn to_urect(r: RECT) -> URect {
    URect::new(r.left, r.top, r.right, r.bottom)
}

fn from_urect(r: URect) -> RECT {
    RECT {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}

fn com_recover(err: &windows::core::Error) -> bool {
    transient_com(err.code().0)
}

unsafe fn cache_request(api: &IUIAutomation) -> windows::core::Result<IUIAutomationCacheRequest> {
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

unsafe fn kind_condition(api: &IUIAutomation) -> windows::core::Result<IUIAutomationCondition> {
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
    Ok(condition)
}

unsafe fn window_class(h: HWND) -> String {
    let mut name = [0u16; 96];
    let n = GetClassNameW(h, &mut name) as usize;
    String::from_utf16_lossy(&name[..n])
}

unsafe fn visible_screen_rect(h: HWND) -> RECT {
    let mut client = RECT::default();
    if GetClientRect(h, &mut client).is_ok() {
        let mut origin = POINT::default();
        if ClientToScreen(h, &mut origin).as_bool() {
            return RECT {
                left: origin.x + client.left,
                top: origin.y + client.top,
                right: origin.x + client.right,
                bottom: origin.y + client.bottom,
            };
        }
    }
    let mut window = RECT::default();
    let _ = GetWindowRect(h, &mut window);
    window
}

struct PopupHunt {
    pid: u32,
    host: HWND,
    host_rect: RECT,
    found: Vec<HWND>,
}

unsafe extern "system" fn enum_popup(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let hunt = &mut *(lparam.0 as *mut PopupHunt);
    if hunt.found.len() >= POPUP_LIMIT || hwnd == hunt.host || hwnd.is_invalid() {
        return true.into();
    }
    if !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return true.into();
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let class = window_class(hwnd);
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    let owner = GetWindow(hwnd, GW_OWNER).unwrap_or_default();
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return true.into();
    }
    let near = overlaps(
        rect,
        RECT {
            left: hunt.host_rect.left - 96,
            top: hunt.host_rect.top - 96,
            right: hunt.host_rect.right + 96,
            bottom: hunt.host_rect.bottom + 96,
        },
    );
    let tool = (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32) & WS_EX_TOOLWINDOW.0 != 0;
    if (near || tool)
        && related_popup(crate::uia::PopupQuery {
            class: &class,
            popup_style: style & WS_POPUP.0 != 0,
            tool_window: ex & WS_EX_TOOLWINDOW.0 != 0,
            owned_by_host: owner == hunt.host || GetAncestor(owner, GA_ROOT) == hunt.host,
            same_process: pid == hunt.pid,
            visible: true,
            iconic: false,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
        })
    {
        hunt.found.push(hwnd);
    }
    true.into()
}

unsafe fn collect_popups(host: HWND) -> Vec<HWND> {
    let mut pid = 0u32;
    GetWindowThreadProcessId(host, Some(&mut pid));
    let mut host_rect = RECT::default();
    let _ = GetWindowRect(host, &mut host_rect);
    let mut hunt = PopupHunt {
        pid,
        host,
        host_rect,
        found: vec![],
    };
    let _ = EnumWindows(
        Some(enum_popup),
        LPARAM(&mut hunt as *mut PopupHunt as isize),
    );
    hunt.found
}

unsafe fn scan(
    api: &IUIAutomation,
    db: &Lens,
    store: &crate::profile::Store,
    translations: &mut HashMap<String, Option<String>>,
    h: HWND,
    state: State,
) -> Result<Vec<Label>> {
    let started = Instant::now();
    let request = cache_request(api)?;
    let condition = kind_condition(api)?;
    let mut out = vec![];
    let mut nodes = 0i32;
    let mut ctx = ScanCtx {
        api,
        db,
        store,
        translations,
        state,
        request: &request,
        condition: &condition,
        started,
    };
    scan_window(&mut ctx, h, false, &mut nodes, &mut out)?;
    for popup in collect_popups(h) {
        if scan_limits_reached(nodes, out.len())
            || scan_total_exhausted(started.elapsed().as_millis() as u64)
        {
            break;
        }
        if GetForegroundWindow() != h {
            break;
        }
        let _ = scan_window(&mut ctx, popup, true, &mut nodes, &mut out);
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

struct ScanCtx<'a> {
    api: &'a IUIAutomation,
    db: &'a Lens,
    store: &'a crate::profile::Store,
    translations: &'a mut HashMap<String, Option<String>>,
    state: State,
    request: &'a IUIAutomationCacheRequest,
    condition: &'a IUIAutomationCondition,
    started: Instant,
}

unsafe fn scan_window(
    ctx: &mut ScanCtx<'_>,
    h: HWND,
    popup: bool,
    nodes: &mut i32,
    out: &mut Vec<Label>,
) -> Result<()> {
    if h.is_invalid() || !IsWindow(h).as_bool() {
        return Ok(());
    }
    let root = match ctx.api.ElementFromHandleBuildCache(h, ctx.request) {
        Ok(root) => root,
        Err(err) if com_recover(&err) => return Ok(()),
        Err(err) => return Err(err.into()),
    };
    let items = match root.FindAllBuildCache(TreeScope_Descendants, ctx.condition, ctx.request) {
        Ok(items) => items,
        Err(err) if com_recover(&err) => return Ok(()),
        Err(err) => return Err(err.into()),
    };
    let dpi = GetDpiForWindow(h).max(96) as i32;
    let mut window = RECT::default();
    let _ = GetWindowRect(h, &mut window);
    let window_width = window.right - window.left;
    let visible = visible_screen_rect(h);
    let clip = if popup {
        to_urect(visible)
    } else {
        inset_scrollbars(to_urect(visible), dpi)
    };
    let length = items.Length().unwrap_or(0);
    // Start the processing clock after FindAll. Counting the FindAll wait made
    // Auto drop every control on ordinary desktop windows.
    let process_started = Instant::now();
    for i in 0..length {
        if scan_budget_exhausted(
            *nodes,
            out.len(),
            process_started.elapsed().as_millis() as u64,
        ) || scan_total_exhausted(ctx.started.elapsed().as_millis() as u64)
        {
            break;
        }
        *nodes += 1;
        let Ok(el) = items.GetElement(i) else {
            continue;
        };
        if matches!(el.CachedIsOffscreen(), Ok(v) if v.as_bool())
            || !matches!(el.CachedIsPassword(), Ok(v) if !v.as_bool())
        {
            continue;
        }
        if let Ok(class) = el.CachedClassName() {
            if skip_class(&class.to_string()) {
                continue;
            }
        }
        if let Ok(id) = el.CachedAutomationId() {
            if skip_automation_id(&id.to_string()) {
                continue;
            }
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
        let Some(key) = terms::resolve(&raw, ctx.state.lang) else {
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
            && terms::composed(&key).is_none()
            && ctx.store.cached(&key).is_none()
            && ctx.store.glossary_hit(&key).is_none()
        {
            continue;
        }
        if ctx.translations.len() >= 4096 {
            ctx.translations.clear()
        }
        let Some(t) = ctx
            .translations
            .entry(key.clone())
            .or_insert_with(|| ctx.store.translate(ctx.db, &key))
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
        if skip_overlay(kind.0, width, height, &key, dpi)
            || crate::uia::numeric_value(&raw)
            || crate::uia::skip_canvas_surface(
                kind.0,
                width,
                height,
                window.right - window.left,
                window.bottom - window.top,
            )
        {
            continue;
        }
        let (left, top, right, bottom) = text_band(kind.0, r.left, r.top, r.right, r.bottom, dpi);
        let band = URect::new(left, top, right, bottom);
        if skip_geometry(band, clip, dpi) {
            continue;
        }
        let Some(clipped) = clip_rect(band, clip) else {
            continue;
        };
        let placed = from_urect(clipped);
        let role = role_for(
            kind.0,
            placed.right - placed.left,
            placed.bottom - placed.top,
            placed.left - window.left,
            window_width,
        );
        out.push(Label {
            rect: placed,
            text: t,
            source: key,
            kind: kind.0,
            role,
        });
        if out.len() >= LABEL_BUDGET {
            break;
        }
    }
    Ok(())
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
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
            let connect = || {
                windows::Win32::System::Com::CoCreateInstance::<_, IUIAutomation>(
                    &CUIAutomation,
                    None,
                    windows::Win32::System::Com::CLSCTX_INPROC_SERVER,
                )
                .ok()
                .inspect(|api| {
                    if let Ok(timeouts) = api.cast::<IUIAutomation2>() {
                        let _ = timeouts.SetTransactionTimeout(1800);
                        let _ = timeouts.SetConnectionTimeout(1800);
                    }
                })
            };
            let mut api = connect();
            if api.is_none() {
                crate::settings::log(&dir, "Auto UI Automation did not start");
            }
            let mut translations = HashMap::new();
            let mut tiles = Tiles::default();
            let opt = crate::skin::fonts();
            let mut ribbon = None;
            let mut store = crate::profile::Store::load(&dir);
            while let Ok((seq, id, state)) = requests.recv() {
                if api.is_none() {
                    api = connect();
                }
                let Some(api) = api.as_ref() else {
                    if send.send((seq, vec![])).is_err() {
                        break;
                    }
                    continue;
                };
                store.reload();
                let h = HWND(id as *mut _);
                let mut window = RECT::default();
                let _ = GetWindowRect(h, &mut window);
                let window_width = window.right - window.left;
                let dpi = GetDpiForWindow(h).max(96) as i32;
                let mut rows = if h == GetForegroundWindow() {
                    scan(api, &db, &store, &mut translations, h, state).unwrap_or_default()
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
                let popups = collect_popups(h);
                let popup_ids: Vec<isize> = popups.iter().map(|hwnd| hwnd.0 as isize).collect();
                let mut surfaces = vec![];
                if let Some(surface) = crate::ocr::capture_window(h).ok().flatten() {
                    surfaces.push(surface);
                }
                for popup in &popups {
                    if let Some(surface) = crate::ocr::capture_hwnd(*popup, h).ok().flatten() {
                        surfaces.push(surface);
                    }
                }
                {
                    let mut prepared = vec![];
                    for label in rows.into_iter().take(LABEL_BUDGET) {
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
                        let hit = WindowFromPoint(mid);
                        let root = GetAncestor(hit, GA_ROOT);
                        if !belongs_to_host_or_popup(root.0 as isize, h.0 as isize, &popup_ids)
                            && !belongs_to_host_or_popup(hit.0 as isize, h.0 as isize, &popup_ids)
                        {
                            continue;
                        }
                        let sampled = surfaces.iter().find(|surface| {
                            mid.x >= surface.x
                                && mid.y >= surface.y
                                && mid.x < surface.x + surface.width
                                && mid.y < surface.y + surface.height
                        });
                        let (bg, tile) = if let Some(surface) = sampled {
                            let cx = r.left - surface.x;
                            let cy = r.top - surface.y;
                            let bg = sample_background(
                                &surface.pixels,
                                surface.width as usize,
                                surface.height as usize,
                                cx,
                                cy,
                                width,
                                height,
                            );
                            let tile = crop(
                                &surface.pixels,
                                surface.width as usize,
                                surface.height as usize,
                                cx,
                                cy,
                                width,
                                height,
                            )
                            .unwrap_or_else(|| solid_tile(width, height, bg));
                            (bg, tile)
                        } else {
                            let bg = fallback_background();
                            (bg, solid_tile(width, height, bg))
                        };
                        let icon = if matches!(label.role, Role::Sidebar | Role::List | Role::Menu)
                        {
                            leading_icon_width(&tile, width as usize, height as usize, bg) as i32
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
                                    members
                                        .push((item.2.right - item.2.left, item.0.text.as_str()));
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
        if !auto_mode_active(
            s.power,
            s.mode,
            panels.license.allowed(),
            crate::settings::locked(),
        ) || h.is_invalid()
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
        let moving = GetGUIThreadInfo(0, &mut gui).is_ok() && (gui.flags.0 & GUI_INMOVESIZE.0) != 0;
        let peek = peek || moving;
        let dirty = DIRTY.swap(false, Ordering::Relaxed);
        if force || h != self.owner || bounds != self.area {
            self.clear();
            self.owner = h;
            self.area = bounds;
            self.retry = true;
            self.next = Some(Instant::now());
        } else if dirty {
            // Keep the current overlay visible while a rescan is queued.
            // Hiding on every UIA event made Auto look frozen on live windows.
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

        if self.busy && self.last_start.elapsed() > Duration::from_secs(3) {
            self.busy = false;
            self.seq = self.seq.wrapping_add(1);
            self.next = Some(Instant::now());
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
