#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod i18n;
mod panels;
mod theme;
mod tv;
mod update;

use std::path::{Path, PathBuf};

fn main() {
    // Sisa exe lama dari self-update sebelumnya.
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("old.exe"));
    }
    let args: Vec<String> = std::env::args().collect();
    let mut shot: Option<PathBuf> = None;
    let mut start_tab = app::Tab::Overview;
    let mut start_sub = app::Sub::Nav;
    let mut theme_override: Option<usize> = None;
    let mut lang_override: Option<usize> = None;
    let mut check_update = false;
    let mut download_update = false;
    let mut compact = false;
    let mut i = 1;
    while i < args.len() {
        let next = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                shot = Some(PathBuf::from(&next));
                i += 2;
                continue;
            }
            "--tab" => {
                start_tab = match next.to_lowercase().as_str() {
                    "overview" | "remote" | "ringkasan" => app::Tab::Overview,
                    "apps" | "aplikasi" => app::Tab::Apps,
                    "macro" | "makro" => app::Tab::Macro,
                    "tv" | "infotv" => app::Tab::Tv,
                    "settings" | "pengaturan" => app::Tab::Settings,
                    _ => app::Tab::Overview,
                };
                i += 2;
                continue;
            }
            "--sub" => {
                start_sub = match next.to_lowercase().as_str() {
                    "pointer" => app::Sub::Pointer,
                    "keyboard" => app::Sub::Keyboard,
                    _ => app::Sub::Nav,
                };
                if next.eq_ignore_ascii_case("pointer") || next.eq_ignore_ascii_case("keyboard") {
                    start_tab = app::Tab::Overview;
                }
                i += 2;
                continue;
            }
            "--theme" => {
                theme_override = next.parse::<usize>().ok();
                i += 2;
                continue;
            }
            "--lang" => {
                lang_override = match next.to_lowercase().as_str() {
                    "en" | "english" | "inggris" => Some(1),
                    "id" | "indonesia" => Some(0),
                    _ => None,
                };
                i += 2;
                continue;
            }
            "--check-update" => {
                check_update = true;
                i += 1;
                continue;
            }
            "--download-update" => {
                download_update = true;
                i += 1;
                continue;
            }
            "--compact" => {
                compact = true;
                i += 1;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    if download_update {
        match update::download_now() {
            Ok(p) => println!("terunduh: {}", p.display()),
            Err(e) => println!("gagal mengunduh: {e}"),
        }
        return;
    }
    if check_update {
        match update::check_now() {
            Ok(Some(v)) => println!("versi baru tersedia: v{v}"),
            Ok(None) => println!("sudah versi terbaru: v{}", update::current()),
            Err(e) => println!("gagal memeriksa pembaruan: {e}"),
        }
        return;
    }
    let shot_mode = shot.is_some();
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("SmartRemote Plus")
        .with_app_id("smartremote-plus")
        .with_inner_size([1100.0, 740.0])
        .with_min_inner_size([960.0, 640.0]);
    if compact {
        viewport = viewport.with_inner_size([360.0, 840.0]).with_min_inner_size([320.0, 480.0]);
    }
    if shot_mode {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(eframe::egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let options = eframe::NativeOptions {
        viewport: {
            match app_icon() {
                Some(icon) => viewport.with_icon(icon),
                None => viewport,
            }
        },
        ..Default::default()
    };
    let res = eframe::run_native(
        "SmartRemote Plus",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot.clone(), start_tab, start_sub, theme_override, lang_override, compact)))),
    );
    if let Err(e) = res {
        eprintln!("Gagal menjalankan aplikasi: {e}");
        std::process::exit(1);
    }
}

fn app_icon() -> Option<eframe::egui::IconData> {
    let bytes: &[u8] = include_bytes!("../assets/icon.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut rgba).ok()?;
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    rgba.truncate(info.buffer_size());
    Some(eframe::egui::IconData { rgba, width: info.width, height: info.height })
}

pub fn save_png(path: &Path, img: &eframe::egui::ColorImage) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let w = img.width() as u32;
    let h = img.height() as u32;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(img.as_raw()).map_err(|e| e.to_string())?;
    Ok(())
}
