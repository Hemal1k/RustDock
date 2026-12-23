//! The start at sign-in: the StartupTask of the Store package. A test build has no package and never starts by itself.

/// On: Windows starts the dock at sign-in.
pub fn is_on() -> bool {
    #[cfg(feature = "store")]
    return task::is_on();
    #[cfg(not(feature = "store"))]
    false
}

/// Switched on or off in the settings.
pub fn set(on: bool) {
    #[cfg(feature = "store")]
    task::set(on);
    #[cfg(not(feature = "store"))]
    let _ = on;
}

/// The `desktop:StartupTask` of the package (`store/AppxManifest.xml`); Task Manager → Startup apps switches the same
/// task.
#[cfg(feature = "store")]
mod task {
    use std::sync::atomic::{AtomicU8, Ordering};
    use windows::ApplicationModel::{StartupTask, StartupTaskState};
    use windows::core::{HSTRING, Result};

    const ID: &str = "RustDockStartup";

    /// 0 not known yet, 1 off, 2 on: the settings ask often, the package once.
    static STATE: AtomicU8 = AtomicU8::new(0);

    fn task() -> Result<StartupTask> {
        StartupTask::GetAsync(&HSTRING::from(ID))?.join()
    }

    fn enabled(state: StartupTaskState) -> bool {
        matches!(
            state,
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
        )
    }

    fn remember(on: bool) {
        STATE.store(1 + u8::from(on), Ordering::Relaxed);
    }

    pub fn is_on() -> bool {
        match STATE.load(Ordering::Relaxed) {
            0 => {
                let on = task().and_then(|t| t.State()).is_ok_and(enabled);
                remember(on);
                on
            }
            s => s == 2,
        }
    }

    /// In the background. Switched off in Task Manager only the user can turn it on again: the setting stays off and the
    /// page of Windows with the startup apps opens.
    pub fn set(on: bool) {
        remember(on);
        std::thread::spawn(move || {
            let done = task().and_then(|t| {
                if on {
                    t.RequestEnableAsync()?.join().map(enabled)
                } else {
                    t.Disable().map(|()| false)
                }
            });
            match done {
                Ok(now) => {
                    remember(now);
                    if on && !now {
                        shell::programs::open("ms-settings:startupapps", "", false);
                    }
                }
                Err(e) => crate::diag::error("StartupTask", &e.to_string()),
            }
        });
    }
}
