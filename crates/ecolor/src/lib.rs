//! Color conversions and types.
//!
//! This crate is built for the wants and needs of [`egui`](https://github.com/emilk/egui/).
//!
//! If you want an actual _good_ color crate, use [`color`](https://crates.io/crates/color) instead.
//!
//! If you want a compact color representation, use [`Color32`].
//! If you want to manipulate RGBA colors in linear space use [`Rgba`].
//! If you want to manipulate colors in a way closer to how humans think about colors, use [`HsvaGamma`].
//!
//! ## Conventions
//! The word "gamma" or "srgb" is used to refer to values in the non-linear space defined by
//! [the sRGB transfer function](https://en.wikipedia.org/wiki/SRGB).
//! We use `u8` for anything in the "gamma" space.
//!
//! We use `f32` in 0-1 range for anything in the linear space.
//!
//! ## Feature flags
#![cfg_attr(feature = "document-features", doc = document_features::document_features!())]
//!

#![expect(clippy::wrong_self_convention)]
#![warn(clippy::std_instead_of_alloc)]

#[cfg(feature = "cint")]
mod cint_impl;

mod color32;
pub use color32::*;

mod hsva_gamma;
pub use hsva_gamma::*;

mod hsva;
pub use hsva::*;

#[cfg(feature = "color-hex")]
mod hex_color_macro;
#[cfg(feature = "color-hex")]
#[doc(hidden)]
pub use color_hex;

mod rgba;
pub use rgba::*;

mod hex_color_runtime;
pub use hex_color_runtime::*;

// ----------------------------------------------------------------------------
// Color conversion:

impl From<Color32> for Rgba {
    fn from(srgba: Color32) -> Self {
        let [r, g, b, a] = srgba.to_array();
        if a == 0 {
            // Additive, or completely transparent
            Self([
                linear_f32_from_gamma_u8(r),
                linear_f32_from_gamma_u8(g),
                linear_f32_from_gamma_u8(b),
                0.0,
            ])
        } else if a == 255 {
            // Opaque
            Self([
                linear_f32_from_gamma_u8(r),
                linear_f32_from_gamma_u8(g),
                linear_f32_from_gamma_u8(b),
                1.0,
            ])
        } else {
            let a = linear_f32_from_linear_u8(a);
            Self([
                linear_from_gamma(r as f32 / (255.0 * a)) * a,
                linear_from_gamma(g as f32 / (255.0 * a)) * a,
                linear_from_gamma(b as f32 / (255.0 * a)) * a,
                a,
            ])
        }
    }
}

impl From<Rgba> for Color32 {
    fn from(rgba: Rgba) -> Self {
        let [r, g, b, a] = rgba.to_array();
        if a == 0.0 {
            // Additive, or completely transparent
            Self([
                gamma_u8_from_linear_f32(r),
                gamma_u8_from_linear_f32(g),
                gamma_u8_from_linear_f32(b),
                0,
            ])
        } else {
            Self([
                fast_round(gamma_u8_from_linear_f32(r / a) as f32 * a),
                fast_round(gamma_u8_from_linear_f32(g / a) as f32 * a),
                fast_round(gamma_u8_from_linear_f32(b / a) as f32 * a),
                linear_u8_from_linear_f32(a),
            ])
        }
    }
}

