use std::collections::{BTreeMap, VecDeque};
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::i18n::tr;
use crate::trf;
use eframe::egui;
use tungstenite::client::{client as ws_client, IntoClientRequest};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

type Ws = WebSocket<MaybeTlsStream<TcpStream>>;

// ---------- data ----------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub ip: String,
    #[serde(default)]
    pub mac: String,
    #[serde(default)]
    pub client_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", content = "v")]
pub enum MacroStep {
    Btn(String),
    Wait(u32),
    App { id: String, name: String },
    Text(String),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Macro {
    pub name: String,
    pub steps: Vec<MacroStep>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct AppRef {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub active: usize,
    #[serde(default)]
    pub macros: Vec<Macro>,
    #[serde(default)]
    pub favorites: Vec<AppRef>,
    #[serde(default)]
    pub theme: usize,
    #[serde(default = "default_lang")]
    pub lang: usize,
    #[serde(default)]
    pub last_seen_version: Option<String>,
}

fn default_lang() -> usize {
    1
}

impl Default for Config {
    fn default() -> Self {
        Self {
            profiles: Vec::new(),
            active: 0,
            macros: Vec::new(),
            favorites: Vec::new(),
            theme: 0,
            lang: default_lang(),
            last_seen_version: None,
        }
    }
}

pub fn config_path() -> PathBuf {
    if let Some(files) = crate::android_bridge::files_dir() {
        return files.join("SmartRemotePlus").join("config.json");
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("SmartRemotePlus").join("config.json")
}

impl Config {
    pub fn load(path: &PathBuf) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, path: &PathBuf) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, s);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TvApp {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TvChannel {
    pub id: String,
    pub number: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundTv {
    pub ip: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub enum Event {
    Registered { key: String },
    NeedPin,
    Disconnected(String),
    Apps(Vec<TvApp>),
    Channels(Vec<TvChannel>),
    Volume { volume: i32, muted: bool },
    Channel { name: String, number: String },
    Info { name: String, model: String },
    Found(Vec<FoundTv>),
    Toast(String),
    Log(String),
}

#[derive(Clone, Debug)]
pub enum Cmd {
    Connect { ip: String, key: String },
    Disconnect,
    PairPin(String),
    RequestApps,
    RequestChannels,
    Button(String),
    SetVolume(i32),
    LaunchApp { id: String },
    OpenChannel { id: String },
    InsertText(String),
    EnterKey,
    DeleteChars(u32),
    PointerMove { dx: i32, dy: i32 },
    PointerScroll { dx: i32, dy: i32 },
    PointerClick,
    Macro(Vec<MacroStep>),
    Wake { mac: String, ip: String },
    Discover,
}

// ---------- websocket helpers ----------

fn set_read_timeout(ws: &mut Ws, d: Option<Duration>) {
    match ws.get_mut() {
        MaybeTlsStream::Plain(s) => {
            let _ = s.set_read_timeout(d);
        }
        #[cfg(not(target_os = "android"))]
        MaybeTlsStream::NativeTls(s) => {
            let _ = s.get_ref().set_read_timeout(d);
        }
        #[cfg(target_os = "android")]
        MaybeTlsStream::Rustls(s) => {
            let _ = s.sock.set_read_timeout(d);
        }
        _ => {}
    }
}

fn ws_connect(url: &str) -> Result<Ws, String> {
    let tls = url.starts_with("wss://");
    let rest = url
        .split_once("://")
        .map(|(_, r)| r)
        .ok_or_else(|| "URL tidak valid".to_string())?;
    let hostport = rest.split('/').next().unwrap_or(rest);
    let host = hostport.split(':').next().unwrap_or(hostport).to_string();
    let port: u16 = hostport
        .split(':')
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(if tls { 443 } else { 80 });
    let addr: SocketAddr = format!("{}:{}", host, port)
        .parse()
        .map_err(|e| trf!("Alamat TV tidak valid: {e}" => "Invalid TV address: {e}"))?;
    let tcp = TcpStream::connect_timeout(&addr, Duration::from_millis(2500))
        .map_err(|e| format!("tidak bisa terhubung ({e})"))?;
    let _ = tcp.set_nodelay(true);
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(6)));
    let _ = tcp.set_write_timeout(Some(Duration::from_secs(6)));
    let stream = if tls {
        let s = crate::tls::connect_tls(&host, tcp)
            .map_err(|e| trf!("TLS gagal ({e})" => "TLS failed ({e})"))?;
        #[cfg(not(target_os = "android"))]
        {
            MaybeTlsStream::NativeTls(s)
        }
        #[cfg(target_os = "android")]
        {
            MaybeTlsStream::Rustls(s)
        }
    } else {
        MaybeTlsStream::Plain(tcp)
    };
    let request = url
        .into_client_request()
        .map_err(|e| format!("permintaan tidak valid ({e})"))?;
    let (mut ws, _resp) = ws_client(request, stream).map_err(|e| format!("WebSocket gagal ({e})"))?;
    // short timeout so the worker can poll its command queue between reads
    set_read_timeout(&mut ws, Some(Duration::from_millis(30)));
    Ok(ws)
}

// Root-level permissions are the ones webOS grants; signed.permissions alone is ignored.
const PERMISSIONS: &[&str] = &[
    "LAUNCH", "LAUNCH_WEBAPP", "APP_TO_APP", "CLOSE", "TEST_OPEN", "TEST_PROTECTED",
    "CONTROL_AUDIO", "CONTROL_DISPLAY", "CONTROL_INPUT_JOYSTICK",
    "CONTROL_INPUT_MEDIA_RECORDING", "CONTROL_INPUT_MEDIA_PLAYBACK", "CONTROL_INPUT_TV",
    "CONTROL_INPUT_TEXT", "CONTROL_MOUSE_AND_KEYBOARD", "CONTROL_POWER",
    "READ_APP_STATUS", "READ_CURRENT_CHANNEL", "READ_INPUT_DEVICE_LIST",
    "READ_NETWORK_STATE", "READ_RUNNING_APPS", "READ_TV_CHANNEL_LIST",
    "WRITE_NOTIFICATION_TOAST", "READ_POWER_STATE", "READ_COUNTRY_INFO", "READ_SETTINGS",
    "CONTROL_TV_SCREEN", "CONTROL_TV_STANBY", "CONTROL_FAVORITE_GROUP", "CONTROL_USER_INFO",
    "CHECK_BLUETOOTH_DEVICE", "CONTROL_BLUETOOTH", "CONTROL_TIMER_INFO",
    "STB_INTERNAL_CONNECTION", "CONTROL_RECORDING", "READ_RECORDING_STATE",
    "WRITE_RECORDING_LIST", "READ_RECORDING_LIST", "READ_RECORDING_SCHEDULE",
    "WRITE_RECORDING_SCHEDULE", "READ_STORAGE_DEVICE_LIST", "READ_TV_PROGRAM_INFO",
    "CONTROL_BOX_CHANNEL", "READ_TV_ACR_AUTH_TOKEN", "READ_TV_CONTENT_STATE",
    "READ_TV_CURRENT_TIME", "ADD_LAUNCHER_CHANNEL", "SET_CHANNEL_SKIP",
    "RELEASE_CHANNEL_SKIP", "CONTROL_CHANNEL_BLOCK", "DELETE_SELECT_CHANNEL",
    "CONTROL_CHANNEL_GROUP", "SCAN_TV_CHANNELS", "CONTROL_TV_POWER", "CONTROL_WOL",
    "READ_INSTALLED_APPS", "READ_LGE_SDX", "READ_NOTIFICATIONS", "SEARCH",
    "WRITE_SETTINGS", "WRITE_NOTIFICATION_ALERT", "READ_UPDATE_INFO",
    "UPDATE_FROM_REMOTE_APP", "READ_LGE_TV_INPUT_EVENTS",
];

fn manifest(signed: bool) -> Value {
    let permissions = json!(PERMISSIONS);
    let mut m = json!({
        "manifestVersion": 1,
        "appVersion": "1.0",
        "permissions": permissions.clone(),
    });
    if signed {
        m["signed"] = json!({
            "created": "20260101",
            "appId": "com.smartremote.plus",
            "vendorId": "com.smartremote.plus",
            "localizedAppNames": { "": "SmartRemote Plus" },
            "localizedVendorNames": { "": "SmartRemote" },
            "permissions": permissions,
        });
    }
    m
}

fn register_msg(key: &str, pin: Option<&str>, signed: bool) -> Value {
    let mut payload = json!({
        "forcePairing": false,
        "pairingType": if pin.is_some() { "PIN" } else { "PROMPT" },
        "manifest": manifest(signed),
    });
    if !key.is_empty() {
        payload["client-key"] = json!(key);
    }
    if let Some(p) = pin {
        payload["pin"] = json!(p);
    }
    json!({ "id": "register_0", "type": "register", "payload": payload })
}

fn error_text(v: &Value) -> String {
    let payload = v.get("payload").unwrap_or(&Value::Null);
    for part in [
        v.get("error"),
        payload.get("errorText"),
        payload.get("error"),
        payload.get("errorCode"),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(s) = part.as_str() {
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    String::new()
}

// ---------- worker ----------

pub fn worker(rx: Receiver<Cmd>, tx: Sender<Event>, ctx: egui::Context) {
    let mut w = Worker {
        tx,
        ctx,
        ws: None,
        pointer: None,
        pending_buttons: VecDeque::new(),
        ip: String::new(),
        key: String::new(),
        base_url: String::new(),
        req_n: 0,
        registered: false,
        unsigned_mode: false,
        key_retried: false,
        ptr_waiting: false,
        ptr_denied: false,
        muted: false,
        connect_at: None,
    };
    loop {
        while let Ok(cmd) = rx.try_recv() {
            w.handle_cmd(cmd);
        }
        let connected = w.ws.is_some();
        w.poll();
        w.poll_pointer();
        if !connected {
            thread::sleep(Duration::from_millis(12));
        }
    }
}

struct Worker {
    tx: Sender<Event>,
    ctx: egui::Context,
    ws: Option<Ws>,
    pointer: Option<Ws>,
    pending_buttons: VecDeque<String>,
    ip: String,
    key: String,
    base_url: String,
    req_n: u64,
    registered: bool,
    unsigned_mode: bool,
    key_retried: bool,
    ptr_waiting: bool,
    ptr_denied: bool,
    muted: bool,
    connect_at: Option<Instant>,
}

impl Worker {
    fn emit(&self, ev: Event) {
        let _ = self.tx.send(ev);
        self.ctx.request_repaint();
    }

    fn close(&mut self) {
        if let Some(ws) = self.ws.as_mut() {
            let _ = ws.close(None);
        }
        self.ws = None;
        self.pointer = None;
        self.pending_buttons.clear();
        self.registered = false;
        self.key_retried = false;
        self.ptr_waiting = false;
        self.ptr_denied = false;
        self.connect_at = None;
    }

    fn send_raw(&mut self, v: &Value) {
        let ok = match self.ws.as_mut() {
            Some(ws) => ws.send(Message::text(v.to_string())).is_ok(),
            None => false,
        };
        if !ok && self.ws.is_some() {
            self.disconnected("Koneksi ke TV terputus.");
        }
    }

    fn disconnected(&mut self, reason: &str) {
        self.close();
        self.emit(Event::Disconnected(reason.to_string()));
    }

    fn handle_cmd(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Connect { ip, key } => self.connect(&ip, &key),
            Cmd::Disconnect => {
                self.close();
                self.emit(Event::Disconnected(String::new()));
            }
            Cmd::PairPin(pin) => {
                if self.ws.is_some() && !pin.trim().is_empty() {
                    let msg = register_msg("", Some(pin.trim()), !self.unsigned_mode);
                    self.send_raw(&msg);
                }
            }
            Cmd::RequestApps => self.request("apps", "ssap://com.webos.applicationManager/listApps", json!({})),
            Cmd::RequestChannels => self.request("channels", "ssap://tv/getChannelList", json!({})),
            Cmd::Button(name) => self.press(&name),
            Cmd::SetVolume(v) => self.ssap("ssap://audio/setVolume", json!({ "volume": v.clamp(0, 100) })),
            Cmd::LaunchApp { id } => self.launch(&id),
            Cmd::OpenChannel { id } => {
                self.ssap("ssap://tv/openChannel", json!({ "channelId": id }));
            }
            Cmd::InsertText(text) => {
                self.insert_text(&text);
            }
            Cmd::EnterKey => {
                self.ssap("ssap://com.webos.service.ime/sendEnterKey", json!({}));
            }
            Cmd::DeleteChars(n) => {
                self.ssap("ssap://com.webos.service.ime/deleteCharacters", json!({ "count": n }));
            }
            Cmd::PointerMove { dx, dy } => self.pointer_move(dx, dy),
            Cmd::PointerScroll { dx, dy } => self.pointer_scroll(dx, dy),
            Cmd::PointerClick => {
                self.pointer_button("ENTER");
            }
            Cmd::Macro(steps) => self.run_macro(steps),
            Cmd::Wake { mac, ip } => self.wake(&mac, &ip),
            Cmd::Discover => discover(self.tx.clone(), self.ctx.clone()),
        }
    }

    fn connect(&mut self, ip: &str, key: &str) {
        self.close();
        let ip = ip.trim().to_string();
        if ip.is_empty() {
            self.emit(Event::Disconnected("Alamat IP TV belum diisi.".to_string()));
            return;
        }
        let secure = format!("wss://{}:3001", ip);
        let plain = format!("ws://{}:3000", ip);
        let (ws, used) = match ws_connect(&secure) {
            Ok(w) => (w, secure),
            Err(e1) => match ws_connect(&plain) {
                Ok(w) => (w, plain),
                Err(e2) => {
                    self.emit(Event::Disconnected(trf!("Tidak dapat terhubung ke TV di {}. Pastikan TV menyala dan berada di Wi-Fi yang sama. ({} / {})" => "Cannot connect to the TV at {}. Make sure the TV is on and on the same Wi-Fi. ({} / {})",
                        ip, e1, e2
                    )));
                    return;
                }
            },
        };
        self.ws = Some(ws);
        self.ip = ip;
        self.key = key.to_string();
        self.base_url = used.clone();
        self.registered = false;
        self.unsigned_mode = false;
        self.key_retried = false;
        self.ptr_waiting = false;
        self.ptr_denied = false;
        self.connect_at = Some(Instant::now());
        self.emit(Event::Log(trf!("Tersambung ke {} - mendaftar ke TV." => "Connected to {} - registering with the TV.", used)));
        let msg = register_msg(key, None, true);
        self.send_raw(&msg);
    }

    fn request(&mut self, id: &str, uri: &str, payload: Value) {
        let msg = json!({ "id": id, "type": "request", "uri": uri, "payload": payload });
        self.send_raw(&msg);
    }

    fn ssap(&mut self, uri: &str, payload: Value) {
        self.req_n += 1;
        let msg = json!({ "id": format!("req_{}", self.req_n), "type": "request", "uri": uri, "payload": payload });
        self.send_raw(&msg);
    }

    fn after_register(&mut self) {
        self.ptr_waiting = true;
        self.request(
            "ptr",
            "ssap://com.webos.service.networkinput/getPointerInputSocket",
            json!({}),
        );
        self.request("apps", "ssap://com.webos.applicationManager/listApps", json!({}));
        self.request(
            "config",
            "ssap://config/getConfigs",
            json!({ "keys": ["deviceName", "modelName"] }),
        );
        self.send_raw(&json!({ "id": "volume", "type": "subscribe", "uri": "ssap://audio/getVolume" }));
        self.send_raw(&json!({ "id": "channel", "type": "subscribe", "uri": "ssap://tv/getCurrentChannel" }));
    }

    fn on_registered(&mut self, key: &str) {
        self.registered = true;
        self.key = key.to_string();
        self.connect_at = None;
        self.emit(Event::Registered { key: key.to_string() });
        self.after_register();
    }

    fn on_register_error(&mut self, msg: &str) {
        let lower = msg.to_ascii_lowercase();
        // webOS 26 rejects the signed manifest as a blacklisted certificate; retry unsigned.
        if (lower.contains("blacklisted") || lower.contains("certificate")) && !self.unsigned_mode {
            self.unsigned_mode = true;
            self.log("Mencoba ulang pendaftaran tanpa manifest bertanda tangan.");
            self.connect_at = Some(Instant::now());
            let key = self.key.clone();
            self.send_raw(&register_msg(&key, None, false));
            return;
        }
        // A key from an older registration may lack pointer permission; pair again with the new manifest.
        if !self.key_retried && !self.key.is_empty() && (lower.contains("401") || lower.contains("403")) {
            self.key_retried = true;
            self.key.clear();
            self.connect_at = Some(Instant::now());
            self.emit(Event::Log("Kunci lama ditolak. Meminta izin ulang di TV.".to_string()));
            self.emit(Event::Toast("Pilih Izinkan di layar TV agar remote bisa dipakai.".to_string()));
            self.send_raw(&register_msg("", None, !self.unsigned_mode));
            return;
        }
        let reason = if msg.is_empty() {
            "TV menolak pendaftaran.".to_string()
        } else if lower.contains("cancel") {
            "Permintaan koneksi ditolak di TV.".to_string()
        } else {
            trf!("TV menolak pendaftaran: {}" => "TV rejected the registration: {}", msg)
        };
        self.disconnected(&reason);
    }

    fn log(&self, line: impl Into<String>) {
        self.emit(Event::Log(line.into()));
    }

    fn alt_pointer_url(&self, path: &str) -> Option<String> {
        if self.base_url.is_empty() {
            return None;
        }
        let rest = path.split_once("://").map(|(_, r)| r)?;
        let path_part = rest.find('/').map(|i| &rest[i..]).unwrap_or("/");
        let alt = format!("{}{}", self.base_url.trim_end_matches('/'), path_part);
        (alt != path).then_some(alt)
    }

    fn open_pointer(&mut self, path: &str) {
        let ws = match ws_connect(path) {
            Ok(w) => Ok(w),
            Err(first) => match self.alt_pointer_url(path) {
                Some(alt) => ws_connect(&alt).map_err(|e| format!("{} / {}", first, e)),
                None => Err(first),
            },
        };
        match ws {
            Ok(ws) => {
                self.pointer = Some(ws);
                self.ptr_denied = false;
                while let Some(b) = self.pending_buttons.pop_front() {
                    self.send_pointer(&format!("type:button\nname:{}\n\n", b));
                }
            }
            Err(e) => {
                self.ptr_waiting = false;
                self.emit(Event::Log(trf!("Soket tombol TV gagal: {}" => "TV button socket failed: {}", e)));
            }
        }
    }

    fn pointer_failure(&mut self, reason: &str) {
        self.ptr_waiting = false;
        let lower = reason.to_ascii_lowercase();
        let denied = lower.contains("permission")
            || lower.contains("401")
            || lower.contains("403")
            || lower.contains("denied");
        let shown = if reason.is_empty() { "tanpa keterangan" } else { reason };
        self.emit(Event::Log(trf!("Tombol TV ditolak: {}" => "TV button rejected: {}", shown)));
        if denied && !self.ptr_denied && self.ws.is_some() {
            self.ptr_denied = true;
            self.pending_buttons.clear();
            if !self.key_retried {
                self.key_retried = true;
                self.key.clear();
                self.connect_at = Some(Instant::now());
                let signed = !self.unsigned_mode;
                self.emit(Event::Toast("TV meminta izin ulang. Pilih Izinkan di layar TV.".to_string()));
                self.send_raw(&register_msg("", None, signed));
            } else {
                self.emit(Event::Toast(
                    "TV menolak izin tombol. Putuskan lalu sambungkan ulang.".to_string(),
                ));
            }
        }
    }

    fn poll_pointer(&mut self) {
        let mut closed = false;
        if let Some(p) = self.pointer.as_mut() {
            loop {
                match p.read() {
                    Ok(Message::Close(_)) => {
                        closed = true;
                        break;
                    }
                    Ok(_) => {
                        let _ = p.flush();
                    }
                    Err(tungstenite::Error::Io(e))
                        if matches!(
                            e.kind(),
                            ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                        ) =>
                    {
                        break;
                    }
                    Err(_) => {
                        closed = true;
                        break;
                    }
                }
            }
        }
        if closed {
            self.pointer = None;
            self.ptr_waiting = false;
        }
    }

    fn poll(&mut self) {
        if (self.ws.is_some() && !self.registered) {
            if let Some(t) = self.connect_at {
                if t.elapsed() > Duration::from_secs(35) {
                    let ip = self.ip.clone();
                    self.disconnected(&trf!("TV di {} tidak menjawab. Pastikan TV menyala dan satu jaringan, lalu coba lagi." => "The TV at {} is not responding. Make sure it is on and on the same network, then try again.",
                        ip
                    ));
                    return;
                }
            }
        }
        let res = match self.ws.as_mut() {
            Some(ws) => {
                let r = ws.read();
                if r.is_ok() {
                    let _ = ws.flush();
                }
                r
            }
            None => return,
        };
        match res {
            Ok(Message::Text(t)) => self.on_text(&t),
            Ok(Message::Close(_)) => self.disconnected("TV menutup koneksi."),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
            Err(tungstenite::Error::ConnectionClosed) | Err(tungstenite::Error::AlreadyClosed) => {
                self.disconnected("Koneksi ke TV terputus.");
            }
            Err(e) => self.disconnected(&trf!("Koneksi ke TV terputus: {}" => "Connection to the TV was lost: {}", e)),
        }
    }

    fn on_text(&mut self, text: &str) {
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return;
        };
        let ty = v["type"].as_str().unwrap_or("").to_string();
        let id = v["id"].as_str().unwrap_or("").to_string();
        let payload = v.get("payload").cloned().unwrap_or(Value::Null);
        match ty.as_str() {
            "registered" => {
                if let Some(key) = payload["client-key"].as_str() {
                    self.on_registered(key);
                }
            }
            "response" if id == "register_0" => {
                if let Some(key) = payload["client-key"].as_str().filter(|k| !k.is_empty()) {
                    self.on_registered(key);
                } else if payload["pairingType"].as_str() == Some("PIN") {
                    self.emit(Event::NeedPin);
                } else if payload["returnValue"].as_bool() == Some(false) {
                    let msg = error_text(&v);
                    self.on_register_error(&msg);
                }
            }
            "response" => self.on_response(&id, &payload, true),
            "error" => {
                let msg = error_text(&v);
                if id == "register_0" {
                    self.on_register_error(&msg);
                } else if id == "ptr" || id == "ptr_req" {
                    self.pointer_failure(&msg);
                } else {
                    let shown = if msg.is_empty() { "kesalahan tidak diketahui" } else { &msg };
                    self.emit(Event::Log(trf!("TV menolak perintah ({}): {}" => "TV rejected the command ({}): {}", id, shown)));
                }
            }
            _ => {}
        }
    }

    fn on_response(&mut self, id: &str, payload: &Value, ok: bool) {
        match id {
            "ptr" | "ptr_req" => {
                self.ptr_waiting = false;
                if ok && payload["returnValue"].as_bool() != Some(false) {
                    if let Some(path) = payload["socketPath"].as_str().filter(|p| !p.is_empty()) {
                        self.open_pointer(path);
                        return;
                    }
                }
                self.pointer_failure(&error_text(&json!({ "payload": payload })));
            }
            "apps" => {
                let mut list = Vec::new();
                if let Some(arr) = payload["apps"].as_array() {
                    for a in arr {
                        let aid = a["id"].as_str().unwrap_or("").to_string();
                        let title = a["title"].as_str().unwrap_or("").to_string();
                        if !aid.is_empty() && !title.is_empty() {
                            list.push(TvApp { id: aid, title });
                        }
                    }
                }
                self.emit(Event::Apps(list));
            }
            "channels" => {
                let mut list: Vec<TvChannel> = Vec::new();
                if let Some(arr) = payload["channelList"].as_array() {
                    for c in arr {
                        let cid = c["channelId"].as_str().unwrap_or("").to_string();
                        let name = c["channelName"].as_str().unwrap_or("").to_string();
                        let num = c["channelNumber"].as_str().unwrap_or("").to_string();
                        if !cid.is_empty() && !name.is_empty() {
                            list.push(TvChannel { id: cid, number: num, name });
                        }
                    }
                }
                list.sort_by(|a, b| {
                    let na: f64 = a.number.parse().unwrap_or(f64::MAX);
                    let nb: f64 = b.number.parse().unwrap_or(f64::MAX);
                    na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal)
                });
                self.emit(Event::Channels(list));
            }
            "volume" => {
                let volume = payload["volume"].as_i64().unwrap_or(0) as i32;
                let muted = payload["muted"].as_bool().unwrap_or(false);
                self.muted = muted;
                self.emit(Event::Volume { volume, muted });
            }
            "channel" => {
                let name = payload["channelName"].as_str().unwrap_or("").to_string();
                let number = payload["channelNumber"].as_str().unwrap_or("").to_string();
                if !name.is_empty() || !number.is_empty() {
                    self.emit(Event::Channel { name, number });
                }
            }
            "config" => {
                let name = payload["deviceName"].as_str().unwrap_or("").to_string();
                let model = payload["modelName"].as_str().unwrap_or("").to_string();
                if !name.is_empty() || !model.is_empty() {
                    self.emit(Event::Info { name, model });
                }
            }
            _ => {}
        }
    }

    fn launch(&mut self, id: &str) {
        self.ssap("ssap://system.launcher/launch", json!({ "id": id }));
    }

    fn insert_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.ssap("ssap://com.webos.service.ime/insertText", json!({ "text": text, "replace": 0 }));
    }

    fn press(&mut self, name: &str) {
        match name {
            "VolUp" => self.ssap("ssap://audio/volumeUp", json!({})),
            "VolDown" => self.ssap("ssap://audio/volumeDown", json!({})),
            "Mute" => self.ssap("ssap://audio/setMute", json!({ "mute": !self.muted })),
            "ChUp" => self.ssap("ssap://tv/channelUp", json!({})),
            "ChDown" => self.ssap("ssap://tv/channelDown", json!({})),
            "Play" => self.ssap("ssap://media.controls/play", json!({})),
            "Pause" => self.ssap("ssap://media.controls/pause", json!({})),
            "Stop" => self.ssap("ssap://media.controls/stop", json!({})),
            "Rew" => self.ssap("ssap://media.controls/rewind", json!({})),
            "Ff" => self.ssap("ssap://media.controls/fastForward", json!({})),
            "PowerOff" => self.ssap("ssap://system/turnOff", json!({})),
            other => {
                let pname = match other {
                    "Up" => "UP",
                    "Down" => "DOWN",
                    "Left" => "LEFT",
                    "Right" => "RIGHT",
                    "Enter" | "Ok" => "ENTER",
                    "Back" => "BACK",
                    "Home" => "HOME",
                    "Exit" => "EXIT",
                    "Info" => "INFO",
                    "Guide" => "GUIDE",
                    "List" => "LIST",
                    "Red" => "RED",
                    "Green" => "GREEN",
                    "Yellow" => "YELLOW",
                    "Blue" => "BLUE",
                    d if d.len() == 1 && d.chars().all(|c| c.is_ascii_digit()) => {
                        // digits are sent as their own button name
                        self.pointer_button_exact(d);
                        return;
                    }
                    _ => return,
                };
                self.pointer_button(pname);
            }
        }
    }

    fn pointer_button(&mut self, pname: &str) {
        self.pointer_button_exact(pname);
    }

    fn pointer_button_exact(&mut self, pname: &str) {
        if self.ws.is_none() {
            return;
        }
        let sent = self.send_pointer(&format!("type:button\nname:{}\n\n", pname));
        if !sent {
            self.pending_buttons.push_back(pname.to_string());
            if self.pending_buttons.len() > 12 {
                self.pending_buttons.pop_front();
            }
            if !self.ptr_waiting && !self.ptr_denied {
                self.ptr_waiting = true;
                self.request(
                    "ptr_req",
                    "ssap://com.webos.service.networkinput/getPointerInputSocket",
                    json!({}),
                );
            }
        }
    }

    fn send_pointer(&mut self, msg: &str) -> bool {
        let ok = match self.pointer.as_mut() {
            Some(p) => p.send(Message::text(msg.to_string())).is_ok(),
            None => false,
        };
        if !ok {
            self.pointer = None;
        }
        ok
    }

    fn pointer_move(&mut self, dx: i32, dy: i32) {
        self.send_pointer(&format!("type:move\ndx:{}\ndy:{}\ndown:0\n\n", dx, dy));
    }

    fn pointer_scroll(&mut self, dx: i32, dy: i32) {
        self.send_pointer(&format!("type:scroll\ndx:{}\ndy:{}\n\n", dx, dy));
    }

    fn run_macro(&mut self, steps: Vec<MacroStep>) {
        for step in steps {
            match step {
                MacroStep::Btn(b) => self.press(&b),
                MacroStep::Wait(ms) => thread::sleep(Duration::from_millis(ms as u64)),
                MacroStep::App { id, .. } => {
                    self.launch(&id);
                    thread::sleep(Duration::from_millis(1500));
                }
                MacroStep::Text(t) => self.insert_text(&t),
            }
            thread::sleep(Duration::from_millis(140));
        }
        self.emit(Event::Toast("Makro selesai dijalankan.".to_string()));
    }

    fn wake(&mut self, mac: &str, ip: &str) {
        match magic_packet(mac) {
            Some(pkt) => {
                let mut ok = false;
                if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
                    let _ = sock.set_broadcast(true);
                    ok |= sock.send_to(&pkt, "255.255.255.255:9").is_ok();
                    if !ip.trim().is_empty() {
                        ok |= sock.send_to(&pkt, format!("{}:9", ip.trim())).is_ok();
                    }
                    for target in ["192.168.0.255:9", "192.168.1.255:9", "10.0.0.255:9"] {
                        ok |= sock.send_to(&pkt, target).is_ok();
                    }
                }
                if ok {
                    self.emit(Event::Toast("Sinyal nyala dikirim ke TV.".to_string()));
                } else {
                    self.emit(Event::Toast("Gagal mengirim sinyal nyala.".to_string()));
                }
            }
            None => self.emit(Event::Toast(
                "Format MAC tidak valid. Contoh: AA:BB:CC:DD:EE:FF".to_string(),
            )),
        }
    }
}

