//! HTTP sunucusu: arayüz dosyaları, cihazların kullandığı API ve yalnızca bu bilgisayardan açılan bilgi sayfası.
use crate::Lock;
use crate::config::{sha, text, Action, Button, Deck, Store};
use crate::http::{self, Reply, Request};
use crate::pair::Pairing;
use crate::note::Note;
use crate::todo::Todo;
use crate::{apps, clip, config, desk, front, jog, keys, layout, look, mic, mixer, mouse, obs, outbox, output, pages, pc, power, receive, setup, share, shelf, song, steps, update, voice, weather, widget};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

const FILES: &[(&str, &str, &[u8])] = &[
    ("/", "text/html; charset=utf-8", include_bytes!("../web/index.html")),
    ("/app.js", "application/javascript; charset=utf-8", include_bytes!("../web/app.js")),
    ("/edit.js", "application/javascript; charset=utf-8", include_bytes!("../web/edit.js")),
    ("/pc.js", "application/javascript; charset=utf-8", include_bytes!("../web/pc.js")),
    ("/jog.js", "application/javascript; charset=utf-8", include_bytes!("../web/jog.js")),
    ("/widgets.js", "application/javascript; charset=utf-8", include_bytes!("../web/widgets.js")),
    ("/setup.js", "application/javascript; charset=utf-8", include_bytes!("../web/setup.js")),
    ("/raf.js", "application/javascript; charset=utf-8", include_bytes!("../web/raf.js")),
    ("/masaustu.js", "application/javascript; charset=utf-8", include_bytes!("../web/masaustu.js")),
    ("/masaustu.css", "text/css; charset=utf-8", include_bytes!("../web/masaustu.css")),
    ("/bekleme.js", "application/javascript; charset=utf-8", include_bytes!("../web/bekleme.js")),
    ("/gelen.js", "application/javascript; charset=utf-8", include_bytes!("../web/gelen.js")),
    ("/mixer.js", "application/javascript; charset=utf-8", include_bytes!("../web/mixer.js")),
    ("/style.css", "text/css; charset=utf-8", include_bytes!("../web/style.css")),
    ("/reaktor.svg", "image/svg+xml", include_bytes!("../web/reaktor.svg")),
    ("/popart.svg", "image/svg+xml", include_bytes!("../web/popart.svg")),
    ("/ag.svg", "image/svg+xml", include_bytes!("../web/ag.svg")),
    ("/zen-deck.jpg", "image/jpeg", include_bytes!("../web/zen-deck.jpg")),
    ("/zen-mix.jpg", "image/jpeg", include_bytes!("../web/zen-mix.jpg")),
    ("/zen-pc.jpg", "image/jpeg", include_bytes!("../web/zen-pc.jpg")),
    ("/zen-jog.jpg", "image/jpeg", include_bytes!("../web/zen-jog.jpg")),
    ("/zen-edit.jpg", "image/jpeg", include_bytes!("../web/zen-edit.jpg")),
    ("/nest.svg", "image/svg+xml", include_bytes!("../web/nest.svg")),
    ("/panda.svg", "image/svg+xml", include_bytes!("../web/panda.svg")),
    ("/bamboo.svg", "image/svg+xml", include_bytes!("../web/bamboo.svg")),
    ("/icon.png", "image/png", include_bytes!("../web/icon.png")),
];
const DESK_PAGE: &[u8] = include_bytes!("../web/masaustu.html");
/// Masaüstündeki sayfanın ulaşabildikleri; tuşlara ve ayarlara ulaşamaz.
const DESK_API: &[&str] = &["/api/masa", "/api/pano", "/api/pc", "/api/mixer", "/api/song", "/api/todo", "/api/not", "/api/obs", "/api/weather", "/api/city", "/api/gun", "/api/dosya", "/api/baslat", "/api/simge"];
const LOCAL_PAGE: &str = include_str!("../web/local.html");
const SEND_PAGE: &str = include_str!("../web/gonder.html");
const MANAGE_PAGE: &str = include_str!("../web/yonet.html");
const JSON: &str = "application/json; charset=utf-8";
/// Bir hata olsa bile panele yazı içinden veya dışarıdan betik giremez.
const STRICT: &str = "default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";
/// Kod ekranının betiği sayfanın içindedir; bu ekran yalnızca bu bilgisayardan açılır.
const LOCAL: &str = "default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

pub struct State {
    pub store: Mutex<Store>,
    pub pairing: Mutex<Pairing>,
    pub paused: AtomicBool,
    todo: Mutex<Todo>,
    note: Mutex<Note>,
    /// Masaüstündeki sayfanın anahtarı; her açılışta değişir, hiçbir yere yazılmaz.
    pub desk: String,
    pub port: u16,
    icons: Mutex<HashMap<String, Vec<u8>>>,
    app_version: String,
}

impl State {
    pub fn new(store: Store, pairing: Pairing) -> State {
        let all: String = FILES.iter().map(|f| String::from_utf8_lossy(f.2)).collect::<String>() + include_str!("../web/zen.css") + include_str!("../web/heroes.css"); // tema dosyası değişince de cihazlar yenilensin
        let mut key = [0u8; 24];
        getrandom::fill(&mut key).expect("Windows rastgele sayı üretemedi");
        State { note: Mutex::new(Note::load(store.path.with_file_name("not.txt"))), desk: key.iter().map(|b| format!("{b:02x}")).collect(), todo: Mutex::new(Todo::load(store.path.with_file_name("liste.json"))), port: store.deck.port, store: Mutex::new(store), pairing: Mutex::new(pairing), paused: AtomicBool::new(false),
            icons: Mutex::new(HashMap::new()), app_version: sha(&all)[..12].into() }
    }
    pub fn deck(&self) -> Arc<Deck> {
        let mut s = self.store.held();
        s.sync();
        s.deck.clone()
    }
}

