//! Premiere kurgu tekerleği. Yalnızca buradaki tuşlar ve yalnızca Premiere öndeyken gönderilir; yoksa harfler açık sohbete yazılırdı.
use crate::{front, keys};

const PROGRAM: &str = "Adobe Premiere Pro.exe";
/// (işlem, geri, ileri)
const MOVES: [(&str, &str, &str); 3] = [("frame", "{Left N}", "{Right N}"), ("five", "+{Left N}", "+{Right N}"), ("cut", "{Up N}", "{Down N}")];
const TAPS: [(&str, &str); 5] = [("play", "{Space}"), ("split", "^k"), ("trim-left", "q"), ("trim-right", "w"), ("undo", "^z")];

fn dry() -> bool { std::env::var_os("DECK_JOG_DRY").is_some() }

pub fn ready() -> bool { dry() || front::program().is_some_and(|p| p.eq_ignore_ascii_case(PROGRAM)) }

/// Gönderilecek kısayollar. Hızlı çevirmede her kare ayrı çizilmesin diye beşli adımlar tek tuşla gider; toplam yol aynıdır.
fn plan(action: &str, steps: i64) -> Option<Vec<String>> {
    if let Some(t) = TAPS.iter().find(|t| t.0 == action) { return (steps == 1).then(|| vec![t.1.into()]); }
    if steps == 0 || steps.abs() > 100 { return None; }
    let text = |action: &str, n: i64| MOVES.iter().find(|m| m.0 == action).map(|m| (if steps < 0 { m.1 } else { m.2 }).replace('N', &n.to_string()));
    let n = steps.abs();
    if action == "frame" && n >= 5 {
        return [("five", n / 5), ("frame", n % 5)].iter().filter(|x| x.1 > 0).map(|x| text(x.0, x.1)).collect();
    }
    text(action, n).map(|t| vec![t])
}

pub fn run(action: &str, steps: i64) -> Result<(), String> {
    let plan = plan(action, steps).ok_or("Geçersiz işlem")?;
    if !ready() { return Err("Premiere önde değil".into()); }
    if dry() { crate::log(&format!("Tekerlek: {action} {steps} -> {}", plan.join(" "))); return Ok(()); }
    plan.iter().try_for_each(|k| keys::send(k))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plans() {
        let p = |a, n| plan(a, n).map(|v| v.join(" ")).unwrap_or_default();
        assert_eq!([p("frame", 1), p("frame", -4), p("frame", 5), p("frame", -13)], ["{Right 1}", "{Left 4}", "+{Right 1}", "+{Left 2} {Left 3}"]);
        assert_eq!([p("five", 2), p("cut", -1), p("play", 1)], ["+{Right 2}", "{Up 1}", "{Space}"]);
        assert_eq!([p("frame", 0), p("frame", 101), p("play", 3), p("sil", 1)], ["", "", "", ""]);
        // Harf 'N' yalnızca sayının yeridir ve hepsi geçerli tuştur.
        for a in ["frame", "five", "cut"] { for n in [1, -7, 100] { for k in plan(a, n).unwrap() { assert!(keys::parse(&k).is_ok(), "{k}"); } } }
        for t in TAPS { assert!(keys::is_single_chord(t.1)); }
        assert_eq!(keys::parse("+{Left 2}").unwrap().len(), 2);
    }
}
