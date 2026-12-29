//! OBS Studio bağlantısı (obs-websocket 5, OBS 28+ ile gelir).
use crate::Lock;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tungstenite::{Message, WebSocket};

type Socket = WebSocket<TcpStream>;
static SOCKET: Mutex<Option<Socket>> = Mutex::new(None);
static CONNECTING: AtomicBool = AtomicBool::new(false);
static LAST_TRY: Mutex<Option<Instant>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

const CLOSED: &str = "OBS açık değil";
const RUNNING: &str = "OBS'te bu zaten çalışıyor";
const IDLE: &str = "Şu anda kayıt veya yayın yok";
const STARTING: &str = "OBS henüz hazır değil";
const MISSING: &str = "OBS'te bu adla bir sahne veya ses kaynağı yok";
const NO_REPLAY: &str = "OBS'te Ayarlar > Çıkış bölümünden Tekrar Oynatma Arabelleği'ni etkinleştir";

fn b64(s: &str) -> String { STANDARD.encode(Sha256::digest(s.as_bytes())) }

fn auth(password: &str, salt: &str, challenge: &str) -> String { b64(&(b64(&format!("{password}{salt}")) + challenge)) }

fn receive(ws: &mut Socket) -> Result<Value, tungstenite::Error> {
    loop {
        match ws.read()? {
            Message::Text(t) => return Ok(serde_json::from_str(t.as_str()).unwrap_or(Value::Null)),
            Message::Close(frame) => {
                let code = frame.map(|f| u16::from(f.code)).unwrap_or(0);
                return Ok(json!({ "closed": code }));
            }
            _ => {}
        }
    }
}

fn settings_path() -> PathBuf {
    std::env::var_os("DECK_OBS_CONFIG").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"obs-studio\plugin_config\obs-websocket\config.json")
    })
}

/// Parola OBS'in kendi dosyasından okunur; hiçbir yere kopyalanmaz veya cihazlara gönderilmez.
fn settings() -> Result<Value, String> {
    let text = std::fs::read_to_string(settings_path()).map_err(|_| "OBS bağlantısı kurulu değil. Düzenle > + Ekle > Uygulama kur içinden OBS'i seç")?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| "OBS WebSocket ayarı okunamadı".into())
}

/// Sunucusu açık mı; kapalıysa OBS'in açılmasını beklemek boşunadır.
pub fn enabled() -> bool { settings().is_ok_and(|s| s["server_enabled"] == true) }

fn open() -> Result<Socket, String> {
    let settings = settings()?;
    let port = settings["server_port"].as_u64().unwrap_or(4455) as u16;
    let closed = if settings["server_enabled"] == true { CLOSED }
        else { "OBS'te Araçlar > WebSocket Sunucu Ayarları'ndan sunucuyu aç" };

    let stream = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(700)).map_err(|_| closed)?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));
    let (mut ws, _) = tungstenite::client(format!("ws://127.0.0.1:{port}"), stream).map_err(|_| "OBS yanıt vermedi")?;
    let hello = receive(&mut ws).map_err(|_| "OBS yanıt vermedi")?;
    let mut identify = json!({ "rpcVersion": 1, "eventSubscriptions": 0 });
    if let (Some(salt), Some(challenge)) = (hello["d"]["authentication"]["salt"].as_str(), hello["d"]["authentication"]["challenge"].as_str()) {
        identify["authentication"] = auth(settings["server_password"].as_str().unwrap_or(""), salt, challenge).into();
    }
    ws.send(Message::text(json!({ "op": 1, "d": identify }).to_string())).map_err(|_| "OBS yanıt vermedi")?;
    match receive(&mut ws) {
        Ok(v) if v["op"] == 2 => { crate::log("OBS bağlandı."); Ok(ws) }
        Ok(v) if v["closed"] == 4009 => Err("OBS WebSocket parolası uyuşmuyor, OBS'i yeniden başlat".into()),
        _ => Err("OBS bağlantıyı reddetti".into()),
    }
}

fn connect() -> Result<(), String> {
    if SOCKET.held().is_some() {
        return Ok(());
    }
    let ws = open()?;
    *SOCKET.held() = Some(ws);
    Ok(())
}

