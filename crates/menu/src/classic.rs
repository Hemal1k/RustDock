//! The item in the classic context menu of Explorer ("Show more options", or the whole menu on a PC that keeps the old
//! one): the older `IContextMenu` with `IShellExtInit`.

use super::{Alive, exe, paths, pin, settings, title};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use windows::Win32::Foundation::{E_FAIL, E_NOTIMPL, S_OK};
use windows::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, HBITMAP, SelectObject,
};
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Registry::HKEY;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    CMF_DEFAULTONLY, CMINVOKECOMMANDINFO, GCS_VERBW, IContextMenu, IContextMenu_Impl,
    IShellExtInit, IShellExtInit_Impl, IShellItemArray, SHCreateShellItemArrayFromDataObject,
    SHDefExtractIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DI_NORMAL, DestroyIcon, DrawIconEx, GetSystemMetrics, HICON, HMENU, InsertMenuItemW,
    MENUITEMINFOW, MIIM_BITMAP, MIIM_ID, MIIM_STRING, SM_CXSMICON,
};
use windows_core::{GUID, HRESULT, HSTRING, PSTR, PWSTR, Ref, implement};

/// The class in `store/AppxManifest.xml`.
pub const CLSID: GUID = GUID::from_u128(0x2d38da0c_0344_4154_bc65_020039076f4c);

/// The name of the command for programs that ask for it.
const VERB: &str = "RustDockPin";

#[implement(IContextMenu, IShellExtInit)]
pub struct Classic {
    /// The files and folders the menu was opened on.
    chosen: RefCell<Vec<String>>,
    /// The icon in the menu; the menu only borrows it.
    icon: Cell<HBITMAP>,
    _alive: Alive,
}

impl Classic {
    pub fn new() -> Self {
        Classic {
            chosen: RefCell::default(),
            icon: Cell::default(),
            _alive: Alive::new(),
        }
    }
}

impl Drop for Classic {
    fn drop(&mut self) {
        let icon = self.icon.get();
        if !icon.is_invalid() {
            // SAFETY: an own bitmap; the menu that showed it is gone with its object.
            let _ = unsafe { DeleteObject(icon.into()) };
        }
    }
}

/// The icon of the dock as a bitmap with transparency, in the size of the menu.
fn icon() -> Option<HBITMAP> {
    let file = HSTRING::from(exe()?.as_os_str());
    // SAFETY: plain calls; the icon and the drawing surface are freed here, the bitmap by the caller.
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON);
        let mut icon = HICON::default();
        if SHDefExtractIconW(&file, 0, 0, Some(&mut icon), None, size as u32) != S_OK {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok();
        if let Some(bitmap) = bitmap {
            let dc = CreateCompatibleDC(None);
            let before = SelectObject(dc, bitmap.into());
            let _ = DrawIconEx(dc, 0, 0, icon, size, size, 0, None, DI_NORMAL);
            SelectObject(dc, before);
            let _ = DeleteDC(dc);
        }
        let _ = DestroyIcon(icon);
        bitmap
    }
}

impl IShellExtInit_Impl for Classic_Impl {
    fn Initialize(
        &self,
        _: *const ITEMIDLIST,
        data: Ref<IDataObject>,
        _: HKEY,
    ) -> windows_core::Result<()> {
        let data = data.as_ref().ok_or(E_FAIL)?;
        // SAFETY: a live data object.
        let items: IShellItemArray = unsafe { SHCreateShellItemArrayFromDataObject(data)? };
        self.chosen.replace(paths(&items));
        Ok(())
    }
}

impl IContextMenu_Impl for Classic_Impl {
    /// Returns how many command numbers were used.
    fn QueryContextMenu(&self, menu: HMENU, at: u32, first: u32, _: u32, flags: u32) -> HRESULT {
        // a double click asks only for the default command
        if flags & CMF_DEFAULTONLY != 0
            || self.chosen.borrow().is_empty()
            || !settings().replace_start_menu
        {
            return HRESULT(0);
        }
        if self.icon.get().is_invalid()
            && let Some(icon) = icon()
        {
            self.icon.set(icon);
        }
        let mut name: Vec<u16> = title().encode_utf16().chain([0]).collect();
        let mut item = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_ID | MIIM_STRING,
            wID: first,
            dwTypeData: PWSTR(name.as_mut_ptr()),
            ..Default::default()
        };
        if !self.icon.get().is_invalid() {
            item.fMask |= MIIM_BITMAP;
            item.hbmpItem = self.icon.get();
        }
        // SAFETY: the menu of the caller; the text lives until the call returns, Windows copies it.
        match unsafe { InsertMenuItemW(menu, at, true, &item) } {
            Ok(()) => HRESULT(1),
            Err(e) => e.code(),
        }
    }

    fn InvokeCommand(&self, info: *const CMINVOKECOMMANDINFO) -> windows_core::Result<()> {
        // SAFETY: Explorer passes a live structure.
        let verb = unsafe { info.as_ref() }.ok_or(E_FAIL)?.lpVerb.0 as usize;
        // the number of the command, or a pointer to a name of one that is not ours
        if verb != 0 {
            return Err(E_FAIL.into());
        }
        pin(&self.chosen.borrow());
        Ok(())
    }

    fn GetCommandString(
        &self,
        id: usize,
        kind: u32,
        _: *const u32,
        name: PSTR,
        most: u32,
    ) -> windows_core::Result<()> {
        if id != 0 || kind != GCS_VERBW || name.is_null() {
            return Err(E_NOTIMPL.into());
        }
        let wide: Vec<u16> = VERB.encode_utf16().chain([0]).collect();
        if wide.len() > most as usize {
            return Err(E_FAIL.into());
        }
        // SAFETY: with GCS_VERBW the buffer takes `most` wide characters.
        unsafe { std::ptr::copy_nonoverlapping(wide.as_ptr(), name.0.cast::<u16>(), wide.len()) };
        Ok(())
    }
}
