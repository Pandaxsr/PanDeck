//! config.json: okuma, değişikliği fark etme ve cihazlardan gelen düzenlemeleri denetleyip yazma.
//! Cihazdan yalnızca listedeki uygulamalar, http(s) adresleri, tek bir tuş bileşimi ve OBS işlemleri
//! eklenebilir. Klasör, dosya ve serbest makro yalnızca dosyadan tanımlanır.
use crate::look::Look;
use crate::{apps, front, keys, layout, mic, obs, output, pages, pc, power, setup, steps, widget};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

type Obj = Map<String, Value>;

const DEFAULT: &str = r##"{
  "title": "PanDeck",
  "port": 8787,
  "columns": 5,
  "buttons": [
    { "label": "Önceki", "icon": "prev", "keys": "{Media_Prev}" },
    { "label": "Oynat / Duraklat", "icon": "play", "keys": "{Media_Play_Pause}" },
    { "label": "Sonraki", "icon": "next", "keys": "{Media_Next}" },
    { "label": "Ses kıs", "icon": "volume-down", "keys": "{Volume_Down}", "repeat": true },
    { "label": "Ses aç", "icon": "volume-up", "keys": "{Volume_Up}", "repeat": true },
    { "label": "Sesi kapat", "icon": "mute", "keys": "{Volume_Mute}" },
    { "label": "Ekran alıntısı", "icon": "screenshot", "keys": "#+s" },
    { "label": "Kopyala", "icon": "copy", "keys": "^c" },
    { "label": "Yapıştır", "icon": "paste", "keys": "^v" },
    { "label": "Masaüstü", "icon": "desktop", "keys": "#d" }
  ]
}
"##;

#[derive(Clone)]
pub enum Action { Keys(String), Open(String), Obs, Info(String), Power(String), Output(String), Mic, Mute(String), Share(String), Jog, Layout(String), Page, Widget(String), Steps(Vec<Step>), Wait(Duration), Broken(String) }

/// Sıralı tuşun bir işi; tuşlarla aynı alanlarla yazılır.
#[derive(Clone)]
pub struct Step { pub source: Obj, pub action: Action }

#[derive(Clone)]
pub struct Button { pub id: String, pub source: Obj, pub action: Action, pub icon_key: Option<String>, pub hold: Option<Box<Button>> }

#[derive(Clone)]
pub struct Page { pub name: String, pub auto: String, pub columns: u64, pub buttons: Vec<Button> }

#[derive(Clone)]
pub struct Deck { pub title: String, pub port: u16, pub pages: Vec<Page>, pub version: String, pub alert: [u32; 2], pub updates: bool, pub look: Look }

impl Deck {
    pub fn buttons(&self) -> impl Iterator<Item = &Button> { self.pages.iter().flat_map(|p| &p.buttons) }

    /// Tuşlar ve basılı tutunca yaptıkları ikinci işler.
    pub fn jobs(&self) -> impl Iterator<Item = &Button> { self.buttons().flat_map(|b| std::iter::once(b).chain(b.hold.as_deref())) }

    pub fn describe(&self) -> Value {
        self.pages.iter().map(|p| json!({ "name": p.name, "auto": p.auto, "columns": p.columns, "buttons": p.buttons.iter().map(Button::describe).collect::<Vec<_>>() })).collect()
    }

    pub fn has_auto(&self) -> bool { self.pages.iter().any(|p| !p.auto.is_empty()) }

    /// Verilen programa bağlı sayfanın adı; yoksa boş.
    pub fn page_for(&self, program: &str) -> &str {
        self.pages.iter().find(|p| !p.auto.is_empty() && front::listed(&p.auto, program)).map(|p| p.name.as_str()).unwrap_or("")
    }

    /// Tuşlarda geçen OBS sahneleri.
    pub fn scenes(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for s in self.jobs().map(|b| text(&b.source, "scene")).filter(|s| !s.is_empty()) {
            if !out.iter().any(|o| o == s) { out.push(s.into()); }
        }
        out
    }
}

const MAX_W: u64 = 6;
const MAX_H: u64 = 4;

pub fn sha(s: &str) -> String { Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }

pub fn text<'a>(b: &'a Obj, key: &str) -> &'a str { b.get(key).and_then(Value::as_str).unwrap_or("") }

pub fn kind_of(b: &Obj) -> &'static str {
    if b.get("steps").is_some_and(Value::is_array) { return "steps"; }
    ["keys", "open", "app", "obs", "pc", "power", "output", "mic", "mute", "share", "jog", "layout", "page", "widget", "wait"].into_iter().find(|k| !text(b, k).is_empty()).unwrap_or("")
}

/// Kısayolun gideceği program; boşsa öndekine gider.
fn target_ok(option: &str) -> bool { option.is_empty() || front::valid(front::target(option).1) }

/// Basılı tutunca yapılamayanlar: widget tuş değildir, bekleme yalnızca sırada olur, bilgi tuşu durup okunmak içindir.
const NOT_HELD: [&str; 3] = ["widget", "wait", "pc"];