fn request(kind: &str, data: Value) -> Result<Value, String> {
    let mut guard = SOCKET.held();
    let ws = guard.as_mut().ok_or(CLOSED)?;
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed).to_string();
    let body = json!({ "op": 6, "d": { "requestType": kind, "requestId": id, "requestData": data } });
    let reply = ws.send(Message::text(body.to_string())).ok().and_then(|_| loop {
        match receive(ws) {
            Ok(v) if v["op"] == 7 && v["d"]["requestId"] == id.as_str() => return Some(v["d"].clone()),
            Ok(v) if v.get("closed").is_some() => return None,
            Ok(_) => continue,
            Err(_) => return None,
        }
    });
    let Some(reply) = reply else {
        *guard = None;
        crate::log("OBS bağlantısı kapandı.");
        return Err("OBS yanıt vermedi".into());
    };
    let status = &reply["requestStatus"];
    if status["result"] == true {
        return Ok(reply["responseData"].clone());
    }
    Err(match status["code"].as_u64() {
        Some(600) => MISSING.into(),
        Some(500) => RUNNING.into(),
        Some(501) => IDLE.into(),
        Some(604) => NO_REPLAY.into(),
        Some(207) => STARTING.into(),
        code => format!("OBS: {}", status["comment"].as_str().map(String::from).unwrap_or(format!("hata {}", code.unwrap_or(0)))),
    })
}

fn mic(b: &Map<String, Value>) -> Result<String, String> {
    if let Some(name) = b.get("input").and_then(Value::as_str) {
        return Ok(name.into());
    }
    let s = request("GetSpecialInputs", json!({}))?;
    ["mic1", "mic2", "mic3", "mic4"].iter().find_map(|k| s[*k].as_str()).map(String::from).ok_or("OBS'te mikrofon tanımlı değil".into())
}

fn text<'a>(b: &'a Map<String, Value>, key: &str) -> &'a str { b.get(key).and_then(Value::as_str).unwrap_or("") }

pub fn check(b: &Map<String, Value>) -> Option<String> {
    match text(b, "obs") {
        "scene" if text(b, "scene").is_empty() => Some("sahne seçilmemiş".into()),
        "source" if text(b, "source").is_empty() => Some("kaynak seçilmemiş".into()),
        "scene" | "record" | "record-pause" | "mic" | "stream" | "replay" | "source" => None,
        other => Some(format!("Bilinmeyen obs işlemi: {other}")),
    }
}

/// OBS bağlı ve istek almaya hazır mı.
pub fn ready() -> Result<(), String> {
    connect()?;
    request("GetCurrentProgramScene", json!({})).map(|_| ())
}

/// Kaynağın bulunduğu sahne ve oradaki numarası. Sahne seçilmemişse o an açık olana bakılır.
fn item(b: &Map<String, Value>) -> Result<Value, String> {
    let scene = match text(b, "scene") {
        "" => request("GetCurrentProgramScene", json!({}))?["currentProgramSceneName"].clone(),
        s => s.into(),
    };
    let id = request("GetSceneItemId", json!({ "sceneName": scene, "sourceName": text(b, "source") }))
        .map_err(|e| if e == MISSING { format!("\"{}\" bu sahnede yok", text(b, "source")) } else { e })?;
    Ok(json!({ "sceneName": scene, "sceneItemId": id["sceneItemId"] }))
}

fn visible(item: &Value) -> Result<bool, String> { Ok(request("GetSceneItemEnabled", item.clone())?["sceneItemEnabled"] == true) }