pub fn magic_packet(mac: &str) -> Option<Vec<u8>> {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 12 {
        return None;
    }
    let bytes: Vec<u8> = (0..6)
        .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    let mut pkt = vec![0xFFu8; 6];
    for _ in 0..16 {
        pkt.extend_from_slice(&bytes);
    }
    Some(pkt)
}

// ---------- discovery ----------

const SSDP_ADDR: &str = "239.255.255.250:1900";

/// Every local IPv4 network the machine sits on, as (own ip, prefix length).
fn local_networks() -> Vec<(std::net::Ipv4Addr, u8)> {
    let mut out: Vec<(std::net::Ipv4Addr, u8)> = Vec::new();
    if let Ok(list) = if_addrs::get_if_addrs() {
        for iface in list {
            if iface.is_loopback() {
                continue;
            }
            if let if_addrs::IfAddr::V4(v4) = iface.addr {
                if v4.ip.is_link_local() {
                    continue;
                }
                out.push((v4.ip, u32::from(v4.netmask).count_ones() as u8));
            }
        }
    }
    if out.is_empty() {
        // No interface list available: fall back to the address of the default route, assuming /24.
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect("8.8.8.8:80").is_ok() {
                if let Ok(SocketAddr::V4(a)) = sock.local_addr() {
                    out.push((*a.ip(), 24));
                }
            }
        }
    }
    out
}

