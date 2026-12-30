//! Micup'taki ses kanalları: bulunulan kanal, içindekiler ve girilebilecek diğerleri. Micup bunları başka programlara açmadığı için
//! ekran okuyucuların kullandığı erişilebilirlik arayüzünden okunur; hesaba, iletilere ve ağa dokunulmaz, hiçbir ad kaydedilmez.
//! Yalnızca bir cihaz widget'a bakarken okunur; kaç cihaz bakarsa baksın okuma tektir.
use crate::{front, share, Lock};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result as Win};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};

const EXE: &str = "Micup.exe";
const EVERY: Duration = Duration::from_millis(2000);
const IDLE: Duration = Duration::from_secs(8); // kimse bakmıyorsa okuma biter
const OLD: Duration = Duration::from_secs(12);

struct Shared { view: Option<(Instant, Value)>, asked: Option<Instant>, running: bool }
static SHARED: Mutex<Shared> = Mutex::new(Shared { view: None, asked: None, running: false });
static JOINING: AtomicBool = AtomicBool::new(false);

/// Penceredeki bir öğe, sayfadaki sırasıyla.
struct Item { button: bool, text: bool, name: String, class: String }
#[derive(Default, Debug, PartialEq)]
struct Person { name: String, muted: bool, deaf: bool, camera: bool, live: bool }
#[derive(Default, Debug)]
struct Channel { name: String, at: usize, people: Vec<Person> }
#[derive(Default, Debug)]
struct Seen { awake: bool, me: String, card: String, server: String, channels: Vec<Channel>, here: Option<(String, String)>, with: Vec<String>, mic: Option<(usize, bool)>, ear: Option<(usize, bool)>, leave: Option<usize> }

fn has(name: &str, words: &[&str]) -> bool { words.iter().any(|w| name.contains(w)) }
fn short(name: &str) -> String { name.trim().chars().filter(|c| !c.is_control()).take(100).collect() }

/// "Oyun, sesli kanal, okunmadı" → "Oyun". Kalıp tanınmazsa öğenin içindeki yazı kullanılır.
fn label(items: &[Item], at: usize, ends: &[&str]) -> String {
    let full = &items[at].name;
    if let Some(cut) = ends.iter().filter_map(|e| full.rfind(e)).max() { return short(&full[..cut]); }
    let inner = items[at + 1..].iter().take_while(|i| !i.button).find(|i| i.text && !i.name.trim().is_empty() && full.contains(i.name.trim()));
    short(inner.map_or(full, |i| &i.name))
}

