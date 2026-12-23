//! "Pin to Rust Dock Start" in the context menus of Explorer, for files and folders. The package declares two COM
//! classes: `Pin` for the menu of Windows 11 (`desktop4:FileExplorerContextMenus`) and `Classic` for the older one
//! under "Show more options" (`desktop9:FileExplorerClassicContextMenuHandler`). Invoked, they start `RustDock.exe
//! --pin-start PATH` beside them for every chosen item, which hands the request over to the running dock. Shown only
//! while Rust Dock replaces the Start menu.

#![allow(non_snake_case)]

mod classic;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_NOTIMPL, E_POINTER, HMODULE, S_FALSE, S_OK,
};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx, IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows::Win32::UI::Shell::{
    ECF_DEFAULT, ECS_ENABLED, ECS_HIDDEN, IEnumExplorerCommand, IExplorerCommand,
    IExplorerCommand_Impl, IShellItemArray, SHStrDupW, SIGDN_FILESYSPATH,
};
use windows_core::{BOOL, GUID, HRESULT, IUnknown, Interface, PCWSTR, PWSTR, Ref, implement};

/// The class in `store/AppxManifest.xml`.
const CLSID_PIN: GUID = GUID::from_u128(0x994631bb_7867_4a8e_a3cb_93472fbb83c6);

/// Objects alive: the surrogate may unload the DLL at none.
static ALIVE: AtomicIsize = AtomicIsize::new(0);

/// Kept in every object: counts it in `ALIVE`.
struct Alive;

impl Alive {
    fn new() -> Self {
        ALIVE.fetch_add(1, Ordering::Relaxed);
        Alive
    }
}

impl Drop for Alive {
    fn drop(&mut self) {
        ALIVE.fetch_sub(1, Ordering::Relaxed);
    }
}

/// The folder of this DLL: RustDock.exe is beside it in the package.
fn exe() -> Option<PathBuf> {
    let mut module = HMODULE::default();
    // SAFETY: the address of a function of this DLL; the handle is not kept.
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(exe as *const () as *const u16),
            &mut module,
        )
        .ok()?;
    }
    let mut buffer = [0u16; 1024];
    // SAFETY: the buffer passes its length.
    let n = unsafe { GetModuleFileNameW(Some(module), &mut buffer) } as usize;
    let dll = PathBuf::from(String::from_utf16_lossy(buffer.get(..n)?));
    Some(dll.parent()?.join(logic::brand::EXE))
}

/// The settings of the dock (the folder of the package, as the dock sees it).
fn settings() -> config::Settings {
    let file = config::data_folder().join("settings.json");
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| config::Settings::from_json(&t))
        .unwrap_or_default()
}

/// The language of the dock: `language.txt` first, then its own setting; automatic follows Windows (Czech or Slovak).
fn czech(settings: &config::Settings) -> bool {
    let shared = std::fs::read_to_string(config::data_folder().join("language.txt")).ok();
    let language = match shared
        .as_deref()
        .map(|t| t.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("en") => 1,
        Some("cs") => 2,
        Some("auto") => 0,
        _ => settings.language,
    };
    match language {
        1 => false,
        2 => true,
        // SAFETY: a plain call; the low bits are the language.
        _ => matches!(unsafe { GetUserDefaultUILanguage() } & 0x3FF, 0x05 | 0x1B),
    }
}

/// A text for Explorer, which frees it.
fn text(s: &str) -> windows_core::Result<PWSTR> {
    let wide: Vec<u16> = s.encode_utf16().chain([0]).collect();
    // SAFETY: a live, ended text; Explorer frees the copy.
    unsafe { SHStrDupW(PCWSTR(wide.as_ptr())) }
}

