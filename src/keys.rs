//! AutoHotkey'dekiyle aynı yazım: ^ Ctrl, + Shift, ! Alt, # Windows, {Enter} gibi özel tuşlar.
use std::mem::size_of;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const CTRL: u16 = 0x11;
const SHIFT: u16 = 0x10;
const ALT: u16 = 0x12;
const WIN: u16 = 0x5B;

#[derive(Debug, PartialEq, Clone)]
pub enum Stroke {
    Key { mods: Vec<u16>, vk: u16 },
    Text(u16),
}

pub const NAMED: &[(&str, u16)] = &[
    ("Enter", 0x0D), ("Tab", 0x09), ("Space", 0x20), ("Esc", 0x1B), ("Backspace", 0x08), ("Delete", 0x2E),
    ("Insert", 0x2D), ("Home", 0x24), ("End", 0x23), ("PgUp", 0x21), ("PgDn", 0x22), ("Up", 0x26), ("Down", 0x28),
    ("Left", 0x25), ("Right", 0x27), ("PrintScreen", 0x2C),
];
pub const MEDIA: &[(&str, u16)] = &[
    ("Media_Play_Pause", 0xB3), ("Media_Next", 0xB0), ("Media_Prev", 0xB1), ("Media_Stop", 0xB2),
    ("Volume_Up", 0xAF), ("Volume_Down", 0xAE), ("Volume_Mute", 0xAD),
];
const ALIASES: &[(&str, u16)] = &[
    ("Escape", 0x1B), ("BS", 0x08), ("Del", 0x2E), ("Ins", 0x2D), ("LWin", 0x5B), ("RWin", 0x5C), ("AppsKey", 0x5D),
    ("CapsLock", 0x14), ("NumLock", 0x90), ("ScrollLock", 0x91), ("Pause", 0x13), ("Browser_Back", 0xA6),
    ("Browser_Forward", 0xA7), ("Browser_Refresh", 0xA8), ("Browser_Home", 0xAC),
];

fn named(name: &str) -> Option<u16> {
    if let Some(n) = name.strip_prefix(['F', 'f']).and_then(|n| n.parse::<u16>().ok()) {
        if (1..=24).contains(&n) {
            return Some(0x6F + n);
        }
    }
    [NAMED, MEDIA, ALIASES].iter().flat_map(|l| l.iter()).find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, vk)| *vk)
}

pub fn parse(text: &str) -> Result<Vec<Stroke>, String> {
    let mut out = Vec::new();
    let mut mods: Vec<u16> = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let modifier = match c { '^' => CTRL, '+' => SHIFT, '!' => ALT, '#' => WIN, _ => 0 };
        if modifier != 0 {
            if !mods.contains(&modifier) {
                mods.push(modifier);
            }
            continue;
        }
        if c == '{' {
            let mut name = String::new();
            loop {
                match chars.next() {
                    Some('}') if name.is_empty() && chars.peek() == Some(&'}') => name.push('}'),
                    Some('}') => break,
                    Some(ch) => name.push(ch),
                    None => return Err("Kısayolda } eksik".into()),
                }
            }
            // {Tab 3}: üç kez bas
            let (key, count) = match name.rsplit_once(' ') {
                Some((k, n)) if n.parse::<usize>().is_ok() => (k.to_string(), n.parse::<usize>().unwrap().min(100)),
                _ => (name.clone(), 1),
            };
            let stroke = match named(&key) {
                Some(vk) => vec![Stroke::Key { mods: mods.clone(), vk }],
                None if key.chars().count() == 1 => character(key.chars().next().unwrap(), &mods),
                None => return Err(format!("Bilinmeyen tuş: {{{name}}}")),
            };
            for _ in 0..count {
                out.extend(stroke.iter().cloned());
            }
        } else {
            out.extend(character(c, &mods));
        }
        mods.clear();
    }
    // Tek harflik kısayolu programlar gerçek tuş olarak bekler (Premiere ve Photoshop araçları); metin olarak gönderilmez.
    if let [Stroke::Text(u)] = out[..] {
        let scan = unsafe { VkKeyScanW(u) };
        if (u as u8).is_ascii_alphanumeric() && u < 128 && (0..256).contains(&scan) {
            out = vec![Stroke::Key { mods: vec![], vk: scan as u16 }];
        }
    }
    if out.is_empty() { Err("Kısayolda basılacak tuş yok".into()) } else { Ok(out) }
}

fn character(c: char, mods: &[u16]) -> Vec<Stroke> {
    if mods.is_empty() {
        // Düz metin klavye düzeninden bağımsız yazılır.
        return c.encode_utf16(&mut [0; 2]).iter().map(|u| Stroke::Text(*u)).collect();
    }
    let mut mods = mods.to_vec();
    let vk = if c.is_ascii_alphanumeric() {
        c.to_ascii_uppercase() as u16
    } else {
        let scan = unsafe { VkKeyScanW(c.encode_utf16(&mut [0; 2])[0]) };
        if scan == -1 {
            return vec![];
        }
        for (bit, m) in [(1, SHIFT), (2, CTRL), (4, ALT)] {
            if (scan >> 8) & bit != 0 && !mods.contains(&m) {
                mods.push(m);
            }
        }
        (scan & 0xFF) as u16
    };
    vec![Stroke::Key { mods, vk }]
}