fn action_of(source: &Obj) -> Action {
    match kind_of(source) {
        "keys" => match keys::parse(text(source, "keys")) {
            Ok(_) if !target_ok(text(source, "option")) => Action::Broken("Kısayolun programı geçersiz".into()),
            Ok(_) => Action::Keys(text(source, "keys").into()),
            Err(e) => Action::Broken(e),
        },
        "open" => Action::Open(text(source, "open").into()),
        "app" => match apps::resolve(text(source, "app")) {
            Some(target) => Action::Open(target),
            None => Action::Broken(format!("Başlat menüsünde \"{}\" bulunamadı", text(source, "app"))),
        },
        "obs" => obs::check(source).map(Action::Broken).unwrap_or(Action::Obs),
        "pc" => match text(source, "pc") {
            m if pc::METRICS.iter().any(|x| x.0 == m) => Action::Info(m.into()),
            m => Action::Broken(format!("Bilinmeyen bilgisayar bilgisi: {m}")),
        },
        "power" => match text(source, "power") {
            a if power::ACTIONS.iter().any(|x| x.0 == a) => Action::Power(a.into()),
            a => Action::Broken(format!("Bilinmeyen güç işlemi: {a}")),
        },
        "output" => match text(source, "output") {
            o if output::check(o) => Action::Output(o.into()),
            _ => Action::Broken("Ses çıkışı bir veya iki ad olmalı".into()),
        },
        "mic" if text(source, "mic") == mic::ALL => Action::Mic,
        "mic" => Action::Broken("Mikrofon yalnızca \"hepsi\" olabilir".into()),
        "mute" => match text(source, "mute") {
            p if front::valid(p) => Action::Mute(p.into()),
            p => Action::Broken(format!("Program adı geçersiz: {p}")),
        },
        "share" => match text(source, "share") {
            p if front::valid(p) => Action::Share(p.into()),
            p => Action::Broken(format!("Program adı geçersiz: {p}")),
        },
        "jog" if text(source, "jog") == "premiere" => Action::Jog,
        "jog" => Action::Broken("Tekerlek yalnızca \"premiere\" olabilir".into()),
        "layout" => match text(source, "layout") {
            l if layout::parse(l).is_some() => Action::Layout(l.into()),
            _ => Action::Broken("Ekran düzeni geçersiz".into()),
        },
        "page" => Action::Page,
        "widget" => match text(source, "widget") {
            w if widget::check(w, text(source, "option")) => Action::Widget(w.into()),
            w => Action::Broken(format!("Widget veya ayarı geçersiz: {w}")),
        },
        "steps" => {
            let list = source["steps"].as_array().map_or(&[][..], |l| l);
            if list.is_empty() || list.len() > steps::MAX { return Action::Broken(format!("steps 1-{} iş içermeli", steps::MAX)); }
            let made: Result<Vec<Step>, String> = list.iter().enumerate()
                .map(|(i, s)| s.as_object().ok_or("geçersiz".to_string()).and_then(Step::new).map_err(|e| format!("{}. adım: {e}", i + 1))).collect();
            made.map_or_else(Action::Broken, Action::Steps)
        }
        "wait" => steps::wait(text(source, "wait")).map_or(Action::Broken("Bekleme 0.1-60 saniye olmalı".into()), Action::Wait),
        _ => Action::Broken("keys, open, app, obs, pc, power, output, mic, mute, share, jog, layout, page, widget veya steps alanı yok".into()),
    }
}

impl Step {
    pub fn new(source: &Obj) -> Result<Step, String> {
        let kind = kind_of(source);
        if !steps::KINDS.contains(&kind) { return Err("bu iş sırada yapılamaz".into()); }
        if !steps::to_ok(source) { return Err("\"to\" yalnızca \"ac\" veya \"kapat\" olabilir; mikrofon, program sesi ve OBS kaydı içindir".into()); }
        match action_of(source) { Action::Broken(why) => Err(why), action => Ok(Step { source: source.clone(), action }) }
    }
}

fn describe_step(s: &Obj) -> Value {
    let kind = kind_of(s);
    json!({ "kind": kind, "value": text(s, kind), "scene": text(s, "scene"), "source": text(s, "source"), "option": text(s, "option"), "to": text(s, "to") })
}

impl Button {
    pub fn new(index: usize, source: Obj) -> Button {
        let id = sha(&format!("{index}{}", Value::Object(source.clone())))[..12].to_string();
        let action = action_of(&source);
        let icon_key = match &action {
            Action::Open(t) if text(&source, "icon").is_empty() && (Path::new(t).is_absolute() || t.starts_with("shell:")) => Some(sha(t)[..32].to_string()),
            _ => None,
        };
        let hold = source.get("hold").and_then(Value::as_object).filter(|_| kind_of(&source) != "widget").map(|h| {
            let mut h = h.clone();
            h.shift_remove("hold");
            let action = if NOT_HELD.contains(&kind_of(&h)) { Action::Broken("bu iş basılı tutunca yapılamaz".into()) } else { action_of(&h) };
            Box::new(Button { id: format!("{id}-tut"), source: h, action, icon_key: None, hold: None })
        });
        Button { id, source, action, icon_key, hold }
    }

    pub fn image(&self) -> Value { self.icon_key.as_ref().map(|k| format!("/icons/{k}.png").into()).unwrap_or(Value::Null) }

    pub fn repeat(&self) -> bool { self.hold.is_none() && self.source.get("repeat") == Some(&Value::Bool(true)) }

    /// Izgarada kapladığı en ve boy.
    pub fn size(&self) -> (u64, u64) {
        let get = |k: &str, max: u64| self.source.get(k).and_then(Value::as_u64).unwrap_or(1).clamp(1, max);
        (get("w", MAX_W), get("h", MAX_H))
    }

    /// Düzenleme ekranının gördüğü hali.
    pub fn describe(&self) -> Value {
        let kind = kind_of(&self.source);
        let mut out = json!({ "id": self.id, "label": text(&self.source, "label"), "icon": text(&self.source, "icon"), "repeat": self.repeat(),
            "kind": kind, "value": text(&self.source, kind), "scene": text(&self.source, "scene"), "source": text(&self.source, "source"), "image": self.image(),
            "w": self.size().0, "h": self.size().1, "color": text(&self.source, "color"), "option": text(&self.source, "option") });
        if kind == "steps" { out["steps"] = self.steps().map(describe_step).collect(); }
        if let Some(h) = &self.hold { out["hold"] = h.describe(); }
        out
    }

    fn steps(&self) -> impl Iterator<Item = &Obj> { self.source.get("steps").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_object) }
}