/// The paths of the chosen files and folders (none for items that are not in the file system).
fn paths(items: &IShellItemArray) -> Vec<String> {
    // SAFETY: plain calls on a live array; every name is freed after its copy.
    unsafe {
        let count = items.GetCount().unwrap_or(0);
        (0..count)
            .filter_map(|i| {
                let name = items
                    .GetItemAt(i)
                    .ok()?
                    .GetDisplayName(SIGDN_FILESYSPATH)
                    .ok()?;
                let path = name.to_string().ok();
                CoTaskMemFree(Some(name.0 as *const c_void));
                path
            })
            .collect()
    }
}

/// The title of the item, in the language of the dock.
fn title() -> &'static str {
    logic::text::set_czech(czech(&settings()));
    logic::text::t("Pin to Rust Dock Start")
}

/// Hands the chosen files and folders over to the dock.
fn pin(paths: &[String]) {
    let Some(exe) = exe() else {
        return;
    };
    for path in paths {
        // each start adds its line to the requests of the dock; one after another, so none is lost. With no dock
        // running the program started here becomes the dock and stays: at most 3 s for each
        let started = std::process::Command::new(&exe)
            .arg("--pin-start")
            .arg(path)
            .spawn();
        if let Ok(mut child) = started {
            for _ in 0..60 {
                if !matches!(child.try_wait(), Ok(None)) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
}

/// The item in the menu of Windows 11.
#[implement(IExplorerCommand)]
struct Pin(Alive);

impl IExplorerCommand_Impl for Pin_Impl {
    fn GetTitle(&self, _: Ref<IShellItemArray>) -> windows_core::Result<PWSTR> {
        text(title())
    }

    fn GetIcon(&self, _: Ref<IShellItemArray>) -> windows_core::Result<PWSTR> {
        let exe = exe().ok_or(E_POINTER)?;
        text(&format!("{},0", exe.display()))
    }

    fn GetToolTip(&self, _: Ref<IShellItemArray>) -> windows_core::Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> windows_core::Result<GUID> {
        Ok(CLSID_PIN)
    }

    fn GetState(&self, _: Ref<IShellItemArray>, _: BOOL) -> windows_core::Result<u32> {
        let shown = settings().replace_start_menu;
        Ok(if shown { ECS_ENABLED.0 } else { ECS_HIDDEN.0 } as u32)
    }

    fn Invoke(&self, items: Ref<IShellItemArray>, _: Ref<IBindCtx>) -> windows_core::Result<()> {
        if let Some(items) = items.as_ref() {
            pin(&paths(items));
        }
        Ok(())
    }

    fn GetFlags(&self) -> windows_core::Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }

    fn EnumSubCommands(&self) -> windows_core::Result<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

/// The factory of one of the two classes.
#[implement(IClassFactory)]
struct Factory {
    classic: bool,
}

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        object: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        if object.is_null() || iid.is_null() {
            return Err(E_POINTER.into());
        }
        // SAFETY: checked for null above.
        unsafe { *object = std::ptr::null_mut() };
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let new: IUnknown = if self.classic {
            classic::Classic::new().into()
        } else {
            Pin(Alive::new()).into()
        };
        // SAFETY: the interface asked for, written to the caller's pointer.
        unsafe { new.query(iid, object).ok() }
    }

    fn LockServer(&self, _: BOOL) -> windows_core::Result<()> {
        Ok(())
    }
}

/// COM asks for the factory of the class.
#[unsafe(no_mangle)]
extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    if clsid.is_null() || iid.is_null() || object.is_null() {
        return E_POINTER;
    }
    // SAFETY: checked for null above.
    unsafe {
        *object = std::ptr::null_mut();
        let classic = match *clsid {
            CLSID_PIN => false,
            classic::CLSID => true,
            _ => return CLASS_E_CLASSNOTAVAILABLE,
        };
        let factory: IClassFactory = Factory { classic }.into();
        factory.query(iid, object)
    }
}

/// The DLL may go once no object of it lives.
#[unsafe(no_mangle)]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    if ALIVE.load(Ordering::Relaxed) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}
