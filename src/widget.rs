//! Sayfalara konan widget'lar. Görünüşleri `web/widgets.js` içindedir; burada adları ve ayarları denetlenir.
use crate::pc;

/// (kimlik, görünen ad)
pub const WIDGETS: &[(&str, &str)] = &[
    ("saat", "Saat"), ("hava", "Hava durumu"), ("muzik", "Çalan şarkı"), ("ses", "Ses"), ("liste", "Yapılacaklar"), ("sayac", "Odak sayacı"),
    ("sistem", "Bilgisayar özeti"), ("olcum", "Ölçüm grafiği"), ("takvim", "Takvim"), ("not", "Hızlı not"), ("obs", "OBS durumu"), ("sesli", "Micup kanalları"), ("gonder", "Bilgisayara gönder"), ("fare", "Dokunmatik fare"), ("bosluk", "Boşluk"),
];
pub const COLORS: &[&str] = &["gri", "kirmizi", "turuncu", "sari", "yesil", "turkuaz", "mavi", "mor", "pembe"];

pub fn name(id: &str) -> Option<&'static str> { WIDGETS.iter().find(|w| w.0 == id).map(|w| w.1) }

/// Hava durumunun yeri: "Ankara|39.92|32.85".
pub fn place(option: &str) -> Option<(f64, f64)> {
    let p: Vec<&str> = option.split('|').collect();
    let [name, lat, lon] = p[..] else { return None };
    let (lat, lon) = (lat.parse::<f64>().ok()?, lon.parse::<f64>().ok()?);
    (!name.is_empty() && lat.abs() <= 90.0 && lon.abs() <= 180.0).then_some((lat, lon))
}

pub fn check(id: &str, option: &str) -> bool {
    match id {
        "saat" => ["", "saniye", "ibre"].contains(&option),
        "hava" => option.is_empty() || place(option).is_some(),
        "ses" => ["", "hepsi"].contains(&option),
        "sayac" => option.parse::<u32>().is_ok_and(|m| (1..=180).contains(&m)),
        "olcum" => pc::METRICS.iter().any(|m| m.0 == option),
        _ => name(id).is_some() && option.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options() {
        for (id, o) in [("saat", ""), ("saat", "ibre"), ("hava", ""), ("hava", "Ankara|39.92|32.85"), ("sayac", "25"), ("olcum", "cpu"), ("takvim", ""), ("not", ""), ("obs", ""), ("sesli", ""), ("fare", "")] { assert!(check(id, o), "{id} {o}"); }
        for (id, o) in [("saat", "x"), ("hava", "Ankara"), ("hava", "A|95|1"), ("hava", "A|nan|1"), ("sayac", "0"), ("sayac", ""), ("olcum", ""), ("takvim", "x"), ("yok", "")] { assert!(!check(id, o), "{id} {o}"); }
    }
}
