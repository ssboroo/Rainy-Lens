use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};
#[cfg(windows)]
use std::sync::{Arc, Mutex};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const PRODUCT: &str = "rainy-lens";
pub const APP_VERSION: &str = "1.2.0";
pub const DEFAULT_API: &str = "https://rainydive-license-api.ssboroostore.workers.dev";
pub const PUBLIC_KEY_HEX: &str = "016800ad1238406672202b64ae5f06820dc9002ce4c262d77d8777ab4668d071";
pub const CLOCK_SKEW_SECS: u64 = 300;
pub const CONTACT: &str = "RAINY STUDIO · business@rainy.studio · 90220101";
pub const FIRST_RUN_OFFLINE: &str = "3 өдрийн үнэгүй туршилтыг эхлүүлэхийн тулд нэг удаа интернэт холболт шаардлагатай.\nХолбогдоод «Лиценз / Идэвхжүүлэх...» цэсээс «Шалгах» дарна уу.\n\nRAINY STUDIO · business@rainy.studio · 90220101";

const KEY_PREFIX: &str = "RAINY";

#[derive(Clone, Debug, Deserialize)]
pub struct Token {
    pub product: String,
    pub status: String,
    pub machine_hash: String,
    #[serde(default)]
    pub license_key: Option<String>,
    #[serde(default)]
    pub license_product: Option<String>,
    #[serde(default)]
    pub plan: Option<String>,
    #[serde(default)]
    pub customer_name: Option<String>,
    #[serde(default)]
    pub started_at: Option<u64>,
    #[serde(default)]
    pub expires_at: Option<u64>,
    #[serde(default)]
    pub offline_grace_until: u64,
    #[serde(default)]
    pub remaining_seconds: u64,
    #[serde(default)]
    pub server_time: u64,
}

#[derive(Clone, Debug)]
pub struct CachedLicense {
    pub payload: String,
    pub signature: String,
    pub license_key: Option<String>,
    pub last_seen_unix: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Allowed,
    Expired,
    Revoked,
    NeedOnline,
    ClockRollback,
    Invalid,
    Missing,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub allowed: bool,
    pub licensed: bool,
    pub decision: Decision,
    pub status_line: String,
    pub detail: String,
    pub first_run_offline: bool,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            allowed: false,
            licensed: false,
            decision: Decision::Missing,
            status_line: "Лиценз шалгаж байна…".into(),
            detail: CONTACT.into(),
            first_run_offline: false,
        }
    }
}

#[cfg(windows)]
#[derive(Clone)]
pub struct Service {
    inner: Arc<Mutex<Inner>>,
}

#[cfg(windows)]
struct Inner {
    snapshot: Snapshot,
    cache: Option<CachedLicense>,
    notice: Option<String>,
    machine_hash: String,
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn api_base() -> String {
    std::env::var("RAINY_LENS_LICENSE_API")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_API.to_string())
}

pub fn sha256_hex(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn machine_hash_from_material(material: &str) -> String {
    sha256_hex(format!("rainy-lens-v1:{material}").as_bytes())
}

pub fn machine_hash() -> String {
    machine_hash_from_material(&machine_material())
}

fn machine_material() -> String {
    #[cfg(windows)]
    {
        if let Some(guid) = windows_machine_guid() {
            return guid;
        }
        windows_fallback_material()
    }
    #[cfg(not(windows))]
    {
        "linux-rainy-lens".into()
    }
}

pub fn normalize_key(input: &str) -> Option<String> {
    let raw: String = input
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_uppercase())
        .collect();
    if raw.len() != 17 || !raw.starts_with(KEY_PREFIX) {
        return None;
    }
    let body = &raw[5..];
    if !body.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let key = format!("RAINY-{}-{}-{}", &body[0..4], &body[4..8], &body[8..12]);
    key_format_ok(&key).then_some(key)
}

