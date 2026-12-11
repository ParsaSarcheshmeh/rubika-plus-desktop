use rubika_plus_core::{Brand, CoreSnapshot};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input, Column};
use iced::{Alignment, Background, Border, Color, Element, Length};

use crate::messages::Msg;
use crate::theme::SkinPalette;

pub struct BrandInputs<'a> {
    pub card_label: &'a str,
    pub card_num: &'a str,
    pub card_owner: &'a str,
    pub card_sheba: &'a str,
    pub bill_total: &'a str,
    pub bill_people: &'a str,
    pub voice_title: &'a str,
}

pub fn view_brand_feed<'a>(snap: &'a CoreSnapshot, pal: SkinPalette) -> Element<'a, Msg> {
    let keywords = &snap.privacy.muted_keywords;
    let all_posts: Vec<(&rubika_plus_core::Dialog, &rubika_plus_core::Message)> = snap
        .dialogs
        .iter()
        .filter(|d| d.category == "channel")
        .flat_map(|d| d.messages.iter().map(move |m| (d, m)))
        .collect();
    let visible: Vec<_> = all_posts
        .iter()
        .copied()
        .filter(|(_, m)| !keywords.iter().any(|k| !k.is_empty() && m.text.contains(k)))
        .collect();
    let blocked = all_posts.len().saturating_sub(visible.len());

    let title = match snap.brand {
        Brand::Bale => "کانال‌ها و ویترین فروشگاه‌های بله",
        Brand::Rubika => "روبینو و کانال‌های روبیکا",
        Brand::Eitaa => "خبرخوان و جمع‌بندی کانال‌های ایتا",
    };

    let mut col = Column::new().spacing(12).padding(20);
    col = col.push(
        row![
            text(title).size(18).color(pal.text),
            horizontal_space(),
            if blocked > 0 {
                Element::from(text(format!("{blocked} تبلیغ فیلتر شد")).size(12).color(pal.accent))
            } else {
                Element::from(text("بدون تبلیغ").size(12).color(pal.text_sub))
            }
        ]
        .align_y(Alignment::Center),
    );

    if visible.is_empty() {
        col = col.push(text("هنوز پستی در کانال‌ها همگام‌سازی نشده است؛ روی یک کانال کلیک کنید.").size(13).color(pal.text_sub));
    } else {
        for (dlg, msg) in visible {
            col = col.push(
                container(
                    column![
                        row![
                            text(dlg.title.clone()).size(14).color(pal.accent),
                            horizontal_space(),
                            text(msg.time.clone()).size(11).color(pal.text_sub),
                        ],
                        text(msg.text.clone()).size(14.0 * snap.prefs.font_scale).color(pal.text),
                        row![
                            button(text("مشاهده در کانال").size(11).color(Color::WHITE))
                                .on_press(Msg::JumpToChat(dlg.id.clone()))
                                .padding([5, 12]),
                            button(text(if msg.bookmarked { "ذخیره‌شده ★" } else { "ذخیره ☆" }).size(11).color(pal.accent))
                                .on_press(Msg::ToggleBookmarkInChat(dlg.id.clone(), msg.id.clone()))
                                .padding([5, 10]),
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

pub fn view_brand_utility<'a>(
    snap: &'a CoreSnapshot,
    pal: SkinPalette,
    inputs: BrandInputs<'a>,
) -> Element<'a, Msg> {
    match snap.brand {
        Brand::Bale => view_bale_wallet(snap, pal, inputs),
        Brand::Rubika => view_rubika_voice_stage(snap, pal, inputs.voice_title),
        Brand::Eitaa => view_brand_feed(snap, pal),
    }
}

fn view_bale_wallet<'a>(
    snap: &'a CoreSnapshot,
    pal: SkinPalette,
    inputs: BrandInputs<'a>,
) -> Element<'a, Msg> {
    let mut col = Column::new().spacing(12).padding(20);
    col = col.push(text("کیف، کارت‌های شتاب و دنگ‌حساب بله").size(18).color(pal.text));

    col = col.push(
        container(
            column![
                text("افزودن کارت بانکی جدید (تشخیص خودکار بانک)").size(13).color(pal.accent),
                row![
                    text_input("عنوان کارت...", inputs.card_label).on_input(Msg::CardLabelChanged).padding([7, 10]).size(12),
                    text_input("شماره کارت ۱۶ رقمی...", inputs.card_num).on_input(Msg::CardNumChanged).padding([7, 10]).size(12),
                ]
                .spacing(8),
                row![
                    text_input("نام صاحب کارت...", inputs.card_owner).on_input(Msg::CardOwnerChanged).padding([7, 10]).size(12),
                    text_input("شبا (اختیاری)...", inputs.card_sheba).on_input(Msg::CardShebaChanged).padding([7, 10]).size(12),
                    button(text("ذخیره کارت").size(12).color(Color::WHITE)).on_press(Msg::AddCard).padding([8, 14]),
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

    let first_chat = snap.dialogs.first().map(|d| d.id.clone()).unwrap_or_default();
    for card in &snap.saved_cards {
        let share_txt = format!("💳 {}\nشماره کارت: {}", card.bank_name, card.card_number);
        col = col.push(
            container(
                row![
                    column![
                        text(format!("{} — {}", card.bank_name, card.label)).size(13).color(Color::WHITE),
                        text(card.card_number.clone()).size(16).color(Color::WHITE),
                    ]
                    .spacing(3),
                    horizontal_space(),
                    if !first_chat.is_empty() {
                        Element::from(
                            button(text("ارسال به گفتگوی فعلی").size(11).color(Color::WHITE))
                                .on_press(Msg::ShareTextToChat(first_chat.clone(), share_txt))
                                .padding([6, 12]),
                        )
                    } else {
                        Element::from(text(""))
                    },
                    button(text("حذف").size(11).color(pal.danger))
                        .on_press(Msg::DeleteCard(card.id.clone()))
                        .padding([6, 10]),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding(14)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.bubble_out)),
                border: Border { radius: 14.0.into(), ..Default::default() },
                ..Default::default()
            }),
        );
    }

    let total: u64 = inputs.bill_total.trim().parse().unwrap_or(0);
    let people: u64 = inputs.bill_people.trim().parse::<u64>().unwrap_or(2).max(1);
    let share = total / people;
    let bill_msg = format!("🧾 محاسبه دنگ\nکل: {total} تومان\nتعداد: {people} نفر\nسهم هر نفر: {share} تومان");

    col = col.push(
        container(
            column![
                text("محاسبه و ارسال دنگ جمعی").size(14).color(pal.accent),
                row![
                    text_input("مبلغ کل (تومان)...", inputs.bill_total).on_input(Msg::BillTotalChanged).padding([8, 10]).size(12),
                    text_input("تعداد نفر...", inputs.bill_people).on_input(Msg::BillPeopleChanged).padding([8, 10]).size(12).width(Length::Fixed(100.0)),
                ]
                .spacing(8),
                text(format!("سهم هر نفر: {share} تومان")).size(15).color(pal.text),
                if total > 0 && !first_chat.is_empty() {
                    Element::from(
                        button(text("ارسال دنگ در گفتگوی اول").size(12).color(Color::WHITE))
                            .on_press(Msg::ShareTextToChat(first_chat, bill_msg))
                            .padding([8, 14]),
                    )
                } else {
                    Element::from(text(""))
                }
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

fn view_rubika_voice_stage<'a>(
    snap: &'a CoreSnapshot,
    pal: SkinPalette,
    voice_title: &'a str,
) -> Element<'a, Msg> {
    let mut col = Column::new().spacing(12).padding(20);
    col = col.push(text("استیج ویس‌چت روبیکا").size(18).color(pal.text));

    if let Some(ref vr) = snap.voice_room {
        col = col.push(
            container(
                column![
                    text(format!("● زنده • {}", vr.title)).size(16).color(pal.accent),
                    text(format!("سخنرانان: {} • {} شنونده", vr.speakers.join("، "), vr.listeners)).size(13).color(pal.text),
                    row![
                        button(text(if vr.hand_raised { "دست بالاست ✋" } else { "بالا بردن دست ✋" }).size(12).color(Color::WHITE))
                            .on_press(Msg::VoiceRoomToggleHand)
                            .padding([8, 14]),
                        button(text(if vr.muted { "وصل میکروفون" } else { "بی‌صدا" }).size(12))
                            .on_press(Msg::VoiceRoomToggleMute)
                            .padding([8, 14]),
                        button(text("خروج از اتاق").size(12).color(Color::WHITE))
                            .on_press(Msg::VoiceRoomEnd)
                            .padding([8, 14])
                            .style(move |_, _| button::Style {
                                background: Some(Background::Color(pal.danger)),
                                border: Border { radius: 8.0.into(), ..Default::default() },
                                ..Default::default()
                            }),
                    ]
                    .spacing(8),
                ]
                .spacing(10),
            )
            .padding(16)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(pal.panel_alt)),
                border: Border { color: pal.accent, width: 1.0, radius: 14.0.into() },
                ..Default::default()
            }),
        );
    } else {
        col = col.push(
            container(
                column![
                    text("شروع اتاق صوتی جدید").size(14).color(pal.accent),
                    row![
                        text_input("عنوان ویس‌چت...", voice_title).on_input(Msg::VoiceTitleChanged).padding([8, 10]).size(13),
                        button(text("شروع ویس‌چت").size(12).color(Color::WHITE))
                            .on_press(Msg::StartVoiceRoom(
                                "chat-1".into(),
                                if voice_title.trim().is_empty() { "ویس‌چت روبیکا".into() } else { voice_title.trim().to_string() },
                            ))
                            .padding([8, 16]),
                    ]
                    .spacing(8),
                ]
                .spacing(10),
            )
            .padding(16)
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
            border: Border { color: pal.border, width: 1.0, radius: 14.0.into() },
            ..Default::default()
        })
        .into()
}
