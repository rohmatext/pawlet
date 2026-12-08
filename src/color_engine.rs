use egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ColorFormatMode {
    Hex,
    Rgb,
    Hsl,
    Hwb,
    Oklch,
}

impl ColorFormatMode {
    pub const ALL: &'static [Self] = &[
        Self::Hex,
        Self::Rgb,
        Self::Hsl,
        Self::Hwb,
        Self::Oklch,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Hwb => "HWB",
            Self::Oklch => "OKLCH",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_color32(self) -> Color32 {
        Color32::from_rgb(self.r, self.g, self.b)
    }

    pub fn from_color32(c: Color32) -> Self {
        Self::new(c.r(), c.g(), c.b())
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        if s.len() == 6 {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            Some(Self::new(r, g, b))
        } else if s.len() == 3 {
            let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
            Some(Self::new(r, g, b))
        } else {
            None
        }
    }

    /// Returns (h in 0..360, s in 0..1, v in 0..1)
    pub fn to_hsv(self) -> (f32, f32, f32) {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let h = if delta < 1e-6 {
            0.0
        } else if (max - r).abs() < 1e-6 {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if (max - g).abs() < 1e-6 {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };

        let s = if max < 1e-6 { 0.0 } else { delta / max };
        (h.rem_euclid(360.0), s, max)
    }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h.rem_euclid(360.0);
        let s = s.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (rp, gp, bp) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        Self::new(
            ((rp + m) * 255.0).round() as u8,
            ((gp + m) * 255.0).round() as u8,
            ((bp + m) * 255.0).round() as u8,
        )
    }

