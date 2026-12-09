use crate::color_engine::{ColorFormatMode, RgbColor};
use crate::eyedropper::EyedropperState;
use crate::theme::{
    ads_icon_button_with, ads_toast, apply_ads_theme, AdsThemeMode, AdsToastKind, AdsTokens,
};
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
    toast_msg: Option<(String, AdsToastKind, std::time::Instant)>,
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
        self.toast_msg = Some((msg.into(), AdsToastKind::Success, std::time::Instant::now()));
    }

    fn set_warning_toast(&mut self, msg: impl Into<String>) {
        self.toast_msg = Some((msg.into(), AdsToastKind::Warning, std::time::Instant::now()));
    }

    fn copy_to_clipboard(&mut self, text: &str) {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        if let Some(cb) = &mut self.clipboard {
            if cb.set_text(text.to_string()).is_ok() {
                if !text.contains('\n') && text.len() <= 36 {
                    self.set_toast(format!("Copied {} to clipboard", text));
                } else {
                    self.set_toast("Copied code to clipboard");
                }
                return;
            }
        }
        self.set_warning_toast("Unable to access clipboard");
    }

    fn select_color(&mut self, c: RgbColor) {
        self.active_color = c;
        self.wheel_state.hex_input = c.to_hex();
    }

    fn add_to_palette(&mut self, c: RgbColor) {
        if !self.palette.contains(&c) {
            self.palette.push(c);
            self.set_toast(format!("Added {} to palette", c.to_hex()));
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
                self.suppress_click_frames = 4;
                self.select_color(picked);
                if self.eyedropper.add_to_palette {
                    self.add_to_palette(picked);
                } else {
                    self.set_toast(format!("Picked {} from screen", picked.to_hex()));
                }
            } else if !self.eyedropper.active {
                // Cancelled (e.g. Esc) — suppress any stray pointer release as the loupe closes.
                self.suppress_click_frames = 4;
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

        if let Some((_, _, t)) = self.toast_msg {
            let elapsed = t.elapsed().as_secs_f32();
            if elapsed >= 2.6 {
                self.toast_msg = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f32(
                    (2.6 - elapsed).max(0.05),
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
                        if ads_icon_button_with(
                            ui,
                            theme_icon,
                            14.0,
                            tokens.text_subtle,
                            None,
                            Vec2::new(30.0, 28.0),
                            "Toggle Light / Dark theme",
                        )
                        .clicked()
                        {
                            self.theme_mode = match self.theme_mode {
                                AdsThemeMode::Light => AdsThemeMode::Dark,
                                AdsThemeMode::Dark => AdsThemeMode::Light,
                            };
                            save_prefs(self.theme_mode, self.format_mode);
                        }

                        if self.eyedropper.active {
                            let cancel_resp = ads_icon_button_with(
                                ui,
                                Lucide::X,
                                14.0,
                                tokens.danger_bold,
                                Some(tokens.danger_subtlest),
                                Vec2::new(30.0, 28.0),
                                "Cancel Eyedropper (Esc)",
                            );
                            if let Some(win_rect) = ctx.input(|i| i.viewport().inner_rect) {
                                let ppp = ctx.pixels_per_point().max(1.0);
                                let sr = cancel_resp.rect.translate(win_rect.min.to_vec2());
                                self.eyedropper.set_cancel_rect_px(Some((
                                    (sr.min.x * ppp).round() as i32,
                                    (sr.min.y * ppp).round() as i32,
                                    (sr.max.x * ppp).round() as i32,
                                    (sr.max.y * ppp).round() as i32,
                                )));
                            }
                            if cancel_resp.clicked() {
                                self.eyedropper.cancel();
                                self.suppress_click_frames = 4;
                            }
                        } else if ads_icon_button_with(
                            ui,
                            Lucide::Pipette,
                            14.0,
                            tokens.text_inverse,
                            Some(tokens.brand_bold),
                            Vec2::new(30.0, 28.0),
                            "Eyedropper (Pick any pixel)",
                        )
                        .clicked()
                        {
                            self.eyedropper.start(true, &ctx);
                            ctx.request_repaint();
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
                            self.set_toast("Harmony scheme saved to palette");
                        }
                        WheelAction::CopyText(s) => self.copy_to_clipboard(&s),
                        WheelAction::StartEyedropper => {
                            self.eyedropper.start(false, &ctx);
                            ctx.request_repaint();
                        }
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
                        TailwindScaleAction::PastedColor(c) => {
                            self.select_color(c);
                            self.set_toast(format!("Applied {} from clipboard", c.to_hex()));
                        }
                        TailwindScaleAction::Toast(msg) => self.set_warning_toast(msg),
                        TailwindScaleAction::AddColorToPalette(c) => self.add_to_palette(c),
                        TailwindScaleAction::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Tailwind 50–950 stops saved to palette");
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
                        Material3Action::PastedColor(c) => {
                            self.select_color(c);
                            self.set_toast(format!("Applied {} from clipboard", c.to_hex()));
                        }
                        Material3Action::Toast(msg) => self.set_warning_toast(msg),
                        Material3Action::AddColorToPalette(c) => self.add_to_palette(c),
                        Material3Action::ReplacePalette(p) => {
                            self.palette = p;
                            self.set_toast("Material 3 roles saved to palette");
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
                            self.set_toast("Mixed gradient saved to palette");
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
                            self.set_toast("Extracted colors saved to palette");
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
                            self.set_toast("Palette loaded from gallery");
                        }
                        GalleryAction::CopyText(s) => self.copy_to_clipboard(&s),
                    }
                }
                ActiveTab::About => {
                    show_about_view(ui, &tokens);
                }
            });

        if let Some((msg, kind, started_at)) = self.toast_msg.clone() {
            let elapsed = started_at.elapsed().as_secs_f32();
            let total_dur = 2.6_f32;
            let enter_dur = 0.22_f32;
            let exit_dur = 0.18_f32;
            let y_offset = if elapsed < enter_dur {
                let p = (elapsed / enter_dur).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - p).powi(3);
                ctx.request_repaint();
                28.0 - 40.0 * ease
            } else if elapsed > total_dur - exit_dur {
                let p = ((total_dur - elapsed) / exit_dur).clamp(0.0, 1.0);
                let ease = p * p;
                ctx.request_repaint();
                28.0 - 40.0 * ease
            } else {
                -12.0
            };

            let area_resp = egui::Area::new(egui::Id::unique("ads_toast_overlay"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, y_offset))
                .show(&ctx, |ui| ads_toast(ui, &tokens, kind, &msg));
            if area_resp.inner {
                self.toast_msg = None;
            }
        }
    }
}
