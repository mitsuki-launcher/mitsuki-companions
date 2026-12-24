use eframe::egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
    TextStyle, Theme, Visuals,
};

const FONT: &str = "Zen Maru Gothic";

pub const BACKGROUND: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub const TEXT: Color32 = Color32::from_rgb(0xc5, 0xc6, 0xc6);
pub const ACCENT: Color32 = Color32::from_rgb(0xbd, 0xc2, 0xff);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0x1d, 0x26, 0x78);
pub const ERROR: Color32 = Color32::from_rgb(0xef, 0x53, 0x50);

pub const HEADLINE: f32 = 22.0;
pub const BODY: f32 = 16.0;

pub const RADIUS: u8 = 12;
pub const CONTROL_HEIGHT: f32 = 40.0;
pub const QR_MODULE: f32 = 4.0;

pub const SPACE_SM: f32 = 8.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;

pub fn apply(ctx: &Context) {
    ctx.set_fonts(fonts());
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BACKGROUND;
    visuals.override_text_color = Some(TEXT);
    let widgets = &mut visuals.widgets;
    for (state, opacity) in [
        (&mut widgets.inactive, 0.06),
        (&mut widgets.hovered, 0.12),
        (&mut widgets.active, 0.17),
    ] {
        state.weak_bg_fill = TEXT.gamma_multiply(opacity);
        state.bg_stroke = Stroke::NONE;
        state.corner_radius = CornerRadius::same(RADIUS);
        state.expansion = 0.0;
    }
    ctx.set_theme(Theme::Dark);
    ctx.set_visuals_of(Theme::Dark, visuals);
    ctx.all_styles_mut(|style| {
        for role in [TextStyle::Body, TextStyle::Button] {
            style.text_styles.insert(role, FontId::proportional(BODY));
        }
        style.spacing.item_spacing = [SPACE_SM; 2].into();
    });
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let data = FontData::from_static(include_bytes!("../fonts/ZenMaruGothic-Medium.ttf"));
    fonts.font_data.insert(FONT.into(), data.into());
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, FONT.into());
    fonts
}
