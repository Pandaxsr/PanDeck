//! Hızlı not. Bütün cihazlar ve masaüstü aynı notu görür; `not.txt` dosyasında durur.
use serde_json::{json, Value};
use std::path::PathBuf;

const MAX: usize = 4000;
pub struct Note { path: PathBuf, text: String, rev: u64 }

impl Note {
    pub fn load(path: PathBuf) -> Note {
        let text = std::fs::read_to_string(&path).unwrap_or_default().chars().take(MAX).collect();
        Note { path, text, rev: 1 }
    }
    pub fn view(&self) -> Value { json!({ "text": self.text, "rev": self.rev }) }

    /// Not bu arada başka cihazdan değiştiyse yazmaz (false); cihaz iki yazıyı birleştirip yeniden gönderir.
    pub fn save(&mut self, input: &Value) -> Result<bool, String> {
        let text = input["text"].as_str().ok_or("Geçersiz istek")?.replace("\r\n", "\n");
        if text.chars().count() > MAX || text.chars().any(|c| c.is_control() && c != '\n' && c != '\t') { return Err(format!("Not en çok {MAX} karakter olabilir.")); }
        if text == self.text { return Ok(true); }
        if input["rev"] != self.rev { return Ok(false); }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &text).and_then(|_| std::fs::rename(&tmp, &self.path)).map_err(|e| format!("Not kaydedilemedi: {e}"))?;
        self.text = text;
        self.rev += 1;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saves_and_detects_conflict() {
        let path = std::env::temp_dir().join(format!("pandeck-not-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut n = Note::load(path.clone());
        assert_eq!(n.save(&json!({ "text": "bir\r\niki", "rev": 1 })), Ok(true));
        assert_eq!(n.view(), json!({ "text": "bir\niki", "rev": 2 }));
        assert_eq!(n.save(&json!({ "text": "eski", "rev": 1 })), Ok(false));
        assert!(n.save(&json!({ "text": "a\u{7}", "rev": 2 })).is_err() && n.save(&json!({ "text": "a".repeat(4001), "rev": 2 })).is_err() && n.save(&json!({})).is_err());
        assert_eq!(Note::load(path.clone()).view()["text"], "bir\niki");
        let _ = std::fs::remove_file(path);
    }
}