/// Precomputed IEC 61966-2-1 sRGB gamma `[0, 255]` -> linear `[0, 1]` lookup table.
///
/// Each entry is the IEEE-754 binary32 nearest rounding (<= 0.5 ULP) of:
/// - `s / 3294.6` for `s <= 10`
/// - `((s + 14.025) / 269.025)^2.4` for `s > 10`
///
/// Verified against `f64` evaluation by `test_linear_f32_from_gamma_u8_lut`.
static LINEAR_F32_FROM_GAMMA_U8: [f32; 256] = [
    f32::from_bits(0x00000000),
    f32::from_bits(0x399F22B4),
    f32::from_bits(0x3A1F22B4),
    f32::from_bits(0x3A6EB40E),
    f32::from_bits(0x3A9F22B4),
    f32::from_bits(0x3AC6EB61),
    f32::from_bits(0x3AEEB40E),
    f32::from_bits(0x3B0B3E5D),
    f32::from_bits(0x3B1F22B4),
    f32::from_bits(0x3B33070A),
    f32::from_bits(0x3B46EB61),
    f32::from_bits(0x3B5B518E),
    f32::from_bits(0x3B70F18F),
    f32::from_bits(0x3B83E1C6),
    f32::from_bits(0x3B8FE616),
    f32::from_bits(0x3B9C87FD),
    f32::from_bits(0x3BA9C9B6),
    f32::from_bits(0x3BB7AD6F),
    f32::from_bits(0x3BC6354A),
    f32::from_bits(0x3BD56360),
    f32::from_bits(0x3BE539C1),
    f32::from_bits(0x3BF5BA71),
    f32::from_bits(0x3C0373B6),
    f32::from_bits(0x3C0C6153),
    f32::from_bits(0x3C15A705),
    f32::from_bits(0x3C1F45BE),
    f32::from_bits(0x3C293E6B),
    f32::from_bits(0x3C3391F7),
    f32::from_bits(0x3C3E4149),
    f32::from_bits(0x3C494D44),
    f32::from_bits(0x3C54B6C9),
    f32::from_bits(0x3C607EB4),
    f32::from_bits(0x3C6CA5DF),
    f32::from_bits(0x3C792D22),
    f32::from_bits(0x3C830AA9),
    f32::from_bits(0x3C89AF9F),
    f32::from_bits(0x3C9085DC),
    f32::from_bits(0x3C978DC6),
    f32::from_bits(0x3C9EC7C2),
    f32::from_bits(0x3CA63433),
    f32::from_bits(0x3CADD37D),
    f32::from_bits(0x3CB5A602),
    f32::from_bits(0x3CBDAC21),
    f32::from_bits(0x3CC5E63A),
    f32::from_bits(0x3CCE54AC),
    f32::from_bits(0x3CD6F7D5),
    f32::from_bits(0x3CDFD010),
    f32::from_bits(0x3CE8DDBA),
    f32::from_bits(0x3CF2212D),
    f32::from_bits(0x3CFB9AC3),
    f32::from_bits(0x3D02A56A),
    f32::from_bits(0x3D0798DD),
    f32::from_bits(0x3D0CA7E6),
    f32::from_bits(0x3D11D2AF),
    f32::from_bits(0x3D171964),
    f32::from_bits(0x3D1C7C30),
    f32::from_bits(0x3D21FB3C),
    f32::from_bits(0x3D2796B2),
    f32::from_bits(0x3D2D4EBB),
    f32::from_bits(0x3D332381),
    f32::from_bits(0x3D39152B),
    f32::from_bits(0x3D3F23E4),
    f32::from_bits(0x3D454FD2),
    f32::from_bits(0x3D4B991D),
    f32::from_bits(0x3D51FFEC),
    f32::from_bits(0x3D588468),
    f32::from_bits(0x3D5F26B6),
    f32::from_bits(0x3D65E6FD),
    f32::from_bits(0x3D6CC563),
    f32::from_bits(0x3D73C20E),
    f32::from_bits(0x3D7ADD24),
    f32::from_bits(0x3D810B65),
    f32::from_bits(0x3D84B793),
    f32::from_bits(0x3D88732E),
    f32::from_bits(0x3D8C3E48),
    f32::from_bits(0x3D9018F4),
    f32::from_bits(0x3D940344),
    f32::from_bits(0x3D97FD49),
    f32::from_bits(0x3D9C0715),
    f32::from_bits(0x3DA020BA),
    f32::from_bits(0x3DA44A4A),
    f32::from_bits(0x3DA883D6),
    f32::from_bits(0x3DACCD6F),
    f32::from_bits(0x3DB12727),
    f32::from_bits(0x3DB5910F),
    f32::from_bits(0x3DBA0B38),
    f32::from_bits(0x3DBE95B3),
    f32::from_bits(0x3DC33090),
    f32::from_bits(0x3DC7DBE0),
    f32::from_bits(0x3DCC97B4),
    f32::from_bits(0x3DD1641D),
    f32::from_bits(0x3DD6412B),
    f32::from_bits(0x3DDB2EEE),
    f32::from_bits(0x3DE02D76),
    f32::from_bits(0x3DE53CD4),
    f32::from_bits(0x3DEA5D18),
    f32::from_bits(0x3DEF8E51),
    f32::from_bits(0x3DF4D090),
    f32::from_bits(0x3DFA23E5),
    f32::from_bits(0x3DFF885E),
    f32::from_bits(0x3E027F06),
    f32::from_bits(0x3E05427F),
    f32::from_bits(0x3E080EA2),
    f32::from_bits(0x3E0AE377),
    f32::from_bits(0x3E0DC104),
    f32::from_bits(0x3E10A753),
    f32::from_bits(0x3E13966A),
    f32::from_bits(0x3E168E51),
    f32::from_bits(0x3E198F0F),
    f32::from_bits(0x3E1C98AC),
    f32::from_bits(0x3E1FAB30),
    f32::from_bits(0x3E22C6A1),
    f32::from_bits(0x3E25EB07),
    f32::from_bits(0x3E29186A),
    f32::from_bits(0x3E2C4ED0),
    f32::from_bits(0x3E2F8E42),
    f32::from_bits(0x3E32D6C5),
    f32::from_bits(0x3E362862),
    f32::from_bits(0x3E39831F),
    f32::from_bits(0x3E3CE703),
    f32::from_bits(0x3E405417),
    f32::from_bits(0x3E43CA60),
    f32::from_bits(0x3E4749E6),
    f32::from_bits(0x3E4AD2AF),
    f32::from_bits(0x3E4E64C3),
    f32::from_bits(0x3E520029),
    f32::from_bits(0x3E55A4E7),
    f32::from_bits(0x3E595305),
    f32::from_bits(0x3E5D0A89),
    f32::from_bits(0x3E60CB7A),
    f32::from_bits(0x3E6495DF),
    f32::from_bits(0x3E6869BE),
    f32::from_bits(0x3E6C471F),
    f32::from_bits(0x3E702E07),
    f32::from_bits(0x3E741E7E),
    f32::from_bits(0x3E78188B),
    f32::from_bits(0x3E7C1C33),
    f32::from_bits(0x3E8014BF),
    f32::from_bits(0x3E822039),
    f32::from_bits(0x3E84308B),
    f32::from_bits(0x3E8645B8),
    f32::from_bits(0x3E885FC3),
    f32::from_bits(0x3E8A7EB0),
    f32::from_bits(0x3E8CA281),
    f32::from_bits(0x3E8ECB3B),
    f32::from_bits(0x3E90F8DF),
    f32::from_bits(0x3E932B72),
    f32::from_bits(0x3E9562F6),
    f32::from_bits(0x3E979F6F),
    f32::from_bits(0x3E99E0E0),
    f32::from_bits(0x3E9C274C),
    f32::from_bits(0x3E9E72B6),
    f32::from_bits(0x3EA0C321),
    f32::from_bits(0x3EA31890),
    f32::from_bits(0x3EA57307),
    f32::from_bits(0x3EA7D288),
    f32::from_bits(0x3EAA3716),
    f32::from_bits(0x3EACA0B6),
    f32::from_bits(0x3EAF0F68),
    f32::from_bits(0x3EB18332),
    f32::from_bits(0x3EB3FC15),
    f32::from_bits(0x3EB67A14),
    f32::from_bits(0x3EB8FD34),
    f32::from_bits(0x3EBB8576),
    f32::from_bits(0x3EBE12DE),
    f32::from_bits(0x3EC0A56E),
    f32::from_bits(0x3EC33D2A),
    f32::from_bits(0x3EC5DA14),
    f32::from_bits(0x3EC87C30),
    f32::from_bits(0x3ECB2380),
    f32::from_bits(0x3ECDD008),
    f32::from_bits(0x3ED081CA),
    f32::from_bits(0x3ED338C9),
    f32::from_bits(0x3ED5F508),
    f32::from_bits(0x3ED8B68A),
    f32::from_bits(0x3EDB7D52),
    f32::from_bits(0x3EDE4963),
    f32::from_bits(0x3EE11ABF),
    f32::from_bits(0x3EE3F169),
    f32::from_bits(0x3EE6CD65),
    f32::from_bits(0x3EE9AEB5),
    f32::from_bits(0x3EEC955B),
    f32::from_bits(0x3EEF815C),
    f32::from_bits(0x3EF272B8),
    f32::from_bits(0x3EF56974),
    f32::from_bits(0x3EF86593),
    f32::from_bits(0x3EFB6716),
    f32::from_bits(0x3EFE6E00),
    f32::from_bits(0x3F00BD2B),
    f32::from_bits(0x3F02460C),
    f32::from_bits(0x3F03D1A5),
    f32::from_bits(0x3F055FF7),
    f32::from_bits(0x3F06F104),
    f32::from_bits(0x3F0884CD),
    f32::from_bits(0x3F0A1B54),
    f32::from_bits(0x3F0BB499),
    f32::from_bits(0x3F0D509F),
    f32::from_bits(0x3F0EEF65),
    f32::from_bits(0x3F1090EF),
    f32::from_bits(0x3F12353D),
    f32::from_bits(0x3F13DC50),
    f32::from_bits(0x3F15862A),
    f32::from_bits(0x3F1732CC),
    f32::from_bits(0x3F18E237),
    f32::from_bits(0x3F1A946E),
    f32::from_bits(0x3F1C4970),
    f32::from_bits(0x3F1E0140),
    f32::from_bits(0x3F1FBBDE),
    f32::from_bits(0x3F21794D),
    f32::from_bits(0x3F23398C),
    f32::from_bits(0x3F24FC9F),
    f32::from_bits(0x3F26C285),
    f32::from_bits(0x3F288B41),
    f32::from_bits(0x3F2A56D2),
    f32::from_bits(0x3F2C253C),
    f32::from_bits(0x3F2DF67F),
    f32::from_bits(0x3F2FCA9C),
    f32::from_bits(0x3F31A194),
    f32::from_bits(0x3F337B6A),
    f32::from_bits(0x3F35581D),
    f32::from_bits(0x3F3737B0),
    f32::from_bits(0x3F391A24),
    f32::from_bits(0x3F3AFF7A),
    f32::from_bits(0x3F3CE7B2),
    f32::from_bits(0x3F3ED2CF),
    f32::from_bits(0x3F40C0D2),
    f32::from_bits(0x3F42B1BC),
    f32::from_bits(0x3F44A58E),
    f32::from_bits(0x3F469C49),
    f32::from_bits(0x3F4895EF),
    f32::from_bits(0x3F4A9280),
    f32::from_bits(0x3F4C91FF),
    f32::from_bits(0x3F4E946C),
    f32::from_bits(0x3F5099C9),
    f32::from_bits(0x3F52A216),
    f32::from_bits(0x3F54AD56),
    f32::from_bits(0x3F56BB88),
    f32::from_bits(0x3F58CCAF),
    f32::from_bits(0x3F5AE0CC),
    f32::from_bits(0x3F5CF7DF),
    f32::from_bits(0x3F5F11EA),
    f32::from_bits(0x3F612EEF),
    f32::from_bits(0x3F634EEE),
    f32::from_bits(0x3F6571E9),
    f32::from_bits(0x3F6797E0),
    f32::from_bits(0x3F69C0D5),
    f32::from_bits(0x3F6BECCA),
    f32::from_bits(0x3F6E1BBF),
    f32::from_bits(0x3F704DB5),
    f32::from_bits(0x3F7282AE),
    f32::from_bits(0x3F74BAAB),
    f32::from_bits(0x3F76F5AE),
    f32::from_bits(0x3F7933B6),
    f32::from_bits(0x3F7B74C6),
    f32::from_bits(0x3F7DB8DE),
    f32::from_bits(0x3F800000),
];

