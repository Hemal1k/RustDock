//! The files of the dock, in the formats of Rust Dock.

mod json;
mod pins;
mod settings;
pub mod store;
pub mod tray;
pub mod workspaces;

pub use pins::Pin;
pub use settings::{CALENDAR_NOTES_LEAST, Settings};

use std::path::PathBuf;

/// The folder of the settings: with the feature `store` or `github` the real one (`%LocalAppData%\RustDock\Config`),
/// else the test copy.
pub fn data_folder() -> PathBuf {
    if cfg!(any(feature = "store", feature = "github"))
        && let Some(local) = std::env::var_os("LOCALAPPDATA")
    {
        return PathBuf::from(local).join(r"RustDock\Config");
    }
    test_folder()
}

/// The folder with a copy of the real files, for trying things out.
pub fn test_folder() -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/config"
    ))
}
