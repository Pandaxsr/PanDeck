//! Tek dokunuşla sırayla yapılan işler. Aynı anda yalnızca biri çalışır; tuşa yeniden basılınca durur.
use crate::config::{kind_of, text, Action, Step};
use crate::{apps, front, keys, layout, mic, mixer, obs, output, share, Lock};
use serde_json::{json, Map, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MAX: usize = 12;
/// Bir adımda yapılabilecekler. Güç işlemleri onay istediği için yoktur.
pub const KINDS: [&str; 10] = ["keys", "open", "app", "obs", "output", "mic", "mute", "share", "layout", "wait"];
/// Az önce açılan programın hazır olması en çok bu kadar beklenir.
const PATIENCE: Duration = Duration::from_secs(25);
const STOPPED: &str = "durduruldu";

struct Run { key: String, label: String, number: u64, at: usize, total: usize, alone: bool, stop: bool, end: Option<(Instant, Option<String>)> }
static RUN: Mutex<Option<Run>> = Mutex::new(None);

pub fn wait(value: &str) -> Option<Duration> {
    value.parse::<f64>().ok().filter(|s| (0.1..=60.0).contains(s)).map(Duration::from_secs_f64)
}

/// "ac" ve "kapat" o anki durum ne olursa olsun aynı sonucu verir; boşsa durum değişir.
pub fn to(source: &Map<String, Value>) -> Option<bool> { match text(source, "to") { "ac" => Some(true), "kapat" => Some(false), _ => None } }

pub fn to_ok(source: &Map<String, Value>) -> bool {
    let fits = match kind_of(source) { "mic" | "mute" => true, "obs" => ["record", "mic", "stream", "replay", "source"].contains(&text(source, "obs")), _ => false };
    match source.get("to") { None => true, Some(v) => fits && (v == "ac" || v == "kapat") }
}

fn change(f: impl FnOnce(&mut Run)) { if let Some(r) = RUN.held().as_mut() { f(r); } }

/// Süren sırayı durdurur (tuşlar değişince).
pub fn stop() { change(|r| r.stop = true); }

/// Bekleme sırasında da durdurulabilir.
fn go_on(paused: &dyn Fn() -> bool) -> Result<(), String> {
    if paused() { return Err("panel bilgisayarda duraklatıldı".into()); }
    if RUN.held().as_ref().is_some_and(|r| r.stop) { Err(STOPPED.into()) } else { Ok(()) }
}

fn sleep(time: Duration, paused: &dyn Fn() -> bool) -> Result<(), String> {
    let until = Instant::now() + time;
    loop {
        go_on(paused)?;
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() { return Ok(()); }
        std::thread::sleep(left.min(Duration::from_millis(100)));
    }
}

/// Önceki adım bir şey açtıysa hazır olana kadar yeniden bakar.
fn ready(opened: bool, paused: &dyn Fn() -> bool, look: impl Fn() -> Result<(), String>) -> Result<(), String> {
    let start = Instant::now();
    loop {
        match look() {
            Err(_) if opened && start.elapsed() < PATIENCE => sleep(Duration::from_millis(400), paused)?,
            r => return r,
        }
    }
}

fn one(step: &Step, opened: &mut bool, paused: &dyn Fn() -> bool) -> Result<(), String> {
    let source = &step.source;
    match &step.action {
        Action::Wait(t) => sleep(*t, paused),
        _ if std::env::var_os("DECK_STEPS_DRY").is_some() => { crate::log(&format!("Adım denemesi: {}", Value::Object(source.clone()))); Ok(()) }
        Action::Open(t) => { *opened = true; apps::open(t) }
        Action::Keys(k) => { ready(*opened, paused, || front::reachable(text(source, "option")))?; keys::send(k) }
        Action::Obs => { ready(*opened && obs::enabled(), paused, obs::ready)?; obs::press(source, to(source)).map(|_| ()) }
        Action::Layout(l) => { *opened = true; layout::apply(l, &|| go_on(paused)) }
        Action::Output(o) => output::press(o),
        Action::Mic => mic::press(to(source)),
        Action::Mute(p) => mixer::press(p, to(source)),
        Action::Share(p) => { ready(*opened, paused, || front::reachable(&format!("arka:{p}")))?; share::press(p) }
        _ => Err("bu iş sırada yapılamaz".into()),
    }
}

fn all(steps: &[Step], paused: &dyn Fn() -> bool) -> Result<(), String> {
    let mut opened = false;
    for (i, step) in steps.iter().enumerate() {
        change(|r| r.at = i + 1);
        go_on(paused)?;
        one(step, &mut opened, paused).map_err(|e| if e == STOPPED || steps.len() == 1 && matches!(step.action, Action::Layout(_)) { e } else { format!("{}. adım: {e}", i + 1) })?;
        if i + 1 < steps.len() { sleep(Duration::from_millis(150), paused)?; } // programlar öne geçmeye yetişsin
    }
    Ok(())
}

/// Sıra arka planda yürür; cihaz sonucu canlı durumdan öğrenir. Dönen sayı bu çalıştırmanın numarasıdır, durdurmada 0.
pub fn press(key: &str, label: &str, steps: Vec<Step>, paused: impl Fn() -> bool + Send + 'static) -> Result<u64, String> {
    let mut run = RUN.held();
    let mut number = 1;
    if let Some(r) = run.as_mut() {
        number = r.number + 1;
        if r.end.is_none() {
            if r.key != key { return Err(format!("önce \"{}\" bitsin", r.label)); }
            r.stop = true;
            return Ok(0);
        }
    }
    let alone = matches!(&steps[..], [Step { action: Action::Layout(_), .. }]); // tuşun kendisi bir düzen; adım sayısı anlamsız
    *run = Some(Run { key: key.into(), label: label.into(), number, at: 1, total: steps.len(), alone, stop: false, end: None });
    drop(run);
    let label = label.to_string();
    std::thread::spawn(move || {
        apps::init_com();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| all(&steps, &paused))).unwrap_or_else(|_| Err("beklenmeyen hata".into()));
        if let Err(e) = &result { crate::log(&format!("{label}: {e}")); }
        change(|r| r.end = Some((Instant::now(), result.err())));
    });
    Ok(number)
}

