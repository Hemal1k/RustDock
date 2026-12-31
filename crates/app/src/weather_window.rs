//! The weather in detail, opened by its sign among the status icons: now, the next hours, the week. It shows what the
//! last reading brought (see `weather`), it never asks the service itself.

use crate::weather::{Forecast, Sky};
use logic::date::{DAY, weekday};
use logic::text::{t, t1};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use ui::anchor::Side;
use ui::*;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::core::Result;

const WIDTH: f32 = 372.0;
const MARGIN: f32 = 12.0;
/// Now: the picture, the temperature and the place, under them four values.
const NOW: f32 = 142.0;
const HOURS: f32 = 104.0;
const ROW: f32 = 32.0;
const FOOT: f32 = 24.0;
const GAP: f32 = 8.0;

const TEMP: Style = Style::new(Font::Semibold, 32.0, Align::Start);
const NAME: Style = Style::new(Font::Semibold, 14.0, Align::Start);
const LINE: Style = Style::new(Font::Text, 13.0, Align::Start);
const VALUE: Style = Style::new(Font::Semibold, 13.0, Align::Middle);
const SMALL: Style = Style::new(Font::Text, 11.0, Align::Middle);
const RIGHT: Style = Style::new(Font::Text, 13.0, Align::End);

pub struct WeatherWindow {
    window: Rc<Window>,
    side: Cell<Side>,
    layer: RefCell<Option<Layer>>,
    /// The name of the place and its weather.
    shown: RefCell<Option<(String, Forecast)>>,
    at: Cell<POINT>,
}

impl WeatherWindow {
    pub fn new(ui: &Rc<Ui>) -> Result<Rc<WeatherWindow>> {
        let me = Rc::new(WeatherWindow {
            window: Window::new(ui, "Weather", WindowKind::Popup)?,
            side: Cell::default(),
            layer: RefCell::default(),
            shown: RefCell::default(),
            at: Cell::default(),
        });
        let weak: Weak<dyn Handler> = Rc::downgrade(&me) as Weak<WeatherWindow>;
        me.window.set_handler(weak);
        Ok(me)
    }

    pub fn set_side(&self, side: Side) {
        self.side.set(side);
    }

    pub fn shown(&self) -> bool {
        self.window.visible()
    }

    pub fn close_now(&self) {
        if self.window.visible() {
            self.window.hide();
        }
    }

    pub fn toggle(&self, at: POINT, place: String, weather: Forecast) -> Result<()> {
        if self.window.visible() {
            self.window.hide();
            return Ok(());
        }
        self.at.set(at);
        *self.shown.borrow_mut() = Some((place, weather));
        self.place()?;
        let from = self.side.get().come_from(24.0 * self.window.scale());
        let speed = self.window.ui().speed();
        self.window
            .show_coming((from.X, from.Y), 220.0 * speed, false);
        self.window.activate();
        Ok(())
    }

    /// A new reading came while it is open; without one it closes.
    pub fn refresh(&self, now: Option<(String, Forecast)>) -> Result<()> {
        if !self.window.visible() {
            return Ok(());
        }
        if now.is_none() {
            self.window.hide();
        }
        *self.shown.borrow_mut() = now;
        self.place()
    }

    fn place(&self) -> Result<()> {
        let at = self.at.get();
        let (work, scale) = monitor_work_area(Some(at));
        let height = match &*self.shown.borrow() {
            Some((_, w)) => height(w),
            None => return Ok(()),
        };
        let px = |v: f32| (v * scale).round() as i32;
        let rect = self
            .side
            .get()
            .rect(at, px(WIDTH), px(height), work, px(10.0));
        self.window.place(rect);
        let layer = Layer::new(self.window.ui(), WIDTH, height, scale)?;
        self.window.clear()?;
        self.window.add(&layer.visual()?)?;
        *self.layer.borrow_mut() = Some(layer);
        self.redraw()
    }

