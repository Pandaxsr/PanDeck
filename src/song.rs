//! Çalan şarkı: Windows'un medya denetimleri (Spotify, tarayıcılar ve çoğu oynatıcı burada görünür).
//! Yalnızca ses ekranı açıkken okunur; şarkı adı hiçbir yere yazılmaz.
use crate::Lock;
use crate::config::sha;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Properties, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

pub struct Cover { key: String, pub kind: &'static str, pub data: Vec<u8> }

enum Job { Look, Act { app: String, action: String } }
type Answer = std::result::Result<(), String>;

static SONG: Mutex<Value> = Mutex::new(Value::Null);
static COVER: Mutex<Option<Cover>> = Mutex::new(None);
static LOOKING: AtomicBool = AtomicBool::new(false);

/// Windows çağrıları takılabilir; ayrı iş parçacığında yapılır, istekler onu sınırlı süre bekler.
fn worker() -> &'static Mutex<Sender<(Job, Sender<Answer>)>> {
    static WORKER: OnceLock<Mutex<Sender<(Job, Sender<Answer>)>>> = OnceLock::new();
    WORKER.get_or_init(|| {
        let (tx, rx) = channel::<(Job, Sender<Answer>)>();
        std::thread::spawn(move || {
            unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
            let mut seen = Seen { salt: random(), app: String::new(), title: String::new(), since: Instant::now() };
            let mut manager: Option<Manager> = None;
            for (job, reply) in rx {
                if manager.is_none() { manager = Manager::RequestAsync().and_then(|m| m.join()).ok(); }
                let answer = match (&manager, job) {
                    (None, Job::Look) => Ok(()),
                    (None, _) => Err("Windows medya denetimleri açılamadı".into()),
                    (Some(m), Job::Look) => {
                        let now = look(m, &mut seen).ok().flatten().unwrap_or(Value::Null);
                        if now.is_null() { *COVER.held() = None; seen.title.clear(); }
                        *SONG.held() = now;
                        LOOKING.store(false, Ordering::SeqCst);
                        Ok(())
                    }
                    (Some(m), Job::Act { app, action }) => act(m, &app, &action),
                };
                if manager.is_none() { LOOKING.store(false, Ordering::SeqCst); }
                let _ = reply.send(answer);
            }
        });
        Mutex::new(tx)
    })
}

fn random() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("Windows rastgele sayı üretemedi");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct Seen { salt: String, app: String, title: String, since: Instant }

fn sessions(m: &Manager) -> Result<Vec<(String, bool, Session)>> {
    let list = m.GetSessions()?;
    let only = std::env::var("DECK_SONG_APP").ok(); // testler kullanıcının müziğine dokunmasın
    let mut out = Vec::new();
    for i in 0..list.Size()? {
        let s = list.GetAt(i)?;
        let playing = s.GetPlaybackInfo().and_then(|p| p.PlaybackStatus()).is_ok_and(|x| x == Status::Playing);
        let app = s.SourceAppUserModelId()?.to_string_lossy();
        if only.as_ref().is_none_or(|o| app.contains(o.as_str())) { out.push((app, playing, s)); }
    }
    Ok(out)
}

/// Çalan önceliklidir; duraklatılınca son gösterilen yerinde kalır, başka programa atlamaz.
fn choose(list: &[(String, bool)], last: &str, current: &str) -> Option<usize> {
    let find = |f: &dyn Fn(&(String, bool)) -> bool| list.iter().position(f);
    find(&|s| s.1 && s.0 == last).or_else(|| find(&|s| s.1 && s.0 == current)).or_else(|| find(&|s| s.1))
        .or_else(|| find(&|s| s.0 == last)).or_else(|| find(&|s| s.0 == current)).or(if list.is_empty() { None } else { Some(0) })
}

