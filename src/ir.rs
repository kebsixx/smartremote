//! Panel Infrared: remote IR polos buat LG webOS (NEC 38 kHz).
//! Kode diambil dari codeset Harmony untuk LG 32LM505BBUA
//! (logitech-harmony-ir-archive, codesets/cc/cc1e4c3bf7abff29.json).

use eframe::egui::{pos2, vec2, Align2, CornerRadius, Rect, Sense, Ui};

use crate::android_bridge;
use crate::app::{color_keys, App, Tab};
use crate::i18n::tr;
use crate::theme::*;

/// Pola timing NEC: header 9ms/4.5ms, bit MSB dulu, mark 560us.
fn nec_pattern(code: u32) -> Vec<i32> {
    let mut p = vec![9000, 4500];
    for i in (0..32).rev() {
        p.push(560);
        p.push(if code >> i & 1 == 1 { 1690 } else { 560 });
    }
    p.push(560);
    p
}

fn lg_code(name: &str) -> Option<u32> {
    Some(match name {
        "Power" => 0x20DF10EF,
        "VolUp" => 0x20DF40BF,
        "VolDown" => 0x20DFC03F,
        "Mute" => 0x20DF906F,
        "ChUp" => 0x20DF00FF,
        "ChDown" => 0x20DF807F,
        "Up" => 0x20DF02FD,
        "Down" => 0x20DF827D,
        "Left" => 0x20DFE01F,
        "Right" => 0x20DF609F,
        "Enter" | "Ok" => 0x20DF22DD,
        "Back" => 0x20DF14EB,
        "Home" => 0x20DF3EC1,
        "Exit" => 0x20DFDA25,
        "Info" => 0x20DF55AA,
        "Guide" => 0x20DFD52A,
        "List" => 0x20DF32CD,
        "Red" => 0x20DF4EB1,
        "Green" => 0x20DF8E71,
        "Yellow" => 0x20DFC639,
        "Blue" => 0x20DF8679,
        "Play" => 0x20DF0DF2,
        "Pause" => 0x20DF5DA2,
        "Stop" => 0x20DF8D72,
        "Ff" => 0x20DF718E,
        "Rew" => 0x20DFF10E,
        "Input" => 0x20DFD02F,
        "0" => 0x20DF08F7,
        "1" => 0x20DF8877,
        "2" => 0x20DF48B7,
        "3" => 0x20DFC837,
        "4" => 0x20DF28D7,
        "5" => 0x20DFA857,
        "6" => 0x20DF6897,
        "7" => 0x20DFE817,
        "8" => 0x20DF18E7,
        "9" => 0x20DF9867,
        _ => return None,
    })
}

impl App {
    /// Ganti mode WiFi ↔ IR. Saat masuk IR, toggle Play/Pause dimulai ulang
    /// dari Play karena IR tidak punya umpan balik status pemutaran.
    pub(crate) fn set_show_ir(&mut self, ir: bool) {
        if ir && !self.show_ir {
            self.ir_playing = false;
        }
        self.show_ir = ir;
    }