pub fn key_format_ok(key: &str) -> bool {
    let bytes = key.as_bytes();
    bytes.len() == 20
        && bytes.starts_with(b"RAINY-")
        && bytes[10] == b'-'
        && bytes[15] == b'-'
        && bytes[6..10]
            .iter()
            .chain(bytes[11..15].iter())
            .chain(bytes[16..20].iter())
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

fn decode_hex(input: &str) -> Option<Vec<u8>> {
    if !input.len().is_multiple_of(2) || !input.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = Vec::with_capacity(input.len() / 2);
    let bytes = input.as_bytes();
    for chunk in bytes.as_chunks::<2>().0 {
        let hi = hex_val(chunk[0])?;
        let lo = hex_val(chunk[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn verify_signature(payload: &str, signature_hex: &str, public_key_hex: &str) -> bool {
    let Some(pk) = decode_hex(public_key_hex) else {
        return false;
    };
    let Some(sig) = decode_hex(&signature_hex.to_ascii_lowercase()) else {
        return false;
    };
    if pk.len() != 32 || sig.len() != 64 {
        return false;
    }
    let Ok(pk_bytes) = <[u8; 32]>::try_from(pk.as_slice()) else {
        return false;
    };
    let Ok(sig_bytes) = <[u8; 64]>::try_from(sig.as_slice()) else {
        return false;
    };
    let Ok(key) = VerifyingKey::from_bytes(&pk_bytes) else {
        return false;
    };
    let signature = Signature::from_bytes(&sig_bytes);
    key.verify(payload.as_bytes(), &signature).is_ok()
}

pub fn parse_verified_token(
    payload: &str,
    signature: &str,
    machine_hash: &str,
    public_key_hex: &str,
) -> Result<Token, Decision> {
    if !verify_signature(payload, signature, public_key_hex) {
        return Err(Decision::Invalid);
    }
    let token: Token = serde_json::from_str(payload).map_err(|_| Decision::Invalid)?;
    if token.product != PRODUCT {
        return Err(Decision::Invalid);
    }
    if let Some(license_product) = token.license_product.as_deref() {
        if license_product != PRODUCT {
            return Err(Decision::Invalid);
        }
    }
    if token.machine_hash != machine_hash {
        return Err(Decision::Invalid);
    }
    Ok(token)
}

pub fn clock_rolled_back(now: u64, last_seen: u64) -> bool {
    last_seen > 0 && now.saturating_add(CLOCK_SKEW_SECS) < last_seen
}

pub fn evaluate_token(token: &Token, now: u64, last_seen: u64) -> Decision {
    if clock_rolled_back(now, last_seen) {
        return Decision::ClockRollback;
    }
    match token.status.as_str() {
        "revoked" => Decision::Revoked,
        "expired" => Decision::Expired,
        "trial" | "active" => {
            if token.expires_at.is_some_and(|exp| now >= exp) {
                return Decision::Expired;
            }
            if now >= token.offline_grace_until {
                return Decision::NeedOnline;
            }
            Decision::Allowed
        }
        _ => Decision::Invalid,
    }
}

pub fn remaining_label(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days} өдөр {hours} цаг")
    } else if hours > 0 {
        format!("{hours} цаг {minutes} мин")
    } else {
        format!("{minutes} мин")
    }
}

pub fn status_line(token: Option<&Token>, decision: Decision, now: u64) -> String {
    match decision {
        Decision::Allowed => {
            let Some(token) = token else {
                return "Лиценз шалгаж байна…".into();
            };
            if token.status == "trial" {
                let left = token
                    .expires_at
                    .map(|exp| exp.saturating_sub(now))
                    .unwrap_or(token.remaining_seconds);
                format!("Туршилт: {}", remaining_label(left))
            } else {
                "Идэвхтэй лиценз".into()
            }
        }
        Decision::Expired | Decision::Revoked => "Хугацаа дууссан".into(),
        Decision::NeedOnline | Decision::ClockRollback => "Онлайн шалгалт хэрэгтэй".into(),
        Decision::Missing => "Туршилт эхлээгүй".into(),
        Decision::Invalid => "Лиценз баталгаажаагүй".into(),
    }
}

pub fn error_message(code: &str, server_message: Option<&str>) -> String {
    let mapped = match code {
        "PRODUCT_MISMATCH" | "product_mismatch" => {
            Some("Энэ түлхүүр Rainy Lens-д зориулагдаагүй. RainyDive түлхүүр энд ажиллахгүй.")
        }
        "MAX_DEVICES" => Some("Энэ лиценз төхөөрөмжийн хязгаарт хүрсэн."),
        "EXPIRED" => Some("Лицензийн хугацаа дууссан."),
        "REVOKED" => Some("Лиценз цуцлагдсан."),
        "NOT_FOUND" => Some("Лицензийн түлхүүр олдсонгүй."),
        "INVALID_KEY" => {
            Some("Лицензийн түлхүүрийн формат буруу. RAINY-XXXX-XXXX-XXXX гэж оруулна уу.")
        }
        "INVALID_MACHINE" => Some("Энэ компьютерийн мэдээлэл буруу байна."),
        "NOT_ACTIVATED" => Some("Энэ компьютер дээр лиценз идэвхжээгүй байна."),
        "NETWORK" => Some("Лицензийн сервертэй холбогдож чадсангүй. Интернэтээ шалгана уу."),
        _ => None,
    };
    let body = mapped
        .map(str::to_string)
        .or_else(|| server_message.map(str::to_string))
        .unwrap_or_else(|| "Лицензийн үйлдэл амжилтгүй.".into());
    format!("{body}\n\n{CONTACT}")
}

pub fn license_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(base) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(base).join("RainyLens");
        }
    }
    std::env::temp_dir().join("RainyLens")
}

pub fn license_path() -> PathBuf {
    license_dir().join("license.json")
}

pub fn load_cache(path: &Path) -> Option<CachedLicense> {
    let text = fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(CachedLicense {
        payload: value.get("payload")?.as_str()?.to_string(),
        signature: value.get("signature")?.as_str()?.to_string(),
        license_key: value
            .get("license_key")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .filter(|s| !s.is_empty()),
        last_seen_unix: value
            .get("last_seen_unix")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
    })
}

pub fn save_cache(path: &Path, cache: &CachedLicense) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let body = serde_json::json!({
        "payload": cache.payload,
        "signature": cache.signature,
        "license_key": cache.license_key,
        "last_seen_unix": cache.last_seen_unix,
    });
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(&body)?)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn snapshot_from_cache(
    cache: Option<&CachedLicense>,
    machine: &str,
    now: u64,
    first_run_offline: bool,
) -> Snapshot {
    let Some(cache) = cache else {
        return Snapshot {
            allowed: false,
            licensed: false,
            decision: Decision::Missing,
            status_line: status_line(None, Decision::Missing, now),
            detail: if first_run_offline {
                FIRST_RUN_OFFLINE.into()
            } else {
                CONTACT.into()
            },
            first_run_offline,
        };
    };
    match parse_verified_token(&cache.payload, &cache.signature, machine, PUBLIC_KEY_HEX) {
        Ok(token) => {
            let decision = evaluate_token(&token, now, cache.last_seen_unix);
            let licensed = token.status == "active"
                || cache.license_key.as_deref().is_some_and(|k| !k.is_empty());
            let mut detail = status_line(Some(&token), decision, now);
            if let Some(plan) = token.plan.as_deref().filter(|s| !s.is_empty()) {
                if token.status == "active" {
                    detail.push_str(&format!("\nТөлөвлөгөө: {plan}"));
                }
            }
            if let Some(name) = token.customer_name.as_deref().filter(|s| !s.is_empty()) {
                detail.push_str(&format!("\nХэрэглэгч: {name}"));
            }
            if token.started_at.is_some() && token.status == "trial" {
                detail.push_str("\n3 өдрийн үнэгүй туршилт");
            }
            if decision == Decision::NeedOnline {
                detail.push_str("\nОфлайн хугацаа дууссан тул интернэтээр шалгана уу.");
            }
            if decision == Decision::ClockRollback {
                detail.push_str("\nСистемийн цаг буцсан тул онлайнаар дахин шалгана уу.");
            }
            Snapshot {
                allowed: decision == Decision::Allowed,
                licensed,
                decision,
                status_line: status_line(Some(&token), decision, now),
                detail,
                first_run_offline: false,
            }
        }
        Err(decision) => Snapshot {
            allowed: false,
            licensed: cache.license_key.is_some(),
            decision,
            status_line: status_line(None, decision, now),
            detail: CONTACT.into(),
            first_run_offline: false,
        },
    }
}