fn raw(kind: &'static str, body: Vec<u8>) -> Reply { Reply { status: 200, kind, cache: "no-store", policy: STRICT, body, file: None } }
fn reply(status: u16, body: Value) -> Reply { Reply { status, ..raw(JSON, body.to_string().into_bytes()) } }
pub fn error(status: u16, message: &str) -> Reply { reply(status, json!({ "error": message })) }

/// Tailscale'in cihazlara verdiği aralık: 100.64.0.0/10. Bazı internet sağlayıcıları da kullandığı için
/// tek başına güvenilmez; bu bilgisayarda Tailscale açık olmalı.
fn in_tailscale_range(v: Ipv4Addr) -> bool { v.octets()[0] == 100 && (64..128).contains(&v.octets()[1]) }

/// Tailscale bağlıysa bu bilgisayarın Tailscale adresi.
fn tailscale_address() -> Option<Ipv4Addr> {
    if_addrs::get_if_addrs().unwrap_or_default().iter().find_map(|i| match i.ip() {
        IpAddr::V4(v) if in_tailscale_range(v) && i.name.to_lowercase().contains("tailscale") => Some(v),
        _ => None,
    })
}

fn is_allowed(ip: IpAddr, tailscale: impl FnOnce() -> bool) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || (in_tailscale_range(v) && tailscale()),
        IpAddr::V6(v) => v.is_loopback(),
    }
}

/// Telefonların kullanabileceği adresler; ev ağında en olası olan başta.
pub fn addresses() -> Vec<Ipv4Addr> {
    let route = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("192.168.255.254:9")?; s.local_addr() }).map(|a| a.ip()).ok();
    let mut list: Vec<Ipv4Addr> = if_addrs::get_if_addrs().unwrap_or_default().iter()
        .filter_map(|i| match i.ip() { IpAddr::V4(v) if v.is_private() => Some(v), _ => None }).collect();
    list.sort_by_key(|v| (v.octets()[0] != 192, Some(IpAddr::V4(*v)) != route, v.octets()[0] == 172));
    list.dedup();
    list
}

fn qr_svg(data: &str) -> String {
    let Ok(qr) = qrcodegen::QrCode::encode_text(data, qrcodegen::QrCodeEcc::Medium) else { return String::new() };
    let mut path = String::new();
    for y in 0..qr.size() { for x in 0..qr.size() {
        if qr.get_module(x, y) { path += &format!("M{x},{y}h1v1h-1z"); }
    } }
    format!("<svg viewBox=\"-3 -3 {0} {0}\" role=\"img\" aria-label=\"Panel adresi karekodu\"><path d=\"{path}\"/></svg>", qr.size() + 6)
}

fn body(req: &Request) -> Option<Value> { serde_json::from_slice(&req.body).ok() }

/// Tarayıcının adres çubuğundaki ad. Başka bir alan adı bu bilgisayara yönlendirilmişse (DNS yönlendirme saldırısı) kabul edilmez.
fn own_host(host: &str, computer: &str) -> bool {
    let name = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    name.parse::<IpAddr>().is_ok() || name.eq_ignore_ascii_case("localhost")
        || !computer.is_empty() && name.get(..computer.len()).is_some_and(|n| n.eq_ignore_ascii_case(computer)) && ["", ".local"].contains(&&name[computer.len()..])
}

/// Bu bilgisayardan ve doğrudan adresle (DNS yönlendirme saldırısına karşı) gelen istek.
fn at_home(state: &State, req: &Request) -> bool {
    req.ip.is_loopback() && ["127.0.0.1", "localhost"].iter().any(|h| req.header("host") == format!("{h}:{}", state.port))
}

/// Bilgisayardaki sayfaların kendi isteği: başka bir site bu başlığı izinsiz gönderemez.
fn from_own_page(state: &State, req: &Request) -> bool { at_home(state, req) && req.header("x-deck-local") == "1" }

/// Masaüstündeki widget sayfası.
fn from_desk(state: &State, req: &Request) -> bool { at_home(state, req) && !state.desk.is_empty() && sha(req.header("x-deck-desk")) == sha(&state.desk) }

fn query<'a>(req: &'a Request, key: &str) -> &'a str { req.url.split_once('?').map_or("", |q| q.1).split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('=')).unwrap_or("") }