    /// Thumb bar Android: aksi tersering di-pin di zona jempol (bawah tengah),
    /// mengikuti transport aktif (WiFi atau IR). Power sengaja tidak ikut —
    /// tetap di header atas, susah terjangkau untuk menghindari kepencet.
    #[cfg(target_os = "android")]
    pub(crate) fn thumb_bar(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let gap = 8.0;
        let bw = (w - gap * 4.0) / 5.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            // Ikon saja: label "Kembali"/"Vol −" terpotong di layar 360dp.
            for (cmd, label, icon) in [
                ("VolDown", "", Some("minus")),
                ("Back", "", Some("back")),
                ("Enter", "OK", None),
                ("Home", "", Some("home")),
                ("VolUp", "", Some("plus")),
            ] {
                let kind = if cmd == "Enter" { Kind::Accent } else { Kind::Tonal };
                if btn(ui, vec2(bw, 48.0), label, icon, kind).clicked() {
                    if self.show_ir {
                        self.ir_send(cmd);
                    } else {
                        self.press(cmd);
                    }
                }
            }
        });
    }

    /// M3 navigation bar (Android compact): 5 destinasi top-level dengan
    /// indikator pill + label. Semua destinasi dirender satu kolom compact.
    #[cfg(target_os = "android")]
    pub(crate) fn android_nav_bar(&mut self, ui: &mut Ui) {
        let p = *c();
        let w = ui.available_width();
        let gap = 4.0;
        let bw = (w - gap * 4.0) / 5.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (tab, label, icon) in [
                (Tab::Overview, "Ringkasan", "home"),
                (Tab::Apps, "Aplikasi", "apps"),
                (Tab::Macro, "Makro", "macro"),
                (Tab::Tv, "Info TV", "tv"),
                (Tab::Settings, "Pengaturan", "sliders"),
            ] {
                let selected = tab == self.tab;
                let (rect, resp) = ui.allocate_exact_size(vec2(bw, 62.0), Sense::click());
                let painter = ui.painter().clone();
                if selected {
                    let pill = Rect::from_center_size(
                        pos2(rect.center().x, rect.top() + 20.0),
                        vec2(56.0, 32.0),
                    );
                    painter.rect_filled(pill, CornerRadius::same(16), p.accent_soft);
                }
                draw_icon(
                    &painter,
                    icon,
                    pos2(rect.center().x, rect.top() + 20.0),
                    22.0,
                    if selected { p.text } else { p.muted },
                );
                painter.text(
                    pos2(rect.center().x, rect.bottom() - 10.0),
                    Align2::CENTER_CENTER,
                    tr(label),
                    if selected { bold(11.0) } else { font(11.0) },
                    if selected { p.text } else { p.muted },
                );
                if resp.clicked() {
                    self.tab = tab;
                }
            }
        });
    }

    fn ir_send(&mut self, name: &str) {
        let Some(code) = lg_code(name) else { return };
        // shortcut: tap berulang buat volume/channel, belum ada long-press repeat.
        self.ir_note = Some(match android_bridge::ir_transmit(38000, &nec_pattern(code)) {
            Ok(()) => (true, format!("{}: {name}", tr("Terkirim"))),
            Err(e) => (false, format!("{}: {e}", tr("Gagal mengirim IR"))),
        });
    }

    pub(crate) fn tab_ir(&mut self, ui: &mut Ui) {
        self.ir_panel(ui);
    }

    pub(crate) fn ir_panel(&mut self, ui: &mut Ui) {
        let p = *c();
        if self.ir_has.is_none() {
            let (ok, diag) = android_bridge::ir_probe();
            self.ir_has = Some(ok);
            self.ir_diag = Some(diag);
        }
        ui.label(
            eframe::egui::RichText::new(tr("Inframerah — LG"))
                .font(display(20.0))
                .color(p.text),
        );
        ui.label(
            eframe::egui::RichText::new(
                tr("Remote IR tanpa Wi-Fi. Arahkan bagian atas HP ke TV."),
            )
            .font(font(12.0))
            .color(p.muted),
        );
        ui.add_space(6.0);

        // Umpan balik tepat di bawah judul supaya kelihatan saat tombol atas ditekan.
        if let Some((ok, note)) = &self.ir_note {
            let color = if *ok { p.green } else { p.danger };
            ui.label(
                eframe::egui::RichText::new(note.clone())
                    .font(font(12.0))
                    .color(color),
            );
            ui.add_space(4.0);
        }

        if self.ir_has != Some(true) {
            ui.label(
                eframe::egui::RichText::new(
                    tr("HP ini tidak menyediakan IR blaster yang bisa dipakai aplikasi."),
                )
                .font(font(12.5))
                .color(p.danger),
            );
            if let Some(diag) = &self.ir_diag {
                ui.add_space(4.0);
                ui.label(
                    eframe::egui::RichText::new(diag.clone())
                        .font(font(11.0))
                        .color(p.dim),
                );
            }
            return;
        }

        let w = ui.available_width();
        let gap = 8.0;
        macro_rules! row4 {
            ($ui:expr, $items:expr) => {{
                let bw = (w - gap * 3.0) / 4.0;
                $ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (cmd, label, icon) in $items {
                        if btn(ui, vec2(bw, 44.0), tr(label), *icon, Kind::Key).clicked() {
                            self.ir_send(cmd);
                        }
                    }
                });
            }};
        }

        row4!(
            ui,
            &[
                ("Power", "Power", Some("power")),
                ("Home", "Home", Some("home")),
                ("Back", "Kembali", Some("back")),
                ("Input", "Input", None),
            ]
        );
        ui.add_space(6.0);
        row4!(
            ui,
            &[
                ("VolDown", "Vol −", Some("minus")),
                ("VolUp", "Vol +", Some("plus")),
                ("ChDown", "CH −", Some("chev_down")),
                ("ChUp", "CH +", Some("chev_up")),
            ]
        );
        ui.add_space(6.0);
        row4!(
            ui,
            &[
                ("Mute", "Bisu", Some("mute")),
                ("Exit", "Exit", Some("x")),
                ("Info", "Info", Some("info")),
                ("Guide", "Panduan", Some("list")),
            ]
        );

        ui.add_space(10.0);
        card(ui, |ui| {
            let w = ui.available_width();
            let size = (w - 8.0).min(210.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, size), Sense::hover());
            let d = Rect::from_center_size(r.center(), vec2(size, size));
            if let Some(name) = dpad(ui, d, "ir-main", true) {
                let cmd = if name == "Ok" { "Enter" } else { name };
                self.ir_send(cmd);
            }
        });

        ui.add_space(10.0);
        // Transport 3 kolom supaya label Mundur/Maju tidak terpotong di layar sempit.
        let bw3 = (w - gap * 2.0) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if btn(ui, vec2(bw3, 44.0), "Mundur", Some("rew"), Kind::Key).clicked() {
                self.ir_send("Rew");
            }
            let (picon, plabel) = if self.ir_playing { ("pause", "Jeda") } else { ("play", "Play") };
            if btn(ui, vec2(bw3, 44.0), plabel, Some(picon), Kind::Key).clicked() {
                let cmd = toggle_play_pause(&mut self.ir_playing);
                self.ir_send(cmd);
            }
            if btn(ui, vec2(bw3, 44.0), "Maju", Some("ff"), Kind::Key).clicked() {
                self.ir_send("Ff");
            }
        });
        ui.add_space(6.0);
        let bw2 = (w - gap) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if btn(ui, vec2(bw2, 44.0), "Stop", Some("stop"), Kind::Key).clicked() {
                self.ir_playing = false;
                self.ir_send("Stop");
            }
            if btn(ui, vec2(bw2, 44.0), "Daftar", Some("list"), Kind::Key).clicked() {
                self.ir_send("List");
            }
        });
        ui.add_space(8.0);
        let bar_h = if cfg!(target_os = "android") { 32.0 } else { 30.0 };
        if let Some(cmd) = color_keys(ui, bar_h) {
            self.ir_send(&cmd);
        }

        ui.add_space(10.0);
        card(ui, |ui| {
            let w = ui.available_width();
            let gap = 8.0;
            let bw = (w - gap * 2.0) / 3.0;
            for row in ["123", "456", "789"] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for d in row.chars() {
                        let s: &str = match d {
                            '1' => "1",
                            '2' => "2",
                            '3' => "3",
                            '4' => "4",
                            '5' => "5",
                            '6' => "6",
                            '7' => "7",
                            '8' => "8",
                            _ => "9",
                        };
                        if btn(ui, vec2(bw, 44.0), s, None, Kind::Soft).clicked() {
                            self.ir_send(s);
                        }
                    }
                });
                ui.add_space(6.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                let _ = ui.allocate_exact_size(vec2(bw, 44.0), Sense::hover());
                if btn(ui, vec2(bw, 44.0), "0", None, Kind::Soft).clicked() {
                    self.ir_send("0");
                }
            });
        });
    }
}

