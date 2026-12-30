//! Ekran düzeni: tek tuşla programların pencerelerini kendi ekranına ve yerine dizer, kapalı olanı açar.
//! Pencere başlıkları okunmaz; cihaz dosya yolu gönderemez, yalnızca Başlat menüsündeki bir uygulamanın adını verebilir.
use crate::{apps, front, Lock};
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const MAX: usize = 10;
/// Açılan programın penceresi en çok bu kadar beklenir.
const PATIENCE: Duration = Duration::from_secs(25);
const HIDDEN: &str = "ApplicationFrameHost.exe|TextInputHost.exe|DeckPanel.exe|PanDeck.exe|ShellExperienceHost.exe|SearchHost.exe|StartMenuExperienceHost.exe";

/// Bir pencerenin yeri: ekran numarası (1 asıl ekran) ve o ekranın yüzdesi olarak sol, üst, en, boy.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot { pub program: String, pub screen: usize, pub at: [i32; 4], pub app: String }

/// "brave.exe>1>0,0,50,100>Brave|Micup.exe>2>0,0,100,100>Micup"
pub fn parse(text: &str) -> Option<Vec<Spot>> {
    let spots: Option<Vec<Spot>> = text.split('|').map(|s| {
        let p: Vec<&str> = s.split('>').collect();
        let [program, screen, at, app] = p[..] else { return None };
        let n: Vec<i32> = at.split(',').map(|v| v.parse().ok()).collect::<Option<_>>()?;
        let at: [i32; 4] = n.try_into().ok()?;
        let fits = at.iter().all(|v| (0..=100).contains(v)) && at[2] >= 5 && at[3] >= 5 && at[0] + at[2] <= 100 && at[1] + at[3] <= 100;
        let screen: usize = screen.parse().ok().filter(|n| (1..=9).contains(n))?;
        (fits && front::valid(program) && app.chars().count() <= 80 && !app.chars().any(char::is_control)).then(|| Spot { program: program.into(), screen, at, app: app.into() })
    }).collect();
    spots.filter(|s| s.len() <= MAX)
}

fn write(spots: &[Spot]) -> String {
    spots.iter().map(|s| format!("{}>{}>{},{},{},{}>{}", s.program, s.screen, s.at[0], s.at[1], s.at[2], s.at[3], s.app)).collect::<Vec<_>>().join("|")
}

fn name(s: &Spot) -> &str { if s.app.is_empty() { front::title(&s.program) } else { &s.app } }

// ---------- Ekranlar ----------
unsafe extern "system" fn monitor(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if GetMonitorInfoW(m, &mut i).as_bool() { (*(out.0 as *mut Vec<(RECT, bool)>)).push((i.rcWork, i.dwFlags & MONITORINFOF_PRIMARY != 0)); }
    true.into()
}

/// Çalışma alanları; önce asıl ekran, sonra soldan sağa.
fn screens() -> Vec<RECT> {
    let mut all: Vec<(RECT, bool)> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(monitor), LPARAM(&mut all as *mut _ as isize)); }
    all.sort_by_key(|(r, main)| (!main, r.left, r.top));
    all.into_iter().map(|m| m.0).collect()
}

fn area(screen: &RECT, at: [i32; 4]) -> RECT {
    let x = |p: i32| screen.left + (screen.right - screen.left) * p / 100;
    let y = |p: i32| screen.top + (screen.bottom - screen.top) * p / 100;
    RECT { left: x(at[0]), top: y(at[1]), right: x(at[0] + at[2]), bottom: y(at[1] + at[3]) }
}

/// Pencerenin ekrandaki yüzdesi; yarım ve üçte bir gibi yerlere yakınsa tam oraya oturur.
fn percent(screen: &RECT, r: &RECT) -> [i32; 4] {
    let snap = |v: i32, from: i32, to: i32| {
        let p = (((v - from) as f64 * 100.0 / (to - from).max(1) as f64).round() as i32).clamp(0, 100);
        [0, 25, 33, 50, 67, 75, 100].into_iter().find(|s| (s - p).abs() <= 2).unwrap_or(p)
    };
    let (l, t) = (snap(r.left, screen.left, screen.right).min(95), snap(r.top, screen.top, screen.bottom).min(95));
    [l, t, (snap(r.right, screen.left, screen.right) - l).max(5), (snap(r.bottom, screen.top, screen.bottom) - t).max(5)]
}

