//! A notification of Windows under the app id of the dock (its name and icon come from the package, in the
//! edition of GitHub from the registry and the shortcut in Start): the
//! balloons of the icons of the notification area become notifications, so their message is not lost (asked
//! 2026-12-06: Rust Dock takes them and shows nothing).

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::{HSTRING, w};

pub const APP_ID: &str = logic::brand::APP_ID;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The XML of a notification with its title, text and the name of the app it comes for.
pub fn xml(title: &str, text: &str, app: &str) -> String {
    let attribution = if app.is_empty() {
        String::new()
    } else {
        format!("<text placement=\"attribution\">{}</text>", escape(app))
    };
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text>{attribution}</binding></visual></toast>",
        escape(title),
        escape(text)
    )
}

/// A notification of an appointment; `join`: the text of its button and the address it opens.
pub fn reminder(title: &str, text: &str, join: Option<(&str, &str)>) -> bool {
    show(APP_ID, &with_button(xml(title, text, ""), join)).is_ok()
}

fn with_button(xml: String, button: Option<(&str, &str)>) -> String {
    let Some((name, address)) = button else {
        return xml;
    };
    let actions = format!(
        "<actions><action content=\"{}\" activationType=\"protocol\" arguments=\"{}\"/></actions></toast>",
        escape(name),
        escape(address)
    );
    xml.replacen("</toast>", &actions, 1)
}

/// The programs the balloons shown as notifications came from, by their title (the newest last): their icon in the
/// list of the notifications instead of the icon of the dock (the user, 2026-12-10).
static SOURCES: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

pub fn remember(title: &str, program: &str) {
    if program.is_empty() {
        return;
    }
    if let Ok(mut all) = SOURCES.lock() {
        all.retain(|(t, _)| t != title);
        if all.len() >= 100 {
            all.remove(0);
        }
        all.push((title.to_string(), program.to_string()));
    }
}

/// The program a notification of the dock with this title came from.
pub fn source(title: &str) -> Option<String> {
    let all = SOURCES.lock().ok()?;
    all.iter()
        .rev()
        .find(|(t, _)| t == title)
        .map(|(_, p)| p.clone())
}

/// Shows a notification of Windows (on any thread). The balloon of a program Start knows comes under its app id, so with
/// its name and icon; else under the dock with the name of the app (`app`) below.
pub fn toast(title: &str, text: &str, app: &str, program: &str) -> bool {
    let own = (|| {
        // SAFETY: COM for the look into Start; "already initialized" (also in another mode) is fine.
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            )
        };
        let id = crate::catalog::app_id_of(program).filter(|_| !program.is_empty())?;
        show(&id, &xml(title, text, "")).ok()
    })();
    own.is_some() || toast_of_dock(title, text, app)
}

/// The name of the dock for its notifications outside a package, written once.
fn register() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        let key = HSTRING::from(format!(r"Software\Classes\AppUserModelId\{APP_ID}"));
        let name: Vec<u16> = logic::brand::NAME.encode_utf16().chain([0]).collect();
        // SAFETY: the value passes its size in bytes with the closing 0.
        let _ = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &key,
                w!("DisplayName"),
                REG_SZ.0,
                Some(name.as_ptr().cast()),
                (name.len() * 2) as u32,
            )
        };
    });
}

fn show(id: &str, xml: &str) -> windows::core::Result<()> {
    // SAFETY: WinRT for this thread; "already initialized" (also in another mode) is fine.
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    if logic::brand::GITHUB && id == APP_ID {
        register();
    }
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml))?;
    let note = ToastNotification::CreateToastNotification(&doc)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id))?.Show(&note)
}

/// A notification under the dock (a test build has no package, so Windows does not show its own).
fn toast_of_dock(title: &str, text: &str, app: &str) -> bool {
    show(APP_ID, &xml(title, text, app)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_xml_is_escaped() {
        let x = xml("A & B", "<done>", "app \"x\"");
        assert!(x.contains("<text>A &amp; B</text><text>&lt;done&gt;</text>"));
        assert!(x.contains("placement=\"attribution\">app &quot;x&quot;<"));
        assert!(!xml("a", "b", "").contains("attribution"));
        let x = with_button(
            xml("</toast>", "b", ""),
            Some(("Join", "https://zoom.us/?a=1&b=\"")),
        );
        assert!(x.ends_with("arguments=\"https://zoom.us/?a=1&amp;b=&quot;\"/></actions></toast>"));
        let doc = XmlDocument::new().unwrap();
        doc.LoadXml(&HSTRING::from(x)).unwrap();
    }
}
