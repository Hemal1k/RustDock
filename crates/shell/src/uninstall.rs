//! "Uninstall" of an app in Start, like the Start menu of Windows: a Store app is
//! removed for this user (after a question), a classic program runs its own uninstaller (found in the Uninstall keys of
//! the registry by its folder or icon); a program without one opens Installed apps of Settings.

use windows::ApplicationModel::PackageSignatureKind;
use windows::Management::Deployment::PackageManager;
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR};

/// The package family of a Store app: `shell:AppsFolder\Family!App` → Family; None for other keys.
pub fn family(key: &str) -> Option<String> {
    let lower = key.to_lowercase();
    if !lower.starts_with(r"shell:appsfolder\") {
        return None;
    }
    let id = &key[key.rfind('\\')? + 1..];
    let bang = id.find('!')?;
    (bang > 0 && !id.starts_with('{')).then(|| id[..bang].to_string())
}

fn package(family: &str) -> Option<windows::ApplicationModel::Package> {
    let manager = PackageManager::new().ok()?;
    let found = manager
        .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family))
        .ok()?;
    found.First().ok()?.find(|_| true)
}

/// A Store app that Windows lets remove: not a part of the system, not a framework.
pub fn removable(key: &str) -> bool {
    let Some(p) = family(key).and_then(|f| package(&f)) else {
        return false;
    };
    let system = p
        .SignatureKind()
        .is_ok_and(|k| k == PackageSignatureKind::System);
    let framework = p.IsFramework().unwrap_or(true);
    !system && !framework
}

/// Removes the Store app for this user (waits for Windows: not on the thread of the windows; Windows shows no window).
pub fn remove(key: &str) -> bool {
    let Some(p) = family(key).and_then(|f| package(&f)) else {
        return false;
    };
    let Ok(full) = p.Id().and_then(|id| id.FullName()) else {
        return false;
    };
    let Ok(manager) = PackageManager::new() else {
        return false;
    };
    manager
        .RemovePackageAsync(&full)
        .and_then(|op| op.join())
        .is_ok()
}

/// `"C:\x\unins000.exe" /a`, `C:\x\uninstall.exe /a` or `MsiExec.exe /X{…}`: the program and its arguments.
pub fn split(command: &str) -> (String, String) {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"')
        && let Some(end) = rest.find('"')
    {
        return (rest[..end].to_string(), rest[end + 1..].trim().to_string());
    }
    if let Some(exe) = command.to_lowercase().find(".exe") {
        return (
            command[..exe + 4].to_string(),
            command[exe + 4..].trim().to_string(),
        );
    }
    match command.split_once(' ') {
        Some((file, args)) => (file.to_string(), args.to_string()),
        None => (command.to_string(), String::new()),
    }
}

