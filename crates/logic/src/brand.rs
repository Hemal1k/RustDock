//! The names of the program: Rust Dock everywhere, in the test build too – it stays apart from the installed dock by the
//! folder of its exe and its test data (`testdata\config`), and the two never run at once (the same mutex lets only one
//! start).

/// The build that is released (`--features store`): the package of the Microsoft Store (`store/`). It uses the real data
/// folder; the Store updates it, its StartupTask starts it at sign-in, and "Pin to Rust Dock Start" of Explorer comes
/// from its menu extension (`crates/menu`).
pub const STORE: bool = cfg!(feature = "store");

/// The name in titles, logs and texts.
pub const NAME: &str = "Rust Dock";

/// The mutex of the running dock, also of the installed one: one dock at a time.
pub const MUTEX: &str = "RustDock_SingleInstance";

/// The app id of its notifications.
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
