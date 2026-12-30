//! Prayer times worked out on this PC. How each country does it is in `places.rs`; Morocco's cities are here.
/// `key` is what the settings keep.
pub struct City { pub key: &'static str, pub name: &'static str, pub ar: &'static str, pub land: &'static str, pub country: &'static str, pub region: &'static str, pub lat: f64, pub lng: f64 }

const fn c(name: &'static str, lat: f64, lng: f64) -> City { City { key: name, name, ar: "", land: "MA", country: "Morocco", region: "", lat, lng } }
pub const CITIES: [City; 34] = [
    c("Casablanca", 33.5731, -7.5898), c("Rabat", 34.0209, -6.8416), c("Marrakesh", 31.6295, -7.9811), c("Fes", 34.0331, -5.0003),
    c("Tangier", 35.7595, -5.8340), c("Agadir", 30.4278, -9.5981), c("Meknes", 33.8935, -5.5473), c("Oujda", 34.6814, -1.9086),
    c("Kenitra", 34.2610, -6.5802), c("Tetouan", 35.5785, -5.3684), c("Safi", 32.2994, -9.2372), c("El Jadida", 33.2316, -8.5007),
    c("Nador", 35.1681, -2.9335), c("Beni Mellal", 32.3373, -6.3498), c("Laayoune", 27.1253, -13.1625), c("Dakhla", 23.6848, -15.9580),
    c("Al Hoceima", 35.2517, -3.9372), c("Azrou", 33.4344, -5.2213), c("Berkane", 34.9200, -2.3200), c("Chefchaouen", 35.1688, -5.2636), c("Errachidia", 31.9314, -4.4266), c("Essaouira", 31.5125, -9.7700),
    c("Guelmim", 28.9870, -10.0574), c("Ifrane", 33.5267, -5.1102), c("Khouribga", 32.8811, -6.9063), c("Larache", 35.1932, -6.1557), c("Mohammedia", 33.6861, -7.3830), c("Ouarzazate", 30.9189, -6.8934),
    c("Salé", 34.0531, -6.7985), c("Settat", 33.0010, -7.6166), c("Taroudant", 30.4703, -8.8770), c("Taza", 34.2100, -4.0100), c("Tiznit", 29.6974, -9.7316), c("Zagora", 30.3324, -5.8384),
];

use crate::{lang, places::{self, Method}};
/// Small letters without accents, so "sale" finds Salé. Arabic letters that are often written in two ways become the same.
pub fn plain(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).filter(|c| !matches!(c, '\u{064B}'..='\u{065F}' | '\u{0640}' | '\u{0300}'..='\u{036F}')).map(|c| match c { 'أ' | 'إ' | 'آ' => 'ا', 'ى' => 'ي', 'ة' => 'ه', 'à'..='å' => 'a', 'ç' => 'c', 'è'..='ë' => 'e', 'ì'..='ï' => 'i', 'ò'..='ö' => 'o', 'ù'..='ü' => 'u', 'ş' => 's', 'ğ' => 'g', 'ı' => 'i', 'ñ' => 'n', c => c }).collect()
}
impl City {
    /// Its name in the language of the app.
    fn arabic(&self) -> &'static str { if self.ar.is_empty() { lang::arabic(self.name).unwrap_or(self.name) } else { self.ar } }
    pub fn title(&self) -> &'static str { match lang::code() {
        "en" => self.name,
        "ar" => self.arabic(),
        // few have an Urdu name; the Arabic ones can be read
        code => lang::find(&format!("city {} {}", self.land, self.name)).unwrap_or_else(|| if code == "ur" { self.arabic() } else { self.name }),
    } }
}
/// The cities whose name contains some words, in the order of the alphabet.
pub fn search(words: &str) -> Vec<&'static City> {
    let words = plain(words.trim());
    let mut all: Vec<&City> = CITIES.iter().filter(|c| plain(c.name).contains(&words) || lang::arabic(c.name).is_some_and(|a| plain(a).contains(&words))).collect();
    all.sort_by_cached_key(|c| plain(c.title()));
    all
}

pub const NAMES: [(&str, &str); 5] = [("Fajr", "الفجر"), ("Dhuhr", "الظهر"), ("Asr", "العصر"), ("Maghrib", "المغرب"), ("Isha", "العشاء")];

fn sun(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0).to_radians();
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let l = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).rem_euclid(360.0).to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();
    let ra = ((e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0).rem_euclid(24.0);
    let mut eqt = q / 15.0 - ra;
    if eqt > 12.0 { eqt -= 24.0 } else if eqt < -12.0 { eqt += 24.0 }
    ((e.sin() * l.sin()).asin(), eqt)
}

