//! Dokunmatik fare ve klavye: cihazdaki parmak hareketleri imleci oynatır, tıklar, kaydırır; yazılan yazı öndeki programa gider.
//! Fare ve yazı tek sıradadır: tıklanan yere, tıklamadan sonra yazılır. Yazılanlar hiçbir yere kaydedilmez.
//! Cihaz bir tuş basılıyken susarsa (bağlantı koptu, sayfa kapandı) tuş kendiliğinden bırakılır; bilgisayar sürüklemede takılı kalmaz.
use crate::{keys, Lock};
use serde_json::Value;
use std::mem::size_of;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};

const SILENCE: Duration = Duration::from_millis(1500);
const MOST: usize = 40;

/// Klavye alanından basılabilen tuşlar.
const KEYS: [&str; 8] = ["Backspace", "Enter", "Tab", "Esc", "Left", "Right", "Up", "Down"];
const LONGEST: usize = 200;
const BLOCKED: &str = "Windows engelledi. Bilgisayar kilitli olabilir.";

#[derive(Debug, PartialEq, Clone)]
enum Act { Move(i32, i32), Wheel(i32, i32), Down(usize), Up(usize), Text(String), Key(&'static str, i32) }

/// Basılı tuşlar (sol, sağ) ve cihazdan gelen son haber.
struct Held { down: [bool; 2], heard: Option<Instant>, watched: bool }
static HELD: Mutex<Held> = Mutex::new(Held { down: [false; 2], heard: None, watched: false });

fn dry() -> bool { std::env::var_os("DECK_KEYS_DRY").is_some() }

/// `["m",x,y]` oynat, `["w",x,y]` kaydır, `["c",tuş]` tıkla, `["d",tuş]` bas, `["u",tuş]` bırak, `["t",yazı]` yaz, `["k",ad,kez]` tuşa bas. Biri bile bozuksa hiçbiri yapılmaz.
fn parse(list: &Value) -> Option<Vec<Act>> {
    let list = list.as_array().filter(|l| l.len() <= MOST)?;
    let mut out = Vec::new();
    for e in list {
        let e = e.as_array()?;
        let number = |i: usize| e.get(i)?.as_i64().filter(|n| n.abs() <= 5000).map(|n| n as i32);
        let button = || number(1).filter(|n| (0..2).contains(n) && e.len() == 2).map(|n| n as usize);
        match e.first()?.as_str()? {
            "m" if e.len() == 3 => out.push(Act::Move(number(1)?, number(2)?)),
            "w" if e.len() == 3 => out.push(Act::Wheel(number(1)?, number(2)?)),
            "c" => { let b = button()?; out.extend([Act::Down(b), Act::Up(b)]); }
            "d" => out.push(Act::Down(button()?)),
            "u" => out.push(Act::Up(button()?)),
            "t" if e.len() == 2 => out.push(Act::Text(e[1].as_str().filter(|t| !t.is_empty() && t.chars().count() <= LONGEST && !t.chars().any(char::is_control))?.into())),
            "k" if e.len() == 3 => out.push(Act::Key(KEYS.iter().find(|k| Some(**k) == e[1].as_str())?, number(2).filter(|n| (1..=100).contains(n))?)),
            _ => return None,
        }
    }
    Some(out)
}

/// Zaten basılı olana basılmaz, basılı olmayan bırakılmaz.
fn settle(acts: Vec<Act>, down: &mut [bool; 2]) -> Vec<Act> {
    acts.into_iter().filter(|a| match *a {
        Act::Text(_) | Act::Key(..) => true,
        Act::Down(b) => !std::mem::replace(&mut down[b], true),
        Act::Up(b) => std::mem::replace(&mut down[b], false),
        Act::Move(x, y) | Act::Wheel(x, y) => x != 0 || y != 0,
    }).collect()
}

fn inputs(acts: &[&Act], swapped: bool) -> Vec<INPUT> {
    let one = |dx, dy, data: i32, flags| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 } } };
    let mut out = Vec::new();
    for a in acts {
        match **a {
            Act::Text(_) | Act::Key(..) => {}
            Act::Move(x, y) => out.push(one(x, y, 0, MOUSEEVENTF_MOVE)),
            Act::Wheel(x, y) => {
                if y != 0 { out.push(one(0, 0, y, MOUSEEVENTF_WHEEL)); }
                if x != 0 { out.push(one(0, 0, x, MOUSEEVENTF_HWHEEL)); }
            }
            // Windows'ta tuşları yer değiştirmiş (solak) kullanıcıda da "Sol tık" asıl tıklamadır.
            Act::Down(b) => out.push(one(0, 0, 0, if (b == 0) != swapped { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_RIGHTDOWN })),
            Act::Up(b) => out.push(one(0, 0, 0, if (b == 0) != swapped { MOUSEEVENTF_LEFTUP } else { MOUSEEVENTF_RIGHTUP })),
        }
    }
    out
}

