pub mod android_bridge;
pub mod app;
pub mod i18n;
pub mod ir;
pub mod panels;
pub mod theme;
pub mod tls;
pub mod tv;
pub mod update;

use std::path::Path;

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

/// Entry point Android (dipanggil NativeActivity lewat cargo-apk).
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_bridge::init(app.clone());
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_title("SmartRemote Plus"),
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "SmartRemote Plus",
        options,
        Box::new(|cc| {
            Ok(Box::new(app::App::new(
                cc,
                None,
                app::Tab::Overview,
                app::Sub::Nav,
                None,
                None,
                // HP portrait: mulai dari tampilan remote satu kolom.
                true,
            )))
        }),
    );
}