/// Cihaz listesi ve yedekler. Ağdaki cihazlar, eşleşmiş olsalar bile, bunlara ulaşamaz.
fn manage(state: &State, req: &Request, what: &str) -> Reply {
    let done = |r: Result<(), String>| r.map_or_else(|e| error(400, &e), |_| reply(200, json!({ "ok": true })));
    // Parçanın gövdesi JSON değildir.
    if what == "parca" && req.method == "POST" {
        let get = |k: &str| query(req, k);
        return match get("at").parse() { Ok(at) => receive::part(get("id"), at, &req.body, "bilgisayar").map_or_else(|e| error(400, &e), |v| reply(200, v)), Err(_) => error(400, "Geçersiz istek") };
    }
    if req.method == "GET" {
        return match what {
            "giden" => reply(200, json!({ "devices": state.pairing.held().list(), "items": outbox::list() })),
            "cihazlar" => reply(200, json!({ "devices": state.pairing.held().list(), "undo": state.store.held().can_undo(), "app": update::OWN, "new": update::available(), "update": update::status(), "page": update::PAGE, "exe": std::env::current_exe().unwrap_or_default() })),
            "yedek" => { let s = state.store.held(); s.export().map_or_else(|e| error(500, &e), |f| raw(JSON, f.into_bytes())) }
            _ => error(404, "Bulunamadı"),
        };
    }
    let Some(input) = body(req).filter(|_| req.method == "POST") else { return error(400, "Geçersiz istek") };
    let id = input["id"].as_str().unwrap_or("");
    match what {
        "giden" => {
            let to = input["to"].as_str().unwrap_or("");
            if let Some(t) = input["text"].as_str() { return done(outbox::text(t, to)); }
            if let Some(n) = input["remove"].as_u64() { outbox::remove(n); return done(Ok(())); }
            if let Some(id) = input["cancel"].as_str() { receive::cancel(id, "bilgisayar"); return done(Ok(())); }
            receive::start(&input, "bilgisayar", Some(to)).map_or_else(|e| error(400, &e), |v| reply(200, v))
        }
        "guncelle" => done(update::install(crate::tray::quit)),
        "klasor" => done(std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_string_lossy().to_string())).ok_or("Klasör bulunamadı".to_string()).and_then(|d| apps::open(&d))),
        "ad" => done(state.pairing.held().rename(id, input["name"].as_str().unwrap_or("")).map_err(String::from)),
        "sil" => done(state.pairing.held().forget(id).map(|_| outbox::forget(id)).map_err(String::from)),
        "yukle" => {
            let (new, view) = match config::inspect(input["file"].as_str().unwrap_or("")) { Ok(r) => r, Err(e) => return error(400, &e) };
            if input["confirm"] != true { return reply(200, view); }
            if let Err(e) = state.store.held().restore(new) { return error(500, &e); }
            steps::stop();
            crate::log("Ayarlar yedekten yüklendi.");
            reply(200, view)
        }
        "geri-al" => {
            if let Err(e) = state.store.held().undo() { return error(400, &e); }
            steps::stop();
            crate::log("Son yedek yüklemesi geri alındı.");
            done(Ok(()))
        }
        _ => error(404, "Bulunamadı"),
    }
}

/// Gövde okunmadan önceki denetim: adres, başka sitelerden gelen istekler ve boyut.
fn gate(state: &State, req: &Request) -> Result<(), Reply> {
    let (host, origin) = (req.header("host"), req.header("origin"));
    if !own_host(host, &std::env::var("COMPUTERNAME").unwrap_or_default()) { return Err(error(403, "Paneli bilgisayarın IP adresiyle aç")); }
    if !origin.is_empty() && !origin.strip_prefix("http://").is_some_and(|o| o.eq_ignore_ascii_case(host)) { return Err(error(403, "Başka siteden istek kabul edilmez")); }
    if req.length() <= 2000 || req.url == "/api/yerel/yukle" && req.length() <= 900_000 && from_own_page(state, req) || (req.url == "/api/yerel/giden" && req.length() <= 65_000 || req.url.starts_with("/api/yerel/parca?") && req.length() <= receive::PART) && from_own_page(state, req) { return Ok(()); }
    if !from_desk(state, req) && !state.pairing.held().known(req.header("x-deck-token")) { return Err(error(401, "Eşleştirme gerekli")); }
    if req.url == "/api/save" && req.length() <= 400_000 || req.url == "/api/not" && req.length() <= 30_000 || req.url == "/api/gonder" && req.length() <= 65_000 || req.url.starts_with("/api/aktar/parca?") && req.length() <= receive::PART { Ok(()) } else { Err(error(400, "Geçersiz istek")) }
}

/// OBS tuşlarının durumu ve, cihazın açık sayfasındaysa, bilgisayar bilgileri ile ses çıkışı. Görünmeyen bilgi ölçülmez.
fn live(deck: &Deck, page: Option<usize>) -> Value {
    let list: Vec<(String, Map<String, Value>)> = deck.jobs().filter(|b| matches!(b.action, Action::Obs)).map(|b| (b.id.clone(), b.source.clone())).collect();
    let mut out = obs::states(&list);
    let (mut info, mut outputs, mut mutes, mut mics) = (vec![], vec![], vec![], vec![]);
    for b in page.and_then(|i| deck.pages.get(i)).into_iter().flat_map(|p| &p.buttons) {
        match &b.action { Action::Info(m) => info.push((b.id.clone(), m.clone())), Action::Output(o) => outputs.push((b.id.clone(), o.clone())), Action::Mute(p) => mutes.push((b.id.clone(), p.clone())), Action::Mic => mics.push(b.id.clone()), _ => {} }
    }
    if let Some(o) = out.as_object_mut() { o.extend(steps::states()); o.extend(pc::states(&info)); o.extend(output::states(&outputs)); o.extend(mixer::states(&mutes)); if !mics.is_empty() { let s = mic::state(); o.extend(mics.into_iter().map(|id| (id, s.clone()))); } }
    out
}

