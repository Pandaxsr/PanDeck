//! Masaüstündeki widget'lar. Bütün ekranları kaplayan tek bir saydam pencere vardır; yalnızca widget'ların olduğu yerler
//! görünür ve tıklanır. Pencereler arkada kalır, kısayolla öne gelir. Kapalıyken ne pencere ne tarayıcı çalışır.
use crate::{clip, webview, Lock};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows::Win32::System::DataExchange::{AddClipboardFormatListener, RemoveClipboardFormatListener};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// (kimlik, menüdeki ad, ilk açılışta görünsün mü)
pub const ITEMS: &[(&str, &str, bool)] = &[("saat", "Saat", true), ("hava", "Hava durumu", true), ("muzik", "Çalan şarkı", true), ("sistem", "Bilgisayar özeti", true),
    ("obs", "OBS durumu", true), ("not", "Hızlı not", true), ("liste", "Yapılacaklar", true), ("pano", "Pano geçmişi", false),
    ("gun", "Geri sayım", false), ("dosya", "Son dosyalar", false), ("baslat", "Hızlı başlat", false), ("ses", "Ses ayarı", false)];
const CLASS: PCWSTR = w!("PanDeckMasaustu");
const APPLY: u32 = WM_APP + 50; // ayar, bölge veya kip değişti
const QUIT: u32 = WM_APP + 51;
const RAISE: u32 = WM_APP + 52;
const KEY: i32 = 1;
const TICK: usize = 1;

type Rects = Vec<[f64; 4]>;
struct Shared { path: PathBuf, on: bool, city: String, items: Map<String, Value>, editing: bool, region: Rects, origin: (i32, i32), scale: f64, screens: Rects, main: (f64, f64), key: bool }
static SHARED: Mutex<Option<Shared>> = Mutex::new(None);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static START: OnceLock<(u16, String, PathBuf)> = OnceLock::new(); // port, sayfanın anahtarı, tarayıcının klasörü
static RUNNING: Mutex<()> = Mutex::new(()); // aynı anda tek pencere

fn shared<T>(f: impl FnOnce(&mut Shared) -> T) -> Option<T> { SHARED.held().as_mut().map(f) }
pub fn window() -> Option<HWND> { Some(WINDOW.load(Ordering::SeqCst)).filter(|w| *w != 0).map(|w| HWND(w as *mut _)) }
fn post(message: u32) { if let Some(w) = window() { unsafe { let _ = PostMessageW(Some(w), message, WPARAM(0), LPARAM(0)); } } }

/// Kayıttaki widget: açık mı, konumu (asıl ekranın köşesine göre) ve boyutu. Bozuk değerler atılır.
fn clean(v: &Value, shown: bool) -> Value {
    let n = |k: &str, lo: f64, hi: f64| v[k].as_f64().filter(|n| n.is_finite()).map(|n| n.clamp(lo, hi).round());
    json!({ "on": v["on"].as_bool().unwrap_or(shown), "x": n("x", -20000.0, 20000.0), "y": n("y", -20000.0, 20000.0), "w": n("w", 180.0, 1000.0), "h": n("h", 96.0, 1000.0) })
}

fn save(s: &Shared) {
    let text = serde_json::to_string_pretty(&json!({ "on": s.on, "city": s.city, "items": s.items })).unwrap_or_default();
    let tmp = s.path.with_extension("tmp");
    if let Err(e) = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, &s.path)) { crate::log(&format!("Masaüstü ayarı kaydedilemedi: {e}")); }
}

pub fn init(dir: &std::path::Path, port: u16, secret: String) {
    crate::shelf::init(dir);
    let path = dir.join("masaustu.json");
    let raw: Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
    let items = ITEMS.iter().map(|(id, _, shown)| (id.to_string(), clean(&raw["items"][*id], *shown))).collect();
    let on = raw["on"] == true;
    let city = raw["city"].as_str().filter(|c| crate::widget::place(c).is_some()).unwrap_or("").to_string();
    *SHARED.held() = Some(Shared { path, on, city, items, editing: false, region: vec![], origin: (0, 0), scale: 1.0, screens: vec![], main: (0.0, 0.0), key: false });
    let _ = START.set((port, secret, dir.join("masaustu-tarayici")));
    if on { launch(); }
}

