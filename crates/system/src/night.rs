//! Night light of Rust Dock: the screens are made warmer through their gamma ramps, a public way of Windows that needs no
//! rights and is the same in both editions (the night light of Windows can only be switched in its settings). The ramps
//! from before are kept in a file while it is on, so they come back also after a crash.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use windows::Win32::Graphics::Gdi::{
    CreateDCW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICEW, DeleteDC, EnumDisplayDevicesW,
    HDC,
};
use windows::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};
use windows::core::{HSTRING, PCWSTR};

/// Red, green and blue, 256 steps each.
const STEPS: usize = 768;
type Ramp = [u16; STEPS];

/// How much of green and blue goes at the full strength; Windows refuses ramps much further from the plain one.
const GREEN: f64 = 0.23;
const BLUE: f64 = 0.46;

struct Night {
    /// None: off.
    strength: Option<f64>,
    /// The screens made warmer and their ramps from before.
    before: Vec<(String, Ramp)>,
    file: Option<PathBuf>,
}

static NIGHT: Mutex<Night> = Mutex::new(Night {
    strength: None,
    before: vec![],
    file: None,
});

fn state() -> MutexGuard<'static, Night> {
    NIGHT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The names of the screens in use ("\\.\DISPLAY1").
fn screens() -> Vec<String> {
    let mut names = vec![];
    for i in 0.. {
        let mut d = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        // SAFETY: a local struct with its size.
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut d, 0) }.as_bool() {
            break;
        }
        if d.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) {
            let end = d.DeviceName.iter().position(|c| *c == 0);
            let name = &d.DeviceName[..end.unwrap_or(d.DeviceName.len())];
            names.push(String::from_utf16_lossy(name));
        }
    }
    names
}

fn with_screen<T>(name: &str, work: impl FnOnce(HDC) -> Option<T>) -> Option<T> {
    let name = HSTRING::from(name);
    // SAFETY: the context is deleted after its use.
    unsafe {
        let dc = CreateDCW(&name, &name, PCWSTR::null(), None);
        if dc.is_invalid() {
            return None;
        }
        let out = work(dc);
        let _ = DeleteDC(dc);
        out
    }
}

fn ramp_of(name: &str) -> Option<Ramp> {
    with_screen(name, |dc| {
        let mut ramp = [0u16; STEPS];
        // SAFETY: the buffer has the size of a ramp.
        let read = unsafe { GetDeviceGammaRamp(dc, ramp.as_mut_ptr().cast()) };
        read.as_bool().then_some(ramp)
    })
}

fn set_ramp(name: &str, ramp: &Ramp) -> bool {
    with_screen(name, |dc| {
        // SAFETY: the buffer has the size of a ramp.
        let set = unsafe { SetDeviceGammaRamp(dc, ramp.as_ptr().cast()) };
        set.as_bool().then_some(())
    })
    .is_some()
}

/// The ramp made warmer; `strength` from 0 to 100.
fn warm(ramp: &Ramp, strength: f64) -> Ramp {
    let part = strength.clamp(0.0, 100.0) / 100.0;
    let keep = [1.0, 1.0 - GREEN * part, 1.0 - BLUE * part];
    std::array::from_fn(|i| (f64::from(ramp[i]) * keep[i / 256]).round() as u16)
}

fn to_bytes(before: &[(String, Ramp)]) -> String {
    let line = |(name, ramp): &(String, Ramp)| {
        let steps: Vec<String> = ramp.iter().map(u16::to_string).collect();
        format!("{name}\t{}\n", steps.join(" "))
    };
    before.iter().map(line).collect()
}

fn from_bytes(text: &str) -> Vec<(String, Ramp)> {
    let line = |line: &str| {
        let (name, steps) = line.split_once('\t')?;
        let steps: Vec<u16> = steps
            .split(' ')
            .map(|s| s.trim().parse().ok())
            .collect::<Option<_>>()?;
        Some((name.to_string(), steps.try_into().ok()?))
    };
    text.lines().filter_map(line).collect()
}

impl Night {
    fn update(&mut self) {
        let Some(strength) = self.strength else {
            for (name, ramp) in std::mem::take(&mut self.before) {
                set_ramp(&name, &ramp);
            }
            if let Some(file) = &self.file {
                let _ = std::fs::remove_file(file);
            }
            return;
        };
        for name in screens() {
            let Some(now) = ramp_of(&name) else { continue };
            let known = self.before.iter().find(|(n, _)| *n == name);
            let before = match known {
                Some((_, ramp)) => *ramp,
                None => {
                    self.before.push((name.clone(), now));
                    // before the screen changes: a crash right after it still finds the file
                    if let Some(file) = &self.file {
                        let _ = std::fs::write(file, to_bytes(&self.before));
                    }
                    now
                }
            };
            let wanted = warm(&before, strength);
            if now != wanted {
                set_ramp(&name, &wanted);
            }
        }
    }
}

/// Where the ramps from before are kept. A file left by a dock that crashed: its ramps count as those from before.
pub fn keep_in(file: PathBuf) {
    let mut night = state();
    if let Ok(text) = std::fs::read_to_string(&file) {
        night.before = from_bytes(&text);
    }
    night.file = Some(file);
}

/// On with a strength from 0 to 100, or off (None). Asked again it puts back what Windows, a game or a new screen
/// changed. Returns at once.
pub fn apply(strength: Option<f64>) {
    let mut night = state();
    night.strength = strength;
    if strength.is_none() && night.before.is_empty() {
        return;
    }
    drop(night);
    // the setting as it is when the thread comes to it: quick changes of the slider end at the last one
    std::thread::spawn(|| state().update());
}

/// The screens as before; the dock ends.
pub fn end() {
    let mut night = state();
    night.strength = None;
    night.update();
}

/// The screens as before after a crash (from the watchdog).
pub fn recover(file: &Path) {
    if let Ok(text) = std::fs::read_to_string(file) {
        for (name, ramp) in from_bytes(&text) {
            set_ramp(&name, &ramp);
        }
        let _ = std::fs::remove_file(file);
    }
}

/// A screen here lets its colours be changed (not over Remote Desktop).
pub fn possible() -> bool {
    screens().iter().any(|s| ramp_of(s).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain() -> Ramp {
        std::array::from_fn(|i| (i % 256 * 257) as u16)
    }

    #[test]
    fn warmer_takes_blue_and_some_green() {
        let ramp = warm(&plain(), 100.0);
        assert_eq!((ramp[0], ramp[255]), (0, 65535));
        assert_eq!((ramp[511], ramp[767]), (50462, 35389));
        assert_eq!(warm(&plain(), 0.0), plain());
        assert_eq!(warm(&plain(), 900.0), ramp);
    }

    #[test]
    fn ramps_there_and_back() {
        let all = vec![
            (r"\\.\DISPLAY1".to_string(), plain()),
            (r"\\.\DISPLAY2".to_string(), warm(&plain(), 50.0)),
        ];
        assert_eq!(from_bytes(&to_bytes(&all)), all);
        // a file cut in the middle
        assert_eq!(from_bytes("\\\\.\\DISPLAY1\t1 2 3"), vec![]);
        assert_eq!(from_bytes(""), vec![]);
    }
}