/// Kanallar ve altlarındaki kişiler sayfada sırayla durur; hangi öğenin ne olduğu sınıf adından anlaşılır.
fn parse(items: &[Item]) -> Seen {
    let mut s = Seen::default();
    let mut open = false; // sıradaki kişiler son kanala mı ait
    for (n, i) in items.iter().enumerate() {
        let c = i.class.as_str();
        s.awake |= c.contains("module__");
        if i.button && c.contains("participantRow") {
            if let Some(ch) = s.channels.last_mut().filter(|_| open) { ch.people.push(Person { name: label(items, n, &[" adlı kişinin profilini aç"]), ..Default::default() }); }
        } else if i.button && c.contains("channelItemVoice") {
            open = true;
            s.channels.push(Channel { name: label(items, n, &[", sesli kanal", ", voice channel"]), at: n, people: vec![] });
        } else if i.button && c.contains("channelItemSurface") {
            open = false;
        } else if c.contains("VoiceStateIcons") {
            let name = i.name.to_lowercase();
            if let Some(p) = s.channels.last_mut().filter(|_| open).and_then(|c| c.people.last_mut()) {
                if has(&name, &["sağır", "deaf"]) { p.deaf = true; }
                else if has(&name, &["mikrofon", "mute", "microphone"]) { p.muted = true; }
                else if has(&name, &["kamera", "camera"]) { p.camera = true; }
                else if has(&name, &["ekran", "yayın", "screen", "stream", "live"]) { p.live = true; }
            }
        } else if i.button && c.contains("GuildHeader") && c.contains("headerContent") {
            s.server = label(items, n, &[]);
        } else if c.contains("channelSourceLink") {
            let mut words = items[n + 1..].iter().take_while(|i| i.text).map(|i| short(&i.name)).filter(|t| !t.is_empty() && t != "/");
            if let (Some(server), Some(channel)) = (words.next(), words.next()) { s.here = Some((server, channel)); }
        } else if i.button && c.contains("AvatarStack") && s.here.is_some() {
            s.with.push(short(&i.name));
        } else if i.button && c.contains("UserArea") && c.contains("controlButton") {
            let (name, off) = (i.name.to_lowercase(), c.contains("__active")); // Micup kapalı olanı vurgular
            if has(&name, &["sağır", "deaf"]) { s.ear = Some((n, off)); } else if has(&name, &["mikrofon", "mute", "microphone"]) { s.mic = Some((n, off)); }
        } else if i.button && c.contains("VoiceConnectionStatus") && c.contains("controlButton") {
            if has(&i.name.to_lowercase(), &["bağlantıyı kes", "disconnect"]) { s.leave = Some(n); }
        } else if i.button && c.contains("userInfo") {
            s.card = short(&i.name); // "Ad, durum"
            s.me = items[n + 1..].iter().take_while(|i| !i.button).find(|i| i.text && !i.name.trim().is_empty()).map(|i| short(&i.name)).unwrap_or_default();
        }
    }
    s
}

impl Seen {
    /// Bulunulan kanalın sırası. Aynı adlı iki kanal varsa içinde bizim adımız olan seçilir.
    fn mine(&self) -> Option<usize> {
        let (server, channel) = self.here.as_ref()?;
        if *server != self.server { return None; }
        let same: Vec<usize> = (0..self.channels.len()).filter(|&i| self.channels[i].name == *channel).collect();
        same.iter().copied().find(|&i| self.channels[i].people.iter().any(|p| !p.name.is_empty() && (p.name == self.me || self.me.is_empty() && self.card.starts_with(&p.name)))).or(same.first().copied())
    }
    /// Girilen kanal gerçekten bu mu? Aynı adlı başka bir kanalda görünüyorsak hayır.
    fn entered(&self, server: &str, name: &str, nth: usize) -> bool {
        if !self.here.as_ref().is_some_and(|(s, c)| s == server && c == name) { return false; }
        let me = |c: &Channel| c.people.iter().any(|p| !p.name.is_empty() && (p.name == self.me || self.me.is_empty() && self.card.starts_with(&p.name)));
        (0..self.channels.len()).find(|&i| self.channels[i].name == name && me(&self.channels[i])).is_none_or(|i| self.nth(i) == nth)
    }
    /// Aynı adlı kanalların kaçıncısı.
    fn nth(&self, at: usize) -> usize { self.channels[..at].iter().filter(|c| c.name == self.channels[at].name).count() }
    fn view(&self) -> Value {
        let mine = self.mine();
        let list: Vec<Value> = self.channels.iter().enumerate().map(|(i, c)| json!({
            "name": c.name, "nth": self.nth(i), "here": mine == Some(i),
            "people": c.people.iter().map(|p| json!({ "name": p.name, "muted": p.muted, "deaf": p.deaf, "camera": p.camera, "live": p.live })).collect::<Vec<_>>()
        })).collect();
        // Başka bir sunucuya bakılırken bulunulan kanal listede yoktur; Micup içindekilerin ilk birkaçını yine de gösterir.
        let here = self.here.as_ref().map(|(s, c)| json!({ "server": s, "channel": c, "with": if mine.is_none() { self.with.clone() } else { vec![] } }));
        json!({ "open": true, "server": self.server, "here": here, "channels": list, "mic": self.mic.map(|m| !m.1), "ear": self.ear.map(|e| !e.1), "leave": self.leave.is_some() && self.here.is_some() })
    }
}