/// `to`: açık mı olsun; None ise değişir ("replay" için son anları kaydeder). Dönen yazı cihazda gösterilir.
pub fn press(b: &Map<String, Value>, to: Option<bool>) -> Result<&'static str, String> {
    let simple = |kind: &str| request(kind, json!({})).map(|_| "");
    // Zaten istenen durumdaysa hata sayılmaz.
    let set = |on: bool, start: &str, stop: &str| match simple(if on { start } else { stop }) {
        Err(e) if e == if on { RUNNING } else { IDLE } => Ok(""),
        r => r,
    };
    let act = || match (text(b, "obs"), to) {
        ("record", Some(on)) => set(on, "StartRecord", "StopRecord"),
        ("record", None) => simple("ToggleRecord"),
        ("stream", Some(on)) => set(on, "StartStream", "StopStream"),
        ("stream", None) => simple("ToggleStream"),
        ("replay", Some(on)) => set(on, "StartReplayBuffer", "StopReplayBuffer"),
        ("replay", None) if request("GetReplayBufferStatus", json!({}))?["outputActive"] == true => simple("SaveReplayBuffer").map(|_| "Son anlar kaydedildi."),
        ("replay", None) => simple("StartReplayBuffer").map(|_| "Son anlar tutulmaya başladı. Kaydetmek için yeniden bas."),
        ("source", to) => {
            let mut item = item(b)?;
            let on = match to { Some(on) => on, None => !visible(&item)? };
            item["sceneItemEnabled"] = on.into();
            request("SetSceneItemEnabled", item).map(|_| "")
        }
        ("scene", _) => request("SetCurrentProgramScene", json!({ "sceneName": text(b, "scene") })).map(|_| ""),
        ("record-pause", _) => simple("ToggleRecordPause").map_err(|e| if e == IDLE { "Şu anda kayıt yok".into() } else { e }),
        (_, Some(on)) => request("SetInputMute", json!({ "inputName": mic(b)?, "inputMuted": !on })).map(|_| ""),
        _ => request("ToggleInputMute", json!({ "inputName": mic(b)? })).map(|_| ""),
    };
    connect()?;
    match act() {
        // OBS bu arada yeniden başlamışsa eski bağlantı ölüdür; bir kez yeniden bağlan.
        Err(_) if SOCKET.held().is_none() => { connect()?; act() }
        r => r,
    }
}

fn clock(v: &Value) -> &str { v["outputTimecode"].as_str().and_then(|t| t.get(..8)).unwrap_or("Açık") }

/// `seen`: aynı yoklamada OBS'e bir kez sorulan durumlar.
fn look(b: &Map<String, Value>, seen: &mut HashMap<&'static str, Value>) -> Result<Value, String> {
    let mut cached = |kind: &'static str| -> Result<Value, String> {
        if !seen.contains_key(kind) { seen.insert(kind, request(kind, json!({}))?); }
        Ok(seen[kind].clone())
    };
    Ok(match text(b, "obs") {
        "scene" => json!({ "state": if cached("GetCurrentProgramScene")?["currentProgramSceneName"] == text(b, "scene") { "active" } else { "" } }),
        "source" => json!({ "state": if visible(&item(b)?)? { "active" } else { "" } }),
        "stream" => {
            let r = cached("GetStreamStatus")?;
            if r["outputReconnecting"] == true { json!({ "state": "live", "label": "Yeniden bağlanıyor" }) }
            else if r["outputActive"] == true { json!({ "state": "live", "label": clock(&r) }) } else { json!({ "state": "" }) }
        }
        "replay" => if cached("GetReplayBufferStatus")?["outputActive"] == true { json!({ "state": "" }) } else { json!({ "state": "off", "label": "Son anlar kapalı" }) },
        "mic" => {
            if request("GetInputMute", json!({ "inputName": mic(b)? }))?["inputMuted"] == true {
                json!({ "state": "muted", "label": "Mikrofon kapalı", "icon": "mic-off" })
            } else { json!({ "state": "" }) }
        }
        kind => {
            let r = cached("GetRecordStatus")?;
            let (active, paused) = (r["outputActive"] == true, r["outputPaused"] == true);
            match (kind, active, paused) {
                ("record", false, _) => json!({ "state": "" }),
                ("record", true, p) => json!({ "state": if p { "active" } else { "live" }, "label": clock(&r) }),
                (_, false, _) => json!({ "state": "off" }),
                (_, true, true) => json!({ "state": "active", "label": "Devam et", "icon": "record" }),
                _ => json!({ "state": "" }),
            }
        }
    })
}

/// Bağlantı yoksa arka planda dener, beklemez.
fn knock() {
    if SOCKET.held().is_some() { return; }
    let mut last = LAST_TRY.held();
    if last.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) && !CONNECTING.swap(true, Ordering::SeqCst) {
        *last = Some(Instant::now());
        std::thread::spawn(|| { let _ = connect(); CONNECTING.store(false, Ordering::SeqCst); });
    }
}

/// Atlanan karelerin yüzdesi.
fn lost(skipped: &Value, total: &Value) -> f64 {
    let (s, t) = (skipped.as_f64().unwrap_or(0.0), total.as_f64().unwrap_or(0.0));
    if t > 0.0 { (s / t * 1000.0).round() / 10.0 } else { 0.0 }
}

