use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui,
};

use crate::theme::*;
use crate::tv::{self, Cmd, Config, Event, MacroStep, Profile, TvApp, TvChannel};
use crate::update;

use crate::i18n::tr;
use crate::trf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Apps,
    Macro,
    Tv,
    Ir,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sub {
    Nav,
    Pointer,
    Keyboard,
}

#[derive(Clone, PartialEq)]
pub enum Status {
    Disconnected,
    Connecting(String),
    NeedPin,
    Connected,
}

pub struct Shot {
    pub path: PathBuf,
    pub frames: u32,
}

pub struct Demo {
    pub power: bool,
    pub volume: i32,
    pub muted: bool,
    pub channel: usize,
    pub channels: Vec<TvChannel>,
    pub apps: Vec<TvApp>,
    pub device: String,
}

impl Demo {
    pub fn new() -> Self {
        let channels = [
            ("1", "Siaran Demo HD"),
            ("2", "Berita Demo"),
            ("3", "Olahraga Demo"),
            ("4", "Film Demo"),
            ("5", "Anak Demo"),
            ("6", "Musik Demo"),
            ("7", "Dokumenter Demo"),
            ("8", "Kuliner Demo"),
        ]
        .iter()
        .map(|(n, name)| TvChannel {
            id: format!("demo.ch.{}", n),
            number: n.to_string(),
            name: tr(name).to_string(),
        })
        .collect();
        let apps = [
            ("demo.tv", "Siaran TV"),
            ("demo.film", "Film"),
            ("demo.video", "Video"),
            ("demo.music", "Musik"),
            ("demo.photo", "Galeri Foto"),
            ("demo.browser", "Peramban"),
            ("demo.hdmi", "Input HDMI"),
            ("demo.game", "Game"),
            ("demo.settings", "Pengaturan"),
        ]
        .iter()
        .map(|(id, title)| TvApp {
            id: id.to_string(),
            title: tr(title).to_string(),
        })
        .collect();
        Self {
            power: true,
            volume: 14,
            muted: false,
            channel: 0,
            channels,
            apps,
            device: tr("TV Ruang Keluarga").to_string(),
        }
    }
}

pub struct App {
    pub(crate) cfg: Config,
    pub(crate) cfg_path: PathBuf,
    pub(crate) readonly: bool,
    pub(crate) tab: Tab,
    pub(crate) sub: Sub,
    pub(crate) number_pad: bool,

    pub(crate) status: Status,
    pub(crate) device_name: String,
    pub(crate) device_model: String,
    pub(crate) connected_ip: String,
    pub(crate) connected_key: String,
    pub(crate) apps: Vec<TvApp>,
    pub(crate) channels: Vec<TvChannel>,
    pub(crate) volume: i32,
    pub(crate) muted: bool,
    pub(crate) playing: bool,
    pub(crate) channel_name: String,
    pub(crate) channel_num: String,

    pub(crate) found: Vec<tv::FoundTv>,
    pub(crate) discovering: bool,
    pub(crate) ip_input: String,
    pub(crate) pin_input: String,

    pub(crate) kb_text: String,

    pub(crate) draft_name: String,
    pub(crate) draft_steps: Vec<MacroStep>,

    pub(crate) channels_open: bool,
    pub(crate) channel_filter: String,

