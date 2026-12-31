//! The names of the program: Rust Dock everywhere, in the test build too – it stays apart from the installed dock by the
//! folder of its exe and its test data (`testdata\config`), and the two never run at once (the same mutex lets only one
//! start).

/// The edition of the Microsoft Store (`--features store`, see `store/`). The Store updates it, its StartupTask starts it
/// at sign-in, and "Pin to Rust Dock Start" of Explorer comes from its menu extension (`crates/menu`). It leaves out what
/// a package may not do: switching Night light and the light and dark mode of Windows.
pub const STORE: bool = cfg!(feature = "store");

/// The edition of GitHub (`--features github`, see `installer/`): it updates itself from the releases of the project, and
/// starts at sign-in through the Run value of the user.
pub const GITHUB: bool = cfg!(feature = "github");

#[cfg(all(feature = "store", feature = "github"))]
compile_error!("one edition at a time: store or github");

/// A released build of either edition: it uses the real data folder, which the two share, and always takes the place of
/// the taskbar.
pub const RELEASED: bool = STORE || GITHUB;

/// The version as the user sees it, with the edition.
pub fn version(number: &str) -> String {
    let edition = match (STORE, GITHUB) {
        (true, _) => "Microsoft Store",
        (_, true) => "GitHub",
        _ => "test",
    };
    format!("{number} ({edition})")
}

/// The name in titles, logs and texts.
pub const NAME: &str = "Rust Dock";

/// The mutex of the running dock, also of the installed one: one dock at a time.
pub const MUTEX: &str = "RustDock_SingleInstance";

/// The app id of its notifications; the shortcut of the installer in Start carries it too.
pub const APP_ID: &str = if STORE {
    // the package family name of store/AppxManifest.xml and its application
    "Hemalik.RustDock_wxh6dje7d7y2w!RustDock"
} else {
    "RustDock"
};

/// The name of the program file.
pub const EXE: &str = "RustDock.exe";

/// Its own name with something after it ("Rust Dock settings", "Rust Dock top bar").
pub fn named(what: &str) -> String {
    format!("{NAME} {what}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names() {
        assert_eq!(NAME, "Rust Dock");
        assert_eq!(named("top bar"), "Rust Dock top bar");
    }
}
