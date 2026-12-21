//! The names of the program: Rust Dock everywhere, in the test build too – it stays apart from the installed dock by the
//! folder of its exe and its test data (`testdata\config`), and the two never run at once (the same mutex lets only one
//! start). With the feature `production` the program also takes what Rust Dock keeps outside itself: its data folder, the
//! start at sign-in, the verb of Explorer and the updates.

/// The build that is released (`cargo build --features production`).
pub const PRODUCTION: bool = cfg!(feature = "production");

/// The name in titles, logs and texts.
pub const NAME: &str = "Rust Dock";

/// The mutex of the running dock, also of the installed one: one dock at a time.
pub const MUTEX: &str = "RustDock_SingleInstance";

/// The app id of its notifications.
pub const APP_ID: &str = "RustDock";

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
