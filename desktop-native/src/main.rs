mod brand_views;
mod messages;
mod settings_view;
mod theme;

use rubika_plus_core::{Brand, CoreSnapshot, Dialog, LinkCheckResult, NativeCore};
use iced::widget::canvas::Canvas;
use iced::widget::{
    button, column, container, horizontal_space, image, row, scrollable, stack, text, text_input,
    vertical_space, Column,
};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Size, Theme};

use crate::brand_views::{view_brand_feed, view_brand_utility, BrandInputs};
use crate::messages::{Msg, PanelMode, SettingsTab};
use crate::settings_view::{view_settings, SettingsInputs};
use crate::theme::{palette_for, CleanWallpaperCanvas, SkinPalette};

const APP_ICON_BYTES: &[u8] = include_bytes!("../../src-tauri/icons/128x128@2x.png");
const VAZIRMATN_REGULAR: &[u8] = include_bytes!("../assets/Vazirmatn-Regular.ttf");
const VAZIRMATN_BOLD: &[u8] = include_bytes!("../assets/Vazirmatn-Bold.ttf");

pub fn main() -> iced::Result {
    let title = match Brand::current() {
        Brand::Bale => "Bale Plus v1.0.3 — Native Rust Desktop",
        Brand::Rubika => "Rubika Plus v1.0.3 — Native Rust Desktop",
        Brand::Eitaa => "Eitaa Plus v1.0.3 — Native Rust Desktop",
    };

    let win_icon = iced::window::icon::from_file_data(APP_ICON_BYTES, None).ok();

    iced::application(title, App::update, App::view)
        .theme(App::theme)
        .font(VAZIRMATN_REGULAR)
        .font(VAZIRMATN_BOLD)
        .default_font(Font::with_name("Vazirmatn"))
        .window(iced::window::Settings {
            size: Size::new(1280.0, 820.0),
            min_size: Some(Size::new(780.0, 540.0)),
            icon: win_icon,
            ..Default::default()
        })
        .run_with(App::new)
}

struct App {
    snap: CoreSnapshot,
    active_chat_id: String,
    search: String,
    draft: String,
    reply_preview: Option<String>,
    editing_msg_id: Option<String>,
    forward_msg_id: Option<String>,
    forward_no_quote: bool,
    silent_send: bool,
    scheduled_send: Option<String>,
    folder_id: String,
    show_archived: bool,
    show_chat_info: bool,
    chat_note_draft: String,
    show_in_chat_search: bool,
    in_chat_query: String,
    inspected_link: Option<LinkCheckResult>,
    panel: PanelMode,
    settings_tab: SettingsTab,
    settings_search: String,
    decoy_mode: bool,
    show_vault: bool,
    toast: String,
    saved_note_draft: String,
    // Lock & settings form fields
    unlocked: bool,
    unlock_pin: String,
    unlock_err: String,
    pin_draft: String,
    keyword_draft: String,
    snippet_trigger: String,
    snippet_body: String,
    folder_name: String,
    folder_cat: String,
    backup_preview: String,
    // Brand utility inputs
    card_label: String,
    card_num: String,
    card_owner: String,
    card_sheba: String,
    bill_total: String,
    bill_people: String,
    voice_title: String,
    // Auth
    auth_phone: String,
    auth_otp: String,
    auth_password: String,
    auth_loading: bool,
}

impl App {
    fn new() -> (Self, iced::Task<Msg>) {
        let snap = NativeCore::global().snapshot();
        let active_chat_id = snap.dialogs.first().map(|d| d.id.clone()).unwrap_or_default();
        let draft = snap.dialogs.first().map(|d| d.draft.clone()).unwrap_or_default();
        let chat_note_draft = snap.dialogs.first().map(|d| d.local_note.clone()).unwrap_or_default();
        let auth_phone = snap.auth.phone.clone();
        let unlocked = !snap.prefs.has_pin;
        let forward_no_quote = snap.prefs.forward_no_quote;
        (
            Self {
                snap,
                active_chat_id,
                search: String::new(),
                draft,
                reply_preview: None,
                editing_msg_id: None,
                forward_msg_id: None,
                forward_no_quote,
                silent_send: false,
                scheduled_send: None,
                folder_id: "all".into(),
                show_archived: false,
                show_chat_info: false,
                chat_note_draft,
                show_in_chat_search: false,
                in_chat_query: String::new(),
                inspected_link: None,
                panel: PanelMode::Chats,
                settings_tab: SettingsTab::Appearance,
                settings_search: String::new(),
                decoy_mode: false,
                show_vault: false,
                toast: String::new(),
                saved_note_draft: String::new(),
                unlocked,
                unlock_pin: String::new(),
                unlock_err: String::new(),
                pin_draft: String::new(),
                keyword_draft: String::new(),
                snippet_trigger: String::new(),
                snippet_body: String::new(),
                folder_name: String::new(),
                folder_cat: "group".into(),
                backup_preview: String::new(),
                card_label: String::new(),
                card_num: String::new(),
                card_owner: String::new(),
                card_sheba: String::new(),
                bill_total: String::new(),
                bill_people: "2".into(),
                voice_title: String::new(),
                auth_phone,
                auth_otp: String::new(),
                auth_password: String::new(),
                auth_loading: false,
            },
            iced::Task::none(),
        )
    }

    fn theme(&self) -> Theme {
        let pal = palette_for(self.snap.brand, &self.snap.prefs.theme_skin, &self.snap.prefs.accent_hex);
        if pal.is_light { Theme::Light } else { Theme::Dark }
    }

    fn exec_core(&mut self, cmd: &str, payload: serde_json::Value) {
        let raw = NativeCore::global().execute_command(cmd, &payload.to_string());
        if let Ok(s) = serde_json::from_str::<CoreSnapshot>(&raw) {
            self.snap = s;
        } else {
            self.snap = NativeCore::global().snapshot();
        }
    }