/// Cihazın çizeceği tuş; basılı tutma işi de aynı alanlarla gelir.
fn view(b: &Button) -> Value {
    json!({
        "audioToggle": matches!(b.action, Action::Mic | Action::Mute(_)) || (matches!(b.action, Action::Obs) && text(&b.source, "obs") == "mic"),
        "id": b.id, "label": text(&b.source, "label"), "icon": b.source.get("icon"), "repeat": b.repeat(), "live": matches!(b.action, Action::Obs | Action::Info(_) | Action::Output(_) | Action::Mic | Action::Mute(_) | Action::Steps(_) | Action::Layout(_)), "jog": matches!(b.action, Action::Jog), "stream": matches!(b.action, Action::Obs) && text(&b.source, "obs") == "stream", "w": b.size().0, "h": b.size().1, "color": text(&b.source, "color"), "option": text(&b.source, "option"),
        "widget": if let Action::Widget(w) = &b.action { Value::from(w.as_str()) } else { Value::Null }, "page": if let Action::Page = &b.action { Value::from(text(&b.source, "page")) } else { Value::Null }, "pc": if let Action::Info(m) = &b.action { Value::from(m.as_str()) } else { Value::Null },
        "power": if let Action::Power(a) = &b.action { Value::from(a.as_str()) } else { Value::Null },
        "problem": if let Action::Broken(w) = &b.action { Value::from(w.as_str()) } else { Value::Null }, "image": b.image(), "hold": b.hold.as_deref().map(view) })
}

/// Öndeki programa bağlı sayfa. Hiçbir sayfa bağlı değilse veya panel duraklatıldıysa programa bakılmaz.
fn front_page(state: &State, deck: &Deck) -> String {
    if !deck.has_auto() || state.paused.load(Ordering::Relaxed) { return String::new(); }
    front::program().map(|p| deck.page_for(&p).to_string()).unwrap_or_default()
}

fn icon(state: &State, deck: &Deck, key: &str) -> Option<Vec<u8>> {
    if let Some(hit) = state.icons.held().get(key) { return Some(hit.clone()); }
    let target = deck.buttons().find(|b| b.icon_key.as_deref() == Some(key)).and_then(|b| match &b.action { Action::Open(t) => Some(t.clone()), _ => None }).or_else(|| mixer::icon_path(key))?;
    // Windows simgeyi bazen ilk istekte vermiyor; başarısız sonuç saklanmaz ki simge kapanana kadar kayıp kalmasın.
    let png = (0..3).find_map(|i| { if i > 0 { std::thread::sleep(std::time::Duration::from_millis(120)); } apps::icon_png(&target) })?;
    state.icons.held().insert(key.into(), png.clone());
    Some(png)
}

