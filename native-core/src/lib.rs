pub mod auth;
pub mod rubika_crypto;
pub mod live_sync;
pub use auth::AuthState;

use chrono::Local;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use url::Url;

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
            Brand::Rubika => "ویس‌چت و ملاقات روبیکا",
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    pub count: u32,
    pub me: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
pub struct UserPrefs {
    pub theme_skin: String, // atelier | liquid_glass | noir_oled | editorial_paper | cyber_prism | nordic_frost
    pub app_icon: String,   // jewel | obsidian | gold | glass | aurora | mono
    pub wallpaper: String,  // persian_girih | caspian_aurora | botanical | starfield | liquid_minimal
    pub fast_motion: bool,
    pub font_scale: f32,
    pub bubble_radius: u16,
    pub has_pin: bool,
}

impl Default for UserPrefs {
    fn default() -> Self {
        let (skin, wp) = match Brand::current() {
            Brand::Bale => ("atelier", "persian_girih"),
            Brand::Rubika => ("liquid_glass", "caspian_aurora"),
            Brand::Eitaa => ("editorial_paper", "botanical"),
        };
        Self {
            theme_skin: skin.to_string(),
            app_icon: "jewel".to_string(),
            wallpaper: wp.to_string(),
            fast_motion: true,
            font_scale: 1.0,
            bubble_radius: 18,
            has_pin: false,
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
        let initial = Self::load_from_disk(data_dir.as_ref()).unwrap_or_else(|| Self::default_snapshot(brand));
        Self {
            data_dir,
            state: Mutex::new(initial),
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

    fn load_from_disk(data_dir: Option<&PathBuf>) -> Option<CoreSnapshot> {
        let path = Self::storage_file(data_dir)?;
        let mut loaded = None;
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(snap) = serde_json::from_str::<CoreSnapshot>(&raw) {
                loaded = Some(snap);
            }
        }
        if loaded.is_none() {
            // Fallback to backup file if primary was corrupted mid-write
            let bak = path.with_extension("json.bak");
            if let Ok(raw) = fs::read_to_string(&bak) {
                if let Ok(snap) = serde_json::from_str::<CoreSnapshot>(&raw) {
                    loaded = Some(snap);
                }
            }
        }
        // Never resume a stale/expired OTP transaction across app restarts
        if let Some(ref mut snap) = loaded {
            if !snap.signed_in && snap.auth.step != "phone" {
                snap.auth.step = "phone".to_string();
                snap.auth.transaction_hash = None;
                snap.auth.error_message = None;
                snap.auth.status_message = "برای دریافت کد تایید جدید، شماره موبایل را تایید کنید.".to_string();
            }
        }
        loaded
    }

    fn persist(&self, snap: &CoreSnapshot) {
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
            }
        }
    }

