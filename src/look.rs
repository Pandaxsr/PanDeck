//! Görünüm: tema, vurgu rengi, tuş stili ve köşeler. style.css varsayılan görünümle yazılıdır;
//! eski Safari CSS değişkeni bilmediği için renkler dosya gönderilirken burada çevrilir.
use serde_json::{json, Value};

/// Zemin ve yazı tonlarının rengi (hue), doygunluk çarpanı ve koyu yüzeylerin parlaklık çarpanı.
pub struct Theme { pub id: &'static str, name: &'static str, hue: f64, sat: f64, dim: f64, accent: &'static str }
pub const THEMES: &[Theme] = &[
    Theme { id: "studyo", name: "Stüdyo", hue: 217.0, sat: 1.0, dim: 1.0, accent: "amber" },
    Theme { id: "gece", name: "Gece mavisi", hue: 224.0, sat: 2.0, dim: 1.08, accent: "mavi" },
    Theme { id: "siyah", name: "Tam siyah", hue: 220.0, sat: 0.25, dim: 0.6, accent: "beyaz" },
    Theme { id: "sade", name: "Sade gri", hue: 220.0, sat: 0.3, dim: 1.15, accent: "beyaz" },
    Theme { id: "orman", name: "Orman", hue: 162.0, sat: 1.3, dim: 0.95, accent: "yesil" },
    Theme { id: "mor", name: "Mor gece", hue: 262.0, sat: 1.7, dim: 1.05, accent: "mor" },
    Theme { id: "kahve", name: "Kahve", hue: 22.0, sat: 1.0, dim: 1.0, accent: "mercan" },
    Theme { id: "zen", name: "Panda Zen", hue: 113.0, sat: 0.55, dim: 1.0, accent: "yesil" },
    Theme { id: "panda", name: "Panda", hue: 148.0, sat: 1.45, dim: 1.04, accent: "yesil" },
    Theme { id: "popart", name: "Pop Art", hue: 38.0, sat: 0.8, dim: 1.0, accent: "amber" },
    Theme { id: "ag", name: "Ağ", hue: 218.0, sat: 2.3, dim: 1.06, accent: "mercan" },
    Theme { id: "konsol", name: "Konsol", hue: 220.0, sat: 0.32, dim: 1.10, accent: "yesil" },
    Theme { id: "reaktor", name: "Reaktör", hue: 210.0, sat: 0.35, dim: 1.0, accent: "turkuaz" },
];
/// Hepsi açık tonludur; üzerlerindeki yazı koyudur.
pub const ACCENTS: &[(&str, &str, &str)] = &[
    ("amber", "Kehribar", "#ffb45e"), ("mercan", "Mercan", "#ff9c85"), ("pembe", "Pembe", "#ff9fc6"), ("mor", "Mor", "#bda6ff"),
    ("mavi", "Mavi", "#7fb8ff"), ("turkuaz", "Turkuaz", "#5fd9cf"), ("yesil", "Yeşil", "#7fdc94"), ("beyaz", "Beyaz", "#f0f2f6"),
];
pub const KEYS: &[(&str, &str)] = &[("renkli", "Renkli"), ("sade", "Sade"), ("dolu", "Dolu")];
pub const CORNERS: &[(&str, &str, f64)] = &[("keskin", "Keskin", 0.35), ("yumusak", "Yumuşak", 1.0), ("yuvarlak", "Yuvarlak", 1.55)];

#[derive(Clone, Copy)]
pub struct Look { theme: usize, accent: usize, keys: usize, corners: usize }

fn hsl(hex: &str) -> (f64, f64, f64) {
    let p = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0) as f64 / 255.0;
    let (r, g, b) = (p(1), p(3), p(5));
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((hi + lo) / 2.0, hi - lo);
    if d == 0.0 { return (0.0, 0.0, l); }
    let h = if hi == r { ((g - b) / d).rem_euclid(6.0) } else if hi == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h * 60.0, d / (1.0 - (2.0 * l - 1.0).abs()), l)
}

