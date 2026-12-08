use crate::color_engine::{ColorFormatMode, RgbColor};
use crate::eyedropper::EyedropperState;
use crate::theme::{ads_lozenge, apply_ads_theme, AdsThemeMode, AdsTokens};
use crate::views::about::show_about_view;
use crate::views::color_wheel::{show_wheel_view, WheelAction, WheelViewState};
use crate::views::contrast::{show_contrast_view, ContrastState};
use crate::views::gallery_export::{show_gallery_export_view, GalleryAction, GalleryExportState};
use crate::views::material3::{show_material3_view, Material3Action, Material3State};
use crate::views::mixer_variations::{
    show_mixer_variations_view, MixerAction, MixerVariationsState,
};
use crate::views::photoschemer::{show_photoschemer_view, PhotoSchemerAction, PhotoSchemerState};
use crate::views::tailwind_scale::{
    show_tailwind_scale_view, TailwindScaleAction, TailwindScaleState,
};
use egui::{CornerRadius, Margin, Pos2, Sense, Stroke, Vec2};
use egui_lucide::Lucide;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Wheel,
    UiColors,
    Material3,
    Mixer,
    PhotoSchemer,
    Contrast,
    Gallery,
    About,
}

impl ActiveTab {
    const ALL: &'static [Self] = &[
        Self::Wheel,
        Self::UiColors,
        Self::Material3,
        Self::Mixer,
        Self::PhotoSchemer,
        Self::Contrast,
        Self::Gallery,
        Self::About,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Wheel => "Wheel",
            Self::UiColors => "Tailwind",
            Self::Material3 => "Material 3",
            Self::Mixer => "Mixer",
            Self::PhotoSchemer => "Photo",
            Self::Contrast => "Contrast",
            Self::Gallery => "Export",
            Self::About => "About",
        }
    }

    fn icon(self) -> Lucide {
        match self {
            Self::Wheel => Lucide::Palette,
            Self::UiColors => Lucide::SlidersHorizontal,
            Self::Material3 => Lucide::Blend,
            Self::Mixer => Lucide::Shuffle,
            Self::PhotoSchemer => Lucide::Image,
            Self::Contrast => Lucide::Contrast,
            Self::Gallery => Lucide::Bookmark,
            Self::About => Lucide::Info,
        }
    }
}

pub struct ColorStudioApp {
    theme_mode: AdsThemeMode,
    applied_theme_mode: Option<AdsThemeMode>,
    tokens: AdsTokens,
    active_tab: ActiveTab,
    format_mode: ColorFormatMode,
    active_color: RgbColor,
    palette: Vec<RgbColor>,
    eyedropper: EyedropperState,
    wheel_state: WheelViewState,
    scale_state: TailwindScaleState,
    m3_state: Material3State,
    mixer_state: MixerVariationsState,
    photo_state: PhotoSchemerState,
    contrast_state: ContrastState,
    gallery_state: GalleryExportState,
    clipboard: Option<arboard::Clipboard>,
    toast_msg: Option<(String, std::time::Instant)>,
    suppress_click_frames: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct AppPrefs {
    theme_mode: AdsThemeMode,
    format_mode: ColorFormatMode,
}

fn prefs_path() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return Some(std::path::PathBuf::from(appdata).join("pawlet").join("prefs.json"));
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return Some(std::path::PathBuf::from(home).join(".config").join("pawlet").join("prefs.json"));
        }
    }
    None
}

fn load_prefs() -> Option<AppPrefs> {
    let path = prefs_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_prefs(theme_mode: AdsThemeMode, format_mode: ColorFormatMode) {
    if let Some(path) = prefs_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&AppPrefs {
            theme_mode,
            format_mode,
        }) {
            let _ = std::fs::write(path, json);
        }
    }
}

