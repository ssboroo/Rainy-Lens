use crate::{terms, Lens};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Default)]
pub struct Store {
    dir: PathBuf,
    glossary: HashMap<String, String>,
    excluded: HashSet<String>,
    cache: HashMap<String, String>,
    stamps: [Option<(std::time::SystemTime, u64)>; 3],
}

const CACHE_LIMIT: usize = 2048;

fn norm(value: &str) -> String {
    crate::terms::normalize_label(value).to_lowercase()
}

impl Store {
    pub fn load(dir: &Path) -> Self {
        let mut store = Self {
            dir: dir.to_path_buf(),
            ..Self::default()
        };
        store.reload();
        store
    }

    fn file_stamps(&self) -> [Option<(std::time::SystemTime, u64)>; 3] {
        ["glossary.txt", "cache.txt", "exclude.txt"].map(|name| {
            let metadata = self.dir.join(name).metadata().ok()?;
            Some((metadata.modified().ok()?, metadata.len()))
        })
    }

    pub fn refresh(&mut self) -> bool {
        self.file_stamps() != self.stamps && self.reload()
    }

    pub fn reload(&mut self) -> bool {
        self.stamps = self.file_stamps();
        let glossary = read_map(&self.dir.join("glossary.txt"));
        let cache = read_map(&self.dir.join("cache.txt"));
        let changed = self.glossary != glossary || self.cache != cache;
        self.glossary = glossary;
        self.excluded = read_lines(&self.dir.join("exclude.txt"))
            .into_iter()
            .map(|s| s.to_ascii_lowercase())
            .collect();
        self.cache = cache;
        changed
    }

    #[cfg(test)]
    pub fn glossary_hit(&self, key: &str) -> Option<String> {
        self.glossary.get(&norm(key)).cloned()
    }

    pub fn cached(&self, key: &str) -> Option<String> {
        self.cache.get(&norm(key)).cloned()
    }

    pub fn remember(&mut self, key: &str, value: &str) {
        if key.is_empty() || value.is_empty() || value.len() > 512 {
            return;
        }
        if self.cache.len() >= CACHE_LIMIT {
            if let Some(oldest) = self.cache.keys().next().cloned() {
                self.cache.remove(&oldest);
            }
        }
        self.cache.insert(norm(key), value.to_owned());
        let _ = write_map(&self.dir.join("cache.txt"), &self.cache);
    }

    #[cfg(any(windows, test))]
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        let _ = fs::remove_file(self.dir.join("cache.txt"));
    }

    pub fn excluded(&self, exe: &str) -> bool {
        self.excluded.contains(&exe.to_ascii_lowercase())
    }

    pub fn exclude(&mut self, exe: &str) {
        let name = exe.trim().to_ascii_lowercase();
        if name.is_empty() {
            return;
        }
        self.excluded.insert(name);
        let mut rows: Vec<_> = self.excluded.iter().cloned().collect();
        rows.sort();
        let _ = atomic_write(&self.dir.join("exclude.txt"), &(rows.join("\n") + "\n"));
    }

    #[cfg(any(windows, test))]
    pub fn clear_exclusions(&mut self) {
        self.excluded.clear();
        let _ = fs::remove_file(self.dir.join("exclude.txt"));
    }

    pub fn add_glossary(&mut self, source: &str, target: &str) -> bool {
        let key = norm(source);
        let value = target.trim();
        if key.is_empty() || value.is_empty() || key.len() > 120 || value.len() > 120 {
            return false;
        }
        self.glossary.insert(key, value.to_owned());
        write_map(&self.dir.join("glossary.txt"), &self.glossary).is_ok()
    }

    #[cfg(any(windows, test))]
    pub fn ensure_files(&self) {
        let glossary = self.dir.join("glossary.txt");
        if !glossary.exists() {
            let _ = fs::write(
                glossary,
                "# One correction per line: English=Монгол\n# Save As=Нэр өгч хадгалах\n",
            );
        }
    }

    // Keys here have already passed resolve(). Do not trim a second shortcut.
    pub fn ui_label(&self, db: &Lens, key: &str) -> Option<String> {
        self.glossary
            .get(key)
            .cloned()
            .or_else(|| terms::caption(key).map(str::to_owned))
            .or_else(|| db.ui.get(key).map(str::to_owned))
            .or_else(|| terms::composed(key))
    }

    pub fn optical(&self, db: &Lens, raw: &str, lang: usize) -> Option<String> {
        if terms::user_content(raw) || crate::uia::numeric_value(raw) {
            return None;
        }
        let key = terms::resolve(raw, lang)?;
        if let Some(hit) = self.ui_label(db, &key) {
            return Some(hit);
        }
        // Small fonts can introduce a stray quote or comma at a glyph boundary.
        let clean = key.trim_start_matches('\'').trim_end_matches(',');
        if clean != key {
            return self.ui_label(db, clean);
        }
        self.ui_label(db, db.ui.recover(&key)?)
    }

    pub fn translate(&self, db: &Lens, key: &str) -> Option<String> {
        self.ui_label(db, key)
            .or_else(|| db.lookup(key, None).ok().flatten())
            .or_else(|| self.cached(key))
    }
}

fn read_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn read_map(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in read_lines(path) {
        if let Some((source, target)) = line.split_once('=') {
            let key = norm(source);
            let value = target.trim();
            if !key.is_empty() && !value.is_empty() {
                map.insert(key, value.to_owned());
            }
        } else if let Some((source, target)) = line.split_once('\t') {
            let key = norm(source);
            let value = target.trim();
            if !key.is_empty() && !value.is_empty() {
                map.insert(key, value.to_owned());
            }
        }
    }
    map
}