/// Okunan ayarlar her zaman sayfalıdır; sayfasız eski dosya tek sayfa sayılır (ikinci değer true).
fn read(path: &Path) -> Result<(Obj, bool), String> {
    parse(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
}

fn parse(raw: &str) -> Result<(Obj, bool), String> {
    let mut raw = match serde_json::from_str(raw.trim_start_matches('\u{feff}')) {
        Ok(Value::Object(o)) => o,
        Ok(_) => return Err("dosya { ile başlamalı".into()),
        Err(e) => return Err(e.to_string()),
    };
    let old = !raw.contains_key("pages");
    if old {
        let buttons = raw.shift_remove("buttons").filter(Value::is_array).ok_or("\"pages\" veya \"buttons\" listesi yok")?;
        let columns = raw.shift_remove("columns").unwrap_or(5.into());
        raw.insert("pages".into(), json!([{ "name": "Genel", "columns": columns, "buttons": buttons }]));
    }
    let pages = raw["pages"].as_array().filter(|p| !p.is_empty()).ok_or("\"pages\" en az bir sayfa içermeli")?;
    if let Some(i) = pages.iter().position(|p| !p["buttons"].is_array()) { return Err(format!("{}. sayfada \"buttons\" listesi yok", i + 1)); }
    Ok((raw, old))
}

/// Yedekten geri alınan alanlar. Port bilgisayara özeldir, olduğu gibi kalır.
const KEPT: [&str; 4] = ["title", "look", "alert", "pages"];
const BEFORE: &str = "config.yukleme-oncesi.json";

/// Yedek dosyasını uygulamadan inceler: geri alınacak alanlar ve kullanıcıya gösterilecek özet.
/// Dosya başkasından gelmiş olabilir; program açan ve birden çok tuşa basan işler ayrıca listelenir.
pub fn inspect(file: &str) -> Result<(Obj, Value), String> {
    let (mut raw, _) = parse(file).map_err(|e| format!("Bu dosya bir PanDeck yedeği değil: {e}"))?;
    raw.retain(|k, _| KEPT.contains(&k.as_str()));
    let lists: Vec<&Vec<Value>> = raw["pages"].as_array().into_iter().flatten().filter_map(|p| p["buttons"].as_array()).collect();
    if lists.len() > 100 || lists.iter().map(|l| l.len()).sum::<usize>() > 1200 { return Err("Dosyada çok fazla sayfa veya tuş var".into()); }
    if lists.iter().any(|l| l.iter().any(|b| !b.is_object())) { return Err("Dosyada geçersiz bir tuş var".into()); }
    let (mut missing, mut special, mut count) = (vec![], vec![], 0);
    for b in lists.into_iter().flatten().filter_map(Value::as_object) {
        count += 1;
        let made = Button::new(0, b.clone());
        for job in std::iter::once(&made).chain(made.hold.as_deref()) {
            if let Action::Broken(why) = &job.action { missing.push(format!("{}: {why}", text(b, "label"))); }
            for s in std::iter::once(&job.source).chain(job.steps()) {
                let v = text(s, kind_of(s));
                if match kind_of(s) { "open" => !is_web(v), "keys" => !keys::is_single_chord(v), _ => false } { special.push(format!("{}: {v}", text(b, "label"))); }
            }
        }
    }
    let pages: Vec<&str> = raw["pages"].as_array().into_iter().flatten().map(|p| p["name"].as_str().unwrap_or("Sayfa")).collect();
    let view = json!({ "pages": pages, "buttons": count, "missing": missing, "special": special });
    Ok((raw, view))
}

fn limit(v: u64) -> u32 { if v == 0 { 0 } else { v.clamp(40, 105) as u32 } }

fn build(raw: &Obj) -> Deck {
    let mut index = 0;
    let pages: Vec<Page> = raw["pages"].as_array().unwrap().iter().enumerate().map(|(i, p)| Page {
        name: p["name"].as_str().filter(|n| !n.is_empty()).map(String::from).unwrap_or(format!("Sayfa {}", i + 1)),
        auto: p["auto"].as_str().unwrap_or("").trim().into(),
        columns: p["columns"].as_u64().unwrap_or(5).clamp(1, 10),
        buttons: p["buttons"].as_array().unwrap().iter().filter_map(|b| b.as_object().cloned()).map(|b| { index += 1; Button::new(index - 1, b) }).collect(),
    }).collect();
    for b in pages.iter().flat_map(|p| &p.buttons).flat_map(|b| std::iter::once(b).chain(b.hold.as_deref())) {
        if let Action::Broken(why) = &b.action { crate::log(&format!("{}: {why}", text(&b.source, "label"))); }
    }
    Deck {
        title: raw.get("title").and_then(Value::as_str).unwrap_or("PanDeck").into(),
        port: raw.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()).filter(|p| *p > 0).unwrap_or(8787),
        version: { let mut r = raw.clone(); r.shift_remove("alert"); r.shift_remove("updates"); sha(&Value::Object(r).to_string())[..12].into() }, // uyarı sınırı tuşları değiştirmez
        alert: ["cpu", "gpu"].map(|k| raw.get("alert").and_then(|a| a[k].as_u64())).iter().zip(pc::LIMITS).map(|(v, d)| v.map_or(d, limit)).collect::<Vec<_>>().try_into().unwrap(),
        updates: raw.get("updates") != Some(&Value::Bool(false)),
        look: Look::read(raw.get("look")),
        pages,
    }
}

fn write(path: &Path, raw: &Obj, backup: &str) -> Result<(), String> {
    let run = || -> std::io::Result<()> {
        if !backup.is_empty() { std::fs::copy(path, path.with_file_name(backup))?; }
        let temp = path.with_file_name("config.json.tmp");
        std::fs::write(&temp, format(raw))?;
        std::fs::rename(&temp, path)
    };
    run().map_err(|e| format!("Kaydedilemedi: {e}"))
}

pub struct Store { pub path: PathBuf, stamp: Option<SystemTime>, pub deck: Arc<Deck> }

