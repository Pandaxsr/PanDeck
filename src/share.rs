//! Programın kendi ekran paylaşma düğmesine basar (Micup'ta bunun kısayolu yok). Düğme, Windows'un erişilebilirlik arayüzüyle adından bulunur.
//! Yalnızca tuşa basılınca bakılır: sürekli bakmak programı yavaşlatır, bu yüzden tuş canlı durum göstermez.
use crate::front;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::core::{Interface, Result as Win, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static BUSY: AtomicBool = AtomicBool::new(false);

fn has(name: &str, words: &[&str]) -> bool { words.iter().any(|w| name.contains(w)) }

/// Aç/kapat düğmesinin adı: "Ekranınızı paylaşın", "Ekran paylaşımını bitir", "Share your screen".
fn is_share(name: &str) -> bool {
    let n = name.to_lowercase();
    n.chars().count() <= 80 && ((n.contains("ekran") && n.contains("payla")) || (n.contains("screen") && n.contains("shar")))
}

/// Paylaşım açıkken bazı düğmeler menü açar; oradaki bitirme satırı.
fn is_end(name: &str) -> bool {
    let n = name.to_lowercase();
    n.chars().count() <= 80 && has(&n, &["bitir", "durdur", "sonlandır", "end ", "stop "]) && has(&n, &["ekran", "payla", "yayın", "screen", "shar", "stream"])
}

struct Found { window: HWND, button: IUIAutomationElement, toggle: IUIAutomationTogglePattern, on: bool, direct: bool, enabled: bool }

unsafe fn all(ui: &IUIAutomation, window: HWND, what: UIA_PROPERTY_ID, value: VARIANT) -> Win<Vec<IUIAutomationElement>> {
    let list = ui.ElementFromHandle(window)?.FindAll(TreeScope_Descendants, &ui.CreatePropertyCondition(what, &value)?)?;
    Ok((0..list.Length()?).filter_map(|i| list.GetElement(i).ok()).collect())
}

unsafe fn find(ui: &IUIAutomation, windows: &[HWND]) -> Option<Found> {
    let mut found: Vec<Found> = Vec::new();
    for &window in windows {
        for button in all(ui, window, UIA_IsTogglePatternAvailablePropertyId, true.into()).unwrap_or_default() {
            if !button.CurrentName().is_ok_and(|n| is_share(&n.display().to_string())) { continue; }
            let Ok(toggle) = button.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) else { continue };
            let on = toggle.CurrentToggleState().is_ok_and(|s| s == ToggleState_On);
            let direct = button.CurrentClassName().is_ok_and(|c| c.display().to_string().contains("ControlBar"));
            let enabled = button.CurrentIsEnabled().is_ok_and(|b| b.as_bool());
            found.push(Found { window, button, toggle, on, direct, enabled });
        }
    }
    found.sort_by_key(|f| (!f.on, !f.enabled, !f.direct)); // açık olan, sonra paylaşımı menüsüz bitiren düğme
    found.into_iter().next()
}

unsafe extern "system" fn child(window: HWND, list: LPARAM) -> BOOL {
    (*(list.0 as *mut Vec<HWND>)).push(window);
    true.into()
}

/// Tarayıcı tabanlı programlar sayfadaki düğmeleri ancak iç pencerelerine sorulunca listelemeye başlar.
pub unsafe fn wake(ui: &IUIAutomation, windows: &[HWND]) {
    for &w in windows {
        let mut inner: Vec<HWND> = Vec::new();
        let _ = EnumChildWindows(Some(w), Some(child), LPARAM(&mut inner as *mut _ as isize));
        for c in std::iter::once(w).chain(inner) {
            let _ = ui.ElementFromHandle(c).and_then(|e| e.CurrentName());
            // Chromium ekran okuyucuyu bu iki soruyla tanır: 1 numaralı nesne ve iç pencerenin eski usul (MSAA) nesnesi.
            SendMessageTimeoutW(c, WM_GETOBJECT, WPARAM(0), LPARAM(1), SMTO_ABORTIFHUNG, 200, None);
            let mut object: *mut std::ffi::c_void = std::ptr::null_mut();
            if AccessibleObjectFromWindow(c, OBJID_CLIENT.0 as u32, &IAccessible::IID, &mut object).is_ok() && !object.is_null() {
                let object = IAccessible::from_raw(object);
                let _ = object.get_accName(&VARIANT::from(0i32));
                let _ = object.accChildCount();
            }
        }
    }
}

/// Paylaşılacak ekran programın penceresinde seçilir, bu yüzden pencere öne gelmeli.
unsafe fn bring(window: HWND) {
    if IsIconic(window).as_bool() { let _ = ShowWindow(window, SW_RESTORE); }
    // Windows pencereyi yalnızca son girdiyi gönderen programa öne aldırır; 0xE8 hiçbir işe atanmamış bir tuştur.
    let key = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: KEYEVENTF_KEYUP, ..Default::default() } } };
    SendInput(&[key], size_of::<INPUT>() as i32);
    let _ = SetForegroundWindow(window);
    std::thread::sleep(Duration::from_millis(200));
}

