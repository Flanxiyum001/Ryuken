//! Small plain facts: dates, the time in words, and reading a forecast.
use crate::state::City;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sky { Sun, Partly, Cloud, Fog, Rain, Snow, Storm }
#[derive(Clone, PartialEq, Debug)]
pub struct Forecast { pub temp: f64, pub code: i64, pub high: f64, pub low: f64, pub hours: Vec<(u32, f64)> }

pub fn sky(code: i64) -> (Sky, &'static str) {
    match code {
        0 => (Sky::Sun, "Clear"), 1..=2 => (Sky::Partly, "Some cloud"), 3 => (Sky::Cloud, "Overcast"), 4..=48 => (Sky::Fog, "Fog"), 49..=57 => (Sky::Rain, "Drizzle"),
        58..=67 => (Sky::Rain, "Rain"), 68..=77 => (Sky::Snow, "Snow"), 78..=82 => (Sky::Rain, "Showers"), 83..=86 => (Sky::Snow, "Snow showers"), _ => (Sky::Storm, "Thunderstorm"),
    }
}
/// Open-Meteo: free, no key, no account. Only the chosen city's coordinates are sent.
pub fn forecast_url(c: &City, fahrenheit: bool) -> String {
    format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&timezone=auto&forecast_days=2&current=temperature_2m,weather_code&hourly=temperature_2m&daily=temperature_2m_max,temperature_2m_min&temperature_unit={}", c.lat, c.lon, if fahrenheit { "fahrenheit" } else { "celsius" })
}
pub fn city_url(name: &str) -> String {
    let q: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    format!("https://geocoding-api.open-meteo.com/v1/search?name={q}&count=5")
}
pub fn read_forecast(text: &str) -> Option<Forecast> {
    let d: Value = serde_json::from_str(text).ok()?;
    let (times, temps) = (d["hourly"]["time"].as_array()?, d["hourly"]["temperature_2m"].as_array()?);
    // Times come back in the city's own zone, so compare them as text.
    let now = d["current"]["time"].as_str()?.get(..13)?;
    let from = times.iter().position(|t| t.as_str().and_then(|t| t.get(..13)).is_some_and(|t| t >= now)).unwrap_or(0);
    let hours: Vec<_> = (0..6).filter_map(|i| { let k = from + i * 2; Some((times.get(k)?.as_str()?.get(11..13)?.parse().ok()?, temps.get(k)?.as_f64()?)) }).collect();
    Some(Forecast { temp: d["current"]["temperature_2m"].as_f64()?, code: d["current"]["weather_code"].as_i64()?, high: d["daily"]["temperature_2m_max"][0].as_f64()?, low: d["daily"]["temperature_2m_min"][0].as_f64()?, hours })
}
pub fn read_cities(text: &str) -> Option<Vec<City>> {
    let d: Value = serde_json::from_str(text).ok()?;
    Some(d["results"].as_array().map(|a| a.iter().filter_map(|x| Some(City { name: ["name", "admin1", "country_code"].iter().filter_map(|k| x[*k].as_str()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "), lat: x["latitude"].as_f64()?, lon: x["longitude"].as_f64()? })).collect()).unwrap_or_default())
}

const ONES: [&str; 12] = ["twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven"];
const STEPS: [&str; 12] = ["", "five past", "ten past", "quarter past", "twenty past", "twenty-five past", "half past", "twenty-five to", "twenty to", "quarter to", "ten to", "five to"];
pub fn in_words(h: u32, m: u32) -> String {
    let step = ((m as f32 / 5.0).round() as u32) as usize;
    let hour = ONES[((h + (step > 6) as u32) % 12) as usize];
    if step % 12 == 0 { format!("{hour} o’clock") } else { format!("{} {hour}", STEPS[step]) }
}
/// Days in the month, and how many blank cells come before the 1st in a Monday-first grid.
pub fn month(y: i32, m: u32) -> (u32, u32) {
    let days = match m { 2 => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
    // Sakamoto's method, Sunday = 0.
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][m as usize - 1];
    let y = if m < 3 { y - 1 } else { y };
    let sunday = (y + y / 4 - y / 100 + y / 400 + t + 1).rem_euclid(7) as u32;
    (days, (sunday + 6) % 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn words() { for (h, m, w) in [(0, 0, "twelve o’clock"), (9, 14, "quarter past nine"), (9, 58, "ten o’clock"), (23, 45, "quarter to twelve"), (12, 32, "half past twelve"), (12, 33, "twenty-five to one")] { assert_eq!(in_words(h, m), w) } }
    #[test] fn months() { assert_eq!(month(2024, 2), (29, 3)); assert_eq!(month(2026, 12), (31, 1)); assert_eq!(month(2027, 1), (31, 4)); assert_eq!(month(1900, 2).0, 28) }
    #[test] fn forecast_reads_from_the_current_hour() {
        let times: Vec<_> = (0..48).map(|i| format!("\"2026-05-{:02}T{:02}:00\"", 1 + i / 24, i % 24)).collect();
        let temps: Vec<_> = (0..48).map(|i| i.to_string()).collect();
        let f = read_forecast(&format!(r#"{{"current":{{"time":"2026-05-01T21:15","temperature_2m":18.4,"weather_code":61}},"hourly":{{"time":[{}],"temperature_2m":[{}]}},"daily":{{"temperature_2m_max":[22],"temperature_2m_min":[11]}}}}"#, times.join(","), temps.join(","))).unwrap();
        assert_eq!(f.hours, [(21, 21.0), (23, 23.0), (1, 25.0), (3, 27.0), (5, 29.0), (7, 31.0)]);
        assert_eq!(sky(f.code).0, Sky::Rain);
        assert_eq!(read_forecast("{}"), None);
    }
    #[test] fn cities() { assert_eq!(read_cities(r#"{"results":[{"name":"Porto","admin1":"Porto","country_code":"PT","latitude":41.1,"longitude":-8.6}]}"#).unwrap()[0].name, "Porto, Porto, PT"); assert_eq!(read_cities("{}"), Some(vec![])); assert!(city_url("São Paulo&x").contains("name=S%C3%A3o%20Paulo%26x&")) }
}
