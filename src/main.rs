#![cfg_attr(not(test), windows_subsystem = "windows")]
//! PanDeck: iPad veya iPhone'u bilgisayar için tuş paneline çevirir.
mod apps;
mod clip;
mod config;
mod desk;
mod front;
mod http;
mod jog;
mod keys;
mod layout;
mod look;
mod mic;
mod mixer;
mod mouse;
mod note;
mod obs;
mod outbox;
mod output;
mod pages;
mod pair;
mod pc;
mod power;
mod receive;
mod server;
mod setup;
mod share;
mod shelf;
mod song;
mod steps;
mod todo;
mod tray;
mod update;
mod weather;
mod webview;
mod voice;
mod widget;

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// Bir istek beklenmedik şekilde yarıda kalsa bile kilitler kullanılabilir kalır; panel yeniden başlatma istemez.
pub trait Lock<T> { fn held(&self) -> MutexGuard<'_, T>; }
impl<T> Lock<T> for Mutex<T> { fn held(&self) -> MutexGuard<'_, T> { self.lock().unwrap_or_else(|e| e.into_inner()) } }

static LOG: OnceLock<Mutex<(std::fs::File, usize)>> = OnceLock::new();
const LOG_LIMIT: usize = 1 << 20; // sürekli yinelenen bir hata diski doldurmasın

pub fn log(message: &str) {
    if let Some(file) = LOG.get() {
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let (file, size) = &mut *file.held();
        if *size > LOG_LIMIT { return; }
        *size += message.len() + 10;
        let _ = writeln!(file, "{:02}:{:02}:{:02} {message}{}", t.wHour, t.wMinute, t.wSecond, if *size > LOG_LIMIT { "\nKayıt sınırı doldu; yeniden açılınca sıfırlanır." } else { "" });
    }
}

fn data_dir() -> PathBuf {
    std::env::var_os("DECK_DATA").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("DeckPanel")) // eski adı; değişirse kayıtlı tuşlar ve cihazlar bulunamaz
}

fn start() -> Result<(), String> {
    let dir = data_dir();
    if update::command(&dir) { return Ok(()); }
    std::fs::create_dir_all(&dir).map_err(|e| format!("Ayar klasörü açılamadı: {e}"))?;
    apps::init_com();

    // İkinci kez açılırsa çalışan panelin bilgi sayfasını gösterir. Açılan başka bir exe ise (yeni sürüm) çalışanın yerine geçer.
    let mut only = tray::single_instance(&dir);
    let replaced = only.is_none() && tray::close_other(&dir);
    for _ in 0..40 {
        if only.is_some() || !replaced { break; }
        std::thread::sleep(std::time::Duration::from_millis(200));
        only = tray::single_instance(&dir);
    }
    let Some(_only) = only else {
        let port = std::fs::read_to_string(dir.join("port.txt")).ok().and_then(|p| p.trim().parse().ok()).unwrap_or(8787);
        return tray::show_page(port);
    };
    if let Ok(f) = std::fs::File::create(dir.join("deckpanel.log")) { let _ = LOG.set(Mutex::new((f, 0))); }
    std::panic::set_hook(Box::new(|p| log(&format!("Beklenmeyen hata: {p}"))));
    log(concat!("PanDeck ", env!("CARGO_PKG_VERSION")));
    if replaced { log("Çalışan diğer sürüm kapatıldı."); }
    match update::result() { Some(true) => log("Güncelleme tamamlandı."), Some(false) => log("Yeni sürüm açılamadı, eski sürüm geri getirildi."), None => {} }

    apps::refresh();
    let store = config::Store::open(&dir).map_err(|e| format!("config.json okunamadı:\n{e}\n\nDosya: {}", dir.join("config.json").display()))?;
    let port = store.deck.port;
    let http = server::listen(port).map_err(|e| {
        log(&format!("Port {port} açılamadı: {e}"));
        format!("{port} numaralı port kullanımda.\n\nBu portu kullanan programı kapatıp PanDeck'i yeniden aç ya da ayar klasöründeki config.json dosyasında \"port\" değerini değiştir.")
    })?;
    let _ = std::fs::write(dir.join("port.txt"), port.to_string());
    let pairing = pair::Pairing::load(dir.join("devices.json"));
    let first = pairing.count() == 0;
    let state = Arc::new(server::State::new(store, pairing));
    server::serve(http, state.clone());
    log(&format!("Port {port} dinleniyor."));
    receive::init();
    if (first || replaced) && std::env::var_os("DECK_QUIET").is_none() { let _ = tray::show_page(port); }
    let end = tray::run(state, dir);
    outbox::clear();
    end
}

fn main() {
    if let Err(message) = start() {
        tray::alert(&message);
    }
}
