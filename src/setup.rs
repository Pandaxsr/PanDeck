//! Kurulum: seçilen uygulamanın sayfasını, tuşlarını ve yapılabiliyorsa ayarlarını kurar; kalanı adım adım anlatır.
//! Hiçbir tuş veya sahne silinmez ya da değiştirilmez; yalnızca eksikler, cihazda seçilirse eklenir.
use crate::config::{kind_of, sha, text, Deck};
use crate::{apps, front, keys, obs, pages};
use serde_json::{json, Map, Value};

type Obj = Map<String, Value>;

/// Programın kendi ayarında bir kez atanması gereken kısayollar: (işlem, kısayol)
const MICUP: [(&str, &str); 4] = [("Mikrofonu aç/kapat", "^+m"), ("Sağırlaştırmayı aç/kapat", "^+d"), ("Kamerayı aç/kapat", "^+{F9}"), ("Sesten ayrıl", "^+{F11}")];
/// Discord'un hazır kısayolu yalnızca öndeyken çalışır. Aynısı ikinci kez atanırsa iki kez basılmış sayılabileceği için başka tuşlar kullanılır.
const DISCORD: [(&str, &str); 2] = [("Mikrofonu sustur / aç", "^+{F7}"), ("Sağırlaştır / aç", "^+{F8}")];
const BEHIND: [(&str, &str); 2] = [("^+m", "^+{F7}"), ("^+d", "^+{F8}")];
const SCENES: [&str; 4] = ["Başlangıç", "Oyun", "Ekran", "Mola"];

fn is_obs(t: &Obj) -> bool { text(t, "auto") == pages::AUTO[0].1 }

fn templates(scenes: &[String]) -> Vec<Obj> {
    let names = apps::names();
    pages::ready(&names, scenes).into_iter().filter(|p| p.0).map(|p| p.1).chain(pages::programs(&names)).collect()
}

/// Aynı işi yapan tuşları, adı ve simgesi değişmiş olsa da tanır.
fn sign(b: &Obj) -> String {
    let kind = kind_of(b);
    let target = if kind == "keys" { front::target(text(b, "option")).1 } else { "" };
    let mut value = text(b, kind);
    if kind == "keys" && target.contains("Discord.exe") { value = BEHIND.iter().find(|k| k.1 == value).map_or(value, |k| k.0); }
    // Sahne ve kaynak tuşları dışında ayrıntı aranmaz: elle hedefi kaldırılmış kısayol da aynı tuştur.
    format!("{kind}|{value}|{}|{}", text(b, "scene"), text(b, "source"))
}

fn id_of(b: &Obj) -> String { format!("tus:{}", &sha(&sign(b))[..12]) }

fn page_of(deck: &Deck, t: &Obj) -> Option<usize> {
    let auto = text(t, "auto");
    deck.pages.iter().position(|p| p.name == text(t, "name")).or_else(|| deck.pages.iter().position(|p| !auto.is_empty() && p.auto.eq_ignore_ascii_case(auto)))
}

fn buttons(t: &Obj) -> impl Iterator<Item = &Obj> { t["buttons"].as_array().into_iter().flatten().filter_map(Value::as_object) }

fn missing<'a>(deck: &Deck, page: usize, t: &'a Obj) -> Vec<&'a Obj> {
    let have: Vec<String> = deck.pages[page].buttons.iter().map(|b| sign(&b.source)).collect();
    buttons(t).filter(|b| !have.contains(&sign(b))).collect()
}

/// Discord tuşları yalnızca öndeyken mi basıyor.
fn only_front(deck: &Deck, page: usize) -> bool {
    deck.pages[page].buttons.iter().flat_map(|b| std::iter::once(b).chain(b.hold.as_deref())).any(|b| BEHIND.iter().any(|k| k.0 == text(&b.source, "keys")) && text(&b.source, "option").contains("Discord.exe"))
}

fn item(id: &str, group: &str, label: &str, on: bool) -> Value { json!({ "id": id, "group": group, "label": label, "on": on }) }
fn step(text: &str) -> Value { json!({ "text": text }) }
fn step_keys(text: &str, list: &[(&str, &str)]) -> Value { json!({ "text": text, "keys": list.iter().map(|k| k.0).collect::<Vec<_>>() }) }

