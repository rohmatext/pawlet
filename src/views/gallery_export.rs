use crate::color_engine::{ColorFormatMode, RgbColor};
use crate::theme::{ads_card, ads_lozenge, ads_primary_button, ads_segmented_control, AdsTokens};
use egui::{CornerRadius, Sense, Stroke, Vec2};
use egui_lucide::Lucide;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedPalette {
    pub name: String,
    pub category: String,
    pub colors: Vec<RgbColor>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    CssVariables,
    TailwindConfig,
    Json,
    SvgSwatches,
}

impl ExportFormat {
    pub fn ext(self) -> &'static str {
        match self {
            Self::CssVariables => "css",
            Self::TailwindConfig => "css",
            Self::Json => "json",
            Self::SvgSwatches => "svg",
        }
    }
}

pub struct GalleryExportState {
    pub search: String,
    pub save_name: String,
    pub export_format: ExportFormat,
    pub palettes: Vec<SavedPalette>,
    cached_export: Option<(Vec<RgbColor>, ExportFormat, ColorFormatMode, String)>,
}

impl Default for GalleryExportState {
    fn default() -> Self {
        Self {
            search: String::new(),
            save_name: "My Scheme".to_string(),
            export_format: ExportFormat::CssVariables,
            cached_export: None,
            palettes: vec![
                SavedPalette {
                    name: "Atlassian Core".into(),
                    category: "UI".into(),
                    colors: vec![
                        RgbColor::new(12, 102, 228),
                        RgbColor::new(0, 85, 204),
                        RgbColor::new(23, 43, 77),
                        RgbColor::new(31, 132, 90),
                        RgbColor::new(247, 248, 249),
                    ],
                },
                SavedPalette {
                    name: "Nordic Fjord".into(),
                    category: "Nature".into(),
                    colors: vec![
                        RgbColor::new(38, 70, 83),
                        RgbColor::new(42, 157, 143),
                        RgbColor::new(233, 196, 106),
                        RgbColor::new(244, 162, 97),
                        RgbColor::new(231, 111, 81),
                    ],
                },
                SavedPalette {
                    name: "Tokyo Dusk".into(),
                    category: "Vibrant".into(),
                    colors: vec![
                        RgbColor::new(26, 27, 38),
                        RgbColor::new(122, 162, 247),
                        RgbColor::new(187, 154, 247),
                        RgbColor::new(247, 118, 142),
                        RgbColor::new(158, 206, 106),
                    ],
                },
                SavedPalette {
                    name: "Warm Terracotta".into(),
                    category: "Editorial".into(),
                    colors: vec![
                        RgbColor::new(245, 239, 230),
                        RgbColor::new(217, 119, 87),
                        RgbColor::new(164, 74, 63),
                        RgbColor::new(61, 64, 91),
                        RgbColor::new(129, 178, 154),
                    ],
                },
            ],
        }
    }
}

pub enum GalleryAction {
    None,
    LoadPalette(Vec<RgbColor>),
    CopyText(String),
}

pub fn format_export(palette: &[RgbColor], fmt: ExportFormat, color_fmt: ColorFormatMode) -> String {
    match fmt {
        ExportFormat::CssVariables => {
            let mut s = String::from(":root {\n");
            for (i, c) in palette.iter().enumerate() {
                s.push_str(&format!("  --color-{}: {};\n", i + 1, c.format_css(color_fmt)));
            }
            s.push('}');
            s
        }
        ExportFormat::TailwindConfig => {
            let mut s = String::from("@theme {\n");
            for (i, c) in palette.iter().enumerate() {
                s.push_str(&format!("  --color-brand-{}: {};\n", i + 1, c.format_css(color_fmt)));
            }
            s.push('}');
            s
        }
        ExportFormat::Json => {
            let vals: Vec<String> = palette.iter().map(|c| c.format_css(color_fmt)).collect();
            serde_json::to_string_pretty(&vals).unwrap_or_default()
        }
        ExportFormat::SvgSwatches => {
            let w = (palette.len().max(1) * 80) as usize;
            let mut s = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"80\">\n",
                w
            );
            for (i, c) in palette.iter().enumerate() {
                s.push_str(&format!(
                    "  <rect x=\"{}\" y=\"0\" width=\"80\" height=\"80\" fill=\"{}\" />\n",
                    i * 80,
                    c.to_hex()
                ));
            }
            s.push_str("</svg>");
            s
        }
    }
}

