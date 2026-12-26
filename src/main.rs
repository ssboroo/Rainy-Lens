#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod ai;
#[cfg(windows)]
mod auto;
#[cfg(any(windows, test))]
mod layout;
#[cfg(any(windows, test))]
mod license;
#[cfg(windows)]
mod local_ocr;
#[cfg(windows)]
mod ocr;
#[cfg(windows)]
mod panel;
#[cfg(any(windows, test))]
mod profile;
#[cfg(any(windows, test))]
mod recognition;
#[cfg(any(windows, test))]
mod ribbon;
#[cfg(any(windows, test))]
mod settings;
#[cfg(any(windows, test))]
mod skin;
#[cfg_attr(all(not(windows), not(test)), allow(dead_code))]
mod terms;
#[cfg(any(windows, test))]
mod uia;
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::{error::Error, path::Path};

#[cfg(windows)]
mod desktop;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Lens {
    db: Connection,
    #[cfg(any(windows, test))]
    ui: recognition::Index,
}

impl Lens {
    fn open(path: &Path) -> Result<Self> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        db.execute_batch(
            "PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; PRAGMA cache_size=-4096;",
        )?;
        for (name, expected) in [("application_id", 1380730195), ("user_version", 1)] {
            if db.pragma_query_value(None, name, |row| row.get::<_, i32>(0))? != expected {
                return Err("Unsupported lexicon".into());
            }
        }
        if db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok" {
            return Err("Damaged lexicon".into());
        }
        db.prepare("SELECT phrase,translation,context,domain,draft FROM terms LIMIT 0")?;
        Ok(Self {
            #[cfg(any(windows, test))]
            ui: recognition::Index::load(&db)?,
            db,
        })
    }

    fn lookup(&self, input: &str, domain: Option<&str>) -> Result<Option<String>> {
        if input.len() > 512 || input.contains(['\n', '\r', '\0']) {
            return Ok(None);
        }
        let (label, shortcut) = input.split_once('\t').unwrap_or((input, ""));
        if shortcut.len() > 40
            || !shortcut
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "+- ".contains(ch))
        {
            return Ok(None);
        }
        let mut phrase = crate::terms::normalize_label(label);
        phrase.make_ascii_lowercase();
        let mut query = self.db.prepare_cached(
            "SELECT min(translation) FROM terms WHERE phrase=?1 AND context=''
          AND (domain=?2 OR (?2 IS NULL AND domain NOT IN ('reference','emoji')))
          HAVING count(DISTINCT translation)=1",
        )?;
        let hit: Option<String> = query
            .query_row((&phrase, domain), |r| r.get(0))
            .optional()?;
        Ok(hit.map(|mut s| {
            if !shortcut.is_empty() {
                s.push_str("   ");
                s.push_str(shortcut)
            }
            s
        }))
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    if let Some(file) = args.next() {
        let db = Lens::open(Path::new(&file))?;
        let text = args
            .next()
            .and_then(|s| s.into_string().ok())
            .ok_or("Expected phrase")?;
        let domain = args.next().and_then(|s| s.into_string().ok());
        let hit = db
            .lookup(&text, domain.as_deref())?
            .ok_or("No unambiguous match")?;
        println!("{hit}");
        return Ok(());
    }
    #[cfg(windows)]
    return desktop::run(std::env::current_exe()?.with_file_name("lexicon.sqlite3"));
    #[cfg(not(windows))]
    Err("Usage: rainy-lens PACK PHRASE [DOMAIN]".into())
}

fn main() {
    #[cfg(windows)]
    desktop::install_panic_hook();
    if let Err(e) = run() {
        #[cfg(windows)]
        {
            let message = format!("Алдаа • {e}");
            crate::settings::log_startup(&message);
            if std::env::args_os().len() == 1 {
                desktop::notice(&message);
            }
        }
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_rules() -> Result<()> {
        let c = Connection::open_in_memory()?;
        c.execute_batch("CREATE TABLE terms(phrase,domain,context,translation);
          INSERT INTO terms VALUES ('save as','general','','Хадгалах'),('apple','reference','','Алим'),('run','a','','Эхлэх'),('run','b','','Ажиллуулах'),('foo','a','bar','х');")?;
        let lens = Lens {
            ui: recognition::Index::load(&c)?,
            db: c,
        };
        assert_eq!(
            lens.lookup("SAVE  AS\tCtrl+S", None)?.as_deref(),
            Some("Хадгалах   Ctrl+S")
        );
        assert_eq!(
            lens.lookup("&Save As...", None)?.as_deref(),
            Some("Хадгалах")
        );
        for label in [
            "run",
            "apple",
            "foo",
            "save as file",
            "Save As\n",
            "Save As\t<script>",
        ] {
            assert_eq!(lens.lookup(label, None)?, None);
        }
        assert_eq!(
            lens.lookup("run", Some("b"))?.as_deref(),
            Some("Ажиллуулах")
        );
        assert_eq!(
            lens.lookup("apple", Some("reference"))?.as_deref(),
            Some("Алим")
        );
        Ok(())
    }
    #[test]
    fn reject_wrong_schema() {
        assert!(Lens::open(Path::new(":memory:")).is_err())
    }
    #[test]
    fn pack_lookup_latency() {
        let pack = Path::new("dist/lexicon.sqlite3");
        if !pack.exists() {
            return;
        }
        let start = std::time::Instant::now();
        let lens = Lens::open(pack).expect("pack");
        let open_ms = start.elapsed().as_millis();
        let start = std::time::Instant::now();
        for phrase in ["File", "Save", "Save As", "&File...", "Home"] {
            let _ = lens.lookup(phrase, None).unwrap();
        }
        let lookup_ms = start.elapsed().as_millis();
        assert!(open_ms < 2_000, "pack open took {open_ms} ms");
        assert!(lookup_ms < 500, "five lookups took {lookup_ms} ms");
        assert_eq!(lens.lookup("File", None).unwrap().as_deref(), Some("Файл"));
        assert_eq!(
            lens.lookup("&Save As...", None).unwrap().as_deref(),
            Some("Өөр нэрээр хадгалах")
        );
        assert_eq!(
            lens.lookup("Blank document", None).unwrap().as_deref(),
            Some("Хоосон баримт")
        );
        assert_eq!(
            lens.lookup("Recent", None).unwrap().as_deref(),
            Some("Сүүлийн")
        );
        assert_eq!(
            lens.lookup("Pinned", None).unwrap().as_deref(),
            Some("Бэхэлсэн")
        );
        assert_eq!(crate::terms::caption("more"), Some("Бусад"));
        assert_eq!(crate::terms::caption("name"), Some("Нэр"));
        assert_eq!(crate::terms::caption("file"), Some("Файл"));
        assert_eq!(crate::terms::caption("clipboard"), Some("Санах ой"));
        assert_eq!(crate::terms::caption("editing"), Some("Засах"));
        assert_eq!(crate::terms::caption("slides"), Some("Слайд"));
        assert_eq!(crate::terms::caption("tables"), Some("Хүснэгт"));
        assert_eq!(crate::terms::caption("illustrations"), Some("Зураглал"));
        assert_eq!(crate::terms::caption("alignment"), Some("Тэгшлэлт"));
        assert_eq!(crate::terms::caption("number"), Some("Тоо"));
        assert_eq!(crate::terms::caption("cells"), Some("Нүд"));
    }
}