/// A value of text of a key, None when it is not there.
fn text(key: HKEY, name: &str) -> Option<String> {
    let mut buffer = vec![0u16; 2048];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: the buffer passes its size in bytes.
    let r = unsafe {
        RegGetValueW(
            key,
            PCWSTR::null(),
            &HSTRING::from(name),
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    r.is_ok().then(|| {
        let len = (size as usize / 2).saturating_sub(1).min(buffer.len());
        String::from_utf16_lossy(&buffer[..len])
    })
}

fn number(key: HKEY, name: &str) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4;
    // SAFETY: a local value with its size.
    let r = unsafe {
        RegGetValueW(
            key,
            PCWSTR::null(),
            &HSTRING::from(name),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    r.is_ok().then_some(value)
}

/// A program Windows knows how to remove.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Installed {
    pub name: String,
    command: String,
    icon: String,
    folder: String,
}

fn clean(path: &str) -> String {
    let path = path.trim_matches(|c| c == '"' || c == ' ');
    path.trim_end_matches('\\').to_lowercase()
}

/// The name without what changes from version to version: "7-Zip 24.08 (x64)" = "7-zip".
fn plain(name: &str) -> String {
    let mut depth = 0;
    let outside = |c: &char| {
        depth += i32::from(*c == '(');
        let out = depth <= 0;
        depth -= i32::from(*c == ')');
        out
    };
    let name: String = name.chars().filter(outside).collect();
    let word = |w: &&str| {
        let number = w.trim_start_matches('v');
        let version =
            number.contains('.') && number.chars().all(|c| c == '.' || c.is_ascii_digit());
        !version && !matches!(*w, "x64" | "x86" | "64-bit" | "32-bit" | "-" | "version")
    };
    let lower = name.to_lowercase();
    lower
        .split_whitespace()
        .filter(word)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A folder of many programs (or a whole drive) says nothing about one of them.
fn shared(folder: &str) -> bool {
    const ALL: [&str; 11] = [
        "program files",
        "program files (x86)",
        "programs",
        "programdata",
        "common files",
        "windows",
        "system32",
        "appdata",
        "local",
        "roaming",
        "games",
    ];
    let parts: Vec<&str> = folder.split('\\').collect();
    parts.len() < 2
        || (parts[1] == "users" && parts.len() < 4)
        || parts.last().is_some_and(|l| ALL.contains(l))
}

/// The program an app belongs to: by its name, its icon and its folder. None when two fit the same: better no
/// uninstaller than the one of another program.
fn choose<'a>(all: &'a [Installed], name: &str, exe: &str) -> Option<&'a Installed> {
    let (exe, name) = (clean(exe), plain(name));
    let score = |p: &Installed| {
        let same_name = !name.is_empty() && plain(&p.name) == name;
        let same_icon = !exe.is_empty() && p.icon == exe;
        let holds = !shared(&p.folder) && exe.starts_with(&format!("{}\\", p.folder));
        // the deepest folder is the closest one
        let folder = if holds {
            100 + p.folder.len().min(260)
        } else {
            0
        };
        usize::from(same_name) * 1000 + usize::from(same_icon) * 500 + folder
    };
    let mut found: Vec<_> = all.iter().map(|p| (score(p), p)).collect();
    found.retain(|f| f.0 > 0);
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    match &found[..] {
        [] => None,
        [a, b, ..] if a.0 == b.0 && a.1.command != b.1.command => None,
        [a, ..] => Some(a.1),
    }
}

/// The uninstaller of an app by its name and its program ("" = not known).
pub fn find(name: &str, exe: &str) -> Option<Installed> {
    choose(&installed(), name, exe).cloned()
}

/// Everything the registry can uninstall.
fn installed() -> Vec<Installed> {
    let mut all = vec![];
    let roots = [
        (HKEY_CURRENT_USER, KEY_READ),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
    ];
    for (hive, access) in roots {
        let mut root = HKEY::default();
        let path = windows::core::w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall");
        // SAFETY: the key is closed below.
        if unsafe { RegOpenKeyExW(hive, path, None, access, &mut root) }.is_err() {
            continue;
        }
        for i in 0.. {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            // SAFETY: the buffer passes its length.
            let r = unsafe {
                RegEnumKeyExW(
                    root,
                    i,
                    Some(windows::core::PWSTR(name.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if r.is_err() {
                break;
            }
            let mut app = HKEY::default();
            // SAFETY: the name ends with 0 in the buffer; the key is closed below.
            if unsafe { RegOpenKeyExW(root, PCWSTR(name.as_ptr()), None, access, &mut app) }
                .is_err()
            {
                continue;
            }
            let command = text(app, "UninstallString").filter(|c| !c.trim().is_empty());
            if let Some(command) = command
                && number(app, "SystemComponent") != Some(1)
            {
                let get = |n: &str| text(app, n).unwrap_or_default();
                all.push(Installed {
                    name: get("DisplayName").trim().to_string(),
                    command,
                    icon: clean(get("DisplayIcon").split(',').next().unwrap_or_default()),
                    folder: clean(&get("InstallLocation")),
                });
            }
            // SAFETY: opened above.
            let _ = unsafe { RegCloseKey(app) };
        }
        // SAFETY: opened above.
        let _ = unsafe { RegCloseKey(root) };
    }
    all
}

/// The program and its arguments that remove it. Windows Installer often writes down `/I` (change it), `/X` removes it.
fn removal(command: &str) -> (String, String) {
    let (file, args) = split(command);
    let name = file.rsplit('\\').next().unwrap_or_default().to_lowercase();
    let change = args.get(..2).is_some_and(|a| a.eq_ignore_ascii_case("/i"));
    let product = args.get(2..).unwrap_or_default();
    if matches!(name.as_str(), "msiexec" | "msiexec.exe")
        && change
        && product.trim_start_matches([' ', '"']).starts_with('{')
    {
        return (file, format!("/X{product}"));
    }
    (file, args)
}

/// Runs the uninstaller of a classic program (its manifest asks for the administrator itself), or opens Installed apps
/// when none is found.
pub fn run_uninstaller(program: Option<&Installed>) {
    match program {
        Some(p) => {
            let (file, args) = removal(&p.command);
            crate::programs::open(&file, &args, false);
        }
        None => crate::programs::open("ms-settings:appsfeatures", "", false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(name: &str, icon: &str, folder: &str) -> Installed {
        Installed {
            name: name.into(),
            command: format!("{name}.exe"),
            icon: clean(icon),
            folder: clean(folder),
        }
    }

    #[test]
    fn the_right_program() {
        let all = [
            program("Messy tool", "", r"C:\Program Files"),
            program("7-Zip 24.08 (x64)", r"C:\Program Files\7-Zip\7zFM.exe", ""),
            program("Suite", "", r"C:\Program Files\Suite"),
            program("Suite Mail", "", r"C:\Program Files\Suite\Mail"),
            program("Twin A", "", r"D:\Twins"),
            program("Twin B", "", r"D:\Twins"),
        ];
        let find = |name: &str, exe: &str| choose(&all, name, exe).map(|p| p.name.as_str());
        assert_eq!(find("7-Zip", ""), Some("7-Zip 24.08 (x64)"));
        let exe = r"C:\Program Files\7-Zip\7zFM.exe";
        assert_eq!(find("7-Zip File Manager", exe), Some("7-Zip 24.08 (x64)"));
        // the folder of all programs belongs to none of them
        assert_eq!(find("Other", r"C:\Program Files\Other\other.exe"), None);
        assert_eq!(
            find("Mail", r"C:\Program Files\Suite\Mail\mail.exe"),
            Some("Suite Mail")
        );
        // two programs in one folder: only the name tells
        assert_eq!(find("Something", r"D:\Twins\some.exe"), None);
        assert_eq!(find("Twin B", r"D:\Twins\b.exe"), Some("Twin B"));
    }

    #[test]
    fn windows_installer() {
        let to = |c: &str| removal(c).1;
        assert_eq!(to("MsiExec.exe /I{12-34}"), "/X{12-34}");
        assert_eq!(to("MsiExec.exe /X{12-34}"), "/X{12-34}");
        assert_eq!(to(r#""C:\a\unins.exe" /i{1}"#), "/i{1}");
    }

    #[test]
    fn commands_of_uninstallers() {
        let s = |c: &str| split(c);
        assert_eq!(
            s(r#""C:\x\unins000.exe" /SILENT"#),
            (r"C:\x\unins000.exe".into(), "/SILENT".into())
        );
        assert_eq!(
            s(r"C:\x y\uninstall.exe /a"),
            (r"C:\x y\uninstall.exe".into(), "/a".into())
        );
        assert_eq!(
            s("MsiExec.exe /X{1234}"),
            ("MsiExec.exe".into(), "/X{1234}".into())
        );
        assert_eq!(s("rundll32 x,y"), ("rundll32".into(), "x,y".into()));
    }

    #[test]
    fn families_of_store_apps() {
        let key = r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
        assert_eq!(
            family(key).as_deref(),
            Some("Microsoft.WindowsCalculator_8wekyb3d8bbwe")
        );
        assert_eq!(
            family(r"shell:AppsFolder\{6D809377-6AF0-444B-8957-A3773F02200E}\x.exe"),
            None
        );
        assert_eq!(family(r"C:\x\app.exe"), None);
    }

    #[test]
    fn the_calculator_is_found_and_the_system_is_not_removable() {
        // only read: nothing is removed
        let key = r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel";
        assert!(!removable(key));
    }
}