    fn default_snapshot(brand: Brand) -> CoreSnapshot {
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
                    BlockedEvent { timestamp: now.clone(), target: "bale.fanoos.v1.fanoos".into(), reason: "Telemetry RPC stripped in Rust core".into() },
                    BlockedEvent { timestamp: now.clone(), target: "sentry.hamravesh.com".into(), reason: "Crash reporter blocked".into() },
                    BlockedEvent { timestamp: now.clone(), target: "www.googletagmanager.com".into(), reason: "Analytics tag blocked".into() },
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
                    BlockedEvent { timestamp: now.clone(), target: "fetch.adivery.com".into(), reason: "Ad SDK host blocked".into() },
                    BlockedEvent { timestamp: now.clone(), target: "seenChats".into(), reason: "Ghost Mode read-receipt suppressed".into() },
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
                    BlockedEvent { timestamp: now.clone(), target: "etrack.eitaa.com".into(), reason: "Sentry crash reporter blocked".into() },
                    BlockedEvent { timestamp: now.clone(), target: "plausible.eitaa.com".into(), reason: "Analytics host blocked".into() },
                    BlockedEvent { timestamp: now.clone(), target: "statAd".into(), reason: "TL ad-tracking RPC disabled".into() },
                ],
            ),
        };

        let dialogs = Self::seed_dialogs(brand);

        CoreSnapshot {
            brand,
            signed_in: false,
            auth: AuthState::default(),
            display_name: format!("کاربر {}", brand.display_name()),
            phone: String::new(),
            device_hash: generate_anon_hash(),
            privacy: PrivacyState {
                blocked_count: recent.len() as u64 + 11,
                allowed_count: 38,
                ghost_mode: true,
                strip_fingerprints: true,
                strip_exif: true,
                exif_stripped_count: 4,
                anti_delete: true,
                streamer_mode: false,
                screen_shield: true,
                allowed_hosts: allowed,
                blocked_hosts: blocked,
                recent_blocks: recent,
            },
            prefs: UserPrefs::default(),
            dialogs,
            active_meet: None,
        }
    }

    fn seed_dialogs(brand: Brand) -> Vec<Dialog> {
        let (main_title, main_handle, accent_hex) = match brand {
            Brand::Bale => ("تیم طراحی بله پلاس", "@bale_plus", "#00A884"),
            Brand::Rubika => ("استودیو منشور روبیکا پلاس", "@rubika_plus", "#2563EB"),
            Brand::Eitaa => ("کارگاه امنیت ایتا پلاس", "@eitaa_plus", "#FF7634"),
        };

        vec![
            Dialog {
                id: "chat-1".into(),
                title: main_title.into(),
                subtitle: "آنلاین • ۱۲۸ عضو • حالت روح فعال".into(),
                category: "group".into(),
                handle: main_handle.into(),
                avatar_initials: "پ".into(),
                avatar_hex: accent_hex.into(),
                last_message: "موتور بومی بدون WebView با انیمیشن سریع و حباب شناور تماس آماده است ✨".into(),
                last_time: "16:20".into(),
                unread: 2,
                pinned: true,
                favorite: true,
                muted: false,
                verified: true,
                online: true,
                local_note: "یادداشت محرمانه محلی: تست تماس شناور و حذف EXIF".into(),
                messages: vec![
                    Message {
                        id: "m-1".into(),
                        sender: "سارا محمدی".into(),
                        text: "سلام! نسخه کاملاً بومی (Kotlin Compose روی اندروید و Rust Iced روی دسکتاپ) واقعاً سرعتش با WebView قابل مقایسه نیست 🚀".into(),
                        time: "16:14".into(),
                        outgoing: false,
                        read: true,
                        reply_to: None,
                        reactions: vec![Reaction { emoji: "🔥".into(), count: 5, me: true }],
                        bookmarked: true,
                        edited_previous: None,
                        views: Some("1.4K".into()),
                    },
                    Message {
                        id: "m-2".into(),
                        sender: "شما".into(),
                        text: "دقیقاً! الان می‌تونی حباب شناور ملاقات (Floating Meet Bubble) رو باز کنی، هر گوشه صفحه بکشی و همزمان توی گفتگوهای دیگه چت کنی.".into(),
                        time: "16:17".into(),
                        outgoing: true,
                        read: true,
                        reply_to: Some("سارا محمدی: سلام! نسخه کاملاً بومی...".into()),
                        reactions: vec![Reaction { emoji: "❤️".into(), count: 4, me: false }],
                        bookmarked: false,
                        edited_previous: None,
                        views: None,
                    },
                    Message {
                        id: "m-3".into(),
                        sender: "امیرحسین".into(),
                        text: "سپر حریم خصوصی الهام‌گرفته از سیگنال (حالت روح، حذف EXIF، ضداسکرین‌شات و آرشیو ضدحذف) همه در هسته Rust اجرا میشن 🛡️".into(),
                        time: "16:19".into(),
                        outgoing: false,
                        read: true,
                        reply_to: None,
                        reactions: vec![Reaction { emoji: "🛡️".into(), count: 3, me: true }],
                        bookmarked: false,
                        edited_previous: Some("نسخه اولیه قبل از ویرایش: سپر حریم خصوصی در هسته اجرا میشه".into()),
                        views: Some("1.2K".into()),
                    },
                    Message {
                        id: "m-4".into(),
                        sender: "شما".into(),
                        text: "موتور بومی بدون WebView با انیمیشن سریع و حباب شناور تماس آماده است ✨".into(),
                        time: "16:20".into(),
                        outgoing: true,
                        read: true,
                        reply_to: None,
                        reactions: vec![],
                        bookmarked: false,
                        edited_previous: None,
                        views: None,
                    },
                ],
                deleted_archive: vec![Message {
                    id: "del-1".into(),
                    sender: "امیرحسین".into(),
                    text: "این پیام توسط فرستنده حذف شد ولی در آرشیو ضدحذف محلی حفظ شده است.".into(),
                    time: "15:52".into(),
                    outgoing: false,
                    read: true,
                    reply_to: None,
                    reactions: vec![],
                    bookmarked: false,
                    edited_previous: None,
                    views: None,
                }],
            },
            Dialog {
                id: "chat-2".into(),
                title: "مریم رضایی".into(),
                subtitle: "آنلاین".into(),
                category: "private".into(),
                handle: "@maryam_design".into(),
                avatar_initials: "م".into(),
                avatar_hex: "#8B5CF6".into(),
                last_message: "آیکون‌های اختصاصی و ۶ پوسته طراحی خیلی تمیز از آب درومدن!".into(),
                last_time: "15:40".into(),
                unread: 1,
                pinned: false,
                favorite: true,
                muted: false,
                verified: false,
                online: true,
                local_note: String::new(),
                messages: vec![Message {
                    id: "m-201".into(),
                    sender: "مریم رضایی".into(),
                    text: "آیکون‌های اختصاصی و ۶ پوسته طراحی خیلی تمیز از آب درومدن!".into(),
                    time: "15:40".into(),
                    outgoing: false,
                    read: false,
                    reply_to: None,
                    reactions: vec![],
                    bookmarked: false,
                    edited_previous: None,
                    views: None,
                }],
                deleted_archive: vec![],
            },
            Dialog {
                id: "chat-3".into(),
                title: "کانال امنیت و رمزنگاری".into(),
                subtitle: "۲۸.۴ هزار عضو".into(),
                category: "channel".into(),
                handle: "@zero_telemetry".into(),
                avatar_initials: "ا".into(),
                avatar_hex: "#06B6D4".into(),
                last_message: "گزارش ممیزی صفر-تله‌متری و بررسی محافظت در برابر ردیاب‌ها".into(),
                last_time: "14:15".into(),
                unread: 4,
                pinned: false,
                favorite: false,
                muted: false,
                verified: true,
                online: false,
                local_note: String::new(),
                messages: vec![Message {
                    id: "m-301".into(),
                    sender: "کانال امنیت و رمزنگاری".into(),
                    text: "گزارش ممیزی صفر-تله‌متری: تمام دامنه‌های تبلیغاتی و ردیابی پیش از خروج از دستگاه در هسته Rust مسدود می‌شوند.".into(),
                    time: "14:15".into(),
                    outgoing: false,
                    read: false,
                    reply_to: None,
                    reactions: vec![Reaction { emoji: "🛡️".into(), count: 42, me: false }],
                    bookmarked: false,
                    edited_previous: None,
                    views: Some("19.8K".into()),
                }],
                deleted_archive: vec![],
            },
            Dialog {
                id: "saved".into(),
                title: "پیام‌های ذخیره‌شده".into(),
                subtitle: "فضای شخصی و رمزگذاری‌شده".into(),
                category: "private".into(),
                handle: "@saved".into(),
                avatar_initials: "ذ".into(),
                avatar_hex: "#F59E0B".into(),
                last_message: "یادداشت‌های سریع، پاسخ‌های آماده و لینک‌های پاک‌سازی‌شده".into(),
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
                    text: "یادداشت‌های سریع، پاسخ‌های آماده و لینک‌های پاک‌سازی‌شده اینجا ذخیره می‌شوند.".into(),
                    time: "دیروز".into(),
                    outgoing: true,
                    read: true,
                    reply_to: None,
                    reactions: vec![],
                    bookmarked: true,
                    edited_previous: None,
                    views: None,
                }],
                deleted_archive: vec![],
            },
        ]
    }

    pub fn snapshot(&self) -> CoreSnapshot {
        self.lock_state().clone()
    }

    pub fn send_message(&self, chat_id: &str, text: &str, reply_to: Option<String>) -> Result<Message, String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("متن پیام خالی است".into());
        }
        let (is_live_user, auth_clone) = {
            let g = self.lock_state();
            (g.signed_in && g.auth.mode == "user" && chat_id != "saved", g.auth.clone())
        };
        if is_live_user {
            live_sync::send_text(&auth_clone, chat_id, trimmed)?;
        }
        let now = Local::now().format("%H:%M").to_string();
        let msg = Message {
            id: format!("m-{}", Local::now().timestamp_millis()),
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
        };
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            d.last_message = msg.text.clone();
            d.last_time = now;
            d.unread = 0;
            d.messages.push(msg.clone());
            guard.privacy.allowed_count += 1;
            self.persist(&guard);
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
        self.persist(&guard);
        guard.clone()
    }

    pub fn toggle_bookmark(&self, chat_id: &str, message_id: &str) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            if let Some(m) = d.messages.iter_mut().find(|m| m.id == message_id) {
                m.bookmarked = !m.bookmarked;
            }
        }
        self.persist(&guard);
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
        };
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == "saved") {
            d.last_message = msg.text.clone();
            d.last_time = now;
            d.messages.push(msg);
        } else {
            guard.dialogs.insert(
                0,
                Dialog {
                    id: "saved".into(),
                    title: "پیام‌های ذخیره‌شده".into(),
                    subtitle: "یادداشت‌ها و پیام‌های نشان‌شده شما".into(),
                    category: "private".into(),
                    handle: "@saved_messages".into(),
                    avatar_initials: "★".into(),
                    avatar_hex: "#0EA5E9".into(),
                    last_message: msg.text.clone(),
                    last_time: now,
                    unread: 0,
                    pinned: true,
                    favorite: true,
                    muted: false,
                    verified: true,
                    online: true,
                    local_note: "فضای امن ذخیره پیام‌ها و یادداشت‌های شخصی".into(),
                    messages: vec![msg],
                    deleted_archive: vec![],
                },
            );
        }
        self.persist(&guard);
        guard.clone()
    }

    pub fn mark_chat_read(&self, chat_id: &str) -> CoreSnapshot {
        let mut guard = self.lock_state();
        if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
            d.unread = 0;
        }
        guard.clone()
    }

    pub fn update_privacy<F: FnOnce(&mut PrivacyState)>(&self, f: F) -> CoreSnapshot {
        let mut guard = self.lock_state();
        f(&mut guard.privacy);
        self.persist(&guard);
        guard.clone()
    }

    pub fn update_prefs<F: FnOnce(&mut UserPrefs)>(&self, f: F) -> CoreSnapshot {
        let mut guard = self.lock_state();
        f(&mut guard.prefs);
        self.persist(&guard);
        guard.clone()
    }

    pub fn rotate_device_hash(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.device_hash = generate_anon_hash();
        self.persist(&guard);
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
            // Always clear any stale transaction_hash before requesting a fresh code
            g.auth.transaction_hash = None;
            g.auth.error_message = None;
            (g.brand, g.device_hash.clone())
        };
        let res = auth::request_otp_live(brand, phone_raw, &dev_hash);
        let mut guard = self.lock_state();
        match res {
            Ok((normalized, tx_hash, msg)) => {
                guard.phone = format!("+{normalized}");
                guard.auth.phone = normalized;
                guard.auth.transaction_hash = Some(tx_hash);
                guard.auth.step = "otp".to_string();
                guard.auth.status_message = msg;
                guard.auth.error_message = None;
                guard.privacy.allowed_count += 1;
            }
            Err(err) => {
                let lower = err.to_ascii_lowercase();
                if lower.contains("expired") || lower.contains("transaction") {
                    guard.auth.transaction_hash = None;
                    guard.auth.step = "phone".to_string();
                    guard.auth.error_message = Some("نشست تایید دو مرحله‌ای منقضی شد؛ لطفاً دوباره کد تایید بگیرید.".into());
                } else {
                    guard.auth.error_message = Some(err);
                }
            }
        }
        self.persist(&guard);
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
        // On explicit resend, request SMS delivery (sendCodeType = 3 for Bale)
        let res = auth::request_otp_live_mode(brand, &phone, &dev_hash, true);
        let mut guard = self.lock_state();
        match res {
            Ok((normalized, tx_hash, _)) => {
                guard.phone = format!("+{normalized}");
                guard.auth.phone = normalized;
                guard.auth.transaction_hash = Some(tx_hash);
                guard.auth.step = "otp".to_string();
                guard.auth.status_message = "کد تایید جدید (پیامکی) به شماره شما ارسال شد.".to_string();
                guard.auth.error_message = None;
                guard.privacy.allowed_count += 1;
            }
            Err(err) => {
                guard.auth.error_message = Some(err);
            }
        }
        self.persist(&guard);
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
                    guard.auth.status_message = "ورود امن انجام شد؛ در حال دریافت گفتگوهای شما...".to_string();
                    guard.auth.error_message = None;
                    guard.privacy.allowed_count += 1;
                    // Clear demo test dialogs immediately so only real user dialogs are shown!
                    guard.dialogs.clear();
                    self.persist(&guard);
                }
                self.sync_dialogs()
            }
            Ok(auth::VerifyOutcome::NeedsPassword) => {
                let mut guard = self.lock_state();
                guard.auth.step = "password".to_string();
                guard.auth.status_message = "تایید دو مرحله‌ای فعال است؛ گذرواژه را وارد کنید.".to_string();
                guard.auth.error_message = None;
                self.persist(&guard);
                guard.clone()
            }
            Err(err) => {
                let lower = err.to_ascii_lowercase();
                let is_expired = lower.contains("expired")
                    || lower.contains("phone_code_expired")
                    || lower.contains("transaction")
                    || lower.contains("(3)");
                if is_expired && !phone.is_empty() {
                    // Automatically request a brand new OTP code instead of trapping the user on an expired code!
                    let resend = auth::request_otp_live(brand, &phone, &dev_hash);
                    let mut guard = self.lock_state();
                    match resend {
                        Ok((normalized, new_tx, _)) => {
                            guard.auth.phone = normalized;
                            guard.auth.transaction_hash = Some(new_tx);
                            guard.auth.step = "otp".to_string();
                            guard.auth.status_message =
                                "کد قبلی منقضی شده بود؛ کد تایید جدید به شماره شما ارسال شد. لطفاً کد جدید را وارد کنید.".to_string();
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
                    self.persist(&guard);
                    return guard.clone();
                }
                let mut guard = self.lock_state();
                guard.auth.error_message = Some(err);
                self.persist(&guard);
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
                {
                    let mut guard = self.lock_state();
                    guard.signed_in = true;
                    guard.display_name = display_name.clone();
                    guard.auth.authenticated = true;
                    guard.auth.mode = "user".to_string();
                    guard.auth.step = "done".to_string();
                    guard.auth.user_id = Some(user_id);
                    guard.auth.display_name = display_name;
                    guard.auth.jwt_token = if jwt.is_empty() { None } else { Some(jwt) };
                    guard.auth.private_key_pem = private_key_pem;
                    guard.auth.api_url = api_url;
                    guard.auth.status_message = "ورود دو مرحله‌ای انجام شد؛ در حال دریافت گفتگوها...".to_string();
                    guard.auth.error_message = None;
                    guard.dialogs.clear();
                    self.persist(&guard);
                }
                return self.sync_dialogs();
            }
            Ok(auth::VerifyOutcome::NeedsPassword) => {
                guard.auth.error_message = Some("گذرواژه نادرست است.".into());
            }
            Err(err) => {
                let lower = err.to_ascii_lowercase();
                if lower.contains("expired") || lower.contains("transaction") {
                    guard.auth.transaction_hash = None;
                    guard.auth.step = "phone".to_string();
                    guard.auth.error_message = Some("نشست تایید دو مرحله‌ای منقضی شد؛ لطفاً دوباره کد تایید بگیرید.".into());
                } else {
                    guard.auth.error_message = Some(err);
                }
            }
        }
        self.persist(&guard);
        guard.clone()
    }

    pub fn auth_reset_step(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.auth.step = "phone".to_string();
        guard.auth.transaction_hash = None;
        guard.auth.error_message = None;
        guard.auth.status_message = "برای شروع، شماره موبایل خود را وارد کنید.".to_string();
        self.persist(&guard);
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
        self.persist(&guard);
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
                // Preserve already-loaded messages & saved-messages chat
                let prev_msgs: std::collections::HashMap<String, Vec<Message>> = guard
                    .dialogs
                    .iter()
                    .map(|d| (d.id.clone(), d.messages.clone()))
                    .collect();
                let saved_chat = guard.dialogs.iter().find(|d| d.id == "saved").cloned();
                for d in &mut fresh {
                    if let Some(old) = prev_msgs.get(&d.id) {
                        if !old.is_empty() {
                            d.messages = old.clone();
                        }
                    }
                }
                if let Some(sc) = saved_chat {
                    fresh.insert(0, sc);
                }
                guard.dialogs = fresh;
                guard.auth.error_message = None;
                guard.auth.status_message = "گفتگوهای زنده همگام‌سازی شدند.".to_string();
                guard.privacy.allowed_count += 1;
                self.persist(&guard);
                guard.clone()
            }
            Err(err) => {
                let mut guard = self.lock_state();
                guard.auth.error_message = Some(err);
                guard.clone()
            }
        }
    }

    pub fn load_chat_history(&self, chat_id: &str) -> CoreSnapshot {
        let (is_user, auth_clone) = {
            let g = self.lock_state();
            (g.signed_in && g.auth.mode == "user" && chat_id != "saved", g.auth.clone())
        };
        if !is_user {
            return self.snapshot();
        }
        match live_sync::load_history(&auth_clone, chat_id) {
            Ok(msgs) => {
                let mut guard = self.lock_state();
                if let Some(d) = guard.dialogs.iter_mut().find(|d| d.id == chat_id) {
                    d.messages = msgs;
                    d.unread = 0;
                }
                guard.auth.error_message = None;
                self.persist(&guard);
                guard.clone()
            }
            Err(err) => {
                let mut guard = self.lock_state();
                guard.auth.error_message = Some(err);
                guard.clone()
            }
        }
    }

    pub fn auth_logout(&self) -> CoreSnapshot {
        let mut guard = self.lock_state();
        guard.signed_in = false;
        guard.auth = AuthState::default();
        guard.dialogs = Self::seed_dialogs(guard.brand);
        guard.active_meet = None;
        self.persist(&guard);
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

    pub fn inspect_link(raw: &str) -> LinkCheckResult {
        let tracking = ["utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content", "fbclid", "gclid", "igshid", "si", "ref"];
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
            let dir = if dir_str.is_empty() { None } else { Some(PathBuf::from(dir_str)) };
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
                "ghost" => p.ghost_mode = val,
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
                "skin" => p.theme_skin = v.clone(),
                "icon" => p.app_icon = v.clone(),
                "wallpaper" => p.wallpaper = v.clone(),
                "fast_motion" => p.fast_motion = v == "true",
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
        let res = NativeCore::inspect_link("http://xn--bcher-kva.example/login?utm_source=ad&fbclid=123&ok=1");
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
        core.update_prefs(|p| p.theme_skin = "noir_oled".into());

        // Corrupt the primary state file; backup should recover cleanly!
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
        assert!(auth::translate_bale_grpc_error("3", Some("PHONE_CODE_EXPIRED")).contains("PHONE_CODE_EXPIRED"));
        assert!(auth::translate_bale_grpc_error("3", Some("PHONE_CODE_INVALID")).contains("اشتباه"));
        assert!(auth::translate_bale_grpc_error("8", Some("FLOOD_WAIT")).contains("۶۰ ثانیه"));
        assert!(auth::translate_bale_grpc_error("14", None).contains("موقتاً در دسترس نیست"));
    }
}
