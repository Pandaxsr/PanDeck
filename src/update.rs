//! Yeni sürüm var mı diye GitHub'a bakar, haber verir ve bilgisayarda "Güncelle" denirse kurar.
//! Yalnızca yayımlayanın gizli anahtarıyla imzalanmış dosya kurulur; GitHub hesabı ele geçse bile başka dosya geçmez.
//! Kurulum: indir, imzayı ve özeti denetle, dosyanın açılabildiğini dene, eskisinin kopyasını bekçi olarak çalıştır ve kapan.
//! Bekçi yeni dosyayı yerine koyup açar; panel yanıt vermezse eskisini geri getirir.
use crate::Lock;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use windows::core::{h, HSTRING};
use windows::Foundation::Uri;
use windows::Storage::Streams::DataReader;
use windows::Web::Http::{Filters::{HttpBaseProtocolFilter, HttpCacheReadBehavior, HttpCacheWriteBehavior}, HttpClient};
use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};

pub const PAGE: &str = "https://github.com/Pandaxsr/PanDeck/releases/latest";
const ASK: &str = "https://api.github.com/repos/Pandaxsr/PanDeck/releases/latest";
pub const OWN: &str = env!("CARGO_PKG_VERSION");
const FILES: &str = "https://github.com/Pandaxsr/PanDeck/releases/download";
/// İmzayı doğrulayan açık anahtar (ECDSA P-256). Gizli olanı yalnızca yayımlayanın bilgisayarındadır. Deneme derlemesi başka anahtar kullanır.
const KEY: &str = match option_env!("PANDECK_DENEME_ANAHTARI") { Some(k) => k, None => "4543533120000000ee82ae23d0304ca890890a3fef8b96b1d0179abd4533230155d7f3f922a5be421824b0cb119e39ac7ba1f5b63108fb1d394f370fe56debec8f6a8726445791c2" };
const MAX: u64 = 50 << 20;
static NEW: Mutex<Option<String>> = Mutex::new(None);
/// Güncelleme sürerken ne yapıldığı; (sürüyor mu, yazı).
static STATUS: Mutex<(bool, String)> = Mutex::new((false, String::new()));

/// "v2.22.0" veya "2.22.0". Başka hiçbir yazı kabul edilmez; cevaptan ekrana yalnızca bu sayılar geçer.
fn parse(tag: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = tag.strip_prefix('v').unwrap_or(tag).split('.')
        .map(|p| if p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit()) { None } else { p.parse().ok() }).collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn newer(tag: &str, own: &str) -> Option<String> {
    let (t, o) = (parse(tag)?, parse(own)?);
    (t > o).then(|| format!("{}.{}.{}", t[0], t[1], t[2]))
}

/// Bulunan yeni sürüm.
pub fn available() -> Option<String> { NEW.held().clone() }

/// Deneme kopyaları (DECK_QUIET) internete çıkmaz; adres verilirse oraya sorar.
fn address() -> Option<String> {
    std::env::var("DECK_UPDATE_URL").ok().or_else(|| std::env::var_os("DECK_QUIET").is_none().then(|| ASK.into()))
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    let run = || -> windows::core::Result<Vec<u8>> {
        let plain = HttpBaseProtocolFilter::new()?;
        plain.SetAutomaticDecompression(false)?;
        plain.SetAllowUI(false)?;
        plain.CacheControl()?.SetReadBehavior(HttpCacheReadBehavior::MostRecent)?;
        plain.CacheControl()?.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
        let client = HttpClient::Create(&plain)?;
        client.DefaultRequestHeaders()?.TryAppendWithoutValidation(h!("User-Agent"), h!("PanDeck"))?; // GitHub adsız isteği reddeder
        let buffer = client.GetBufferAsync(&Uri::CreateUri(&HSTRING::from(url))?)?.join()?;
        let mut out = vec![0; buffer.Length()? as usize];
        DataReader::FromBuffer(&buffer)?.ReadBytes(&mut out)?;
        Ok(out)
    };
    run().map_err(|e| format!("{:#010x}", e.code().0))
}

