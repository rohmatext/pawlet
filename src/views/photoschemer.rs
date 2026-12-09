use crate::color_engine::{extract_palette_from_pixels, RgbColor};
use crate::theme::{ads_card, ads_lozenge, ads_primary_button, ads_range_usize, AdsTokens};
use egui::{ColorImage, CornerRadius, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use egui_lucide::Lucide;
use std::path::PathBuf;

pub struct PhotoSchemerState {
    pub extract_count: usize,
    pub extracted: Vec<RgbColor>,
    pub image_name: Option<String>,
    pub hovered_pixel: Option<RgbColor>,
    rgba_pixels: Vec<u8>,
    img_width: u32,
    img_height: u32,
    texture: Option<TextureHandle>,
    error_msg: Option<String>,
}

impl Default for PhotoSchemerState {
    fn default() -> Self {
        Self {
            extract_count: 6,
            extracted: Vec::new(),
            image_name: None,
            hovered_pixel: None,
            rgba_pixels: Vec::new(),
            img_width: 0,
            img_height: 0,
            texture: None,
            error_msg: None,
        }
    }
}

impl PhotoSchemerState {
    pub fn load_from_path(&mut self, ctx: &egui::Context, path: &PathBuf) {
        match image::open(path) {
            Ok(dyn_img) => {
                let resized = if dyn_img.width() > 800 || dyn_img.height() > 800 {
                    dyn_img.thumbnail(800, 800)
                } else {
                    dyn_img
                };
                let rgba_img = resized.to_rgba8();
                self.img_width = rgba_img.width();
                self.img_height = rgba_img.height();
                self.rgba_pixels = rgba_img.into_raw();
                self.image_name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string());
                self.error_msg = None;

                let color_img = ColorImage::from_rgba_unmultiplied(
                    [self.img_width as usize, self.img_height as usize],
                    &self.rgba_pixels,
                );
                self.texture = Some(ctx.load_texture(
                    "photoschemer_img",
                    color_img,
                    TextureOptions::LINEAR,
                ));
                self.reextract();
            }
            Err(e) => {
                self.error_msg = Some(format!("Failed: {}", e));
            }
        }
    }

    pub fn reextract(&mut self) {
        if !self.rgba_pixels.is_empty() {
            self.extracted = extract_palette_from_pixels(
                &self.rgba_pixels,
                self.img_width,
                self.img_height,
                self.extract_count,
            );
        }
    }

    fn sample_pixel(&self, u: f32, v: f32) -> Option<RgbColor> {
        if self.img_width == 0 || self.img_height == 0 {
            return None;
        }
        let x = ((u.clamp(0.0, 0.9999)) * self.img_width as f32) as u32;
        let y = ((v.clamp(0.0, 0.9999)) * self.img_height as f32) as u32;
        let idx = ((y * self.img_width + x) * 4) as usize;
        if idx + 2 < self.rgba_pixels.len() {
            Some(RgbColor::new(
                self.rgba_pixels[idx],
                self.rgba_pixels[idx + 1],
                self.rgba_pixels[idx + 2],
            ))
        } else {
            None
        }
    }
}

pub enum PhotoSchemerAction {
    None,
    SelectColor(RgbColor),
    AddColorToPalette(RgbColor),
    ReplacePalette(Vec<RgbColor>),
}