fn event(vk: u16, up: bool) -> INPUT {
    let extended = matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B..=0x5D | 0x90 | 0xA6..=0xB7);
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if extended { flags |= KEYEVENTF_EXTENDEDKEY; }
    if up { flags |= KEYEVENTF_KEYUP; }
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    keyboard(KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 })
}

fn keyboard(ki: KEYBDINPUT) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// Yazıyı olduğu gibi yazar; ^ + ! # gibi işaretler kısayol sayılmaz.
pub fn write(text: &str) -> Result<(), String> {
    let inputs: Vec<INPUT> = text.encode_utf16().flat_map(|u| [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP].map(|f| keyboard(KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: u, dwFlags: f, time: 0, dwExtraInfo: 0 }))).collect();
    if unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) } as usize != inputs.len() { return Err("Windows tuşu engelledi".into()); }
    Ok(())
}

pub fn send(text: &str) -> Result<(), String> {
    if std::env::var_os("DECK_KEYS_DRY").is_some() { parse(text)?; crate::log(&format!("Kısayol: {text}")); return Ok(()); } // yalnızca denemeler için
    for stroke in parse(text)? {
        let mut inputs = Vec::new();
        match stroke {
            Stroke::Text(unit) => {
                for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                    inputs.push(keyboard(KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: 0 }));
                }
            }
            Stroke::Key { mods, vk } => {
                inputs.extend(mods.iter().map(|m| event(*m, false)));
                inputs.push(event(vk, false));
                inputs.push(event(vk, true));
                inputs.extend(mods.iter().rev().map(|m| event(*m, true)));
            }
        }
        let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err("Windows tuşu engelledi".into());
        }
    }
    Ok(())
}

/// Cihazdan eklenebilecek tuşlar, düzenleme ekranındaki sırayla.
pub fn editable() -> Vec<String> {
    let mut v: Vec<String> = ('a'..='z').chain('0'..='9').map(String::from).collect();
    v.extend(NAMED.iter().map(|(n, _)| n.to_string()));
    v.extend((1..=24).map(|n| format!("F{n}")));
    v
}

/// Cihazdan yalnızca tek bir tuş bileşimi tanımlanabilir; serbest makro kabul edilmez.
pub fn is_single_chord(value: &str) -> bool {
    let key = value.trim_start_matches(['^', '+', '!', '#']);
    let mods = &value[..value.len() - key.len()];
    if mods.chars().enumerate().any(|(i, c)| mods[..i].contains(c)) {
        return false;
    }
    match key.strip_prefix('{').and_then(|k| k.strip_suffix('}')) {
        Some(name) => {
            (name.len() > 1 && editable().iter().any(|k| k == name)) || (mods.is_empty() && MEDIA.iter().any(|(n, _)| *n == name))
        }
        None => key.len() == 1 && matches!(key.as_bytes()[0], b'a'..=b'z' | b'0'..=b'9'),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(mods: &[u16], vk: u16) -> Stroke { Stroke::Key { mods: mods.to_vec(), vk } }

    #[test]
    fn parses() {
        assert_eq!(parse("^c").unwrap(), [key(&[CTRL], 0x43)]);
        assert_eq!(parse("#+s").unwrap(), [key(&[WIN, SHIFT], 0x53)]);
        assert_eq!(parse("^+{F5}").unwrap(), [key(&[CTRL, SHIFT], 0x74)]);
        assert_eq!(parse("{Media_Play_Pause}").unwrap(), [key(&[], 0xB3)]);
        assert_eq!(parse("^a^c").unwrap(), [key(&[CTRL], 0x41), key(&[CTRL], 0x43)]);
        assert_eq!(parse("ş{Enter}").unwrap(), [Stroke::Text(0x15F), key(&[], 0x0D)]);
        assert_eq!(parse("{Tab 3}").unwrap().len(), 3);
        assert_eq!(parse("v").unwrap(), [key(&[], 0x56)]);
        assert_eq!(parse("vb").unwrap(), [Stroke::Text(0x76), Stroke::Text(0x62)]);
        assert_eq!(parse("{}}").unwrap(), [Stroke::Text(0x7D)]);
        for bad in ["", "^", "{Click}", "{Enter", "{F25}"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn limits_devices_to_one_chord() {
        for ok in ["a", "^c", "#+s", "^+{F5}", "{Volume_Up}", "{Enter}"] {
            assert!(is_single_chord(ok), "{ok}");
        }
        for bad in ["", "^", "#rcmd{Enter}", "^a^c", "{Click}", "^{Volume_Up}", "^^c", "ş", "{LWin}", "A", "{a}"] {
            assert!(!is_single_chord(bad), "{bad}");
        }
    }
}
