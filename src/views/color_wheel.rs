use crate::color_engine::{generate_harmony, ColorFormatMode, HarmonyMode, RgbColor};
use crate::theme::{ads_card, ads_lozenge, ads_segmented_control, AdsTokens};
use egui::{Color32, ColorImage, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, TextureHandle, TextureOptions, Vec2};
use egui_lucide::Lucide;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WheelStyle {
    Concentric,
    Segmented12,
    Smooth,
}

pub struct WheelViewState {
    pub wheel_style: WheelStyle,
    pub harmony_mode: HarmonyMode,
    pub spread: f32,
    pub hex_input: String,
    pub excluded_slots: [bool; 6],
    drag_last_angle: Option<f32>,
    wheel_texture: Option<TextureHandle>,
    cached_value: f32,
    cached_rings_key: Option<(Pos2, f32, f32)>,
    cached_rings_shapes: Vec<Shape>,
}

impl Default for WheelViewState {
    fn default() -> Self {
        Self {
            wheel_style: WheelStyle::Concentric,
            harmony_mode: HarmonyMode::Triadic,
            spread: 30.0,
            hex_input: "#0C66E4".to_string(),
            excluded_slots: [false; 6],
            drag_last_angle: None,
            wheel_texture: None,
            cached_value: -1.0,
            cached_rings_key: None,
            cached_rings_shapes: Vec::new(),
        }
    }
}

impl WheelViewState {
    fn ensure_wheel_texture(&mut self, ctx: &egui::Context, value: f32) -> &TextureHandle {
        if self.wheel_texture.is_none() || (self.cached_value - value).abs() > 0.02 {
            let size = 210usize;
            let mut pixels = vec![Color32::TRANSPARENT; size * size];
            let center = size as f32 / 2.0;
            let radius = center - 2.0;

            for y in 0..size {
                for x in 0..size {
                    let dx = x as f32 - center;
                    let dy = y as f32 - center;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist <= radius {
                        let sat = (dist / radius).clamp(0.0, 1.0);
                        let angle = dy.atan2(dx).to_degrees().rem_euclid(360.0);
                        let c = RgbColor::from_hsv(angle, sat, value);
                        let alpha = if dist > radius - 1.5 {
                            ((radius - dist) / 1.5 * 255.0).clamp(0.0, 255.0) as u8
                        } else {
                            255
                        };
                        pixels[y * size + x] = Color32::from_rgba_unmultiplied(c.r, c.g, c.b, alpha);
                    }
                }
            }

            let img = ColorImage::new([size, size], pixels);
            self.wheel_texture = Some(ctx.load_texture("color_wheel_tex", img, TextureOptions::LINEAR));
            self.cached_value = value;
        }
        self.wheel_texture.as_ref().unwrap()
    }
}

pub enum WheelAction {
    None,
    SelectColor(RgbColor),
    AddColorToPalette(RgbColor),
    ReplacePalette(Vec<RgbColor>),
    CopyText(String),
    StartEyedropper,
}

fn wedge_polygon(
    center: Pos2,
    r_inner: f32,
    r_outer: f32,
    start_deg: f32,
    end_deg: f32,
    segments: usize,
) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity((segments + 1) * 2);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = (start_deg + (end_deg - start_deg) * t).to_radians();
        pts.push(Pos2::new(center.x + a.cos() * r_outer, center.y + a.sin() * r_outer));
    }
    for i in (0..=segments).rev() {
        let t = i as f32 / segments as f32;
        let a = (start_deg + (end_deg - start_deg) * t).to_radians();
        pts.push(Pos2::new(center.x + a.cos() * r_inner, center.y + a.sin() * r_inner));
    }
    pts
}

