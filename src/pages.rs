//! Hazır sayfalar. İlk kurulumda ve sayfasız eski ayarlardan geçerken, programı kurulu olanlar eklenir;
//! hepsi düzenleme ekranından da eklenebilir. Kısayollar Adobe'nin Windows varsayılanlarıdır.
use serde_json::{json, Map, Value};

type Obj = Map<String, Value>;

/// Sürüm numarası değişse de programı bulur: "Adobe Premiere Pro 2026". En yenisini seçer.
fn find<'a>(names: &'a [String], base: &str) -> Option<&'a String> {
    names.iter().filter(|n| n.strip_prefix(base).is_some_and(|r| r.is_empty() || r.starts_with(" (") || r.trim_start().starts_with(|c: char| c.is_ascii_digit()))).next_back()
}

fn page(name: &str, auto: &str, columns: u32, buttons: Vec<Value>) -> Obj {
    let mut p = Obj::new();
    p.insert("name".into(), name.into());
    p.insert("auto".into(), auto.into());
    p.insert("columns".into(), columns.into());
    p.insert("buttons".into(), buttons.into());
    p
}

/// Hazır sayfa adı ve sayfayı açan program.
pub const AUTO: [(&str, &str); 3] = [("Yayın", "obs64.exe"), ("Premiere", "Adobe Premiere Pro.exe"), ("Photoshop", "Photoshop.exe")];

pub const HOME: &str = "Ana sayfa";

fn widget(id: &str, w: u32, h: u32, option: &str) -> Value {
    let mut v = json!({ "label": crate::widget::name(id), "widget": id });
    if !option.is_empty() { v["option"] = option.into(); }
    if w > 1 { v["w"] = w.into(); }
    if h > 1 { v["h"] = h.into(); }
    v
}

/// Saat, hava, müzik, yapılacaklar, sayaç, ses ve bilgisayar özeti; en alt sırada verilen tuşlar.
pub fn home(keys: Vec<Value>) -> Obj {
    let mut all = vec![widget("saat", 2, 1, ""), widget("hava", 2, 1, ""), widget("muzik", 2, 2, ""), widget("liste", 2, 2, ""), widget("sayac", 2, 1, "25"), widget("ses", 2, 1, ""), widget("sistem", 2, 1, "")];
    all.extend(keys);
    page(HOME, "", 6, all)
}