// ---------- Pencereler ----------
unsafe extern "system" fn every(w: HWND, out: LPARAM) -> BOOL { (*(out.0 as *mut Vec<HWND>)).push(w); true.into() }

/// Programların asıl pencereleri, öndekinden arkadakine. Gizli, başka masaüstündeki ve yardımcı pencereler sayılmaz.
fn windows() -> Vec<(HWND, String)> {
    let only = std::env::var("DECK_WINDOWS_ONLY").ok(); // denemelerde yalnızca örnek pencereler görülür
    let mut all: Vec<HWND> = vec![];
    unsafe { let _ = EnumWindows(Some(every), LPARAM(&mut all as *mut _ as isize)); }
    all.into_iter().filter(|w| unsafe {
        let (style, ex) = (GetWindowLongW(*w, GWL_STYLE) as u32, GetWindowLongW(*w, GWL_EXSTYLE) as u32);
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(*w, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
        IsWindowVisible(*w).as_bool() && cloaked == 0 && ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) == 0
            && (style & WS_THICKFRAME.0 != 0 || style & WS_CAPTION.0 == WS_CAPTION.0) && GetWindowTextLengthW(*w) > 0
            && GetWindow(*w, GW_OWNER).map_or(true, |o| o.is_invalid())
    }).filter_map(|w| Some((w, front::exe_of(front::pid_of(w))?))).filter(|(_, p)| !front::listed(HIDDEN, p) && only.as_ref().is_none_or(|o| front::listed(o, p))).collect()
}

/// Görünen çerçeve; Windows'un pencere çevresine eklediği görünmez kenar buna girmez.
fn frame(w: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut _, size_of::<RECT>() as u32).ok()?; }
    Some(r)
}

fn near(a: &RECT, b: &RECT, gap: i32) -> bool { [(a.left, b.left), (a.top, b.top), (a.right, b.right), (a.bottom, b.bottom)].iter().all(|(x, y)| (x - y).abs() <= gap) }
fn rest() { std::thread::sleep(Duration::from_millis(60)); }

/// Yanıt vermeyen program beklenmesin diye istekler sıraya konur, sonucu ayrıca okunur.
fn put(w: HWND, screen: &RECT, at: [i32; 4]) -> Result<(), String> {
    const DENIED: &str = "yerleştirilemedi (yönetici olarak açılmış olabilir)";
    let full = at == [0, 0, 100, 100];
    let want = area(screen, at);
    unsafe {
        let there = |r: RECT| { let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2); x >= screen.left && x < screen.right && y >= screen.top && y < screen.bottom };
        if !(full && IsZoomed(w).as_bool() && !IsIconic(w).as_bool() && frame(w).is_some_and(there)) {
            for i in 0..25 {
                let (small, big) = (IsIconic(w).as_bool(), IsZoomed(w).as_bool());
                if !small && !big { break; }
                if i % 8 == 0 { let _ = ShowWindowAsync(w, if small { SW_SHOWNOACTIVATE } else { SW_RESTORE }); }
                rest();
            }
            // Ölçeği farklı ekrana geçince kenarlar değişir, bu yüzden yerine oturana kadar yeniden hesaplanır.
            for _ in 0..4 {
                let (mut outer, inner) = (RECT::default(), frame(w).ok_or("penceresi kapandı")?);
                GetWindowRect(w, &mut outer).map_err(|_| "penceresi kapandı")?;
                if near(&inner, &want, 1) { break; }
                let (l, t) = (want.left - (inner.left - outer.left), want.top - (inner.top - outer.top));
                let (r, b) = (want.right + (outer.right - inner.right), want.bottom + (outer.bottom - inner.bottom));
                SetWindowPos(w, None, l, t, r - l, b - t, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS).map_err(|_| DENIED)?;
                for _ in 0..4 { rest(); if frame(w).is_some_and(|f| near(&f, &want, 1)) { break; } }
            }
            // En küçük boyu bölmeden büyük olan pencere taşabilir, ama köşesi yerinde olmalı.
            if !frame(w).is_some_and(|f| (f.left - want.left).abs() <= 40 && (f.top - want.top).abs() <= 40) { return Err(DENIED.into()); }
            if full { let _ = ShowWindowAsync(w, SW_MAXIMIZE); }
        }
        // Öne al; odak değişmez. Zaten hep üstte duran pencerenin ayarına dokunulmaz.
        if GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 {
            for z in [HWND_TOPMOST, HWND_NOTOPMOST] { let _ = SetWindowPos(w, Some(z), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); }
        }
    }
    Ok(())
}

