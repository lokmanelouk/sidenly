//! Cities of the whole world, and what each country does its own way: how the prayer times are worked out, and its holidays.
use crate::{lang, net, prayer::{plain, City, CITIES}};
use std::{cell::RefCell, collections::HashMap, sync::OnceLock};

/// How the times are worked out: the angles of the sun for Fajr and Isha, or minutes after Maghrib for Isha, and minutes that are added.
pub struct Method { pub name: &'static str, pub fajr: f64, pub isha: f64, pub late: i64, pub low: f64, pub plus: [i64; 5], lands: &'static str }
const fn m(name: &'static str, fajr: f64, isha: f64, late: i64, plus: [i64; 5], lands: &'static str) -> Method { Method { name, fajr, isha, late, low: 0.833, plus, lands } }
pub const METHODS: [Method; 16] = [
    m("Muslim World League", 18.0, 17.0, 0, [0; 5], ""),
    m("Morocco", 19.0, 17.0, 0, [0, 5, 0, 5, 0], "MA"),
    m("Algeria", 18.0, 17.0, 0, [0; 5], "DZ"),
    m("Tunisia", 18.0, 18.0, 0, [0; 5], "TN"),
    m("Egypt", 19.5, 17.5, 0, [0; 5], "EG SD LY SY LB IQ PS"),
    m("Umm al-Qura, Mecca", 18.5, 0.0, 90, [0; 5], "SA YE"),
    m("Dubai", 18.2, 18.2, 0, [0, 3, 0, 3, 0], "AE"),
    m("Kuwait", 18.0, 17.5, 0, [0; 5], "KW"),
    m("Qatar", 18.0, 0.0, 90, [0; 5], "QA"),
    m("Gulf", 19.5, 0.0, 90, [0; 5], "BH OM"),
    m("Jordan", 18.0, 18.0, 0, [0, 0, 0, 5, 0], "JO"),
    m("Turkey", 18.0, 17.0, 0, [0, 5, 4, 7, 0], "TR"),
    m("Karachi", 18.0, 18.0, 0, [0; 5], "PK IN BD AF"),
    m("Southeast Asia", 20.0, 18.0, 0, [0; 5], "SG MY BN ID"),
    m("France", 12.0, 12.0, 0, [0; 5], "FR"),
    m("North America", 15.0, 15.0, 0, [0; 5], "US CA"),
];
/// The one a country uses. Where there is none of its own, the one of most of the world.
pub fn method_of(land: &str) -> &'static Method { METHODS.iter().find(|m| m.lands.split(' ').any(|l| l == land && !l.is_empty())).unwrap_or(&METHODS[0]) }
/// Where Asr is mostly prayed later, when a shadow is twice as long as the thing itself.
pub fn hanafi(land: &str) -> bool { matches!(land, "PK" | "IN" | "BD" | "AF" | "UZ" | "KZ" | "KG" | "TJ" | "TM") }