impl Store {
    /// İlk açılışta exe'nin yanındaki eski ayarları (config.json, data/devices.json) içeri alır.
    pub fn open(dir: &Path) -> Result<Store, String> {
        let path = dir.join("config.json");
        if !path.exists() {
            let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default();
            if read(&beside.join("config.json")).is_ok() {
                std::fs::copy(beside.join("config.json"), &path).map_err(|e| e.to_string())?;
                if !dir.join("devices.json").exists() {
                    let _ = std::fs::copy(beside.join("data").join("devices.json"), dir.join("devices.json"));
                }
                crate::log("Exe'nin yanındaki ayarlar içeri alındı.");
            } else {
                std::fs::write(&path, DEFAULT).map_err(|e| e.to_string())?;
            }
        }
        let (mut raw, old) = read(&path)?;
        if old {
            // Tuşlar "Genel" sayfasında kalır; kurulu programların hazır sayfaları bir kez eklenir.
            let scenes = build(&raw).scenes();
            let extra = pages::ready(&apps::names(), &scenes).into_iter().filter(|p| p.0).map(|p| Value::Object(p.1));
            raw["pages"].as_array_mut().unwrap().extend(extra);
            write(&path, &raw, "config.sayfasiz.json")?;
            crate::log("Ayarlar sayfalı düzene geçirildi.");
        }
        // 2.2'de eklenen hazır sayfalarda "auto" alanı yoktu. Cihazdan kapatılınca boş yazılır, yeniden eklenmez.
        let mut linked = false;
        for p in raw["pages"].as_array_mut().unwrap().iter_mut().filter_map(Value::as_object_mut).filter(|p| !p.contains_key("auto")) {
            if let Some((_, exe)) = pages::AUTO.iter().find(|a| a.0 == text(p, "name")) {
                p.insert("auto".into(), (*exe).into());
                linked = true;
            }
        }
        // 2.13: görünüm ayarı yoksa bir kez ana sayfa eklenir. Silinirse geri gelmez.
        let new = !raw.contains_key("look");
        if new {
            let pages = raw["pages"].as_array_mut().unwrap();
            if pages.len() < 12 && !pages.iter().any(|p| p["name"] == pages::HOME) {
                let keys = pages[0]["buttons"].as_array().into_iter().flatten().filter(|b| b.is_object() && b["widget"].is_null()).take(6).cloned().collect();
                pages.insert(0, Value::Object(pages::home(keys)));
            }
            raw.insert("look".into(), Look::read(None).save());
        }
        if linked || new { write(&path, &raw, if new { "config.2.12.json" } else { "config.yedek.json" })?; }
        Ok(Store { stamp: modified(&path), deck: build(&raw).into(), path })
    }

    /// Dosya elle değiştirildiyse yeniden okur; bozuksa son sağlam hali korur.
    pub fn sync(&mut self) {
        let stamp = modified(&self.path);
        if stamp == self.stamp { return; }
        self.stamp = stamp;
        match read(&self.path) {
            Ok((raw, _)) => self.deck = build(&raw).into(),
            Err(e) => crate::log(&format!("config.json okunamadı, önceki ayarlar kullanılıyor: {e}")),
        }
    }

    /// Sıcaklık uyarısının sınırları; 0 kapatır.
    pub fn save_alert(&mut self, input: &Value) -> Result<(), String> {
        let get = |k: &str| input[k].as_u64().filter(|v| *v == 0 || (40..=105).contains(v)).ok_or("Geçersiz sınır");
        let (cpu, gpu) = (get("cpu")?, get("gpu")?);
        let (mut raw, _) = read(&self.path)?;
        raw.insert("alert".into(), json!({ "cpu": cpu, "gpu": gpu }));
        write(&self.path, &raw, "")?;
        self.stamp = modified(&self.path);
        self.deck = build(&raw).into();
        Ok(())
    }

    /// Yeni sürüm haberi açık mı.
    pub fn save_updates(&mut self, on: bool) -> Result<(), String> {
        let (mut raw, _) = read(&self.path)?;
        raw.insert("updates".into(), on.into());
        write(&self.path, &raw, "")?;
        self.stamp = modified(&self.path);
        self.deck = build(&raw).into();
        Ok(())
    }

    pub fn save_look(&mut self, input: &Value) -> Result<(), String> {
        let look = Look::check(input)?;
        let (mut raw, _) = read(&self.path)?;
        raw.insert("look".into(), look.save());
        write(&self.path, &raw, "")?;
        self.stamp = modified(&self.path);
        self.deck = build(&raw).into();
        Ok(())
    }

    /// Yedekleme sayfasının indirdiği dosya; config.json ile aynı düzendedir.
    pub fn export(&self) -> Result<String, String> {
        let (mut raw, _) = read(&self.path)?;
        raw.retain(|k, _| KEPT.contains(&k.as_str()));
        Ok(format(&raw))
    }

    /// Yedeği uygular. Şimdiki ayarlar önce ayrı bir dosyaya kopyalanır; bozuk olsalar da yükleme yapılabilir.
    pub fn restore(&mut self, new: Obj) -> Result<(), String> {
        let mut raw = read(&self.path).map(|r| r.0).unwrap_or_else(|_| { let mut o = Obj::new(); o.insert("port".into(), self.deck.port.into()); o });
        for (k, v) in new { raw.insert(k, v); }
        if !raw.contains_key("look") { raw.insert("look".into(), self.deck.look.save()); }
        write(&self.path, &raw, BEFORE)?;
        self.stamp = modified(&self.path);
        self.deck = build(&raw).into();
        Ok(())
    }

    pub fn can_undo(&self) -> bool { self.path.with_file_name(BEFORE).exists() }

    /// Son yüklemeden önceki ayarlara döner; bir daha çağrılırsa yüklenene geri gelir.
    pub fn undo(&mut self) -> Result<(), String> {
        let old = std::fs::read_to_string(self.path.with_file_name(BEFORE)).map_err(|_| "Geri alınacak yükleme yok".to_string())?;
        self.restore(inspect(&old)?.0)
    }

    /// Kurulumun hazırladığı sayfa veya tuşları ekler. Tuşlar sunucunun kendi şablonundandır.
    pub fn install(&mut self, change: setup::Change) -> Result<(), String> {
        let (mut raw, _) = read(&self.path)?;
        let pages = raw["pages"].as_array_mut().unwrap();
        let place = match change.page {
            Some(p) => p,
            None if change.template.is_empty() => return Ok(()),
            None if pages.len() >= 20 => return Err("En fazla 20 sayfa olabilir".into()),
            None => { pages.push(Value::Object(change.template)); pages.len() - 1 }
        };
        let list = pages.get_mut(place).and_then(|p| p["buttons"].as_array_mut()).ok_or("Sayfa bulunamadı")?;
        if change.add.is_empty() && !change.behind && change.page.is_some() { return Ok(()); }
        if list.len() + change.add.len() > 60 { return Err("Bir sayfada en fazla 60 tuş olabilir".into()); }
        list.extend(change.add);
        if change.behind { setup::behind(list); }
        write(&self.path, &raw, "config.yedek.json")?;
        self.stamp = modified(&self.path);
        self.deck = build(&raw).into();
        Ok(())
    }

