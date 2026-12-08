// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 LynxCut contributors

//! Colours in OKLCH - lightness, chroma, hue - and back to the sRGB the
//! screen takes. Equal steps of lightness look equal and a hue keeps its
//! look as chroma changes, which is why the accent and background sliders
//! are made in it. A colour the screen cannot show at that chroma is brought
//! in by lowering the chroma, never by changing its lightness or hue.

/// Lightness, chroma and hue (degrees) of an sRGB colour.
pub fn from_srgb(red: u8, green: u8, blue: u8) -> (f32, f32, f32) {
    let linear = |value: u8| {
        let v = f32::from(value) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(red), linear(green), linear(blue));
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let lightness = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    let chroma = a.hypot(b);
    let hue = if chroma < 1e-4 {
        0.0
    } else {
        b.atan2(a).to_degrees().rem_euclid(360.0)
    };
    (lightness, chroma, hue)
}

/// The linear sRGB of an OKLCH colour, not yet held to the screen's range.
fn linear_of(lightness: f32, chroma: f32, hue: f32) -> (f32, f32, f32) {
    let (sin, cos) = hue.to_radians().sin_cos();
    let (a, b) = (chroma * cos, chroma * sin);
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    (
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    )
}

fn in_gamut((r, g, b): (f32, f32, f32)) -> bool {
    let ok = |v: f32| (-0.000_5..=1.000_5).contains(&v);
    ok(r) && ok(g) && ok(b)
}

/// The sRGB bytes of an OKLCH colour, its chroma lowered until the screen
/// can show it.
pub fn to_srgb(lightness: f32, chroma: f32, hue: f32) -> [u8; 3] {
    let lightness = lightness.clamp(0.0, 1.0);
    let mut high = chroma.max(0.0);
    let mut low = 0.0_f32;
    let mut used = high;
    if !in_gamut(linear_of(lightness, high, hue)) {
        for _ in 0..24 {
            let middle = 0.5 * (low + high);
            if in_gamut(linear_of(lightness, middle, hue)) {
                low = middle;
            } else {
                high = middle;
            }
        }
        used = low;
    }
    let (r, g, b) = linear_of(lightness, used, hue);
    let encode = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        let v = if v <= 0.003_130_8 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round() as u8
    };
    [encode(r), encode(g), encode(b)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_goes_round_and_comes_back() {
        for (r, g, b) in [(200, 40, 40), (30, 120, 220), (240, 200, 20), (90, 90, 90)] {
            let (l, c, h) = from_srgb(r, g, b);
            let [r2, g2, b2] = to_srgb(l, c, h);
            assert!((i32::from(r) - i32::from(r2)).abs() <= 2, "{r} {r2}");
            assert!((i32::from(g) - i32::from(g2)).abs() <= 2, "{g} {g2}");
            assert!((i32::from(b) - i32::from(b2)).abs() <= 2, "{b} {b2}");
        }
    }

    #[test]
    fn white_is_light_one_and_has_no_chroma() {
        let (l, c, _) = from_srgb(255, 255, 255);
        assert!((l - 1.0).abs() < 0.01 && c < 0.01);
    }

    #[test]
    fn too_much_chroma_is_lowered_not_clipped_to_another_hue() {
        let [r, g, b] = to_srgb(0.5, 0.4, 150.0);
        let (_, _, hue) = from_srgb(r, g, b);
        assert!((hue - 150.0).abs() < 8.0, "hue stayed near 150, got {hue}");
    }
}
