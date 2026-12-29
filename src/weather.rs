//! Hava durumu: Open-Meteo'dan (hesap ve anahtar istemez). Yalnızca açık sayfada şehri seçilmiş bir hava
//! widget'ı varken sorulur; dışarıya şehrin koordinatından başka bilgi gitmez.
use crate::Lock;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Foundation::Uri;
use windows::Web::Http::{Filters::HttpBaseProtocolFilter, HttpClient};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

struct Entry { at: Instant, busy: bool, ok: bool, view: Value }
static CACHE: Mutex<Option<HashMap<String, Entry>>> = Mutex::new(None);

/// Kendi iş parçacığında çağrılır; Windows çağrısı orada beklenir.
fn get(url: &str) -> Result<Value, String> {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let run = || -> windows::core::Result<String> {
        // Hava sunucusunun sıkıştırılmış cevabını Windows açamıyor (0x80072f8f); cevap zaten 1 KB.
        let plain = HttpBaseProtocolFilter::new()?;
        plain.SetAutomaticDecompression(false)?;
        plain.SetAllowUI(false)?;
        Ok(HttpClient::Create(&plain)?.GetStringAsync(&Uri::CreateUri(&HSTRING::from(url))?)?.join()?.to_string_lossy())
    };
    serde_json::from_str(&run().map_err(|e| format!("{:#010x} {}", e.code().0, e.message()))?).map_err(|e| e.to_string())
}

fn slim(v: &Value) -> Option<Value> {
    let (c, d) = (&v["current"], &v["daily"]);
    let round = |x: &Value| x.as_f64().map(|n| n.round() as i64);
    let days: Vec<Value> = d["time"].as_array()?.iter().enumerate().map(|(i, t)| json!({ "date": t, "code": d["weather_code"][i], "max": round(&d["temperature_2m_max"][i]), "min": round(&d["temperature_2m_min"][i]) })).collect();
    Some(json!({ "temp": round(&c["temperature_2m"])?, "feels": round(&c["apparent_temperature"]), "code": c["weather_code"], "day": c["is_day"] != 0,
        "wind": round(&c["wind_speed_10m"]), "humidity": round(&c["relative_humidity_2m"]), "days": days }))
}

/// Son bilinen hava; eskidiyse arka planda yenilenir. İlk cevap gelene kadar `wait` döner.
pub fn now(lat: f64, lon: f64) -> Value {
    let key = format!("{lat:.2},{lon:.2}");
    let mut cache = CACHE.held();
    let all = cache.get_or_insert_with(HashMap::new);
    let e = all.entry(key.clone()).or_insert(Entry { at: Instant::now(), busy: false, ok: false, view: json!({ "wait": true }) });
    let first = e.view["wait"] == true;
    if !e.busy && (first || e.at.elapsed() > Duration::from_secs(if e.ok { 900 } else { 60 })) {
        e.busy = true;
        std::thread::spawn(move || {
            let url = format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.2}&longitude={lon:.2}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5&timezone=auto");
            let answer = get(&url).and_then(|v| slim(&v).ok_or("beklenmeyen cevap".into()));
            if let Err(why) = &answer { crate::log(&format!("Hava durumu alınamadı: {why}")); }
            if let Some(e) = CACHE.held().as_mut().and_then(|c| c.get_mut(&key)) {
                e.busy = false;
                e.at = Instant::now();
                e.ok = answer.is_ok();
                match answer { Ok(v) => e.view = v, Err(_) if e.view["temp"].is_null() => e.view = json!({ "error": "Hava durumu alınamadı" }), Err(_) => {} }
            }
        });
    }
    e.view.clone()
}

fn encode(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }

pub fn cities(name: &str) -> Result<Value, String> {
    let name = name.trim();
    if name.chars().count() < 2 || name.chars().count() > 60 { return Err("Şehrin adını yaz".into()); }
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=6&language=tr&format=json", encode(name));
    let (tx, rx) = channel();
    std::thread::spawn(move || { let _ = tx.send(get(&url)); });
    let v = rx.recv_timeout(Duration::from_secs(8)).ok().and_then(Result::ok).ok_or("Şehir aranamadı. Bilgisayarın internetini kontrol et.")?;
    Ok(v["results"].as_array().into_iter().flatten().filter_map(|c| {
        let clean = |k: &str| c[k].as_str().unwrap_or("").chars().filter(|c| !c.is_control() && *c != '|').take(40).collect::<String>();
        let (lat, lon) = (c["latitude"].as_f64()?, c["longitude"].as_f64()?);
        let detail = [clean("admin1"), clean("country")].into_iter().filter(|s| !s.is_empty() && *s != clean("name")).collect::<Vec<_>>().join(", ");
        Some(json!({ "name": clean("name"), "detail": detail, "option": format!("{}|{lat:.2}|{lon:.2}", clean("name")) }))
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_answer() {
        let v = json!({ "current": { "temperature_2m": -0.4, "apparent_temperature": 7.6, "weather_code": 3, "is_day": 0, "wind_speed_10m": 11.2, "relative_humidity_2m": 84 },
            "daily": { "time": ["2026-12-29"], "weather_code": [61], "temperature_2m_max": [14.1], "temperature_2m_min": [8.0] } });
        let s = slim(&v).unwrap();
        assert_eq!((s["temp"].clone(), s["day"].clone(), s["days"][0]["max"].clone()), (json!(0), json!(false), json!(14)));
        assert!(slim(&json!({})).is_none());
        assert_eq!(encode("Iğdır&a"), "I%C4%9Fd%C4%B1r%26a");
    }
}