    pub fn save(&mut self, input: &Value) -> Result<(), String> {
        let list = input["pages"].as_array().filter(|l| !l.is_empty()).ok_or("En az bir sayfa kalmalı")?;
        if list.len() > 20 { return Err("En fazla 20 sayfa olabilir".into()); }
        let names = apps::names();
        let mut pages: Vec<Value> = Vec::new();
        for p in list {
            let p = p.as_object().ok_or("Geçersiz sayfa")?;
            let name = field(p, "name", 20, "Sayfa adı")?;
            if name.is_empty() { return Err("Sayfaya bir ad ver".into()); }
            let auto = field(p, "auto", 100, "Program adı")?;
            if auto.contains(['\\', '/', ':']) { return Err("Program adı geçersiz".into()); }
            let columns = p.get("columns").and_then(Value::as_u64).filter(|c| (1..=10).contains(c)).ok_or("Sütun sayısı 1-10 arasında olmalı")?;
            let list = p.get("buttons").and_then(Value::as_array).ok_or("Geçersiz sayfa")?;
            if list.len() > 60 { return Err("Bir sayfada en fazla 60 tuş olabilir".into()); }
            let mut buttons = Vec::new();
            for b in list {
                let b = b.as_object().ok_or("Geçersiz tuş")?;
                let original = self.deck.buttons().find(|o| o.id == text(b, "id"));
                buttons.push(Value::Object(clean(b, original, &names)?));
            }
            pages.push(json!({ "name": name, "auto": auto, "columns": columns, "buttons": buttons }));
        }
        let (mut raw, _) = read(&self.path)?;
        raw.insert("pages".into(), pages.into());
        write(&self.path, &raw, "config.yedek.json")?;
        self.stamp = modified(&self.path);
        self.deck = build(&raw).into();
        Ok(())
    }
}

fn modified(path: &Path) -> Option<SystemTime> { std::fs::metadata(path).and_then(|m| m.modified()).ok() }

fn field(b: &Obj, key: &str, max: usize, what: &str) -> Result<String, String> {
    let s = text(b, key).trim();
    if s.chars().count() > max || s.chars().any(char::is_control) { return Err(format!("{what} geçersiz veya çok uzun")); }
    Ok(s.into())
}

fn is_web(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.strip_prefix("https://").or(lower.strip_prefix("http://"))
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_alphanumeric() || c == '[') && !rest.contains(|c: char| c.is_whitespace() || "\"<>\\^`{|}".contains(c)))
}

fn clean(b: &Obj, original: Option<&Button>, names: &[String]) -> Result<Obj, String> {
    // Dokunulmayan tuş olduğu gibi kalır (uygulaması sonradan kaldırılmış olsa bile).
    if let Some(o) = original {
        let before = o.describe();
        let same = ["label", "icon", "kind", "value", "scene", "source", "color", "option"].iter().all(|k| text(b, k) == before[*k].as_str().unwrap_or(""));
        let size = |k: &str| b.get(k).and_then(Value::as_u64).unwrap_or(1) == before[k];
        if same && ["steps", "hold"].iter().all(|k| *b.get(*k).unwrap_or(&Value::Null) == before[*k]) && size("w") && size("h") && (b.get("repeat") == Some(&Value::Bool(true))) == o.repeat() { return Ok(o.source.clone()); }
    }
    let mut label = field(b, "label", 40, "Ad")?;
    if text(b, "kind") == "widget" { label = widget::name(text(b, "value")).unwrap_or("").into(); }
    if label.is_empty() { return Err("Tuşa bir ad ver".into()); }
    let icon = field(b, "icon", 20, "Simge")?;
    let kind = text(b, "kind");
    if kind == "wait" { return Err(format!("{label}: ne yapacağını seç")); } // bekleme yalnızca sıranın içinde olur
    let mut out = Obj::new();
    out.insert("label".into(), label.clone().into());
    if !icon.is_empty() { out.insert("icon".into(), icon.into()); }
    if kind == "steps" {
        let list = b.get("steps").and_then(Value::as_array).filter(|l| !l.is_empty()).ok_or(format!("{label}: en az bir adım ekle"))?;
        if list.len() > steps::MAX { return Err(format!("{label}: en fazla {} adım olabilir", steps::MAX)); }
        let made: Result<Vec<Value>, String> = list.iter().enumerate().map(|(i, s)| {
            let s = s.as_object().ok_or("Geçersiz adım")?;
            let what = format!("{}. adım", i + 1);
            if !steps::KINDS.contains(&text(s, "kind")) { return Err(format!("{what}: ne yapacağını seç")); }
            // Dosyada elle yazılmış bir iş (ör. exe yolu) değişmediyse kalır; yenisi cihazdan eklenemez.
            let same = original.and_then(|o| o.steps().find(|x| kind_of(x) == text(s, "kind") && text(x, kind_of(x)) == text(s, "value")));
            let mut step = Obj::new();
            work(&mut step, s, same, names, &what)?;
            if !text(s, "to").is_empty() { step.insert("to".into(), text(s, "to").into()); }
            if !steps::to_ok(&step) { return Err(format!("{what}: ayarı geçersiz")); }
            Ok(Value::Object(step))
        }).collect();
        out.insert("steps".into(), made?.into());
    } else {
        work(&mut out, b, original.map(|o| &o.source).filter(|o| kind_of(o) == kind), names, &label)?;
    }
    let color = text(b, "color");
    if !color.is_empty() {
        if !widget::COLORS.contains(&color) { return Err(format!("{label}: renk geçersiz")); }
        out.insert("color".into(), color.into());
    }
    for (k, max) in [("w", MAX_W), ("h", MAX_H)] {
        let v = b.get(k).map_or(Some(1), Value::as_u64).filter(|v| (1..=max).contains(v)).ok_or(format!("{label}: boyut geçersiz"))?;
        if v > 1 { out.insert(k.into(), v.into()); }
    }
    if let Some(h) = b.get("hold").filter(|h| !h.is_null()) {
        let h = h.as_object().filter(|_| kind != "widget").ok_or(format!("{label}: basılı tutma işi geçersiz"))?;
        if NOT_HELD.contains(&text(h, "kind")) || h.get("hold").is_some_and(|x| !x.is_null()) { return Err(format!("{label}: bu iş basılı tutunca yapılamaz")); }
        let mut made = clean(h, original.and_then(|o| o.hold.as_deref()), names).map_err(|e| format!("Basılı tutunca: {e}"))?;
        for k in ["icon", "color", "w", "h", "repeat"] { made.shift_remove(k); } // bunlar tuşun kendisinindir
        out.insert("hold".into(), made.into());
    } else if kind == "keys" && b.get("repeat") == Some(&Value::Bool(true)) { out.insert("repeat".into(), true.into()); }
    Ok(out)
}

