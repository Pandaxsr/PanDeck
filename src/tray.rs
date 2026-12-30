//! Saatin yanındaki simge, menüsü ve Windows ile başlatma.
use crate::Lock;
use crate::{apps, desk, server::State, update};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("DeckPanelTray");
const NOTIFY: u32 = WM_APP + 1;
const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_NAME: PCWSTR = w!("DeckPanel");
const SHOW: usize = 1;
const PAUSE: usize = 2;
const AUTOSTART: usize = 3;
const FOLDER: usize = 4;
const FORGET: usize = 5;
const QUIT: usize = 6;
const MANAGE: usize = 7;
const UPDATE: usize = 8;
const UPDATES: usize = 9;
const EDIT: usize = 10;
const SEND: usize = 11;
const DESK: usize = 20;
const DESK_EDIT: usize = 21;
const DESK_RAISE: usize = 22;
const DESK_ITEM: usize = 30; // + desk::ITEMS sırası
const FOUND: u32 = WM_APP + 2; // yeni sürüm bulundu

struct Tray { state: Arc<State>, dir: PathBuf, icon: HICON, taskbar_created: u32 }
unsafe impl Send for Tray {}
unsafe impl Sync for Tray {}
static TRAY: OnceLock<Tray> = OnceLock::new();
static WINDOW: OnceLock<isize> = OnceLock::new();

/// Menüdeki Çıkış ile aynı.
pub fn quit() { if let Some(w) = WINDOW.get() { unsafe { let _ = PostMessageW(Some(HWND(*w as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)); } } }

pub fn alert(message: &str) {
    crate::log(message);
    unsafe { MessageBoxW(None, &HSTRING::from(message), w!("PanDeck"), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND); }
}

/// Aynı ayar klasörünü kullanan panellerin ortak adı.
fn name_of(dir: &Path) -> String { format!("DeckPanel-{}", &crate::config::sha(&dir.to_string_lossy().to_lowercase())[..16]) }

/// Aynı ayarlarla çalışan panel başka bir exe dosyasıysa kapanmasını ister; aynı dosyaysa dokunmaz.
pub fn close_other(dir: &Path) -> bool {
    let (name, own) = (name_of(dir), std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default());
    let mut last = None;
    unsafe {
        while let Ok(hwnd) = FindWindowExW(None, last, CLASS, None) {
            last = Some(hwnd);
            let mut buf = [0u16; 64];
            let n = GetWindowTextW(hwnd, &mut buf) as usize;
            let title = String::from_utf16_lossy(&buf[..n]);
            // 2.8 ve öncesinin penceresinde klasör bilgisi yoktu; onlar yalnızca asıl ayar klasöründe sayılır.
            if title != name && !(title == "DeckPanel" && std::env::var_os("DECK_DATA").is_none()) { continue; }
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if crate::front::path_of(pid).is_some_and(|p| p.to_lowercase() != own) { return PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok(); }
        }
    }
    false
}

pub fn single_instance(dir: &Path) -> Option<HANDLE> {
    let name = name_of(dir);
    unsafe {
        let handle = CreateMutexW(None, false, &HSTRING::from(name)).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS { let _ = CloseHandle(handle); None } else { Some(handle) }
    }
}

pub fn show_page(port: u16) -> Result<(), String> { apps::open(&format!("http://127.0.0.1:{port}/yerel")) }

/// Paneli bilgisayarda doğrudan düzenleme ekranıyla açar.
fn show_edit(port: u16) { let _ = apps::open(&format!("http://127.0.0.1:{port}/#duzenle")); }

/// Bilgisayardan cihazlara yazı ve dosya gönderme sayfası.
fn show_send(port: u16) { let _ = apps::open(&format!("http://127.0.0.1:{port}/gonder")); }

/// Cihaz listesi ve yedekler.
fn show_manage(port: u16) { let _ = apps::open(&format!("http://127.0.0.1:{port}/yonet")); }

fn exe() -> String { std::env::current_exe().map(|p| format!("\"{}\"", p.display())).unwrap_or_default() }

fn autostart() -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) };
    r.is_ok().then(|| String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]))
}