fn latest(url: &str) -> Result<String, String> {
    let v: Value = serde_json::from_slice(&get(url)?).map_err(|e| e.to_string())?;
    v["tag_name"].as_str().map(String::from).ok_or("beklenmeyen cevap".into())
}

fn hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn digest(data: &[u8]) -> String { Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect() }

fn signed(text: &str, signature: &str) -> bool {
    let (Some(key), Some(sig)) = (hex(KEY), hex(signature).filter(|s| s.len() == 64)) else { return false };
    let hash = Sha256::digest(text.as_bytes());
    unsafe {
        let (mut algorithm, mut public) = (BCRYPT_ALG_HANDLE::default(), BCRYPT_KEY_HANDLE::default());
        if BCryptOpenAlgorithmProvider(&mut algorithm, BCRYPT_ECDSA_P256_ALGORITHM, None, Default::default()).is_err() { return false; }
        let ok = BCryptImportKeyPair(algorithm, None, BCRYPT_ECCPUBLIC_BLOB, &mut public, &key, 0).is_ok() && {
            let ok = BCryptVerifySignature(public, None, &hash, &sig, Default::default()).is_ok();
            let _ = BCryptDestroyKey(public);
            ok
        };
        let _ = BCryptCloseAlgorithmProvider(algorithm, 0);
        ok
    }
}

/// İmzalı bilgi dosyası: sürüm imzanın içindedir, böylece eski bir sürüm yeni diye kurdurulamaz. Dönen: (özet, boyut).
fn manifest(file: &[u8], wanted: &str, own: &str) -> Result<(String, u64), String> {
    let v: Value = serde_json::from_slice(file).map_err(|_| "Sürümün imza dosyası okunamadı")?;
    let get = |k: &str| v[k].as_str().unwrap_or("");
    let (version, sha) = (get("version"), get("sha256"));
    if !signed(&format!("PanDeck\n{version}\n{sha}\n"), get("signature")) { return Err("İmza tutmuyor, dosya kurulmadı".into()); }
    if version != wanted || newer(version, own).is_none() { return Err("İmzalı dosya başka bir sürüme ait, kurulmadı".into()); }
    let size = v["size"].as_u64().filter(|s| (1..=MAX).contains(s)).ok_or("Dosya boyutu geçersiz")?;
    Ok((sha.into(), size))
}

/// "DeckPanel.exe" için "DeckPanel-yeni.exe" gibi, aynı klasörde.
fn beside(exe: &Path, what: &str) -> PathBuf {
    exe.with_file_name(format!("{}-{what}.exe", exe.file_stem().unwrap_or_default().to_string_lossy()))
}

pub fn status() -> Value { let s = STATUS.held(); serde_json::json!({ "busy": s.0, "text": s.1 }) }

fn say(text: &str) { STATUS.held().1 = text.into(); }

/// Yalnızca bilgisayardaki "Güncelle" düğmesinden çağrılır. `quit` paneli kapatır.
pub fn install(quit: impl Fn() + Send + 'static) -> Result<(), String> {
    let version = available().ok_or("Yeni sürüm yok")?;
    {
        let mut s = STATUS.held();
        if s.0 { return Err("Güncelleme zaten sürüyor".into()); }
        *s = (true, format!("PanDeck {version} indiriliyor…"));
    }
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        crate::log(&format!("PanDeck {version} güncellemesi başladı."));
        let why = match prepare(&version) {
            Ok(()) => {
                say("Panel yeniden açılıyor…");
                std::thread::sleep(Duration::from_secs(4)); // sayfa son yazıyı görsün
                quit();
                std::thread::sleep(Duration::from_secs(30));
                "Panel kapanamadı, güncelleme yapılmadı".to_string()
            }
            Err(e) => e,
        };
        crate::log(&format!("Güncelleme yapılamadı: {why}"));
        *STATUS.held() = (false, why);
    });
    Ok(())
}