    pub(crate) compact: bool,
    pub(crate) whats_new_open: bool,

    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) log: Vec<String>,

    pub(crate) cmd_tx: Sender<Cmd>,
    pub(crate) ev_rx: Receiver<Event>,

    pub(crate) demo_on: bool,
    pub(crate) demo: Demo,

    pub(crate) shot: Option<Shot>,

    pub(crate) update_rx: Option<Receiver<update::Msg>>,
    pub(crate) update_available: Option<String>,
    pub(crate) update_checking: bool,
    pub(crate) update_downloading: bool,
    pub(crate) update_current: bool,
    pub(crate) update_error: Option<String>,

    pub(crate) show_ir: bool,
    /// Status toggle Play/Pause lokal untuk mode IR (IR satu arah, tanpa umpan balik TV).
    pub(crate) ir_playing: bool,
    /// Titik awal sentuhan untuk deteksi swipe ganti mode (Android).
    pub(crate) swipe_origin: Option<egui::Pos2>,
    /// Rect slider volume terakhir, untuk mengecualikan drag volume dari swipe.
    pub(crate) vol_rect: Option<Rect>,
    pub(crate) ir_has: Option<bool>,
    pub(crate) ir_diag: Option<String>,
    /// (berhasil, pesan) dari pengiriman IR terakhir.
    pub(crate) ir_note: Option<(bool, String)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>, start_tab: Tab, start_sub: Sub, theme: Option<usize>, lang: Option<usize>, compact: bool) -> Self {
        install_fonts(&cc.egui_ctx);

        let cfg_path = tv::config_path();
        let mut cfg = Config::load(&cfg_path);
        if let Some(t) = theme {
            cfg.theme = t;
        }
        if let Some(l) = lang {
            cfg.lang = l;
        }
        cfg.theme = cfg.theme.min(THEME_INFO.len() - 1);
        cfg.lang = cfg.lang.min(1);
        set_theme(cfg.theme);
        crate::i18n::set_en(cfg.lang == 1);
        install_style(&cc.egui_ctx);

        let readonly = shot.is_some();
        // Versi ini belum pernah dilihat (termasuk config lama tanpa last_seen_version) → tampilkan.
        let whats_new_open = !readonly
            && cfg
                .last_seen_version
                .as_ref()
                .map_or(true, |v| update::newer(update::current(), v));

        let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();
        let (ev_tx, ev_rx) = mpsc::channel::<Event>();
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || tv::worker(cmd_rx, ev_tx, ctx));

        let mut app = Self {
            cfg,
            cfg_path,
            readonly,
            tab: start_tab,
            sub: start_sub,
            number_pad: false,
            status: Status::Disconnected,
            device_name: String::new(),
            device_model: String::new(),
            connected_ip: String::new(),
            connected_key: String::new(),
            apps: Vec::new(),
            channels: Vec::new(),
            volume: 0,
            muted: false,
            playing: true,
            channel_name: String::new(),
            channel_num: String::new(),
            found: Vec::new(),
            discovering: false,
            ip_input: String::new(),
            pin_input: String::new(),
            kb_text: String::new(),
            draft_name: String::new(),
            draft_steps: Vec::new(),
            channels_open: false,
            channel_filter: String::new(),
            compact,
            whats_new_open,
            toast: None,
            log: Vec::new(),
            cmd_tx,
            ev_rx,
            demo_on: false,
            demo: Demo::new(),
            shot: shot.map(|path| Shot { path, frames: 0 }),
            update_rx: None,
            update_available: None,
            update_checking: false,
            update_downloading: false,
            update_current: false,
            update_error: None,
            show_ir: false,
            ir_playing: false,
            swipe_origin: None,
            vol_rect: None,
            ir_has: None,
            ir_diag: None,
            ir_note: None,
        };
        if app.cfg.active >= app.cfg.profiles.len() {
            app.cfg.active = 0;
        }
        if app.shot.is_some() {
            app.demo_on = true;
            app.demo_sync();
            app.toast = None;
        }
        if !readonly {
            app.check_update(&cc.egui_ctx);
        }
        app
    }

    pub(crate) fn save(&self) {
        if !self.readonly {
            self.cfg.save(&self.cfg_path);
        }
    }

    pub(crate) fn toast_msg(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        let msg = tr(&msg).to_string();
        self.toast = Some((msg, Instant::now() + Duration::from_millis(2800)));
    }

    pub(crate) fn log_line(&mut self, line: impl Into<String>) {
        let line = line.into();
        self.log.push(tr(&line).to_string());
        if self.log.len() > 12 {
            self.log.remove(0);
        }
    }

    pub(crate) fn check_update(&mut self, ctx: &egui::Context) {
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        self.update_error = None;
        self.update_current = false;
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(update::Msg::Checked(update::check_now()));
            ctx.request_repaint();
        });
    }

    pub(crate) fn start_download(&mut self, ctx: &egui::Context) {
        if self.update_downloading {
            return;
        }
        self.update_downloading = true;
        self.update_error = None;
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(update::Msg::Downloaded(update::download_now()));
            ctx.request_repaint();
        });
    }

    fn poll_update(&mut self) {
        let msg = match &self.update_rx {
            Some(rx) => match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => update::Msg::Checked(Err("pemeriksaan gagal".to_string())),
            },
            None => return,
        };
        self.update_rx = None;
        self.update_checking = false;
        match msg {
            update::Msg::Checked(Ok(Some(v))) => {
                self.update_available = Some(v.clone());
                self.update_current = false;
                self.toast_msg(trf!(
                    "Pembaruan v{} tersedia. Buka Pengaturan untuk memasang." => "Update v{} available. Open Settings to install.",
                    v
                ));
            }
            update::Msg::Checked(Ok(None)) => self.update_current = true,
            update::Msg::Checked(Err(e)) => self.update_error = Some(e),
            update::Msg::Downloaded(Ok(path)) => {
                self.update_downloading = false;
                if let Err(e) = update::install_and_restart(&path) {
                    self.update_error = Some(e);
                }
            }
            update::Msg::Downloaded(Err(e)) => {
                self.update_downloading = false;
                self.update_error = Some(e);
            }
        }
    }

    pub(crate) fn relang(&mut self) {
        let (power, volume, muted, channel) = (self.demo.power, self.demo.volume, self.demo.muted, self.demo.channel);
        self.demo = Demo::new();
        self.demo.power = power;
        self.demo.volume = volume;
        self.demo.muted = muted;
        self.demo.channel = channel;
        if self.demo_on {
            self.demo_sync();
        }
    }

    pub(crate) fn demo_sync(&mut self) {
        self.apps = self.demo.apps.clone();
        self.channels = self.demo.channels.clone();
        self.volume = self.demo.volume;
        self.muted = self.demo.muted;
        if let Some(ch) = self.demo.channels.get(self.demo.channel) {
            self.channel_name = ch.name.clone();
            self.channel_num = ch.number.clone();
        }
        self.device_name = self.demo.device.clone();
    }

    pub(crate) fn set_demo(&mut self, on: bool) {
        if on == self.demo_on {
            return;
        }
        self.demo_on = on;
        if on {
            self.leave_real_connection();
            self.demo = Demo::new();
            self.demo_sync();
            self.log_line("Mode Demo aktif");
            self.toast_msg("Mode Demo aktif. Semua tombol bisa dicoba tanpa TV.");
        } else {
            self.apps.clear();
            self.channels.clear();
            self.device_name.clear();
            self.volume = 0;
            self.muted = false;
            self.channel_num.clear();
            self.channel_name.clear();
            self.toast_msg("Mode Demo dimatikan. Hubungkan ke TV untuk memakai remote.");
        }
    }

    fn leave_real_connection(&mut self) {
        let _ = self.cmd_tx.send(Cmd::Disconnect);
        self.status = Status::Disconnected;
        self.connected_ip.clear();
        self.connected_key.clear();
        self.device_name.clear();
        self.device_model.clear();
    }

    pub(crate) fn connect_to(&mut self, ip: &str, key: &str) {
        let ip = ip.trim().to_string();
        if ip.is_empty() {
            self.toast_msg("Isi alamat IP TV dulu.");
            return;
        }
        if self.demo_on {
            self.demo_on = false;
            self.apps.clear();
            self.channels.clear();
            self.volume = 0;
            self.muted = false;
            self.channel_num.clear();
            self.channel_name.clear();
        }
        self.found.clear();
        self.connected_ip = ip.clone();
        self.connected_key = key.to_string();
        self.device_name.clear();
        self.device_model.clear();
        self.status = Status::Connecting(ip.clone());
        let _ = self.cmd_tx.send(Cmd::Connect { ip: ip.clone(), key: key.to_string() });
        self.log_line(trf!("Menghubungkan ke {}" => "Connecting to {}", ip));
        self.toast_msg("Menghubungkan. Bila TV menampilkan permintaan izin, pilih Izinkan.");
    }

    pub(crate) fn disconnect(&mut self) {
        if self.demo_on {
            self.set_demo(false);
            return;
        }
        let _ = self.cmd_tx.send(Cmd::Disconnect);
        self.status = Status::Disconnected;
        self.device_name.clear();
        self.device_model.clear();
        self.apps.clear();
        self.toast_msg("Terputus dari TV.");
    }

    // ---------- events ----------

    fn on_event(&mut self, ev: Event) {
        match ev {
            Event::Registered { key } => {
                self.status = Status::Connected;
                self.connected_key = key.clone();
                self.ensure_profile(&key);
                self.log_line(trf!("Terhubung ke {}" => "Connected to {}", self.connected_ip));
                self.toast_msg("Terhubung ke TV.");
            }
            Event::NeedPin => {
                self.status = Status::NeedPin;
                self.tab = Tab::Tv;
                self.toast_msg("TV meminta PIN. Lihat layar TV lalu isi PIN di Info TV.");
            }
            Event::Disconnected(msg) => {
                if self.demo_on {
                    return;
                }
                self.status = Status::Disconnected;
                self.device_name.clear();
                self.device_model.clear();
                self.apps.clear();
                if !msg.is_empty() {
                    self.log_line(msg.clone());
                    self.toast_msg(msg);
                }
            }
            Event::Apps(list) => {
                if !self.demo_on {
                    self.apps = list;
                }
            }
            Event::Channels(list) => {
                if !self.demo_on {
                    if list.is_empty() {
                        self.log_line("TV tidak mengirim daftar channel (mungkin bukan siaran antena).".to_string());
                    }
                    self.channels = list;
                }
            }
            Event::Volume { volume, muted } => {
                if !self.demo_on {
                    self.volume = volume;
                    self.muted = muted;
                }
            }
            Event::Channel { name, number } => {
                if !self.demo_on {
                    self.channel_name = name;
                    self.channel_num = number;
                }
            }
            Event::Info { name, model } => {
                if self.demo_on {
                    return;
                }
                if !name.is_empty() {
                    self.device_name = name.clone();
                    if let Some(p) = self
                        .cfg
                        .profiles
                        .iter_mut()
                        .find(|p| p.ip == self.connected_ip && (p.name.starts_with("TV ") || p.name.is_empty()))
                    {
                        p.name = name;
                        self.save();
                    }
                }
                if !model.is_empty() {
                    self.device_model = model;
                }
            }
            Event::Found(list) => {
                self.discovering = false;
                let n = list.len();
                self.found = list;
                if n == 0 {
                    self.toast_msg("Tidak ada TV ditemukan. Ikuti langkah di Info TV atau isi IP manual.");
                } else {
                    self.toast_msg(trf!("{} TV atau kandidat ditemukan." => "{} TV(s) or candidates found.", n));
                }
            }
            Event::Toast(msg) => {
                self.log_line(msg.clone());
                self.toast_msg(msg);
            }
            Event::Log(msg) => {
                self.log_line(msg);
            }
        }
    }

    fn ensure_profile(&mut self, key: &str) {
        let name = if self.device_name.is_empty() {
            trf!("TV {}" => "TV {}", self.connected_ip)
        } else {
            self.device_name.clone()
        };
        if let Some(p) = self.cfg.profiles.iter_mut().find(|p| p.ip == self.connected_ip) {
            p.client_key = key.to_string();
            if p.name.is_empty() || p.name.starts_with("TV ") {
                p.name = name;
            }
        } else {
            self.cfg.profiles.push(Profile {
                name,
                ip: self.connected_ip.clone(),
                mac: String::new(),
                client_key: key.to_string(),
            });
        }
        self.save();
    }

    // ---------- commands ----------

    pub(crate) fn press(&mut self, name: &str) {
        self.do_cmd(Cmd::Button(name.to_string()));
    }

    pub(crate) fn do_cmd(&mut self, cmd: Cmd) {
        if self.demo_on {
            self.demo_cmd(cmd);
            return;
        }
        let _ = self.cmd_tx.send(cmd);
    }

    fn demo_cmd(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Button(b) => self.demo_press(&b),
            Cmd::SetVolume(v) => {
                self.demo.volume = v.clamp(0, 100);
                self.demo.muted = false;
                self.log_line(trf!("[Demo] Volume {}" => "[Demo] Volume {}", self.demo.volume));
                self.demo_sync();
            }
            Cmd::LaunchApp { id } => {
                let title = self
                    .apps
                    .iter()
                    .find(|a| a.id == id)
                    .map(|a| a.title.clone())
                    .unwrap_or_else(|| "Aplikasi".to_string());
                self.log_line(trf!("[Demo] Membuka {}" => "[Demo] Opening {}", title));
                self.toast_msg(trf!("Membuka {} (demo)" => "Opening {} (demo)", title));
            }
            Cmd::OpenChannel { id } => {
                if let Some(idx) = self.channels.iter().position(|c| c.id == id) {
                    self.demo.channel = idx;
                    self.demo_sync();
                    self.log_line(trf!("[Demo] Channel {} {}" => "[Demo] Channel {} {}", self.channel_num, self.channel_name));
                    self.channels_open = false;
                }
            }
            Cmd::InsertText(t) => {
                if !t.is_empty() {
                    self.log_line(trf!("[Demo] Mengetik: {}" => "[Demo] Typing: {}", truncate(&t, 28)));
                    self.toast_msg(trf!("Terkirim ke TV: {}" => "Sent to TV: {}", truncate(&t, 28)));
                }
            }
            Cmd::EnterKey => {
                self.log_line("[Demo] Tombol Enter");
                self.toast_msg("Enter dikirim ke TV (demo).");
            }
            Cmd::DeleteChars(_) => {
                self.log_line("[Demo] Hapus 1 karakter");
                self.toast_msg("1 karakter dihapus (demo).");
            }
            Cmd::PointerMove { .. } | Cmd::PointerScroll { .. } => {}
            Cmd::PointerClick => {
                self.log_line("[Demo] Klik kiri");
                self.toast_msg("Klik dikirim (demo).");
            }
            Cmd::Macro(steps) => {
                for step in steps {
                    match step {
                        MacroStep::Btn(b) => self.demo_press(&b),
                        MacroStep::Wait(ms) => {
                            std::thread::sleep(Duration::from_millis((ms as u64).min(400)))
                        }
                        MacroStep::App { name, .. } => {
                            self.log_line(trf!("[Demo] Membuka {}" => "[Demo] Opening {}", name));
                        }
                        MacroStep::Text(t) => self.log_line(trf!("[Demo] Mengetik: {}" => "[Demo] Typing: {}", t)),
                    }
                }
                self.toast_msg("Makro selesai dijalankan (demo).");
            }
            Cmd::Wake { mac, .. } => {
                if mac.trim().is_empty() {
                    self.toast_msg("Isi alamat MAC TV dulu untuk menyalakan dari jauh.");
                } else {
                    self.demo.power = true;
                    self.log_line("[Demo] Sinyal nyala dikirim");
                    self.toast_msg("Sinyal nyala dikirim ke TV (demo).");
                }
            }
            Cmd::Discover => {
                self.discovering = false;
                self.toast_msg("Mode Demo aktif. Matikan dulu untuk mencari TV sungguhan.");
            }
            Cmd::RequestApps | Cmd::RequestChannels => self.demo_sync(),
            Cmd::Connect { .. } => {
                self.toast_msg("Matikan Mode Demo dulu untuk terhubung ke TV sungguhan.");
            }
            Cmd::Disconnect | Cmd::PairPin(_) => {}
        }
    }

    fn demo_press(&mut self, b: &str) {
        let n = self.demo.channels.len();
        match b {
            "VolUp" => {
                if self.demo.muted {
                    self.demo.muted = false;
                } else {
                    self.demo.volume = (self.demo.volume + 1).min(100);
                }
                self.log_line(trf!("[Demo] Volume {}" => "[Demo] Volume {}", self.demo.volume));
            }
            "VolDown" => {
                if self.demo.muted {
                    self.demo.muted = false;
                } else {
                    self.demo.volume = (self.demo.volume - 1).max(0);
                }
                self.log_line(trf!("[Demo] Volume {}" => "[Demo] Volume {}", self.demo.volume));
            }
            "Mute" => {
                self.demo.muted = !self.demo.muted;
                self.log_line(if self.demo.muted { "[Demo] Suara dibisukan" } else { "[Demo] Suara dinyalakan" });
            }
            "ChUp" if n > 0 => {
                self.demo.channel = (self.demo.channel + 1) % n;
                self.log_line(trf!("[Demo] Channel {}" => "[Demo] Channel {}", self.demo.channels[self.demo.channel].number));
            }
            "ChDown" if n > 0 => {
                self.demo.channel = (self.demo.channel + n - 1) % n;
                self.log_line(trf!("[Demo] Channel {}" => "[Demo] Channel {}", self.demo.channels[self.demo.channel].number));
            }
            "PowerOff" => {
                self.demo.power = false;
                self.log_line("[Demo] TV dimatikan");
                self.toast_msg("TV dimatikan (demo).");
            }
            other => {
                let label = btn_label(other);
                self.log_line(trf!("[Demo] Tombol {}" => "[Demo] Button {}", label));
            }
        }
        self.demo_sync();
    }

    // ---------- shared chrome ----------

    fn device_title(&self) -> String {
        if self.demo_on {
            return self.demo.device.clone();
        }
        if !self.device_name.is_empty() {
            return self.device_name.clone();
        }
        if !self.connected_ip.is_empty() {
            return self.connected_ip.clone();
        }
        tr("Belum ada TV terhubung").to_string()
    }

    pub(crate) fn status_line(&self) -> (Color32, String) {
        let p = c();
        if self.demo_on {
            return (p.accent, tr("Mode Demo, semua tombol aktif tanpa TV").to_string());
        }
        match &self.status {
            Status::Connected => {
                let mut s = tr("Terhubung ke TV").to_string();
                if !self.device_model.is_empty() {
                    s.push_str(&format!(" ({})", self.device_model));
                }
                (p.green, s)
            }
            Status::Connecting(ip) => (
                p.amber,
                trf!("Menghubungkan ke {}. Izinkan koneksi bila TV bertanya." => "Connecting to {}. Allow the connection if the TV asks.", ip),
            ),
            Status::NeedPin => (p.amber, tr("TV meminta PIN, buka Info TV").to_string()),
            Status::Disconnected => (p.dim, tr("Belum terhubung").to_string()),
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let p = *c();
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            draw_logo(ui.painter(), r.center(), p.accent, p.on_accent);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(tr("SmartRemote")).font(bold(15.5)).color(p.text));
                });
                ui.label(RichText::new(tr("Remote untuk LG webOS")).font(font(10.5)).color(p.dim));
            });
        });
        ui.add_space(22.0);
        ui.label(RichText::new(tr("Menu")).font(font(11.0)).color(p.dim));
        ui.add_space(4.0);

        let items = [
            (Tab::Overview, "Ringkasan", "home"),
            (Tab::Apps, "Aplikasi", "apps"),
            (Tab::Macro, "Makro", "macro"),
            (Tab::Tv, "Info TV", "tv"),
            (Tab::Ir, "Inframerah", "remote"),
            (Tab::Settings, "Pengaturan", "sliders"),
        ];
        for (tab, label, icon) in items {
            let label = tr(label);
            let w = ui.available_width();
            let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
            let active = self.tab == tab;
            let painter = ui.painter().clone();
            if active {
                painter.rect_filled(rect, CornerRadius::same(7), mix(p.sidebar, p.hover, 0.55));
                let bar = Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, 18.0));
                painter.rect_filled(bar, CornerRadius::same(2), p.accent);
            } else if resp.hovered() {
                painter.rect_filled(rect, CornerRadius::same(7), mix(p.sidebar, p.hover, 0.35));
            }
            let fg = if active { p.text } else if resp.hovered() { p.text } else { p.muted };
            draw_icon(&painter, icon, pos2(rect.left() + 24.0, rect.center().y), 17.0, if active { p.accent } else { fg });
            painter.text(
                pos2(rect.left() + 44.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                if active { bold(13.0) } else { font(13.0) },
                fg,
            );
            if tab == Tab::Settings && self.update_available.is_some() {
                painter.circle_filled(pos2(rect.right() - 14.0, rect.center().y), 3.5, p.accent);
            }
            if resp.clicked() {
                self.tab = tab;
            }
            ui.add_space(2.0);
        }

        let rest = (ui.available_height() - 104.0).max(8.0);
        ui.add_space(rest);
        hairline(ui);
        ui.add_space(8.0);
        ui.label(RichText::new(tr("Versi Plus")).font(bold(12.5)).color(p.gold));
        ui.add_space(1.0);
        ui.label(RichText::new(tr("Semua fitur terbuka, tanpa iklan.")).font(font(11.0)).color(p.muted));
        ui.add_space(4.0);
        ui.label(
            RichText::new(tr("Aplikasi mandiri. Tidak berafiliasi dengan LG."))
                .font(font(10.0))
                .color(p.dim),
        );
    }

    fn topbar(&mut self, ui: &mut Ui) {
        let p = *c();
        let ctx = ui.ctx().clone();
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
        let active_link = self.demo_on || self.status == Status::Connected;
        let title = truncate(&self.device_title(), 32);
        ui.painter().text(
            pos2(rect.left(), rect.top() + 14.0),
            Align2::LEFT_CENTER,
            &title,
            bold(16.5),
            p.text,
        );
        let (_, status) = self.status_line();
        let dot_pos = pos2(rect.left() + 4.0, rect.top() + 34.0);
        let painter = ui.painter().clone();
        if active_link {
            painter.circle_filled(dot_pos, 3.8, p.accent);
            painter.circle_stroke(dot_pos, 6.5, Stroke::new(1.0, mix(p.panel, p.accent, 0.35)));
        } else {
            painter.circle_stroke(dot_pos, 3.4, Stroke::new(1.4, p.dim));
        }
        painter.text(
            pos2(rect.left() + 13.0, rect.top() + 34.0),
            Align2::LEFT_CENTER,
            truncate(&status, 58),
            font(11.5),
            p.muted,
        );

        // right-hand actions, laid out from the right edge
        let action_area = Rect::from_min_max(pos2(rect.left() + 340.0, rect.top()), rect.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(action_area).layout(Layout::right_to_left(egui::Align::Center)));
        let has_link = self.demo_on || matches!(self.status, Status::Connected | Status::Connecting(_) | Status::NeedPin);
        if has_link {
            let label = if self.demo_on { "Keluar Demo" } else { "Putuskan" };
            if btn(&mut child, vec2(104.0, 34.0), label, Some("exit"), Kind::Ghost).clicked() {
                self.disconnect();
            }
            if btn(&mut child, vec2(100.0, 34.0), "Ganti TV", Some("tv"), Kind::Key).clicked() {
                self.tab = Tab::Tv;
            }
        } else {
            if btn(&mut child, vec2(100.0, 34.0), "Cari TV", Some("wifi"), Kind::Accent).clicked() {
                self.tab = Tab::Tv;
                self.start_discovery();
            }
            if btn(&mut child, vec2(106.0, 34.0), "Mode Demo", Some("play"), Kind::Key).clicked() {
                self.set_demo(true);
            }
        }
        if btn(&mut child, vec2(130.0, 34.0), "Mode Ringkas", Some("dpad"), Kind::Soft).clicked() {
            self.set_compact(&ctx, true);
        }
    }

    pub(crate) fn start_discovery(&mut self) {
        if self.demo_on {
            self.toast_msg("Mode Demo aktif. Matikan dulu untuk mencari TV sungguhan.");
            return;
        }
        self.discovering = true;
        self.found.clear();
        let _ = self.cmd_tx.send(Cmd::Discover);
        self.log_line("Mencari TV di jaringan lokal...");
        self.toast_msg("Mencari TV di jaringan lokal. Bisa sampai sekitar 10 detik.");
    }

    pub(crate) fn footer(&self, ui: &mut Ui) {
        let p = c();
        ui.add_space(8.0);
        hairline(ui);
        ui.add_space(4.0);
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(pos2(rect.left() + 4.0, rect.center().y), 2.8, p.accent);
        painter.text(
            pos2(rect.left() + 15.0, rect.center().y),
            Align2::LEFT_CENTER,
            format!("SmartRemote Plus {}", update::current()),
            font(11.0),
            p.dim,
        );
        ui.add_space(4.0);
    }

    pub(crate) fn demo_or_connected(&self) -> bool {
        self.demo_on || self.status == Status::Connected
    }

    /// Masuk/keluar Mode Ringkas, sekaligus menyesuaikan ukuran jendela.
    pub(crate) fn set_compact(&mut self, ctx: &egui::Context, on: bool) {
        self.compact = on;
        if self.readonly {
            return;
        }
        if on {
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(320.0, 480.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(360.0, 840.0)));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(960.0, 640.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(1100.0, 740.0)));
        }
    }

    // ---------- overview ----------

    fn tab_overview(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if !self.demo_or_connected() {
            self.overview_empty(ui);
            self.footer(ui);
            return;
        }

        // keyboard shortcuts for the directional pad
        if self.tab == Tab::Overview && self.sub == Sub::Nav && !self.channels_open && ctx.memory(|m| m.focused()).is_none() {
            let keys = ctx.input(|i| {
                [
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Backspace),
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals),
                    i.key_pressed(egui::Key::Minus),
                    i.key_pressed(egui::Key::M),
                ]
            });
            for (hit, cmd) in keys.iter().zip([
                "Up", "Down", "Left", "Right", "Enter", "Back", "Exit", "VolUp", "VolDown", "Mute",
            ]) {
                if *hit {
                    self.press(cmd);
                }
            }
        }

        let gap = 16.0;
        let full = ui.available_width();
        let right_w = 332.0_f32.min((full - 380.0).max(280.0));
        let left_w = (full - right_w - gap).max(360.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(left_w);
                self.overview_control(ui, ctx);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(right_w);
                self.overview_right(ui);
            });
        });

        ui.add_space(10.0);
        self.overview_apps(ui);
        self.footer(ui);
    }

    fn overview_empty(&mut self, ui: &mut Ui) {
        let p = *c();
        card(ui, |ui| {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
                let c0 = r.center();
                ui.painter().circle_filled(c0, 36.0, p.field);
                ui.painter().circle_stroke(c0, 36.0, Stroke::new(1.0, p.line));
                ui.painter().circle_stroke(c0, 30.0, Stroke::new(1.0, mix(p.field, p.accent, 0.35)));
                draw_icon(ui.painter(), "tv", c0, 30.0, p.accent);
                ui.add_space(12.0);
                ui.label(RichText::new(tr("Siap menyambungkan TV")).font(display(24.0)).color(p.text));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(tr("Nyalakan TV, pastikan TV dan komputer ada di Wi-Fi yang sama, lalu cari TV. Bila TV tetap tidak muncul, isi alamat IP TV secara manual di Info TV."))
                        .font(font(13.0))
                        .color(p.muted),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let w = ui.available_width();
                    let bw = 168.0;
                    ui.add_space(((w - bw * 2.0 - 10.0) / 2.0).max(0.0));
                    if btn(ui, vec2(bw, 42.0), "Cari TV", Some("wifi"), Kind::Accent).clicked() {
                        self.tab = Tab::Tv;
                        self.start_discovery();
                    }
                    if btn(ui, vec2(bw, 42.0), "Coba Mode Demo", Some("play"), Kind::Key).clicked() {
                        self.set_demo(true);
                    }
                });
                ui.add_space(16.0);
            });
            let w = ui.available_width();
            let (hr, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
            ui.painter().rect_filled(hr, CornerRadius::ZERO, p.line);
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(tr("Agar TV bisa ditemukan: buka Pengaturan > Jaringan di TV, lalu aktifkan Mobile TV On atau Turn On via Wi-Fi."))
                        .font(font(11.5))
                        .color(p.dim),
                );
            });
            ui.add_space(14.0);
        });

        let profiles = self.cfg.profiles.clone();
        if !profiles.is_empty() {
            ui.add_space(12.0);
            card(ui, |ui| {
                section_title(ui, "TV tersimpan", "Pilih TV untuk tersambung lagi tanpa mencari.");
                ui.add_space(6.0);
                let gap = 10.0;
                let w = ui.available_width();
                let cols = if w > 620.0 { 2 } else { 1 };
                let cw = (w - gap * (cols as f32 - 1.0)) / cols as f32;
                let mut connect: Option<(String, String)> = None;
                let mut row = 0;
                while row * cols < profiles.len() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for col in 0..cols {
                            let i = row * cols + col;
                            if i >= profiles.len() {
                                continue;
                            }
                            let prof = &profiles[i];
                            let (rect, resp) = ui.allocate_exact_size(vec2(cw, 56.0), Sense::click());
                            let hov = resp.hovered();
                            let painter = ui.painter().clone();
                            painter.rect_filled(rect, CornerRadius::same(9), if hov { p.hover } else { p.field });
                            painter.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0, if hov { p.line_strong } else { p.line }), StrokeKind::Inside);
                            draw_icon(&painter, "tv", pos2(rect.left() + 24.0, rect.center().y), 20.0, p.muted);
                            let name = if prof.name.is_empty() { trf!("TV {}" => "TV {}", prof.ip) } else { prof.name.clone() };
                            painter.text(pos2(rect.left() + 44.0, rect.center().y - 9.0), Align2::LEFT_CENTER, truncate(&name, 22), bold(13.0), p.text);
                            painter.text(pos2(rect.left() + 44.0, rect.center().y + 10.0), Align2::LEFT_CENTER, &prof.ip, font(11.5), p.muted);
                            painter.text(pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, tr("Hubungkan"), bold(12.0), if hov { p.accent } else { p.muted });
                            if resp.clicked() {
                                connect = Some((prof.ip.clone(), prof.client_key.clone()));
                            }
                        }
                    });
                    row += 1;
                }
                if let Some((ip, key)) = connect {
                    self.ip_input = ip.clone();
                    self.connect_to(&ip, &key);
                }
            });
        }
    }

    fn overview_control(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let p = *c();
        card(ui, |ui| {
            // header
            let w = ui.available_width();
            let (hrect, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
            ui.painter().text(
                pos2(hrect.left(), hrect.center().y),
                Align2::LEFT_CENTER,
                tr("Kontrol TV"),
                bold(16.0),
                p.text,
            );
            let pbtn = Rect::from_min_size(pos2(hrect.right() - 104.0, hrect.top()), vec2(104.0, 28.0));
            let presp = ui.interact(pbtn, Id::new("ov_power"), Sense::click());
            let phov = presp.hovered();
            let painter = ui.painter().clone();
            painter.rect_filled(pbtn, CornerRadius::same(7), if phov { p.hover } else { p.field });
            painter.rect_stroke(pbtn, CornerRadius::same(7), Stroke::new(1.0, if phov { p.line_strong } else { p.line }), StrokeKind::Inside);
            draw_icon(&painter, "power", pos2(pbtn.left() + 19.0, pbtn.center().y), 15.0, if phov { p.danger } else { p.muted });
            painter.text(pos2(pbtn.left() + 33.0, pbtn.center().y), Align2::LEFT_CENTER, tr("Matikan"), bold(12.0), if phov { p.text } else { p.muted });
            if presp.clicked() {
                self.press("PowerOff");
            }

            ui.add_space(4.0);
            // sub tabs as an underline row, quieter than a boxed segmented bar
            let tabs = [
                (Sub::Nav, "Navigasi", "remote"),
                (Sub::Pointer, "Pointer", "cursor"),
                (Sub::Keyboard, "Keyboard", "keyboard"),
            ];
            let w = ui.available_width();
            let (bar, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(bar.left(), bar.bottom() - 1.0), bar.max),
                CornerRadius::ZERO,
                p.line,
            );
            let cell_w = 118.0_f32;
            for (i, (sub, label, icon)) in tabs.iter().enumerate() {
                let label = tr(label);
                let r = Rect::from_min_size(pos2(bar.left() + i as f32 * cell_w, bar.top()), vec2(cell_w, 32.0));
                let resp = ui.interact(r, Id::new(("ov_sub", label)), Sense::click());
                let active = self.sub == *sub;
                let painter = ui.painter().clone();
                if active {
                    let line = Rect::from_min_size(pos2(r.left() + 14.0, r.bottom() - 2.0), vec2(cell_w - 28.0, 2.5));
                    painter.rect_filled(line, CornerRadius::same(1), p.accent);
                } else if resp.hovered() {
                    painter.rect_filled(Rect::from_min_size(pos2(r.left() + 10.0, r.top() + 4.0), vec2(cell_w - 20.0, 28.0)), CornerRadius::same(6), mix(p.panel, p.hover, 0.55));
                }
                let fg = if active { p.text } else if resp.hovered() { p.text } else { p.muted };
                let galley = painter.layout_no_wrap(label.to_string(), if active { bold(12.5) } else { font(12.5) }, fg);
                let total = 16.0 + 7.0 + galley.size().x;
                let x0 = r.center().x - total / 2.0;
                draw_icon(&painter, icon, pos2(x0 + 8.0, r.center().y - 1.0), 16.0, if active { p.accent } else { fg });
                painter.galley(pos2(x0 + 23.0, r.center().y - 1.0 - galley.size().y / 2.0), galley, fg);
                if resp.clicked() {
                    self.sub = *sub;
                }
            }

            ui.add_space(10.0);
            match self.sub {
                Sub::Nav => self.overview_nav(ui),
                Sub::Pointer => self.overview_pointer(ui, ctx),
                Sub::Keyboard => self.overview_keyboard(ui),
            }
        });
    }

    fn overview_nav(&mut self, ui: &mut Ui) {
        let p = *c();
        let w = ui.available_width();
        let dpad_size = 204.0_f32.min(w - 230.0).max(170.0);
        let mut pressed: Option<String> = None;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (drect, _) = ui.allocate_exact_size(vec2(dpad_size, dpad_size), Sense::hover());
            let d = Rect::from_center_size(pos2(drect.left() + dpad_size / 2.0, drect.center().y), vec2(dpad_size, dpad_size));
            if let Some(name) = dpad(ui, d, "main", true) {
                pressed = Some(if name == "Ok" { "Enter".to_string() } else { name.to_string() });
            }
            ui.add_space(14.0);
            let side_w = (w - dpad_size - 14.0).max(120.0);
            ui.allocate_ui_with_layout(vec2(side_w, dpad_size), Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(side_w);
                if self.number_pad {
                    ui.add_space((dpad_size - 186.0).max(0.0) / 2.0);
                    let gap = 6.0;
                    let cw = (side_w - 2.0 * gap) / 3.0;
                    let rows: [[(&str, &str); 3]; 4] = [
                        [("1", "1"), ("2", "2"), ("3", "3")],
                        [("4", "4"), ("5", "5"), ("6", "6")],
                        [("7", "7"), ("8", "8"), ("9", "9")],
                        [("back", "Hapus"), ("0", "0"), ("close", "Tutup")],
                    ];
                    for row in rows {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for (cmd, label) in row {
                                if cmd == "close" {
                                    if btn(ui, vec2(cw, 42.0), label, None, Kind::Soft).clicked() {
                                        self.number_pad = false;
                                    }
                                } else if btn(ui, vec2(cw, 42.0), label, None, Kind::Key).clicked() {
                                    pressed = Some(cmd.to_string());
                                }
                            }
                        });
                        ui.add_space(gap);
                    }
                } else {
                    ui.add_space((dpad_size - 130.0).max(0.0) / 2.0);
                    let gap = 8.0;
                    let bw = (side_w - gap) / 2.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        if btn(ui, vec2(bw, 42.0), "123", None, Kind::Key).clicked() {
                            self.number_pad = true;
                        }
                        if btn(ui, vec2(bw, 42.0), "Panduan", None, Kind::Key).clicked() {
                            pressed = Some("Guide".to_string());
                        }
                    });
                    ui.add_space(8.0);
                    if let Some(cmd) = color_keys(ui, 30.0) {
                        pressed = Some(cmd);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        if btn(ui, vec2(bw, 42.0), "Info", None, Kind::Key).clicked() {
                            pressed = Some("Info".to_string());
                        }
                        if btn(ui, vec2(bw, 42.0), "Daftar", None, Kind::Key).clicked() {
                            pressed = Some("List".to_string());
                        }
                    });
                }
            });
        });

        ui.add_space(10.0);
        let gap = 8.0;
        let bw = (w - 2.0 * gap) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if btn(ui, vec2(bw, 38.0), "Kembali", Some("back"), Kind::Key).clicked() {
                pressed = Some("Back".to_string());
            }
            if btn(ui, vec2(bw, 38.0), "Home", Some("home"), Kind::Key).clicked() {
                pressed = Some("Home".to_string());
            }
            if btn(ui, vec2(bw, 38.0), "Pengaturan TV", Some("sliders"), Kind::Key).clicked() {
                self.do_cmd(Cmd::LaunchApp { id: "com.palm.app.settings".to_string() });
                self.toast_msg("Membuka pengaturan TV");
            }
        });
        ui.add_space(8.0);
        let mw = (w - 3.0 * 6.0) / 4.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (pcmd, picon, plabel) = if self.playing { ("Pause", "pause", "Jeda") } else { ("Play", "play", "Play") };
            for (cmd, icon, label) in [
                ("Rew", "rew", "Mundur"),
                (pcmd, picon, plabel),
                ("Stop", "stop", "Stop"),
                ("Ff", "ff", "Maju"),
            ] {
                if btn(ui, vec2(mw, 36.0), tr(label), Some(icon), Kind::Key).clicked() {
                    if cmd == "Play" || cmd == "Pause" {
                        self.playing = !self.playing;
                    }
                    pressed = Some(cmd.to_string());
                }
            }
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(tr("Klik panah, atau pakai tombol panah, Enter, dan Backspace di keyboard."))
                .font(font(11.5))
                .color(p.dim),
        );

        if let Some(cmd) = pressed {
            self.press(&cmd);
        }
    }

    fn overview_pointer(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let p = *c();
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 260.0), Sense::click_and_drag());
        let painter = ui.painter().clone();
        let down = resp.is_pointer_button_down_on();
        painter.rect_filled(rect, CornerRadius::same(9), p.field);
        painter.rect_stroke(
            rect,
            CornerRadius::same(9),
            Stroke::new(1.0, if down { p.accent } else if resp.hovered() { p.line_strong } else { p.line }),
            StrokeKind::Inside,
        );
        let c0 = pos2(rect.center().x, rect.center().y - 18.0);
        painter.circle_filled(c0, 40.0, mix(p.field, p.panel, 0.55));
        painter.circle_stroke(c0, 40.0, Stroke::new(1.0, p.line));
        painter.circle_stroke(c0, 52.0, Stroke::new(1.0, mix(p.field, p.line, 0.55)));
        for (p0, p1) in [
            (c0 + vec2(-70.0, 0.0), c0 + vec2(-62.0, 0.0)),
            (c0 + vec2(62.0, 0.0), c0 + vec2(70.0, 0.0)),
            (c0 + vec2(0.0, -70.0), c0 + vec2(0.0, -62.0)),
            (c0 + vec2(0.0, 62.0), c0 + vec2(0.0, 70.0)),
        ] {
            painter.line_segment([p0, p1], Stroke::new(1.0, mix(p.field, p.line, 0.6)));
        }
        draw_icon(&painter, "cursor", c0 + vec2(-1.0, 1.0), 32.0, if down { p.accent } else { p.muted });
        painter.text(
            pos2(rect.center().x, rect.bottom() - 46.0),
            Align2::CENTER_CENTER,
            tr("Geser jari atau tetikus di sini untuk menggerakkan kursor di TV"),
            font(12.5),
            p.muted,
        );
        painter.text(
            pos2(rect.center().x, rect.bottom() - 26.0),
            Align2::CENTER_CENTER,
            tr("Ketuk = pilih  ·  Klik kanan = kembali  ·  Gulir = scroll"),
            font(11.0),
            p.dim,
        );
        if resp.dragged() {
            let d = resp.drag_delta();
            let dx = (d.x * 1.6).round() as i32;
            let dy = (d.y * 1.6).round() as i32;
            if dx != 0 || dy != 0 {
                self.do_cmd(Cmd::PointerMove { dx, dy });
            }
        }
        if resp.clicked() {
            self.do_cmd(Cmd::PointerClick);
        }
        if resp.secondary_clicked() {
            self.press("Back");
        }
        if resp.hovered() {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.5 {
                self.do_cmd(Cmd::PointerScroll { dx: 0, dy: (scroll / 4.0).round() as i32 });
            }
        }
        ui.add_space(10.0);
        let w = ui.available_width();
        let gap = 8.0;
        let bw = (w - 2.0 * gap) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if btn(ui, vec2(bw, 40.0), "Klik Kiri", Some("cursor"), Kind::Accent).clicked() {
                self.do_cmd(Cmd::PointerClick);
            }
            if btn(ui, vec2(bw, 40.0), "Kembali", Some("back"), Kind::Key).clicked() {
                self.press("Back");
            }
            if btn(ui, vec2(bw, 40.0), "Home", Some("home"), Kind::Key).clicked() {
                self.press("Home");
            }
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(tr("Cocok untuk peramban dan aplikasi yang memakai kursor di layar TV."))
                .font(font(11.5))
                .color(p.dim),
        );
    }

    fn overview_keyboard(&mut self, ui: &mut Ui) {
        let p = *c();
        section_title(
            ui,
            "Kirim teks ke TV",
            "Buka kolom pencarian atau isian di TV, ketik teksnya di sini, lalu tekan Kirim.",
        );
        ui.add_space(10.0);
        let w = ui.available_width();
        input_frame(ui, w, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.kb_text)
                    .frame(Frame::NONE)
                    .desired_rows(8)
                    .desired_width(f32::INFINITY)
                    .font(font(14.5))
                    .text_color(p.text)
                    .hint_text(RichText::new(tr("Contoh: film action terbaru")).color(p.dim)),
            );
        });
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            if btn(ui, vec2(150.0, 40.0), "Kirim ke TV", Some("send"), Kind::Accent).clicked() {
                let text = self.kb_text.trim().to_string();
                if text.is_empty() {
                    self.toast_msg("Tulis teks dulu sebelum dikirim.");
                } else {
                    self.do_cmd(Cmd::InsertText(text));
                }
            }
            if btn(ui, vec2(96.0, 40.0), "Enter", Some("enter"), Kind::Key).clicked() {
                self.do_cmd(Cmd::EnterKey);
            }
            if btn(ui, vec2(96.0, 40.0), "Hapus", Some("backspace"), Kind::Key).clicked() {
                self.do_cmd(Cmd::DeleteChars(1));
                self.toast_msg("1 karakter dihapus.");
            }
            if btn(ui, vec2(84.0, 40.0), "Bersih", Some("x"), Kind::Soft).clicked() {
                self.kb_text.clear();
            }
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(tr("Teks muncul di kolom yang sedang aktif di TV."))
                .font(font(11.5))
                .color(p.dim),
        );
    }

    fn overview_right(&mut self, ui: &mut Ui) {
        let p = *c();
        // volume
        card(ui, |ui| {
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr("Volume"), bold(14.5), p.text);
            if self.muted {
                ui.painter().text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, tr("Bisu"), display(22.0), p.danger);
            } else {
                ui.painter().text(pos2(rect.right(), rect.center().y + 1.0), Align2::RIGHT_CENTER, format!("{}", self.volume), display(28.0), p.text);
            }
            ui.add_space(2.0);
            let gap = 6.0;
            let side = 36.0;
            let slider_w = (w - side * 3.0 - gap * 3.0).max(60.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if btn(ui, vec2(side, side), "", Some("minus"), Kind::Key).clicked() {
                    self.press("VolDown");
                }
                let val = self.volume.max(0) as f32;
                if let Some(v) = slider(ui, slider_w, val, true) {
                    let v = v.round() as i32;
                    if v != self.volume || self.muted {
                        if self.demo_on {
                            self.do_cmd(Cmd::SetVolume(v));
                        } else {
                            self.volume = v;
                            self.muted = false;
                            let _ = self.cmd_tx.send(Cmd::SetVolume(v));
                        }
                    }
                }
                if btn(ui, vec2(side, side), "", Some("plus"), Kind::Key).clicked() {
                    self.press("VolUp");
                }
                let muted = self.muted;
                let mbtn = btn(ui, vec2(side, side), "", Some(if muted { "mute" } else { "volume" }), if muted { Kind::Key } else { Kind::Soft });
                if mbtn.clicked() {
                    self.press("Mute");
                }
            });
        });
        ui.add_space(10.0);

        // channel
        card(ui, |ui| {
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr("Saluran"), bold(14.5), p.text);
            let now = if self.channel_num.is_empty() { tr("Belum ada data").to_string() } else { format!("CH {:0>2}", truncate(&self.channel_num, 3)) };
            ui.painter().text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, &now, font(11.5), p.dim);
            ui.add_space(2.0);
            let (rrow, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
            let painter = ui.painter().clone();
            if self.channel_num.is_empty() {
                painter.text(pos2(rrow.left(), rrow.center().y), Align2::LEFT_CENTER, tr("-"), display(32.0), p.dim);
                painter.text(pos2(rrow.left() + 28.0, rrow.center().y), Align2::LEFT_CENTER, tr("Pilih saluran lewat daftar"), font(12.0), p.muted);
            } else {
                let num = format!("{:0>2}", truncate(&self.channel_num, 3));
                painter.text(pos2(rrow.left(), rrow.center().y + 1.0), Align2::LEFT_CENTER, &num, display(34.0), p.accent);
                let nx = rrow.left() + 54.0;
                let name = if self.channel_name.is_empty() { tr("Tanpa nama") } else { &self.channel_name };
                let maxc = (((rrow.right() - nx) / 6.6).max(6.0)) as usize;
                painter.text(pos2(nx, rrow.center().y), Align2::LEFT_CENTER, truncate(name, maxc), font(12.5), p.muted);
            }
            ui.add_space(4.0);
            let gap = 8.0;
            let bw = (w - 2.0 * gap) / 3.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if btn(ui, vec2(bw, 34.0), "CH -", Some("chev_down"), Kind::Key).clicked() {
                    self.press("ChDown");
                }
                if btn(ui, vec2(bw, 34.0), "Daftar", Some("list"), Kind::Key).clicked() {
                    self.channel_filter.clear();
                    self.channels_open = true;
                    if !self.demo_on && self.channels.is_empty() {
                        self.do_cmd(Cmd::RequestChannels);
                    }
                }
                if btn(ui, vec2(bw, 34.0), "CH +", Some("chev_up"), Kind::Key).clicked() {
                    self.press("ChUp");
                }
            });
        });
        ui.add_space(10.0);

        // quick actions as a hardware-style list
        card(ui, |ui| {
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr("Aksi Cepat"), bold(14.5), p.text);
            ui.add_space(2.0);
            let actions: [(&str, &str, &str); 4] = [
                ("power", "Matikan TV", "Dayakan"),
                ("mute", "Bisu", "Suara"),
                ("list", "Daftar Saluran", "Saluran"),
                ("macro", "Makro", "Urutan"),
            ];
            for (icon, label, hint) in actions {
                let (label, hint) = (tr(label), tr(hint));
                let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                let hov = resp.hovered();
                let painter = ui.painter().clone();
                if hov {
                    painter.rect_filled(r, CornerRadius::same(7), mix(p.panel, p.hover, 0.7));
                }
                painter.line_segment(
                    [pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())],
                    Stroke::new(1.0, mix(p.panel, p.line, 0.6)),
                );
                draw_icon(&painter, icon, pos2(r.left() + 18.0, r.center().y), 17.0, if hov { p.accent } else { p.muted });
                let text = if icon == "mute" && self.muted { tr("Bisu") } else { label };
                painter.text(pos2(r.left() + 40.0, r.center().y), Align2::LEFT_CENTER, text, bold(12.5), p.text);
                painter.text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, hint, font(11.0), p.dim);
                if resp.clicked() {
                    match icon {
                        "power" => self.press("PowerOff"),
                        "mute" => self.press("Mute"),
                        "list" => {
                            self.channel_filter.clear();
                            self.channels_open = true;
                            if !self.demo_on && self.channels.is_empty() {
                                self.do_cmd(Cmd::RequestChannels);
                            }
                        }
                        _ => self.tab = Tab::Macro,
                    }
                }
            }
        });
    }

    fn overview_apps(&mut self, ui: &mut Ui) {
        let p = *c();
        card(ui, |ui| {
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr("Aplikasi cepat"), bold(14.5), p.text);
            let all = Rect::from_min_size(pos2(rect.right() - 128.0, rect.top() + 1.0), vec2(128.0, 22.0));
            let aresp = ui.interact(all, Id::new("ov_all_apps"), Sense::click());
            let painter = ui.painter().clone();
            painter.text(pos2(all.right(), all.center().y), Align2::RIGHT_CENTER, tr("Semua aplikasi"), bold(12.0), if aresp.hovered() { p.accent } else { p.muted });
            if aresp.clicked() {
                self.tab = Tab::Apps;
            }
            ui.add_space(6.0);
            if self.apps.is_empty() {
                ui.label(RichText::new(tr("Daftar aplikasi belum dimuat dari TV. Buka Aplikasi lalu tekan Muat ulang.")).font(font(12.0)).color(p.dim));
                return;
            }
            let fav_ids: Vec<String> = self.cfg.favorites.iter().map(|f| f.id.clone()).collect();
            let mut list: Vec<TvApp> = self.apps.clone();
            list.sort_by_key(|a| if fav_ids.contains(&a.id) { 0 } else { 1 });
            let gap = 8.0;
            let count = 5.min(list.len());
            let tw = (w - gap * (count as f32 - 1.0)) / count as f32;
            let mut launch: Option<TvApp> = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for app in list.iter().take(count) {
                    let (r, resp) = ui.allocate_exact_size(vec2(tw, 46.0), Sense::click());
                    let hov = resp.hovered();
                    let painter = ui.painter().clone();
                    painter.rect_filled(r, CornerRadius::same(8), if hov { p.hover } else { p.field });
                    painter.rect_stroke(r, CornerRadius::same(8), Stroke::new(1.0, if hov { p.line_strong } else { mix(p.line, p.panel, 0.35) }), StrokeKind::Inside);
                    let cc = pos2(r.left() + 26.0, r.center().y);
                    painter.circle_filled(cc, 13.0, app_color(&app.id));
                    painter.text(cc, Align2::CENTER_CENTER, monogram(&app.title), bold(10.5), Color32::WHITE);
                    painter.text(pos2(r.left() + 46.0, r.center().y), Align2::LEFT_CENTER, truncate(&app.title, 14), font(12.5), p.text);
                    if resp.clicked() {
                        launch = Some(app.clone());
                    }
                }
            });
            if let Some(app) = launch {
                self.do_cmd(Cmd::LaunchApp { id: app.id.clone() });
                self.toast_msg(trf!("Membuka {}..." => "Opening {}...", app.title));
            }
        });
    }

    // ---------- mode ringkas ----------

    fn compact_view(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let p = *c();
        let w = ui.available_width();
        let mut pressed: Option<String> = None;

        #[cfg(target_os = "android")]
        {
            let blocked: Option<Rect> = if self.show_ir { None } else { self.vol_rect };
            let area = ui.clip_rect();
            // Baca event PointerButton mentah: press+release bisa tiba
            // dalam satu frame (egui sudah menghapus press_origin saat
            // itu), jadi hanya i.events yang selalu lengkap.
            let (press_pos, release_pos, drag_origin, down) = ctx.input(|i| {
                let mut press = None;
                let mut release = None;
                for e in &i.events {
                    match e {
                        egui::Event::PointerButton { pos, pressed: true, .. } if press.is_none() => {
                            press = Some(*pos);
                        }
                        egui::Event::PointerButton { pos, pressed: false, .. } => {
                            release = Some(*pos);
                        }
                        _ => {}
                    }
                }
                (press, release, i.pointer.press_origin(), i.pointer.any_down())
            });
            if let Some(origin) = press_pos.or(drag_origin) {
                self.swipe_origin = Some(origin);
            }
            if down {
                ctx.request_repaint();
            }
            if let Some(end) = release_pos {
                if let Some(origin) = self.swipe_origin.take() {
                    if let Some(next_ir) = crate::ir::swipe_target(self.show_ir, origin, end, area, blocked) {
                        self.set_show_ir(next_ir);
                    }
                }
            }
        }

        // header: nama TV, status, daya, dan tombol kembali ke mode normal
        let (hrect, _) = ui.allocate_exact_size(vec2(w, 48.0), Sense::hover());
        let painter = ui.painter().clone();
        painter.text(pos2(hrect.left(), hrect.top() + 14.0), Align2::LEFT_CENTER, truncate(&self.device_title(), 22), bold(19.0), p.text);
        let (col, status) = self.status_line();
        painter.circle_filled(pos2(hrect.left() + 4.0, hrect.top() + 35.0), 3.4, col);
        painter.text(pos2(hrect.left() + 13.0, hrect.top() + 35.0), Align2::LEFT_CENTER, truncate(&status, 44), font(11.5), p.muted);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(hrect)
                .layout(Layout::right_to_left(egui::Align::Center)),
        );
        // Di HP tidak ada layout desktop lebar; tombol keluar mode ringkas disembunyikan.
        #[cfg(not(target_os = "android"))]
        if btn(&mut child, vec2(34.0, 34.0), "", Some("exit"), Kind::Soft)
            .on_hover_text(tr("Mode Normal"))
            .clicked()
        {
            self.set_compact(ctx, false);
        }
        if btn(&mut child, vec2(44.0, 44.0), "", Some("power"), Kind::Key)
            .on_hover_text(tr("Matikan"))
            .clicked()
        {
            pressed = Some("PowerOff".to_string());
        }

        // Transport: WiFi (webOS) atau Infrared.
        ui.add_space(8.0);
        #[cfg(target_os = "android")]
        {
            let h = 48.0;
            let pad = 4.0;
            let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
            let t = ctx.animate_bool_responsive(egui::Id::new("transport_slide"), self.show_ir);
            let half = (w - pad * 2.0) / 2.0;
            let pill = Rect::from_min_size(
                pos2(rect.left() + pad + t * half, rect.top() + pad),
                vec2(half, h - pad * 2.0),
            );
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same((h / 2.0) as u8), p.field);
            painter.rect_filled(pill, CornerRadius::same(((h - pad * 2.0) / 2.0) as u8), p.accent_soft);
            for (idx, (icon, label)) in [("wifi", "WiFi"), ("ir", "Inframerah")].into_iter().enumerate() {
                let active = (idx == 1) == self.show_ir;
                let col = if active { p.text } else { p.muted };
                let cx = rect.left() + pad + half * (idx as f32 + 0.5);
                let cy = rect.center().y;
                let text = tr(label);
                let galley = painter.layout_no_wrap(text.to_string(), bold(13.0), col);
                let icon_s = 15.0;
                let gap = 6.0;
                let total = icon_s + gap + galley.size().x;
                let start_x = cx - total / 2.0;
                draw_icon(painter, icon, pos2(start_x + icon_s / 2.0, cy), icon_s, col);
                painter.galley(pos2(start_x + icon_s + gap, cy - galley.size().y / 2.0), galley, col);
            }
            if resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    self.set_show_ir(pos.x >= rect.center().x);
                }
            }
        }
        #[cfg(not(target_os = "android"))]
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let tw = (w - 8.0) / 2.0;
            if btn(ui, vec2(tw, 38.0), "WiFi", Some("wifi"), if self.show_ir { Kind::Soft } else { Kind::Tonal }).clicked() {
                self.set_show_ir(false);
            }
            if btn(ui, vec2(tw, 38.0), "Inframerah", Some("ir"), if self.show_ir { Kind::Tonal } else { Kind::Soft }).clicked() {
                self.set_show_ir(true);
            }
        });
        ui.add_space(8.0);
        if self.show_ir {
            self.ir_panel(ui);
            return;
        }

        card(ui, |ui| {
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr("Volume"), bold(14.0), p.text);
            let vtxt = if self.muted { tr("Bisu").to_string() } else { format!("{}", self.volume) };
            ui.painter().text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, vtxt, display(20.0), if self.muted { p.danger } else { p.text });
            ui.add_space(4.0);
            let gap = if cfg!(target_os = "android") { 8.0 } else { 6.0 };
            let side = if cfg!(target_os = "android") { 48.0 } else { 34.0 };
            let slider_w = (w - side * 3.0 - gap * 3.0).max(60.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if btn(ui, vec2(side, side), "", Some("minus"), Kind::Key).clicked() {
                    pressed = Some("VolDown".to_string());
                }
                let val = self.volume.max(0) as f32;
                #[cfg(target_os = "android")]
                {
                    let vol_rect = Rect::from_min_size(ui.cursor().min, vec2(slider_w, side));
                    self.vol_rect = Some(vol_rect);
                }
                if let Some(v) = slider(ui, slider_w, val, true) {
                    let v = v.round() as i32;
                    if v != self.volume || self.muted {
                        if self.demo_on {
                            self.do_cmd(Cmd::SetVolume(v));
                        } else {
                            self.volume = v;
                            self.muted = false;
                            let _ = self.cmd_tx.send(Cmd::SetVolume(v));
                        }
                    }
                }
                if btn(ui, vec2(side, side), "", Some("plus"), Kind::Key).clicked() {
                    pressed = Some("VolUp".to_string());
                }
                let muted = self.muted;
                if btn(ui, vec2(side, side), "", Some(if muted { "mute" } else { "volume" }), if muted { Kind::Key } else { Kind::Soft }).clicked() {
                    pressed = Some("Mute".to_string());
                }
            });
        });

        ui.add_space(8.0);
        card(ui, |ui| {
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, tr("Saluran"), bold(14.0), p.text);
            let now = if self.channel_num.is_empty() { tr("Belum ada data").to_string() } else { format!("CH {:0>2}", truncate(&self.channel_num, 3)) };
            ui.painter().text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, now, font(11.5), p.dim);
            ui.add_space(2.0);
            let gap = 8.0;
            let bw = (w - 2.0 * gap) / 3.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if btn(ui, vec2(bw, 34.0), "CH -", Some("chev_down"), Kind::Key).clicked() {
                    pressed = Some("ChDown".to_string());
                }
                if btn(ui, vec2(bw, 34.0), "Daftar", Some("list"), Kind::Key).clicked() {
                    self.channel_filter.clear();
                    self.channels_open = true;
                    if !self.demo_on && self.channels.is_empty() {
                        self.do_cmd(Cmd::RequestChannels);
                    }
                }
                if btn(ui, vec2(bw, 34.0), "CH +", Some("chev_up"), Kind::Key).clicked() {
                    pressed = Some("ChUp".to_string());
                }
            });
        });

        ui.add_space(8.0);
        card(ui, |ui| {
            let w = ui.available_width();
            let size = (w - 8.0).min(200.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, size), Sense::hover());
            let d = Rect::from_center_size(r.center(), vec2(size, size));
            if let Some(name) = dpad(ui, d, "main", true) {
                pressed = Some(if name == "Ok" { "Enter".to_string() } else { name.to_string() });
            }
            ui.add_space(8.0);
            #[cfg(target_os = "android")]
            if btn(ui, vec2(w, 36.0), "Pengaturan TV", Some("sliders"), Kind::Ghost).clicked() {
                self.do_cmd(Cmd::LaunchApp { id: "com.palm.app.settings".to_string() });
                self.toast_msg("Membuka pengaturan TV");
            }
            #[cfg(not(target_os = "android"))]
            {
                let gap = 8.0;
                let bw = (w - 2.0 * gap) / 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    if btn(ui, vec2(bw, 36.0), "Kembali", Some("back"), Kind::Key).clicked() {
                        pressed = Some("Back".to_string());
                    }
                    if btn(ui, vec2(bw, 36.0), "Home", Some("home"), Kind::Key).clicked() {
                        pressed = Some("Home".to_string());
                    }
                    if btn(ui, vec2(bw, 36.0), "Pengaturan", Some("sliders"), Kind::Key).clicked() {
                        self.do_cmd(Cmd::LaunchApp { id: "com.palm.app.settings".to_string() });
                        self.toast_msg("Membuka pengaturan TV");
                    }
                });
            }
            ui.add_space(8.0);
            let mw = (w - 3.0 * 6.0) / 4.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (pcmd, picon, plabel) = if self.playing { ("Pause", "pause", "Jeda") } else { ("Play", "play", "Play") };
                for (cmd, icon, label) in [
                    ("Rew", "rew", "Mundur"),
                    (pcmd, picon, plabel),
                    ("Stop", "stop", "Stop"),
                    ("Ff", "ff", "Maju"),
                ] {
                    if btn(ui, vec2(mw, 34.0), tr(label), Some(icon), Kind::Key).clicked() {
                        if cmd == "Play" || cmd == "Pause" {
                            self.playing = !self.playing;
                        }
                        pressed = Some(cmd.to_string());
                    }
                }
            });
            ui.add_space(8.0);
            let cbar_h = if cfg!(target_os = "android") { 48.0 } else { 26.0 };
            if let Some(cmd) = color_keys(ui, cbar_h) {
                pressed = Some(cmd);
            }
        });

        if !self.apps.is_empty() {
            ui.add_space(8.0);
            card(ui, |ui| {
                let w = ui.available_width();
                let fav_ids: Vec<String> = self.cfg.favorites.iter().map(|f| f.id.clone()).collect();
                let mut list: Vec<TvApp> = self.apps.clone();
                list.sort_by_key(|a| if fav_ids.contains(&a.id) { 0 } else { 1 });
                let gap = 8.0;
                let bw = (w - gap) / 2.0;
                let mut launch: Option<TvApp> = None;
                for row in list.chunks(2).take(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for app in row {
                            if btn(ui, vec2(bw, 38.0), &truncate(&app.title, 16), None, Kind::Key).clicked() {
                                launch = Some(app.clone());
                            }
                        }
                    });
                }
                ui.add_space(8.0);
                if btn(ui, vec2(w, 34.0), "Semua aplikasi", Some("apps"), Kind::Soft).clicked() {
                    // Android tetap satu kolom; desktop membuka layout lebar.
                    #[cfg(not(target_os = "android"))]
                    self.set_compact(ctx, false);
                    self.tab = Tab::Apps;
                }
                if let Some(app) = launch {
                    self.do_cmd(Cmd::LaunchApp { id: app.id.clone() });
                    self.toast_msg(trf!("Membuka {}..." => "Opening {}...", app.title));
                }
            });
        }

        if let Some(cmd) = pressed {
            self.press(&cmd);
        }
    }

    // ---------- overlays ----------

    fn toast_overlay(&mut self, ctx: &egui::Context) {
        if self.shot.is_some() {
            return;
        }
        let Some((msg, until)) = &self.toast else { return };
        if Instant::now() >= *until {
            self.toast = None;
            return;
        }
        let p = *c();
        let msg = msg.clone();
        egui::Area::new(Id::new("toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, -18.0])
            .interactable(false)
            .show(ctx, |ui| {
                let galley = ui.painter().layout(msg, bold(12.5), p.text, 420.0);
                let size = galley.size() + vec2(48.0, 22.0);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, CornerRadius::same(9), mix(p.panel, p.hover, 0.35));
                painter.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0, p.line_strong), StrokeKind::Inside);
                painter.circle_filled(pos2(rect.left() + 19.0, rect.center().y), 3.5, p.accent);
                painter.galley(rect.center() - galley.size() / 2.0 + vec2(9.0, 0.0), galley, p.text);
            });
        ctx.request_repaint_after(Duration::from_millis(100));
    }

    fn whats_new_window(&mut self, ctx: &egui::Context) {
        if !self.whats_new_open {
            return;
        }
        let p = *c();
        let entries = update::changelog(crate::i18n::is_en());
        // Sudah pernah lihat versi ini: buka manual tetap tampilkan catatan versi terbaru.
        let seen = self
            .cfg
            .last_seen_version
            .clone()
            .filter(|v| v != update::current());
        let ww = if self.compact { 320.0 } else { 400.0 };
        let mut close_req = false;
        egui::Window::new("Yang baru")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(ww)
            .min_width(ww)
            .max_width(ww)
            .frame(
                Frame::new()
                    .fill(p.panel)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(16))
                    .stroke(Stroke::new(1.0, p.line_strong))
                    .shadow(panel_shadow()),
            )
            .show(ctx, |ui| {
                let w = ui.available_width();
                let (hr, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
                let hp = ui.painter().clone();
                hp.text(
                    pos2(hr.left(), hr.center().y),
                    Align2::LEFT_CENTER,
                    trf!("Yang baru di v{}" => "What's new in v{}", update::current()),
                    display(19.0),
                    p.text,
                );
                let cr = Rect::from_min_size(pos2(hr.right() - 28.0, hr.center().y - 14.0), vec2(28.0, 28.0));
                let cresp = ui.interact(cr, Id::new("wn_close"), Sense::click());
                if cresp.hovered() {
                    hp.rect_filled(cr, CornerRadius::same(6), p.hover);
                }
                draw_icon(&hp, "x", cr.center(), 14.0, if cresp.hovered() { p.text } else { p.muted });
                if cresp.clicked() {
                    close_req = true;
                }
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .max_height(if self.compact { 300.0 } else { 380.0 })
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let mut any = false;
                        for (i, (v, items)) in entries.iter().enumerate() {
                            match &seen {
                                Some(seen) => {
                                    if !update::newer(v, seen) {
                                        continue;
                                    }
                                }
                                // Belum pernah tercatat: cukup versi terbaru.
                                None if i > 0 => break,
                                None => {}
                            }
                            any = true;
                            ui.add_space(6.0);
                            ui.label(RichText::new(format!("v{v}")).font(bold(13.0)).color(p.accent));
                            for it in items {
                                ui.label(RichText::new(format!("•  {it}")).font(font(12.0)).color(p.muted));
                            }
                        }
                        if !any {
                            ui.label(RichText::new(tr("Tidak ada catatan perubahan.")).font(font(12.0)).color(p.muted));
                        }
                    });
                ui.add_space(10.0);
                if btn(ui, vec2(ui.available_width(), 34.0), "Tutup", None, Kind::Soft).clicked() {
                    close_req = true;
                }
            });
        if close_req {
            self.whats_new_open = false;
            self.cfg.last_seen_version = Some(update::current().to_string());
            self.save();
        }
    }

    fn channels_window(&mut self, ctx: &egui::Context) {
        let p = *c();
        let channels = self.channels.clone();
        let mut picked: Option<TvChannel> = None;
        let mut close_req = false;
        let ww = if self.compact { 320.0 } else { 388.0 };
        egui::Window::new("Daftar Channel")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(ww)
            .min_width(ww)
            .max_width(ww)
            .frame(
                Frame::new()
                    .fill(p.panel)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(16))
                    .stroke(Stroke::new(1.0, p.line_strong))
                    .shadow(panel_shadow()),
            )
            .show(ctx, |ui| {
                let hw = ui.available_width();
                let (hr, _) = ui.allocate_exact_size(vec2(hw, 28.0), Sense::hover());
                let hp = ui.painter().clone();
                hp.text(pos2(hr.left(), hr.center().y), Align2::LEFT_CENTER, tr("Daftar Channel"), display(20.0), p.text);
                let cr = Rect::from_min_size(pos2(hr.right() - 28.0, hr.center().y - 14.0), vec2(28.0, 28.0));
                let cresp = ui.interact(cr, Id::new("ch_close"), Sense::click());
                if cresp.hovered() {
                    hp.rect_filled(cr, CornerRadius::same(6), p.hover);
                }
                draw_icon(&hp, "x", cr.center(), 14.0, if cresp.hovered() { p.text } else { p.muted });
                if cresp.clicked() {
                    close_req = true;
                }
                ui.label(RichText::new(tr("Pilih channel untuk ditonton di TV.")).font(font(11.5)).color(p.muted));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let bw = 84.0;
                    input_frame(ui, ui.available_width() - bw - 8.0, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.channel_filter)
                                .frame(Frame::NONE)
                                .hint_text(RichText::new(tr("Cari channel atau nomor...")).color(p.dim))
                                .desired_width(f32::INFINITY)
                                .font(font(13.0))
                                .text_color(p.text),
                        );
                    });
                    if btn(ui, vec2(bw, 34.0), "Muat", Some("refresh"), Kind::Key).clicked() {
                        self.do_cmd(Cmd::RequestChannels);
                    }
                });
                ui.add_space(10.0);
                let q = self.channel_filter.to_lowercase();
                let list: Vec<&TvChannel> = channels
                    .iter()
                    .filter(|ch| q.is_empty() || ch.name.to_lowercase().contains(&q) || ch.number.contains(&q))
                    .collect();
                if list.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(tr("Daftar channel belum ada")).font(bold(13.5)).color(p.text));
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(tr("Tekan Muat untuk meminta ulang daftar dari TV."))
                                .font(font(12.0))
                                .color(p.muted),
                        );
                    });
                    ui.add_space(18.0);
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(336.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (i, ch) in list.iter().enumerate() {
                                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
                                let painter = ui.painter().clone();
                                let hov = resp.hovered();
                                if hov {
                                    painter.rect_filled(rect.shrink2(vec2(2.0, 1.0)), CornerRadius::same(6), p.hover);
                                }
                                let badge = Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - 11.0), vec2(40.0, 22.0));
                                painter.rect_filled(badge, CornerRadius::same(5), if hov { p.accent_soft } else { p.field });
                                painter.rect_stroke(badge, CornerRadius::same(5), Stroke::new(1.0, if hov { mix(p.accent, p.line, 0.45) } else { p.line }), StrokeKind::Inside);
                                painter.text(badge.center(), Align2::CENTER_CENTER, truncate(&ch.number, 4), bold(11.5), if hov { p.accent } else { p.text });
                                painter.text(pos2(rect.left() + 60.0, rect.center().y), Align2::LEFT_CENTER, truncate(&ch.name, 30), font(13.0), p.text);
                                if hov {
                                    painter.text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, tr("Tonton"), bold(11.0), p.accent);
                                }
                                if i < list.len() - 1 {
                                    painter.line_segment(
                                        [pos2(rect.left() + 8.0, rect.bottom()), pos2(rect.right() - 8.0, rect.bottom())],
                                        Stroke::new(1.0, mix(p.panel, p.line, 0.6)),
                                    );
                                }
                                if resp.clicked() {
                                    picked = Some((*ch).clone());
                                }
                            }
                        });
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr("Klik channel untuk membukanya di TV.")).font(font(11.0)).color(p.dim));
                }
            });
        if close_req {
            self.channels_open = false;
        }
        if let Some(ch) = picked {
            let id = ch.id.clone();
            let name = ch.name.clone();
            self.channels_open = false;
            if self.demo_on {
                self.demo_cmd(Cmd::OpenChannel { id });
            } else {
                self.do_cmd(Cmd::OpenChannel { id });
                self.toast_msg(trf!("Membuka channel {}..." => "Opening channel {}...", name));
            }
        }
    }

    fn screenshot_step(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else { return };
        ctx.request_repaint();
        shot.frames += 1;
        let n = shot.frames;
        if n == 120 {
            let path = shot.path.clone();
            ctx.request_screenshot(move |image| {
                let res = crate::save_png(&path, &image);
                if let Err(e) = res {
                    eprintln!("screenshot gagal: {e}");
                    std::process::exit(4);
                }
                std::process::exit(0);
            });
        }
        if n > 800 {
            eprintln!("screenshot timeout");
            std::process::exit(3);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        while let Ok(ev) = self.ev_rx.try_recv() {
            self.on_event(ev);
        }
        self.poll_update();
        let p = *c();

        // Android edge-to-edge: inset asli dari WindowInsets supaya konten tidak
        // tertutup status bar/poni maupun gesture bar (fallback 28/16dp).
        #[cfg(target_os = "android")]
        let (safe_top, safe_bottom) = {
            let (t, b) = crate::android_bridge::insets();
            (if t > 0.0 { t } else { 28.0 }, if b > 0.0 { b } else { 16.0 })
        };
        #[cfg(target_os = "android")]
        egui::Panel::top("android-safe-top")
            .exact_size(safe_top)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(p.bg))
            .show(root, |_| {});

        if self.compact {
            // M3 navigation bar paling bawah, thumb bar tepat di atasnya (Android saja).
            #[cfg(target_os = "android")]
            egui::Panel::bottom("android-nav")
                .resizable(false)
                .show_separator_line(true)
                .frame(Frame::new().fill(p.panel).inner_margin(Margin {
                    left: 8,
                    right: 8,
                    top: 4,
                    bottom: (safe_bottom + 4.0).round() as i8,
                }))
                .show(root, |ui| self.android_nav_bar(ui));

            // Zona jempol hanya di tab remote; tab lain butuh ruang konten penuh.
            #[cfg(target_os = "android")]
            if self.tab == Tab::Overview {
                egui::Panel::bottom("thumb-bar")
                    .resizable(false)
                    .show_separator_line(false)
                    .frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 12, right: 12, top: 4, bottom: 4 }))
                    .show(root, |ui| self.thumb_bar(ui));
            }

            egui::CentralPanel::default()
                .frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 12, right: 12, top: 10, bottom: 8 }))
                .show(root, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            // Android: destinasi navigation bar tetap satu kolom
                            // compact, bukan layout sidebar desktop yang kesempitan.
                            #[cfg(target_os = "android")]
                            if self.tab != Tab::Overview {
                                match self.tab {
                                    Tab::Apps => self.tab_apps(ui),
                                    Tab::Macro => self.tab_macro(ui),
                                    Tab::Tv => self.tab_tv(ui),
                                    Tab::Ir => self.tab_ir(ui),
                                    Tab::Settings => self.tab_settings(ui, &ctx),
                                    Tab::Overview => {}
                                }
                            } else {
                                self.compact_view(ui, &ctx);
                            }
                            #[cfg(not(target_os = "android"))]
                            self.compact_view(ui, &ctx);
                        });
                });
            if self.channels_open {
                self.channels_window(&ctx);
            }
            self.whats_new_window(&ctx);
            self.toast_overlay(&ctx);
            self.screenshot_step(&ctx);
            return;
        }

        egui::Panel::left("nav")
            .exact_size(204.0)
            .show_separator_line(false)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .inner_margin(Margin { left: 14, right: 12, top: 16, bottom: 14 })
                    .stroke(Stroke::new(1.0, p.line)),
            )
            .show(root, |ui| self.sidebar(ui));

        egui::Panel::top("topbar")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(62.0)
            .frame(
                Frame::new()
                    .fill(p.bg)
                    .inner_margin(Margin { left: 24, right: 24, top: 7, bottom: 7 })
                    .stroke(Stroke::new(1.0, p.line)),
            )
            .show(root, |ui| self.topbar(ui));

        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 24, right: 24, top: 14, bottom: 8 }))
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                        match self.tab {
                            Tab::Overview => self.tab_overview(ui, &ctx),
                            Tab::Apps => self.tab_apps(ui),
                            Tab::Macro => self.tab_macro(ui),
                            Tab::Tv => self.tab_tv(ui),
                            Tab::Ir => self.tab_ir(ui),
                            Tab::Settings => self.tab_settings(ui, &ctx),
                        }
                    });
            });

        if self.channels_open {
            self.channels_window(&ctx);
        }
        self.whats_new_window(&ctx);
        self.toast_overlay(&ctx);
        self.screenshot_step(&ctx);
    }
}

