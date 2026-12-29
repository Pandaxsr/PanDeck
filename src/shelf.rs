//! Yalnızca masaüstünde duran widget'ların verisi: geri sayım, hızlı başlat (`raf.json`) ve Windows'un son dosyalar listesi.
//! Sayfa dosya yolu göndermez; yalnızca buradaki listeden bir sıra numarası seçer.
use crate::{apps, Lock};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

const DAYS: usize = 12;
const APPS: usize = 24;
const FILES: usize = 12;
/// Tıklanınca açılmak yerine çalışacak dosyalar listeye girmez.
const RUNS: &[&str] = &["exe", "com", "bat", "cmd", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "msi", "msp", "msc", "scr", "pif", "cpl", "reg", "jar", "py", "pyw", "lnk", "url", "appref-ms", "application", "ahk", "sh"];

struct Item { id: u64, name: String, target: String }
struct Shelf { path: PathBuf, next: u64, days: Vec<(u64, String, String)>, apps: Vec<Item>, files: Vec<Item>, seen: Option<(usize, u64)> }
static SHELF: Mutex<Option<Shelf>> = Mutex::new(None);
static PICKING: AtomicBool = AtomicBool::new(false);

/// "2027-01-31" gerçek bir gün mü?
fn is_date(s: &str) -> bool {
    let p: Vec<u32> = s.split('-').filter_map(|p| p.parse().ok()).collect();
    let [y, m, d] = p[..] else { return false };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match m { 2 => 28 + leap as u32, 4 | 6 | 9 | 11 => 30, _ => 31 };
    s.len() == 10 && s.bytes().all(|c| c.is_ascii_digit() || c == b'-') && (2000..2200).contains(&y) && (1..=12).contains(&m) && (1..=last).contains(&d)
}
fn is_name(s: &str) -> bool { !s.trim().is_empty() && s.chars().count() <= 60 && !s.chars().any(char::is_control) }

impl Shelf {
    fn load(path: PathBuf) -> Shelf {
        let raw: Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
        let pairs = |list: &str, second: &str| -> Vec<(String, String)> { raw[list].as_array().into_iter().flatten().filter_map(|i| Some((i["name"].as_str()?.to_string(), i[second].as_str()?.to_string()))).filter(|p| is_name(&p.0)).collect() };
        let mut s = Shelf { path, next: 1, days: vec![], apps: vec![], files: vec![], seen: None };
        for (n, d) in pairs("days", "date").into_iter().filter(|p| is_date(&p.1)).take(DAYS) { let id = s.id(); s.days.push((id, n, d)); }
        for (name, target) in pairs("apps", "target").into_iter().filter(|p| !p.1.is_empty()).take(APPS) { let id = s.id(); s.apps.push(Item { id, name, target }); }
        s
    }
    fn id(&mut self) -> u64 { self.next += 1; self.next }
    fn save(&self) -> Result<(), String> {
        let raw = json!({ "days": self.days.iter().map(|d| json!({ "name": d.1, "date": d.2 })).collect::<Vec<_>>(), "apps": self.apps.iter().map(|a| json!({ "name": a.name, "target": a.target })).collect::<Vec<_>>() });
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&raw).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, &self.path)).map_err(|e| format!("Kaydedilemedi: {e}"))
    }
    fn add_day(&mut self, name: &str, date: &str) -> Result<(), String> {
        if !is_name(name) { return Err("Bir ad yaz (en çok 60 harf).".into()); }
        if !is_date(date) { return Err("Bir gün seç.".into()); }
        if self.days.len() >= DAYS { return Err(format!("En çok {DAYS} geri sayım olur. Eskilerden birini sil.")); }
        let id = self.id();
        self.days.push((id, name.trim().into(), date.into()));
        self.save()
    }
    fn add_app(&mut self, name: String, target: String) -> Result<(), String> {
        if self.apps.iter().any(|a| a.target.eq_ignore_ascii_case(&target)) { return Err("Bu zaten ekli.".into()); }
        if self.apps.len() >= APPS { return Err(format!("En çok {APPS} kısayol olur. Birini çıkar.")); }
        let id = self.id();
        self.apps.push(Item { id, name: name.chars().take(60).collect(), target });
        self.save()
    }
    fn days(&self) -> Value { json!({ "items": self.days.iter().map(|d| json!({ "id": d.0, "name": d.1, "date": d.2 })).collect::<Vec<_>>() }) }
    fn apps(&self) -> Value { json!({ "items": self.apps.iter().map(|a| json!({ "id": a.id, "name": a.name, "icon": format!("b{}", a.id) })).collect::<Vec<_>>() }) }
    fn files(&self) -> Value {
        json!({ "items": self.files.iter().map(|f| { let p = Path::new(&f.target); json!({ "id": f.id, "name": f.name, "folder": p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy(), "icon": format!("d.{}", ending(p)) }) }).collect::<Vec<_>>() })
    }
}