fn write_map(path: &Path, map: &HashMap<String, String>) -> std::io::Result<()> {
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort_by(|a, b| a.0.cmp(b.0));
    let body = rows
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");
    atomic_write(path, &(body + "\n"))
}

fn atomic_write(path: &Path, body: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body)?;
    let _ = fs::remove_file(path);
    fs::rename(tmp, path)
}

#[cfg(windows)]
pub unsafe fn process_name(hwnd: windows::Win32::Foundation::HWND) -> Option<String> {
    use windows::Win32::{
        Foundation::CloseHandle,
        System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
        UI::WindowsAndMessaging::GetWindowThreadProcessId,
    };
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 {
        return None;
    }
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = [0u16; 260];
    let mut len = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(
        process,
        PROCESS_NAME_FORMAT(0),
        windows::core::PWSTR(buf.as_mut_ptr()),
        &mut len,
    );
    let _ = CloseHandle(process);
    ok.ok()?;
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn software_captions_survive_the_windows_lookup_path() {
        let pack = Path::new("dist/lexicon.sqlite3");
        if !pack.is_file() {
            return;
        }
        let db = Lens::open(pack).unwrap();
        let store = Store::default();
        let mut found = std::collections::HashSet::new();
        for file in fs::read_dir("dictionaries/en-mn").unwrap().flatten() {
            let name = file.file_name();
            if !name.to_string_lossy().starts_with("software-captions-mn-") {
                continue;
            }
            for line in fs::read_to_string(file.path()).unwrap().lines() {
                let row: serde_json::Value = serde_json::from_str(line).unwrap();
                let en = row["source"].as_str().unwrap();
                let mn = row["target"].as_str().unwrap();
                let raw = format!("&{en}…\tCtrl+S");
                let key = terms::resolve(&raw, 0).unwrap();
                assert!(found.insert(key.clone()), "{en}");
                assert!(key.len() <= 68 && !terms::user_content(&raw), "{en}");
                assert_eq!(store.ui_label(&db, &key).as_deref(), Some(mn), "{en}");
                assert_eq!(store.optical(&db, en, 0).as_deref(), Some(mn), "{en}");
            }
        }
        assert!(found.len() >= 566);
    }

    #[test]
    fn packed_labels_and_optical_recovery() {
        let path = Path::new("dist/lexicon.sqlite3");
        if !path.is_file() {
            return;
        }
        let db = Lens::open(path).unwrap();
        let mut store = Store::default();
        for (raw, expected) in [
            ("Bookmark This Tab", "Энэ табыг хавчуургад нэмэх"),
            ("Color Space", "Өнгөний орон зай"),
            ("‘Advanced Settings", "Нарийвчилсан тохиргоо"),
            ("Design,", "Загвар"),
            ("ClipboardHistory", "Түр санах ойн түүх"),
            ("Advanced Settlngs", "Нарийвчилсан тохиргоо"),
            ("Bluetooth & Devices", "Bluetooth ба төхөөрөмж"),
            (
                "No profiles were found in your settings.",
                "Таны тохиргоонд профайл олдсонгүй.",
            ),
        ] {
            assert_eq!(
                store.optical(&db, raw, 0).as_deref(),
                Some(expected),
                "{raw}"
            );
        }
        for raw in ["private/file.docx", "example.net/p", "123", "Settlngs.json"] {
            assert!(store.optical(&db, raw, 0).is_none(), "{raw}");
        }
        assert!(store.ui_label(&db, "advanced settlngs").is_none());
        store
            .glossary
            .insert("advanced settings".into(), "Минийх".into());
        assert_eq!(
            store.optical(&db, "Advanced Settlngs", 0).as_deref(),
            Some("Минийх")
        );
    }

    #[test]
    fn glossary_overrides_and_exclusions_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rainy-profile-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let mut store = Store::load(&dir);
        assert!(store.add_glossary("Save As", "Нэр өгч хадгалах"));
        store.exclude("Bitwarden.exe");
        store.remember("please wait", "түр хүлээнэ үү");
        store.ensure_files();
        let loaded = Store::load(&dir);
        assert_eq!(
            loaded.glossary_hit("SAVE  AS").as_deref(),
            Some("Нэр өгч хадгалах")
        );
        assert!(loaded.excluded("bitwarden.exe"));
        assert_eq!(
            loaded.cached("Please wait").as_deref(),
            Some("түр хүлээнэ үү")
        );
        let db = Lens {
            db: Connection::open_in_memory().unwrap(),
            ui: Default::default(),
        };
        db.db
            .execute_batch(
                "CREATE TABLE terms(phrase,domain,context,translation);
             INSERT INTO terms VALUES ('save as','general','','Өөр нэрээр хадгалах');",
            )
            .unwrap();
        assert_eq!(
            loaded.translate(&db, "save as").as_deref(),
            Some("Нэр өгч хадгалах")
        );
        let mut loaded = loaded;
        assert!(!loaded.refresh());
        fs::write(dir.join("glossary.txt"), "Save As=Хадгалах").unwrap();
        assert!(loaded.refresh());
        assert_eq!(loaded.glossary_hit("save as").as_deref(), Some("Хадгалах"));
        loaded.clear_cache();
        loaded.clear_exclusions();
        assert!(loaded.cached("please wait").is_none());
        assert!(!loaded.excluded("bitwarden.exe"));
        for i in 0..CACHE_LIMIT + 3 {
            loaded.remember(&format!("phrase {i}"), "утга");
        }
        assert!(loaded.cache.len() <= CACHE_LIMIT);
        let _ = fs::remove_dir_all(&dir);
    }
}