/// Host addresses worth probing on a network, capped so huge or odd masks stay fast.
fn subnet_hosts(ip: std::net::Ipv4Addr, prefix: u8) -> Vec<std::net::Ipv4Addr> {
    let bits = u32::from(ip);
    let prefix = prefix.clamp(8, 30);
    let mask = if prefix == 0 { 0 } else { !0u32 << (32 - prefix) };
    let net = bits & mask;
    let n = 32 - prefix as i32;
    let count = ((1i64 << n) - 2).clamp(0, 510) as u32;
    (1..=count)
        .map(|h| std::net::Ipv4Addr::from(net + h))
        .filter(|a| *a != ip)
        .collect()
}

fn msearch(st: &str, host: &str) -> String {
    format!(
        "M-SEARCH * HTTP/1.1\r\nHOST: {}\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {}\r\n\r\n",
        host, st
    )
}

fn discover(tx: Sender<Event>, ctx: egui::Context) {
    thread::spawn(move || {
        let nets = local_networks();
        let mut found: BTreeMap<String, FoundTv> = BTreeMap::new();
        let searches = [
            "urn:lge-com:service:webos-second-screen:1",
            "urn:schemas-upnp-org:device:MediaRenderer:1",
            "ssdp:all",
        ];
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            let _ = sock.set_read_timeout(Some(Duration::from_millis(70)));
            let _ = sock.set_multicast_ttl_v4(4);
            let _ = sock.set_broadcast(true);
            let deadline = Instant::now() + Duration::from_millis(3600);
            let mut next_round = Instant::now();
            let mut swept = false;
            let mut buf = [0u8; 4096];
            loop {
                let now = Instant::now();
                if now >= deadline {
                    break;
                }
                if now >= next_round {
                    next_round = now + Duration::from_millis(1100);
                    for st in searches {
                        let msg = msearch(st, "239.255.255.250:1900");
                        let _ = sock.send_to(msg.as_bytes(), SSDP_ADDR);
                        let _ = sock.send_to(msg.as_bytes(), "255.255.255.255:1900");
                        for (ip, prefix) in &nets {
                            let mask = if *prefix == 0 { 0 } else { !0u32 << (32 - *prefix) };
                            let bcast = std::net::Ipv4Addr::from(u32::from(*ip) | !mask);
                            let _ = sock.send_to(msg.as_bytes(), (bcast, 1900));
                        }
                    }
                    if !swept {
                        // One unicast ask per host: many TVs answer this even when multicast is filtered.
                        swept = true;
                        for (ip, prefix) in &nets {
                            for host in subnet_hosts(*ip, *prefix) {
                                let msg = msearch("urn:lge-com:service:webos-second-screen:1", &format!("{}:1900", host));
                                let _ = sock.send_to(msg.as_bytes(), (host, 1900));
                            }
                        }
                    }
                }
                if let Ok((n, from)) = sock.recv_from(&mut buf) {
                    let s = String::from_utf8_lossy(&buf[..n]).to_string();
                    if let Some(f) = parse_ssdp_from(&s, from.ip()) {
                        found.entry(f.ip.clone()).or_insert(f);
                    }
                }
            }
        }
        if found.is_empty() {
            // Firewall may drop every SSDP reply; webOS TVs still accept connections on TCP 3000.
            for (ip, prefix) in &nets {
                tcp_sweep(&subnet_hosts(*ip, *prefix), &mut found);
            }
        }
        let list: Vec<FoundTv> = found.into_values().collect();
        let _ = tx.send(Event::Found(list));
        ctx.request_repaint();
    });
}

