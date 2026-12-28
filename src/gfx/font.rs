//! Big type: a real typeface rasterised onto dots or pixels.

use super::canvas::{Canvas, Pixels};
use crate::color::{Gradient, Rgb};
use ab_glyph::{Font, FontRef, Glyph, OutlinedGlyph, PxScale, ScaleFont, VariableFont};
use image::{Rgba, RgbaImage};
use std::sync::OnceLock;

fn face() -> &'static FontRef<'static> {
    static FACE: OnceLock<FontRef<'static>> = OnceLock::new();
    FACE.get_or_init(|| {
        let mut f = FontRef::try_from_slice(include_bytes!("../../assets/fonts/Outfit.ttf"))
            .expect("the bundled font is valid");
        f.set_variation(b"wght", 640.0);
        f
    })
}

/// Whether the typeface has every letter of this text.
pub fn covers(text: &str) -> bool {
    text.chars().all(|c| c.is_whitespace() || face().glyph_id(c).0 != 0)
}

/// Every letter with its place, and the width of it all.
fn layout(text: &str, size: PxScale) -> (Vec<Glyph>, f32) {
    let f = face().as_scaled(size);
    let (mut out, mut at, mut last) = (vec![], 0.0, None);
    for c in text.chars() {
        let id = f.glyph_id(c);
        if let Some(l) = last {
            at += f.kern(l, id);
        }
        out.push(id.with_scale_and_position(size, ab_glyph::point(at, 0.0)));
        at += f.h_advance(id);
        last = Some(id);
    }
    (out, at)
}

/// A size in dots, on dots that are `tall` times higher than wide.
fn dots(size: f32, tall: f32) -> PxScale {
    PxScale { x: size * tall, y: size }
}

pub fn width(text: &str, size: f32, tall: f32) -> f32 {
    layout(text, dots(size, tall)).1
}

/// The nearest size at which small letters end on a dot.
pub fn even(size: f32) -> f32 {
    const X_HEIGHT: f32 = 0.49;
    (size * X_HEIGHT).round().max(3.0) / X_HEIGHT
}

/// Move a letter by less than a dot to where its stems are sharpest.
fn settle(g: &Glyph, at: f32, base: f32) -> Option<OutlinedGlyph> {
    let mut best: Option<(f32, OutlinedGlyph)> = None;
    for i in [0i32, 1, -1, 2, -2, 3, -3, 4] {
        let g = g.id.with_scale_and_position(g.scale, ab_glyph::point(at + i as f32 * 0.125, base));
        let o = face().outline_glyph(g)?;
        let mut blur = i.abs() as f32 * 0.05;
        o.draw(|_, _, k| blur += k * (1.0 - k));
        if best.as_ref().is_none_or(|b| blur < b.0) {
            best = Some((blur, o));
        }
    }
    best.map(|b| b.1)
}

/// Draw with the capital letters' feet at `base`. Dots are on or off: a cell
/// has two colours, and half-lit dots would only smear. For the same reason
/// the letters are made for the rows of dots that `kind` can tell apart.
pub fn draw(cv: &mut Canvas, text: &str, x: f32, base: f32, size: f32, kind: Pixels, ink: impl Fn(f32) -> Rgb) {
    let rows = kind.per_cell();
    let k = rows as f32 * 0.25;
    let scale = PxScale { x: size * cv.tall, y: even(size * k) };
    // The dots that each of those rows covers.
    let covers: &[&[i32]] = match rows {
        2 => &[&[0, 1], &[2, 3]],
        3 => &[&[0], &[1, 2], &[3]],
        _ => &[&[0], &[1], &[2], &[3]],
    };
    let (glyphs, _) = layout(text, scale);
    for g in glyphs {
        let Some(o) = settle(&g, x + g.position.x, (base * k).round()) else { continue };
        let b = o.px_bounds();
        o.draw(|gx, gy, on| {
            let (px, py) = (b.min.x + gx as f32, b.min.y as i32 + gy as i32);
            if on > 0.46 && py >= 0 {
                for d in covers[py as usize % rows] {
                    cv.put(px as i32, (py as usize / rows) as i32 * 4 + d, ink(px), 1.0);
                }
            }
        });
    }
}

/// The same in full resolution, in at most `steps` colours. `size` and `base` are in pixels.
pub fn picture(text: &str, w: u32, h: u32, base: f32, size: f32, ink: &Gradient, steps: u32) -> RgbaImage {
    let mut img = RgbaImage::new(w, h);
    let (glyphs, wide) = layout(text, PxScale::from(size));
    for g in glyphs {
        let at = ab_glyph::point(g.position.x, base);
        let Some(o) = face().outline_glyph(g.id.with_scale_and_position(g.scale, at)) else { continue };
        let b = o.px_bounds();
        o.draw(|gx, gy, k| {
            let (x, y) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
            if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
                let p = img.get_pixel_mut(x as u32, y as u32);
                let [r, g, b] = ink.at((x as f32 / wide.max(1.0) * steps as f32).floor() / (steps - 1) as f32).to_u8();
                let a = (k.min(1.0) * 255.0) as u8;
                if a > p.0[3] {
                    *p = Rgba([r, g, b, a]);
                }
            }
        });
    }
    img
}

/// The largest size up to `max` at which the text fits, cut if it has to be.
pub fn fit(text: &str, room: f32, max: f32, min: f32, tall: f32) -> (String, f32) {
    let w = width(text, max, tall);
    if w <= room {
        return (text.to_string(), max);
    }
    let size = (max * room / w).max(min);
    if size > min {
        return (text.to_string(), size);
    }
    let mut s = text.to_string();
    while !s.is_empty() && width(&format!("{}…", s.trim_end()), min, tall) > room {
        s.pop();
    }
    (format!("{}…", s.trim_end()), min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_titles_shrink_and_then_get_cut() {
        assert!(covers("Meridian – Żółć & Ærø"));
        assert!(!covers("夜"));
        let (s, size) = fit("Hi", 200.0, 20.0, 10.0, 1.0);
        assert_eq!((s.as_str(), size), ("Hi", 20.0));
        let (s, size) = fit("A title that goes on and on and on", 90.0, 20.0, 12.0, 1.0);
        assert!(s.ends_with('…') && size == 12.0 && width(&s, size, 1.0) <= 90.0);
    }

    #[test]
    fn letters_come_out_as_a_picture() {
        let img = picture("tmi", 200, 80, 60.0, 60.0, &Gradient::new(&[Rgb::WHITE]), 16);
        assert!(img.pixels().any(|p| p.0[3] == 255));
        assert_eq!(img.get_pixel(0, 0).0[3], 0);
    }
}