/// Empat tombol warna remote. `height` adalah tinggi visual bar; di Android
/// area sentuh tetap minimal 48dp dan bar diletakkan di tengahnya.
pub(crate) fn color_keys(ui: &mut Ui, height: f32) -> Option<String> {
    let p = *c();
    let hit = if cfg!(target_os = "android") { height.max(48.0) } else { height };
    let gap = 8.0;
    let w = (ui.available_width() - 3.0 * gap) / 4.0;
    let mut pressed = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (cmd, col) in [
            ("Red", Color32::from_rgb(0xD9, 0x53, 0x4B)),
            ("Green", Color32::from_rgb(0x4C, 0xAE, 0x73)),
            ("Yellow", Color32::from_rgb(0xD9, 0xA9, 0x3E)),
            ("Blue", Color32::from_rgb(0x4C, 0x88, 0xD6)),
        ] {
            let (area, resp) = ui.allocate_exact_size(vec2(w, hit), Sense::click());
            let rect = Rect::from_center_size(area.center(), vec2(w, height));
            let painter = ui.painter().clone();
            let hov = resp.hovered();
            painter.rect_filled(rect, CornerRadius::same(7), if hov { lighten(col, 0.18) } else { mix(col, p.field, 0.22) });
            let hi = Rect::from_min_max(rect.min + vec2(1.0, 1.0), pos2(rect.right() - 1.0, rect.top() + 1.5));
            painter.rect_filled(hi, CornerRadius::same(1), Color32::from_white_alpha(if hov { 70 } else { 38 }));
            painter.rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0, if hov { lighten(col, 0.35) } else { p.line }), StrokeKind::Inside);
            if resp.clicked() {
                pressed = Some(cmd.to_string());
            }
        }
    });
    pressed
}

