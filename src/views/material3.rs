use crate::color_engine::{generate_material3_scheme, ColorFormatMode, Material3Scheme, RgbColor};
use crate::theme::{
    ads_card, ads_icon_button, ads_primary_button, ads_segmented_control, ads_well, AdsTokens,
};
use egui::{CornerRadius, Sense, Stroke, Vec2};
use egui_lucide::Lucide;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum M3ExportKind {
    TailwindV4,
    CssVars,
}

pub struct Material3State {
    pub hex_input: String,
    pub dark_mode: bool,
    pub export_kind: M3ExportKind,
    cached_scheme: Option<(RgbColor, bool, Material3Scheme)>,
}

impl Default for Material3State {
    fn default() -> Self {
        Self {
            hex_input: "#0C66E4".to_string(),
            dark_mode: false,
            export_kind: M3ExportKind::TailwindV4,
            cached_scheme: None,
        }
    }
}

pub enum Material3Action {
    None,
    SelectColor(RgbColor),
    PastedColor(RgbColor),
    Toast(String),
    AddColorToPalette(RgbColor),
    ReplacePalette(Vec<RgbColor>),
    CopyText(String),
}

pub fn show_material3_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_color: &mut RgbColor,
    format_mode: ColorFormatMode,
    state: &mut Material3State,
) -> Material3Action {
    let mut action = Material3Action::None;

    if RgbColor::from_hex(&state.hex_input) != Some(*active_color) {
        state.hex_input = active_color.to_hex();
    }

    let needs_recompute = match &state.cached_scheme {
        Some((c, d, _)) => *c != *active_color || *d != state.dark_mode,
        None => true,
    };
    if needs_recompute {
        let computed = generate_material3_scheme(*active_color, state.dark_mode);
        state.cached_scheme = Some((*active_color, state.dark_mode, computed));
    }
    let scheme = state.cached_scheme.as_ref().unwrap().2.clone();

    // Top Card: Seed + Scheme Roles (2 clean header rows + uniform 6px 2x5 role grid)
    ads_card(ui, tokens, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Material 3").strong().size(12.5).color(tokens.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ads_icon_button(ui, Lucide::Copy, tokens.text_subtle, "Copy M3 Scheme Code")
                    .clicked()
                {
                    let code = format_m3_export(&scheme, state.export_kind, format_mode);
                    action = Material3Action::CopyText(code);
                }
                ads_segmented_control(
                    ui,
                    tokens,
                    &mut state.export_kind,
                    &[(M3ExportKind::TailwindV4, "TW4"), (M3ExportKind::CssVars, "CSS")],
                );
                ads_segmented_control(
                    ui,
                    tokens,
                    &mut state.dark_mode,
                    &[(false, "Light"), (true, "Dark")],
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
                    action = Material3Action::SelectColor(parsed);
                }
            }
            if ads_icon_button(
                ui,
                Lucide::ClipboardPaste,
                tokens.text_subtle,
                "Paste Seed HEX",
            )
            .clicked()
            {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    if let Ok(txt) = cb.get_text() {
                        if let Some(parsed) = RgbColor::from_hex(&txt) {
                            *active_color = parsed;
                            state.hex_input = parsed.to_hex();
                            action = Material3Action::PastedColor(parsed);
                        } else {
                            action = Material3Action::Toast(
                                "Clipboard does not contain a valid HEX color".to_string(),
                            );
                        }
                    } else {
                        action = Material3Action::Toast("Clipboard is empty".to_string());
                    }
                } else {
                    action = Material3Action::Toast("Unable to access clipboard".to_string());
                }
            }
            ui.label(
                egui::RichText::new("Click role to copy • Right-click to add")
                    .size(10.0)
                    .color(tokens.text_subtlest),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ads_primary_button(ui, tokens, "Apply Roles").clicked() {
                    let key = vec![
                        scheme.roles[0].color, // Primary
                        scheme.roles[2].color, // Secondary
                        scheme.roles[4].color, // Tertiary
                        scheme.roles[6].color, // Surface
                        scheme.roles[8].color, // Error
                    ];
                    action = Material3Action::ReplacePalette(key);
                }
            });
        });

        // 2x5 Grid of Material 3 Role Cards with uniform 6px horizontal & vertical gap
        let grid_gap = 6.0;
        let card_w = ((ui.available_width() - 4.0 * grid_gap) / 5.0).floor();
        for row in 0..2 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = grid_gap;
                for col in 0..5 {
                    let role = &scheme.roles[row * 5 + col];
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(card_w, 32.0), Sense::click());
                    ui.painter().rect_filled(r, CornerRadius::same(4), role.color.to_color32());
                    ui.painter().rect_stroke(
                        r,
                        CornerRadius::same(4),
                        Stroke::new(1.0, tokens.border),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        egui::pos2(r.min.x + 5.0, r.min.y + 9.0),
                        egui::Align2::LEFT_CENTER,
                        role.name,
                        egui::FontId::proportional(9.0),
                        role.on_color.to_color32(),
                    );
                    ui.painter().text(
                        egui::pos2(r.min.x + 5.0, r.max.y - 9.0),
                        egui::Align2::LEFT_CENTER,
                        role.color.to_hex(),
                        egui::FontId::monospace(8.5),
                        role.on_color.to_color32(),
                    );
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        action = Material3Action::CopyText(role.color.format_css(format_mode));
                    }
                    if resp.secondary_clicked() {
                        action = Material3Action::AddColorToPalette(role.color);
                    }
                    resp.on_hover_text(format!(
                        "{} ({}) • Click: Copy • Right-click: Add",
                        role.name,
                        role.color.format_css(format_mode)
                    ));
                }
            });
        }
    });

    // Bottom Card: Tonal Palettes (0..100)
    let rem_h = ui.available_height();
    ads_card(ui, tokens, |ui| {
        ui.set_min_height((rem_h - 22.0).max(120.0));
        ui.label(egui::RichText::new("Tonal Palettes (0 – 100)").strong().size(12.0).color(tokens.text));
        ui.add_space(4.0);

        let strips: [(&str, &[(u8, RgbColor)]); 4] = [
            ("Primary", &scheme.tonal_primary),
            ("Secondary", &scheme.tonal_secondary),
            ("Tertiary", &scheme.tonal_tertiary),
            ("Neutral", &scheme.tonal_neutral),
        ];

        let well_h = (ui.available_height() - 18.0).max(88.0);
        let row_h = ((well_h - 3.0 * 6.0) / 4.0).clamp(18.0, 28.0);
        ads_well(ui, tokens, |ui| {
            for (label, tones) in strips {
                ui.horizontal(|ui| {
                    let (lbl_r, _) = ui.allocate_exact_size(Vec2::new(64.0, row_h), Sense::hover());
                    ui.painter().text(
                        egui::pos2(lbl_r.min.x, lbl_r.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(10.5),
                        tokens.text_subtle,
                    );
                    let avail = ui.available_width();
                    let sw_w = ((avail - (tones.len() as f32 - 1.0) * 2.0) / tones.len() as f32).max(16.0);
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for &(tone, c) in tones {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, row_h), Sense::click());
                        ui.painter().rect_filled(r, CornerRadius::same(3), c.to_color32());
                        if tone >= 95 {
                            ui.painter().rect_stroke(
                                r,
                                CornerRadius::same(3),
                                Stroke::new(0.8, tokens.border),
                                egui::StrokeKind::Inside,
                            );
                        }
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{}", tone),
                            egui::FontId::proportional(8.5),
                            c.ideal_text_color(),
                        );
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            action = Material3Action::CopyText(c.format_css(format_mode));
                        }
                        if resp.secondary_clicked() {
                            action = Material3Action::AddColorToPalette(c);
                        }
                        resp.on_hover_text(format!("{} Tone {} ({})", label, tone, c.to_hex()));
                    }
                });
            }
        });
    });

    action
}

fn format_m3_export(scheme: &Material3Scheme, kind: M3ExportKind, fmt: ColorFormatMode) -> String {
    match kind {
        M3ExportKind::TailwindV4 => {
            let mut s = String::from("@theme {\n");
            for role in &scheme.roles {
                s.push_str(&format!(
                    "  --color-m3-{}: {};\n  --color-m3-on-{}: {};\n",
                    role.css_var,
                    role.color.format_css(fmt),
                    role.css_var,
                    role.on_color.format_css(fmt)
                ));
            }
            s.push('}');
            s
        }
        M3ExportKind::CssVars => {
            let mut s = String::from(":root {\n");
            for role in &scheme.roles {
                s.push_str(&format!(
                    "  --md-sys-color-{}: {};\n  --md-sys-color-on-{}: {};\n",
                    role.css_var,
                    role.color.format_css(fmt),
                    role.css_var,
                    role.on_color.format_css(fmt)
                ));
            }
            s.push('}');
            s
        }
    }
}