/// A country with its big cities, so one can choose without the internet.
pub struct Country { pub land: &'static str, pub name: &'static str, ar: &'static str, pub flag: usize, pub cities: Vec<&'static City> }
impl Country { pub fn title(&self) -> &'static str { if lang::ar() { self.ar } else { lang::find(&format!("land {}", self.land)).unwrap_or(self.name) } } }
fn own(s: String) -> &'static str { Box::leak(s.into_boxed_str()) }
/// All countries, in the order of the alphabet.
pub fn world() -> &'static [Country] {
    static ALL: OnceLock<Vec<Country>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = vec![Country { land: "MA", name: "Morocco", ar: "المغرب", flag: 0, cities: CITIES.iter().collect() }];
        for l in include_str!("../assets/world.txt").lines() {
            let v: Vec<&'static str> = l.trim().split('|').collect();
            match v[..] {
                [land, name, ar] => all.push(Country { land, name, ar, flag: all.len(), cities: vec![] }),
                [name, ar, lat, lng] => if let (Some(c), Ok(y), Ok(x)) = (all.last_mut(), lat.parse(), lng.parse()) {
                    let key = own(format!("{name}|{}|{}|{lat}|{lng}|", c.land, c.name));
                    c.cities.push(Box::leak(Box::new(City { key, name, ar, land: c.land, country: c.name, region: "", lat: y, lng: x })));
                },
                _ => {}
            }
        }
        all.sort_by_cached_key(|c| plain(c.name)); all
    })
}
pub fn country(land: &str) -> Option<&'static Country> { let land = match land { "EH" => "MA", "IL" => "PS", l => l }; world().iter().find(|c| c.land == land) }
/// The countries that fit some words, in the order of the alphabet of the language. The one that is chosen stands first.
pub fn countries(words: &str, first: &str) -> Vec<&'static Country> {
    let w = plain(words.trim());
    let mut all: Vec<&Country> = world().iter().filter(|c| fits(c.name, &w) || fits(c.ar, &w) || fits(c.title(), &w)).collect();
    all.sort_by_cached_key(|c| (c.land != first, plain(c.title()))); all
}
/// Whether a name, or one of its words, begins like this.
fn fits(name: &str, w: &str) -> bool { let n = plain(name); n.starts_with(w) || n.split([' ', '-']).any(|p| p.starts_with(w) || p.strip_prefix("ال").is_some_and(|p| p.starts_with(w))) }
fn close(c: &City, land: &str, lat: f64, lng: f64, far: f64) -> bool { c.land == land && (c.lat - lat).abs() < far && (c.lng - lng).abs() < far }
/// The key of a place somebody else named: of a city of the list when that is near.
pub fn place(name: &str, land: &str, lat: f64, lng: f64, region: &str) -> Option<String> {
    let c = country(land)?;
    let near = c.cities.iter().filter(|x| close(x, c.land, lat, lng, 0.12)).min_by(|a, b| { let q = |x: &City| (x.lat - lat).powi(2) + (x.lng - lng).powi(2); q(a).total_cmp(&q(b)) });
    Some(near.map_or_else(|| format!("{name}|{}|{}|{lat:.4}|{lng:.4}|{region}", c.land, c.name), |x| x.key.into()))
}

thread_local! { static SEEN: RefCell<HashMap<String, &'static City>> = RefCell::new(HashMap::new()); }
/// The city that is written in the settings: a name from the list, or everything about one that was found online.
pub fn known(key: &str) -> Option<&'static City> {
    if let Some(c) = CITIES.iter().find(|c| c.key == key) { return Some(c); }
    if let Some(c) = key.split('|').nth(1).and_then(country).and_then(|c| c.cities.iter().find(|c| c.key == key)) { return Some(c); }
    if let Some(c) = SEEN.with(|s| s.borrow().get(key).copied()) { return Some(c); }
    let v: Vec<&str> = key.split('|').collect();
    let [name, land, country, lat, lng, region] = v[..] else { return None };
    let (lat, lng) = (lat.parse::<f64>().ok()?, lng.parse::<f64>().ok()?);
    if name.is_empty() || land.len() != 2 || !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lng) { return None; }
    // they are few, and stay until the app is closed
    let own = |s: &str| own(s.into());
    let c: &'static City = Box::leak(Box::new(City { key: own(key), name: own(name), ar: "", land: own(land), country: own(country), region: own(region), lat, lng }));
    SEEN.with(|s| s.borrow_mut().insert(key.into(), c));
    Some(c)
}