fn hex(h: f64, s: f64, l: f64) -> String {
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let f = |n: f64| { let k = (n + h / 30.0) % 12.0; ((l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0).round() as u8 };
    format!("#{:02x}{:02x}{:02x}", f(0.0), f(8.0), f(4.0))
}

impl Look {
    /// Bilinmeyen veya eksik alan varsayılana döner.
    pub fn read(v: Option<&Value>) -> Look {
        let get = |k: &str| v.and_then(|v| v[k].as_str()).unwrap_or("");
        let theme = THEMES.iter().position(|t| t.id == get("theme")).unwrap_or(0);
        Look { theme, accent: ACCENTS.iter().position(|a| a.0 == get("accent")).or(ACCENTS.iter().position(|a| a.0 == THEMES[theme].accent)).unwrap_or(0),
            keys: KEYS.iter().position(|k| k.0 == get("keys")).unwrap_or(0), corners: CORNERS.iter().position(|c| c.0 == get("corners")).unwrap_or(1) }
    }

    /// Cihazdan gelen seçim: her alan listeden olmalı.
    pub fn check(v: &Value) -> Result<Look, String> {
        let l = Look::read(Some(v));
        let s = l.save();
        if ["theme", "accent", "keys", "corners"].iter().all(|k| v[*k] == s[*k]) { Ok(l) } else { Err("Geçersiz görünüm".into()) }
    }

    pub fn save(self) -> Value { json!({ "theme": THEMES[self.theme].id, "accent": ACCENTS[self.accent].0, "keys": KEYS[self.keys].0, "corners": CORNERS[self.corners].0 }) }

    /// Panelin bildiği hali. `css` değişince panel stil dosyasını yeniler.
    pub fn view(self) -> Value {
        let (t, mut v) = (&THEMES[self.theme], self.save());
        v["css"] = format!("{}-{}-{}", t.id, ACCENTS[self.accent].0, CORNERS[self.corners].0).into();
        v["hue"] = t.hue.into();
        v["sat"] = t.sat.into();
        v["dim"] = t.dim.into();
        v["bg"] = self.color("#0a0d12").into();
        v
    }

    fn color(self, c: &str) -> String {
        let (t, main) = (&THEMES[self.theme], ACCENTS[self.accent].2);
        let ((h, s, l), (ah, sat, _)) = (hsl(c), hsl(main));
        if t.id == "konsol" {
            match c {
                "#ffb45e" if main == "#7fdc94" => return "#99e3be".into(),
                "#0a0d12" => return "#151618".into(),
                "#10141b" | "#181e28" => return "#1e2023".into(),
                "#252c37" | "#293242" => return "#292b2f".into(),
                _ => (),
            }
        }
        if t.id == "popart" {
            return match c {
                "#ffb45e" if main == "#ffb45e" => "#ffda16".into(),
                "#ffb45e" => main.into(),
                "#21160b" | "#ffc47f" | "#ffc27b" | "#ffbe72" | "#ffc686" | "#98623b" => "#16130f".into(),
                "#35291e" | "#362817" => "#ffe595".into(),
                _ if (200.0..=235.0).contains(&h) => match l {
                    x if x < 0.10 => "#f8e7ca",
                    x if x < 0.16 => "#fff5e2",
                    x if x < 0.35 => "#efdcbb",
                    x if x < 0.82 => "#45392e",
                    _ => "#100f0d",
                }.into(),
                _ => c.into(),
            };
        }
        if t.id == "zen" {
            let accent = if main == "#7fdc94" { "#285324".to_string() }
                else if sat < 0.25 { "#333832".to_string() } else { hex(ah, 0.53, 0.27) };
            return match c {
                "#ffb45e" | "#ffc47f" | "#ffc27b" | "#ffbe72" | "#ffc686" | "#98623b" => accent,
                "#21160b" | "#ffdaab" => "#fffdf5".into(),
                "#35291e" | "#362817" => "#e3ebd8".into(),
                "#0a0d12" | "#10141b" => "#f6eddf".into(),
                "#181e28" | "#252c37" => "#fff9ef".into(),
                _ if (200.0..=235.0).contains(&h) => match l {
                    x if x < 0.19 => "#f4ebdc",
                    x if x < 0.34 => "#e5daca",
                    x if x < 0.50 => "#857d70",
                    x if x < 0.82 => "#524f45",
                    _ => "#191d17",
                }.into(),
                _ => c.into(),
            };
        }
        let full = sat.min(1.0);
        match c {
            "#ffb45e" => main.into(),
            "#21160b" => hex(ah, full * 0.5, 0.085),
            "#ffdaab" => hex(ah, full, 0.9),
            "#ffc47f" | "#ffc27b" | "#ffbe72" | "#ffc686" => hex(ah, full, 0.78),
            "#98623b" | "#bf6922" => hex(ah, full * 0.45, 0.42),
            "#35291e" | "#362817" => hex(ah, full * 0.35, 0.16 * t.dim.min(1.0)),
            _ if (200.0..232.0).contains(&h) => hex(t.hue, s * t.sat, if l < 0.5 { l * t.dim } else { l }),
            _ => c.into(), // durum renkleri (kayıt, uyarı, etkin) her temada aynıdır
        }
    }

    // Resolve the same semantic colors for the tablet, desktop and local tools.
    // Produce literal CSS values for older WebKit versions.
    pub fn surfaces(self, template: &str) -> String {
        let t = &THEMES[self.theme];
        // Canvas, card, raised control, ink, secondary text, default accent.
        let (base, card, raised, ink, sub, default) = match t.id {
            "gece" => ("#0d1626","#19283c","#23364e","#edf2fa","#b6c3d8","#95bcf1"),
            "siyah" => ("#000000","#141618","#222528","#e7ebed","#b2b7bb","#d9dede"),
            "sade" => ("#202327","#303439","#3d4248","#f1f3f5","#c5cad0","#d3dae2"),
            "orman" => ("#101d1c","#1b302d","#25403a","#e8f3e9","#adc8bf","#98d5b4"),
            "mor" => ("#191724","#292439","#39304e","#f1edfa","#c3bcd5","#c3aff0"),
            "kahve" => ("#211b18","#352b25","#48382d","#f4e9df","#d0bfb2","#edb892"),
            "zen" => ("#eee9df","#fff9ee","#e6dfd2","#232b27","#51594f","#38604e"),
            "panda" => ("#11201b","#20372c","#2a4738","#f3f4e4","#c2d3bf","#b8d99c"),
            "popart" => ("#efe7d9","#fff9ee","#e8ddca","#292421","#5f5145","#95372d"),
            "ag" => ("#0b1424","#18263b","#223653","#f1f4fc","#b2c2d9","#aac6fa"),
            "reaktor" => ("#10151b","#202831","#2c3642","#eff3f4","#b4c0c9","#8fd3df"),
            "konsol" => ("#151618","#1e2023","#292b2f","#f3f4f4","#b5bac2","#99e3be"),
            _ => ("#11171e","#1e2731","#293442","#eff3f5","#b8c3d0","#f0bc84"),
        };
        let light = matches!(t.id, "zen" | "popart");
        let (key, _, color) = ACCENTS[self.accent];
        let accent = if key == t.accent { default.to_string() } else if light {
            let (h,s,_) = hsl(color);
            hex(h, s.min(0.58), 0.245)
        } else { color.to_string() };
        let (selected, on) = match t.id {
            "popart" if key == t.accent => ("#ffda38", "#241f1c"),
            "ag" if key == t.accent => ("#a51936", "#fff6f4"),
            "reaktor" if key == t.accent => ("#842238", "#ffe2ad"),
            _ => (accent.as_str(), if light { "#ffffff" } else { "#10171b" }),
        };
        template.replace("@canvas@",base).replace("@card@",card).replace("@raised@",raised)
            .replace("@ink@",ink).replace("@sub@",sub).replace("@accent@",&accent)
            .replace("@chosen@",selected).replace("@on@",on)
            .replace("@line@",if light { "rgba(48,39,23,.20)" } else { "rgba(215,228,240,.14)" })
            .replace("@danger@",if light { "#a22f20" } else { "#ffb5a6" })
            .replace("@warn@",if light { "#8a4310" } else { "#ffb48c" })
            .replace("@alertbg@",if light { "#f8e5df" } else { "#462831" })
            .replace("@scheme@",if light { "light" } else { "dark" })
    }

    pub fn paint(self, css: &str) -> String {
        let mut out = String::with_capacity(css.len() + 64);
        let mut rest = css;
        while let Some(i) = rest.find('#') {
            out.push_str(&rest[..i]);
            rest = &rest[i..];
            let n = rest[1..].bytes().take_while(u8::is_ascii_hexdigit).count();
            let whole = n == 6 && !rest[7..].starts_with(|c: char| c.is_alphanumeric() || c == '-');
            if whole { out += &self.color(&rest[..7]); rest = &rest[7..]; } else { out.push('#'); rest = &rest[1..]; }
        }
        out.push_str(rest);
        if THEMES[self.theme].id == "zen" { out.push_str(include_str!("../web/zen.css")); }
        let id = THEMES[self.theme].id;

        if matches!(id, "popart" | "ag" | "reaktor") {
            out.push_str(include_str!("../web/heroes.css"));
        }
        out.push_str(&self.surfaces(concat!(include_str!("../web/konsol.css"), "\n", include_str!("../web/surfaces.css"))));
        let scale = CORNERS[self.corners].2;
        if scale == 1.0 { return out; }
        out.split("border-radius: ").enumerate().map(|(i, part)| {
            if i == 0 { return part.to_string(); }
            let n = part.bytes().take_while(u8::is_ascii_digit).count();
            let px: f64 = part[..n].parse().unwrap_or(0.0);
            if part[n..].starts_with("px") && px >= 8.0 { format!("border-radius: {}{}", (px * scale).round(), &part[n..]) } else { format!("border-radius: {part}") }
        }).collect()
    }

    /// Adresteki "tema-vurgu-köşe"; tanınmazsa ayarlardaki görünüm.
    pub fn from_css(self, key: &str) -> Look {
        let p: Vec<&str> = key.split('-').collect();
        if p.len() != 3 { return self; }
        Look::read(Some(&json!({ "theme": p[0], "accent": p[1], "corners": p[2] })))
    }
}

/// Düzenleme ekranındaki seçenekler.
pub fn choices() -> Value {
    json!({
        "themes": THEMES.iter().map(|t| { let l = Look::read(Some(&json!({ "theme": t.id }))); json!([t.id, t.name, l.surfaces("@canvas@"), l.surfaces("@raised@"), l.surfaces("@chosen@"), t.accent]) }).collect::<Vec<_>>(),
        "accents": ACCENTS.iter().map(|a| json!([a.0, a.1, a.2])).collect::<Vec<_>>(),
        "keys": KEYS.iter().map(|k| json!([k.0, k.1])).collect::<Vec<_>>(),
        "corners": CORNERS.iter().map(|c| json!([c.0, c.1])).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn light(c: &str) -> f64 {
        let p = |i: usize| { let v = u8::from_str_radix(&c[i..i + 2], 16).unwrap() as f64 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
        0.2126 * p(1) + 0.7152 * p(3) + 0.0722 * p(5)
    }
    fn contrast(a: &str, b: &str) -> f64 { let (a, b) = (light(a), light(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
    #[test]
    fn every_look_is_readable() {
        for theme in 0..THEMES.len() { for accent in 0..ACCENTS.len() {
            let l = Look { theme, accent, keys: 0, corners: 1 };
            for (ink, ground) in [("#f5f7fb", "#181e28"), ("#b8c3d3", "#181e28"), ("#b8c3d3", "#10141b"), ("#e1e8f4", "#293242"), ("#adbbcf", "#181e28"), ("#9caac0", "#0d1119"),
                ("#21160b", "#ffb45e"), ("#ffc47f", "#252c37"), ("#ffc686", "#181e28"), ("#f5f7fb", "#35291e")] {
                let c = contrast(&l.color(ink), &l.color(ground));
                assert!(c >= 4.5, "{} {} {ink} {ground} {c:.2}", THEMES[theme].id, ACCENTS[accent].0);
            }
        } }
    }
    #[test]
    fn illustrated_themes_round_trip() {
        for id in ["popart", "ag", "reaktor"] {
            for (accent, _, _) in ACCENTS {
                for (keys, _) in KEYS {
                    for (corners, _, _) in CORNERS {
                        let v = json!({"theme":id,"accent":accent,"keys":keys,"corners":corners});
                        let look = Look::check(&v).unwrap();
                        assert_eq!(look.save(), v);
                        let key = look.view()["css"].as_str().unwrap().to_owned();
                        let css = Look::read(None).from_css(&key).paint(".key { border-radius: 18px; }");
                        assert!(css.contains(&format!("[data-theme={id}]")));
                        // Offline status may target #deck, but themes must not reserve a header.
                        assert!(!css.contains("data-banner"));
                        for rule in css.split('}') {
                            if let Some((selector, body)) = rule.split_once('{') {
                                if selector.trim() == "#deck" || selector.trim() == ".grid" {
                                    assert!(!body.contains("padding-top") && !body.contains("content:"));
                                }
                            }
                        }
                        assert!(css.contains(&format!("/{id}.svg")));
                        assert!(!include_str!("../web/app.js").contains("data-banner"));
                        assert!(!css.contains("@selected@") && !css.contains("@accent@") && !css.contains("@ink@"));
                        let radius = match *corners { "keskin" => 6, "yuvarlak" => 28, _ => 18 };
                        assert!(css.contains(&format!("border-radius: {radius}px")));
                    }
                }
            }
        }
        assert!(!Look::read(None).paint("").contains("[data-theme=reaktor]"));
    }
    #[test]
    fn shared_controls_track_accents() {
        let l = Look::read(Some(&json!({"theme":"konsol"})));
        assert_eq!(l.view()["css"], "konsol-yesil-yumusak");
        assert!(l.paint("").contains("#99e3be"));
        let blue = l.from_css("konsol-mavi-keskin").paint("");
        assert!(blue.contains("#7fb8ff") && !blue.contains("@accent@"));
        assert!(blue.contains(".console-mix"));
        for theme in 0..THEMES.len() {
            for accent in 0..ACCENTS.len() {
                let l = Look { theme, accent, keys:0, corners:1 };
                let css = l.paint("");
                assert!(css.contains(".console-mix") && !css.contains("@accent@"));
                for (a,b) in [("@ink@","@card@"),("@sub@","@card@"),("@accent@","@card@"),("@on@","@chosen@"),("@danger@","@alertbg@"),("@danger@","@card@"),("@warn@","@card@")] {
                    assert!(contrast(&l.surfaces(a), &l.surfaces(b)) >= 4.5, "{} {} {a} {b}", THEMES[theme].id, ACCENTS[accent].0);
                }
            }
        }
    }
    #[test]
    fn default_look_is_the_file_itself() {
        let css = include_str!("../web/style.css");
        let near = |a: &str, b: &str| a.split('#').zip(b.split('#')).all(|(x, y)| x.len() == y.len());
        assert!(near(&Look::read(None).paint(css)[..css.len()], css));
        assert_eq!(Look::read(None).color("#ffb45e"), "#ffb45e");
        assert_eq!(Look::read(None).color("#b91f3e"), "#b91f3e");
        let sharp = Look::read(Some(&json!({ "corners": "keskin" }))).paint("a{border-radius: 18px}#deck{border-radius: 50%;border-radius: 2px}");
        assert!(sharp.starts_with("a{border-radius: 6px}#deck{border-radius: 50%;border-radius: 2px}"));
        assert!(Look::check(&json!({ "theme": "gece", "accent": "mavi", "keys": "dolu", "corners": "keskin" })).is_ok());
        assert!(Look::check(&json!({ "theme": "gece", "accent": "}body{", "keys": "dolu", "corners": "keskin" })).is_err());
    }
}
