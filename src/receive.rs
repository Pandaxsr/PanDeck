//! Parça parça dosya alma. Aynı yol iki yöne hizmet eder: `to` doluysa dosya bilgisayardan cihaza gidecektir ve `outbox`a verilir.
//! Cihazdan gelen fotoğraf ve dosyalar "İndirilenler\PanDeck" klasörüne yazılır. Dosya parça parça gelir: bellekte birikmez,
//! bağlantı koparsa kaldığı yerden sürer. Çalıştırılabilir türler alınmaz, var olan bir dosyanın üstüne yazılmaz, gelen dosya kendiliğinden açılmaz.
use crate::{outbox, Lock};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, MoveFileExW, MOVE_FILE_FLAGS};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath, KF_FLAG_DEFAULT};

/// Bir parçanın en büyük boyu; cihaz 1 MB gönderir.
pub const PART: usize = 1 << 20;
const LARGEST: u64 = 8 << 30;
const LARGEST_OUT: u64 = 2 << 30;
const SPARE: u64 = 1 << 30; // disk ağzına kadar dolmasın
const TOGETHER: usize = 6;
const PATIENCE: Duration = Duration::from_secs(600); // telefonun ekranı kapanıp açılabilir
const HALF: &str = ".pandeck-yarim";
/// Çift tıklanınca program çalıştıran veya ayar değiştiren türler.
const RUNS: &str = " exe com bat cmd ps1 psm1 psd1 ps1xml vbs vbe vb js jse ws wsf wsh wsc sct hta msi msp mst msu scr pif cpl reg lnk url website jar jnlp inf dll ocx sys drv msc gadget application appref-ms scf library-ms search-ms searchconnector-ms settingcontent-ms appcontent-ms appx appxbundle msix msixbundle appinstaller xll xlam wll ppam chm hlp diagcab diagpkg theme themepack deskthemepack mde ade py pyw pyz pyc rb pl sh ahk au3 iso img vhd vhdx rdp ini ";

struct Job { file: Option<File>, half: PathBuf, name: String, owner: String, to: Option<String>, size: u64, at: u64, seen: Instant }
impl Drop for Job { fn drop(&mut self) { if self.file.take().is_some() { let _ = std::fs::remove_file(&self.half); } } }
static JOBS: Mutex<Option<HashMap<String, Arc<Mutex<Job>>>>> = Mutex::new(None);

fn folder() -> Result<PathBuf, String> {
    if let Some(d) = std::env::var_os("DECK_FILES") { return Ok(d.into()); } // yalnızca denemeler için
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).map_err(|_| "İndirilenler klasörü bulunamadı")?;
        let s = p.to_string();
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(PathBuf::from(s.map_err(|_| "İndirilenler klasörü bulunamadı")?).join("PanDeck"))
    }
}

/// Program önceki sefer yarıda kapandıysa kalan yarım dosyalar silinir.
pub fn init() {
    for f in [folder().ok(), Some(outbox::folder())].into_iter().flatten().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten() {
        if f.file_name().to_string_lossy().ends_with(HALF) { let _ = std::fs::remove_file(f.path()); }
    }
}

/// Cihazın verdiği addan yalnızca dosya adı alınır; yol, gizli yön işaretleri ve Windows'un ayırdığı adlar temizlenir.
fn safe_name(sent: &str, any: bool) -> Result<String, String> {
    let last = sent.rsplit(['/', '\\']).next().unwrap_or("");
    let turns = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let clean: String = last.chars().filter(|c| !c.is_control() && !turns(*c)).map(|c| if "<>:\"|?*".contains(c) { '_' } else { c }).collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let (stem, kind) = match clean.rsplit_once('.') { Some((s, k)) if k.chars().count() <= 20 => (s, Some(k)), _ => (clean, None) };
    if !any && kind.is_some_and(|k| RUNS.contains(&format!(" {} ", k.trim().to_lowercase()))) { return Err(format!(".{} dosyaları güvenlik nedeniyle alınmaz", kind.unwrap_or("").trim().to_lowercase())); }
    let stem: String = stem.chars().take(120).collect();
    let stem = stem.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    let first = stem.split('.').next().unwrap_or("").trim().to_uppercase();
    let port = first.strip_prefix("COM").or(first.strip_prefix("LPT")).is_some_and(|n| n.chars().count() == 1 && "0123456789¹²³".contains(n));
    let taken = port || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&first.as_str());
    let stem = if stem.is_empty() { "dosya".into() } else if taken { format!("_{stem}") } else { stem.to_string() };
    Ok(match kind { Some(k) => format!("{stem}.{}", k.trim()), None => stem })
}