/// Uygulamanın kendi içinde elle yapılacaklar.
fn guide(name: &str) -> Vec<Value> {
    match name {
        "Micup" => vec![
            step("Bilgisayarda Micup'ı öne getir, ayarlarını aç ve tuş atamaları bölümüne gir."),
            step_keys("Aşağıdaki her işlem için bir satır ekle, işlemi seç ve kısayol kutusuna tıkla. Kutu tuş beklerken buradaki aynı adlı düğmeye dokun; kısayolu panel yazar.", &MICUP),
            step("Kendi kısayolların kalabilir. Ama mikrofon veya sağırlaştırma için kendi kısayolun varsa Micup hazır olanı kapatır; o iki satırı da ekle."),
        ],
        "Discord" => vec![
            step("Tuşlar Discord öndeyken hemen çalışır. Oyundayken de çalışsın istersen aşağıdakileri bir kez yap."),
            step_keys("Discord'da Kullanıcı Ayarları > Tuş Atamaları bölümünü aç. Her işlem için yeni bir atama ekle, işlemi seç, kaydetmeyi başlat ve buradaki aynı adlı düğmeye dokun.", &DISCORD),
            step("Sonra yukarıdaki \"Discord arkadayken de çalışsın\" seçeneğiyle Kur'a bas. Atamaları yapmadan seçersen mikrofon ve kulaklık tuşları çalışmaz."),
        ],
        "CapCut" => vec![step("CapCut'ın kısayollar penceresinde Final Cut Pro X düzeni seçili olmalı. Premiere Pro düzeninde Böl ve Dışa aktar tuşları farklıdır; Düzenle'den Ctrl+K ve Ctrl+M yapabilirsin.")],
        "Premiere" | "Photoshop" | "Illustrator" => vec![step("Tuşlar Adobe'nin varsayılan klavye düzenine göredir. Programda kısayolları değiştirdiysen ilgili tuşu Düzenle'den güncelle.")],
        "Google Meet" => vec![step("Toplantı sekmesi önde olmalı. Panel sekmeyi ayırt edemediği için sayfa kendiliğinden açılmaz.")],
        "Yayın" => vec![],
        _ => vec![step("Programda ayar gerekmez. Kısayollar yalnızca program öndeyken gönderilir.")],
    }
}

fn describe_obs(items: &mut Vec<Value>, steps: &mut Vec<Value>, info: &obs::Setup) {
    if !info.enabled {
        if info.running { steps.push(step("OBS'i kapatıp bu ekrana dön; bağlantı ancak OBS kapalıyken açılabilir. İstersen OBS'te Araçlar > WebSocket Sunucu Ayarları'ndan kendin de açabilirsin.")); }
        else { items.push(item("baglanti", "OBS ayarı", "Panel bağlantısını aç", true)); }
        return;
    }
    if !info.connected {
        steps.push(step("Sahneleri ve son anları kurmak için bilgisayarda OBS'i aç, sonra bu ekrana yeniden gir."));
        return;
    }
    for s in SCENES { if !info.scenes.iter().any(|x| x.eq_ignore_ascii_case(s) || x == s) { items.push(item(&format!("sahne:{s}"), "Yeni sahne ve tuşu", s, true)); } }
    match info.replay {
        obs::Replay::Off => items.push(item("sonanlar", "OBS ayarı", "Son anları kaydetmeyi aç", true)),
        obs::Replay::Waiting => steps.push(step("Son anlar ayarı açık. Çalışması için OBS'i bir kez kapatıp aç.")),
        obs::Replay::Ready => {}
    }
    steps.push(step("Kameranı OBS'te kendin ekle: sahneyi seç, Kaynaklar'da + > Video Yakalama Aygıtı. Sonra panelde Düzenle > + Ekle > Yeni tuş > OBS ile göster/gizle tuşu yapabilirsin."));
    steps.push(step("Canlı yayın için OBS'te Ayarlar > Yayın bölümünden hesabını bağla."));
}

fn describe(deck: &Deck, t: &Obj, info: Option<&obs::Setup>) -> Value {
    let name = text(t, "name");
    let (mut items, mut steps) = (Vec::new(), Vec::new());
    if let Some(info) = info { describe_obs(&mut items, &mut steps, info); }
    let page = page_of(deck, t);
    match page {
        None => items.insert(0, item("sayfa", "Sayfa", &format!("{name} sayfası, {} tuş", buttons(t).count()), true)),
        Some(p) => for b in missing(deck, p, t) { items.push(item(&id_of(b), "Sayfanda olmayan tuş", crate::widget::name(text(b, "widget")).unwrap_or(text(b, "label")), true)); }
    }
    if name == "Discord" && page.is_none_or(|p| only_front(deck, p)) { items.push(item("arka", "Kısayol", "Discord arkadayken de çalışsın", false)); }
    steps.extend(guide(name));
    json!({ "id": name, "name": if is_obs(t) { "OBS Studio" } else { name }, "page": page.map(|p| deck.pages[p].name.clone()), "items": items, "steps": steps })
}

pub fn list(deck: &Deck) -> Value {
    let info = obs::setup();
    let all: Vec<Value> = templates(&info.scenes).iter().map(|t| describe(deck, t, is_obs(t).then_some(&info))).collect();
    json!({ "version": deck.version, "apps": all })
}

/// Sayfaya yazılacaklar. `page` yoksa sayfa şablondan baştan kurulur.
pub struct Change { pub page: Option<usize>, pub template: Obj, pub add: Vec<Value>, pub behind: bool }

