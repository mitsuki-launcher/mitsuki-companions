use eframe::egui::emath::easing::cubic_out;
use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Align2, Color32, CursorIcon, Frame, Id, Image, Key, Label, Margin, Rect, RichText, Sense,
    Stroke, StrokeKind, TextEdit, TextStyle, TextureHandle, Ui, Vec2, pos2, vec2,
};

use crate::theme::{self, PALETTE};

const DOTS: usize = 3;
const DOT_RADIUS: f32 = 5.0;
const DOT_STEP: f32 = 18.0;
const DOT_HOP: f32 = 8.0;
const DOT_SPEED: f32 = 5.0;
const DOT_DELAY: f32 = 0.7;

pub fn button(ui: &mut Ui, text: &str) -> bool {
    keycap(ui, text, theme::tint(PALETTE.accent, 0.15), PALETTE.accent)
}

pub fn primary_button(ui: &mut Ui, text: &str) -> bool {
    keycap(ui, text, PALETTE.accent, PALETTE.accent_text)
}

pub fn headline(ui: &mut Ui, text: &str) {
    ui.heading(text);
}

pub fn paragraph(ui: &mut Ui, text: impl Into<RichText>) {
    ui.add(Label::new(text.into()).wrap());
}

pub fn error(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(theme::tint(PALETTE.error, 0.14))
        .corner_radius(theme::RADIUS)
        .inner_margin(Margin::from(vec2(theme::SPACE_LG, theme::SPACE_MD)))
        .show(ui, |ui| {
            paragraph(ui, RichText::new(text).color(PALETTE.error));
        });
}

pub fn text_field(ui: &mut Ui, value: &mut String) -> bool {
    let (rect, _) = ui.allocate_exact_size(control_size(ui), Sense::hover());
    let id = ui.scope_id().with("field");
    let focus = fade(
        ui,
        id,
        ui.memory(|memory| memory.has_focus(id)),
        theme::FADE_TIME,
    );
    let face = key_face(rect, 0.0);
    let painter = ui.painter();
    painter.rect_filled(
        key_face(rect, 1.0),
        theme::RADIUS,
        theme::tint(PALETTE.text, 0.03),
    );
    painter.rect_filled(
        face,
        theme::RADIUS,
        theme::tint(PALETTE.text, 0.06 + 0.03 * focus),
    );
    outline(ui, face, focus);

    let inner = face.shrink2(vec2(theme::SPACE_MD, 0.0));
    let field = TextEdit::singleline(value)
        .id(id)
        .frame(Frame::NONE)
        .min_size(inner.size())
        .align(Align2::CENTER_CENTER);
    let response = ui.put(inner, field);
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

pub fn loading(ui: &mut Ui) {
    let size = vec2(
        DOT_STEP * (DOTS - 1) as f32 + 2.0 * DOT_RADIUS,
        DOT_HOP + 2.0 * DOT_RADIUS,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let time = ui.input(|input| input.time) as f32;
    for index in 0..DOTS {
        let index = index as f32;
        let hop = (time * DOT_SPEED - index * DOT_DELAY).sin().max(0.0);
        let center = pos2(
            rect.left() + DOT_RADIUS + index * DOT_STEP,
            rect.bottom() - DOT_RADIUS - hop * DOT_HOP,
        );
        let color = theme::tint(PALETTE.accent, 0.45 + 0.55 * hop);
        ui.painter().circle_filled(center, DOT_RADIUS, color);
    }
    ui.ctx().request_repaint();
}

fn keycap(ui: &mut Ui, text: &str, fill: Color32, content: Color32) -> bool {
    let (rect, response) = ui.allocate_exact_size(control_size(ui), Sense::click());
    let hover = fade(
        ui,
        response.id.with("hover"),
        response.hovered(),
        theme::FADE_TIME,
    );
    let press = fade(
        ui,
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        theme::PRESS_TIME,
    );
    let face = key_face(rect, press);
    let painter = ui.painter();
    painter.rect_filled(key_face(rect, 1.0), theme::RADIUS, theme::key_edge(fill));
    painter.rect_filled(
        face,
        theme::RADIUS,
        fill.lerp_to_gamma(content, 0.12 * hover),
    );
    outline(ui, face, f32::from(response.has_focus()));

    let font = TextStyle::Button.resolve(ui.style());
    let mut label = LayoutJob::simple_singleline(text.to_owned(), font, content);
    label.wrap = TextWrapping::truncate_at_width(face.width() - 2.0 * theme::SPACE_MD);
    let label = painter.layout_job(label);
    painter.galley(face.center() - label.size() / 2.0, label, content);
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn control_size(ui: &Ui) -> Vec2 {
    vec2(
        ui.available_width(),
        theme::CONTROL_HEIGHT + theme::KEY_DEPTH,
    )
}

fn key_face(rect: Rect, press: f32) -> Rect {
    let size = vec2(rect.width(), theme::CONTROL_HEIGHT);
    Rect::from_min_size(rect.min + vec2(0.0, press * theme::KEY_DEPTH), size)
}

fn outline(ui: &Ui, rect: Rect, opacity: f32) {
    let stroke = Stroke::new(theme::OUTLINE, PALETTE.accent.gamma_multiply(opacity));
    ui.painter()
        .rect_stroke(rect, theme::RADIUS, stroke, StrokeKind::Inside);
}

fn fade(ui: &Ui, id: Id, on: bool, time: f32) -> f32 {
    ui.ctx()
        .animate_bool_with_time_and_easing(id, on, time, cubic_out)
}