pub fn is_on() -> bool { shared(|s| s.on).unwrap_or(false) }
pub fn shows(id: &str) -> bool { shared(|s| s.items[id]["on"] == true).unwrap_or(false) }
/// Masaüstünde seçilen şehir; boşsa paneldeki hava widget'ınınki gösterilir.
pub fn city() -> String { shared(|s| s.city.clone()).unwrap_or_default() }
pub fn has_key() -> bool { shared(|s| s.key).unwrap_or(false) }

pub fn turn(on: bool) {
    shared(|s| { s.on = on; s.editing = false; save(s); });
    if on { launch() } else { post(QUIT) }
}
pub fn toggle(id: &str) {
    let on = !shows(id);
    shared(|s| { if let Some(i) = s.items.get_mut(id) { i["on"] = on.into(); } save(s); });
    if on && !is_on() { turn(true) } else { post(APPLY) }
}
pub fn edit() {
    if !is_on() { turn(true); }
    shared(|s| s.editing = true);
    post(APPLY);
}
/// Tema, şehir veya tuşlar değişti.
pub fn refresh() { post(APPLY) }
pub fn raise() { post(RAISE) }

/// Sayfanın çizeceği her şey.
pub fn view() -> Value {
    shared(|s| json!({ "items": s.items, "names": ITEMS.iter().map(|i| (i.0.to_string(), i.1.into())).collect::<Map<_, _>>(), "editing": s.editing, "screens": s.screens, "main": [s.main.0, s.main.1], "key": s.key })).unwrap_or(Value::Null)
}

/// Sayfadan gelen değişiklik: widget'ların görünen yerleri, konumları veya düzenlemenin bitmesi.
pub fn change(input: &Value) -> Result<(), String> {
    let mut quiet = false;
    let city = input["city"].as_str().map(|c| if c.len() <= 200 && crate::widget::place(c).is_some() { Ok(c.to_string()) } else { Err("Şehir geçersiz") }).transpose()?;
    shared(|s| {
        if let Some(list) = input["region"].as_array() {
            s.region = list.iter().take(20).filter_map(|r| { let v: Vec<f64> = r.as_array()?.iter().filter_map(Value::as_f64).filter(|n| n.is_finite()).collect(); v.try_into().ok() }).collect();
            quiet = true;
        }
        if let Some(c) = city { s.city = c; save(s); }
        if let Some(items) = input["items"].as_object() {
            for (id, _, shown) in ITEMS { if let Some(v) = items.get(*id) { s.items[*id] = clean(v, *shown); } }
            save(s);
        }
        if input["done"] == true { s.editing = false; }
    }).ok_or("Masaüstü widget'ları hazır değil")?;
    if let Some(w) = window() { unsafe { let _ = PostMessageW(Some(w), APPLY, WPARAM(quiet as usize), LPARAM(0)); } }
    Ok(())
}

// ---------- Pencere ----------
#[derive(Default)]
struct Ui { ready: bool, shown: bool, raised: Option<isize>, over: bool, editing: bool, clip: bool, crashes: u32, fell: Option<std::time::Instant> }
thread_local! { static UI: std::cell::RefCell<Ui> = std::cell::RefCell::new(Ui::default()); }
fn ui<T>(f: impl FnOnce(&mut Ui) -> T) -> T { UI.with_borrow_mut(f) }

unsafe extern "system" fn monitor(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if GetMonitorInfoW(m, &mut i).as_bool() {
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        (*(out.0 as *mut Vec<(RECT, bool, u32)>)).push((i.rcWork, i.dwFlags & MONITORINFOF_PRIMARY != 0, x));
    }
    true.into()
}

