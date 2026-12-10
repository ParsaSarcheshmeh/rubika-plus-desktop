use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPreferences {
    pub accent_color: String,
    pub wallpaper: String,
    pub font_size: u8,
    pub bubble_radius: u8,
    pub compact_mode: bool,
    pub send_on_enter: bool,
    pub sound_enabled: bool,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            accent_color: "#1e88e5".to_string(),
            wallpaper: "clean".to_string(),
            font_size: 14,
            bubble_radius: 16,
            compact_mode: false,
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
    pub ghost_mode: bool,
    pub strip_fingerprints: bool,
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
            ghost_mode: true,
            strip_fingerprints: true,
            theme: "light".to_string(),
            prefs: AppPreferences::default(),
        }
    }
}

fn config_dir() -> Result<PathBuf, String> {
    let base = dirs::config_dir().ok_or_else(|| "Cannot determine config directory".to_string())?;
    Ok(base.join("rubika-client-privacy"))
}

pub fn load_session() -> StoredSession {
    let Ok(dir) = config_dir() else {
        return StoredSession::default();
    };
    let Ok(raw) = fs::read_to_string(dir.join("session.json")) else {
        return StoredSession::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_session(session: &StoredSession) -> Result<(), String> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating config dir: {e}"))?;
    let path = dir.join("session.json");
    let json = serde_json::to_string_pretty(session).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("Failed writing session: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn wipe_all_local_data() -> Result<(), String> {
    let dir = config_dir()?;
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("Failed wiping local data: {e}"))?;
    }
    Ok(())
}
