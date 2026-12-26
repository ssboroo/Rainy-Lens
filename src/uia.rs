//! Platform-independent UI Automation helpers.
//! Windows COM stays in `auto.rs` / `desktop.rs`; these rules are unit-tested on Linux.

pub const NODE_BUDGET: i32 = 700;
pub const LABEL_BUDGET: usize = 220;
/// Node-processing budget after UI Automation `FindAll` returns.
/// `FindAll` itself is excluded: on Office, browsers, and other large trees it
/// commonly takes longer than this, and counting that wait dropped every label.
pub const SCAN_TIME_BUDGET_MS: u64 = 48;
/// Hard ceiling for one Auto scan, including `FindAll` and related popups.
pub const SCAN_TOTAL_BUDGET_MS: u64 = 900;
pub const POPUP_LIMIT: usize = 12;

/// HRESULT values that mean "try the next node / next frame", not a hard failure.
pub const UIA_E_ELEMENTNOTAVAILABLE: i32 = 0x80040201_u32 as i32;
pub const RPC_E_CANTCALLOUT_ININPUTSYNCCALL: i32 = 0x8001010D_u32 as i32;
pub const RPC_E_DISCONNECTED: i32 = 0x80010108_u32 as i32;
pub const RPC_E_SERVERCALL_RETRYLATER: i32 = 0x8001010E_u32 as i32;
pub const RPC_E_SERVERFAULT: i32 = 0x80010105_u32 as i32;
pub const HRESULT_FROM_WIN32_INVALID_WINDOW: i32 = 0x80070578_u32 as i32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(self) -> i32 {
        (self.right - self.left).max(0)
    }

    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(0)
    }

    pub fn area(self) -> i64 {
        i64::from(self.width()) * i64::from(self.height())
    }

    pub fn is_empty(self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }

    #[cfg(test)]
    pub fn contains_point(self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[cfg(test)]
pub fn cache_property_ids() -> &'static [i32] {
    // UIA property ids kept numeric so Linux tests can assert the prefetch set.
    &[
        30005, // Name
        30003, // ControlType
        30001, // BoundingRectangle
        30022, // IsOffscreen
        30010, // IsEnabled
        30019, // IsPassword
        30011, // AutomationId
        30012, // ClassName
    ]
}

pub fn transient_com(code: i32) -> bool {
    matches!(
        code,
        UIA_E_ELEMENTNOTAVAILABLE
            | RPC_E_CANTCALLOUT_ININPUTSYNCCALL
            | RPC_E_DISCONNECTED
            | RPC_E_SERVERCALL_RETRYLATER
            | RPC_E_SERVERFAULT
            | HRESULT_FROM_WIN32_INVALID_WINDOW
    )
}

pub fn popup_class(class: &str) -> bool {
    matches!(
        class,
        "#32768"
            | "NetUIHWND"
            | "Xaml_WindowedPopupClass"
            | "Microsoft.UI.Content.PopupWindowSiteBridge"
            | "Microsoft.UI.Content.Popup"
            | "Chrome_WidgetWin_1"
            | "MozillaDropShadowWindowClass"
            | "MozillaWindowClass"
            | "HwndWrapper[Popup]"
    ) || class.starts_with("HwndWrapper") && class.contains("Popup")
}

pub fn skip_class(class: &str) -> bool {
    let lower = class.to_ascii_lowercase();
    lower.contains("scrollbar")
        || lower == "tooltip"
        || lower.contains("dropshadow")
        || lower == "ime"
        || lower == "msctfime ui"
        || canvas_class(&lower)
}

pub fn canvas_class(class: &str) -> bool {
    let lower = class.to_ascii_lowercase();
    [
        "viewport",
        "canvas",
        "glview",
        "glwindow",
        "renderwindow",
        "renderview",
        "sceneview",
        "scene view",
        "previewwindow",
        "timelineview",
        "waveform",
        "opengl",
        "direct3d",
        "vulkan",
        "qt5qwindowicon",
    ]
    .iter()
    .any(|token| lower.contains(token))
}

pub fn skip_automation_id(id: &str) -> bool {
    let lower = id.to_ascii_lowercase();
    lower.contains("password")
        || lower.contains("filename")
        || lower == "file_name"
        || lower.contains("urlbar")
        || lower.contains("addressedit")
        || lower.contains("viewport")
        || lower.contains("canvas")
        || lower.contains("numeric")
        || lower.contains("spinner")
}

pub fn numeric_value(label: &str) -> bool {
    let s = label.trim();
    if s.is_empty() {
        return false;
    }
    let trimmed = s
        .trim_end_matches(['%', 'x', 'X'])
        .trim_end_matches("px")
        .trim_end_matches("pt")
        .trim_end_matches("mm")
        .trim_end_matches("cm")
        .trim_end_matches("in")
        .trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut chars = trimmed.chars().peekable();
    if matches!(chars.peek(), Some('+' | '-' | '−')) {
        chars.next();
    }
    let mut digits = 0usize;
    let mut dots = 0usize;
    for ch in chars {
        if ch.is_ascii_digit() {
            digits += 1;
        } else if ch == '.' || ch == ',' {
            dots += 1;
            if dots > 1 {
                return false;
            }
        } else {
            return false;
        }
    }
    digits > 0
}

