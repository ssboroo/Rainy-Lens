use resvg::{tiny_skia as sk, usvg};
#[derive(Clone, Copy)]
pub struct State {
    pub power: bool,
    pub mode: usize,
    pub lang: usize,
    pub ai: bool,
    pub ocr: bool,
}
pub fn fonts() -> usvg::Options<'static> {
    let mut o = usvg::Options::default();
    #[cfg(windows)]
    {
        let root =
            std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into()))
                .join("Fonts");
        for name in [
            "segoeui.ttf",
            "segoeuib.ttf",
            "segoeuisl.ttf",
            "arial.ttf",
            "arialuni.ttf",
            "seguisym.ttf",
        ] {
            let _ = o.fontdb_mut().load_font_file(root.join(name));
        }
    }
    o.fontdb_mut().load_system_fonts();
    o
}
fn mark(x: i32, y: i32, c: &str) -> String {
    format!(
        r##"<g transform="translate({x} {y})" fill="{c}"><path fill-rule="evenodd" d="M17 0A17 17 0 1 0 0 17Z M0 -11A11 11 0 1 1 0 11A11 11 0 1 1 0 -11"/><path d="M17 2A17 17 0 0 1 2 17Z"/><circle cx="3" cy="-4" r="2.4"/></g>"##
    )
}
fn gear(x: i32, y: i32, c: &str) -> String {
    format!(
        r##"<g transform="translate({x} {y})" fill="none" stroke="{c}" stroke-linejoin="round" stroke-width="2"><path d="M-2 -12H2L3 -9 6 -7 9 -8 12 -4 9 -1V2L12 5 9 9 6 8 3 9 2 12H-2L-3 9 -6 8 -9 9 -12 5 -9 2V-1L-12 -4 -9 -8 -6 -7 -3 -9Z"/><circle r="4"/></g>"##
    )
}
pub fn draw(s: State, mini: bool, scale: f32, opt: &usvg::Options) -> sk::Pixmap {
    let (code, name, _) = crate::terms::LANG[s.lang];
    let (w, h) = if mini { (392, 66) } else { (436, 452) };
    let blue = if s.power { "#0565ff" } else { "#8196ab" };
    let inside = if mini {
        format!(
            r##"<rect x="1" y="1" width="390" height="64" rx="32" fill="#162c40" fill-opacity=".90" stroke="white" stroke-opacity=".7"/>{}<path d="M91 17V49" stroke="white" opacity=".5"/><text x="127" y="41" xml:space="preserve" font-size="22" fill="white">{code}   →   MN</text><circle cx="275" cy="33" r="7" fill="{blue}"/>{}"##,
            mark(49, 33, "white"),
            gear(345, 33, "white")
        )
    } else {
        let status = if s.power {
            "Идэвхтэй"
        } else {
            "Унтраалттай"
        };
        let extras = format!(
            "OCR {}  ·  AI {}",
            if s.ocr {
                "асаалттай"
            } else {
                "унтраалттай"
            },
            if s.ai {
                "асаалттай"
            } else {
                "унтраалттай"
            }
        );
        let mut a = format!(
            r##"<defs>
 <linearGradient id="glass" x1="0" y1="0" x2=".24" y2="1"><stop stop-color="#e0effd"/><stop offset=".46" stop-color="#c7e1f7"/><stop offset=".75" stop-color="#e2effc"/><stop offset="1" stop-color="#b3cfe9"/></linearGradient>
 <radialGradient id="glint" cx=".5" cy=".32" r=".7"><stop stop-color="white" stop-opacity=".43"/><stop offset="1" stop-color="white" stop-opacity="0"/></radialGradient></defs>
 <rect x="1" y="1" width="434" height="450" rx="32" fill="url(#glass)" fill-opacity=".94" stroke="white" stroke-width="1.6"/>
 <rect x="3" y="3" width="430" height="446" rx="30" fill="url(#glint)"/>
 <path d="M2 70H434" stroke="white" opacity=".7"/>
 {}<text x="76" y="45" font-size="24" font-weight="700">RAINY</text><text x="155" y="45" font-size="24" font-weight="350">LENS</text>{}
 <circle cx="218" cy="178" r="72" fill="{blue}" stroke="white" stroke-opacity=".85"/>
 <path d="M218 145V175 M201 153 A31 31 0 1 0 235 153" fill="none" stroke="white" stroke-width="8" stroke-linecap="round"/>
 <text x="218" y="286" text-anchor="middle" font-size="29">{status}</text>
 <text x="218" y="312" text-anchor="middle" font-size="14" fill="#35506a">{extras}</text>
 <text x="179" y="341" text-anchor="end">{name}</text><path d="M185 331l5 5 5-5" stroke="#133856" fill="none" stroke-width="2"/><text x="218" y="341" text-anchor="middle" font-size="25">→</text><text x="256" y="341">Монгол</text>
 <rect x="29" y="375" width="378" height="48" rx="12" fill="#ffffff" fill-opacity=".18" stroke="#99b8d7"/>
 <rect x="{}" y="379" width="121" height="40" rx="9" fill="#0565ff" stroke="white"/>
 "##,
            mark(49, 36, "#0565ff"),
            gear(395, 35, "#0b1928"),
            33 + s.mode * 124
        );
        for (i, name) in ["Auto", "Hover", "Region"].iter().enumerate() {
            a += &format!(
                r#"<text x="{}" y="406" font-size="19" text-anchor="middle" fill="{}">{name}</text>"#,
                94 + i * 124,
                if i == s.mode { "white" } else { "black" }
            );
        }
        a
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" font-family="Segoe UI, Inter, Arial" font-size="21" fill="#0a1422">{inside}</svg>"##
    );
    let width = (w as f32 * scale).round().max(1.) as u32;
    let height = (h as f32 * scale).round().max(1.) as u32;
    let mut pix = sk::Pixmap::new(width, height)
        .or_else(|| sk::Pixmap::new(1, 1))
        .expect("pixmap");
    if let Ok(tree) = usvg::Tree::from_str(&svg, opt) {
        resvg::render(
            &tree,
            sk::Transform::from_scale(scale, scale),
            &mut pix.as_mut(),
        );
    }
    pix
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_states() {
        let o = fonts();
        let mut preview = sk::Pixmap::new(484, 566).unwrap();
        for mode in 0..3 {
            for mini in [true, false] {
                let p = draw(
                    State {
                        power: true,
                        lang: 0,
                        mode,
                        ai: true,
                        ocr: true,
                    },
                    mini,
                    1.,
                    &o,
                );
                assert_eq!(p.pixel(0, 0).unwrap().alpha(), 0);
                if mode == 0 {
                    preview.draw_pixmap(
                        if mini { 46 } else { 24 },
                        if mini { 498 } else { 24 },
                        p.as_ref(),
                        &sk::PixmapPaint::default(),
                        sk::Transform::identity(),
                        None,
                    );
                    p.save_png(if mini {
                        "target/mini.png"
                    } else {
                        "target/panel.png"
                    })
                    .unwrap();
                }
            }
        }
        preview.save_png("target/Rainy-Lens-UI.png").unwrap();
    }
}
