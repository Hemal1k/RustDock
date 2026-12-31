# Rust Dock – Privacy Policy

Last updated: 31 December 2026

Rust Dock is a replacement for the Windows taskbar. It has no account, no analytics, no telemetry and no ads. The
developer does not collect, receive or store any data about you. This policy covers both editions, from the Microsoft Store and
from GitHub.

## What stays on your PC

- **Settings and pins** are files on your PC. You can export and import them in the settings.
- **Notifications, calendar, media, open windows, network and Bluetooth devices** are read only to show them in the
  dock, the control center and the calendar. Appointments and unread mail of the classic Outlook are read from Outlook
  on your PC, when you choose it as the source.
- **Logs** are written only when you turn on Debug mode (Settings → About), stay on your PC and are kept for a week.

## Location

Windows asks whether Rust Dock may use your location only when you turn on the weather without entering a city, or when
you click to allow the list of Wi-Fi networks. For the weather the location is rounded to about 1 km and used for nothing else. Enter a city instead, turn the weather
off, or withdraw the permission at any time in Windows: Settings → Privacy & security → Location.

Windows also counts the list of Wi-Fi networks nearby as location, so the list needs the same permission. Rust Dock only shows the networks and does not work out your location from them.

## What is sent to other services

Rust Dock connects to the internet only for these:

| Service | When | What is sent |
|---|---|---|
| [Open-Meteo](https://open-meteo.com) | The weather is on (off by default) | The name of the city you entered, or the coordinates of the city or of your rounded location |
| [European Central Bank](https://www.ecb.europa.eu) | You convert a currency in the search | Nothing but the request for the daily exchange rates |
| Your internet calendar | You enter the address of an `.ics` calendar | The request to that address |
| [GitHub](https://github.com) | Only the edition from GitHub: looking for updates is on, or you check by hand | Nothing but the request for the latest release and its files |
| Web pages you pin | You drop a web address on the dock | The request for that page and its icon |

The Microsoft Store updates its own edition. Like any server, these also see your IP address. They have their own privacy policies.

## What Rust Dock does not do

- It does not send your notifications, appointments, files, searches or list of apps anywhere.
- It does not sell or transfer data, and does not use data for advertising.

## Changes and contact

Changes to this policy are published in this file, in the [Rust Dock repository](https://github.com/Hemal1k/RustDock).
Questions: [open an issue](https://github.com/Hemal1k/RustDock/issues).
