//! Eşleştirme kodu ve eşleşmiş cihazlar. Anahtarların kendisi değil, özeti saklanır.
use crate::config::sha;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// Kod yalnızca bilgisayarda kod ekranı açıkken geçerlidir; ekran kapalıyken ağdan kod denenemez.
const OPEN: Duration = Duration::from_secs(120);

/// Cihazın kendini tanıtabildiği adlar; başkası yazılmaz.
const KINDS: [&str; 4] = ["iPhone", "iPad", "Android", "Bilgisayar"];

/// Cihaz listesinde gösterilenler. `cihazlar.json` dosyasındadır; `devices.json` eski sürümler de okuyabilsin diye aynı kalır.
#[derive(Default)]
struct Info { name: String, kind: String, added: u64, seen: u64, saved: u64, ip: String }

fn now() -> u64 { SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

/// Yarıda kesilirse eski dosya kalır.
fn put(path: &Path, v: Value) -> bool {
    let temp = path.with_extension("json.tmp");
    let r = std::fs::write(&temp, v.to_string()).and_then(|_| std::fs::rename(&temp, path));
    if let Err(e) = &r { crate::log(&format!("Eşleşme kaydedilemedi: {e}")); }
    r.is_ok()
}

pub struct Pairing { shown: Option<Instant>, path: PathBuf, devices: Vec<String>, info: HashMap<String, Info>, pub code: String, wrong: u32, locked: Option<Instant> }

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0; N];
    getrandom::fill(&mut b).expect("Windows rastgele sayı üretemedi");
    b
}

/// OBS sunucusu için, parolası hiç yoksa.
pub fn secret() -> String { random::<8>().iter().map(|b| format!("{b:02x}")).collect() }

fn new_code() -> String { format!("{:06}", u64::from_le_bytes(random()) % 1_000_000) }