pub(crate) fn monogram(title: &str) -> String {
    let t = title.trim();
    let first = t.chars().next().unwrap_or('?').to_uppercase().to_string();
    let words: Vec<&str> = t.split_whitespace().collect();
    if words.len() >= 2 {
        let second = words[1].chars().next().unwrap_or(' ').to_uppercase().to_string();
        format!("{}{}", first, second)
    } else {
        first
    }
}

pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push_str("..");
        t
    }
}

pub fn btn_label(name: &str) -> String {
    match name {
        "Up" => "Atas",
        "Down" => "Bawah",
        "Left" => "Kiri",
        "Right" => "Kanan",
        "Enter" | "Ok" => "OK",
        "Back" => "Kembali",
        "Home" => "Home",
        "Exit" => "Keluar",
        "Guide" => "Panduan",
        "Info" => "Info",
        "List" => "Daftar",
        "VolUp" => "Vol +",
        "VolDown" => "Vol -",
        "Mute" => "Bisu",
        "ChUp" => "Ch +",
        "ChDown" => "Ch -",
        "Play" => "Play",
        "Pause" => "Jeda",
        "Stop" => "Stop",
        "Rew" => "Mundur",
        "Ff" => "Maju",
        "PowerOff" => "Matikan TV",
        "Red" => "Merah",
        "Green" => "Hijau",
        "Yellow" => "Kuning",
        "Blue" => "Biru",
        other => return other.to_string(),
    }
    .to_string()
}

pub fn step_label(step: &MacroStep) -> String {
    match step {
        MacroStep::Btn(b) => btn_label(b),
        MacroStep::Wait(ms) => {
            if *ms >= 1000 {
                trf!("Jeda {} dtk" => "Pause {}s", *ms as f32 / 1000.0)
            } else {
                trf!("Jeda {} ms" => "Pause {} ms", ms)
            }
        }
        MacroStep::App { name, .. } => trf!("Buka {}" => "Open {}", name),
        MacroStep::Text(t) => trf!("Tulis \"{}\"" => "Type \"{}\"", truncate(t, 14)),
    }
}

pub fn macro_preview(steps: &[MacroStep]) -> String {
    if steps.is_empty() {
        return "Belum ada langkah".to_string();
    }
    let parts: Vec<String> = steps.iter().take(4).map(step_label).collect();
    let mut s = parts.join("  >  ");
    if steps.len() > 4 {
        s.push_str(&trf!("  >  +{} lagi" => "  >  +{} more", steps.len() - 4));
    }
    s
}