/// Asks for the cities with a name. `None` when there was no answer. The keys are what `known` reads.
pub fn find(words: &str, code: &str) -> Option<Vec<String>> {
    let name: String = words.trim().bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    net::get("geocoding-api.open-meteo.com", &format!("/v1/search?name={name}&count=10&language={code}&format=json")).map(|t| read(&t))
}
fn read(t: &str) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for part in t.split("{\"id\":").skip(1) {
        let word = |k: &str| part.find(&format!("\"{k}\":\"")).map(|i| text(&part[i + k.len() + 4..])).unwrap_or_default();
        let num = |k: &str| part.find(&format!("\"{k}\":")).and_then(|i| part[i + k.len() + 3..].split([',', '}']).next()?.trim().parse::<f64>().ok());
        let (Some(lat), Some(lng)) = (num("latitude"), num("longitude")) else { continue };
        // no airports and mountains
        if !word("feature_code").starts_with("PPL") { continue; }
        let (mut land, mut country, name) = (word("country_code"), word("country"), word("name"));
        if let ("EH" | "IL", Some(c)) = (land.as_str(), self::country(&land)) { land = c.land.into(); country = c.name.into(); }
        let key = format!("{name}|{land}|{country}|{lat:.4}|{lng:.4}|{}", word("admin1"));
        if !all.contains(&key) { all.push(key); }
    }
    all
}
/// A text of JSON up to its end, without the signs that have a meaning in the settings.
pub fn text(s: &str) -> String {
    let (mut out, mut c) = (String::new(), s.chars());
    while let Some(x) = c.next() {
        let x = match x {
            '"' => break,
            '\\' => match c.next() { Some('u') => { let h: String = c.by_ref().take(4).collect(); u32::from_str_radix(&h, 16).ok().and_then(char::from_u32).unwrap_or(' ') } Some('n' | 't' | 'r') => ' ', Some(x) => x, None => break },
            x => x,
        };
        if x != '|' && !x.is_control() && out.chars().count() < 60 { out.push(x); }
    }
    out.trim().into()
}
/// The cities of the list that fit some words, or lie in a country with that name. Those of one's own country stand first.
pub fn near(words: &str, home: &str) -> Vec<&'static City> {
    let w = plain(words.trim());
    if w.is_empty() { return vec![]; }
    let mut all = crate::prayer::search(words);
    let long = w.chars().count() > 3;
    for c in world() {
        let whole = long && (fits(c.name, &w) || fits(c.ar, &w) || fits(c.title(), &w));
        for x in &c.cities { if (whole || c.land != "MA" && (fits(x.name, &w) || fits(x.ar, &w)) || lang::local() && fits(x.title(), &w)) && !all.iter().any(|a| a.key == x.key) { all.push(x); } }
    }
    // a name that begins so comes before one that has it somewhere
    all.sort_by_cached_key(|c| (!(plain(c.name).starts_with(&w) || plain(c.title()).starts_with(&w)), c.land != home));
    all.truncate(40); all
}
/// Those that were found online and are not in the list yet.
pub fn others(list: &[&'static City], online: &[&'static City]) -> Vec<&'static City> { online.iter().copied().filter(|o| !list.iter().any(|c| close(c, o.land, o.lat, o.lng, 0.1))).collect() }
/// The country and the part of it, for telling two cities with one name apart.
pub fn whole(c: &City) -> String {
    let land = country(c.land).map_or(c.country, |l| l.title());
    if c.region.is_empty() || plain(c.region) == plain(c.name) { return land.to_string(); }
    format!("{}{}{land}", c.region, lang::comma())
}

