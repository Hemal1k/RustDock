//! The start at sign-in and "Pin to Start" in Explorer, under the names
//! of Rust Dock. Only the production build writes them: a test build would take them away from the installed dock, so
//! there everything here does nothing.

use logic::brand::PRODUCTION;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD,
    RRF_RT_REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::HSTRING;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const VALUE_NAME: &str = "Rust Dock";
const APPROVED_FOLDER: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";
const LINK: &str = "RustDock.lnk";
pub const STARTUP_ARG: &str = "--startup";

// ───────────────────────── the registry of the user ─────────────────────────

fn read_text(key: &str, name: &str) -> Option<String> {
    let mut buffer = [0u16; 1024];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: the buffer passes its size in bytes.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    read.is_ok().then(|| {
        let units = (size as usize / 2).saturating_sub(1);
        String::from_utf16_lossy(&buffer[..units.min(buffer.len())])
    })
}

fn read_dword(key: &str, name: &str) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4u32;
    // SAFETY: a value of 4 bytes.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    read.is_ok().then_some(value)
}

fn first_byte(key: &str, name: &str) -> Option<u8> {
    let mut buffer = [0u8; 64];
    let mut size = buffer.len() as u32;
    // SAFETY: the buffer passes its size.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_BINARY,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    (read.is_ok() && size > 0).then_some(buffer[0])
}

fn write(key: &str, name: &str, kind: REG_VALUE_TYPE, bytes: &[u8]) {
    // SAFETY: the bytes pass their size.
    let written = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            kind.0,
            Some(bytes.as_ptr().cast()),
            bytes.len() as u32,
        )
    };
    if written.is_err() {
        crate::diag::error("Autostart", &format!("{key}\\{name}: {written:?}"));
    }
}

fn write_text(key: &str, name: &str, text: &str) {
    let bytes: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    write(key, name, REG_SZ, &bytes);
}

fn delete_value(key: &str, name: &str) {
    // SAFETY: plain calls with live texts.
    let _ =
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) };
}

fn delete_tree(key: &str) {
    let root: HKEY = HKEY_CURRENT_USER;
    // SAFETY: a plain call with a live text.
    let _ = unsafe { RegDeleteTreeW(root, &HSTRING::from(key)) };
}

// ───────────────────────── the start at sign-in ─────────────────────────

fn exe() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What was chosen in the installer (Updates: look for them, install them): it writes it to HKCU\Software\RustDock
/// instead of starting the app; taken into the settings once and removed. True when
/// something was taken.
pub fn take_setup_choice(check: &mut bool, install: &mut bool) -> bool {
    if !PRODUCTION {
        return false;
    }
    const KEY: &str = r"Software\RustDock";
    let mut took = false;
    if let Some(v) = read_dword(KEY, "SetupCheckUpdates") {
        *check = v != 0;
        took = true;
    }
    if let Some(v) = read_dword(KEY, "SetupInstallUpdates") {
        *install = v != 0;
        took = true;
    }
    delete_value(KEY, "SetupCheckUpdates");
    delete_value(KEY, "SetupInstallUpdates");
    took
}

/// Switched off in Task Manager → Startup apps: Windows keeps the Run value and marks it (the first byte odd = off).
pub fn disabled_by_user() -> bool {
    first_byte(APPROVED_KEY, VALUE_NAME).is_some_and(|b| b & 1 == 1)
}

/// The Run value: the program and `--startup`, as Steam writes `"steam.exe" -silent`.
fn command(exe: &str) -> String {
    format!("\"{exe}\" {STARTUP_ARG}")
}

/// On: the Run value is there and the start is not switched off in Task Manager.
pub fn is_on() -> bool {
    PRODUCTION && !disabled_by_user() && read_text(RUN_KEY, VALUE_NAME).is_some()
}

