//! Colour as light: float RGB for blending, OKLab for gradients that stay clean.

use ratatui::style::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

pub const fn rgb(r: f32, g: f32, b: f32) -> Rgb {
    Rgb { r, g, b }
}

impl Rgb {
    pub const BLACK: Rgb = rgb(0.0, 0.0, 0.0);
    pub const WHITE: Rgb = rgb(1.0, 1.0, 1.0);

    pub const fn hex(v: u32) -> Self {
        rgb(((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0)
    }

    /// `#rgb`, `#rrggbb`, `0xrrggbb` or `rrggbb`.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#').trim_start_matches("0x");
        if !s.is_ascii() {
            return None;
        }
        let v = u32::from_str_radix(s, 16).ok()?;
        match s.len() {
            3 => Some(Self::hex(((v >> 8) & 15) * 0x110000 + ((v >> 4) & 15) * 0x1100 + (v & 15) * 0x11)),
            6 => Some(Self::hex(v)),
            8 => Some(Self::hex(v >> 8)),
            _ => None,
        }
    }

    pub fn from_u8(p: [u8; 3]) -> Self {
        rgb(p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0)
    }

    pub fn to_u8(self) -> [u8; 3] {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        [q(self.r), q(self.g), q(self.b)]
    }

    #[inline]
    pub fn mix(self, o: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        rgb(self.r + (o.r - self.r) * t, self.g + (o.g - self.g) * t, self.b + (o.b - self.b) * t)
    }

    #[inline]
    pub fn scale(self, k: f32) -> Rgb {
        rgb(self.r * k, self.g * k, self.b * k)
    }

    #[inline]
    pub fn add(self, o: Rgb) -> Rgb {
        rgb(self.r + o.r, self.g + o.g, self.b + o.b)
    }

    /// Perceived brightness, 0 to 1.
    #[inline]
    pub fn luma(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    #[inline]
    pub fn dist(self, o: Rgb) -> f32 {
        let (r, g, b) = (self.r - o.r, self.g - o.g, self.b - o.b);
        r * r * 0.30 + g * g * 0.59 + b * b * 0.11
    }

    pub fn oklab(self) -> [f32; 3] {
        let lin = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        let (r, g, b) = (lin(self.r.max(0.0)), lin(self.g.max(0.0)), lin(self.b.max(0.0)));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        ]
    }

    pub fn from_oklab([l, a, b]: [f32; 3]) -> Self {
        let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        let gam = |c: f32| if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.max(0.0).powf(1.0 / 2.4) - 0.055 };
        let c = rgb(
            gam(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
            gam(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_),
            gam(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
        );
        rgb(c.r.clamp(0.0, 1.0), c.g.clamp(0.0, 1.0), c.b.clamp(0.0, 1.0))
    }

    /// Mix in OKLab: no muddy middles.
    pub fn blend(self, o: Rgb, t: f32) -> Rgb {
        let (a, b, t) = (self.oklab(), o.oklab(), t.clamp(0.0, 1.0));
        Self::from_oklab(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
    }

    pub fn chroma(self) -> f32 {
        let [_, a, b] = self.oklab();
        a.hypot(b)
    }

    /// Move the colour away from `bg` until it is readable on it.
    pub fn readable_on(self, bg: Rgb, gap: f32) -> Rgb {
        let [mut l, a, b] = self.oklab();
        let base = bg.oklab()[0];
        if base < 0.6 {
            l = l.max(base + gap)
        } else {
            l = l.min(base - gap)
        }
        Self::from_oklab([l.clamp(0.0, 1.0), a, b])
    }
}

impl From<Rgb> for Color {
    fn from(c: Rgb) -> Self {
        let [r, g, b] = c.to_u8();
        Color::Rgb(r, g, b)
    }
}

/// A gradient baked into a lookup table, so sampling costs one index.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    lut: Vec<Rgb>,
}

impl Gradient {
    pub fn new(stops: &[Rgb]) -> Self {
        let stops: &[Rgb] = if stops.is_empty() { &[Rgb::WHITE] } else { stops };
        let labs: Vec<[f32; 3]> = stops.iter().map(|c| c.oklab()).collect();
        let lut = (0..256)
            .map(|i| {
                let t = i as f32 / 255.0 * (labs.len() - 1) as f32;
                let k = (t as usize).min(labs.len().saturating_sub(2));
                let (a, b) = (labs[k], labs[(k + 1).min(labs.len() - 1)]);
                let f = t - k as f32;
                Rgb::from_oklab(std::array::from_fn(|j| a[j] + (b[j] - a[j]) * f))
            })
            .collect();
        Self { lut }
    }

    #[inline]
    pub fn at(&self, t: f32) -> Rgb {
        self.lut[(t.clamp(0.0, 1.0) * 255.0) as usize]
    }

    /// Sample going there and back again, for anything that wraps or cycles.
    #[inline]
    pub fn cycle(&self, t: f32) -> Rgb {
        let t = t.rem_euclid(1.0) * 2.0;
        self.at(if t > 1.0 { 2.0 - t } else { t })
    }

    /// Cross-fade between two gradients.
    pub fn lerp(&self, o: &Gradient, t: f32) -> Gradient {
        Gradient { lut: self.lut.iter().zip(&o.lut).map(|(a, b)| a.mix(*b, t)).collect() }
    }
}

/// How many colours the terminal can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    True,
    Indexed,
    Ansi,
}

impl Depth {
    pub fn detect() -> Self {
        let var = |k| std::env::var(k).unwrap_or_default().to_lowercase();
        let (ct, term, prog) = (var("COLORTERM"), var("TERM"), var("TERM_PROGRAM"));
        if ct.contains("truecolor") || ct.contains("24bit") {
            return Depth::True;
        }
        let known = ["ghostty", "kitty", "foot", "alacritty", "wezterm", "iterm", "direct", "contour", "rio"];
        if known.iter().any(|k| term.contains(k) || prog.contains(k)) || std::env::var_os("WT_SESSION").is_some() {
            return Depth::True;
        }
        // Terminal.app only learned 24-bit colour in macOS 26 (build 460 on).
        if prog == "apple_terminal" {
            let build = var("TERM_PROGRAM_VERSION").split('.').next().and_then(|v| v.parse::<u32>().ok());
            return if build.is_some_and(|b| b >= 460) { Depth::True } else { Depth::Indexed };
        }
        if term.contains("256color") { Depth::Indexed } else { Depth::Ansi }
    }

