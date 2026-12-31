use clap::Parser;
use image::ImageFormat;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(
    name = "noiris",
    about = "Convert any image into a smooth ASCII-art PNG or JPEG",
    after_help = "Alternative help flags: -help, -h, --help"
)]
pub struct Args {
    /// Path to the source image (launches GUI if omitted)
    pub input: Option<PathBuf>,

    /// Optional custom output path (auto-generated if omitted)
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Number of ASCII characters across the width
    #[arg(short = 'w', long, default_value_t = 180)]
    pub cols: u32,

    /// Font size in pixels for each rendered glyph
    #[arg(short, long, default_value_t = 12.0)]
    pub font_size: f32,

    /// Gaussian smoothing sigma applied to the sampled grid (0.0 = off, 0.5-1.5 = smooth)
    #[arg(short, long, default_value_t = 0.8)]
    pub smooth: f32,

    /// Disable Floyd-Steinberg dithering
    #[arg(long, default_value_t = false)]
    pub no_dither: bool,

    /// Use the 10-character retro ramp instead of the smooth 70-character ramp
    #[arg(long, default_value_t = false)]
    pub simple: bool,

    /// Colorize each character using the original pixel's RGB color
    #[arg(short, long, default_value_t = false)]
    pub color: bool,

    /// Light mode (black text on white background)
    #[arg(short, long, default_value_t = false)]
    pub invert: bool,

    /// JPEG output quality (1-100)
    #[arg(short, long, default_value_t = 95)]
    pub quality: u8,

    /// Path to a custom monospace .ttf/.otf font (uses embedded font if omitted)
    #[arg(long)]
    pub font: Option<PathBuf>,
}

pub fn resolve_output(
    input: &Path,
    explicit_output: Option<&Path>,
    input_format: ImageFormat,
) -> (PathBuf, ImageFormat) {
    if let Some(out) = explicit_output {
        let fmt = match ImageFormat::from_path(out) {
            Ok(ImageFormat::Jpeg) => ImageFormat::Jpeg,
            _ => ImageFormat::Png,
        };
        return (out.to_path_buf(), fmt);
    }

    let (target_format, ext) = match input_format {
        ImageFormat::Jpeg => (ImageFormat::Jpeg, "jpg"),
        _ => (ImageFormat::Png, "png"),
    };

    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let out_name = format!("{stem}_noiris.{ext}");
    let out_path = input.with_file_name(out_name);

    (out_path, target_format)
}