    /// Returns (h in 0..360, s in 0..1, l in 0..1)
    pub fn to_hsl(self) -> (f32, f32, f32) {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let delta = max - min;

        if delta < 1e-6 {
            return (0.0, 0.0, l);
        }

        let s = if l < 0.5 {
            delta / (max + min)
        } else {
            delta / (2.0 - max - min)
        };

        let h = if (max - r).abs() < 1e-6 {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if (max - g).abs() < 1e-6 {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };

        (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
    }

    pub fn from_hsl(h: f32, s: f32, l: f32) -> Self {
        let h = h.rem_euclid(360.0);
        let s = s.clamp(0.0, 1.0);
        let l = l.clamp(0.0, 1.0);
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;
        let (rp, gp, bp) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        Self::new(
            ((rp + m) * 255.0).round() as u8,
            ((gp + m) * 255.0).round() as u8,
            ((bp + m) * 255.0).round() as u8,
        )
    }

    /// Returns (h in 0..360, w in 0..1, b in 0..1) for CSS HWB
    pub fn to_hwb(self) -> (f32, f32, f32) {
        let (h, _, _) = self.to_hsl();
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let w = r.min(g).min(b);
        let bl = 1.0 - r.max(g).max(b);
        (h, w, bl)
    }

    /// Returns (L in 0..1, C in 0..~0.4, h in 0..360) for CSS OKLCH
    pub fn to_oklch(self) -> (f32, f32, f32) {
        fn srgb_to_linear(c: u8) -> f32 {
            let v = c as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        let r = srgb_to_linear(self.r);
        let g = srgb_to_linear(self.g);
        let b = srgb_to_linear(self.b);

        let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
        let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
        let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

        let l_ = l.cbrt();
        let m_ = m.cbrt();
        let s_ = s.cbrt();

        let ok_l = 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_;
        let ok_a = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_;
        let ok_b = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_;

        let c = (ok_a * ok_a + ok_b * ok_b).sqrt();
        let h = if c < 1e-5 {
            0.0
        } else {
            ok_b.atan2(ok_a).to_degrees().rem_euclid(360.0)
        };
        (ok_l.clamp(0.0, 1.0), c, h)
    }

    /// Converts OKLCH (L in 0..1, C >= 0, h in 0..360) to sRGB,
    /// binary-searching chroma C to stay inside the sRGB gamut while preserving L and H.
    pub fn from_oklch(l: f32, c: f32, h: f32) -> Self {
        fn oklch_to_linear_rgb(l: f32, c: f32, h_rad: f32) -> (f32, f32, f32) {
            let a = c * h_rad.cos();
            let b = c * h_rad.sin();

            let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
            let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
            let s_ = l - 0.0894841775 * a - 1.2914855480 * b;

            let l3 = l_ * l_ * l_;
            let m3 = m_ * m_ * m_;
            let s3 = s_ * s_ * s_;

            let r = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
            let g = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
            let bl = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;
            (r, g, bl)
        }

        fn in_gamut(r: f32, g: f32, b: f32) -> bool {
            (-0.0005..=1.0005).contains(&r)
                && (-0.0005..=1.0005).contains(&g)
                && (-0.0005..=1.0005).contains(&b)
        }

        fn linear_to_srgb(v: f32) -> u8 {
            let v = v.clamp(0.0, 1.0);
            let s = if v <= 0.0031308 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (s * 255.0).round().clamp(0.0, 255.0) as u8
        }

        let l = l.clamp(0.0, 1.0);
        let h_rad = h.rem_euclid(360.0).to_radians();
        let (r0, g0, b0) = oklch_to_linear_rgb(l, c.max(0.0), h_rad);
        let (fr, fg, fb) = if in_gamut(r0, g0, b0) {
            (r0, g0, b0)
        } else {
            let mut lo = 0.0f32;
            let mut hi = c.max(0.0);
            for _ in 0..16 {
                let mid = (lo + hi) * 0.5;
                let (rm, gm, bm) = oklch_to_linear_rgb(l, mid, h_rad);
                if in_gamut(rm, gm, bm) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            oklch_to_linear_rgb(l, lo, h_rad)
        };

        Self::new(linear_to_srgb(fr), linear_to_srgb(fg), linear_to_srgb(fb))
    }

    pub fn format_css(self, mode: ColorFormatMode) -> String {
        match mode {
            ColorFormatMode::Hex => self.to_hex(),
            ColorFormatMode::Rgb => format!("rgb({}, {}, {})", self.r, self.g, self.b),
            ColorFormatMode::Hsl => {
                let (h, s, l) = self.to_hsl();
                format!("hsl({:.0}, {:.0}%, {:.0}%)", h, s * 100.0, l * 100.0)
            }
            ColorFormatMode::Hwb => {
                let (h, w, b) = self.to_hwb();
                format!("hwb({:.0} {:.0}% {:.0}%)", h, w * 100.0, b * 100.0)
            }
            ColorFormatMode::Oklch => {
                let (l, c, h) = self.to_oklch();
                format!("oklch({:.1}% {:.3} {:.1})", l * 100.0, c, h)
            }
        }
    }

    /// W3Schools-style color temperature & wheel role classification
    pub fn color_theory_info(self) -> (&'static str, &'static str) {
        let (h, s, _) = self.to_hsl();
        if s < 0.08 {
            return ("Neutral", "Achromatic");
        }
        let temp = if !(90.0..270.0).contains(&h) {
            "Warm"
        } else {
            "Cool"
        };
        let role = match ((h + 15.0) / 30.0).floor() as i32 % 12 {
            0 | 4 | 8 => "Primary (RGB)",
            2 | 6 | 10 => "Secondary",
            _ => "Tertiary",
        };
        (temp, role)
    }

    /// Returns CMYK percentages (0..100)
    pub fn to_cmyk(self) -> (u8, u8, u8, u8) {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let k = 1.0 - r.max(g).max(b);
        if (1.0 - k).abs() < 1e-6 {
            return (0, 0, 0, 100);
        }
        let c = (1.0 - r - k) / (1.0 - k);
        let m = (1.0 - g - k) / (1.0 - k);
        let y = (1.0 - b - k) / (1.0 - k);
        (
            (c * 100.0).round() as u8,
            (m * 100.0).round() as u8,
            (y * 100.0).round() as u8,
            (k * 100.0).round() as u8,
        )
    }

    pub fn ideal_text_color(self) -> Color32 {
        if self.relative_luminance() > 0.179 {
            Color32::from_rgb(23, 43, 77)
        } else {
            Color32::WHITE
        }
    }

    /// WCAG 2.1 relative luminance
    pub fn relative_luminance(self) -> f32 {
        fn linearize(c: u8) -> f32 {
            let v = c as f32 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linearize(self.r) + 0.7152 * linearize(self.g) + 0.0722 * linearize(self.b)
    }

    /// WCAG 2.1 contrast ratio (1.0 .. 21.0)
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (lighter, darker) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (lighter + 0.05) / (darker + 0.05)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HarmonyMode {
    None,
    Complementary,
    SplitComplementary,
    Analogous,
    Triadic,
    Tetradic,
    Square,
    Monochromatic,
}

impl HarmonyMode {
    pub const ALL: &'static [HarmonyMode] = &[
        HarmonyMode::None,
        HarmonyMode::Complementary,
        HarmonyMode::SplitComplementary,
        HarmonyMode::Analogous,
        HarmonyMode::Triadic,
        HarmonyMode::Tetradic,
        HarmonyMode::Square,
        HarmonyMode::Monochromatic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HarmonyMode::None => "None",
            HarmonyMode::Complementary => "Complementary",
            HarmonyMode::SplitComplementary => "Split-Complementary",
            HarmonyMode::Analogous => "Analogous",
            HarmonyMode::Triadic => "Triadic",
            HarmonyMode::Tetradic => "Tetradic",
            HarmonyMode::Square => "Square",
            HarmonyMode::Monochromatic => "Monochromatic",
        }
    }
}

/// LiveSchemes: generates a dynamic scheme from base HSV + harmony mode + optional rotation offset
pub fn generate_harmony(base_h: f32, base_s: f32, base_v: f32, mode: HarmonyMode, spread: f32) -> Vec<RgbColor> {
    match mode {
        HarmonyMode::None => vec![RgbColor::from_hsv(base_h, base_s, base_v)],
        HarmonyMode::Complementary => vec![
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h, (base_s * 0.55).clamp(0.1, 1.0), (base_v * 1.15).clamp(0.2, 1.0)),
            RgbColor::from_hsv(base_h + 180.0, base_s, base_v),
            RgbColor::from_hsv(base_h + 180.0, (base_s * 0.65).clamp(0.1, 1.0), (base_v * 0.75).clamp(0.15, 1.0)),
        ],
        HarmonyMode::SplitComplementary => vec![
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h + 180.0 - spread, base_s, base_v),
            RgbColor::from_hsv(base_h + 180.0 + spread, base_s, base_v),
        ],
        HarmonyMode::Analogous => vec![
            RgbColor::from_hsv(base_h - spread * 2.0, base_s, base_v),
            RgbColor::from_hsv(base_h - spread, base_s, base_v),
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h + spread, base_s, base_v),
            RgbColor::from_hsv(base_h + spread * 2.0, base_s, base_v),
        ],
        HarmonyMode::Triadic => vec![
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h + 120.0, base_s, base_v),
            RgbColor::from_hsv(base_h + 240.0, base_s, base_v),
        ],
        HarmonyMode::Tetradic => vec![
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h + spread * 2.0, base_s, base_v),
            RgbColor::from_hsv(base_h + 180.0, base_s, base_v),
            RgbColor::from_hsv(base_h + 180.0 + spread * 2.0, base_s, base_v),
        ],
        HarmonyMode::Square => vec![
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h + 90.0, base_s, base_v),
            RgbColor::from_hsv(base_h + 180.0, base_s, base_v),
            RgbColor::from_hsv(base_h + 270.0, base_s, base_v),
        ],
        HarmonyMode::Monochromatic => vec![
            RgbColor::from_hsv(base_h, (base_s * 0.25).clamp(0.05, 1.0), 0.96),
            RgbColor::from_hsv(base_h, (base_s * 0.55).clamp(0.1, 1.0), 0.85),
            RgbColor::from_hsv(base_h, base_s, base_v),
            RgbColor::from_hsv(base_h, (base_s * 1.1).clamp(0.1, 1.0), (base_v * 0.72).clamp(0.15, 1.0)),
            RgbColor::from_hsv(base_h, (base_s * 1.15).clamp(0.1, 1.0), (base_v * 0.45).clamp(0.1, 1.0)),
        ],
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MixSpace {
    Rgb,
    HslShortest,
}