/// gamma [0, 255] -> linear [0, 1].
pub fn linear_f32_from_gamma_u8(s: u8) -> f32 {
    LINEAR_F32_FROM_GAMMA_U8[s as usize]
}

/// linear [0, 255] -> linear [0, 1].
/// Useful for alpha-channel.
#[inline(always)]
pub const fn linear_f32_from_linear_u8(a: u8) -> f32 {
    a as f32 / 255.0
}

/// linear [0, 1] -> gamma [0, 255] (clamped).
/// Values outside this range will be clamped to the range.
pub fn gamma_u8_from_linear_f32(l: f32) -> u8 {
    if l <= 0.0 {
        0
    } else if l <= 0.0031308 {
        fast_round(3294.6 * l)
    } else if l <= 1.0 {
        fast_round(269.025 * l.powf(1.0 / 2.4) - 14.025)
    } else {
        255
    }
}

/// linear [0, 1] -> linear [0, 255] (clamped).
/// Useful for alpha-channel.
#[inline(always)]
pub fn linear_u8_from_linear_f32(a: f32) -> u8 {
    fast_round(a * 255.0)
}

const fn fast_round(r: f32) -> u8 {
    (r + 0.5) as _ // rust does a saturating cast since 1.45
}

/// Compute val * (frac/255) with no floating point or divisions.
#[inline]
const fn mul_frac_round(val: u8, frac: u8) -> u8 {
    // Treat this as a simple fixed point calculation
    let p = (val as u16) * (frac as u16) + 128;
    ((p + (p >> 8)) >> 8) as u8
    // Logic split out a bit more.
    //let p = (val as u16) * (frac as u16) + 127; // + 127 to round or remove to truncate.
    //return ((p + 1 + (p >> 8)) >> 8) as u8;
}

