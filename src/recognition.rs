//! Short offline captions. Never apply optical substitutions to UI Automation names.
use crate::terms;
use rusqlite::Connection;
use std::collections::HashMap;

type Unique = HashMap<String, Option<String>>;

fn insert_unique(map: &mut Unique, key: String, value: String) {
    map.entry(key)
        .and_modify(|old| {
            if old.as_ref() != Some(&value) {
                *old = None;
            }
        })
        .or_insert(Some(value));
}

#[derive(Default)]
pub struct Index {
    exact: Unique,
    optical: Unique,
}

impl Index {
    pub fn load(db: &Connection) -> rusqlite::Result<Self> {
        let mut index = Self::default();
        let mut query = db.prepare(
            "SELECT phrase, translation FROM terms
             WHERE context='' AND length(phrase) BETWEEN 2 AND 68
             AND domain IN ('general','desktop','windows','files','office','browser',
                'design','graphics','developer','development','terminal','audio_video',
                'audio','three_d','cad','accessibility','utilities','security','network',
                'file_transfer','calculator','voice','errors','web_ui')",
        )?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let phrase: String = row.get(0)?;
            if phrase.contains(['{', '}', '%', '@', '\\', '/']) || terms::user_content(&phrase) {
                continue;
            }
            let key = terms::normalize_label(&phrase).to_lowercase();
            if key.len() <= 68 && key.bytes().any(|b| b.is_ascii_alphabetic()) {
                insert_unique(&mut index.exact, key, row.get(1)?);
            }
        }
        for source in index.exact.keys().map(String::as_str).chain(
            include_str!("ui-mn.tsv")
                .lines()
                .filter_map(|row| row.split_once('\t').map(|pair| pair.0)),
        ) {
            if let Some(signature) = optical_key(source) {
                insert_unique(&mut index.optical, signature, source.to_owned());
            }
        }
        Ok(index)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.exact.get(key)?.as_deref()
    }

    // Require one unique spelling and at most one changed letter. Never edit numbers.
    pub fn recover(&self, key: &str) -> Option<&str> {
        let signature = optical_key(key)?;
        let source = self.optical.get(&signature)?.as_deref()?;
        let letters = |b: &u8| *b != b' ';
        let changes = source
            .bytes()
            .filter(letters)
            .zip(key.bytes().filter(letters))
            .filter(|(a, b)| a != b)
            .count();
        (source != key && changes <= 1).then_some(source)
    }
}

fn optical_key(text: &str) -> Option<String> {
    if text.len() > 48 || !text.bytes().all(|c| c == b' ' || c.is_ascii_lowercase()) {
        return None;
    }
    let key: String = text
        .chars()
        .filter(|&c| c != ' ')
        .map(|c| if c == 'l' { 'i' } else { c })
        .collect();
    (key.len() >= 5).then_some(key)
}

// Choose the longest *recognized* prefix, leaving neighboring buttons for the next pass.
pub fn longest<'a>(
    words: impl Iterator<Item = &'a str>,
    mut translate: impl FnMut(&str) -> Option<String>,
) -> Option<(usize, String, String)> {
    let mut best = None;
    let mut phrase = String::new();
    for (i, word) in words.take(6).enumerate() {
        if i != 0 {
            phrase.push(' ');
        }
        phrase.push_str(word);
        if phrase.len() > 128 {
            break;
        }
        if let Some(target) = translate(&phrase) {
            best = Some((i + 1, phrase.clone(), target));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unambiguous_ui_keys() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE terms(phrase,domain,context,translation);
             INSERT INTO terms VALUES
             ('custom panel…','desktop','','Самбар'),
             ('conflicting…','office','','Нэг'),
             ('conflicting','desktop','','Хоёр'),
             ('conflicting:','desktop','','Нэг'),
             ('example','reference','','Нэр'),
             ('abcde','emoji','','Нэр'),
             ('private','office','noun','Хувийн'),
             ('abc {n}','general','','Жишээ {n}'),
             ('tool bar','windows','','А'),
             ('toolbar','windows','','Б'),
             ('pills','windows','','Эм'),
             ('piles','windows','','Овоо');",
        )
        .unwrap();
        let index = Index::load(&db).unwrap();
        assert_eq!(index.get("custom panel"), Some("Самбар"));
        for key in ["example", "abcde", "conflicting", "private", "abc {n}"] {
            assert_eq!(index.get(key), None);
        }
        assert_eq!(index.recover("custom panei"), Some("custom panel"));
        assert_eq!(index.recover("custompanel"), Some("custom panel"));
        for key in ["too lbar", "piiis", "file", "custom panel2", "pills.pdf"] {
            assert_eq!(index.recover(key), None);
        }
    }

    #[test]
    fn adjacent_buttons_do_not_swallow_each_other() {
        let line = "Save As Print Unknown".split_whitespace();
        let (n, key, _) = longest(line, |s| {
            terms::caption(&s.to_lowercase()).map(str::to_owned)
        })
        .unwrap();
        assert_eq!((n, key.as_str()), (2, "Save As"));
        assert!(longest("not in dictionary".split_whitespace(), |_| None).is_none());
    }
}
