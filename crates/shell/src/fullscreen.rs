//! Is an app full screen on a monitor? The dock steps away then.
//!
//! A borderless game keeps the caption style while sized to the monitor (SDL, GLFW; Minecraft is a pixel wider), a framed
//! maximized window is not full screen. A game brought back with Alt+Tab is still minimized when it gets the foreground,
//! and one switching into full screen leaves the screen without a foreground window for a moment: coming back then would
//! knock it out of full screen, so the dock waits 1.5 s then. Back on the desktop, or with the app in front in a window or
//! closed, the dock comes back at once.

use crate::programs;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    HMONITOR, MONITOR_DEFAULTTONULL, MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::*;

const SETTLE: Duration = Duration::from_millis(1500);

/// The window covers the monitor as a full-screen app does.
fn covers(r: RECT, m: RECT, caption: bool, zoomed: bool) -> bool {
    // a framed maximized window, or one sized like it with its border over the edge
    if caption && (zoomed || r.left < m.left - 1 || r.top < m.top - 1) {
        return false;
    }
    r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
}

/// What the window in front says, before the settling.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Raw {
    On,
    /// Not full screen, maybe only for a moment (no window in front, another monitor, a game minimized by Alt+Tab).
    Off,
    /// Surely not full screen: the desktop, or an app in a window in front, or the full-screen window closed.
    OffNow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    App,
    /// Over the screen for a moment: the overlay of the Snipping Tool, notifications, the lock screen.
    Overlay,
    /// Start, search and Win+Tab of Windows: the dock comes with them at once.
    Start,
}

fn window_rect(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    // SAFETY: a local struct; a window that is gone fails.
    unsafe { GetWindowRect(h, &mut r) }.ok().map(|()| r)
}

/// The window covers the monitor.
fn full(h: HWND, bounds: RECT) -> bool {
    let caption = style(h, GWL_STYLE) & WS_CAPTION.0 == WS_CAPTION.0;
    // SAFETY: a plain call.
    let zoomed = unsafe { IsZoomed(h) }.as_bool();
    window_rect(h).is_some_and(|r| covers(r, bounds, caption, zoomed))
}

/// Windows keeps it shown but nobody sees it (another desktop, a suspended Store app).
fn cloaked(h: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    let mut on = 0u32;
    // SAFETY: a local value with its size.
    let r = unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut on).cast(), 4) };
    r.is_ok() && on != 0
}

/// An ordinary window that can be seen: not minimized, not one of the shell or of the dock, not an overlay the mouse
/// goes through.
fn seen(h: HWND) -> bool {
    // SAFETY: plain calls.
    let shown = unsafe { IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() };
    let over = WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0;
    shown && style(h, GWL_EXSTYLE) & over == 0 && !cloaked(h) && !is_shell_or_own(h)
}

fn class(h: HWND) -> String {
    let mut text = [0u16; 128];
    // SAFETY: the buffer passes its length.
    let n = unsafe { GetClassNameW(h, &mut text) };
    String::from_utf16_lossy(&text[..n.max(0) as usize])
}