/// Tuşun veya adımın yapacağı işi denetleyip yazar. `old`, aynı türdeki önceki halidir.
fn work(out: &mut Obj, b: &Obj, old: Option<&Obj>, names: &[String], label: &str) -> Result<(), String> {
    let value = field(b, "value", 1000, "Değer")?;
    let kind = text(b, "kind");
    if value.is_empty() { return Err(format!("{label}: ne yapacağını seç")); }
    let same = old.is_some_and(|o| text(o, kind) == value);
    match kind {
        "app" if !same && !names.contains(&value) => return Err(format!("{label}: uygulama listede yok")),
        "open" if !same && !is_web(&value) => return Err(format!("{label}: yalnızca http veya https adresi eklenebilir")),
        "keys" if !same && !keys::is_single_chord(&value) => return Err(format!("{label}: kısayol geçersiz")),
        "pc" if !pc::METRICS.iter().any(|m| m.0 == value) => return Err(format!("{label}: bilinmeyen bilgisayar bilgisi")),
        "power" if !power::ACTIONS.iter().any(|a| a.0 == value) => return Err(format!("{label}: bilinmeyen güç işlemi")),
        "output" if !output::check(&value) => return Err(format!("{label}: ses çıkışı geçersiz")),
        "mic" if value != mic::ALL => return Err(format!("{label}: mikrofon ayarı geçersiz")),
        "mute" | "share" if !front::valid(&value) => return Err(format!("{label}: program seçilmemiş")),
        "keys" if !target_ok(text(b, "option")) => return Err(format!("{label}: kısayolun programı geçersiz")),
        "jog" if value != "premiere" => return Err(format!("{label}: tekerlek geçersiz")),
        "layout" if layout::parse(&value).is_none() => return Err(format!("{label}: düzen geçersiz")),
        "page" if value.chars().count() > 20 => return Err(format!("{label}: sayfa geçersiz")),
        "widget" if !widget::check(&value, text(b, "option")) => return Err(format!("{label}: ayarı eksik veya geçersiz")),
        "wait" if steps::wait(&value).is_none() => return Err(format!("{label}: bekleme 0,1-60 saniye olmalı")),
        "wait" | "app" | "open" | "keys" | "obs" | "pc" | "power" | "output" | "mic" | "mute" | "share" | "jog" | "layout" | "page" | "widget" => {}
        _ => return Err(format!("{label}: ne yapacağını seç")),
    }
    out.insert(kind.into(), value.clone().into());
    if kind == "obs" {
        if value == "source" {
            out.insert("source".into(), field(b, "source", 200, "Kaynak")?.into());
            if !text(b, "scene").is_empty() { out.insert("scene".into(), field(b, "scene", 200, "Sahne")?.into()); }
        }
        if value == "scene" { out.insert("scene".into(), field(b, "scene", 200, "Sahne")?.into()); }
        if let Some(input) = old.filter(|_| value == "mic").and_then(|o| o.get("input")) { out.insert("input".into(), input.clone()); }
        if let Some(problem) = obs::check(out) { return Err(format!("{label}: {problem}")); }
    }
    if (kind == "widget" || kind == "keys") && !text(b, "option").is_empty() { out.insert("option".into(), field(b, "option", if kind == "keys" { 105 } else { 80 }, "Ayar")?.into()); }
    Ok(())
}

