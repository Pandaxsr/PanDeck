//! Windows ses karıştırıcısı: genel ses ve ses açmış programların tek tek sesi.
use crate::Lock;
use crate::{config::sha, front};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use windows::core::{w, Interface, Result, GUID, HSTRING};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

const SYSTEM: &str = "sistem";
/// Program yolu -> görünen ad; dosyalar her saniye yeniden okunmasın.
static NAMES: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
/// Simge anahtarı -> program yolu.
static ICONS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

struct Program { name: String, path: String, sessions: Vec<(ISimpleAudioVolume, bool)> }

fn devices() -> Result<IMMDeviceEnumerator> { unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } }

fn master() -> Result<IAudioEndpointVolume> { unsafe { devices()?.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None) } }

/// "Discord.exe" yerine programın kendi tanıttığı ad: "Discord", "Google Chrome".
pub fn friendly(path: &str) -> String {
    let mut names = NAMES.held();
    let names = names.get_or_insert_with(HashMap::new);
    if let Some(n) = names.get(path) { return n.clone(); }
    let file = path.rsplit('\\').next().unwrap_or(path);
    let stem = file.strip_suffix(".exe").or(file.strip_suffix(".EXE")).unwrap_or(file).to_string();
    let name = description(path).filter(|d| !d.is_empty() && d.chars().count() <= 40).unwrap_or(stem);
    names.insert(path.into(), name.clone());
    name
}

fn description(path: &str) -> Option<String> {
    let file = HSTRING::from(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(&file, None);
        if size == 0 { return None; }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&file, None, size, data.as_mut_ptr() as *mut _).ok()?;
        let (mut p, mut len) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(data.as_ptr() as *const _, w!(r"\VarFileInfo\Translation"), &mut p, &mut len).as_bool() || len < 4 { return None; }
        let (lang, page) = ((p as *const u16).read_unaligned(), (p as *const u16).add(1).read_unaligned());
        let key = HSTRING::from(format!(r"\StringFileInfo\{lang:04x}{page:04x}\FileDescription"));
        if !VerQueryValueW(data.as_ptr() as *const _, &key, &mut p, &mut len).as_bool() || len == 0 { return None; }
        let text = std::slice::from_raw_parts(p as *const u16, len as usize);
        Some(String::from_utf16_lossy(text).trim_end_matches('\0').trim().to_string())
    }
}

/// Bütün çıkış aygıtlarındaki programlar; Discord kulaklığa, oyun hoparlöre çıkıyor olabilir.
fn programs() -> Result<BTreeMap<String, Program>> {
    let mut found: BTreeMap<String, Program> = BTreeMap::new();
    unsafe {
        let list = devices()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for d in 0..list.GetCount()? {
            let Ok(manager) = list.Item(d)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
            let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
            for i in 0..sessions.GetCount()? {
                let Ok(control) = sessions.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                let state = control.GetState().unwrap_or(AudioSessionStateExpired);
                if state == AudioSessionStateExpired { continue; }
                let Ok(volume) = control.cast::<ISimpleAudioVolume>() else { continue };
                let (id, name, path) = if control.IsSystemSoundsSession() == S_OK {
                    (SYSTEM.to_string(), "Sistem sesleri".to_string(), String::new())
                } else {
                    let Some(path) = control.GetProcessId().ok().and_then(front::path_of) else { continue };
                    (sha(&path.to_lowercase())[..32].to_string(), friendly(&path), path)
                };
                found.entry(id).or_insert(Program { name, path, sessions: vec![] }).sessions.push((volume, state == AudioSessionStateActive));
            }
        }
    }
    Ok(found)
}

fn percent(v: f32) -> u32 { (v.clamp(0.0, 1.0) * 100.0).round() as u32 }