/// (programı kurulu mu, sayfa)
pub fn ready(names: &[String], scenes: &[String]) -> Vec<(bool, Obj)> {
    let app = |label: &str, base: &str| find(names, base).map(|n| json!({ "label": label, "app": n }));
    let key = |label: &str, icon: &str, keys: &str| json!({ "label": label, "icon": icon, "keys": keys });
    let hold = |label: &str, icon: &str, keys: &str| json!({ "label": label, "icon": icon, "keys": keys, "repeat": true });
    let list = |first: Option<Value>, rest: Vec<Value>| first.into_iter().chain(rest).collect::<Vec<_>>();

    let obs = app("OBS", "OBS Studio");
    let mut live = list(obs.clone(), app("Discord", "Discord").into_iter().collect());
    live.extend(scenes.iter().take(6).map(|s| json!({ "label": s.chars().take(40).collect::<String>(), "icon": "scene", "obs": "scene", "scene": s })));
    live.extend([
        json!({ "label": "Kayıt", "icon": "record", "obs": "record" }),
        json!({ "label": "Kaydı duraklat", "icon": "pause", "obs": "record-pause" }),
        json!({ "label": "Canlı yayın", "icon": "stream", "obs": "stream" }),
        json!({ "label": "Son anları kaydet", "icon": "replay", "obs": "replay" }),
        json!({ "label": "Mikrofon", "icon": "mic", "obs": "mic" }),
        hold("Ses kıs", "volume-down", "{Volume_Down}"), hold("Ses aç", "volume-up", "{Volume_Up}"), key("Sesi kapat", "mute", "{Volume_Mute}"),
    ]);

    let premiere = app("Premiere", "Adobe Premiere Pro");
    let cut = list(premiere.clone(), vec![
        json!({ "label": "Kurgu tekerleği", "icon": "jog", "jog": "premiere" }),
        key("Oynat / Durdur", "play", "{Space}"), key("Kes", "cut", "^k"), key("Seçim aracı", "cursor", "v"),
        key("Öncesini kırp", "trim-left", "q"), key("Sonrasını kırp", "trim-right", "w"), key("Boşluksuz sil", "trash", "+{Delete}"), key("Geçiş ekle", "transition", "^d"),
        key("Önceki kesim", "prev", "{Up}"), key("Sonraki kesim", "next", "{Down}"), hold("Bir kare geri", "left", "{Left}"), hold("Bir kare ileri", "right", "{Right}"),
        key("Geri al", "undo", "^z"), key("Yinele", "redo", "^+z"), key("Kaydet", "save", "^s"), key("Dışa aktar", "export", "^m"),
    ]);

    let photoshop = app("Photoshop", "Adobe Photoshop");
    let photo = list(photoshop.clone(), vec![
        key("Taşı", "move", "v"), key("Fırça", "brush", "b"), key("Silgi", "eraser", "e"),
        key("Dikdörtgen seçim", "screenshot", "m"), key("Kement", "lasso", "l"), key("Kırp", "crop", "c"), key("Metin", "text", "t"),
        key("Yeni katman", "layer", "^+n"), key("Katmanı çoğalt", "copy", "^j"), key("Dönüştür", "transform", "^t"), key("Seçimi kaldır", "deselect", "^d"),
        key("Geri al", "undo", "^z"), key("Yinele", "redo", "^+z"), key("Ekrana sığdır", "search", "^0"), key("Kaydet", "save", "^s"),
    ]);
    let start = home(vec![key("Ekran alıntısı", "screenshot", "#+s"), key("Kopyala", "copy", "^c"), key("Yapıştır", "paste", "^v"), key("Geri al", "undo", "^z"), key("Masaüstü", "desktop", "#d"), json!({ "label": "Kilitle", "icon": "lock", "power": "lock" })]);
    let music = page("Müzik", "", 6, vec![widget("muzik", 3, 3, ""), widget("ses", 3, 3, "hepsi"), key("Önceki", "prev", "{Media_Prev}"), key("Oynat / Duraklat", "play", "{Media_Play_Pause}"), key("Sonraki", "next", "{Media_Next}"),
        hold("Ses kıs", "volume-down", "{Volume_Down}"), hold("Ses aç", "volume-up", "{Volume_Up}"), key("Sesi kapat", "mute", "{Volume_Mute}")]);
    // Programa bağlı değildir; kendiliğinden eklenmez, "+ Sayfa" ile seçilir.
    let pc = crate::pc::METRICS.iter().map(|(id, name)| json!({ "label": name, "pc": id }))
        .chain(crate::power::ACTIONS.iter().map(|(id, name, icon)| json!({ "label": name, "icon": icon, "power": id }))).collect();
    vec![(false, start), (false, music), (obs.is_some(), page("Yayın", AUTO[0].1, 4, live)), (premiere.is_some(), page("Premiere", AUTO[1].1, 4, cut)), (photoshop.is_some(), page("Photoshop", AUTO[2].1, 4, photo)), (false, page("Bilgisayar", "", 3, pc)), (false, page("Fare", "", 4, vec![widget("fare", 4, 4, "")]))]
}

const BROWSERS: &str = "chrome.exe|msedge.exe|brave.exe|firefox.exe|opera.exe";