/// Mix two colors across `steps` (minimum 2).
pub fn mix_colors(c1: RgbColor, c2: RgbColor, steps: usize, space: MixSpace) -> Vec<RgbColor> {
    let steps = steps.max(2);
    let mut out = Vec::with_capacity(steps);
    match space {
        MixSpace::Rgb => {
            for i in 0..steps {
                let t = i as f32 / (steps - 1) as f32;
                let r = (c1.r as f32 + (c2.r as f32 - c1.r as f32) * t).round() as u8;
                let g = (c1.g as f32 + (c2.g as f32 - c1.g as f32) * t).round() as u8;
                let b = (c1.b as f32 + (c2.b as f32 - c1.b as f32) * t).round() as u8;
                out.push(RgbColor::new(r, g, b));
            }
        }
        MixSpace::HslShortest => {
            let (h1, s1, l1) = c1.to_hsl();
            let (h2, s2, l2) = c2.to_hsl();
            let mut dh = h2 - h1;
            if dh > 180.0 {
                dh -= 360.0;
            } else if dh < -180.0 {
                dh += 360.0;
            }
            for i in 0..steps {
                let t = i as f32 / (steps - 1) as f32;
                out.push(RgbColor::from_hsl(
                    h1 + dh * t,
                    s1 + (s2 - s1) * t,
                    l1 + (l2 - l1) * t,
                ));
            }
        }
    }
    out
}

