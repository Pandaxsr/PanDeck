//! Bilgisayardan cihazlara gönderilen yazı ve dosyalar. Yalnızca bilgisayardaki "Telefona gönder" sayfasından eklenir;
//! cihaz kendisine gönderilmeyen hiçbir dosyayı isteyemez. Dosyalar ayar klasöründe bekler; bir gün sonra veya program kapanınca silinir.
use crate::Lock;
use serde_json::{json, Value};
use std::fs::File;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LIFE: Duration = Duration::from_secs(24 * 3600);
const MOST: usize = 30;
const SPACE: u64 = 4 << 30;
const LONGEST: usize = 10_000;
/// Tarayıcıda küçük resmi gösterilen türler; gerisi yalnızca indirilir.
const IMAGES: &[(&str, &str)] = &[("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("png", "image/png"), ("gif", "image/gif"), ("webp", "image/webp"), ("heic", "image/heic")];

enum What { Text(String), File { path: PathBuf, name: String, size: u64 } }
struct Item { n: u64, key: String, to: String, what: What, made: Instant, seen: bool, hidden: Vec<String> }
impl Drop for Item { fn drop(&mut self) { if let What::File { path, .. } = &self.what { let _ = std::fs::remove_file(path); } } }
impl Item {
    fn is_for(&self, owner: &str) -> bool { owner.starts_with(&self.to) && !self.hidden.iter().any(|h| h == owner) }
}
static ITEMS: Mutex<Vec<Item>> = Mutex::new(Vec::new());

pub fn folder() -> PathBuf { crate::data_dir().join("giden") }

/// Alıcı boşsa bütün cihazlardır; değilse cihaz listesindeki kısa kimliktir.
pub fn valid_target(to: &str) -> bool { to.is_empty() || to.len() == 16 && to.bytes().all(|b| b.is_ascii_hexdigit()) }

fn add(to: &str, what: What) -> Result<(), String> {
    let mut key = [0u8; 16];
    getrandom::fill(&mut key).map_err(|_| "Gönderilemedi")?;
    let mut items = ITEMS.held();
    items.retain(|i| i.made.elapsed() < LIFE);
    while items.len() >= MOST { items.remove(0); }
    // Numara saattir: program yeniden açılınca da büyür, cihaz yeni geleni ayırt eder.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let n = items.last().map_or(now, |i| now.max(i.n + 1));
    items.push(Item { n, key: key.iter().map(|b| format!("{b:02x}")).collect(), to: to.into(), what, made: Instant::now(), seen: false, hidden: vec![] });
    Ok(())
}

pub fn text(text: &str, to: &str) -> Result<(), String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > LONGEST { return Err("Yazı boş veya çok uzun".into()); }
    if !valid_target(to) { return Err("Cihaz bulunamadı".into()); }
    add(to, What::Text(text.into()))
}

/// Eklenemezse dosya geride kalmaz: `What` düşerken silinmez, o yüzden burada silinir.
pub fn file(path: PathBuf, name: &str, size: u64, to: &str) -> Result<(), String> {
    add(to, What::File { path: path.clone(), name: name.into(), size }).inspect_err(|_| { let _ = std::fs::remove_file(path); })
}

pub fn has_room(size: u64) -> bool {
    let mut items = ITEMS.held();
    items.retain(|i| i.made.elapsed() < LIFE);
    size.saturating_add(items.iter().map(|i| if let What::File { size, .. } = i.what { size } else { 0 }).sum()) <= SPACE
}

fn image(name: &str) -> Option<&'static str> {
    let kind = name.rsplit_once('.')?.1.to_ascii_lowercase();
    IMAGES.iter().find(|i| i.0 == kind).map(|i| i.1)
}

