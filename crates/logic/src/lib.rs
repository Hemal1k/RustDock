//! What the dock knows without asking Windows.

pub mod brand;
pub mod codes;
pub mod convert;
pub mod date;
pub mod ics;
pub mod number;
pub mod quick_controls;
pub mod search;
pub mod sound;
pub mod sun;
pub mod text;
pub mod web_pin;
pub mod windows_settings;
pub mod zone_edit;
pub mod zones;

/// The mark (`dwExtraInfo`) of the keys the dock presses itself: its keyboard hook lets them pass.
pub const OWN_KEYS: usize = 0x5244_4F4B;