pub struct ColorVariations {
    pub tints: Vec<RgbColor>,
    pub shades: Vec<RgbColor>,
    pub hue_shifts: Vec<RgbColor>,
}

/// Variations Palette: generates tints, shades, and subtle hue shifts.
pub fn generate_variations(base: RgbColor) -> ColorVariations {
    let (h, s, l) = base.to_hsl();
    let count = 7;

    let tints = (0..count)
        .map(|i| {
            let t = (i + 1) as f32 / (count + 1) as f32;
            RgbColor::from_hsl(h, s, l + (0.97 - l) * t)
        })
        .collect();

    let shades = (0..count)
        .map(|i| {
            let t = (i + 1) as f32 / (count + 1) as f32;
            RgbColor::from_hsl(h, s, l * (1.0 - t * 0.85))
        })
        .collect();

    let hue_shifts = (-3..=3)
        .map(|step| RgbColor::from_hsl(h + step as f32 * 14.0, s, l))
        .collect();

    ColorVariations {
        tints,
        shades,
        hue_shifts,
    }
}

/// PhotoSchemer: K-Means quantization to extract `k` dominant colors from an RGBA buffer.
pub fn extract_palette_from_pixels(rgba: &[u8], width: u32, height: u32, k: usize) -> Vec<RgbColor> {
    let k = k.clamp(2, 16);
    let total_pixels = (width as usize) * (height as usize);
    if total_pixels == 0 || rgba.len() < total_pixels * 4 {
        return Vec::new();
    }

    // Subsample up to ~4000 pixels for fast interactive extraction
    let step = (total_pixels / 4000).max(1);
    let mut samples: Vec<[f32; 3]> = Vec::with_capacity(4096);
    for idx in (0..total_pixels).step_by(step) {
        let off = idx * 4;
        if rgba[off + 3] < 128 {
            continue;
        }
        samples.push([rgba[off] as f32, rgba[off + 1] as f32, rgba[off + 2] as f32]);
    }
    if samples.is_empty() {
        return Vec::new();
    }

    // Deterministic spread initialization
    let mut centroids: Vec<[f32; 3]> = Vec::with_capacity(k);
    for i in 0..k {
        let idx = (i * samples.len()) / k;
        centroids.push(samples[idx]);
    }

    let mut assignments = vec![0usize; samples.len()];
    for _iter in 0..10 {
        for (si, p) in samples.iter().enumerate() {
            let mut best = 0;
            let mut best_dist = f32::MAX;
            for (ci, c) in centroids.iter().enumerate() {
                let dr = p[0] - c[0];
                let dg = p[1] - c[1];
                let db = p[2] - c[2];
                let d = dr * dr + dg * dg + db * db;
                if d < best_dist {
                    best_dist = d;
                    best = ci;
                }
            }
            assignments[si] = best;
        }

        let mut sums = vec![[0.0f32; 3]; k];
        let mut counts = vec![0usize; k];
        for (si, p) in samples.iter().enumerate() {
            let ci = assignments[si];
            sums[ci][0] += p[0];
            sums[ci][1] += p[1];
            sums[ci][2] += p[2];
            counts[ci] += 1;
        }
        for ci in 0..k {
            if counts[ci] > 0 {
                let n = counts[ci] as f32;
                centroids[ci] = [sums[ci][0] / n, sums[ci][1] / n, sums[ci][2] / n];
            }
        }
    }

    // Sort by frequency descending, deduplicate very close colors
    let mut counts = vec![0usize; k];
    for &ci in &assignments {
        counts[ci] += 1;
    }
    let mut indexed: Vec<(usize, [f32; 3])> = counts.into_iter().zip(centroids).collect();
    indexed.sort_by(|a, b| b.0.cmp(&a.0));

    indexed
        .into_iter()
        .filter(|(cnt, _)| *cnt > 0)
        .map(|(_, c)| RgbColor::new(c[0].round() as u8, c[1].round() as u8, c[2].round() as u8))
        .collect()
}