/// Minutes after midnight for Fajr, Dhuhr, Asr, Maghrib and Isha, as the country of the city does it.
pub fn times(day: i64, city: &City, utc_offset: f64) -> [i64; 5] { times_by(day, city, utc_offset, places::method_of(city.land), places::hanafi(city.land)) }
/// The same with a method one chose. With `later` Asr begins when a shadow is twice as long.
pub fn times_by(day: i64, city: &City, utc_offset: f64, how: &Method, later: bool) -> [i64; 5] {
    let jd = day as f64 + 2440587.5 - city.lng / 360.0;
    // where the sun does not rise or set that day, the nearest place counts where it does
    let lat = if city.lat.abs() + sun(jd + 0.5).0.to_degrees().abs() > 89.0 { city.lat.clamp(-65.0, 65.0) } else { city.lat }.to_radians();
    let noon = |t: f64| 12.0 - sun(jd + t / 24.0).1;
    let arc = |alt: f64, t: f64, side: f64| {
        let decl = sun(jd + t / 24.0).0;
        let x = (alt.sin() - decl.sin() * lat.sin()) / (decl.cos() * lat.cos());
        noon(t) + side * x.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
    };
    let shadow = if later { 2.0 } else { 1.0 };
    let asr = |t: f64| { let decl = sun(jd + t / 24.0).0; arc((1.0 / (shadow + (lat - decl).abs().tan())).atan(), t, 1.0) };
    let mut p = [5.0, 12.0, 15.0, 18.0, 19.0];
    let mut up = 6.0;
    for _ in 0..2 {
        up = arc((-0.833f64).to_radians(), up, -1.0);
        p = [arc((-how.fajr).to_radians(), p[0], -1.0), noon(p[1]), asr(p[2]), arc((-how.low).to_radians(), p[3], 1.0), arc((-how.isha).to_radians(), p[4], 1.0)];
    }
    // far in the north it never gets fully dark in summer: Fajr and Isha then take their part of the night
    let night = (24.0 - p[3] + up).max(0.0);
    p[0] = p[0].max(up - how.fajr / 60.0 * night);
    p[4] = p[4].min(p[3] + how.isha / 60.0 * night);
    // on Mecca's way Isha is later in Ramadan
    if how.late > 0 { p[4] = p[3] + if how.late == 90 && city.land == "SA" && crate::dates::hijri(day).is_some_and(|h| h.1 == 9) { 2.0 } else { how.late as f64 / 60.0 }; }
    let at = |h: f64, plus: i64| ((h + utc_offset - city.lng / 15.0) * 60.0).round() as i64 + plus;
    std::array::from_fn(|k| at(p[k], how.plus[k]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::to_days;
    #[test]
    fn finds_cities() {
        let names = |s: &str| search(s).iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names("sale"), ["Salé"]); assert_eq!(names(" CASA "), ["Casablanca"]); assert!(names("paris").is_empty()); assert_eq!(names("اكادير"), ["Agadir"]);
        let all = names(""); assert!(all.len() == 34 && all[0] == "Agadir" && all[33] == "Zagora");
        // all of them are in Morocco, each one once
        for c in &CITIES { assert!((23.0..36.0).contains(&c.lat) && (-17.0..-1.0).contains(&c.lng)); assert_eq!(all.iter().filter(|n| **n == c.name).count(), 1); }
    }
    #[test]
    fn like_the_online_service() {
        // api.aladhan.com, method 21 (Morocco); Asr for Tangier and Oujda from NOAA's sun formulas
        for (city, (y, m, d), want) in [
            ("Casablanca", (2026, 12, 25), ["05:58", "12:35", "15:10", "17:33", "18:52"]),
            ("Casablanca", (2027, 6, 21), ["03:30", "12:37", "16:16", "19:49", "21:21"]),
            ("Tangier", (2027, 3, 20), ["04:57", "12:36", "15:58", "18:40", "19:55"]),
            ("Oujda", (2027, 1, 15), ["05:41", "12:22", "15:01", "17:25", "18:43"]),
            ("Laayoune", (2027, 7, 5), ["04:26", "13:02", "16:26", "19:56", "21:17"]),
        ] {
            let c = CITIES.iter().find(|c| c.name == city).unwrap();
            let got = times(to_days(y, m, d), c, 0.0).map(|t| format!("{:02}:{:02}", t / 60, t % 60));
            assert_eq!(got, want, "{city} {y}-{m}-{d}");
        }
    }
}
