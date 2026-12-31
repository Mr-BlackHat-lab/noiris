mod ascii;
mod cli;
mod gui;

use ab_glyph::FontVec;
use anyhow::{Context, Result};
use clap::{CommandFactory, Parser};
use image::{ImageFormat, ImageReader};
use std::{env, fs};

const DEFAULT_FONT: &[u8] = include_bytes!("../fonts/mono.ttf");

fn load_font(custom_path: Option<&std::path::Path>) -> Result<FontVec> {
    let bytes = match custom_path {
        Some(path) => fs::read(path)
            .with_context(|| format!("Failed to read font file: {}", path.display()))?,
        None => DEFAULT_FONT.to_vec(),
    };

    FontVec::try_from_vec(bytes).map_err(|_| anyhow::anyhow!("Invalid TTF/OTF font data"))
}

fn main() -> Result<()> {
    if env::args().skip(1).any(|arg| arg == "-help") {
        cli::Args::command().print_help()?;
        println!();
        return Ok(());
    }

    let args = cli::Args::parse();
    let font = load_font(args.font.as_deref())?;

    // No input path -> launch interactive desktop GUI
    let Some(input) = args.input else {
        return gui::run(font);
    };

    // Input path provided -> run headless CLI mode
    let reader = ImageReader::open(&input)
        .with_context(|| format!("Failed to open image: {}", input.display()))?
        .with_guessed_format()
        .context("Failed to detect image format")?;

    let input_format = reader.format().unwrap_or(ImageFormat::Png);
    let img = reader.decode().context("Failed to decode image")?;

    let opts = ascii::RenderOptions {
        cols: args.cols,
        font_size: args.font_size,
        smooth: args.smooth,
        dither: !args.no_dither,
        simple: args.simple,
        color: args.color,
        invert: args.invert,
    };

    let rendered = ascii::image_to_ascii_image(&img, &font, &opts);
    let (out_path, out_format) = cli::resolve_output(&input, args.output.as_deref(), input_format);

    ascii::save_rgb_image(&rendered, &out_path, out_format, args.quality)?;

    println!(
        "Saved {}x{} {:?} -> {}",
        rendered.width(),
        rendered.height(),
        out_format,
        out_path.display()
    );

    Ok(())
}