/// The name of a country in the address of its public calendar. Some have an old name; "sa" is South Africa.
pub fn calendar(land: &str) -> String {
    const OLD: [(&str, &str); 46] = [("US", "usa"), ("GB", "uk"), ("FR", "french"), ("DE", "german"), ("ES", "spain"), ("IT", "italian"), ("NL", "dutch"), ("SE", "swedish"), ("NO", "norwegian"), ("DK", "danish"), ("FI", "finnish"), ("PL", "polish"),
        ("PT", "portuguese"), ("RO", "romanian"), ("RU", "russian"), ("UA", "ukrainian"), ("GR", "greek"), ("HU", "hungarian"), ("CZ", "czech"), ("SK", "slovak"), ("SI", "slovenian"), ("HR", "croatian"), ("BG", "bulgarian"), ("AT", "austrian"),
        ("IE", "irish"), ("LV", "latvian"), ("LT", "lithuanian"), ("TR", "turkish"), ("SA", "saudiarabian"), ("ZA", "sa"), ("IN", "indian"), ("ID", "indonesian"), ("MY", "malaysia"), ("SG", "singapore"), ("PH", "philippines"), ("VN", "vietnamese"),
        ("CN", "china"), ("HK", "hong_kong"), ("TW", "taiwan"), ("JP", "japanese"), ("KR", "south_korea"), ("AU", "australian"), ("NZ", "new_zealand"), ("CA", "canadian"), ("MX", "mexican"), ("BR", "brazilian")];
    OLD.iter().find(|o| o.0 == land).map_or_else(|| land.to_ascii_lowercase(), |o| o.1.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dates::to_days, prayer::times};
    const PARIS: &str = r#"{"results":[{"id":2988507,"name":"Paris","latitude":48.85341,"longitude":2.3488,"elevation":42.0,"feature_code":"PPLC","country_code":"FR","admin1_id":3012874,"timezone":"Europe/Paris","postcodes":["75001","75020"],"country":"France","admin1":"\u00cele-de-France"},{"id":6,"name":"Paris | Airport","latitude":1.0,"longitude":2.0,"feature_code":"AIRP","country_code":"FR","country":"France"},{"id":7,"name":"Laayoune","latitude":27.1418,"longitude":-13.188,"feature_code":"PPLC","country_code":"EH","country":"Western Sahara"},{"id":9,"name":"Sefrou","latitude":33.8305,"longitude":-4.8353,"feature_code":"PPL","country_code":"MA","country":"Morocco"}]}"#;
    #[test]
    fn reads_the_answer() {
        let all = read(PARIS);
        assert_eq!(all, ["Paris|FR|France|48.8534|2.3488|Île-de-France", "Laayoune|MA|Morocco|27.1418|-13.1880|", "Sefrou|MA|Morocco|33.8305|-4.8353|"]);
        // those that are in the list are not there twice
        let online: Vec<_> = all.iter().filter_map(|k| known(k)).collect(); assert_eq!(others(&near("paris", "MA"), &online).len(), 2);
        let c = known(&all[0]).unwrap(); assert!(c.name == "Paris" && c.land == "FR" && whole(c) == "Île-de-France, France" && std::ptr::eq(c, known(&all[0]).unwrap()));
        assert!(known("Casablanca").unwrap().land == "MA" && known("Paris").is_none() && known("a|FR|b|x|1|").is_none() && known("a|FR|b|99|1|").is_none() && read("{}").is_empty() && read("").is_empty());
        assert_eq!(text("a\\\"b|c\\u0041\" x"), "a\"bcA");
    }
    #[test]
    fn the_whole_world() {
        assert!(world().len() > 190 && world().iter().all(|c| !c.cities.is_empty() && c.land.len() == 2 && lang::from_right(c.ar)));
        let mut keys = std::collections::HashSet::new();
        for c in world().iter().flat_map(|c| &c.cities) { assert!(keys.insert(c.key) && known(c.key).is_some_and(|k| k.key == c.key) && c.lat.abs() < 72.0 && c.lng.abs() <= 180.0, "{}", c.key); }
        for (land, cap, lat, lng) in [("SA", "Medina", 24.47, 39.61), ("FR", "Lyon", 45.75, 4.85), ("US", "Washington", 38.9, -77.04), ("AU", "Perth", -31.95, 115.86), ("BR", "Salvador", -12.97, -38.5), ("ES", "Valencia", 39.47, -0.38), ("VE", "Valencia", 10.16, -68.0), ("LB", "Tripoli", 34.43, 35.84)] {
            let c = country(land).unwrap().cities.iter().find(|c| c.name == cap).unwrap(); assert!((c.lat - lat).abs() < 0.1 && (c.lng - lng).abs() < 0.1, "{cap}");
        }
        assert!(country("IL").unwrap().land == "PS" && countries("israel", "").is_empty() && near("jerusalem", "")[0].land == "PS"); assert_eq!(place("x", "IL", 32.82, 34.99, "").unwrap(), "Haifa|PS|Palestine|32.818|34.989|");
        assert_eq!(countries("", "FR")[0].land, "FR"); assert_eq!(countries("emirates", "")[0].land, "AE"); assert_eq!(countries("سعود", "")[0].land, "SA");
        assert!(near("france", "").iter().all(|c| c.land == "FR") && near("مكة", "")[0].name == "Mecca" && near("tripoli", "LB")[0].land == "LB" && near("cas", "MA")[0].name == "Casablanca");
    }
    #[test]
    fn every_country_has_its_rules() {
        assert_eq!(["MA", "FR", "GB", "", "SA", "ID"].map(|l| method_of(l).name), ["Morocco", "France", "Muslim World League", "Muslim World League", "Umm al-Qura, Mecca", "Southeast Asia"]);
        assert_eq!(["MA", "FR", "ZA", "SA"].map(calendar), ["ma", "french", "sa", "saudiarabian"]);
    }
    /// Against api.aladhan.com, a minute more or less.
    #[test]
    fn times_around_the_world() {
        let (summer, winter) = (to_days(2027, 6, 21), to_days(2026, 12, 25));
        for (key, day, utc, want) in [
            ("Paris|FR|x|48.8534|2.3488|", summer, 2.0, ["04:13", "13:52", "18:10", "21:58", "23:32"]), ("London|GB|x|51.5085|-0.1257|", summer, 1.0, ["02:31", "13:02", "17:25", "21:21", "23:27"]),
            ("London|GB|x|51.5085|-0.1257|", winter, 0.0, ["06:01", "12:01", "13:39", "15:56", "17:53"]), ("Karachi|PK|x|24.8608|67.0104|", winter, 5.0, ["05:52", "12:32", "16:14", "17:50", "19:11"]),
            ("Mecca|SA|x|21.4266|39.8261|", winter, 3.0, ["05:34", "12:21", "15:25", "17:46", "19:16"]), ("Istanbul|TR|x|41.0138|28.9497|", winter, 3.0, ["06:48", "13:09", "15:27", "17:48", "19:15"]),
            ("New York|US|x|40.7143|-74.006|", summer, -4.0, ["03:45", "12:58", "16:58", "20:31", "22:11"]), ("Cairo|EG|x|30.0626|31.2497|", winter, 2.0, ["05:16", "11:55", "14:43", "17:01", "18:25"]),
            ("Jakarta|ID|x|-6.2146|106.8451|", winter, 7.0, ["04:13", "11:53", "15:20", "18:07", "19:23"]), ("Algiers|DZ|x|36.7525|3.042|", winter, 1.0, ["06:25", "12:48", "15:19", "17:37", "19:05"]),
            ("Tunis|TN|x|36.819|10.1658|", winter, 1.0, ["05:57", "12:19", "14:51", "17:09", "18:42"]), ("Dubai|AE|x|25.0772|55.3093|", winter, 4.0, ["05:39", "12:22", "15:16", "17:39", "18:59"]),
            ("Oslo|NO|x|59.9127|10.7461|", summer, 2.0, ["02:21", "13:19", "18:00", "22:44", "24:12"]),
        ] {
            let got = times(day, known(key).unwrap(), utc);
            let far = std::array::from_fn::<i64, 5, _>(|k| { let (h, m) = want[k].split_once(':').unwrap(); got[k] - h.parse::<i64>().unwrap() * 60 - m.parse::<i64>().unwrap() });
            assert!(far.iter().all(|d| d.abs() <= 1), "{key} {far:?}");
        }
        // where the sun does not set in summer or rise in winter, there are still five times in their order
        for d in [summer, winter] { let t = times(d, known("Tromso|NO|x|69.6489|18.9551|").unwrap(), 1.0); assert!(t.windows(2).all(|w| w[0] <= w[1]) && t[0] > -60 && t[4] < 1560, "{t:?}"); }
    }
    /// The real services; only when asked for.
    #[test]
    #[ignore]
    fn asks_online() {
        assert!(find("São Paulo", "en").unwrap()[0].starts_with("São Paulo|BR|Brazil")); assert!(find("باريس", "ar").unwrap()[0].contains("|FR|"));
        assert!(find("qqqxxzz", "en").unwrap().is_empty());
    }
}