impl Default for ColorStudioApp {
    fn default() -> Self {
        let prefs = load_prefs();
        let theme_mode = prefs.as_ref().map(|p| p.theme_mode).unwrap_or(AdsThemeMode::Light);
        let format_mode = prefs.as_ref().map(|p| p.format_mode).unwrap_or(ColorFormatMode::Hex);
        Self {
            theme_mode,
            applied_theme_mode: None,
            tokens: AdsTokens::for_mode(theme_mode),
            active_tab: ActiveTab::Wheel,
            format_mode,
            active_color: RgbColor::new(12, 102, 228),
            palette: vec![
                RgbColor::new(12, 102, 228),
                RgbColor::new(0, 85, 204),
                RgbColor::new(31, 132, 90),
                RgbColor::new(229, 105, 16),
                RgbColor::new(23, 43, 77),
            ],
            eyedropper: EyedropperState::default(),
            wheel_state: WheelViewState::default(),
            scale_state: TailwindScaleState::default(),
            m3_state: Material3State::default(),
            mixer_state: MixerVariationsState::default(),
            photo_state: PhotoSchemerState::default(),
            contrast_state: ContrastState::default(),
            gallery_state: GalleryExportState::default(),
            clipboard: arboard::Clipboard::new().ok(),
            toast_msg: None,
            suppress_click_frames: 0,
        }
    }
}

impl ColorStudioApp {
    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast_msg = Some((msg.into(), std::time::Instant::now()));
    }

    fn copy_to_clipboard(&mut self, text: &str) {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        if let Some(cb) = &mut self.clipboard {
            if cb.set_text(text.to_string()).is_ok() {
                self.set_toast(format!("Copied {}", text));
                return;
            }
        }
        self.set_toast("Clipboard unavailable");
    }

    fn select_color(&mut self, c: RgbColor) {
        self.active_color = c;
        self.wheel_state.hex_input = c.to_hex();
    }

    fn add_to_palette(&mut self, c: RgbColor) {
        if !self.palette.contains(&c) {
            if self.palette.len() >= 10 {
                self.palette.remove(0);
            }
            self.palette.push(c);
            self.set_toast(format!("Added {}", c.to_hex()));
        }
    }
}

