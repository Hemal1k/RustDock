//! The button of the removable drives: shown while a USB stick, card or outer disk is
//! connected; its menu opens the volumes and ejects a device, as the icon of Windows does.

use super::{Dock, Part};
use logic::text::{is_czech, t, t1};
use shell::programs;
use system::drives::{self, Device};
use ui::CONTROL_RADIUS;
use ui::{MenuItem, Rect};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_TOPMOST, MessageBoxW};
use windows::core::{HSTRING, Result};

/// The size of the sign of the button.
const SIGN: f32 = 15.0;

/// The sign of the button: the eject sign, its triangle outlined with round corners, its bar full; 15 in the middle of
/// `r` (16 units).
pub(super) fn paint_sign(p: &ui::Painter, r: Rect, c: ui::Color) {
    let (x, y) = (r.x + (r.w - SIGN) / 2.0, r.y + (r.h - SIGN) / 2.0);
    let k = SIGN / 16.0;
    let at = |px: f32, py: f32| (x + px * k, y + py * k);
    let triangle = rounded(&[at(8.0, 2.8), at(13.2, 9.2), at(2.8, 9.2)], k);
    p.outline_shape(&triangle, (1.25 * k).max(1.0), c);
    let bar = Rect::new(x + 2.4 * k, y + 11.2 * k, 11.2 * k, 2.4 * k);
    p.fill(bar, 1.2 * k, c);
}

/// The corners of a polygon rounded by `r`: the points of one closed path (a quadratic curve stands in for each arc).
fn rounded(points: &[(f32, f32)], r: f32) -> Vec<(f32, f32)> {
    let n = points.len();
    let mut out = vec![];
    for i in 0..n {
        let (before, corner, after) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
        let unit = |to: (f32, f32)| {
            let (dx, dy) = (to.0 - corner.0, to.1 - corner.1);
            let l = (dx * dx + dy * dy).sqrt();
            (dx / l, dy / l)
        };
        let (u0, u1) = (unit(before), unit(after));
        let half = (u0.0 * u1.0 + u0.1 * u1.1).clamp(-1.0, 1.0).acos() / 2.0;
        let cut = r / half.tan();
        let a = (corner.0 + u0.0 * cut, corner.1 + u0.1 * cut);
        let b = (corner.0 + u1.0 * cut, corner.1 + u1.1 * cut);
        for step in 0..=8 {
            let t = step as f32 / 8.0;
            let q = 1.0 - t;
            out.push((
                q * q * a.0 + 2.0 * q * t * corner.0 + t * t * b.0,
                q * q * a.1 + 2.0 * q * t * corner.1 + t * t * b.1,
            ));
        }
    }
    out
}

/// The glyph (15) with 5 on each side: the same 10 between it and the icons beside it as between tray icons.
const WIDTH: f32 = 25.0;

impl Dock {
    /// The width of the button, 0 while it is not shown.
    pub(super) fn usb_width(&self) -> f32 {
        let s = &self.look().settings;
        // the top bar has the system icons
        let on_bar = s.top_bar && s.dock_position != 3 && s.sys_icons_on_bar;
        if s.show_removable && !on_bar && !self.removable.borrow().is_empty() {
            WIDTH
        } else {
            0.0
        }
    }

    pub(super) fn draw_usb(&self) -> Result<()> {
        let Some(l) = self.layers() else {
            return Ok(());
        };
        let (Some(layer), Some(r)) = (&l.usb, l.places.usb) else {
            return Ok(());
        };
        let (ui, r) = (self.window.ui(), Rect::new(0.0, 0.0, r.w, r.h));
        let colors = ui.palette();
        layer.draw(ui, |p| {
            self.fade
                .hover()
                .fill(p, Part::Usb, r, CONTROL_RADIUS, colors.hover);
            paint_sign(p, r, colors.text);
        })
    }

    /// Each device with its volumes to open, ejecting it, and the device settings.
    pub(super) fn drives_menu(&self) -> Vec<MenuItem> {
        let mut items = vec![];
        for device in drives::now() {
            items.push(MenuItem::heading(' ', device.name.clone()));
            for v in &device.volumes {
                let free = v
                    .free
                    .map(|f| format!("  ·  {}", t1("{0} free", drives::size(f, is_czech()))))
                    .unwrap_or_default();
                let root = v.root.clone();
                items.push(MenuItem::new(
                    '\u{E838}',
                    format!("{}{free}", t1("Open {0}", &v.label)),
                    move || programs::open(&root, "", false),
                ));
            }
            let me = self.me.get().cloned().unwrap_or_default();
            items.push(MenuItem::new('\u{F847}', t("Eject"), move || {
                drives::eject(&device);
                watch_eject(device.clone());
                if let Some(d) = me.upgrade() {
                    let _ = d.update_status();
                }
            }));
            items.push(MenuItem::line());
        }
        items.push(MenuItem::new('\u{E713}', t("Device settings"), || {
            programs::open("ms-settings:connecteddevices", "", false);
        }));
        items
    }
}

/// After 5 seconds: a device still connected is in use (a message of Windows, a dialog would not fit into the dock).
fn watch_eject(device: Device) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(5));
        if drives::now().iter().any(|d| d.number == device.number) {
            let text = t1(
                "{0} is in use and cannot be ejected. Close the files and apps that use it and try again.",
                &device.name,
            );
            // SAFETY: a plain call on this thread.
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(text),
                    &HSTRING::from(t("Eject")),
                    MB_ICONINFORMATION | MB_TOPMOST,
                )
            };
        }
    });
}
