//! New versions of the edition of GitHub, from the releases of the project: looked for a moment after the start and then
//! every 12 hours. A newer one shows among the status icons; an installed dock downloads its installer, checks it against
//! `SHA256SUMS.txt` of the same release and runs it quietly (the dock ends, the installer starts it again), a portable one
//! opens the page of the release. The Store updates its own edition.

use logic::brand::GITHUB;

pub const REPO: &str = "Hemal1k/RustDock";
const SETUP_ASSET: &str = "RustDock-Setup.exe";
const SUMS_ASSET: &str = "SHA256SUMS.txt";

/// A release: its version, its name, its page, its installer and the checksums of its files.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: [u32; 3],
    pub name: String,
    pub page: String,
    pub setup: Option<String>,
    pub sums: Option<String>,
}

impl Release {
    /// "2.0.1".
    pub fn version_text(&self) -> String {
        let [a, b, c] = self.version;
        format!("{a}.{b}.{c}")
    }
}

/// "v2.3.2" or "2.3" → [2, 3, 2] / [2, 3, 0].
pub fn parse_version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.trim().trim_start_matches(['v', 'V']).split('.');
    let mut v = [0u32; 3];
    for (n, slot) in v.iter_mut().enumerate() {
        match parts.next() {
            Some(p) => *slot = p.parse().ok()?,
            None if n >= 2 => {}
            None => return None,
        }
    }
    Some(v)
}

/// The version of this program.
pub fn current() -> [u32; 3] {
    parse_version(env!("CARGO_PKG_VERSION")).unwrap_or_default()
}

/// A download of the releases of this project only (`https://github.com/Hemal1k/RustDock/releases/download/…`); anything
/// else is none – the update then opens the page of the release instead.
pub fn own_download(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_once('/')?;
    let own = format!("{REPO}/releases/download/").to_lowercase();
    (host.eq_ignore_ascii_case("github.com") && path.to_lowercase().starts_with(&own))
        .then(|| url.to_string())
}

/// The answer of `releases/latest`.
pub fn parse(json: &str) -> Option<Release> {
    let root: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = root.get("tag_name")?.as_str()?;
    let version = parse_version(tag)?;
    let (mut setup, mut sums) = (None, None);
    for a in root
        .get("assets")
        .and_then(|a| a.as_array())
        .into_iter()
        .flatten()
    {
        let name = a.get("name").and_then(|n| n.as_str()).unwrap_or_default();
        let url = a
            .get("browser_download_url")
            .and_then(|u| u.as_str())
            .unwrap_or_default();
        if name.eq_ignore_ascii_case(SETUP_ASSET) {
            setup = own_download(url);
        } else if name.eq_ignore_ascii_case(SUMS_ASSET) {
            sums = own_download(url);
        }
    }
    Some(Release {
        version,
        name: root
            .get("name")
            .and_then(|n| n.as_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(tag)
            .to_string(),
        page: root.get("html_url")?.as_str()?.to_string(),
        setup,
        sums,
    })
}

/// Asks GitHub for the latest release; none on an error (no internet …) and in the test version. Waits: not on the
/// thread of the windows.
pub fn check() -> Option<Release> {
    if !GITHUB {
        return None;
    }
    let address = format!("https://api.github.com/repos/{REPO}/releases/latest");
    match system::web::get_github(&address) {
        Ok(json) => parse(&json),
        Err(e) => {
            crate::diag::error("Update check", &e.to_string());
            None
        }
    }
}

/// Its installer and checksums are attached: the workflow adds them a few minutes after the release is published.
pub fn complete(release: &Release) -> bool {
    release.setup.is_some() && release.sums.is_some()
}

/// Newer than this program and not skipped by the user (a skipped one counts when asked by the button). An installed
/// dock waits until the release is complete: offered earlier, the update could only open the page of the release.
pub fn offered(release: &Release, skipped: &str, quiet: bool) -> bool {
    release.version > current()
        && !(quiet && skipped == release.version_text())
        && (complete(release) || installed_for().is_none())
}

/// Newer, but its files are not attached yet: worth asking again soon.
pub fn coming(release: &Release) -> bool {
    release.version > current() && !complete(release) && installed_for().is_some()
}

/// The time between the automatic checks: the first comes 30 s after the start.
pub const EVERY: std::time::Duration = std::time::Duration::from_secs(12 * 3600);

/// "/CURRENTUSER" when the installer put this dock among the programs of the user, "/ALLUSERS" when into Program Files
/// for all users; none for the zip / portable one.
pub fn installed_for() -> Option<&'static str> {
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6464KEY,
        RegGetValueW,
    };
    use windows::core::HSTRING;
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RustDock_is1";
    let here = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let same = |root: HKEY| {
        let mut buffer = [0u16; 1024];
        let mut size = (buffer.len() * 2) as u32;
        // SAFETY: the buffer passes its size in bytes.
        let read = unsafe {
            RegGetValueW(
                root,
                &HSTRING::from(KEY),
                &HSTRING::from("InstallLocation"),
                RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
                None,
                Some(buffer.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        let units = (size as usize / 2).saturating_sub(1).min(buffer.len());
        let place = String::from_utf16_lossy(&buffer[..units]);
        read.is_ok()
            && place
                .trim_end_matches('\\')
                .eq_ignore_ascii_case(&here.to_string_lossy())
    };
    if same(HKEY_CURRENT_USER) {
        Some("/CURRENTUSER")
    } else if same(HKEY_LOCAL_MACHINE) {
        Some("/ALLUSERS")
    } else {
        None
    }
}

/// The checksum of the installer in `SHA256SUMS.txt` ("<hex>  RustDock-Setup.exe" or with "*").
pub fn wanted_sum(sums: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let (hash, name) = (parts.next()?, parts.next()?);
        name.trim_start_matches('*')
            .eq_ignore_ascii_case(SETUP_ASSET)
            .then(|| hash.to_lowercase())
    })
}

