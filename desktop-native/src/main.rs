use rubika_plus_core::{Brand, CoreSnapshot, Dialog, NativeCore};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::widget::{
    button, column, container, horizontal_space, image, row, scrollable, stack, text, text_input,
    vertical_space, Column,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

const APP_ICON_BYTES: &[u8] = include_bytes!("../../src-tauri/icons/128x128@2x.png");

pub fn main() -> iced::Result {
    let title = match Brand::current() {
        Brand::Bale => "Bale Plus v1.0.2 — Native Rust Desktop",
        Brand::Rubika => "Rubika Plus v1.0.2 — Native Rust Desktop",
        Brand::Eitaa => "Eitaa Plus v1.0.2 — Native Rust Desktop",
    };

    let win_icon = iced::window::icon::from_file_data(APP_ICON_BYTES, None).ok();

    iced::application(title, App::update, App::view)
        .theme(App::theme)
        .window(iced::window::Settings {
            size: Size::new(1240.0, 800.0),
            min_size: Some(Size::new(760.0, 520.0)),
            icon: win_icon,
            ..Default::default()
        })
        .run_with(App::new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PanelMode {
    Chats,
    Bookmarks,
    Privacy,
    Customize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum Folder {
    All,
    Unread,
    Favorites,
    Groups,
    Channels,
}

#[derive(Debug, Clone)]
enum Msg {
    SelectChat(String),
    SearchChanged(String),
    DraftChanged(String),
    SendMessage,
    InsertSnippet(String),
    ReplyTo(String),
    ClearReply,
    ToggleReaction(String, String),
    ToggleBookmark(String),
    ToggleBookmarkInChat(String, String),
    JumpToChat(String),
    SavedNoteChanged(String),
    SavePersonalNote,
    DismissToast,
    SetFolder(Folder),
    SetPanel(PanelMode),
    ToggleDecoy,
    ToggleVaultDrawer,
    TogglePrivacy(&'static str),
    SetSkin(&'static str),
    SetWallpaper(&'static str),
    SetIcon(&'static str),
    ToggleFastMotion,
    RotateDeviceHash,
    StartMeet(bool),
    ToggleMeetMute,
    ToggleMeetVideo,
    EndMeet,
    WipeData,
    AuthPhoneChanged(String),
    AuthOtpChanged(String),
    AuthPasswordChanged(String),
    AuthSubmitPhone,
    AuthSubmitOtp,
    AuthResendOtp,
    AuthSubmitPassword,
    AuthCompleted(CoreSnapshot),
    AuthReset,
    AuthEnterDemo,
    AuthLogout,
    SyncDialogs,
    SyncCompleted(CoreSnapshot),
}

#[derive(Clone, Copy)]
struct SkinPalette {
    shell: Color,
    rail: Color,
    panel: Color,
    panel_alt: Color,
    canvas_bg: Color,
    bubble_in: Color,
    bubble_out: Color,
    accent: Color,
    accent_soft: Color,
    text: Color,
    text_sub: Color,
    border: Color,
    danger: Color,
}

fn brand_accent(brand: Brand) -> Color {
    match brand {
        Brand::Bale => Color::from_rgb8(0, 168, 132),
        Brand::Rubika => Color::from_rgb8(59, 130, 246),
        Brand::Eitaa => Color::from_rgb8(255, 118, 52),
    }
}

fn palette_for(brand: Brand, skin: &str) -> SkinPalette {
    let accent = brand_accent(brand);
    let accent_soft = Color { a: 0.16, ..accent };
    let danger = Color::from_rgb8(239, 68, 68);
    match skin {
        "noir_oled" => SkinPalette {
            shell: Color::from_rgb8(0, 0, 0),
            rail: Color::from_rgb8(8, 8, 10),
            panel: Color::from_rgb8(12, 12, 16),
            panel_alt: Color::from_rgb8(22, 22, 28),
            canvas_bg: Color::from_rgb8(5, 5, 8),
            bubble_in: Color::from_rgb8(22, 22, 28),
            bubble_out: Color::from_rgba(accent.r * 0.42, accent.g * 0.42, accent.b * 0.42, 1.0),
            accent,
            accent_soft,
            text: Color::from_rgb8(248, 250, 252),
            text_sub: Color::from_rgb8(152, 160, 175),
            border: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
            danger,
        },
        "editorial_paper" => SkinPalette {
            shell: Color::from_rgb8(237, 230, 218),
            rail: Color::from_rgb8(244, 238, 228),
            panel: Color::from_rgb8(250, 246, 239),
            panel_alt: Color::from_rgb8(241, 234, 222),
            canvas_bg: Color::from_rgb8(245, 239, 228),
            bubble_in: Color::from_rgb8(255, 253, 249),
            bubble_out: Color::from_rgb8(255, 235, 220),
            accent,
            accent_soft,
            text: Color::from_rgb8(31, 26, 21),
            text_sub: Color::from_rgb8(102, 90, 78),
            border: Color::from_rgba(0.18, 0.14, 0.09, 0.12),
            danger,
        },
        "cyber_prism" => SkinPalette {
            shell: Color::from_rgb8(8, 5, 18),
            rail: Color::from_rgb8(14, 10, 28),
            panel: Color::from_rgb8(18, 13, 36),
            panel_alt: Color::from_rgb8(29, 21, 56),
            canvas_bg: Color::from_rgb8(10, 7, 22),
            bubble_in: Color::from_rgb8(26, 20, 48),
            bubble_out: Color::from_rgb8(58, 36, 114),
            accent: Color::from_rgb8(168, 85, 247),
            accent_soft: Color::from_rgba(0.66, 0.33, 0.97, 0.2),
            text: Color::from_rgb8(245, 243, 255),
            text_sub: Color::from_rgb8(176, 166, 214),
            border: Color::from_rgba(0.66, 0.55, 0.98, 0.2),
            danger,
        },
        "nordic_frost" => SkinPalette {
            shell: Color::from_rgb8(230, 236, 243),
            rail: Color::from_rgb8(238, 243, 249),
            panel: Color::from_rgb8(247, 250, 253),
            panel_alt: Color::from_rgb8(234, 240, 247),
            canvas_bg: Color::from_rgb8(232, 240, 248),
            bubble_in: Color::from_rgb8(255, 255, 255),
            bubble_out: Color::from_rgb8(219, 238, 255),
            accent,
            accent_soft,
            text: Color::from_rgb8(24, 36, 52),
            text_sub: Color::from_rgb8(96, 114, 138),
            border: Color::from_rgba(0.1, 0.15, 0.22, 0.09),
            danger,
        },
        "liquid_glass" => SkinPalette {
            shell: Color::from_rgb8(7, 17, 29),
            rail: Color::from_rgb8(11, 24, 40),
            panel: Color::from_rgb8(15, 31, 50),
            panel_alt: Color::from_rgb8(22, 43, 68),
            canvas_bg: Color::from_rgb8(9, 21, 35),
            bubble_in: Color::from_rgb8(22, 42, 66),
            bubble_out: Color::from_rgba(accent.r * 0.48, accent.g * 0.55, accent.b * 0.72, 0.92),
            accent,
            accent_soft,
            text: Color::from_rgb8(238, 245, 255),
            text_sub: Color::from_rgb8(146, 170, 198),
            border: Color::from_rgba(1.0, 1.0, 1.0, 0.12),
            danger,
        },
        _ => SkinPalette {
            // Default Atelier Floating Islands
            shell: Color::from_rgb8(11, 20, 24),
            rail: Color::from_rgb8(16, 28, 34),
            panel: Color::from_rgb8(20, 34, 41),
            panel_alt: Color::from_rgb8(28, 46, 54),
            canvas_bg: Color::from_rgb8(13, 26, 31),
            bubble_in: Color::from_rgb8(25, 42, 50),
            bubble_out: Color::from_rgba(accent.r * 0.42, accent.g * 0.48, accent.b * 0.45, 1.0),
            accent,
            accent_soft,
            text: Color::from_rgb8(241, 247, 246),
            text_sub: Color::from_rgb8(146, 172, 168),
            border: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
            danger,
        },
    }
}

struct LivingWallpaperCanvas {
    accent: Color,
    canvas_bg: Color,
    wallpaper: String,
}

impl canvas::Program<Msg> for LivingWallpaperCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), self.canvas_bg);

        let w = bounds.width;
        let h = bounds.height;

        // Soft organic atmospheric orbs (GPU rendered)
        let orb1 = Path::circle(Point::new(w * 0.18, h * 0.22), w.min(h) * 0.42);
        frame.fill(&orb1, Color { a: 0.12, ..self.accent });
        let orb2 = Path::circle(Point::new(w * 0.84, h * 0.78), w.min(h) * 0.38);
        frame.fill(&orb2, Color::from_rgba(0.45, 0.35, 0.95, 0.09));
        let orb3 = Path::circle(Point::new(w * 0.76, h * 0.20), w.min(h) * 0.28);
        frame.fill(&orb3, Color::from_rgba(0.08, 0.75, 0.85, 0.07));

        // Subtle bespoke vector pattern on GPU canvas
        if self.wallpaper != "liquid_minimal" {
            let stroke = Stroke::default()
                .with_width(1.0)
                .with_color(Color { a: 0.07, ..self.accent });
            let step = 88.0;
            let mut y = 44.0;
            while y < h + step {
                let mut x = 44.0;
                while x < w + step {
                    let diamond = Path::new(|b| {
                        b.move_to(Point::new(x, y - 18.0));
                        b.line_to(Point::new(x + 18.0, y));
                        b.line_to(Point::new(x, y + 18.0));
                        b.line_to(Point::new(x - 18.0, y));
                        b.close();
                    });
                    frame.stroke(&diamond, stroke);
                    x += step;
                }
                y += step;
            }
        }

        vec![frame.into_geometry()]
    }
}

struct App {
    snap: CoreSnapshot,
    active_chat_id: String,
    search: String,
    draft: String,
    reply_preview: Option<String>,
    folder: Folder,
    panel: PanelMode,
    decoy_mode: bool,
    show_vault: bool,
    toast: String,
    saved_note_draft: String,
    auth_phone: String,
    auth_otp: String,
    auth_password: String,
    auth_loading: bool,
}

impl App {
    fn new() -> (Self, iced::Task<Msg>) {
        let snap = NativeCore::global().snapshot();
        let active_chat_id = snap.dialogs.first().map(|d| d.id.clone()).unwrap_or_default();
        let auth_phone = snap.auth.phone.clone();
        (
            Self {
                snap,
                active_chat_id,
                search: String::new(),
                draft: String::new(),
                reply_preview: None,
                folder: Folder::All,
                panel: PanelMode::Chats,
                decoy_mode: false,
                show_vault: false,
                toast: String::new(),
                saved_note_draft: String::new(),
                auth_phone,
                auth_otp: String::new(),
                auth_password: String::new(),
                auth_loading: false,
            },
            iced::Task::none(),
        )
    }

    fn theme(&self) -> Theme {
        match self.snap.prefs.theme_skin.as_str() {
            "editorial_paper" | "nordic_frost" => Theme::Light,
            _ => Theme::Dark,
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
            Msg::DraftChanged(d) => self.draft = d,
            Msg::SendMessage => {
                let text = self.draft.trim().to_string();
                if !text.is_empty() && !self.active_chat_id.is_empty() {
                    let cid = self.active_chat_id.clone();
                    let rep = self.reply_preview.take();
                    self.draft.clear();
                    if self.snap.auth.mode == "user" && cid != "saved" {
                        return iced::Task::perform(
                            async move {
                                let (tx, rx) = iced::futures::channel::oneshot::channel();
                                std::thread::spawn(move || {
                                    let _ = NativeCore::global().send_message(&cid, &text, rep);
                                    let _ = tx.send(NativeCore::global().snapshot());
                                });
                                rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                            },
                            Msg::SyncCompleted,
                        );
                    } else if core.send_message(&cid, &text, rep).is_ok() {
                        self.snap = core.snapshot();
                    }
                }
            }
            Msg::InsertSnippet(body) => {
                if self.draft.is_empty() {
                    self.draft = body;
                } else {
                    self.draft.push(' ');
                    self.draft.push_str(&body);
                }
            }
            Msg::ReplyTo(snippet) => self.reply_preview = Some(snippet),
            Msg::ClearReply => self.reply_preview = None,
            Msg::ToggleReaction(msg_id, emoji) => {
                self.snap = core.toggle_reaction(&self.active_chat_id, &msg_id, &emoji);
            }
            Msg::ToggleBookmark(msg_id) => {
                self.snap = core.toggle_bookmark(&self.active_chat_id, &msg_id);
                self.toast = "وضعیت نشانک محلی بروزرسانی شد".into();
            }
            Msg::ToggleBookmarkInChat(chat_id, msg_id) => {
                self.snap = core.toggle_bookmark(&chat_id, &msg_id);
                self.toast = "نشانک پیام حذف شد".into();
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
            Msg::SetFolder(f) => self.folder = f,
            Msg::SetPanel(p) => self.panel = p,
            Msg::ToggleDecoy => self.decoy_mode = !self.decoy_mode,
            Msg::ToggleVaultDrawer => self.show_vault = !self.show_vault,
            Msg::TogglePrivacy(key) => {
                self.snap = core.update_privacy(|p| match key {
                    "ghost" => p.ghost_mode = !p.ghost_mode,
                    "exif" => p.strip_exif = !p.strip_exif,
                    "antidelete" => p.anti_delete = !p.anti_delete,
                    "streamer" => p.streamer_mode = !p.streamer_mode,
                    "screen_shield" => p.screen_shield = !p.screen_shield,
                    "fingerprints" => p.strip_fingerprints = !p.strip_fingerprints,
                    _ => {}
                });
            }
            Msg::SetSkin(skin) => {
                self.snap = core.update_prefs(|p| p.theme_skin = skin.into());
            }
            Msg::SetWallpaper(wp) => {
                self.snap = core.update_prefs(|p| p.wallpaper = wp.into());
            }
            Msg::SetIcon(ic) => {
                self.snap = core.update_prefs(|p| p.app_icon = ic.into());
            }
            Msg::ToggleFastMotion => {
                self.snap = core.update_prefs(|p| p.fast_motion = !p.fast_motion);
            }
            Msg::RotateDeviceHash => {
                self.snap = core.rotate_device_hash();
                self.toast = "شناسه دستگاه تصادفی جدید ساخته شد".into();
            }
            Msg::StartMeet(video) => {
                self.snap = core.start_meet(&self.active_chat_id, video);
            }
            Msg::ToggleMeetMute => self.snap = core.toggle_meet_mute(),
            Msg::ToggleMeetVideo => self.snap = core.toggle_meet_video(),
            Msg::EndMeet => self.snap = core.end_meet(),
            Msg::WipeData => {
                self.snap = core.wipe_all();
                self.toast = "داده‌های محلی پاک‌سازی شد".into();
            }
            Msg::AuthPhoneChanged(v) => self.auth_phone = v,
            Msg::AuthOtpChanged(v) => self.auth_otp = v,
            Msg::AuthPasswordChanged(v) => self.auth_password = v,
            Msg::AuthSubmitPhone => {
                if self.auth_loading {
                    return iced::Task::none();
                }
                self.auth_loading = true;
                let phone = self.auth_phone.clone();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            let snap = NativeCore::global().auth_request_otp(&phone);
                            let _ = tx.send(snap);
                        });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthSubmitOtp => {
                if self.auth_loading {
                    return iced::Task::none();
                }
                self.auth_loading = true;
                let code = self.auth_otp.clone();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            let snap = NativeCore::global().auth_verify_otp(&code);
                            let _ = tx.send(snap);
                        });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthResendOtp => {
                if self.auth_loading {
                    return iced::Task::none();
                }
                self.auth_loading = true;
                self.auth_otp.clear();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            let snap = NativeCore::global().auth_resend_otp();
                            let _ = tx.send(snap);
                        });
                        rx.await.unwrap_or_else(|_| NativeCore::global().snapshot())
                    },
                    Msg::AuthCompleted,
                );
            }
            Msg::AuthSubmitPassword => {
                if self.auth_loading {
                    return iced::Task::none();
                }
                self.auth_loading = true;
                let pw = self.auth_password.clone();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            let snap = NativeCore::global().auth_verify_password(&pw);
                            let _ = tx.send(snap);
                        });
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
                self.toast = "در حال همگام‌سازی گفتگوهای زنده...".into();
                return iced::Task::perform(
                    async move {
                        let (tx, rx) = iced::futures::channel::oneshot::channel();
                        std::thread::spawn(move || {
                            let snap = NativeCore::global().sync_dialogs();
                            let _ = tx.send(snap);
                        });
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
                    self.toast = "گفتگوها به‌روزرسانی شدند ✓".into();
                }
            }
        }
        iced::Task::none()
    }

    fn view(&self) -> Element<'_, Msg> {
        let pal = palette_for(self.snap.brand, &self.snap.prefs.theme_skin);

        if !self.snap.signed_in {
            return self.view_sign_in(pal);
        }

        if self.decoy_mode {
            return container(
                column![
                    row![
                        text("scratchpad-notes.md — Local Workspace").size(15).color(pal.text),
                        horizontal_space(),
                        button(text("Exit Decoy").size(13))
                            .on_press(Msg::ToggleDecoy)
                            .padding([6, 14]),
                    ]
                    .align_y(Alignment::Center),
                    text(
                        "Architecture Checklist\n----------------------\n- [x] Zero-WebView Rust Iced GPU Engine\n- [x] Native Kotlin + Jetpack Compose Android APK\n- [x] Signal-inspired Privacy Firewall & EXIF Stripper\n- [x] Draggable Floating Meet PIP Bubble"
                    )
                    .size(14)
                    .color(pal.text_sub),
                ]
                .spacing(16)
                .padding(24),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::from_rgb8(18, 22, 30))),
                ..Default::default()
            })
            .into();
        }

        let rail = self.view_rail(pal);
        let sidebar = self.view_sidebar(pal);
        let main_stage = match self.panel {
            PanelMode::Chats => self.view_chat_stage(pal),
            PanelMode::Bookmarks => self.view_bookmarks(pal),
            PanelMode::Privacy => self.view_privacy_hub(pal),
            PanelMode::Customize => self.view_customize_studio(pal),
        };

        let mut root_col = Column::new()
            .spacing(6)
            .padding(8)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(
                row![rail, sidebar, main_stage]
                    .spacing(8)
                    .width(Length::Fill)
                    .height(Length::Fill),
            );

        if !self.toast.is_empty() {
            root_col = root_col.push(
                container(
                    row![
                        text(self.toast.clone()).size(12).color(pal.text),
                        horizontal_space(),
                        button(text("✕").size(11).color(pal.text_sub))
                            .on_press(Msg::DismissToast)
                            .padding([2, 8]),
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
        let brand_badge = match self.snap.brand {
            Brand::Bale => "B+",
            Brand::Rubika => "R+",
            Brand::Eitaa => "E+",
        };

        let nav_btn = |label: &'static str, active: bool, msg: Msg| {
            button(text(label).size(12).color(if active { Color::WHITE } else { pal.text_sub }))
                .on_press(msg)
                .width(Length::Fill)
                .padding([10, 4])
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active { pal.accent } else { Color::TRANSPARENT })),
                    border: Border { radius: 12.0.into(), ..Default::default() },
                    ..Default::default()
                })
        };

        container(
            column![
                container(text(brand_badge).size(17).color(Color::WHITE))
                    .center_x(Length::Fill)
                    .padding([12, 0])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.accent)),
                        border: Border { radius: 14.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
                nav_btn("چت", self.panel == PanelMode::Chats, Msg::SetPanel(PanelMode::Chats)),
                nav_btn("نشانک", self.panel == PanelMode::Bookmarks, Msg::SetPanel(PanelMode::Bookmarks)),
                nav_btn("امنیت", self.panel == PanelMode::Privacy, Msg::SetPanel(PanelMode::Privacy)),
                nav_btn("ظاهر", self.panel == PanelMode::Customize, Msg::SetPanel(PanelMode::Customize)),
                vertical_space(),
                button(text(format!("🛡 {}", self.snap.privacy.blocked_count)).size(11).color(pal.accent))
                    .on_press(Msg::SetPanel(PanelMode::Privacy))
                    .width(Length::Fill)
                    .padding([6, 4])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.accent_soft)),
                        border: Border { radius: 10.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
                nav_btn("مخفی", false, Msg::ToggleDecoy),
            ]
            .spacing(8)
            .padding(8),
        )
        .width(Length::Fixed(68.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.rail)),
            border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
            ..Default::default()
        })
        .into()
    }

    fn view_sidebar(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let q = self.search.trim().to_lowercase();
        let filtered: Vec<&Dialog> = self
            .snap
            .dialogs
            .iter()
            .filter(|d| {
                let folder_ok = match self.folder {
                    Folder::All => true,
                    Folder::Unread => d.unread > 0,
                    Folder::Favorites => d.favorite,
                    Folder::Groups => d.category == "group",
                    Folder::Channels => d.category == "channel",
                };
                let query_ok = q.is_empty()
                    || d.title.to_lowercase().contains(&q)
                    || d.last_message.to_lowercase().contains(&q);
                folder_ok && query_ok
            })
            .collect();

        let folder_pill = |lbl: &'static str, f: Folder| {
            let active = self.folder == f;
            button(text(lbl).size(11).color(if active { Color::WHITE } else { pal.text_sub }))
                .on_press(Msg::SetFolder(f))
                .padding([5, 9])
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active { pal.accent } else { pal.panel_alt })),
                    border: Border { radius: 10.0.into(), ..Default::default() },
                    ..Default::default()
                })
        };

        let mut list_col = Column::new().spacing(5);
        for d in filtered {
            let active = d.id == self.active_chat_id;
            let preview_txt = if self.snap.privacy.streamer_mode {
                "•••••• (حالت استریمر فعال)".to_string()
            } else {
                d.last_message.clone()
            };
            let title_row = row![
                text(d.title.clone()).size(14).color(pal.text),
                horizontal_space(),
                text(d.last_time.clone()).size(11).color(pal.text_sub),
            ]
            .align_y(Alignment::Center);

            let sub_row = row![
                text(preview_txt).size(12).color(pal.text_sub),
                horizontal_space(),
                if d.unread > 0 {
                    Element::from(
                        container(text(d.unread.to_string()).size(11).color(Color::WHITE))
                            .padding([2, 7])
                            .style(move |_| container::Style {
                                background: Some(Background::Color(pal.accent)),
                                border: Border { radius: 99.0.into(), ..Default::default() },
                                ..Default::default()
                            }),
                    )
                } else {
                    Element::from(text(""))
                }
            ]
            .align_y(Alignment::Center);

            list_col = list_col.push(
                button(column![title_row, sub_row].spacing(4))
                    .on_press(Msg::SelectChat(d.id.clone()))
                    .width(Length::Fill)
                    .padding([10, 12])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(if active { pal.accent_soft } else { Color::TRANSPARENT })),
                        border: Border {
                            color: if active { pal.accent } else { Color::TRANSPARENT },
                            width: if active { 1.0 } else { 0.0 },
                            radius: 13.0.into(),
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
                    button(text("↻").size(13).color(pal.text))
                        .on_press(Msg::SyncDialogs)
                        .padding([5, 9])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.panel_alt)),
                            border: Border { radius: 99.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                    button(text("Meet").size(12).color(Color::WHITE))
                        .on_press(Msg::StartMeet(true))
                        .padding([5, 11])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.accent)),
                            border: Border { radius: 99.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                ]
                .align_y(Alignment::Center),
                text_input("جستجو در گفتگوها...", &self.search)
                    .on_input(Msg::SearchChanged)
                    .padding([8, 12])
                    .size(13),
                row![
                    folder_pill("همه", Folder::All),
                    folder_pill("خوانده‌نشده", Folder::Unread),
                    folder_pill("علاقه‌مندی", Folder::Favorites),
                    folder_pill("گروه", Folder::Groups),
                    folder_pill("کانال", Folder::Channels),
                ]
                .spacing(4),
                scrollable(list_col).height(Length::Fill),
            ]
            .spacing(10)
            .padding(12),
        )
        .width(Length::Fixed(310.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.panel)),
            border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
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
                    text(format!(
                        "{} • {}",
                        chat.subtitle,
                        if self.snap.privacy.ghost_mode { "حالت روح فعال" } else { "عادی" }
                    ))
                    .size(12)
                    .color(pal.text_sub),
                ]
                .spacing(2),
                horizontal_space(),
                button(text("تماس صوتی").size(12).color(pal.text))
                    .on_press(Msg::StartMeet(false))
                    .padding([6, 10])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.panel_alt)),
                        border: Border { radius: 10.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
                button(text("ملاقات ویدیویی").size(12).color(Color::WHITE))
                    .on_press(Msg::StartMeet(true))
                    .padding([6, 12])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.accent)),
                        border: Border { radius: 10.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
                button(text(format!("ضدحذف ({})", chat.deleted_archive.len())).size(12).color(pal.text))
                    .on_press(Msg::ToggleVaultDrawer)
                    .padding([6, 10])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.panel_alt)),
                        border: Border { radius: 10.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([12, 16])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(Color { a: 0.88, ..pal.panel })),
            border: Border { color: pal.border, width: 1.0, radius: 0.0.into() },
            ..Default::default()
        });

        let mut msg_col = Column::new().spacing(10).padding(16);

        if self.show_vault {
            let mut v_col = Column::new().spacing(4);
            v_col = v_col.push(
                row![
                    text("آرشیو ضدحذف محلی (Anti-Delete Vault):").size(12).color(pal.danger),
                    horizontal_space(),
                    button(text("بستن ✕").size(11).color(pal.text_sub))
                        .on_press(Msg::ToggleVaultDrawer)
                        .padding([2, 8]),
                ]
                .align_y(Alignment::Center),
            );
            if chat.deleted_archive.is_empty() {
                v_col = v_col.push(
                    text("هنوز پیام حذف‌شده‌ای در این گفتگو ثبت نشده است؛ هر پیامی که فرستنده حذف کند اینجا ذخیره می‌شود.")
                        .size(12)
                        .color(pal.text_sub),
                );
            } else {
                for del in &chat.deleted_archive {
                    v_col = v_col.push(text(format!("• {} ({}): {}", del.sender, del.time, del.text)).size(12).color(pal.text));
                }
            }
            msg_col = msg_col.push(
                container(v_col)
                    .padding(10)
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.94, 0.27, 0.27, 0.14))),
                        border: Border { color: pal.danger, width: 1.0, radius: 12.0.into() },
                        ..Default::default()
                    }),
            );
        }

        for m in &chat.messages {
            let mut bubble_col = Column::new().spacing(5);
            if !m.outgoing {
                bubble_col = bubble_col.push(text(m.sender.clone()).size(12).color(pal.accent));
            }
            if let Some(ref rep) = m.reply_to {
                bubble_col = bubble_col.push(
                    container(text(rep.clone()).size(11).color(pal.text_sub))
                        .padding([4, 8])
                        .style(move |_| container::Style {
                            background: Some(Background::Color(pal.accent_soft)),
                            border: Border { radius: 8.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                );
            }
            bubble_col = bubble_col.push(text(m.text.clone()).size(14).color(pal.text));

            if let Some(ref prev) = m.edited_previous {
                bubble_col = bubble_col.push(
                    text(format!("نسخه قبلی: {prev}")).size(11).color(Color::from_rgb8(245, 158, 11)),
                );
            }

            let mut meta_row = row![
                text(format!("{}{}", m.time, if m.outgoing { " ✓✓" } else { "" }))
                    .size(11)
                    .color(pal.text_sub),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            for r in &m.reactions {
                meta_row = meta_row.push(
                    button(text(format!("{} {}", r.emoji, r.count)).size(11).color(pal.text))
                        .on_press(Msg::ToggleReaction(m.id.clone(), r.emoji.clone()))
                        .padding([2, 7])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(if r.me { pal.accent_soft } else { pal.panel_alt })),
                            border: Border { radius: 99.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                );
            }

            meta_row = meta_row
                .push(horizontal_space())
                .push(
                    button(text("+❤️").size(11).color(pal.text_sub))
                        .on_press(Msg::ToggleReaction(m.id.clone(), "❤️".into()))
                        .padding([2, 5])
                        .style(move |_, _| button::Style {
                            background: None,
                            ..Default::default()
                        }),
                )
                .push(
                    button(text(if m.bookmarked { "★" } else { "☆" }).size(12).color(pal.accent))
                        .on_press(Msg::ToggleBookmark(m.id.clone()))
                        .padding([2, 6])
                        .style(move |_, _| button::Style {
                            background: None,
                            ..Default::default()
                        }),
                )
                .push(
                    button(text("پاسخ").size(11).color(pal.text_sub))
                        .on_press(Msg::ReplyTo(format!("{}: {}", m.sender, m.text.chars().take(42).collect::<String>())))
                        .padding([2, 6])
                        .style(move |_, _| button::Style {
                            background: None,
                            ..Default::default()
                        }),
                );

            bubble_col = bubble_col.push(meta_row);

            let radius = self.snap.prefs.bubble_radius as f32;
            let bubble = container(bubble_col)
                .max_width(540)
                .padding([10, 14])
                .style(move |_| container::Style {
                    background: Some(Background::Color(if m.outgoing { pal.bubble_out } else { pal.bubble_in })),
                    border: Border { color: pal.border, width: 1.0, radius: radius.into() },
                    ..Default::default()
                });

            let aligned = if m.outgoing {
                row![horizontal_space(), bubble]
            } else {
                row![bubble, horizontal_space()]
            };
            msg_col = msg_col.push(aligned);
        }

        let mut composer_col = Column::new().spacing(6);
        if let Some(ref rep) = self.reply_preview {
            composer_col = composer_col.push(
                row![
                    text(format!("پاسخ به: {rep}")).size(12).color(pal.accent),
                    horizontal_space(),
                    button(text("✕").size(12)).on_press(Msg::ClearReply).padding([2, 6]),
                ]
                .align_y(Alignment::Center),
            );
        }

        let snippets_row = row![
            text(if self.snap.privacy.strip_exif { "🛡 EXIF Strip: ON" } else { "EXIF Strip: OFF" })
                .size(11)
                .color(pal.accent),
            horizontal_space(),
            button(text("/سلام").size(11).color(pal.text_sub))
                .on_press(Msg::InsertSnippet("سلام وقت بخیر 🌱".into()))
                .padding([3, 8]),
            button(text("/تایید").size(11).color(pal.text_sub))
                .on_press(Msg::InsertSnippet("دریافت شد، بررسی می‌کنم ✅".into()))
                .padding([3, 8]),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        composer_col = composer_col.push(snippets_row).push(
            row![
                text_input("پیام خود را بنویسید...", &self.draft)
                    .on_input(Msg::DraftChanged)
                    .on_submit(Msg::SendMessage)
                    .padding([10, 14])
                    .size(14),
                button(text("ارسال").size(14).color(Color::WHITE))
                    .on_press(Msg::SendMessage)
                    .padding([10, 18])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.accent)),
                        border: Border { radius: 12.0.into(), ..Default::default() },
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
                background: Some(Background::Color(Color { a: 0.9, ..pal.panel })),
                border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
                ..Default::default()
            });

        let bg_canvas: Element<'_, Msg> = Canvas::new(LivingWallpaperCanvas {
            accent: pal.accent,
            canvas_bg: pal.canvas_bg,
            wallpaper: self.snap.prefs.wallpaper.clone(),
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        let chat_foreground = column![
            header,
            scrollable(msg_col).height(Length::Fill),
            container(composer).padding([8, 14]),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        // Floating Meet / VoiceChat PIP Bubble overlay!
        let mut layers = stack![bg_canvas, chat_foreground];
        if let Some(ref meet) = self.snap.active_meet {
            let bubble = container(
                row![
                    column![
                        text(format!("● زنده • {}", meet.room_title)).size(13).color(Color::WHITE),
                        text(format!("{} شرکت‌کننده • {}", meet.participants, meet.join_url))
                            .size(11)
                            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.78)),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    button(text(if meet.muted { "وصل صدا" } else { "بی‌صدا" }).size(12).color(Color::WHITE))
                        .on_press(Msg::ToggleMeetMute)
                        .padding([6, 10]),
                    button(text(if meet.video { "دوربین روشن" } else { "دوربین خاموش" }).size(12).color(Color::WHITE))
                        .on_press(Msg::ToggleMeetVideo)
                        .padding([6, 10]),
                    button(text("پایان").size(12).color(Color::WHITE))
                        .on_press(Msg::EndMeet)
                        .padding([6, 12])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.danger)),
                            border: Border { radius: 99.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([10, 16])
            .max_width(560)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.06, 0.12, 0.16, 0.94))),
                border: Border { color: pal.accent, width: 1.5, radius: 99.0.into() },
                ..Default::default()
            });

            layers = layers.push(
                container(bubble)
                    .padding([76, 18])
                    .align_x(iced::alignment::Horizontal::Center)
                    .width(Length::Fill),
            );
        }

        container(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_bookmarks(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let mut col = Column::new().spacing(12).padding(20);
        col = col
            .push(text("پیام‌های ذخیره‌شده و نشان‌شده (Saved Messages)").size(19).color(pal.text))
            .push(
                text("یادداشت‌های شخصی خود را اینجا ذخیره کنید یا به پیام‌های نشان‌شده در گفتگوها برگردید.")
                    .size(12)
                    .color(pal.text_sub),
            )
            .push(
                row![
                    text_input("یادداشت، لینک یا پیام شخصی جدید برای ذخیره...", &self.saved_note_draft)
                        .on_input(Msg::SavedNoteChanged)
                        .on_submit(Msg::SavePersonalNote)
                        .padding([10, 14])
                        .size(13),
                    button(text("ذخیره ★").size(13).color(Color::WHITE))
                        .on_press(Msg::SavePersonalNote)
                        .padding([10, 16])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.accent)),
                            border: Border { radius: 12.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );

        let mut count = 0usize;
        for d in &self.snap.dialogs {
            for m in d.messages.iter().filter(|m| m.bookmarked) {
                count += 1;
                col = col.push(
                    container(
                        column![
                            row![
                                text(format!("★ {} • {}", d.title, m.sender)).size(12).color(pal.accent),
                                horizontal_space(),
                                text(m.time.clone()).size(11).color(pal.text_sub),
                            ]
                            .align_y(Alignment::Center),
                            text(m.text.clone()).size(14).color(pal.text),
                            row![
                                button(text("رفتن به گفتگو").size(11).color(Color::WHITE))
                                    .on_press(Msg::JumpToChat(d.id.clone()))
                                    .padding([5, 10])
                                    .style(move |_, _| button::Style {
                                        background: Some(Background::Color(pal.accent)),
                                        border: Border { radius: 8.0.into(), ..Default::default() },
                                        ..Default::default()
                                    }),
                                button(text("حذف نشانک").size(11).color(pal.danger))
                                    .on_press(Msg::ToggleBookmarkInChat(d.id.clone(), m.id.clone()))
                                    .padding([5, 10])
                                    .style(move |_, _| button::Style {
                                        background: Some(Background::Color(pal.panel)),
                                        border: Border { color: pal.border, width: 1.0, radius: 8.0.into() },
                                        ..Default::default()
                                    }),
                            ]
                            .spacing(8),
                        ]
                        .spacing(8),
                    )
                    .padding(14)
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.panel_alt)),
                        border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                        ..Default::default()
                    }),
                );
            }
        }

        if count == 0 {
            col = col.push(
                container(
                    text("هنوز پیامی ذخیره یا نشان نشده است. از کادر بالا یادداشت جدید ذخیره کنید یا روی ☆ کنار هر پیام در گفتگوها کلیک کنید.")
                        .size(13)
                        .color(pal.text_sub),
                )
                .padding(18)
                .width(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(pal.panel_alt)),
                    border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                    ..Default::default()
                }),
            );
        }

        container(scrollable(col))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_privacy_hub(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let p = &self.snap.privacy;
        let toggle_card = |title: &'static str, on: bool, key: &'static str| {
            button(
                row![
                    text(title).size(14).color(pal.text),
                    horizontal_space(),
                    text(if on { "فعال ✓" } else { "خاموش" })
                        .size(13)
                        .color(if on { pal.accent } else { pal.text_sub }),
                ]
                .align_y(Alignment::Center),
            )
            .on_press(Msg::TogglePrivacy(key))
            .width(Length::Fill)
            .padding([12, 14])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(if on { pal.accent_soft } else { pal.panel_alt })),
                border: Border {
                    color: if on { pal.accent } else { pal.border },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            })
        };

        let mut col = Column::new().spacing(10).padding(22);
        col = col
            .push(text("مرکز امنیت و حریم خصوصی (Signal-Inspired Rust Firewall)").size(18).color(pal.text))
            .push(
                text(format!(
                    "{} ردیاب مسدودشده • {} درخواست مجاز • هش دستگاه: {}...",
                    p.blocked_count,
                    p.allowed_count,
                    &self.snap.device_hash[..14]
                ))
                .size(12)
                .color(pal.text_sub),
            )
            .push(toggle_card("حالت روح (Ghost Mode — عدم ارسال تیک خواندن و تایپ)", p.ghost_mode, "ghost"))
            .push(toggle_card("حذف خودکار EXIF و GPS از تصاویر ارسالی", p.strip_exif, "exif"))
            .push(toggle_card("آرشیو محلی ضدحذف و تاریخچه ویرایش", p.anti_delete, "antidelete"))
            .push(toggle_card("حالت استریمر (محو پیش‌نمایش پیام‌ها)", p.streamer_mode, "streamer"))
            .push(toggle_card("محافظت ضد اسکرین‌شات", p.screen_shield, "screen_shield"))
            .push(toggle_card("ناشناس‌سازی شناسه دستگاه", p.strip_fingerprints, "fingerprints"))
            .push(
                row![
                    button(text("تولید هش دستگاه جدید").size(13).color(Color::WHITE))
                        .on_press(Msg::RotateDeviceHash)
                        .padding([9, 14])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.accent)),
                            border: Border { radius: 10.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                    button(text("پاک‌سازی اضطراری (Panic Wipe)").size(13).color(Color::WHITE))
                        .on_press(Msg::WipeData)
                        .padding([9, 14])
                        .style(move |_, _| button::Style {
                            background: Some(Background::Color(pal.danger)),
                            border: Border { radius: 10.0.into(), ..Default::default() },
                            ..Default::default()
                        }),
                ]
                .spacing(10),
            );

        for ev in &p.recent_blocks {
            col = col.push(
                text(format!("✕ [{}] {} — {}", ev.timestamp, ev.target, ev.reason))
                    .size(12)
                    .color(pal.text_sub),
            );
        }

        container(scrollable(col))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_customize_studio(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let skin_btn = |lbl: &'static str, id: &'static str| {
            let active = self.snap.prefs.theme_skin == id;
            button(text(lbl).size(13).color(if active { Color::WHITE } else { pal.text }))
                .on_press(Msg::SetSkin(id))
                .padding([10, 14])
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active { pal.accent } else { pal.panel_alt })),
                    border: Border { radius: 12.0.into(), ..Default::default() },
                    ..Default::default()
                })
        };

        let wp_btn = |lbl: &'static str, id: &'static str| {
            let active = self.snap.prefs.wallpaper == id;
            button(text(lbl).size(13).color(if active { Color::WHITE } else { pal.text }))
                .on_press(Msg::SetWallpaper(id))
                .padding([9, 14])
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active { pal.accent } else { pal.panel_alt })),
                    border: Border { radius: 12.0.into(), ..Default::default() },
                    ..Default::default()
                })
        };

        let icon_btn = |lbl: &'static str, id: &'static str| {
            let active = self.snap.prefs.app_icon == id;
            button(text(lbl).size(13).color(if active { Color::WHITE } else { pal.text }))
                .on_press(Msg::SetIcon(id))
                .padding([9, 14])
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active { pal.accent } else { pal.panel_alt })),
                    border: Border { radius: 12.0.into(), ..Default::default() },
                    ..Default::default()
                })
        };

        let col = column![
            text("استودیو شخصی‌سازی بومی (Native GPU Studio)").size(18).color(pal.text),
            text("۶ پوسته طراحی کامل:").size(14).color(pal.text_sub),
            row![
                skin_btn("آتلیه شناور", "atelier"),
                skin_btn("شیشه مایع", "liquid_glass"),
                skin_btn("مشکی OLED", "noir_oled"),
            ]
            .spacing(8),
            row![
                skin_btn("کاغذ تحریریه", "editorial_paper"),
                skin_btn("منشور سایبری", "cyber_prism"),
                skin_btn("نوردیک مینیمال", "nordic_frost"),
            ]
            .spacing(8),
            text("پس‌زمینه زنده GPU:").size(14).color(pal.text_sub),
            row![
                wp_btn("گره‌چینی ایرانی", "persian_girih"),
                wp_btn("شفق کاسپین", "caspian_aurora"),
                wp_btn("باغ گیاه‌شناسی", "botanical"),
                wp_btn("نور خالص", "liquid_minimal"),
            ]
            .spacing(8),
            text("آیکون اختصاصی برنامه:").size(14).color(pal.text_sub),
            row![
                icon_btn("جواهر", "jewel"),
                icon_btn("ابسیدین", "obsidian"),
                icon_btn("طلایی", "gold"),
                icon_btn("شیشه‌ای", "glass"),
                icon_btn("شفق", "aurora"),
                icon_btn("تک‌رنگ", "mono"),
            ]
            .spacing(8),
            button(
                text(if self.snap.prefs.fast_motion {
                    "حرکت سریع و روان (Fast Motion): فعال ✓"
                } else {
                    "حرکت سریع و روان: خاموش"
                })
                .size(13)
                .color(pal.text)
            )
            .on_press(Msg::ToggleFastMotion)
            .padding([10, 14]),
            button(text("خروج از حساب کاربری (بازگشت به ورود)").size(13).color(pal.danger))
                .on_press(Msg::AuthLogout)
                .padding([10, 14]),
        ]
        .spacing(12)
        .padding(22);

        container(scrollable(col))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 16.0.into() },
                ..Default::default()
            })
            .into()
    }

    fn view_sign_in(&self, pal: SkinPalette) -> Element<'_, Msg> {
        let auth = &self.snap.auth;
        let title = format!("ورود به {}", self.snap.brand.display_name());
        let icon_img = image(image::Handle::from_bytes(APP_ICON_BYTES))
            .width(Length::Fixed(78.0))
            .height(Length::Fixed(78.0));

        let mut card = Column::new()
            .spacing(14)
            .align_x(Alignment::Center)
            .push(icon_img)
            .push(text(title).size(24).color(pal.text))
            .push(
                text("نسخه 1.0.2 • هسته بومی Rust • بدون ردیاب")
                    .size(12)
                    .color(pal.accent),
            )
            .push(
                text(auth.status_message.clone())
                    .size(13)
                    .color(pal.text_sub),
            );

        if self.auth_loading {
            card = card.push(
                text("در حال ارتباط امن با سرور...")
                    .size(12)
                    .color(pal.accent),
            );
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
                    .push(
                        text_input("کد تایید پیامکی / بله...", &self.auth_otp)
                            .on_input(Msg::AuthOtpChanged)
                            .on_submit(Msg::AuthSubmitOtp)
                            .padding(12)
                            .width(Length::Fixed(320.0)),
                    )
                    .push(
                        button(text("تایید کد و ورود").size(14).color(Color::WHITE))
                            .on_press(Msg::AuthSubmitOtp)
                            .padding([11, 28]),
                    )
                    .push(
                        row![
                            button(text("ارسال مجدد کد جدید").size(12).color(pal.accent))
                                .on_press(Msg::AuthResendOtp)
                                .padding([6, 12]),
                            button(text("تغییر شماره موبایل").size(12).color(pal.text_sub))
                                .on_press(Msg::AuthReset)
                                .padding([6, 12]),
                        ]
                        .spacing(12),
                    );
            }
            "password" => {
                card = card
                    .push(
                        text_input("گذرواژه تایید دو مرحله‌ای...", &self.auth_password)
                            .secure(true)
                            .on_input(Msg::AuthPasswordChanged)
                            .on_submit(Msg::AuthSubmitPassword)
                            .padding(12)
                            .width(Length::Fixed(320.0)),
                    )
                    .push(
                        button(text("ورود با گذرواژه").size(14).color(Color::WHITE))
                            .on_press(Msg::AuthSubmitPassword)
                            .padding([11, 28]),
                    )
                    .push(
                        button(text("بازگشت به شماره موبایل").size(12).color(pal.text_sub))
                            .on_press(Msg::AuthReset)
                            .padding([6, 12]),
                    );
            }
            _ => {
                card = card
                    .push(
                        text_input("شماره موبایل (مثلاً 09123456789)...", &self.auth_phone)
                            .on_input(Msg::AuthPhoneChanged)
                            .on_submit(Msg::AuthSubmitPhone)
                            .padding(12)
                            .width(Length::Fixed(320.0)),
                    )
                    .push(
                        button(text("ارسال کد تایید").size(14).color(Color::WHITE))
                            .on_press(Msg::AuthSubmitPhone)
                            .padding([11, 28]),
                    );
            }
        }

        card = card.push(
            button(text("مشاهده پیش‌نمایش آفلاین بدون ورود").size(12).color(pal.text_sub))
                .on_press(Msg::AuthEnterDemo)
                .padding([6, 12]),
        );

        let card_box = container(card)
            .padding(30)
            .width(Length::Fixed(420.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel)),
                border: Border { color: pal.border, width: 1.0, radius: 22.0.into() },
                ..Default::default()
            });

        let bg_canvas = Canvas::new(LivingWallpaperCanvas {
            wallpaper: self.snap.prefs.wallpaper.clone(),
            canvas_bg: pal.canvas_bg,
            accent: pal.accent,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        stack![
            bg_canvas,
            container(card_box)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