/// Düzeni uygular. Olmayan bir pencere diğerlerini durdurmaz; sorunlar sonda birlikte söylenir.
pub fn apply(text: &str, go_on: &dyn Fn() -> Result<(), String>) -> Result<(), String> {
    let spots = parse(text).ok_or("düzen geçersiz")?;
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); }
    let screens = screens();
    let mut wrong: Vec<String> = vec![];
    let mut left: Vec<Spot> = vec![];
    for s in spots { if s.screen <= screens.len() { left.push(s) } else { wrong.push(format!("{}: ekran {} bağlı değil", name(&s), s.screen)) } }
    let mut used: Vec<isize> = vec![];
    let mut fresh: Vec<(HWND, Spot)> = vec![];
    let mut place = |left: &mut Vec<Spot>, wrong: &mut Vec<String>, new: bool| -> Result<(), String> {
        let all = windows();
        let mut i = 0;
        while i < left.len() {
            go_on()?;
            let Some((w, _)) = all.iter().find(|(w, p)| !used.contains(&(w.0 as isize)) && front::listed(&left[i].program, p)) else { i += 1; continue };
            let s = left.remove(i);
            used.push(w.0 as isize);
            if new { std::thread::sleep(Duration::from_millis(500)); } // yeni pencere kendi eski yerine otursun, sonra taşınsın
            match put(*w, &screens[s.screen - 1], s.at) { Ok(()) => if new { fresh.push((*w, s)) }, Err(e) => wrong.push(format!("{} {e}", name(&s))) }
        }
        Ok(())
    };
    place(&mut left, &mut wrong, false)?;
    // Aynı programın ikinci penceresi yoksa açılmaz: çoğu program yeni pencere yerine eskisini öne getirir.
    let mut opened: Vec<String> = vec![];
    let running: Vec<String> = windows().into_iter().map(|w| w.1).collect();
    left.retain(|s| {
        if opened.contains(&s.program) { return true; }
        let problem = if running.iter().any(|p| front::listed(&s.program, p)) { Some("ikinci penceresi açık değil".to_string()) }
            else { match apps::resolve(&s.app) { None => Some("açık değil".into()), Some(target) => apps::open(&target).err() } };
        match problem { Some(e) => { wrong.push(format!("{} {e}", name(s))); false } None => { opened.push(s.program.clone()); true } }
    });
    let start = Instant::now();
    while !left.is_empty() && start.elapsed() < PATIENCE {
        for _ in 0..4 { go_on()?; std::thread::sleep(Duration::from_millis(100)); }
        place(&mut left, &mut wrong, true)?;
    }
    wrong.extend(left.iter().map(|s| format!("{} penceresi gelmedi", name(s))));
    // Bazı programlar açılırken birkaç kez yer değiştirir; sona bir kez daha bakılır.
    if !fresh.is_empty() {
        for _ in 0..8 { go_on()?; std::thread::sleep(Duration::from_millis(100)); }
        for (w, s) in fresh { let _ = put(w, &screens[s.screen - 1], s.at); }
    }
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join(", ")) }
}

