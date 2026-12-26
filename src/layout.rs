use resvg::{tiny_skia as sk, usvg};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

pub fn fingerprint(value: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}
#[derive(Default)]
pub struct Tiles(HashMap<u64, Option<Arc<sk::Pixmap>>>);
impl Tiles {
    pub fn get(
        &mut self,
        key: u64,
        make: impl FnOnce() -> Option<sk::Pixmap>,
    ) -> Option<Arc<sk::Pixmap>> {
        if self.0.len() >= 450 {
            self.0.clear();
        }
        self.0
            .entry(key)
            .or_insert_with(|| make().map(Arc::new))
            .clone()
    }
}
#[cfg_attr(not(test), allow(dead_code))]
fn rgb(p: &[u8; 4]) -> [u8; 3] {
    [p[2], p[1], p[0]]
}
#[cfg_attr(not(test), allow(dead_code))]
fn pixels(data: &[u8]) -> &[[u8; 4]] {
    data.as_chunks::<4>().0
}
fn delta(a: [u8; 3], b: [u8; 3]) -> usize {
    a.iter().zip(b).map(|(x, y)| x.abs_diff(y) as usize).sum()
}
#[cfg_attr(not(test), allow(dead_code))]
fn text_tree(text: &str, weight: u16, fill: &str, opt: &usvg::Options) -> Option<usvg::Tree> {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="2500" height="80"><text x="2" y="50" font-family="Segoe UI, Inter, Arial, DejaVu Sans" font-weight="{weight}" font-size="36" fill="{fill}">{text}</text></svg>"##
    );
    usvg::Tree::from_str(&svg, opt).ok()
}
#[cfg_attr(not(test), allow(dead_code))]
pub fn tile(
    data: &[u8],
    w: usize,
    h: usize,
    text: &str,
    dpi: i32,
    opt: &usvg::Options,
) -> Option<sk::Pixmap> {
    if w < 10 || h < 9 || data.len() != 4 * w * h {
        return None;
    }
    let mut colors = HashMap::new();
    for p in pixels(data).iter().step_by(3) {
        *colors.entry(rgb(p)).or_insert(0usize) += 1;
    }
    let (bg, count) = colors.into_iter().max_by_key(|&(c, n)| (n, c))?;
    if count * 7 < w * h {
        return None;
    }
    let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
    let mut ink = Vec::new();
    let mut chromatic = 0;
    for (i, p) in pixels(data).iter().enumerate() {
        let (x, y) = (i % w, i / w);
        let c = rgb(p);
        let d = delta(c, bg);
        if d < 95 || y == 0 || y + 1 == h {
            continue;
        }
        if c.iter().max()? - c.iter().min()? > 95 && delta(bg, [bg[0]; 3]) < 40 && d > 370 {
            chromatic += 1;
        }
        l = l.min(x);
        r = r.max(x + 1);
        t = t.min(y);
        b = b.max(y + 1);
        ink.push((d, c));
    }
    if chromatic * 5 > ink.len() || ink.len() < 10 || b - t < 5 || r - l < 4 || l == 0 || r == w {
        return None;
    }
    let n = ink.len();
    let (contrast, fg) = *ink.select_nth_unstable(n * 94 / 100).1;
    if contrast < 160 {
        return None;
    }
    let weight = if ink.iter().filter(|x| x.0 * 2 > contrast).count() * 100 > 34 * (r - l) * (b - t)
    {
        700
    } else {
        400
    };
    let [red, green, blue] = fg;
    let fill = format!("#{red:02x}{green:02x}{blue:02x}");
    let tree = text_tree(text, weight, &fill, opt)?;
    let bb = tree.root().abs_bounding_box();
    if bb.width() <= 0. || bb.height() <= 0. {
        return None;
    }
    let d = dpi as f32 / 96.;
    let gap = (2. * d).ceil();
    let scale = (((b - t) as f32 + 1.) / bb.height())
        .min((w as f32 - 2. * gap) / bb.width())
        .min((h - 2) as f32 / bb.height())
        .min(19. * d / 36.);
    if scale * 36. < 8. * d {
        return None;
    }
    let tw = bb.width() * scale;
    let x = (((l + r) as f32 - tw) * 0.5)
        .max(gap)
        .min(w as f32 - gap - tw);
    let y = (((t + b) as f32 - bb.height() * scale) * 0.5).round();
    let mut pix = sk::Pixmap::new(w as u32, h as u32)?;
    let mut paint = sk::Paint::default();
    paint.set_color_rgba8(bg[0], bg[1], bg[2], 255);
    pix.fill_rect(
        sk::Rect::from_xywh(
            (l - 1) as f32,
            (t - 1) as f32,
            (r - l + 2) as f32,
            (b - t + 2) as f32,
        )?,
        &paint,
        sk::Transform::identity(),
        None,
    );
    resvg::render(
        &tree,
        sk::Transform::from_row(scale, 0., 0., scale, x - bb.x() * scale, y - bb.y() * scale),
        &mut pix.as_mut(),
    );
    Some(pix)
}
// Keep a confirmed label readable even if GDI returned a flat or clipped surface.
#[cfg_attr(not(test), allow(dead_code))]
pub fn readable(
    data: &[u8],
    w: usize,
    h: usize,
    text: &str,
    dpi: i32,
    opt: &usvg::Options,
) -> Option<sk::Pixmap> {
    if let Some(pic) = tile(data, w, h, text, dpi, opt) {
        return Some(pic);
    }
    if w < 10 || h < 9 || text.is_empty() {
        return None;
    }
    let mut samples: Vec<_> = data
        .as_chunks::<4>()
        .0
        .iter()
        .step_by((w * h / 51).max(1))
        .map(rgb)
        .collect();
    samples.sort_by_key(|[r, g, b]| 3 * usize::from(*r) + 6 * usize::from(*g) + usize::from(*b));
    let [r, g, b] = samples
        .get(samples.len() / 2)
        .copied()
        .unwrap_or([35, 50, 67]);
    let fg = if 3 * u32::from(r) + 6 * u32::from(g) + u32::from(b) > 1350 {
        "#131820"
    } else {
        "#ffffff"
    };
    let tree = text_tree(text, 400, fg, opt)?;
    let bb = tree.root().abs_bounding_box();
    if bb.width() <= 0. || bb.height() <= 0. {
        return None;
    }
    let d = dpi as f32 / 96.;
    let scale = ((w - 4) as f32 / bb.width())
        .min((h - 2) as f32 / bb.height())
        .min(15. * d / 36.);
    if scale * 36. < 8. * d {
        return None;
    }
    let mut pix = sk::Pixmap::new(w as u32, h as u32)?;
    pix.fill(sk::Color::from_rgba8(r, g, b, 255));
    let x = (w as f32 - bb.width() * scale) / 2. - bb.x() * scale;
    let y = (h as f32 - bb.height() * scale) / 2. - bb.y() * scale;
    resvg::render(
        &tree,
        sk::Transform::from_row(scale, 0., 0., scale, x, y),
        &mut pix.as_mut(),
    );
    Some(pix)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Align {
    Left = 0,
    Center = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Sidebar,
    Tab,
    Button,
    Caption,
    Header,
    Heading,
    Menu,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub align: Align,
    pub font_px: i32,
    pub weight: u16,
    pub pad_left: i32,
}

pub fn luma(color: [u8; 3]) -> u32 {
    3 * u32::from(color[0]) + 6 * u32::from(color[1]) + u32::from(color[2])
}

pub fn contrast_ink(bg: [u8; 3]) -> [u8; 3] {
    if luma(bg) >= 1400 {
        [27, 27, 27]
    } else {
        [255, 255, 255]
    }
}

fn pixel_at(data: &[u8], w: usize, x: usize, y: usize) -> Option<[u8; 3]> {
    let i = (y * w + x).checked_mul(4)?;
    let p = data.get(i..i + 4)?;
    Some([p[2], p[1], p[0]])
}

fn push_sample(samples: &mut Vec<[u8; 3]>, color: [u8; 3]) {
    samples.push(color);
}

/// Sample the host surface around a control. Edge pixels dominate so glyphs
/// and icons in the interior do not pull the background toward the text color.
pub fn sample_background(
    data: &[u8],
    frame_w: usize,
    frame_h: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> [u8; 3] {
    if frame_w == 0 || frame_h == 0 || data.len() != 4 * frame_w * frame_h || w <= 0 || h <= 0 {
        return [243, 243, 243];
    }
    let mut samples = Vec::with_capacity(64);
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).clamp(0, frame_w as i32) as usize;
    let y1 = (y + h).clamp(0, frame_h as i32) as usize;
    if x1 <= x0 || y1 <= y0 {
        return [243, 243, 243];
    }
    let step_x = ((x1 - x0) / 12).max(1);
    let step_y = ((y1 - y0) / 8).max(1);
    for px in (x0..x1).step_by(step_x) {
        if let Some(c) = pixel_at(data, frame_w, px, y0) {
            push_sample(&mut samples, c);
        }
        if y1 - 1 != y0 {
            if let Some(c) = pixel_at(data, frame_w, px, y1 - 1) {
                push_sample(&mut samples, c);
            }
        }
    }
    for py in (y0..y1).step_by(step_y) {
        if let Some(c) = pixel_at(data, frame_w, x0, py) {
            push_sample(&mut samples, c);
        }
        if x1 - 1 != x0 {
            if let Some(c) = pixel_at(data, frame_w, x1 - 1, py) {
                push_sample(&mut samples, c);
            }
        }
    }
    // One-pixel halo outside the control, when the frame still contains it.
    if x0 > 0 {
        if let Some(c) = pixel_at(data, frame_w, x0 - 1, (y0 + y1) / 2) {
            push_sample(&mut samples, c);
        }
    }
    if x1 < frame_w {
        if let Some(c) = pixel_at(data, frame_w, x1, (y0 + y1) / 2) {
            push_sample(&mut samples, c);
        }
    }
    if y0 > 0 {
        if let Some(c) = pixel_at(data, frame_w, (x0 + x1) / 2, y0 - 1) {
            push_sample(&mut samples, c);
        }
    }
    if y1 < frame_h {
        if let Some(c) = pixel_at(data, frame_w, (x0 + x1) / 2, y1) {
            push_sample(&mut samples, c);
        }
    }
    if samples.is_empty() {
        return [243, 243, 243];
    }
    let mut buckets = HashMap::<[u8; 3], (usize, [u32; 3])>::new();
    for color in samples {
        let key = [color[0] & !3, color[1] & !3, color[2] & !3];
        let slot = buckets.entry(key).or_insert((0, [0, 0, 0]));
        slot.0 += 1;
        slot.1[0] += u32::from(color[0]);
        slot.1[1] += u32::from(color[1]);
        slot.1[2] += u32::from(color[2]);
    }
    let (_, (count, sum)) = buckets
        .into_iter()
        .max_by_key(|&(key, (n, _))| (n, key))
        .unwrap();
    [
        (sum[0] / count as u32) as u8,
        (sum[1] / count as u32) as u8,
        (sum[2] / count as u32) as u8,
    ]
}

pub fn leading_icon_width(data: &[u8], w: usize, h: usize, bg: [u8; 3]) -> usize {
    if w < 36 || h < 10 || data.len() != 4 * w * h {
        return 0;
    }
    let limit = (w / 3).clamp(12, 40);
    let mut last_ink = 0usize;
    let mut ink_cols = 0usize;
    for x in 2..limit {
        let mut ink = 0usize;
        for y in 2..h.saturating_sub(2) {
            if let Some(c) = pixel_at(data, w, x, y) {
                if delta(c, bg) > 48 {
                    ink += 1;
                }
            }
        }
        if ink * 5 > h {
            last_ink = x;
            ink_cols += 1;
        } else if last_ink > 0 && x > last_ink + 2 {
            break;
        }
    }
    if ink_cols >= 3 && last_ink >= 8 {
        (last_ink + 6).min(w.saturating_sub(16))
    } else {
        0
    }
}

pub fn crop(
    data: &[u8],
    frame_w: usize,
    frame_h: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Option<Vec<u8>> {
    if w <= 0 || h <= 0 || frame_w == 0 || data.len() != 4 * frame_w * frame_h {
        return None;
    }
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).clamp(0, frame_w as i32) as usize;
    let y1 = (y + h).clamp(0, frame_h as i32) as usize;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let cw = x1 - x0;
    let ch = y1 - y0;
    let mut out = vec![0u8; cw * ch * 4];
    for row in 0..ch {
        let src = ((y0 + row) * frame_w + x0) * 4;
        let dst = row * cw * 4;
        out[dst..dst + cw * 4].copy_from_slice(&data[src..src + cw * 4]);
    }
    Some(out)
}

pub fn frames_equal(previous: &[u64], next: &[u64]) -> bool {
    previous == next
}

/// Neutral fill used when Auto cannot sample the host window.
pub fn fallback_background() -> [u8; 3] {
    [243, 243, 243]
}

pub fn solid_tile(width: i32, height: i32, bg: [u8; 3]) -> Vec<u8> {
    let w = width.max(0) as usize;
    let h = height.max(0) as usize;
    let mut out = vec![0u8; w.saturating_mul(h).saturating_mul(4)];
    for px in out.as_chunks_mut::<4>().0 {
        px[0] = bg[2];
        px[1] = bg[1];
        px[2] = bg[0];
        px[3] = 255;
    }
    out
}

fn dpi_px(value: i32, dpi: i32) -> i32 {
    (value * dpi.max(96) / 96).max(1)
}

pub const KIND_BUTTON: i32 = 50000;
pub const KIND_COMBOBOX: i32 = 50003;
pub const KIND_EDIT: i32 = 50004;
pub const KIND_MENU_ITEM: i32 = 50011;
pub const KIND_SPINNER: i32 = 50016;
pub const KIND_TEXT: i32 = 50020;
pub const KIND_DOCUMENT: i32 = 50030;
pub const KIND_SPLIT_BUTTON: i32 = 50031;

pub fn value_control(kind: i32) -> bool {
    matches!(
        kind,
        KIND_COMBOBOX | KIND_EDIT | KIND_SPINNER | KIND_DOCUMENT
    )
}

pub fn estimated_label_width(text: &str, font_px: i32) -> i32 {
    let chars = text.chars().count() as i32;
    chars * font_px.max(1) / 2 + 8
}

pub fn icon_only(kind: i32, width: i32, height: i32, _english: &str, dpi: i32) -> bool {
    if !matches!(kind, KIND_BUTTON | KIND_SPLIT_BUTTON | KIND_MENU_ITEM) {
        return false;
    }
    let dpi = dpi.max(96);
    let w = width * 96 / dpi;
    let h = height * 96 / dpi;
    if w <= 36 && h <= 36 {
        return true;
    }
    // A long accessibility name is not evidence that a control is icon-only.
    w <= 52 && h <= 44 && (w - h).abs() <= 20
}

pub fn skip_overlay(kind: i32, width: i32, height: i32, english: &str, dpi: i32) -> bool {
    value_control(kind)
        || icon_only(kind, width, height, english, dpi)
        || crate::uia::numeric_value(english)
        || crate::uia::skip_canvas_surface(kind, width, height, 0, 0)
}

pub fn text_band(
    kind: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    dpi: i32,
) -> (i32, i32, i32, i32) {
    let dpi = dpi.max(96);
    let width = right - left;
    let height = bottom - top;
    if matches!(kind, KIND_BUTTON | KIND_SPLIT_BUTTON)
        && height > dpi_px(48, dpi)
        && height * 2 >= width
    {
        // Keep both lines under a large ribbon icon within the same overlay.
        let band = dpi_px(34, dpi).min(height / 2);
        (left, (bottom - band).max(top), right, bottom)
    } else {
        (left, top, right, bottom)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayHit {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub kind: i32,
    pub text: String,
}

fn hit_area(hit: &OverlayHit) -> i32 {
    (hit.right - hit.left).max(0) * (hit.bottom - hit.top).max(0)
}

fn overlap_area(a: &OverlayHit, b: &OverlayHit) -> i32 {
    let w = (a.right.min(b.right) - a.left.max(b.left)).max(0);
    let h = (a.bottom.min(b.bottom) - a.top.max(b.top)).max(0);
    w * h
}

fn text_like(hit: &OverlayHit) -> i32 {
    let w = hit.right - hit.left;
    let h = (hit.bottom - hit.top).max(1);
    let mut score = w * 4 - h;
    if w >= h {
        score += 40;
    }
    if hit.kind == KIND_SPLIT_BUTTON {
        score -= 20;
    }
    score
}

pub fn dedupe_hits(mut hits: Vec<OverlayHit>) -> Vec<OverlayHit> {
    hits.sort_by_key(|hit| std::cmp::Reverse(text_like(hit)));
    let mut kept: Vec<OverlayHit> = vec![];
    for hit in hits {
        let dominated = kept.iter().any(|other| {
            let overlap = overlap_area(&hit, other);
            let smaller = hit_area(&hit).min(hit_area(other)).max(1);
            if overlap > 0 && overlap * 100 / smaller >= 35 {
                return true;
            }
            if hit.text != other.text {
                return false;
            }
            let horiz = (hit.right.min(other.right) - hit.left.max(other.left)).max(0);
            let min_w = (hit.right - hit.left).min(other.right - other.left).max(1);
            let stacked = hit.bottom <= other.top + 6 || other.bottom <= hit.top + 6;
            horiz * 100 / min_w >= 60 && stacked
        });
        if !dominated {
            kept.push(hit);
        }
    }
    kept
}

pub fn same_row(a_top: i32, a_bottom: i32, b_top: i32, b_bottom: i32) -> bool {
    let mid_a = (a_top + a_bottom) / 2;
    let mid_b = (b_top + b_bottom) / 2;
    (mid_a - mid_b).abs() <= 10
}

pub fn row_font_px(widths_and_text: &[(i32, &str)], dpi: i32) -> i32 {
    let dpi = dpi.max(96);
    for size in [12, 11, 10] {
        let px = dpi_px(size, dpi);
        if widths_and_text
            .iter()
            .all(|(width, text)| estimated_label_width(text, px) <= *width)
        {
            return px;
        }
    }
    dpi_px(10, dpi)
}

pub fn role_for(kind: i32, width: i32, height: i32, left: i32, window_width: i32) -> Role {
    // UIA control type ids used by the Windows host. Kept numeric so Linux tests
    // can exercise placement without the windows crate.
    const TAB_ITEM: i32 = 50019;
    const HEADER_ITEM: i32 = 50035;
    const LIST_ITEM: i32 = 50007;
    const TREE_ITEM: i32 = 50024;
    let sidebar_band = window_width > 0 && left < window_width / 3;
    match kind {
        TAB_ITEM => Role::Tab,
        HEADER_ITEM | 50034 => Role::Header,
        KIND_MENU_ITEM => Role::Menu,
        LIST_ITEM | TREE_ITEM if sidebar_band || width >= 120 => Role::Sidebar,
        LIST_ITEM | TREE_ITEM => Role::List,
        KIND_TEXT if height >= 36 => Role::Heading,
        KIND_TEXT => Role::Header,
        KIND_BUTTON | KIND_SPLIT_BUTTON if sidebar_band && width >= 110 && height <= 56 => {
            Role::Sidebar
        }
        _ => Role::Button,
    }
}

pub fn place(
    role: Role,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    dpi: i32,
    icon_width: i32,
) -> Option<Placement> {
    let dpi = dpi.max(96);
    let inset = if role == Role::Caption {
        0
    } else {
        dpi_px(2, dpi)
    };
    let mut l = left + inset;
    let mut t = top + inset;
    let mut r = right - inset;
    let mut b = bottom - inset;
    if r - l < 10 || b - t < 9 {
        return None;
    }
    let height = b - t;
    let (align, weight, pad_left, font_unscaled) = match role {
        Role::Heading => {
            let font = ((height * 96 / dpi) * 55 / 100).clamp(18, 28);
            (Align::Left, 600, dpi_px(2, dpi), font)
        }
        Role::Header => (Align::Left, 600, dpi_px(4, dpi), 12),
        Role::Tab => (Align::Center, 600, dpi_px(4, dpi), 12),
        Role::Button => (Align::Center, 400, dpi_px(4, dpi), 12),
        Role::Caption => (Align::Center, 400, 1, 12),
        Role::Menu | Role::List | Role::Sidebar => {
            let icon = icon_width.max(0);
            if icon > 0 {
                l += icon;
            }
            (Align::Left, 400, dpi_px(8, dpi), 12)
        }
    };
    if r - l < 10 {
        return None;
    }
    // Keep a compact overlay for headers so the rest of a wide column stays native.
    if role == Role::Header {
        let max_w = dpi_px(320, dpi);
        if r - l > max_w {
            r = l + max_w;
        }
        let mid = (top + bottom) / 2;
        let half = dpi_px(11, dpi);
        t = (mid - half).max(top + inset);
        b = (mid + half).min(bottom - inset);
    }
    if role == Role::Heading {
        // Cover the original heading glyphs instead of a thin caption strip.
        t = top + inset;
        b = bottom - inset;
    } else if matches!(role, Role::Button | Role::List) && (bottom - top) > dpi_px(52, dpi) {
        // Template cards keep the caption on the bottom edge.
        b = bottom - inset;
        t = (b - dpi_px(26, dpi)).max(top + inset);
    } else if !matches!(role, Role::Header | Role::Caption) && height > dpi_px(28, dpi) {
        let mid = (t + b) / 2;
        let half = dpi_px(12, dpi).min((b - t) / 2);
        t = mid - half;
        b = mid + half;
    }
    Some(Placement {
        left: l,
        top: t,
        right: r,
        bottom: b,
        align,
        font_px: dpi_px(font_unscaled, dpi),
        weight,
        pad_left,
    })
}

fn text_tree_sized(
    text: &str,
    weight: u16,
    fill: &str,
    size: f32,
    opt: &usvg::Options,
) -> Option<usvg::Tree> {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="2500" height="120"><text x="2" y="{}" font-family="Segoe UI, Inter, Arial, DejaVu Sans" font-weight="{weight}" font-size="{size}" fill="{fill}">{text}</text></svg>"##,
        size + 8.
    );
    usvg::Tree::from_str(&svg, opt).ok()
}

/// Opaque, native-looking label: sampled host background, high-contrast Segoe UI,
/// no border or drop shadow.
pub fn seamless(
    w: usize,
    h: usize,
    text: &str,
    bg: [u8; 3],
    placed: Placement,
    opt: &usvg::Options,
) -> Option<sk::Pixmap> {
    if w < 10 || h < 9 || text.is_empty() {
        return None;
    }
    let ink = contrast_ink(bg);
    let fill = format!("#{:02x}{:02x}{:02x}", ink[0], ink[1], ink[2]);
    let size = placed.font_px.max(9) as f32;
    let pad = if placed.align == Align::Center {
        1.
    } else {
        placed.pad_left.min(w as i32 / 10).max(1) as f32
    };
    let available = w as f32 - pad - 1.;
    let shape = |line: &str| text_tree_sized(line, placed.weight, &fill, size, opt);
    let whole = shape(text)?;
    let bounds = whole.root().abs_bounding_box();
    if bounds.width() <= 0. || bounds.height() <= 0. {
        return None;
    }
    let mut lines = vec![whole];
    let gap = (size * 0.16).max(1.);
    let mut widest = bounds.width();
    let mut block = bounds.height();

    // Measure the actual shaped Cyrillic glyphs. Balance two lines when the
    // control has room, retaining the same nominal font as the rest of its row.
    if widest > available && h as f32 >= size * 1.6 {
        let mut score = (available / widest).min((h as f32 - 1.) / block);
        let mid = text.len() / 2;
        let mut splits: Vec<_> = text.match_indices(' ').map(|(i, _)| i).collect();
        splits.sort_by_key(|i| i.abs_diff(mid));
        for point in splits.into_iter().take(3) {
            let (first, last) = text.split_at(point);
            let a = shape(first.trim())?;
            let b = shape(last.trim())?;
            let x = a.root().abs_bounding_box();
            let y = b.root().abs_bounding_box();
            let width = x.width().max(y.width());
            let height = x.height() + gap + y.height();
            let fit = (available / width).min((h as f32 - 1.) / height);
            if x.width() > 0. && y.width() > 0. && fit > score {
                widest = width;
                block = height;
                score = fit;
                lines = vec![a, b];
                if score >= 1. {
                    break;
                }
            }
        }
    }

    // Slightly tighten wide words before reducing height. Never spill into
    // neighboring controls or paint an empty rectangle over the host text.
    let sy = 1.0_f32
        .min((h as f32 - 1.) / block)
        .min(available / widest / 0.78);
    let sx = sy.min(available / widest);
    if sy * size < 7.5 {
        return None;
    }
    let mut pix = sk::Pixmap::new(w as u32, h as u32)?;
    pix.fill(sk::Color::from_rgba8(bg[0], bg[1], bg[2], 255));
    let mut top = (h as f32 - block * sy) / 2.;
    for tree in &lines {
        let bb = tree.root().abs_bounding_box();
        let x = match placed.align {
            Align::Left => pad,
            Align::Center => (w as f32 - bb.width() * sx) / 2.,
        } - bb.x() * sx;
        let y = top - bb.y() * sy;
        resvg::render(
            tree,
            sk::Transform::from_row(sx, 0., 0., sy, x, y),
            &mut pix.as_mut(),
        );
        top += (bb.height() + gap) * sy;
    }
    Some(pix)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(bg: u8, d: usize) -> (usize, usize, Vec<u8>) {
        let (w, h) = (80 * d, 22 * d);
        let mut buf = vec![bg; w * h * 4];
        for y in 5 * d..17 * d {
            for x in 20 * d..60 * d {
                if x % 5 < 2 {
                    let i = (y * w + x) * 4;
                    buf[i..i + 3].fill(255 - bg);
                }
            }
        }
        (w, h, buf)
    }
    #[test]
    fn fonts_are_available() {
        assert!(!crate::skin::fonts().fontdb.is_empty());
    }
    #[test]
    fn flat_capture_and_unavailable_dc() {
        let opt = crate::skin::fonts();
        for data in [vec![], vec![0; 80 * 22 * 4], vec![245; 80 * 22 * 4]] {
            let pix = readable(&data, 80, 22, "Нүүр", 96, &opt).unwrap();
            let bg = pix.data()[0];
            assert!(pix
                .data()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[0].abs_diff(bg) > 100));
        }
    }
    #[test]
    fn stable() {
        let mut c = Tiles::default();
        let key = fingerprint("Home");
        let p = c.get(key, || sk::Pixmap::new(2, 2)).unwrap();
        assert!(Arc::ptr_eq(&p, &c.get(key, || panic!()).unwrap()));
        assert_ne!(key, fingerprint("View"));
    }
    #[test]
    fn themes() {
        let opt = crate::skin::fonts();
        for bg in [36u8, 235] {
            for d in 1..=2 {
                let (w, h, buf) = fixture(bg, d);
                let pix = readable(&buf, w, h, "Нүүр", 96 * d as i32, &opt)
                    .expect("label should render on dark and light captures");
                assert!(pix
                    .data()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[0].abs_diff(bg) > 90));
                assert!(
                    tile(&buf, w, h, "Багтахгүй маш урт тайлбар", 96 * d as i32, &opt).is_none()
                );
                if let Some(fitted) = tile(&buf, w, h, "Нүүр", 96 * d as i32, &opt) {
                    assert_eq!(fitted.data()[3], 0);
                }
            }
        }
    }

    fn solid(w: usize, h: usize, bg: [u8; 3]) -> Vec<u8> {
        let mut buf = vec![0u8; w * h * 4];
        for p in buf.as_chunks_mut::<4>().0 {
            p[0] = bg[2];
            p[1] = bg[1];
            p[2] = bg[0];
            p[3] = 255;
        }
        buf
    }

    #[test]
    fn sample_edges_ignore_interior_text() {
        let (w, h) = (80usize, 24usize);
        let bg = [230u8, 230, 230];
        let mut buf = solid(w, h, bg);
        for y in 6..18 {
            for x in 20..60 {
                let i = (y * w + x) * 4;
                buf[i] = 20;
                buf[i + 1] = 20;
                buf[i + 2] = 20;
            }
        }
        let sampled = sample_background(&buf, w, h, 0, 0, w as i32, h as i32);
        assert!(sampled[0].abs_diff(bg[0]) < 8);
        assert!(sampled[1].abs_diff(bg[1]) < 8);
        let ink = contrast_ink(sampled);
        assert!(luma(ink) < 400);
        let dark = contrast_ink([32, 36, 40]);
        assert_eq!(dark, [255, 255, 255]);
        let tinted = sample_background(&solid(40, 16, [198, 214, 232]), 40, 16, 0, 0, 40, 16);
        assert!(tinted[2] > tinted[0]);
        assert_eq!(contrast_ink(tinted), [27, 27, 27]);
    }

    #[test]
    fn contrast_covers_light_gray_and_dark() {
        assert_eq!(contrast_ink([255, 255, 255]), [27, 27, 27]);
        assert_eq!(contrast_ink([243, 243, 243]), [27, 27, 27]);
        assert_eq!(contrast_ink([180, 180, 180]), [27, 27, 27]);
        assert_eq!(contrast_ink([45, 45, 48]), [255, 255, 255]);
        assert_eq!(contrast_ink([0, 99, 177]), [255, 255, 255]);
    }

    #[test]
    fn layout_sidebar_tabs_and_headings() {
        let sidebar = place(Role::Sidebar, 0, 40, 180, 80, 96, 0).unwrap();
        assert_eq!(sidebar.align, Align::Left);
        assert!(sidebar.left >= 2);
        assert!(sidebar.right <= 178);
        assert!(sidebar.font_px >= 12);
        let tab = place(Role::Tab, 200, 10, 280, 36, 96, 0).unwrap();
        assert_eq!(tab.align, Align::Center);
        let heading = place(Role::Heading, 220, 20, 420, 72, 96, 0).unwrap();
        assert!(heading.font_px >= 18);
        assert!(heading.bottom - heading.top > tab.bottom - tab.top);
        let header = place(Role::Header, 240, 120, 900, 148, 96, 0).unwrap();
        assert_eq!(header.align, Align::Left);
        assert!(header.right - header.left <= 320);
        let card = place(Role::Button, 240, 80, 380, 230, 96, 0).unwrap();
        assert!(card.top > 160);
        let icon = place(Role::Sidebar, 0, 40, 180, 80, 96, 28).unwrap();
        assert!(icon.left >= sidebar.left + 20);
        assert_eq!(role_for(50019, 70, 24, 200, 1200), Role::Tab);
        assert_eq!(role_for(50035, 640, 22, 240, 1200), Role::Header);
        assert_eq!(role_for(50000, 168, 40, 8, 1200), Role::Sidebar);
        assert_eq!(role_for(50020, 160, 48, 240, 1200), Role::Heading);
        assert_eq!(role_for(50000, 64, 66, 80, 1200), Role::Button);
        assert_eq!(role_for(50020, 160, 28, 240, 1200), Role::Header);
    }

    #[test]
    fn skip_value_controls_and_icon_only_buttons() {
        assert!(value_control(KIND_COMBOBOX));
        assert!(value_control(KIND_EDIT));
        assert!(value_control(KIND_SPINNER));
        assert!(value_control(KIND_DOCUMENT));
        assert!(!value_control(KIND_BUTTON));
        assert!(skip_overlay(KIND_COMBOBOX, 140, 22, "Font", 96));
        assert!(skip_overlay(KIND_EDIT, 80, 22, "Search", 96));
        assert!(icon_only(KIND_BUTTON, 22, 22, "Bold", 96));
        assert!(icon_only(KIND_BUTTON, 24, 22, "Italic", 96));
        assert!(icon_only(KIND_SPLIT_BUTTON, 28, 22, "Underline", 96));
        assert!(icon_only(KIND_BUTTON, 48, 40, "Paste", 96));
        assert!(!icon_only(KIND_BUTTON, 72, 22, "Copy", 96));
        assert!(!skip_overlay(KIND_BUTTON, 88, 22, "Format Painter", 96));
        assert!(!skip_overlay(50019, 54, 24, "Home", 96));
        assert!(skip_overlay(KIND_EDIT, 64, 22, "12.5", 96));
        assert!(skip_overlay(KIND_SPINNER, 48, 22, "100%", 96));
        assert!(skip_overlay(50025, 900, 640, "Canvas", 96));
        assert!(!skip_overlay(KIND_BUTTON, 96, 24, "Layers", 96));
    }

    #[test]
    fn dedupe_split_button_keeps_text_label() {
        let kept = dedupe_hits(vec![
            OverlayHit {
                left: 8,
                top: 40,
                right: 62,
                bottom: 108,
                kind: KIND_SPLIT_BUTTON,
                text: "Буулгах".into(),
            },
            OverlayHit {
                left: 10,
                top: 42,
                right: 60,
                bottom: 78,
                kind: KIND_BUTTON,
                text: "Буулгах".into(),
            },
            OverlayHit {
                left: 10,
                top: 84,
                right: 60,
                bottom: 106,
                kind: KIND_BUTTON,
                text: "Буулгах".into(),
            },
        ]);
        assert_eq!(kept.len(), 1);
        assert!(kept[0].right - kept[0].left >= kept[0].bottom - kept[0].top);
        let band = text_band(KIND_SPLIT_BUTTON, 8, 40, 62, 108, 96);
        assert_eq!(band.1, 74);
        assert_eq!(band.3, 108);
    }

    #[test]
    fn uniform_row_fonts_stay_readable() {
        let copy = place(Role::Button, 70, 40, 134, 106, 96, 0).unwrap();
        let cut = place(Role::Button, 140, 40, 210, 62, 96, 0).unwrap();
        assert_eq!(copy.font_px, 12);
        assert_eq!(cut.font_px, 12);
        assert_eq!(copy.font_px, cut.font_px);
        let home = place(Role::Tab, 40, 4, 96, 28, 96, 0).unwrap();
        let help = place(Role::Tab, 520, 4, 574, 28, 96, 0).unwrap();
        assert_eq!(home.font_px, 12);
        assert_eq!(help.font_px, 12);
        let row = row_font_px(&[(52, "Нүүр"), (50, "Тусламж"), (64, "Оруулах")], 96);
        assert!((10..=12).contains(&(row * 96 / 96)));
        assert!(row >= 10);
        assert!(same_row(4, 28, 6, 28));
        assert!(!icon_only(KIND_BUTTON, 94, 24, "Calculation Options", 96));
        let heading = place(Role::Heading, 220, 20, 420, 72, 96, 0).unwrap();
        assert!(heading.font_px >= 18);
        assert!(heading.font_px <= 28);
    }

    #[test]
    fn icon_width_and_crop_and_diff() {
        let (w, h) = (120usize, 32usize);
        let bg = [243u8, 243, 243];
        let mut buf = solid(w, h, bg);
        for y in 8..24 {
            for x in 8..24 {
                let i = (y * w + x) * 4;
                buf[i] = 40;
                buf[i + 1] = 90;
                buf[i + 2] = 180;
            }
        }
        assert!(leading_icon_width(&buf, w, h, bg) >= 20);
        assert_eq!(leading_icon_width(&solid(w, h, bg), w, h, bg), 0);
        let cropped = crop(&buf, w, h, 8, 8, 16, 16).unwrap();
        assert_eq!(cropped.len(), 16 * 16 * 4);
        assert!(frames_equal(&[1, 2, 3], &[1, 2, 3]));
        assert!(!frames_equal(&[1, 2, 3], &[1, 2, 4]));
        let fallback = fallback_background();
        let tile = solid_tile(80, 22, fallback);
        assert_eq!(tile.len(), 80 * 22 * 4);
        let placed = place(Role::Button, 0, 0, 80, 22, 96, 0).unwrap();
        let opt = crate::skin::fonts();
        assert!(seamless(80, 22, "Файл", fallback, placed, &opt).is_some());
        let start = std::time::Instant::now();
        for _ in 0..400 {
            let _ = sample_background(&buf, w, h, 0, 0, w as i32, h as i32);
        }
        assert!(start.elapsed().as_millis() < 250);
    }

    #[test]
    fn excel_formula_ribbon_fits_at_common_scales() {
        // Caption bounds at 150% display scale, including available white space.
        let captions = [
            ("File", 47, 22),
            ("Home", 65, 22),
            ("Insert", 82, 22),
            ("Draw", 63, 22),
            ("Page Layout", 122, 25),
            ("Formulas", 86, 22),
            ("Data", 56, 22),
            ("Review", 76, 22),
            ("View", 60, 22),
            ("Help", 55, 22),
            ("Share", 76, 22),
            ("Insert Function", 83, 43),
            ("AutoSum", 84, 20),
            ("Recently Used", 78, 44),
            ("Financial", 75, 21),
            ("Logical", 67, 24),
            ("Text", 48, 20),
            ("Date & Time", 70, 43),
            ("Lookup & Reference", 94, 45),
            ("Math & Trig", 80, 45),
            ("More Functions", 94, 44),
            ("Name Manager", 86, 48),
            ("Define Name", 148, 22),
            ("Use in Formula", 124, 20),
            ("Create from Selection", 154, 22),
            ("Trace Precedents", 147, 21),
            ("Trace Dependents", 158, 22),
            ("Remove Arrows", 138, 22),
            ("Show Formulas", 144, 22),
            ("Error Checking", 118, 22),
            ("Evaluate Formula", 133, 22),
            ("Watch Window", 84, 43),
            ("Calculation Options", 99, 48),
            ("Function Library", 132, 22),
            ("Defined Names", 123, 19),
            ("Formula Auditing", 137, 22),
            ("Calculation", 93, 18),
        ];
        let opt = crate::skin::fonts();
        for dpi in [96, 120, 144, 192] {
            let mut row = Vec::new();
            for (english, w, _) in captions {
                let key = crate::terms::resolve(english, 0).unwrap();
                let mn = crate::terms::caption(&key).expect(english);
                row.push((w * dpi / 144, mn));
            }
            let font = row_font_px(&row, dpi);
            for ((english, _, height), (w, mn)) in captions.into_iter().zip(row) {
                let h = height * dpi / 144;
                let mut slot = place(Role::Caption, 0, 0, w, h, dpi, 0).unwrap();
                slot.font_px = font;
                let pic = seamless(w as usize, h as usize, mn, [255; 3], slot, &opt)
                    .unwrap_or_else(|| panic!("{english} failed at {dpi} dpi"));
                let ink = pic.data().as_chunks::<4>().0.iter().any(|p| p[0] < 180);
                assert!(ink, "{english} was blank at {dpi} dpi");
            }
        }
    }

    #[test]
    fn seamless_matches_host_background() {
        let opt = crate::skin::fonts();
        for bg in [[243u8, 243, 243], [32, 32, 32], [198, 214, 232]] {
            let pix = seamless(
                140,
                28,
                "Нүүр",
                bg,
                Placement {
                    left: 0,
                    top: 0,
                    right: 140,
                    bottom: 28,
                    align: Align::Left,
                    font_px: 13,
                    weight: 400,
                    pad_left: 8,
                },
                &opt,
            )
            .unwrap();
            let p = pix.data();
            assert_eq!([p[0], p[1], p[2]], bg);
            let ink = contrast_ink(bg);
            assert!(pix.data().as_chunks::<4>().0.iter().any(|px| {
                px[0].abs_diff(ink[0]) < 40 && px[2].abs_diff(ink[2]) < 40 && px[3] == 255
            }));
        }
        let heading = seamless(
            180,
            48,
            "Шинэ",
            [255, 255, 255],
            Placement {
                left: 0,
                top: 0,
                right: 180,
                bottom: 48,
                align: Align::Left,
                font_px: 28,
                weight: 600,
                pad_left: 2,
            },
            &opt,
        )
        .unwrap();
        assert_eq!(heading.width(), 180);
    }
}