/// The start at sign-in is the Run value of the user (HKCU\...\Run), as Steam and most apps do it; written only when
/// it differs. Versions 2.2.0–3.0.0 used a shortcut in the folder Startup instead (the user went back to the Run value,
/// 2026-12-21); no task at sign-in and no change of the delay of the startup apps any more.
fn write_run(exe: &str) {
    let command = command(exe);
    if read_text(RUN_KEY, VALUE_NAME).as_deref() != Some(command.as_str()) {
        write_text(RUN_KEY, VALUE_NAME, &command);
    }
}

/// The shortcut in the folder Startup of versions 2.2.0–3.0.0.
fn link_path() -> Option<std::path::PathBuf> {
    shell::catalog::startup_folder().map(|f| f.join(LINK))
}

/// Takes the shortcut of 2.2.0–3.0.0 away; true when it was there and not switched off in Task Manager.
fn remove_link() -> bool {
    let Some(link) = link_path().filter(|l| l.exists()) else {
        delete_value(APPROVED_FOLDER, LINK);
        return false;
    };
    let off = first_byte(APPROVED_FOLDER, LINK).is_some_and(|b| b & 1 == 1);
    let _ = std::fs::remove_file(link);
    delete_value(APPROVED_FOLDER, LINK);
    !off
}

/// Switched on or off in the settings (or by the installer).
pub fn set(on: bool) {
    if !PRODUCTION {
        return;
    }
    // switched here: a switch-off of Task Manager is gone too
    delete_value(APPROVED_KEY, VALUE_NAME);
    remove_link();
    if on {
        write_run(&exe());
    } else {
        delete_value(RUN_KEY, VALUE_NAME);
    }
}

/// At every start: the shortcut of 2.2.0–3.0.0 becomes the Run value (switched off in Task Manager stays off), and the
/// Run value points to this program.
pub fn take_over() {
    if !PRODUCTION {
        return;
    }
    let exe = exe();
    if link_path().is_some_and(|l| l.exists()) {
        if remove_link() {
            write_run(&exe);
        }
        return;
    }
    if read_text(RUN_KEY, VALUE_NAME).is_some() {
        write_run(&exe);
    }
}

// ───────────────────────── "Pin to Start" of Explorer ─────────────────────────

const VERB: &str = "RustDock.PinToStart";
const CLASSES: [&str; 2] = [
    r"Software\Classes\*\shell\",
    r"Software\Classes\Directory\shell\",
];

/// Adds (with the path of this program) or removes the item "Pin to Start" in the menu of files and folders; it takes
/// the place of the one of Windows (which pins to the Start of Windows).
pub fn explorer_verb(on: bool) {
    if !PRODUCTION {
        return;
    }
    const BLOCKED: &str = r"Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
    const PIN_TO_START: &str = "{470C0EBD-5D73-4d58-9CED-E91E22E23282}";
    if on {
        write_text(BLOCKED, PIN_TO_START, "Rust Dock");
    } else {
        delete_value(BLOCKED, PIN_TO_START);
    }
    let exe = exe();
    // written only when something differs: not at every start
    let command = format!("\"{exe}\" --pin-start \"%1\"");
    let same = |class: &str| {
        read_text(&format!(r"{class}{VERB}\command"), "").as_deref() == Some(command.as_str())
    };
    if on && read_text(BLOCKED, PIN_TO_START).is_some() && CLASSES.iter().all(|c| same(c)) {
        return;
    }
    if !on && read_text(BLOCKED, PIN_TO_START).is_none() && !CLASSES.iter().any(|c| same(c)) {
        let left = CLASSES
            .iter()
            .any(|c| read_text(&format!("{c}{VERB}"), "MUIVerb").is_some());
        if !left {
            return;
        }
    }
    for class in CLASSES {
        let key = format!("{class}{VERB}");
        if !on {
            delete_tree(&key);
            continue;
        }
        write_text(&key, "MUIVerb", logic::text::t("Pin to Start"));
        write_text(&key, "Icon", &format!("\"{exe}\""));
        write_text(&format!(r"{key}\command"), "", &command);
    }
}
