//! The weather of a chosen city among the status icons, from the free service Open-Meteo (only while it is switched on),
//! the place is looked up once for each city, the weather every 30 minutes. Without a city it is the weather where the PC
//! is, when the user allowed the location (asked for when the weather is turned on, nowhere else).

use logic::text::{t, t1};
use serde_json::Value;

/// The line of the weather now for the settings (empty before it came).
static TIP: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn tip() -> String {
    TIP.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

pub fn set_tip(text: &str) {
    *TIP.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = text.to_string();
}

/// The user has just answered the question about the location: the weather without a city is read again at once.
static ANSWERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn answered() {
    ANSWERED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn take_answered() -> bool {
    ANSWERED.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// What the status icons show: the sign and "12 °C", and the line of the tooltip and the settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Weather {
    pub glyph: Option<char>,
    pub text: String,
    pub tip: String,
    /// What the window of the weather shows.
    pub forecast: Option<Forecast>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

impl Sky {
    /// From the weather codes of WMO, which the service uses.
    fn of(code: i64) -> Sky {
        match code {
            0 | 1 => Sky::Clear,
            2 => Sky::Partly,
            3 => Sky::Cloudy,
            45 | 48 => Sky::Fog,
            71..=77 | 85 | 86 => Sky::Snow,
            95.. => Sky::Storm,
            _ => Sky::Rain,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Sky::Clear => "clear",
            Sky::Partly => "partly cloudy",
            Sky::Cloudy => "cloudy",
            Sky::Fog => "fog",
            Sky::Rain => "rain",
            Sky::Snow => "snow",
            Sky::Storm => "storm",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hour {
    /// Seconds on the clock of the place.
    pub at: i64,
    pub temp: f64,
    pub sky: Sky,
    pub light: bool,
    /// How likely rain is, in percent.
    pub rain: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub day: i64,
    pub low: f64,
    pub high: f64,
    pub sky: Sky,
    pub rain: i64,
}

/// The weather now, every third of the next hours, and the week.
#[derive(Clone, Debug, PartialEq)]
pub struct Forecast {
    pub temp: f64,
    pub feels: f64,
    pub wind: f64,
    pub humidity: f64,
    pub sky: Sky,
    pub light: bool,
    /// What the sun does next: whether it rises, and when.
    pub sun: Option<(bool, i64)>,
    pub hours: Vec<Hour>,
    pub days: Vec<Day>,
}

const ASKED: &str = "current=temperature_2m,weather_code,apparent_temperature,relative_humidity_2m,wind_speed_10m,is_day\
    &hourly=temperature_2m,weather_code,precipitation_probability,is_day\
    &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset\
    &timezone=auto&forecast_days=7&forecast_hours=24";
/// Every which hour is shown.
const STEP: usize = 3;

/// The answer of the forecast; an hour or a day that misses something is left out.
fn forecast(text: &str) -> Option<Forecast> {
    let json: Value = serde_json::from_str(text).ok()?;
    let (now, hourly, daily) = (&json["current"], &json["hourly"], &json["daily"]);
    let time = |v: &Value| v.as_str().and_then(crate::weather_window::moment);
    let times = |v: &Value| v["time"].as_array().map_or(0, Vec::len);
    let hour = |i: usize| {
        Some(Hour {
            at: time(&hourly["time"][i])?,
            temp: hourly["temperature_2m"][i].as_f64()?,
            sky: Sky::of(hourly["weather_code"][i].as_i64()?),
            light: hourly["is_day"][i].as_i64() != Some(0),
            rain: hourly["precipitation_probability"][i].as_i64().unwrap_or(0),
        })
    };
    let day = |i: usize| {
        Some(Day {
            day: time(&daily["time"][i])? / logic::date::DAY,
            low: daily["temperature_2m_min"][i].as_f64()?,
            high: daily["temperature_2m_max"][i].as_f64()?,
            sky: Sky::of(daily["weather_code"][i].as_i64()?),
            rain: daily["precipitation_probability_max"][i]
                .as_i64()
                .unwrap_or(0),
        })
    };
    // sunrise and sunset of today and tomorrow: the first one still to come
    let at = time(&now["time"]);
    let sun = (0..times(daily).min(2))
        .flat_map(|i| [(true, &daily["sunrise"][i]), (false, &daily["sunset"][i])])
        .filter_map(|(rises, v)| Some((rises, time(v)?)))
        .find(|(_, when)| at.is_some_and(|at| *when > at));
    let temp = now["temperature_2m"].as_f64()?;
    Some(Forecast {
        temp,
        feels: now["apparent_temperature"].as_f64().unwrap_or(temp),
        wind: now["wind_speed_10m"].as_f64().unwrap_or(0.0),
        humidity: now["relative_humidity_2m"].as_f64().unwrap_or(0.0),
        sky: Sky::of(now["weather_code"].as_i64()?),
        light: now["is_day"].as_i64() != Some(0),
        sun,
        hours: (0..times(hourly)).step_by(STEP).filter_map(hour).collect(),
        days: (0..times(daily)).filter_map(day).collect(),
    })
}

/// "Praha, Hlavní město Praha, Česko" and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub label: String,
    pub lat: f64,
    pub lon: f64,
}

/// The places of the answer of the geocoding, each label once.
fn places(text: &str) -> Vec<Place> {
    let Ok(json) = serde_json::from_str::<Value>(text) else {
        return vec![];
    };
    let mut list: Vec<Place> = vec![];
    for r in json["results"].as_array().into_iter().flatten() {
        let part = |key: &str| r[key].as_str().map(str::trim).filter(|p| !p.is_empty());
        let mut parts: Vec<&str> = vec![];
        for p in ["name", "admin1", "country"].into_iter().filter_map(part) {
            if !parts.contains(&p) {
                parts.push(p);
            }
        }
        let label = parts.join(", ");
        let (Some(lat), Some(lon)) = (r["latitude"].as_f64(), r["longitude"].as_f64()) else {
            continue;
        };
        if !list.iter().any(|p| p.label == label) {
            list.push(Place { label, lat, lon });
        }
    }
    list
}

/// Places whose name starts with the text, in the language of the app. Waits for the service: not on the thread of the
/// windows.
pub fn search(name: &str, count: usize) -> Vec<Place> {
    let name = name.trim();
    if name.chars().count() < 2 {
        return vec![];
    }
    let language = if logic::text::is_czech() { "cs" } else { "en" };
    let escaped = name
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect::<String>();
    let address = format!(
        "https://geocoding-api.open-meteo.com/v1/search?count={count}&language={language}&name={escaped}"
    );
    system::web::get_text(&address).map_or(vec![], |text| places(&text))
}

/// The signs of the weather among the status icons: a clear sky, or not.
pub const SIGNS: [char; 2] = ['\u{E706}', '\u{E753}'];

/// The place of the city ("Name, Region, Country" chosen from the suggestions: that region, several towns share a name).
pub fn place_of(city: &str) -> Option<Place> {
    let first = city.split(',').map(str::trim).find(|p| !p.is_empty())?;
    let found = search(first, 10);
    let same = found
        .iter()
        .find(|p| p.label.eq_ignore_ascii_case(city.trim()));
    same.or(found.first()).cloned()
}

/// The weather now at a place. Waits for the service: not on the thread of the windows.
pub fn now(city: &str, place: &Place) -> Weather {
    let address = format!(
        "https://api.open-meteo.com/v1/forecast?{ASKED}&latitude={}&longitude={}",
        place.lat, place.lon
    );
    let Some(all) = system::web::get_text(&address)
        .ok()
        .and_then(|text| forecast(&text))
    else {
        return failed();
    };
    let temp = all.temp.round() as i64;
    Weather {
        glyph: Some(SIGNS[usize::from(all.sky != Sky::Clear)]),
        text: format!("{temp} °C"),
        tip: format!("{city}: {temp} °C, {}", t(all.sky.name())),
        forecast: Some(all),
    }
}

/// The weather where the PC is, by the location of Windows. Waits: not on the thread of the windows.
pub fn here() -> Weather {
    if system::location::access() != system::location::Access::Allowed {
        return Weather {
            tip: t("Enter a city, or allow the location for Rust Dock in Windows.").into(),
            ..Weather::default()
        };
    }
    match system::location::position() {
        Some((lat, lon)) => {
            let label = t("Current location").to_string();
            now(&label.clone(), &Place { label, lat, lon })
        }
        None => Weather {
            tip: t("The location could not be found. Enter a city.").into(),
            ..Weather::default()
        },
    }
}

pub fn not_found(city: &str) -> Weather {
    Weather {
        tip: t1("City not found: {0}", city),
        ..Weather::default()
    }
}

pub fn failed() -> Weather {
    Weather {
        tip: t("The weather could not be loaded.").into(),
        ..Weather::default()
    }
}

#[cfg(test)]
const EXAMPLE: &str = include_str!("../tests/forecast.json");

#[cfg(test)]
pub fn example() -> Forecast {
    forecast(EXAMPLE).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_of_the_service() {
        let found = r#"{"results":[
            {"name":"Plzeň","admin1":"Plzeňský kraj","country":"Česko","latitude":49.74747,"longitude":13.37759},
            {"name":"Plzeň","admin1":"Plzeňský kraj","country":"Česko","latitude":1.0,"longitude":2.0},
            {"name":"Praha","admin1":"Praha","country":"Česko","latitude":50.08,"longitude":14.42}]}"#;
        let list = places(found);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].label, "Plzeň, Plzeňský kraj, Česko");
        assert_eq!(list[1].label, "Praha, Česko");
        assert!(places("{}").is_empty());
    }

    #[test]
    fn forecast_of_the_service() {
        let w = example();
        assert_eq!(
            (w.temp, w.feels, w.sky, w.light),
            (6.9, 3.7, Sky::Cloudy, false)
        );
        assert_eq!((w.hours.len(), w.days.len()), (8, 7));
        assert_eq!(w.hours[1].at - w.hours[0].at, 3 * 3600);
        assert_eq!((w.days[3].sky, w.days[2].rain), (Sky::Snow, 80));
        // at two in the night the sunrise is next
        let (rises, at) = w.sun.unwrap();
        assert!(rises && at % logic::date::DAY == 8 * 3600 + 60);
        // the service may leave everything but the temperature out
        let bare =
            r#"{"current":{"time":"2026-12-05T10:00","temperature_2m":-2.6,"weather_code":71}}"#;
        let w = forecast(bare).unwrap();
        assert_eq!((w.sky, w.sun, w.hours.len()), (Sky::Snow, None, 0));
        assert!(forecast("{}").is_none() && forecast("<html>").is_none());
        assert_eq!(crate::weather_window::moment("2026-13-01T00:00"), None);
    }
}