/// Dosyayı elle düzenlemek kolay kalsın diye her tuş tek satıra yazılır.
fn format(raw: &Obj) -> String {
    let pairs = |o: &Obj, skip: &str| o.iter().filter(|(k, _)| *k != skip).map(|(k, v)| format!("{}: {v}", Value::from(k.as_str()))).collect::<Vec<_>>();
    let pages: Vec<String> = raw["pages"].as_array().into_iter().flatten().filter_map(Value::as_object).map(|p| {
        let lines: Vec<String> = p["buttons"].as_array().into_iter().flatten().filter_map(Value::as_object).map(|b| format!("        {{ {} }}", pairs(b, "").join(", "))).collect();
        let head: String = pairs(p, "buttons").iter().map(|x| format!("{x}, ")).collect();
        if lines.is_empty() { format!("    {{ {head}\"buttons\": [] }}") } else { format!("    {{ {head}\"buttons\": [\n{}\n    ] }}", lines.join(",\n")) }
    }).collect();
    let head: String = pairs(raw, "pages").iter().map(|x| format!("  {x},\n")).collect();
    format!("{{\n{head}  \"pages\": [\n{}\n  ]\n}}\n", pages.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_and_format_round_trip() {
        let path = std::env::temp_dir().join(format!("deck-config-{}.json", std::process::id()));
        std::fs::write(&path, DEFAULT).unwrap();
        let (raw, old) = read(&path).unwrap();
        assert!(old);
        let deck = build(&raw);
        assert_eq!((deck.pages.len(), deck.pages[0].name.as_str(), deck.pages[0].columns, deck.pages[0].buttons.len()), (1, "Genel", 5, 10));
        assert!(deck.buttons().all(|b| !matches!(b.action, Action::Broken(_))));
        std::fs::write(&path, format(&raw)).unwrap();
        assert_eq!(read(&path).unwrap(), (raw, false));
        for bad in ["[]", "{}", r#"{"pages":[]}"#, r#"{"pages":[{"name":"a"}]}"#, r#"{"pages":[1]}"#, r#"{"buttons":1}"#] {
            std::fs::write(&path, bad).unwrap();
            assert!(read(&path).is_err(), "{bad}");
        }
        let _ = std::fs::remove_file(path);
    }
    #[test]
    fn finds_page_for_program() {
        let raw: Obj = serde_json::from_str(r#"{"pages":[{"name":"Genel","buttons":[]},{"name":"PS","auto":"Photoshop.exe","buttons":[]}]}"#).unwrap();
        let deck = build(&raw);
        assert!(deck.has_auto());
        assert_eq!([deck.page_for("photoshop.EXE"), deck.page_for("obs64.exe"), deck.page_for("")], ["PS", "", ""]);
    }
    #[test]
    fn sizes_and_widgets() {
        let b = |s: &str| clean(&serde_json::from_str(s).unwrap(), None, &[]);
        let ok = b(r#"{"label":"x","kind":"widget","value":"hava","option":"Ankara|39.92|32.85","w":2,"h":1}"#).unwrap();
        assert_eq!(Value::Object(ok), json!({ "label": "Hava durumu", "widget": "hava", "option": "Ankara|39.92|32.85", "w": 2 }));
        assert!(b(r#"{"label":"Git","kind":"page","value":"Yayın","color":"mavi","h":2}"#).is_ok());
        for bad in [r#"{"kind":"widget","value":"yok"}"#, r#"{"kind":"widget","value":"saat","w":7}"#, r#"{"kind":"widget","value":"saat","h":0}"#, r#"{"kind":"widget","value":"saat","w":"2"}"#,
            r#"{"label":"a","kind":"keys","value":"^c","color":"red"}"#, r#"{"label":"a","kind":"page","value":""}"#] { assert!(b(bad).is_err(), "{bad}"); }
    }
    #[test]
    fn step_buttons() {
        let b = |s: &str, o: Option<&Button>| clean(&serde_json::from_str(s).unwrap(), o, &["OBS Studio".into()]);
        let ok = b(r#"{"label":"Yayın","icon":"list","kind":"steps","value":"","steps":[{"kind":"open","value":"https://a.b"},{"kind":"wait","value":"2"},{"kind":"obs","value":"scene","scene":"Oyun"},{"kind":"obs","value":"source","source":"Kamera","to":"kapat"},{"kind":"mic","value":"hepsi","to":"ac"},{"kind":"keys","value":"^c","option":"a.exe"}]}"#, None).unwrap();
        assert_eq!(Value::Object(ok.clone()), json!({ "label": "Yayın", "icon": "list", "steps": [{ "open": "https://a.b" }, { "wait": "2" }, { "obs": "scene", "scene": "Oyun" }, { "obs": "source", "source": "Kamera", "to": "kapat" }, { "mic": "hepsi", "to": "ac" }, { "keys": "^c", "option": "a.exe" }] }));
        let button = Button::new(0, ok.clone());
        assert!(matches!(&button.action, Action::Steps(l) if l.len() == 6));
        assert_eq!(clean(button.describe().as_object().unwrap(), Some(&button), &[]).unwrap(), ok);
        for bad in ["[]", r#"[{"kind":"power","value":"shutdown"}]"#, r#"[{"kind":"steps","value":"x"}]"#, r#"[{"kind":"open","value":"C:\\x.exe"}]"#, r#"[{"kind":"wait","value":"61"}]"#, r#"[{"kind":"keys","value":"a","to":"ac"}]"#,
            r#"[{"kind":"mic","value":"hepsi","to":"belki"}]"#, r#"[{"kind":"app","value":""}]"#, r#"[{"kind":"app","value":"Yok"}]"#, r#"[{"kind":"obs","value":"scene"}]"#, r#"[{"kind":"obs","value":"source"}]"#, r#"[{"kind":"obs","value":"scene","scene":"a","to":"ac"}]"#, "[1]", "{}"] {
            assert!(b(&format!(r#"{{"label":"x","kind":"steps","value":"","steps":{bad}}}"#), None).is_err(), "{bad}");
        }
        let many = vec![json!({ "kind": "wait", "value": "1" }); steps::MAX + 1];
        assert!(clean(json!({ "label": "x", "kind": "steps", "steps": many }).as_object().unwrap(), None, &[]).is_err());
        assert!(b(r#"{"label":"x","kind":"wait","value":"1"}"#, None).is_err());
        // Dosyada elle yazılmış exe yolu, başka adım değişince kaybolmaz; başka yola çevrilemez.
        let own = Button::new(0, serde_json::from_str(r#"{"label":"x","steps":[{"open":"C:\\Windows"},{"wait":"1"}]}"#).unwrap());
        let edit = |path: &str| clean(json!({ "label": "x", "kind": "steps", "steps": [{ "kind": "wait", "value": "3" }, { "kind": "open", "value": path }] }).as_object().unwrap(), Some(&own), &[]);
        assert_eq!(edit("C:\\Windows").unwrap()["steps"], json!([{ "wait": "3" }, { "open": "C:\\Windows" }]));
        assert!(edit("C:\\Windows\\regedit.exe").is_err());
        for bad in [r#"{"steps":[]}"#, r#"{"steps":[1]}"#, r#"{"steps":[{"power":"lock"}]}"#, r#"{"steps":[{"steps":[]}]}"#, r#"{"wait":"0"}"#] { assert!(matches!(Button::new(0, serde_json::from_str(bad).unwrap()).action, Action::Broken(_)), "{bad}"); }
    }
    #[test]
    fn second_job_when_held() {
        let c = |v: Value, o: Option<&Button>| clean(v.as_object().unwrap(), o, &[]);
        let b = |hold: Value| json!({ "label": "Mikrofon", "kind": "keys", "value": "^+m", "repeat": true, "hold": hold });
        let out = c(b(json!({ "label": "Sağır", "kind": "keys", "value": "^+d", "option": "arka:Discord.exe", "w": 2, "color": "mavi", "repeat": true })), None).unwrap();
        assert_eq!(Value::Object(out.clone()), json!({ "label": "Mikrofon", "keys": "^+m", "hold": { "label": "Sağır", "keys": "^+d", "option": "arka:Discord.exe" } }));
        let made = Button::new(0, out.clone());
        assert!(!made.repeat() && made.hold.as_ref().unwrap().id == format!("{}-tut", made.id));
        // Dokunulmayan tuş aynı kalır; yalnızca ikinci iş değişince de kaydedilir, kaldırılınca gider.
        assert_eq!(c(made.describe(), Some(&made)).unwrap(), out);
        let mut d = made.describe();
        d["hold"]["value"] = "^+x".into();
        assert_eq!(c(d.clone(), Some(&made)).unwrap()["hold"]["keys"], "^+x");
        d["hold"] = Value::Null;
        assert!(!c(d, Some(&made)).unwrap().contains_key("hold"));
        assert!(c(b(json!({ "label": "a", "kind": "steps", "steps": [{ "kind": "mic", "value": "hepsi" }] })), None).is_ok());
        for bad in [json!(1), json!([]), json!({}), json!({ "label": "", "kind": "mic", "value": "hepsi" }), json!({ "label": "a", "kind": "wait", "value": "1" }), json!({ "label": "a", "kind": "pc", "value": "cpu" }), json!({ "label": "a", "kind": "widget", "value": "saat" }),
            json!({ "label": "a", "kind": "open", "value": "C:\\x.exe" }), json!({ "label": "a", "kind": "mic", "value": "hepsi", "hold": { "label": "b", "kind": "mic", "value": "hepsi" } })] { assert!(c(b(bad.clone()), None).is_err(), "{bad}"); }
        assert!(c(json!({ "kind": "widget", "value": "saat", "hold": { "label": "a", "kind": "mic", "value": "hepsi" } }), None).is_err());
        // Dosyada elle yazılmış exe yolu kalır, cihazdan başkasına çevrilemez.
        let own = Button::new(0, serde_json::from_str(r#"{"label":"x","keys":"a","hold":{"label":"y","open":"C:\\Windows"}}"#).unwrap());
        let mut d = own.describe();
        d["label"] = "z".into();
        assert_eq!(c(d.clone(), Some(&own)).unwrap()["hold"]["open"], "C:\\Windows");
        d["hold"]["value"] = "C:\\x.exe".into();
        assert!(c(d, Some(&own)).is_err());
        assert!(matches!(Button::new(0, serde_json::from_str(r#"{"label":"x","keys":"a","hold":{"pc":"cpu"}}"#).unwrap()).hold.unwrap().action, Action::Broken(_)));
    }
    #[test]
    fn home_page_is_added_once() {
        let dir = std::env::temp_dir().join(format!("deck-ana-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("config.json"), r#"{"pages":[{"name":"Genel","auto":"","buttons":[{"label":"A","keys":"^a"},{"label":"B","keys":"^b"}]}]}"#).unwrap();
        let mut s = Store::open(&dir).unwrap();
        assert_eq!(s.deck.pages.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), [pages::HOME, "Genel"]);
        assert!(s.deck.buttons().all(|b| !matches!(b.action, Action::Broken(_))));
        assert!(dir.join("config.2.12.json").exists());
        let mut pages = s.deck.describe();
        pages.as_array_mut().unwrap().remove(0);
        s.save(&json!({ "pages": pages })).unwrap();
        assert_eq!(Store::open(&dir).unwrap().deck.pages.len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn backup_and_restore() {
        let dir = std::env::temp_dir().join(format!("deck-yedek-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, r##"{"port":9000,"look":{"theme":"zen"},"pages":[{"name":"A","buttons":[{"label":"x","keys":"^c"}]}]}"##).unwrap();
        let mut s = Store::open(&dir).unwrap();
        let file = s.export().unwrap();
        assert!(!file.contains("9000") && s.undo().is_err() && !s.can_undo());
        let other = r##"{"port":1,"kotu":1,"look":{"theme":"studyo"},"pages":[{"name":"B","buttons":[
            {"label":"p","open":"C:\\a.exe"},{"label":"w","open":"https://a.b"},{"label":"m","keys":"#r{Enter}"},{"label":"h","keys":"^c","hold":{"open":"shell:x"}},
            {"label":"s","steps":[{"keys":"^v"},{"open":"D:\\b.bat"}]},{"label":"yok","app":"Böyle Program Yok 9"}]}]}"##;
        let (raw, view) = inspect(other).unwrap();
        assert_eq!((view["buttons"].as_u64(), view["special"].as_array().unwrap().len(), view["missing"].as_array().unwrap().len()), (Some(6), 4, 1), "{view}");
        s.restore(raw).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(s.deck.port == 9000 && s.deck.pages[0].name == "B" && !text.contains("kotu") && s.can_undo());
        s.undo().unwrap();
        assert_eq!(s.export().unwrap(), file);
        std::fs::write(&path, "bozuk").unwrap();
        s.restore(inspect(&file).unwrap().0).unwrap();
        assert_eq!((s.export().unwrap(), Store::open(&dir).unwrap().deck.port), (file, 9000));
        for bad in ["", "[]", "{}", r#"{"pages":[]}"#, r#"{"pages":[1]}"#, r#"{"pages":[{"buttons":[1]}]}"#] { assert!(inspect(bad).is_err(), "{bad}"); }
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn web_only() {
        for ok in ["https://youtube.com", "http://192.168.1.5:80/a?b=c&d=%20", "HTTPS://A.b/#x"] { assert!(is_web(ok), "{ok}"); }
        for bad in ["file:///C:/x.exe", "C:\\x.exe", "https://", "https://a b", "https://a\"b", "javascript:1", "https:///x"] { assert!(!is_web(bad), "{bad}"); }
    }
}
