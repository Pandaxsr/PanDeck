//! Bilgisayarın mikrofonu. Bağlı bütün mikrofonlar birlikte kapanıp açılır; program hangisini kullanırsa kullansın ses gitmez.
use serde_json::{json, Value};
use windows::core::{Result, GUID};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

pub const ALL: &str = "hepsi";

fn inputs() -> Result<Vec<IAudioEndpointVolume>> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let list = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        Ok((0..list.GetCount()?).filter_map(|i| list.Item(i).ok()?.Activate(CLSCTX_ALL, None).ok()).collect())
    }
}

/// Mikrofon yoksa None. Biri bile açıksa "açık" sayılır.
fn muted(list: &[IAudioEndpointVolume]) -> Option<bool> {
    if list.is_empty() { return None; }
    Some(list.iter().all(|m| unsafe { m.GetMute() }.is_ok_and(|b| b.as_bool())))
}

/// `to`: açık mı kalsın; None ise değişir.
pub fn press(to: Option<bool>) -> std::result::Result<(), String> {
    let fail = |e: windows::core::Error| { crate::log(&format!("Mikrofon değiştirilemedi: {e}")); "mikrofon değiştirilemedi".to_string() };
    let list = inputs().map_err(fail)?;
    let now = muted(&list).ok_or("bilgisayarda mikrofon bulunamadı")?;
    let to = to.map_or(!now, |on| !on);
    for m in &list { unsafe { m.SetMute(to, &GUID::zeroed()) }.map_err(fail)?; }
    Ok(())
}

pub fn state() -> Value {
    match inputs().ok().and_then(|l| muted(&l)) {
        None => json!({ "state": "off" }),
        Some(true) => json!({ "state": "muted", "label": "Mikrofon kapalı", "icon": "mic-off" }),
        Some(false) => json!({ "state": "" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Gerçek mikrofonlara o anki değerlerini geri yazar; hiçbir şey değişmez.
    #[test]
    #[ignore]
    fn real_inputs() {
        crate::apps::init_com();
        let list = inputs().unwrap();
        for m in &list { unsafe { let now = m.GetMute().unwrap(); m.SetMute(now.as_bool(), &GUID::zeroed()).unwrap(); assert_eq!(m.GetMute().unwrap(), now); } }
        println!("{} mikrofon, kapalı: {:?}, {}", list.len(), muted(&list), state());
    }
}
