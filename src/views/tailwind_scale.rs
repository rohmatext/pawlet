use crate::color_engine::{generate_tailwind_scale, ColorFormatMode, RgbColor, TailwindScale};
use crate::theme::{
    ads_card, ads_icon_button, ads_primary_button, ads_segmented_control, ads_well, AdsTokens,
};
use egui::{CornerRadius, Sense, Stroke, Vec2};
use egui_lucide::Lucide;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScaleKind {
    Brand,
    Neutral,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScaleExportKind {
    TailwindV4,
    CssVars,
}

pub struct TailwindScaleState {
    pub name: String,
    pub hex_input: String,
    pub scale_kind: ScaleKind,
    pub export_kind: ScaleExportKind,
    pub dark_preview: bool,
    rng_seed: u64,
    cached_scale: Option<(RgbColor, ScaleKind, TailwindScale)>,
}

impl Default for TailwindScaleState {
    fn default() -> Self {
        Self {
            name: "brand".to_string(),
            hex_input: "#0C66E4".to_string(),
            scale_kind: ScaleKind::Brand,
            export_kind: ScaleExportKind::TailwindV4,
            dark_preview: false,
            rng_seed: 0x9E37_79B9_7F4A_7C15,
            cached_scale: None,
        }
    }
}

impl TailwindScaleState {
    fn next_random_color(&mut self) -> RgbColor {
        // Simple deterministic xorshift64* PRNG for offline random hue/saturation/lightness
        self.rng_seed ^= self.rng_seed >> 12;
        self.rng_seed ^= self.rng_seed << 25;
        self.rng_seed ^= self.rng_seed >> 27;
        let v = self.rng_seed.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let h = (v % 360) as f32;
        let s = 0.55 + (((v >> 16) % 40) as f32 / 100.0);
        let l = 0.35 + (((v >> 32) % 35) as f32 / 100.0);
        RgbColor::from_hsl(h, s, l)
    }
}

pub enum TailwindScaleAction {
    None,
    SelectColor(RgbColor),
    PastedColor(RgbColor),
    Toast(String),
    AddColorToPalette(RgbColor),
    ReplacePalette(Vec<RgbColor>),
    CopyText(String),
}

pub fn show_tailwind_scale_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_color: &mut RgbColor,
    format_mode: ColorFormatMode,
    state: &mut TailwindScaleState,
) -> TailwindScaleAction {
    let mut action = TailwindScaleAction::None;
    let needs_recompute = match &state.cached_scale {
        Some((c, k, _)) => *c != *active_color || *k != state.scale_kind,
        None => true,
    };
    if needs_recompute {
        let computed = generate_tailwind_scale(*active_color, state.scale_kind == ScaleKind::Neutral);
        state.cached_scale = Some((*active_color, state.scale_kind, computed));
    }
    let scale = state.cached_scale.as_ref().unwrap().2.clone();

    if RgbColor::from_hex(&state.hex_input) != Some(*active_color) {
        state.hex_input = active_color.to_hex();
    }

    // Top Card: Base Color + 11-Stop 50–950 Strip (2 clean uncrowded rows <= 490px)
    ads_card(ui, tokens, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Tailwind 50–950").strong().size(12.5).color(tokens.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ads_icon_button(ui, Lucide::Copy, tokens.text_subtle, "Copy 50–950 Scale Code")
                    .clicked()
                {
                    let slug = if state.name.trim().is_empty() {
                        "brand"
                    } else {
                        state.name.trim()
                    };
                    let code = format_scale_export(slug, &scale.stops, state.export_kind, format_mode);
                    action = TailwindScaleAction::CopyText(code);
                }
                ads_segmented_control(
                    ui,
                    tokens,
                    &mut state.export_kind,
                    &[
                        (ScaleExportKind::TailwindV4, "TW4"),
                        (ScaleExportKind::CssVars, "CSS"),
                    ],
                );
                ads_segmented_control(
                    ui,
                    tokens,
                    &mut state.scale_kind,
                    &[(ScaleKind::Brand, "Brand"), (ScaleKind::Neutral, "Neutral")],
                );
            });
        });

        ui.horizontal(|ui| {
            let hex_resp = ui.add(
                egui::TextEdit::singleline(&mut state.hex_input)
                    .desired_width(74.0)
                    .font(egui::TextStyle::Monospace),
            );
            if hex_resp.changed() {
                if let Some(parsed) = RgbColor::from_hex(&state.hex_input) {
                    *active_color = parsed;
                    action = TailwindScaleAction::SelectColor(parsed);
                }
            }
            if ads_icon_button(
                ui,
                Lucide::ClipboardPaste,
                tokens.text_subtle,
                "Paste HEX from clipboard",
            )
            .clicked()
            {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    if let Ok(txt) = cb.get_text() {
                        if let Some(parsed) = RgbColor::from_hex(&txt) {
                            *active_color = parsed;
                            state.hex_input = parsed.to_hex();
                            action = TailwindScaleAction::PastedColor(parsed);
                        } else {
                            action = TailwindScaleAction::Toast(
                                "Clipboard does not contain a valid HEX color".to_string(),
                            );
                        }
                    } else {
                        action = TailwindScaleAction::Toast("Clipboard is empty".to_string());
                    }
                } else {
                    action = TailwindScaleAction::Toast("Unable to access clipboard".to_string());
                }
            }
            if ads_icon_button(
                ui,
                Lucide::Shuffle,
                tokens.text_subtle,
                "Generate random base color",
            )
            .clicked()
            {
                let rnd = state.next_random_color();
                *active_color = rnd;
                state.hex_input = rnd.to_hex();
                action = TailwindScaleAction::SelectColor(rnd);
            }
            ui.label(egui::RichText::new("Name").size(11.0).color(tokens.text_subtle));
            ui.add(
                egui::TextEdit::singleline(&mut state.name)
                    .desired_width(64.0)
                    .hint_text("brand"),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ads_primary_button(ui, tokens, "Apply All Stops")
                    .on_hover_text("Save all 11 stops (50–950) as active palette for Export & Contrast")
                    .clicked()
                {
                    let all_stops = scale.stops.iter().map(|&(_, c)| c).collect();
                    action = TailwindScaleAction::ReplacePalette(all_stops);
                }
            });
        });

        // 11-stop horizontal swatch strip inside a recessed well
        ads_well(ui, tokens, |ui| {
            let avail = ui.available_width();
            let sw_w = ((avail - 10.0 * 3.0) / 11.0).max(28.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for (idx, &(stop, color)) in scale.stops.iter().enumerate() {
                    let is_anchor = idx == scale.matched_index && state.scale_kind == ScaleKind::Brand;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 60.0), Sense::click());
                    ui.painter().rect_filled(r, CornerRadius::same(4), color.to_color32());
                    ui.painter().rect_stroke(
                        r,
                        CornerRadius::same(4),
                        Stroke::new(
                            if is_anchor { 2.0 } else { 1.0 },
                            if is_anchor { tokens.brand_bold } else { tokens.border },
                        ),
                        egui::StrokeKind::Inside,
                    );

                    let text_c = color.ideal_text_color();
                    ui.painter().text(
                        egui::pos2(r.center().x, r.min.y + 14.0),
                        egui::Align2::CENTER_CENTER,
                        format!("{}", stop),
                        egui::FontId::proportional(10.0),
                        text_c,
                    );
                    ui.painter().text(
                        egui::pos2(r.center().x, r.max.y - 13.0),
                        egui::Align2::CENTER_CENTER,
                        color.to_hex().trim_start_matches('#'),
                        egui::FontId::monospace(8.0),
                        text_c,
                    );
                    if is_anchor {
                        ui.painter().circle_filled(
                            egui::pos2(r.center().x, r.center().y),
                            3.0,
                            text_c,
                        );
                    }

                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        action = TailwindScaleAction::CopyText(color.format_css(format_mode));
                    }
                    if resp.secondary_clicked() {
                        action = TailwindScaleAction::AddColorToPalette(color);
                    }
                    resp.on_hover_text(format!(
                        "{} ({}) • Click: Copy • Right-click: Add to Palette",
                        stop,
                        color.format_css(format_mode)
                    ));
                }
            });
        });

        ui.label(
            egui::RichText::new(format!(
                "Anchored at {} • Click stop to copy, right-click to add",
                scale.stops[scale.matched_index].0
            ))
            .size(10.0)
            .color(tokens.text_subtlest),
        );
    });

    // Bottom Card: Live UI Component Preview powered by the 50–950 scale
    let rem_h = ui.available_height();
    ads_card(ui, tokens, |ui| {
        ui.set_min_height((rem_h - 22.0).max(110.0));
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Scale UI Preview").strong().size(12.0).color(tokens.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ads_segmented_control(
                    ui,
                    tokens,
                    &mut state.dark_preview,
                    &[(false, "Light UI"), (true, "Dark UI")],
                );
            });
        });

        ui.add_space(6.0);

        let s50 = scale.stops[0].1;
        let s100 = scale.stops[1].1;
        let s200 = scale.stops[2].1;
        let s400 = scale.stops[4].1;
        let s600 = scale.stops[6].1;
        let s700 = scale.stops[7].1;
        let s800 = scale.stops[8].1;
        let s950 = scale.stops[10].1;

        let (card_bg, card_border, heading_c, body_c, pill_bg, pill_fg) = if state.dark_preview {
            (s950, s800, s50, s200, s800, s100)
        } else {
            (s50, s200, s950, s700, s100, s700)
        };

        let fill_h = (ui.available_height() - 26.0).max(60.0);
        egui::Frame::new()
            .fill(card_bg.to_color32())
            .stroke(Stroke::new(1.0, card_border.to_color32()))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_height(fill_h);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            egui::Frame::new()
                                .fill(pill_bg.to_color32())
                                .corner_radius(CornerRadius::same(3))
                                .inner_margin(egui::Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("50–950 Tailwind v4")
                                            .size(10.0)
                                            .strong()
                                            .color(pill_fg.to_color32()),
                                    );
                                });
                            ui.label(
                                egui::RichText::new("Balanced Scale Preview")
                                    .strong()
                                    .size(13.0)
                                    .color(heading_c.to_color32()),
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(
                                "Surfaces, borders, badges, and primary actions automatically balanced across lightness.",
                            )
                            .size(11.0)
                            .color(body_c.to_color32()),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let cta_bg = if state.dark_preview { s400 } else { s600 };
                        let btn = egui::Button::new(
                            egui::RichText::new("Primary Action")
                                .size(11.5)
                                .strong()
                                .color(cta_bg.ideal_text_color()),
                        )
                        .fill(cta_bg.to_color32())
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(4));
                        let _ = ui.add(btn);
                    });
                });
            });
    });

    action
}

fn format_scale_export(
    name: &str,
    stops: &[(u16, RgbColor)],
    kind: ScaleExportKind,
    fmt: ColorFormatMode,
) -> String {
    match kind {
        ScaleExportKind::TailwindV4 => {
            let mut s = String::from("@theme {\n");
            for &(stop, c) in stops {
                s.push_str(&format!("  --color-{}-{}: {};\n", name, stop, c.format_css(fmt)));
            }
            s.push('}');
            s
        }
        ScaleExportKind::CssVars => {
            let mut s = String::from(":root {\n");
            for &(stop, c) in stops {
                s.push_str(&format!("  --{}-{}: {};\n", name, stop, c.format_css(fmt)));
            }
            s.push('}');
            s
        }
    }
}
