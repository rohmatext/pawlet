use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AdsThemeMode {
    Light,
    Dark,
}

/// Atlassian Design System (ADS) semantic color tokens with 3-tier surface depth.
#[derive(Clone, Copy, Debug)]
pub struct AdsTokens {
    pub mode: AdsThemeMode,
    pub surface: Color32,
    pub surface_sunken: Color32,
    pub surface_raised: Color32,
    pub surface_hovered: Color32,
    pub surface_pressed: Color32,
    pub border: Color32,
    pub border_bold: Color32,
    pub text: Color32,
    pub text_subtle: Color32,
    pub text_subtlest: Color32,
    pub text_inverse: Color32,
    pub brand_bold: Color32,
    pub brand_subtlest: Color32,
    pub brand_text: Color32,
    pub success_bold: Color32,
    pub success_subtlest: Color32,
    pub warning_bold: Color32,
    pub warning_subtlest: Color32,
    pub danger_bold: Color32,
    pub danger_subtlest: Color32,
}

impl AdsTokens {
    pub fn light() -> Self {
        Self {
            mode: AdsThemeMode::Light,
            surface: Color32::from_rgb(248, 249, 251),          // #F8F9FB (Shell / Rail)
            surface_sunken: Color32::from_rgb(239, 241, 245),   // #EFF1F5 (Recessed Canvas / Wells)
            surface_raised: Color32::from_rgb(255, 255, 255),   // #FFFFFF (Elevated Cards)
            surface_hovered: Color32::from_rgb(232, 235, 240),  // #E8EBF0
            surface_pressed: Color32::from_rgb(220, 224, 231),  // #DCE0E7
            border: Color32::from_rgb(222, 226, 232),           // #DEE2E8
            border_bold: Color32::from_rgb(133, 144, 162),      // #8590A2
            text: Color32::from_rgb(23, 43, 77),                // #172B4D
            text_subtle: Color32::from_rgb(68, 84, 111),        // #44546F
            text_subtlest: Color32::from_rgb(98, 111, 134),     // #626F86
            text_inverse: Color32::from_rgb(255, 255, 255),     // #FFFFFF
            brand_bold: Color32::from_rgb(5, 150, 105),         // #059669 (Emerald 600)
            brand_subtlest: Color32::from_rgb(236, 253, 245),   // #ECFDF5 (Emerald 50)
            brand_text: Color32::from_rgb(4, 120, 87),          // #047857 (Emerald 700)
            success_bold: Color32::from_rgb(31, 132, 90),       // #1F845A
            success_subtlest: Color32::from_rgb(220, 255, 241), // #DCFFF1
            warning_bold: Color32::from_rgb(229, 105, 16),      // #E56910
            warning_subtlest: Color32::from_rgb(255, 247, 214), // #FFF7D6
            danger_bold: Color32::from_rgb(201, 55, 44),        // #C9372C
            danger_subtlest: Color32::from_rgb(255, 236, 235),  // #FFECEB
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: AdsThemeMode::Dark,
            surface: Color32::from_rgb(24, 28, 32),             // #181C20 (Shell / Rail)
            surface_sunken: Color32::from_rgb(17, 20, 23),      // #111417 (Recessed Canvas / Wells)
            surface_raised: Color32::from_rgb(33, 38, 44),      // #21262C (Elevated Cards)
            surface_hovered: Color32::from_rgb(44, 51, 59),     // #2C333B
            surface_pressed: Color32::from_rgb(56, 65, 74),     // #38414A
            border: Color32::from_rgb(48, 55, 64),              // #303740
            border_bold: Color32::from_rgb(115, 132, 150),      // #738496
            text: Color32::from_rgb(205, 216, 228),             // #CDD8E4
            text_subtle: Color32::from_rgb(159, 173, 188),      // #9FADBC
            text_subtlest: Color32::from_rgb(130, 145, 162),    // #8291A2
            text_inverse: Color32::from_rgb(17, 20, 23),        // #111417
            brand_bold: Color32::from_rgb(52, 211, 153),        // #34D399 (Emerald 400)
            brand_subtlest: Color32::from_rgb(6, 78, 59),       // #064E3B (Emerald 900)
            brand_text: Color32::from_rgb(110, 231, 183),       // #6EE7B7 (Emerald 300)
            success_bold: Color32::from_rgb(75, 206, 151),      // #4BCE97
            success_subtlest: Color32::from_rgb(28, 51, 41),    // #1C3329
            warning_bold: Color32::from_rgb(254, 163, 98),      // #FEA362
            warning_subtlest: Color32::from_rgb(51, 46, 27),    // #332E1B
            danger_bold: Color32::from_rgb(248, 113, 104),      // #F87168
            danger_subtlest: Color32::from_rgb(66, 34, 31),     // #42221F
        }
    }