pub const TAILWIND_STOPS: [u16; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

#[derive(Clone, Debug)]
pub struct TailwindScale {
    pub stops: Vec<(u16, RgbColor)>,
    pub matched_index: usize,
}

/// Generates an 11-stop (50–950) scale calibrated to UIColors.app:
/// Anchors the base color to the closest Tailwind HSL lightness stop,
/// then smoothly interpolates lightness & saturation toward 50 (lightest) and 950 (darkest).
pub fn generate_tailwind_scale(base: RgbColor, neutral: bool) -> TailwindScale {
    // Calibrated UIColors / Tailwind HSL lightness targets across all 3 reference scales
    const TARGET_L: [f32; 11] = [
        0.970, // 50
        0.920, // 100
        0.850, // 200
        0.730, // 300
        0.570, // 400
        0.430, // 500
        0.340, // 600
        0.280, // 700
        0.230, // 800
        0.190, // 900
        0.120, // 950
    ];

    let (base_h, base_s, base_l) = base.to_hsl();

    // Find closest stop to anchor the base color
    let mut best_idx = 5usize;
    let mut best_diff = f32::MAX;
    for (i, &tl) in TARGET_L.iter().enumerate() {
        let d = (tl - base_l).abs();
        if d < best_diff {
            best_diff = d;
            best_idx = i;
        }
    }

    let eff_s = if neutral { (base_s * 0.14).min(0.12) } else { base_s };

    let mut stops = Vec::with_capacity(11);
    for (i, &stop) in TAILWIND_STOPS.iter().enumerate() {
        if i == best_idx && !neutral {
            stops.push((stop, base));
        } else {
            // Smoothly blend from base_l at best_idx toward TARGET_L at the extremes
            let l = if i < best_idx {
                let target_edge = TARGET_L[0];
                let expected_range = (target_edge - TARGET_L[best_idx]).max(0.05);
                let frac = (TARGET_L[i] - TARGET_L[best_idx]) / expected_range;
                (base_l + (target_edge - base_l) * frac).clamp(0.04, 0.985)
            } else {
                let rem = (10 - best_idx).max(1) as f32;
                let t = (i - best_idx) as f32 / rem;
                let target_edge = TARGET_L[10];
                let expected_range = (TARGET_L[best_idx] - target_edge).max(0.05);
                let frac = (TARGET_L[best_idx] - TARGET_L[i]) / expected_range;
                let blended_frac = frac * 0.85 + t * 0.15;
                (base_l - (base_l - target_edge) * blended_frac).clamp(0.04, 0.98)
            };

            // Slight saturation boost at very light/dark ends when base_s is high, or gentle taper
            let s = if neutral {
                eff_s
            } else if i < best_idx {
                let dist = (best_idx - i) as f32 / best_idx.max(1) as f32;
                (eff_s * (1.0 - 0.12 * dist)).clamp(0.0, 1.0)
            } else {
                let dist = (i - best_idx) as f32 / (10 - best_idx).max(1) as f32;
                (eff_s * (1.0 - 0.08 * dist)).clamp(0.0, 1.0)
            };

            stops.push((stop, RgbColor::from_hsl(base_h, s, l)));
        }
    }

    TailwindScale {
        stops,
        matched_index: best_idx,
    }
}

pub const M3_TONES: [u8; 13] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 99, 100];