pub fn list() -> std::result::Result<Value, String> {
    let fail = |e: windows::core::Error| { crate::log(&format!("Ses aygıtı okunamadı: {e}")); "Bilgisayarda ses aygıtı bulunamadı".to_string() };
    let m = master().map_err(fail)?;
    let (volume, muted) = unsafe { (m.GetMasterVolumeLevelScalar().map_err(fail)?, m.GetMute().map_err(fail)?.as_bool()) };
    let programs = programs().map_err(fail)?;
    let mut icons = ICONS.held();
    let icons = icons.get_or_insert_with(HashMap::new);
    let mut apps: Vec<(bool, String, Value)> = programs.iter().filter_map(|(id, p)| {
        // Ses çıkaran oturum varsa onun değeri gösterilir.
        let (v, _) = p.sessions.iter().find(|s| s.1).or(p.sessions.first())?;
        let (volume, muted) = unsafe { (v.GetMasterVolume().ok()?, v.GetMute().ok()?.as_bool()) };
        let image = if p.path.is_empty() { Value::Null } else { icons.insert(id.clone(), p.path.clone()); format!("/icons/{id}.png").into() };
        Some((id == SYSTEM, p.name.to_lowercase(), json!({ "id": id, "name": p.name, "image": image, "volume": percent(volume), "muted": muted })))
    }).collect();
    apps.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    Ok(json!({ "master": { "volume": percent(volume), "muted": muted }, "apps": apps.into_iter().map(|a| a.2).collect::<Vec<_>>() }))
}

/// Programın simge adresi; simge istenince bu yoldan çıkarılır.
pub fn image_for(path: &str) -> String {
    let id = sha(&path.to_lowercase())[..32].to_string();
    ICONS.held().get_or_insert_with(HashMap::new).insert(id.clone(), path.into());
    format!("/icons/{id}.png")
}

pub fn icon_path(key: &str) -> Option<String> { ICONS.held().as_ref()?.get(key).cloned() }

/// Adı verilen programın sesi kapalı mı; ses açmamışsa listede yoktur.
fn muted(found: &BTreeMap<String, Program>, exe: &str) -> Option<bool> {
    let mut mine = found.values().filter(|p| front::listed(exe, p.path.rsplit('\\').next().unwrap_or(""))).flat_map(|p| &p.sessions).peekable();
    mine.peek()?;
    Some(mine.all(|(v, _)| unsafe { v.GetMute() }.is_ok_and(|m| m.as_bool())))
}

/// `to`: sesi açık mı kalsın; None ise değişir.
pub fn press(exe: &str, to: Option<bool>) -> std::result::Result<(), String> {
    let found = programs().map_err(|e| { crate::log(&format!("Program sesi okunamadı: {e}")); "ses aygıtı bulunamadı".to_string() })?;
    let now = muted(&found, exe).ok_or("program şu an ses kullanmıyor")?;
    let to = to.map_or(!now, |on| !on);
    for id in found.iter().filter(|(_, p)| front::listed(exe, p.path.rsplit('\\').next().unwrap_or(""))).map(|(id, _)| id) { set(id, None, Some(to))?; }
    Ok(())
}

/// Program sesi tuşlarının canlı hali.
pub fn states(buttons: &[(String, String)]) -> serde_json::Map<String, Value> {
    if buttons.is_empty() { return Default::default(); }
    let found = programs().unwrap_or_default();
    buttons.iter().map(|(id, exe)| (id.clone(), match muted(&found, exe) {
        None => json!({ "state": "off" }),
        Some(true) => json!({ "state": "muted", "icon": "mute" }),
        Some(false) => json!({ "state": "" }),
    })).collect()
}

/// Ses yüzdesi 0-100. Sessizdeki programın sesi ayarlanınca sessiz kalkar.
pub fn set(id: &str, volume: Option<u64>, muted: Option<bool>) -> std::result::Result<(), String> {
    if volume.is_none() && muted.is_none() || volume.is_some_and(|v| v > 100) { return Err("Geçersiz ses değeri".into()); }
    let level = volume.map(|v| v as f32 / 100.0);
    let muted = muted.or(volume.filter(|v| *v > 0).map(|_| false));
    let none = GUID::zeroed();
    let run = || -> Result<bool> {
        unsafe {
            if id == "genel" {
                let m = master()?;
                if let Some(v) = level { m.SetMasterVolumeLevelScalar(v, &none)?; }
                if let Some(x) = muted { m.SetMute(x, &none)?; }
                return Ok(true);
            }
            let Some(p) = programs()?.remove(id) else { return Ok(false) };
            for (s, _) in &p.sessions {
                if let Some(v) = level { s.SetMasterVolume(v, &none)?; }
                if let Some(x) = muted { s.SetMute(x, &none)?; }
            }
            Ok(true)
        }
    };
    match run() {
        Ok(true) => Ok(()),
        Ok(false) => Err("Program kapanmış".into()),
        Err(e) => { crate::log(&format!("Ses ayarlanamadı: {e}")); Err("Ses ayarlanamadı".into()) }
    }
}
