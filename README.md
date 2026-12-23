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

## Notes

- Independent project, not affiliated with LG.
- Settings are stored in `%APPDATA%\SmartRemotePlus\config.json`.

## License

MIT
