//! Pano geçmişi: son kopyalanan yazılar. Yalnızca masaüstündeki pano widget'ı açıkken tutulur, diske yazılmaz,
//! telefonlara gönderilmez. Parola yöneticilerinin "kaydetme" dediği içerik alınmaz.
use crate::Lock;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::Mutex;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};

const KEEP: usize = 12;
const MAX: usize = 20_000;
const TEXT: u32 = 13; // CF_UNICODETEXT
static LIST: Mutex<(u64, VecDeque<(u64, String)>)> = Mutex::new((0, VecDeque::new()));

fn add(text: String) {
    if text.trim().is_empty() || text.encode_utf16().count() > MAX { return; }
    let mut l = LIST.held();
    l.1.retain(|i| i.1 != text);
    l.0 += 1;
    let id = l.0;
    l.1.push_front((id, text));
    l.1.truncate(KEEP);
}

pub fn clear() { LIST.held().1.clear(); }

pub fn view() -> Value {
    json!({ "items": LIST.held().1.iter().map(|(id, t)| json!({ "id": id, "text": t.trim().chars().take(160).collect::<String>() })).collect::<Vec<_>>() })
}

unsafe fn number(format: u32) -> Option<u32> {
    let h = HGLOBAL(GetClipboardData(format).ok()?.0);
    if GlobalSize(h) < 4 { return None; }
    let p = GlobalLock(h) as *const u32;
    if p.is_null() { return None; }
    let v = p.read_unaligned();
    let _ = GlobalUnlock(h);
    Some(v)
}

unsafe fn secret() -> bool {
    let has = |name: PCWSTR| IsClipboardFormatAvailable(RegisterClipboardFormatW(name)).is_ok();
    has(w!("ExcludeClipboardContentFromMonitorProcessing")) || has(w!("Clipboard Viewer Ignore"))
        || has(w!("CanIncludeInClipboardHistory")) && number(RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"))) == Some(0)
}

unsafe fn read() -> Option<String> {
    if secret() { return None; }
    let h = HGLOBAL(GetClipboardData(TEXT).ok()?.0);
    let size = GlobalSize(h) / 2;
    let p = GlobalLock(h) as *const u16;
    if p.is_null() { return None; }
    let all = std::slice::from_raw_parts(p, size.min(MAX + 2));
    let text = String::from_utf16_lossy(&all[..all.iter().position(|c| *c == 0).unwrap_or(all.len())]);
    let _ = GlobalUnlock(h);
    Some(text)
}

unsafe fn open(window: Option<HWND>) -> bool {
    for i in 0..5 { // başka program o an kullanıyor olabilir
        if OpenClipboard(window).is_ok() { return true; }
        std::thread::sleep(std::time::Duration::from_millis(10 * (i + 1)));
    }
    false
}

/// WM_CLIPBOARDUPDATE gelince.
pub fn changed(window: HWND) {
    let text = unsafe { if !open(Some(window)) { return; } let t = read(); let _ = CloseClipboard(); t };
    if let Some(t) = text { add(t); }
}

/// Listedeki yazıyı yeniden panoya koyar.
pub fn copy(id: u64, window: Option<HWND>) -> Result<(), String> {
    let text = LIST.held().1.iter().find(|i| i.0 == id).map(|i| i.1.clone()).ok_or("Bu yazı artık listede yok")?;
    put(&text, window)
}

/// Yazıyı panoya koyar. Pencere yoksa pano sahibi olarak geçici, görünmez bir pencere kullanılır.
pub fn put(text: &str, window: Option<HWND>) -> Result<(), String> {
    if window.is_none() {
        unsafe {
            let own = CreateWindowExW(Default::default(), w!("STATIC"), PCWSTR::null(), Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).map_err(|e| e.message())?;
            let done = put(text, Some(own));
            let _ = DestroyWindow(own);
            return done;
        }
    }
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2).map_err(|e| e.message())?;
        let p = GlobalLock(h) as *mut u16;
        if p.is_null() { let _ = GlobalFree(Some(h)); return Err("Pano kullanılamıyor".into()); }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
        let _ = GlobalUnlock(h);
        if !open(window) { let _ = GlobalFree(Some(h)); return Err("Panoyu başka bir program kullanıyor, yeniden dene".into()); }
        let set = EmptyClipboard().and_then(|_| SetClipboardData(TEXT, Some(HANDLE(h.0))).map(|_| ()));
        let _ = CloseClipboard();
        if set.is_err() { let _ = GlobalFree(Some(h)); return Err("Panoya yazılamadı".into()); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_last_ones() {
        clear();
        for i in 0..15 { add(format!("yazı {i}")); }
        add("  ".into()); add("yazı 5".into()); add("x".repeat(MAX + 1));
        let v = view();
        let items = v["items"].as_array().unwrap();
        assert_eq!((items.len(), &items[0]["text"], &items[1]["text"]), (KEEP, &json!("yazı 5"), &json!("yazı 14")));
        clear();
        assert_eq!(view()["items"], json!([]));
        assert!(copy(1, None).is_err());
    }

    /// Kendi pencere istasyonunda çalışır; kullanıcının panosuna dokunmaz. Süreci değiştirdiği için tek başına:
    /// cargo test --release -- --ignored own_clipboard
    #[test]
    #[ignore]
    fn own_clipboard() {
        use windows::Win32::System::StationsAndDesktops::*;
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe fn put(window: HWND, text: &str, mark: Option<PCWSTR>) {
            let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
            let block = |bytes: &[u8]| { let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).unwrap(); let p = GlobalLock(h) as *mut u8; std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()); let _ = GlobalUnlock(h); HANDLE(h.0) };
            assert!(open(Some(window)));
            EmptyClipboard().unwrap();
            SetClipboardData(TEXT, Some(block(&wide.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<_>>()))).unwrap();
            if let Some(m) = mark { SetClipboardData(RegisterClipboardFormatW(m), Some(block(&[0; 4]))).unwrap(); }
            CloseClipboard().unwrap();
        }
        unsafe {
            let station = CreateWindowStationW(PCWSTR::null(), 0, 0x37F, None).unwrap();
            SetProcessWindowStation(station).unwrap();
            let desktop = CreateDesktopW(w!("deneme"), None, None, DESKTOP_CONTROL_FLAGS(0), 0x1FF, None).unwrap();
            SetThreadDesktop(desktop).unwrap();
            let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None).unwrap();
            AddClipboardFormatListener(window).unwrap();
            clear();
            let heard = || { let mut m = MSG::default(); let mut n = 0; while PeekMessageW(&mut m, Some(window), WM_CLIPBOARDUPDATE, WM_CLIPBOARDUPDATE, PM_REMOVE).as_bool() { n += 1; } n };
            put(window, "birinci ğüş", None);
            assert!(heard() > 0, "pano haberi gelmedi");
            changed(window);
            put(window, "ikinci", None); changed(window);
            for m in [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore"), w!("CanIncludeInClipboardHistory")] { put(window, "gizli", Some(m)); changed(window); }
            let v = view();
            assert_eq!(v["items"].as_array().unwrap().iter().map(|i| i["text"].as_str().unwrap()).collect::<Vec<_>>(), ["ikinci", "birinci ğüş"]);
            copy(v["items"][1]["id"].as_u64().unwrap(), Some(window)).unwrap();
            assert!(open(Some(window)));
            let back = read();
            let _ = CloseClipboard();
            assert_eq!(back.as_deref(), Some("birinci ğüş"));
        }
    }
}