fn with<T>(f: impl FnOnce(&mut Shelf) -> Result<T, String>) -> Result<T, String> { SHELF.held().as_mut().ok_or("Henüz hazır değil".to_string()).and_then(f) }
pub fn init(dir: &Path) { *SHELF.held() = Some(Shelf::load(dir.join("raf.json"))); }
fn ending(p: &Path) -> String { p.extension().unwrap_or_default().to_string_lossy().to_lowercase() }

// ---------- Geri sayım ----------
pub fn days(change: Option<&Value>) -> Result<Value, String> {
    with(|s| {
        if let Some(c) = change {
            if let Some(id) = c["remove"].as_u64() { s.days.retain(|d| d.0 != id); s.save()?; }
            else { s.add_day(c["name"].as_str().unwrap_or(""), c["date"].as_str().unwrap_or(""))?; }
        }
        Ok(s.days())
    })
}

// ---------- Hızlı başlat ----------
pub fn apps(change: Option<&Value>) -> Result<Value, String> {
    let Some(c) = change else { return with(|s| Ok(s.apps())) };
    if c["names"] == true { return Ok(json!({ "names": apps::names() })); }
    if c["folder"] == true { return pick_folder().map(|_| json!({ "items": null })); }
    if let Some(id) = c["open"].as_u64() {
        let target = with(|s| s.apps.iter().find(|a| a.id == id).map(|a| a.target.clone()).ok_or("Bu kısayol artık yok".into()))?;
        apps::open(&target)?;
        return with(|s| Ok(s.apps()));
    }
    let found = match c["add"].as_str() { Some(n) => Some((n.to_string(), apps::resolve(n).ok_or("Bu program bulunamadı")?)), None => None };
    with(|s| {
        if let Some((name, target)) = found { s.add_app(name, target)?; }
        else if let Some(id) = c["remove"].as_u64() { s.apps.retain(|a| a.id != id); s.save()?; }
        else { return Err("Geçersiz istek".into()); }
        Ok(s.apps())
    })
}

/// Windows'un klasör seçme penceresini açar; seçilen klasör listeye kendiliğinden eklenir.
fn pick_folder() -> Result<(), String> {
    if PICKING.swap(true, Ordering::SeqCst) { return Err("Klasör seçme penceresi zaten açık.".into()); }
    std::thread::spawn(|| {
        apps::init_com();
        let pick = || -> windows::core::Result<String> { unsafe {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetOptions(d.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            d.SetTitle(&HSTRING::from("Hızlı başlata klasör ekle"))?;
            d.Show(None)?;
            let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let s = p.to_string();
            CoTaskMemFree(Some(p.0 as *const _));
            Ok(s?)
        } };
        if let Ok(path) = pick() { // vazgeçince hata döner, bir şey eklenmez
            let name = Path::new(&path).file_name().map_or(path.clone(), |n| n.to_string_lossy().into_owned());
            if let Err(e) = with(|s| s.add_app(name, path)) { crate::log(&format!("Hızlı başlat: {e}")); }
        }
        PICKING.store(false, Ordering::SeqCst);
    });
    Ok(())
}

// ---------- Son dosyalar ----------
fn recent() -> Option<PathBuf> {
    std::env::var_os("DECK_RECENT").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"Microsoft\Windows\Recent")))
}

/// Kısayolun gösterdiği dosya. Ağdaki ve takılıp çıkarılan disklere bakılmaz: uykudaki disk ekranı bekletir.
fn target(link: &Path) -> Option<PathBuf> {
    let path = unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(link), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0)?])
    };
    if path.as_bytes().get(1) != Some(&b':') || RUNS.contains(&ending(Path::new(&path)).as_str()) { return None; }
    let root = format!("{}\\", &path[..2]);
    let fixed = unsafe { GetDriveTypeW(PCWSTR(HSTRING::from(root).as_ptr())) } == 3;
    Some(PathBuf::from(path)).filter(|p| fixed && p.is_file())
}

