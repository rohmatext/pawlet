use crate::color_engine::{generate_variations, mix_colors, MixSpace, RgbColor};
use crate::theme::{
    ads_card, ads_lozenge, ads_primary_button, ads_range_usize, ads_segmented_control, ads_well,
    AdsTokens,
};
use egui::{CornerRadius, Sense, Stroke, Vec2};

pub struct MixerVariationsState {
    pub color_a: RgbColor,
    pub color_b: RgbColor,
    pub steps: usize,
    pub mix_space: MixSpace,
}

impl Default for MixerVariationsState {
    fn default() -> Self {
        Self {
            color_a: RgbColor::new(12, 102, 228),
            color_b: RgbColor::new(31, 132, 90),
            steps: 7,
            mix_space: MixSpace::HslShortest,
        }
    }
}

pub enum MixerAction {
    None,
    SelectColor(RgbColor),
    AddColorToPalette(RgbColor),
    ReplacePalette(Vec<RgbColor>),
}

pub fn show_mixer_variations_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_color: &mut RgbColor,
    state: &mut MixerVariationsState,
) -> MixerAction {
    let mut action = MixerAction::None;

    let mixed = mix_colors(state.color_a, state.color_b, state.steps, state.mix_space);

    ads_card(ui, tokens, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Color Mixer").strong().size(12.5).color(tokens.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ads_primary_button(ui, tokens, "Save Palette")
                    .on_hover_text("Save mixed colors as active palette for Export & Contrast")
                    .clicked()
                {
                    action = MixerAction::ReplacePalette(mixed.clone());
                }
                ads_segmented_control(
                    ui,
                    tokens,
                    &mut state.mix_space,
                    &[(MixSpace::HslShortest, "HSL"), (MixSpace::Rgb, "RGB")],
                );
            });
        });
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(egui::RichText::new("Start").size(10.5).strong().color(tokens.text_subtle));
            let mut ca = state.color_a.to_color32();
            if ui.color_edit_button_srgba(&mut ca).changed() {
                state.color_a = RgbColor::from_color32(ca);
            }
            ui.label(egui::RichText::new(state.color_a.to_hex()).monospace().size(10.5));
            if ui
                .button("← Active")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Copy current active color to Start")
                .clicked()
            {
                state.color_a = *active_color;
            }

            ui.add_space(6.0);
            ui.label(egui::RichText::new("End").size(10.5).strong().color(tokens.text_subtle));
            let mut cb = state.color_b.to_color32();
            if ui.color_edit_button_srgba(&mut cb).changed() {
                state.color_b = RgbColor::from_color32(cb);
            }
            ui.label(egui::RichText::new(state.color_b.to_hex()).monospace().size(10.5));
            if ui
                .button("← Active")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Copy current active color to End")
                .clicked()
            {
                state.color_b = *active_color;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ads_lozenge(
                    ui,
                    &state.steps.to_string(),
                    tokens.surface_sunken,
                    tokens.text,
                );
                ads_range_usize(ui, tokens, &mut state.steps, 3..=12, 68.0);
                ui.label(egui::RichText::new("Steps").size(10.5).color(tokens.text_subtle));
            });
        });

        ui.add_space(6.0);

        ads_well(ui, tokens, |ui| {
            ui.horizontal(|ui| {
                let avail = ui.available_width();
                let sw_w = ((avail - (mixed.len() as f32 - 1.0) * 4.0) / mixed.len() as f32).max(26.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                for &c in &mixed {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 32.0), Sense::click());
                    ui.painter().rect_filled(r, CornerRadius::same(4), c.to_color32());
                    ui.painter().rect_stroke(
                        r,
                        CornerRadius::same(4),
                        Stroke::new(1.0, tokens.border),
                        egui::StrokeKind::Inside,
                    );
                    if sw_w >= 46.0 {
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            c.to_hex(),
                            egui::FontId::monospace(8.5),
                            c.ideal_text_color(),
                        );
                    }
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        *active_color = c;
                        action = MixerAction::SelectColor(c);
                    }
                    if resp.secondary_clicked() {
                        action = MixerAction::AddColorToPalette(c);
                    }
                    resp.on_hover_text(format!("{} • Click: Select • Right-click: Add", c.to_hex()));
                }
            });
        });
    });

    let rem_h = ui.available_height();
    ads_card(ui, tokens, |ui| {
        ui.set_min_height((rem_h - 22.0).max(150.0));
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Variations").strong().size(12.5).color(tokens.text));
            ui.label(
                egui::RichText::new(format!("({})", active_color.to_hex()))
                    .monospace()
                    .size(10.5)
                    .color(tokens.text_subtlest),
            );
        });
        ui.add_space(8.0);

        let vars = generate_variations(*active_color);
        let rows: [(&str, &[RgbColor]); 3] = [
            ("Tints", &vars.tints),
            ("Shades", &vars.shades),
            ("Hues", &vars.hue_shifts),
        ];

        let row_h = ((ui.available_height() - 16.0 - 2.0 * 10.0) / 3.0).clamp(26.0, 42.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        for (label, list) in rows {
            ui.horizontal(|ui| {
                let (lbl_r, _) = ui.allocate_exact_size(Vec2::new(50.0, row_h), Sense::hover());
                ui.painter().text(
                    egui::pos2(lbl_r.min.x, lbl_r.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::proportional(10.5),
                    tokens.text_subtle,
                );
                let avail = ui.available_width();
                let sw_w = ((avail - (list.len() as f32 - 1.0) * 3.0) / list.len().max(1) as f32).max(24.0);
                ui.spacing_mut().item_spacing.x = 3.0;
                for &c in list {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, row_h), Sense::click());
                    ui.painter().rect_filled(r, CornerRadius::same(3), c.to_color32());
                    ui.painter().rect_stroke(
                        r,
                        CornerRadius::same(3),
                        Stroke::new(1.0, tokens.border),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        c.to_hex(),
                        egui::FontId::monospace(8.5),
                        c.ideal_text_color(),
                    );
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        *active_color = c;
                        action = MixerAction::SelectColor(c);
                    }
                    if resp.secondary_clicked() {
                        action = MixerAction::AddColorToPalette(c);
                    }
                }
            });
        }
    });

    action
}