#[cfg(windows)]
impl Service {
    pub fn start() -> Self {
        let machine = machine_hash();
        let cache = load_cache(&license_path());
        let now = now_unix();
        let snapshot = snapshot_from_cache(cache.as_ref(), &machine, now, cache.is_none());
        let service = Self {
            inner: Arc::new(Mutex::new(Inner {
                snapshot,
                cache,
                notice: None,
                machine_hash: machine,
            })),
        };
        service.spawn_refresh(RefreshKind::Startup);
        service
    }

    pub fn snapshot(&self) -> Snapshot {
        self.inner
            .lock()
            .map(|g| g.snapshot.clone())
            .unwrap_or_default()
    }

    pub fn allowed(&self) -> bool {
        self.snapshot().allowed
    }

    pub fn take_notice(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|mut g| g.notice.take())
    }

    pub fn request_check(&self) {
        self.spawn_refresh(RefreshKind::Manual);
    }

    pub fn activate_now(&self, key: &str) {
        self.activate_blocking(key);
    }

    pub fn deactivate_async(&self) {
        let this = self.clone();
        std::thread::spawn(move || this.deactivate_blocking());
    }

    fn spawn_refresh(&self, kind: RefreshKind) {
        let this = self.clone();
        std::thread::spawn(move || this.refresh_blocking(kind));
    }

    fn refresh_blocking(&self, kind: RefreshKind) {
        let (machine, cache) = {
            let Ok(guard) = self.inner.lock() else {
                return;
            };
            (guard.machine_hash.clone(), guard.cache.clone())
        };
        let result = if let Some(key) = cache.as_ref().and_then(|c| c.license_key.clone()) {
            post_license("/v1/license/verify", &machine, Some(&key), None)
        } else if cache.is_some() {
            match post_trial_status(&machine) {
                Ok(reply) if reply.started => Ok(reply),
                Ok(_) => post_trial_start(&machine),
                Err(err) => Err(err),
            }
        } else {
            post_trial_start(&machine)
        };
        match result {
            Ok(reply) => self.apply_reply(reply, cache.and_then(|c| c.license_key), None),
            Err(err) => {
                if let Ok(mut guard) = self.inner.lock() {
                    let now = now_unix();
                    let first_offline = guard.cache.is_none();
                    guard.snapshot =
                        snapshot_from_cache(guard.cache.as_ref(), &machine, now, first_offline);
                    if first_offline {
                        guard.notice = Some(FIRST_RUN_OFFLINE.into());
                    } else if matches!(kind, RefreshKind::Manual) {
                        guard.notice = Some(error_message("NETWORK", Some(&err)));
                    }
                }
            }
        }
    }

    fn activate_blocking(&self, raw_key: &str) {
        let Some(key) = normalize_key(raw_key) else {
            if let Ok(mut guard) = self.inner.lock() {
                guard.notice = Some(error_message("INVALID_KEY", None));
            }
            return;
        };
        let machine = self
            .inner
            .lock()
            .map(|g| g.machine_hash.clone())
            .unwrap_or_else(|_| machine_hash());
        match post_license(
            "/v1/license/activate",
            &machine,
            Some(&key),
            Some(&device_label()),
        ) {
            Ok(reply) => self.apply_reply(reply, Some(key), Some("Лиценз идэвхжлээ.".into())),
            Err(err) => {
                if let Ok(mut guard) = self.inner.lock() {
                    guard.notice = Some(err);
                }
            }
        }
    }

    fn deactivate_blocking(&self) {
        let (machine, key) = {
            let Ok(guard) = self.inner.lock() else {
                return;
            };
            (
                guard.machine_hash.clone(),
                guard.cache.as_ref().and_then(|c| c.license_key.clone()),
            )
        };
        let Some(key) = key else {
            if let Ok(mut guard) = self.inner.lock() {
                guard.notice = Some("Идэвхтэй лиценз алга.".into());
            }
            return;
        };
        match post_deactivate(&machine, &key) {
            Ok(()) => match post_trial_status(&machine) {
                Ok(reply) if reply.started && reply.payload.is_some() => self.apply_reply(
                    reply,
                    None,
                    Some("Энэ компьютерээс лицензийг салгалаа.".into()),
                ),
                _ => {
                    if let Ok(mut guard) = self.inner.lock() {
                        guard.cache = None;
                        let _ = fs::remove_file(license_path());
                        guard.snapshot = snapshot_from_cache(None, &machine, now_unix(), false);
                        guard.notice = Some("Энэ компьютерээс лицензийг салгалаа.".into());
                    }
                    self.spawn_refresh(RefreshKind::Startup);
                }
            },
            Err(err) => {
                if let Ok(mut guard) = self.inner.lock() {
                    guard.notice = Some(err);
                }
            }
        }
    }

    fn apply_reply(
        &self,
        reply: ServerReply,
        license_key: Option<String>,
        ok_notice: Option<String>,
    ) {
        let machine = self
            .inner
            .lock()
            .map(|g| g.machine_hash.clone())
            .unwrap_or_default();
        let Some(payload) = reply.payload else {
            if let Ok(mut guard) = self.inner.lock() {
                guard.notice = Some(error_message("NETWORK", None));
            }
            return;
        };
        let Some(signature) = reply.signature else {
            if let Ok(mut guard) = self.inner.lock() {
                guard.notice = Some("Лицензийн гарын үсэг дутуу.".into());
            }
            return;
        };
        match parse_verified_token(&payload, &signature, &machine, PUBLIC_KEY_HEX) {
            Ok(token) => {
                let key = license_key.or(token.license_key.clone());
                let cache = CachedLicense {
                    payload,
                    signature,
                    license_key: key,
                    last_seen_unix: now_unix().max(token.server_time),
                };
                let _ = save_cache(&license_path(), &cache);
                if let Ok(mut guard) = self.inner.lock() {
                    guard.snapshot = snapshot_from_cache(Some(&cache), &machine, now_unix(), false);
                    guard.cache = Some(cache);
                    if let Some(msg) = ok_notice {
                        guard.notice = Some(format!("{msg}\n\n{CONTACT}"));
                    }
                }
            }
            Err(_) => {
                if let Ok(mut guard) = self.inner.lock() {
                    guard.notice = Some(error_message(
                        "PRODUCT_MISMATCH",
                        Some("Лицензийн хариу баталгаажсангүй."),
                    ));
                }
            }
        }
    }
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum RefreshKind {
    Startup,
    Manual,
}