fn set_autostart(on: bool) {
    let r = unsafe {
        if on {
            let value: Vec<u16> = exe().encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, Some(value.as_ptr() as *const _), (value.len() * 2) as u32)
        } else { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME) }
    };
    if r.is_err() { alert("Windows ile başlatma ayarı değiştirilemedi."); }
}

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let t = TRAY.get().unwrap();
    let mut d = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: NOTIFY, hIcon: t.icon, ..Default::default() };
    let tip = if t.state.paused.load(Ordering::Relaxed) { "PanDeck (duraklatıldı)" } else { "PanDeck" };
    for (to, from) in d.szTip.iter_mut().zip(tip.encode_utf16()) { *to = from; }
    d
}

/// Saatin yanında bir kez beliren haber; tıklanınca Güncelle düğmesinin olduğu sayfa açılır.
fn tell_update(hwnd: HWND) {
    let Some(v) = update::available() else { return };
    balloon(hwnd, &format!("PanDeck {v} çıktı"), "Güncellemek için buraya tıkla.");
}

fn balloon(hwnd: HWND, title: &str, text: &str) {
    let mut d = icon_data(hwnd);
    d.uFlags |= NIF_INFO;
    d.dwInfoFlags = NIIF_INFO;
    let fill = |to: &mut [u16], from: &str| { let last = to.len() - 1; for (t, f) in to[..last].iter_mut().zip(from.encode_utf16()) { *t = f; } };
    fill(&mut d.szInfoTitle, title);
    fill(&mut d.szInfo, text);
    unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
}

unsafe fn menu(hwnd: HWND) {
    let t = TRAY.get().unwrap();
    let Ok(menu) = CreatePopupMenu() else { return };
    let paused = t.state.paused.load(Ordering::Relaxed);
    let check = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
    if let Some(v) = update::available() {
        let _ = AppendMenuW(menu, MF_STRING, UPDATE, &HSTRING::from(format!("PanDeck {v} sürümüne güncelle")));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    }
    let updates = t.state.deck().updates;
    let _ = AppendMenuW(menu, MF_STRING, SHOW, w!("Adres ve kod"));
    let _ = AppendMenuW(menu, MF_STRING, EDIT, w!("Tuşları düzenle"));
    let _ = AppendMenuW(menu, MF_STRING, SEND, w!("Telefona gönder"));
    let _ = AppendMenuW(menu, MF_STRING, MANAGE, w!("Cihazlar ve yedek"));
    if let Ok(sub) = CreatePopupMenu() {
        let on = desk::is_on();
        let _ = AppendMenuW(sub, MF_STRING | check(on), DESK, w!("Göster"));
        let _ = AppendMenuW(sub, MF_STRING, DESK_EDIT, w!("Yerleştir ve boyutlandır…"));
        let _ = AppendMenuW(sub, MF_STRING | if on { MF_ENABLED } else { MF_GRAYED }, DESK_RAISE, if on && !desk::has_key() { w!("Öne getir") } else { w!("Öne getir\tCtrl+Alt+W") });
        let _ = AppendMenuW(sub, MF_SEPARATOR, 0, PCWSTR::null());
        for (i, (id, name, _)) in desk::ITEMS.iter().enumerate() { let _ = AppendMenuW(sub, MF_STRING | check(desk::shows(id)), DESK_ITEM + i, &HSTRING::from(*name)); }
        let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, w!("Masaüstü widget'ları"));
    }
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING | check(paused), PAUSE, w!("Duraklat"));
    let _ = AppendMenuW(menu, MF_STRING | check(autostart().is_some()), AUTOSTART, w!("Windows ile başlat"));
    let _ = AppendMenuW(menu, MF_STRING | check(updates), UPDATES, w!("Yeni sürümü haber ver"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, FOLDER, w!("Ayar klasörünü aç"));
    let _ = AppendMenuW(menu, MF_STRING, FORGET, w!("Bütün cihazları sil…"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, QUIT, w!("Çıkış"));
    let _ = SetMenuDefaultItem(menu, SHOW as u32, 0);
    let mut p = POINT::default();
    let _ = GetCursorPos(&mut p);
    let _ = SetForegroundWindow(hwnd); // yoksa menü dışarı tıklayınca kapanmaz
    let chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, None, hwnd, None).0 as usize;
    let _ = DestroyMenu(menu);
    match chosen {
        SHOW => { let _ = show_page(t.state.port); }
        EDIT => show_edit(t.state.port),
        SEND => show_send(t.state.port),
        MANAGE => show_manage(t.state.port),
        UPDATE => show_manage(t.state.port),
        UPDATES => { let saved = t.state.store.held().save_updates(!updates); if let Err(e) = saved { alert(&e); } }
        PAUSE => {
            t.state.paused.store(!paused, Ordering::Relaxed);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &icon_data(hwnd));
        }
        AUTOSTART => set_autostart(autostart().is_none()),
        FOLDER => { let _ = apps::open(&t.dir.to_string_lossy()); }
        FORGET => {
            let sure = MessageBoxW(Some(hwnd), w!("Bütün cihazların eşleşmesi silinsin mi? Yeniden bağlanmak için kod girmeleri gerekir."), w!("PanDeck"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2);
            if sure == IDYES { t.state.pairing.held().forget_all(); crate::outbox::clear(); }
        }
        QUIT => { let _ = DestroyWindow(hwnd); }
        n => desk_command(n),
    }
}