impl eframe::App for ColorStudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.applied_theme_mode != Some(self.theme_mode) {
            self.tokens = AdsTokens::for_mode(self.theme_mode);
            apply_ads_theme(&ctx, &self.tokens);
            self.applied_theme_mode = Some(self.theme_mode);
        }
        let tokens = self.tokens;

        // Poll screen-wide eyedropper at 60Hz & show floating magnifier loupe near cursor
        if self.eyedropper.active {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
            if let Some(picked) = self.eyedropper.poll() {
                self.suppress_click_frames = 3;
                self.select_color(picked);
                if self.eyedropper.add_to_palette {
                    self.add_to_palette(picked);
                } else {
                    self.set_toast(format!("Picked {}", picked.to_hex()));
                }
            }
        }

        // Block pointer clicks on our own UI while picking (and for the release frame right after pick)
        if self.eyedropper.active || self.suppress_click_frames > 0 {
            if self.suppress_click_frames > 0 {
                self.suppress_click_frames -= 1;
                ctx.request_repaint();
            }
            ctx.input_mut(|i| {
                i.events
                    .retain(|e| !matches!(e, egui::Event::PointerButton { .. }));
            });
        }

        if self.eyedropper.active {
            if let Some(sample) = self.eyedropper.last_sample.clone() {
                let ppp = ctx.pixels_per_point().max(1.0);
                let loupe_w = 134.0_f32;
                let loupe_h = 164.0_f32;
                let offset = 18.0_f32;
                let (mon_l, mon_t, mon_r, mon_b) = sample.monitor_bounds;

                let cur_x = sample.x as f32 / ppp;
                let cur_y = sample.y as f32 / ppp;
                let mon_r_pt = mon_r as f32 / ppp;
                let mon_b_pt = mon_b as f32 / ppp;
                let mon_l_pt = mon_l as f32 / ppp;
                let mon_t_pt = mon_t as f32 / ppp;

                let pos_x = if cur_x + offset + loupe_w > mon_r_pt {
                    (cur_x - offset - loupe_w).max(mon_l_pt)
                } else {
                    cur_x + offset
                };
                let pos_y = if cur_y + offset + loupe_h > mon_b_pt {
                    (cur_y - offset - loupe_h).max(mon_t_pt)
                } else {
                    cur_y + offset
                };

                ctx.show_viewport_immediate(
                    egui::ViewportId::from_hash_of("eyedropper_loupe_vp"),
                    egui::ViewportBuilder::default()
                        .with_title("Eyedropper")
                        .with_decorations(false)
                        .with_always_on_top()
                        .with_mouse_passthrough(true)
                        .with_resizable(false)
                        .with_taskbar(false)
                        .with_inner_size([loupe_w, loupe_h])
                        .with_position(Pos2::new(pos_x, pos_y)),
                    move |ui, _class| {
                        let bg = tokens.surface;
                        egui::CentralPanel::default()
                            .frame(
                                egui::Frame::new()
                                    .fill(bg)
                                    .stroke(Stroke::new(1.5, tokens.brand_bold))
                                    .inner_margin(Margin::same(6)),
                            )
                            .show(ui, |ui| {
                                let cell = 11.0;
                                let (grid_rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(cell * 11.0), Sense::hover());
                                for gy in 0..11 {
                                    for gx in 0..11 {
                                        let cr = egui::Rect::from_min_size(
                                            egui::pos2(
                                                grid_rect.min.x + gx as f32 * cell,
                                                grid_rect.min.y + gy as f32 * cell,
                                            ),
                                            Vec2::splat(cell),
                                        );
                                        ui.painter().rect_filled(
                                            cr,
                                            CornerRadius::ZERO,
                                            sample.grid[gy][gx].to_color32(),
                                        );
                                        ui.painter().rect_stroke(
                                            cr,
                                            CornerRadius::ZERO,
                                            Stroke::new(0.4, egui::Color32::from_black_alpha(35)),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                }
                                let center_rect = egui::Rect::from_min_size(
                                    egui::pos2(
                                        grid_rect.min.x + 5.0 * cell,
                                        grid_rect.min.y + 5.0 * cell,
                                    ),
                                    Vec2::splat(cell),
                                );
                                ui.painter().rect_stroke(
                                    center_rect,
                                    CornerRadius::ZERO,
                                    Stroke::new(1.5, tokens.brand_bold),
                                    egui::StrokeKind::Outside,
                                );

                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    let (sw, _) =
                                        ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                                    ui.painter().rect_filled(
                                        sw,
                                        CornerRadius::same(4),
                                        sample.color.to_color32(),
                                    );
                                    ui.painter().rect_stroke(
                                        sw,
                                        CornerRadius::same(4),
                                        Stroke::new(1.0, tokens.border),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(sample.color.to_hex())
                                                .monospace()
                                                .strong()
                                                .size(11.5)
                                                .color(tokens.text),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{},{},{}",
                                                sample.color.r, sample.color.g, sample.color.b
                                            ))
                                            .monospace()
                                            .size(9.5)
                                            .color(tokens.text_subtlest),
                                        );
                                    });
                                });
                            });
                    },
                );
            }
        }

        if let Some((_, t)) = self.toast_msg {
            let elapsed = t.elapsed().as_secs_f32();
            if elapsed >= 2.0 {
                self.toast_msg = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f32(
                    (2.0 - elapsed).max(0.05),
                ));
            }
        }

        // Left Navigation Rail (Modern ADS Sidebar, 112px wide, fixed)
        let rail_resp = egui::Panel::left("ads_left_rail")
            .exact_size(112.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(tokens.surface)
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::same(8)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                // Brand Header (Green Pawlet Icon inspired by Lucide PawPrint)
                ui.horizontal(|ui| {
                    let (logo_r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    ui.painter().rect_filled(logo_r, CornerRadius::same(5), tokens.brand_subtlest);
                    let paw_r = egui::Rect::from_center_size(logo_r.center(), Vec2::splat(13.5));
                    Lucide::PawPrint
                        .size(13.5)
                        .color(tokens.brand_bold)
                        .image()
                        .paint_at(ui, paw_r);
                    ui.label(
                        egui::RichText::new("Pawlet")
                            .size(14.0)
                            .strong()
                            .color(tokens.text),
                    );
                });

                ui.add_space(6.0);

                // Vertical Nav Items
                for &tab in ActiveTab::ALL {
                    let selected = self.active_tab == tab;
                    let (fill, fg) = if selected {
                        (tokens.brand_subtlest, tokens.brand_text)
                    } else {
                        (egui::Color32::TRANSPARENT, tokens.text_subtle)
                    };
                    let btn = egui::Button::image_and_text(
                        tab.icon().size(13.0).color(fg).source(),
                        egui::RichText::new(tab.label()).size(11.5).strong().color(fg),
                    )
                    .fill(fill)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(ui.available_width(), 25.0))
                    .corner_radius(CornerRadius::same(4));
                    let resp = ui
                        .add(btn)
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if selected {
                        let r = resp.rect;
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(
                                Pos2::new(r.min.x, r.min.y + 4.0),
                                Vec2::new(3.0, r.height() - 8.0),
                            ),
                            CornerRadius::same(2),
                            tokens.brand_bold,
                        );
                    }
                    if resp.clicked() {
                        self.active_tab = tab;
                    }
                }

                // Bottom Rail Utilities: Format + Eyedropper + Theme
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        let theme_icon = match self.theme_mode {
                            AdsThemeMode::Light => Lucide::Moon,
                            AdsThemeMode::Dark => Lucide::Sun,
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    theme_icon.size(13.5).color(tokens.text_subtle).image(),
                                )
                                .min_size(Vec2::new(28.0, 26.0)),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Toggle Light / Dark theme")
                            .clicked()
                        {
                            self.theme_mode = match self.theme_mode {
                                AdsThemeMode::Light => AdsThemeMode::Dark,
                                AdsThemeMode::Dark => AdsThemeMode::Light,
                            };
                            save_prefs(self.theme_mode, self.format_mode);
                        }

                        if self.eyedropper.active {
                            let cancel_btn = egui::Button::new(
                                Lucide::X.size(13.5).color(tokens.danger_bold).image(),
                            )
                            .fill(tokens.danger_subtlest)
                            .min_size(Vec2::new(28.0, 26.0));
                            if ui
                                .add(cancel_btn)
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Cancel Eyedropper (Esc)")
                                .clicked()
                            {
                                self.eyedropper.cancel();
                            }
                        } else {
                            let pip_btn = egui::Button::new(
                                Lucide::Pipette
                                    .size(13.5)
                                    .color(tokens.text_inverse)
                                    .image(),
                            )
                            .fill(tokens.brand_bold)
                            .min_size(Vec2::new(28.0, 26.0));
                            if ui
                                .add(pip_btn)
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Eyedropper (Pick any pixel)")
                                .clicked()
                            {
                                self.eyedropper.start(true);
                            }
                        }
                    });

                    ui.add_space(4.0);
                    let prev_fmt = self.format_mode;
                    egui::ComboBox::from_id_salt("global_color_fmt")
                        .selected_text(
                            egui::RichText::new(self.format_mode.label())
                                .size(11.0)
                                .strong(),
                        )
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for &fmt in ColorFormatMode::ALL {
                                ui.selectable_value(&mut self.format_mode, fmt, fmt.label());
                            }
                        });
                    if self.format_mode != prev_fmt {
                        save_prefs(self.theme_mode, self.format_mode);
                    }
                });
            });
        // Crisp 1px right divider on rail
        let rail_r = rail_resp.response.rect;
        ui.painter().line_segment(
            [Pos2::new(rail_r.max.x, rail_r.min.y), Pos2::new(rail_r.max.x, rail_r.max.y)],
            Stroke::new(1.0, tokens.border),
        );

        // Top Active Palette Strip across the Workspace
        let pal_resp = egui::Panel::top("ads_palette_bar")
            .frame(
                egui::Frame::new()
                    .fill(tokens.surface)
                    .stroke(Stroke::NONE)
                    .inner_margin(Margin::symmetric(10, 7)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Palette")
                            .size(11.5)
                            .strong()
                            .color(tokens.text_subtle),
                    );

                    let mut remove_idx = None;
                    let mut clicked_color = None;

                    let avail = (ui.available_width() - 120.0).max(100.0);
                    let count = self.palette.len().max(1);
                    let swatch_w = ((avail - (count as f32 * 4.0)) / count as f32).clamp(28.0, 76.0);

                    if self.palette.is_empty() {
                        ui.label(
                            egui::RichText::new("Empty — click + or Apply Scheme")
                                .size(11.0)
                                .color(tokens.text_subtlest),
                        );
                    }

                    for (idx, &c) in self.palette.iter().enumerate() {
                        let is_active = c == self.active_color;
                        let (r, resp) =
                            ui.allocate_exact_size(Vec2::new(swatch_w, 24.0), Sense::click());
                        ui.painter()
                            .rect_filled(r, CornerRadius::same(4), c.to_color32());
                        ui.painter().rect_stroke(
                            r,
                            CornerRadius::same(4),
                            Stroke::new(
                                if is_active { 2.0 } else { 1.0 },
                                if is_active {
                                    tokens.brand_bold
                                } else {
                                    tokens.border
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        if swatch_w >= 46.0 {
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                c.to_hex(),
                                egui::FontId::monospace(8.5),
                                c.ideal_text_color(),
                            );
                        }

                        let del_rect = egui::Rect::from_min_size(
                            Pos2::new(r.max.x - 11.0, r.min.y + 1.0),
                            Vec2::splat(10.0),
                        );
                        let del_resp = ui.interact(
                            del_rect,
                            ui.scope_id().with(("pal_del", idx)),
                            Sense::click(),
                        );
                        if resp.hovered() || del_resp.hovered() {
                            ui.painter().rect_filled(
                                del_rect,
                                CornerRadius::same(2),
                                egui::Color32::from_black_alpha(160),
                            );
                            ui.painter().text(
                                del_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "×",
                                egui::FontId::proportional(9.0),
                                egui::Color32::WHITE,
                            );
                            if del_resp.clicked() {
                                remove_idx = Some(idx);
                            }
                        }

                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() && !del_resp.clicked() {
                            clicked_color = Some(c);
                        }
                        if resp.secondary_clicked() {
                            remove_idx = Some(idx);
                        }
                        resp.on_hover_text(format!(
                            "{} • Click: Select • Right-click: Remove",
                            c.to_hex()
                        ));
                    }

                    if let Some(c) = clicked_color {
                        self.select_color(c);
                    }
                    if let Some(idx) = remove_idx {
                        let removed = self.palette.remove(idx);
                        self.set_toast(format!("Removed {}", removed.to_hex()));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(egui::Button::new(
                                Lucide::X.size(12.5).color(tokens.text_subtle).image(),
                            ))
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Clear all")
                            .clicked()
                        {
                            self.palette.clear();
                        }
                        if ui
                            .add(egui::Button::new(
                                Lucide::Plus.size(12.5).color(tokens.brand_text).image(),
                            ))
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Add active color")
                            .clicked()
                        {
                            self.add_to_palette(self.active_color);
                        }
                        if let Some((msg, _)) = &self.toast_msg {
                            ads_lozenge(ui, msg, tokens.success_subtlest, tokens.success_bold);
                        }
                    });
                });
            });
        // Crisp 1px bottom divider on palette bar
        let pal_r = pal_resp.response.rect;
        ui.painter().line_segment(
            [Pos2::new(pal_r.min.x, pal_r.max.y), Pos2::new(pal_r.max.x, pal_r.max.y)],
            Stroke::new(1.0, tokens.border),
        );

        // Main Central Workspace (8px outer margin, 8px card gap)
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(tokens.surface_sunken)
                    .inner_margin(Margin::same(8)),
            )
            .show(ui, |ui| match self.active_tab {
                ActiveTab::Wheel => {
                    match show_wheel_view(
                        ui,
                        &tokens,
                        &mut self.active_color,
                        &mut self.format_mode,
                        &mut self.wheel_state,
                    ) {
                        WheelAction::None => {}
                        WheelAction::SelectColor(c) => self.select_color(c),
                        WheelAction::AddColorToPalette(c) => self.add_to_palette(c),
                        WheelAction::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Applied scheme");
                        }
                        WheelAction::CopyText(s) => self.copy_to_clipboard(&s),
                        WheelAction::StartEyedropper => self.eyedropper.start(false),
                    }
                }
                ActiveTab::UiColors => {
                    match show_tailwind_scale_view(
                        ui,
                        &tokens,
                        &mut self.active_color,
                        self.format_mode,
                        &mut self.scale_state,
                    ) {
                        TailwindScaleAction::None => {}
                        TailwindScaleAction::SelectColor(c) => self.select_color(c),
                        TailwindScaleAction::AddColorToPalette(c) => self.add_to_palette(c),
                        TailwindScaleAction::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Applied 50-950 stops");
                        }
                        TailwindScaleAction::CopyText(s) => self.copy_to_clipboard(&s),
                    }
                }
                ActiveTab::Material3 => {
                    match show_material3_view(
                        ui,
                        &tokens,
                        &mut self.active_color,
                        self.format_mode,
                        &mut self.m3_state,
                    ) {
                        Material3Action::None => {}
                        Material3Action::SelectColor(c) => self.select_color(c),
                        Material3Action::AddColorToPalette(c) => self.add_to_palette(c),
                        Material3Action::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Applied M3 scheme");
                        }
                        Material3Action::CopyText(s) => self.copy_to_clipboard(&s),
                    }
                }
                ActiveTab::Mixer => {
                    match show_mixer_variations_view(
                        ui,
                        &tokens,
                        &mut self.active_color,
                        &mut self.mixer_state,
                    ) {
                        MixerAction::None => {}
                        MixerAction::SelectColor(c) => self.select_color(c),
                        MixerAction::AddColorToPalette(c) => self.add_to_palette(c),
                        MixerAction::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Applied gradient");
                        }
                    }
                }
                ActiveTab::PhotoSchemer => {
                    match show_photoschemer_view(
                        ui,
                        &tokens,
                        &mut self.active_color,
                        &mut self.photo_state,
                    ) {
                        PhotoSchemerAction::None => {}
                        PhotoSchemerAction::SelectColor(c) => self.select_color(c),
                        PhotoSchemerAction::AddColorToPalette(c) => self.add_to_palette(c),
                        PhotoSchemerAction::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Applied photo palette");
                        }
                    }
                }
                ActiveTab::Contrast => {
                    show_contrast_view(
                        ui,
                        &tokens,
                        self.active_color,
                        &self.palette,
                        &mut self.contrast_state,
                    );
                }
                ActiveTab::Gallery => {
                    match show_gallery_export_view(
                        ui,
                        &tokens,
                        &self.palette,
                        self.format_mode,
                        &mut self.gallery_state,
                    ) {
                        GalleryAction::None => {}
                        GalleryAction::LoadPalette(p) => {
                            if let Some(&first) = p.first() {
                                self.select_color(first);
                            }
                            self.palette = p;
                            self.set_toast("Loaded palette");
                        }
                        GalleryAction::CopyText(s) => self.copy_to_clipboard(&s),
                    }
                }
                ActiveTab::About => {
                    show_about_view(ui, &tokens);
                }
            });
    }
}
