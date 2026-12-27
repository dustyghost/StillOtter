//! Bounded raster decoding, CPU filters, non-destructive alpha masks and previews.
use crate::domain::*;
use image::{ImageReader, Rgba, RgbaImage};
use std::{io::Cursor, path::Path, sync::Arc};
pub fn decode(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("Image exceeds 20 MB".into());
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16000);
    limits.max_image_height = Some(16000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let img = reader
        .decode()
        .map_err(|e| format!("Cannot decode image: {e}"))?;
    if img.width() > 1600 || img.height() > 1600 {
        Ok(img.thumbnail(1600, 1600).to_rgba8())
    } else {
        Ok(img.to_rgba8())
    }
}
/// Preserve aspect ratio and avoid enlarging small references.
pub fn working_copy(base: &RgbaImage, limit: u32) -> RgbaImage {
    let scale = (limit as f32 / base.width().max(base.height()) as f32).min(1.);
    if scale >= 1. {
        return base.clone();
    }
    image::imageops::thumbnail(
        base,
        (base.width() as f32 * scale).round().max(1.) as u32,
        (base.height() as f32 * scale).round().max(1.) as u32,
    )
}
pub fn from_file(path: &Path, center: Point) -> Result<Reference, String> {
    let m = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if m.len() > MAX_IMAGE_BYTES as u64 {
        return Err("Image exceeds 20 MB".into());
    }
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let img = decode(&data)?;
    let scale = (520. / img.width().max(img.height()) as f32).min(1.);
    Ok(Reference {
        id: id(),
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into(),
        data: Arc::new(data),
        center,
        size: Point::new(img.width() as f32 * scale, img.height() as f32 * scale),
        angle: 0.,
        locked: false,
        clip: None,
        filters: Filters::default(),
    })
}
pub fn filtered(base: &RgbaImage, filters: Filters, clip: Option<&[Point]>) -> RgbaImage {
    let mut out = base.clone();
    let a = filters.hue.to_radians();
    let (c, s) = (a.cos(), a.sin());
    // Luminance-preserving hue rotation (CSS-style matrix), then saturation and tonal controls.
    let matrix = [
        [
            0.213 + c * 0.787 - s * 0.213,
            0.715 - c * 0.715 - s * 0.715,
            0.072 - c * 0.072 + s * 0.928,
        ],
        [
            0.213 - c * 0.213 + s * 0.143,
            0.715 + c * 0.285 + s * 0.140,
            0.072 - c * 0.072 - s * 0.283,
        ],
        [
            0.213 - c * 0.213 - s * 0.787,
            0.715 - c * 0.715 + s * 0.715,
            0.072 + c * 0.928 + s * 0.072,
        ],
    ];
    let (w, h) = out.dimensions();
    let mask = clip.map(|ps| raster_mask(w, h, ps));
    for (x, y, p) in out.enumerate_pixels_mut() {
        if mask.as_ref().is_some_and(|m| !m[(y * w + x) as usize]) {
            p[3] = 0;
            continue;
        }
        let rgb = [p[0] as f32 / 255., p[1] as f32 / 255., p[2] as f32 / 255.];
        let v = matrix.map(|r| r[0] * rgb[0] + r[1] * rgb[1] + r[2] * rgb[2]);
        let lum = v[0] * 0.2126 + v[1] * 0.7152 + v[2] * 0.0722;
        let sat = filters.saturation * (1. - filters.grayscale);
        for n in 0..3 {
            let k =
                ((lum + (v[n] - lum) * sat - 0.5) * filters.contrast + 0.5) * filters.brightness;
            p[n] = (k.clamp(0., 1.) * 255.).round() as u8
        }
    }
    out
}
// Scanline even–odd fill avoids an O(pixels × polygon vertices) mask operation.
fn raster_mask(w: u32, h: u32, points: &[Point]) -> Vec<bool> {
    let mut mask = vec![false; (w * h) as usize];
    if points.len() < 3 {
        return mask;
    }
    let mut crossings = Vec::with_capacity(points.len());
    for y in 0..h {
        crossings.clear();
        let py = (y as f32 + 0.5) / h as f32;
        for (a, b) in points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .take(points.len())
        {
            if (a.y > py) != (b.y > py) {
                crossings.push((b.x - a.x) * (py - a.y) / (b.y - a.y) + a.x)
            }
        }
        crossings.sort_by(f32::total_cmp);
        for pair in crossings.chunks_exact(2) {
            let start = (pair[0] * w as f32 - 0.5).ceil().max(0.) as u32;
            let end = (pair[1] * w as f32 - 0.5).ceil().max(0.) as u32;
            for x in start.min(w)..end.min(w) {
                mask[(y * w + x) as usize] = true
            }
        }
    }
    mask
}
pub fn preview(board: &Board) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(320, 200, Rgba([27, 31, 29, 255]));
    if board.images.is_empty() {
        return out;
    }
    let pts: Vec<_> = board
        .images
        .iter()
        .flat_map(|i| i.visible_outline())
        .collect();
    let minx = pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let maxx = pts.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let miny = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let maxy = pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let z = (290. / (maxx - minx).max(1.)).min(170. / (maxy - miny).max(1.));
    for i in &board.images {
        let Ok(base) = decode(&i.data) else { continue };
        let base = working_copy(&base, 400);
        let img = filtered(&base, i.filters, i.clip.as_deref());
        for y in 0..200 {
            for x in 0..320 {
                let world = Point::new(
                    (x as f32 - 160.) / z + (minx + maxx) * 0.5,
                    (y as f32 - 100.) / z + (miny + maxy) * 0.5,
                );
                let q = i.world_to_local(world);
                if (0. ..1.).contains(&q.x) && (0. ..1.).contains(&q.y) {
                    let p = img.get_pixel(
                        (q.x * img.width() as f32) as u32,
                        (q.y * img.height() as f32) as u32,
                    );
                    let dst = out.get_pixel_mut(x, y);
                    let a = p[3] as f32 / 255.;
                    for n in 0..3 {
                        dst[n] = (p[n] as f32 * a + dst[n] as f32 * (1. - a)) as u8
                    }
                }
            }
        }
    }
    out
}