#[cfg(windows)]
#[derive(Default)]
struct ServerReply {
    started: bool,
    payload: Option<String>,
    signature: Option<String>,
}

#[cfg(windows)]
fn parse_server_body(status: u16, body: &str) -> Result<ServerReply, String> {
    let value: serde_json::Value =
        serde_json::from_str(body).map_err(|_| error_message("NETWORK", None))?;
    if status >= 400 || value.get("ok") == Some(&serde_json::Value::Bool(false)) {
        let code = value
            .get("error_code")
            .and_then(|v| v.as_str())
            .unwrap_or("NETWORK");
        let message = value.get("message").and_then(|v| v.as_str());
        return Err(error_message(code, message));
    }
    Ok(ServerReply {
        started: value
            .get("started")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        payload: value
            .get("payload")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        signature: value
            .get("signature")
            .and_then(|v| v.as_str())
            .map(str::to_string),
    })
}

#[cfg(windows)]
fn post_trial_start(machine: &str) -> Result<ServerReply, String> {
    let body = serde_json::json!({
        "machine_hash": machine,
        "product": PRODUCT,
        "app_version": APP_VERSION,
    });
    let (status, text) = http_post("/v1/trial/start", &body.to_string())?;
    parse_server_body(status, &text)
}

#[cfg(windows)]
fn post_trial_status(machine: &str) -> Result<ServerReply, String> {
    let body = serde_json::json!({
        "machine_hash": machine,
        "product": PRODUCT,
    });
    let (status, text) = http_post("/v1/trial/status", &body.to_string())?;
    parse_server_body(status, &text)
}

#[cfg(windows)]
fn post_license(
    path: &str,
    machine: &str,
    key: Option<&str>,
    device_label: Option<&str>,
) -> Result<ServerReply, String> {
    let mut body = serde_json::json!({
        "license_key": key.unwrap_or(""),
        "machine_hash": machine,
        "product": PRODUCT,
    });
    if let Some(label) = device_label {
        body["device_label"] = serde_json::Value::String(label.to_string());
    }
    let (status, text) = http_post(path, &body.to_string())?;
    parse_server_body(status, &text)
}

#[cfg(windows)]
fn post_deactivate(machine: &str, key: &str) -> Result<(), String> {
    let body = serde_json::json!({
        "license_key": key,
        "machine_hash": machine,
        "product": PRODUCT,
    });
    let (status, text) = http_post("/v1/license/deactivate", &body.to_string())?;
    parse_server_body(status, &text).map(|_| ())
}

#[cfg(windows)]
fn device_label() -> String {
    #[cfg(windows)]
    {
        windows_computer_name().unwrap_or_else(|| "Windows PC".into())
    }
    #[cfg(not(windows))]
    {
        "linux-test".into()
    }
}

#[cfg(windows)]
fn http_post(path: &str, body: &str) -> Result<(u16, String), String> {
    winhttp_post(&api_base(), path, body).map_err(|e| error_message("NETWORK", Some(&e)))
}

#[cfg(windows)]
fn windows_machine_guid() -> Option<String> {
    use windows::{
        core::w,
        Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ},
    };
    unsafe {
        let mut buf = [0u16; 128];
        let mut size = (buf.len() * 2) as u32;
        let status = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Cryptography"),
            w!("MachineGuid"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        );
        if status.is_err() {
            return None;
        }
        let len = (size as usize / 2).saturating_sub(1).min(buf.len());
        let guid = String::from_utf16_lossy(&buf[..len]).trim().to_string();
        if guid.is_empty() {
            None
        } else {
            Some(guid)
        }
    }
}

