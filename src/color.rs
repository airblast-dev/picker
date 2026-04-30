// color.rs — color types and conversions module

use crate::settings::CopyFormat;
use palette::{FromColor, Hsl, Hsv, IntoColor, Lab, Oklch, Srgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ColorSpace {
    Rgb,
    Hsl,
    Hsv,
    Oklch,
    Lab,
    Cmyk,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppColor {
    inner: Srgb<f32>,
}

impl Default for AppColor {
    fn default() -> Self {
        Self {
            inner: Srgb::new(0.0, 0.0, 0.0),
        }
    }
}

fn sanitize(v: f32) -> f32 {
    if v.is_nan() { 0.0 } else { v }
}

fn normalize_hue(h: f32) -> f32 {
    if h.is_nan() { 0.0 } else { h.rem_euclid(360.0) }
}

#[allow(clippy::wrong_self_convention)]
impl AppColor {
    fn clamp_inner(inner: Srgb<f32>) -> Srgb<f32> {
        Srgb::new(
            sanitize(inner.red).clamp(0.0, 1.0),
            sanitize(inner.green).clamp(0.0, 1.0),
            sanitize(inner.blue).clamp(0.0, 1.0),
        )
    }

    // ── From RGB ──────────────────────────────────────────────────────

    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            inner: Srgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0),
        }
    }

    pub fn from_rgb_f32(r: f32, g: f32, b: f32) -> Self {
        Self {
            inner: Srgb::new(
                sanitize(r).clamp(0.0, 1.0),
                sanitize(g).clamp(0.0, 1.0),
                sanitize(b).clamp(0.0, 1.0),
            ),
        }
    }

    // ── To RGB ────────────────────────────────────────────────────────

    pub fn to_rgb_u8(&self) -> (u8, u8, u8) {
        let (r, g, b) = self.to_rgb_f32();
        (
            (r * 255.0).round().clamp(0.0, 255.0) as u8,
            (g * 255.0).round().clamp(0.0, 255.0) as u8,
            (b * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    }

    pub fn to_rgb_f32(&self) -> (f32, f32, f32) {
        (self.inner.red, self.inner.green, self.inner.blue)
    }

    // ── From / To HSL (Hue 0-360, Sat/Light 0-100) ───────────────────

    pub fn from_hsl(h: f32, s: f32, l: f32) -> Self {
        let hsl = Hsl::new(h, (s / 100.0).clamp(0.0, 1.0), (l / 100.0).clamp(0.0, 1.0));
        Self {
            inner: Self::clamp_inner(Srgb::from_color(hsl)),
        }
    }

    pub fn to_hsl(&self) -> (f32, f32, f32) {
        let hsl: Hsl = self.inner.into_color();
        let h = hsl.hue.into_inner();
        let s = hsl.saturation * 100.0;
        let l = hsl.lightness * 100.0;
        (normalize_hue(h), s, l)
    }

    // ── From / To HSV (Hue 0-360, Sat/Value 0-100) ───────────────────

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let hsv = Hsv::new(h, (s / 100.0).clamp(0.0, 1.0), (v / 100.0).clamp(0.0, 1.0));
        Self {
            inner: Self::clamp_inner(Srgb::from_color(hsv)),
        }
    }

    pub fn to_hsv(&self) -> (f32, f32, f32) {
        let hsv: Hsv = self.inner.into_color();
        let h = hsv.hue.into_inner();
        let s = hsv.saturation * 100.0;
        let v = hsv.value * 100.0;
        (normalize_hue(h), s, v)
    }

    // ── From / To OKLCH (L 0-1, C 0-0.4, H 0-360) ───────────────────

    pub fn from_oklch(l: f32, c: f32, h: f32) -> Self {
        let oklch = Oklch::new(l.clamp(0.0, 1.0), c.clamp(0.0, 0.4), h);
        Self {
            inner: Self::clamp_inner(Srgb::from_color(oklch)),
        }
    }

    pub fn to_oklch(&self) -> (f32, f32, f32) {
        let oklch: Oklch = self.inner.into_color();
        let l = oklch.l;
        let c = oklch.chroma;
        let h = oklch.hue.into_inner();
        (l, c, normalize_hue(h))
    }

    // ── From / To LAB (L ~0-100, a/b vary) ────────────────────────────

    pub fn from_lab(l: f32, a: f32, b: f32) -> Self {
        let lab = Lab::new(l, a, b);
        Self {
            inner: Self::clamp_inner(Srgb::from_color(lab)),
        }
    }

    pub fn to_lab(&self) -> (f32, f32, f32) {
        let lab: Lab = self.inner.into_color();
        (lab.l, lab.a, lab.b)
    }

    // ── From / To CMYK (all 0-100) ────────────────────────────────────

    pub fn from_cmyk(c: f32, m: f32, y: f32, k: f32) -> Self {
        let c = (c / 100.0).clamp(0.0, 1.0);
        let m = (m / 100.0).clamp(0.0, 1.0);
        let y = (y / 100.0).clamp(0.0, 1.0);
        let k = (k / 100.0).clamp(0.0, 1.0);
        let r = (1.0 - c) * (1.0 - k);
        let g = (1.0 - m) * (1.0 - k);
        let b = (1.0 - y) * (1.0 - k);
        Self::from_rgb_f32(r, g, b)
    }

    pub fn to_cmyk(&self) -> (f32, f32, f32, f32) {
        let (r, g, b) = self.to_rgb_f32();
        let k = 1.0 - r.max(g).max(b);
        if k >= 1.0 {
            return (0.0, 0.0, 0.0, 100.0);
        }
        let c = ((1.0 - r - k) / (1.0 - k)) * 100.0;
        let m = ((1.0 - g - k) / (1.0 - k)) * 100.0;
        let y = ((1.0 - b - k) / (1.0 - k)) * 100.0;
        (c, m, y, k * 100.0)
    }

    // ── Formatting ────────────────────────────────────────────────────

    pub fn to_hex(&self) -> String {
        let (r, g, b) = self.to_rgb_u8();
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

    pub fn to_hex_without_hash(&self) -> String {
        self.to_hex().trim_start_matches('#').to_string()
    }

    pub fn to_css_rgb(&self) -> String {
        let (r, g, b) = self.to_rgb_u8();
        format!("rgb({}, {}, {})", r, g, b)
    }

    pub fn to_css_hsl(&self) -> String {
        let (h, s, l) = self.to_hsl();
        format!("hsl({:.0}, {:.0}%, {:.0}%)", h, s, l)
    }

    pub fn to_css_oklch(&self) -> String {
        let (l, c, h) = self.to_oklch();
        format!("oklch({:.3} {:.3} {:.0})", l, c, h)
    }

    // ── Parsing ────────────────────────────────────────────────────────

    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self::from_rgb(r, g, b))
    }

    // ── Color harmony ──────────────────────────────────────────────────

    pub fn complementary(&self) -> Self {
        let (h, s, l) = self.to_hsl();
        Self::from_hsl((h + 180.0) % 360.0, s, l)
    }

    pub fn triadic(&self) -> [Self; 2] {
        let (h, s, l) = self.to_hsl();
        [
            Self::from_hsl((h + 120.0) % 360.0, s, l),
            Self::from_hsl((h + 240.0) % 360.0, s, l),
        ]
    }

    pub fn to_color32(&self) -> egui::Color32 {
        let (r, g, b) = self.to_rgb_u8();
        egui::Color32::from_rgb(r, g, b)
    }

    // ── Format dispatch ────────────────────────────────────────────────

    pub fn to_format(&self, fmt: CopyFormat) -> String {
        match fmt {
            CopyFormat::Hex => self.to_hex(),
            CopyFormat::CssRgb => self.to_css_rgb(),
            CopyFormat::CssHsl => self.to_css_hsl(),
            CopyFormat::Oklch => self.to_css_oklch(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    // ── sanitize / clamp_inner (tested via from_rgb_f32) ──────────────

    #[test]
    fn from_rgb_f32_nan_becomes_zero() {
        let c = AppColor::from_rgb_f32(f32::NAN, 0.5, 0.5);
        let (r, _, _) = c.to_rgb_f32();
        assert_relative_eq!(r, 0.0);
    }

    #[test]
    fn from_rgb_f32_clamps_high() {
        let c = AppColor::from_rgb_f32(2.0, 1.5, 0.5);
        let (r, g, b) = c.to_rgb_f32();
        assert_relative_eq!(r, 1.0);
        assert_relative_eq!(g, 1.0);
        assert_relative_eq!(b, 0.5);
    }

    #[test]
    fn from_rgb_f32_clamps_low() {
        let c = AppColor::from_rgb_f32(-0.5, 0.0, -1.0);
        let (r, g, b) = c.to_rgb_f32();
        assert_relative_eq!(r, 0.0);
        assert_relative_eq!(g, 0.0);
        assert_relative_eq!(b, 0.0);
    }

    // ── from_rgb / to_rgb_u8 / to_rgb_f32 round-trip ─────────────────

    #[test]
    fn rgb_round_trip() {
        let color = AppColor::from_rgb(255, 0, 128);
        let (r, g, b) = color.to_rgb_u8();
        assert_eq!((r, g, b), (255, 0, 128));
    }

    #[test]
    fn rgb_f32_round_trip() {
        let color = AppColor::from_rgb_f32(0.2, 0.4, 0.6);
        let (r, g, b) = color.to_rgb_f32();
        assert_relative_eq!(r, 0.2);
        assert_relative_eq!(g, 0.4);
        assert_relative_eq!(b, 0.6);
    }

    // ── from_hex / to_hex ─────────────────────────────────────────────

    #[test]
    fn hex_round_trip_uppercase() {
        let color = AppColor::from_hex("FF00AA").unwrap();
        assert_eq!(color.to_hex(), "#FF00AA");
    }

    #[test]
    fn hex_case_insensitive() {
        let color = AppColor::from_hex("ff00aa").unwrap();
        assert_eq!(color.to_hex(), "#FF00AA");
    }

    #[test]
    fn hex_with_hash() {
        let color = AppColor::from_hex("#FF00AA").unwrap();
        assert_eq!(color.to_hex(), "#FF00AA");
    }

    #[test]
    fn hex_rejects_invalid_chars() {
        assert!(AppColor::from_hex("GGG").is_none());
    }

    #[test]
    fn hex_rejects_too_short() {
        assert!(AppColor::from_hex("FFF").is_none());
    }

    #[test]
    fn hex_rejects_too_long() {
        assert!(AppColor::from_hex("FF00AAB").is_none());
    }

    // ── from_hsl / to_hsl ─────────────────────────────────────────────

    #[test]
    fn hsl_round_trip() {
        let color = AppColor::from_hsl(120.0, 50.0, 50.0);
        let (h, s, l) = color.to_hsl();
        assert_relative_eq!(h, 120.0, epsilon = 1.0);
        assert_relative_eq!(s, 50.0, epsilon = 1.0);
        assert_relative_eq!(l, 50.0, epsilon = 1.0);
    }

    #[test]
    fn hsl_achromatic_hue_is_zero() {
        let white = AppColor::from_rgb(255, 255, 255);
        let (h, s, _l) = white.to_hsl();
        assert_eq!(h, 0.0); // NaN normalised to 0.0
        assert_relative_eq!(s, 0.0, epsilon = 0.01);
    }

    #[test]
    fn hsl_black() {
        let black = AppColor::from_rgb(0, 0, 0);
        let (h, s, l) = black.to_hsl();
        assert_eq!(h, 0.0);
        assert_relative_eq!(s, 0.0, epsilon = 0.01);
        assert_relative_eq!(l, 0.0, epsilon = 0.01);
    }

    // ── from_hsv / to_hsv ─────────────────────────────────────────────

    #[test]
    fn hsv_round_trip() {
        let color = AppColor::from_hsv(240.0, 80.0, 90.0);
        let (h, s, v) = color.to_hsv();
        assert_relative_eq!(h, 240.0, epsilon = 1.0);
        assert_relative_eq!(s, 80.0, epsilon = 1.0);
        assert_relative_eq!(v, 90.0, epsilon = 1.0);
    }

    #[test]
    fn hsv_achromatic_hue_is_zero() {
        let white = AppColor::from_rgb(255, 255, 255);
        let (h, s, _v) = white.to_hsv();
        assert_eq!(h, 0.0);
        assert_relative_eq!(s, 0.0, epsilon = 0.01);
    }

    // ── from_oklch / to_oklch ─────────────────────────────────────────

    #[test]
    fn oklch_round_trip() {
        // Use a small chroma to avoid clamping losses during RGB conversion
        let color = AppColor::from_oklch(0.5, 0.1, 180.0);
        let (l, c, h) = color.to_oklch();
        assert_relative_eq!(l, 0.5, epsilon = 0.05);
        assert_relative_eq!(c, 0.1, epsilon = 0.05);
        assert_relative_eq!(h, 180.0, epsilon = 2.0);
    }

    #[test]
    fn oklch_achromatic_hue_is_finite() {
        let white = AppColor::from_rgb(255, 255, 255);
        let (l, c, h) = white.to_oklch();
        assert_relative_eq!(l, 1.0, epsilon = 0.01);
        assert_relative_eq!(c, 0.0, epsilon = 0.01);
        // For achromatic colors, hue may be NaN or a default value;
        // normalize_hue converts NaN to 0.0, but palette may return
        // a non-NaN value (e.g. 90.0). Either way it must be finite.
        assert!(h.is_finite(), "hue should be finite, got {h}");
    }

    #[test]
    fn oklch_clamps_l_and_c() {
        let color = AppColor::from_oklch(1.5, 0.6, 90.0);
        let (l, c, _h) = color.to_oklch();
        assert!(l <= 1.0, "L should be clamped to ≤ 1.0, got {l}");
        assert!(c <= 0.4, "C should be clamped to ≤ 0.4, got {c}");
    }

    // ── from_lab / to_lab ──────────────────────────────────────────────

    #[test]
    fn lab_round_trip() {
        let color = AppColor::from_lab(50.0, 30.0, -20.0);
        let (l, a, b) = color.to_lab();
        assert_relative_eq!(l, 50.0, epsilon = 2.0);
        assert_relative_eq!(a, 30.0, epsilon = 2.0);
        assert_relative_eq!(b, -20.0, epsilon = 2.0);
    }

    // ── from_cmyk / to_cmyk ────────────────────────────────────────────

    #[test]
    fn cmyk_pure_black() {
        let color = AppColor::from_cmyk(0.0, 0.0, 0.0, 100.0);
        let (r, g, b) = color.to_rgb_u8();
        assert_eq!((r, g, b), (0, 0, 0));
        let (c, _m, _y, k) = color.to_cmyk();
        assert_relative_eq!(k, 100.0, epsilon = 0.01);
        assert_relative_eq!(c, 0.0, epsilon = 0.01);
    }

    #[test]
    fn cmyk_round_trip() {
        // CMYK→RGB→CMYK is inherently lossy because the same RGB can map to
        // different CMYK values. Instead, verify that the RGB representation
        // is stable: CMYK→RGB→CMYK→RGB should produce the same RGB values.
        let color = AppColor::from_cmyk(50.0, 30.0, 20.0, 10.0);
        let (c, m, y, k) = color.to_cmyk();
        let color2 = AppColor::from_cmyk(c, m, y, k);
        let (r1, g1, b1) = color.to_rgb_u8();
        let (r2, g2, b2) = color2.to_rgb_u8();
        assert_eq!((r1, g1, b1), (r2, g2, b2));
    }

    // ── to_css_* ───────────────────────────────────────────────────────

    #[test]
    fn css_rgb_format() {
        let color = AppColor::from_rgb(255, 0, 128);
        assert_eq!(color.to_css_rgb(), "rgb(255, 0, 128)");
    }

    #[test]
    fn hex_format_matches_css() {
        let color = AppColor::from_rgb(255, 0, 128);
        assert_eq!(color.to_hex(), "#FF0080");
    }

    #[test]
    fn css_hsl_format() {
        let color = AppColor::from_hsl(120.0, 50.0, 50.0);
        let css = color.to_css_hsl();
        assert!(css.starts_with("hsl("));
    }

    #[test]
    fn css_oklch_format() {
        let color = AppColor::from_oklch(0.5, 0.15, 180.0);
        let css = color.to_css_oklch();
        assert!(css.starts_with("oklch("));
    }

    // ── to_hex_without_hash ────────────────────────────────────────────

    #[test]
    fn hex_without_hash() {
        let color = AppColor::from_rgb(255, 0, 128);
        assert_eq!(color.to_hex_without_hash(), "FF0080");
    }

    // ── to_format ──────────────────────────────────────────────────────

    #[test]
    fn to_format_hex() {
        let color = AppColor::from_rgb(255, 0, 128);
        assert_eq!(color.to_format(CopyFormat::Hex), color.to_hex());
    }

    #[test]
    fn to_format_css_rgb() {
        let color = AppColor::from_rgb(255, 0, 128);
        assert_eq!(color.to_format(CopyFormat::CssRgb), color.to_css_rgb());
    }

    #[test]
    fn to_format_css_hsl() {
        let color = AppColor::from_hsl(120.0, 50.0, 50.0);
        assert_eq!(color.to_format(CopyFormat::CssHsl), color.to_css_hsl());
    }

    #[test]
    fn to_format_oklch() {
        let color = AppColor::from_oklch(0.5, 0.15, 180.0);
        assert_eq!(color.to_format(CopyFormat::Oklch), color.to_css_oklch());
    }
}
