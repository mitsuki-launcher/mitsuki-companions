use anyhow::Result;
use eframe::egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};
use qrcode::QrCode;

const QUIET_ZONE: usize = 4;

pub fn texture(ctx: &Context, link: &str) -> Result<TextureHandle> {
    let code = QrCode::new(link)?;
    let side = code.width() + 2 * QUIET_ZONE;
    let mut image = ColorImage::filled([side; 2], Color32::WHITE);
    for (index, module) in code.to_colors().into_iter().enumerate() {
        let (x, y) = (index % code.width(), index / code.width());
        image[(x + QUIET_ZONE, y + QUIET_ZONE)] = module.select(Color32::BLACK, Color32::WHITE);
    }
    Ok(ctx.load_texture("qr", image, TextureOptions::NEAREST))
}