/// OBS widget'ı: açık sahne, kayıt, yayın, mikrofon ve düşen kareler.
pub fn summary() -> Value {
    knock();
    let ask = || -> Result<Value, String> {
        let scene = request("GetCurrentProgramScene", json!({}))?;
        let (rec, live, stats) = (request("GetRecordStatus", json!({}))?, request("GetStreamStatus", json!({}))?, request("GetStats", json!({}))?);
        let muted = mic(&Map::new()).and_then(|m| request("GetInputMute", json!({ "inputName": m }))).map_or(Value::Null, |m| m["inputMuted"].clone());
        let on = |v: &Value| if v["outputActive"] == true { Value::from(clock(v)) } else { Value::Null };
        let source = if live["outputActive"] == true { &live } else { &stats };
        Ok(json!({ "open": true, "scene": scene["currentProgramSceneName"], "record": on(&rec), "paused": rec["outputPaused"] == true, "stream": on(&live), "muted": muted,
            "lost": lost(&source["outputSkippedFrames"], &source["outputTotalFrames"]), "fps": stats["activeFps"].as_f64().map(f64::round) }))
    };
    if SOCKET.held().is_none() { return json!({ "open": false, "off": !enabled() }); }
    ask().unwrap_or(json!({ "open": false, "off": false }))
}

/// Tuşların canlı görünümü. OBS kapalıysa beklemez; bağlantıyı arka planda dener.
pub fn states(buttons: &[(String, Map<String, Value>)]) -> Value {
    let mut out = Map::new();
    if buttons.is_empty() {
        return Value::Object(out);
    }
    knock();
    let mut seen = HashMap::new();
    for (id, b) in buttons {
        out.insert(id.clone(), look(b, &mut seen).unwrap_or(json!({ "state": "off" })));
    }
    Value::Object(out)
}

/// OBS açık değilse null.
pub fn scenes() -> Value {
    let list = connect().and_then(|_| request("GetSceneList", json!({})));
    match list {
        Ok(v) => v["scenes"].as_array().map(|a| a.iter().rev().map(|s| s["sceneName"].clone()).collect()).unwrap_or(Value::Null),
        Err(_) => Value::Null,
    }
}

/// Sahne sahne, en üstteki başta olmak üzere kaynak adları.
pub fn sources(scenes: &Value) -> Value {
    let mut out = Map::new();
    for scene in scenes.as_array().into_iter().flatten().take(40).filter_map(Value::as_str) {
        let Ok(v) = request("GetSceneItemList", json!({ "sceneName": scene })) else { continue };
        let mut names: Vec<Value> = Vec::new();
        for n in v["sceneItems"].as_array().into_iter().flatten().rev().map(|i| &i["sourceName"]).filter(|n| n.is_string()) { if !names.contains(n) { names.push(n.clone()); } }
        out.insert(scene.into(), names.into());
    }
    Value::Object(out)
}

// ---------- Kurulum ----------
pub enum Replay { Off, Waiting, Ready }
pub struct Setup { pub running: bool, pub enabled: bool, pub connected: bool, pub scenes: Vec<String>, pub replay: Replay }

fn running() -> bool { crate::front::reachable("arka:obs64.exe").is_ok() }

fn output_section() -> Result<&'static str, String> {
    let mode = request("GetProfileParameter", json!({ "parameterCategory": "Output", "parameterName": "Mode" }))?;
    Ok(if mode["parameterValue"] == "Advanced" { "AdvOut" } else { "SimpleOutput" })
}

fn replay() -> Result<Replay, String> {
    let set = request("GetProfileParameter", json!({ "parameterCategory": output_section()?, "parameterName": "RecRB" }))?;
    if set["parameterValue"] != "true" { return Ok(Replay::Off); }
    Ok(match request("GetReplayBufferStatus", json!({})) { Err(e) if e == NO_REPLAY => Replay::Waiting, _ => Replay::Ready })
}

/// Kurulum ekranının gördüğü durum.
pub fn setup() -> Setup {
    let enabled = enabled();
    let connected = enabled && ready().is_ok();
    let names = if connected { scenes() } else { Value::Null };
    Setup { running: running(), enabled, connected, scenes: names.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect(), replay: if connected { replay().unwrap_or(Replay::Ready) } else { Replay::Ready } }
}

pub fn enable_replay() -> Result<(), String> {
    request("SetProfileParameter", json!({ "parameterCategory": output_section()?, "parameterName": "RecRB", "parameterValue": "true" })).map(|_| ())
}

