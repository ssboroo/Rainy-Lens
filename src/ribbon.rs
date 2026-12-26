//! Match the screen rectangles of ribbon captions before rendering their translations.
use crate::{recognition::longest, uia::Rect};

pub type Word = (i32, i32, i32, i32, String);
pub type Lines = Vec<Vec<Word>>;
type Caption = (Rect, String, String);

fn union(a: Rect, b: Rect) -> Rect {
    Rect::new(
        a.left.min(b.left),
        a.top.min(b.top),
        a.right.max(b.right),
        a.bottom.max(b.bottom),
    )
}

// A split button can expose an icon with the same name just above its text.
// Do not remove a second command in a different column or a distant group.
pub fn same_control(a: Rect, b: Rect, dpi: i32) -> bool {
    let overlap = a.right.min(b.right) - a.left.max(b.left);
    let aligned = overlap * 2 >= a.width().min(b.width());
    let gap = b.top - a.bottom;
    let nearby = gap >= 0 && gap <= 14 * dpi / 96 && a.height() <= 40 * dpi / 96;
    aligned && ((a.top < b.bottom && a.bottom > b.top) || nearby)
}

fn stacked(a: Rect, b: Rect, dpi: i32) -> bool {
    let gap = b.top - a.bottom;
    let distance = (a.left + a.right - b.left - b.right).abs();
    gap >= -2 * dpi / 96
        && gap <= 10 * dpi / 96
        && b.top > (a.top + a.bottom) / 2
        && distance <= (a.width().min(b.width()) / 2).max(18 * dpi / 96)
}

// Share blank space with neighbors, without erasing nearby arrows or the next word.
fn padded(r: Rect, boxes: &[Rect], dpi: i32) -> Rect {
    let mut left = 6 * dpi / 96;
    let mut right = left;
    let mut top = 2 * dpi / 96;
    let mut bottom = top;
    for b in boxes {
        if b.top < r.bottom && b.bottom > r.top {
            if b.right <= r.left {
                left = left.min((r.left - b.right) / 2);
            }
            if b.left >= r.right {
                right = right.min((b.left - r.right) / 2);
            }
        }
        if b.left < r.right && b.right > r.left {
            if b.bottom <= r.top {
                top = top.min((r.top - b.bottom) / 2);
            }
            if b.top >= r.bottom {
                bottom = bottom.min((b.top - r.bottom) / 2);
            }
        }
    }
    Rect::new(
        r.left - left,
        r.top - top,
        r.right + right,
        r.bottom + bottom,
    )
}

