use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::{
    DynamicImage, Rgb, RgbImage,
    imageops::{self, FilterType},
};
use imageproc::drawing::draw_text_mut;

use anyhow::{Context, Result};
use image::{ImageFormat, codecs::jpeg::JpegEncoder};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

/// 70-level ramp for smooth shading
const DETAILED_RAMP: &[u8] =
    b" .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";

/// 10-level ramp for punchy retro contrast
const SIMPLE_RAMP: &[u8] = b" .:-=+*#%@";

pub struct RenderOptions {
    pub cols: u32,
    pub font_size: f32,
    pub smooth: f32,
    pub dither: bool,
    pub simple: bool,
    pub color: bool,
    pub invert: bool,
}

fn measure_cell(font: &FontVec, scale: PxScale) -> (u32, u32) {
    let scaled = font.as_scaled(scale);
    let cell_w = scaled.h_advance(font.glyph_id('M')).ceil().max(1.0) as u32;
    let cell_h = scaled.height().ceil().max(1.0) as u32;
    (cell_w, cell_h)
}

fn rgb_to_luma(pixel: Rgb<u8>) -> f32 {
    let [r, g, b] = pixel.0;
    0.299 * (r as f32) + 0.587 * (g as f32) + 0.114 * (b as f32)
}

/// Stretches luminance values so the image uses the full 0..255 dynamic range
fn normalize_luma(grid: &mut [f32]) {
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;

    for &v in grid.iter() {
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }

    let range = max_v - min_v;
    if range < 1.0 {
        return;
    }

    for v in grid.iter_mut() {
        *v = ((*v - min_v) / range) * 255.0;
    }
}

pub fn image_to_ascii_image(img: &DynamicImage, font: &FontVec, opts: &RenderOptions) -> RgbImage {
    let scale = PxScale::from(opts.font_size);
    let (cell_w, cell_h) = measure_cell(font, scale);

    // 1. Aspect-ratio-corrected grid size
    let img_w = img.width().max(1) as f32;
    let img_h = img.height().max(1) as f32;
    let cols = opts.cols.max(1);
    let rows = ((cols as f32) * (img_h / img_w) * (cell_w as f32 / cell_h as f32))
        .round()
        .max(1.0) as u32;

    // 2. Smooth Gaussian downsampling (avoids Lanczos ringing artifacts)
    let mut sampled = img.resize_exact(cols, rows, FilterType::Gaussian).to_rgb8();

    // 3. Optional Gaussian smoothing pass directly on the character grid
    if opts.smooth > 0.0 {
        sampled = imageops::blur(&sampled, opts.smooth);
    }

    // 4. Build and normalize the luminance buffer
    let w = cols as usize;
    let h = rows as usize;
    let mut luma_grid = Vec::with_capacity(w * h);

    for y in 0..rows {
        for x in 0..cols {
            let mut luma = rgb_to_luma(*sampled.get_pixel(x, y));
            if opts.invert {
                luma = 255.0 - luma;
            }
            luma_grid.push(luma);
        }
    }

    normalize_luma(&mut luma_grid);

    // 5. Prepare output canvas
    let out_w = cols * cell_w;
    let out_h = rows * cell_h;
    let (bg_color, default_fg) = if opts.invert {
        (Rgb([248, 248, 248]), Rgb([20, 20, 20]))
    } else {
        (Rgb([15, 15, 18]), Rgb([235, 235, 235]))
    };

    let mut canvas = RgbImage::from_pixel(out_w, out_h, bg_color);
    let ramp = if opts.simple {
        SIMPLE_RAMP
    } else {
        DETAILED_RAMP
    };
    let max_idx = (ramp.len() - 1) as f32;
    let mut buf = [0u8; 4];

    // 6. Quantize with Floyd-Steinberg error diffusion and draw glyphs
    for y in 0..h {
        let py = (y as u32 * cell_h) as i32;
        for x in 0..w {
            let idx = y * w + x;
            let old_val = luma_grid[idx].clamp(0.0, 255.0);

            let ramp_idx = ((old_val / 255.0) * max_idx).round() as usize;
            let ramp_idx = ramp_idx.min(ramp.len() - 1);

            if opts.dither {
                let quantized = (ramp_idx as f32 / max_idx) * 255.0;
                let err = old_val - quantized;

                // Spread rounding error to the 4 unprocessed neighbors (7/16, 3/16, 5/16, 1/16)
                if x + 1 < w {
                    luma_grid[y * w + (x + 1)] += err * (7.0 / 16.0);
                }
                if y + 1 < h {
                    if x > 0 {
                        luma_grid[(y + 1) * w + (x - 1)] += err * (3.0 / 16.0);
                    }
                    luma_grid[(y + 1) * w + x] += err * (5.0 / 16.0);
                    if x + 1 < w {
                        luma_grid[(y + 1) * w + (x + 1)] += err * (1.0 / 16.0);
                    }
                }
            }

            let ch = ramp[ramp_idx] as char;
            if ch == ' ' {
                continue;
            }

            let fg = if opts.color {
                *sampled.get_pixel(x as u32, y as u32)
            } else {
                default_fg
            };

            let px = (x as u32 * cell_w) as i32;
            let glyph_str = ch.encode_utf8(&mut buf);
            draw_text_mut(&mut canvas, fg, px, py, scale, font, glyph_str);
        }
    }

    canvas
}
/// Writes an RgbImage as PNG or quality-controlled JPEG
pub fn save_rgb_image(
    rendered: &RgbImage,
    out_path: &Path,
    out_format: ImageFormat,
    quality: u8,
) -> Result<()> {
    match out_format {
        ImageFormat::Jpeg => {
            let file = File::create(out_path)
                .with_context(|| format!("Failed to create {}", out_path.display()))?;
            let writer = BufWriter::new(file);
            let encoder = JpegEncoder::new_with_quality(writer, quality.clamp(1, 100));
            rendered
                .write_with_encoder(encoder)
                .with_context(|| format!("Failed to encode JPEG to {}", out_path.display()))?;
        }
        _ => {
            rendered
                .save_with_format(out_path, out_format)
                .with_context(|| format!("Failed to save output to {}", out_path.display()))?;
        }
    }
    Ok(())
}
