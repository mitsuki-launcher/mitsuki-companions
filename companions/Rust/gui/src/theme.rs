use eframe::egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme,
    Visuals, vec2,
};

const BOLD: &str = "Zen Maru Gothic Bold";
const BLACK: &str = "Zen Maru Gothic Black";

pub const BACKGROUND: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub const TEXT: Color32 = Color32::from_rgb(0xc5, 0xc6, 0xc6);
pub const ACCENT: Color32 = Color32::from_rgb(0xbd, 0xc2, 0xff);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0x1d, 0x26, 0x78);
pub const ERROR: Color32 = Color32::from_rgb(0xef, 0x53, 0x50);

const HEADLINE: f32 = 24.0;
const BODY: f32 = 16.0;

pub const RADIUS: f32 = 14.0;
pub const OUTLINE: f32 = 2.5;
pub const CONTROL_HEIGHT: f32 = 44.0;
pub const KEY_DEPTH: f32 = 3.0;
pub const QR_MODULE: f32 = 4.0;

pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 20.0;
pub const SPACE_XL: f32 = 28.0;

pub const PRESS_TIME: f32 = 0.09;
pub const FADE_TIME: f32 = 0.14;
pub const SCREEN_FADE_TIME: f32 = 0.22;

pub fn apply(ctx: &Context) {
    ctx.set_fonts(fonts());
    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = tint(ACCENT, 0.35);
    visuals.text_cursor.stroke = Stroke::new(OUTLINE, ACCENT);
    ctx.set_theme(Theme::Dark);
    ctx.set_visuals_of(Theme::Dark, visuals);
    ctx.all_styles_mut(|style| {
        style.text_styles.extend([
            (TextStyle::Body, FontId::proportional(BODY)),
            (TextStyle::Button, FontId::proportional(BODY)),
            (
                TextStyle::Heading,
                FontId::new(HEADLINE, FontFamily::Name(BLACK.into())),
            ),
        ]);
        style.spacing.item_spacing = vec2(SPACE_MD, 0.0);
    });
}

pub fn tint(color: Color32, amount: f32) -> Color32 {
    BACKGROUND.lerp_to_gamma(color, amount)
}

pub fn key_edge(face: Color32) -> Color32 {
    face.lerp_to_gamma(Color32::BLACK, 0.35)
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    for (name, data, family) in [
        (
            BOLD,
            include_bytes!("../fonts/ZenMaruGothic-Bold.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            BLACK,
            include_bytes!("../fonts/ZenMaruGothic-Black.ttf").as_slice(),
            FontFamily::Name(BLACK.into()),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(data).into());
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.into());
    }
    fonts
}