    pub fn for_mode(mode: AdsThemeMode) -> Self {
        match mode {
            AdsThemeMode::Light => Self::light(),
            AdsThemeMode::Dark => Self::dark(),
        }
    }
}

pub fn apply_ads_theme(ctx: &egui::Context, tokens: &AdsTokens) {
    let egui_theme = match tokens.mode {
        AdsThemeMode::Light => egui::Theme::Light,
        AdsThemeMode::Dark => egui::Theme::Dark,
    };
    ctx.set_theme(egui_theme);
    let mut style = (*ctx.style_of(egui_theme)).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.window_margin = Margin::same(8);
    style.spacing.interact_size = egui::vec2(26.0, 24.0);

    let mut visuals = match tokens.mode {
        AdsThemeMode::Light => Visuals::light(),
        AdsThemeMode::Dark => Visuals::dark(),
    };

    visuals.window_fill = tokens.surface_raised;
    visuals.panel_fill = tokens.surface_sunken;
    visuals.faint_bg_color = tokens.surface_hovered;
    visuals.extreme_bg_color = tokens.surface_sunken;
    visuals.code_bg_color = tokens.surface_hovered;

    visuals.window_stroke = Stroke::new(1.0, tokens.border);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.window_shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(if tokens.mode == AdsThemeMode::Light { 26 } else { 90 }),
    };

    visuals.widgets.noninteractive.bg_fill = tokens.surface_raised;
    visuals.widgets.noninteractive.weak_bg_fill = tokens.surface_sunken;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, tokens.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, tokens.text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);

    visuals.widgets.inactive.bg_fill = tokens.surface_hovered;
    visuals.widgets.inactive.weak_bg_fill = tokens.surface_hovered;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, tokens.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
    visuals.widgets.inactive.expansion = 0.0;

    visuals.widgets.hovered.bg_fill = tokens.surface_pressed;
    visuals.widgets.hovered.weak_bg_fill = tokens.surface_pressed;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, tokens.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = tokens.surface_pressed;
    visuals.widgets.active.weak_bg_fill = tokens.surface_pressed;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, tokens.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(4);
    visuals.widgets.active.expansion = 0.0;

    visuals.selection.bg_fill = tokens.brand_subtlest;
    visuals.selection.stroke = Stroke::new(1.5, tokens.brand_bold);

    style.visuals = visuals;
    ctx.set_style_of(egui_theme, style);
}

/// Elevated ADS Card container with uniform 10px padding and crisp 1px border.
pub fn ads_card(ui: &mut egui::Ui, tokens: &AdsTokens, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tokens.surface_raised)
        .stroke(Stroke::new(1.0, tokens.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_width(w);
            ui.set_max_width(w);
            add_contents(ui);
        });
}

/// Recessed well container inside cards for inputs, swatch strips, or previews.
pub fn ads_well(ui: &mut egui::Ui, tokens: &AdsTokens, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tokens.surface_sunken)
        .stroke(Stroke::new(1.0, tokens.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(8))
        .show(ui, add_contents);
}

/// ADS Lozenge (status pill) helper.
pub fn ads_lozenge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).strong().color(fg));
        });
}

/// ADS Primary CTA Button helper.
pub fn ads_primary_button(ui: &mut egui::Ui, tokens: &AdsTokens, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .color(tokens.text_inverse)
            .strong(),
    )
    .fill(tokens.brand_bold)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(4));
    ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// ADS Segmented Control (tactile recessed track + elevated pill for active option).
pub fn ads_segmented_control<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    current: &mut T,
    options: &[(T, &str)],
) {
    let is_rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
    egui::Frame::new()
        .fill(tokens.surface_sunken)
        .stroke(Stroke::new(1.0, tokens.border))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let mut draw_btn = |ui: &mut egui::Ui, val: T, label: &str| {
                let selected = *current == val;
                let (fill, fg, stroke) = if selected {
                    (
                        tokens.surface_raised,
                        tokens.brand_text,
                        Stroke::new(1.0, tokens.border),
                    )
                } else {
                    (Color32::TRANSPARENT, tokens.text_subtle, Stroke::NONE)
                };
                let btn = egui::Button::new(
                    egui::RichText::new(label).size(10.5).strong().color(fg),
                )
                .fill(fill)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(4));
                let resp = ui
                    .add(btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    *current = val;
                }
            };

            if is_rtl {
                for &(val, label) in options.iter().rev() {
                    draw_btn(ui, val, label);
                }
            } else if ui.layout().is_horizontal() {
                for &(val, label) in options {
                    draw_btn(ui, val, label);
                }
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for &(val, label) in options {
                        draw_btn(ui, val, label);
                    }
                });
            }
        });
}