// ---------- Düzenleme ekranı ----------
/// Ekranlar, açık programlar ve o anki diziliş. Uygulama adları kısayollardan bulunur; sonuç tek seferde bir istekte hesaplanır.
pub fn view() -> Value {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.held();
    apps::init_com();
    let before = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let screens = screens();
    let open = windows();
    let mut programs: Vec<(String, String)> = vec![];
    for (_, p) in &open { if !programs.iter().any(|x| x.0.eq_ignore_ascii_case(p)) { programs.push((p.clone(), apps::by_program(p).unwrap_or_default())); } }
    let app = |p: &str| programs.iter().find(|x| x.0.eq_ignore_ascii_case(p)).map(|x| x.1.clone()).unwrap_or_default();
    let (mut now, mut seen): (Vec<Spot>, Vec<RECT>) = (vec![], vec![]);
    for (w, p) in &open {
        if now.len() >= MAX || unsafe { IsIconic(*w).as_bool() } || !front::valid(p) { continue; }
        let Some(r) = frame(*w) else { continue };
        let middle = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        let Some(n) = screens.iter().position(|s| middle.0 >= s.left && middle.0 < s.right && middle.1 >= s.top && middle.1 < s.bottom) else { continue };
        // Başka bir pencerenin tümüyle arkasında kalan, görünen dizilişin parçası değildir.
        if seen.iter().any(|f| r.left >= f.left - 8 && r.top >= f.top - 8 && r.right <= f.right + 8 && r.bottom <= f.bottom + 8) { continue; }
        let at = if unsafe { IsZoomed(*w).as_bool() } { [0, 0, 100, 100] } else { percent(&screens[n], &r) };
        seen.push(r);
        now.push(Spot { program: p.clone(), screen: n + 1, at, app: app(p) });
    }
    now.sort_by_key(|s| (s.screen, s.at[0], s.at[1]));
    unsafe { SetThreadDpiAwarenessContext(before); }
    programs.sort_by_key(|p| if p.1.is_empty() { p.0.to_lowercase() } else { p.1.to_lowercase() });
    json!({
        "screens": screens.iter().map(|s| [s.right - s.left, s.bottom - s.top]).collect::<Vec<_>>(),
        "open": programs.iter().filter(|p| front::valid(&p.0)).map(|p| json!({ "program": p.0, "app": p.1 })).collect::<Vec<_>>(),
        "now": write(&now),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_layouts() {
        let text = "brave.exe>1>0,0,50,100>Brave|Micup.exe>2>50,0,50,100>";
        let s = parse(text).unwrap();
        assert_eq!((s.len(), s[1].screen, s[1].at, name(&s[0]), name(&s[1])), (2, 2, [50, 0, 50, 100], "Brave", "Micup"));
        assert_eq!(write(&s), text);
        for bad in ["", "|", "a.exe>1>0,0,50,100", "a.exe>0>0,0,50,100>A", "a.exe>1>0,0,50>A", "a.exe>1>60,0,50,100>A", "a.exe>1>0,0,4,100>A", "a.exe>1>-1,0,50,100>A", r"C:\a.exe>1>0,0,50,100>A", "a>1>0,0,50,100>A", "a.exe>1>0,0,50,100>A\n", "a.exe>1>0,0,50,100>A>B"] {
            assert!(parse(bad).is_none(), "{bad}");
        }
        assert!(parse(&vec!["a.exe>1>0,0,50,100>A"; MAX + 1].join("|")).is_none());
    }
    #[test]
    fn measures_places() {
        let screen = RECT { left: -1920, top: 0, right: 0, bottom: 1040 };
        for at in [[0, 0, 100, 100], [50, 0, 50, 100], [0, 50, 50, 50], [33, 0, 34, 100], [67, 0, 33, 100], [10, 20, 30, 40]] { assert_eq!(percent(&screen, &area(&screen, at)), at); }
        assert_eq!(percent(&screen, &RECT { left: -1930, top: -5, right: -950, bottom: 1050 }), [0, 0, 50, 100]);
        assert_eq!(area(&screen, [50, 0, 50, 100]), RECT { left: -960, top: 0, right: 0, bottom: 1040 });
    }
}