fn process(h: HWND) -> u32 {
    let mut pid = 0;
    // SAFETY: a local value.
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

fn style(h: HWND, which: WINDOW_LONG_PTR_INDEX) -> u32 {
    // SAFETY: a plain call.
    unsafe { GetWindowLongW(h, which) as u32 }
}

fn kind_of_program(file: &str) -> Kind {
    let name = file.rsplit('\\').next().unwrap_or(file);
    let name = name
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE")
        .to_lowercase();
    match name.as_str() {
        "startmenuexperiencehost" | "searchhost" | "searchapp" => Kind::Start,
        "snippingtool" | "screenclippinghost" | "shellexperiencehost" | "shellhost" | "lockapp" => {
            Kind::Overlay
        }
        _ => Kind::App,
    }
}

#[derive(Default)]
pub struct FullScreen {
    /// The window that was full screen last.
    window: isize,
    on: bool,
    off_since: Option<Instant>,
    /// Process → its kind, asked once.
    kinds: HashMap<u32, Kind>,
}

impl FullScreen {
    /// A popup of the dock opened: what comes after it starts afresh.
    pub fn forget(&mut self) {
        self.on = false;
        self.off_since = None;
    }

    /// Full screen on the monitor now, after the settling. Call it on every check.
    pub fn check(&mut self, monitor: HMONITOR, bounds: RECT) -> bool {
        let raw = self.raw(monitor, bounds);
        self.settle(raw, Instant::now())
    }

    fn settle(&mut self, raw: Option<Raw>, now: Instant) -> bool {
        let waiting = |since: Option<Instant>| since.is_none_or(|s| now - s < SETTLE);
        match raw {
            // an overlay for a moment: as it was
            None => self.on && waiting(self.off_since),
            Some(Raw::On) => {
                self.on = true;
                self.off_since = None;
                true
            }
            Some(Raw::OffNow) => {
                self.on = false;
                self.off_since = None;
                self.window = 0;
                false
            }
            Some(Raw::Off) if !self.on => false,
            Some(Raw::Off) => {
                let since = *self.off_since.get_or_insert(now);
                if now - since < SETTLE {
                    return true;
                }
                self.on = false;
                self.window = 0;
                false
            }
        }
    }

    fn kind(&mut self, h: HWND) -> Kind {
        if matches!(
            class(h).as_str(),
            "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame"
        ) {
            return Kind::Start;
        }
        let pid = process(h);
        if self.kinds.len() > 200 {
            self.kinds.clear();
        }
        let kind = *self.kinds.entry(pid).or_insert_with(|| {
            programs::program(pid).map_or(Kind::App, |file| kind_of_program(&file))
        });
        if kind == Kind::App && style(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW.0 != 0 {
            return Kind::Overlay;
        }
        kind
    }

    /// The keyboard went to another monitor: the window that was full screen here still is, nothing lies over it.
    fn stays(&self, monitor: HMONITOR, bounds: RECT) -> bool {
        let window = HWND(self.window as _);
        if self.window == 0 || !seen(window) || !full(window, bounds) {
            return false;
        }
        let mut above = window;
        for _ in 0..1000 {
            // SAFETY: plain calls; a window that is gone ends the walk.
            match unsafe { GetWindow(above, GW_HWNDPREV) } {
                Ok(h) if !h.is_invalid() => above = h,
                _ => return true,
            }
            let desktop = matches!(class(above).as_str(), "Progman" | "WorkerW");
            // SAFETY: plain calls.
            let here = || unsafe { MonitorFromWindow(above, MONITOR_DEFAULTTONULL) } == monitor;
            // Win+D lifts the desktop over it
            if desktop && unsafe { IsWindowVisible(above) }.as_bool() || seen(above) && here() {
                return false;
            }
        }
        true
    }

    /// None: an overlay is in front for a moment, nothing changes.
    fn raw(&mut self, monitor: HMONITOR, bounds: RECT) -> Option<Raw> {
        // SAFETY: plain calls.
        let front = unsafe { GetForegroundWindow() };
        if self.window != 0 && !unsafe { IsWindow(Some(HWND(self.window as _))) }.as_bool() {
            // the full-screen app closed
            return Some(Raw::OffNow);
        }
        let mut on = unsafe { MonitorFromWindow(front, MONITOR_DEFAULTTONULL) };
        let desktop = !front.is_invalid() && matches!(class(front).as_str(), "Progman" | "WorkerW");
        if desktop {
            // the desktop lies over all monitors: the one clicked
            let mut at = POINT::default();
            // SAFETY: a local struct.
            if unsafe { GetCursorPos(&mut at) }.is_ok() {
                on = unsafe { MonitorFromPoint(at, MONITOR_DEFAULTTONULL) };
            }
        }
        if !front.is_invalid()
            && on != monitor
            && (desktop || !is_shell_or_own(front))
            && self.stays(monitor, bounds)
        {
            return Some(Raw::On);
        }
        if desktop {
            return Some(Raw::OffNow);
        }
        if front.is_invalid() || on != monitor || is_shell_or_own(front) {
            return Some(Raw::Off);
        }
        match self.kind(front) {
            Kind::Overlay => return None,
            Kind::Start => {
                self.forget();
                return Some(Raw::Off);
            }
            Kind::App => {}
        }
        // SAFETY: plain calls.
        if unsafe { IsIconic(front) }.as_bool() {
            return Some(if front.0 as isize == self.window {
                Raw::On
            } else {
                Raw::Off
            });
        }
        let r = window_rect(front)?;
        // a game that has the screen for itself may keep the frame of its window
        // SAFETY: a plain call.
        let exclusive = || {
            covers(r, bounds, false, false)
                && unsafe { SHQueryUserNotificationState() }
                    .is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN)
        };
        if full(front, bounds) || exclusive() {
            self.window = front.0 as isize;
            return Some(Raw::On);
        }
        // an app in a window in front: the full screen is over (a visible window, not one between the switching)
        // SAFETY: a plain call.
        if unsafe { IsWindowVisible(front) }.as_bool() && r.right > r.left && r.bottom > r.top {
            return Some(Raw::OffNow);
        }
        Some(Raw::Off)
    }
}

/// The desktop, the taskbar, or a window of the dock.
pub fn is_shell_or_own(h: HWND) -> bool {
    process(h) == std::process::id()
        || matches!(
            class(h).as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "ForegroundStaging"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn what_covers() {
        let m = rect(0, 0, 1920, 1080);
        assert!(covers(m, m, false, false));
        // a borderless game with the caption style, one a pixel wider
        assert!(covers(rect(0, 0, 1921, 1080), m, true, false));
        assert!(!covers(m, m, true, true));
        assert!(!covers(rect(-8, -8, 1928, 1088), m, true, false));
        assert!(!covers(rect(0, 0, 1920, 1040), m, false, false));
    }

    #[test]
    fn it_settles() {
        let mut f = FullScreen::default();
        let t = Instant::now();
        assert!(!f.settle(Some(Raw::Off), t));
        assert!(f.settle(Some(Raw::On), t));
        // gone for a moment: still on
        assert!(f.settle(Some(Raw::Off), t + Duration::from_millis(100)));
        assert!(f.settle(None, t + Duration::from_millis(500)));
        assert!(!f.settle(Some(Raw::Off), t + Duration::from_millis(1700)));
        // back on the desktop or in a window: at once
        assert!(f.settle(Some(Raw::On), t));
        assert!(!f.settle(Some(Raw::OffNow), t + Duration::from_millis(50)));
        assert!(!f.settle(None, t + Duration::from_millis(100)));
        assert_eq!(kind_of_program(r"C:\Windows\SearchHost.exe"), Kind::Start);
        assert_eq!(kind_of_program(r"C:\x\game.exe"), Kind::App);
    }
}
