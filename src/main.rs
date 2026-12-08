#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod color_engine;
mod eyedropper;
mod theme;
mod views;

use app::ColorStudioApp;
use std::sync::Arc;

/// Generates a 32x32 green Pawlet icon inspired by Lucide's PawPrint.
fn generate_paw_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];

    // Emerald 600 (#059669) rounded-square badge with white paw pads
    let bg = [5u8, 150, 105, 255];
    let fg = [255u8, 255, 255, 255];

    let in_rounded_rect = |x: f32, y: f32, r: f32| -> bool {
        let cx = x.clamp(r, size as f32 - 1.0 - r);
        let cy = y.clamp(r, size as f32 - 1.0 - r);
        let dx = x - cx;
        let dy = y - cy;
        dx * dx + dy * dy <= r * r
    };

    let in_ellipse = |x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32| -> bool {
        let dx = (x - cx) / rx;
        let dy = (y - cy) / ry;
        dx * dx + dy * dy <= 1.0
    };

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let idx = (y * size + x) * 4;

            if !in_rounded_rect(fx, fy, 7.0) {
                continue;
            }

            // 4 upper toe pads + 1 larger lower main pad (inspired by Lucide PawPrint)
            let is_paw = in_ellipse(fx, fy, 8.2, 12.2, 2.3, 3.0)
                || in_ellipse(fx, fy, 13.0, 8.8, 2.3, 3.1)
                || in_ellipse(fx, fy, 19.0, 8.8, 2.3, 3.1)
                || in_ellipse(fx, fy, 23.8, 12.2, 2.3, 3.0)
                || in_ellipse(fx, fy, 16.0, 20.2, 5.8, 4.6);

            let c = if is_paw { fg } else { bg };
            rgba[idx..idx + 4].copy_from_slice(&c);
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_min_inner_size([640.0, 480.0])
            .with_max_inner_size([640.0, 480.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(Arc::new(generate_paw_icon()))
            .with_title("Pawlet"),
        ..Default::default()
    };

    eframe::run_native(
        "Pawlet",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(ColorStudioApp::default()))
        }),
    )
}
