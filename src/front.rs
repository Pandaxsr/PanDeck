//! Öndeki programın ve açık pencerelerin dosya adları ("Photoshop.exe"). Pencere başlıkları okunmaz, hiçbir şey kaydedilmez.
use crate::Lock;
use std::collections::BTreeMap;
use std::sync::Mutex;
use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static LAST: Mutex<Option<(isize, u32, String)>> = Mutex::new(None);

pub fn path_of(pid: u32) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let r = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(process);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

pub fn exe_of(pid: u32) -> Option<String> { path_of(pid)?.rsplit('\\').next().map(String::from) }

pub fn pid_of(window: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)); }
    pid
}

pub fn program() -> Option<String> {
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() { return None; }
    let (id, pid) = (window.0 as isize, pid_of(window));
    let mut last = LAST.held();
    if let Some((w, p, name)) = &*last {
        if (*w, *p) == (id, pid) { return Some(name.clone()); }
    }
    let name = exe_of(pid)?;
    *last = Some((id, pid, name.clone()));
    Some(name)
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    let list = &mut *(list.0 as *mut Vec<u32>);
    let tool = GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
    if IsWindowVisible(window).as_bool() && !tool && GetWindowTextLengthW(window) > 0 { list.push(pid_of(window)); }
    true.into()
}

unsafe extern "system" fn every(window: HWND, list: LPARAM) -> BOOL {
    (*(list.0 as *mut Vec<u32>)).push(pid_of(window));
    true.into()
}

/// "Discord.exe|DiscordCanary.exe" gibi bir listede bu program var mı?
pub fn listed(list: &str, program: &str) -> bool { list.split('|').any(|n| !n.is_empty() && n.to_lowercase() == program.to_lowercase()) }

/// Ayar dosyasındaki program adı: yalnızca dosya adları, yol yok.
pub fn valid(list: &str) -> bool {
    list.chars().count() <= 100 && list.split('|').all(|n| n.len() > 4 && n.to_lowercase().ends_with(".exe") && !n.contains(['\\', '/', ':', '"', '*', '?', '<', '>']) && !n.chars().any(char::is_control))
}

/// Kısayolun sahibi: "Discord.exe" yalnızca o program öndeyken, "arka:Micup.exe" açık olması yeterken gönderilir.
/// Böylece kısayol o an açık olan başka bir programa yazılmaz.
pub fn target(option: &str) -> (bool, &str) { option.strip_prefix("arka:").map_or((false, option), |n| (true, n)) }

/// Hata yazılarında programın adı.
pub fn title(list: &str) -> &str {
    match list.split('|').next().unwrap_or(list) { "ms-teams.exe" => "Teams", "Code.exe" => "VS Code", "chrome.exe" if list.contains('|') => "Tarayıcı", n => n.get(..n.len().saturating_sub(4)).unwrap_or(n) }
}

unsafe extern "system" fn shown(window: HWND, list: LPARAM) -> BOOL {
    if IsWindowVisible(window).as_bool() && GetWindowTextLengthW(window) > 0 { (*(list.0 as *mut Vec<HWND>)).push(window); }
    true.into()
}

/// Programın görünen pencereleri (küçültülmüş olanlar da).
pub fn windows_of(list: &str) -> Vec<HWND> {
    let mut found: Vec<HWND> = Vec::new();
    unsafe { let _ = EnumWindows(Some(shown), LPARAM(&mut found as *mut _ as isize)); }
    found.retain(|w| exe_of(pid_of(*w)).is_some_and(|p| listed(list, &p)));
    found
}

pub fn reachable(option: &str) -> Result<(), String> {
    let (behind, list) = target(option);
    if list.is_empty() || program().is_some_and(|p| listed(list, &p)) { return Ok(()); }
    let name = title(list);
    if !behind { return Err(format!("{name} önde değil")); }
    let mut pids: Vec<u32> = Vec::new();
    unsafe { let _ = EnumWindows(Some(every), LPARAM(&mut pids as *mut _ as isize)); } // tepsiye küçülen programın penceresi gizlidir
    pids.sort_unstable();
    pids.dedup();
    if pids.into_iter().filter_map(exe_of).any(|p| listed(list, &p)) { Ok(()) } else { Err(format!("{name} açık değil")) }
}

/// Penceresi açık programlar. Mağaza uygulamalarının ortak çerçevesi ayırt edilemediği için listelenmez.
pub fn open_programs() -> Vec<String> {
    let mut pids: Vec<u32> = Vec::new();
    unsafe { let _ = EnumWindows(Some(collect), LPARAM(&mut pids as *mut _ as isize)); }
    pids.sort_unstable();
    pids.dedup();
    let hidden = ["applicationframehost.exe", "textinputhost.exe", "deckpanel.exe", "pandeck.exe", "systemsettings.exe"];
    let found: BTreeMap<String, String> = pids.into_iter().filter_map(exe_of).map(|n| (n.to_lowercase(), n)).collect();
    found.into_iter().filter(|(k, _)| !hidden.contains(&k.as_str())).map(|(_, n)| n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn targets() {
        assert_eq!([target("Discord.exe"), target("arka:Micup.exe"), target("")], [(false, "Discord.exe"), (true, "Micup.exe"), (false, "")]);
        assert!(listed("Discord.exe|DiscordCanary.exe", "discordcanary.EXE") && !listed("Discord.exe", "Discord") && !listed("", ""));
        for ok in ["Micup.exe", "Discord.exe|DiscordCanary.exe", "Adobe Premiere Pro.exe"] { assert!(valid(ok), "{ok}"); }
        for bad in ["", "|", ".exe", "Micup", "C:\\a.exe", "a.exe|", "a.exe|..\\b.exe"] { assert!(!valid(bad), "{bad}"); }
        assert!(reachable("").is_ok() && reachable("YokBoyle.exe").is_err());
        assert_eq!(reachable("arka:YokBoyle.exe").unwrap_err(), "YokBoyle açık değil");
    }
}