fn tcp_sweep(hosts: &[std::net::Ipv4Addr], found: &mut BTreeMap<String, FoundTv>) {
    use std::sync::{Arc, Mutex};
    let queue = Arc::new(Mutex::new(hosts.to_vec()));
    let hits = Arc::new(Mutex::new(Vec::new()));
    let workers = hosts.len().clamp(1, 64);
    let mut handles = Vec::new();
    for _ in 0..workers {
        let q = queue.clone();
        let h = hits.clone();
        handles.push(thread::spawn(move || loop {
            let next = q.lock().unwrap().pop();
            let Some(ip) = next else { break };
            if TcpStream::connect_timeout(&SocketAddr::from((ip, 3000)), Duration::from_millis(280)).is_ok() {
                h.lock().unwrap().push(ip);
            }
        }));
    }
    for h in handles {
        let _ = h.join();
    }
    for ip in hits.lock().unwrap().iter() {
        found.insert(
            ip.to_string(),
            FoundTv { ip: ip.to_string(), name: tr("Kandidat TV di jaringan").to_string() },
        );
    }
}

fn parse_ssdp(resp: &str) -> Option<FoundTv> {
    parse_ssdp_from(resp, std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
}

fn parse_ssdp_from(resp: &str, from: std::net::IpAddr) -> Option<FoundTv> {
    let mut location = String::new();
    let mut server = String::new();
    let mut st = String::new();
    let mut usn = String::new();
    for line in resp.lines() {
        if let Some((k, v)) = line.split_once(':') {
            match k.trim().to_ascii_uppercase().as_str() {
                "LOCATION" => location = v.trim().to_string(),
                "SERVER" => server = v.trim().to_string(),
                "ST" => st = v.trim().to_string(),
                "USN" => usn = v.trim().to_string(),
                _ => {}
            }
        }
    }
    let ip = location
        .strip_prefix("http://")
        .and_then(|r| r.split('/').next())
        .and_then(|hp| hp.split(':').next())
        .and_then(|s| s.parse::<std::net::Ipv4Addr>().ok())
        .map(|a| a.to_string())
        .or_else(|| match from {
            std::net::IpAddr::V4(a) if !a.is_unspecified() => Some(a.to_string()),
            _ => None,
        })?;
    let hay = format!("{} {} {}", server, st, usn).to_ascii_uppercase();
    let is_lg = hay.contains("WEBOS")
        || hay.contains("WEB-OS")
        || hay.contains("LGE")
        || hay.contains("LG ELECTRONICS")
        || hay.contains("SECOND-SCREEN");
    if !is_lg {
        return None;
    }
    Some(FoundTv { ip, name: tr("TV LG webOS").to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn spawn_mock_tv() -> (Arc<Mutex<Vec<String>>>, bool) {
        let listener = match TcpListener::bind("127.0.0.1:3000") {
            Ok(l) => l,
            Err(_) => return (Arc::new(Mutex::new(Vec::new())), false),
        };
        let _ = listener.set_nonblocking(true);
        let received: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let rec2 = received.clone();
        let reg_count = Arc::new(Mutex::new(0u32));
        thread::spawn(move || loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let rec = rec2.clone();
                    let regs = reg_count.clone();
                    thread::spawn(move || {
                        rec.lock().unwrap().push("== CONN ==".to_string());
                        let Ok(mut ws) = tungstenite::accept(stream) else {
                            rec.lock().unwrap().push("== ACCEPT FAILED ==".to_string());
                            return;
                        };
                        rec.lock().unwrap().push("== ACCEPTED ==".to_string());
                        loop {
                            match ws.read() {
                                Ok(Message::Text(t)) => {
                                    let s = t.to_string();
                                    rec.lock().unwrap().push(s.clone());
                                    let Ok(v) = serde_json::from_str::<Value>(&s) else { continue };
                                    let id = v["id"].as_str().unwrap_or("").to_string();
                                    let uri = v["uri"].as_str().unwrap_or("");
                                    let reply = match uri {
                                        "ssap://com.webos.service.networkinput/getPointerInputSocket" => {
                                            json!({"type":"response","id":id,"payload":{"socketPath":"ws://127.0.0.1:3000/pointer"}})
                                        }
                                        "ssap://com.webos.applicationManager/listApps" => {
                                            json!({"type":"response","id":id,"payload":{"apps":[{"id":"demo.film","title":"Film"},{"id":"demo.tv","title":"Siaran TV"}]}})
                                        }
                                        "ssap://tv/getChannelList" => {
                                            json!({"type":"response","id":id,"payload":{"channelList":[
                                                {"channelId":"c2","channelName":"Dua","channelNumber":"2"},
                                                {"channelId":"c1","channelName":"Satu","channelNumber":"1"}
                                            ]}})
                                        }
                                        "ssap://config/getConfigs" => {
                                            json!({"type":"response","id":id,"payload":{"deviceName":"TV Uji","modelName":"OLED55"}})
                                        }
                                        "ssap://audio/getVolume" => {
                                            json!({"type":"response","id":id,"payload":{"volume":17,"muted":false}})
                                        }
                                        "ssap://tv/getCurrentChannel" => {
                                            json!({"type":"response","id":id,"payload":{"channelName":"Satu","channelNumber":"1"}})
                                        }
                                        _ => match id.as_str() {
                                            "register_0" => {
                                                let mut rc = regs.lock().unwrap();
                                                *rc += 1;
                                                if *rc == 1 && v["payload"]["manifest"].get("signed").is_some() {
                                                    json!({"type":"error","id":"register_0","error":"403 Pairing rejected: blacklisted certificate detected"})
                                                } else {
                                                    json!({"type":"registered","id":"register_0","payload":{"client-key":"KEY123"}})
                                                }
                                            }
                                            _ => continue,
                                        },
                                    };
                                    let _ = ws.send(Message::text(reply.to_string()));
                                }
                                Ok(Message::Close(_)) => break,
                                Ok(_) => {}
                                Err(_) => break,
                            }
                        }
                    });
                }
                Err(ref e) if e.kind() == ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(10)),
                Err(_) => break,
            }
        });
        (received, true)
    }

    #[test]
    fn manifest_permissions_are_at_root() {
        for signed in [true, false] {
            let m = manifest(signed);
            let perms = m["permissions"].as_array().expect("root permissions");
            for need in ["CONTROL_MOUSE_AND_KEYBOARD", "CONTROL_INPUT_TEXT", "CONTROL_AUDIO"] {
                assert!(perms.iter().any(|p| p.as_str() == Some(need)), "missing {}: {:?}", need, perms);
            }
            assert_eq!(m.get("signed").is_some(), signed);
        }
    }

    #[test]
    fn magic_packet_is_valid() {
        let pkt = magic_packet("AA:BB:CC:DD:EE:FF").unwrap();
        assert_eq!(pkt.len(), 102);
        assert_eq!(&pkt[..6], &[0xFF; 6]);
        assert_eq!(&pkt[6..12], &[0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
        assert!(magic_packet("nope").is_none());
        assert_eq!(magic_packet("aabb.ccdd.eeff").unwrap().len(), 102);
    }

    #[test]
    fn ssdp_parser_filters_lg() {
        let lg = "HTTP/1.1 200 OK\r\nLOCATION: http://192.168.1.20:1900/desc.xml\r\nSERVER: Linux/3.10 UPnP/1.0 LGE WebOS TV LGE_DDENT-0003/1.0\r\nST: urn:lge-com:service:webos-second-screen:1\r\n\r\n";
        assert_eq!(parse_ssdp(lg).unwrap().ip, "192.168.1.20");
        let router = "HTTP/1.1 200 OK\r\nLOCATION: http://192.168.1.1:1900/desc.xml\r\nSERVER: Router/1.0\r\nST: upnp:rootdevice\r\n\r\n";
        assert!(parse_ssdp(router).is_none());
    }

    #[test]
    fn ssdp_parser_uses_source_ip_without_location() {
        let from = std::net::IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 7));
        let lg = "HTTP/1.1 200 OK\r\nSERVER: Linux/3.10 UPnP/1.0 LGE WebOS TV\r\nST: urn:lge-com:service:webos-second-screen:1\r\n\r\n";
        assert_eq!(parse_ssdp_from(lg, from).unwrap().ip, "10.0.0.7");
        let router = "HTTP/1.1 200 OK\r\nSERVER: Router/1.0\r\nST: upnp:rootdevice\r\n\r\n";
        assert!(parse_ssdp_from(router, from).is_none());
    }

    #[test]
    fn subnet_hosts_is_bounded_and_excludes_self() {
        let own = std::net::Ipv4Addr::new(192, 168, 1, 20);
        let hosts = subnet_hosts(own, 24);
        assert_eq!(hosts.len(), 253);
        assert!(!hosts.contains(&own));
        assert!(hosts.contains(&std::net::Ipv4Addr::new(192, 168, 1, 1)));
        assert!(hosts.contains(&std::net::Ipv4Addr::new(192, 168, 1, 254)));
        assert!(subnet_hosts(std::net::Ipv4Addr::new(10, 1, 2, 3), 8).len() <= 510);
    }

    #[test]
    fn worker_talks_to_mock_tv() {
        let (received, ok) = spawn_mock_tv();
        if !ok {
            eprintln!("port 3000 busy; skipping mock TV test");
            return;
        }
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<Cmd>();
        let (ev_tx, ev_rx) = std::sync::mpsc::channel::<Event>();
        thread::spawn(move || worker(cmd_rx, ev_tx, eframe::egui::Context::default()));

        cmd_tx.send(Cmd::Connect { ip: "127.0.0.1".into(), key: String::new() }).unwrap();

        let mut events: Vec<Event> = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(4);
        let mut registered = false;
        while Instant::now() < deadline && !registered {
            if let Ok(ev) = ev_rx.recv_timeout(Duration::from_millis(100)) {
                if let Event::Registered { key } = &ev {
                    assert_eq!(key, "KEY123");
                    registered = true;
                }
                events.push(ev);
            }
        }
        assert!(registered, "worker never registered: {:?}", events);

        // let the post-register requests and the pointer socket settle
        thread::sleep(Duration::from_millis(400));
        while let Ok(ev) = ev_rx.try_recv() {
            events.push(ev);
        }
        assert!(
            !received.lock().unwrap().iter().any(|m| m.contains("getChannelList")),
            "channel list must not be requested right after pairing: it can close the TV socket"
        );
        cmd_tx.send(Cmd::RequestChannels).unwrap();
        thread::sleep(Duration::from_millis(250));
        while let Ok(ev) = ev_rx.try_recv() {
            events.push(ev);
        }
        let has_apps = events.iter().any(|e| matches!(e, Event::Apps(a) if a.len() == 2 && a[0].title == "Film"));
        let has_channels = events.iter().any(|e| matches!(e, Event::Channels(c) if c.len() == 2 && c[0].number == "1"));
        let has_volume = events.iter().any(|e| matches!(e, Event::Volume { volume: 17, muted: false }));
        let has_channel = events.iter().any(|e| matches!(e, Event::Channel { name, number } if name == "Satu" && number == "1"));
        let has_info = events.iter().any(|e| matches!(e, Event::Info { name, model } if name == "TV Uji" && model == "OLED55"));
        assert!(has_apps, "apps missing: {:?}", events);
        assert!(has_channels, "channels missing: {:?}", events);
        assert!(has_volume, "volume missing: {:?}", events);
        assert!(has_channel, "channel missing: {:?}", events);
        assert!(has_info, "info missing: {:?}", events);

        cmd_tx.send(Cmd::Button("Up".into())).unwrap();
        cmd_tx.send(Cmd::Button("Enter".into())).unwrap();
        cmd_tx.send(Cmd::Button("7".into())).unwrap();
        cmd_tx.send(Cmd::Button("VolUp".into())).unwrap();
        cmd_tx.send(Cmd::Button("Mute".into())).unwrap();
        cmd_tx.send(Cmd::Button("PowerOff".into())).unwrap();
        cmd_tx.send(Cmd::InsertText("halo tv".into())).unwrap();
        cmd_tx.send(Cmd::EnterKey).unwrap();
        cmd_tx.send(Cmd::LaunchApp { id: "demo.film".into() }).unwrap();
        cmd_tx.send(Cmd::OpenChannel { id: "c2".into() }).unwrap();
        thread::sleep(Duration::from_millis(500));
        let mut later_events = Vec::new();
        while let Ok(ev) = ev_rx.try_recv() {
            later_events.push(format!("{:?}", ev));
        }
        let all = received.lock().unwrap().clone();
        let registers: Vec<Value> = all
            .iter()
            .filter_map(|m| serde_json::from_str::<Value>(m).ok())
            .filter(|v| v["type"] == "register")
            .collect();
        assert!(registers.len() >= 2, "expected signed attempt then unsigned retry: {:?}", registers);
        let last = registers.last().unwrap();
        assert!(last["payload"]["manifest"].get("signed").is_none(), "retry must be unsigned");
        let perms = last["payload"]["manifest"]["permissions"].as_array().expect("root permissions list");
        for need in ["CONTROL_MOUSE_AND_KEYBOARD", "CONTROL_INPUT_TEXT"] {
            assert!(
                perms.iter().any(|p| p.as_str() == Some(need)),
                "root permissions must include {}: {:?}",
                need,
                perms
            );
        }
        let joined = format!("{}\nEARLIER: {:?}\nEVENTS: {}", all.join("\n"), events, later_events.join(" | "));
        for needle in [
            "name:UP",
            "name:ENTER",
            "name:7",
            "ssap://audio/volumeUp",
            "ssap://audio/setMute",
            "\"mute\":true",
            "ssap://system/turnOff",
            "ssap://com.webos.service.ime/insertText",
            "\"text\":\"halo tv\"",
            "ssap://com.webos.service.ime/sendEnterKey",
            "ssap://system.launcher/launch",
            "\"id\":\"demo.film\"",
            "ssap://tv/openChannel",
            "\"channelId\":\"c2\"",
            "\"pairingType\":\"PROMPT\"",
        ] {
            assert!(joined.contains(needle), "mock TV never got {} in:\n{}", needle, joined);
        }
        let _ = cmd_tx.send(Cmd::Disconnect);
    }
}
