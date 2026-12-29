//! Ses çıkışını değiştirme: hoparlör, kulaklık, ekran. Çıkışlar adıyla tutulur; kulaklık başka USB girişine takılınca kimliği değişir, adı değişmez.
use serde_json::{json, Map, Value};
use std::ffi::c_void;
use windows::core::{Interface, IUnknown, Result, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PropVariantToStringAlloc, PropVariantToUInt32WithDefault};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;

/// Bağlı olan bütün çıkışları sırayla dolaşan tuşun değeri.
pub const ALL: &str = "hepsi";

const NAME: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };
const SHORT: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 2 };

#[derive(Clone, Default, Debug, PartialEq)]
struct Out { id: String, name: String, short: String, phones: bool, active: bool }

/// "Kulaklık (3- USB Audio)" -> "Kulaklık (USB Audio)": baştaki sayı takıldığı girişe göre değişir.
fn plain(name: &str) -> String {
    let Some((a, b)) = name.split_once(" (") else { return name.trim().into() };
    let rest = b.split_once("- ").filter(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).map_or(b, |x| x.1);
    format!("{a} ({rest}")
}

fn enumerator() -> Result<IMMDeviceEnumerator> { unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } }

unsafe fn id_of(d: &IMMDevice) -> Result<String> {
    let p = d.GetId()?;
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const c_void));
    Ok(s)
}

unsafe fn text(store: &IPropertyStore, key: &PROPERTYKEY) -> String {
    let Ok(p) = store.GetValue(key).and_then(|v| PropVariantToStringAlloc(&v)) else { return String::new() };
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const c_void));
    s
}

fn list(states: DEVICE_STATE) -> Result<Vec<Out>> {
    let mut out = Vec::new();
    unsafe {
        let all = enumerator()?.EnumAudioEndpoints(eRender, states)?;
        for i in 0..all.GetCount()? {
            let Ok(d) = all.Item(i) else { continue };
            let (Ok(id), Ok(state), Ok(store)) = (id_of(&d), d.GetState(), d.OpenPropertyStore(STGM_READ)) else { continue };
            let form = store.GetValue(&PKEY_AudioEndpoint_FormFactor).map(|v| PropVariantToUInt32WithDefault(&v, 10)).unwrap_or(10);
            let (name, short) = (plain(&text(&store, &NAME)), text(&store, &SHORT));
            if name.is_empty() { continue; }
            out.push(Out { id, name, short, phones: form == Headphones.0 as u32 || form == Headset.0 as u32, active: state == DEVICE_STATE_ACTIVE });
        }
    }
    out.sort_by(|a, b| (!a.active, &a.name, &a.id).cmp(&(!b.active, &b.name, &b.id)));
    Ok(out)
}

fn known() -> Result<Vec<Out>> { list(DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0 | DEVICE_STATE_NOTPRESENT.0)) }

fn current(role: ERole) -> Option<String> { unsafe { enumerator().ok()?.GetDefaultAudioEndpoint(eRender, role).and_then(|d| id_of(&d)).ok() } }

/// Tuşun dolaştığı çıkışlar. Aynı adla birden çok kayıt varsa bağlı olan öne gelir (liste öyle sıralı).
fn targets<'a>(list: &'a [Out], value: &str) -> Vec<Option<&'a Out>> {
    if value == ALL { return list.iter().filter(|o| o.active).map(Some).collect(); }
    value.split('|').map(|n| list.iter().find(|o| o.name == n)).collect()
}

fn next<'a>(list: &'a [Out], value: &str, now: &str) -> std::result::Result<&'a Out, String> {
    let t = targets(list, value);
    let start = t.iter().position(|o| o.is_some_and(|o| o.id == now)).map_or(0, |i| i + 1);
    let found = (0..t.len()).filter_map(|i| t[(start + i) % t.len()]).find(|o| o.active);
    match found {
        Some(o) if o.id != now || t.len() == 1 && value != ALL => Ok(o),
        _ if value == ALL => Err("başka bağlı ses çıkışı yok".into()),
        _ => {
            let missing: Vec<&str> = value.split('|').filter(|n| !list.iter().any(|o| o.active && o.name == *n)).collect();
            Err(format!("{} bağlı değil", missing.join(", ")))
        }
    }
}

/// Windows'un ses ayarlarında kullandığı, belgelenmemiş arabirim; başka yolu yoktur.
unsafe fn set_default(id: &str, roles: &[ERole]) -> Result<()> {
    const CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const POLICY: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    const SET_DEFAULT: usize = 13;
    let client: IUnknown = CoCreateInstance(&CLIENT, None, CLSCTX_ALL)?;
    let mut raw: *mut c_void = std::ptr::null_mut();
    client.query(&POLICY, &mut raw).ok()?;
    let policy = IUnknown::from_raw(raw); // bırakılınca kendisi kapanır
    let table = *(raw as *const *const *const c_void);
    let call: unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT = std::mem::transmute(*table.add(SET_DEFAULT));
    let id = HSTRING::from(id);
    for role in roles { call(raw, PCWSTR(id.as_ptr()), *role).ok()?; }
    drop(policy);
    Ok(())
}

