//! `cargo xtask logo`: every logo, app icon and tray icon, from the one cropped source picture
//! `docs/brand/sciencecraft-logo-source.png` (see docs/brand/README.md).

use std::io::Cursor;
use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{ImageFormat, RgbaImage, imageops::FilterType};

const SOURCE: &str = "docs/brand/sciencecraft-logo-source.png";
const APP_ID: &str = "nl.opensourcecad.sciencecraft-launcher";

/// Lightness (0–1) from which a pixel counts as the logo's white "S" in the menu-bar template.
const TEMPLATE_FROM: f32 = 0.55;
/// The ramp above [`TEMPLATE_FROM`] over which the template goes from clear to opaque.
const TEMPLATE_RAMP: f32 = 0.2;

pub fn run(args: &[&str]) -> Result<(), String> {
    if !args.is_empty() {
        return Err("usage: cargo xtask logo".into());
    }
    let root = crate::root();
    let source = image::open(root.join(SOURCE)).map_err(|e| format!("read {SOURCE}: {e}"))?.to_rgba8();
    if source.width() != source.height() {
        return Err(format!("{SOURCE} must be square, not {}x{}", source.width(), source.height()));
    }
    let png = |size: u32| encode(&resize(&source, size));
    let write = |path: &str, bytes: &[u8]| -> Result<(), String> {
        let path = root.join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
    };

    // The header and dialogs, the tray, and the launcher's own Nightly artwork.
    write("docs/brand/sciencecraft-mark-256.png", &png(256)?)?;
    write("docs/brand/sciencecraft-mark-64.png", &png(64)?)?;
    write("docs/brand/sciencecraft-mark-black-44.png", &encode(&template(&resize(&source, 44)))?)?;
    write("assets/nightly-icons/sciencecraft-launcher.png", &png(256)?)?;

    // The app icon: Linux theme sizes, a scalable SVG wrapping the 512 px picture, macOS, Windows.
    for size in [16, 24, 32, 48, 64, 128, 256, 512] {
        write(&format!("assets/app-icon/hicolor/{size}x{size}/apps/{APP_ID}.png"), &png(size)?)?;
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 512 512\" role=\"img\" aria-label=\"ScienceCraft\"><title>ScienceCraft</title><image width=\"512\" height=\"512\" xlink:href=\"data:image/png;base64,{}\"/></svg>\n",
        STANDARD.encode(png(512)?)
    );
    write("assets/app-icon/sciencecraft-launcher.svg", svg.as_bytes())?;
    write(&format!("assets/app-icon/hicolor/scalable/apps/{APP_ID}.svg"), svg.as_bytes())?;
    write("assets/app-icon/sciencecraft-launcher-1024.png", &png(1024)?)?;
    let ico = crate::ico::pack(&[16, 20, 24, 32, 40, 48, 64, 128, 256].map(png).into_iter().collect::<Result<Vec<_>, _>>()?)?;
    write("assets/app-icon/sciencecraft-launcher.ico", &ico)?;
    let icns = crate::icns::pack(&[16, 32, 64, 128, 256, 512, 1024].map(png).into_iter().collect::<Result<Vec<_>, _>>()?)?;
    write("assets/app-icon/sciencecraft-launcher.icns", &icns)?;
    println!("logo written from {}", Path::new(SOURCE).display());
    Ok(())
}

fn resize(source: &RgbaImage, size: u32) -> RgbaImage {
    image::imageops::resize(source, size, size, FilterType::Lanczos3)
}

fn encode(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    image.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// The macOS menu-bar template: the logo's light "S" in black on clear, which macOS recolours for
/// light and dark menu bars. The dark background and the thin guide lines drop out.
fn template(image: &RgbaImage) -> RgbaImage {
    let mut out = RgbaImage::new(image.width(), image.height());
    for (x, y, pixel) in image.enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        let light = (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0;
        let opacity = ((light - TEMPLATE_FROM) / TEMPLATE_RAMP).clamp(0.0, 1.0) * f32::from(a) / 255.0;
        out.put_pixel(x, y, image::Rgba([0, 0, 0, (opacity * 255.0).round() as u8]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The template keeps the light "S" and drops the dark background, whatever the picture.
    #[test]
    fn the_template_keeps_light_strokes_and_drops_the_background() {
        let mut image = RgbaImage::from_pixel(4, 1, image::Rgba([10, 14, 30, 255]));
        image.put_pixel(1, 0, image::Rgba([240, 240, 245, 255]));
        let out = template(&image);
        assert!(out.get_pixel(1, 0).0[3] > out.get_pixel(0, 0).0[3]);
        assert_eq!(out.get_pixel(0, 0).0[3], 0, "the dark background is clear");
        assert!(out.pixels().all(|p| p.0[..3] == [0, 0, 0]), "a template is black");
    }
}
