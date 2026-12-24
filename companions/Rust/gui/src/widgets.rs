use eframe::egui::{Button, Image, Label, RichText, TextureHandle, Ui, vec2};

use crate::theme;

pub fn button(ui: &mut Ui, text: &str) -> bool {
    full_width(ui, Button::new(text))
}

pub fn primary_button(ui: &mut Ui, text: &str) -> bool {
    let text = RichText::new(text).color(theme::ACCENT_TEXT);
    full_width(ui, Button::new(text).fill(theme::ACCENT))
}

pub fn headline(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(theme::HEADLINE));
}

pub fn paragraph(ui: &mut Ui, text: RichText) {
    ui.add(Label::new(text).wrap());
}

pub fn qr_code(ui: &mut Ui, code: &TextureHandle) {
    let image = Image::new(code)
        .fit_to_exact_size(code.resolution_vec2() * theme::QR_MODULE)
        .corner_radius(theme::RADIUS);
    ui.add(image);
}

fn full_width(ui: &mut Ui, button: Button) -> bool {
    let size = vec2(ui.available_width(), theme::CONTROL_HEIGHT);
    ui.vertical_centered(|ui| ui.add(button.min_size(size).truncate()))
        .inner
        .clicked()
}