fn send(acts: &[Act]) -> Result<(), String> {
    if acts.is_empty() { return Ok(()); }
    if dry() { acts.iter().for_each(|a| crate::log(&format!("Fare: {a:?}"))); return Ok(()); } // yalnızca denemeler için
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let typed = |a: &Act| matches!(a, Act::Text(_) | Act::Key(..));
    for run in acts.chunk_by(|a, b| !typed(a) && !typed(b)) {
        match &run[0] {
            Act::Text(t) => keys::write(t)?,
            Act::Key(name, n) => keys::send(&format!("{{{name} {n}}}"))?,
            _ => {
                let list = inputs(&run.iter().collect::<Vec<_>>(), swapped);
                if unsafe { SendInput(&list, size_of::<INPUT>() as i32) } as usize != list.len() { return Err(BLOCKED.into()); }
            }
        }
    }
    Ok(())
}

fn release(held: &mut Held) {
    let ups: Vec<Act> = (0..2).filter(|b| held.down[*b]).map(Act::Up).collect();
    held.down = [false; 2];
    let _ = send(&ups);
}

/// `typing` bu bilgisayarın kendi tarayıcısında kapalıdır: yazılan harf aynı kutuya geri gelir, sonsuza kadar sürerdi.
pub fn run(list: &Value, typing: impl Fn() -> bool) -> Result<(), &'static str> {
    let acts = parse(list).ok_or("Geçersiz istek")?;
    if acts.iter().any(|a| matches!(a, Act::Text(_) | Act::Key(..))) && !typing() { return Err("Klavye telefon veya tabletten çalışır"); }
    let mut held = HELD.held();
    held.heard = Some(Instant::now());
    let acts = settle(acts, &mut held.down);
    if send(&acts).is_err() { held.down = [false; 2]; return Err(BLOCKED); }
    if held.down != [false; 2] && !held.watched {
        held.watched = true;
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_millis(250));
            let mut held = HELD.held();
            if held.down != [false; 2] && held.heard.is_none_or(|t| t.elapsed() > SILENCE) { release(&mut held); }
            if held.down == [false; 2] { held.watched = false; return; }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn reads_events() {
        assert_eq!(parse(&json!([["m", 3, -2], ["w", 0, 40], ["c", 1]])), Some(vec![Act::Move(3, -2), Act::Wheel(0, 40), Act::Down(1), Act::Up(1)]));
        assert_eq!(parse(&json!([])), Some(vec![]));
        assert_eq!(parse(&json!([["t", "ğ😀{^"], ["k", "Backspace", 3]])), Some(vec![Act::Text("ğ😀{^".into()), Act::Key("Backspace", 3)]));
        for k in KEYS { assert!(keys::parse(&format!("{{{k} 2}}")).is_ok_and(|s| s.len() == 2)); }
        for bad in [json!([["t", ""]]), json!([["t", "a\nb"]]), json!([["t", 5]]), json!([["t", "a".repeat(LONGEST + 1)]]), json!([["k", "LWin", 1]]), json!([["k", "Enter", 0]]), json!([["k", "Enter"]]), json!([["k", "Tab", 101]])] { assert!(parse(&bad).is_none(), "{bad}"); }
        for bad in [json!(null), json!([["m", 1]]), json!([["m", 1.5, 2]]), json!([["m", 9999, 0]]), json!([["m", 1, 2, 3]]), json!([["c", 2]]), json!([["c", -1]]), json!([["d"]]), json!([["x", 1]]), json!([[]]), json!(["m"]), json!(vec![json!(["m", 1, 1]); MOST + 1])] { assert!(parse(&bad).is_none(), "{bad}"); }
    }
    #[test]
    fn keeps_buttons_even() {
        let mut down = [false; 2];
        assert_eq!(settle(vec![Act::Down(0), Act::Down(0), Act::Move(0, 0), Act::Move(1, 0), Act::Up(1)], &mut down), [Act::Down(0), Act::Move(1, 0)]);
        assert_eq!(down, [true, false]);
        assert_eq!(settle(vec![Act::Up(0), Act::Up(0)], &mut down), [Act::Up(0)]);
    }
    #[test]
    fn builds_input() {
        let read = |a: Act, swapped| { let i = inputs(&[&a], swapped); assert_eq!(i.len(), 1); let m = unsafe { i[0].Anonymous.mi }; (m.dx, m.dy, m.mouseData as i32, m.dwFlags) };
        assert_eq!(read(Act::Move(-3, 4), false), (-3, 4, 0, MOUSEEVENTF_MOVE));
        assert_eq!(read(Act::Wheel(0, -40), false), (0, 0, -40, MOUSEEVENTF_WHEEL));
        assert_eq!(read(Act::Wheel(25, 0), false), (0, 0, 25, MOUSEEVENTF_HWHEEL));
        assert_eq!((read(Act::Down(0), false).3, read(Act::Up(1), false).3), (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_RIGHTUP));
        assert_eq!((read(Act::Down(0), true).3, read(Act::Up(1), true).3), (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_LEFTUP));
    }
}