pub fn show_photoschemer_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_color: &mut RgbColor,
    state: &mut PhotoSchemerState,
) -> PhotoSchemerAction {
    let mut action = PhotoSchemerAction::None;

    let dropped_path: Option<PathBuf> = ui.ctx().input(|i| {
        i.raw
            .dropped_files
            .first()
            .map(|f| f.path().to_path_buf())
    });
    if let Some(path) = dropped_path {
        state.load_from_path(ui.ctx(), &path);
    }

    let avail_h = ui.available_height();
    ads_card(ui, tokens, |ui| {
        ui.set_min_height((avail_h - 22.0).max(220.0));
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("PhotoSchemer").strong().size(13.0).color(tokens.text));
            ads_range_usize(ui, tokens, &mut state.extract_count, 3..=10, 72.0);
            ads_lozenge(
                ui,
                &format!("{} colors", state.extract_count),
                tokens.surface_sunken,
                tokens.text,
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let open_btn = egui::Button::image_and_text(
                    Lucide::FolderOpen.size(13.0).color(tokens.text_inverse).source(),
                    egui::RichText::new("Open").size(11.5).strong().color(tokens.text_inverse),
                )
                .fill(tokens.brand_bold)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(4));
                if ui.add(open_btn).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
                        .pick_file()
                    {
                        state.load_from_path(&ctx, &path);
                    }
                }
                if state.texture.is_some() && ui.button("Re-extract").clicked() {
                    state.reextract();
                }
            });
        });

        if let Some(err) = &state.error_msg {
            ads_lozenge(ui, err, tokens.danger_subtlest, tokens.danger_bold);
        }

        ui.add_space(6.0);

        if let Some(tex_id) = state.texture.as_ref().map(|t| t.id()) {
            let max_w = 270.0;
            let max_h = 185.0;
            let aspect = state.img_width as f32 / state.img_height.max(1) as f32;
            let (draw_w, draw_h) = if max_w / aspect <= max_h {
                (max_w, max_w / aspect)
            } else {
                (max_h * aspect, max_h)
            };

            ui.horizontal_top(|ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(draw_w, draw_h), Sense::click_and_drag());
                ui.painter().image(
                    tex_id,
                    rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0, tokens.border),
                    egui::StrokeKind::Inside,
                );

                if let Some(pos) = resp.hover_pos() {
                    let u = (pos.x - rect.min.x) / rect.width();
                    let v = (pos.y - rect.min.y) / rect.height();
                    state.hovered_pixel = state.sample_pixel(u, v);
                    if resp.clicked() || resp.dragged() {
                        if let Some(c) = state.hovered_pixel {
                            *active_color = c;
                            action = PhotoSchemerAction::SelectColor(c);
                        }
                    }
                    if resp.secondary_clicked() {
                        if let Some(c) = state.hovered_pixel {
                            action = PhotoSchemerAction::AddColorToPalette(c);
                        }
                    }
                }

                ui.add_space(8.0);
                ui.vertical(|ui| {
                    if let Some(hp) = state.hovered_pixel {
                        ui.horizontal(|ui| {
                            let (sr, _) = ui.allocate_exact_size(Vec2::new(28.0, 20.0), Sense::hover());
                            ui.painter().rect_filled(sr, CornerRadius::same(3), hp.to_color32());
                            ui.label(egui::RichText::new(hp.to_hex()).monospace().size(11.5));
                        });
                    } else {
                        ui.label(egui::RichText::new("Click image to sample").size(11.0).color(tokens.text_subtlest));
                    }

                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("Extracted Palette").strong().size(12.0));
                    ui.horizontal_wrapped(|ui| {
                        for &c in &state.extracted {
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(56.0, 30.0), Sense::click());
                            ui.painter().rect_filled(r, CornerRadius::same(4), c.to_color32());
                            ui.painter().rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, tokens.border), egui::StrokeKind::Inside);
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                c.to_hex(),
                                egui::FontId::monospace(9.5),
                                c.ideal_text_color(),
                            );
                            if resp.clicked() {
                                *active_color = c;
                                action = PhotoSchemerAction::SelectColor(c);
                            }
                            if resp.secondary_clicked() {
                                action = PhotoSchemerAction::AddColorToPalette(c);
                            }
                        }
                    });
                    ui.add_space(6.0);
                    if !state.extracted.is_empty() && ads_primary_button(ui, tokens, "Apply to Palette").clicked() {
                        action = PhotoSchemerAction::ReplacePalette(state.extracted.clone());
                    }
                });
            });
        } else {
            let drop_h = (ui.available_height() - 6.0).max(240.0);
            let (drop_rect, resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), drop_h),
                Sense::click(),
            );
            ui.painter().rect_filled(drop_rect, CornerRadius::same(6), tokens.surface_sunken);
            ui.painter().rect_stroke(
                drop_rect,
                CornerRadius::same(6),
                Stroke::new(1.5, tokens.border_bold),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                drop_rect.center(),
                egui::Align2::CENTER_CENTER,
                "Drop PNG / JPG / BMP here, or click to browse",
                egui::FontId::proportional(13.0),
                tokens.text_subtle,
            );
            if resp.clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
                    .pick_file()
                {
                    state.load_from_path(&ctx, &path);
                }
            }
        }
    });

    action
}