/// Measure visible pixels, including source alpha, lasso and rotation, relative
/// to the image center. Bounded previews and scanline masks keep batch work small.
pub fn visible_bounds(reference: &Reference) -> Result<Option<crate::arrangement::Bounds>, String> {
    let base = decode(&reference.data)?;
    let base = working_copy(&base, 768);
    let (w, h) = base.dimensions();
    let mask = reference.clip.as_deref().map(|ps| raster_mask(w, h, ps));
    let (s, c) = reference.angle.sin_cos();
    let half_x =
        (c.abs() * reference.size.x / w as f32 + s.abs() * reference.size.y / h as f32) * 0.5;
    let half_y =
        (s.abs() * reference.size.x / w as f32 + c.abs() * reference.size.y / h as f32) * 0.5;
    let mut min = Point::new(f32::INFINITY, f32::INFINITY);
    let mut max = Point::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    for (x, y, p) in base.enumerate_pixels() {
        if p[3] == 0 || mask.as_ref().is_some_and(|m| !m[(y * w + x) as usize]) {
            continue;
        }
        let dx = ((x as f32 + 0.5) / w as f32 - 0.5) * reference.size.x;
        let dy = ((y as f32 + 0.5) / h as f32 - 0.5) * reference.size.y;
        let px = dx * c - dy * s;
        let py = dx * s + dy * c;
        min.x = min.x.min(px - half_x);
        min.y = min.y.min(py - half_y);
        max.x = max.x.max(px + half_x);
        max.y = max.y.max(py + half_y);
    }
    Ok(min
        .finite()
        .then_some(crate::arrangement::Bounds { min, max }))
}

/// Compact hit-test cache follows the displayed alpha so overlapping hidden
/// source rectangles do not intercept clicks after packing visible image areas.
pub struct AlphaMask {
    width: usize,
    height: usize,
    pixels: Vec<bool>,
}
impl AlphaMask {
    pub fn from_image(image: &RgbaImage) -> Self {
        Self {
            width: image.width() as usize,
            height: image.height() as usize,
            pixels: image.pixels().map(|p| p[3] > 0).collect(),
        }
    }
    pub fn contains(&self, local: Point) -> bool {
        if self.width == 0 || self.height == 0 {
            return false;
        }
        if !(0. ..=1.).contains(&local.x) || !(0. ..=1.).contains(&local.y) {
            return false;
        }
        let x = ((local.x * self.width as f32) as usize).min(self.width - 1);
        let y = ((local.y * self.height as f32) as usize).min(self.height - 1);
        self.pixels[y * self.width + x]
    }
}
