# Rust Dock – Privacy Policy

Last updated: 22 December 2026

Rust Dock is a replacement for the Windows taskbar. It has no account, no analytics, no telemetry and no ads. The
developer does not collect, receive or store any data about you.

## What stays on your PC

- **Settings and pins** are files on your PC. You can export and import them in the settings.
- **Notifications, calendar, media, open windows, network and Bluetooth devices** are read only to show them in the
  dock, the control center and the calendar. Appointments and unread mail of the classic Outlook are read from Outlook
  on your PC, when you choose it as the source.
- **Logs** are written only when you turn on Debug mode (Settings → About), stay on your PC and are kept for a week.

## Location

This applies to the Microsoft Store version. Windows asks whether Rust Dock may use your location only when you turn on the weather without entering a city. When you
allow it, the location is rounded to about 1 km and used only for the weather. Enter a city instead, turn the weather
off, or withdraw the permission at any time in Windows: Settings → Privacy & security → Location.

## What is sent to other services

Rust Dock connects to the internet only for these:

| Service | When | What is sent |
|---|---|---|
| [Open-Meteo](https://open-meteo.com) | The weather is on (off by default), or light and dark mode follow the sun of a city | The name of the city you entered, or the coordinates of the city or of your rounded location |
| [European Central Bank](https://www.ecb.europa.eu) | You convert a currency in the search | Nothing but the request for the daily exchange rates |
| Your internet calendar | You enter the address of an `.ics` calendar | The request to that address |
| Web pages you pin | You drop a web address on the dock | The request for that page and its icon |
| GitHub (`api.github.com`, `github.com`) | Only the version downloaded from GitHub: looking for updates is on (on by default) or you click Check now. The Microsoft Store version is updated by the Store | The request for the latest release and its installer |

Like any server, these also see your IP address. They have their own privacy policies.

## What Rust Dock does not do

- It does not send your notifications, appointments, files, searches or list of apps anywhere.
- It does not sell or transfer data, and does not use data for advertising.

## Changes and contact

Changes to this policy are published in this file, in the [Rust Dock repository](https://github.com/Hemal1k/RustDock).
Questions: [open an issue](https://github.com/Hemal1k/RustDock/issues).