fn prepare(version: &str) -> Result<(), String> {
    let base = std::env::var("DECK_UPDATE_URL").unwrap_or(FILES.into());
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let net = |_| "İndirilemedi. Bilgisayarın internetini kontrol edip yeniden dene.".to_string();
    let (sha, size) = manifest(&get(&format!("{base}/v{version}/PanDeck.imza")).map_err(net)?, version, OWN)?;
    let data = get(&format!("{base}/v{version}/PanDeck.exe")).map_err(net)?;
    if data.len() as u64 != size || digest(&data) != sha { return Err("İnen dosya eksik veya değiştirilmiş, kurulmadı".into()); }
    say("Yeni sürüm deneniyor…");
    let (new, old) = (beside(&exe, "yeni"), beside(&exe, "onceki"));
    let folder = |e: std::io::Error| format!("Programın klasörüne yazılamadı: {e}");
    std::fs::write(&new, &data).map_err(folder)?;
    let run = || {
        if !starts(&new) { return Err("Yeni sürüm bu bilgisayarda açılmadı; antivirüs engellemiş olabilir. Eskisi çalışmaya devam ediyor.".to_string()); }
        if std::fs::read(&new).map(|d| digest(&d)).ok() != Some(sha) { return Err("İnen dosya değişti, kurulmadı".into()); }
        std::fs::copy(&exe, &old).map_err(folder)?;
        Command::new(&old).args(["--bekci", &std::process::id().to_string()]).arg(&exe).spawn().map_err(|e| format!("Güncelleme başlatılamadı: {e}"))?;
        Ok(())
    };
    run().inspect_err(|_| { let _ = std::fs::remove_file(&new); })
}

/// Dosya bu bilgisayarda çalışabiliyor mu: "--dene" ile açılan sürüm hiçbir şey yapmadan 0 ile kapanır.
fn starts(exe: &Path) -> bool {
    let Ok(mut child) = Command::new(exe).arg("--dene").spawn() else { return false };
    for _ in 0..200 {
        match child.try_wait() { Ok(Some(s)) => return s.success(), Ok(None) => std::thread::sleep(Duration::from_millis(100)), Err(_) => break }
    }
    let _ = child.kill();
    false
}

/// Program açılırken verilen iç komutlar. true dönerse panel açılmaz.
pub fn command(dir: &Path) -> bool {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
        Some("--dene") => true,
        Some("--bekci") => {
            if let (Some(pid), Some(exe)) = (args.get(1).and_then(|p| p.to_str()?.parse().ok()), args.get(2)) { guard(pid, Path::new(exe), dir); }
            true
        }
        _ => false,
    }
}

/// Panelin açılışta söyleyeceği: güncellendi mi, geri mi dönüldü.
pub fn result() -> Option<bool> {
    match std::env::args().nth(1).as_deref() { Some("--guncellendi") => Some(true), Some("--geri-dondu") => Some(false), _ => None }
}

/// Dosyayı yerine koyar; antivirüs dosyayı kısa süre tutabildiği için birkaç kez dener.
fn swap(run: impl Fn() -> std::io::Result<()>) -> bool {
    (0..40).any(|i| { if i > 0 { std::thread::sleep(Duration::from_millis(250)); } run().is_ok() })
}