pub fn press(value: &str) -> std::result::Result<(), String> {
    let fail = |e: windows::core::Error| { crate::log(&format!("Ses çıkışı değiştirilemedi: {e}")); "ses çıkışı değiştirilemedi".to_string() };
    let list = known().map_err(fail)?;
    let to = next(&list, value, &current(eMultimedia).unwrap_or_default())?;
    unsafe { set_default(&to.id, &[eConsole, eMultimedia, eCommunications]) }.map_err(fail)
}

/// Düzenleme ekranı için: bilinen çıkışlar, bağlı olanlar önce.
pub fn choices() -> Value {
    let mut seen: Vec<Out> = Vec::new();
    for o in known().unwrap_or_default() { if !seen.iter().any(|s| s.name == o.name) { seen.push(o); } }
    seen.iter().map(|o| json!({ "name": o.name, "active": o.active, "phones": o.phones })).collect()
}

pub fn check(value: &str) -> bool { value == ALL || !value.is_empty() && value.split('|').count() <= 2 && value.split('|').all(|n| !n.trim().is_empty()) }

fn look(list: &[Out], value: &str, now: &str) -> Value {
    let cur = list.iter().find(|o| o.id == now);
    if value != ALL && !value.contains('|') { // yalnızca bir çıkışa geçen tuş: kendi adıyla durur
        let t = targets(list, value)[0];
        return json!({ "state": if t.is_none_or(|t| !t.active) { "off" } else if t.is_some_and(|t| t.id == now) { "active" } else { "" } });
    }
    let Some(cur) = cur else { return json!({ "state": "off" }) };
    // İki çıkışın kısa adı aynıysa ("Hoparlör") parantezdeki ad gösterilir.
    let twin = list.iter().any(|o| o.active && o.id != cur.id && o.short == cur.short);
    let label = if twin || cur.short.is_empty() { cur.name.split_once(" (").map_or(cur.name.as_str(), |x| x.1.trim_end_matches(')')) } else { &cur.short };
    json!({ "state": if next(list, value, now).is_err() { "off" } else { "" }, "label": label, "icon": if cur.phones { "headphones" } else { "speaker" } })
}

pub fn states(buttons: &[(String, String)]) -> Map<String, Value> {
    if buttons.is_empty() { return Map::new(); }
    let (list, now) = (known().unwrap_or_default(), current(eMultimedia).unwrap_or_default());
    buttons.iter().map(|(id, v)| (id.clone(), look(&list, v, &now))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn out(id: &str, name: &str, active: bool) -> Out { Out { id: id.into(), name: name.into(), short: name.split(" (").next().unwrap().into(), phones: name.starts_with('K'), active } }
    #[test]
    fn switching() {
        assert_eq!(plain("Kulaklık (3- USB Audio)"), "Kulaklık (USB Audio)");
        assert_eq!(plain("Hoparlör (Realtek(R) Audio)"), "Hoparlör (Realtek(R) Audio)");
        assert_eq!(plain("LG (A- B)"), "LG (A- B)");
        let mut l = vec![out("1", "Hoparlör (R)", true), out("2", "Kulaklık (C)", true), out("3", "LG (N)", true)];
        let pair = "Hoparlör (R)|Kulaklık (C)";
        let go = |l: &[Out], v: &str, now: &str| next(l, v, now).map(|o| o.id.clone());
        assert_eq!([go(&l, pair, "1"), go(&l, pair, "2"), go(&l, pair, "3")], ["2", "1", "1"].map(|x| Ok(x.to_string())));
        assert_eq!([go(&l, ALL, "1"), go(&l, ALL, "2"), go(&l, ALL, "3")], ["2", "3", "1"].map(|x| Ok(x.to_string())));
        assert_eq!(go(&l, "Kulaklık (C)", "2"), Ok("2".into()));
        assert_eq!(look(&l, "Kulaklık (C)", "2")["state"], "active");
        assert_eq!(look(&l, pair, "2"), json!({ "state": "", "label": "Kulaklık", "icon": "headphones" }));
        l[1].active = false;
        assert_eq!(go(&l, pair, "1"), Err("Kulaklık (C) bağlı değil".into()));
        assert_eq!(go(&l, pair, "3"), Ok("1".into()));
        assert_eq!(go(&l, "Yok (X)", "1"), Err("Yok (X) bağlı değil".into()));
        assert_eq!(look(&l, pair, "1")["state"], "off");
        assert_eq!(go(&l[..1], ALL, "1"), Err("başka bağlı ses çıkışı yok".into()));
        assert_eq!(go(&[], ALL, ""), Err("başka bağlı ses çıkışı yok".into()));
        assert!(check(pair) && check(ALL) && !check("") && !check("a|b|c") && !check("a|"));
    }
    /// Elle çalıştırılır: yalnızca görüşme çıkışını aynı değere yazar, duyulan ses değişmez.
    #[test]
    #[ignore]
    fn real_devices() {
        crate::apps::init_com();
        for o in known().unwrap() { println!("{o:?}"); }
        let (now, talk) = (current(eMultimedia).unwrap(), current(eCommunications).unwrap());
        println!("simdi {now} gorusme {talk}");
        let t = std::time::Instant::now();
        println!("{:?}", states(&[("x".into(), ALL.into())]));
        println!("sure {:?}", t.elapsed());
        unsafe { set_default(&talk, &[eCommunications]) }.unwrap();
        println!("gecersiz kimlik {:?}", unsafe { set_default("yok", &[eCommunications]) });
        assert_eq!((current(eMultimedia).unwrap(), current(eCommunications).unwrap()), (now, talk));
    }
}