pub fn show_wheel_view(
    ui: &mut egui::Ui,
    tokens: &AdsTokens,
    active_color: &mut RgbColor,
    format_mode: &mut ColorFormatMode,
    state: &mut WheelViewState,
) -> WheelAction {
    let mut action = WheelAction::None;
    let (mut h, mut s, mut v) = active_color.to_hsv();
    if v < 0.05 {
        v = 0.9;
    }
    if s < 0.05 {
        s = 0.85;
    }

    let scheme_colors = generate_harmony(h, s, v, state.harmony_mode, state.spread);
    let avail_h = ui.available_height();
    let (temp, role) = active_color.color_theory_info();

    let gap = 8.0;
    let total_w = ui.available_width();
    let left_w = ((total_w - gap) * 0.5).floor();
    let right_w = total_w - left_w - gap;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(gap);
        // Left Column: ColorSchemer Wheel
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, avail_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(gap);
                ads_card(ui, tokens, |ui| {
                    ui.set_min_height((avail_h - 22.0).max(220.0));
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Wheel").strong().size(12.0).color(tokens.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().button_padding = Vec2::new(6.0, 3.0);
                            ads_segmented_control(
                                ui,
                                tokens,
                                &mut state.wheel_style,
                                &[
                                    (WheelStyle::Concentric, "Rings"),
                                    (WheelStyle::Segmented12, "Wedge"),
                                    (WheelStyle::Smooth, "Smooth"),
                                ],
                            );
                        });
                    });
                    ui.add_space(6.0);

                    let wheel_size = 180.0;
            ui.vertical_centered(|ui| {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(wheel_size), Sense::click_and_drag());
                let center = rect.center();
                let radius = wheel_size / 2.0 - 8.0;

                // Recessed studio dial bezel around the wheel
                ui.painter().circle_filled(center, radius + 5.0, tokens.surface_sunken);
                ui.painter().circle_stroke(center, radius + 5.0, Stroke::new(1.0, tokens.border));

                match state.wheel_style {
                    WheelStyle::Concentric => {
                        // Cache the 60 concentric shapes per (center, radius, value) to avoid per-frame trig allocations
                        let needs_rebuild = match state.cached_rings_key {
                            Some((c0, r0, v0)) => {
                                (c0 - center).length_sq() > 0.01
                                    || (r0 - radius).abs() > 0.1
                                    || (v0 - v).abs() > 0.01
                            }
                            None => true,
                        };
                        if needs_rebuild {
                            state.cached_rings_shapes.clear();
                            let rings = 5usize;
                            let ring_sats = [0.16_f32, 0.34, 0.54, 0.76, 1.0];
                            for ring_idx in (0..rings).rev() {
                                let r_out = radius * ((ring_idx + 1) as f32 / rings as f32);
                                let r_in = radius * (ring_idx as f32 / rings as f32);
                                let sat = ring_sats[ring_idx];
                                for sec in 0..12 {
                                    let start_deg = -90.0 + (sec as f32 * 30.0) - 15.0;
                                    let end_deg = start_deg + 30.0;
                                    let cell_h = (sec as f32 * 30.0).rem_euclid(360.0);
                                    let cell_c = RgbColor::from_hsv(cell_h, sat, v);
                                    let pts = wedge_polygon(center, r_in, r_out, start_deg, end_deg, 6);
                                    state.cached_rings_shapes.push(Shape::convex_polygon(
                                        pts,
                                        cell_c.to_color32(),
                                        Stroke::NONE,
                                    ));
                                }
                            }
                            state.cached_rings_key = Some((center, radius, v));
                        }
                        ui.painter().extend(state.cached_rings_shapes.iter().cloned());

                        // Drag or click anywhere on the concentric wheel to set hue & saturation
                        if response.dragged() || response.clicked() {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let delta = pos - center;
                                let dist = delta.length().min(radius);
                                h = (delta.y.atan2(delta.x).to_degrees() + 90.0).rem_euclid(360.0);
                                s = (dist / radius).clamp(0.08, 1.0);
                                let updated = RgbColor::from_hsv(h, s, v);
                                *active_color = updated;
                                state.hex_input = updated.to_hex();
                                action = WheelAction::SelectColor(updated);
                            }
                        }

                        // Draw white radial harmony lines & circular handles for included scheme colors
                        for (idx, &c) in scheme_colors.iter().enumerate() {
                            if state.excluded_slots.get(idx).copied().unwrap_or(false) {
                                continue;
                            }
                            let (ch, cs, _) = c.to_hsv();
                            let rad = (ch - 90.0).to_radians();
                            let r = (cs * radius).clamp(radius * 0.12, radius - 6.0);
                            let node_pos = Pos2::new(center.x + rad.cos() * r, center.y + rad.sin() * r);
                            ui.painter().line_segment(
                                [center, node_pos],
                                Stroke::new(2.0, Color32::WHITE),
                            );
                            if idx == 0 {
                                ui.painter().circle_filled(node_pos, 7.5, Color32::WHITE);
                                ui.painter().circle_stroke(node_pos, 7.5, Stroke::new(1.8, tokens.brand_bold));
                                ui.painter().circle_filled(node_pos, 3.0, c.to_color32());
                            } else {
                                ui.painter().circle_filled(node_pos, 5.5, Color32::WHITE);
                                ui.painter().circle_stroke(node_pos, 5.5, Stroke::new(1.0, Color32::from_black_alpha(60)));
                            }
                        }
                        ui.painter().circle_filled(center, 3.0, Color32::WHITE);
                    }
                    WheelStyle::Segmented12 => {
                        let r_mid = radius * 0.54;
                        let r_pop = radius + 6.0;
                        let stroke_color = if tokens.mode == crate::theme::AdsThemeMode::Light {
                            Color32::from_rgb(35, 45, 65)
                        } else {
                            Color32::from_rgb(20, 24, 28)
                        };

                        // Determine which of the 12 wedges belong to the selected HarmonyMode
                        // Each entry is (wedge_idx, scheme_slot_idx)
                        let active_wedges: &[(usize, usize)] = match state.harmony_mode {
                            HarmonyMode::None => &[(0, 0)],
                            HarmonyMode::Complementary => &[(0, 0), (6, 2)],
                            HarmonyMode::SplitComplementary => &[(0, 0), (5, 1), (7, 2)],
                            HarmonyMode::Analogous => &[(11, 1), (0, 2), (1, 3)],
                            HarmonyMode::Triadic => &[(0, 0), (4, 1), (8, 2)],
                            HarmonyMode::Tetradic => &[(0, 0), (2, 1), (6, 2), (8, 3)],
                            HarmonyMode::Square => &[(0, 0), (3, 1), (6, 2), (9, 3)],
                            HarmonyMode::Monochromatic => &[(0, 2)],
                        };

                        // Drag anywhere on the 12-wedge wheel to rotate the hue smoothly
                        if response.dragged() {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let delta = pos - center;
                                let angle = delta.y.atan2(delta.x).to_degrees();
                                if let Some(prev) = state.drag_last_angle {
                                    let mut diff = angle - prev;
                                    if diff > 180.0 {
                                        diff -= 360.0;
                                    } else if diff < -180.0 {
                                        diff += 360.0;
                                    }
                                    h = (h + diff).rem_euclid(360.0);
                                    let updated = RgbColor::from_hsv(h, s, v);
                                    *active_color = updated;
                                    state.hex_input = updated.to_hex();
                                    action = WheelAction::SelectColor(updated);
                                }
                                state.drag_last_angle = Some(angle);
                            }
                        } else {
                            state.drag_last_angle = None;
                        }

                        // Draw non-active wedges first, then active (non-excluded) harmony wedges on top
                        let mut wedge_colors = [RgbColor::new(0, 0, 0); 12];
                        for i in 0..12 {
                            let wh = (h + i as f32 * 30.0).rem_euclid(360.0);
                            wedge_colors[i] = RgbColor::from_hsv(wh, s, v);
                        }

                        for pass in 0..2 {
                            for i in 0..12 {
                                let is_active = active_wedges
                                    .iter()
                                    .any(|&(wi, slot)| wi == i && !state.excluded_slots[slot]);
                                if (pass == 0 && is_active) || (pass == 1 && !is_active) {
                                    continue;
                                }
                                let wc = wedge_colors[i];
                                let start_deg = -90.0 + (i as f32 * 30.0) - 15.0;
                                let end_deg = start_deg + 30.0;
                                let r_out = if i == 0 && is_active {
                                    r_pop + 1.0
                                } else if is_active {
                                    r_pop - 1.0
                                } else {
                                    radius
                                };
                                let pts = wedge_polygon(center, r_mid, r_out, start_deg, end_deg, 8);
                                ui.painter().add(Shape::convex_polygon(
                                    pts,
                                    wc.to_color32(),
                                    Stroke::new(if is_active { 2.2 } else { 1.1 }, stroke_color),
                                ));
                            }
                        }

                        // Inner white/surface hub circle
                        ui.painter().circle_filled(center, r_mid - 1.5, tokens.surface);
                        ui.painter().circle_stroke(center, r_mid - 1.5, Stroke::new(1.2, stroke_color));

                        // 8 Inner Harmony / Matching Petals
                        let inner_angles = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];
                        let petal_r_in = radius * 0.16;
                        let petal_r_out = radius * 0.44;
                        let mut inner_colors = [RgbColor::new(0, 0, 0); 8];
                        for (idx, &ang) in inner_angles.iter().enumerate() {
                            let ih = (h + ang).rem_euclid(360.0);
                            let is_alt = idx % 2 == 1;
                            let ic = RgbColor::from_hsv(
                                ih,
                                if is_alt { (s * 0.65).clamp(0.15, 1.0) } else { s },
                                if is_alt { (v * 0.95).clamp(0.2, 1.0) } else { v },
                            );
                            inner_colors[idx] = ic;
                            let start_deg = -90.0 + ang - 12.0;
                            let end_deg = start_deg + 24.0;
                            let pts = wedge_polygon(center, petal_r_in, petal_r_out, start_deg, end_deg, 5);
                            ui.painter().add(Shape::convex_polygon(
                                pts,
                                ic.to_color32(),
                                Stroke::new(1.0, stroke_color),
                            ));
                        }

                        // Center dot
                        ui.painter().circle_filled(center, 4.0, tokens.border_bold);

                        // Click / right-click hit testing on wedges
                        if response.clicked() || response.secondary_clicked() {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let delta = pos - center;
                                let dist = delta.length();
                                let click_deg = (delta.y.atan2(delta.x).to_degrees() + 90.0).rem_euclid(360.0);
                                if dist >= r_mid && dist <= r_pop {
                                    let idx = (((click_deg + 15.0) / 30.0).floor() as usize) % 12;
                                    let picked = wedge_colors[idx];
                                    if response.secondary_clicked() {
                                        action = WheelAction::AddColorToPalette(picked);
                                    } else {
                                        *active_color = picked;
                                        state.hex_input = picked.to_hex();
                                        action = WheelAction::SelectColor(picked);
                                    }
                                } else if dist >= petal_r_in && dist <= petal_r_out {
                                    let idx = (((click_deg + 22.5) / 45.0).floor() as usize) % 8;
                                    let picked = inner_colors[idx];
                                    if response.secondary_clicked() {
                                        action = WheelAction::AddColorToPalette(picked);
                                    } else {
                                        *active_color = picked;
                                        state.hex_input = picked.to_hex();
                                        action = WheelAction::SelectColor(picked);
                                    }
                                }
                            }
                        }
                    }
                    WheelStyle::Smooth => {
                        let tex_id = state.ensure_wheel_texture(ui.ctx(), v).id();
                        ui.painter().image(
                            tex_id,
                            rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.painter().circle_stroke(center, radius, Stroke::new(1.2, tokens.border));

                        if response.dragged() || response.clicked() {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let delta = pos - center;
                                let dist = delta.length().min(radius);
                                h = delta.y.atan2(delta.x).to_degrees().rem_euclid(360.0);
                                s = (dist / radius).clamp(0.0, 1.0);
                                let updated = RgbColor::from_hsv(h, s, v);
                                *active_color = updated;
                                state.hex_input = updated.to_hex();
                                action = WheelAction::SelectColor(updated);
                            }
                        }

                        let handle_positions: Vec<(Pos2, RgbColor)> = scheme_colors
                            .iter()
                            .map(|&c| {
                                let (ch, cs, _) = c.to_hsv();
                                let rad = ch.to_radians();
                                let r = cs * radius;
                                (Pos2::new(center.x + rad.cos() * r, center.y + rad.sin() * r), c)
                            })
                            .collect();

                        if let Some((base_pos, _)) = handle_positions.first() {
                            for (pos, _) in handle_positions.iter().skip(1) {
                                ui.painter().line_segment(
                                    [*base_pos, *pos],
                                    Stroke::new(1.2, Color32::from_white_alpha(190)),
                                );
                            }
                        }

                        for (idx, (pos, c)) in handle_positions.iter().enumerate() {
                            let r_handle = if idx == 0 { 8.0 } else { 6.0 };
                            ui.painter().circle_filled(*pos, r_handle + 1.5, Color32::WHITE);
                            ui.painter().circle_filled(*pos, r_handle, c.to_color32());
                            ui.painter().circle_stroke(
                                *pos,
                                r_handle + 1.5,
                                Stroke::new(if idx == 0 { 1.8 } else { 1.0 }, tokens.text),
                            );
                        }
                    }
                }
            });

            ui.add_space(6.0);
            // Row 1: Brightness slider + Rotate -15° / +15° (fits well within column width)
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Val").size(11.0).color(tokens.text_subtle));
                let slider_w = (ui.available_width() - 74.0).max(60.0);
                ui.spacing_mut().slider_width = slider_w;
                if ui.add(egui::Slider::new(&mut v, 0.05..=1.0).show_value(false)).changed() {
                    let updated = RgbColor::from_hsv(h, s, v);
                    *active_color = updated;
                    state.hex_input = updated.to_hex();
                }
                if ui
                    .add(egui::Button::new(Lucide::RotateCcw.size(12.0).color(tokens.text_subtle).image()))
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Rotate -15°")
                    .clicked()
                {
                    let updated = RgbColor::from_hsv(h - 15.0, s, v);
                    *active_color = updated;
                    state.hex_input = updated.to_hex();
                    action = WheelAction::SelectColor(updated);
                }
                if ui
                    .add(egui::Button::new(Lucide::RotateCw.size(12.0).color(tokens.text_subtle).image()))
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Rotate +15°")
                    .clicked()
                {
                    let updated = RgbColor::from_hsv(h + 15.0, s, v);
                    *active_color = updated;
                    state.hex_input = updated.to_hex();
                    action = WheelAction::SelectColor(updated);
                }
            });

            ui.add_space(4.0);
            // Row 2: Color theory temperature & role badges (no clipping!)
            ui.horizontal(|ui| {
                let temp_bg = if temp == "Warm" {
                    tokens.warning_subtlest
                } else if temp == "Cool" {
                    tokens.brand_subtlest
                } else {
                    tokens.surface_hovered
                };
                let temp_fg = if temp == "Warm" {
                    tokens.warning_bold
                } else if temp == "Cool" {
                    tokens.brand_text
                } else {
                    tokens.text_subtle
                };
                ads_lozenge(ui, temp, temp_bg, temp_fg);
                ads_lozenge(ui, role, tokens.surface_hovered, tokens.text_subtle);
            });

            if state.wheel_style == WheelStyle::Smooth
                && matches!(
                    state.harmony_mode,
                    HarmonyMode::Analogous | HarmonyMode::SplitComplementary | HarmonyMode::Tetradic
                )
            {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Spread").size(11.0).color(tokens.text_subtle));
                    ui.add(egui::Slider::new(&mut state.spread, 10.0..=60.0).suffix("°"));
                });
            }
                });
            },
        );

        // Right Column: Harmony + LiveScheme + Modern CSS Color Inspector
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, avail_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(gap);
                ads_card(ui, tokens, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Harmony").strong().size(12.5).color(tokens.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let prev_mode = state.harmony_mode;
                        egui::ComboBox::from_id_salt("harmony_rule_combo")
                            .selected_text(
                                egui::RichText::new(state.harmony_mode.label())
                                    .size(11.5)
                                    .strong()
                                    .color(tokens.brand_text),
                            )
                            .width(145.0)
                            .show_ui(ui, |ui| {
                                for &mode in HarmonyMode::ALL {
                                    ui.selectable_value(&mut state.harmony_mode, mode, mode.label());
                                }
                            });
                        if state.harmony_mode != prev_mode {
                            state.excluded_slots = [false; 6];
                        }
                    });
                });

                ui.add_space(8.0);

                let n = scheme_colors.len().max(1);
                let sw_w = ((ui.available_width() - (n as f32 - 1.0) * 4.0) / n as f32).max(36.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (idx, &c) in scheme_colors.iter().enumerate() {
                        let is_excluded = idx < state.excluded_slots.len() && state.excluded_slots[idx];
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 42.0), Sense::click());
                        let fill = if is_excluded {
                            Color32::from_rgba_unmultiplied(c.r, c.g, c.b, 80)
                        } else {
                            c.to_color32()
                        };
                        ui.painter().rect_filled(r, CornerRadius::same(4), fill);
                        ui.painter().rect_stroke(
                            r,
                            CornerRadius::same(4),
                            Stroke::new(1.0, tokens.border),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            c.to_hex(),
                            egui::FontId::monospace(8.5),
                            if is_excluded { tokens.text_subtlest } else { c.ideal_text_color() },
                        );

                        let tog_rect = Rect::from_min_size(
                            Pos2::new(r.max.x - 13.0, r.min.y + 1.0),
                            Vec2::splat(12.0),
                        );
                        let tog_resp = ui.interact(
                            tog_rect,
                            ui.scope_id().with(("scheme_tog", idx)),
                            Sense::click(),
                        );
                        let (tog_bg, tog_txt) = if is_excluded {
                            (tokens.danger_subtlest, "×")
                        } else {
                            (Color32::from_black_alpha(130), "✓")
                        };
                        ui.painter().rect_filled(tog_rect, CornerRadius::same(2), tog_bg);
                        ui.painter().text(
                            tog_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            tog_txt,
                            egui::FontId::proportional(9.0),
                            if is_excluded { tokens.danger_bold } else { Color32::WHITE },
                        );
                        if tog_resp.clicked() && idx < state.excluded_slots.len() {
                            state.excluded_slots[idx] = !state.excluded_slots[idx];
                        } else if resp.clicked() {
                            *active_color = c;
                            state.hex_input = c.to_hex();
                            action = WheelAction::SelectColor(c);
                        } else if resp.secondary_clicked() && idx < state.excluded_slots.len() {
                            state.excluded_slots[idx] = !state.excluded_slots[idx];
                        }
                        resp.on_hover_text("Click: Select • ✓/× or Right-click: Include/Exclude from scheme");
                    }
                });

                ui.add_space(8.0);
                let apply_btn = egui::Button::new(
                    egui::RichText::new("Apply Scheme to Palette")
                        .color(tokens.text_inverse)
                        .strong()
                        .size(11.5),
                )
                .fill(tokens.brand_bold)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(ui.available_width(), 26.0))
                .corner_radius(CornerRadius::same(4));
                if ui.add(apply_btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    let filtered: Vec<RgbColor> = scheme_colors
                        .iter()
                        .enumerate()
                        .filter(|(idx, _)| !state.excluded_slots.get(*idx).copied().unwrap_or(false))
                        .map(|(_, &c)| c)
                        .collect();
                    if !filtered.is_empty() {
                        action = WheelAction::ReplacePalette(filtered);
                    }
                }
            });

            let rem = ui.available_height();
            ads_card(ui, tokens, |ui| {
                ui.set_min_height((rem - 22.0).max(96.0));
                // ADS Underline Format Tabs filling full card width proportionally (no gap, no OKLCH wrap!)
                let tab_w_total = ui.available_width();
                let weights = [0.18_f32, 0.18, 0.18, 0.19, 0.27];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (fi, &fmt) in ColorFormatMode::ALL.iter().enumerate() {
                        let sel = *format_mode == fmt;
                        let fg = if sel { tokens.brand_text } else { tokens.text_subtle };
                        let w = tab_w_total * weights[fi];
                        let b = egui::Button::new(egui::RichText::new(fmt.label()).size(10.5).strong().color(fg))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(w, 22.0))
                            .corner_radius(CornerRadius::same(3));
                        let resp = ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand);
                        if sel {
                            let r = resp.rect;
                            ui.painter().line_segment(
                                [Pos2::new(r.min.x + 4.0, r.max.y), Pos2::new(r.max.x - 4.0, r.max.y)],
                                Stroke::new(2.0, tokens.brand_bold),
                            );
                        }
                        if resp.clicked() {
                            *format_mode = fmt;
                        }
                    }
                });

                ui.add_space(8.0);

                let formatted = active_color.format_css(*format_mode);
                // Row 1: Swatch + Full-width Value Field (never clips OKLCH!)
                ui.horizontal(|ui| {
                    let (swatch_rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::hover());
                    ui.painter().rect_filled(swatch_rect, CornerRadius::same(4), active_color.to_color32());
                    ui.painter().rect_stroke(
                        swatch_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, tokens.border),
                        egui::StrokeKind::Inside,
                    );

                    if *format_mode == ColorFormatMode::Hex {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut state.hex_input)
                                .desired_width(ui.available_width())
                                .font(egui::TextStyle::Monospace),
                        );
                        if resp.changed() {
                            if let Some(parsed) = RgbColor::from_hex(&state.hex_input) {
                                *active_color = parsed;
                                action = WheelAction::SelectColor(parsed);
                            }
                        }
                    } else if *format_mode == ColorFormatMode::Rgb {
                        let mut r = active_color.r;
                        let mut g = active_color.g;
                        let mut b = active_color.b;
                        let mut changed = false;
                        ui.label(egui::RichText::new("R").size(10.5).strong().color(tokens.text_subtle));
                        changed |= ui.add(egui::DragValue::new(&mut r).range(0..=255)).changed();
                        ui.label(egui::RichText::new("G").size(10.5).strong().color(tokens.text_subtle));
                        changed |= ui.add(egui::DragValue::new(&mut g).range(0..=255)).changed();
                        ui.label(egui::RichText::new("B").size(10.5).strong().color(tokens.text_subtle));
                        changed |= ui.add(egui::DragValue::new(&mut b).range(0..=255)).changed();
                        if changed {
                            let updated = RgbColor::new(r, g, b);
                            *active_color = updated;
                            state.hex_input = updated.to_hex();
                            action = WheelAction::SelectColor(updated);
                        }
                    } else {
                        egui::Frame::new()
                            .fill(tokens.surface_sunken)
                            .stroke(Stroke::new(1.0, tokens.border))
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(&formatted)
                                        .monospace()
                                        .strong()
                                        .size(11.0)
                                        .color(tokens.text),
                                );
                            });
                    }
                });

                ui.add_space(6.0);

                // Row 2: CMYK/RGB summary on left + Eyedropper / Copy / Add icons on right
                ui.horizontal(|ui| {
                    let (cc, cm, cy, ck) = active_color.to_cmyk();
                    ui.label(
                        egui::RichText::new(format!("CMYK {}% {}% {}% {}%", cc, cm, cy, ck))
                            .monospace()
                            .size(9.5)
                            .color(tokens.text_subtlest),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(egui::Button::new(Lucide::Plus.size(12.5).color(tokens.brand_text).image()))
                            .on_hover_text("Add to Palette")
                            .clicked()
                        {
                            action = WheelAction::AddColorToPalette(*active_color);
                        }
                        if ui
                            .add(egui::Button::new(Lucide::Copy.size(12.5).color(tokens.text_subtle).image()))
                            .on_hover_text("Copy CSS Color")
                            .clicked()
                        {
                            action = WheelAction::CopyText(formatted.clone());
                        }
                        if ui
                            .add(egui::Button::new(Lucide::Pipette.size(12.5).color(tokens.brand_text).image()))
                            .on_hover_text("Eyedropper")
                            .clicked()
                        {
                            action = WheelAction::StartEyedropper;
                        }
                    });
                });
            });
            },
        );
    });

    action
}