/// Pencereyi bütün ekranların çalışma alanına yayar; ölçek asıl ekranınkidir.
unsafe fn place(hwnd: HWND) {
    let mut all: Vec<(RECT, bool, u32)> = vec![];
    let _ = EnumDisplayMonitors(None, None, Some(monitor), LPARAM(&mut all as *mut _ as isize));
    let Some(main) = all.iter().find(|m| m.1).or(all.first()).copied() else { return };
    let (l, t) = (all.iter().map(|m| m.0.left).min().unwrap_or(0), all.iter().map(|m| m.0.top).min().unwrap_or(0));
    let (r, b) = (all.iter().map(|m| m.0.right).max().unwrap_or(0), all.iter().map(|m| m.0.bottom).max().unwrap_or(0));
    let scale = main.2.max(48) as f64 / 96.0;
    shared(|s| {
        s.origin = (l, t); s.scale = scale;
        s.main = ((main.0.left - l) as f64 / scale, (main.0.top - t) as f64 / scale);
        s.screens = all.iter().map(|m| [(m.0.left - l) as f64 / scale, (m.0.top - t) as f64 / scale, (m.0.right - m.0.left) as f64 / scale, (m.0.bottom - m.0.top) as f64 / scale]).collect();
    });
    let _ = SetWindowPos(hwnd, None, l, t, r - l, b - t, SWP_NOACTIVATE | SWP_NOZORDER);
    webview::size(r - l, b - t, scale);
}

/// Widget'ların dışı pencereye ait değildir: görünmez, tıklama masaüstüne gider.
unsafe fn region(hwnd: HWND) {
    let (editing, rects, scale) = shared(|s| (s.editing, s.region.clone(), s.scale)).unwrap_or_default();
    if editing { let _ = SetWindowRgn(hwnd, None, true); return; }
    let all = CreateRectRgn(0, 0, 0, 0);
    for [x, y, w, h] in rects {
        let one = CreateRectRgn((x * scale).floor() as i32, (y * scale).floor() as i32, ((x + w) * scale).ceil() as i32, ((y + h) * scale).ceil() as i32);
        let _ = CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
        let _ = DeleteObject(one.into());
    }
    if SetWindowRgn(hwnd, Some(all), true) == 0 { let _ = DeleteObject(all.into()); }
}

unsafe fn class_of(w: HWND) -> String { let mut b = [0u16; 64]; let n = GetClassNameW(w, &mut b) as usize; String::from_utf16_lossy(&b[..n]) }
unsafe fn is_desktop(w: HWND) -> bool { matches!(class_of(w).as_str(), "WorkerW" | "Progman") }

/// "Masaüstünü göster" (Win+D) masaüstünü bütün pencerelerin önüne alır; o sırada widget'lar da öne geçmeli.
unsafe fn buried(hwnd: HWND) -> bool { desktop_above(hwnd).is_some() }
unsafe fn desktop_above(hwnd: HWND) -> Option<HWND> {
    let mut w = hwnd;
    for _ in 0..2000 {
        match GetWindow(w, GW_HWNDPREV) {
            Ok(p) if !p.is_invalid() => { if IsWindowVisible(p).as_bool() && is_desktop(p) && FindWindowExW(Some(p), None, w!("SHELLDLL_DefView"), None).is_ok() { return Some(p); } w = p; }
            _ => return None,
        }
    }
    None
}

/// Öndeki pencere bütün widget'ları örtüyor mu? Örtüyorsa çizim ve ölçüm durur.
unsafe fn covered(front: HWND) -> bool {
    if GetWindowLongW(front, GWL_EXSTYLE) as u32 & WS_EX_LAYERED.0 != 0 || is_desktop(front) || crate::front::program().is_some_and(|p| crate::front::listed("SnippingTool.exe|ScreenClippingHost.exe", &p)) { return false; }
    let mut f = RECT::default();
    if DwmGetWindowAttribute(front, DWMWA_EXTENDED_FRAME_BOUNDS, &mut f as *mut _ as *mut _, size_of::<RECT>() as u32).is_err() { return false; }
    shared(|s| !s.region.is_empty() && s.region.iter().all(|[x, y, w, h]| {
        let (l, t) = (s.origin.0 as f64 + x * s.scale, s.origin.1 as f64 + y * s.scale);
        l >= f.left as f64 && t >= f.top as f64 && l + w * s.scale <= f.right as f64 + 1.0 && t + h * s.scale <= f.bottom as f64 + 1.0
    })).unwrap_or(false)
}