fn stand_in(number: &str) -> Option<HWND> { number.parse::<isize>().ok().filter(|n| *n > 0).map(|n| HWND(n as *mut _)) }

fn windows() -> Vec<HWND> {
    // Yalnızca denemeler için: Micup yerine örnek bir pencere.
    // Numara bozuksa gerçek Micup'a dönülmez, hiçbir pencereye bakılmaz.
    if let Some(v) = std::env::var_os("DECK_MICUP_WINDOW") { return stand_in(&v.to_string_lossy()).into_iter().collect(); }
    front::windows_of(EXE) // tepsiye gizlenen pencerenin içi güncellenmez, eski bilgi gösterilmez
}

/// Gizli veya küçültülmüş pencerenin içi güncellenmez; eski liste doğruymuş gibi gösterilmesin.
unsafe fn hidden(list: &[HWND]) -> Option<&'static str> {
    if !list.iter().any(|w| IsWindowVisible(*w).as_bool()) { return Some("tray"); }
    (!list.iter().any(|w| IsWindowVisible(*w).as_bool() && !IsIconic(*w).as_bool())).then_some("small")
}

struct Reader { ui: IUIAutomation, only: IUIAutomationCondition }

impl Reader {
    unsafe fn new() -> Win<Reader> {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        if let Ok(two) = ui.cast::<IUIAutomation2>() { let _ = two.SetTransactionTimeout(4000); let _ = two.SetConnectionTimeout(2000); }
        let kind = |k: UIA_CONTROLTYPE_ID| ui.CreatePropertyCondition(UIA_ControlTypePropertyId, &k.0.into());
        let only = ui.CreateOrCondition(&ui.CreateOrCondition(&kind(UIA_ButtonControlTypeId)?, &kind(UIA_TextControlTypeId)?)?, &ui.CreateOrCondition(&kind(UIA_ImageControlTypeId)?, &kind(UIA_HyperlinkControlTypeId)?)?)?;
        Ok(Reader { ui, only })
    }

    /// Bütün öğeler tek istekte gelir. `keep`: öğelere sonra basılabilsin.
    unsafe fn items(&self, window: HWND, keep: bool) -> Win<(Vec<Item>, Vec<IUIAutomationElement>)> {
        let cache = self.ui.CreateCacheRequest()?;
        for p in [UIA_NamePropertyId, UIA_ClassNamePropertyId, UIA_ControlTypePropertyId] { cache.AddProperty(p)?; }
        cache.SetTreeFilter(&self.ui.RawViewCondition()?)?; // bağlantı satırının içindeki yazılar yalnızca burada görünür
        cache.SetAutomationElementMode(if keep { AutomationElementMode_Full } else { AutomationElementMode_None })?;
        let list = self.ui.ElementFromHandle(window)?.FindAllBuildCache(TreeScope_Descendants, &self.only, &cache)?;
        let (mut items, mut kept) = (Vec::new(), Vec::new());
        for i in 0..list.Length()? {
            let e = list.GetElement(i)?;
            let kind = e.CachedControlType()?;
            items.push(Item { button: kind == UIA_ButtonControlTypeId, text: kind == UIA_TextControlTypeId, name: e.CachedName()?.display().to_string(), class: e.CachedClassName()?.display().to_string() });
            if keep { kept.push(e); }
        }
        Ok((items, kept))
    }

    unsafe fn read(&self, keep: bool) -> Option<(Seen, Vec<IUIAutomationElement>)> {
        let mut best: Option<(Seen, Vec<IUIAutomationElement>)> = None;
        for w in windows() {
            let Ok((items, kept)) = self.items(w, keep) else { continue };
            let seen = parse(&items);
            let rank = |s: &Seen| (s.awake, s.here.is_some(), s.channels.len());
            if best.as_ref().is_none_or(|b| rank(&seen) > rank(&b.0)) { best = Some((seen, kept)); }
        }
        best
    }

