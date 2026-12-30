//! Başlat menüsündeki uygulamalar, simgeleri ve açılmaları.
use crate::Lock;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[derive(Clone)]
struct App { name: String, target: String }

/// Anahtar: küçük harfli ad.
static APPS: Mutex<BTreeMap<String, App>> = Mutex::new(BTreeMap::new());

pub fn init_com() {
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE); }
}

fn walk(dir: &Path, found: &mut BTreeMap<String, App>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.flatten().map(|e| e.path()) {
        if path.is_dir() {
            walk(&path, found);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            found.entry(name.to_lowercase()).or_insert(App { name, target: path.to_string_lossy().into_owned() });
        }
    }
}

/// Microsoft Store uygulamaları dahil Başlat menüsünün "Tüm uygulamalar" listesi.
fn installed(found: &mut BTreeMap<String, App>) -> windows::core::Result<()> {
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)?;
        loop {
            let mut one = [None];
            let mut got = 0;
            if items.Next(&mut one, Some(&mut got)).is_err() || got == 0 {
                return Ok(());
            }
            let Some(item) = one[0].take() else { return Ok(()) };
            let text = |kind| -> Option<String> {
                let p = item.GetDisplayName(kind).ok()?;
                let s = p.to_string().ok();
                CoTaskMemFree(Some(p.0 as *const _));
                s
            };
            if let (Some(name), Some(id)) = (text(SIGDN_NORMALDISPLAY), text(SIGDN_PARENTRELATIVEPARSING)) {
                found.entry(name.to_lowercase()).or_insert(App { name, target: format!("shell:AppsFolder\\{id}") });
            }
        }
    }
}

pub fn refresh() {
    let mut found = BTreeMap::new();
    for var in ["ProgramData", "APPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            walk(&PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs"), &mut found);
        }
    }
    if let Err(e) = installed(&mut found) {
        crate::log(&format!("Store uygulamaları listelenemedi: {e}"));
    }
    *APPS.held() = found;
}

pub fn resolve(name: &str) -> Option<String> {
    APPS.held().get(&name.to_lowercase()).map(|a| a.target.clone())
}

/// Kısayolun açtığı program ve ona verilen parametreler.
fn link(path: &str) -> Option<(String, String)> {
    let (mut file, mut args) = ([0u16; 1024], [0u16; 1024]);
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(path), STGM_READ).ok()?;
        l.GetPath(&mut file, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
        let _ = l.GetArguments(&mut args);
    }
    let read = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).to_lowercase();
    Some((read(&file).rsplit('\\').next().unwrap_or("").into(), read(&args)))
}

/// Açık bir programın ("Discord.exe") Başlat menüsündeki adı.
pub fn by_program(exe: &str) -> Option<String> {
    static LINKS: Mutex<BTreeMap<String, Option<(String, String)>>> = Mutex::new(BTreeMap::new());
    let exe = exe.to_lowercase();
    let stem = exe.trim_end_matches(".exe");
    let all: Vec<App> = { let good = names(); APPS.held().values().filter(|a| good.contains(&a.name)).cloned().collect() };
    let mut links = LINKS.held();
    all.into_iter().filter_map(|a| {
        let points = if a.target.to_lowercase().ends_with(".lnk") { links.entry(a.target.clone()).or_insert_with(|| link(&a.target)).clone() } else { None };
        let rank = match points {
            Some((file, args)) if file == exe => if args.is_empty() { 4 } else { 1 },
            Some((_, args)) if args.contains(&exe) => 3,
            _ if a.name.to_lowercase() == stem => 2,
            _ => 0,
        };
        (rank > 0).then_some((std::cmp::Reverse(rank), a.name.chars().count(), a.name))
    }).min().map(|x| x.2)
}

pub fn names() -> Vec<String> {
    const JUNK: &[&str] = &["uninstall", "kaldır", "readme", "website", "web sitesi", "documentation", "release notes", "license", "licence", "manual", "faqs"];
    APPS.held().iter()
        .filter(|(k, _)| !JUNK.iter().any(|j| k.contains(j)) && !k.split_whitespace().any(|w| w == "help"))
        .map(|(_, a)| a.name.clone()).collect()
}