fn desk_command(n: usize) {
    match n {
        DESK => desk::turn(!desk::is_on()),
        DESK_EDIT => desk::edit(),
        DESK_RAISE => desk::raise(),
        n if n >= DESK_ITEM && n < DESK_ITEM + desk::ITEMS.len() => desk::toggle(desk::ITEMS[n - DESK_ITEM].0),
        _ => {}
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        NOTIFY => {
            match lp.0 as u32 {
                WM_LBUTTONUP => { let _ = show_page(TRAY.get().unwrap().state.port); }
                WM_RBUTTONUP => menu(hwnd),
                NIN_BALLOONUSERCLICK => show_manage(TRAY.get().unwrap().state.port),
                _ => {}
            }
            LRESULT(0)
        }
        FOUND => { tell_update(hwnd); LRESULT(0) }
        WM_COMMAND => { desk_command(wp.0); LRESULT(0) }
        WM_DESTROY => {
            let _ = Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd));
            PostQuitMessage(0);
            LRESULT(0)
        }
        m if TRAY.get().is_some_and(|t| t.taskbar_created == m) => {
            let _ = Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd)); // Gezgin yeniden başladı
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn run(state: Arc<State>, dir: PathBuf) -> Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        desk::init(&dir, state.port, state.desk.clone());
        // Exe taşındıysa otomatik başlatma yeni yeri göstersin.
        if std::env::var_os("DECK_DATA").is_none() && autostart().is_some_and(|v| v != exe()) { set_autostart(true); }
        let icon = CreateIconFromResourceEx(include_bytes!("../web/tray.png"), true, 0x30000, 32, 32, LR_DEFAULTCOLOR).map_err(|e| e.to_string())?;
        let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
        let title = HSTRING::from(name_of(&dir));
        let _ = TRAY.set(Tray { state, dir, icon, taskbar_created });
        let instance: HINSTANCE = GetModuleHandleW(None).map_err(|e| e.to_string())?.into();
        let class = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: instance, lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), class.lpszClassName, &title, WINDOW_STYLE(0), 0, 0, 0, 0, None, None, Some(instance), None).map_err(|e| e.to_string())?;
        if !Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd)).as_bool() { crate::log("Simge eklenemedi; Gezgin açılınca yeniden denenecek."); }
        let _ = WINDOW.set(hwnd.0 as isize);
        match update::result() {
            Some(true) => balloon(hwnd, "PanDeck güncellendi", concat!("Artık ", env!("CARGO_PKG_VERSION"), " sürümü çalışıyor.")),
            Some(false) => balloon(hwnd, "Güncelleme yapılamadı", "Yeni sürüm açılmadı, eski sürüm geri getirildi."),
            None => {}
        }
        let (window, state) = (hwnd.0 as isize, TRAY.get().unwrap().state.clone());
        update::watch(move || state.deck().updates, move || { let _ = PostMessageW(Some(HWND(window as *mut _)), FOUND, WPARAM(0), LPARAM(0)); });
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    crate::log("Kapatıldı.");
    Ok(())
}