    unsafe fn view(&self) -> Value {
        let list = windows();
        if list.is_empty() { return json!({ "open": false, "tray": front::reachable(&format!("arka:{EXE}")).is_ok() }); }
        if let Some(why) = hidden(&list) { return json!({ "open": false, why: true }); }
        match self.read(false) {
            Some((s, _)) if s.awake => s.view(),
            _ => { share::wake(&self.ui, &list); json!({ "open": true, "wait": true }) }
        }
    }
}

fn keep(view: Value) { SHARED.held().view = Some((Instant::now(), view)); }

/// COM'u açıp kapatır; hata paneli düşürmez.
fn with_com<T>(f: impl FnOnce() -> T + std::panic::UnwindSafe) -> Option<T> {
    std::panic::catch_unwind(|| unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let r = f();
        if com { CoUninitialize(); }
        r
    }).ok()
}

fn watch() {
    let done = with_com(|| unsafe {
        let reader = match Reader::new() { Ok(r) => r, Err(e) => { crate::log(&format!("Erişilebilirlik arayüzü açılamadı: {e}")); return; } };
        loop {
            let start = Instant::now();
            let view = reader.view();
            let wait = view["wait"] == true;
            keep(view);
            std::thread::sleep((if wait { EVERY / 4 } else { EVERY }).max(start.elapsed() * 8)); // yavaş yanıt veren Micup daha seyrek okunur
            let mut s = SHARED.held();
            if s.asked.is_none_or(|a| a.elapsed() > IDLE) { s.running = false; s.view = None; return; } // adlar bellekte de kalmaz
        }
    });
    if done.is_none() { crate::log("Micup okunurken hata oldu"); }
    SHARED.held().running = false;
}

/// Son okunan durum. İstek hiçbir zaman Micup'ı beklemez.
pub fn view() -> Value {
    let mut s = SHARED.held();
    s.asked = Some(Instant::now());
    if !s.running { s.running = std::thread::Builder::new().spawn(watch).is_ok(); }
    match &s.view {
        Some((at, v)) if at.elapsed() < OLD => v.clone(),
        Some(_) => json!({ "open": true, "stuck": true }),
        None => json!({ "open": true, "wait": true }),
    }
}

unsafe fn reachable() -> Result<(), String> {
    match hidden(&windows()) { Some("small") => Err("Micup küçültülmüş, bilgisayarda penceresini aç".into()), Some(_) => Err("Micup tepside, bilgisayarda penceresini aç".into()), None => Ok(()) }
}

/// Denemelerde gerçek Micup'a basılmaz; yalnızca örnek pencereye basılır.
fn dry() -> bool { std::env::var_os("DECK_KEYS_DRY").is_some() && std::env::var_os("DECK_MICUP_WINDOW").is_none() }

unsafe fn tap(e: &IUIAutomationElement) -> Win<()> { e.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?.Invoke() }

/// Mikrofon, kulaklık ve ayrılma. Cihaz istediği durumu söyler: ekranı eskiyse yanlışlıkla tersi yapılmaz.
unsafe fn press(what: &str, on: bool) -> Result<Value, String> {
    let reader = Reader::new().map_err(|_| "Micup okunamadı")?;
    let (seen, kept) = reader.read(true).ok_or("Micup açık değil")?;
    reachable()?;
    let ok = |s: &Seen| json!({ "ok": true, "view": s.view() });
    let state = |s: &Seen| match what { "mic" => s.mic.map(|m| !m.1), "ear" => s.ear.map(|e| !e.1), _ => Some(s.here.is_some()) };
    if state(&seen) == Some(on) { return Ok(ok(&seen)); }
    let at = match what { "mic" => seen.mic.map(|m| m.0), "ear" => seen.ear.map(|e| e.0), _ => seen.leave }.ok_or("Bu düğme Micup'ta bulunamadı")?;
    if dry() { crate::log("Micup düğmesine basılacaktı"); return Ok(ok(&seen)); }
    tap(&kept[at]).map_err(|e| { crate::log(&format!("Micup düğmesine basılamadı: {e}")); "Micup düğmesine basılamadı" })?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(3000) {
        std::thread::sleep(Duration::from_millis(150));
        let Some((now, _)) = reader.read(false) else { continue };
        if state(&now) == Some(on) { return Ok(ok(&now)); }
    }
    Err("Micup yanıt vermedi, bilgisayardan bak".into())
}

