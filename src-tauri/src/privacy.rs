use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;
use url::Url;

/// Domains strictly required for Rubika MessengerGo v6 communication.
pub const ALLOWED_RUBIKA_HOSTS: &[&str] = &[
    "getdcmess.iranlms.ir",
    "iranlms.ir",
    "web.rubika.ir",
    "rubika.ir",
    "botapi.rubika.ir",
];

/// Third-party analytics, crash-reporting, and ad telemetry hosts blocked unconditionally.
pub const BLOCKED_TELEMETRY_HOSTS: &[&str] = &[
    "www.googletagmanager.com",
    "googletagmanager.com",
    "www.google-analytics.com",
    "google-analytics.com",
    "analytics.google.com",
    "firebase.googleapis.com",
    "firebaseinstallations.googleapis.com",
    "firebaselogging-pa.googleapis.com",
    "firebaseremoteconfig.googleapis.com",
    "sentry.io",
    "crashlytics.com",
    "appmetrica.yandex.com",
    "fetch.adivery.com",
    "adivery.com",
    "tapsell.ir",
];

/// Protocol methods suppressed when Ghost Mode is active.
pub const GHOST_SUPPRESSED_METHODS: &[&str] = &["seenChats", "sendTyping", "setStatus"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedEvent {
    pub timestamp: String,
    pub target: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySnapshot {
    pub blocked_count: u64,
    pub allowed_count: u64,
    pub allowed_hosts: Vec<String>,
    pub blocked_hosts: Vec<String>,
    pub suppressed_methods: Vec<String>,
    pub recent_blocks: Vec<BlockedEvent>,
    pub ghost_mode: bool,
    pub strip_fingerprints: bool,
}

pub struct PrivacyFirewall {
    blocked_count: Mutex<u64>,
    allowed_count: Mutex<u64>,
    recent_blocks: Mutex<VecDeque<BlockedEvent>>,
    ghost_mode: Mutex<bool>,
    strip_fingerprints: Mutex<bool>,
}

impl Default for PrivacyFirewall {
    fn default() -> Self {
        Self::new()
    }
}

impl PrivacyFirewall {
    pub fn new() -> Self {
        Self {
            blocked_count: Mutex::new(0),
            allowed_count: Mutex::new(0),
            recent_blocks: Mutex::new(VecDeque::with_capacity(40)),
            ghost_mode: Mutex::new(true),
            strip_fingerprints: Mutex::new(true),
        }
    }

    pub fn set_ghost_mode(&self, enabled: bool) {
        if let Ok(mut g) = self.ghost_mode.lock() {
            *g = enabled;
        }
    }

    pub fn is_ghost_mode(&self) -> bool {
        self.ghost_mode.lock().map(|g| *g).unwrap_or(true)
    }

    pub fn set_strip_fingerprints(&self, enabled: bool) {
        if let Ok(mut s) = self.strip_fingerprints.lock() {
            *s = enabled;
        }
    }

    pub fn is_strip_fingerprints(&self) -> bool {
        self.strip_fingerprints.lock().map(|s| *s).unwrap_or(true)
    }

    fn record_block(&self, target: &str, reason: &str) {
        if let Ok(mut c) = self.blocked_count.lock() {
            *c += 1;
        }
        if let Ok(mut q) = self.recent_blocks.lock() {
            if q.len() >= 40 {
                q.pop_back();
            }
            q.push_front(BlockedEvent {
                timestamp: Utc::now().format("%H:%M:%S").to_string(),
                target: target.to_string(),
                reason: reason.to_string(),
            });
        }
    }

    fn record_allow(&self) {
        if let Ok(mut c) = self.allowed_count.lock() {
            *c += 1;
        }
    }

    pub fn check_url(&self, raw_url: &str) -> Result<Url, String> {
        let parsed = Url::parse(raw_url).map_err(|e| format!("Invalid URL: {e}"))?;
        match parsed.scheme() {
            "https" | "wss" => {}
            other => {
                self.record_block(raw_url, "Insecure non-TLS scheme blocked");
                return Err(format!("Blocked non-TLS scheme: {other}"));
            }
        }

        let host = parsed
            .host_str()
            .ok_or_else(|| "URL missing host".to_string())?
            .to_ascii_lowercase();

        if is_host_in_list(&host, BLOCKED_TELEMETRY_HOSTS) {
            self.record_block(&host, "Telemetry / analytics / ad host blocked");
            return Err(format!("PrivacyFirewall blocked telemetry host: {host}"));
        }

        if !is_host_in_list(&host, ALLOWED_RUBIKA_HOSTS) {
            self.record_block(&host, "Host not on Rubika allowlist");
            return Err(format!(
                "PrivacyFirewall blocked non-allowlisted host: {host}"
            ));
        }

        self.record_allow();
        Ok(parsed)
    }

    pub fn check_method(&self, method: &str) -> Result<(), String> {
        if self.is_ghost_mode() && GHOST_SUPPRESSED_METHODS.contains(&method) {
            self.record_block(method, "Suppressed by Ghost Mode");
            return Err(format!("Ghost Mode suppressed method: {method}"));
        }
        Ok(())
    }

    pub fn record_telemetry_probe(&self, target: &str, reason: &str) {
        self.record_block(target, reason);
    }

    pub fn snapshot(&self) -> PrivacySnapshot {
        PrivacySnapshot {
            blocked_count: self.blocked_count.lock().map(|c| *c).unwrap_or(0),
            allowed_count: self.allowed_count.lock().map(|c| *c).unwrap_or(0),
            allowed_hosts: ALLOWED_RUBIKA_HOSTS.iter().map(|s| s.to_string()).collect(),
            blocked_hosts: BLOCKED_TELEMETRY_HOSTS
                .iter()
                .map(|s| s.to_string())
                .collect(),
            suppressed_methods: GHOST_SUPPRESSED_METHODS
                .iter()
                .map(|s| s.to_string())
                .collect(),
            recent_blocks: self
                .recent_blocks
                .lock()
                .map(|q| q.iter().cloned().collect())
                .unwrap_or_default(),
            ghost_mode: self.is_ghost_mode(),
            strip_fingerprints: self.is_strip_fingerprints(),
        }
    }
}

fn is_host_in_list(host: &str, list: &[&str]) -> bool {
    list.iter().any(|entry| {
        let e = entry.to_ascii_lowercase();
        host == e || host.ends_with(&format!(".{e}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_core_rubika_hosts() {
        let fw = PrivacyFirewall::new();
        assert!(fw.check_url("https://getdcmess.iranlms.ir/").is_ok());
        assert!(fw.check_url("https://messengerg2c777.iranlms.ir/").is_ok());
        assert!(fw.check_url("wss://g2socket27.iranlms.ir:443").is_ok());
    }

    #[test]
    fn blocks_telemetry_and_ghost_methods() {
        let fw = PrivacyFirewall::new();
        assert!(fw.check_url("https://fetch.adivery.com/v1").is_err());
        assert!(fw.check_url("https://sentry.io/api/1/store/").is_err());
        assert!(fw.check_method("seenChats").is_err());
        assert!(fw.check_method("getChats").is_ok());
    }
}