/// Bekçi: eski sürümün kopyasıdır ("-onceki"). Kendisi asıl dosyanın yanında durduğundan emin olmadan hiçbir şeye dokunmaz.
fn guard(pid: u32, exe: &Path, dir: &Path) {
    let me = std::env::current_exe().unwrap_or_default();
    let new = beside(exe, "yeni");
    if me != beside(exe, "onceki") || !new.exists() { return; }
    unsafe {
        if let Ok(old) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let closed = WaitForSingleObject(old, 25_000) == WAIT_OBJECT_0;
            let _ = CloseHandle(old);
            if !closed { let _ = std::fs::remove_file(new); return; }
        }
    }
    let mark = dir.join("port.txt"); // panel dinlemeye başlayınca yazar
    let _ = std::fs::remove_file(&mark);
    if swap(|| std::fs::rename(&new, exe)) {
        if let Ok(mut child) = Command::new(exe).arg("--guncellendi").spawn() {
            for _ in 0..120 {
                std::thread::sleep(Duration::from_millis(250));
                if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) { break; }
                if mark.exists() {
                    std::thread::sleep(Duration::from_secs(2)); // açılıp hemen kapanan da başarısız sayılsın
                    if matches!(child.try_wait(), Ok(None)) { return; }
                    break;
                }
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    let _ = std::fs::remove_file(&new);
    swap(|| std::fs::copy(&me, exe).map(|_| ()));
    let _ = Command::new(exe).arg("--geri-dondu").spawn();
}

/// Açılıştan kısa süre sonra ve günde bir kez bakar. Ulaşılamazsa birkaç saat sonra yeniden dener.
pub fn watch(on: impl Fn() -> bool + Send + 'static, tell: impl Fn() + Send + 'static) {
    let Some(url) = address() else { return };
    let quick = std::env::var_os("DECK_UPDATE_URL").is_some();
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        std::thread::sleep(Duration::from_secs(if quick { 1 } else { 30 }));
        let mut next = SystemTime::UNIX_EPOCH;
        loop {
            if SystemTime::now() >= next && on() {
                let answer = latest(&url);
                next = SystemTime::now() + Duration::from_secs(3600 * if answer.is_ok() { 24 } else { 6 });
                match answer {
                    Ok(tag) => {
                        let found = newer(&tag, OWN);
                        let fresh = found.is_some() && *NEW.held() != found;
                        if fresh { crate::log(&format!("Yeni sürüm var: {}", found.as_deref().unwrap_or(""))); }
                        *NEW.held() = found;
                        if fresh { tell(); }
                    }
                    Err(why) => crate::log(&format!("Yeni sürüm denetlenemedi: {why}")),
                }
            }
            std::thread::sleep(Duration::from_secs(if quick { 1 } else { 600 })); // uykudan sonra da günü şaşırmasın
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_versions() {
        assert_eq!(newer("v2.22.0", "2.21.9").as_deref(), Some("2.22.0"));
        assert_eq!(newer("2.100.0", "2.99.1").as_deref(), Some("2.100.0"));
        assert_eq!(newer("v3.0.0", "2.22.0").as_deref(), Some("3.0.0"));
        for bad in ["v2.21.0", "v2.20.9", "v1.99.99", "", "v", "v3", "v3.0", "v3.0.0.1", "v3.0.0-beta", "v3.0.x", "3.0.<b>", "v+3.0.0", "v3.0.9999999999", "vv3.0.0"] { assert!(newer(bad, "2.21.0").is_none(), "{bad}"); }
        assert!(parse(OWN).is_some());
    }
    /// Deneme anahtarıyla değil, asıl açık anahtarla imzalanmış örnek yoktur; burada yalnızca reddedilenler ve biçim sınanır.
    #[test]
    fn refuses_unsigned() {
        assert!(!signed("PanDeck\n9.9.9\naa\n", &"0".repeat(128)) && !signed("x", "") && !signed("x", "zz"));
        for bad in ["", "{}", "[]", r#"{"version":"9.9.9","sha256":"aa","size":5}"#] { assert!(manifest(bad.as_bytes(), "9.9.9", "1.0.0").is_err(), "{bad}"); }
        assert_eq!(beside(Path::new(r"C:\a b\DeckPanel.exe"), "yeni"), Path::new(r"C:\a b\DeckPanel-yeni.exe"));
        assert_eq!((hex("0aFF"), hex("0"), hex("+1")), (Some(vec![10, 255]), None, None));
    }
    /// Yayından önce çalıştırılır: PANDECK_YAYIN klasöründeki exe ve imza bu kaynaktaki anahtarla doğrulanır.
    #[test]
    fn release_is_signed() {
        let Some(dir) = std::env::var_os("PANDECK_YAYIN").map(PathBuf::from) else { return };
        let (file, exe) = (std::fs::read(dir.join("PanDeck.imza")).unwrap(), std::fs::read(dir.join("PanDeck.exe")).unwrap());
        let (sha, size) = manifest(&file, OWN, "0.0.1").unwrap();
        assert_eq!((sha, size), (digest(&exe), exe.len() as u64));
        let text = String::from_utf8(file).unwrap();
        assert!(manifest(text.replace(OWN, "99.0.0").as_bytes(), "99.0.0", "0.0.1").is_err() && manifest(text.as_bytes(), OWN, OWN).is_err());
        println!("YAYIN IMZASI GECERLI");
    }
}
