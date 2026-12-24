use eframe::egui::{
    Align2, Button, Image, Key, Label, RichText, TextEdit, TextureHandle, Ui, vec2,
};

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

pub fn text_field(ui: &mut Ui, value: &mut String) -> bool {
    let size = vec2(ui.available_width(), theme::CONTROL_HEIGHT);
    let field = TextEdit::singleline(value).align(Align2::CENTER_CENTER);
    let response = ui.add_sized(size, field);
    let submitted = response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if ui.memory(|memory| memory.focused().is_none()) {
        response.request_focus();
    }
    submitted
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
