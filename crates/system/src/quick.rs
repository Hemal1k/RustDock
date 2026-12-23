//! Quick switches of Windows without a public way: airplane mode, the touch keyboard and the battery saver.

use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Registry::RegGetValueW;
use windows::core::{GUID, HSTRING, w};

mod radio {
    #![allow(non_snake_case)]

    /// The radio manager of Windows (airplane mode); Windows does not document it.
    #[windows_core::interface("DB3AFBFB-08E6-46C6-AA70-BF9A34C30AB7")]
    pub unsafe trait IRadioManager: windows_core::IUnknown {
        fn IsRMSupported(&self, state: *mut u32) -> windows_core::HRESULT;
        fn GetUIRadioInstances(
            &self,
            instances: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT;
        pub fn GetSystemRadioState(
            &self,
            on: *mut i32,
            policy: *mut i32,
            reason: *mut i32,
        ) -> windows_core::HRESULT;
        pub fn SetSystemRadioState(&self, on: i32) -> windows_core::HRESULT;
        fn Refresh(&self) -> windows_core::HRESULT;
        fn OnHardwareSliderChange(&self, a: i32, b: i32) -> windows_core::HRESULT;
    }
}
use radio::IRadioManager;

const RADIO_MANAGER: GUID = GUID::from_u128(0x581333f6_28db_41be_bc7a_ff201f12f3f6);

fn radio_manager() -> Option<IRadioManager> {
    // SAFETY: a plain COM call; COM is ready on the thread of the windows.
    unsafe { CoCreateInstance(&RADIO_MANAGER, None, CLSCTX_ALL) }.ok()
}

/// The clipboard and its history of Windows (Win+V) emptied.
pub fn clear_clipboard() {
    use windows::ApplicationModel::DataTransfer::Clipboard;
    let _ = Clipboard::ClearHistory();
    let _ = Clipboard::Clear();
}

/// Airplane mode on or off; None when Windows does not say.
pub fn airplane() -> Option<bool> {
    let manager = radio_manager()?;
    let (mut on, mut policy, mut reason) = (0, 0, 0);
    // SAFETY: local values.
    let r = unsafe { manager.GetSystemRadioState(&mut on, &mut policy, &mut reason) };
    // the radios are off in airplane mode
    r.is_ok().then_some(on == 0)
}

pub fn set_airplane(on: bool) {
    if let Some(manager) = radio_manager() {
        // SAFETY: a plain call.
        let _ = unsafe { manager.SetSystemRadioState(if on { 0 } else { 1 }) };
    }
}

mod tip {
    #![allow(non_snake_case)]

    /// The touch keyboard of Windows; Windows does not document it.
    #[windows_core::interface("37c994e7-432b-4834-a2f7-dce1f13b834b")]
    pub unsafe trait ITipInvocation: windows_core::IUnknown {
        pub fn Toggle(&self, desktop: windows::Win32::Foundation::HWND) -> windows_core::HRESULT;
    }
}

fn toggle_tip() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;
    const TIP: GUID = GUID::from_u128(0x4ce576fa_83dc_4f88_951c_9d0782b4e376);
    // SAFETY: COM calls on a live object.
    unsafe {
        let Ok(tip) = CoCreateInstance::<_, tip::ITipInvocation>(&TIP, None, CLSCTX_ALL) else {
            return false;
        };
        tip.Toggle(GetDesktopWindow()).is_ok()
    }
}

/// Shows or hides the touch keyboard; started first when it does not run, the keyboard on the screen without it. On a
/// thread of its own.
pub fn toggle_touch_keyboard() {
    std::thread::spawn(|| {
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
        // SAFETY: the apartment of this thread.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if toggle_tip() {
            return;
        }
        let common = std::env::var_os("CommonProgramFiles").unwrap_or_default();
        let tab_tip = std::path::PathBuf::from(common).join(r"microsoft shared\ink\TabTip.exe");
        if tab_tip.exists() {
            shell::programs::open(&tab_tip.to_string_lossy(), "", false);
            for _ in 0..10 {
                std::thread::sleep(std::time::Duration::from_millis(200));
                if toggle_tip() {
                    return;
                }
            }
        }
        shell::programs::open("osk.exe", "", false);
    });
}