fn free(dir: &Path) -> u64 {
    let mut n = 0u64;
    unsafe { let _ = GetDiskFreeSpaceExW(&HSTRING::from(dir), Some(&mut n), None, None); }
    n
}

fn sweep() -> bool {
    let mut jobs = JOBS.held();
    let all = jobs.get_or_insert_default();
    all.retain(|_, j| j.try_lock().map_or(true, |j| j.seen.elapsed() < PATIENCE));
    !all.is_empty()
}

pub fn start(input: &Value, owner: &str, to: Option<&str>) -> Result<Value, String> {
    let name = safe_name(input["name"].as_str().unwrap_or(""), to.is_some())?;
    let size = input["size"].as_u64().ok_or("Dosyanın boyutu bilinmiyor")?;
    if size > LARGEST { return Err("Dosya 8 GB'tan büyük olamaz".into()); }
    if to.is_some_and(|t| !outbox::valid_target(t)) { return Err("Cihaz bulunamadı".into()); }
    if to.is_some() && size > LARGEST_OUT { return Err("Dosya 2 GB'tan büyük olamaz".into()); }
    if to.is_some() && !outbox::has_room(size) { return Err("Bekleyen dosyalar çok yer tutuyor, bazılarını kaldır".into()); }
    let dir = if to.is_some() { outbox::folder() } else { folder()? };
    std::fs::create_dir_all(&dir).map_err(|e| format!("Klasör açılamadı: {e}"))?;
    if free(&dir) < size.saturating_add(SPARE) { return Err("Bilgisayarın diskinde yeterli yer yok".into()); }
    let mut key = [0u8; 16];
    getrandom::fill(&mut key).map_err(|_| "Dosya alınamadı")?;
    let id: String = key.iter().map(|b| format!("{b:02x}")).collect();
    sweep();
    let half = dir.join(format!("{id}{HALF}"));
    let mut jobs = JOBS.held();
    let all = jobs.get_or_insert_default();
    if all.len() >= TOGETHER { return Err("Şu an çok fazla dosya geliyor, birazdan yeniden dene".into()); }
    let file = File::options().write(true).create_new(true).open(&half).map_err(|e| format!("Dosya yazılamadı: {e}"))?;
    let job = Job { file: Some(file), half, name, owner: owner.into(), to: to.map(String::from), size, at: 0, seen: Instant::now() };
    if size == 0 { drop(jobs); return finish(job); }
    if all.is_empty() { std::thread::spawn(|| loop { std::thread::sleep(Duration::from_secs(60)); if !sweep() { break; } }); }
    all.insert(id.clone(), Arc::new(Mutex::new(job)));
    Ok(json!({ "id": id }))
}

fn find(id: &str, owner: &str) -> Option<Arc<Mutex<Job>>> {
    let job = JOBS.held().as_ref()?.get(id)?.clone();
    let mine = job.held().owner == owner;
    mine.then_some(job)
}

fn forget(id: &str) { if let Some(all) = JOBS.held().as_mut() { all.remove(id); } }

