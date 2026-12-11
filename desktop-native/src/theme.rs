use rubika_plus_core::Brand;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Theme};

#[derive(Clone, Copy)]
pub struct SkinPalette {
    pub shell: Color,
    pub rail: Color,
    pub panel: Color,
    pub panel_alt: Color,
    pub canvas_bg: Color,
    pub bubble_in: Color,
    pub bubble_out: Color,
    pub bubble_out_text: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub text: Color,
    pub text_sub: Color,
    pub border: Color,
    pub danger: Color,
    pub warning: Color,
    pub is_light: bool,
}

pub fn parse_hex_color(hex: &str, fallback: Color) -> Color {
    let cleaned = hex.trim().trim_start_matches('#');
    if cleaned.len() != 6 {
        return fallback;
    }
    let Ok(r) = u8::from_str_radix(&cleaned[0..2], 16) else { return fallback };
    let Ok(g) = u8::from_str_radix(&cleaned[2..4], 16) else { return fallback };
    let Ok(b) = u8::from_str_radix(&cleaned[4..6], 16) else { return fallback };
    Color::from_rgb8(r, g, b)
}

pub fn brand_default_accent(brand: Brand) -> Color {
    match brand {
        Brand::Bale => Color::from_rgb8(0, 168, 132),
        Brand::Rubika => Color::from_rgb8(79, 110, 247),
        Brand::Eitaa => Color::from_rgb8(234, 106, 42),
    }
}

