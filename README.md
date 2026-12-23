# <img src="assets/RustDock.png" width="40" height="40" alt=""> Rust Dock

[![Microsoft Store](https://img.shields.io/badge/Microsoft%20Store-Rust%20Dock-0078D4)](https://apps.microsoft.com/detail/9PCBKVST3TQ8) [![License: MIT](https://img.shields.io/github/license/Hemal1k/RustDock)](LICENSE) ![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)

A modern replacement for the Windows taskbar. Your apps sit in a dock next to the notification area, status icons and the clock, and Rust Dock adds its own Start menu, control center, calendar and window manager. Written in Rust: one small, fast program, nothing else to install.

**[Get it from the Microsoft Store](https://apps.microsoft.com/detail/9PCBKVST3TQ8)** · [Report a problem](https://github.com/Hemal1k/RustDock/issues)

![Rust Dock](.github/screenshot.png)

## Download

<a href="https://apps.microsoft.com/detail/9PCBKVST3TQ8"><img src="https://get.microsoft.com/images/en-us%20dark.svg" width="200" alt="Get it from Microsoft"></a>

Rust Dock is free in the [Microsoft Store](https://apps.microsoft.com/detail/9PCBKVST3TQ8), for Windows 11 (x64). The Store
installs it and keeps it up to date. This repository holds the source code.

## Features

- **Dock** at any edge of the screen in place of the taskbar: pinned and running apps with window previews, magnification, the
  notification area, status icons (network, Bluetooth, volume, battery, keyboard language, microphone / camera / location in use,
  Windows Security, updates waiting), the clock, virtual desktops, system monitor, Recycle Bin, Downloads, Show desktop.
- **Top bar** (optional, like macOS) with the system menu, the active app and now playing.
- **Start menu** in three looks; search of apps, Windows settings, files, calculations and conversions; quick controls right in the results ("volume", "wifi", "power mode", "lock"…); quick search
  (Alt + Space); the Start button menu (Win + X).
- **Control center**: quick buttons, sound with a mixer of apps, brightness, battery and power mode, media (every app that plays, to switch between), Wi-Fi networks to connect to, Bluetooth devices – also adding new ones –, scheduled shutdown.
- **Calendar** with the notifications of Windows and the events of Outlook or an internet calendar.
- **Window manager**: zones, always on top, workspaces, rules for apps.
- **Pin to Rust Dock Start** in the context menu of files and folders, in the Windows 11 one and in the classic one.
- **Keyboard shortcuts** for every action; settings with search and export / import.
- **English and Czech** – follows the language of Windows, or set it in Settings → General.

Settings are in `%LocalAppData%\RustDock`.

## Network

Rust Dock connects to the internet only for these:

- **Weather** (off by default) – [Open-Meteo](https://open-meteo.com): the name of the city for the search, then its coordinates for the weather. Without a city it uses your location, rounded to about 1 km, when you allow it.
- **Currency conversion** – when you convert a currency in the search: the daily exchange rates of the European Central Bank (`ecb.europa.eu`), at most every 12 hours.
- **Internet calendar** – only the `.ics` address you enter.
- **Web pages pinned to the dock** – when you drop a web address on the dock: that page and its icon (`favicon.ico`), for the icon of the pin.

More in the [Privacy Policy](PRIVACY.md).

## Building

Needs [Rust](https://rustup.rs) (stable, MSVC target) on Windows.

```
cargo build --release
```

The exe is `build\release\RustDock.exe` (`.cargo\config.toml` sets the build folder and puts the C runtime inside the exe, so it
runs without the Visual C++ Redistributable). Stop a running dock first (`RustDock.exe --exit`) – only one runs at a time.
Such a build is a test build: it keeps its settings in `testdata\config` of the project and does not start at sign-in.

The package of the Store is made by `store\build.ps1` (needs the Windows SDK): it builds with `--features store` and packs the
exe, the menu extension and `store\AppxManifest.xml` into `store\out`. With `-Layout` it keeps the unpacked folder, which
`Add-AppxPackage -Register store\out\layout\AppxManifest.xml` installs for a trial (Developer Mode of Windows).

Command line: `--open start|search|control|calendar|settings[:page]`, `--exit`, `--measure` (start times and load into the log).
Logs are written only in debug mode (Settings → About): `%LocalAppData%\RustDock\Logs`, one file a day (a new part after 1 MB),
kept for a week.

The version is in `Cargo.toml`.

## Project

A Cargo workspace; the windows are plain Win32 windows on the compositor of Windows (`Windows.UI.Composition`), drawn with
Direct2D and DirectWrite.

| Crate | Contents |
|---|---|
| `crates\app` | The program: start-up, the dock, the top bar, Start, quick search, the control center, the calendar, the settings. |
| `crates\ui` | Windows without a frame, drawing, text, animations synced to the screen, menus and controls. |
| `crates\shell` | The taskbar side of the shell: tray icons and app windows, app bar, task list, zones. |
| `crates\system` | The state of the PC for the status icons: network, Bluetooth, sound, battery, media, notifications. |
| `crates\logic` | Logic without Windows: apps and search, calculations and conversions, texts in two languages. |
| `crates\config` | The settings files (`settings.json` and the others). |
| `crates\menu` | The items in the context menus of Explorer (a COM server in the package). |
| `store` | The package of the Microsoft Store: manifest, pictures, build script. |

`notices.ps1` writes `assets\ThirdPartyNotices.txt` (Settings → About → Licenses) from the crates in the exe.

Problems and ideas are welcome in [Issues](https://github.com/Hemal1k/RustDock/issues).

## License

[MIT](LICENSE). Parts of `crates\shell` follow [ManagedShell](https://github.com/cairoshell/ManagedShell) (Apache License 2.0,
see `assets\ManagedShell-LICENSE.txt`).
