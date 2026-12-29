//! Eşleştirme kodu ve eşleşmiş cihazlar. Anahtarların kendisi değil, özeti saklanır.
use crate::config::sha;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Kod yalnızca bilgisayarda kod ekranı açıkken geçerlidir; ekran kapalıyken ağdan kod denenemez.
const OPEN: Duration = Duration::from_secs(120);

pub struct Pairing { shown: Option<Instant>, path: PathBuf, devices: Vec<String>, pub code: String, wrong: u32, locked: Option<Instant> }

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
        Pairing { shown: None, path, devices, code: new_code(), wrong: 0, locked: None }
    }

    /// Kod ekranı şu anda bilgisayarda görünüyor.
    pub fn show(&mut self) { self.shown = Some(Instant::now()); }

    pub fn count(&self) -> usize { self.devices.len() }

    pub fn known(&self, token: &str) -> bool { !token.is_empty() && self.devices.contains(&sha(token)) }

    pub fn forget_all(&mut self) { self.devices.clear(); self.store(); }

    fn store(&self) {
        if let Err(e) = {
            let temp = self.path.with_extension("json.tmp"); // yarıda kesilirse eski liste kalsın
            std::fs::write(&temp, serde_json::Value::from(self.devices.clone()).to_string()).and_then(|_| std::fs::rename(&temp, &self.path))
        } {
            crate::log(&format!("Eşleşme kaydedilemedi: {e}"));
        }
    }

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
        self.store();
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
        let path = std::env::temp_dir().join(format!("deck-test-{}.json", std::process::id()));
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
        p.forget_all();
        assert!(!Pairing::load(path.clone()).known(&token));
        let _ = std::fs::remove_file(path);
    }
}