    fn redraw(&self) -> Result<()> {
        let (layer, shown) = (self.layer.borrow(), self.shown.borrow());
        let (Some(layer), Some((place, w))) = (layer.as_ref(), shown.as_ref()) else {
            return Ok(());
        };
        let ui = self.window.ui();
        let c = ui.palette();
        layer.draw(ui, |p| paint(p, place, w, &c))
    }

    fn handle(&self, e: Event) -> Result<()> {
        match e {
            Event::Key(VK_ESCAPE, _) | Event::Close => self.window.hide(),
            Event::Active(false) if self.window.focus_lost_early() => {}
            Event::Active(false) => self.window.hide(),
            Event::Scale => self.place()?,
            Event::Theme => self.redraw()?,
            _ => {}
        }
        Ok(())
    }
}

impl Handler for WeatherWindow {
    fn event(&self, e: Event) {
        if let Err(err) = self.handle(e) {
            crate::diag::error("weather", &err.to_string());
        }
    }
}

fn height(w: &Forecast) -> f32 {
    let mut h = MARGIN + NOW + GAP + HOURS;
    if !w.days.is_empty() {
        h += GAP + w.days.len() as f32 * ROW + 12.0;
    }
    h + FOOT + 6.0
}

/// A picture without the window, for comparing.
#[cfg(test)]
pub fn picture(gfx: &Gfx, w: &Forecast, c: &Palette, back: Color) -> Result<Pixels> {
    gfx.off_screen(WIDTH, height(w), 1.5, back, |p| paint(p, "Praha", w, c))
}

fn degrees(t: f64) -> String {
    format!("{}°", t.round() as i64)
}