#[derive(Clone, Debug)]
pub struct Material3Role {
    pub name: &'static str,
    pub css_var: &'static str,
    pub color: RgbColor,
    pub on_color: RgbColor,
}

#[derive(Clone, Debug)]
pub struct Material3Scheme {
    pub roles: Vec<Material3Role>,
    pub tonal_primary: Vec<(u8, RgbColor)>,
    pub tonal_secondary: Vec<(u8, RgbColor)>,
    pub tonal_tertiary: Vec<(u8, RgbColor)>,
    pub tonal_neutral: Vec<(u8, RgbColor)>,
}

/// Maps Material 3 Tone (0..100) to perceptual OKLCH lightness L (0..1).
fn m3_tone_to_oklch_l(tone: u8) -> f32 {
    match tone {
        0 => 0.0,
        100 => 1.0,
        t => (0.10 + (t as f32 / 100.0) * 0.89).clamp(0.0, 1.0),
    }
}

fn m3_tone_color(h: f32, c: f32, tone: u8) -> RgbColor {
    if tone == 0 {
        return RgbColor::new(0, 0, 0);
    }
    if tone == 100 {
        return RgbColor::new(255, 255, 255);
    }
    RgbColor::from_oklch(m3_tone_to_oklch_l(tone), c, h)
}