/// Uygulama sayfaları. Yalnızca bilgisayarda kurulu olanlar "+ Sayfa" listesinde çıkar. Kısayollar programların varsayılanlarıdır
/// ve sahibi olan programdan başkasına gönderilmez.
pub fn programs(names: &[String]) -> Vec<Obj> {
    // Tuş: (ad, simge, kısayol)
    fn keys(target: &str, list: &[(&str, &str, &str)]) -> Vec<Value> { list.iter().map(|k| json!({ "label": k.0, "icon": k.1, "keys": k.2, "option": target })).collect() }
    let has = |base: &str| find(names, base).is_some();
    let mic = || json!({ "label": "Bilgisayar mikrofonu", "icon": "mic", "mic": crate::mic::ALL });
    let sound = |label: &str, exe: &str| json!({ "label": label, "icon": "volume-up", "mute": exe });
    let open = |label: &str, base: &str| json!({ "label": label, "app": find(names, base) });
    let mut out = Vec::new();
    let mut add = |name: &str, auto: &str, columns: u32, parts: Vec<Vec<Value>>| out.push(page(name, auto, columns, parts.concat()));

    if has("Micup") {
        // Mikrofon ve kulaklık kısayolu Micup arkadayken de çalışır. Kamera ve ayrılma kısayolu Micup'ın ayarında bir kez atanır; ekran paylaşımının kısayolu yoktur.
        add("Micup", "Micup.exe", 4, vec![
            keys("arka:Micup.exe", &[("Mikrofon", "mic", "^+m"), ("Kulaklık", "headphones", "^+d"), ("Kamera", "camera", "^+{F9}")]),
            vec![json!({ "label": "Ekran paylaş", "icon": "share", "share": "Micup.exe" })],
            vec![mic(), sound("Micup sesi", "Micup.exe"), open("Micup'ı aç", "Micup")],
            keys("arka:Micup.exe", &[("Kanaldan ayrıl", "leave", "^+{F11}")]),
            vec![widget("ses", 2, 2, "hepsi")],
            keys("Micup.exe", &[("Aramayı yanıtla", "phone", "^{Enter}"), ("Ses efektleri", "music", "^+b"), ("Önceki kanal", "prev", "!{Up}"), ("Sonraki kanal", "next", "!{Down}")]),
        ]);
    }
    if has("Discord") || has("Discord Canary") {
        let exe = "Discord.exe|DiscordCanary.exe";
        add("Discord", exe, 4, vec![
            keys(exe, &[("Mikrofon", "mic", "^+m"), ("Kulaklık", "headphones", "^+d")]),
            vec![mic(), sound("Discord sesi", exe), widget("ses", 2, 2, "hepsi")],
            keys(exe, &[("Önceki kanal", "prev", "!{Up}"), ("Sonraki kanal", "next", "!{Down}"), ("Kanal veya kişi ara", "search", "^k"), ("Okunmamışa geç", "chat", "!+{Down}")]),
        ]);
    }
    if has("Microsoft Teams") {
        let exe = "ms-teams.exe";
        add("Teams", exe, 4, vec![
            keys(exe, &[("Mikrofon", "mic", "^+m"), ("Kamera", "camera", "^+o"), ("Ekran paylaş", "share", "^+e"), ("El kaldır", "hand", "^+k"), ("Hoparlör", "volume-up", "^+u")]),
            vec![mic(), open("Teams'i aç", "Microsoft Teams")],
            keys(exe, &[("Toplantıdan ayrıl", "leave", "^+h"), ("Görüntülü yanıtla", "camera", "^+a"), ("Sesli yanıtla", "phone", "^+s"), ("Ara", "search", "^e"), ("Takvim", "calendar", "^3")]),
        ]);
    }
    if has("Zoom Workplace") || has("Zoom") {
        let exe = "Zoom.exe";
        add("Zoom", exe, 4, vec![
            keys(exe, &[("Mikrofon", "mic", "!a"), ("Kamera", "camera", "!v"), ("Ekran paylaş", "share", "!s"), ("El kaldır", "hand", "!y")]),
            vec![mic()],
            keys(exe, &[("Sohbet", "chat", "!h"), ("Toplantıdan ayrıl", "leave", "!q")]),
        ]);
    }
    if ["Google Chrome", "Microsoft Edge", "Brave", "Firefox", "Opera"].iter().any(|n| has(n)) {
        // Toplantı tarayıcı sekmesinde açıldığı için programdan ayırt edilemez; kendiliğinden açılmaz.
        add("Google Meet", "", 4, vec![
            keys(BROWSERS, &[("Mikrofon", "mic", "^d"), ("Kamera", "camera", "^e"), ("El kaldır", "hand", "^!h"), ("Sohbet", "chat", "^!c")]),
            vec![mic()],
        ]);
        add("Tarayıcı", BROWSERS, 4, vec![keys(BROWSERS, &[
            ("Geri", "left", "!{Left}"), ("İleri", "right", "!{Right}"), ("Yenile", "refresh", "{F5}"), ("Tam ekran", "screenshot", "{F11}"),
            ("Yeni sekme", "plus", "^t"), ("Sekmeyi kapat", "trash", "^w"), ("Kapananı aç", "undo", "^+t"), ("Sayfada ara", "search", "^f"),
            ("Önceki sekme", "prev", "^+{Tab}"), ("Sonraki sekme", "next", "^{Tab}"), ("İndirilenler", "folder", "^j"), ("Yer imi ekle", "star", "^d"),
        ])]);
    }
    if has("Spotify") {
        let exe = "Spotify.exe";
        add("Spotify", exe, 4, vec![
            vec![widget("muzik", 2, 2, ""), sound("Spotify sesi", exe)],
            keys(exe, &[("Beğen", "star", "!+b"), ("Karıştır", "shuffle", "^s"), ("Yinele", "refresh", "^r"), ("Ara", "search", "^l"), ("Beğenilenler", "list", "!+s"), ("Sıradakiler", "music", "!+q")]),
            vec![json!({ "label": "Ses çıkışı", "icon": "speaker", "output": crate::output::ALL })],
        ]);
    }
    if has("Visual Studio Code") {
        add("VS Code", "Code.exe", 4, vec![keys("Code.exe", &[
            ("Komut ara", "search", "^+p"), ("Dosya aç", "folder", "^p"), ("Projede ara", "globe", "^+f"), ("Yan çubuk", "layer", "^b"),
            ("Başlat", "start", "{F5}"), ("Durdur", "pause", "+{F5}"), ("Kesme noktası", "record", "{F9}"), ("Sonraki adım", "next", "{F10}"),
            ("Tanıma git", "right", "{F12}"), ("Yeniden adlandır", "text", "{F2}"), ("Biçimlendir", "code", "!+f"), ("Kaydet", "save", "^s"),
        ])]);
    }
    if has("CapCut") {
        let exe = "CapCut.exe";
        add("CapCut", exe, 4, vec![keys(exe, &[
            ("Oynat / Durdur", "play", "{Space}"), ("Böl", "cut", "^b"), ("Öncesini sil", "trim-left", "q"), ("Sonrasını sil", "trim-right", "w"),
            ("Önceki kesim", "prev", "{Up}"), ("Sonraki kesim", "next", "{Down}"), ("Bir kare geri", "left", "{Left}"), ("Bir kare ileri", "right", "{Right}"),
            ("Geri al", "undo", "^z"), ("Yinele", "redo", "^+z"), ("Dosya ekle", "folder", "^i"), ("Dışa aktar", "export", "^e"),
        ])]);
    }
    if has("Adobe Illustrator") {
        let exe = "Illustrator.exe";
        add("Illustrator", exe, 4, vec![keys(exe, &[
            ("Seçim", "cursor", "v"), ("Doğrudan seçim", "move", "a"), ("Kalem", "brush", "p"), ("Metin", "text", "t"),
            ("Dikdörtgen", "screenshot", "m"), ("Grupla", "layer", "^g"), ("Grubu çöz", "deselect", "^+g"), ("Kırpma maskesi", "crop", "^7"),
            ("Geri al", "undo", "^z"), ("Yinele", "redo", "^+z"), ("Ekrana sığdır", "search", "^0"), ("Kaydet", "save", "^s"),
        ])]);
    }
    if has("PowerPoint") {
        let exe = "POWERPNT.EXE";
        add("PowerPoint", exe, 4, vec![keys(exe, &[
            ("Önceki slayt", "left", "{PgUp}"), ("Sonraki slayt", "right", "{PgDn}"), ("Baştan sun", "start", "{F5}"), ("Buradan sun", "play", "+{F5}"),
            ("Sunumu bitir", "leave", "{Esc}"), ("İlk slayt", "prev", "{Home}"), ("Son slayt", "next", "{End}"),
        ]), vec![widget("saat", 1, 1, "")]]);
    }
    if has("VLC media player") {
        let exe = "vlc.exe";
        add("VLC", exe, 4, vec![keys(exe, &[
            ("Oynat / Duraklat", "play", "{Space}"), ("10 sn geri", "left", "!{Left}"), ("10 sn ileri", "right", "!{Right}"), ("Tam ekran", "screenshot", "f"),
            ("Önceki", "prev", "p"), ("Sonraki", "next", "n"), ("Altyazı", "text", "v"), ("Ses dili", "speaker", "b"),
        ]), vec![json!({ "label": "VLC sesi", "icon": "volume-up", "mute": exe })]]);
    }
    if has("Blender") {
        add("Blender", "blender.exe", 4, vec![keys("blender.exe", &[
            ("Taşı", "move", "g"), ("Döndür", "refresh", "r"), ("Boyutlandır", "transform", "s"), ("Uzat", "export", "e"),
            ("Düzenleme kipi", "cursor", "{Tab}"), ("Çoğalt", "copy", "+d"), ("Sil", "trash", "x"), ("Oynat", "play", "{Space}"),
            ("Geri al", "undo", "^z"), ("Yinele", "redo", "^+z"), ("Görüntü al", "screenshot", "{F12}"), ("Kaydet", "save", "^s"),
        ])]);
    }
    if has("Unity") {
        add("Unity", "Unity.exe", 4, vec![keys("Unity.exe", &[
            ("Oyna", "start", "^p"), ("Duraklat", "pause", "^+p"), ("Taşı", "move", "w"), ("Döndür", "refresh", "e"),
            ("Boyutlandır", "transform", "r"), ("Seçime odaklan", "search", "f"), ("Çoğalt", "copy", "^d"), ("Derleme ayarı", "export", "^+b"),
            ("Geri al", "undo", "^z"), ("Yinele", "redo", "^y"), ("Kaydet", "save", "^s"),
        ])]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_installed_versions() {
        let names: Vec<String> = ["Adobe Photoshop 2025", "Adobe Photoshop 2026", "Adobe Photoshop Express", "OBS Studio (64bit)", "Discord"].map(String::from).into();
        assert_eq!(find(&names, "Adobe Photoshop").unwrap(), "Adobe Photoshop 2026");
        assert_eq!(find(&names, "OBS Studio").unwrap(), "OBS Studio (64bit)");
        assert!(find(&names, "Adobe Premiere Pro").is_none());
        let all: Vec<String> = ["Micup", "Discord", "Microsoft Teams", "Zoom", "Brave", "Spotify", "Visual Studio Code", "CapCut", "Adobe Illustrator 2025", "PowerPoint", "VLC media player", "Blender 5.3", "Unity"].map(String::from).into();
        let own = programs(&all);
        assert_eq!(own.iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Micup", "Discord", "Teams", "Zoom", "Google Meet", "Tarayıcı", "Spotify", "VS Code", "CapCut", "Illustrator", "PowerPoint", "VLC", "Blender", "Unity"]);
        assert!(programs(&["Discord Bot".into(), "Unity Hub".into()]).is_empty());
        for p in &own {
            let auto = p["auto"].as_str().unwrap();
            assert!(auto.is_empty() || crate::front::valid(auto), "{auto}");
            for b in p["buttons"].as_array().unwrap() {
                let made = crate::config::Button::new(0, b.as_object().unwrap().clone());
                if b["app"].is_null() { assert!(!matches!(made.action, crate::config::Action::Broken(_)), "{b}"); }
                if let Some(k) = b["keys"].as_str() { assert!(crate::keys::is_single_chord(k) && crate::front::valid(crate::front::target(b["option"].as_str().unwrap()).1), "{b}"); }
            }
        }
        let pages = ready(&names, &["Oyun".into()]);
        assert_eq!(pages.iter().map(|p| p.0).collect::<Vec<_>>(), [false, false, true, false, true, false, false]);
        for b in pages.iter().flat_map(|p| p.1["buttons"].as_array().unwrap()) {
            if let Some(k) = b["keys"].as_str() { assert!(crate::keys::is_single_chord(k), "{k}"); }
        }
    }
}