pub fn palette_for(brand: Brand, skin: &str, accent_hex: &str) -> SkinPalette {
    let base_acc = brand_default_accent(brand);
    let accent = if accent_hex.trim().is_empty() {
        base_acc
    } else {
        parse_hex_color(accent_hex, base_acc)
    };
    let danger = Color::from_rgb8(239, 68, 68);
    let warning = Color::from_rgb8(245, 158, 11);

    let normalized = match skin {
        "atelier" | "liquid_glass" => match brand {
            Brand::Bale => "bale_pine_dark",
            Brand::Rubika => "rubika_cobalt_dark",
            Brand::Eitaa => "eitaa_warm_dark",
        },
        "noir_oled" => "oled_pure",
        "editorial_paper" => "warm_paper",
        "nordic_frost" => match brand {
            Brand::Bale => "bale_ivory_light",
            Brand::Rubika => "rubika_snow_light",
            Brand::Eitaa => "eitaa_sand_light",
        },
        other => other,
    };

    let (is_light, shell, rail, panel, panel_alt, canvas_bg, bubble_in, text, text_sub, border) =
        match normalized {
            "bale_ivory_light" => (
                true,
                Color::from_rgb8(242, 244, 243),
                Color::from_rgb8(249, 250, 249),
                Color::from_rgb8(255, 255, 255),
                Color::from_rgb8(236, 241, 239),
                Color::from_rgb8(246, 247, 246),
                Color::from_rgb8(255, 255, 255),
                Color::from_rgb8(18, 28, 26),
                Color::from_rgb8(93, 112, 107),
                Color::from_rgba(0.08, 0.14, 0.12, 0.10),
            ),
            "rubika_snow_light" => (
                true,
                Color::from_rgb8(239, 242, 248),
                Color::from_rgb8(248, 250, 253),
                Color::from_rgb8(255, 255, 255),
                Color::from_rgb8(235, 239, 248),
                Color::from_rgb8(244, 246, 250),
                Color::from_rgb8(255, 255, 255),
                Color::from_rgb8(17, 24, 39),
                Color::from_rgb8(93, 106, 130),
                Color::from_rgba(0.08, 0.12, 0.22, 0.10),
            ),
            "eitaa_sand_light" | "sepia_reader" => (
                true,
                Color::from_rgb8(243, 237, 229),
                Color::from_rgb8(250, 246, 240),
                Color::from_rgb8(255, 253, 249),
                Color::from_rgb8(239, 231, 219),
                Color::from_rgb8(248, 243, 235),
                Color::from_rgb8(255, 255, 255),
                Color::from_rgb8(34, 26, 20),
                Color::from_rgb8(110, 95, 84),
                Color::from_rgba(0.18, 0.12, 0.08, 0.11),
            ),
            "warm_paper" => (
                true,
                Color::from_rgb8(238, 231, 219),
                Color::from_rgb8(246, 241, 232),
                Color::from_rgb8(255, 252, 247),
                Color::from_rgb8(236, 228, 214),
                Color::from_rgb8(245, 240, 230),
                Color::from_rgb8(255, 255, 255),
                Color::from_rgb8(31, 26, 21),
                Color::from_rgb8(107, 96, 83),
                Color::from_rgba(0.18, 0.14, 0.09, 0.11),
            ),
            "oled_pure" => (
                false,
                Color::from_rgb8(0, 0, 0),
                Color::from_rgb8(9, 9, 12),
                Color::from_rgb8(13, 13, 17),
                Color::from_rgb8(22, 22, 28),
                Color::from_rgb8(4, 4, 6),
                Color::from_rgb8(20, 20, 26),
                Color::from_rgb8(248, 250, 252),
                Color::from_rgb8(142, 148, 162),
                Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            ),
            "rubika_cobalt_dark" => (
                false,
                Color::from_rgb8(10, 14, 22),
                Color::from_rgb8(15, 20, 32),
                Color::from_rgb8(19, 25, 38),
                Color::from_rgb8(27, 35, 54),
                Color::from_rgb8(12, 16, 24),
                Color::from_rgb8(24, 32, 50),
                Color::from_rgb8(243, 246, 252),
                Color::from_rgb8(147, 161, 191),
                Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            ),
            "eitaa_warm_dark" => (
                false,
                Color::from_rgb8(15, 13, 12),
                Color::from_rgb8(22, 19, 17),
                Color::from_rgb8(28, 24, 22),
                Color::from_rgb8(38, 32, 29),
                Color::from_rgb8(19, 17, 16),
                Color::from_rgb8(34, 29, 26),
                Color::from_rgb8(246, 241, 236),
                Color::from_rgb8(179, 164, 153),
                Color::from_rgba(1.0, 0.96, 0.92, 0.09),
            ),
            _ => (
                // bale_pine_dark default
                false,
                Color::from_rgb8(11, 16, 15),
                Color::from_rgb8(16, 23, 22),
                Color::from_rgb8(21, 29, 28),
                Color::from_rgb8(28, 39, 37),
                Color::from_rgb8(14, 20, 19),
                Color::from_rgb8(25, 34, 32),
                Color::from_rgb8(243, 246, 245),
                Color::from_rgb8(147, 166, 161),
                Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            ),
        };

    let accent_soft = Color {
        a: if is_light { 0.14 } else { 0.20 },
        ..accent
    };
    let bubble_out = if is_light {
        accent
    } else {
        Color::from_rgba(
            (accent.r * 0.56).clamp(0.05, 0.85),
            (accent.g * 0.56).clamp(0.05, 0.85),
            (accent.b * 0.56).clamp(0.05, 0.85),
            1.0,
        )
    };
    let bubble_out_text = Color::WHITE;

    SkinPalette {
        shell,
        rail,
        panel,
        panel_alt,
        canvas_bg,
        bubble_in,
        bubble_out,
        bubble_out_text,
        accent,
        accent_soft,
        text,
        text_sub,
        border,
        danger,
        warning,
        is_light,
    }
}

pub struct CleanWallpaperCanvas {
    pub accent: Color,
    pub canvas_bg: Color,
    pub text_sub: Color,
    pub wallpaper: String,
    pub is_light: bool,
}

impl<M> canvas::Program<M> for CleanWallpaperCanvas {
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

        if self.wallpaper == "soft_gradient" || self.wallpaper == "caspian_aurora" {
            let orb = Path::circle(Point::new(w * 0.5, h * 0.15), w.max(h) * 0.6);
            frame.fill(
                &orb,
                Color {
                    a: if self.is_light { 0.06 } else { 0.08 },
                    ..self.accent
                },
            );
        } else if self.wallpaper == "dot_grid" {
            let ink = Color {
                a: if self.is_light { 0.12 } else { 0.08 },
                ..self.text_sub
            };
            let step = 36.0;
            let mut y = 24.0;
            while y < h {
                let mut x = 24.0;
                while x < w {
                    frame.fill(&Path::circle(Point::new(x, y), 1.4), ink);
                    x += step;
                }
                y += step;
            }
        } else if self.wallpaper == "persian_girih" {
            let stroke = Stroke::default()
                .with_width(1.0)
                .with_color(Color {
                    a: if self.is_light { 0.07 } else { 0.05 },
                    ..self.text_sub
                });
            let step = 92.0;
            let mut y = 46.0;
            while y < h + step {
                let mut x = 46.0;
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