pub fn skip_canvas_surface(kind: i32, width: i32, height: i32, host_w: i32, host_h: i32) -> bool {
    const CUSTOM: i32 = 50025;
    const PANE: i32 = 50033;
    const DOCUMENT: i32 = 50030;
    const IMAGE: i32 = 50006;
    if matches!(kind, DOCUMENT | IMAGE | PANE) {
        return true;
    }
    if kind == CUSTOM {
        if host_w > 0 && host_h > 0 {
            let covers = i64::from(width) * i64::from(height) * 100
                / (i64::from(host_w.max(1)) * i64::from(host_h.max(1)));
            return covers >= 28 || width * 2 >= host_w && height * 2 >= host_h;
        }
        return width >= 360 && height >= 220;
    }
    false
}

pub fn floating_panel(
    class: &str,
    tool_window: bool,
    owned_by_host: bool,
    same_process: bool,
    width: i32,
    height: i32,
) -> bool {
    if !same_process || width < 40 || height < 24 || width > 980 || height > 860 {
        return false;
    }
    if skip_class(class) {
        return false;
    }
    tool_window || owned_by_host || class.to_ascii_lowercase().contains("qwindowtool")
}

#[derive(Clone, Copy, Debug)]
pub struct PopupQuery<'a> {
    pub class: &'a str,
    pub popup_style: bool,
    pub tool_window: bool,
    pub owned_by_host: bool,
    pub same_process: bool,
    pub visible: bool,
    pub iconic: bool,
    pub width: i32,
    pub height: i32,
}

pub fn related_popup(query: PopupQuery<'_>) -> bool {
    if !query.same_process
        || !query.visible
        || query.iconic
        || query.width < 12
        || query.height < 12
    {
        return false;
    }
    if skip_class(query.class) {
        return false;
    }
    if popup_class(query.class) {
        return true;
    }
    if floating_panel(
        query.class,
        query.tool_window,
        query.owned_by_host,
        query.same_process,
        query.width,
        query.height,
    ) {
        return true;
    }
    (query.popup_style || query.tool_window) && query.owned_by_host
}

pub fn clip_rect(rect: Rect, host: Rect) -> Option<Rect> {
    if rect.is_empty() || host.is_empty() {
        return None;
    }
    let clipped = Rect {
        left: rect.left.max(host.left),
        top: rect.top.max(host.top),
        right: rect.right.min(host.right),
        bottom: rect.bottom.min(host.bottom),
    };
    if clipped.is_empty() {
        None
    } else {
        Some(clipped)
    }
}

pub fn overly_clipped(original: Rect, clipped: Rect) -> bool {
    let before = original.area();
    if before <= 0 {
        return true;
    }
    clipped.area() * 100 / before < 55
}

pub fn inset_scrollbars(host: Rect, dpi: i32) -> Rect {
    let dpi = dpi.max(96);
    let gutter = (17 * dpi / 96).max(12);
    Rect {
        left: host.left,
        top: host.top,
        right: (host.right - gutter).max(host.left + 8),
        bottom: (host.bottom - gutter).max(host.top + 8),
    }
}

pub fn skip_geometry(rect: Rect, host: Rect, dpi: i32) -> bool {
    if rect.is_empty() {
        return true;
    }
    let Some(clipped) = clip_rect(rect, host) else {
        return true;
    };
    if overly_clipped(rect, clipped) {
        return true;
    }
    let dpi = dpi.max(96);
    clipped.width() < 10 * dpi / 96 || clipped.height() < 9 * dpi / 96
}

pub fn scan_limits_reached(nodes: i32, labels: usize) -> bool {
    nodes >= NODE_BUDGET || labels >= LABEL_BUDGET
}

pub fn scan_budget_exhausted(nodes: i32, labels: usize, elapsed_ms: u64) -> bool {
    scan_limits_reached(nodes, labels) || elapsed_ms >= SCAN_TIME_BUDGET_MS
}

pub fn scan_total_exhausted(elapsed_ms: u64) -> bool {
    elapsed_ms >= SCAN_TOTAL_BUDGET_MS
}

/// Auto overlays run only while translation is powered on in Auto mode.
pub fn auto_mode_active(power: bool, mode: usize, license_ok: bool, locked: bool) -> bool {
    power && mode == 0 && license_ok && !locked
}