/// `at` beklenen yer değilse hiçbir şey yazılmaz, nereden sürüleceği söylenir: yanıtı yolda kaybolan parça iki kez yazılmaz.
pub fn part(id: &str, at: u64, data: &[u8], owner: &str) -> Result<Value, String> {
    let job = find(id, owner).ok_or("Gönderme yarıda kaldı, dosyayı yeniden seç")?;
    let mut j = job.held();
    j.seen = Instant::now();
    if at != j.at { return Ok(json!({ "at": j.at })); }
    if data.is_empty() || data.len() > PART || j.at + data.len() as u64 > j.size { return Err("Dosya parçası geçersiz".into()); }
    let wrote = j.file.as_mut().ok_or(std::io::ErrorKind::NotFound.into()).and_then(|f| f.write_all(data));
    if let Err(e) = wrote { drop(j); drop(job); forget(id); return Err(format!("Dosya yazılamadı: {e}")); }
    j.at += data.len() as u64;
    if j.at < j.size { return Ok(json!({ "at": j.at })); }
    let done = Job { file: j.file.take(), half: j.half.clone(), name: j.name.clone(), owner: String::new(), to: j.to.clone(), size: j.size, at: j.at, seen: j.seen };
    drop(j);
    forget(id);
    finish(done)
}

/// Aynı adlı dosya varsa "ad (2).jpg" olur. Taşıma var olanın üstüne yazmaz.
fn finish(mut job: Job) -> Result<Value, String> {
    drop(job.file.take());
    if let Some(to) = &job.to { return outbox::file(job.half.clone(), &job.name, job.size, to).map(|_| json!({ "done": true, "name": job.name })); }
    let dir = job.half.parent().ok_or("Klasör yok")?.to_path_buf();
    let (stem, kind) = match job.name.rsplit_once('.') { Some((s, k)) => (s, format!(".{k}")), None => (job.name.as_str(), String::new()) };
    for n in 1..1000 {
        let name = if n == 1 { job.name.clone() } else { format!("{stem} ({n}){kind}") };
        let to = dir.join(&name);
        if to.exists() { continue; }
        // Windows'un "başka bilgisayardan geldi" işareti: Office belgeleri korumalı açılır, makrolar çalışmaz.
        let _ = std::fs::write(format!("{}:Zone.Identifier", job.half.display()), "[ZoneTransfer]\r\nZoneId=3\r\n");
        if unsafe { MoveFileExW(PCWSTR(HSTRING::from(job.half.as_path()).as_ptr()), PCWSTR(HSTRING::from(to.as_path()).as_ptr()), MOVE_FILE_FLAGS(0)) }.is_ok() { return Ok(json!({ "done": true, "name": name })); }
        if !to.exists() { break; }
    }
    let _ = std::fs::remove_file(&job.half);
    Err("Dosya klasöre konamadı".into())
}

pub fn cancel(id: &str, owner: &str) { if find(id, owner).is_some() { forget(id); } }

pub fn show() -> Result<(), String> {
    let dir = folder()?;
    if !dir.is_dir() { return Err("Henüz dosya gelmedi".into()); }
    crate::apps::open(&format!("\"{}\"", dir.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for (sent, name) in [("a.jpg", "a.jpg"), ("../../b.png", "b.png"), (r"C:\Windows\c.txt", "c.txt"), ("d:e?.pdf", "d_e_.pdf"), ("..", "dosya"), ("", "dosya"), ("nul.txt", "_nul.txt"), ("COM1", "_COM1"), ("com1.a.txt", "_com1.a.txt"), (" Çalışma  notu .docx ", "Çalışma  notu.docx"), ("arşiv.tar.gz", "arşiv.tar.gz"), (".gizli", "gizli"), ("Komut.txt", "Komut.txt"), ("com\u{20}.txt", "com.txt")] {
            assert_eq!(safe_name(sent, false).as_deref(), Ok(name), "{sent}");
        }
        for bad in ["a.exe", "a.EXE", "a.exe.", "a.exe ", "a.jpg.lnk", "foto\u{202e}gpj.exe", "a.e\u{200b}xe", "x/desktop.ini", "a. exe", "a.txt/..\\b.bat"] { assert!(safe_name(bad, false).is_err(), "{bad}"); }
        assert_eq!(safe_name("x/kur.exe", true).as_deref(), Ok("kur.exe"));
        assert_eq!(safe_name(&format!("{}.jpg", "ş".repeat(300)), false).unwrap().chars().count(), 124);
    }
}