fn handle(state: &Arc<State>, req: &Request) -> Reply {
    let url = req.url.split('?').next().unwrap_or("").to_string();
    let page: Option<usize> = req.url.split_once("?page=").and_then(|q| q.1.parse().ok());
    let get = req.method == "GET";
    let post = req.method == "POST";

    if get {
        if url == "/style.css" {
            let look = state.deck().look.from_css(req.url.split_once("?look=").map_or("", |q| q.1));
            return raw("text/css; charset=utf-8", look.paint(include_str!("../web/style.css")).into_bytes());
        }
        if let Some((_, kind, data)) = FILES.iter().find(|f| f.0 == url) { return raw(kind, data.to_vec()); }
        if let Some(key) = url.strip_prefix("/icons/").and_then(|k| k.strip_suffix(".png")) {
            return match icon(state, &state.deck(), key) {
                Some(body) => Reply { cache: "private, max-age=86400", ..raw("image/png", body) }, // sayfa değişince simgeler yeniden inmesin
                None => error(404, "Bulunamadı"),
            };
        }
        if let Some((kind, body)) = url.strip_prefix("/covers/").and_then(song::cover_file) { return raw(kind, body); }
        // Bağlantıyla indirme anahtar başlığı gönderemez; adresteki rastgele anahtar yalnızca alıcı cihaza söylenir.
        if let Some(key) = url.strip_prefix("/gelen/").and_then(|k| k.split('/').next()) {
            let Some((file, size, image, name)) = outbox::open(key) else { return error(404, "Dosya artık yok") };
            let (kind, name) = match image { Some(k) if req.url.ends_with("?goster") => (k, None), _ => ("application/octet-stream", Some(name)) };
            return Reply { file: Some(http::Download { file, size, name }), ..raw(kind, vec![]) };
        }
        if at_home(state, req) {
            if url == "/yerel" { return Reply { policy: LOCAL, ..raw(FILES[0].1, LOCAL_PAGE.replace("/*PANDECK_UI*/", &state.deck().look.surfaces(include_str!("../web/tools.css"))).into_bytes()) }; }
            if url == "/masaustu" { return raw(FILES[0].1, DESK_PAGE.to_vec()); }
            if url == "/gonder" { return Reply { policy: LOCAL, ..raw(FILES[0].1, SEND_PAGE.replace("/*PANDECK_UI*/", &state.deck().look.surfaces(include_str!("../web/tools.css"))).into_bytes()) }; }
            if url == "/yonet" { return Reply { policy: LOCAL, ..raw(FILES[0].1, MANAGE_PAGE.replace("/*PANDECK_UI*/", &state.deck().look.surfaces(include_str!("../web/tools.css"))).into_bytes()) }; }
        }
        // Kod ekranını yalnızca o sayfanın kendisi açık tutabilir.
        if url == "/api/yerel" && from_own_page(state, req) {
            let list: Vec<String> = addresses().iter().map(|a| format!("http://{a}:{}", state.port)).collect();
            let remote = tailscale_address().map(|a| format!("http://{a}:{}", state.port));
            let mut p = state.pairing.held();
            p.show();
            return reply(200, json!({ "app": env!("CARGO_PKG_VERSION"), "remote": remote, "remoteQr": remote.as_deref().map(qr_svg).unwrap_or_default(), "code": p.code, "devices": p.count(), "addresses": list, "paused": state.paused.load(Ordering::Relaxed),
                "qr": list.first().map(|a| qr_svg(a)).unwrap_or_default() }));
        }
    }
    if post && url == "/api/pair" {
        let Some(b) = body(req) else { return error(400, "Geçersiz istek") };
        return match state.pairing.held().pair(b["code"].as_str().unwrap_or("")) {
            Ok(token) => reply(200, json!({ "token": token })),
            Err((status, message)) => error(status, message),
        };
    }
    if !url.starts_with("/api/") { return error(404, "Bulunamadı"); }
    if let Some(what) = url.strip_prefix("/api/yerel/") { return if from_own_page(state, req) { manage(state, req, what) } else { error(403, "Bu işlem yalnızca bilgisayarda yapılır") }; }
    if from_desk(state, req) {
        if !DESK_API.contains(&url.as_str()) { return error(403, "Masaüstünden yapılamaz"); }
    } else {
        let (mut p, token) = (state.pairing.held(), req.header("x-deck-token"));
        if !p.known(token) { return error(401, "Eşleştirme gerekli"); }
        p.saw(token, req.header("x-deck-kind"), req.ip.to_string());
    }

    match (get, post, url.as_str()) {
        (true, _, "/api/ping") => {
            let deck = state.deck();
            reply(200, json!({ "version": deck.version, "app": state.app_version, "front": front_page(state, &deck), "states": live(&deck, page), "alerts": pc::alerts(deck.alert), "inbox": outbox::latest(&sha(req.header("x-deck-token"))) }))
        }
        (true, _, "/api/gelen") => reply(200, outbox::view(&sha(req.header("x-deck-token")))),
        (_, true, "/api/gelen") => {
            let Some(n) = body(req).and_then(|b| b["remove"].as_u64()) else { return error(400, "Geçersiz istek") };
            outbox::hide(n, &sha(req.header("x-deck-token")));
            reply(200, json!({ "ok": true }))
        }
        (true, _, "/api/deck") => {
            let deck = state.deck();
            let pages: Vec<Value> = deck.pages.iter().map(|p| json!({ "name": p.name, "columns": p.columns, "buttons": p.buttons.iter().map(view).collect::<Vec<_>>() })).collect();
            reply(200, json!({ "canEdit": true, "look": deck.look.view(), "auto": deck.has_auto(), "front": front_page(state, &deck), "title": deck.title, "version": deck.version, "app": state.app_version, "states": live(&deck, page), "pages": pages }))
        }
        (_, true, "/api/press") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            let deck = state.deck();
            let Some(b) = deck.jobs().find(|b| input["id"] == b.id.as_str()) else { return error(409, "Tuşlar değişti, yenileniyor") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "panel bilgisayarda duraklatıldı"); }
            let result = match &b.action {
                Action::Keys(k) => front::reachable(text(&b.source, "option")).and_then(|_| keys::send(k)),
                Action::Open(t) => apps::open(t),
                // Canlı yayın onaysız başlamaz ve bitmez. Cihaz neyi sorduysa o yapılır; arada durum değiştiyse tersi olmaz.
                Action::Obs => {
                    let to = match input["to"].as_str() { Some("ac") => Some(true), Some("kapat") => Some(false), _ => None };
                    let stream = text(&b.source, "obs") == "stream";
                    if stream && (input["confirm"] != true || to.is_none()) { return error(400, "Önce onay ver"); }
                    match obs::press(&b.source, to.filter(|_| stream)) { Ok(note) => return reply(200, json!({ "ok": true, "note": note })), Err(e) => Err(e) }
                }
                Action::Info(_) | Action::Jog | Action::Page | Action::Widget(_) => Ok(()),
                Action::Output(o) => output::press(o),
                Action::Mic => mic::press(None),
                Action::Mute(p) => mixer::press(p, None),
                Action::Share(p) => share::press(p),
                Action::Power(_) if input["confirm"] != true => return error(400, "Önce onay ver"),
                Action::Power(a) => power::run(a),
                Action::Steps(_) | Action::Layout(_) => {
                    let list = match &b.action { Action::Steps(l) => l.clone(), a => vec![config::Step { source: b.source.clone(), action: a.clone() }] };
                    let paused = { let s = state.clone(); move || s.paused.load(Ordering::Relaxed) };
                    match steps::press(&b.id, text(&b.source, "label"), list, paused) { Ok(run) => return reply(200, json!({ "ok": true, "run": run })), Err(e) => Err(e) }
                }
                Action::Wait(_) => Ok(()),
                Action::Broken(why) => Err(why.clone()),
            };
            match result {
                Ok(()) => reply(200, json!({ "ok": true })),
                Err(e) => { crate::log(&format!("{}: {e}", text(&b.source, "label"))); error(500, &e) }
            }
        }
        (true, _, "/api/pc") => {
            let [cpu, gpu] = state.deck().alert;
            let mut v = pc::view();
            v["alert"] = json!({ "cpu": cpu, "gpu": gpu });
            reply(200, v)
        }
        (_, true, "/api/alert") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            let mut store = state.store.held();
            store.sync();
            match store.save_alert(&input) {
                Ok(()) => reply(200, json!({ "ok": true })),
                Err(e) => error(400, &e),
            }
        }
        (_, true, "/api/look") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            let mut store = state.store.held();
            store.sync();
            match store.save_look(&input) {
                Ok(()) => { desk::refresh(); reply(200, json!({ "version": store.deck.version, "look": store.deck.look.view() })) }
                Err(e) => error(400, &e),
            }
        }
        (true, _, "/api/todo") => reply(200, state.todo.held().view()),
        (_, true, "/api/todo") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            let mut todo = state.todo.held();
            match todo.change(&input) { Ok(()) => reply(200, todo.view()), Err(e) => error(400, &e) }
        }
        (true, _, "/api/not") => reply(200, state.note.held().view()),
        (_, true, "/api/not") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            let mut note = state.note.held();
            match note.save(&input) { Ok(true) => reply(200, note.view()), Ok(false) => reply(409, note.view()), Err(e) => error(400, &e) }
        }
        (_, true, "/api/gonder") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            let sent = input["text"].as_str().unwrap_or("").trim();
            if sent.is_empty() || sent.chars().count() > 10_000 { return error(400, "Yazı boş veya çok uzun"); }
            let done = if input["open"] == true { apps::web_address(sent).ok_or("Bu bir web adresi değil".to_string()).and_then(|a| apps::open(&a)) }
                else { clip::put(&sent.replace("\r\n", "\n").replace('\n', "\r\n"), None) };
            match done { Ok(()) => reply(200, json!({ "ok": true })), Err(e) => error(500, &e) }
        }
        // Fotoğraf ve dosya alma; her aktarım onu başlatan cihaza aittir.
        (_, true, "/api/aktar" | "/api/aktar/parca") => {
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            let owner = sha(req.header("x-deck-token"));
            let done = if url == "/api/aktar/parca" {
                match query(req, "at").parse() { Ok(at) => receive::part(query(req, "id"), at, &req.body, &owner), Err(_) => return error(400, "Geçersiz istek") }
            } else {
                let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
                if input["show"] == true { receive::show().map(|_| json!({ "ok": true })) }
                else if let Some(id) = input["cancel"].as_str() { receive::cancel(id, &owner); Ok(json!({ "ok": true })) }
                else { receive::start(&input, &owner, None) }
            };
            match done { Ok(v) => reply(200, v), Err(e) => error(400, &e) }
        }
        (true, _, "/api/obs") => reply(200, obs::summary()),
        (true, _, "/api/sesli") => reply(200, voice::view()),
        (_, true, "/api/sesli") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            match voice::act(&input) { Ok(v) => reply(200, v), Err(e) => error(500, &e) }
        }
        (_, _, "/api/masa" | "/api/pano" | "/api/gun" | "/api/dosya" | "/api/baslat" | "/api/simge") if !from_desk(state, req) => error(403, "Bu işlem yalnızca bilgisayarda yapılır"),
        (true, _, "/api/masa") => {
            let (deck, mut v) = (state.deck(), desk::view());
            // Masaüstünde şehir seçilmediyse paneldeki ilk hava widget'ının şehri gösterilir.
            let city = deck.buttons().find(|b| matches!(&b.action, Action::Widget(w) if w == "hava") && widget::place(text(&b.source, "option")).is_some());
            v["look"] = deck.look.view();
            let own = desk::city();
            v["city"] = if !own.is_empty() { json!({ "id": "masa", "option": own }) } else { city.map_or(Value::Null, |b| json!({ "id": b.id, "option": text(&b.source, "option") })) };
            reply(200, v)
        }
        (_, true, "/api/masa") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            match desk::change(&input) { Ok(()) => reply(200, json!({ "ok": true })), Err(e) => error(500, &e) }
        }
        (_, _, "/api/gun" | "/api/dosya" | "/api/baslat") if get || post => {
            let input = if post { let Some(b) = body(req) else { return error(400, "Geçersiz istek") }; Some(b) } else { None };
            let run = match url.as_str() { "/api/gun" => shelf::days, "/api/dosya" => shelf::files, _ => shelf::apps };
            run(input.as_ref()).map_or_else(|e| error(if post { 400 } else { 500 }, &e), |v| reply(200, v))
        }
        (true, _, "/api/simge") => shelf::icon(req.url.split_once("?k=").map_or("", |q| q.1)).map_or_else(|| error(404, "Simge yok"), |v| reply(200, v)),
        (true, _, "/api/pano") => reply(200, clip::view()),
        (_, true, "/api/pano") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if input["clear"] == true { clip::clear(); return reply(200, clip::view()); }
            match clip::copy(input["copy"].as_u64().unwrap_or(0), desk::window()) { Ok(()) => reply(200, clip::view()), Err(e) => error(500, &e) }
        }
        (true, _, "/api/weather") => {
            let id = req.url.split_once("?id=").map_or("", |q| q.1);
            let deck = state.deck();
            if id == "bekleme" { // bekleme ekranı: paneldeki ilk şehir, yoksa masaüstündeki
                let first = deck.buttons().filter(|b| matches!(&b.action, Action::Widget(w) if w == "hava")).find_map(|b| widget::place(text(&b.source, "option")));
                return first.or_else(|| widget::place(&desk::city())).map_or_else(|| reply(200, json!({})), |(lat, lon)| reply(200, weather::now(lat, lon)));
            }
            let place = deck.buttons().find(|b| b.id == id && matches!(&b.action, Action::Widget(w) if w == "hava")).and_then(|b| widget::place(text(&b.source, "option")));
            let place = if id == "masa" && from_desk(state, req) { widget::place(&desk::city()) } else { place };
            match place { Some((lat, lon)) => reply(200, weather::now(lat, lon)), None => error(404, "Şehir seçilmedi") }
        }
        (_, true, "/api/city") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            match weather::cities(input["name"].as_str().unwrap_or("")) { Ok(v) => reply(200, json!({ "cities": v })), Err(e) => error(500, &e) }
        }
        (_, true, "/api/fare") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            let other = || std::env::var_os("DECK_KEYS_DRY").is_some() || !req.ip.is_loopback() && !if_addrs::get_if_addrs().unwrap_or_default().iter().any(|i| i.ip() == req.ip);
            match mouse::run(&input["e"], other) { Ok(()) => reply(200, json!({ "ok": true })), Err(e) => error(if e == "Geçersiz istek" { 400 } else { 500 }, e) }
        }
        (true, _, "/api/jog") => reply(200, json!({ "ready": jog::ready() })),
        (_, true, "/api/jog") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            match jog::run(input["action"].as_str().unwrap_or(""), input["steps"].as_i64().unwrap_or(0)) {
                Ok(()) => reply(200, json!({ "ok": true })),
                Err(e) => error(500, &e),
            }
        }
        (true, _, "/api/mixer") => match mixer::list() {
            Ok(mut v) => {
                v["song"] = song::now();
                reply(200, v)
            }
            Err(e) => error(500, &e),
        },
        (_, true, "/api/mixer") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) && !from_desk(state, req) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            match mixer::set(input["id"].as_str().unwrap_or(""), input["volume"].as_u64(), input["muted"].as_bool()) {
                Ok(()) => reply(200, json!({ "ok": true })),
                Err(e) => error(500, &e),
            }
        }
        (_, true, "/api/song") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) && !from_desk(state, req) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            match song::control(input["app"].as_str().unwrap_or(""), input["action"].as_str().unwrap_or("")) {
                Ok(()) => reply(200, json!({ "ok": true })),
                Err(e) => error(500, &e),
            }
        }
        (true, _, "/api/edit") => {
            std::thread::spawn(|| { apps::init_com(); apps::refresh(); }); // yeni kurulan uygulama bir sonraki açılışta listede olur
            let deck = state.deck();
            let media: Vec<&str> = keys::MEDIA.iter().map(|m| m.0).collect();
            let (names, scenes) = (apps::names(), obs::scenes());
            let known: Vec<String> = scenes.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_else(|| deck.scenes());
            let ready: Vec<Value> = pages::ready(&names, &known).into_iter().map(|p| p.1).chain(pages::programs(&names)).map(|p| {
                let buttons: Vec<Value> = p["buttons"].as_array().into_iter().flatten().filter_map(Value::as_object).map(|b| Button::new(0, b.clone()).describe()).collect();
                json!({ "name": p["name"], "auto": p["auto"], "columns": p["columns"], "buttons": buttons })
            }).collect();
            reply(200, json!({ "looks": look::choices(), "look": deck.look.view(), "version": deck.version, "pages": deck.describe(), "ready": ready, "programs": front::open_programs(), "apps": names, "sources": obs::sources(&scenes), "scenes": scenes, "keys": keys::editable(), "media": media, "outputs": output::choices(), "power": power::ACTIONS.map(|a| [a.0, a.1, a.2]), "metrics": pc::METRICS.map(|m| [m.0, m.1]) }))
        }
        // Ekran düzeni tuşunu hazırlarken: açık programlar ve o anki diziliş; POST düzeni kaydetmeden dener.
        (true, _, "/api/dizilis") => { let mut v = layout::view(); v["run"] = steps::states().get("dizilis").cloned().unwrap_or(Value::Null); reply(200, v) }
        (_, true, "/api/dizilis") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if input["state"] == true { return reply(200, json!({ "run": steps::states().get("dizilis") })); }
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            let step = input.as_object().ok_or("Geçersiz istek".to_string()).and_then(|o| { let mut s = serde_json::Map::new(); s.insert("layout".into(), o.get("layout").cloned().unwrap_or(Value::Null)); config::Step::new(&s) });
            let paused = { let s = state.clone(); move || s.paused.load(Ordering::Relaxed) };
            match step.and_then(|s| steps::press("dizilis", "Düzen denemesi", vec![s], paused)) { Ok(run) => reply(200, json!({ "run": run })), Err(e) => error(400, &e) }
        }
        (true, _, "/api/setup") => reply(200, setup::list(&state.deck())),
        (_, true, "/api/setup") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            let deck = state.deck();
            if input["version"] != deck.version.as_str() { return error(409, "Tuşlar başka bir yerden değiştirildi"); }
            let picks: Vec<&str> = input["items"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let (change, done, left) = match setup::run(&deck, input["id"].as_str().unwrap_or(""), &picks) { Ok(r) => r, Err(e) => return error(500, &e) };
            let mut store = state.store.held();
            store.sync();
            if store.deck.version != deck.version { return error(409, "Tuşlar başka bir yerden değiştirildi"); }
            if let Err(e) = store.install(change) { return error(400, &e); }
            crate::log(&format!("Kurulum: {}", done.join(" ")));
            reply(200, json!({ "done": done, "left": left }))
        }
        (_, true, "/api/setup-key") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            if state.paused.load(Ordering::Relaxed) { return error(500, "Panel bilgisayarda duraklatıldı"); }
            match setup::send(input["id"].as_str().unwrap_or(""), input["name"].as_str().unwrap_or("")) { Ok(()) => reply(200, json!({ "ok": true })), Err(e) => error(500, &e) }
        }
        (_, true, "/api/save") => {
            let Some(input) = body(req) else { return error(400, "Geçersiz istek") };
            let mut store = state.store.held();
            store.sync();
            if input["version"] != store.deck.version.as_str() { return error(409, "Tuşlar başka bir yerden değiştirildi"); }
            if let Err(e) = store.save(&input) { return error(400, &e); }
            steps::stop(); // tuşu değişen sıra ekranda görünmeden sürmesin
            desk::refresh();
            let d = &store.deck;
            reply(200, json!({ "version": d.version, "pages": d.describe() }))
        }
        _ => error(404, "Bulunamadı"),
    }
}