fn paint(p: &Painter, place: &str, w: &Forecast, c: &Palette) {
    let card = |r: Rect| {
        p.fill(r, CARD_RADIUS, card_fill(c));
        p.outline(r, CARD_RADIUS, card_stroke(c));
    };
    let wide = WIDTH - 2.0 * MARGIN;
    let now = Rect::new(MARGIN, MARGIN, wide, NOW);
    card(now);
    paint_sky(
        p,
        Rect::new(now.x + 14.0, now.y + 14.0, 60.0, 60.0),
        w.sky,
        w.light,
        c,
    );
    let x = now.x + 90.0;
    p.text(
        &format!("{} °C", w.temp.round() as i64),
        Rect::new(x, now.y + 10.0, 130.0, 42.0),
        TEMP,
        c.text,
    );
    let mut what = t(w.sky.name()).to_string();
    if let Some(d) = w.days.first() {
        what = format!("{what} · {} / {}", degrees(d.high), degrees(d.low));
    }
    let rest = now.x + now.w - 14.0 - x;
    p.text(&what, Rect::new(x, now.y + 54.0, rest, 20.0), LINE, c.text2);
    // the place at the right of the temperature
    let name = Rect::new(x + 118.0, now.y + 20.0, rest - 118.0, 22.0);
    p.text(
        place,
        name,
        Style::new(NAME.font, NAME.size, Align::End),
        c.text,
    );
    let mut values = vec![
        ("Feels like", format!("{} °C", w.feels.round() as i64)),
        ("Wind", format!("{} km/h", w.wind.round() as i64)),
        ("Humidity", format!("{} %", w.humidity.round() as i64)),
    ];
    if let Some((rises, at)) = w.sun {
        let what = if rises { "Sunrise" } else { "Sunset" };
        values.push((what, crate::calendar::clock(at)));
    }
    let part = (now.w - 16.0) / values.len() as f32;
    p.fill(
        Rect::new(now.x + 12.0, now.y + 86.0, now.w - 24.0, 1.0),
        0.0,
        c.divider,
    );
    for (i, (name, value)) in values.iter().enumerate() {
        let x = now.x + 8.0 + i as f32 * part;
        p.text(value, Rect::new(x, now.y + 93.0, part, 20.0), VALUE, c.text);
        p.text(
            t(name),
            Rect::new(x, now.y + 113.0, part, 18.0),
            SMALL,
            c.text2,
        );
    }
    let hours = Rect::new(MARGIN, now.y + NOW + GAP, wide, HOURS);
    card(hours);
    let part = (hours.w - 12.0) / w.hours.len().max(1) as f32;
    for (i, h) in w.hours.iter().enumerate() {
        let x = hours.x + 6.0 + i as f32 * part;
        let line = |y: f32| Rect::new(x, hours.y + y, part, 18.0);
        let when = if i == 0 {
            t("Now").to_string()
        } else {
            crate::calendar::clock(h.at)
        };
        p.text(&when, line(8.0), SMALL, c.text2);
        paint_sky(
            p,
            Rect::new(x + (part - 26.0) / 2.0, hours.y + 28.0, 26.0, 26.0),
            h.sky,
            h.light,
            c,
        );
        p.text(&degrees(h.temp), line(57.0), VALUE, c.text);
        if h.rain >= 5 {
            p.text(&format!("{} %", h.rain), line(77.0), SMALL, rain_color(c));
        }
    }
    let low = w.days.iter().map(|d| d.low).fold(f64::MAX, f64::min);
    let high = w.days.iter().map(|d| d.high).fold(f64::MIN, f64::max);
    let top = hours.y + HOURS + GAP;
    if !w.days.is_empty() {
        card(Rect::new(
            MARGIN,
            top,
            wide,
            w.days.len() as f32 * ROW + 12.0,
        ));
    }
    let names = crate::calendar::day_names();
    for (i, d) in w.days.iter().enumerate() {
        let r = Rect::new(MARGIN + 14.0, top + 6.0 + i as f32 * ROW, wide - 28.0, ROW);
        let name = if i == 0 {
            t("Today")
        } else {
            &names[weekday(d.day) as usize]
        };
        p.text(name, Rect::new(r.x, r.y, 56.0, r.h), LINE, c.text);
        paint_sky(
            p,
            Rect::new(r.x + 62.0, r.y + 5.0, 22.0, 22.0),
            d.sky,
            true,
            c,
        );
        if d.rain >= 5 {
            let at = Rect::new(r.x + 88.0, r.y, 44.0, r.h);
            p.text(&format!("{} %", d.rain), at, SMALL, rain_color(c));
        }
        p.text(
            &degrees(d.low),
            Rect::new(r.x + 134.0, r.y, 34.0, r.h),
            RIGHT,
            c.text2,
        );
        // from the lowest to the highest temperature of the week, the part of this day in colour
        let bar = Rect::new(r.x + 180.0, r.y + r.h / 2.0 - 2.0, r.w - 180.0 - 44.0, 4.0);
        p.fill(bar, 2.0, c.divider);
        let span = (high - low).max(1.0);
        let from = ((d.low - low) / span) as f32 * bar.w;
        let long = (((d.high - d.low) / span) as f32 * bar.w).max(4.0);
        let from = from.min(bar.w - long);
        p.fill(Rect::new(bar.x + from, bar.y, long, 4.0), 2.0, c.accent);
        p.text(
            &degrees(d.high),
            Rect::new(r.x + r.w - 38.0, r.y, 38.0, r.h),
            RIGHT,
            c.text,
        );
    }
    // the service asks to be named (CC BY 4.0)
    let foot = Rect::new(MARGIN, height(w) - FOOT - 3.0, wide, FOOT);
    p.text(
        &t1("Weather data by {0}", "Open-Meteo.com"),
        foot,
        SMALL,
        c.text3,
    );
}

fn rain_color(c: &Palette) -> Color {
    Color(if c.light { 0xFF00_5FB7 } else { 0xFF6C_B8F6 })
}

