use rubika_plus_core::CoreSnapshot;
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, slider, text, text_input,
    toggler, Column,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::messages::{Msg, SettingsTab};
use crate::theme::SkinPalette;

pub struct SettingsInputs<'a> {
    pub tab: SettingsTab,
    pub search: &'a str,
    pub pin_draft: &'a str,
    pub keyword_draft: &'a str,
    pub snippet_trigger: &'a str,
    pub snippet_body: &'a str,
    pub folder_name: &'a str,
    pub folder_cat: &'a str,
    pub backup_preview: &'a str,
}

pub fn view_settings<'a>(
    snap: &'a CoreSnapshot,
    pal: SkinPalette,
    inputs: SettingsInputs<'a>,
) -> Element<'a, Msg> {
    let nav_item = |lbl: &'static str, t: SettingsTab| {
        let active = inputs.tab == t;
        button(text(lbl).size(13).color(if active { Color::WHITE } else { pal.text }))
            .on_press(Msg::SetSettingsTab(t))
            .width(Length::Fill)
            .padding([9, 12])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(if active { pal.accent } else { Color::TRANSPARENT })),
                border: Border { radius: 10.0.into(), ..Default::default() },
                ..Default::default()
            })
    };

    let left_nav = container(
        column![
            text("تنظیمات").size(18).color(pal.text),
            text_input("جستجو در تنظیمات...", inputs.search)
                .on_input(Msg::SettingsSearchChanged)
                .padding([7, 10])
                .size(12),
            nav_item("ظاهر و پوسته گفتگو", SettingsTab::Appearance),
            nav_item("حریم خصوصی و امنیت", SettingsTab::Privacy),
            nav_item("رفتار و میانبرها", SettingsTab::Behavior),
            nav_item("پوشه‌ها و فیلتر تبلیغات", SettingsTab::Folders),
            nav_item("پاسخ‌های آماده (/)", SettingsTab::Snippets),
            nav_item("حافظه و پشتیبان‌گیری", SettingsTab::Storage),
            nav_item("حساب کاربری", SettingsTab::Account),
            nav_item("درباره نسخه 1.0.3", SettingsTab::About),
        ]
        .spacing(6)
        .padding(14),
    )
    .width(Length::Fixed(230.0))
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(pal.rail)),
        border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
        ..Default::default()
    });

    let body = match inputs.tab {
        SettingsTab::Appearance => view_appearance(snap, pal),
        SettingsTab::Privacy => view_privacy(snap, pal, inputs.pin_draft),
        SettingsTab::Behavior => view_behavior(snap, pal),
        SettingsTab::Folders => view_folders(snap, pal, inputs.folder_name, inputs.folder_cat, inputs.keyword_draft),
        SettingsTab::Snippets => view_snippets(snap, pal, inputs.snippet_trigger, inputs.snippet_body),
        SettingsTab::Storage => view_storage(snap, pal, inputs.backup_preview),
        SettingsTab::Account => view_account(snap, pal),
        SettingsTab::About => view_about(snap, pal),
    };

    let q = inputs.search.trim().to_lowercase();
    let content: Element<'a, Msg> = if !q.is_empty() {
        let index = [
            ("پوسته و رنگ‌بندی، اندازه فونت، گردی حباب", SettingsTab::Appearance),
            ("حالت روح جزئی، قفل PIN، ضدحذف، تاریخچه ویرایش، لینک‌گارد", SettingsTab::Privacy),
            ("واکنش دوضربه، ارسال با Enter، نمایش ثانیه، همگام‌سازی خودکار", SettingsTab::Behavior),
            ("مدیریت پوشه‌ها و مسدودسازی کلیدواژه‌های تبلیغاتی", SettingsTab::Folders),
            ("پاسخ‌های آماده با اسلش /", SettingsTab::Snippets),
            ("آمار حافظه، پشتیبان‌گیری JSON و پاکسازی کش", SettingsTab::Storage),
            ("اطلاعات حساب، همگام‌سازی زنده و خروج", SettingsTab::Account),
            ("درباره نسخه 1.0.3 و گزارش فایروال", SettingsTab::About),
        ];
        let mut res = Column::new().spacing(8).padding(20);
        res = res.push(text(format!("نتایج جستجو برای «{}»", inputs.search)).size(16).color(pal.text));
        for (desc, target) in index {
            if desc.to_lowercase().contains(&q) {
                res = res.push(
                    button(text(desc).size(13).color(pal.text))
                        .on_press(Msg::SetSettingsTab(target))
                        .width(Length::Fill)
                        .padding([10, 14]),
                );
            }
        }
        scrollable(res).height(Length::Fill).into()
    } else {
        scrollable(body).height(Length::Fill).into()
    };

    container(
        row![
            left_nav,
            container(content)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(pal.panel)),
                    border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
                    ..Default::default()
                }),
        ]
        .spacing(10)
        .padding(8),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn card<'a>(content: impl Into<Element<'a, Msg>>, pal: SkinPalette) -> Element<'a, Msg> {
    container(content)
        .padding(14)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(pal.panel_alt)),
            border: Border { color: pal.border, width: 1.0, radius: 12.0.into() },
            ..Default::default()
        })
        .into()
}