/// Programın kendi ayarlarını kurar, sayfa için yapılacakları döndürür. (değişiklik, yapılanlar, kalanlar)
pub fn run(deck: &Deck, id: &str, picks: &[&str]) -> Result<(Change, Vec<String>, Vec<String>), String> {
    let info = if id == pages::AUTO[0].0 { Some(obs::setup()) } else { None };
    let mut t = templates(info.as_ref().map_or(&[], |i| &i.scenes)).into_iter().find(|t| text(t, "name") == id).ok_or("Uygulama kurulu değil")?;
    let (mut done, mut left) = (Vec::new(), Vec::new());
    let mut add: Vec<Value> = Vec::new();
    if let Some(info) = &info {
        if picks.contains(&"baglanti") && !info.enabled {
            obs::enable()?;
            done.push("OBS ile panel bağlantısı açıldı.".into());
        }
        for s in SCENES.iter().filter(|s| picks.contains(&format!("sahne:{s}").as_str()) && !info.scenes.iter().any(|x| x == *s)) {
            match obs::build_scene(s) {
                Ok(()) => { add.push(json!({ "label": s, "icon": "scene", "obs": "scene", "scene": s })); done.push(format!("OBS'e \"{s}\" sahnesi eklendi.")); }
                Err(e) => left.push(format!("\"{s}\" sahnesi eklenemedi: {e}")),
            }
        }
        if picks.contains(&"sonanlar") {
            match obs::enable_replay() {
                Ok(()) => done.push("Son anları kaydetme ayarı açıldı.".into()), // yeniden açma gerekiyorsa kılavuz söyler
                Err(e) => left.push(format!("Son anlar açılamadı: {e}")),
            }
        }
    }
    let page = page_of(deck, &t);
    let whole = page.is_none() && picks.contains(&"sayfa");
    if let Some(p) = page { add.splice(0..0, missing(deck, p, &t).into_iter().filter(|b| picks.contains(&id_of(b).as_str())).map(|b| Value::Object(b.clone()))); }
    if whole { t["buttons"].as_array_mut().unwrap().append(&mut add); done.push(format!("\"{id}\" sayfası eklendi.")); }
    else if page.is_none() { add.clear(); }
    if !add.is_empty() { done.push(format!("\"{}\" sayfasına {} tuş eklendi.", deck.pages[page.unwrap()].name, add.len())); }
    let behind = id == "Discord" && picks.contains(&"arka") && (whole || page.is_some());
    if behind { done.push("Mikrofon ve kulaklık tuşları Discord arkadayken de basacak.".into()); }
    Ok((Change { page: if whole { None } else { page }, template: if whole { t } else { Obj::new() }, add, behind }, done, left))
}

/// Discord tuşlarını arkadayken de çalışan atamalara çevirir.
pub fn behind(list: &mut [Value]) {
    for b in list.iter_mut().filter_map(Value::as_object_mut) {
        if let Some(h) = b.get_mut("hold") { behind(std::slice::from_mut(h)); }
        let Some(k) = BEHIND.iter().find(|k| k.0 == text(b, "keys")) else { continue };
        let option = text(b, "option").to_string();
        if !option.contains("Discord.exe") { continue; }
        b.insert("keys".into(), k.1.into());
        b.insert("option".into(), format!("arka:{}", front::target(&option).1).into());
    }
}

/// Kılavuzdaki düğme: program tuş beklerken kısayolu gönderir. Yalnızca o program öndeyse.
pub fn send(id: &str, name: &str) -> Result<(), String> {
    let (list, program): (&[_], _) = match id { "Micup" => (&MICUP, "Micup.exe"), "Discord" => (&DISCORD, "Discord.exe|DiscordCanary.exe"), _ => return Err("Geçersiz istek".into()) };
    let key = list.iter().find(|k| k.0 == name).ok_or("Geçersiz istek")?.1;
    front::reachable(program)?;
    keys::send(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn o(s: &str) -> Obj { serde_json::from_str(s).unwrap() }
    #[test]
    fn same_job_is_recognised() {
        assert_eq!(sign(&o(r#"{"label":"a","keys":"^+m","option":"Discord.exe"}"#)), sign(&o(r#"{"label":"b","icon":"x","keys":"^+{F7}","option":"arka:Discord.exe"}"#)));
        assert_ne!(sign(&o(r#"{"obs":"scene","scene":"A"}"#)), sign(&o(r#"{"obs":"scene","scene":"B"}"#)));
        let mut l = vec![json!({ "keys": "^+d", "option": "Discord.exe" }), json!({ "keys": "^+d", "option": "Micup.exe" })];
        l.push(json!({ "mic": "hepsi", "hold": { "keys": "^+d", "option": "Discord.exe" } }));
        behind(&mut l);
        assert_eq!(l.pop().unwrap()["hold"]["keys"], "^+{F8}");
        assert_eq!(l, [json!({ "keys": "^+{F8}", "option": "arka:Discord.exe" }), json!({ "keys": "^+d", "option": "Micup.exe" })]);
        for k in MICUP.iter().chain(&DISCORD) { assert!(keys::is_single_chord(k.1)); }
        assert!(send("Micup", "yok").is_err() && send("cmd", "a").is_err());
    }
}