/// The picture of the weather in the square `r`: opaque colours, its shapes lie over each other.
fn paint_sky(p: &Painter, r: Rect, sky: Sky, light: bool, c: &Palette) {
    let s = r.w;
    let at = |x: f32, y: f32| (r.x + x * s, r.y + y * s);
    let disc = |x: f32, y: f32, radius: f32, color: Color| {
        let (x, y) = at(x, y);
        let k = radius * s;
        p.fill(Rect::new(x - k, y - k, 2.0 * k, 2.0 * k), k, color);
    };
    let amber = Color(if c.light { 0xFFF2_A100 } else { 0xFFFF_C83D });
    let sun = |x: f32, y: f32, radius: f32| {
        disc(x, y, radius, amber);
        for i in 0..8 {
            let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let ray = |k: f32| at(x + cos * radius * k, y + sin * radius * k);
            p.polyline(&[ray(1.4), ray(1.75)], (s * 0.055).max(1.0), amber);
        }
    };
    let moon = |x: f32, y: f32, size: f32| {
        let (x, y) = at(x, y);
        p.moon(Rect::new(x, y, size * s, size * s), amber);
    };
    let cloud = |dy: f32, color: Color| {
        disc(0.30, 0.56 + dy, 0.16, color);
        disc(0.52, 0.45 + dy, 0.23, color);
        disc(0.75, 0.57 + dy, 0.15, color);
        let (x, y) = at(0.30, 0.52 + dy);
        p.fill(Rect::new(x, y, 0.45 * s, 0.20 * s), 0.0, color);
    };
    let grey = Color(if c.light { 0xFF8E_9BAB } else { 0xFFC3_CCD8 });
    let dark = Color(if c.light { 0xFF6F_7C8C } else { 0xFF9A_A6B5 });
    let thin = (s * 0.06).max(1.2);
    match sky {
        Sky::Clear if light => sun(0.5, 0.5, 0.24),
        Sky::Clear => moon(0.16, 0.16, 0.68),
        Sky::Partly => {
            if light {
                sun(0.66, 0.32, 0.17);
            } else {
                moon(0.5, 0.02, 0.46);
            }
            cloud(0.12, grey);
        }
        Sky::Cloudy => cloud(0.02, grey),
        Sky::Fog => {
            cloud(-0.12, grey);
            for (y, from, to) in [(0.74, 0.16, 0.78), (0.88, 0.26, 0.88)] {
                p.polyline(&[at(from, y), at(to, y)], thin, dark);
            }
        }
        Sky::Rain => {
            cloud(-0.10, grey);
            for x in [0.34, 0.54, 0.74] {
                p.polyline(&[at(x, 0.74), at(x - 0.07, 0.92)], thin, rain_color(c));
            }
        }
        Sky::Snow => {
            cloud(-0.10, grey);
            for (x, y) in [(0.32, 0.76), (0.52, 0.90), (0.72, 0.76)] {
                disc(x, y, 0.05, rain_color(c));
            }
        }
        Sky::Storm => {
            cloud(-0.10, dark);
            let bolt = [(0.54, 0.60), (0.42, 0.78), (0.54, 0.78), (0.46, 0.96)];
            p.polyline(&bolt.map(|(x, y)| at(x, y)), thin * 1.2, amber);
        }
    }
}

/// The start of the hour or the day of the service ("2026-12-31T08:01"), in seconds.
pub fn moment(text: &str) -> Option<i64> {
    let (day, time) = text.split_once('T').unwrap_or((text, "00:00"));
    let mut parts = day.splitn(3, '-').map(|n| n.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1970..3000).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let (hour, minute) = time.split_once(':')?;
    let (hour, minute): (i64, i64) = (hour.parse().ok()?, minute.get(..2)?.parse().ok()?);
    let days = logic::date::Date::new(y as _, m as _, d as _).days();
    ((0..24).contains(&hour) && (0..60).contains(&minute))
        .then_some(days * DAY + hour * 3600 + minute * 60)
}
