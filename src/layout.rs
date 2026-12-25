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
fn rgb(p: &[u8; 4]) -> [u8; 3] {
    [p[2], p[1], p[0]]
}
fn pixels(data: &[u8]) -> &[[u8; 4]] {
    data.as_chunks::<4>().0
}
fn delta(a: [u8; 3], b: [u8; 3]) -> usize {
    a.iter().zip(b).map(|(x, y)| x.abs_diff(y) as usize).sum()
}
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
}