fn look(m: &Manager, seen: &mut Seen) -> Result<Option<Value>> {
    let all = sessions(m)?;
    let current = m.GetCurrentSession().and_then(|s| s.SourceAppUserModelId()).map(|s| s.to_string_lossy()).unwrap_or_default();
    let brief: Vec<(String, bool)> = all.iter().map(|s| (s.0.clone(), s.1)).collect();
    let Some(i) = choose(&brief, &seen.app, &current) else { return Ok(None) };
    let (app, playing, session) = &all[i];
    let p = session.TryGetMediaPropertiesAsync()?.join()?;
    let (title, artist) = (p.Title()?.to_string_lossy(), p.Artist()?.to_string_lossy());
    if title.is_empty() && artist.is_empty() { return Ok(None); }
    let same = format!("{title}\n{artist}");
    if *app != seen.app || same != seen.title {
        (seen.app, seen.title, seen.since) = (app.clone(), same, Instant::now());
        *COVER.held() = None;
    }
    // Kapak çoğu programda addan biraz sonra gelir, ilk anda önceki şarkınınki olabilir.
    let age = seen.since.elapsed();
    let missing = COVER.held().is_none();
    if age < Duration::from_secs(4) || (missing && age < Duration::from_secs(15)) {
        if let Some(c) = cover(&p, &seen.salt) { *COVER.held() = Some(c); }
    }
    let image = COVER.held().as_ref().map(|c| format!("/covers/{}", c.key));
    let controls = session.GetPlaybackInfo()?.Controls()?;
    let toggle = [controls.IsPlayPauseToggleEnabled(), controls.IsPlayEnabled(), controls.IsPauseEnabled()].into_iter().any(|x| x.unwrap_or(false));
    Ok(Some(json!({ "app": app, "title": title, "artist": artist, "playing": playing, "image": image, "toggle": toggle,
        "next": controls.IsNextEnabled().unwrap_or(false), "prev": controls.IsPreviousEnabled().unwrap_or(false) })))
}

fn image_kind(d: &[u8]) -> Option<&'static str> {
    match d {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [b'B', b'M', ..] => Some("image/bmp"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

fn cover(p: &Properties, salt: &str) -> Option<Cover> {
    let stream = p.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
    let size = u32::try_from(stream.Size().ok()?).ok().filter(|s| (1..=8_000_000).contains(s))?;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
    let got = reader.LoadAsync(size).ok()?.join().ok()?;
    let mut data = vec![0u8; got as usize];
    reader.ReadBytes(&mut data).ok()?;
    let kind = image_kind(&data)?;
    // Adres tahmin edilemesin: resim istekleri eşleşme anahtarını taşıyamaz.
    let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
    Some(Cover { key: sha(&format!("{salt}{hex}"))[..32].into(), kind, data })
}

fn act(m: &Manager, app: &str, action: &str) -> Answer {
    let run = || -> Result<Option<bool>> {
        let Some((_, _, s)) = sessions(m)?.into_iter().find(|s| s.0 == app) else { return Ok(None) };
        let done = match action {
            "next" => s.TrySkipNextAsync()?,
            "prev" => s.TrySkipPreviousAsync()?,
            _ => s.TryTogglePlayPauseAsync()?,
        };
        done.join().map(Some)
    };
    match run() {
        Ok(Some(true)) => Ok(()),
        Ok(Some(false)) => Err("Oynatıcı bu komutu kabul etmedi".into()),
        Ok(None) => Err("Oynatıcı kapanmış".into()),
        Err(e) => { crate::log(&format!("Medya komutu gönderilemedi: {e}")); Err("Oynatıcı yanıt vermedi".into()) }
    }
}

fn ask(job: Job, wait: Duration) -> Option<Answer> {
    let (tx, rx) = channel();
    worker().held().send((job, tx)).ok()?;
    rx.recv_timeout(wait).ok()
}

/// Çalan şarkı veya null. Windows geç yanıt verirse son bilinen döner.
pub fn now() -> Value {
    if !LOOKING.swap(true, Ordering::SeqCst) { ask(Job::Look, Duration::from_millis(400)); }
    SONG.held().clone()
}

pub fn control(app: &str, action: &str) -> Answer {
    if !["toggle", "next", "prev"].contains(&action) { return Err("Geçersiz medya komutu".into()); }
    ask(Job::Act { app: app.into(), action: action.into() }, Duration::from_secs(3)).unwrap_or(Err("Oynatıcı yanıt vermedi".into()))
}

pub fn cover_file(key: &str) -> Option<(&'static str, Vec<u8>)> {
    COVER.held().as_ref().filter(|c| c.key == key).map(|c| (c.kind, c.data.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chooses_player() {
        let l = |a: bool, b: bool| vec![("spotify".to_string(), a), ("brave".to_string(), b)];
        assert_eq!(choose(&l(true, true), "brave", "spotify"), Some(1)); // gösterilen çalıyorsa kalır
        assert_eq!(choose(&l(false, true), "spotify", "spotify"), Some(1)); // çalan öne geçer
        assert_eq!(choose(&l(false, false), "brave", "spotify"), Some(1)); // duraklatınca atlamaz
        assert_eq!(choose(&l(false, false), "", "brave"), Some(1));
        assert_eq!(choose(&[], "a", "b"), None);
    }
    #[test]
    fn only_images() {
        assert_eq!(image_kind(b"\x89PNG\r\n"), Some("image/png"));
        assert_eq!(image_kind(b"<svg onload=x>"), None);
        assert_eq!(image_kind(b""), None);
    }
}