#[cfg(windows)]
fn windows_computer_name() -> Option<String> {
    use windows::{core::PWSTR, Win32::System::WindowsProgramming::GetComputerNameW};
    unsafe {
        let mut buf = [0u16; 32];
        let mut size = buf.len() as u32;
        GetComputerNameW(PWSTR(buf.as_mut_ptr()), &mut size).ok()?;
        let name = String::from_utf16_lossy(&buf[..size as usize]);
        if name.is_empty() {
            None
        } else {
            Some(name)
        }
    }
}

#[cfg(windows)]
fn windows_fallback_material() -> String {
    use windows::{core::w, Win32::Storage::FileSystem::GetVolumeInformationW};
    let name = windows_computer_name().unwrap_or_else(|| "unknown-pc".into());
    let mut serial = 0u32;
    unsafe {
        let _ = GetVolumeInformationW(w!("C:\\"), None, Some(&mut serial), None, None, None);
    }
    format!("{name}:{serial:08x}")
}

#[cfg(windows)]
fn winhttp_post(base: &str, path: &str, body: &str) -> Result<(u16, String), String> {
    use windows::{
        core::{HSTRING, PCWSTR},
        Win32::Networking::WinHttp::{
            WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
            WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
            WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
            INTERNET_DEFAULT_HTTPS_PORT, INTERNET_DEFAULT_HTTP_PORT,
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPEN_REQUEST_FLAGS,
            WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
        },
    };

    struct Handle(*mut core::ffi::c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    let (https, host, port, prefix) = split_base(base)?;
    let object = format!("{prefix}{path}");
    unsafe {
        let session = Handle(WinHttpOpen(
            &HSTRING::from("RainyLens/1.2.0"),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHTTP session".into());
        }
        WinHttpSetTimeouts(session.0, 8000, 8000, 8000, 8000).map_err(|e| e.to_string())?;
        let connect = Handle(WinHttpConnect(
            session.0,
            &HSTRING::from(host),
            port.unwrap_or(if https {
                INTERNET_DEFAULT_HTTPS_PORT
            } else {
                INTERNET_DEFAULT_HTTP_PORT
            }),
            0,
        ));
        if connect.0.is_null() {
            return Err("WinHTTP connect".into());
        }
        let flags = if https {
            WINHTTP_FLAG_SECURE
        } else {
            WINHTTP_OPEN_REQUEST_FLAGS(0)
        };
        let request = Handle(WinHttpOpenRequest(
            connect.0,
            &HSTRING::from("POST"),
            &HSTRING::from(object),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        ));
        if request.0.is_null() {
            return Err("WinHTTP request".into());
        }
        let headers: Vec<u16> = "Content-Type: application/json\r\n"
            .encode_utf16()
            .collect();
        WinHttpSendRequest(
            request.0,
            Some(&headers),
            Some(body.as_ptr().cast()),
            body.len() as u32,
            body.len() as u32,
            0,
        )
        .map_err(|e| e.to_string())?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|e| e.to_string())?;
        let mut status = 0u32;
        let mut status_size = std::mem::size_of::<u32>() as u32;
        let mut index = 0u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast()),
            &mut status_size,
            &mut index,
        )
        .map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        loop {
            let mut avail = 0u32;
            WinHttpQueryDataAvailable(request.0, &mut avail).map_err(|e| e.to_string())?;
            if avail == 0 {
                break;
            }
            let start = bytes.len();
            bytes.resize(start + avail as usize, 0);
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                bytes[start..].as_mut_ptr().cast(),
                avail,
                &mut read,
            )
            .map_err(|e| e.to_string())?;
            bytes.truncate(start + read as usize);
            if bytes.len() > 1_000_000 {
                return Err("response too large".into());
            }
        }
        let text = String::from_utf8(bytes).map_err(|_| "utf8".to_string())?;
        Ok((status as u16, text))
    }
}

#[cfg(windows)]
fn split_base(base: &str) -> Result<(bool, String, Option<u16>, String), String> {
    let trimmed = base.trim().trim_end_matches('/');
    let (https, rest) = if let Some(rest) = trimmed.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        (false, rest)
    } else {
        return Err("license api url".into());
    };
    let (hostport, prefix) = rest.split_once('/').unwrap_or((rest, ""));
    let prefix = if prefix.is_empty() {
        String::new()
    } else {
        format!("/{prefix}")
    };
    let (host, port) = if let Some((host, port)) = hostport.rsplit_once(':') {
        if host.contains(']') || !host.contains(':') {
            (host.to_string(), port.parse().ok())
        } else {
            (hostport.to_string(), None)
        }
    } else {
        (hostport.to_string(), None)
    };
    if host.is_empty() {
        return Err("license api host".into());
    }
    Ok((https, host, port, prefix))
}

#[cfg(windows)]
pub unsafe fn show_dialog(owner: windows::Win32::Foundation::HWND, service: &Service) {
    license_ui::show(owner, service);
}

#[cfg(windows)]
mod license_ui {
    use super::{error_message, normalize_key, Decision, Service, CONTACT};
    use std::sync::{Arc, Mutex};
    use windows::{
        core::{w, HSTRING},
        Win32::{
            Foundation::*,
            Graphics::Gdi::*,
            System::LibraryLoader::GetModuleHandleW,
            UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
        },
    };

    const IDC_KEY: i32 = 101;
    const IDC_ACTIVATE: i32 = 102;
    const IDC_CHECK: i32 = 103;
    const IDC_DEACTIVATE: i32 = 104;
    const IDC_CLOSE: i32 = 105;
    const IDC_STATUS: i32 = 106;
    const IDC_DETAIL: i32 = 107;
    const WM_LICENSE_DONE: u32 = WM_APP + 40;

    struct DialogState {
        service: Service,
        busy: Arc<Mutex<bool>>,
        font: HFONT,
    }