#[test]
pub fn test_srgba_conversion() {
    for b in 0..=255 {
        let l = linear_f32_from_gamma_u8(b);
        assert!(0.0 <= l && l <= 1.0);
        assert_eq!(gamma_u8_from_linear_f32(l), b);
    }
}

#[test]
fn test_linear_f32_from_gamma_u8_lut() {
    assert_eq!(linear_f32_from_gamma_u8(0).to_bits(), 0.0_f32.to_bits());
    assert_eq!(linear_f32_from_gamma_u8(255).to_bits(), 1.0_f32.to_bits());

    let mut prev = -1.0_f32;
    for s in 0..=255u8 {
        let got = linear_f32_from_gamma_u8(s);
        let expected = if s <= 10 {
            (s as f64 / 3294.6) as f32
        } else {
            ((s as f64 + 14.025) / 269.025).powf(2.4) as f32
        };
        assert_eq!(
            got.to_bits(),
            expected.to_bits(),
            "LUT mismatch at s={s}: got {got} ({:#010X}), expected {expected} ({:#010X})",
            got.to_bits(),
            expected.to_bits()
        );
        assert!(prev < got, "LUT must be strictly increasing at s={s}");
        prev = got;

        let opaque = Color32::from_rgb(s, s.wrapping_add(85), s.wrapping_add(170));
        let rgba = Rgba::from(opaque);
        assert_eq!(
            rgba.to_array().map(f32::to_bits),
            [
                linear_f32_from_gamma_u8(opaque.r()).to_bits(),
                linear_f32_from_gamma_u8(opaque.g()).to_bits(),
                linear_f32_from_gamma_u8(opaque.b()).to_bits(),
                1.0_f32.to_bits(),
            ],
            "opaque Rgba::from(Color32) mismatch at s={s}"
        );
        assert_eq!(
            Color32::from(rgba),
            opaque,
            "opaque round-trip mismatch at s={s}"
        );
    }
}

