//! Yapılacaklar listesi. Bütün cihazlar aynı listeyi görür; `liste.json` dosyasında durur.
use serde_json::{json, Value};
use std::path::PathBuf;

pub struct Todo { path: PathBuf, items: Vec<(u64, String, bool)>, next: u64 }

impl Todo {
    pub fn load(path: PathBuf) -> Todo {
        let raw: Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
        let items: Vec<_> = raw.as_array().into_iter().flatten().filter_map(|i| i["text"].as_str().map(|t| (t.to_string(), i["done"] == true))).enumerate().map(|(i, (t, d))| (i as u64 + 1, t, d)).collect();
        Todo { path, next: items.len() as u64 + 1, items }
    }

    pub fn view(&self) -> Value { json!({ "items": self.items.iter().map(|(id, t, d)| json!({ "id": id, "text": t, "done": d })).collect::<Vec<_>>() }) }

    pub fn change(&mut self, input: &Value) -> Result<(), String> {
        let before = self.items.clone();
        let id = input["id"].as_u64().unwrap_or(0);
        match input["op"].as_str().unwrap_or("") {
            "add" => {
                let text = input["text"].as_str().unwrap_or("").trim();
                if text.is_empty() || text.chars().count() > 120 || text.chars().any(char::is_control) { return Err("Yazı boş veya çok uzun".into()); }
                if self.items.len() >= 50 { return Err("Liste dolu. Bitenleri sil.".into()); }
                self.items.push((self.next, text.into(), false));
                self.next += 1;
            }
            "set" => { if let Some(i) = self.items.iter_mut().find(|i| i.0 == id) { i.2 = input["done"] == true; } }
            "clear" => self.items.retain(|i| !i.2),
            _ => return Err("Geçersiz istek".into()),
        }
        let raw: Value = self.items.iter().map(|(_, t, d)| json!({ "text": t, "done": d })).collect();
        let temp = self.path.with_extension("tmp");
        std::fs::write(&temp, raw.to_string()).and_then(|_| std::fs::rename(&temp, &self.path)).map_err(|e| { self.items = before; format!("Kaydedilemedi: {e}") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_list() {
        let path = std::env::temp_dir().join(format!("deck-liste-{}.json", std::process::id()));
        let mut t = Todo::load(path.clone());
        t.change(&json!({ "op": "add", "text": " Kurgu " })).unwrap();
        t.change(&json!({ "op": "add", "text": "Render" })).unwrap();
        t.change(&json!({ "op": "set", "id": 1, "done": true })).unwrap();
        for bad in [json!({ "op": "add", "text": " " }), json!({ "op": "add", "text": "x".repeat(121) }), json!({ "op": "x" })] { assert!(t.change(&bad).is_err()); }
        let mut again = Todo::load(path.clone());
        assert_eq!(again.items, [(1, "Kurgu".to_string(), true), (2, "Render".to_string(), false)]);
        again.change(&json!({ "op": "clear" })).unwrap();
        assert_eq!(again.items.len(), 1);
        let _ = std::fs::remove_file(path);
    }
}