/// Installed: downloads the installer, checks it and runs it quietly; true when it runs (the dock ends then). Otherwise
/// (portable, or anything failed) the page of the release opens, but only when the user asked: an automatic update
/// never opens the browser. Waits: not on the thread of the windows.
pub fn install(release: &Release, busy: &dyn Fn(String), by_user: bool) -> bool {
    let page = || {
        if by_user {
            shell::programs::open(&release.page, "", false);
        }
    };
    let (Some(mode), Some(setup), Some(sums)) = (installed_for(), &release.setup, &release.sums)
    else {
        page();
        return false;
    };
    let v = release.version_text();
    let fail = |what: &str| {
        crate::diag::error("Update install", what);
        busy(String::new());
        page();
        false
    };
    busy(logic::text::t1("Downloading Rust Dock {0}…", &v));
    let Ok(bytes) = system::web::get_bytes(setup) else {
        return fail("download");
    };
    busy(logic::text::t1("Installing Rust Dock {0}…", &v));
    let want = system::web::get_text(sums)
        .ok()
        .and_then(|s| wanted_sum(&s));
    let have = system::web::sha256_hex(&bytes).ok();
    if want.is_none() || want != have {
        return fail("the checksum does not match");
    }
    // a folder of its own, deleted at the next start (the installer cannot delete itself)
    let folder = std::env::temp_dir().join(format!(
        "RustDock-update-{}-{}",
        std::process::id(),
        crate::clock::now().wMilliseconds
    ));
    let file = folder.join(SETUP_ASSET);
    if std::fs::create_dir_all(&folder).is_err() || std::fs::write(&file, &bytes).is_err() {
        return fail("the installer could not be written");
    }
    // the file once more just before it runs: nothing changed it in between
    let again = std::fs::read(&file)
        .ok()
        .and_then(|b| system::web::sha256_hex(&b).ok());
    if again != want {
        let _ = std::fs::remove_file(&file);
        return fail("the installer changed");
    }
    // quietly, without its window; for all users the installer asks for administrator rights itself. Waits until it
    // really runs: the dock ends right after this, and a start through the shell on another thread would stay suspended
    let started = std::process::Command::new(&file)
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/UPDATE",
            mode,
        ])
        .spawn();
    match started {
        Ok(_) => true,
        Err(e) => fail(&format!("the installer did not start: {e}")),
    }
}

/// The folders of earlier updates in the temporary folder: removed at the next start.
pub fn delete_old_downloads() {
    let Ok(dirs) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for d in dirs.flatten() {
        if d.file_name()
            .to_string_lossy()
            .starts_with("RustDock-update-")
        {
            let _ = std::fs::remove_dir_all(d.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_releases() {
        assert_eq!(parse_version("v2.3.2"), Some([2, 3, 2]));
        assert_eq!(parse_version("2.0"), Some([2, 0, 0]));
        assert_eq!(parse_version("x"), None);
        let json = r#"{"tag_name":"v9.1.0","name":"Rust Dock 9.1","html_url":"https://github.com/Hemal1k/RustDock/releases/tag/v9.1.0",
            "assets":[{"name":"RustDock-Setup.exe","browser_download_url":"https://github.com/Hemal1k/RustDock/releases/download/v9.1.0/RustDock-Setup.exe"},
                      {"name":"SHA256SUMS.txt","browser_download_url":"https://evil.example/SHA256SUMS.txt"}]}"#;
        let r = parse(json).unwrap();
        assert_eq!(r.version, [9, 1, 0]);
        assert_eq!(r.name, "Rust Dock 9.1");
        assert!(r.setup.is_some());
        // only downloads of the own releases
        assert_eq!(r.sums, None);
        // without its checksums the release is not complete (a test build is not installed: still offered)
        assert!(!complete(&r));
        assert!(offered(&r, "", true));
        assert!(!offered(&r, "9.1.0", true));
        assert!(offered(&r, "9.1.0", false));
    }

    #[test]
    fn the_checksum_of_the_installer() {
        let sums = "abc  RustDock.zip\nDEF0 *RustDock-Setup.exe\n";
        assert_eq!(wanted_sum(sums).as_deref(), Some("def0"));
        assert_eq!(wanted_sum("abc other.exe"), None);
    }
}