fn escape(name: &str) -> String {
    name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Cihazdaki son öğenin numarası; yenisi gelince cihaz haber verir.
pub fn latest(owner: &str) -> u64 { ITEMS.held().iter().filter(|i| i.is_for(owner) && i.made.elapsed() < LIFE).map(|i| i.n).max().unwrap_or(0) }

pub fn view(owner: &str) -> Value {
    let mut items = ITEMS.held();
    items.retain(|i| i.made.elapsed() < LIFE);
    let list: Vec<Value> = items.iter_mut().rev().filter(|i| i.is_for(owner)).map(|i| {
        i.seen = true;
        let ago = i.made.elapsed().as_secs();
        match &i.what {
            What::Text(t) => json!({ "n": i.n, "ago": ago, "text": t }),
            What::File { name, size, .. } => json!({ "n": i.n, "ago": ago, "name": name, "size": size, "image": image(name).is_some(), "url": format!("/gelen/{}/{}", i.key, escape(name)) }),
        }
    }).collect();
    json!({ "items": list })
}

/// Cihaz yalnızca kendi listesinden kaldırır; öğe tek cihaza gönderilmişse silinir.
pub fn hide(n: u64, owner: &str) {
    let mut items = ITEMS.held();
    items.retain_mut(|i| {
        if i.n != n || !i.is_for(owner) { return true; }
        i.hidden.push(owner.into());
        i.to.is_empty()
    });
}

/// Bilgisayardaki sayfanın listesi.
pub fn list() -> Value {
    let mut items = ITEMS.held();
    items.retain(|i| i.made.elapsed() < LIFE);
    items.iter().rev().map(|i| {
        let (name, size) = match &i.what { What::Text(t) => (t.chars().take(120).collect::<String>(), None), What::File { name, size, .. } => (name.clone(), Some(*size)) };
        json!({ "n": i.n, "name": name, "size": size, "to": i.to, "seen": i.seen, "ago": i.made.elapsed().as_secs() })
    }).collect()
}

pub fn remove(n: u64) { ITEMS.held().retain(|i| i.n != n); }
/// Eşleşmesi silinen cihaza gönderilenler beklemez.
pub fn forget(device: &str) { ITEMS.held().retain(|i| i.to != device); }
pub fn clear() { ITEMS.held().clear(); }

/// Anahtar yalnızca öğenin gönderildiği cihaza söylenir; tahmin edilemez. (dosya, boy, resim türü, kaçışlı ad)
pub fn open(key: &str) -> Option<(File, u64, Option<&'static str>, String)> {
    let items = ITEMS.held();
    let i = items.iter().find(|i| i.key == key && i.made.elapsed() < LIFE)?;
    let What::File { path, name, size } = &i.what else { return None };
    Some((File::open(path).ok()?, *size, image(name), escape(name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_target_sees_it() {
        let (a, b) = ("a".repeat(64), "b".repeat(64));
        text("hepsine", "").unwrap();
        text("yalniz a", &a[..16]).unwrap();
        let seen = |o: &str| view(o)["items"].as_array().unwrap().iter().map(|i| i["text"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!((seen(&a), seen(&b)), (vec!["yalniz a".to_string(), "hepsine".into()], vec!["hepsine".to_string()]));
        let n = view(&a)["items"][0]["n"].as_u64().unwrap();
        assert!(latest(&a) == n && latest(&b) < n);
        hide(n, &b);
        assert_eq!(seen(&a).len(), 2);
        hide(latest(&b), &b);
        assert_eq!((seen(&a).len(), seen(&b).len()), (2, 0));
        text("b icin", &b[..16]).unwrap();
        forget(&b[..16]);
        assert_eq!((seen(&a).len(), seen(&b).len()), (2, 0));
        assert!(text(" ", "").is_err() && text("x", "a").is_err() && text("x", "../../../../../..").is_err());
        assert_eq!((escape("ş a\"\r\n.jpg").as_str(), image("a.JPG"), image("a.svg"), image("a.html")), ("%C5%9F%20a%22%0D%0A.jpg", Some("image/jpeg"), None, None));
        clear();
    }
}
