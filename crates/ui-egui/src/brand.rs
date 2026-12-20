//! The header's ScienceCraft logo, in the style chosen in Settings > Appearance.
//!
//! The logo is one full-colour picture (`docs/brand/sciencecraft-mark-256.png`, written by
//! `cargo xtask logo`), so it is never tinted: the styles differ in the name beside it and in the
//! accent drawn around it. The name keeps the brand's colours whatever the theme: black or white,
//! whichever stands out on the header, and the logo's blue as the accent. A theme recolours the
//! header behind it, never the logo.

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, Rect, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

use crate::theme::Tokens;

/// How the ScienceCraft logo is drawn in the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogoStyle {
    /// The logo and the name in black or white.
    Wordmark,
    /// The logo and the name in the logo's blue.
    AccentWordmark,
    /// The logo alone.
    Mark,
    /// The logo alone, outlined in the logo's blue.
    AccentMark,
    /// The logo on a tile of the logo's blue.
    Tile,
    /// The logo and the name, with "Craft" in the logo's blue. Default, including unknown future styles.
    #[default]
    #[serde(other)]
    AccentA,
}

impl LogoStyle {
    pub const ALL: [Self; 6] = [Self::AccentA, Self::Wordmark, Self::AccentWordmark, Self::Mark, Self::AccentMark, Self::Tile];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wordmark => tl!("Logo and name"),
            Self::AccentA => tl!("Logo and name, accent Craft"),
            Self::AccentWordmark => tl!("Logo and accent name"),
            Self::Mark => tl!("Logo"),
            Self::AccentMark => tl!("Logo with accent outline"),
            Self::Tile => tl!("Logo on accent"),
        }
    }

    fn has_letters(self) -> bool {
        matches!(self, Self::Wordmark | Self::AccentA | Self::AccentWordmark)
    }
}

/// The brand's colours: the logo's blue (its blue square) as the accent, and the black and the
/// white the name is drawn in.
const BRAND_BLUE: Color32 = Color32::from_rgb(0x1f, 0x6f, 0xe5);
const BRAND_BLACK: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0c);
const BRAND_WHITE: Color32 = Color32::from_rgb(0xf2, 0xf1, 0xee);

/// Whether the white logo stands out more than the black one on `back`.
fn white_on(back: Color32) -> bool {
    let rgba = |c: Color32| craft_theme::Rgba(c.to_srgba_unmultiplied());
    craft_theme::contrast_ratio(rgba(BRAND_WHITE), rgba(back)) >= craft_theme::contrast_ratio(rgba(BRAND_BLACK), rgba(back))
}

/// The side of the logo's square, and the height of the logo with its name.
pub(crate) const MARK: f32 = 28.0;
/// The width of the logo with its name in the header, at [`MARK`] high.
const WITH_NAME_W: f32 = 150.0;
/// The share of the accent tile's side that the logo takes.
const TILE_MARK: f32 = 0.8;
/// The name's size and the gap before it, as shares of the logo's side.
const NAME_SIZE: f32 = 0.62;
const NAME_GAP: f32 = 0.3;

/// The room `style` takes. `compact` is the narrow header, where every style is the logo alone.
pub(crate) fn size(style: LogoStyle, compact: bool) -> Vec2 {
    if style.has_letters() && !compact { vec2(WITH_NAME_W, MARK) } else { Vec2::splat(MARK) }
}

/// Paints `style` into `rect`, which is [`size`] for the same `style` and `compact`, or that size
/// scaled (the Appearance previews): everything is sized from `rect`'s height.
pub(crate) fn paint(ui: &Ui, style: LogoStyle, compact: bool, rect: Rect, t: &Tokens) {
    let letters = style.has_letters() && !compact;
    let side = rect.height().min(rect.width());
    let mark = if letters {
        Rect::from_min_size(pos2(rect.left(), rect.center().y - side / 2.0), Vec2::splat(side))
    } else {
        Rect::from_center_size(rect.center(), Vec2::splat(side))
    };
    let radius = (side * 0.21).round();
    let painter = ui.painter();
    match style {
        LogoStyle::Tile => {
            painter.rect_filled(mark, radius, BRAND_BLUE);
            let inner = Rect::from_center_size(mark.center(), mark.size() * TILE_MARK);
            egui::Image::new(crate::icons::sciencecraft_mark()).corner_radius((radius * TILE_MARK).round()).paint_at(ui, inner);
        }
        _ => egui::Image::new(crate::icons::sciencecraft_mark()).corner_radius(radius).paint_at(ui, mark),
    }
    if style == LogoStyle::AccentMark {
        painter.rect_stroke(mark, radius, Stroke::new((side * 0.07).max(1.0), BRAND_BLUE), StrokeKind::Inside);
    }
    if !letters {
        return;
    }
    let mono = if white_on(t.top_bar) { BRAND_WHITE } else { BRAND_BLACK };
    let (science, craft) = match style {
        LogoStyle::AccentA => (mono, BRAND_BLUE),
        LogoStyle::AccentWordmark => (BRAND_BLUE, BRAND_BLUE),
        _ => (mono, mono),
    };
    let left = mark.right() + side * NAME_GAP;
    let room = (rect.right() - left).max(1.0);
    let family = egui::TextStyle::Heading.resolve(ui.style()).family;
    let name = |size: f32| {
        let mut job = LayoutJob::default();
        for (text, color) in [("Science", science), ("Craft", craft)] {
            job.append(text, 0.0, TextFormat { font_id: egui::FontId::new(size, family.clone()), color, ..Default::default() });
        }
        painter.layout_job(job)
    };
    // The name fits beside the logo: smaller in a narrow preview, never larger than NAME_SIZE.
    let mut galley = name(side * NAME_SIZE);
    if galley.size().x > room {
        galley = name(side * NAME_SIZE * room / galley.size().x);
    }
    painter.galley(pos2(left, rect.center().y - galley.size().y / 2.0), galley, mono);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mono logo is white on a dark header and black on a light one, whatever the theme.
    #[test]
    fn the_mono_logo_stands_out_on_the_header() {
        for palette in crate::theme::Palette::ALL {
            assert!(white_on(crate::theme::Tokens::of(palette, true).top_bar), "{palette:?} dark");
            assert!(!white_on(crate::theme::Tokens::of(palette, false).top_bar), "{palette:?} light");
        }
    }

    #[test]
    fn the_narrow_header_draws_every_style_as_a_square_no_wider_than_the_wordmark() {
        let wordmark = size(LogoStyle::Wordmark, false);
        for style in LogoStyle::ALL {
            let narrow = size(style, true);
            assert!((narrow.x - narrow.y).abs() < f32::EPSILON && narrow.x < wordmark.x, "{style:?}");
            assert!(size(style, false).x <= wordmark.x, "{style:?}");
        }
    }
}