unsafe fn enter(server: &str, name: &str, nth: usize) -> Result<Value, String> {
    let reader = Reader::new().map_err(|_| "Micup okunamadı")?;
    let (seen, kept) = reader.read(true).ok_or("Micup açık değil")?;
    reachable()?;
    if seen.server != server { return Err("Micup'ta başka bir sunucu açık, liste yenileniyor".into()); }
    let at = (0..seen.channels.len()).find(|&i| seen.channels[i].name == name && seen.nth(i) == nth).ok_or("Bu kanal artık listede yok")?;
    if seen.mine() == Some(at) { return Ok(json!({ "ok": true, "view": seen.view() })); }
    if dry() { crate::log("Kanala girilecekti"); return Ok(json!({ "ok": true, "view": seen.view() })); }
    tap(&kept[seen.channels[at].at]).map_err(|e| { crate::log(&format!("Kanala basılamadı: {e}")); "Kanala basılamadı" })?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(4500) {
        std::thread::sleep(Duration::from_millis(300));
        let Some((now, _)) = reader.read(false) else { continue };
        if now.entered(server, name, nth) { return Ok(json!({ "ok": true, "view": now.view() })); }
    }
    Err("Micup kanala girmedi. Kanal dolu veya kapalı olabilir ya da Micup bilgisayarda onay bekliyordur.".into())
}

/// Panelden seçilen kanala girer veya ses düğmesine basar; Micup'ta gerçekten olduğunu görünce döner.
pub fn act(input: &Value) -> Result<Value, String> {
    if let Some(what) = input["set"].as_str() {
        let on = input["on"].as_bool().ok_or("Geçersiz istek")?;
        if !["mic", "ear", "here"].contains(&what) || what == "here" && on { return Err("Geçersiz istek".into()); }
        let what = what.to_string();
        return alone(move || unsafe { press(&what, on) });
    }
    let get = |k: &str| input[k].as_str().filter(|s| !s.is_empty() && s.chars().count() <= 100).map(String::from).ok_or("Geçersiz istek".to_string());
    let (server, name, nth) = (get("server")?, get("name")?, input["nth"].as_u64().filter(|n| *n < 500).ok_or("Geçersiz istek")? as usize);
    alone(move || unsafe { enter(&server, &name, nth) })
}