/// Toggle Play/Pause lokal untuk IR: state `false` = terakhir dikirim Play
/// (tampilkan Play), `true` = sedang main (tampilkan Pause).
fn toggle_play_pause(playing: &mut bool) -> &'static str {
    *playing = !*playing;
    if *playing { "Play" } else { "Pause" }
}

/// Deteksi swipe horizontal untuk ganti mode WiFi (false) ↔ Inframerah (true).
pub(crate) fn swipe_target(
    current_ir: bool,
    origin: eframe::egui::Pos2,
    end: eframe::egui::Pos2,
    area: Rect,
    blocked: Option<Rect>,
) -> Option<bool> {
    if !area.contains(origin) || blocked.is_some_and(|r| r.contains(origin)) {
        return None;
    }
    let dx = end.x - origin.x;
    let dy = end.y - origin.y;
    if dx.abs() < 56.0 || dx.abs() <= dy.abs() * 1.5 {
        return None;
    }
    if dx < 0.0 && !current_ir {
        Some(true)
    } else if dx > 0.0 && current_ir {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nec_pattern_matches_lg_timing() {
        let p = nec_pattern(0x20DF10EF);
        assert_eq!(p.len(), 67);
        assert_eq!(&p[..2], &[9000, 4500]);
        // 0x20DF10EF = 0010... → bit31=0 (space 560), bit30=0, bit29=1 (space 1690)
        assert_eq!(&p[2..6], &[560, 560, 560, 560]);
        assert_eq!(&p[6..8], &[560, 1690]);
        assert_eq!(*p.last().unwrap(), 560);
    }

    #[test]
    fn ir_play_pause_toggle_alternates_codes() {
        let mut playing = false;
        assert_eq!(toggle_play_pause(&mut playing), "Play");
        assert_eq!(lg_code("Play"), Some(0x20DF0DF2));
        assert_eq!(toggle_play_pause(&mut playing), "Pause");
        assert_eq!(lg_code("Pause"), Some(0x20DF5DA2));
        assert!(playing == false);
    }

    #[test]
    fn swipe_switches_transport_without_blocking_scroll_or_slider() {
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(360.0, 700.0));
        let slider = Some(Rect::from_min_max(pos2(60.0, 160.0), pos2(240.0, 210.0)));
        // Swipe kiri dari WiFi -> IR
        assert_eq!(swipe_target(false, pos2(280.0, 400.0), pos2(120.0, 410.0), area, slider), Some(true));
        // Swipe kanan dari IR -> WiFi
        assert_eq!(swipe_target(true, pos2(100.0, 400.0), pos2(260.0, 415.0), area, slider), Some(false));
        // Swipe kanan saat sudah WiFi -> tidak berubah
        assert_eq!(swipe_target(false, pos2(100.0, 400.0), pos2(260.0, 400.0), area, slider), None);
        // Scroll vertikal -> diabaikan
        assert_eq!(swipe_target(false, pos2(200.0, 400.0), pos2(160.0, 250.0), area, slider), None);
        // Jarak terlalu pendek -> diabaikan
        assert_eq!(swipe_target(false, pos2(200.0, 400.0), pos2(170.0, 400.0), area, slider), None);
        // Drag mulai dari slider volume -> diabaikan
        assert_eq!(swipe_target(false, pos2(150.0, 180.0), pos2(30.0, 180.0), area, slider), None);
        // Mulai di luar area Overview -> diabaikan
        assert_eq!(swipe_target(false, pos2(200.0, 750.0), pos2(50.0, 750.0), area, slider), None);
    }
}