/// Süren sıranın kaçıncı adımda olduğu; bitince hata birkaç yoklama boyunca kalır.
pub fn states() -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(r) = RUN.held().as_ref() {
        match &r.end {
            None => { out.insert(r.key.clone(), json!({ "state": "active", "label": if r.alone { "Diziliyor".into() } else { format!("{} / {}", r.at, r.total) }, "run": r.number })); }
            Some((when, error)) if when.elapsed() < Duration::from_secs(15) => { out.insert(r.key.clone(), json!({ "state": "", "run": r.number, "ended": true, "error": error })); }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn step(s: &str) -> Step { Step::new(&serde_json::from_str(s).unwrap()).unwrap() }
    fn finish() -> Value {
        for _ in 0..100 {
            let s = states().values().next().cloned().unwrap();
            if s["ended"] == true { return s; }
            std::thread::sleep(Duration::from_millis(30));
        }
        panic!("bitmedi");
    }
    #[test]
    fn waits() {
        for ok in ["1", "0.5", "60"] { assert!(wait(ok).is_some(), "{ok}"); }
        for bad in ["", "0", "-1", "61", "NaN", "inf", "1e9", "iki"] { assert!(wait(bad).is_none(), "{bad}"); }
    }
    #[test]
    fn order_stop_and_errors() {
        let short = || vec![step(r#"{"wait":"0.1"}"#), step(r#"{"wait":"0.1"}"#)];
        let long = || vec![step(r#"{"wait":"0.1"}"#), step(r#"{"wait":"30"}"#)];
        press("a", "A", short(), || false).unwrap();
        assert_eq!(finish()["error"], Value::Null);
        // Sürerken başka sıra başlamaz, aynı tuş durdurur.
        let n = press("a", "A", long(), || false).unwrap();
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(states()["a"], json!({ "state": "active", "label": "2 / 2", "run": n }));
        assert_eq!(press("b", "B", short(), || false), Err("önce \"A\" bitsin".into()));
        assert_eq!(press("a", "A", long(), || false), Ok(0));
        assert_eq!(finish()["error"], STOPPED);
        // Hatada sonraki adımlar yapılmaz.
        press("c", "C", vec![step(r#"{"keys":"a","option":"YokBoyle.exe"}"#), step(r#"{"wait":"30"}"#)], || false).unwrap();
        assert_eq!(finish()["error"], "1. adım: YokBoyle önde değil");
        press("d", "D", long(), || true).unwrap();
        assert_eq!(finish()["error"], "panel bilgisayarda duraklatıldı");
    }
}
