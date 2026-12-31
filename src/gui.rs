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
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            cc.egui_ctx.style_mut_of(egui::Theme::Dark, |style| {
                style.visuals.window_corner_radius = egui::CornerRadius::same(12);
                style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
                style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
                style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
                style.spacing.item_spacing = egui::vec2(8.0, 9.0);
                style.spacing.button_padding = egui::vec2(12.0, 8.0);
            });
            Ok(Box::new(AsciiApp::new(font)))
        }),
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
    logo_texture: Option<egui::TextureHandle>,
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
            logo_texture: None,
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

    fn load_logo(ctx: &egui::Context) -> Option<egui::TextureHandle> {
        let img = image::load_from_memory(include_bytes!("../assets/noiris.png")).ok()?;
        Some(rgb_to_texture(ctx, "noiris_logo", &img.to_rgb8()))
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

        if self.logo_texture.is_none() {
            self.logo_texture = AsciiApp::load_logo(&ctx);
        }

        let dropped_path = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped_path {
            self.load_image(path, &ctx);
        }

        egui::Panel::left("controls")
            .resizable(true)
            .default_size(300.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if let Some(texture) = &self.logo_texture {
                            ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(44.0, 44.0)));
                        }
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.heading(egui::RichText::new("Noiris").strong().size(21.0));
                            ui.label(egui::RichText::new("Image to ASCII").color(ui.visuals().weak_text_color()));
                        });
                    });

                    ui.add_space(14.0);

                    let open = egui::Button::new(egui::RichText::new("Open image").strong())
                        .min_size(egui::vec2(ui.available_width(), 38.0));
                    if ui.add(open).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "gif"])
                            .pick_file()
                        {
                            self.load_image(path, &ctx);
                        }
                    }

                    ui.add_space(10.0);

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("Render").strong());
                        ui.add_space(4.0);

                        let mut changed = false;
                        changed |= ui
                            .add(egui::Slider::new(&mut self.opts.cols, 40..=320).text("Columns"))
                            .changed();
                        changed |= ui
                            .add(egui::Slider::new(&mut self.opts.font_size, 6.0..=24.0).text("Glyph size"))
                            .changed();
                        changed |= ui
                            .add(
                                egui::Slider::new(&mut self.opts.smooth, 0.0..=3.0)
                                    .step_by(0.1)
                                    .text("Smoothing"),
                            )
                            .changed();

                        if changed {
                            self.dirty = true;
                        }
                    });

                    ui.add_space(8.0);

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("Appearance").strong());
                        ui.add_space(4.0);

                        let mut changed = false;
                        changed |= ui.checkbox(&mut self.opts.dither, "Dithering").changed();
                        changed |= ui.checkbox(&mut self.opts.simple, "Retro ramp").changed();
                        changed |= ui.checkbox(&mut self.opts.color, "Preserve color").changed();
                        changed |= ui.checkbox(&mut self.opts.invert, "Light mode").changed();

                        if changed {
                            self.dirty = true;
                        }
                    });

                    ui.add_space(8.0);

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("Export").strong());
                        ui.add_space(4.0);
                        ui.add(egui::Slider::new(&mut self.quality, 50..=100).text("JPEG quality"));
                        ui.checkbox(&mut self.show_original, "Compare original");

                        ui.add_space(6.0);
                        let can_save = self.rendered_image.is_some();
                        let save = egui::Button::new(egui::RichText::new("Save image").strong())
                            .min_size(egui::vec2(ui.available_width(), 38.0));
                        if ui.add_enabled(can_save, save).clicked() {
                            self.save_dialog();
                        }
                    });

                    ui.add_space(10.0);
                    if let Some(ref img) = self.rendered_image {
                        ui.label(egui::RichText::new(format!(
                            "{} × {}  •  {:.1} ms",
                            img.width(),
                            img.height(),
                            self.last_render_ms
                        ))
                        .color(ui.visuals().weak_text_color()));
                    }
                    ui.small(&self.status);
                });
            });

        if self.dirty {
            self.re_render(&ctx);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            let available = ui.available_rect_before_wrap();
            egui::Frame::central_panel(ui.style())
                .fill(ui.visuals().extreme_bg_color)
                .corner_radius(12)
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_min_size(available.size());

                    let active_tex = if self.show_original {
                        self.original_texture.as_ref()
                    } else {
                        self.ascii_texture.as_ref()
                    };

                    if let Some(tex) = active_tex {
                        ui.centered_and_justified(|ui| {
                            ui.add(egui::Image::from_texture(tex).fit_to_fraction(egui::vec2(1.0, 1.0)));
                        });
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(8.0);
                                ui.heading(egui::RichText::new("Drop an image here").size(20.0));
                                ui.label(egui::RichText::new("or choose Open image to begin")
                                    .color(ui.visuals().weak_text_color()));
                            });
                        });
                    }
                });
        });
    }
}