    fn update(&mut self, msg: Msg) -> iced::Task<Msg> {
        let core = NativeCore::global();
        match msg {
            Msg::SelectChat(id) => {
                self.active_chat_id = id.clone();
                self.panel = PanelMode::Chats;
                self.snap = core.mark_chat_read(&id);
                self.reply_preview = None;
                self.editing_msg_id = None;
                self.forward_msg_id = None;
                if let Some(d) = self.snap.dialogs.iter().find(|d| d.id == id) {
                    self.draft = d.draft.clone();
                    self.chat_note_draft = d.local_note.clone();
                }
                if self.snap.auth.mode == "user" && id != "saved" {
                    let cid = id.clone();
                    return iced::Task::perform(
                        async move {
                            let (tx, rx) = iced::futures::channel::oneshot::channel();
                            std::thread::spawn(move || {
                                let snap = NativeCore::global().load_chat_history(&cid);
                                let _ = tx.send(snap);
                            });
                            rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                        },
                        Msg::SyncCompleted,
                    );
                }
            }
            Msg::SearchChanged(q) => self.search = q,
            Msg::DraftChanged(d) => {
                self.draft = d.clone();
                if !self.active_chat_id.is_empty() {
                    self.exec_core(
                        "chat_set_draft",
                        serde_json::json!({"chat_id": self.active_chat_id, "draft": d}),
                    );
                }
            }
            Msg::SendMessage => {
                let text = self.draft.trim().to_string();
                if !text.is_empty() && !self.active_chat_id.is_empty() {
                    if let Some(ed_id) = self.editing_msg_id.take() {
                        self.exec_core(
                            "message_edit",
                            serde_json::json!({"chat_id": self.active_chat_id, "message_id": ed_id, "new_text": text}),
                        );
                        self.draft.clear();
                        self.toast = "پیام ویرایش شد ✓".into();
                        return iced::Task::none();
                    }
                    let cid = self.active_chat_id.clone();
                    let rep = self.reply_preview.take();
                    let silent = self.silent_send;
                    let sched = self.scheduled_send.take();
                    self.silent_send = false;
                    self.draft.clear();
                    if self.snap.auth.mode == "user" && cid != "saved" && sched.is_none() {
                        return iced::Task::perform(
                            async move {
                                let (tx, rx) = iced::futures::channel::oneshot::channel();
                                std::thread::spawn(move || {
                                    let _ = NativeCore::global().send_message_ext(&cid, &text, rep, silent, sched);
                                    let _ = tx.send(NativeCore::global().snapshot());
                                });
                                rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                            },
                            Msg::SyncCompleted,
                        );
                    } else if core.send_message_ext(&cid, &text, rep, silent, sched).is_ok() {
                        self.snap = core.snapshot();
                    }
                }
            }
            Msg::ToggleSilentSend => self.silent_send = !self.silent_send,
            Msg::ToggleScheduledSend => {
                self.scheduled_send = if self.scheduled_send.is_some() { None } else { Some("۱ ساعت دیگر".into()) };
            }
            Msg::InsertSnippet(body) => {
                self.draft = body.clone();
                if !self.active_chat_id.is_empty() {
                    self.exec_core(
                        "chat_set_draft",
                        serde_json::json!({"chat_id": self.active_chat_id, "draft": body}),
                    );
                }
            }
            Msg::ReplyTo(snippet) => {
                self.reply_preview = Some(snippet);
                self.editing_msg_id = None;
            }
            Msg::ClearReply => self.reply_preview = None,
            Msg::StartEditMessage(mid, txt) => {
                self.editing_msg_id = Some(mid);
                self.draft = txt;
                self.reply_preview = None;
            }
            Msg::CancelEdit => {
                self.editing_msg_id = None;
                self.draft.clear();
            }
            Msg::DeleteMessage(mid) => {
                self.exec_core(
                    "message_delete",
                    serde_json::json!({"chat_id": self.active_chat_id, "message_id": mid}),
                );
                self.toast = "پیام در گاوصندوق ضدحذف بایگانی شد".into();
            }
            Msg::PinMessage(mid) => {
                self.exec_core(
                    "chat_pin_message",
                    serde_json::json!({"chat_id": self.active_chat_id, "message_id": mid}),
                );
            }
            Msg::OpenForward(mid) => {
                self.forward_msg_id = Some(mid);
                self.forward_no_quote = self.snap.prefs.forward_no_quote;
            }
            Msg::ConfirmForward(to_cid) => {
                if let Some(mid) = self.forward_msg_id.take() {
                    self.exec_core(
                        "message_forward",
                        serde_json::json!({
                            "from_chat_id": self.active_chat_id,
                            "message_id": mid,
                            "to_chat_id": to_cid,
                            "hide_sender": self.forward_no_quote,
                        }),
                    );
                    self.toast = "پیام بازارسال شد ✓".into();
                }
            }
            Msg::ToggleForwardNoQuote => self.forward_no_quote = !self.forward_no_quote,
            Msg::CancelForward => self.forward_msg_id = None,
            Msg::ToggleReaction(msg_id, emoji) => {
                self.snap = core.toggle_reaction(&self.active_chat_id, &msg_id, &emoji);
            }
            Msg::ToggleBookmark(msg_id) => {
                self.snap = core.toggle_bookmark(&self.active_chat_id, &msg_id);
                self.toast = "وضعیت نشانک محلی بروزرسانی شد".into();
            }
            Msg::ToggleBookmarkInChat(chat_id, msg_id) => {
                self.snap = core.toggle_bookmark(&chat_id, &msg_id);
            }
            Msg::JumpToChat(chat_id) => {
                self.active_chat_id = chat_id.clone();
                self.snap = core.mark_chat_read(&chat_id);
                self.panel = PanelMode::Chats;
            }
            Msg::SavedNoteChanged(v) => self.saved_note_draft = v,
            Msg::SavePersonalNote => {
                let txt = self.saved_note_draft.trim().to_string();
                if !txt.is_empty() {
                    self.snap = core.save_personal_note(&txt);
                    self.saved_note_draft.clear();
                    self.toast = "در پیام‌های ذخیره‌شده ثبت شد ★".into();
                }
            }
            Msg::DismissToast => self.toast.clear(),
            Msg::SetFolder(fid) => self.folder_id = fid,
            Msg::ToggleShowArchived => self.show_archived = !self.show_archived,
            Msg::ToggleChatField(cid, field) => {
                self.exec_core("chat_toggle", serde_json::json!({"chat_id": cid, "field": field}));
            }
            Msg::ToggleChatInfoPanel => self.show_chat_info = !self.show_chat_info,
            Msg::ChatNoteChanged(n) => self.chat_note_draft = n,
            Msg::SaveChatNote => {
                let n = self.chat_note_draft.clone();
                self.exec_core("chat_set_note", serde_json::json!({"chat_id": self.active_chat_id, "note": n}));
                self.toast = "یادداشت محلی ذخیره شد ✓".into();
            }
            Msg::ToggleInChatSearch => {
                self.show_in_chat_search = !self.show_in_chat_search;
                if !self.show_in_chat_search {
                    self.in_chat_query.clear();
                }
            }
            Msg::InChatSearchChanged(q) => self.in_chat_query = q,
            Msg::InspectLink(url) => self.inspected_link = Some(NativeCore::inspect_link(&url)),
            Msg::CloseLinkModal => self.inspected_link = None,
            Msg::SetPanel(p) => self.panel = p,
            Msg::SetSettingsTab(t) => self.settings_tab = t,
            Msg::SettingsSearchChanged(s) => self.settings_search = s,
            Msg::ToggleDecoy => self.decoy_mode = !self.decoy_mode,
            Msg::ToggleVaultDrawer => self.show_vault = !self.show_vault,
            Msg::TogglePrivacyBool(key) => {
                let cur = match key {
                    "ghost_read" => self.snap.privacy.ghost_read,
                    "ghost_typing" => self.snap.privacy.ghost_typing,
                    "ghost_online" => self.snap.privacy.ghost_online,
                    "hide_phone" => self.snap.privacy.hide_phone,
                    "confirm_before_call" => self.snap.privacy.confirm_before_call,
                    "link_guard" => self.snap.privacy.link_guard,
                    "edit_history" => self.snap.privacy.edit_history,
                    "exif" => self.snap.privacy.strip_exif,
                    "antidelete" => self.snap.privacy.anti_delete,
                    "streamer" => self.snap.privacy.streamer_mode,
                    "screen_shield" => self.snap.privacy.screen_shield,
                    "fingerprints" => self.snap.privacy.strip_fingerprints,
                    _ => false,
                };
                self.exec_core("privacy_set", serde_json::json!({"key": key, "value": !cur}));
            }
            Msg::SetAutoLockMins(m) => {
                self.exec_core("privacy_set", serde_json::json!({"key": "auto_lock_mins", "value": m}));
            }
            Msg::SetPrefStr(k, v) => {
                self.exec_core("pref_set", serde_json::json!({"key": k, "value": v}));
            }
            Msg::TogglePrefBool(k) => {
                let cur = match k {
                    "fast_motion" => self.snap.prefs.fast_motion,
                    "enter_to_send" => self.snap.prefs.enter_to_send,
                    "group_messages" => self.snap.prefs.group_messages,
                    "show_seconds" => self.snap.prefs.show_seconds,
                    "forward_no_quote" => self.snap.prefs.forward_no_quote,
                    _ => false,
                };
                self.exec_core("pref_set", serde_json::json!({"key": k, "value": (!cur).to_string()}));
            }
            Msg::SetFontScale(f) => {
                self.exec_core("pref_set", serde_json::json!({"key": "font_scale", "value": format!("{f:.2}")}));
            }
            Msg::SetBubbleRadius(r) => {
                self.exec_core("pref_set", serde_json::json!({"key": "bubble_radius", "value": r.to_string()}));
            }
            Msg::SetAutoSyncSecs(s) => {
                self.exec_core("pref_set", serde_json::json!({"key": "auto_sync_secs", "value": s.to_string()}));
            }
            Msg::PinDraftChanged(v) => self.pin_draft = v.chars().filter(|c| c.is_ascii_digit()).take(6).collect(),
            Msg::SavePin => {
                if self.pin_draft.len() >= 4 {
                    let p = self.pin_draft.clone();
                    self.exec_core("pin_set", serde_json::json!({"pin": p}));
                    self.pin_draft.clear();
                    self.toast = "قفل PIN ذخیره شد ✓".into();
                } else {
                    self.toast = "رمز باید حداقل ۴ رقم باشد".into();
                }
            }
            Msg::RemovePin => {
                self.exec_core("pin_set", serde_json::json!({"pin": ""}));
                self.toast = "قفل PIN حذف شد".into();
            }
            Msg::LockNow => {
                if self.snap.prefs.has_pin {
                    self.unlocked = false;
                    self.unlock_pin.clear();
                    self.unlock_err.clear();
                }
            }
            Msg::UnlockPinDigit(d) => {
                if self.unlock_pin.len() < 6 {
                    self.unlock_pin.push_str(&d);
                    self.unlock_err.clear();
                }
            }
            Msg::UnlockBackspace => {
                self.unlock_pin.pop();
                self.unlock_err.clear();
            }
            Msg::UnlockSubmit => {
                let raw = core.execute_command("pin_verify", &serde_json::json!({"pin": self.unlock_pin}).to_string());
                let ok = serde_json::from_str::<serde_json::Value>(&raw)
                    .ok()
                    .and_then(|v| v["ok"].as_bool())
                    .unwrap_or(false);
                if ok {
                    self.unlocked = true;
                    self.unlock_pin.clear();
                } else {
                    self.unlock_err = "رمز عبور نادرست است".into();
                    self.unlock_pin.clear();
                }
            }
            Msg::KeywordDraftChanged(v) => self.keyword_draft = v,
            Msg::AddKeyword => {
                let w = self.keyword_draft.trim().to_string();
                if !w.is_empty() {
                    self.exec_core("keyword_add", serde_json::json!({"word": w}));
                    self.keyword_draft.clear();
                }
            }
            Msg::RemoveKeyword(w) => self.exec_core("keyword_remove", serde_json::json!({"word": w})),
            Msg::SnippetTriggerChanged(v) => self.snippet_trigger = v,
            Msg::SnippetBodyChanged(v) => self.snippet_body = v,
            Msg::AddSnippet => {
                if !self.snippet_trigger.trim().is_empty() && !self.snippet_body.trim().is_empty() {
                    let tr = self.snippet_trigger.clone();
                    let bd = self.snippet_body.clone();
                    self.exec_core("snippet_upsert", serde_json::json!({"id": "", "trigger": tr, "body": bd}));
                    self.snippet_trigger.clear();
                    self.snippet_body.clear();
                }
            }
            Msg::DeleteSnippet(id) => self.exec_core("snippet_delete", serde_json::json!({"id": id})),
            Msg::FolderNameChanged(v) => self.folder_name = v,
            Msg::FolderCatChanged(v) => self.folder_cat = v,
            Msg::AddFolder => {
                if !self.folder_name.trim().is_empty() {
                    let name = self.folder_name.clone();
                    let cat = self.folder_cat.clone();
                    self.exec_core("folder_upsert", serde_json::json!({"id": "", "name": name, "categories": [cat], "unread_only": false, "favorites_only": false, "enabled": true}));
                    self.folder_name.clear();
                }
            }
            Msg::ToggleFolderEnabled(id, en) => {
                self.exec_core("folder_upsert", serde_json::json!({"id": id, "name": "", "enabled": en}));
            }
            Msg::DeleteFolder(id) => self.exec_core("folder_delete", serde_json::json!({"id": id})),
            Msg::ExportBackup => {
                self.backup_preview = core.execute_command("export_backup", "{}");
                self.toast = "پشتیبان JSON تولید شد ✓".into();
            }
            Msg::ClearCache => {
                self.exec_core("clear_cache", serde_json::json!({}));
                self.toast = "کش پیام‌ها پاکسازی شد".into();
            }
            Msg::ResetPrefs => {
                self.exec_core("reset_prefs", serde_json::json!({}));
                self.toast = "تنظیمات ظاهری بازنشانی شد".into();
            }
            Msg::RotateDeviceHash => {
                self.snap = core.rotate_device_hash();
                self.toast = "شناسه دستگاه جدید ساخته شد".into();
            }
            Msg::StartMeet(video) => self.snap = core.start_meet(&self.active_chat_id, video),
            Msg::ToggleMeetMute => self.snap = core.toggle_meet_mute(),
            Msg::ToggleMeetVideo => self.snap = core.toggle_meet_video(),
            Msg::EndMeet => self.snap = core.end_meet(),
            Msg::WipeData => {
                self.snap = core.wipe_all();
                self.toast = "داده‌های محلی پاکسازی شد".into();
            }
            Msg::CardLabelChanged(v) => self.card_label = v,
            Msg::CardNumChanged(v) => self.card_num = v,
            Msg::CardOwnerChanged(v) => self.card_owner = v,
            Msg::CardShebaChanged(v) => self.card_sheba = v,
            Msg::AddCard => {
                let lb = self.card_label.clone();
                let num = self.card_num.clone();
                let ow = self.card_owner.clone();
                let sh = self.card_sheba.clone();
                self.exec_core("card_add", serde_json::json!({"label": lb, "card_number": num, "owner_name": ow, "sheba": sh}));
                self.card_label.clear();
                self.card_num.clear();
                self.card_owner.clear();
                self.card_sheba.clear();
            }
            Msg::DeleteCard(id) => self.exec_core("card_delete", serde_json::json!({"id": id})),
            Msg::ShareTextToChat(cid, txt) => {
                self.exec_core("message_send_ext", serde_json::json!({"chat_id": cid, "text": txt, "reply_to": "", "silent": false}));
                self.active_chat_id = cid;
                self.panel = PanelMode::Chats;
                self.toast = "در گفتگو ارسال شد ✓".into();
            }
            Msg::BillTotalChanged(v) => self.bill_total = v,
            Msg::BillPeopleChanged(v) => self.bill_people = v,
            Msg::VoiceTitleChanged(v) => self.voice_title = v,
            Msg::StartVoiceRoom(cid, title) => self.exec_core("voice_room_start", serde_json::json!({"chat_id": cid, "title": title})),
            Msg::VoiceRoomToggleHand => self.exec_core("voice_room_toggle_hand", serde_json::json!({})),
            Msg::VoiceRoomToggleMute => self.exec_core("voice_room_toggle_mute", serde_json::json!({})),
            Msg::VoiceRoomEnd => self.exec_core("voice_room_end", serde_json::json!({})),
            Msg::AuthPhoneChanged(v) => self.auth_phone = v,
            Msg::AuthOtpChanged(v) => self.auth_otp = v,
            Msg::AuthPasswordChanged(v) => self.auth_password = v,
            Msg::AuthSubmitPhone => {
                if self.auth_loading { return iced::Task::none(); }
                self.auth_loading = true;
                let phone = self.auth_phone.clone();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || { let _ = tx.send(NativeCore::global().auth_request_otp(&phone)); });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthSubmitOtp => {
                if self.auth_loading { return iced::Task::none(); }
                self.auth_loading = true;
                let code = self.auth_otp.clone();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || { let _ = tx.send(NativeCore::global().auth_verify_otp(&code)); });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthResendOtp => {
                if self.auth_loading { return iced::Task::none(); }
                self.auth_loading = true;
                self.auth_otp.clear();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || { let _ = tx.send(NativeCore::global().auth_resend_otp()); });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthSubmitPassword => {
                if self.auth_loading { return iced::Task::none(); }
                self.auth_loading = true;
                let pw = self.auth_password.clone();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || { let _ = tx.send(NativeCore::global().auth_verify_password(&pw)); });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthCompleted(snap) => {
                self.auth_loading = false;
                if snap.auth.step == "otp" && snap.auth.status_message.contains("جدید") {
                    self.auth_otp.clear();
                }
                self.snap = snap;
            }
            Msg::AuthReset => {
                self.auth_loading = false;
                self.auth_otp.clear();
                self.auth_password.clear();
                self.snap = core.auth_reset_step();
            }
            Msg::AuthEnterDemo => {
                self.auth_loading = false;
                self.snap = core.auth_enter_demo();
            }
            Msg::AuthLogout => {
                self.auth_loading = false;
                self.auth_otp.clear();
                self.auth_password.clear();
                self.snap = core.auth_logout();
            }
            Msg::SyncDialogs => {
                self.toast = "در حال همگام‌سازی گفتگوها...".into();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || { let _ = tx.send(NativeCore::global().sync_dialogs()); });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::SyncCompleted,
                );
            }
            Msg::SyncCompleted(snap) => {
                self.snap = snap;
                if self.active_chat_id.is_empty() || !self.snap.dialogs.iter().any(|d| d.id == self.active_chat_id) {
                    self.active_chat_id = self.snap.dialogs.first().map(|d| d.id.clone()).unwrap_or_default();
                }
                if let Some(ref err) = self.snap.auth.error_message {
                    self.toast = err.clone();
                } else {
                    self.toast = "گفتگوها همگام‌سازی شدند ✓".into();
                }
            }
            Msg::Noop(_) => {}
        }
        iced::Task::none()
    }

    fn view(&self) -> Element<'_, Msg> {
        let pal = palette_for(self.snap.brand, &self.snap.prefs.theme_skin, &self.snap.prefs.accent_hex);

        if !self.snap.signed_in {
            return self.view_sign_in(pal);
        }

        if self.snap.prefs.has_pin && !self.unlocked {
            return self.view_lock_screen(pal);
        }

        if self.decoy_mode {
            return container(
                column![
                    row![
                        text("notes.md — Local Workspace").size(15).color(pal.text),
                        horizontal_space(),
                        button(text("خروج از حالت مخفی").size(13)).on_press(Msg::ToggleDecoy).padding([6, 14]),
                    ]
                    .align_y(Alignment::Center),
                    text("کارهای امروز:\n- بررسی ایمیل‌ها\n- جلسه ساعت ۱۶\n- خرید کتاب").size(14).color(pal.text_sub),
                ]
                .spacing(16)
                .padding(28),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::from_rgb8(16, 20, 28))),
                ..Default::default()
            })
            .into();
        }

        let rail = self.view_rail(pal);
        let main_area: Element<'_, Msg> = match self.panel {
            PanelMode::Settings => view_settings(
                &self.snap,
                pal,
                SettingsInputs {
                    tab: self.settings_tab,
                    search: &self.settings_search,
                    pin_draft: &self.pin_draft,
                    keyword_draft: &self.keyword_draft,
                    snippet_trigger: &self.snippet_trigger,
                    snippet_body: &self.snippet_body,
                    folder_name: &self.folder_name,
                    folder_cat: &self.folder_cat,
                    backup_preview: &self.backup_preview,
                },
            ),
            PanelMode::BrandFeed => row![self.view_sidebar(pal), view_brand_feed(&self.snap, pal)]
                .spacing(8)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            PanelMode::BrandUtility => row![
                self.view_sidebar(pal),
                view_brand_utility(
                    &self.snap,
                    pal,
                    BrandInputs {
                        card_label: &self.card_label,
                        card_num: &self.card_num,
                        card_owner: &self.card_owner,
                        card_sheba: &self.card_sheba,
                        bill_total: &self.bill_total,
                        bill_people: &self.bill_people,
                        voice_title: &self.voice_title,
                    },
                )
            ]
            .spacing(8)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
            PanelMode::Bookmarks => row![self.view_sidebar(pal), self.view_bookmarks(pal)]
                .spacing(8)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            PanelMode::Chats => {
                if self.show_chat_info {
                    row![self.view_sidebar(pal), self.view_chat_stage(pal), self.view_chat_info_panel(pal)]
                        .spacing(8)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .into()
                } else {
                    row![self.view_sidebar(pal), self.view_chat_stage(pal)]
                        .spacing(8)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .into()
                }
            }
        };

        let mut root_col = Column::new()
            .spacing(6)
            .padding(8)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(row![rail, main_area].spacing(8).width(Length::Fill).height(Length::Fill));

        if !self.toast.is_empty() {
            root_col = root_col.push(
                container(
                    row![
                        text(self.toast.clone()).size(12).color(pal.text),
                        horizontal_space(),
                        button(text("✕").size(11).color(pal.text_sub)).on_press(Msg::DismissToast).padding([2, 8]),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([8, 14])
                .width(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(pal.accent_soft)),
                    border: Border { color: pal.accent, width: 1.0, radius: 10.0.into() },
                    ..Default::default()
                }),
            );
        }

        container(root_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.shell)),
                ..Default::default()
            })
            .into()
    }

    fn view_rail(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let icon_img = image(image::Handle::from_bytes(APP_ICON_BYTES))
            .width(Length::Fixed(38.0))
            .height(Length::Fixed(38.0));

        let nav_btn = |label: &'static str, active: bool, msg: Msg| {
            button(text(label).size(12).color(if active { Color::WHITE } else { pal.text_sub }))
                .on_press(msg)
                .width(Length::Fill)
                .padding([10, 4])
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active { pal.accent } else { Color::TRANSPARENT })),
                    border: Border { radius: 11.0.into(), ..Default::default() },
                    ..Default::default()
                })
        };

        let feed_label = match self.snap.brand {
            Brand::Bale => "ویترین",
            Brand::Rubika => "روبینو",
            Brand::Eitaa => "خبرخوان",
        };
        let util_label = match self.snap.brand {
            Brand::Bale => "کارت",
            Brand::Rubika => "ویس‌چت",
            Brand::Eitaa => "مطالعه",
        };

        container(
            column![
                container(icon_img).center_x(Length::Fill),
                nav_btn("چت", self.panel == PanelMode::Chats, Msg::SetPanel(PanelMode::Chats)),
                nav_btn(feed_label, self.panel == PanelMode::BrandFeed, Msg::SetPanel(PanelMode::BrandFeed)),
                nav_btn(util_label, self.panel == PanelMode::BrandUtility, Msg::SetPanel(PanelMode::BrandUtility)),
                nav_btn("نشانک", self.panel == PanelMode::Bookmarks, Msg::SetPanel(PanelMode::Bookmarks)),
                nav_btn("تنظیمات", self.panel == PanelMode::Settings, Msg::SetPanel(PanelMode::Settings)),
                vertical_space(),
                button(text(format!("🛡 {}", self.snap.privacy.blocked_count)).size(11).color(pal.accent))
                    .on_press(Msg::SetPanel(PanelMode::Settings))
                    .width(Length::Fill)
                    .padding([6, 4])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.accent_soft)),
                        border: Border { radius: 9.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
                nav_btn("مخفی", false, Msg::ToggleDecoy),
            ]
            .spacing(7)
            .padding(8),
        )
        .width(Length::Fixed(72.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.rail)),
            border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
            ..Default::default()
        })
        .into()
    }

    fn view_sidebar(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let q = self.search.trim().to_lowercase();
        let active_folder = self.snap.folders.iter().find(|f| f.id == self.folder_id);
        let archived_count = self.snap.dialogs.iter().filter(|d| d.archived).count();

        let mut filtered: Vec<&Dialog> = self
            .snap
            .dialogs
            .iter()
            .filter(|d| {
                let arch_ok = if self.show_archived { d.archived } else { !d.archived };
                let folder_ok = match active_folder {
                    None => true,
                    Some(f) if f.id == "all" => true,
                    Some(f) => {
                        (!f.unread_only || d.unread > 0 || d.marked_unread)
                            && (!f.favorites_only || d.favorite)
                            && (f.categories.is_empty() || f.categories.contains(&d.category))
                    }
                };
                let query_ok = q.is_empty()
                    || d.title.to_lowercase().contains(&q)
                    || d.last_message.to_lowercase().contains(&q);
                arch_ok && folder_ok && query_ok
            })
            .collect();
        filtered.sort_by_key(|d| !d.pinned);

        let mut folders_row = row![].spacing(4);
        for f in self.snap.folders.iter().filter(|f| f.enabled).take(5) {
            let active = self.folder_id == f.id;
            folders_row = folders_row.push(
                button(text(f.name.clone()).size(11).color(if active { Color::WHITE } else { pal.text_sub }))
                    .on_press(Msg::SetFolder(f.id.clone()))
                    .padding([5, 9])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(if active { pal.accent } else { pal.panel_alt })),
                        border: Border { radius: 9.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
            );
        }

        let mut list_col = Column::new().spacing(4);
        if archived_count > 0 || self.show_archived {
            list_col = list_col.push(
                button(text(if self.show_archived {
                    "← بازگشت به گفتگوهای اصلی".to_string()
                } else {
                    format!("بایگانی‌شده ({archived_count})")
                }).size(12).color(pal.accent))
                .on_press(Msg::ToggleShowArchived)
                .width(Length::Fill)
                .padding([7, 10]),
            );
        }

        for d in filtered {
            let active = d.id == self.active_chat_id;
            let preview_txt = if self.snap.privacy.streamer_mode {
                "••••••".to_string()
            } else if !d.draft.is_empty() {
                format!("پیش‌نویس: {}", d.draft)
            } else {
                d.last_message.clone()
            };
            let title_row = row![
                text(format!("{}{}", if d.pinned { "📌 " } else { "" }, d.title)).size(14).color(pal.text),
                horizontal_space(),
                text(d.last_time.clone()).size(11).color(pal.text_sub),
            ]
            .align_y(Alignment::Center);

            let sub_row = row![
                text(preview_txt).size(12).color(if d.draft.is_empty() { pal.text_sub } else { pal.danger }),
                horizontal_space(),
                if d.unread > 0 {
                    Element::from(
                        container(text(d.unread.to_string()).size(11).color(Color::WHITE))
                            .padding([2, 7])
                            .style(move |_| container::Style {
                                background: Some(Background::Color(if d.muted { pal.panel_alt } else { pal.accent })),
                                border: Border { radius: 99.0.into(), ..Default::default() },
                                ..Default::default()
                            }),
                    )
                } else {
                    Element::from(text(""))
                }
            ]
            .align_y(Alignment::Center);

            let av_color = crate::theme::parse_hex_color(&d.avatar_hex, pal.accent);
            let avatar = container(text(d.avatar_initials.clone()).size(13).color(Color::WHITE))
                .width(Length::Fixed(34.0))
                .height(Length::Fixed(34.0))
                .center_x(Length::Fixed(34.0))
                .center_y(Length::Fixed(34.0))
                .style(move |_| container::Style {
                    background: Some(Background::Color(av_color)),
                    border: Border { radius: 99.0.into(), ..Default::default() },
                    ..Default::default()
                });

            list_col = list_col.push(
                button(row![avatar, column![title_row, sub_row].spacing(3)].spacing(10).align_y(Alignment::Center))
                    .on_press(Msg::SelectChat(d.id.clone()))
                    .width(Length::Fill)
                    .padding([9, 11])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(if active { pal.accent_soft } else { Color::TRANSPARENT })),
                        border: Border {
                            color: if active { pal.accent } else { Color::TRANSPARENT },
                            width: if active { 1.0 } else { 0.0 },
                            radius: 11.0.into(),
                        },
                        ..Default::default()
                    }),
            );
        }

        container(
            column![
                row![
                    text(self.snap.brand.display_name()).size(17).color(pal.text),
                    horizontal_space(),
                    button(text("↻").size(13).color(pal.text)).on_press(Msg::SyncDialogs).padding([5, 9]),
                    button(text("تماس").size(12).color(Color::WHITE))
                        .on_press(Msg::StartMeet(true))
                        .padding([5, 11])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.accent)),
                            border: Border { radius: 9.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                ]
                .align_y(Alignment::Center),
                text_input("جستجو در گفتگوها...", &self.search).on_input(Msg::SearchChanged).padding([8, 12]).size(13),
                scrollable(folders_row).direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::new().width(0).scroller_width(0))),
                scrollable(list_col).height(Length::Fill),
            ]
            .spacing(9)
            .padding(12),
        )
        .width(Length::Fixed(305.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.panel)),
            border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
            ..Default::default()
        })
        .into()
    }

    fn view_chat_stage(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let active = self.snap.dialogs.iter().find(|d| d.id == self.active_chat_id);
        let Some(chat) = active else {
            return container(text("یک گفتگو را انتخاب کنید").size(16).color(pal.text_sub))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into();
        };

        let header = container(
            row![
                column![
                    text(chat.title.clone()).size(16).color(pal.text),
                    text(format!("{} • {}", chat.subtitle, if self.snap.privacy.ghost_read { "حالت روح فعال" } else { "عادی" }))
                        .size(11)
                        .color(pal.text_sub),
                ]
                .spacing(2),
                horizontal_space(),
                button(text("جستجو").size(12).color(pal.text)).on_press(Msg::ToggleInChatSearch).padding([6, 10]),
                button(text(if chat.pinned { "سنجاق‌شده" } else { "سنجاق" }).size(12).color(pal.text))
                    .on_press(Msg::ToggleChatField(chat.id.clone(), "pinned"))
                    .padding([6, 10]),
                button(text(if chat.muted { "باصدا" } else { "بی‌صدا" }).size(12).color(pal.text))
                    .on_press(Msg::ToggleChatField(chat.id.clone(), "muted"))
                    .padding([6, 10]),
                button(text("اطلاعات و یادداشت").size(12).color(pal.accent))
                    .on_press(Msg::ToggleChatInfoPanel)
                    .padding([6, 10]),
                button(text(format!("ضدحذف ({})", chat.deleted_archive.len())).size(12).color(pal.text))
                    .on_press(Msg::ToggleVaultDrawer)
                    .padding([6, 10]),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([11, 16])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.panel)),
            border: Border { color: pal.border, width: 1.0, radius: 0.0.into() },
            ..Default::default()
        });

        let mut msg_col = Column::new().spacing(8).padding(16);

        if self.show_in_chat_search {
            msg_col = msg_col.push(
                text_input("جستجو در پیام‌های این گفتگو...", &self.in_chat_query)
                    .on_input(Msg::InChatSearchChanged)
                    .padding([8, 12])
                    .size(13),
            );
        }

        if let Some(ref pin_id) = chat.pinned_message_id {
            if let Some(pm) = chat.messages.iter().find(|m| &m.id == pin_id) {
                msg_col = msg_col.push(
                    container(
                        row![
                            text(format!("📌 سنجاق‌شده: {}", pm.text)).size(12).color(pal.accent),
                            horizontal_space(),
                            button(text("✕").size(11)).on_press(Msg::PinMessage(String::new())).padding([2, 6]),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 12])
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.accent_soft)),
                        border: Border { radius: 9.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
                );
            }
        }

        if self.show_vault {
            let mut v_col = Column::new().spacing(4);
            v_col = v_col.push(
                row![
                    text("آرشیو ضدحذف محلی (Anti-Delete Vault):").size(12).color(pal.danger),
                    horizontal_space(),
                    button(text("بستن ✕").size(11)).on_press(Msg::ToggleVaultDrawer).padding([2, 8]),
                ]
                .align_y(Alignment::Center),
            );
            if chat.deleted_archive.is_empty() {
                v_col = v_col.push(text("هنوز پیام حذف‌شده‌ای ثبت نشده است.").size(12).color(pal.text_sub));
            } else {
                for del in &chat.deleted_archive {
                    v_col = v_col.push(text(format!("• {} ({}): {}", del.sender, del.time, del.text)).size(12).color(pal.text));
                }
            }
            msg_col = msg_col.push(
                container(v_col).padding(10).width(Length::Fill).style(move |_| container::Style {
                    background: Some(Background::Color(Color::from_rgba(0.94, 0.27, 0.27, 0.14))),
                    border: Border { color: pal.danger, width: 1.0, radius: 10.0.into() },
                    ..Default::default()
                }),
            );
        }

        if let Some(ref f_mid) = self.forward_msg_id {
            let mut fwd_row = row![
                text("بازارسال به:").size(12).color(pal.accent),
                button(text(if self.forward_no_quote { "بدون نام ✓" } else { "با نام فرستنده" }).size(11))
                    .on_press(Msg::ToggleForwardNoQuote)
                    .padding([4, 8]),
            ]
            .spacing(6)
            .align_y(Alignment::Center);
            for d in self.snap.dialogs.iter().take(4) {
                fwd_row = fwd_row.push(
                    button(text(d.title.clone()).size(11).color(Color::WHITE))
                        .on_press(Msg::ConfirmForward(d.id.clone()))
                        .padding([4, 10]),
                );
            }
            fwd_row = fwd_row.push(button(text("لغو").size(11)).on_press(Msg::CancelForward).padding([4, 8]));
            msg_col = msg_col.push(
                container(fwd_row)
                    .padding(10)
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.accent_soft)),
                        border: Border { color: pal.accent, width: 1.0, radius: 10.0.into() },
                        ..Default::default()
                    }),
            );
            let _ = f_mid;
        }

        let iq = self.in_chat_query.trim().to_lowercase();
        for m in &chat.messages {
            if !iq.is_empty() && !m.text.to_lowercase().contains(&iq) && !m.sender.to_lowercase().contains(&iq) {
                continue;
            }
            let mut bubble_col = Column::new().spacing(4);
            if !m.outgoing {
                bubble_col = bubble_col.push(text(m.sender.clone()).size(12).color(pal.accent));
            }
            if let Some(ref ff) = m.forwarded_from {
                bubble_col = bubble_col.push(text(format!("بازارسال از {ff}")).size(11).color(pal.accent));
            }
            if let Some(ref rep) = m.reply_to {
                bubble_col = bubble_col.push(
                    container(text(rep.clone()).size(11).color(pal.text_sub))
                        .padding([4, 8])
                        .style(move |_| container::Style {
                            background: Some(Background::Color(pal.accent_soft)),
                            border: Border { radius: 7.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                );
            }
            bubble_col = bubble_col.push(
                text(m.text.clone())
                    .size(14.0 * self.snap.prefs.font_scale)
                    .color(if m.outgoing { pal.bubble_out_text } else { pal.text }),
            );

            if let Some(ref prev) = m.edited_previous {
                bubble_col = bubble_col.push(text(format!("نسخه قبلی: {prev}")).size(11).color(pal.warning));
            }

            let mut meta_row = row![
                text(format!(
                    "{}{}{}{}",
                    if m.silent { "🔕 " } else { "" },
                    if m.edited { "ویرایش‌شده • " } else { "" },
                    m.time,
                    if m.outgoing { " ✓✓" } else { "" }
                ))
                .size(11)
                .color(if m.outgoing { Color::from_rgba(1.0, 1.0, 1.0, 0.78) } else { pal.text_sub }),
            ]
            .spacing(5)
            .align_y(Alignment::Center);

            for r in &m.reactions {
                meta_row = meta_row.push(
                    button(text(format!("{} {}", r.emoji, r.count)).size(11).color(pal.text))
                        .on_press(Msg::ToggleReaction(m.id.clone(), r.emoji.clone()))
                        .padding([2, 6]),
                );
            }

            meta_row = meta_row
                .push(horizontal_space())
                .push(button(text("+❤️").size(11)).on_press(Msg::ToggleReaction(m.id.clone(), "❤️".into())).padding([2, 4]))
                .push(button(text(if m.bookmarked { "★" } else { "☆" }).size(12).color(pal.warning)).on_press(Msg::ToggleBookmark(m.id.clone())).padding([2, 4]))
                .push(button(text("پاسخ").size(11)).on_press(Msg::ReplyTo(format!("{}: {}", m.sender, m.text.chars().take(36).collect::<String>()))).padding([2, 4]))
                .push(button(text("فوروارد").size(11)).on_press(Msg::OpenForward(m.id.clone())).padding([2, 4]))
                .push(button(text("سنجاق").size(11)).on_press(Msg::PinMessage(m.id.clone())).padding([2, 4]));

            if m.outgoing {
                meta_row = meta_row.push(
                    button(text("ویرایش").size(11))
                        .on_press(Msg::StartEditMessage(m.id.clone(), m.text.clone()))
                        .padding([2, 4]),
                );
            }
            meta_row = meta_row.push(
                button(text("حذف").size(11).color(pal.danger))
                    .on_press(Msg::DeleteMessage(m.id.clone()))
                    .padding([2, 4]),
            );

            bubble_col = bubble_col.push(meta_row);

            let radius = self.snap.prefs.bubble_radius as f32;
            let bubble = container(bubble_col)
                .max_width(560)
                .padding([10, 14])
                .style(move |_| container::Style {
                    background: Some(Background::Color(if m.outgoing { pal.bubble_out } else { pal.bubble_in })),
                    border: Border { color: pal.border, width: 1.0, radius: radius.into() },
                    ..Default::default()
                });

            let aligned = if m.outgoing { row![horizontal_space(), bubble] } else { row![bubble, horizontal_space()] };
            msg_col = msg_col.push(aligned);
        }

        let mut composer_col = Column::new().spacing(6);
        if self.draft.starts_with('/') {
            let mut sn_row = row![text("اسنیپت‌ها:").size(11).color(pal.accent)].spacing(6).align_y(Alignment::Center);
            for sn in self.snap.snippets.iter().filter(|s| s.trigger.starts_with(self.draft.trim())).take(4) {
                sn_row = sn_row.push(
                    button(text(format!("{} → {}", sn.trigger, sn.body)).size(11))
                        .on_press(Msg::InsertSnippet(sn.body.clone()))
                        .padding([3, 8]),
                );
            }
            composer_col = composer_col.push(sn_row);
        }

        if let Some(ref rep) = self.reply_preview {
            composer_col = composer_col.push(
                row![
                    text(format!("پاسخ به: {rep}")).size(12).color(pal.accent),
                    horizontal_space(),
                    button(text("✕").size(12)).on_press(Msg::ClearReply).padding([2, 6]),
                ]
                .align_y(Alignment::Center),
            );
        } else if self.editing_msg_id.is_some() {
            composer_col = composer_col.push(
                row![
                    text("در حال ویرایش پیام...").size(12).color(pal.warning),
                    horizontal_space(),
                    button(text("انصراف ✕").size(12)).on_press(Msg::CancelEdit).padding([2, 6]),
                ]
                .align_y(Alignment::Center),
            );
        }

        composer_col = composer_col.push(
            row![
                button(text(if self.silent_send { "🔕 بی‌صدا ✓" } else { "🔕 بی‌صدا" }).size(11))
                    .on_press(Msg::ToggleSilentSend)
                    .padding([5, 9]),
                button(text(if self.scheduled_send.is_some() { "🕒 زمان‌بندی ✓" } else { "🕒 زمان‌بندی" }).size(11))
                    .on_press(Msg::ToggleScheduledSend)
                    .padding([5, 9]),
                horizontal_space(),
                for_snippet_quick(&self.snap, pal),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );

        composer_col = composer_col.push(
            row![
                text_input("پیام خود را بنویسید (یا / برای اسنیپت)...", &self.draft)
                    .on_input(Msg::DraftChanged)
                    .on_submit(Msg::SendMessage)
                    .padding([10, 14])
                    .size(14),
                button(text(if self.editing_msg_id.is_some() { "ثبت ویرایش" } else { "ارسال" }).size(14).color(Color::WHITE))
                    .on_press(Msg::SendMessage)
                    .padding([10, 18])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.accent)),
                        border: Border { radius: 10.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );

        let composer = container(composer_col)
            .padding([10, 14])
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                ..Default::default()
            });

        let bg_canvas: Element<'_, Msg> = Canvas::new(CleanWallpaperCanvas {
            accent: pal.accent,
            canvas_bg: pal.canvas_bg,
            text_sub: pal.text_sub,
            wallpaper: self.snap.prefs.wallpaper.clone(),
            is_light: pal.is_light,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        let chat_foreground = column![header, scrollable(msg_col).height(Length::Fill), container(composer).padding([8, 14])]
            .width(Length::Fill)
            .height(Length::Fill);

        let mut layers = stack![bg_canvas, chat_foreground];
        if let Some(ref meet) = self.snap.active_meet {
            let bubble = container(
                row![
                    column![
                        text(format!("● زنده • {}", meet.room_title)).size(13).color(Color::WHITE),
                        text(format!("{} شرکت‌کننده", meet.participants)).size(11).color(Color::from_rgba(1.0, 1.0, 1.0, 0.78)),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    button(text(if meet.muted { "وصل صدا" } else { "بی‌صدا" }).size(12).color(Color::WHITE)).on_press(Msg::ToggleMeetMute).padding([6, 10]),
                    button(text(if meet.video { "دوربین روشن" } else { "دوربین خاموش" }).size(12).color(Color::WHITE)).on_press(Msg::ToggleMeetVideo).padding([6, 10]),
                    button(text("پایان").size(12).color(Color::WHITE)).on_press(Msg::EndMeet).padding([6, 12]),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([10, 16])
            .max_width(520)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.06, 0.12, 0.16, 0.94))),
                border: Border { color: pal.accent, width: 1.5, radius: 99.0.into() },
                ..Default::default()
            });
            layers = layers.push(container(bubble).padding([76, 18]).align_x(iced::alignment::Horizontal::Center).width(Length::Fill));
        }

        if let Some(ref link) = self.inspected_link {
            let modal = container(
                column![
                    text("گزارش امنیتی لینک (Link Guard)").size(15).color(pal.accent),
                    text(format!("دامنه: {} • پارامتر ردیابی حذف‌شده: {}", link.host, link.stripped_params)).size(12).color(pal.text),
                    text(link.clean_url.clone()).size(12).color(pal.text_sub),
                    button(text("بستن").size(12).color(Color::WHITE)).on_press(Msg::CloseLinkModal).padding([6, 14]),
                ]
                .spacing(8),
            )
            .padding(16)
            .max_width(440)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.accent, width: 1.5, radius: 14.0.into() },
                ..Default::default()
            });
            layers = layers.push(container(modal).center_x(Length::Fill).center_y(Length::Fill));
        }

        container(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_chat_info_panel(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let Some(chat) = self.snap.dialogs.iter().find(|d| d.id == self.active_chat_id) else {
            return container(text("")).width(Length::Fixed(0.0)).into();
        };
        let mut col = Column::new().spacing(10).padding(16);
        col = col
            .push(row![
                text("اطلاعات گفتگو").size(15).color(pal.text),
                horizontal_space(),
                button(text("✕").size(12)).on_press(Msg::ToggleChatInfoPanel).padding([2, 8]),
            ])
            .push(text(chat.title.clone()).size(16).color(pal.accent))
            .push(text(chat.handle.clone()).size(12).color(pal.text_sub))
            .push(row![
                button(text(if chat.favorite { "برگزیده ★" } else { "علاقه‌مندی ☆" }).size(11))
                    .on_press(Msg::ToggleChatField(chat.id.clone(), "favorite"))
                    .padding([5, 9]),
                button(text(if chat.archived { "خروج از بایگانی" } else { "بایگانی" }).size(11))
                    .on_press(Msg::ToggleChatField(chat.id.clone(), "archived"))
                    .padding([5, 9]),
            ].spacing(6))
            .push(text("یادداشت خصوصی محلی:").size(12).color(pal.text))
            .push(text_input("یادداشت محرمانه...", &self.chat_note_draft).on_input(Msg::ChatNoteChanged).padding([8, 10]).size(12))
            .push(button(text("ذخیره یادداشت").size(12).color(Color::WHITE)).on_press(Msg::SaveChatNote).padding([7, 14]));

        for m in &chat.messages {
            if let Some(pos) = m.text.find("http") {
                let url: String = m.text[pos..].split_whitespace().next().unwrap_or("").into();
                if !url.is_empty() {
                    col = col.push(
                        button(text(format!("🔗 بررسی امن: {url}")).size(11).color(pal.accent))
                            .on_press(Msg::InspectLink(url))
                            .padding([4, 8]),
                    );
                }
            }
        }

        container(scrollable(col))
            .width(Length::Fixed(275.0))
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_bookmarks(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let mut col = Column::new().spacing(12).padding(20);
        col = col
            .push(text("پیام‌های ذخیره‌شده و نشانک‌ها").size(18).color(pal.text))
            .push(
                row![
                    text_input("یادداشت یا لینک جدید...", &self.saved_note_draft)
                        .on_input(Msg::SavedNoteChanged)
                        .on_submit(Msg::SavePersonalNote)
                        .padding([9, 12])
                        .size(13),
                    button(text("ذخیره ★").size(13).color(Color::WHITE)).on_press(Msg::SavePersonalNote).padding([9, 16]),
                ]
                .spacing(8),
            );
        for d in &self.snap.dialogs {
            for m in d.messages.iter().filter(|m| m.bookmarked) {
                col = col.push(
                    container(
                        column![
                            row![text(format!("★ {} • {}", d.title, m.sender)).size(12).color(pal.accent), horizontal_space(), text(m.time.clone()).size(11).color(pal.text_sub)],
                            text(m.text.clone()).size(14).color(pal.text),
                            row![
                                button(text("رفتن به گفتگو").size(11).color(Color::WHITE)).on_press(Msg::JumpToChat(d.id.clone())).padding([5, 10]),
                                button(text("حذف نشانک").size(11).color(pal.danger)).on_press(Msg::ToggleBookmarkInChat(d.id.clone(), m.id.clone())).padding([5, 10]),
                            ]
                            .spacing(8),
                        ]
                        .spacing(8),
                    )
                    .padding(14)
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.panel_alt)),
                        border: Border { color: pal.border, width: 1.0, radius: 12.0.into() },
                        ..Default::default()
                    }),
                );
            }
        }
        container(scrollable(col))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_lock_screen(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let dots = "● ".repeat(self.unlock_pin.len()) + &"○ ".repeat(4usize.saturating_sub(self.unlock_pin.len()));
        let key_btn = |d: &'static str| {
            button(text(d).size(18).color(pal.text))
                .on_press(Msg::UnlockPinDigit(d.into()))
                .width(Length::Fixed(64.0))
                .height(Length::Fixed(52.0))
        };
        let card_box = container(
            column![
                text(format!("قفل امنیتی {}", self.snap.brand.display_name())).size(20).color(pal.text),
                text(dots).size(22).color(pal.accent),
                if !self.unlock_err.is_empty() {
                    Element::from(text(self.unlock_err.clone()).size(12).color(pal.danger))
                } else {
                    Element::from(text("رمز عبور عددی را وارد کنید").size(12).color(pal.text_sub))
                },
                row![key_btn("1"), key_btn("2"), key_btn("3")].spacing(10),
                row![key_btn("4"), key_btn("5"), key_btn("6")].spacing(10),
                row![key_btn("7"), key_btn("8"), key_btn("9")].spacing(10),
                row![
                    button(text("تایید").size(13).color(Color::WHITE)).on_press(Msg::UnlockSubmit).width(Length::Fixed(64.0)).height(Length::Fixed(52.0)),
                    key_btn("0"),
                    button(text("⌫").size(16).color(pal.text)).on_press(Msg::UnlockBackspace).width(Length::Fixed(64.0)).height(Length::Fixed(52.0)),
                ]
                .spacing(10),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .padding(28)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.panel)),
            border: Border { color: pal.border, width: 1.0, radius: 20.0.into() },
            ..Default::default()
        });

        container(card_box)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.shell)),
                ..Default::default()
            })
            .into()
    }

    fn view_sign_in(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let auth = &self.snap.auth;
        let title = format!("ورود به {}", self.snap.brand.display_name());
        let icon_img = image(image::Handle::from_bytes(APP_ICON_BYTES)).width(Length::Fixed(74.0)).height(Length::Fixed(74.0));

        let mut card = Column::new()
            .spacing(14)
            .align_x(Alignment::Center)
            .push(icon_img)
            .push(text(title).size(23).color(pal.text))
            .push(text("نسخه 1.0.3 • هسته بومی Rust • بدون ردیاب").size(12).color(pal.accent))
            .push(text(auth.status_message.clone()).size(13).color(pal.text_sub));

        if self.auth_loading {
            card = card.push(text("در حال ارتباط امن با سرور...").size(12).color(pal.accent));
        }
        if let Some(ref err) = auth.error_message {
            card = card.push(
                container(text(err.clone()).size(12).color(pal.danger))
                    .padding([8, 12])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(Color { a: 0.14, ..pal.danger })),
                        border: Border { color: pal.danger, width: 1.0, radius: 10.0.into() },
                        ..Default::default()
                    }),
            );
        }

        match auth.step.as_str() {
            "otp" => {
                card = card
                    .push(text_input("کد تایید پیامکی / پیام‌رسان...", &self.auth_otp).on_input(Msg::AuthOtpChanged).on_submit(Msg::AuthSubmitOtp).padding(12).width(Length::Fixed(320.0)))
                    .push(button(text("تایید کد و ورود").size(14).color(Color::WHITE)).on_press(Msg::AuthSubmitOtp).padding([11, 28]))
                    .push(row![
                        button(text("ارسال مجدد کد جدید").size(12).color(pal.accent)).on_press(Msg::AuthResendOtp).padding([6, 12]),
                        button(text("تغییر شماره موبایل").size(12).color(pal.text_sub)).on_press(Msg::AuthReset).padding([6, 12]),
                    ].spacing(12));
            }
            "password" => {
                card = card
                    .push(text_input("گذرواژه تایید دو مرحله‌ای...", &self.auth_password).secure(true).on_input(Msg::AuthPasswordChanged).on_submit(Msg::AuthSubmitPassword).padding(12).width(Length::Fixed(320.0)))
                    .push(button(text("ورود با گذرواژه").size(14).color(Color::WHITE)).on_press(Msg::AuthSubmitPassword).padding([11, 28]))
                    .push(button(text("بازگشت به شماره موبایل").size(12).color(pal.text_sub)).on_press(Msg::AuthReset).padding([6, 12]));
            }
            _ => {
                card = card
                    .push(text_input("شماره موبایل (مثلاً 09123456789)...", &self.auth_phone).on_input(Msg::AuthPhoneChanged).on_submit(Msg::AuthSubmitPhone).padding(12).width(Length::Fixed(320.0)))
                    .push(button(text("ارسال کد تایید").size(14).color(Color::WHITE)).on_press(Msg::AuthSubmitPhone).padding([11, 28]));
            }
        }

        card = card.push(button(text("مشاهده پیش‌نمایش آفلاین بدون ورود").size(12).color(pal.text_sub)).on_press(Msg::AuthEnterDemo).padding([6, 12]));

        let card_box = container(card).padding(28).width(Length::Fixed(420.0)).style(move |_| container::Style {
            background: Some(Background::Color(pal.panel)),
            border: Border { color: pal.border, width: 1.0, radius: 18.0.into() },
            ..Default::default()
        });

        container(card_box)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.shell)),
                ..Default::default()
            })
            .into()
    }
}

fn for_snippet_quick<'a>(snap: &'a CoreSnapshot, pal: SkinPalette) -> Element<'a, Msg> {
    let mut r = row![].spacing(6);
    for sn in snap.snippets.iter().take(3) {
        r = r.push(
            button(text(sn.trigger.clone()).size(11).color(pal.text_sub))
                .on_press(Msg::InsertSnippet(sn.body.clone()))
                .padding([4, 8]),
        );
    }
    r.into()
}
