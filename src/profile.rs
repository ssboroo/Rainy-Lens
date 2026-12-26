use crate::Lens;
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

    pub fn reload(&mut self) {
        self.glossary = read_map(&self.dir.join("glossary.txt"));
        self.excluded = read_lines(&self.dir.join("exclude.txt"))
            .into_iter()
            .map(|s| s.to_ascii_lowercase())
            .collect();
        self.cache = read_map(&self.dir.join("cache.txt"));
    }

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

    pub fn translate(&self, db: &Lens, key: &str) -> Option<String> {
        self.glossary_hit(key)
            .or_else(|| crate::terms::caption(key).map(str::to_owned))
            .or_else(|| db.lookup(key, None).ok().flatten())
            .or_else(|| self.cached(key))
            .or_else(|| crate::terms::composed(key))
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
        let db = Lens(Connection::open_in_memory().unwrap());
        db.0.execute_batch(
            "CREATE TABLE terms(phrase,domain,context,translation);
             INSERT INTO terms VALUES ('save as','general','','Өөр нэрээр хадгалах');",
        )
        .unwrap();
        assert_eq!(
            loaded.translate(&db, "save as").as_deref(),
            Some("Нэр өгч хадгалах")
        );
        let mut loaded = loaded;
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