pub fn listen(port: u16) -> Result<TcpListener, String> {
    let host = std::env::var("DECK_HOST").unwrap_or("0.0.0.0".into());
    TcpListener::bind((host.as_str(), port)).map_err(|e| e.to_string())
}

/// Bağlantıları ayrı iş parçacıkları okur; Windows çağrılarını yapan sekiz işçi yalnızca tamamlanmış istekleri görür.
pub fn serve(listener: TcpListener, state: Arc<State>) {
    let (tx, rx) = channel::<(Request, Sender<Reply>)>();
    let rx = Arc::new(Mutex::new(rx));
    for _ in 0..8 {
        let (rx, state) = (rx.clone(), state.clone());
        std::thread::spawn(move || {
            apps::init_com();
            loop {
                let job = rx.held().recv();
                let Ok((req, back)) = job else { return };
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(&state, &req))).unwrap_or_else(|_| error(500, "Beklenmeyen hata"));
                let _ = back.send(r);
            }
        });
    }
    let tx = Mutex::new(tx);
    std::thread::spawn(move || http::accept(listener, |ip| is_allowed(ip, || tailscale_address().is_some()), move |req| gate(&state, req), move |req| {
        let (back, answer) = channel();
        tx.held().send((req, back)).ok()?;
        answer.recv().ok()
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Cihaz silme ve yedek yükleme ağdan, eşleşmiş bir cihazdan veya başka bir siteden yapılamaz.
    #[test]
    fn managed_only_at_home() {
        let dir = std::env::temp_dir().join(format!("deck-yonet-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("config.json"), r##"{"port":8787,"look":{},"pages":[{"name":"A","buttons":[]}]}"##).unwrap();
        std::fs::write(dir.join("devices.json"), json!([sha("t")]).to_string()).unwrap();
        let state = Arc::new(State::new(Store::open(&dir).unwrap(), Pairing::load(dir.join("devices.json"))));
        let ask = |line: &str, host: &str, extra: &str, body: &str, ip: &str| {
            let r = http::sample(&format!("{line} HTTP/1.1\r\nHost: {host}\r\nX-Deck-Token: t{extra}"), body, ip);
            gate(&state, &r).err().unwrap_or_else(|| handle(&state, &r)).status
        };
        let (own, mark) = ("127.0.0.1:8787", "\r\nX-Deck-Local: 1");
        let sil = json!({ "id": &sha("t")[..16] }).to_string();
        for (line, body) in [("GET /api/yerel/cihazlar", ""), ("GET /api/yerel/yedek", ""), ("POST /api/yerel/sil", sil.as_str()), ("POST /api/yerel/ad", sil.as_str()), ("POST /api/yerel/yukle", "{}"), ("POST /api/yerel/geri-al", "{}")] {
            for (host, extra, ip) in [(own, mark, "192.168.1.5"), ("192.168.1.5:8787", mark, "192.168.1.5"), ("192.168.1.5:8787", mark, "127.0.0.1"), (own, "", "127.0.0.1"), ("127.0.0.1:1", mark, "127.0.0.1")] {
                assert_eq!(ask(line, host, extra, body, ip), 403, "{line} {host} {extra} {ip}");
            }
        }
        assert_eq!((ask("GET /yonet", own, "", "", "192.168.1.5"), ask("GET /yonet", own, "", "", "127.0.0.1")), (404, 200));
        let big = format!("{mark}\r\nContent-Length: 5000");
        assert_eq!((ask("POST /api/yerel/yukle", own, &big, "{}", "192.168.1.5"), ask("GET /api/ping", own, "", "", "192.168.1.5")), (400, 200));
        assert_eq!((ask("POST /api/yerel/sil", own, mark, &sil, "127.0.0.1"), ask("GET /api/ping", own, "", "", "192.168.1.5")), (200, 401));
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn only_own_addresses() {
        for ok in ["192.168.1.5:8787", "localhost:8787", "127.0.0.1", "[::1]:8787", "MASA:8787", "masa.local:8787"] { assert!(own_host(ok, "Masa"), "{ok}"); }
        for bad in ["", "kotu.example:8787", "192.168.1.5.kotu.example", "masa.kotu.example", "masali", "masa.local.kotu"] { assert!(!own_host(bad, "Masa"), "{bad}"); }
        assert!(!own_host("", "") && !own_host(".local", ""));
    }
    #[test]
    fn only_private_networks() {
        for ok in ["127.0.0.1", "192.168.1.5", "10.0.0.2", "172.16.0.1", "::1"] { assert!(is_allowed(ok.parse().unwrap(), || false), "{ok}"); }
        for bad in ["8.8.8.8", "172.32.0.1", "100.63.0.1", "100.128.0.1", "2001:db8::1"] { assert!(!is_allowed(bad.parse().unwrap(), || true), "{bad}"); }
        // Tailscale aralığı yalnızca Tailscale açıkken kabul edilir.
        for ts in ["100.64.0.1", "100.127.255.254"] {
            assert!(is_allowed(ts.parse().unwrap(), || true), "{ts}");
            assert!(!is_allowed(ts.parse().unwrap(), || false), "{ts}");
        }
    }
}
