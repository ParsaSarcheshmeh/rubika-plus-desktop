use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

static APP_DATA_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();
static APP_CACHE_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

pub fn init_mobile_dirs(data_dir: Option<PathBuf>, cache_dir: Option<PathBuf>) {
    if let Some(d) = data_dir {
        let _ = APP_DATA_OVERRIDE.set(d);
    }
    if let Some(c) = cache_dir {
        let _ = APP_CACHE_OVERRIDE.set(c);
    }
}

pub fn downloads_dir() -> PathBuf {
    if let Some(dl) = dirs::download_dir() {
        return dl;
    }
    if let Some(base) = APP_DATA_OVERRIDE.get() {
        let dir = base.join("Downloads");
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    dirs::home_dir().unwrap_or_else(std::env::temp_dir).join("Downloads")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPreferences {
    pub accent_color: String,
    pub bubble_theme: String,
    pub wallpaper: String,
    pub wallpaper_opacity: u8,
    pub wallpaper_seed: u32,
    pub wallpaper_scale: u16,
    pub wallpaper_color: String,
    pub wallpaper_bg: String,
    pub font_family: String,
    pub font_size: u8,
    pub bubble_radius: u8,
    pub compact_mode: bool,
    pub animations_enabled: bool,
    pub show_hover_tools: bool,
    pub show_titlebar_status: bool,
    pub privacy_blur: bool,
    pub guard_links: bool,
    pub auto_lock_mins: u32,
    pub auto_load_media: bool,
    pub send_on_enter: bool,
    pub sound_enabled: bool,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            accent_color: "#1e88e5".to_string(),
            bubble_theme: "brand".to_string(),
            wallpaper: "doodles".to_string(),
            wallpaper_opacity: 10,
            wallpaper_seed: 42,
            wallpaper_scale: 100,
            wallpaper_color: "auto".to_string(),
            wallpaper_bg: String::new(),
            font_family: "vazirmatn".to_string(),
            font_size: 14,
            bubble_radius: 16,
            compact_mode: false,
            animations_enabled: true,
            show_hover_tools: true,
            show_titlebar_status: true,
            privacy_blur: false,
            guard_links: true,
            auto_lock_mins: 0,
            auto_load_media: true,
            send_on_enter: true,
            sound_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StoredSession {
    pub mode: String, // "user" | "bot" | "preview"
    pub phone: String,
    pub auth: Option<String>,
    pub private_key_pem: Option<String>,
    pub bot_token: Option<String>,
    pub api_url: Option<String>,
    pub socket_url: Option<String>,
    pub display_name: Option<String>,
    pub user_guid: Option<String>,
    pub device_hash_hex: String,
    pub ghost_mode: bool,
    pub strip_fingerprints: bool,
    pub has_pin: bool,
    pub theme: String,
    pub prefs: AppPreferences,
}

impl Default for StoredSession {
    fn default() -> Self {
        Self {
            mode: String::new(),
            phone: String::new(),
            auth: None,
            private_key_pem: None,
            bot_token: None,
            api_url: None,
            socket_url: None,
            display_name: None,
            user_guid: None,
            device_hash_hex: generate_anon_device_hash(),
            ghost_mode: true,
            strip_fingerprints: true,
            has_pin: false,
            theme: "light".to_string(),
            prefs: AppPreferences::default(),
        }
    }
}

fn config_dir() -> Result<PathBuf, String> {
    if let Some(base) = APP_DATA_OVERRIDE.get() {
        return Ok(base.join("rubika-client-privacy"));
    }
    let base = dirs::config_dir().ok_or_else(|| "Cannot determine config directory".to_string())?;
    Ok(base.join("rubika-client-privacy"))
}

pub fn media_cache_dir() -> Result<PathBuf, String> {
    let base = APP_CACHE_OVERRIDE
        .get()
        .cloned()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("rubika-client-media");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating cache dir: {e}"))?;
    Ok(dir)
}

pub fn media_cache_bytes() -> u64 {
    let Ok(dir) = media_cache_dir() else {
        return 0;
    };
    fs::read_dir(dir)
        .ok()
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| e.metadata().ok().map(|m| m.len()))
                .sum()
        })
        .unwrap_or(0)
}

pub fn clear_media_cache_files() -> Result<u64, String> {
    let dir = media_cache_dir()?;
    let freed = media_cache_bytes();
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| format!("Failed recreating cache dir: {e}"))?;
    }
    Ok(freed)
}

fn pin_path() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("pin.lock"))
}

fn apply_private_perms(path: &PathBuf) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}

fn hash_pin_salted(salt: &str, pin: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("rubika-client:{salt}:{pin}").as_bytes());
    hex::encode(hasher.finalize())
}

pub fn set_pin_secret(pin: Option<&str>) -> Result<bool, String> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating config dir: {e}"))?;
    let p_path = pin_path()?;
    match pin {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.len() < 4 {
                return Err("رمز عبور باید حداقل ۴ کاراکتر باشد".to_string());
            }
            let salt_bytes: [u8; 16] = rand::random();
            let salt = hex::encode(salt_bytes);
            let digest = hash_pin_salted(&salt, trimmed);
            fs::write(&p_path, format!("{salt}:{digest}")).map_err(|e| e.to_string())?;
            apply_private_perms(&p_path);
            Ok(true)
        }
        None => {
            if p_path.exists() {
                let _ = fs::remove_file(&p_path);
            }
            Ok(false)
        }
    }
}

pub fn verify_pin_secret(pin: &str) -> bool {
    let Ok(p_path) = pin_path() else {
        return false;
    };
    let Ok(content) = fs::read_to_string(p_path) else {
        return true;
    };
    let Some((salt, expected)) = content.trim().split_once(':') else {
        return false;
    };
    hash_pin_salted(salt, pin.trim()) == expected
}

pub fn load_session() -> StoredSession {
    let Ok(dir) = config_dir() else {
        return StoredSession::default();
    };
    let Ok(raw) = fs::read_to_string(dir.join("session.json")) else {
        return StoredSession::default();
    };
    let mut s: StoredSession = serde_json::from_str(&raw).unwrap_or_default();
    if s.device_hash_hex.is_empty() {
        s.device_hash_hex = generate_anon_device_hash();
    }
    s.has_pin = pin_path().map(|p| p.exists()).unwrap_or(false);
    s
}

pub fn save_session(session: &StoredSession) -> Result<(), String> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating config dir: {e}"))?;
    let path = dir.join("session.json");
    let json = serde_json::to_string_pretty(session).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("Failed writing session: {e}"))?;
    apply_private_perms(&path);
    Ok(())
}

pub fn wipe_all_local_data() -> Result<(), String> {
    let dir = config_dir()?;
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("Failed wiping local data: {e}"))?;
    }
    if let Ok(cache) = media_cache_dir() {
        if cache.exists() {
            let _ = fs::remove_dir_all(&cache);
        }
    }
    Ok(())
}

pub fn generate_anon_device_hash() -> String {
    let bytes: [u8; 32] = rand::random();
    hex::encode(bytes)
}