    pub fn convert(self, c: Color) -> Color {
        let Color::Rgb(r, g, b) = c else { return c };
        match self {
            Depth::True => c,
            Depth::Indexed => Color::Indexed(nearest_256(r, g, b)),
            Depth::Ansi => nearest_16(r, g, b),
        }
    }
}

fn nearest_256(r: u8, g: u8, b: u8) -> u8 {
    let level = |v: u8| {
        if v < 48 {
            0
        } else if v < 115 {
            1
        } else {
            (v as u16 - 35) / 40
        }
    };
    let val = |l: u16| if l == 0 { 0 } else { (55 + l * 40) as i32 };
    let (lr, lg, lb) = (level(r), level(g), level(b));
    let d = |x: i32, y: i32, z: i32| (x - r as i32).pow(2) + (y - g as i32).pow(2) + (z - b as i32).pow(2);
    let cube = d(val(lr), val(lg), val(lb));
    let avg = (r as i32 + g as i32 + b as i32) / 3;
    let step = ((avg - 3) / 10).clamp(0, 23);
    let grey = 8 + step * 10;
    if d(grey, grey, grey) < cube { (232 + step) as u8 } else { (16 + 36 * lr + 6 * lg + lb) as u8 }
}

fn nearest_16(r: u8, g: u8, b: u8) -> Color {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    if mx - mn < 40 {
        return match mx {
            0..=50 => Color::Black,
            51..=130 => Color::DarkGray,
            131..=210 => Color::Gray,
            _ => Color::White,
        };
    }
    let bit = |v: u8| v as u16 * 10 > mx as u16 * 6;
    match (bit(r), bit(g), bit(b), mx > 170) {
        (true, false, false, false) => Color::Red,
        (true, false, false, true) => Color::LightRed,
        (false, true, false, false) => Color::Green,
        (false, true, false, true) => Color::LightGreen,
        (false, false, true, false) => Color::Blue,
        (false, false, true, true) => Color::LightBlue,
        (true, true, false, false) => Color::Yellow,
        (true, true, false, true) => Color::LightYellow,
        (true, false, true, false) => Color::Magenta,
        (true, false, true, true) => Color::LightMagenta,
        (false, true, true, false) => Color::Cyan,
        (false, true, true, true) => Color::LightCyan,
        _ => Color::White,
    }
}

/// The handful of colours that make a cover look like itself, darkest first.
/// Runs k-means in OKLab over a thumbnail and favours colours with character.
pub fn extract_palette(img: &image::RgbImage) -> Vec<Rgb> {
    let small = image::imageops::thumbnail(img, 40, 40);
    let px: Vec<[f32; 3]> = small.pixels().map(|p| Rgb::from_u8(p.0).oklab()).collect();
    const K: usize = 7;
    let mut by_light = px.clone();
    by_light.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut means: Vec<[f32; 3]> = (0..K).map(|i| by_light[(i * 2 + 1) * px.len() / (K * 2)]).collect();
    let mut counts = vec![0usize; K];
    for _ in 0..8 {
        let mut sums = [[0.0f32; 3]; K];
        counts = vec![0; K];
        for p in &px {
            let d = |m: &[f32; 3]| (m[0] - p[0]).powi(2) + 2.5 * ((m[1] - p[1]).powi(2) + (m[2] - p[2]).powi(2));
            let k = (0..K).min_by(|a, b| d(&means[*a]).total_cmp(&d(&means[*b]))).unwrap_or(0);
            counts[k] += 1;
            for i in 0..3 {
                sums[k][i] += p[i];
            }
        }
        for k in 0..K {
            if counts[k] > 0 {
                means[k] = std::array::from_fn(|i| sums[k][i] / counts[k] as f32);
            }
        }
    }
    let mut picks: Vec<([f32; 3], f32)> = means
        .iter()
        .zip(&counts)
        .filter(|(_, n)| **n > 8)
        .map(|(m, n)| (*m, (*n as f32 / px.len() as f32).sqrt() + m[1].hypot(m[2]) * 5.0))
        .collect();
    picks.sort_by(|a, b| b.1.total_cmp(&a.1));
    picks.truncate(5);
    picks.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut out: Vec<Rgb> = picks.iter().map(|p| Rgb::from_oklab(p.0)).collect();
    while out.len() < 3 {
        out.push(out.last().map_or(Rgb::hex(0x888888), |c| c.blend(Rgb::WHITE, 0.3)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_forms() {
        assert_eq!(Rgb::parse("#7aa2f7").unwrap().to_u8(), [0x7a, 0xa2, 0xf7]);
        assert_eq!(Rgb::parse("0xffffff").unwrap().to_u8(), [255; 3]);
        assert_eq!(Rgb::parse("#fa0").unwrap().to_u8(), [0xff, 0xaa, 0]);
        assert!(Rgb::parse("teal").is_none());
        assert!(Rgb::parse("ééé").is_none());
    }

    #[test]
    fn oklab_round_trip() {
        for h in [0x000000, 0xffffff, 0x7aa2f7, 0xd6336c, 0x0b0f0a] {
            let c = Rgb::hex(h);
            let back = Rgb::from_oklab(c.oklab());
            assert!(c.dist(back) < 1e-5, "{h:06x}");
        }
    }

    #[test]
    fn indexed_colours() {
        assert_eq!(nearest_256(255, 255, 255), 231);
        assert_eq!(nearest_256(0, 0, 0), 16);
        assert_eq!(nearest_256(255, 0, 0), 196);
        assert_eq!(nearest_256(128, 128, 128), 244);
    }

    #[test]
    fn readable_keeps_distance() {
        let bg = Rgb::hex(0x101014);
        assert!(Rgb::hex(0x111111).readable_on(bg, 0.4).oklab()[0] >= bg.oklab()[0] + 0.39);
        let bg = Rgb::hex(0xfafafa);
        assert!(Rgb::hex(0xffff00).readable_on(bg, 0.4).oklab()[0] <= bg.oklab()[0] - 0.39);
    }
}
