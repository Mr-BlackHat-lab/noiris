use crate::ascii::{self, RenderOptions};
use ab_glyph::FontVec;
use anyhow::Result;
use eframe::egui;
use image::{DynamicImage, ImageFormat, ImageReader, RgbImage};
use std::path::PathBuf;
use std::time::Instant;

pub fn run(font: FontVec) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Noiris",
        options,
        Box::new(move |_cc| Ok(Box::new(AsciiApp::new(font)))),
    )
    .map_err(|e| anyhow::anyhow!("Failed to launch GUI: {e}"))
}

struct AsciiApp {
    font: FontVec,
    source_path: Option<PathBuf>,
    source_format: ImageFormat,
    source_image: Option<DynamicImage>,
    original_texture: Option<egui::TextureHandle>,
    rendered_image: Option<RgbImage>,
    ascii_texture: Option<egui::TextureHandle>,
    opts: RenderOptions,
    quality: u8,
    show_original: bool,
    dirty: bool,
    last_render_ms: f32,
    status: String,
}

impl AsciiApp {
    fn new(font: FontVec) -> Self {
        Self {
            font,
            source_path: None,
            source_format: ImageFormat::Png,
            source_image: None,
            original_texture: None,
            rendered_image: None,
            ascii_texture: None,
            opts: RenderOptions {
                cols: 180,
                font_size: 12.0,
                smooth: 0.8,
                dither: true,
                simple: false,
                color: true,
                invert: false,
            },
            quality: 95,
            show_original: false,
            dirty: false,
            last_render_ms: 0.0,
            status: "Open or drop an image to start.".to_string(),
        }
    }

    fn load_image(&mut self, path: PathBuf, ctx: &egui::Context) {
        let result = (|| -> Result<(DynamicImage, ImageFormat)> {
            let reader = ImageReader::open(&path)?.with_guessed_format()?;
            let fmt = reader.format().unwrap_or(ImageFormat::Png);
            let img = reader.decode()?;
            Ok((img, fmt))
        })();

        match result {
            Ok((img, fmt)) => {
                let rgb = img.to_rgb8();
                self.original_texture = Some(rgb_to_texture(ctx, "original_preview", &rgb));
                self.source_image = Some(img);
                self.source_format = fmt;
                self.status = format!("Loaded {}", path.display());
                self.source_path = Some(path);
                self.show_original = false;
                self.dirty = true;
            }
            Err(e) => {
                self.status = format!("Failed to load image: {e}");
            }
        }
    }

    fn re_render(&mut self, ctx: &egui::Context) {
        let Some(ref img) = self.source_image else {
            self.dirty = false;
            return;
        };

        let start = Instant::now();
        let rendered = ascii::image_to_ascii_image(img, &self.font, &self.opts);
        self.last_render_ms = start.elapsed().as_secs_f32() * 1000.0;

        self.ascii_texture = Some(rgb_to_texture(ctx, "ascii_preview", &rendered));
        self.rendered_image = Some(rendered);
        self.dirty = false;
    }

    fn save_dialog(&mut self) {
        let Some(ref rendered) = self.rendered_image else {
            return;
        };

        let default_ext = match self.source_format {
            ImageFormat::Jpeg => "jpg",
            _ => "png",
        };
        let default_name = self
            .source_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .map(|stem| format!("{stem}_noiris.{default_ext}"))
            .unwrap_or_else(|| format!("output_noiris.{default_ext}"));

        let chosen = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("PNG Image", &["png"])
            .add_filter("JPEG Image", &["jpg", "jpeg"])
            .save_file();

        if let Some(path) = chosen {
            let fmt = match ImageFormat::from_path(&path) {
                Ok(ImageFormat::Jpeg) => ImageFormat::Jpeg,
                _ => ImageFormat::Png,
            };
            match ascii::save_rgb_image(rendered, &path, fmt, self.quality) {
                Ok(()) => self.status = format!("Saved to {}", path.display()),
                Err(e) => self.status = format!("Save failed: {e}"),
            }
        }
    }
}

fn rgb_to_texture(ctx: &egui::Context, name: &str, img: &RgbImage) -> egui::TextureHandle {
    let size = [img.width() as usize, img.height() as usize];
    let color_img = egui::ColorImage::from_rgb(size, img.as_raw());
    ctx.load_texture(name, color_img, egui::TextureOptions::LINEAR)
}

impl eframe::App for AsciiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Support dragging an image file directly onto the window
        let dropped_path =
            ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped_path {
            self.load_image(path, &ctx);
        }
        // Left sidebar: file actions and live rendering controls

        egui::Panel::left("controls")
            .default_size(290.0)
            .show(ui, |ui| {
                ui.heading("Noiris");
                ui.add_space(6.0);

                if ui.button("Open Image...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "gif"])
                        .pick_file()
                    {
                        self.load_image(path, &ctx);
                    }
                }

                ui.separator();

                let mut changed = false;
                changed |= ui
                    .add(egui::Slider::new(&mut self.opts.cols, 40..=320).text("Columns"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.opts.font_size, 6.0..=24.0).text("Font Size"))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut self.opts.smooth, 0.0..=3.0)
                            .step_by(0.1)
                            .text("Smoothing"),
                    )
                    .changed();

                ui.add_space(6.0);
                changed |= ui
                    .checkbox(&mut self.opts.dither, "Floyd-Steinberg Dithering")
                    .changed();
                changed |= ui
                    .checkbox(&mut self.opts.simple, "Simple 10-char Ramp")
                    .changed();
                changed |= ui.checkbox(&mut self.opts.color, "Colorize").changed();
                changed |= ui
                    .checkbox(&mut self.opts.invert, "Light Mode (Invert)")
                    .changed();

                if changed {
                    self.dirty = true;
                }

                ui.separator();
                ui.add(egui::Slider::new(&mut self.quality, 50..=100).text("JPEG Quality"));
                ui.checkbox(&mut self.show_original, "Show Original Image");

                ui.separator();
                let can_save = self.rendered_image.is_some();
                if ui
                    .add_enabled(can_save, egui::Button::new("Save Noiris Image..."))
                    .clicked()
                {
                    self.save_dialog();
                }

                ui.add_space(12.0);
                if let Some(ref img) = self.rendered_image {
                    ui.label(format!(
                        "Output: {}x{} ({:.1} ms)",
                        img.width(),
                        img.height(),
                        self.last_render_ms
                    ));
                }
                ui.small(&self.status);
            });

        // Re-render only when an image was loaded or a control changed
        if self.dirty {
            self.re_render(&ctx);
        }

        // Main preview canvas
        egui::CentralPanel::default().show(ui, |ui| {
            let active_tex = if self.show_original {
                self.original_texture.as_ref()
            } else {
                self.ascii_texture.as_ref()
            };

            if let Some(tex) = active_tex {
                ui.centered_and_justified(|ui| {
                    ui.add(egui::Image::from_texture(tex).max_size(ui.available_size()));
                });
            } else {
                ui.centered_and_justified(|ui| {
                    ui.heading("Drop an image here or click \"Open Image...\"");
                });
            }
        });
    }
}