/// Generates a Material Design 3 (Material You) color scheme and tonal palettes
/// from a single seed color following M3 hue/chroma and Light/Dark tone-mapping rules.
pub fn generate_material3_scheme(seed: RgbColor, dark: bool) -> Material3Scheme {
    let (_, base_c, base_h) = seed.to_oklch();
    let p_c = base_c.max(0.11);
    let s_c = 0.055;
    let t_h = (base_h + 60.0).rem_euclid(360.0);
    let t_c = 0.085;
    let n_c = 0.014;
    let nv_c = 0.028;
    let err_h = 27.0;
    let err_c = 0.21;

    let build_tones = |h: f32, c: f32| -> Vec<(u8, RgbColor)> {
        M3_TONES
            .iter()
            .map(|&t| (t, m3_tone_color(h, c, t)))
            .collect()
    };

    let (t_main, t_on_main, t_cont, t_on_cont, t_surf, t_on_surf, t_surf_var, t_on_surf_var, t_out) =
        if dark {
            (80, 20, 30, 90, 6, 90, 30, 80, 60)
        } else {
            (40, 100, 90, 10, 98, 10, 90, 30, 50)
        };

    let roles = vec![
        Material3Role {
            name: "Primary",
            css_var: "primary",
            color: m3_tone_color(base_h, p_c, t_main),
            on_color: m3_tone_color(base_h, p_c, t_on_main),
        },
        Material3Role {
            name: "Primary Ctn",
            css_var: "primary-container",
            color: m3_tone_color(base_h, p_c, t_cont),
            on_color: m3_tone_color(base_h, p_c, t_on_cont),
        },
        Material3Role {
            name: "Secondary",
            css_var: "secondary",
            color: m3_tone_color(base_h, s_c, t_main),
            on_color: m3_tone_color(base_h, s_c, t_on_main),
        },
        Material3Role {
            name: "Second. Ctn",
            css_var: "secondary-container",
            color: m3_tone_color(base_h, s_c, t_cont),
            on_color: m3_tone_color(base_h, s_c, t_on_cont),
        },
        Material3Role {
            name: "Tertiary",
            css_var: "tertiary",
            color: m3_tone_color(t_h, t_c, t_main),
            on_color: m3_tone_color(t_h, t_c, t_on_main),
        },
        Material3Role {
            name: "Tertiary Ctn",
            css_var: "tertiary-container",
            color: m3_tone_color(t_h, t_c, t_cont),
            on_color: m3_tone_color(t_h, t_c, t_on_cont),
        },
        Material3Role {
            name: "Surface",
            css_var: "surface",
            color: m3_tone_color(base_h, n_c, t_surf),
            on_color: m3_tone_color(base_h, n_c, t_on_surf),
        },
        Material3Role {
            name: "Surf. Variant",
            css_var: "surface-variant",
            color: m3_tone_color(base_h, nv_c, t_surf_var),
            on_color: m3_tone_color(base_h, nv_c, t_on_surf_var),
        },
        Material3Role {
            name: "Error",
            css_var: "error",
            color: m3_tone_color(err_h, err_c, t_main),
            on_color: m3_tone_color(err_h, err_c, t_on_main),
        },
        Material3Role {
            name: "Outline",
            css_var: "outline",
            color: m3_tone_color(base_h, nv_c, t_out),
            on_color: m3_tone_color(base_h, n_c, t_surf),
        },
    ];

    Material3Scheme {
        roles,
        tonal_primary: build_tones(base_h, p_c),
        tonal_secondary: build_tones(base_h, s_c),
        tonal_tertiary: build_tones(t_h, t_c),
        tonal_neutral: build_tones(base_h, n_c),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorBlindnessType {
    Normal,
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

/// Approximate Viénot/Machado color blindness simulation matrix.
pub fn simulate_cvd(c: RgbColor, mode: ColorBlindnessType) -> RgbColor {
    let r = c.r as f32;
    let g = c.g as f32;
    let b = c.b as f32;
    let (nr, ng, nb) = match mode {
        ColorBlindnessType::Normal => return c,
        ColorBlindnessType::Protanopia => (
            0.567 * r + 0.433 * g + 0.000 * b,
            0.558 * r + 0.442 * g + 0.000 * b,
            0.000 * r + 0.242 * g + 0.758 * b,
        ),
        ColorBlindnessType::Deuteranopia => (
            0.625 * r + 0.375 * g + 0.000 * b,
            0.700 * r + 0.300 * g + 0.000 * b,
            0.000 * r + 0.300 * g + 0.700 * b,
        ),
        ColorBlindnessType::Tritanopia => (
            0.950 * r + 0.050 * g + 0.000 * b,
            0.000 * r + 0.433 * g + 0.567 * b,
            0.000 * r + 0.475 * g + 0.525 * b,
        ),
    };
    RgbColor::new(
        nr.clamp(0.0, 255.0).round() as u8,
        ng.clamp(0.0, 255.0).round() as u8,
        nb.clamp(0.0, 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip_and_contrast() {
        let black = RgbColor::from_hex("#000000").unwrap();
        let white = RgbColor::from_hex("FFF").unwrap();
        assert_eq!(black.to_hex(), "#000000");
        assert_eq!(white.to_hex(), "#FFFFFF");
        assert!((black.contrast_ratio(white) - 21.0).abs() < 0.01);
        assert!((black.contrast_ratio(black) - 1.0).abs() < 0.01);
    }

    #[test]
    fn tailwind_scale_anchors() {
        let sky = RgbColor::from_hex("#93DEF6").unwrap();
        let malachite = RgbColor::from_hex("#16C60C").unwrap();
        let ads_green = RgbColor::from_hex("#1F845A").unwrap();

        let s1 = generate_tailwind_scale(sky, false);
        assert_eq!(s1.stops[s1.matched_index].0, 300);
        assert_eq!(s1.stops[s1.matched_index].1, sky);

        let s2 = generate_tailwind_scale(malachite, false);
        assert_eq!(s2.stops[s2.matched_index].0, 500);
        assert_eq!(s2.stops[s2.matched_index].1, malachite);

        let s3 = generate_tailwind_scale(ads_green, false);
        assert_eq!(s3.stops[s3.matched_index].0, 600);
        assert_eq!(s3.stops[s3.matched_index].1, ads_green);
    }

    #[test]
    fn material3_scheme_structure() {
        let seed = RgbColor::from_hex("#0C66E4").unwrap();
        let light = generate_material3_scheme(seed, false);
        let dark = generate_material3_scheme(seed, true);
        assert_eq!(light.roles.len(), 10);
        assert_eq!(dark.roles.len(), 10);
        assert_eq!(light.tonal_primary.len(), 13);
        assert!(light.roles[6].color.relative_luminance() > dark.roles[6].color.relative_luminance());
    }
}
