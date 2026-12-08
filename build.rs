use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Generates an RGBA Pawlet icon (Emerald #059669 rounded square + white paw pads).
fn generate_paw_rgba(size: usize) -> Vec<u8> {
    let mut rgba = vec![0u8; size * size * 4];
    let bg = [5u8, 150, 105, 255];
    let fg = [255u8, 255, 255, 255];

    let s = size as f32;
    let radius = 7.0 * (s / 32.0);

    let in_rounded_rect = |x: f32, y: f32, r: f32| -> bool {
        let cx = x.clamp(r, s - 1.0 - r);
        let cy = y.clamp(r, s - 1.0 - r);
        let dx = x - cx;
        let dy = y - cy;
        dx * dx + dy * dy <= r * r
    };

    let in_ellipse = |x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32| -> bool {
        let scale = s / 32.0;
        let dx = (x - cx * scale) / (rx * scale);
        let dy = (y - cy * scale) / (ry * scale);
        dx * dx + dy * dy <= 1.0
    };

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let idx = (y * size + x) * 4;

            if !in_rounded_rect(fx, fy, radius) {
                continue;
            }

            let is_paw = in_ellipse(fx, fy, 8.2, 12.2, 2.3, 3.0)
                || in_ellipse(fx, fy, 13.0, 8.8, 2.3, 3.1)
                || in_ellipse(fx, fy, 19.0, 8.8, 2.3, 3.1)
                || in_ellipse(fx, fy, 23.8, 12.2, 2.3, 3.0)
                || in_ellipse(fx, fy, 16.0, 20.2, 5.8, 4.6);

            let c = if is_paw { fg } else { bg };
            rgba[idx..idx + 4].copy_from_slice(&c);
        }
    }
    rgba
}

/// Encodes a 32-bit BGRA DIB (BITMAPINFOHEADER + bottom-up pixels + 1-bpp AND mask).
fn encode_icon_dib(size: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes()); // biSize
    out.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    out.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    out.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    out.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    out.extend_from_slice(&((size * size * 4) as u32).to_le_bytes()); // biSizeImage
    out.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    out.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    for y in (0..size).rev() {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            out.push(rgba[idx + 2]); // B
            out.push(rgba[idx + 1]); // G
            out.push(rgba[idx]); // R
            out.push(rgba[idx + 3]); // A
        }
    }

    let mask_row_bytes = ((size + 31) / 32) * 4;
    for y in (0..size).rev() {
        let mut row = vec![0u8; mask_row_bytes];
        for x in 0..size {
            let alpha = rgba[(y * size + x) * 4 + 3];
            if alpha == 0 {
                row[x / 8] |= 1 << (7 - (x % 8));
            }
        }
        out.extend_from_slice(&row);
    }

    out
}

/// Builds a standard multi-size Windows .ico file.
fn build_ico(sizes: &[usize]) -> Vec<u8> {
    let images: Vec<(usize, Vec<u8>)> = sizes
        .iter()
        .map(|&s| (s, encode_icon_dib(s, &generate_paw_rgba(s))))
        .collect();

    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // idType (1 = ICO)
    ico.extend_from_slice(&(images.len() as u16).to_le_bytes()); // idCount

    let mut offset = 6u32 + (images.len() as u32) * 16u32;
    for (s, dib) in &images {
        let wh = if *s >= 256 { 0u8 } else { *s as u8 };
        ico.push(wh); // bWidth
        ico.push(wh); // bHeight
        ico.push(0); // bColorCount
        ico.push(0); // bReserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        ico.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        ico.extend_from_slice(&(dib.len() as u32).to_le_bytes()); // dwBytesInRes
        ico.extend_from_slice(&offset.to_le_bytes()); // dwImageOffset
        offset += dib.len() as u32;
    }

    for (_, dib) in &images {
        ico.extend_from_slice(dib);
    }
    ico
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let ico_path = out_dir.join("pawlet.ico");
    let rc_path = out_dir.join("pawlet.rc");

    fs::write(&ico_path, build_ico(&[16, 32, 48, 64])).expect("failed to write pawlet.ico");
    let ico_escaped = ico_path.to_string_lossy().replace('\\', "/");
    fs::write(&rc_path, format!("1 ICON \"{}\"\n", ico_escaped)).expect("failed to write pawlet.rc");

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        let obj_path = out_dir.join("pawlet_icon.o");
        let windres = ["x86_64-w64-mingw32-windres", "windres"]
            .into_iter()
            .find(|bin| {
                Command::new(bin)
                    .arg("--input")
                    .arg(&rc_path)
                    .arg("--output-format=coff")
                    .arg("--output")
                    .arg(&obj_path)
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            });
        if windres.is_none() {
            panic!("windres not found or failed to compile Windows icon resource");
        }
        println!("cargo:rustc-link-arg-bins={}", obj_path.display());
    } else {
        let res_path = out_dir.join("pawlet.res");
        let status = Command::new("rc.exe")
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status()
            .expect("failed to run rc.exe");
        assert!(status.success(), "rc.exe failed");
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    }
}
