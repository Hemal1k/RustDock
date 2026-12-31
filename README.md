# <img src="assets/RustDock.png" width="40" height="40" alt=""> Rust Dock

[![Microsoft Store](https://img.shields.io/badge/Microsoft%20Store-Rust%20Dock-0078D4)](https://apps.microsoft.com/detail/9PCBKVST3TQ8) [![GitHub release](https://img.shields.io/github/v/release/Hemal1k/RustDock)](https://github.com/Hemal1k/RustDock/releases/latest) [![License: MIT](https://img.shields.io/github/license/Hemal1k/RustDock)](LICENSE) ![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)

A modern replacement for the Windows taskbar. Your apps sit in a dock next to the notification area, status icons and the clock, and Rust Dock adds its own Start menu, control center, calendar and window manager. Written in Rust: one small, fast program, nothing else to install.

**[Get it from the Microsoft Store](https://apps.microsoft.com/detail/9PCBKVST3TQ8)** · **[Download from GitHub](https://github.com/Hemal1k/RustDock/releases/latest)** · [Report a problem](https://github.com/Hemal1k/RustDock/issues)

![Rust Dock](.github/screenshot.png)

## Download

<a href="https://apps.microsoft.com/detail/9PCBKVST3TQ8"><img src="https://get.microsoft.com/images/en-us%20dark.svg" width="200" alt="Get it from Microsoft"></a>

Rust Dock is free, for Windows 11, and comes in two editions made from the same source code. A new version comes out in both
under the same number; the Store offers it once Microsoft has checked it, so it can take a few days longer there.

| | [Microsoft Store](https://apps.microsoft.com/detail/9PCBKVST3TQ8) | [GitHub](https://github.com/Hemal1k/RustDock/releases/latest) |
|---|---|---|
| Updates | by the Store | by itself: it looks for a new version and installs it when you say so, or on its own |
| Night light and the light / dark mode of Windows | opens the settings of Windows | switches them itself, the light and dark mode also by the time or the sun |
| "Pin to Rust Dock Start" in Explorer | the Windows 11 menu and the classic one | the classic menu |
| Signed | by Microsoft | no |
| PC | x64 | x64 and ARM64 |

**Files on GitHub**

| File | For |
|---|---|
| `RustDock-Setup.exe` | The installer: just for you (no administrator) or for all users, x64 or ARM64. |
| `RustDock-Portable.exe` | Just the program for x64; run it from any folder. It tells you about a new version, you download it yourself. |
| `RustDock-Portable-arm64.exe` | The same for Windows on ARM. |

These files are not code-signed, so Windows SmartScreen may warn the first time (More info → Run anyway). `SHA256SUMS.txt` is
there to check them.

Only one Rust Dock runs at a time, so keep one edition. To move to the other one, export the settings (the menu at the bottom left
of the settings), import them there and uninstall the first one.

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
- **Pin to Rust Dock Start** in the context menu of files and folders.
- **Keyboard shortcuts** for every action; settings with search and export / import.
- **English and Czech** – follows the language of Windows, or set it in Settings → General.

Settings are in `%LocalAppData%\RustDock`.

## Network

Rust Dock connects to the internet only for these:

- **Updates** (only the edition from GitHub) – the GitHub API (`api.github.com`) for a newer release, after the start and every 12 hours while looking for updates is on, and GitHub for the download. The Store updates its own edition.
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
Such a build is a test build: it keeps its settings in `testdata\config` of the project, does not start at sign-in and does not
look for updates.

The downloads of a release are made by `release.ps1` (needs [Inno Setup 6](https://jrsoftware.org/isdl.php), for ARM64 also the
MSVC ARM64 build tools): it builds with `--features app/github` and writes the installer and the portable programs to
`build\dist`. The workflow `.github\workflows\release.yml` runs the same script for a published release and attaches the files.

The package of the Store is made by `store\build.ps1` (needs the Windows SDK): it builds with the feature `store` and packs the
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
| `crates\menu` | The items in the context menus of Explorer (a COM server in the package of the Store). |
| `installer` | The installer of the edition from GitHub (Inno Setup) and its pictures. |
| `store` | The package of the Microsoft Store: manifest, pictures, build script. |

`notices.ps1` writes `assets\ThirdPartyNotices.txt` (Settings → About → Licenses) from the crates in the exe.

Problems and ideas are welcome in [Issues](https://github.com/Hemal1k/RustDock/issues).

## License

[MIT](LICENSE). Parts of `crates\shell` follow [ManagedShell](https://github.com/cairoshell/ManagedShell) (Apache License 2.0,
see `assets\ManagedShell-LICENSE.txt`).
