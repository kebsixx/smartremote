# SmartRemote

A native Windows remote control for LG webOS TVs, built with Rust and egui. Bilingual UI (Indonesian / English), light on resources, and no account or cloud service in the middle: it talks to the TV directly over your local network.

![Overview](docs/en-overview.png)

## Features

- **Full remote**: directional pad, OK, back/home, volume, channel, media keys, number pad
- **Pairing & saved TVs**: discover TVs via SSDP or enter an IP, approve once on the TV, and reconnect later with the saved client key
- **App launcher**: browse the apps installed on the TV and pin favorites to the Overview
- **Text input**: type on your keyboard and send the text to the active field on the TV
- **Pointer mode**: move the TV cursor and scroll from a trackpad-style surface
- **Macros**: chain buttons into one sequence and run it with a single press
- **Wake-on-LAN**: power the TV on from standby using its MAC address
- **Compact Mode**: a slim single-column remote for a small window, toggled from the top bar
- **In-app updates**: checks GitHub Releases, then downloads and installs the new build in place
- **What's new**: changelog dialog after an update, and from the About card
- **Five themes**: Graphite, Ocean, Paper, Dusk, Pastel (Grafit, Samudra, Kertas, Senja, Pastel in Indonesian)
- **Demo mode**: try everything without a TV, using sample data

| Settings | TV info |
| --- | --- |
| ![Settings](docs/en-settings.png) | ![TV info](docs/en-tv.png) |

The interface is available in Indonesian and English:

| Indonesian | English |
| --- | --- |
| ![Indonesian overview](docs/id-overview.png) | ![English overview](docs/en-overview.png) |

## Install

Build the installer or the executable yourself (see below) and run it. The installer copies the app to `%LOCALAPPDATA%\SmartRemotePlus` and adds Start Menu shortcuts.

## Build

Prerequisites: Rust with the MSVC toolchain, and the Windows SDK (`rc.exe`) for the app icon.

```sh
cargo build --release
```

The executable is written to `target\release\smartremote-plus.exe`.

Optional single-file installer:

```sh
cargo build --release
copy target\release\smartremote-plus.exe installer\app.exe
cd installer
csc /target:winexe /win32icon:..\assets\icon.ico /out:SmartRemotePlus-Setup.exe /resource:app.exe /r:System.Windows.Forms.dll installer.cs
```

## How it works

The app speaks the LG webOS second-screen protocol over WebSocket (port 3000, or 3001 over TLS). Commands are queued on a worker thread; the UI only renders state.

- `src/tv.rs`: discovery (SSDP), pairing, WebSocket session, commands and events
- `src/app.rs`: application state, Overview screen
- `src/panels.rs`: Apps, Macros, TV info and Settings
- `src/theme.rs`: palettes, fonts, custom widgets
- `src/i18n.rs`: Indonesian/English strings
- `src/update.rs`: update check against GitHub Releases

## Android

Same Rust/egui app compiled to an APK (arm64) plus an Infrared tab: the phone's
IR blaster (`ConsumerIrManager`) sends plain LG NEC codes — no pairing, no
feedback from the TV. WiFi mode keeps the full webOS protocol. On a phone the
app starts in compact (single-column) layout; the WiFi|Infrared toggle switches
transport. A thumb bar pinned at the bottom (Vol− / Back / OK / Home / Vol+,
transport-aware) keeps the most-used keys in thumb reach; power stays in the
top header, out of accidental reach. Tabs (Apps/Macro/TV info/Settings) are reachable from the normal
layout toggle; Infrared is also its own tab in that layout.

Build (needs Android SDK + NDK; set `ANDROID_HOME` and `NDK_HOME`):

```sh
cargo install cargo-apk --locked
cargo apk build --lib --target aarch64-linux-android
# -> target/debug/apk/SmartRemotePlus-android.apk (debug-signed, sideload install)
```

Package id `com.smartremote.plus`, permissions in `[package.metadata.android]`
(Cargo.toml). Updates: signing key must stay the same, then the new APK simply
installs over the old one with data preserved; the in-app updater on Android
downloads the APK from GitHub Releases and opens the system installer with it
via MediaStore (one system confirmation tap remains, per Android rules).

- `src/android_bridge.rs`: JNI bridge (IR transmit/probe, files dir, multicast lock, in-app APK install, browser intent)
- `src/ir.rs`: Infrared panel + LG NEC code table
- `src/tls.rs`: shared TLS (native-tls desktop, rustls on Android)

## Notes

- Independent project, not affiliated with LG.
- Settings are stored in `%APPDATA%\SmartRemotePlus\config.json` (Windows), or
  the app's internal files dir on Android.

## License

MIT
