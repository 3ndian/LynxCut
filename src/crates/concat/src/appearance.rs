// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! The colour settings that are made in OKLCH: the accent's three sliders
//! and the background's tint. The maths is in [`crate::oklch`]; this module
//! turns slider positions (each 0 to 1) into colours for the Theme global
//! and back.

use crate::oklch;
use crate::ui::Theme;
use slint::Color;

/// The ranges the accent's sliders sweep: lightness from darker than most
/// accents to nearly white, chroma up to what the screen can show, hue round
/// the circle.
const L_LOW: f32 = 0.30;
const L_SPAN: f32 = 0.65;
const C_MAX: f32 = 0.32;

/// The background looks on offer: tint hue (a fraction of the circle), tint
/// strength and depth. The first is the palette as designed.
pub const GROUNDS: [(f32, f32, f32); 6] = [
    (0.0, 0.0, 0.5),   // Graphite
    (0.0, 0.0, 0.95),  // Black
    (0.62, 0.55, 0.5), // Slate
    (0.09, 0.5, 0.5),  // Warm
    (0.40, 0.5, 0.5),  // Forest
    (0.82, 0.5, 0.5),  // Plum
];

/// The accent for three slider positions.
pub fn accent_of(lightness: f32, chroma: f32, hue: f32) -> Color {
    let l = L_LOW + L_SPAN * lightness.clamp(0.0, 1.0);
    let c = C_MAX * chroma.clamp(0.0, 1.0);
    let [r, g, b] = oklch::to_srgb(l, c, 360.0 * hue.clamp(0.0, 1.0));
    Color::from_rgb_u8(r, g, b)
}

/// The slider positions of a colour, and the words that say them.
pub fn sliders_of(colour: Color) -> (f32, f32, f32, String) {
    let (l, c, h) = oklch::from_srgb(colour.red(), colour.green(), colour.blue());
    let words = format!("L {l:.2}   C {c:.2}   H {h:.0}");
    (
        ((l - L_LOW) / L_SPAN).clamp(0.0, 1.0),
        (c / C_MAX).clamp(0.0, 1.0),
        (h / 360.0).clamp(0.0, 1.0),
        words,
    )
}

/// Points the three accent sliders at the accent that is on.
pub fn sync_accent(theme: &Theme<'_>) {
    let (l, c, h, words) = sliders_of(theme.get_accent());
    theme.set_ok_l(l);
    theme.set_ok_c(c);
    theme.set_ok_h(h);
    theme.set_ok_text(words.into());
}

/// Sets the background's tint, tint strength and depth on the Theme.
pub fn set_ground(theme: &Theme<'_>, hue: f32, tint: f32, depth: f32) {
    let hue = hue.clamp(0.0, 1.0);
    let [r, g, b] = oklch::to_srgb(0.55, 0.13, 360.0 * hue);
    theme.set_ground_hue(hue);
    theme.set_ground_tint(tint.clamp(0.0, 1.0));
    theme.set_ground_depth(depth.clamp(0.0, 1.0));
    theme.set_ground_colour(Color::from_rgb_u8(r, g, b));
}