/// WebSocket sunucusunu parolalı olarak açar. OBS açıkken dosyayı kapanışta geri yazacağı için yalnızca kapalıyken yapılır.
pub fn enable() -> Result<(), String> {
    if running() { return Err("önce OBS'i kapat".into()); }
    let path = settings_path();
    let fail = |e: std::io::Error| format!("OBS ayarı yazılamadı: {e}");
    let mut all = match std::fs::read_to_string(&path) {
        Ok(t) => {
            std::fs::copy(&path, path.with_file_name("config.deckpanel-yedek.json")).map_err(fail)?;
            serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok().filter(Value::is_object).ok_or("OBS WebSocket ayarı okunamadı")?
        }
        Err(_) => {
            std::fs::create_dir_all(path.parent().ok_or("OBS klasörü yok")?).map_err(fail)?;
            json!({ "alerts_enabled": false, "first_load": false, "server_port": 4455 })
        }
    };
    all["server_enabled"] = true.into();
    all["auth_required"] = true.into();
    if all["server_password"].as_str().unwrap_or("").is_empty() { all["server_password"] = crate::pair::secret().into(); }
    let temp = path.with_file_name("config.deckpanel.tmp");
    std::fs::write(&temp, all.to_string()).and_then(|_| std::fs::rename(&temp, &path)).map_err(fail)
}

/// Hazır sahneyi içeriğiyle kurar. O an açık olan sahne değişmez.
pub fn build_scene(name: &str) -> Result<(), String> {
    let kinds = request("GetInputKindList", json!({}))?;
    let kind = |base: &str| kinds["inputKinds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|k| k.starts_with(base)).max().map(String::from);
    let words = |t: &str| json!({ "text": t, "align": "center", "font": { "face": "Segoe UI", "size": 120, "style": "Bold", "flags": 1 } });
    let (base, input, settings) = match name {
        "Oyun" => ("game_capture", "Oyun yakalama", json!({ "capture_mode": "any_fullscreen" })),
        "Ekran" => ("monitor_capture", "Ekran yakalama", json!({})),
        "Başlangıç" => ("text_gdiplus", "Başlangıç yazısı", words("Yayın birazdan başlıyor")),
        _ => ("text_gdiplus", "Mola yazısı", words("Birazdan döneceğim")),
    };
    let size = request("GetVideoSettings", json!({}))?;
    let (w, h) = (size["baseWidth"].as_f64().unwrap_or(1920.0), size["baseHeight"].as_f64().unwrap_or(1080.0));
    request("CreateScene", json!({ "sceneName": name }))?;
    let Some(kind) = kind(base) else { return Ok(()) }; // bu OBS'te kaynak türü yoksa boş sahne kalır
    let made = request("CreateInput", json!({ "sceneName": name, "inputName": input, "inputKind": kind, "inputSettings": settings }))
        .or_else(|_| request("CreateSceneItem", json!({ "sceneName": name, "sourceName": input })))?; // aynı adlı kaynak zaten varsa o kullanılır
    if base == "monitor_capture" {
        // Seçilmezse OBS boş görüntü verir; ilk ekran seçilir.
        let list = request("GetInputPropertiesListPropertyItems", json!({ "inputName": input, "propertyName": "monitor_id" })).unwrap_or_default();
        if let Some(id) = list["propertyItems"].as_array().into_iter().flatten().map(|i| &i["itemValue"]).find(|v| v.as_str().is_some_and(|s| !s.is_empty() && s != "DUMMY")) {
            request("SetInputSettings", json!({ "inputName": input, "inputSettings": { "monitor_id": id } }))?;
        }
    }
    let place = if base == "text_gdiplus" { json!({ "positionX": w / 2.0, "positionY": h / 2.0, "alignment": 0 }) }
        else { json!({ "positionX": 0.0, "positionY": 0.0, "alignment": 5, "boundsType": "OBS_BOUNDS_SCALE_INNER", "boundsAlignment": 0, "boundsWidth": w, "boundsHeight": h }) };
    request("SetSceneItemTransform", json!({ "sceneName": name, "sceneItemId": made["sceneItemId"], "sceneItemTransform": place })).map(|_| ())
}

#[cfg(test)]
mod tests {
    #[test]
    fn auth_matches_protocol_example() {
        // obs-websocket protokol belgesindeki örnek
        assert_eq!(super::auth("supersecretpassword", "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=", "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY="),
            "1Ct943GAT+6YQUUX47Ia/ncufilbe6+oD6lY+5kaCu4=");
    }
}
