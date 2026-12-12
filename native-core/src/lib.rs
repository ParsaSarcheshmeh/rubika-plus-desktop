pub mod auth;
pub mod rubika_crypto;
pub mod live_sync;
pub use auth::AuthState;

use chrono::Local;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use url::Url;

fn default_true() -> bool {
    true
}

fn default_auto_lock_mins() -> u32 {
    5
}

fn default_auto_sync_secs() -> u32 {
    30
}

fn default_density() -> String {
    "comfortable".to_string()
}

fn default_double_tap_emoji() -> String {
    "❤️".to_string()
}

fn default_swipe_left() -> String {
    "archive".to_string()
}

fn default_swipe_right() -> String {
    "pin".to_string()
}

fn default_date_label() -> String {
    "امروز".to_string()
}

fn default_accent_for_current_brand() -> String {
    match Brand::current() {
        Brand::Bale => "#00A884".to_string(),
        Brand::Rubika => "#4F6EF7".to_string(),
        Brand::Eitaa => "#EA6A2A".to_string(),
    }
}

fn default_bottom_nav_for_current_brand() -> bool {
    !matches!(Brand::current(), Brand::Eitaa)
}

fn default_stories_for_current_brand() -> bool {
    matches!(Brand::current(), Brand::Rubika)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Brand {
    Bale,
    Rubika,
    Eitaa,
}

impl Brand {
    pub fn current() -> Self {
        Self::Rubika
    }

    pub fn slug(self) -> &'static str {
        match self {
            Brand::Bale => "bale-plus",
            Brand::Rubika => "rubika-plus",
            Brand::Eitaa => "eitaa-plus",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Brand::Bale => "بله پلاس",
            Brand::Rubika => "روبیکا پلاس",
            Brand::Eitaa => "ایتا پلاس",
        }
    }

    pub fn meet_label(self) -> &'static str {
        match self {
            Brand::Bale => "ملاقات بله (Bale Meet)",
            Brand::Rubika => "ویس‌چت و تماس روبیکا",
            Brand::Eitaa => "تماس گروهی ایتا",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedEvent {
    pub timestamp: String,
    pub target: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyState {
    pub blocked_count: u64,
    pub allowed_count: u64,
    pub ghost_mode: bool,
    pub strip_fingerprints: bool,
    pub strip_exif: bool,
    pub exif_stripped_count: u64,
    pub anti_delete: bool,
    pub streamer_mode: bool,
    pub screen_shield: bool,
    pub allowed_hosts: Vec<String>,
    pub blocked_hosts: Vec<String>,
    pub recent_blocks: Vec<BlockedEvent>,
    #[serde(default = "default_true")]
    pub ghost_read: bool,
    #[serde(default = "default_true")]
    pub ghost_typing: bool,
    #[serde(default = "default_true")]
    pub ghost_online: bool,
    #[serde(default)]
    pub hide_phone: bool,
    #[serde(default = "default_true")]
    pub confirm_before_call: bool,
    #[serde(default = "default_true")]
    pub link_guard: bool,
    #[serde(default = "default_true")]
    pub edit_history: bool,
    #[serde(default)]
    pub pin_hash: Option<String>,
    #[serde(default = "default_auto_lock_mins")]
    pub auto_lock_mins: u32,
    #[serde(default)]
    pub muted_keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    pub count: u32,
    pub me: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub sender: String,
    pub text: String,
    pub time: String,
    pub outgoing: bool,
    pub read: bool,
    pub reply_to: Option<String>,
    pub reactions: Vec<Reaction>,
    pub bookmarked: bool,
    pub edited_previous: Option<String>,
    pub views: Option<String>,
    #[serde(default)]
    pub silent: bool,
    #[serde(default)]
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub forwarded_from: Option<String>,
    #[serde(default = "default_date_label")]
    pub date_label: String,
    #[serde(default)]
    pub edited: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dialog {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub category: String, // "private" | "group" | "channel" | "bot"
    pub handle: String,
    pub avatar_initials: String,
    pub avatar_hex: String,
    pub last_message: String,
    pub last_time: String,
    pub unread: u32,
    pub pinned: bool,
    pub favorite: bool,
    pub muted: bool,
    pub verified: bool,
    pub online: bool,
    pub local_note: String,
    pub messages: Vec<Message>,
    pub deleted_archive: Vec<Message>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub draft: String,
    #[serde(default)]
    pub pinned_message_id: Option<String>,
    #[serde(default)]
    pub marked_unread: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeetSession {
    pub call_id: String,
    pub room_title: String,
    pub chat_id: String,
    pub join_url: String,
    pub video: bool,
    pub muted: bool,
    pub participants: u32,
    pub started_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickSnippet {
    pub id: String,
    pub trigger: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatFolder {
    pub id: String,
    pub name: String,
    pub categories: Vec<String>,
    pub unread_only: bool,
    pub favorites_only: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedCard {
    pub id: String,
    pub label: String,
    pub card_number: String,
    pub bank_name: String,
    pub sheba: String,
    pub owner_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceRoomState {
    pub room_id: String,
    pub title: String,
    pub chat_id: String,
    pub speakers: Vec<String>,
    pub listeners: u32,
    pub hand_raised: bool,
    pub muted: bool,
    pub started_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StorageStats {
    pub dialogs_count: usize,
    pub messages_count: usize,
    pub bookmarks_count: usize,
    pub deleted_vault_count: usize,
    pub state_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPrefs {
    pub theme_skin: String,
    pub app_icon: String,
    pub wallpaper: String,
    pub fast_motion: bool,
    pub font_scale: f32,
    pub bubble_radius: u16,
    pub has_pin: bool,
    #[serde(default = "default_accent_for_current_brand")]
    pub accent_hex: String,
    #[serde(default = "default_density")]
    pub list_density: String, // "compact" | "comfortable" | "spacious"
    #[serde(default = "default_double_tap_emoji")]
    pub double_tap_emoji: String,
    #[serde(default = "default_swipe_left")]
    pub swipe_left_action: String, // "archive" | "pin" | "mute" | "unread" | "none"
    #[serde(default = "default_swipe_right")]
    pub swipe_right_action: String,
    #[serde(default = "default_true")]
    pub enter_to_send: bool,
    #[serde(default = "default_true")]
    pub group_messages: bool,
    #[serde(default)]
    pub show_seconds: bool,
    #[serde(default)]
    pub forward_no_quote: bool,
    #[serde(default = "default_auto_sync_secs")]
    pub auto_sync_secs: u32,
    #[serde(default = "default_stories_for_current_brand")]
    pub show_stories_strip: bool,
    #[serde(default = "default_bottom_nav_for_current_brand")]
    pub bottom_nav_enabled: bool,
    #[serde(default)]
    pub reading_sepia: bool,
}

impl Default for UserPrefs {
    fn default() -> Self {
        let brand = Brand::current();
        let (skin, wp, accent, stories, bottom_nav) = match brand {
            Brand::Bale => ("bale_pine_dark", "clean_solid", "#00A884", false, true),
            Brand::Rubika => ("rubika_cobalt_dark", "soft_gradient", "#4F6EF7", true, true),
            Brand::Eitaa => ("eitaa_warm_dark", "clean_solid", "#EA6A2A", false, false),
        };
        Self {
            theme_skin: skin.to_string(),
            app_icon: "jewel".to_string(),
            wallpaper: wp.to_string(),
            fast_motion: true,
            font_scale: 1.0,
            bubble_radius: 18,
            has_pin: false,
            accent_hex: accent.to_string(),
            list_density: "comfortable".to_string(),
            double_tap_emoji: "❤️".to_string(),
            swipe_left_action: "archive".to_string(),
            swipe_right_action: "pin".to_string(),
            enter_to_send: true,
            group_messages: true,
            show_seconds: false,
            forward_no_quote: false,
            auto_sync_secs: 30,
            show_stories_strip: stories,
            bottom_nav_enabled: bottom_nav,
            reading_sepia: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkCheckResult {
    pub clean_url: String,
    pub stripped_params: usize,
    pub host: String,
    pub risk: String, // "safe" | "caution" | "high"
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreSnapshot {
    pub brand: Brand,
    pub signed_in: bool,
    #[serde(default)]
    pub auth: AuthState,
    pub display_name: String,
    pub phone: String,
    pub device_hash: String,
    pub privacy: PrivacyState,
    pub prefs: UserPrefs,
    pub dialogs: Vec<Dialog>,
    pub active_meet: Option<MeetSession>,
    #[serde(default)]
    pub snippets: Vec<QuickSnippet>,
    #[serde(default)]
    pub folders: Vec<ChatFolder>,
    #[serde(default)]
    pub saved_cards: Vec<SavedCard>,
    #[serde(default)]
    pub voice_room: Option<VoiceRoomState>,
    #[serde(default)]
    pub storage_stats: StorageStats,
    #[serde(default)]
    pub last_synced_at: String,
}

pub fn detect_iranian_bank(card_raw: &str) -> &'static str {
    let digits: String = card_raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.starts_with("62198619") || digits.starts_with("62198610") {
        return "بلوبانک (سامان)";
    }
    if digits.len() < 6 {
        return "کارت بانکی شتاب";
    }
    match &digits[..6] {
        "603799" => "بانک ملی ایران",
        "610433" | "991975" => "بانک ملت",
        "621986" => "بانک سامان",
        "502229" | "639347" => "بانک پاسارگاد",
        "585983" | "627353" => "بانک تجارت",
        "603769" => "بانک صادرات ایران",
        "603770" | "639217" => "بانک کشاورزی",
        "589463" => "بانک رفاه کارگران",
        "504706" | "502806" => "بانک شهر",
        "636214" => "بانک آینده",
        "589210" => "بانک سپه",
        "627412" => "بانک اقتصاد نوین",
        "622106" | "639194" => "بانک پارسیان",
        "627381" => "بانک انصار",
        "627760" => "پست بانک ایران",
        "636795" => "بانک مرکزی",
        "505416" => "بانک گردشگری",
        "502908" => "بانک توسعه تعاون",
        "639599" => "بانک قوامین",
        "505785" => "بانک ایران زمین",
        "628023" => "بانک مسکن",
        "639370" => "بانک مهر اقتصاد",
        "606373" => "بانک قرض‌الحسنه مهر ایران",
        "504172" => "بانک رسالت",
        _ => "کارت شتاب",
    }
}

pub fn format_card_number(card_raw: &str) -> String {
    let digits: String = card_raw.chars().filter(|c| c.is_ascii_digit()).take(16).collect();
    digits
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("-")
}

pub fn luhn_valid(card_raw: &str) -> bool {
    let digits: Vec<u32> = card_raw
        .chars()
        .filter_map(|c| c.to_digit(10))
        .collect();
    if digits.len() != 16 {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            if i % 2 == 1 {
                let x = d * 2;
                if x > 9 { x - 9 } else { x }
            } else {
                d
            }
        })
        .sum();
    sum % 10 == 0
}

pub struct NativeCore {
    data_dir: Option<PathBuf>,
    state: Mutex<CoreSnapshot>,
}

static GLOBAL_CORE: OnceLock<NativeCore> = OnceLock::new();

impl NativeCore {
    pub fn global() -> &'static Self {
        GLOBAL_CORE.get_or_init(|| Self::new(None))
    }

    pub fn init_with_dir(data_dir: Option<PathBuf>) -> &'static Self {
        GLOBAL_CORE.get_or_init(|| Self::new(data_dir))
    }

    pub fn new(data_dir: Option<PathBuf>) -> Self {
        let brand = Brand::current();
        let mut initial =
            Self::load_from_disk(data_dir.as_ref()).unwrap_or_else(|| Self::default_snapshot(brand));
        Self::ensure_defaults(&mut initial);
        Self::refresh_storage_stats(&mut initial, data_dir.as_ref());
        Self {
            data_dir,
            state: Mutex::new(initial),
        }
    }

    fn ensure_defaults(snap: &mut CoreSnapshot) {
        if snap.snippets.is_empty() {
            snap.snippets = Self::default_snippets(snap.brand);
        }
        if snap.folders.is_empty() {
            snap.folders = Self::default_folders();
        }
        if snap.brand == Brand::Bale && snap.saved_cards.is_empty() {
            snap.saved_cards = Self::default_cards();
        }
    }

    fn storage_file(data_dir: Option<&PathBuf>) -> Option<PathBuf> {
        let base = data_dir
            .cloned()
            .or_else(dirs::config_dir)
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join(Brand::current().slug());
        let _ = fs::create_dir_all(&dir);
        Some(dir.join("native_state.json"))
    }

    fn lock_state(&self) -> std::sync::MutexGuard<'_, CoreSnapshot> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn refresh_storage_stats(snap: &mut CoreSnapshot, data_dir: Option<&PathBuf>) {
        let dialogs_count = snap.dialogs.len();
        let messages_count = snap.dialogs.iter().map(|d| d.messages.len()).sum();
        let bookmarks_count = snap
            .dialogs
            .iter()
            .map(|d| d.messages.iter().filter(|m| m.bookmarked).count())
            .sum();
        let deleted_vault_count = snap.dialogs.iter().map(|d| d.deleted_archive.len()).sum();
        let state_bytes = Self::storage_file(data_dir)
            .and_then(|p| fs::metadata(p).ok())
            .map(|m| m.len())
            .unwrap_or(0);
        snap.storage_stats = StorageStats {
            dialogs_count,
            messages_count,
            bookmarks_count,
            deleted_vault_count,
            state_bytes,
        };
    }

    fn load_from_disk(data_dir: Option<&PathBuf>) -> Option<CoreSnapshot> {
        let path = Self::storage_file(data_dir)?;
        let mut loaded = None;
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(snap) = serde_json::from_str::<CoreSnapshot>(&raw) {
                loaded = Some(snap);
            }
        }
        if loaded.is_none() {
            let bak = path.with_extension("json.bak");
            if let Ok(raw) = fs::read_to_string(&bak) {
                if let Ok(snap) = serde_json::from_str::<CoreSnapshot>(&raw) {
                    loaded = Some(snap);
                }
            }
        }
        if let Some(ref mut snap) = loaded {
            if !snap.signed_in && snap.auth.step != "phone" {
                snap.auth.step = "phone".to_string();
                snap.auth.transaction_hash = None;
                snap.auth.error_message = None;
                snap.auth.status_message =
                    "برای دریافت کد تایید جدید، شماره موبایل را تایید کنید.".to_string();
            }
        }
        loaded
    }

    fn persist(&self, snap: &mut CoreSnapshot) {
        Self::refresh_storage_stats(snap, self.data_dir.as_ref());
        if let Some(path) = Self::storage_file(self.data_dir.as_ref()) {
            if let Ok(json) = serde_json::to_string_pretty(snap) {
                let tmp = path.with_extension("json.tmp");
                let bak = path.with_extension("json.bak");
                if fs::write(&tmp, &json).is_ok() {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
                    }
                    if path.exists() {
                        let _ = fs::copy(&path, &bak);
                    }
                    let _ = fs::rename(&tmp, &path);
                }
                Self::refresh_storage_stats(snap, self.data_dir.as_ref());
            }
        }
    }

    fn default_snippets(brand: Brand) -> Vec<QuickSnippet> {
        let mut base = vec![
            QuickSnippet {
                id: "sn-1".into(),
                trigger: "/سلام".into(),
                body: "سلام وقت بخیر 🌱".into(),
            },
            QuickSnippet {
                id: "sn-2".into(),
                trigger: "/تایید".into(),
                body: "دریافت شد، با سپاس ✅".into(),
            },
            QuickSnippet {
                id: "sn-3".into(),
                trigger: "/جلسه".into(),
                body: "تا ۱۰ دقیقه دیگر آنلاین می‌شوم و هماهنگ می‌کنیم.".into(),
            },
        ];
        if brand == Brand::Bale {
            base.push(QuickSnippet {
                id: "sn-4".into(),
                trigger: "/کارت".into(),
                body: "شماره کارت برای واریز خدمت شما:".into(),
            });
        }
        base
    }

    fn default_folders() -> Vec<ChatFolder> {
        vec![
            ChatFolder {
                id: "all".into(),
                name: "همه".into(),
                categories: vec![],
                unread_only: false,
                favorites_only: false,
                enabled: true,
            },
            ChatFolder {
                id: "unread".into(),
                name: "خوانده‌نشده".into(),
                categories: vec![],
                unread_only: true,
                favorites_only: false,
                enabled: true,
            },
            ChatFolder {
                id: "private".into(),
                name: "شخصی".into(),
                categories: vec!["private".into()],
                unread_only: false,
                favorites_only: false,
                enabled: true,
            },
            ChatFolder {
                id: "group".into(),
                name: "گروه‌ها".into(),
                categories: vec!["group".into()],
                unread_only: false,
                favorites_only: false,
                enabled: true,
            },
            ChatFolder {
                id: "channel".into(),
                name: "کانال‌ها".into(),
                categories: vec!["channel".into()],
                unread_only: false,
                favorites_only: false,
                enabled: true,
            },
            ChatFolder {
                id: "favorites".into(),
                name: "علاقه‌مندی".into(),
                categories: vec![],
                unread_only: false,
                favorites_only: true,
                enabled: true,
            },
        ]
    }

    fn default_cards() -> Vec<SavedCard> {
        vec![SavedCard {
            id: "card-demo-1".into(),
            label: "کارت شخصی (نمونه)".into(),
            card_number: "6037-9975-0000-1234".into(),
            bank_name: "بانک ملی ایران".into(),
            sheba: "IR120170000000100234567890".into(),
            owner_name: "حساب شخصی".into(),
        }]
    }

    pub fn default_snapshot(brand: Brand) -> CoreSnapshot {
        let now = Local::now().format("%H:%M").to_string();
        let (allowed, blocked, recent) = match brand {
            Brand::Bale => (
                vec!["api.bale.ai".into(), "next-ws.bale.ai".into(), "meet.bale.ai".into()],
                vec![
                    "www.googletagmanager.com".into(),
                    "sentry.hamravesh.com".into(),
                    "bale.fanoos.v1.fanoos".into(),
                    "bale.report.v1.Report".into(),
                ],
                vec![
                    BlockedEvent {
                        timestamp: now.clone(),
                        target: "bale.fanoos.v1.fanoos".into(),
                        reason: "تله‌متری مسدود شد".into(),
                    },
                    BlockedEvent {
                        timestamp: now.clone(),
                        target: "sentry.hamravesh.com".into(),
                        reason: "گزارش‌گر خطا مسدود شد".into(),
                    },
                ],
            ),
            Brand::Rubika => (
                vec!["messengerg2c1.iranlms.ir".into(), "web.rubika.ir".into()],
                vec![
                    "www.googletagmanager.com".into(),
                    "fetch.adivery.com".into(),
                    "seenChats".into(),
                ],
                vec![
                    BlockedEvent {
                        timestamp: now.clone(),
                        target: "fetch.adivery.com".into(),
                        reason: "تبلیغات SDK مسدود شد".into(),
                    },
                    BlockedEvent {
                        timestamp: now.clone(),
                        target: "seenChats".into(),
                        reason: "تیک خوانده‌شدن در حالت روح متوقف شد".into(),
                    },
                ],
            ),
            Brand::Eitaa => (
                vec!["armita.eitaa.com".into(), "web.eitaa.com".into()],
                vec![
                    "etrack.eitaa.com".into(),
                    "plausible.eitaa.com".into(),
                    "crashReport".into(),
                    "statAd".into(),
                ],
                vec![
                    BlockedEvent {
                        timestamp: now.clone(),
                        target: "etrack.eitaa.com".into(),
                        reason: "ردیاب خطا مسدود شد".into(),
                    },
                    BlockedEvent {
                        timestamp: now.clone(),
                        target: "statAd".into(),
                        reason: "تله‌متری تبلیغاتی غیرفعال شد".into(),
                    },
                ],
            ),
        };

        let dialogs = Self::seed_dialogs(brand);

        let mut snap = CoreSnapshot {
            brand,
            signed_in: false,
            auth: AuthState::default(),
            display_name: format!("کاربر {}", brand.display_name()),
            phone: String::new(),
            device_hash: generate_anon_hash(),
            privacy: PrivacyState {
                blocked_count: recent.len() as u64 + 6,
                allowed_count: 14,
                ghost_mode: true,
                strip_fingerprints: true,
                strip_exif: true,
                exif_stripped_count: 2,
                anti_delete: true,
                streamer_mode: false,
                screen_shield: true,
                allowed_hosts: allowed,
                blocked_hosts: blocked,
                recent_blocks: recent,
                ghost_read: true,
                ghost_typing: true,
                ghost_online: true,
                hide_phone: false,
                confirm_before_call: true,
                link_guard: true,
                edit_history: true,
                pin_hash: None,
                auto_lock_mins: 5,
                muted_keywords: vec!["تبلیغات".into(), "وام فوری".into()],
            },
            prefs: UserPrefs::default(),
            dialogs,
            active_meet: None,
            snippets: Self::default_snippets(brand),
            folders: Self::default_folders(),
            saved_cards: if brand == Brand::Bale {
                Self::default_cards()
            } else {
                vec![]
            },
            voice_room: None,
            storage_stats: StorageStats::default(),
            last_synced_at: now,
        };
        Self::refresh_storage_stats(&mut snap, None);
        snap
    }

    fn make_msg(
        id: &str,
        sender: &str,
        text: &str,
        time: &str,
        outgoing: bool,
        date_label: &str,
    ) -> Message {
        Message {
            id: id.into(),
            sender: sender.into(),
            text: text.into(),
            time: time.into(),
            outgoing,
            read: true,
            reply_to: None,
            reactions: vec![],
            bookmarked: false,
            edited_previous: None,
            views: None,
            silent: false,
            scheduled_at: None,
            forwarded_from: None,
            date_label: date_label.into(),
            edited: false,
        }
    }

    fn seed_dialogs(brand: Brand) -> Vec<Dialog> {
        match brand {
            Brand::Bale => vec![
                Dialog {
                    id: "chat-1".into(),
                    title: "همکاران پروژه آلفا".into(),
                    subtitle: "۱۲ عضو • آنلاین".into(),
                    category: "group".into(),
                    handle: "@alpha_team".into(),
                    avatar_initials: "آل".into(),
                    avatar_hex: "#00A884".into(),
                    last_message: "فهرست تسویه و دنگ ناهار رو توی گروه فرستادم.".into(),
                    last_time: "14:22".into(),
                    unread: 2,
                    pinned: true,
                    favorite: true,
                    muted: false,
                    verified: false,
                    online: true,
                    local_note: "تحویل فاز دوم دوشنبه ساعت ۱۰ صبح".into(),
                    messages: vec![
                        Self::make_msg(
                            "m-1",
                            "نیما کریمی",
                            "سلام بچه‌ها، گزارش **فاز اول** آماده شده و توی `گزارش-مهر.pdf` قرار گرفت.",
                            "14:10",
                            false,
                            "امروز",
                        ),
                        Message {
                            id: "m-2".into(),
                            sender: "شما".into(),
                            text: "عالیه! فقط مبلغ سهم ناهار رو از بخش «کیف و کارت» حساب می‌کنم و همینجا می‌فرستم.".into(),
                            time: "14:16".into(),
                            outgoing: true,
                            read: true,
                            reply_to: Some("نیما کریمی: سلام بچه‌ها، گزارش فاز اول...".into()),
                            reactions: vec![Reaction { emoji: "👍".into(), count: 3, me: true }],
                            bookmarked: true,
                            edited_previous: None,
                            views: None,
                            silent: false,
                            scheduled_at: None,
                            forwarded_from: None,
                            date_label: "امروز".into(),
                            edited: false,
                        },
                        Self::make_msg(
                            "m-3",
                            "سارا محمدی",
                            "کد پیگیری محرمانه: ||4892-1190|| — برای تحویل بسته لازمه.",
                            "14:22",
                            false,
                            "امروز",
                        ),
                    ],
                    deleted_archive: vec![Self::make_msg(
                        "del-1",
                        "نیما کریمی",
                        "شماره فاکتور قبلی ۳۲۹۱ بود (حذف‌شده توسط فرستنده).",
                        "13:55",
                        false,
                        "امروز",
                    )],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: Some("m-1".into()),
                    marked_unread: false,
                },
                Dialog {
                    id: "chat-2".into(),
                    title: "مریم رضایی".into(),
                    subtitle: "آخرین بازدید به‌تازگی".into(),
                    category: "private".into(),
                    handle: "@maryam_r".into(),
                    avatar_initials: "مر".into(),
                    avatar_hex: "#0EA5E9".into(),
                    last_message: "شماره کارت بانک ملی رو فرستادم، رسید رو چک کن.".into(),
                    last_time: "13:05".into(),
                    unread: 1,
                    pinned: false,
                    favorite: true,
                    muted: false,
                    verified: false,
                    online: true,
                    local_note: String::new(),
                    messages: vec![Self::make_msg(
                        "m-201",
                        "مریم رضایی",
                        "شماره کارت بانک ملی رو فرستادم، رسید رو چک کن.",
                        "13:05",
                        false,
                        "امروز",
                    )],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: None,
                    marked_unread: false,
                },
                Dialog {
                    id: "chat-3".into(),
                    title: "ویترین کتابفروشی چشمه".into(),
                    subtitle: "۴۶.۲ هزار عضو • کانال رسمی".into(),
                    category: "channel".into(),
                    handle: "@cheshmeh_store".into(),
                    avatar_initials: "چش".into(),
                    avatar_hex: "#0D9488".into(),
                    last_message: "تازه‌های نشر پاییز با ارسال رایگان تا پایان هفته".into(),
                    last_time: "11:40".into(),
                    unread: 3,
                    pinned: false,
                    favorite: false,
                    muted: false,
                    verified: true,
                    online: false,
                    local_note: String::new(),
                    messages: vec![Message {
                        id: "m-301".into(),
                        sender: "ویترین کتابفروشی چشمه".into(),
                        text: "تازه‌های نشر پاییز با ارسال رایگان تا پایان هفته در ویترین بله موجود شد.\nhttps://cheshmeh.ir/fall?utm_source=bale".into(),
                        time: "11:40".into(),
                        outgoing: false,
                        read: false,
                        reply_to: None,
                        reactions: vec![Reaction { emoji: "❤️".into(), count: 84, me: false }],
                        bookmarked: false,
                        edited_previous: None,
                        views: Some("8.4K".into()),
                        silent: false,
                        scheduled_at: None,
                        forwarded_from: None,
                        date_label: "امروز".into(),
                        edited: false,
                    }],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: None,
                    marked_unread: false,
                },
                Self::saved_dialog_seed(),
            ],
            Brand::Rubika => vec![
                Dialog {
                    id: "chat-1".into(),
                    title: "گروه دوستانه سینما و کتاب".into(),
                    subtitle: "۳۴ عضو • آنلاین".into(),
                    category: "group".into(),
                    handle: "@cinema_circle".into(),
                    avatar_initials: "س".into(),
                    avatar_hex: "#4F6EF7".into(),
                    last_message: "امشب ساعت ۲۱ ویس‌چت نقد فیلم داریم، یادتون نره!".into(),
                    last_time: "18:15".into(),
                    unread: 3,
                    pinned: true,
                    favorite: true,
                    muted: false,
                    verified: false,
                    online: true,
                    local_note: "لینک نقد قسمت آخر در نشانک‌ها".into(),
                    messages: vec![
                        Self::make_msg(
                            "m-1",
                            "آرش",
                            "امشب ساعت ۲۱ توی تب **ویس‌چت** اتاق نقد فیلم باز می‌کنیم.",
                            "18:12",
                            false,
                            "امروز",
                        ),
                        Self::make_msg(
                            "m-2",
                            "شما",
                            "حتماً هستم، اسپویل آخر داستان رو بذاریم آخر جلسه ||قهرمان برمی‌گرده||.",
                            "18:15",
                            true,
                            "امروز",
                        ),
                    ],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: Some("m-1".into()),
                    marked_unread: false,
                },
                Dialog {
                    id: "chat-2".into(),
                    title: "کیانوش راد".into(),
                    subtitle: "آنلاین".into(),
                    category: "private".into(),
                    handle: "@kianoosh".into(),
                    avatar_initials: "کر".into(),
                    avatar_hex: "#8B5CF6".into(),
                    last_message: "فایل زیرنویس نسخه جدید رو برات فرستادم.".into(),
                    last_time: "16:40".into(),
                    unread: 1,
                    pinned: false,
                    favorite: true,
                    muted: false,
                    verified: false,
                    online: true,
                    local_note: String::new(),
                    messages: vec![Self::make_msg(
                        "m-201",
                        "کیانوش راد",
                        "فایل زیرنویس نسخه جدید رو برات فرستادم.",
                        "16:40",
                        false,
                        "امروز",
                    )],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: None,
                    marked_unread: false,
                },
                Dialog {
                    id: "chat-3".into(),
                    title: "مجله فناوری و طراحی".into(),
                    subtitle: "۱۲۵ هزار عضو".into(),
                    category: "channel".into(),
                    handle: "@tech_mag".into(),
                    avatar_initials: "تف".into(),
                    avatar_hex: "#06B6D4".into(),
                    last_message: "بررسی رابط کاربری نسل جدید موبایل و دسکتاپ".into(),
                    last_time: "15:10".into(),
                    unread: 4,
                    pinned: false,
                    favorite: false,
                    muted: false,
                    verified: true,
                    online: false,
                    local_note: String::new(),
                    messages: vec![
                        Message {
                            id: "m-301".into(),
                            sender: "مجله فناوری و طراحی".into(),
                            text: "بررسی رابط کاربری نسل جدید موبایل و دسکتاپ و تاثیر تایپوگرافی استاندارد در خوانایی.".into(),
                            time: "15:10".into(),
                            outgoing: false,
                            read: false,
                            reply_to: None,
                            reactions: vec![Reaction { emoji: "🔥".into(), count: 142, me: false }],
                            bookmarked: false,
                            edited_previous: None,
                            views: Some("18.2K".into()),
                            silent: false,
                            scheduled_at: None,
                            forwarded_from: None,
                            date_label: "امروز".into(),
                            edited: false,
                        },
                        Self::make_msg(
                            "m-302",
                            "مجله فناوری و طراحی",
                            "تبلیغات: ثبت‌نام وام فوری بدون ضامن (این پیام توسط فیلتر کلیدواژه مخفی می‌شود)",
                            "15:12",
                            false,
                            "امروز",
                        ),
                    ],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: None,
                    marked_unread: false,
                },
                Self::saved_dialog_seed(),
            ],
            Brand::Eitaa => vec![
                Dialog {
                    id: "chat-1".into(),
                    title: "گروه هماهنگی تحریریه".into(),
                    subtitle: "۱۸ عضو • ۳ آنلاین".into(),
                    category: "group".into(),
                    handle: "@editorial_desk".into(),
                    avatar_initials: "تح".into(),
                    avatar_hex: "#EA6A2A".into(),
                    last_message: "نسخه نهایی یادداشت صبحگاهی آماده انتشار است.".into(),
                    last_time: "10:45".into(),
                    unread: 2,
                    pinned: true,
                    favorite: true,
                    muted: false,
                    verified: false,
                    online: true,
                    local_note: "جمع‌بندی تیترهای اول هر روز ساعت ۹".into(),
                    messages: vec![
                        Self::make_msg(
                            "m-1",
                            "محمدحسین",
                            "سلام همکاران، متن سرمقاله فردا توی **بخش خبرخوان** با فونت خواناتر بازبینی شد.",
                            "10:30",
                            false,
                            "امروز",
                        ),
                        Self::make_msg(
                            "m-2",
                            "شما",
                            "بسیار عالی، نسخه اصلاحی رو با تاریخچه ویرایش ثبت کردم.",
                            "10:45",
                            true,
                            "امروز",
                        ),
                    ],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: Some("m-1".into()),
                    marked_unread: false,
                },
                Dialog {
                    id: "chat-2".into(),
                    title: "زهرا حسینی".into(),
                    subtitle: "آخرین بازدید امروز".into(),
                    category: "private".into(),
                    handle: "@zahra_h".into(),
                    avatar_initials: "زه".into(),
                    avatar_hex: "#D97706".into(),
                    last_message: "جزوه جلسه امروز رو برات فرستادم.".into(),
                    last_time: "09:20".into(),
                    unread: 1,
                    pinned: false,
                    favorite: false,
                    muted: false,
                    verified: false,
                    online: false,
                    local_note: String::new(),
                    messages: vec![Self::make_msg(
                        "m-201",
                        "زهرا حسینی",
                        "جزوه جلسه امروز رو برات فرستادم.",
                        "09:20",
                        false,
                        "امروز",
                    )],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: None,
                    marked_unread: false,
                },
                Dialog {
                    id: "chat-3".into(),
                    title: "مرور کتاب و اندیشه".into(),
                    subtitle: "۶۴ هزار عضو".into(),
                    category: "channel".into(),
                    handle: "@ketab_digest".into(),
                    avatar_initials: "کت".into(),
                    avatar_hex: "#0F766E".into(),
                    last_message: "گزیده فصل سوم کتاب هنر شفاف اندیشیدن".into(),
                    last_time: "دیروز".into(),
                    unread: 5,
                    pinned: false,
                    favorite: true,
                    muted: false,
                    verified: true,
                    online: false,
                    local_note: String::new(),
                    messages: vec![Message {
                        id: "m-301".into(),
                        sender: "مرور کتاب و اندیشه".into(),
                        text: "گزیده فصل سوم: چرا مغز انسان در برآورد احتمال خطاهای ساده دچار سوگیری می‌شود و چگونه با یادداشت‌برداری منظم تصمیم‌های دقیق‌تری بگیریم.".into(),
                        time: "20:15".into(),
                        outgoing: false,
                        read: false,
                        reply_to: None,
                        reactions: vec![Reaction { emoji: "👏".into(), count: 210, me: false }],
                        bookmarked: true,
                        edited_previous: None,
                        views: Some("14.6K".into()),
                        silent: false,
                        scheduled_at: None,
                        forwarded_from: None,
                        date_label: "دیروز".into(),
                        edited: false,
                    }],
                    deleted_archive: vec![],
                    archived: false,
                    draft: String::new(),
                    pinned_message_id: None,
                    marked_unread: false,
                },
                Self::saved_dialog_seed(),
            ],
        }
    }

    fn saved_dialog_seed() -> Dialog {
        Dialog {
            id: "saved".into(),
            title: "پیام‌های ذخیره‌شده".into(),
            subtitle: "فضای شخصی و رمزگذاری‌شده".into(),
            category: "private".into(),
            handle: "@saved".into(),
            avatar_initials: "★".into(),
            avatar_hex: "#F59E0B".into(),
            last_message: "یادداشت‌های سریع، پیام‌های نشان‌شده و لینک‌های پاک‌سازی‌شده".into(),
            last_time: "دیروز".into(),
            unread: 0,
            pinned: false,
            favorite: false,
            muted: false,
            verified: false,
            online: false,
            local_note: String::new(),
            messages: vec![Message {
                id: "m-401".into(),
                sender: "شما".into(),
                text: "یادداشت‌های شخصی، پاسخ‌های آماده و پیام‌های مهم اینجا ذخیره می‌شوند.".into(),
                time: "دیروز".into(),
                outgoing: true,
                read: true,
                reply_to: None,
                reactions: vec![],
                bookmarked: true,
                edited_previous: None,
                views: None,
                silent: false,
                scheduled_at: None,
                forwarded_from: None,
                date_label: "دیروز".into(),
                edited: false,
            }],
            deleted_archive: vec![],
            archived: false,
            draft: String::new(),
            pinned_message_id: None,
            marked_unread: false,
        }
    }

    pub fn snapshot(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        Self::refresh_storage_stats(&mut guard, self.data_dir.as_ref());
        guard.clone()
    }

    pub fn send_message(
        &self,
        chat_id: &str,
        text: &str,
        reply_to: Option<String>,
    ) -> Result<Message, String> {
        self.send_message_ext(chat_id, text, reply_to, false, None)
    }

    pub fn send_message_ext(
        &self,
        chat_id: &str,
        text: &str,
        reply_to: Option<String>,
        silent: bool,
        scheduled_at: Option<String>,
    ) -> Result<Message, String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("متن پیام خالی است".into());
        }
        let (is_live_user, auth_clone, show_sec) = {
            let g = self.lock_state();
            (
                g.signed_in && g.auth.mode == "user" && chat_id != "saved" && scheduled_at.is_none(),
                g.auth.clone(),
                g.prefs.show_seconds,
            )
        };
        if is_live_user {
            live_sync::send_text(&auth_clone, chat_id, trimmed)?;
        }
        let fmt = if show_sec { "%H:%M:%S" } else { "%H:%M" };
        let now = Local::now().format(fmt).to_string();
        let msg = Message {
            id: format!("m-{}", chrono::Utc::now().timestamp_millis()),
            sender: "شما".into(),
            text: trimmed.to_string(),
            time: now.clone(),
            outgoing: true,
            read: true,
            reply_to,
            reactions: vec![],
            bookmarked: false,
            edited_previous: None,
            views: None,
            silent,
            scheduled_at,
            forwarded_from: None,
            date_label: "امروز".into(),
            edited: false,
        };
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            d.last_message = msg.text.clone();
            d.last_time = now;
            d.unread = 0;
            d.marked_unread = false;
            d.draft.clear();
            d.messages.push(msg.clone());
            guard.privacy.allowed_count += 1;
            self.persist(&mut guard);
            Ok(msg)
        } else {
            Err("گفتگو پیدا نشد".into())
        }
    }

    pub fn toggle_reaction(&self, chat_id: &str, message_id: &str, emoji: &str) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            if let Some(m) = d.messages.iter_mut().find(|m| m.id == message_id) {
                if let Some(r) = m.reactions.iter_mut().find(|r| r.emoji == emoji) {
                    if r.me {
                        r.me = false;
                        r.count = r.count.saturating_sub(1);
                    } else {
                        r.me = true;
                        r.count += 1;
                    }
                    m.reactions.retain(|r| r.count > 0);
                } else {
                    m.reactions.push(Reaction {
                        emoji: emoji.to_string(),
                        count: 1,
                        me: true,
                    });
                }
            }
        }
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn toggle_bookmark(&self, chat_id: &str, message_id: &str) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            if let Some(m) = d.messages.iter_mut().find(|m| m.id == message_id) {
                m.bookmarked = !m.bookmarked;
            }
        }
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn save_personal_note(&self, text: &str) -> CoreSnapshot {
        let trimmed = text.trim();
        let mut guard = self.lock_state();
        if trimmed.is_empty() {
            return guard.clone();
        }
        let now = Local::now().format("%H:%M").to_string();
        let msg = Message {
            id: format!("saved-{}", chrono::Utc::now().timestamp_millis()),
            sender: "پیام‌های ذخیره‌شده".into(),
            text: trimmed.to_string(),
            time: now.clone(),
            outgoing: true,
            read: true,
            reply_to: None,
            reactions: vec![],
            bookmarked: true,
            edited_previous: None,
            views: None,
            silent: false,
            scheduled_at: None,
            forwarded_from: None,
            date_label: "امروز".into(),
            edited: false,
        };
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == "saved") {
            d.last_message = msg.text.clone();
            d.last_time = now;
            d.messages.push(msg);
        } else {
            let mut saved = Self::saved_dialog_seed();
            saved.last_message = msg.text.clone();
            saved.last_time = now;
            saved.messages.push(msg);
            guard.dialogs.insert(0, saved);
        }
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn mark_chat_read(&self, chat_id: &str) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            d.unread = 0;
            d.marked_unread = false;
        }
        guard.clone()
    }

    pub fn update_privacy<F: FnOnce(&mut PrivacyState)>(&self, f: F) -> CoreSnapshot {
        let mut guard = self.lock_state();
        f(&mut guard.privacy);
        guard.privacy.ghost_mode =
            guard.privacy.ghost_read || guard.privacy.ghost_typing || guard.privacy.ghost_online;
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn update_prefs<F: FnOnce(&mut UserPrefs)>(&self, f: F) -> CoreSnapshot {
        let mut guard = self.lock_state();
        f(&mut guard.prefs);
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn rotate_device_hash(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.device_hash = generate_anon_hash();
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn start_meet(&self, chat_id: &str, video: bool) -> CoreSnapshot {
        let mut guard = self.lock_state();
        let title = guard
            .dialogs
            .iter()
            .find(|d| d.id == chat_id)
            .map(|d| d.title.clone())
            .unwrap_or_else(|| guard.brand.meet_label().to_string());
        let slug_id = &generate_anon_hash()[..8];
        let url = match guard.brand {
            Brand::Bale => format!("https://meet.bale.ai/{slug_id}"),
            Brand::Rubika => format!("https://web.rubika.ir/#/call/{slug_id}"),
            Brand::Eitaa => format!("https://web.eitaa.com/#/call/{slug_id}"),
        };
        guard.active_meet = Some(MeetSession {
            call_id: format!("call-{slug_id}"),
            room_title: title,
            chat_id: chat_id.to_string(),
            join_url: url,
            video,
            muted: false,
            participants: 3,
            started_at: Local::now().format("%H:%M").to_string(),
        });
        guard.clone()
    }

    pub fn toggle_meet_mute(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(ref mut m) = guard.active_meet {
            m.muted = !m.muted;
        }
        guard.clone()
    }

    pub fn toggle_meet_video(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(ref mut m) = guard.active_meet {
            m.video = !m.video;
        }
        guard.clone()
    }

    pub fn auth_request_otp(&self, phone_raw: &str) -> CoreSnapshot {
        let (brand, dev_hash) = {
            let mut g = self.lock_state();
            g.auth.transaction_hash = None;
            g.auth.error_message = None;
            (g.brand, g.device_hash.clone())
        };
        let res = auth::request_otp_live(brand, phone_raw, &dev_hash);
        let mut guard = self.lock_state();
        match res {
            Ok((normalized, tx_hash, msg)) => {
                let is_passkey = tx_hash.starts_with("PASSKEY_REQUIRED|");
                guard.phone = format!("+{normalized}");
                guard.auth.phone = normalized;
                guard.auth.transaction_hash = Some(tx_hash);
                guard.auth.step = if is_passkey {
                    "password".to_string()
                } else {
                    "otp".to_string()
                };
                guard.auth.status_message = msg;
                guard.auth.error_message = None;
                guard.privacy.allowed_count += 1;
            }
            Err(err) => {
                let lower = err.to_ascii_lowercase();
                if lower.contains("expired") || lower.contains("transaction") {
                    guard.auth.transaction_hash = None;
                    guard.auth.step = "phone".to_string();
                    guard.auth.error_message = Some(
                        "نشست تایید دو مرحله‌ای منقضی شد؛ لطفاً دوباره کد تایید بگیرید.".into(),
                    );
                } else {
                    guard.auth.error_message = Some(err);
                }
            }
        }
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn auth_resend_otp(&self) -> CoreSnapshot {
        let (brand, phone, dev_hash) = {
            let mut g = self.lock_state();
            g.auth.transaction_hash = None;
            g.auth.error_message = None;
            (g.brand, g.auth.phone.clone(), g.device_hash.clone())
        };
        if phone.is_empty() {
            return self.auth_reset_step();
        }
        let res = auth::request_otp_live_mode(brand, &phone, &dev_hash, true);
        let mut guard = self.lock_state();
        match res {
            Ok((normalized, tx_hash, msg)) => {
                let is_passkey = tx_hash.starts_with("PASSKEY_REQUIRED|");
                guard.phone = format!("+{normalized}");
                guard.auth.phone = normalized;
                guard.auth.transaction_hash = Some(tx_hash);
                guard.auth.step = if is_passkey {
                    "password".to_string()
                } else {
                    "otp".to_string()
                };
                guard.auth.status_message = if is_passkey {
                    msg
                } else {
                    "کد تایید جدید (پیامکی) به شماره شما ارسال شد.".to_string()
                };
                guard.auth.error_message = None;
                guard.privacy.allowed_count += 1;
            }
            Err(err) => {
                guard.auth.error_message = Some(err);
            }
        }
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn auth_verify_otp(&self, code: &str) -> CoreSnapshot {
        let (brand, tx_hash, phone, dev_hash) = {
            let g = self.lock_state();
            (
                g.brand,
                g.auth.transaction_hash.clone().unwrap_or_default(),
                g.auth.phone.clone(),
                g.device_hash.clone(),
            )
        };
        if tx_hash.is_empty() {
            return self.auth_resend_otp();
        }
        let res = auth::verify_otp_live(brand, &tx_hash, code, &phone);
        match res {
            Ok(auth::VerifyOutcome::Authenticated {
                user_id,
                display_name,
                jwt,
                private_key_pem,
                api_url,
            }) => {
                {
                    let mut guard = self.lock_state();
                    guard.signed_in = true;
                    guard.display_name = display_name.clone();
                    guard.phone = format!("+{phone}");
                    guard.auth.authenticated = true;
                    guard.auth.mode = "user".to_string();
                    guard.auth.step = "done".to_string();
                    guard.auth.user_id = Some(user_id);
                    guard.auth.display_name = display_name;
                    guard.auth.jwt_token = if jwt.is_empty() { None } else { Some(jwt) };
                    guard.auth.private_key_pem = private_key_pem;
                    guard.auth.api_url = api_url;
                    guard.auth.status_message =
                        "ورود امن انجام شد؛ در حال دریافت گفتگوهای شما...".to_string();
                    guard.auth.error_message = None;
                    guard.privacy.allowed_count += 1;
                    guard.dialogs.clear();
                    self.persist(&mut guard);
                }
                self.sync_dialogs()
            }
            Ok(auth::VerifyOutcome::NeedsPassword) => {
                let mut guard = self.lock_state();
                guard.auth.step = "password".to_string();
                guard.auth.status_message =
                    "تایید دو مرحله‌ای فعال است؛ گذرواژه را وارد کنید.".to_string();
                guard.auth.error_message = None;
                self.persist(&mut guard);
                guard.clone()
            }
            Ok(auth::VerifyOutcome::NeedsOtp {
                tx_hash,
                status_message,
            }) => {
                let mut guard = self.lock_state();
                guard.auth.transaction_hash = Some(tx_hash);
                guard.auth.step = "otp".to_string();
                guard.auth.status_message = status_message;
                guard.auth.error_message = None;
                self.persist(&mut guard);
                guard.clone()
            }
            Err(err) => {
                let lower = err.to_ascii_lowercase();
                let is_expired = lower.contains("expired")
                    || lower.contains("phone_code_expired")
                    || lower.contains("transaction")
                    || lower.contains("(3)");
                if is_expired && !phone.is_empty() {
                    let resend = auth::request_otp_live(brand, &phone, &dev_hash);
                    let mut guard = self.lock_state();
                    match resend {
                        Ok((normalized, new_tx, _)) => {
                            guard.auth.phone = normalized;
                            guard.auth.transaction_hash = Some(new_tx);
                            guard.auth.step = "otp".to_string();
                            guard.auth.status_message =
                                "کد قبلی منقضی شده بود؛ کد تایید جدید به شماره شما ارسال شد."
                                    .to_string();
                            guard.auth.error_message = None;
                        }
                        Err(resend_err) => {
                            guard.auth.transaction_hash = None;
                            guard.auth.step = "phone".to_string();
                            guard.auth.error_message = Some(format!(
                                "کد قبلی منقضی شد و ارسال مجدد ناموفق بود: {resend_err}"
                            ));
                        }
                    }
                    self.persist(&mut guard);
                    return guard.clone();
                }
                let mut guard = self.lock_state();
                guard.auth.error_message = Some(err);
                self.persist(&mut guard);
                guard.clone()
            }
        }
    }

    pub fn auth_verify_password(&self, password: &str) -> CoreSnapshot {
        let (brand, tx_hash, phone) = {
            let g = self.lock_state();
            (
                g.brand,
                g.auth.transaction_hash.clone().unwrap_or_default(),
                g.auth.phone.clone(),
            )
        };
        let res = auth::verify_password_live(brand, &tx_hash, password, &phone);
        let mut guard = self.lock_state();
        match res {
            Ok(auth::VerifyOutcome::Authenticated {
                user_id,
                display_name,
                jwt,
                private_key_pem,
                api_url,
            }) => {
                drop(guard);
                {
                    let mut g = self.lock_state();
                    g.signed_in = true;
                    g.display_name = display_name.clone();
                    g.auth.authenticated = true;
                    g.auth.mode = "user".to_string();
                    g.auth.step = "done".to_string();
                    g.auth.user_id = Some(user_id);
                    g.auth.display_name = display_name;
                    g.auth.jwt_token = if jwt.is_empty() { None } else { Some(jwt) };
                    g.auth.private_key_pem = private_key_pem;
                    g.auth.api_url = api_url;
                    g.auth.status_message =
                        "ورود دو مرحله‌ای انجام شد؛ در حال دریافت گفتگوها...".to_string();
                    g.auth.error_message = None;
                    g.dialogs.clear();
                    self.persist(&mut g);
                }
                return self.sync_dialogs();
            }
            Ok(auth::VerifyOutcome::NeedsPassword) => {
                guard.auth.error_message = Some("گذرواژه نادرست است.".into());
            }
            Ok(auth::VerifyOutcome::NeedsOtp {
                tx_hash,
                status_message,
            }) => {
                guard.auth.transaction_hash = Some(tx_hash);
                guard.auth.step = "otp".to_string();
                guard.auth.status_message = status_message;
                guard.auth.error_message = None;
            }
            Err(err) => {
                let lower = err.to_ascii_lowercase();
                if lower.contains("expired") || lower.contains("transaction") {
                    guard.auth.transaction_hash = None;
                    guard.auth.step = "phone".to_string();
                    guard.auth.error_message = Some(
                        "نشست تایید دو مرحله‌ای منقضی شد؛ لطفاً دوباره کد تایید بگیرید.".into(),
                    );
                } else {
                    guard.auth.error_message = Some(err);
                }
            }
        }
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn auth_reset_step(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.auth.step = "phone".to_string();
        guard.auth.transaction_hash = None;
        guard.auth.error_message = None;
        guard.auth.status_message = "برای شروع، شماره موبایل خود را وارد کنید.".to_string();
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn auth_enter_demo(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.signed_in = true;
        guard.auth.authenticated = true;
        guard.auth.mode = "demo".to_string();
        guard.auth.step = "done".to_string();
        guard.auth.error_message = None;
        guard.auth.status_message = "حالت پیش‌نمایش آفلاین فعال است.".to_string();
        self.persist(&mut guard);
        guard.clone()
    }

    fn handle_sync_error(&self, err: String) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if err.contains("SESSION_NOT_REGISTERED") {
            guard.signed_in = false;
            guard.auth.authenticated = false;
            guard.auth.mode = "signed_out".to_string();
            guard.auth.step = "phone".to_string();
            guard.auth.jwt_token = None;
            guard.auth.private_key_pem = None;
            guard.auth.transaction_hash = None;
            guard.auth.error_message = Some(
                "نشست روبیکا معتبر نیست یا منقضی شده است؛ لطفاً دوباره با شماره موبایل وارد شوید."
                    .into(),
            );
            self.persist(&mut guard);
        } else {
            guard.auth.error_message = Some(err);
        }
        guard.clone()
    }

    pub fn sync_dialogs(&self) -> CoreSnapshot {
        let (is_user, auth_clone) = {
            let g = self.lock_state();
            (g.signed_in && g.auth.mode == "user", g.auth.clone())
        };
        if !is_user {
            return self.snapshot();
        }
        match live_sync::sync_dialogs(&auth_clone) {
            Ok(mut fresh) => {
                let mut guard = self.lock_state();
                let prev_map: HashMap<String, Dialog> = guard
                    .dialogs
                    .drain(..)
                    .map(|d| (d.id.clone(), d))
                    .collect();
                let saved_chat = prev_map.get("saved").cloned();
                for d in &mut fresh {
                    if let Some(old) = prev_map.get(&d.id) {
                        if !old.messages.is_empty() {
                            d.messages = old.messages.clone();
                        }
                        d.pinned = old.pinned || d.pinned;
                        d.favorite = old.favorite;
                        d.muted = old.muted || d.muted;
                        d.archived = old.archived;
                        d.draft = old.draft.clone();
                        d.local_note = old.local_note.clone();
                        d.pinned_message_id = old.pinned_message_id.clone();
                        d.deleted_archive = old.deleted_archive.clone();
                        d.marked_unread = old.marked_unread;
                    }
                }
                if let Some(sc) = saved_chat {
                    fresh.insert(0, sc);
                }
                guard.dialogs = fresh;
                guard.last_synced_at = Local::now().format("%H:%M").to_string();
                guard.auth.error_message = None;
                guard.auth.status_message = "گفتگوهای زنده همگام‌سازی شدند.".to_string();
                guard.privacy.allowed_count += 1;
                self.persist(&mut guard);
                guard.clone()
            }
            Err(err) => self.handle_sync_error(err),
        }
    }

    pub fn load_chat_history(&self, chat_id: &str) -> CoreSnapshot {
        let (is_user, auth_clone) = {
            let g = self.lock_state();
            (
                g.signed_in && g.auth.mode == "user" && chat_id != "saved",
                g.auth.clone(),
            )
        };
        if !is_user {
            return self.snapshot();
        }
        match live_sync::load_history(&auth_clone, chat_id) {
            Ok(mut msgs) => {
                let mut guard = self.lock_state();
                if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
                    let bookmarked_ids: std::collections::HashSet<String> = d
                        .messages
                        .iter()
                        .filter(|m| m.bookmarked)
                        .map(|m| m.id.clone())
                        .collect();
                    for m in &mut msgs {
                        if bookmarked_ids.contains(&m.id) {
                            m.bookmarked = true;
                        }
                    }
                    d.messages = msgs;
                    d.unread = 0;
                    d.marked_unread = false;
                }
                guard.auth.error_message = None;
                self.persist(&mut guard);
                guard.clone()
            }
            Err(err) => self.handle_sync_error(err),
        }
    }

    pub fn auth_logout(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.signed_in = false;
        guard.auth = AuthState::default();
        guard.dialogs = Self::seed_dialogs(guard.brand);
        guard.active_meet = None;
        guard.voice_room = None;
        self.persist(&mut guard);
        guard.clone()
    }

    pub fn end_meet(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.active_meet = None;
        guard.clone()
    }

    pub fn wipe_all(&self) -> CoreSnapshot {
        if let Some(path) = Self::storage_file(self.data_dir.as_ref()) {
            let _ = fs::remove_file(path);
        }
        let fresh = Self::default_snapshot(Brand::current());
        let mut guard = self.lock_state();
        *guard = fresh.clone();
        fresh
    }

    pub fn hash_pin(pin: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"plus-pin-v2:");
        hasher.update(pin.trim().as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Unified v1.0.3 command dispatcher used by both Android JNI and Desktop UIs.
    pub fn execute_command(&self, cmd: &str, payload_json: &str) -> String {
        let payload: serde_json::Value =
            serde_json::from_str(payload_json).unwrap_or_else(|_| serde_json::json!({}));

        match cmd {
            "inspect_link" => {
                let url = payload["url"].as_str().unwrap_or("");
                let res = Self::inspect_link(url);
                return serde_json::to_string(&res).unwrap_or_else(|_| "{}".into());
            }
            "pin_verify" => {
                let pin = payload["pin"].as_str().unwrap_or("");
                let g = self.lock_state();
                let ok = match g.privacy.pin_hash.as_deref() {
                    Some(stored) => stored == Self::hash_pin(pin),
                    None => true,
                };
                return serde_json::json!({ "ok": ok }).to_string();
            }
            "export_backup" => {
                let g = self.lock_state();
                let notes: Vec<serde_json::Value> = g
                    .dialogs
                    .iter()
                    .filter(|d| !d.local_note.is_empty())
                    .map(|d| serde_json::json!({ "chat_id": d.id, "title": d.title, "note": d.local_note }))
                    .collect();
                let bookmarks: Vec<serde_json::Value> = g
                    .dialogs
                    .iter()
                    .flat_map(|d| {
                        d.messages
                            .iter()
                            .filter(|m| m.bookmarked)
                            .map(move |m| serde_json::json!({ "chat": d.title, "sender": m.sender, "text": m.text, "time": m.time }))
                    })
                    .collect();
                // Sanitized backup: strictly excludes JWT tokens, private keys, or phone auth hashes.
                let backup = serde_json::json!({
                    "version": "1.0.3",
                    "brand": g.brand,
                    "exported_at": Local::now().to_rfc3339(),
                    "prefs": g.prefs,
                    "muted_keywords": g.privacy.muted_keywords,
                    "snippets": g.snippets,
                    "folders": g.folders,
                    "saved_cards": g.saved_cards,
                    "local_notes": notes,
                    "bookmarks": bookmarks,
                });
                return serde_json::to_string_pretty(&backup).unwrap_or_else(|_| "{}".into());
            }
            _ => {}
        }

        let snap = match cmd {
            "chat_toggle" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let field = payload["field"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                    match field {
                        "pinned" => d.pinned = !d.pinned,
                        "muted" => d.muted = !d.muted,
                        "favorite" => d.favorite = !d.favorite,
                        "archived" => d.archived = !d.archived,
                        "marked_unread" => {
                            d.marked_unread = !d.marked_unread;
                            if d.marked_unread && d.unread == 0 {
                                d.unread = 1;
                            } else if !d.marked_unread {
                                d.unread = 0;
                            }
                        }
                        _ => {}
                    }
                }
                self.persist(&mut g);
                g.clone()
            }
            "chat_set_note" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let note = payload["note"].as_str().unwrap_or("").to_string();
                let mut g = self.lock_state();
                if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                    d.local_note = note;
                }
                self.persist(&mut g);
                g.clone()
            }
            "chat_set_draft" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let draft = payload["draft"].as_str().unwrap_or("").to_string();
                let mut g = self.lock_state();
                if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                    d.draft = draft;
                }
                self.persist(&mut g);
                g.clone()
            }
            "chat_pin_message" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let mid = payload["message_id"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                    d.pinned_message_id = if mid.is_empty() {
                        None
                    } else {
                        Some(mid.to_string())
                    };
                }
                self.persist(&mut g);
                g.clone()
            }
            "chat_clear_local" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                    d.messages.clear();
                    d.pinned_message_id = None;
                    d.last_message = "تاریخچه محلی پاک شد".into();
                }
                self.persist(&mut g);
                g.clone()
            }
            "message_send_ext" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let text = payload["text"].as_str().unwrap_or("");
                let reply_to = payload["reply_to"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                let silent = payload["silent"].as_bool().unwrap_or(false);
                let scheduled_at = payload["scheduled_at"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                let _ = self.send_message_ext(cid, text, reply_to, silent, scheduled_at);
                self.snapshot()
            }
            "message_edit" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let mid = payload["message_id"].as_str().unwrap_or("");
                let new_text = payload["new_text"].as_str().unwrap_or("").trim();
                let mut g = self.lock_state();
                let keep_history = g.privacy.edit_history;
                if !new_text.is_empty() {
                    if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                        if let Some(m) = d.messages.iter_mut().find(|m| m.id == mid) {
                            if keep_history && m.edited_previous.is_none() {
                                m.edited_previous = Some(m.text.clone());
                            }
                            m.text = new_text.to_string();
                            m.edited = true;
                        }
                        if d.messages.last().map(|m| m.id.as_str()) == Some(mid) {
                            d.last_message = new_text.to_string();
                        }
                    }
                    self.persist(&mut g);
                }
                g.clone()
            }
            "message_delete" => {
                let cid = payload["chat_id"].as_str().unwrap_or("");
                let mid = payload["message_id"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                let anti_del = g.privacy.anti_delete;
                if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == cid) {
                    if let Some(pos) = d.messages.iter().position(|m| m.id == mid) {
                        let removed = d.messages.remove(pos);
                        if anti_del {
                            d.deleted_archive.push(removed);
                        }
                        if d.pinned_message_id.as_deref() == Some(mid) {
                            d.pinned_message_id = None;
                        }
                        if let Some(last) = d.messages.last() {
                            d.last_message = last.text.clone();
                            d.last_time = last.time.clone();
                        }
                    }
                }
                self.persist(&mut g);
                g.clone()
            }
            "message_forward" => {
                let from_cid = payload["from_chat_id"].as_str().unwrap_or("");
                let mid = payload["message_id"].as_str().unwrap_or("");
                let to_cid = payload["to_chat_id"].as_str().unwrap_or("");
                let hide_sender = payload["hide_sender"].as_bool().unwrap_or(false);
                let (src_text, src_sender) = {
                    let g = self.lock_state();
                    let found = g
                        .dialogs
                        .iter()
                        .find(|d| d.id == from_cid)
                        .and_then(|d| {
                            d.messages
                                .iter()
                                .find(|m| m.id == mid)
                                .map(|m| (m.text.clone(), d.title.clone()))
                        });
                    found.unwrap_or_default()
                };
                if !src_text.is_empty() {
                    if let Ok(sent) = self.send_message_ext(to_cid, &src_text, None, false, None) {
                        if !hide_sender {
                            let mut g = self.lock_state();
                            if let Some(d) = g.dialogs.iter_mut().find(|d| d.id == to_cid) {
                                if let Some(m) = d.messages.iter_mut().find(|m| m.id == sent.id) {
                                    m.forwarded_from = Some(src_sender);
                                }
                            }
                            self.persist(&mut g);
                        }
                    }
                }
                self.snapshot()
            }
            "privacy_set" => {
                let key = payload["key"].as_str().unwrap_or("");
                let val_bool = payload["value"].as_bool().unwrap_or(false);
                let val_u32 = payload["value"].as_u64().unwrap_or(5) as u32;
                self.update_privacy(|p| match key {
                    "ghost" => {
                        p.ghost_read = val_bool;
                        p.ghost_typing = val_bool;
                        p.ghost_online = val_bool;
                    }
                    "ghost_read" => p.ghost_read = val_bool,
                    "ghost_typing" => p.ghost_typing = val_bool,
                    "ghost_online" => p.ghost_online = val_bool,
                    "hide_phone" => p.hide_phone = val_bool,
                    "confirm_before_call" => p.confirm_before_call = val_bool,
                    "link_guard" => p.link_guard = val_bool,
                    "edit_history" => p.edit_history = val_bool,
                    "exif" => p.strip_exif = val_bool,
                    "antidelete" => p.anti_delete = val_bool,
                    "streamer" => p.streamer_mode = val_bool,
                    "screen_shield" => p.screen_shield = val_bool,
                    "fingerprints" => p.strip_fingerprints = val_bool,
                    "auto_lock_mins" => p.auto_lock_mins = val_u32,
                    _ => {}
                })
            }
            "pin_set" => {
                let pin = payload["pin"].as_str().unwrap_or("").trim();
                let mut g = self.lock_state();
                if pin.is_empty() {
                    g.privacy.pin_hash = None;
                    g.prefs.has_pin = false;
                } else {
                    g.privacy.pin_hash = Some(Self::hash_pin(pin));
                    g.prefs.has_pin = true;
                }
                self.persist(&mut g);
                g.clone()
            }
            "pref_set" => {
                let key = payload["key"].as_str().unwrap_or("");
                let val = payload["value"]
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| payload["value"].to_string());
                self.update_prefs(|p| match key {
                    "theme_skin" | "skin" => p.theme_skin = val.clone(),
                    "app_icon" | "icon" => p.app_icon = val.clone(),
                    "wallpaper" => p.wallpaper = val.clone(),
                    "accent_hex" => p.accent_hex = val.clone(),
                    "list_density" => p.list_density = val.clone(),
                    "double_tap_emoji" => p.double_tap_emoji = val.clone(),
                    "swipe_left_action" => p.swipe_left_action = val.clone(),
                    "swipe_right_action" => p.swipe_right_action = val.clone(),
                    "fast_motion" => p.fast_motion = val == "true",
                    "enter_to_send" => p.enter_to_send = val == "true",
                    "group_messages" => p.group_messages = val == "true",
                    "show_seconds" => p.show_seconds = val == "true",
                    "forward_no_quote" => p.forward_no_quote = val == "true",
                    "show_stories_strip" => p.show_stories_strip = val == "true",
                    "bottom_nav_enabled" => p.bottom_nav_enabled = val == "true",
                    "reading_sepia" => p.reading_sepia = val == "true",
                    "font_scale" => {
                        if let Ok(f) = val.parse::<f32>() {
                            p.font_scale = f.clamp(0.82, 1.40);
                        }
                    }
                    "bubble_radius" => {
                        if let Ok(r) = val.parse::<u16>() {
                            p.bubble_radius = r.clamp(4, 24);
                        }
                    }
                    "auto_sync_secs" => {
                        if let Ok(s) = val.parse::<u32>() {
                            p.auto_sync_secs = s;
                        }
                    }
                    _ => {}
                })
            }
            "snippet_upsert" => {
                let id = payload["id"].as_str().unwrap_or("").to_string();
                let mut trigger = payload["trigger"].as_str().unwrap_or("").trim().to_string();
                let body = payload["body"].as_str().unwrap_or("").trim().to_string();
                let mut g = self.lock_state();
                if !trigger.is_empty() && !body.is_empty() {
                    if !trigger.starts_with('/') {
                        trigger = format!("/{trigger}");
                    }
                    if let Some(ex) = g.snippets.iter_mut().find(|s| s.id == id) {
                        ex.trigger = trigger;
                        ex.body = body;
                    } else {
                        g.snippets.push(QuickSnippet {
                            id: if id.is_empty() {
                                format!("sn-{}", chrono::Utc::now().timestamp_millis())
                            } else {
                                id
                            },
                            trigger,
                            body,
                        });
                    }
                    self.persist(&mut g);
                }
                g.clone()
            }
            "snippet_delete" => {
                let id = payload["id"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                g.snippets.retain(|s| s.id != id);
                self.persist(&mut g);
                g.clone()
            }
            "folder_upsert" => {
                let id = payload["id"].as_str().unwrap_or("").to_string();
                let name = payload["name"].as_str().unwrap_or("").trim().to_string();
                let categories: Vec<String> = payload["categories"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                let unread_only = payload["unread_only"].as_bool().unwrap_or(false);
                let favorites_only = payload["favorites_only"].as_bool().unwrap_or(false);
                let enabled = payload["enabled"].as_bool().unwrap_or(true);
                let mut g = self.lock_state();
                if let Some(f) = g.folders.iter_mut().find(|f| f.id == id) {
                    if !name.is_empty() {
                        f.name = name;
                    }
                    if payload.get("categories").is_some() {
                        f.categories = categories;
                    }
                    if payload.get("unread_only").is_some() {
                        f.unread_only = unread_only;
                    }
                    if payload.get("favorites_only").is_some() {
                        f.favorites_only = favorites_only;
                    }
                    f.enabled = enabled;
                } else if !name.is_empty() {
                    g.folders.push(ChatFolder {
                        id: if id.is_empty() {
                            format!("fld-{}", chrono::Utc::now().timestamp_millis())
                        } else {
                            id
                        },
                        name,
                        categories,
                        unread_only,
                        favorites_only,
                        enabled,
                    });
                }
                self.persist(&mut g);
                g.clone()
            }
            "folder_delete" => {
                let id = payload["id"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                if id != "all" {
                    g.folders.retain(|f| f.id != id);
                }
                self.persist(&mut g);
                g.clone()
            }
            "keyword_add" => {
                let word = payload["word"].as_str().unwrap_or("").trim().to_string();
                let mut g = self.lock_state();
                if !word.is_empty() && !g.privacy.muted_keywords.iter().any(|w| w == &word) {
                    g.privacy.muted_keywords.push(word);
                    self.persist(&mut g);
                }
                g.clone()
            }
            "keyword_remove" => {
                let word = payload["word"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                g.privacy.muted_keywords.retain(|w| w != word);
                self.persist(&mut g);
                g.clone()
            }
            "card_add" => {
                let label = payload["label"].as_str().unwrap_or("کارت بانکی").trim().to_string();
                let raw_num = payload["card_number"].as_str().unwrap_or("");
                let sheba = payload["sheba"].as_str().unwrap_or("").trim().to_string();
                let owner_name = payload["owner_name"].as_str().unwrap_or("").trim().to_string();
                let formatted = format_card_number(raw_num);
                let bank_name = detect_iranian_bank(raw_num).to_string();
                let mut g = self.lock_state();
                if !formatted.is_empty() {
                    g.saved_cards.push(SavedCard {
                        id: format!("card-{}", chrono::Utc::now().timestamp_millis()),
                        label: if label.is_empty() { bank_name.clone() } else { label },
                        card_number: formatted,
                        bank_name,
                        sheba,
                        owner_name,
                    });
                    self.persist(&mut g);
                }
                g.clone()
            }
            "card_delete" => {
                let id = payload["id"].as_str().unwrap_or("");
                let mut g = self.lock_state();
                g.saved_cards.retain(|c| c.id != id);
                self.persist(&mut g);
                g.clone()
            }
            "voice_room_start" => {
                let cid = payload["chat_id"].as_str().unwrap_or("chat-1").to_string();
                let title = payload["title"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("اتاق گفتگوی صوتی")
                    .to_string();
                let mut g = self.lock_state();
                let host = if g.display_name.is_empty() {
                    "شما".to_string()
                } else {
                    g.display_name.clone()
                };
                g.voice_room = Some(VoiceRoomState {
                    room_id: format!("vr-{}", &generate_anon_hash()[..6]),
                    title,
                    chat_id: cid,
                    speakers: vec![host, "آرش".into(), "سارا".into()],
                    listeners: 14,
                    hand_raised: false,
                    muted: false,
                    started_at: Local::now().format("%H:%M").to_string(),
                });
                g.clone()
            }
            "voice_room_toggle_hand" => {
                let mut g = self.lock_state();
                if let Some(ref mut vr) = g.voice_room {
                    vr.hand_raised = !vr.hand_raised;
                }
                g.clone()
            }
            "voice_room_toggle_mute" => {
                let mut g = self.lock_state();
                if let Some(ref mut vr) = g.voice_room {
                    vr.muted = !vr.muted;
                }
                g.clone()
            }
            "voice_room_end" => {
                let mut g = self.lock_state();
                g.voice_room = None;
                g.clone()
            }
            "clear_cache" => {
                let mut g = self.lock_state();
                for d in &mut g.dialogs {
                    if d.id != "saved" {
                        d.messages.clear();
                        d.pinned_message_id = None;
                    }
                }
                self.persist(&mut g);
                g.clone()
            }
            "reset_prefs" => {
                let mut g = self.lock_state();
                let keep_pin = g.prefs.has_pin;
                g.prefs = UserPrefs::default();
                g.prefs.has_pin = keep_pin;
                self.persist(&mut g);
                g.clone()
            }
            _ => self.snapshot(),
        };

        serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into())
    }

    pub fn inspect_link(raw: &str) -> LinkCheckResult {
        let tracking = [
            "utm_source",
            "utm_medium",
            "utm_campaign",
            "utm_term",
            "utm_content",
            "fbclid",
            "gclid",
            "igshid",
            "si",
            "ref",
        ];
        let shorteners = ["bit.ly", "t.co", "tinyurl.com", "yun.ir", "b2n.ir", "zil.ink"];
        match Url::parse(raw.trim()) {
            Ok(mut parsed) => {
                let mut stripped = 0usize;
                let kept: Vec<(String, String)> = parsed
                    .query_pairs()
                    .filter(|(k, _)| {
                        let kl = k.to_lowercase();
                        let is_tr = kl.starts_with("utm_") || tracking.contains(&kl.as_str());
                        if is_tr {
                            stripped += 1;
                        }
                        !is_tr
                    })
                    .map(|(k, v)| (k.into_owned(), v.into_owned()))
                    .collect();
                if stripped > 0 {
                    if kept.is_empty() {
                        parsed.set_query(None);
                    } else {
                        parsed.query_pairs_mut().clear().extend_pairs(kept);
                    }
                }
                let host = parsed.host_str().unwrap_or("").to_lowercase();
                let mut warnings = Vec::new();
                let mut risk = "safe";
                if parsed.scheme() != "https" {
                    warnings.push("اتصال بدون HTTPS است.".into());
                    risk = "caution";
                }
                if host.contains("xn--") {
                    warnings.push("دامنه دارای Punycode است (احتمال فیشینگ)!".into());
                    risk = "high";
                }
                if shorteners.contains(&host.as_str()) {
                    warnings.push("لینک کوتاه‌شده — مقصد نهایی پنهان است.".into());
                    if risk == "safe" {
                        risk = "caution";
                    }
                }
                LinkCheckResult {
                    clean_url: parsed.to_string(),
                    stripped_params: stripped,
                    host,
                    risk: risk.into(),
                    warnings,
                }
            }
            Err(_) => LinkCheckResult {
                clean_url: raw.to_string(),
                stripped_params: 0,
                host: raw.to_string(),
                risk: "caution".into(),
                warnings: vec!["ساختار پیوند غیرعادی است.".into()],
            },
        }
    }
}

pub fn generate_anon_hash() -> String {
    let mut hasher = Sha256::new();
    let rnd: [u8; 32] = rand::random();
    hasher.update(rnd);
    hex::encode(hasher.finalize())
}

// =========================================================================
// ANDROID JNI BRIDGE (Called directly from Native Kotlin / Jetpack Compose)
// =========================================================================
#[cfg(target_os = "android")]
mod android_jni {
    use super::*;
    use jni::objects::{JClass, JString};
    use jni::sys::{jboolean, jstring};
    use jni::JNIEnv;

    fn to_jstring(env: &JNIEnv, s: &str) -> jstring {
        env.new_string(s)
            .map(|js| js.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    fn from_jstring(env: &mut JNIEnv, s: JString) -> String {
        env.get_string(&s).map(|js| js.into()).unwrap_or_default()
    }

    fn jni_safe<F: FnOnce() -> CoreSnapshot>(env: &JNIEnv, f: F) -> jstring {
        let snap = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .unwrap_or_else(|_| NativeCore::default_snapshot(Brand::current()));
        let json = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into());
        to_jstring(env, &json)
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeInit(
        mut env: JNIEnv,
        _cls: JClass,
        data_dir: JString,
    ) -> jstring {
        let dir_str = from_jstring(&mut env, data_dir);
        jni_safe(&env, || {
            let dir = if dir_str.is_empty() {
                None
            } else {
                Some(PathBuf::from(dir_str))
            };
            NativeCore::init_with_dir(dir).snapshot()
        })
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeGetSnapshot(
        env: JNIEnv,
        _cls: JClass,
    ) -> jstring {
        jni_safe(&env, || NativeCore::global().snapshot())
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeCommand(
        mut env: JNIEnv,
        _cls: JClass,
        cmd: JString,
        payload_json: JString,
    ) -> jstring {
        let c = from_jstring(&mut env, cmd);
        let p = from_jstring(&mut env, payload_json);
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            NativeCore::global().execute_command(&c, &p)
        }))
        .unwrap_or_else(|_| "{}".into());
        to_jstring(&env, &out)
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeSendMessage(
        mut env: JNIEnv,
        _cls: JClass,
        chat_id: JString,
        text: JString,
        reply_to: JString,
    ) -> jstring {
        let cid = from_jstring(&mut env, chat_id);
        let txt = from_jstring(&mut env, text);
        let rep = from_jstring(&mut env, reply_to);
        jni_safe(&env, || {
            let rep_opt = if rep.is_empty() { None } else { Some(rep) };
            let _ = NativeCore::global().send_message(&cid, &txt, rep_opt);
            NativeCore::global().snapshot()
        })
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeToggleReaction(
        mut env: JNIEnv,
        _cls: JClass,
        chat_id: JString,
        msg_id: JString,
        emoji: JString,
    ) -> jstring {
        let cid = from_jstring(&mut env, chat_id);
        let mid = from_jstring(&mut env, msg_id);
        let em = from_jstring(&mut env, emoji);
        jni_safe(&env, || NativeCore::global().toggle_reaction(&cid, &mid, &em))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeToggleBookmark(
        mut env: JNIEnv,
        _cls: JClass,
        chat_id: JString,
        msg_id: JString,
    ) -> jstring {
        let cid = from_jstring(&mut env, chat_id);
        let mid = from_jstring(&mut env, msg_id);
        jni_safe(&env, || NativeCore::global().toggle_bookmark(&cid, &mid))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeSetPrivacyFlag(
        mut env: JNIEnv,
        _cls: JClass,
        key: JString,
        enabled: jboolean,
    ) -> jstring {
        let k = from_jstring(&mut env, key);
        let val = enabled != 0;
        jni_safe(&env, || {
            NativeCore::global().update_privacy(|p| match k.as_str() {
                "ghost" => {
                    p.ghost_read = val;
                    p.ghost_typing = val;
                    p.ghost_online = val;
                }
                "ghost_read" => p.ghost_read = val,
                "ghost_typing" => p.ghost_typing = val,
                "ghost_online" => p.ghost_online = val,
                "hide_phone" => p.hide_phone = val,
                "confirm_before_call" => p.confirm_before_call = val,
                "link_guard" => p.link_guard = val,
                "edit_history" => p.edit_history = val,
                "exif" => p.strip_exif = val,
                "antidelete" => p.anti_delete = val,
                "streamer" => p.streamer_mode = val,
                "screen_shield" => p.screen_shield = val,
                "fingerprints" => p.strip_fingerprints = val,
                _ => {}
            })
        })
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeSetPref(
        mut env: JNIEnv,
        _cls: JClass,
        key: JString,
        value: JString,
    ) -> jstring {
        let k = from_jstring(&mut env, key);
        let v = from_jstring(&mut env, value);
        jni_safe(&env, || {
            NativeCore::global().update_prefs(|p| match k.as_str() {
                "skin" | "theme_skin" => p.theme_skin = v.clone(),
                "icon" | "app_icon" => p.app_icon = v.clone(),
                "wallpaper" => p.wallpaper = v.clone(),
                "accent_hex" => p.accent_hex = v.clone(),
                "list_density" => p.list_density = v.clone(),
                "double_tap_emoji" => p.double_tap_emoji = v.clone(),
                "swipe_left_action" => p.swipe_left_action = v.clone(),
                "swipe_right_action" => p.swipe_right_action = v.clone(),
                "fast_motion" => p.fast_motion = v == "true",
                "enter_to_send" => p.enter_to_send = v == "true",
                "group_messages" => p.group_messages = v == "true",
                "show_seconds" => p.show_seconds = v == "true",
                "forward_no_quote" => p.forward_no_quote = v == "true",
                "show_stories_strip" => p.show_stories_strip = v == "true",
                "bottom_nav_enabled" => p.bottom_nav_enabled = v == "true",
                "reading_sepia" => p.reading_sepia = v == "true",
                "font_scale" => {
                    if let Ok(f) = v.parse::<f32>() {
                        p.font_scale = f.clamp(0.82, 1.40);
                    }
                }
                "bubble_radius" => {
                    if let Ok(r) = v.parse::<u16>() {
                        p.bubble_radius = r.clamp(4, 24);
                    }
                }
                "auto_sync_secs" => {
                    if let Ok(s) = v.parse::<u32>() {
                        p.auto_sync_secs = s;
                    }
                }
                _ => {}
            })
        })
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeStartMeet(
        mut env: JNIEnv,
        _cls: JClass,
        chat_id: JString,
        video: jboolean,
    ) -> jstring {
        let cid = from_jstring(&mut env, chat_id);
        jni_safe(&env, || NativeCore::global().start_meet(&cid, video != 0))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeMeetAction(
        mut env: JNIEnv,
        _cls: JClass,
        action: JString,
    ) -> jstring {
        let act = from_jstring(&mut env, action);
        jni_safe(&env, || match act.as_str() {
            "mute" => NativeCore::global().toggle_meet_mute(),
            "video" => NativeCore::global().toggle_meet_video(),
            "end" => NativeCore::global().end_meet(),
            "rotate_hash" => NativeCore::global().rotate_device_hash(),
            "wipe" => NativeCore::global().wipe_all(),
            "auth_reset" => NativeCore::global().auth_reset_step(),
            "auth_resend" => NativeCore::global().auth_resend_otp(),
            "auth_demo" => NativeCore::global().auth_enter_demo(),
            "auth_logout" => NativeCore::global().auth_logout(),
            "sync_dialogs" => NativeCore::global().sync_dialogs(),
            _ => NativeCore::global().snapshot(),
        })
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeAuthRequestOtp(
        mut env: JNIEnv,
        _cls: JClass,
        phone: JString,
    ) -> jstring {
        let ph = from_jstring(&mut env, phone);
        jni_safe(&env, || NativeCore::global().auth_request_otp(&ph))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeAuthVerifyOtp(
        mut env: JNIEnv,
        _cls: JClass,
        code: JString,
    ) -> jstring {
        let c = from_jstring(&mut env, code);
        jni_safe(&env, || NativeCore::global().auth_verify_otp(&c))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeAuthVerifyPassword(
        mut env: JNIEnv,
        _cls: JClass,
        password: JString,
    ) -> jstring {
        let pw = from_jstring(&mut env, password);
        jni_safe(&env, || NativeCore::global().auth_verify_password(&pw))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeSaveNote(
        mut env: JNIEnv,
        _cls: JClass,
        text: JString,
    ) -> jstring {
        let txt = from_jstring(&mut env, text);
        jni_safe(&env, || NativeCore::global().save_personal_note(&txt))
    }

    #[no_mangle]
    pub extern "system" fn Java_ir_unofficial_rubikaplus_NativeBridge_nativeLoadHistory(
        mut env: JNIEnv,
        _cls: JClass,
        chat_id: JString,
    ) -> jstring {
        let cid = from_jstring(&mut env, chat_id);
        jni_safe(&env, || NativeCore::global().load_chat_history(&cid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_send_and_meet_lifecycle_works() {
        let tmp = std::env::temp_dir().join(format!("plus_test_{}", generate_anon_hash()));
        let core = NativeCore::new(Some(tmp.clone()));
        assert!(!core.snapshot().signed_in);
        let msg = core.send_message("chat-1", "تست هسته بومی", None).unwrap();
        assert!(msg.outgoing);
        let snap = core.start_meet("chat-1", true);
        assert!(snap.active_meet.is_some());
        let snap2 = core.end_meet();
        assert!(snap2.active_meet.is_none());
        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn link_inspector_strips_utm_and_flags_punycode() {
        let res = NativeCore::inspect_link(
            "http://xn--bcher-kva.example/login?utm_source=ad&fbclid=123&ok=1",
        );
        assert_eq!(res.stripped_params, 2);
        assert_eq!(res.risk, "high");
        assert!(!res.clean_url.contains("utm_source"));
    }

    #[test]
    fn phone_normalization_handles_persian_arabic_and_formats() {
        assert_eq!(auth::normalize_ir_phone("۰۹۱۲۳۴۵۶۷۸۹").unwrap(), "989123456789");
        assert_eq!(auth::normalize_ir_phone("+98 912-345-6789").unwrap(), "989123456789");
        assert_eq!(auth::normalize_ir_phone("00989123456789").unwrap(), "989123456789");
        assert_eq!(auth::normalize_ir_phone("9123456789").unwrap(), "989123456789");
        assert!(auth::normalize_ir_phone("123").is_err());
    }

    #[test]
    fn atomic_persistence_recovers_from_corrupt_primary_file() {
        let tmp = std::env::temp_dir().join(format!("plus_bak_{}", generate_anon_hash()));
        let core = NativeCore::new(Some(tmp.clone()));
        core.auth_enter_demo();
        core.update_prefs(|p| p.theme_skin = "oled_pure".into());

        let state_path = tmp.join(Brand::current().slug()).join("native_state.json");
        fs::write(&state_path, "{corrupt json").unwrap();

        let recovered = NativeCore::new(Some(tmp.clone()));
        assert!(recovered.snapshot().signed_in);
        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn auth_demo_and_logout_transitions_cleanly() {
        let tmp = std::env::temp_dir().join(format!("plus_auth_{}", generate_anon_hash()));
        let core = NativeCore::new(Some(tmp.clone()));
        assert!(!core.snapshot().signed_in);
        let s1 = core.auth_enter_demo();
        assert!(s1.signed_in);
        assert_eq!(s1.auth.mode, "demo");
        let s2 = core.auth_logout();
        assert!(!s2.signed_in);
        assert_eq!(s2.auth.step, "phone");
        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn bale_grpc_error_translator_maps_common_errors() {
        assert!(auth::translate_bale_grpc_error("3", Some("PHONE_CODE_EXPIRED"))
            .contains("PHONE_CODE_EXPIRED"));
        assert!(auth::translate_bale_grpc_error("3", Some("PHONE_CODE_INVALID"))
            .contains("اشتباه"));
        assert!(auth::translate_bale_grpc_error("8", Some("FLOOD_WAIT")).contains("۶۰ ثانیه"));
        assert!(auth::translate_bale_grpc_error("14", None).contains("موقتاً در دسترس نیست"));
    }

    #[test]
    fn v2_chat_actions_edit_delete_forward_and_pin_work() {
        let tmp = std::env::temp_dir().join(format!("plus_v2_{}", generate_anon_hash()));
        let core = NativeCore::new(Some(tmp.clone()));

        core.execute_command("chat_toggle", r#"{"chat_id":"chat-2","field":"pinned"}"#);
        core.execute_command("chat_toggle", r#"{"chat_id":"chat-2","field":"muted"}"#);
        core.execute_command("chat_toggle", r#"{"chat_id":"chat-2","field":"archived"}"#);
        core.execute_command("chat_set_draft", r#"{"chat_id":"chat-2","draft":"پیش‌نویس تست"}"#);
        core.execute_command("chat_set_note", r#"{"chat_id":"chat-2","note":"یادداشت شخصی"}"#);

        let snap = core.snapshot();
        let d2 = snap.dialogs.iter().find(|d| d.id == "chat-2").unwrap();
        assert!(d2.pinned);
        assert!(d2.muted);
        assert!(d2.archived);
        assert_eq!(d2.draft, "پیش‌نویس تست");
        assert_eq!(d2.local_note, "یادداشت شخصی");

        let sent = core.send_message("chat-1", "متن اولیه", None).unwrap();
        core.execute_command(
            "message_edit",
            &serde_json::json!({"chat_id":"chat-1","message_id":sent.id,"new_text":"متن ویرایش‌شده"}).to_string(),
        );
        let after_edit = core.snapshot();
        let edited_msg = after_edit
            .dialogs
            .iter()
            .find(|d| d.id == "chat-1")
            .unwrap()
            .messages
            .iter()
            .find(|m| m.id == sent.id)
            .unwrap();
        assert_eq!(edited_msg.text, "متن ویرایش‌شده");
        assert_eq!(edited_msg.edited_previous.as_deref(), Some("متن اولیه"));
        assert!(edited_msg.edited);

        // Forward without quote vs with quote
        core.execute_command(
            "message_forward",
            &serde_json::json!({"from_chat_id":"chat-1","message_id":sent.id,"to_chat_id":"chat-2","hide_sender":true}).to_string(),
        );
        let after_fwd = core.snapshot();
        let fwd_msg = after_fwd
            .dialogs
            .iter()
            .find(|d| d.id == "chat-2")
            .unwrap()
            .messages
            .last()
            .unwrap();
        assert_eq!(fwd_msg.text, "متن ویرایش‌شده");
        assert!(fwd_msg.forwarded_from.is_none());

        // Delete moves to Anti-Delete Vault
        core.execute_command(
            "message_delete",
            &serde_json::json!({"chat_id":"chat-1","message_id":sent.id}).to_string(),
        );
        let after_del = core.snapshot();
        let d1 = after_del.dialogs.iter().find(|d| d.id == "chat-1").unwrap();
        assert!(!d1.messages.iter().any(|m| m.id == sent.id));
        assert!(d1.deleted_archive.iter().any(|m| m.id == sent.id));

        // PIN SHA-256 verification and removal
        core.execute_command("pin_set", r#"{"pin":"2580"}"#);
        assert!(core.snapshot().prefs.has_pin);
        let ok: serde_json::Value = serde_json::from_str(
            &core.execute_command("pin_verify", r#"{"pin":"2580"}"#),
        )
        .unwrap();
        assert_eq!(ok["ok"], true);
        let bad: serde_json::Value = serde_json::from_str(
            &core.execute_command("pin_verify", r#"{"pin":"0000"}"#),
        )
        .unwrap();
        assert_eq!(bad["ok"], false);
        core.execute_command("pin_set", r#"{"pin":""}"#);
        assert!(!core.snapshot().prefs.has_pin);

        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn v2_snippets_folders_cards_voiceroom_and_sanitized_backup_work() {
        let tmp = std::env::temp_dir().join(format!("plus_v2b_{}", generate_anon_hash()));
        let core = NativeCore::new(Some(tmp.clone()));

        assert_eq!(detect_iranian_bank("6037-9975-1234-5678"), "بانک ملی ایران");
        assert_eq!(detect_iranian_bank("6104337812345678"), "بانک ملت");
        assert_eq!(detect_iranian_bank("6219861912345678"), "بلوبانک (سامان)");

        core.execute_command(
            "card_add",
            r#"{"label":"ملت","card_number":"6104337811112222","sheba":"IR00","owner_name":"پارسا"}"#,
        );
        assert!(core
            .snapshot()
            .saved_cards
            .iter()
            .any(|c| c.bank_name == "بانک ملت" && c.card_number == "6104-3378-1111-2222"));

        core.execute_command(
            "snippet_upsert",
            r#"{"id":"","trigger":"آدرس","body":"تهران، خیابان ولیعصر"}"#,
        );
        assert!(core.snapshot().snippets.iter().any(|s| s.trigger == "/آدرس"));

        core.execute_command(
            "folder_upsert",
            r#"{"id":"","name":"کار","categories":["group"],"unread_only":false,"favorites_only":false,"enabled":true}"#,
        );
        assert!(core.snapshot().folders.iter().any(|f| f.name == "کار"));

        core.execute_command("keyword_add", r#"{"word":"قرعه‌کشی"}"#);
        assert!(core.snapshot().privacy.muted_keywords.iter().any(|w| w == "قرعه‌کشی"));

        core.execute_command("voice_room_start", r#"{"chat_id":"chat-1","title":"اتاق شبانه"}"#);
        core.execute_command("voice_room_toggle_hand", "{}");
        assert!(core.snapshot().voice_room.as_ref().unwrap().hand_raised);
        core.execute_command("voice_room_end", "{}");
        assert!(core.snapshot().voice_room.is_none());

        let backup = core.execute_command("export_backup", "{}");
        assert!(!backup.contains("jwt_token"));
        assert!(!backup.contains("private_key_pem"));
        assert!(backup.contains("/آدرس"));

        let _ = fs::remove_dir_all(tmp);
    }
}
