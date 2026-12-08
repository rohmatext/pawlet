use crate::color_engine::{simulate_cvd, ColorBlindnessType, RgbColor};
use crate::theme::{ads_card, ads_lozenge, ads_segmented_control, AdsTokens};
use egui::{CornerRadius, Stroke, Vec2};
use egui_lucide::Lucide;

pub struct ContrastState {
    pub foreground: RgbColor,
    pub background: RgbColor,
    pub cvd_mode: ColorBlindnessType,
}

impl Default for ContrastState {
    fn default() -> Self {
        Self {
            foreground: RgbColor::new(23, 43, 77),
            background: RgbColor::new(255, 255, 255),
            cvd_mode: ColorBlindnessType::Normal,
        }
    }
}

pub fn show_contrast_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_color: RgbColor,
    palette: &[RgbColor],
    state: &mut ContrastState,
) {
    let avail_h = ui.available_height();
    let gap = 8.0;
    let total_w = ui.available_width();
    let left_w = ((total_w - gap) * 0.5).floor();
    let right_w = total_w - left_w - gap;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(gap);
        // Left: WCAG 2.1 Checker
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, avail_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ads_card(ui, tokens, |ui| {
                    ui.set_min_height((avail_h - 22.0).max(220.0));
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("WCAG 2.1 Contrast").strong().size(13.0).color(tokens.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(Lucide::ArrowLeftRight.size(13.0).color(tokens.text_subtle).image()))
                        .on_hover_text("Swap FG / BG")
                        .clicked()
                    {
                        std::mem::swap(&mut state.foreground, &mut state.background);
                    }
                });
            });
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut fg = state.foreground.to_color32();
                ui.label(egui::RichText::new("FG").strong().size(11.0));
                if ui.color_edit_button_srgba(&mut fg).changed() {
                    state.foreground = RgbColor::from_color32(fg);
                }
                if ui.button("Set").on_hover_text("Use active color for FG").clicked() {
                    state.foreground = active_color;
                }

                ui.add_space(4.0);
                let mut bg = state.background.to_color32();
                ui.label(egui::RichText::new("BG").strong().size(11.0));
                if ui.color_edit_button_srgba(&mut bg).changed() {
                    state.background = RgbColor::from_color32(bg);
                }
                if ui.button("Set").on_hover_text("Use active color for BG").clicked() {
                    state.background = active_color;
                }
            });

            ui.add_space(6.0);
            let ratio = state.foreground.contrast_ratio(state.background);

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Ratio").size(11.0).color(tokens.text_subtle));
                ui.label(
                    egui::RichText::new(format!("{:.2} : 1", ratio))
                        .size(19.0)
                        .strong()
                        .color(tokens.text),
                );
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                badge_pass_fail(ui, tokens, "AA", ratio >= 4.5);
                badge_pass_fail(ui, tokens, "AAA", ratio >= 7.0);
                badge_pass_fail(ui, tokens, "AA Lg", ratio >= 3.0);
            });

            ui.add_space(4.0);
            let sim_fg = simulate_cvd(state.foreground, state.cvd_mode);
            let sim_bg = simulate_cvd(state.background, state.cvd_mode);
            let sample_h = (ui.available_height() - 44.0).max(64.0);

            egui::Frame::new()
                .fill(sim_bg.to_color32())
                .stroke(Stroke::new(1.0, tokens.border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_min_height((sample_h - 22.0).max(48.0));
                    ui.label(
                        egui::RichText::new("Heading Sample (16pt)")
                            .size(15.0)
                            .strong()
                            .color(sim_fg.to_color32()),
                    );
                    ui.label(
                        egui::RichText::new("Body text readability & contrast check.")
                            .size(11.5)
                            .color(sim_fg.to_color32()),
                    );
                });

            ui.add_space(4.0);
            ads_segmented_control(
                ui,
                tokens,
                &mut state.cvd_mode,
                &[
                    (ColorBlindnessType::Normal, "Normal"),
                    (ColorBlindnessType::Protanopia, "Protan"),
                    (ColorBlindnessType::Deuteranopia, "Deutan"),
                    (ColorBlindnessType::Tritanopia, "Tritan"),
                ],
            );
                });
            },
        );

        // Right: Compact Contrast Matrix (up to 5x5)
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, avail_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ads_card(ui, tokens, |ui| {
                    ui.set_min_height((avail_h - 22.0).max(220.0));
            ui.label(egui::RichText::new("Palette Matrix").strong().size(13.0).color(tokens.text));
            ui.label(
                egui::RichText::new("Click cell to test pair")
                    .size(11.0)
                    .color(tokens.text_subtlest),
            );
            ui.add_space(6.0);

            let slice = &palette[..palette.len().min(5)];
            if slice.is_empty() {
                ui.label("Add colors to palette.");
                return;
            }

            let cell_w = ((ui.available_width() - (slice.len() as f32) * 3.0) / (slice.len() + 1) as f32).clamp(28.0, 42.0);
            let cell_h = ((ui.available_height() - (slice.len() as f32) * 3.0 - 22.0) / slice.len() as f32).clamp(26.0, 48.0);
            egui::Grid::new("contrast_matrix")
                .spacing(Vec2::splat(3.0))
                .show(ui, |ui| {
                    ui.label("");
                    for c in slice {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(cell_w, 18.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::same(3), c.to_color32());
                        ui.painter().rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, tokens.border), egui::StrokeKind::Inside);
                    }
                    ui.end_row();

                    for &row_c in slice {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(cell_w, cell_h), egui::Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::same(3), row_c.to_color32());
                        ui.painter().rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, tokens.border), egui::StrokeKind::Inside);

                        for &col_c in slice {
                            let ratio = row_c.contrast_ratio(col_c);
                            let (bg, fg) = if ratio >= 7.0 {
                                (tokens.success_subtlest, tokens.success_bold)
                            } else if ratio >= 4.5 {
                                (tokens.brand_subtlest, tokens.brand_text)
                            } else if ratio >= 3.0 {
                                (tokens.warning_subtlest, tokens.warning_bold)
                            } else {
                                (tokens.surface_sunken, tokens.text_subtlest)
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(format!("{:.1}", ratio))
                                    .size(9.5)
                                    .strong()
                                    .color(fg),
                            )
                            .fill(bg)
                            .corner_radius(CornerRadius::same(3))
                            .min_size(Vec2::new(cell_w, cell_h));
                            if ui.add(btn).clicked() {
                                state.foreground = row_c;
                                state.background = col_c;
                            }
                        }
                        ui.end_row();
                    }
                });
                });
            },
        );
    });
}

fn badge_pass_fail(ui: &mut egui::Ui, tokens: &AdsTokens, label: &str, pass: bool) {
    if pass {
        ads_lozenge(ui, &format!("PASS · {}", label), tokens.success_subtlest, tokens.success_bold);
    } else {
        ads_lozenge(ui, &format!("FAIL · {}", label), tokens.danger_subtlest, tokens.danger_bold);
    }
}