pub fn files(change: Option<&Value>) -> Result<Value, String> {
    if let Some(c) = change {
        let path = with(|s| s.files.iter().find(|f| Some(f.id) == c["open"].as_u64()).map(|f| f.target.clone()).ok_or("Bu dosya artık listede yok".into()))?;
        if !Path::new(&path).is_file() { return Err("Dosya silinmiş veya taşınmış.".into()); }
        // Yolda boşluk veya parametre gibi görünen parça olsa da tek dosya olarak açılsın.
        apps::open(&format!("\"{path}\""))?;
        return with(|s| Ok(s.files()));
    }
    // Liste yalnızca Windows'un klasörü değişince yeniden okunur.
    let mut links: Vec<(u64, PathBuf)> = recent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().filter(|e| ending(&e.path()) == "lnk")
        .filter_map(|e| Some((e.metadata().ok()?.last_write_time(), e.path()))).collect();
    links.sort_by(|a, b| b.cmp(a));
    let seen = (links.len(), links.first().map_or(0, |l| l.0));
    if with(|s| Ok(s.seen == Some(seen)))? { return with(|s| Ok(s.files())); }
    apps::init_com();
    let mut found: Vec<PathBuf> = vec![];
    for (_, link) in links.iter().take(80) {
        if found.len() >= FILES { break; }
        if let Some(p) = target(link) { if !found.contains(&p) { found.push(p); } }
    }
    with(|s| {
        let old = std::mem::take(&mut s.files);
        for p in found {
            let target = p.to_string_lossy().into_owned();
            let id = match old.iter().find(|f| f.target == target) { Some(f) => f.id, None => s.id() };
            s.files.push(Item { id, name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(), target });
        }
        s.seen = Some(seen);
        Ok(s.files())
    })
}

/// Listedeki bir şeyin simgesi: "b12" kısayol, "d.pdf" dosya türü.
pub fn icon(key: &str) -> Option<Value> {
    let target = with(|s| Ok(match key.strip_prefix("d.") {
        Some(e) => s.files.iter().find(|f| ending(Path::new(&f.target)) == e).map(|f| f.target.clone()),
        None => s.apps.iter().find(|a| format!("b{}", a.id) == key).map(|a| a.target.clone()),
    })).ok()??;
    apps::init_com();
    let png = (0..3).find_map(|i| { if i > 0 { std::thread::sleep(std::time::Duration::from_millis(120)); } apps::icon_png(&target) })?;
    Some(json!({ "image": format!("data:image/png;base64,{}", STANDARD.encode(png)) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        for d in ["2028-02-29", "2027-01-31", "2100-02-28"] { assert!(is_date(d), "{d}"); }
        for d in ["2027-02-29", "2100-02-29", "2027-13-01", "2027-00-10", "2027-1-1", "27-01-01", "2027-04-31", "2027-01-01x", "", "+027-01-01"] { assert!(!is_date(d), "{d}"); }
    }
    #[test]
    fn keeps_shelf() {
        let path = std::env::temp_dir().join(format!("pandeck-raf-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut s = Shelf::load(path.clone());
        s.add_day(" Yayın ", "2027-01-05").unwrap();
        s.add_app("Klasör".into(), r"C:\Windows".into()).unwrap();
        assert!(s.add_app("Yine".into(), r"c:\windows".into()).is_err() && s.add_day("", "2027-01-05").is_err() && s.add_day("a\nb", "2027-01-05").is_err());
        let again = Shelf::load(path.clone());
        assert_eq!((again.days[0].1.as_str(), again.days[0].2.as_str(), again.apps[0].target.as_str()), ("Yayın", "2027-01-05", r"C:\Windows"));
        assert!(!again.apps().to_string().contains("Windows"), "yol sayfaya gitmez");
        std::fs::write(&path, r#"{"days":[{"name":"x","date":"bozuk"}],"apps":"y"}"#).unwrap();
        let bad = Shelf::load(path.clone());
        assert!(bad.days.is_empty() && bad.apps.is_empty());
        let _ = std::fs::remove_file(path);
    }
}
