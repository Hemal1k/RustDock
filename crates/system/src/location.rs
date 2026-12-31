//! The location of the PC, for the weather without a city. Windows asks the user about it only through `ask`, after a
//! click: turning the weather on in the settings, or allowing the list of Wi-Fi networks. Everything else looks at the answer (`access`).

use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator};
use windows::Foundation::TimeSpan;
use windows::Security::Authorization::AppCapabilityAccess::{
    AppCapability, AppCapabilityAccessStatus,
};
use windows::core::h;

/// What Windows says about the location for this app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Allowed,
    Denied,
    /// The user was not asked yet: using the location (also a scan for Wi-Fi networks) would bring up the question.
    NotAsked,
    /// Windows does not tell (a program outside a package).
    Unknown,
}

/// The answer of the user so far; never asks.
pub fn access() -> Access {
    let status = AppCapability::Create(h!("location")).and_then(|c| c.CheckAccess());
    match status {
        Ok(AppCapabilityAccessStatus::Allowed) => Access::Allowed,
        Ok(AppCapabilityAccessStatus::UserPromptRequired) => Access::NotAsked,
        Ok(AppCapabilityAccessStatus::DeniedByUser | AppCapabilityAccessStatus::DeniedBySystem) => {
            Access::Denied
        }
        _ => Access::Unknown,
    }
}

/// Windows asks the user (once; later it answers by itself). Called on the thread of the windows, returns at once;
/// `then` gets the answer on a thread of its own.
pub fn ask(then: impl FnOnce(bool) + Send + 'static) {
    let asked = Geolocator::RequestAccessAsync();
    std::thread::spawn(move || {
        let answer = asked.and_then(|a| a.join());
        then(answer == Ok(GeolocationAccessStatus::Allowed));
    });
}

/// Where the PC is (latitude, longitude), to about a kilometre: enough for the weather. Only when it is allowed. Waits
/// for Windows: not on the thread of the windows.
pub fn position() -> Option<(f64, f64)> {
    if access() != Access::Allowed {
        return None;
    }
    let minutes = |m: i64| TimeSpan {
        Duration: m * 60 * 10_000_000,
    };
    let found = Geolocator::new()
        .ok()?
        .GetGeopositionAsyncWithAgeAndTimeout(minutes(30), minutes(1))
        .ok()?
        .join()
        .ok()?;
    let at = found.Coordinate().ok()?.Point().ok()?.Position().ok()?;
    Some((round(at.Latitude), round(at.Longitude)))
}

fn round(degrees: f64) -> f64 {
    (degrees * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_a_kilometre() {
        assert_eq!(super::round(49.747_47), 49.75);
        assert_eq!(super::round(-13.377_59), -13.38);
    }
}