pub fn captions(
    lines: &Lines,
    dpi: i32,
    mut translate: impl FnMut(&str) -> Option<String>,
) -> Vec<Caption> {
    let mut boxes = Vec::new();
    let mut spans = Vec::new();
    let mut matches = Vec::new();
    for line in lines {
        for (i, word) in line.iter().enumerate() {
            if boxes.len() >= 512 {
                break;
            }
            let first = boxes.len();
            let rect = Rect::new(word.0, word.1, word.2, word.3);
            boxes.push(rect);
            let mut right = rect.right;
            let mut end = i + 1;
            while end < line.len() && end - i < 6 && first + end - i < 512 {
                let next = &line[end];
                if next.0 - right > 11 * dpi / 96 || next.0 < rect.left {
                    break;
                }
                right = next.2;
                end += 1;
            }
            let parts = line[i..end].iter().map(|w| w.4.as_str());
            if let Some((n, source, text)) = longest(parts, &mut translate) {
                matches.push((first..first + n, 0..0, source, text));
            }
            let mut r = rect;
            let mut phrase = String::new();
            for (n, w) in line[i..end].iter().take(3).enumerate() {
                if n > 0 {
                    phrase.push(' ');
                }
                phrase.push_str(&w.4);
                r = union(r, Rect::new(w.0, w.1, w.2, w.3));
                if phrase.len() <= 64 && phrase.bytes().any(|b| b.is_ascii_alphabetic()) {
                    spans.push((r, first..first + n + 1, phrase.clone()));
                }
            }
        }
    }

    // Look for a second centered line only when the entire phrase is known.
    // A standalone "Insert" tab must not take priority over "Insert Function".
    spans.sort_by_key(|s| s.0.top);
    for (i, (a, first, upper)) in spans.iter().enumerate() {
        for (b, second, lower) in &spans[i + 1..] {
            if b.top > a.bottom + 10 * dpi / 96 {
                break;
            }
            if !stacked(*a, *b, dpi) {
                continue;
            }
            let phrase = format!("{upper} {lower}");
            if let Some(text) = translate(&phrase) {
                matches.push((first.clone(), second.clone(), phrase, text));
            }
        }
    }
    matches.sort_by_key(|(a, b, _, _)| std::cmp::Reverse(a.len() + b.len()));
    let mut used = vec![false; boxes.len()];
    let mut hits = Vec::new();
    for (a, b, source, text) in matches {
        let indices = a.clone().chain(b);
        if indices.clone().any(|i| used[i]) {
            continue;
        }
        let mut rect = boxes[a.start];
        for i in indices {
            used[i] = true;
            rect = union(rect, boxes[i]);
        }
        hits.push((padded(rect, &boxes, dpi), source, text));
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(s: &str) -> Option<String> {
        crate::terms::caption(&crate::terms::normalize_label(s).to_lowercase()).map(str::to_owned)
    }

    #[test]
    fn excel_wrapped_commands_keep_their_own_columns() {
        let lines = vec![
            vec![
                (31, 118, 73, 131, "Insert".into()),
                (110, 120, 183, 133, "AutoSum".into()),
                (196, 117, 259, 135, "Recently".into()),
            ],
            vec![
                (19, 142, 84, 155, "Function".into()),
                (199, 141, 236, 155, "Used".into()),
            ],
            vec![
                (476, 118, 530, 131, "Date".into()),
                (521, 113, 531, 140, "&".into()),
                (548, 117, 625, 135, "Lookup".into()),
                (616, 113, 628, 140, "&".into()),
                (643, 117, 701, 131, "Math".into()),
                (690, 113, 704, 140, "&".into()),
            ],
            vec![
                (474, 142, 512, 155, "Time".into()),
                (518, 145, 526, 150, "v".into()),
                (541, 141, 615, 155, "Reference".into()),
            ],
            vec![(648, 142, 674, 159, "Trig".into())],
            vec![(737, 118, 777, 131, "More".into())],
            vec![(712, 142, 785, 155, "Functions".into())],
            vec![(846, 118, 891, 131, "Name".into())],
            vec![(835, 142, 903, 159, "Manager".into())],
            vec![(1590, 117, 1638, 131, "Watch".into())],
            vec![(1582, 141, 1648, 155, "Window".into())],
            vec![(1679, 117, 1763, 131, "Calculation".into())],
            vec![(1681, 142, 1743, 159, "Options".into())],
            vec![(1702, 179, 1777, 191, "Calculation".into())],
        ];
        let result = captions(&lines, 144, known);
        for label in [
            "Insert Function",
            "AutoSum",
            "Recently Used",
            "Date & Time",
            "Lookup & Reference",
            "Math & Trig",
            "More Functions",
            "Name Manager",
            "Watch Window",
            "Calculation Options",
            "Calculation",
        ] {
            assert!(result.iter().any(|hit| hit.1 == label), "{label}");
        }
        assert_eq!(result.len(), 11);
        let col = result
            .iter()
            .find(|hit| hit.1 == "Insert Function")
            .unwrap();
        assert!(col.0.top > 105 && col.0.bottom >= 155);
    }

    #[test]
    fn prefer_recognized_text_below_the_autosum_icon() {
        let text = Rect::new(110, 120, 183, 133);
        assert!(same_control(Rect::new(114, 68, 178, 102), text, 144));
        assert!(!same_control(Rect::new(210, 68, 250, 102), text, 144));
        assert!(!same_control(Rect::new(114, 20, 178, 40), text, 144));
    }

    #[test]
    fn do_not_join_adjacent_columns_or_distant_rows() {
        let lines = vec![
            vec![(10, 12, 50, 25, "Insert".into())],
            vec![(78, 32, 139, 47, "Function".into())],
            vec![(8, 85, 58, 99, "Function".into())],
        ];
        let result = captions(&lines, 96, known);
        assert!(result.iter().all(|hit| hit.1 != "Insert Function"));
    }
}