fn toggle_row<'a>(
    label: &'a str,
    val: bool,
    on_toggle: Msg,
    pal: SkinPalette,
) -> Element<'a, Msg> {
    row![
        text(label).size(13).color(pal.text),
        horizontal_space(),
        toggler(val).on_toggle(move |_| on_toggle.clone()),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn chip_btn<'a>(lbl: &'a str, active: bool, msg: Msg, pal: SkinPalette) -> Element<'a, Msg> {
    button(text(lbl).size(12).color(if active { Color::WHITE } else { pal.text }))
        .on_press(msg)
        .padding([7, 12])
        .style(move |_, _| button::Style {
            background: Some(Background::Color(if active { pal.accent } else { pal.panel })),
            border: Border {
                color: if active { pal.accent } else { pal.border },
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn view_appearance<'a>(snap: &'a CoreSnapshot, pal: SkinPalette) -> Element<'a, Msg> {
    let p = &snap.prefs;
    let preview_rad = p.bubble_radius as f32;
    let preview = card(
        column![
            text("پیش‌نمایش زنده حباب گفتگو").size(13).color(pal.accent),
            row![
                container(text("سلام! ظاهر جدید چطوره؟").size(13.0 * p.font_scale).color(pal.text))
                    .padding([8, 12])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.bubble_in)),
                        border: Border { color: pal.border, width: 1.0, radius: preview_rad.into() },
                        ..Default::default()
                    }),
                horizontal_space(),
            ],
            row![
                horizontal_space(),
                container(text("بسیار تمیز و خوانا با فونت وزیرمتن ✨").size(13.0 * p.font_scale).color(pal.bubble_out_text))
                    .padding([8, 12])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(pal.bubble_out)),
                        border: Border { radius: preview_rad.into(), ..Default::default() },
                        ..Default::default()
                    }),
            ],
        ]
        .spacing(8),
        pal,
    );

    let skins = card(
        column![
            text("پوسته رنگی").size(14).color(pal.text),
            row![
                chip_btn("بله سبز شبانه", p.theme_skin == "bale_pine_dark", Msg::SetPrefStr("theme_skin", "bale_pine_dark".into()), pal),
                chip_btn("بله روشن", p.theme_skin == "bale_ivory_light", Msg::SetPrefStr("theme_skin", "bale_ivory_light".into()), pal),
                chip_btn("روبیکا کبالت", p.theme_skin == "rubika_cobalt_dark", Msg::SetPrefStr("theme_skin", "rubika_cobalt_dark".into()), pal),
                chip_btn("ایتا گرم", p.theme_skin == "eitaa_warm_dark", Msg::SetPrefStr("theme_skin", "eitaa_warm_dark".into()), pal),
            ]
            .spacing(8),
            row![
                chip_btn("مشکی OLED", p.theme_skin == "oled_pure", Msg::SetPrefStr("theme_skin", "oled_pure".into()), pal),
                chip_btn("کاغذ گرم", p.theme_skin == "warm_paper", Msg::SetPrefStr("theme_skin", "warm_paper".into()), pal),
                chip_btn("روبیکا روشن", p.theme_skin == "rubika_snow_light", Msg::SetPrefStr("theme_skin", "rubika_snow_light".into()), pal),
                chip_btn("ایتا سپیا", p.theme_skin == "eitaa_sand_light", Msg::SetPrefStr("theme_skin", "eitaa_sand_light".into()), pal),
            ]
            .spacing(8),
        ]
        .spacing(8),
        pal,
    );

    let accents = card(
        column![
            text("رنگ تاکیدی").size(14).color(pal.text),
            row![
                chip_btn("زمرد", p.accent_hex == "#00A884", Msg::SetPrefStr("accent_hex", "#00A884".into()), pal),
                chip_btn("کبالت", p.accent_hex == "#4F6EF7", Msg::SetPrefStr("accent_hex", "#4F6EF7".into()), pal),
                chip_btn("نارنجی", p.accent_hex == "#EA6A2A", Msg::SetPrefStr("accent_hex", "#EA6A2A".into()), pal),
                chip_btn("آسمانی", p.accent_hex == "#0EA5E9", Msg::SetPrefStr("accent_hex", "#0EA5E9".into()), pal),
                chip_btn("یاسی", p.accent_hex == "#8B5CF6", Msg::SetPrefStr("accent_hex", "#8B5CF6".into()), pal),
                chip_btn("یاقوتی", p.accent_hex == "#E11D48", Msg::SetPrefStr("accent_hex", "#E11D48".into()), pal),
            ]
            .spacing(8),
        ]
        .spacing(8),
        pal,
    );

    let sliders = card(
        column![
            row![
                text("اندازه فونت پیام‌ها").size(13).color(pal.text),
                horizontal_space(),
                text(format!("{}%", (p.font_scale * 100.0).round() as i32)).size(13).color(pal.accent),
            ],
            slider(0.85_f32..=1.35_f32, p.font_scale, Msg::SetFontScale).step(0.05_f32),
            row![
                text("گردی گوشه حباب‌ها").size(13).color(pal.text),
                horizontal_space(),
                text(format!("{} px", p.bubble_radius)).size(13).color(pal.accent),
            ],
            slider(4.0_f32..=24.0_f32, p.bubble_radius as f32, |v| Msg::SetBubbleRadius(v.round() as u16)).step(1.0_f32),
            text("پس‌زمینه گفتگو:").size(13).color(pal.text),
            row![
                chip_btn("ساده و تمیز", p.wallpaper == "clean_solid", Msg::SetPrefStr("wallpaper", "clean_solid".into()), pal),
                chip_btn("گرادیانت نرم", p.wallpaper == "soft_gradient", Msg::SetPrefStr("wallpaper", "soft_gradient".into()), pal),
                chip_btn("نقطه‌چین", p.wallpaper == "dot_grid", Msg::SetPrefStr("wallpaper", "dot_grid".into()), pal),
                chip_btn("گره‌چینی ظریف", p.wallpaper == "persian_girih", Msg::SetPrefStr("wallpaper", "persian_girih".into()), pal),
            ]
            .spacing(8),
            toggle_row("انیمیشن سریع (Fast Motion)", p.fast_motion, Msg::TogglePrefBool("fast_motion"), pal),
        ]
        .spacing(10),
        pal,
    );

    column![
        text("ظاهر و شخصی‌سازی گفتگو").size(18).color(pal.text),
        preview,
        skins,
        accents,
        sliders,
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_privacy<'a>(snap: &'a CoreSnapshot, pal: SkinPalette, pin_draft: &'a str) -> Element<'a, Msg> {
    let p = &snap.privacy;

    let ghost_card = card(
        column![
            text("حالت روح جزئی (Ghost Mode)").size(14).color(pal.accent),
            toggle_row("عدم ارسال تیک خوانده‌شدن", p.ghost_read, Msg::TogglePrivacyBool("ghost_read"), pal),
            toggle_row("مخفی‌سازی وضعیت «در حال نوشتن...»", p.ghost_typing, Msg::TogglePrivacyBool("ghost_typing"), pal),
            toggle_row("مخفی‌سازی وضعیت آنلاین", p.ghost_online, Msg::TogglePrivacyBool("ghost_online"), pal),
        ]
        .spacing(8),
        pal,
    );

    let pin_card = card(
        column![
            text(if snap.prefs.has_pin { "قفل امنیتی برنامه (فعال ✓)" } else { "قفل امنیتی برنامه (SHA-256 PIN)" })
                .size(14)
                .color(pal.text),
            row![
                text_input("رمز جدید (۴ تا ۶ رقم)...", pin_draft)
                    .secure(true)
                    .on_input(Msg::PinDraftChanged)
                    .padding([8, 10])
                    .size(13),
                button(text("ذخیره رمز").size(12).color(Color::WHITE))
                    .on_press(Msg::SavePin)
                    .padding([8, 14]),
                if snap.prefs.has_pin {
                    Element::from(
                        row![
                            button(text("قفل فوری").size(12)).on_press(Msg::LockNow).padding([8, 12]),
                            button(text("حذف").size(12).color(pal.danger)).on_press(Msg::RemovePin).padding([8, 12]),
                        ]
                        .spacing(6),
                    )
                } else {
                    Element::from(text(""))
                }
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(8),
        pal,
    );

    let shields_card = card(
        column![
            text("محافظت محتوا و فایروال صفر-تله‌متری").size(14).color(pal.accent),
            toggle_row("گاوصندوق ضدحذف (Anti-Delete Vault)", p.anti_delete, Msg::TogglePrivacyBool("antidelete"), pal),
            toggle_row("نگهداری تاریخچه ویرایش پیام", p.edit_history, Msg::TogglePrivacyBool("edit_history"), pal),
            toggle_row("حذف خودکار EXIF و GPS تصاویر", p.strip_exif, Msg::TogglePrivacyBool("exif"), pal),
            toggle_row("حالت استریمر (محو پیش‌نمایش پیام‌ها)", p.streamer_mode, Msg::TogglePrivacyBool("streamer"), pal),
            toggle_row("مخفی‌سازی شماره موبایل در منو", p.hide_phone, Msg::TogglePrivacyBool("hide_phone"), pal),
            toggle_row("نگهبان پیوند (Link Guard)", p.link_guard, Msg::TogglePrivacyBool("link_guard"), pal),
            toggle_row("فایروال ضدتله‌متری و ناشناس‌سازی", p.strip_fingerprints, Msg::TogglePrivacyBool("fingerprints"), pal),
        ]
        .spacing(8),
        pal,
    );

    let actions = row![
        button(text("تولید هش دستگاه جدید").size(12).color(Color::WHITE))
            .on_press(Msg::RotateDeviceHash)
            .padding([8, 14]),
        button(text("صفحه مبدل (Decoy)").size(12))
            .on_press(Msg::ToggleDecoy)
            .padding([8, 14]),
        button(text("پاکسازی اضطراری").size(12).color(Color::WHITE))
            .on_press(Msg::WipeData)
            .padding([8, 14])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(pal.danger)),
                border: Border { radius: 8.0.into(), ..Default::default() },
                ..Default::default()
            }),
    ]
    .spacing(8);

    column![
        text("حریم خصوصی و امنیت").size(18).color(pal.text),
        text(format!("{} ردیاب مسدودشده • هش دستگاه: {}", p.blocked_count, &snap.device_hash[..16.min(snap.device_hash.len())]))
            .size(12)
            .color(pal.text_sub),
        ghost_card,
        pin_card,
        shields_card,
        actions,
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_behavior<'a>(snap: &'a CoreSnapshot, pal: SkinPalette) -> Element<'a, Msg> {
    let p = &snap.prefs;
    let dt_card = card(
        column![
            text("واکنش سریع با دو کلیک / انتخاب:").size(14).color(pal.text),
            row![
                chip_btn("❤️", p.double_tap_emoji == "❤️", Msg::SetPrefStr("double_tap_emoji", "❤️".into()), pal),
                chip_btn("🔥", p.double_tap_emoji == "🔥", Msg::SetPrefStr("double_tap_emoji", "🔥".into()), pal),
                chip_btn("👍", p.double_tap_emoji == "👍", Msg::SetPrefStr("double_tap_emoji", "👍".into()), pal),
                chip_btn("😂", p.double_tap_emoji == "😂", Msg::SetPrefStr("double_tap_emoji", "😂".into()), pal),
                chip_btn("خاموش", p.double_tap_emoji == "none", Msg::SetPrefStr("double_tap_emoji", "none".into()), pal),
            ]
            .spacing(8),
        ]
        .spacing(8),
        pal,
    );

    let qol_card = card(
        column![
            toggle_row("تایید قبل از برقراری تماس", snap.privacy.confirm_before_call, Msg::TogglePrivacyBool("confirm_before_call"), pal),
            toggle_row("گروه‌بندی پیام‌های متوالی", p.group_messages, Msg::TogglePrefBool("group_messages"), pal),
            toggle_row("نمایش ثانیه در ساعت پیام", p.show_seconds, Msg::TogglePrefBool("show_seconds"), pal),
            toggle_row("بازارسال پیش‌فرض بدون نام فرستنده", p.forward_no_quote, Msg::TogglePrefBool("forward_no_quote"), pal),
            toggle_row("ارسال پیام با کلید Enter", p.enter_to_send, Msg::TogglePrefBool("enter_to_send"), pal),
            text("بازه همگام‌سازی خودکار:").size(13).color(pal.text),
            row![
                chip_btn("خاموش", p.auto_sync_secs == 0, Msg::SetAutoSyncSecs(0), pal),
                chip_btn("۱۵ ثانیه", p.auto_sync_secs == 15, Msg::SetAutoSyncSecs(15), pal),
                chip_btn("۳۰ ثانیه", p.auto_sync_secs == 30, Msg::SetAutoSyncSecs(30), pal),
                chip_btn("۶۰ ثانیه", p.auto_sync_secs == 60, Msg::SetAutoSyncSecs(60), pal),
            ]
            .spacing(8),
        ]
        .spacing(10),
        pal,
    );

    column![
        text("رفتار گفتگوها و میانبرها").size(18).color(pal.text),
        dt_card,
        qol_card,
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_folders<'a>(
    snap: &'a CoreSnapshot,
    pal: SkinPalette,
    folder_name: &'a str,
    folder_cat: &'a str,
    keyword_draft: &'a str,
) -> Element<'a, Msg> {
    let mut fld_col = Column::new().spacing(8);
    fld_col = fld_col.push(text("پوشه‌های فعال").size(14).color(pal.accent));
    for f in &snap.folders {
        fld_col = fld_col.push(
            row![
                text(f.name.clone()).size(13).color(pal.text),
                horizontal_space(),
                toggler(f.enabled).on_toggle({
                    let id = f.id.clone();
                    move |v| Msg::ToggleFolderEnabled(id.clone(), v)
                }),
                if f.id.starts_with("fld-") {
                    Element::from(
                        button(text("حذف").size(11).color(pal.danger))
                            .on_press(Msg::DeleteFolder(f.id.clone()))
                            .padding([4, 8]),
                    )
                } else {
                    Element::from(text(""))
                }
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }
    fld_col = fld_col.push(
        row![
            text_input("نام پوشه جدید...", folder_name).on_input(Msg::FolderNameChanged).padding([7, 10]).size(12),
            chip_btn("گروه", folder_cat == "group", Msg::FolderCatChanged("group".into()), pal),
            chip_btn("کانال", folder_cat == "channel", Msg::FolderCatChanged("channel".into()), pal),
            chip_btn("شخصی", folder_cat == "private", Msg::FolderCatChanged("private".into()), pal),
            button(text("افزودن").size(12).color(Color::WHITE)).on_press(Msg::AddFolder).padding([7, 12]),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    );

    let mut kw_col = Column::new().spacing(8);
    kw_col = kw_col.push(text("مسدودسازی کلیدواژه‌های تبلیغاتی کانال‌ها").size(14).color(pal.accent));
    kw_col = kw_col.push(
        row![
            text_input("کلیدواژه (مثلاً تبلیغات، قرعه‌کشی)...", keyword_draft)
                .on_input(Msg::KeywordDraftChanged)
                .on_submit(Msg::AddKeyword)
                .padding([7, 10])
                .size(12),
            button(text("افزودن").size(12).color(Color::WHITE)).on_press(Msg::AddKeyword).padding([7, 14]),
        ]
        .spacing(8),
    );
    for kw in &snap.privacy.muted_keywords {
        kw_col = kw_col.push(
            row![
                text(format!("• {kw}")).size(13).color(pal.text),
                horizontal_space(),
                button(text("حذف ✕").size(11).color(pal.danger))
                    .on_press(Msg::RemoveKeyword(kw.clone()))
                    .padding([3, 8]),
            ]
            .align_y(Alignment::Center),
        );
    }

    column![
        text("پوشه‌ها و فیلتر پیام‌ها").size(18).color(pal.text),
        card(fld_col, pal),
        card(kw_col, pal),
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_snippets<'a>(
    snap: &'a CoreSnapshot,
    pal: SkinPalette,
    trigger: &'a str,
    body: &'a str,
) -> Element<'a, Msg> {
    let add_card = card(
        column![
            text("افزودن پاسخ سریع جدید (با تایپ / در گفتگو)").size(14).color(pal.accent),
            row![
                text_input("کلید (مثلاً /آدرس)...", trigger).on_input(Msg::SnippetTriggerChanged).padding([8, 10]).size(12).width(Length::Fixed(160.0)),
                text_input("متن کامل پاسخ...", body).on_input(Msg::SnippetBodyChanged).on_submit(Msg::AddSnippet).padding([8, 10]).size(12),
                button(text("ذخیره").size(12).color(Color::WHITE)).on_press(Msg::AddSnippet).padding([8, 14]),
            ]
            .spacing(8),
        ]
        .spacing(8),
        pal,
    );

    let mut list_col = Column::new().spacing(8);
    for s in &snap.snippets {
        list_col = list_col.push(card(
            row![
                column![
                    text(s.trigger.clone()).size(13).color(pal.accent),
                    text(s.body.clone()).size(12).color(pal.text),
                ]
                .spacing(2),
                horizontal_space(),
                button(text("حذف").size(11).color(pal.danger)).on_press(Msg::DeleteSnippet(s.id.clone())).padding([4, 10]),
            ]
            .align_y(Alignment::Center),
            pal,
        ));
    }

    column![
        text("پاسخ‌های آماده (اسنیپت‌ها)").size(18).color(pal.text),
        add_card,
        list_col,
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_storage<'a>(snap: &'a CoreSnapshot, pal: SkinPalette, backup_preview: &'a str) -> Element<'a, Msg> {
    let st = &snap.storage_stats;
    let stats = card(
        column![
            text("آمار پایگاه داده محلی").size(14).color(pal.accent),
            text(format!("گفتگوها: {} • پیام‌های کش‌شده: {}", st.dialogs_count, st.messages_count)).size(13).color(pal.text),
            text(format!("نشانک‌ها: {} • آرشیو ضدحذف: {}", st.bookmarks_count, st.deleted_vault_count)).size(13).color(pal.text),
            text(format!("حجم فایل وضعیت: {:.1} KB", st.state_bytes as f64 / 1024.0)).size(12).color(pal.text_sub),
            row![
                button(text("تهیه پشتیبان امن JSON").size(12).color(Color::WHITE)).on_press(Msg::ExportBackup).padding([8, 14]),
                button(text("پاکسازی کش پیام‌ها").size(12)).on_press(Msg::ClearCache).padding([8, 14]),
                button(text("بازگردانی تنظیمات پیش‌فرض").size(12).color(pal.danger)).on_press(Msg::ResetPrefs).padding([8, 14]),
            ]
            .spacing(8),
        ]
        .spacing(8),
        pal,
    );

    let mut col = column![
        text("حافظه و پشتیبان‌گیری").size(18).color(pal.text),
        stats,
    ]
    .spacing(12)
    .padding(20);

    if !backup_preview.is_empty() {
        col = col.push(card(
            column![
                text("خروجی پشتیبان (بدون توکن و کلید محرمانه):").size(12).color(pal.accent),
                text(backup_preview).size(11).color(pal.text_sub),
            ]
            .spacing(6),
            pal,
        ));
    }
    col.into()
}

fn view_account<'a>(snap: &'a CoreSnapshot, pal: SkinPalette) -> Element<'a, Msg> {
    let phone_display = if snap.privacy.hide_phone {
        "مخفی".to_string()
    } else if snap.phone.is_empty() {
        "—".to_string()
    } else {
        snap.phone.clone()
    };

    let info = card(
        column![
            text(format!("نام نمایشی: {}", snap.display_name)).size(14).color(pal.text),
            text(format!("شماره موبایل: {phone_display}")).size(13).color(pal.text_sub),
            text(format!("وضعیت نشست: {}", if snap.auth.mode == "user" { "متصل به سرور" } else { "پیش‌نمایش آفلاین" })).size(13).color(pal.accent),
            text(format!("آخرین همگام‌سازی: {}", snap.last_synced_at)).size(12).color(pal.text_sub),
            row![
                if snap.auth.mode == "user" {
                    Element::from(button(text("همگام‌سازی فوری").size(12).color(Color::WHITE)).on_press(Msg::SyncDialogs).padding([8, 14]))
                } else {
                    Element::from(text(""))
                },
                button(text("خروج از حساب کاربری").size(12).color(Color::WHITE))
                    .on_press(Msg::AuthLogout)
                    .padding([8, 14])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(pal.danger)),
                        border: Border { radius: 8.0.into(), ..Default::default() },
                        ..Default::default()
                    }),
            ]
            .spacing(8),
        ]
        .spacing(8),
        pal,
    );

    column![
        text("حساب کاربری و اتصال").size(18).color(pal.text),
        info,
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_about<'a>(snap: &'a CoreSnapshot, pal: SkinPalette) -> Element<'a, Msg> {
    let mut blocks_col = Column::new().spacing(4);
    for ev in snap.privacy.recent_blocks.iter().take(6) {
        blocks_col = blocks_col.push(
            text(format!("✕ [{}] {} — {}", ev.timestamp, ev.target, ev.reason))
                .size(12)
                .color(pal.text_sub),
        );
    }

    column![
        text(format!("{} — نسخه 1.0.3", snap.brand.display_name())).size(18).color(pal.text),
        card(
            column![
                text("موتور دسکتاپ: Pure Rust Iced 0.13 GPU (بدون WebView)").size(13).color(pal.text),
                text("تایپوگرافی: فونت بومی آفلاین وزیرمتن (Vazirmatn)").size(13).color(pal.text),
                text(format!("موارد تله‌متری مسدودشده: {}", snap.privacy.blocked_count)).size(13).color(pal.accent),
            ]
            .spacing(6),
            pal,
        ),
        card(
            column![
                text("گزارش اخیر فایروال محلی:").size(13).color(pal.text),
                blocks_col,
            ]
            .spacing(6),
            pal,
        ),
    ]
    .spacing(12)
    .padding(20)
    .into()
}