/// gamma [0, 1] -> linear [0, 1] (not clamped).
/// Works for numbers outside this range (e.g. negative numbers).
pub fn linear_from_gamma(gamma: f32) -> f32 {
    if gamma < 0.0 {
        -linear_from_gamma(-gamma)
    } else if gamma <= 0.04045 {
        gamma / 12.92
    } else {
        ((gamma + 0.055) / 1.055).powf(2.4)
    }
}

/// linear [0, 1] -> gamma [0, 1] (not clamped).
/// Works for numbers outside this range (e.g. negative numbers).
pub fn gamma_from_linear(linear: f32) -> f32 {
    if linear < 0.0 {
        -gamma_from_linear(-linear)
    } else if linear <= 0.0031308 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

// ----------------------------------------------------------------------------

/// Cheap and ugly.
/// Made for graying out disabled `Ui`s.
pub fn tint_color_towards(color: Color32, target: Color32) -> Color32 {
    let [mut r, mut g, mut b, mut a] = color.to_array();

    if a == 0 {
        r /= 2;
        g /= 2;
        b /= 2;
    } else if a < 170 {
        // Cheapish and looks ok.
        // Works for e.g. grid stripes.
        let div = (2 * 255 / a as i32) as u8;
        r = r / 2 + target.r() / div;
        g = g / 2 + target.g() / div;
        b = b / 2 + target.b() / div;
        a /= 2;
    } else {
        r = r / 2 + target.r() / 2;
        g = g / 2 + target.g() / 2;
        b = b / 2 + target.b() / 2;
    }
    Color32::from_rgba_premultiplied(r, g, b, a)
}