pub fn show_gallery_export_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_palette: &[RgbColor],
    format_mode: ColorFormatMode,
    state: &mut GalleryExportState,
) -> GalleryAction {
    let mut action = GalleryAction::None;

    let avail_h = ui.available_height();
    let gap = 8.0;
    let total_w = ui.available_width();
    let left_w = ((total_w - gap) * 0.5).floor();
    let right_w = total_w - left_w - gap;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(gap);
        // Left: Saved & Curated Palettes
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, avail_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ads_card(ui, tokens, |ui| {
                    ui.set_min_height((avail_h - 22.0).max(220.0));
            ui.label(egui::RichText::new("Saved Palettes").strong().size(12.5).color(tokens.text));
            ui.add_space(4.0);

            ui.add(
                egui::TextEdit::singleline(&mut state.search)
                    .hint_text("Search palettes...")
                    .desired_width(ui.available_width()),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.save_name)
                        .hint_text("Palette name")
                        .desired_width((ui.available_width() - 62.0).max(80.0)),
                );
                let save_btn = egui::Button::image_and_text(
                    Lucide::Save.size(12.0).color(tokens.text_inverse).source(),
                    egui::RichText::new("Save").size(11.0).strong().color(tokens.text_inverse),
                )
                .fill(tokens.brand_bold)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(4));
                if ui
                    .add(save_btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                    && !active_palette.is_empty()
                {
                    state.palettes.insert(
                        0,
                        SavedPalette {
                            name: if state.save_name.trim().is_empty() {
                                "Untitled".into()
                            } else {
                                state.save_name.trim().to_string()
                            },
                            category: "Saved".into(),
                            colors: active_palette.to_vec(),
                        },
                    );
                }
            });

            ui.add_space(6.0);
            let q = state.search.to_lowercase();

            egui::ScrollArea::vertical().max_height((ui.available_height() - 4.0).max(160.0)).show(ui, |ui| {
                for pal in &state.palettes {
                    if !q.is_empty()
                        && !pal.name.to_lowercase().contains(&q)
                        && !pal.category.to_lowercase().contains(&q)
                    {
                        continue;
                    }

                    egui::Frame::new()
                        .fill(tokens.surface_sunken)
                        .stroke(Stroke::new(1.0, tokens.border))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(egui::Margin::same(7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&pal.name).strong().size(11.0).color(tokens.text));
                                ads_lozenge(ui, &pal.category, tokens.brand_subtlest, tokens.brand_text);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .button("Load")
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        action = GalleryAction::LoadPalette(pal.colors.clone());
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            let n = pal.colors.len().max(1);
                            let sw_w = ((ui.available_width() - (n as f32 - 1.0) * 3.0) / n as f32).max(18.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::splat(3.0);
                                for &c in &pal.colors {
                                    let (r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 16.0), Sense::hover());
                                    ui.painter().rect_filled(r, CornerRadius::same(2), c.to_color32());
                                    resp.on_hover_text(c.to_hex());
                                }
                            });
                        });
                    ui.add_space(4.0);
                }
            });
                });
            },
        );

        // Right: Export
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, avail_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ads_card(ui, tokens, |ui| {
                    ui.set_min_height((avail_h - 22.0).max(220.0));
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Export").strong().size(12.5).color(tokens.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ads_segmented_control(
                        ui,
                        tokens,
                        &mut state.export_format,
                        &[
                            (ExportFormat::CssVariables, "CSS"),
                            (ExportFormat::TailwindConfig, "TW4"),
                            (ExportFormat::Json, "JSON"),
                            (ExportFormat::SvgSwatches, "SVG"),
                        ],
                    );
                });
            });

            ui.add_space(6.0);
            let needs_recompute = match &state.cached_export {
                Some((p, ef, cf, _)) => {
                    p.as_slice() != active_palette || *ef != state.export_format || *cf != format_mode
                }
                None => true,
            };
            if needs_recompute {
                let s = format_export(active_palette, state.export_format, format_mode);
                state.cached_export = Some((
                    active_palette.to_vec(),
                    state.export_format,
                    format_mode,
                    s,
                ));
            }
            let mut output = state.cached_export.as_ref().unwrap().3.clone();
            let code_h = (ui.available_height() - 36.0).max(160.0);
            ui.add_sized(
                Vec2::new(ui.available_width(), code_h),
                egui::TextEdit::multiline(&mut output).font(egui::TextStyle::Monospace),
            );

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ads_primary_button(ui, tokens, "Copy Code").clicked() {
                    action = GalleryAction::CopyText(output.clone());
                }

                let save_file_btn = egui::Button::image_and_text(
                    Lucide::Download.size(12.0).color(tokens.text_subtle).source(),
                    egui::RichText::new("Save File").size(11.5),
                );
                if ui
                    .add(save_file_btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    let ext = state.export_format.ext();
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("palette.{}", ext))
                        .save_file()
                    {
                        let _ = std::fs::write(path, output);
                    }
                }
            });
                });
            },
        );
    });

    action
}