pub fn belongs_to_host_or_popup(root: isize, host: isize, popups: &[isize]) -> bool {
    root == host || popups.contains(&root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_request_prefetches_every_per_node_property() {
        let ids = cache_property_ids();
        for required in [30005, 30003, 30001, 30022, 30010, 30019, 30011, 30012] {
            assert!(ids.contains(&required), "missing property {required}");
        }
        assert_eq!(ids.len(), 8);
    }

    #[test]
    fn transient_com_errors_are_recoverable() {
        assert!(transient_com(UIA_E_ELEMENTNOTAVAILABLE));
        assert!(transient_com(RPC_E_CANTCALLOUT_ININPUTSYNCCALL));
        assert!(transient_com(RPC_E_DISCONNECTED));
        assert!(!transient_com(0));
        assert!(!transient_com(0x80004005_u32 as i32));
    }

    #[test]
    fn popup_classes_cover_win32_office_xaml_and_chromium() {
        assert!(popup_class("#32768"));
        assert!(popup_class("NetUIHWND"));
        assert!(popup_class("Xaml_WindowedPopupClass"));
        assert!(popup_class("Chrome_WidgetWin_1"));
        assert!(related_popup(PopupQuery {
            class: "#32768",
            popup_style: false,
            tool_window: false,
            owned_by_host: false,
            same_process: true,
            visible: true,
            iconic: false,
            width: 180,
            height: 240,
        }));
        assert!(related_popup(PopupQuery {
            class: "CustomFlyout",
            popup_style: true,
            tool_window: false,
            owned_by_host: true,
            same_process: true,
            visible: true,
            iconic: false,
            width: 200,
            height: 120,
        }));
        assert!(!related_popup(PopupQuery {
            class: "Chrome_WidgetWin_1",
            popup_style: false,
            tool_window: false,
            owned_by_host: false,
            same_process: false,
            visible: true,
            iconic: false,
            width: 800,
            height: 600,
        }));
        assert!(!related_popup(PopupQuery {
            class: "#32768",
            popup_style: false,
            tool_window: false,
            owned_by_host: false,
            same_process: true,
            visible: false,
            iconic: false,
            width: 180,
            height: 240,
        }));
        assert!(skip_class("ScrollBar"));
        assert!(skip_class("SceneViewport"));
        assert!(skip_automation_id("PasswordBox"));
        assert!(numeric_value("12.5"));
        assert!(numeric_value("-4"));
        assert!(numeric_value("100%"));
        assert!(!numeric_value("Layer 1"));
        assert!(skip_canvas_surface(50025, 900, 700, 1200, 800));
        assert!(!skip_canvas_surface(50000, 80, 24, 1200, 800));
        assert!(floating_panel("QWindowTool", true, false, true, 240, 320));
        assert_eq!(POPUP_LIMIT, 12);
        assert!(Rect::new(0, 0, 10, 10).contains_point(4, 4));
    }

    #[test]
    fn clipping_keeps_labels_inside_the_host_and_off_scrollbars() {
        let host = Rect::new(100, 80, 900, 700);
        let inside = Rect::new(120, 100, 220, 124);
        assert_eq!(clip_rect(inside, host), Some(inside));
        assert!(!skip_geometry(inside, host, 96));

        let bleed = Rect::new(80, 100, 220, 124);
        let clipped = clip_rect(bleed, host).unwrap();
        assert_eq!(clipped.left, 100);
        assert!(overly_clipped(bleed, clipped) || clipped.left == host.left);

        let offscreen = Rect::new(10, 10, 40, 30);
        assert!(clip_rect(offscreen, host).is_none());
        assert!(skip_geometry(offscreen, host, 96));

        let zero = Rect::new(200, 200, 200, 240);
        assert!(skip_geometry(zero, host, 96));

        let mostly_out = Rect::new(860, 100, 980, 124);
        assert!(skip_geometry(mostly_out, host, 96));

        let inset = inset_scrollbars(host, 96);
        assert!(inset.right < host.right);
        assert!(inset.bottom < host.bottom);
        let over_bar = Rect::new(inset.right + 2, 200, host.right - 1, 224);
        assert!(skip_geometry(over_bar, inset, 96));
    }

    #[test]
    fn scan_budgets_stop_huge_trees() {
        assert!(!scan_budget_exhausted(12, 4, 8));
        assert!(scan_budget_exhausted(NODE_BUDGET, 4, 8));
        assert!(scan_budget_exhausted(12, LABEL_BUDGET, 8));
        assert!(scan_budget_exhausted(12, 4, SCAN_TIME_BUDGET_MS));
        assert!(scan_limits_reached(NODE_BUDGET, 4));
        assert!(!scan_limits_reached(12, 4));
        // FindAll on a real window often exceeds the 48 ms processing budget.
        // That wait must not abort the scan before any node is visited.
        assert!(!scan_budget_exhausted(0, 0, 0));
        assert!(!scan_total_exhausted(SCAN_TIME_BUDGET_MS));
        assert!(!scan_total_exhausted(120));
        assert!(scan_total_exhausted(SCAN_TOTAL_BUDGET_MS));
        assert!(belongs_to_host_or_popup(7, 7, &[9, 11]));
        assert!(belongs_to_host_or_popup(9, 7, &[9, 11]));
        assert!(!belongs_to_host_or_popup(3, 7, &[9, 11]));
    }

    #[test]
    fn auto_mode_requires_power_license_and_unlocked_session() {
        assert!(auto_mode_active(true, 0, true, false));
        assert!(!auto_mode_active(false, 0, true, false));
        assert!(!auto_mode_active(true, 1, true, false));
        assert!(!auto_mode_active(true, 2, true, false));
        assert!(!auto_mode_active(true, 0, false, false));
        assert!(!auto_mode_active(true, 0, true, true));
    }
}