unsafe fn order(hwnd: HWND, top: bool) {
    let _ = SetWindowPos(hwnd, Some(if top { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    // Masaüstü gösterilirken Windows en üste alınan pencereyi yine masaüstünün altında bırakabiliyor;
    // o zaman masaüstünün üstündeki pencerelerden (görev çubuğu) birinin hemen arkasına konur.
    let mut above = if top { desktop_above(hwnd) } else { None };
    for _ in 0..50 {
        above = above.and_then(|w| GetWindow(w, GW_HWNDPREV).ok()).filter(|w| !w.is_invalid());
        let Some(w) = above else { break };
        if GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 { continue; }
        if SetWindowPos(hwnd, Some(w), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE).is_ok() && !buried(hwnd) { break; }
    }
    if !top { let _ = SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
}

unsafe fn tick(hwnd: HWND) {
    let front = GetForegroundWindow();
    let own = front == hwnd;
    let (editing, raised, over) = ui(|u| (u.editing, u.raised, u.over));
    if editing { return; }
    if let Some(was) = raised {
        // Kısayolla öne gelen widget'lar başka bir pencereye geçilince geri döner.
        if !own && !front.is_invalid() && front.0 as isize != was && !is_desktop(front) { ui(|u| u.raised = None); order(hwnd, false); }
        return;
    }
    if over {
        if !front.is_invalid() && !own && !is_desktop(front) { ui(|u| u.over = false); order(hwnd, false); } else if buried(hwnd) { order(hwnd, true); }
    } else if buried(hwnd) { ui(|u| u.over = true); order(hwnd, true); }
    let show = own || ui(|u| u.over) || front.is_invalid() || !covered(front);
    if ui(|u| std::mem::replace(&mut u.shown, show)) != show { webview::visible(show); }
}

unsafe fn apply(hwnd: HWND, quiet: bool) {
    region(hwnd);
    let editing = shared(|s| s.editing).unwrap_or(false);
    let before = ui(|u| { if !u.ready { return None; } Some(std::mem::replace(&mut u.editing, editing)) });
    if before.is_some_and(|b| b != editing) {
        ui(|u| { u.raised = None; u.over = false; u.shown = true; });
        webview::visible(true);
        order(hwnd, editing);
        if editing { let _ = SetForegroundWindow(hwnd); webview::focus(); }
    }
    // Pano yalnızca widget'ı açıkken izlenir; kapanınca geçmiş silinir.
    let clip = shows("pano");
    if ui(|u| std::mem::replace(&mut u.clip, clip)) != clip {
        if clip { let _ = AddClipboardFormatListener(hwnd); } else { let _ = RemoveClipboardFormatListener(hwnd); clip::clear(); }
    }
    if !quiet { webview::run("window.DeckMasa && DeckMasa.refresh()"); }
}

fn begin(hwnd: HWND) {
    let Some((_, _, data)) = START.get() else { return };
    if let Err(e) = webview::start(hwnd, data) { stop(hwnd, &e); }
}

fn stop(hwnd: HWND, why: &str) {
    shared(|s| { s.on = false; save(s); });
    unsafe { let _ = DestroyWindow(hwnd); }
    crate::tray::alert(&format!("Masaüstü widget'ları açılamadı.\n\n{why}"));
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_WINDOWPOSCHANGING => {
            // Tıklanınca öne gelmesin: düzenleme ve kısayol dışında hep en arkada durur.
            let p = &mut *(lp.0 as *mut WINDOWPOS);
            if !p.flags.contains(SWP_NOZORDER) && p.hwndInsertAfter != HWND_NOTOPMOST && UI.with(|u| u.try_borrow().is_ok_and(|u| !u.editing && !u.over && u.raised.is_none())) { p.hwndInsertAfter = HWND_BOTTOM; }
            return LRESULT(0);
        }
        webview::READY => {
            place(hwnd);
            ui(|u| { u.ready = true; u.shown = true; });
            if let Some((port, secret, _)) = START.get() {
                let home = format!("http://127.0.0.1:{port}");
                webview::open(&format!("{home}/masaustu"), &format!("if(location.origin==='{home}')window.DeckDesk='{secret}'"));
            }
            apply(hwnd, true);
        }
        webview::FAILED => {
            crate::log(&format!("Masaüstü tarayıcısı durdu: {:#010x}", wp.0));
            webview::close();
            if ui(|u| { u.ready = false; u.editing = false; if u.fell.replace(std::time::Instant::now()).is_some_and(|t| t.elapsed().as_secs() > 600) { u.crashes = 0; } u.crashes += 1; u.crashes }) > 3 { stop(hwnd, "Tarayıcı motoru üst üste durdu. Bilgisayarı yeniden başlatıp dene."); } else { begin(hwnd); }
        }
        APPLY => apply(hwnd, wp.0 != 0),
        RAISE => {
            if ui(|u| !u.ready || u.editing) { return LRESULT(0); }
            if ui(|u| u.raised.take()).is_some() { order(hwnd, false); }
            else { let front = GetForegroundWindow(); ui(|u| { u.raised = Some(front.0 as isize); u.over = false; u.shown = true; }); webview::visible(true); order(hwnd, true); }
        }
        WM_HOTKEY if wp.0 as i32 == KEY => { let _ = PostMessageW(Some(hwnd), RAISE, WPARAM(0), LPARAM(0)); }
        WM_CLIPBOARDUPDATE => if ui(|u| u.clip) { clip::changed(hwnd); },
        WM_TIMER => tick(hwnd),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => { place(hwnd); webview::run("window.DeckMasa && DeckMasa.refresh()"); }
        WM_SETFOCUS => webview::focus(),
        QUIT => { let _ = DestroyWindow(hwnd); }
        WM_ERASEBKGND => return LRESULT(1),
        WM_DESTROY => {
            WINDOW.store(0, Ordering::SeqCst);
            webview::close();
            clip::clear();
            let _ = UnregisterHotKey(Some(hwnd), KEY);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

fn launch() {
    if window().is_some() { return post(APPLY); }
    std::thread::spawn(|| unsafe {
        let _one = RUNNING.held(); // kapanmakta olan önceki pencereyi bekler
        if !is_on() || window().is_some() { return; }
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        ui(|u| *u = Ui::default());
        let instance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: instance, lpszClassName: CLASS, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() });
        match CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP, CLASS, w!("PanDeck widget"), WS_POPUP | WS_CLIPCHILDREN, 0, 0, 100, 100, None, None, Some(instance), None) {
            Ok(hwnd) => {
                WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
                let _ = SetPropW(hwnd, w!("NonRudeHWND"), Some(HANDLE(1 as *mut _))); // görev çubuğu bunu tam ekran program sanmasın
                // Saydam yerlerde arkadaki masaüstü görünsün.
                let none = CreateRectRgn(0, 0, -1, -1);
                let _ = DwmEnableBlurBehindWindow(hwnd, &DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: true.into(), hRgnBlur: none, fTransitionOnMaximized: false.into() });
                let _ = DeleteObject(none.into());
                shared(|s| s.region.clear());
                place(hwnd);
                region(hwnd);
                order(hwnd, false);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let key = std::env::var_os("DECK_QUIET").is_none() && RegisterHotKey(Some(hwnd), KEY, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'W' as u32).is_ok();
                shared(|s| s.key = key);
                SetTimer(Some(hwnd), TICK, 400, None);
                begin(hwnd);
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
            }
            Err(e) => crate::log(&format!("Masaüstü penceresi açılamadı: {}", e.message())),
        }
        CoUninitialize();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleans_saved_places() {
        assert_eq!(clean(&Value::Null, true), json!({ "on": true, "x": null, "y": null, "w": null, "h": null }));
        assert_eq!(clean(&json!({ "on": false, "x": 1e9, "y": -5.4, "w": 10, "h": "a" }), true), json!({ "on": false, "x": 20000.0, "y": -5.0, "w": 180.0, "h": null }));
    }
}
