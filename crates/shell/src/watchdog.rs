//! A second process that waits for the dock. When the dock crashed or was killed, it brings the taskbar back; after a
//! crash it also starts the dock again.

use crate::TaskbarState;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::*;

pub const OPTION: &str = "--watchdog";
/// The dock started again by its watchdog: how many times in a row.
pub const RESTARTED: &str = "--restarted";

/// So many crashes one after another: the dock stays closed.
const MOST: u32 = 3;
/// A dock that lived shorter would only crash again at its start.
const SHORT: Duration = Duration::from_secs(60);
/// After such a time the crashes are counted from zero.
const LONG: Duration = Duration::from_secs(3600);

/// What the watchdog knows about its dock.
#[derive(Debug, PartialEq)]
pub struct Watched {
    pub dock: u32,
    pub before: TaskbarState,
    /// The crashes in a row before this dock; None: it is never started again (a test that ends by itself).
    pub crashes: Option<u32>,
    /// The options to start it with.
    pub options: Vec<String>,
}

impl Watched {
    /// From the options of the watchdog (without the program).
    pub fn read(args: &[String]) -> Option<Watched> {
        let [option, dock, before, crashes, options @ ..] = args else {
            return None;
        };
        (option == OPTION).then_some(())?;
        Some(Watched {
            dock: dock.parse().ok()?,
            before: TaskbarState(before.parse().ok()?),
            crashes: crashes.parse().ok(),
            options: options.to_vec(),
        })
    }

    fn write(&self) -> Vec<String> {
        let crashes = self.crashes.map_or("-".into(), |n| n.to_string());
        let mut all = vec![
            OPTION.into(),
            self.dock.to_string(),
            self.before.0.to_string(),
            crashes,
        ];
        all.extend(self.options.iter().cloned());
        all
    }
}

fn spawn(args: &[String]) -> std::io::Result<()> {
    Command::new(std::env::current_exe()?)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

/// The dock starts its watchdog, before it hides the taskbar.
pub fn start(
    before: TaskbarState,
    crashes: Option<u32>,
    options: Vec<String>,
) -> std::io::Result<()> {
    let dock = std::process::id();
    let watched = Watched {
        dock,
        before,
        crashes,
        options,
    };
    spawn(&watched.write())
}

/// The watchdog itself. The dock ends with 0 only after it gave the taskbar back. `restored` is called once the taskbar
/// is back.
pub fn run(watched: &Watched, restored: impl Fn()) {
    let began = Instant::now();
    let code = end_of(watched.dock);
    if code == Some(0) {
        return;
    }
    restore(watched.before);
    restored();
    // the icons of the notification area go back to Explorer
    crate::tray::announce();
    if let Some(n) = again(code, began.elapsed(), watched.crashes) {
        let mut args = vec![RESTARTED.to_string(), n.to_string()];
        args.extend(watched.options.iter().cloned());
        let _ = spawn(&args);
    }
}

/// The taskbar back; an Explorer that is just starting (or does not answer) gets it again until it shows, for 10 minutes.
fn restore(before: TaskbarState) {
    let began = Instant::now();
    loop {
        before.restore();
        std::thread::sleep(Duration::from_millis(500));
        if before.is_back() || began.elapsed() > Duration::from_secs(600) {
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// The number of the crash for a new start, None: no new start. Only after a crash (the code of an exception): a dock
/// closed in Task Manager stays closed.
fn again(code: Option<u32>, lived: Duration, crashes: Option<u32>) -> Option<u32> {
    // Ctrl+C in a terminal is an exception by its number only
    const CTRL_C: u32 = 0xC000_013A;
    let crashed = code.is_some_and(|c| c >= 0xC000_0000 && c != CTRL_C);
    let n = if lived > LONG { 0 } else { crashes? };
    (crashed && crashes.is_some() && lived > SHORT && n < MOST).then_some(n + 1)
}

/// The exit code of the dock, once it ended. None: nobody knows how it ended.
fn end_of(dock: u32) -> Option<u32> {
    let access = PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
    // SAFETY: plain calls; the handle is closed after its use.
    unsafe {
        let process = OpenProcess(access, false, dock).ok()?;
        // it only waits: gives back its memory
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        WaitForSingleObject(process, INFINITE);
        let mut code = 1;
        let read = GetExitCodeProcess(process, &mut code);
        let _ = CloseHandle(process);
        read.is_ok().then_some(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_there_and_back() {
        let watched = Watched {
            dock: 12,
            before: TaskbarState(1),
            crashes: Some(2),
            options: vec!["--tray".into()],
        };
        assert_eq!(Watched::read(&watched.write()), Some(watched));
        let never = Watched {
            dock: 1,
            before: TaskbarState(0),
            crashes: None,
            options: vec![],
        };
        assert_eq!(Watched::read(&never.write()), Some(never));
        assert_eq!(Watched::read(&["--tray".into()]), None);
    }

    #[test]
    fn started_again_only_after_a_crash() {
        let (abort, minutes) = (Some(0xC000_0409), Duration::from_secs(300));
        assert_eq!(again(abort, minutes, Some(0)), Some(1));
        assert_eq!(again(abort, minutes, Some(3)), None);
        assert_eq!(again(abort, LONG * 2, Some(3)), Some(1));
        // at its start, closed in Task Manager, unknown, or a test
        assert_eq!(again(abort, Duration::from_secs(5), Some(0)), None);
        assert_eq!(again(Some(1), minutes, Some(0)), None);
        assert_eq!(again(None, minutes, Some(0)), None);
        assert_eq!(again(abort, LONG * 2, None), None);
    }
}