    pub unsafe fn show(owner: HWND, service: &Service) {
        let class = w!("RainyLensLicense");
        let inst = HINSTANCE(
            GetModuleHandleW(None)
                .map(|h| h.0)
                .unwrap_or(std::ptr::null_mut()),
        );
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hInstance: inst,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as _),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        let state = Box::new(DialogState {
            service: service.clone(),
            busy: Arc::new(Mutex::new(false)),
            font: CreateFontW(-16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI")),
        });
        let hwnd = CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_TOPMOST,
            class,
            w!("RAINY LENS · Лиценз"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            500,
            420,
            owner,
            None,
            inst,
            Some(Box::into_raw(state).cast()),
        );
        let Ok(hwnd) = hwnd else {
            return;
        };
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        if !owner.is_invalid() {
            let _ = EnableWindow(owner, false);
        }
        let mut msg = MSG::default();
        while IsWindow(hwnd).as_bool() {
            let got = GetMessageW(&mut msg, None, 0, 0).0;
            if got <= 0 {
                if got == 0 {
                    PostQuitMessage(msg.wParam.0 as i32);
                }
                break;
            }
            if msg.message == WM_KEYDOWN && msg.wParam.0 == 27 {
                let _ = DestroyWindow(hwnd);
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !owner.is_invalid() {
            let _ = EnableWindow(owner, true);
            let _ = SetForegroundWindow(owner);
        }
    }

    unsafe extern "system" fn proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_NCCREATE {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            set_userdata(hwnd, create.lpCreateParams as isize);
        }
        let state = get_userdata(hwnd) as *mut DialogState;
        match msg {
            WM_CREATE => {
                if !state.is_null() {
                    build_controls(hwnd, &*state);
                    refresh_labels(hwnd, &*state);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                if state.is_null() {
                    return LRESULT(0);
                }
                let id = (wparam.0 as u32) & 0xffff;
                match id as i32 {
                    IDC_ACTIVATE => activate(hwnd, &*state),
                    IDC_CHECK => {
                        (*state).service.request_check();
                        set_text(hwnd, IDC_DETAIL, "Серверээс шалгаж байна…");
                    }
                    IDC_DEACTIVATE => {
                        (*state).service.deactivate_async();
                        set_text(hwnd, IDC_DETAIL, "Салгаж байна…");
                    }
                    IDC_CLOSE => {
                        let _ = DestroyWindow(hwnd);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_LICENSE_DONE => {
                if !state.is_null() {
                    if let Ok(mut busy) = (*state).busy.lock() {
                        *busy = false;
                    }
                    refresh_labels(hwnd, &*state);
                    if let Some(notice) = (*state).service.take_notice() {
                        set_text(hwnd, IDC_DETAIL, &notice);
                    }
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if !state.is_null() {
                    refresh_labels(hwnd, &*state);
                    if let Some(notice) = (*state).service.take_notice() {
                        set_text(hwnd, IDC_DETAIL, &notice);
                    }
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(hwnd, 1);
                if !state.is_null() {
                    let boxed = Box::from_raw(state);
                    if !boxed.font.is_invalid() {
                        let _ = DeleteObject(boxed.font);
                    }
                    set_userdata(hwnd, 0);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe fn build_controls(hwnd: HWND, state: &DialogState) {
        let _ = SetTimer(hwnd, 1, 400, None);
        create_static(hwnd, state, [16, 16, 450, 24], IDC_STATUS, "Лиценз");
        create_static(hwnd, state, [16, 44, 450, 72], IDC_DETAIL, CONTACT);
        create_static(
            hwnd,
            state,
            [16, 128, 450, 20],
            0,
            "Лицензийн түлхүүр (RAINY-XXXX-XXXX-XXXX)",
        );
        let edit = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            w!("EDIT"),
            w!(""),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            16,
            152,
            450,
            28,
            hwnd,
            HMENU(IDC_KEY as _),
            None,
            None,
        )
        .unwrap_or_default();
        apply_font(edit, state.font);
        create_button(hwnd, state, [16, 200, 140, 32], IDC_ACTIVATE, "Идэвхжүүлэх");
        create_button(hwnd, state, [168, 200, 100, 32], IDC_CHECK, "Шалгах");
        create_button(
            hwnd,
            state,
            [280, 200, 186, 32],
            IDC_DEACTIVATE,
            "Энэ компьютерээс салгах",
        );
        create_button(hwnd, state, [366, 330, 100, 32], IDC_CLOSE, "Хаах");
        create_static(hwnd, state, [16, 250, 450, 64], 0, CONTACT);
        let snap = state.service.snapshot();
        if let Ok(edit) = GetDlgItem(hwnd, IDC_KEY) {
            let _ = SetFocus(edit);
        }
        if !snap.licensed {
            if let Ok(btn) = GetDlgItem(hwnd, IDC_DEACTIVATE) {
                let _ = EnableWindow(btn, false);
            }
        }
    }

    unsafe fn create_static(hwnd: HWND, state: &DialogState, rect: [i32; 4], id: i32, text: &str) {
        let ctl = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            &HSTRING::from(text),
            WS_CHILD | WS_VISIBLE,
            rect[0],
            rect[1],
            rect[2],
            rect[3],
            hwnd,
            HMENU(id as _),
            None,
            None,
        )
        .unwrap_or_default();
        apply_font(ctl, state.font);
    }

    unsafe fn create_button(hwnd: HWND, state: &DialogState, rect: [i32; 4], id: i32, text: &str) {
        let ctl = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("BUTTON"),
            &HSTRING::from(text),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            rect[0],
            rect[1],
            rect[2],
            rect[3],
            hwnd,
            HMENU(id as _),
            None,
            None,
        )
        .unwrap_or_default();
        apply_font(ctl, state.font);
    }

    unsafe fn set_userdata(hwnd: HWND, ptr: isize) {
        #[cfg(target_pointer_width = "64")]
        {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr);
        }
        #[cfg(target_pointer_width = "32")]
        {
            let _ = SetWindowLongW(hwnd, GWLP_USERDATA, ptr as i32);
        }
    }

    unsafe fn get_userdata(hwnd: HWND) -> isize {
        #[cfg(target_pointer_width = "64")]
        {
            GetWindowLongPtrW(hwnd, GWLP_USERDATA)
        }
        #[cfg(target_pointer_width = "32")]
        {
            GetWindowLongW(hwnd, GWLP_USERDATA) as isize
        }
    }

    unsafe fn apply_font(hwnd: HWND, font: HFONT) {
        if !hwnd.is_invalid() && !font.is_invalid() {
            SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        }
    }

    unsafe fn set_text(hwnd: HWND, id: i32, text: &str) {
        if let Ok(ctl) = GetDlgItem(hwnd, id) {
            let _ = SetWindowTextW(ctl, &HSTRING::from(text));
        }
    }

    unsafe fn refresh_labels(hwnd: HWND, state: &DialogState) {
        let snap = state.service.snapshot();
        set_text(hwnd, IDC_STATUS, &snap.status_line);
        if let Ok(btn) = GetDlgItem(hwnd, IDC_DEACTIVATE) {
            let _ = EnableWindow(btn, snap.licensed);
        }
        if snap.first_run_offline || snap.decision != Decision::Allowed || snap.detail != CONTACT {
            set_text(hwnd, IDC_DETAIL, &snap.detail);
        }
    }

    unsafe fn activate(hwnd: HWND, state: &DialogState) {
        if state.busy.lock().map(|b| *b).unwrap_or(false) {
            return;
        }
        let mut buf = [0u16; 64];
        let n = if let Ok(edit) = GetDlgItem(hwnd, IDC_KEY) {
            GetWindowTextW(edit, &mut buf) as usize
        } else {
            0
        };
        let raw = String::from_utf16_lossy(&buf[..n]);
        if normalize_key(&raw).is_none() {
            set_text(hwnd, IDC_DETAIL, &error_message("INVALID_KEY", None));
            return;
        }
        if let Ok(mut busy) = state.busy.lock() {
            *busy = true;
        }
        set_text(hwnd, IDC_DETAIL, "Идэвхжүүлж байна…");
        let service = state.service.clone();
        let target = hwnd.0 as isize;
        std::thread::spawn(move || {
            service.activate_now(&raw);
            let hwnd = HWND(target as *mut _);
            let _ = PostMessageW(hwnd, WM_LICENSE_DONE, WPARAM(0), LPARAM(0));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    const TEST_SEED: [u8; 32] = [7u8; 32];
    const LIVE_PAYLOAD: &str = "{\"version\":1,\"product\":\"rainy-lens\",\"status\":\"trial\",\"machine_hash\":\"9b01839f8f23b65654a619e8ffcfe50cd15d4c630a594115b23ad5eb65025343\",\"license_key\":null,\"plan\":\"trial\",\"customer_name\":null,\"started_at\":1798228576,\"expires_at\":1798487776,\"offline_grace_until\":1798487776,\"remaining_seconds\":259200,\"server_time\":1798228576}";
    const LIVE_SIGNATURE: &str = "baa9a48bf356b89fff55c803237a5407b8879d5c64bf2860112b2c62ee280ac5c5c98a17c416481fa1770e4b4b57721e6badcb3ae878f96085c75e5d5d491500";
    const LIVE_MACHINE: &str = "9b01839f8f23b65654a619e8ffcfe50cd15d4c630a594115b23ad5eb65025343";

    fn signing_key() -> SigningKey {
        SigningKey::from_bytes(&TEST_SEED)
    }

    fn pubkey_hex(key: &SigningKey) -> String {
        key.verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn sign_payload(payload: &str) -> String {
        signing_key()
            .sign(payload.as_bytes())
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn token_json(product: &str, machine: &str, status: &str, expires: u64, grace: u64) -> String {
        format!(
            "{{\"product\":\"{product}\",\"status\":\"{status}\",\"machine_hash\":\"{machine}\",\"expires_at\":{expires},\"offline_grace_until\":{grace},\"remaining_seconds\":10,\"server_time\":100}}"
        )
    }

    #[test]
    fn live_server_signature_matches_embedded_key() {
        assert!(verify_signature(
            LIVE_PAYLOAD,
            LIVE_SIGNATURE,
            PUBLIC_KEY_HEX
        ));
        let token =
            parse_verified_token(LIVE_PAYLOAD, LIVE_SIGNATURE, LIVE_MACHINE, PUBLIC_KEY_HEX)
                .expect("live token");
        assert_eq!(token.product, PRODUCT);
        assert_eq!(token.status, "trial");
        assert!(token.license_key.is_none());
        assert_eq!(token.started_at, Some(1_798_228_576));
        assert_eq!(token.server_time, 1_798_228_576);
    }

    #[test]
    fn ed25519_rejects_tamper_and_wrong_key() {
        let payload = token_json(PRODUCT, "abc", "trial", 200, 200);
        let sig = sign_payload(&payload);
        let pk = pubkey_hex(&signing_key());
        assert!(verify_signature(&payload, &sig, &pk));
        let tampered = payload.replace("trial", "active");
        assert!(!verify_signature(&tampered, &sig, &pk));
        let other = SigningKey::from_bytes(&[9u8; 32]);
        assert!(!verify_signature(&payload, &sig, &pubkey_hex(&other)));
    }

    #[test]
    fn product_separation_and_machine_mismatch() {
        let machine = "aa";
        let good = token_json(PRODUCT, machine, "active", 500, 400);
        let sig = sign_payload(&good);
        let pk = pubkey_hex(&signing_key());
        assert!(parse_verified_token(&good, &sig, machine, &pk).is_ok());
        let other_product = token_json("rainydive", machine, "active", 500, 400);
        let other_sig = sign_payload(&other_product);
        assert_eq!(
            parse_verified_token(&other_product, &other_sig, machine, &pk).unwrap_err(),
            Decision::Invalid
        );
        assert_eq!(
            parse_verified_token(&good, &sig, "bb", &pk).unwrap_err(),
            Decision::Invalid
        );
    }

    #[test]
    fn offline_grace_and_expiration() {
        let token = Token {
            product: PRODUCT.into(),
            status: "trial".into(),
            machine_hash: "m".into(),
            license_key: None,
            license_product: None,
            plan: Some("trial".into()),
            customer_name: None,
            started_at: Some(0),
            expires_at: Some(1_000),
            offline_grace_until: 1_000,
            remaining_seconds: 10,
            server_time: 1,
        };
        assert_eq!(evaluate_token(&token, 999, 900), Decision::Allowed);
        assert_eq!(evaluate_token(&token, 1_000, 900), Decision::Expired);
        let mut active = token.clone();
        active.status = "active".into();
        active.expires_at = Some(10_000);
        active.offline_grace_until = 2_000;
        assert_eq!(evaluate_token(&active, 1_500, 1_400), Decision::Allowed);
        assert_eq!(evaluate_token(&active, 2_000, 1_400), Decision::NeedOnline);
        active.status = "revoked".into();
        assert_eq!(evaluate_token(&active, 1_500, 1_400), Decision::Revoked);
        active.status = "expired".into();
        assert_eq!(evaluate_token(&active, 1_500, 1_400), Decision::Expired);
    }

    #[test]
    fn clock_rollback_requires_online() {
        assert!(!clock_rolled_back(1_000, 1_200));
        assert!(clock_rolled_back(800, 1_200));
        let token = Token {
            product: PRODUCT.into(),
            status: "active".into(),
            machine_hash: "m".into(),
            license_key: Some("RAINY-AAAA-BBBB-CCCC".into()),
            license_product: Some(PRODUCT.into()),
            plan: Some("pro".into()),
            customer_name: Some("Test".into()),
            started_at: Some(1),
            expires_at: None,
            offline_grace_until: 50_000,
            remaining_seconds: 10,
            server_time: 1,
        };
        assert_eq!(evaluate_token(&token, 800, 1_200), Decision::ClockRollback);
        assert_eq!(evaluate_token(&token, 1_200, 1_200), Decision::Allowed);
    }

    #[test]
    fn key_normalization_and_format() {
        assert_eq!(
            normalize_key(" rainy-ab12-cd34-ef56 ").as_deref(),
            Some("RAINY-AB12-CD34-EF56")
        );
        assert_eq!(
            normalize_key("RAINYAB12CD34EF56").as_deref(),
            Some("RAINY-AB12-CD34-EF56")
        );
        assert!(key_format_ok("RAINY-AB12-CD34-EF56"));
        assert!(!key_format_ok("RAINY-AB12-CD34-EF5"));
        assert!(normalize_key("DIVE-AB12-CD34-EF56").is_none());
        assert!(normalize_key("RAINY-AB1-CD34-EF56").is_none());
    }

    #[test]
    fn machine_hash_is_stable_sha256() {
        let hash = machine_hash();
        assert_eq!(hash.len(), 64);
        assert!(hash
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        assert_eq!(hash, machine_hash());
        assert_eq!(
            machine_hash_from_material("guid"),
            sha256_hex(b"rainy-lens-v1:guid")
        );
    }

    #[test]
    fn status_errors_and_snapshot_helpers() {
        assert_eq!(APP_VERSION, "1.2.0");
        assert!(DEFAULT_API.starts_with("https://"));
        assert!(CONTACT.contains("90220101"));
        assert!(FIRST_RUN_OFFLINE.contains("интернэт"));
        assert_eq!(remaining_label(90_000), "1 өдөр 1 цаг");
        assert!(status_line(None, Decision::Missing, 0).contains("Туршилт"));
        assert!(error_message("MAX_DEVICES", None).contains("хязгаар"));
        assert!(license_path().ends_with("license.json"));
        assert!(now_unix() > 0);
        let _ = api_base();
        let snap = snapshot_from_cache(None, "m", 1, true);
        assert_eq!(snap.decision, Decision::Missing);
        assert!(snap.first_run_offline);
        let cache = CachedLicense {
            payload: LIVE_PAYLOAD.into(),
            signature: LIVE_SIGNATURE.into(),
            license_key: None,
            last_seen_unix: 1_798_228_576,
        };
        let live = snapshot_from_cache(Some(&cache), LIVE_MACHINE, 1_798_228_576, false);
        assert!(live.allowed);
        assert!(!live.licensed);
        assert!(live.status_line.starts_with("Туршилт:"));
        assert!(!live.detail.is_empty());
    }

    #[test]
    fn cache_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rainy-license-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("license.json");
        let cache = CachedLicense {
            payload: LIVE_PAYLOAD.into(),
            signature: LIVE_SIGNATURE.into(),
            license_key: None,
            last_seen_unix: 42,
        };
        save_cache(&path, &cache).unwrap();
        let loaded = load_cache(&path).unwrap();
        assert_eq!(loaded.payload, LIVE_PAYLOAD);
        assert_eq!(loaded.signature, LIVE_SIGNATURE);
        assert_eq!(loaded.last_seen_unix, 42);
        let _ = fs::remove_dir_all(&dir);
    }
}