/// The battery saver; None while it cannot be used (on the charger Windows saves only on battery).
pub fn battery_saver() -> Option<bool> {
    use windows::System::Power::{EnergySaverStatus, PowerManager};
    match PowerManager::EnergySaverStatus().ok()? {
        EnergySaverStatus::On => Some(true),
        EnergySaverStatus::Off => Some(false),
        _ => None,
    }
}

/// The energy saver of Windows (also on a PC without a battery), the battery saver, or on battery at 20 % or less: the
/// lighter drawing comes then.
pub fn saving_energy() -> bool {
    use windows::System::Power::{EnergySaverStatus, PowerManager};
    if PowerManager::EnergySaverStatus().is_ok_and(|s| s == EnergySaverStatus::On) {
        return true;
    }
    let Some(s) = crate::power_status() else {
        return false;
    };
    let battery = s.BatteryFlag != 128 && s.BatteryLifePercent != 255;
    battery && (s.SystemStatusFlag == 1 || s.ACLineStatus != 1 && s.BatteryLifePercent <= 20)
}

/// Graphics drivers of the old model (WDDM 1.x, version below 20): the transparent windows were black on them, so the
/// lighter drawing is used instead.
pub fn legacy_gpu() -> bool {
    if crate::simulated_old_gpu() {
        return true;
    }
    use windows::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyW, RegOpenKeyExW,
    };
    const CLASS: &str =
        r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut key = HKEY::default();
    // SAFETY: the key is closed at the end; the buffers pass their lengths.
    unsafe {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(CLASS),
            None,
            KEY_READ,
            &mut key,
        )
        .is_err()
        {
            return false;
        }
        let mut majors = vec![];
        for i in 0.. {
            let mut name = [0u16; 64];
            if RegEnumKeyW(key, i, Some(&mut name)).is_err() {
                break;
            }
            let len = name.iter().position(|&c| c == 0).unwrap_or(0);
            let sub = String::from_utf16_lossy(&name[..len]);
            if sub.is_empty() || !sub.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let mut text = [0u16; 64];
            let mut size = (text.len() * 2) as u32;
            let read = RegGetValueW(
                key,
                &HSTRING::from(sub),
                w!("DriverVersion"),
                RRF_RT_REG_SZ,
                None,
                Some(text.as_mut_ptr().cast()),
                Some(&mut size),
            );
            if read.is_ok() {
                let len = text.iter().position(|&c| c == 0).unwrap_or(0);
                let version = String::from_utf16_lossy(&text[..len]);
                majors.push(
                    version
                        .split('.')
                        .next()
                        .and_then(|m| m.parse::<u32>().ok())
                        .unwrap_or(99),
                );
            }
        }
        let _ = RegCloseKey(key);
        !majors.is_empty() && majors.iter().all(|&m| m < 20)
    }
}

fn powercfg(args: &str) -> String {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("powercfg.exe")
        .args(args.split(' '))
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// The battery level at which the saver starts: 100 % turns it on now, the level before turns it off. Waits for
/// powercfg: not on the thread of the windows.
pub fn set_battery_saver(on: bool, previous: &mut u32) {
    const THRESHOLD: &str = "ESBATTTHRESHOLD";
    if on {
        // "Current DC Power Setting Index: 0x00000014": the last hex number of the output
        let text = powercfg(&format!(
            "/query SCHEME_CURRENT SUB_ENERGYSAVER {THRESHOLD}"
        ));
        let last = text
            .rsplit("0x")
            .next()
            .and_then(|h| u32::from_str_radix(h.get(..8)?, 16).ok());
        if let Some(now) = last.filter(|&n| n < 100) {
            *previous = now;
        }
    }
    let level = if on { 100 } else { (*previous).min(99) };
    powercfg(&format!(
        "/setdcvalueindex SCHEME_CURRENT SUB_ENERGYSAVER {THRESHOLD} {level}"
    ));
    // applies it right away
    powercfg("/setactive SCHEME_CURRENT");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_states_can_be_read() {
        eprintln!(
            "airplane {:?}, saver {:?}, saving {}, legacy {}",
            airplane(),
            battery_saver(),
            saving_energy(),
            legacy_gpu()
        );
    }
}
