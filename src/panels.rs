use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Id, Layout, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui,
};

use crate::app::{macro_preview, monogram, step_label, truncate, App, Status, Tab};
use crate::i18n::{is_en, set_en, tr};
use crate::trf;
use crate::theme::*;
use crate::tv::{AppRef, Cmd, Macro, MacroStep};
use crate::update;

fn page_header(ui: &mut Ui, title: &str, sub: &str) {
    let p = *c();
    ui.add_space(2.0);
    let size = if cfg!(target_os = "android") { 22.0 } else { 24.0 };
    ui.label(RichText::new(tr(title)).font(display(size)).color(p.text));
    ui.label(RichText::new(tr(sub)).font(font(12.5)).color(p.muted));
}

fn kv_row(ui: &mut Ui, key: &str, value: &str) {
    let p = *c();
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr(key), font(12.5), p.muted);
    ui.painter().text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, truncate(value, 34), bold(12.5), p.text);
    ui.painter().line_segment(
        [pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())],
        Stroke::new(1.0, mix(p.panel, p.line, 0.55)),
    );
}

impl App {
    // ================= APLIKASI =================

    pub(crate) fn tab_apps(&mut self, ui: &mut Ui) {
        let p = *c();
        let w = ui.available_width();
        // Layar sempit (Android): subtitle wrap 2 baris di bawah judul, tidak tertutup tombol Muat ulang.
        let narrow = w < 560.0;
        let (rect, _) = ui.allocate_exact_size(vec2(w, if narrow { 82.0 } else { 58.0 }), Sense::hover());
        let painter = ui.painter().clone();
        let title_size = if cfg!(target_os = "android") { 22.0 } else { 24.0 };
        painter.text(pos2(rect.left(), rect.top() + 15.0), Align2::LEFT_CENTER, tr("Aplikasi di TV"), display(title_size), p.text);
        let sub = painter.layout(
            tr("Ketuk aplikasi untuk membukanya. Tanda bintang menyematkan aplikasi ke favorit di Ringkasan.").to_string(),
            font(12.0),
            p.muted,
            if narrow { (w - 118.0).max(120.0) } else { w },
        );
        painter.galley(
            pos2(rect.left(), rect.top() + if narrow { 34.0 } else { 32.0 }),
            sub,
            p.muted,
        );
        let refresh_h = if cfg!(target_os = "android") { 48.0 } else { 34.0 };
        let refresh = Rect::from_min_size(pos2(rect.right() - 106.0, rect.top() + 7.0), vec2(106.0, refresh_h));
        let rresp = ui.interact(refresh, Id::new("apps_refresh"), Sense::click());
        painter.rect_filled(refresh, CornerRadius::same(7), if rresp.hovered() { p.hover } else { p.field });
        painter.rect_stroke(refresh, CornerRadius::same(7), Stroke::new(1.0, if rresp.hovered() { p.line_strong } else { p.line }), StrokeKind::Inside);
        draw_icon(&painter, "refresh", pos2(refresh.left() + 19.0, refresh.center().y), 14.0, if rresp.hovered() { p.accent } else { p.muted });
        painter.text(pos2(refresh.left() + 32.0, refresh.center().y), Align2::LEFT_CENTER, tr("Muat ulang"), bold(11.5), if rresp.hovered() { p.text } else { p.muted });
        if rresp.clicked() {
            self.do_cmd(Cmd::RequestApps);
            if self.demo_on {
                self.demo_sync();
            }
            self.toast_msg("Memuat ulang daftar aplikasi...");
        }
        ui.add_space(6.0);

        if !self.demo_or_connected() {
            card(ui, |ui| {
                ui.add_space(22.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 32.0, p.field);
                    ui.painter().circle_stroke(r.center(), 32.0, Stroke::new(1.0, p.line));
                    draw_icon(ui.painter(), "apps", r.center(), 26.0, p.accent);
                    ui.add_space(12.0);
                    ui.label(RichText::new(tr("Belum terhubung ke TV")).font(display(22.0)).color(p.text));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(tr("Hubungkan ke TV dulu untuk melihat dan membuka aplikasi, atau coba Mode Demo."))
                            .font(font(12.5))
                            .color(p.muted),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        let w = ui.available_width();
                        ui.add_space(((w - 320.0) / 2.0).max(0.0));
                        if btn(ui, vec2(150.0, 42.0), "Cari TV", Some("wifi"), Kind::Accent).clicked() {
                            self.tab = Tab::Tv;
                            self.start_discovery();
                        }
                        if btn(ui, vec2(160.0, 42.0), "Mode Demo", Some("play"), Kind::Key).clicked() {
                            self.set_demo(true);
                        }
                    });
                });
                ui.add_space(22.0);
            });
            self.footer(ui);
            return;
        }

        let favs = self.cfg.favorites.clone();
        if !favs.is_empty() {
            ui.label(RichText::new(tr("Favorit")).font(bold(13.0)).color(p.text));
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for f in &favs {
                    let cw = (f.name.chars().count() as f32 * 7.2 + 46.0).clamp(88.0, 220.0);
                    let (r, resp) = ui.allocate_exact_size(vec2(cw, 34.0), Sense::click());
                    paint_chip(ui.painter(), r, &resp, &truncate(&f.name, 16), app_color(&f.id), true);
                    if resp.clicked() {
                        self.do_cmd(Cmd::LaunchApp { id: f.id.clone() });
                        self.toast_msg(trf!("Membuka {}..." => "Opening {}...", f.name));
                    }
                }
            });
            ui.add_space(12.0);
            ui.label(RichText::new(tr("Semua aplikasi")).font(bold(13.0)).color(p.text));
            ui.add_space(2.0);
        }

        if self.apps.is_empty() {
            card(ui, |ui| {
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(tr("Daftar aplikasi belum diterima dari TV.")).font(bold(14.0)).color(p.text));
                    ui.label(RichText::new(tr("Tekan Muat ulang. Pastikan TV sudah menyetujui koneksi dari komputer ini.")).font(font(12.0)).color(p.muted));
                    ui.add_space(10.0);
                    if btn(ui, vec2(160.0, 38.0), "Muat ulang", Some("refresh"), Kind::Key).clicked() {
                        self.do_cmd(Cmd::RequestApps);
                    }
                });
                ui.add_space(18.0);
            });
            self.footer(ui);
            return;
        }

        let apps = self.apps.clone();
        let gap = 10.0;
        let cols = 4usize;
        let cw = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut launch: Option<(String, String)> = None;
        let mut fav_toggle: Option<String> = None;
        for chunk in apps.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for app in chunk {
                    let (r, resp) = ui.allocate_exact_size(vec2(cw, 94.0), Sense::click());
                    let star_r = if cfg!(target_os = "android") {
                        Rect::from_center_size(pos2(r.right() - 21.0, r.top() + 21.0), vec2(42.0, 42.0))
                    } else {
                        Rect::from_min_size(pos2(r.right() - 32.0, r.top() + 4.0), vec2(28.0, 28.0))
                    };
                    let is_fav = self.cfg.favorites.iter().any(|f| f.id == app.id);
                    let sresp = ui.interact(star_r, Id::new(("fav", &app.id)), Sense::click());
                    let painter = ui.painter().clone();
                    let hov = resp.hovered() && !sresp.hovered();
                    painter.rect_filled(r, CornerRadius::same(9), if hov { p.hover } else { p.field });
                    painter.rect_stroke(r, CornerRadius::same(9), Stroke::new(1.0, if hov { p.line_strong } else { mix(p.line, p.panel, 0.35) }), StrokeKind::Inside);
                    let tile = Rect::from_center_size(pos2(r.center().x, r.top() + 34.0), vec2(36.0, 36.0));
                    painter.rect_filled(tile, CornerRadius::same(10), app_color(&app.id));
                    painter.text(tile.center(), Align2::CENTER_CENTER, monogram(&app.title), bold(13.5), Color32::WHITE);
                    painter.text(pos2(r.center().x, r.top() + 73.0), Align2::CENTER_CENTER, truncate(&app.title, 16), font(12.0), p.text);
                    draw_icon(&painter, if is_fav { "star_fill" } else { "star" }, star_r.center(), 15.0, if is_fav || sresp.hovered() { p.gold } else { p.dim });
                    if sresp.clicked() {
                        fav_toggle = Some(app.id.clone());
                    } else if resp.clicked() {
                        launch = Some((app.id.clone(), app.title.clone()));
                    }
                }
            });
            ui.add_space(0.0);
        }
        if let Some(id) = fav_toggle {
            if let Some(pos) = self.cfg.favorites.iter().position(|f| f.id == id) {
                let name = self.cfg.favorites.remove(pos).name;
                self.save();
                self.toast_msg(trf!("{} dihapus dari favorit." => "{} removed from favorites.", name));
            } else if let Some(app) = self.apps.iter().find(|a| a.id == id) {
                self.cfg.favorites.push(AppRef { id: app.id.clone(), name: app.title.clone() });
                self.save();
                self.toast_msg(trf!("{} ditambahkan ke favorit." => "{} added to favorites.", app.title));
            }
        }
        if let Some((id, title)) = launch {
            self.do_cmd(Cmd::LaunchApp { id });
            self.toast_msg(trf!("Membuka {}..." => "Opening {}...", title));
        }
        ui.add_space(8.0);
        ui.label(RichText::new(tr("Aplikasi yang muncul tergantung pada TV dan region Anda.")).font(font(11.5)).color(p.dim));
        self.footer(ui);
    }

    // ================= MAKRO =================

    pub(crate) fn tab_macro(&mut self, ui: &mut Ui) {
        let p = *c();
        page_header(ui, "Makro", "Gabungkan beberapa tombol menjadi satu urutan, lalu jalankan dengan sekali tekan.");

        let gap = 16.0;
        let full = ui.available_width();
        // Layar sempit (Android): kolom ditumpuk vertikal, bukan disampingkan.
        let stacked = full < 640.0;
        let left_w = if stacked { full } else { ((full - gap) * 0.40).max(300.0) };
        let right_w = if stacked { full } else { (full - gap - left_w).max(300.0) };
        let layout = if stacked { Layout::top_down(egui::Align::Min) } else { Layout::left_to_right(egui::Align::Min) };

        let mut to_run: Option<(String, Vec<MacroStep>)> = None;
        let mut to_delete: Option<usize> = None;

        ui.allocate_ui_with_layout(vec2(full, 0.0), layout, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(left_w);
                let macros = self.cfg.macros.clone();
                if macros.is_empty() {
                    card(ui, |ui| {
                        ui.add_space(26.0);
                        ui.vertical_centered(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(60.0, 60.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 30.0, p.field);
                            ui.painter().circle_stroke(r.center(), 30.0, Stroke::new(1.0, p.line));
                            draw_icon(ui.painter(), "macro", r.center(), 22.0, p.accent);
                            ui.add_space(10.0);
                            ui.label(RichText::new(tr("Belum ada makro")).font(display(20.0)).color(p.text));
                            ui.add_space(2.0);
                            ui.label(RichText::new(tr("Susun makro pertama Anda di editor di bawah ini.")).font(font(12.0)).color(p.muted));
                            ui.label(RichText::new(tr("Contoh: Home, buka Film, Vol +.")).font(font(12.0)).color(p.muted));
                        });
                        ui.add_space(26.0);
                    });
                }
                for (i, m) in macros.iter().enumerate() {
                    card(ui, |ui| {
                        let w = ui.available_width();
                        let row_h = if cfg!(target_os = "android") { 56.0 } else { 46.0 };
                        let (rect, _) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());
                        let painter = ui.painter().clone();
                        painter.text(pos2(rect.left(), rect.top() + 12.0), Align2::LEFT_CENTER, truncate(&m.name, 22), bold(14.0), p.text);
                        painter.text(pos2(rect.left(), rect.top() + 32.0), Align2::LEFT_CENTER, truncate(&macro_preview(&m.steps), 34), font(11.0), p.muted);
                        let btn_h = if cfg!(target_os = "android") { 48.0 } else { 34.0 };
                        let del_w = if cfg!(target_os = "android") { 48.0 } else { 34.0 };
                        let run_r = Rect::from_min_size(pos2(rect.right() - 98.0, rect.center().y - btn_h / 2.0), vec2(98.0, btn_h));
                        let del_r = Rect::from_min_size(pos2(rect.right() - 98.0 - 6.0 - del_w, rect.center().y - btn_h / 2.0), vec2(del_w, btn_h));
                        let rresp = ui.interact(run_r, Id::new(("macro_run", i)), Sense::click());
                        let dresp = ui.interact(del_r, Id::new(("macro_del", i)), Sense::click());
                        painter.rect_filled(run_r, CornerRadius::same(7), if rresp.hovered() { p.accent_hover } else { p.accent });
                        draw_icon(&painter, "play", pos2(run_r.left() + 19.0, run_r.center().y), 13.0, p.on_accent);
                        painter.text(pos2(run_r.left() + 31.0, run_r.center().y), Align2::LEFT_CENTER, tr("Jalankan"), bold(11.5), p.on_accent);
                        painter.rect_filled(del_r, CornerRadius::same(7), if dresp.hovered() { p.hover } else { p.field });
                        painter.rect_stroke(del_r, CornerRadius::same(7), Stroke::new(1.0, if dresp.hovered() { p.line_strong } else { p.line }), StrokeKind::Inside);
                        draw_icon(&painter, "trash", del_r.center(), 15.0, if dresp.hovered() { p.danger } else { p.muted });
                        if rresp.clicked() {
                            to_run = Some((m.name.clone(), m.steps.clone()));
                        }
                        if dresp.clicked() {
                            to_delete = Some(i);
                        }
                    });
                    ui.add_space(8.0);
                }
            });
            ui.add_space(if stacked { 12.0 } else { gap });
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(right_w);
                card(ui, |ui| {
                    ui.label(RichText::new(tr("Buat makro baru")).font(bold(15.0)).color(p.text));
                    ui.label(RichText::new(tr("Beri nama, lalu ketuk tombol untuk menyusun urutannya.")).font(font(11.5)).color(p.muted));
                    ui.add_space(10.0);
                    ui.label(RichText::new(tr("Nama makro")).font(font(11.5)).color(p.dim));
                    let w = ui.available_width();
                    input_frame(ui, w, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.draft_name)
                                .frame(egui::Frame::NONE)
                                .hint_text(RichText::new(tr("Misalnya: Nonton Film")).color(p.dim))
                                .desired_width(f32::INFINITY)
                                .font(font(13.0))
                                .text_color(p.text),
                        );
                    });
                    ui.add_space(12.0);
                    ui.label(RichText::new(tr("Tambahkan langkah")).font(font(11.5)).color(p.dim));
                    ui.add_space(3.0);
                    let choices: [(&str, &str); 20] = [
                        ("Home", "Home"),
                        ("Back", "Kembali"),
                        ("Enter", "OK"),
                        ("Up", "Atas"),
                        ("Down", "Bawah"),
                        ("Left", "Kiri"),
                        ("Right", "Kanan"),
                        ("VolUp", "Vol +"),
                        ("VolDown", "Vol -"),
                        ("Mute", "Bisu"),
                        ("ChUp", "Ch +"),
                        ("ChDown", "Ch -"),
                        ("Play", "Play"),
                        ("Pause", "Jeda"),
                        ("Stop", "Stop"),
                        ("Red", "Merah"),
                        ("Green", "Hijau"),
                        ("Yellow", "Kuning"),
                        ("Blue", "Biru"),
                        ("PowerOff", "Matikan TV"),
                    ];
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for (cmd, label) in choices {
                            let label = tr(label);
                            let cw = label.chars().count() as f32 * 7.0 + 24.0;
                            if btn(ui, vec2(cw, 28.0), label, None, Kind::Soft).clicked() {
                                self.draft_steps.push(MacroStep::Btn(cmd.to_string()));
                            }
                        }
                        if btn(ui, vec2(92.0, 28.0), "Jeda 1 dtk", None, Kind::Soft).clicked() {
                            self.draft_steps.push(MacroStep::Wait(1000));
                        }
                        let apps = self.apps.clone();
                        for app in apps.iter().take(6) {
                            let label = trf!("Buka {}" => "Open {}", truncate(&app.title, 16));
                            let cw = label.chars().count() as f32 * 7.0 + 24.0;
                            if btn(ui, vec2(cw, 28.0), &label, None, Kind::Soft).clicked() {
                                self.draft_steps.push(MacroStep::App { id: app.id.clone(), name: app.title.clone() });
                            }
                        }
                    });
                    ui.add_space(10.0);
                    if self.draft_steps.is_empty() {
                        inset(ui, |ui| {
                            ui.add_space(4.0);
                            ui.label(RichText::new(tr("Belum ada langkah. Ketuk tombol di atas untuk menyusun urutan.")).font(font(12.0)).color(p.dim));
                            ui.add_space(4.0);
                        });
                    } else {
                        let mut remove_idx: Option<usize> = None;
                        let steps = self.draft_steps.clone();
                        for (i, step) in steps.iter().enumerate() {
                            let w = ui.available_width();
                            let row_h = if cfg!(target_os = "android") { 44.0 } else { 34.0 };
                            let (rect, _) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());
                            let painter = ui.painter().clone();
                            painter.rect_filled(rect, CornerRadius::same(6), p.field);
                            painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, p.line), StrokeKind::Inside);
                            let badge = Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), vec2(22.0, 20.0));
                            painter.rect_filled(badge, CornerRadius::same(4), p.accent_soft);
                            painter.text(badge.center(), Align2::CENTER_CENTER, format!("{}", i + 1), bold(10.5), p.accent);
                            painter.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, truncate(&step_label(step), 30), font(12.0), p.text);
                            let xr = if cfg!(target_os = "android") {
                                Rect::from_center_size(pos2(rect.right() - 22.0, rect.center().y), vec2(44.0, 44.0))
                            } else {
                                Rect::from_min_size(pos2(rect.right() - 30.0, rect.top() + 3.0), vec2(26.0, 28.0))
                            };
                            let xresp = ui.interact(xr, Id::new(("draft_del", i)), Sense::click());
                            draw_icon(&painter, "x", xr.center(), 13.0, if xresp.hovered() { p.danger } else { p.muted });
                            if xresp.clicked() {
                                remove_idx = Some(i);
                            }
                            ui.add_space(4.0);
                        }
                        if let Some(i) = remove_idx {
                            self.draft_steps.remove(i);
                        }
                    }
                    ui.add_space(12.0);
                    let gap2 = 8.0;
                    let w = ui.available_width();
                    let bw = (w - gap2) / 2.0;
                    let can_save = !self.draft_name.trim().is_empty() && !self.draft_steps.is_empty();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap2;
                        if btn_enabled(ui, vec2(bw, 40.0), "Simpan Makro", Some("check"), Kind::Accent, can_save).clicked() {
                            self.cfg.macros.push(Macro { name: self.draft_name.trim().to_string(), steps: self.draft_steps.clone() });
                            self.draft_name.clear();
                            self.draft_steps.clear();
                            self.save();
                            self.toast_msg("Makro disimpan.");
                        }
                        let can_clear = !self.draft_steps.is_empty() || !self.draft_name.is_empty();
                        if btn_enabled(ui, vec2(bw, 40.0), "Bersihkan", Some("x"), Kind::Soft, can_clear).clicked() {
                            self.draft_name.clear();
                            self.draft_steps.clear();
                        }
                    });
                });
            });
        });

        if let Some((name, steps)) = to_run {
            self.do_cmd(Cmd::Macro(steps));
            self.toast_msg(trf!("Menjalankan makro {}..." => "Running macro {}...", name));
        }
        if let Some(i) = to_delete {
            if i < self.cfg.macros.len() {
                let name = self.cfg.macros.remove(i).name;
                self.save();
                self.toast_msg(trf!("Makro {} dihapus." => "Macro {} deleted.", name));
            }
        }
        self.footer(ui);
    }

    // ================= INFO TV =================

    pub(crate) fn tab_tv(&mut self, ui: &mut Ui) {
        let p = *c();
        page_header(ui, "Info TV", "Cari TV di jaringan, sambungkan, dan kelola TV yang pernah dipasangkan.");

        let gap = 16.0;
        let full = ui.available_width();
        let stacked = full < 640.0;
        let left_w = if stacked { full } else { ((full - gap) * 0.52).max(330.0) };
        let right_w = if stacked { full } else { (full - gap - left_w).max(300.0) };
        let layout = if stacked { Layout::top_down(egui::Align::Min) } else { Layout::left_to_right(egui::Align::Min) };

        ui.allocate_ui_with_layout(vec2(full, 0.0), layout, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(left_w);
                // ----- connection card -----
                card(ui, |ui| {
                    let w = ui.available_width();
                    let (hrect, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
                    ui.painter().text(pos2(hrect.left(), hrect.center().y), Align2::LEFT_CENTER, tr("Koneksi ke TV"), bold(15.0), p.text);
                    let (dot, status) = self.status_line();
                    let (srect, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
                    let painter = ui.painter().clone();
                    painter.circle_filled(pos2(srect.left() + 5.0, srect.center().y), 4.0, dot);
                    painter.text(pos2(srect.left() + 16.0, srect.center().y), Align2::LEFT_CENTER, truncate(&status, 62), font(12.5), p.muted);
                    ui.add_space(6.0);

                    if !self.demo_on && self.status == Status::NeedPin {
                        inset(ui, |ui| {
                            ui.label(RichText::new(tr("PIN dari TV")).font(bold(13.0)).color(p.amber));
                            ui.label(RichText::new(tr("TV menampilkan kode PIN di layarnya. Ketik PIN di sini lalu kirim.")).font(font(11.5)).color(p.muted));
                            ui.add_space(4.0);
                            let w = ui.available_width();
                            let mut submit_pin = false;
                            if stacked {
                                input_frame(ui, w, |ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.pin_input)
                                            .frame(egui::Frame::NONE)
                                            .hint_text(RichText::new(tr("PIN")).color(p.dim))
                                            .desired_width(f32::INFINITY)
                                            .font(bold(14.0))
                                            .text_color(p.text),
                                    );
                                });
                                ui.add_space(8.0);
                                submit_pin = btn(ui, vec2(w, 34.0), "Kirim PIN", Some("send"), Kind::Accent).clicked();
                            } else {
                                ui.horizontal(|ui| {
                                    input_frame(ui, w - 112.0, |ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.pin_input)
                                                .frame(egui::Frame::NONE)
                                                .hint_text(RichText::new(tr("PIN")).color(p.dim))
                                                .desired_width(f32::INFINITY)
                                                .font(bold(14.0))
                                                .text_color(p.text),
                                        );
                                    });
                                    submit_pin = btn(ui, vec2(104.0, 34.0), "Kirim PIN", Some("send"), Kind::Accent).clicked();
                                });
                            }
                            if submit_pin {
                                let pin = self.pin_input.trim().to_string();
                                if pin.is_empty() {
                                    self.toast_msg("Ketik PIN yang tampil di TV dulu.");
                                } else {
                                    self.do_cmd(Cmd::PairPin(pin));
                                    self.toast_msg("PIN dikirim ke TV.");
                                }
                            }
                        });
                        ui.add_space(8.0);
                    }

                    let w = ui.available_width();
                    let label = if self.discovering { "Mencari TV..." } else { "Cari TV di Wi-Fi" };
                    if btn_enabled(ui, vec2(w, 42.0), label, Some("wifi"), Kind::Accent, !self.discovering).clicked() {
                        self.start_discovery();
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(tr("Mencari lewat SSDP di semua antarmuka jaringan dan memindai port TV (3000) di jaringan lokal. Bisa sampai sekitar 10 detik."))
                            .font(font(11.0))
                            .color(p.dim),
                    );

                    if self.discovering {
                        ui.add_space(8.0);
                        inset(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add(egui::Spinner::new().size(15.0).color(p.accent));
                                ui.label(RichText::new(tr("Sedang mencari TV di jaringan lokal...")).font(font(12.5)).color(p.text));
                            });
                        });
                    }

                    let found = self.found.clone();
                    for f in &found {
                        ui.add_space(6.0);
                        inset(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(28.0, 34.0), Sense::hover());
                                draw_icon(ui.painter(), "tv", ir.center(), 22.0, p.accent);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(RichText::new(&f.name).font(bold(12.5)).color(p.text));
                                    ui.label(RichText::new(&f.ip).font(font(11.5)).color(p.muted));
                                });
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if btn(ui, vec2(96.0, 32.0), "Hubungkan", None, Kind::Accent).clicked() {
                                        self.ip_input = f.ip.clone();
                                        let key = self.cfg.profiles.iter().find(|p2| p2.ip == f.ip).map(|p2| p2.client_key.clone()).unwrap_or_default();
                                        self.connect_to(&f.ip, &key);
                                    }
                                });
                            });
                        });
                    }

                    if !self.discovering && found.is_empty() && !self.demo_on {
                        ui.add_space(8.0);
                        inset(ui, |ui| {
                            ui.label(RichText::new(tr("TV tidak muncul? Periksa ini:")).font(bold(12.5)).color(p.text));
                            ui.add_space(3.0);
                            for (n, line) in [
                                "Pastikan TV menyala dan komputer serta TV tersambung ke jaringan yang sama.",
                                "Di TV buka Pengaturan > Jaringan, lalu aktifkan Mobile TV On atau Turn On via Wi-Fi.",
                                "Bila komputer memakai beberapa jaringan (LAN dan Wi-Fi), sambungkan ke jaringan yang sama dengan TV.",
                                "Isi alamat IP TV secara manual di bawah. Alamatnya terlihat di Pengaturan > Jaringan TV.",
                            ]
                            .iter()
                            .enumerate()
                            {
                                ui.label(RichText::new(format!("{}. {}", n + 1, tr(line))).font(font(11.5)).color(p.muted));
                            }
                        });
                    }

                    ui.add_space(12.0);
                    ui.label(RichText::new(tr("Atau isi alamat IP TV secara manual")).font(font(11.5)).color(p.dim));
                    ui.add_space(3.0);
                    let w = ui.available_width();
                    if stacked {
                        // Android/layar sempit: field penuh, tombol di baris sendiri
                        // supaya label "Connect"/"Hubungkan" tidak terpotong.
                        input_frame(ui, w, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.ip_input)
                                    .frame(egui::Frame::NONE)
                                    .hint_text(RichText::new(tr("192.168.1.20")).color(p.dim))
                                    .desired_width(f32::INFINITY)
                                    .font(font(13.0))
                                    .text_color(p.text),
                            );
                        });
                        ui.add_space(8.0);
                        if btn(ui, vec2(w, 36.0), "Hubungkan", Some("link"), Kind::Key).clicked() {
                            let ip = self.ip_input.trim().to_string();
                            let key = self.cfg.profiles.iter().find(|p2| p2.ip == ip).map(|p2| p2.client_key.clone()).unwrap_or_default();
                            self.connect_to(&ip, &key);
                        }
                    } else {
                        ui.horizontal(|ui| {
                            input_frame(ui, w - 116.0, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.ip_input)
                                        .frame(egui::Frame::NONE)
                                        .hint_text(RichText::new(tr("192.168.1.20")).color(p.dim))
                                        .desired_width(f32::INFINITY)
                                        .font(font(13.0))
                                        .text_color(p.text),
                                );
                            });
                            if btn(ui, vec2(108.0, 36.0), "Hubungkan", Some("link"), Kind::Key).clicked() {
                                let ip = self.ip_input.trim().to_string();
                                let key = self.cfg.profiles.iter().find(|p2| p2.ip == ip).map(|p2| p2.client_key.clone()).unwrap_or_default();
                                self.connect_to(&ip, &key);
                            }
                        });
                    }

                    let connected_like = !self.demo_on && matches!(self.status, Status::Connected | Status::Connecting(_) | Status::NeedPin);
                    if connected_like {
                        ui.add_space(8.0);
                        let w = ui.available_width();
                        if btn(ui, vec2(w, 36.0), "Putuskan dari TV", Some("exit"), Kind::Soft).clicked() {
                            self.disconnect();
                        }
                    }

                    ui.add_space(12.0);
                    hairline(ui);
                    ui.add_space(8.0);
                    let w = ui.available_width();
                    let row_h = if cfg!(target_os = "android") { 48.0 } else { 28.0 };
                    let (row, _) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());
                    let mut demo = self.demo_on;
                    let painter = ui.painter().clone();
                    painter.text(pos2(row.left(), row.center().y), Align2::LEFT_CENTER, tr("Mode Demo (tanpa TV)"), bold(12.5), p.text);
                    let sw = if cfg!(target_os = "android") { 48.0 } else { 26.0 };
                    let mut sw_area = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(row.right() - sw, row.center().y - sw / 2.0), vec2(sw, sw))).layout(Layout::left_to_right(egui::Align::Center)));
                    switch(&mut sw_area, &mut demo, Id::new("tv_demo_switch"));
                    if demo != self.demo_on {
                        self.set_demo(demo);
                    }
                });
            });
            ui.add_space(if stacked { 12.0 } else { gap });
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(right_w);
                // ----- saved TVs -----
                let profiles = self.cfg.profiles.clone();
                let mut connect: Option<(String, String)> = None;
                let mut delete: Option<usize> = None;
                let mut wake: Option<(String, String)> = None;
                let mut mac_edit: Option<(usize, String)> = None;
                card(ui, |ui| {
                    ui.label(RichText::new(tr("TV Tersimpan")).font(bold(14.5)).color(p.text));
                    ui.label(
                        RichText::new(tr("TV yang pernah terhubung tersimpan otomatis beserta kuncinya. Isi alamat MAC agar bisa dinyalakan dari jauh lewat Wake-on-LAN."))
                            .font(font(11.5))
                            .color(p.muted),
                    );
                    ui.add_space(6.0);
                    if profiles.is_empty() {
                        ui.label(RichText::new(tr("Belum ada TV tersimpan.")).font(font(12.0)).color(p.dim));
                    }
                    for (i, prof) in profiles.iter().enumerate() {
                        let name = if prof.name.is_empty() { trf!("TV {}" => "TV {}", prof.ip) } else { prof.name.clone() };
                        let mut mac = prof.mac.clone();
                        inset(ui, |ui| {
                            ui.horizontal(|ui| {
                                draw_icon(ui.painter(), "tv", pos2(ui.cursor().min.x + 10.0, ui.cursor().min.y + 12.0), 18.0, p.muted);
                                ui.add_space(22.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(RichText::new(truncate(&name, 24)).font(bold(12.5)).color(p.text));
                                    ui.label(RichText::new(truncate(&prof.ip, 30)).font(font(11.0)).color(p.muted));
                                });
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if btn(ui, vec2(30.0, 30.0), "", Some("trash"), Kind::Soft).clicked() {
                                        delete = Some(i);
                                    }
                                    if btn(ui, vec2(90.0, 30.0), "Hubungkan", None, Kind::Accent).clicked() {
                                        connect = Some((prof.ip.clone(), prof.client_key.clone()));
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            let w = ui.available_width();
                            if stacked {
                                input_frame(ui, w, |ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut mac)
                                            .frame(egui::Frame::NONE)
                                            .hint_text(RichText::new(tr("MAC, mis. AA:BB:CC:DD:EE:FF")).color(p.dim))
                                            .desired_width(f32::INFINITY)
                                            .font(font(11.0))
                                            .text_color(p.text),
                                    );
                                });
                                ui.add_space(8.0);
                                if btn_enabled(ui, vec2(w, 36.0), "Nyalakan", Some("power"), Kind::Key, !mac.trim().is_empty()).clicked() {
                                    wake = Some((mac.trim().to_string(), prof.ip.clone()));
                                }
                            } else {
                                ui.horizontal(|ui| {
                                    input_frame(ui, w - 104.0, |ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut mac)
                                                .frame(egui::Frame::NONE)
                                                .hint_text(RichText::new(tr("MAC, mis. AA:BB:CC:DD:EE:FF")).color(p.dim))
                                                .desired_width(f32::INFINITY)
                                                .font(font(11.0))
                                                .text_color(p.text),
                                        );
                                    });
                                    if btn_enabled(ui, vec2(96.0, 32.0), "Nyalakan", Some("power"), Kind::Key, !mac.trim().is_empty()).clicked() {
                                        wake = Some((mac.trim().to_string(), prof.ip.clone()));
                                    }
                                });
                            }
                        });
                        if mac != prof.mac {
                            mac_edit = Some((i, mac));
                        }
                        ui.add_space(6.0);
                    }
                });
                if let Some((i, mac)) = mac_edit {
                    if let Some(prof) = self.cfg.profiles.get_mut(i) {
                        prof.mac = mac.trim().to_string();
                        self.save();
                    }
                }
                if let Some((ip, key)) = connect {
                    self.ip_input = ip.clone();
                    self.connect_to(&ip, &key);
                }
                if let Some(i) = delete {
                    if i < self.cfg.profiles.len() {
                        let name = self.cfg.profiles.remove(i).name;
                        if self.cfg.active >= self.cfg.profiles.len() {
                            self.cfg.active = 0;
                        }
                        self.save();
                        self.toast_msg(trf!("{} dihapus dari daftar." => "{} removed from the list.", if name.is_empty() { "TV" } else { &name }));
                    }
                }
                if let Some((mac, ip)) = wake {
                    self.do_cmd(Cmd::Wake { mac, ip });
                    self.toast_msg("Sinyal Wake-on-LAN dikirim.");
                }

                ui.add_space(12.0);
                // ----- device info -----
                card(ui, |ui| {
                    ui.label(RichText::new(tr("Info Perangkat")).font(bold(14.5)).color(p.text));
                    ui.add_space(4.0);
                    let name = if self.demo_on {
                        self.demo.device.clone()
                    } else if !self.device_name.is_empty() {
                        self.device_name.clone()
                    } else {
                        "-".to_string()
                    };
                    let model = if self.demo_on { "Mode Demo".to_string() } else if self.device_model.is_empty() { "-".to_string() } else { self.device_model.clone() };
                    let ip = if self.connected_ip.is_empty() { "-".to_string() } else { self.connected_ip.clone() };
                    kv_row(ui, "Nama TV", &name);
                    kv_row(ui, "Model", &model);
                    kv_row(ui, "Alamat IP", &ip);
                    let status_txt = if self.demo_on {
                        "Demo"
                    } else {
                        match self.status {
                            Status::Connected => tr("Terhubung"),
                            Status::Connecting(_) => tr("Menunggu persetujuan TV"),
                            Status::NeedPin => tr("Menunggu PIN"),
                            Status::Disconnected => tr("Belum terhubung"),
                        }
                    };
                    kv_row(ui, "Status", status_txt);
                });

                ui.add_space(12.0);
                // ----- activity -----
                card(ui, |ui| {
                    ui.label(RichText::new(tr("Aktivitas terakhir")).font(bold(14.5)).color(p.text));
                    ui.add_space(4.0);
                    if self.log.is_empty() {
                        ui.label(RichText::new(tr("Belum ada aktivitas.")).font(font(12.0)).color(p.dim));
                    }
                    for line in self.log.iter().rev().take(6) {
                        let w = ui.available_width();
                        let (r, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
                        ui.painter().circle_filled(pos2(r.left() + 3.0, r.center().y), 2.2, p.accent);
                        ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::LEFT_CENTER, truncate(line, 58), font(11.5), p.muted);
                    }
                });
            });
        });
        self.footer(ui);
    }

    // ================= PENGATURAN =================

    pub(crate) fn tab_settings(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let p = *c();
        page_header(ui, "Pengaturan", "Tema, mode tanpa TV, dan pintasan keyboard.");
        ui.add_space(4.0);
        let gap = 14.0;
        let full = ui.available_width();
        let stacked = full < 640.0;
        let left_w = if stacked { full } else { ((full - gap) * 0.52).max(330.0) };
        let right_w = if stacked { full } else { (full - gap - left_w).max(300.0) };
        let layout = if stacked { Layout::top_down(egui::Align::Min) } else { Layout::left_to_right(egui::Align::Min) };

        ui.allocate_ui_with_layout(vec2(full, 0.0), layout, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(left_w);
                card(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(RichText::new(tr("Tema")).font(bold(14.0)).color(p.text));
                        ui.add_space(6.0);
                        plus_badge(ui);
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr("Lima tema lengkap; warna teks dan tombol ikut menyesuaikan.")).font(font(11.5)).color(p.muted));
                    ui.add_space(12.0);
                    let gap_t = 12.0;
                    let w = ui.available_width();
                    let tw = (w - gap_t) / 2.0;
                    let mut pick: Option<usize> = None;
                    for row in 0..3 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap_t;
                            for col in 0..2 {
                                let i = row * 2 + col;
                                if i >= THEME_INFO.len() {
                                    break;
                                }
                                let (name, desc) = THEME_INFO[i];
                                let (name, desc) = (tr(name), tr(desc));
                                let pal = pal_at(i);
                                let active = theme_index() == i;
                                let card_h = if cfg!(target_os = "android") { 108.0 } else { 96.0 };
                                let (r, resp) = ui.allocate_exact_size(vec2(tw, card_h), Sense::click());
                                let painter = ui.painter().clone();
                                let hov = resp.hovered();
                                painter.rect_filled(r, CornerRadius::same(8), pal.bg);
                                painter.rect_stroke(
                                    r,
                                    CornerRadius::same(8),
                                    Stroke::new(
                                        if active { 1.5 } else { 1.0 },
                                        if active { pal.accent } else if hov { mix(pal.line_strong, pal.accent, 0.35) } else { pal.line },
                                    ),
                                    StrokeKind::Inside,
                                );
                                // Miniature of the console so the palette can be judged at a glance.
                                let mini = Rect::from_min_size(pos2(r.left() + 8.0, r.top() + 7.0), vec2(r.width() - 16.0, 40.0));
                                painter.rect_filled(mini, CornerRadius::same(4), pal.bg);
                                painter.rect_stroke(mini, CornerRadius::same(4), Stroke::new(1.0, pal.line), StrokeKind::Inside);
                                let side = Rect::from_min_size(mini.min, vec2(14.0, mini.height()));
                                painter.rect_filled(side, CornerRadius::same(4), pal.sidebar);
                                painter.rect_filled(Rect::from_center_size(pos2(side.center().x, side.top() + 9.0), vec2(5.0, 5.0)), CornerRadius::same(1), pal.accent);
                                painter.rect_filled(Rect::from_center_size(pos2(side.center().x, side.top() + 19.0), vec2(6.0, 2.0)), CornerRadius::same(1), pal.line_strong);
                                painter.rect_filled(Rect::from_center_size(pos2(side.center().x, side.top() + 25.0), vec2(6.0, 2.0)), CornerRadius::same(1), pal.line);
                                let bx = side.right() + 6.0;
                                let top = Rect::from_min_size(pos2(bx, mini.top() + 5.0), vec2(mini.right() - bx - 6.0, 11.0));
                                painter.rect_filled(top, CornerRadius::same(3), pal.panel);
                                painter.rect_filled(Rect::from_min_size(pos2(top.left() + 5.0, top.center().y - 1.5), vec2(12.0, 3.0)), CornerRadius::same(1), pal.text);
                                painter.rect_filled(Rect::from_min_size(pos2(top.right() - 12.0, top.center().y - 3.0), vec2(8.0, 6.0)), CornerRadius::same(2), pal.accent);
                                for (k, dot) in [(0.0_f32, pal.accent), (30.0, pal.gold)] {
                                    let tile = Rect::from_min_size(pos2(bx + k, mini.top() + 22.0), vec2(25.0, 14.0));
                                    painter.rect_filled(tile, CornerRadius::same(3), pal.field);
                                    painter.rect_stroke(tile, CornerRadius::same(3), Stroke::new(1.0, pal.line), StrokeKind::Inside);
                                    painter.circle_filled(pos2(tile.left() + 8.0, tile.center().y), 3.0, dot);
                                    painter.rect_filled(Rect::from_min_size(pos2(tile.left() + 14.0, tile.center().y - 1.5), vec2(7.0, 3.0)), CornerRadius::same(1), pal.muted);
                                }
                                let tp = painter.with_clip_rect(r.shrink2(vec2(8.0, 4.0)));
                                tp.text(pos2(r.left() + 10.0, r.top() + 63.0), Align2::LEFT_CENTER, name, bold(12.5), pal.text);
                                if active {
                                    tp.circle_filled(pos2(r.right() - 14.0, r.top() + 63.0), 3.0, pal.accent);
                                    tp.text(pos2(r.right() - 21.0, r.top() + 63.0), Align2::RIGHT_CENTER, tr("Dipakai"), font(10.5), pal.accent);
                                }
                                let desc_g = tp.layout(desc.to_string(), font(10.5), pal.muted, (r.width() - 20.0).max(40.0));
                                tp.galley(pos2(r.left() + 10.0, r.top() + 74.0), desc_g, pal.muted);
                                if resp.clicked() && !active {
                                    pick = Some(i);
                                }
                            }
                        });
                        if row < 2 {
                            ui.add_space(gap_t);
                        }
                    }
                    if let Some(i) = pick {
                        self.cfg.theme = i;
                        set_theme(i);
                        install_style(ctx);
                        self.save();
                        self.toast_msg(trf!("Tema {} dipakai." => "Theme {} applied.", tr(THEME_INFO[i].0)));
                        ctx.request_repaint();
                    }
                });

                ui.add_space(12.0);
                card(ui, |ui| {
                    ui.label(RichText::new(tr("Pintasan keyboard")).font(bold(14.0)).color(p.text));
                    ui.label(RichText::new(tr("Berfungsi di tab Ringkasan, sub-tab Navigasi, saat tidak mengetik.")).font(font(11.5)).color(p.muted));
                    ui.add_space(4.0);
                    let rows = [
                        ("Panah atas, bawah, kiri, kanan", "Menggerakkan pilihan di TV"),
                        ("Enter", "OK atau pilih"),
                        ("Backspace", "Kembali"),
                        ("Esc", "Keluar"),
                        ("+ dan -", "Volume naik dan turun"),
                        ("M", "Bisu atau nyalakan suara"),
                    ];
                    for (i, (keys, action)) in rows.iter().enumerate() {
                        let (keys, action) = (tr(keys), tr(action));
                        let w = ui.available_width();
                        let (r, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
                        ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, keys, bold(12.0), p.text);
                        ui.painter().text(pos2(r.right(), r.center().y), Align2::RIGHT_CENTER, action, font(12.0), p.muted);
                        if i < rows.len() - 1 {
                            ui.painter().line_segment(
                                [pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())],
                                Stroke::new(1.0, mix(p.panel, p.line, 0.55)),
                            );
                        }
                    }
                });
            });
            ui.add_space(if stacked { 12.0 } else { gap });
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(right_w);
                card(ui, |ui| {
                    let w = ui.available_width();
                    let (r, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
                    let painter = ui.painter().clone();
                    painter.text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, tr("Bahasa"), bold(14.0), p.text);
                    let mut en = is_en();
                    painter.text(pos2(r.right() - 54.0, r.center().y), Align2::RIGHT_CENTER, if en { "English" } else { "Indonesia" }, font(11.0), if en { p.accent } else { p.dim });
                    let mut area = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(Rect::from_min_size(pos2(r.right() - 46.0, r.center().y - 12.0), vec2(46.0, 26.0)))
                            .layout(Layout::left_to_right(egui::Align::Center)),
                    );
                    switch(&mut area, &mut en, Id::new("set_lang_switch"));
                    if en != is_en() {
                        set_en(en);
                        self.cfg.lang = if en { 1 } else { 0 };
                        self.save();
                        self.relang();
                    }
                    ui.label(RichText::new(tr("Indonesia atau English untuk seluruh teks aplikasi.")).font(font(11.5)).color(p.muted));
                });

                ui.add_space(12.0);
                card(ui, |ui| {
                    let w = ui.available_width();
                    let (r, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
                    let painter = ui.painter().clone();
                    painter.text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, tr("Mode Demo (tanpa TV)"), bold(14.0), p.text);
                    let demo_on = self.demo_on;
                    let tag = tr(if demo_on { "Aktif" } else { "Mati" });
                    let tag_w = 46.0;
                    painter.text(pos2(r.right() - 46.0 - 8.0, r.center().y), Align2::RIGHT_CENTER, tag, font(11.0), if demo_on { p.accent } else { p.dim });
                    let mut area = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(Rect::from_min_size(pos2(r.right() - tag_w, r.center().y - 12.0), vec2(tag_w, 26.0)))
                            .layout(Layout::left_to_right(egui::Align::Center)),
                    );
                    let mut demo = demo_on;
                    switch(&mut area, &mut demo, Id::new("set_demo_switch"));
                    if demo != demo_on {
                        self.set_demo(demo);
                    }
                    ui.label(
                        RichText::new(tr("Semua tombol bekerja tanpa TV memakai data contoh. Matikan untuk memakai TV sungguhan."))
                            .font(font(11.5))
                            .color(p.muted),
                    );
                });

                ui.add_space(12.0);
                card(ui, |ui| {
                    ui.label(RichText::new(tr("Tentang")).font(bold(14.0)).color(p.text));
                    ui.add_space(2.0);
                    ui.label(RichText::new(format!("SmartRemote Plus {}", update::current())).font(display(18.0)).color(p.text));
                    ui.add_space(6.0);
                    if let Some(v) = self.update_available.clone() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(trf!("Pembaruan v{}" => "Update v{}", v)).font(font(11.5)).color(p.accent));
                            ui.add_space(10.0);
                            if self.update_downloading {
                                ui.label(RichText::new(tr("Mengunduh pembaruan...")).font(font(11.5)).color(p.muted));
                            } else if btn(ui, vec2(104.0, 28.0), "Pasang", Some("link"), Kind::Accent).clicked() {
                                self.start_download(ctx);
                            }
                        });
                    } else if self.update_checking {
                        ui.label(RichText::new(tr("Memeriksa pembaruan...")).font(font(11.5)).color(p.muted));
                    } else {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if btn(ui, vec2(120.0, 28.0), "Cek pembaruan", None, Kind::Soft).clicked() {
                                self.check_update(ctx);
                            }
                            if btn(ui, vec2(96.0, 28.0), "Yang baru", None, Kind::Ghost).clicked() {
                                self.whats_new_open = true;
                            }
                        });
                        if self.update_current {
                            ui.label(RichText::new(trf!("Sudah versi terbaru (v{})." => "You're up to date (v{}).", update::current())).font(font(11.0)).color(p.muted));
                        }
                    }
                    if let Some(e) = self.update_error.clone() {
                        ui.label(RichText::new(tr("Gagal memeriksa atau memasang pembaruan.")).font(font(11.0)).color(p.danger));
                        ui.label(RichText::new(truncate(&e, 64)).font(font(10.0)).color(p.dim));
                    }
                    ui.add_space(1.0);
                    ui.label(
                        RichText::new(tr("Remote TV LG webOS lewat jaringan lokal. Mandiri dan tidak berafiliasi dengan LG. Pengaturan tersimpan di folder data pengguna."))
                            .font(font(11.5))
                            .color(p.muted),
                    );
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    ui.label(RichText::new(tr("Versi Plus")).font(bold(14.0)).color(p.text));
                    ui.label(RichText::new(tr("Semua fitur di bawah ini sudah terbuka di aplikasi ini.")).font(font(11.5)).color(p.muted));
                    ui.add_space(4.0);
                    let lines: [&str; 7] = [
                        "Remote lengkap: navigasi, volume, channel, media, angka",
                        "Peluncur aplikasi TV dengan favorit yang tersemat di Ringkasan",
                        "Keyboard untuk mengirim teks ke kolom isian di TV",
                        "Pointer untuk menggerakkan kursor dan menggulir",
                        "Makro: banyak tombol dijalankan berurutan",
                        "TV tersimpan tanpa batas, plus nyalakan lewat Wake-on-LAN",
                        "Lima tema: Grafit, Samudra, Kertas, Senja, dan Pastel",
                    ];
                    for (i, line) in lines.iter().enumerate() {
                        let line = tr(line);
                        let w = ui.available_width();
                        let (r, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
                        draw_icon(ui.painter(), "check", pos2(r.left() + 7.0, r.center().y), 12.0, p.accent);
                        ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, line, font(11.5), p.text);
                        if i < lines.len() - 1 {
                            ui.painter().line_segment(
                                [pos2(r.left() + 22.0, r.bottom()), pos2(r.right(), r.bottom())],
                                Stroke::new(1.0, mix(p.panel, p.line, 0.5)),
                            );
                        }
                    }
                });

            });
        });
        self.footer(ui);
    }
}