impl Pairing {
    pub fn load(path: PathBuf) -> Pairing {
        let devices = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.as_array().map(|a| a.iter().filter_map(|d| d.as_str().map(String::from)).collect())).unwrap_or_default();
        let file = std::fs::read_to_string(path.with_file_name("cihazlar.json")).ok().and_then(|s| serde_json::from_str::<Map<String, Value>>(&s).ok()).unwrap_or_default();
        let get = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
        let info = file.iter().map(|(id, v)| (id.clone(), Info { name: get(v, "name"), kind: get(v, "kind"), added: v["added"].as_u64().unwrap_or(0), seen: v["seen"].as_u64().unwrap_or(0), saved: v["seen"].as_u64().unwrap_or(0), ip: String::new() })).collect();
        Pairing { shown: None, path, devices, info, code: new_code(), wrong: 0, locked: None }
    }

    /// Kod ekranı şu anda bilgisayarda görünüyor.
    pub fn show(&mut self) { self.shown = Some(Instant::now()); }

    pub fn count(&self) -> usize { self.devices.len() }

    pub fn known(&self, token: &str) -> bool { !token.is_empty() && self.devices.contains(&sha(token)) }

    /// Eşleşmiş cihazdan istek geldi. Son görülme en çok saatte bir diske yazılır.
    pub fn saw(&mut self, token: &str, kind: &str, ip: String) {
        let i = self.info.entry(sha(token)).or_default();
        i.seen = now();
        if i.ip != ip { i.ip = ip; }
        let new = KINDS.contains(&kind) && i.kind != kind;
        if new { i.kind = kind.into(); }
        if new || i.seen.saturating_sub(i.saved) > 3600 { self.store_info(); }
    }

    /// Bilgisayardaki cihaz listesi. Özetin yalnızca başı gösterilir.
    pub fn list(&self) -> Value {
        let (none, now) = (Info::default(), now());
        self.devices.iter().map(|d| {
            let i = self.info.get(d).unwrap_or(&none);
            json!({ "id": &d[..d.len().min(16)], "name": i.name, "kind": i.kind, "added": i.added, "seen": i.seen, "ip": i.ip, "on": !i.ip.is_empty() && now.saturating_sub(i.seen) < 20 })
        }).collect()
    }

    fn find(&self, id: &str) -> Result<String, &'static str> {
        self.devices.iter().find(|d| id.len() >= 16.min(d.len()) && !id.is_empty() && d.starts_with(id)).cloned().ok_or("Cihaz bulunamadı")
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), &'static str> {
        let (d, name) = (self.find(id)?, name.trim());
        if name.chars().count() > 30 || name.chars().any(char::is_control) { return Err("Ad en fazla 30 harf olabilir"); }
        self.info.entry(d).or_default().name = name.into();
        if self.store_info() { Ok(()) } else { Err("Ad kaydedilemedi") }
    }

    pub fn forget(&mut self, id: &str) -> Result<(), &'static str> {
        let d = self.find(id)?;
        self.devices.retain(|x| *x != d);
        self.info.remove(&d);
        crate::log("Bir cihazın eşleşmesi silindi.");
        self.store_info();
        if self.store() { Ok(()) } else { Err("Cihaz çıkarıldı ama dosyaya yazılamadı; panel yeniden açılınca geri gelebilir") }
    }

    pub fn forget_all(&mut self) { self.devices.clear(); self.info.clear(); self.store(); self.store_info(); }

    fn store_info(&mut self) -> bool {
        let devices = &self.devices;
        self.info.retain(|d, _| devices.contains(d));
        for i in self.info.values_mut() { i.saved = i.seen; }
        let all: Map<String, Value> = self.info.iter().map(|(d, i)| (d.clone(), json!({ "name": i.name, "kind": i.kind, "added": i.added, "seen": i.seen }))).collect();
        put(&self.path.with_file_name("cihazlar.json"), all.into())
    }

    fn store(&self) -> bool { put(&self.path, self.devices.clone().into()) }

    pub fn pair(&mut self, given: &str) -> Result<String, (u16, &'static str)> {
        if self.locked.is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
            return Err((429, "Çok fazla deneme. Bir dakika bekle."));
        }
        if self.shown.is_none_or(|t| t.elapsed() > OPEN) { return Err((403, "Bilgisayarda PanDeck simgesine tıkla; kod ekranı açıkken eşleşebilirsin.")); }
        let digits: String = given.chars().filter(char::is_ascii_digit).collect();
        if digits != self.code {
            self.wrong += 1;
            if self.wrong >= 5 {
                self.locked = Some(Instant::now());
                self.wrong = 0;
                self.code = new_code();
            }
            return Err((403, "Kod yanlış. Bilgisayardaki son kodu gir."));
        }
        let token: String = random::<24>().iter().map(|b| format!("{b:02x}")).collect();
        self.devices.push(sha(&token));
        self.info.insert(sha(&token), Info { added: now(), ..Info::default() });
        self.store();
        self.store_info();
        self.wrong = 0;
        self.code = new_code();
        crate::log("Yeni cihaz eşleşti.");
        Ok(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pairs_and_locks() {
        let dir = std::env::temp_dir().join(format!("deck-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("devices.json");
        let mut p = Pairing::load(path.clone());
        let old = p.code.clone();
        assert_eq!(p.pair(&old).unwrap_err().0, 403); // ekran kapalı
        p.show();
        let token = p.pair(&format!("{} {}", &old[..3], &old[3..])).unwrap();
        assert!(p.known(&token) && !p.known("") && !p.known("x"));
        assert!(Pairing::load(path.clone()).known(&token));
        for _ in 0..5 { assert_eq!(p.pair("1").unwrap_err().0, 403); }
        let code = p.code.clone();
        assert_eq!(p.pair(&code).unwrap_err().0, 429);
        // İkinci cihaz: ad ver, tek başına sil, diğeri kalsın.
        p.locked = None;
        let second = p.pair(&code).unwrap();
        p.saw(&second, "iPad", "192.168.1.5".into());
        p.saw(&second, "<b>", "192.168.1.5".into());
        let id = p.list()[1]["id"].as_str().unwrap().to_string();
        assert_eq!((p.list()[1]["kind"].as_str(), p.list()[1]["on"].as_bool(), p.list()[0]["on"].as_bool()), (Some("iPad"), Some(true), Some(false)));
        p.rename(&id, " Salon ").unwrap();
        assert!(p.rename(&id, &"a".repeat(31)).is_err() && p.rename("", "x").is_err() && p.forget("").is_err() && p.forget(&id[..4]).is_err());
        let mut p = Pairing::load(path.clone());
        assert_eq!((p.list()[1]["name"].as_str(), p.list()[1]["on"].as_bool()), (Some("Salon"), Some(false)));
        p.forget(&id).unwrap();
        let mut p = Pairing::load(path.clone());
        assert!(p.known(&token) && !p.known(&second) && p.count() == 1);
        p.forget_all();
        assert!(!Pairing::load(path.clone()).known(&token));
        let _ = std::fs::remove_dir_all(dir);
    }
}
