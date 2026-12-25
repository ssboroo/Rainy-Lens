use crate::skin::State;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const SCHEMA: u32 = 1;

fn path(dir: &Path) -> PathBuf {
    dir.join("settings.txt")
}

pub fn load(dir: &Path, mut state: State) -> State {
    let Ok(text) = fs::read_to_string(path(dir)) else {
        return state;
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "version" => {
                if value.trim().parse::<u32>().ok() != Some(SCHEMA) {
                    return state;
                }
            }
            "lang" => {
                if let Ok(lang) = value.trim().parse::<usize>() {
                    if lang < crate::terms::LANG.len() {
                        state.lang = lang;
                    }
                }
            }
            "mode" => {
                if let Ok(mode) = value.trim().parse::<usize>() {
                    if mode < 3 {
                        state.mode = mode;
                    }
                }
            }
            "ocr" => state.ocr = value.trim() == "1",
            "ai" => {
                state.ai = value.trim() == "1" && dir.join("ai/python.exe").is_file();
            }
            _ => {}
        }
    }
    state
}

pub fn save(dir: &Path, state: State) {
    let body = format!(
        "version={SCHEMA}\nlang={}\nmode={}\nocr={}\nai={}\n",
        state.lang,
        state.mode,
        u8::from(state.ocr),
        u8::from(state.ai)
    );
    let dest = path(dir);
    let tmp = dir.join("settings.txt.tmp");
    if fs::write(&tmp, body).is_ok() {
        let _ = fs::remove_file(&dest);
        let _ = fs::rename(&tmp, dest);
    }
}

const LOG_LIMIT: u64 = 1_048_576;

fn append_log(path: &Path, line: &str) -> bool {
    if fs::metadata(path)
        .map(|meta| meta.len() > LOG_LIMIT)
        .unwrap_or(false)
    {
        let _ = fs::remove_file(path);
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
        return true;
    }
    false
}

pub fn log(dir: &Path, message: &str) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if append_log(&dir.join("rainy-lens.log"), &format!("{stamp} {message}")) {
        return;
    }
    if let Some(fallback) = std::env::var_os("TEMP").or_else(|| std::env::var_os("TMP")) {
        let _ = append_log(&PathBuf::from(fallback).join("rainy-lens.log"), message);
    }
}

#[cfg(windows)]
pub fn log_startup(message: &str) {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            log(dir, message);
            return;
        }
    }
    if let Some(fallback) = std::env::var_os("TEMP").or_else(|| std::env::var_os("TMP")) {
        log(Path::new(&fallback), message);
    }
}

#[cfg(windows)]
pub fn locked() -> bool {
    unsafe {
        use windows::Win32::System::StationsAndDesktops::{
            CloseDesktop, OpenInputDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_READOBJECTS,
        };
        match OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) {
            Ok(desktop) if !desktop.is_invalid() => {
                let _ = CloseDesktop(desktop);
                false
            }
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::State;
    #[test]
    fn roundtrip_and_reject_invalid() {
        let dir = std::env::temp_dir().join(format!("rainy-settings-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let state = State {
            power: true,
            mode: 2,
            lang: 3,
            ai: true,
            ocr: false,
        };
        save(&dir, state);
        let loaded = load(
            &dir,
            State {
                power: false,
                mode: 0,
                lang: 0,
                ai: false,
                ocr: true,
            },
        );
        assert_eq!(
            (loaded.lang, loaded.mode, loaded.ocr, loaded.ai),
            (3, 2, false, false)
        );
        fs::write(path(&dir), "version=99\nlang=1\nmode=1\nocr=0\nai=0\n").unwrap();
        let loaded = load(
            &dir,
            State {
                power: false,
                mode: 0,
                lang: 0,
                ai: false,
                ocr: true,
            },
        );
        assert_eq!((loaded.lang, loaded.mode, loaded.ocr), (0, 0, true));
        fs::write(path(&dir), "lang=99\nmode=8\nocr=1\nai=1\n").unwrap();
        let loaded = load(&dir, loaded);
        assert_eq!((loaded.lang, loaded.mode, loaded.ocr), (0, 0, true));
        log(&dir, "settings-ok");
        assert!(dir.join("rainy-lens.log").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