/// Micup'a aynı anda tek iş yaptırılır.
fn alone(work: impl FnOnce() -> Result<Value, String> + Send + std::panic::UnwindSafe + 'static) -> Result<Value, String> {
    if JOINING.swap(true, Ordering::AcqRel) { return Err("Micup önceki işi bitiriyor, yeniden dene".into()); }
    let (tx, rx) = mpsc::channel();
    let started = std::thread::Builder::new().spawn(move || {
        let r = with_com(work).unwrap_or_else(|| Err("Micup'a ulaşılamadı".into()));
        JOINING.store(false, Ordering::Release);
        if let Ok(v) = &r { keep(v["view"].clone()); }
        let _ = tx.send(r);
    });
    if started.is_err() { JOINING.store(false, Ordering::Release); return Err("Micup'a ulaşılamadı".into()); }
    rx.recv_timeout(Duration::from_secs(9)).unwrap_or_else(|_| Err("Micup yanıt vermedi".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(class: &str, name: &str) -> Item { Item { button: true, text: false, name: name.into(), class: format!("{class}___x1") } }
    fn t(name: &str) -> Item { Item { button: false, text: true, name: name.into(), class: String::new() } }
    fn i(name: &str) -> Item { Item { button: false, text: false, name: name.into(), class: "VoiceStateIcons.module__icon___b2".into() } }
    fn voice(name: &str) -> Item { b("ChannelItemSurface.module__channelItemSurface ChannelItem.module__channelItemVoice", name) }
    fn row(name: &str) -> Item { b("VoiceParticipantItem.module__participantRow", &format!("{name} adlı kişinin profilini aç")) }
    fn sample(server: &str) -> Vec<Item> {
        vec![b("GuildHeader.module__headerContent", "Kulüp"), t("Kulüp"), row("Sahipsiz"),
            voice("Genel, sesli kanal"), t("Genel"), row("Ada"), t("Ada"), i("Mikrofonun sesi kapalı"), i("Bu katılımcı sağırlaştırıldı"), row("Ben, sesli kanal"),
            voice("Genel, sesli kanal, okunmadı"), t("Genel"), row("Ben"), i("Kamera açık"),
            b("ChannelItemSurface.module__channelItemSurface", "sohbet, kanal"), row("Yazıda"), voice("Boş"), t("Boş"),
            Item { button: false, text: false, name: "x".into(), class: "VoiceConnectionStatus.module__channelSourceLink".into() }, t(server), t("/"), t("Genel"),
            b("AvatarStack.module__avatarButton", "Ada"), b("UserArea.module__userInfo", "Ben çevrimiçi"), t("Ben"),
            b("VoiceConnectionStatus.module__controlButton", "Bağlantıyı kes"), b("UserArea.module__controlButton UserArea.module__active", "Mikrofonun sesini aç"), b("UserArea.module__controlButton", "Kendini sağırlaştır")]
    }
    #[test]
    fn broken_sample_is_no_window() {
        for bad in ["", "0", "-5", "undefined", "12a"] { assert!(stand_in(bad).is_none(), "{bad}"); }
        assert!(stand_in("132").is_some());
    }
    #[test]
    fn reads_channels() {
        let s = parse(&sample("Kulüp"));
        assert_eq!(s.channels.iter().map(|c| (c.name.as_str(), c.people.len())).collect::<Vec<_>>(), [("Genel", 2), ("Genel", 1), ("Boş", 0)]);
        assert_eq!(s.channels[0].people[0], Person { name: "Ada".into(), muted: true, deaf: true, ..Default::default() });
        assert_eq!(s.channels[0].people[1].name, "Ben, sesli kanal");
        assert!(s.channels[1].people[0].camera && !s.channels[1].people[0].muted);
        assert!(s.mic.unwrap().1 && !s.ear.unwrap().1 && s.leave.is_some());
        assert!(s.entered("Kulüp", "Genel", 1) && !s.entered("Kulüp", "Genel", 0) && !s.entered("Kulüp", "Boş", 0));
        assert_eq!((s.mine(), s.nth(1), s.me.as_str()), (Some(1), 1, "Ben")); // aynı adlı iki kanaldan içinde olduğumuz
        let v = s.view();
        assert_eq!((v["channels"][1]["here"].clone(), v["channels"][0]["here"].clone(), v["here"]["with"].clone()), (json!(true), json!(false), json!([])));
    }
    #[test]
    fn other_server_and_empty() {
        let s = parse(&sample("Başka"));
        assert_eq!(s.mine(), None);
        assert_eq!(s.view()["here"], json!({ "server": "Başka", "channel": "Genel", "with": ["Ada"] }));
        assert!(!parse(&[t("x")]).awake && parse(&[]).channels.is_empty());
    }
    #[test]
    fn rejects_bad_requests() {
        for bad in [json!({}), json!({ "server": "a", "name": "", "nth": 0 }), json!({ "server": "a", "name": "b" }), json!({ "server": "a", "name": "b", "nth": -1 }), json!({ "server": "a", "name": "b".repeat(101), "nth": 0 })] { assert_eq!(act(&bad).unwrap_err(), "Geçersiz istek"); }
    }
}
