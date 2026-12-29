//! Kilitleme, uyutma ve kapatma. Cihazda onaylanmadan çalışmaz (server.rs "confirm" ister).
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_SUCCESS, HANDLE, LPARAM, WPARAM};
use windows::Win32::Security::*;
use windows::Win32::System::Power::{GetPwrCapabilities, SetSuspendState, SYSTEM_POWER_CAPABILITIES};
use windows::Win32::System::Shutdown::*;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, HWND_BROADCAST, SC_MONITORPOWER, WM_SYSCOMMAND};

/// (değer, ad, simge)
pub const ACTIONS: [(&str, &str, &str); 3] = [("lock", "Kilitle", "lock"), ("sleep", "Uyut", "sleep"), ("shutdown", "Kapat", "power")];

/// Windows uyutma ve kapatma için bu iznin açılmasını ister.
fn allow() -> Result<(), String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).map_err(|e| e.message())?;
        let mut p = TOKEN_PRIVILEGES { PrivilegeCount: 1, ..Default::default() };
        p.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        let done = LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut p.Privileges[0].Luid)
            .and_then(|_| AdjustTokenPrivileges(token, false, Some(&p), 0, None, None));
        let granted = GetLastError() == ERROR_SUCCESS; // izin yoksa da "başarılı" döner
        let _ = CloseHandle(token);
        done.map_err(|e| e.message())?;
        if granted { Ok(()) } else { Err("Windows bu işleme izin vermiyor".into()) }
    }
}

/// Yeni dizüstülerde bilinen uyku (S3) yoktur; ekran kapanınca uyurlar ve SetSuspendState hata verir.
fn modern() -> bool {
    let mut c = SYSTEM_POWER_CAPABILITIES::default();
    unsafe { GetPwrCapabilities(&mut c) != 0 && c.AoAc != 0 }
}

pub fn run(action: &str) -> Result<(), String> {
    let dry = std::env::var_os("DECK_POWER_DRY").is_some(); // testte bilgisayar kapanmasın
    let modern = modern();
    if action != "lock" { allow()?; }
    crate::log(&format!("Güç: {action}{}{}", if action == "sleep" && modern { " (ekranı kapatarak)" } else { "" }, if dry { ", deneme" } else { "" }));
    if dry { return Ok(()); }
    if action == "lock" { return unsafe { LockWorkStation() }.map_err(|e| e.message()); }
    let sleep = action == "sleep";
    // Önce cihaza yanıt gitsin.
    std::thread::spawn(move || unsafe {
        std::thread::sleep(Duration::from_millis(700));
        let result = if !sleep { ExitWindowsEx(EWX_POWEROFF, SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_FLAG_PLANNED) } // zorlamaz: kaydedilmemiş iş varsa program sorar
            else if modern { PostMessageW(Some(HWND_BROADCAST), WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2)) }
            else if SetSuspendState(0, 0, 0) != 0 { Ok(()) } else { Err(windows::core::Error::from_thread()) };
        if let Err(e) = result { crate::log(&format!("Güç işlemi olmadı: {}", e.message())); }
    });
    Ok(())
}
