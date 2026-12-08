use crate::theme::{ads_card, ads_lozenge, ads_well, AdsTokens};
use egui::{text::LayoutJob, CornerRadius, FontId, Sense, TextFormat, Vec2};
use egui_lucide::Lucide;

pub fn show_about_view(ui: &mut egui::Ui, tokens: &AdsTokens) {
    let avail_w = ui.available_width();
    let avail_h = ui.available_height();

    ads_card(ui, tokens, |ui| {
        ui.set_max_width((avail_w - 24.0).max(200.0));
        ui.set_min_height((avail_h - 22.0).max(220.0));

        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            let (badge_r, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
            ui.painter()
                .rect_filled(badge_r, CornerRadius::same(12), tokens.brand_bold);
            let icon_rect = egui::Rect::from_center_size(badge_r.center(), Vec2::splat(25.0));
            Lucide::PawPrint
                .size(25.0)
                .color(tokens.text_inverse)
                .image()
                .paint_at(ui, icon_rect);

            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Pawlet")
                    .size(18.0)
                    .strong()
                    .color(tokens.text),
            );
            ui.add_space(2.0);
            ads_lozenge(
                ui,
                "v0.1.0 · Personal Color Studio",
                tokens.brand_subtlest,
                tokens.brand_text,
            );
        });

        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(
                    "Compact desktop color studio for harmonious palettes, Tailwind v4 scales, Material 3 schemes, and accessible contrast.",
                )
                .size(11.0)
                .color(tokens.text_subtle),
            )
            .wrap(),
        );

        ui.add_space(8.0);

        let well_max_w = ui.available_width();
        ads_well(ui, tokens, |ui| {
            ui.set_max_width((well_max_w - 20.0).max(180.0));
            ui.label(
                egui::RichText::new("Quick Tips & Highlights")
                    .strong()
                    .size(11.5)
                    .color(tokens.text),
            );
            ui.add_space(4.0);
            let tips = [
                (
                    "Wheel & Mixer",
                    "Rings, 12-Wedge, and Smooth wheels plus HSL/RGB mixing & variations.",
                ),
                (
                    "Tailwind & Material 3",
                    "Perceptual 50–950 scales, Material 3 roles, and WCAG contrast checks.",
                ),
                (
                    "Global Eyedropper",
                    "11×11 magnifier loupe to pick any screen pixel without clicking other apps.",
                ),
                (
                    "Shortcuts",
                    "Click swatches to select/copy • Right-click to add/remove • Esc cancels.",
                ),
            ];
            let wrap_w = ui.available_width().max(160.0);
            for (title, desc) in tips {
                let mut job = LayoutJob::default();
                job.wrap.max_width = wrap_w;
                job.append(
                    "• ",
                    0.0,
                    TextFormat::simple(FontId::proportional(11.0), tokens.brand_bold),
                );
                job.append(
                    title,
                    0.0,
                    TextFormat::simple(FontId::proportional(11.0), tokens.text),
                );
                job.append(
                    &format!(" — {}", desc),
                    0.0,
                    TextFormat::simple(FontId::proportional(10.5), tokens.text_subtle),
                );
                ui.add(egui::Label::new(job).wrap());
            }
        });

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Built with Rust, egui & Lucide Icons")
                    .size(10.5)
                    .color(tokens.text_subtlest),
            );
        });
    });
}