/// "C:\a b\x.exe parametre" biçimini program ve parametrelere ayırır.
fn split_command(target: &str) -> (String, String) {
    if let Some((exe, args)) = target.strip_prefix('"').and_then(|r| r.split_once('"')) {
        return (exe.into(), args.trim().into());
    }
    if target.contains("://") || target.starts_with("shell:") || Path::new(target).exists() {
        return (target.into(), String::new());
    }
    for (i, _) in target.match_indices(' ') {
        if Path::new(&target[..i]).is_file() {
            return (target[..i].into(), target[i..].trim().into());
        }
    }
    (target.into(), String::new())
}

/// Cihazdan gönderilen adres: yalnızca web sayfası olabilir, program veya dosya açtıramaz.
pub fn web_address(text: &str) -> Option<String> {
    let t = text.trim();
    let full = if t.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("www.")) { format!("https://{t}") } else { t.to_string() };
    let rest = ["https://", "http://"].iter().find_map(|p| full.get(..p.len()).filter(|s| s.eq_ignore_ascii_case(p)).map(|_| &full[p.len()..]))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let clean = full.len() <= 2000 && !full.chars().any(|c| c.is_whitespace() || c.is_control() || "\"<>\\^`{|}".contains(c));
    (clean && !host.is_empty() && !host.contains('@')).then_some(full)
}

pub fn open(target: &str) -> Result<(), String> {
    let (file, args) = split_command(target);
    if std::env::var_os("DECK_OPEN_DRY").is_some() { crate::log(&format!("Açılacak: {file} | {args}")); return Ok(()); } // yalnızca denemeler için
    let dir = Path::new(&file).parent().filter(|d| d.is_dir()).map(|d| d.to_path_buf()).unwrap_or_default();
    let code = unsafe {
        ShellExecuteW(None, PCWSTR::null(), &HSTRING::from(&file), &HSTRING::from(args), &HSTRING::from(dir.as_path()), SW_SHOWNORMAL)
    }.0 as isize;
    match code {
        c if c > 32 => Ok(()),
        2 | 3 => Err(format!("Bulunamadı: {file}")),
        5 => Err("Windows açmaya izin vermedi".into()),
        c => Err(format!("Açılamadı (kod {c}): {file}")),
    }
}

pub fn icon_png(target: &str) -> Option<Vec<u8>> {
    unsafe {
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(target), None::<&IBindCtx>).ok()?.cast().ok()?;
        let bitmap = factory.GetImage(SIZE { cx: 128, cy: 128 }, SIIGBF_ICONONLY).ok()?;
        let mut info = BITMAP::default();
        GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as *mut _));
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        let mut data = vec![0u8; (w * h * 4) as usize];
        let mut header = BITMAPINFO::default();
        header.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default()
        };
        let dc = GetDC(None);
        let lines = GetDIBits(dc, bitmap, 0, h as u32, Some(data.as_mut_ptr() as *mut _), &mut header, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bitmap.into());
        if lines == 0 {
            return None;
        }
        let opaque = data.chunks_exact(4).all(|p| p[3] == 0); // eski simgelerde saydamlık bilgisi yok
        for p in data.chunks_exact_mut(4) {
            p.swap(0, 2);
            if opaque {
                p[3] = 255;
            } else if p[3] != 0 {
                let a = p[3] as u32;
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, w as u32, h as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().ok()?.write_image_data(&data).ok()?;
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_web_addresses() {
        for ok in ["https://ornek.com/a?b=1&c=%20#d", "HTTP://192.168.1.5:80/", "www.ornek.com"] { assert!(web_address(ok).is_some(), "{ok}"); }
        for bad in ["", "ornek", "C:\\Windows\\notepad.exe", "file:///C:/x.exe", "calculator://", "https://", "https:///x", "https://a b", "https://x\" /c", "https://banka.com@kotu.com", "javascript:1", "ş", "www"] { assert!(web_address(bad).is_none(), "{bad}"); }
    }
    #[test]
    fn splits_commands() {
        assert_eq!(split_command(r#""C:\a b\x.exe" -y z"#), (r"C:\a b\x.exe".into(), "-y z".into()));
        assert_eq!(split_command(r"C:\Windows\explorer.exe D:\Oyun lar"), (r"C:\Windows\explorer.exe".into(), r"D:\Oyun lar".into()));
        assert_eq!(split_command("https://a.b/c d"), ("https://a.b/c d".into(), "".into()));
        assert_eq!(split_command(r"C:\Program Files"), (r"C:\Program Files".into(), "".into()));
    }
}