unsafe fn end_from_menu(ui: &IUIAutomation, windows: &[HWND]) -> Result<(), String> {
    let until = Instant::now() + Duration::from_millis(2500);
    while Instant::now() < until {
        std::thread::sleep(Duration::from_millis(150));
        if !find(ui, windows).is_some_and(|f| f.on) { return Ok(()); }
        for &w in windows {
            for item in all(ui, w, UIA_ControlTypePropertyId, UIA_MenuItemControlTypeId.0.into()).unwrap_or_default() {
                if !item.CurrentName().is_ok_and(|n| is_end(&n.display().to_string())) { continue; }
                if let Ok(p) = item.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) { return p.Invoke().map_err(|_| "paylaşım bitirilemedi".into()); }
            }
        }
    }
    Err("paylaşım bitirilemedi, programdan bitir".into())
}

unsafe fn work(list: &str) -> Result<(), String> {
    let name = front::title(list);
    let windows = front::windows_of(list);
    if windows.is_empty() { return Err(format!("{name} penceresi açık değil")); }
    let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(|e| { crate::log(&format!("Erişilebilirlik arayüzü açılamadı: {e}")); "düğme aranamadı" })?;
    // Program, düğmelerinin listesini ilk soruda hazırlamaya başlar; o yüzden birkaç kez bakılır.
    let dry = std::env::var_os("DECK_KEYS_DRY").is_some();
    let (start, mut front) = (Instant::now(), dry);
    let found = loop {
        if let Some(f) = find(&ui, &windows) { break f; }
        if start.elapsed() > Duration::from_millis(5500) {
            let seen: Vec<String> = windows.iter().map(|&w| match all(&ui, w, UIA_IsControlElementPropertyId, true.into()) { Ok(l) => l.len().to_string(), Err(e) => e.to_string() }).collect();
            crate::log(&format!("Paylaşım düğmesi bulunamadı, pencerelerdeki öğe sayısı: {}", seen.join(", ")));
            return Err(format!("{name} içinde paylaşım düğmesi yok, önce ses kanalına gir"));
        }
        // Küçültülmüş veya tamamen örtülü pencere içindeki düğmeleri listelemez.
        if !front && start.elapsed() > Duration::from_millis(700) { front = true; bring(windows[0]); }
        wake(&ui, &windows);
        std::thread::sleep(Duration::from_millis(200));
    };
    if dry {
        crate::log(&format!("Paylaşım düğmesi: \"{}\" açık={} etkin={} doğrudan={}", found.button.CurrentName().unwrap_or_default().display(), found.on, found.enabled, found.direct));
        return Ok(());
    }
    if !found.enabled { return Err("bu kanalda ekran paylaşamıyorsun".into()); }
    // Büyük düğme paylaşımı tek basışta bitirir; oyundan çıkmamak için o zaman pencere öne getirilmez.
    let quiet = found.on && found.direct;
    if !quiet { bring(found.window); }
    found.toggle.Toggle().map_err(|e| { crate::log(&format!("Düğmeye basılamadı: {e}")); "düğmeye basılamadı" })?;
    if found.on && !quiet { end_from_menu(&ui, &windows) } else { Ok(()) }
}

/// Yanıt vermeyen bir program paneli bekletmesin diye ayrı iş parçacığında çalışır.
pub fn press(list: &str) -> Result<(), String> {
    if BUSY.swap(true, Ordering::AcqRel) { return Err("önceki basış sürüyor".into()); }
    let (tx, rx) = mpsc::channel();
    let list = list.to_string();
    let started = std::thread::Builder::new().spawn(move || {
        let result = std::panic::catch_unwind(|| unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let r = work(&list);
            if com { CoUninitialize(); }
            r
        });
        BUSY.store(false, Ordering::Release);
        let _ = tx.send(result.unwrap_or_else(|_| Err("düğmeye basılamadı".into())));
    });
    if started.is_err() { BUSY.store(false, Ordering::Release); return Err("düğmeye basılamadı".into()); }
    rx.recv_timeout(Duration::from_secs(9)).unwrap_or_else(|_| Err("program yanıt vermedi".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for ok in ["Ekranınızı paylaşın", "Ekranını paylaş", "Ekran paylaşımını bitir", "Ekran paylaşımını yapılandır veya sonlandır", "Share your screen"] { assert!(is_share(ok), "{ok}"); }
        for no in ["Kamerayı aç", "3D oda", "Mikrofonun sesini aç", "Paylaş", "Tam ekran", ""] { assert!(!is_share(no), "{no}"); }
        for ok in ["Ekran paylaşımını bitir", "Yayını durdur", "End screen share", "Stop streaming"] { assert!(is_end(ok), "{ok}"); }
        for no in ["Yayını değiştir", "Bağlantıyı kes", "Send message", "Ekran paylaşımı ayarları"] { assert!(!is_end(no), "{no}"); }
        assert!(press("YokBoyle.exe").unwrap_err().contains("açık değil"));
    }
}
