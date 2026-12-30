//! Settings and notes, holidays and weather. Everything is kept in a "data" folder beside the program.
use crate::{dates, net, places, prayer::City};
use std::{collections::BTreeMap, fs, io, path::{Path, PathBuf}, time::{Duration, SystemTime}};

pub use crate::tasks::Todo;

#[derive(Clone, PartialEq, Debug)]
pub struct Prefs { map: BTreeMap<&'static str, String>, pub todos: Vec<Todo>, pub notes: Vec<String>, /// One's own events: the day and the words.
    pub events: Vec<(i64, String)>,
    /// The file is there, but Windows could not read it. It is never written over until it has been read.
    pub unread: bool }

const DEFAULTS: [(&str, &str); 71] = [
    ("colour", "Blue"), ("hue", "210"), ("back", "Midnight"), ("back hue", "215"), ("cards", "Clear"), ("card hue", "205"), ("glass on", "yes"), ("glass", "Medium"), ("clear", "48"), ("corners", "Round"), ("reduced motion", "no"),
    ("look", "Night mosque"), ("look colour", "Style"), ("look hue", "210"), ("look pic", "yes"), ("look own", ""),
    ("style", "Glass"), ("picture", "None"), ("style picture", "None"), ("own picture", ""), ("own part", "0.5 0.5 1"), ("own pictures", ""), ("dim", "55"), ("soft", "2"),
    ("size", "Normal"), ("side", "Right"), ("height", "Full"), ("top was", "Both"), ("order", "clock prayers calendar notes"), ("show clock", "yes"), ("show weather", "yes"), ("show prayers", "yes"), ("show calendar", "yes"), ("show notes", "yes"), ("focus", "no"), ("sky", "no"), ("face", "Digits"),
    ("city", "Casablanca"), ("names", "Arabic"), ("adjust", "0 0 0 0 0"), ("method", "Automatic"), ("asr", "Standard"), ("jumuah", "yes"), ("jumuah early", "Off"),
    ("calendar", "Gregorian"), ("both dates", "yes"), ("hijri", "One day earlier"), ("week", "Monday"), ("marks", "yes"),
    ("remind", "10 min"), ("remind start", "yes"), ("remind for", "yes yes yes yes yes"), ("remind where", "Top"), ("task message", "Full"), ("sound", "No sound"), ("start sound", "No sound"), ("sound for", "Before"), ("volume", "70"), ("task sound", "Task tap"), ("own sounds", ""),
    ("weather more", "yes"), ("units", "Celsius"),
    ("language", "English"), ("key", "Alt+Shift+C"), ("key on", "yes"), ("clock", "24 hours"), ("start show", "no"), ("updates", "yes"), ("told version", ""), ("pinned", "no"), ("version", "2"),
];
/// The settings on each page, for putting them back. The first page of all has none of its own, and those opened from a page belong to that page.
const PAGES: [&[&str]; 9] = [&["pinned"],
    &["look", "look colour", "look hue", "look pic", "look own", "sky", "face", "colour", "hue", "back", "back hue", "cards", "card hue", "glass on", "glass", "clear", "corners", "reduced motion", "style", "picture", "style picture", "own picture", "own part", "own pictures", "dim", "soft"],
    &["size", "side", "height", "top was", "order", "show clock", "show weather", "show prayers", "show calendar", "show notes", "focus", "weather more", "units"],
    &["city", "names", "adjust", "method", "asr", "jumuah", "jumuah early"],
    &["remind", "remind start", "remind for", "remind where", "task message", "sound", "start sound", "sound for", "volume", "task sound", "own sounds"],
    &["language", "key", "key on", "clock", "start show", "updates"],
    &[], &[], &["calendar", "both dates", "hijri", "week", "marks"]];

impl Default for Prefs { fn default() -> Self { Prefs { map: DEFAULTS.iter().map(|(k, v)| (*k, v.to_string())).collect(), todos: vec![], notes: vec![], events: vec![], unread: false } } }

impl Prefs {
    pub fn get(&self, k: &str) -> &str { self.map.get(k).map_or("", |s| s) }
    pub fn on(&self, k: &str) -> bool { self.get(k) == "yes" }
    pub fn set(&mut self, k: &str, v: &str) { if let Some(x) = self.map.get_mut(k) { *x = v.to_string(); } }

    /// Five values in one setting, one for each prayer.
    pub fn five(&self, k: &str) -> [&str; 5] { let mut v = self.get(k).split(' '); std::array::from_fn(|_| v.next().unwrap_or("")) }
    pub fn set_five(&mut self, k: &str, i: usize, v: &str) { let mut all = self.five(k).map(String::from); all[i] = v.into(); self.set(k, &all.join(" ")); }
    /// Several things in one setting. No path can have this sign in it.
    fn list(&self, k: &str) -> Vec<String> { self.get(k).split('|').filter(|s| !s.is_empty()).map(String::from).collect() }
    /// The sound files of one's own.
    pub fn sounds(&self) -> Vec<String> { self.list("own sounds") }
    pub fn keep_sound(&mut self, f: &str) { let mut all = self.sounds(); if !all.iter().any(|s| s == f) { all.push(f.into()); self.set("own sounds", &all.join("|")); } }
    /// The app forgets a sound; where it was used there is none now. The file stays.
    pub fn drop_sound(&mut self, f: &str) {
        let all: Vec<String> = self.sounds().into_iter().filter(|s| s != f).collect(); self.set("own sounds", &all.join("|"));
        for k in ["sound", "start sound", "task sound"] { if self.get(k) == f { self.set(k, crate::sound::NONE); } }
        for t in &mut self.todos { if t.sound == f { t.sound.clear(); } }
    }
    /// The pictures of one's own: the part that is shown, and the file.
    pub fn pictures(&self) -> Vec<(String, String)> { self.list("own pictures").iter().filter_map(|s| { let mut w = s.splitn(4, ' '); let part = [w.next()?, w.next()?, w.next()?].join(" "); Some((part, w.next()?.to_string())) }).collect() }
    fn set_pictures(&mut self, all: &[(String, String)]) { self.set("own pictures", &all.iter().map(|(p, f)| format!("{p} {f}")).collect::<Vec<_>>().join("|")); }
    /// Keeps a picture with its part and chooses it. `old`: the one whose place it takes.
    pub fn keep_picture(&mut self, f: &str, part: &str, old: Option<&str>) {
        let mut all = self.pictures();
        if let Some(a) = all.iter_mut().find(|a| a.1 == f) { a.0 = part.into(); }
        else if let Some(a) = old.and_then(|o| all.iter_mut().find(|a| a.1 == o)) { *a = (part.into(), f.into()); }
        else { all.push((part.into(), f.into())); }
        self.set_pictures(&all); self.set("own picture", f); self.set("own part", part);
    }
    pub fn drop_picture(&mut self, f: &str) { let all: Vec<_> = self.pictures().into_iter().filter(|a| a.1 != f).collect(); self.set_pictures(&all); }
    /// Puts one page back to how it was at first, or all of them (0). Tasks and notes are never touched.
    /// The pictures and sounds that were added stay in their lists, and one still lives in the same city.
    pub fn reset(&mut self, page: usize) {
        for keys in PAGES.iter().enumerate().filter(|p| page == 0 || p.0 == page).map(|p| p.1) { for (k, v) in DEFAULTS.iter().filter(|d| keys.contains(&d.0) && !matches!(d.0, "own sounds" | "own pictures" | "city")) { self.set(k, v); } }
    }

    pub fn parse(t: &str) -> Prefs {
        let (mut p, mut own) = (Prefs::default(), String::new());
        for line in t.trim_start_matches('\u{feff}').lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k.trim() {
                "todo" => p.todos.push(Todo::new(v.to_string(), false)),
                "done" => p.todos.push(Todo::new(v.to_string(), true)),
                "plan" => if let Some(t) = p.todos.last_mut() { t.read_plan(v) },
                "when" => if let Some(t) = p.todos.last_mut() { t.read_when(v) },
                "tune" => if let Some(t) = p.todos.last_mut() { t.sound = v.trim().into(); },
                "about" => if let Some(t) = p.todos.last_mut() { t.note = v.trim().into(); },
                // there was only one sound file and one picture
                "own sound" => own = v.trim().into(),
                "event" => if let Some((d, s)) = v.split_once(' ').and_then(|(d, s)| Some((d.parse().ok()?, s))) { p.events.push((d, s.to_string())) },
                "note" => p.notes.push(v.to_string()),
                "lines" => p.notes.push(unfold(v)),
                // there was only one sound, on or off
                "remind sound" => p.set("sound", if v.trim() == "yes" { crate::sound::FIRST } else { "No sound" }),
                k => p.set(k, v.trim()),
            }
        }
        // one sound used to play both before a prayer and at its start
        if !t.lines().any(|l| l.trim_start_matches('\u{feff}').starts_with("start sound=")) { let s = p.get("sound").to_string(); p.set("start sound", &s); }
        for k in ["sound", "start sound"] { if crate::sound::gone(p.get(k)) { p.set(k, crate::sound::FIRST); } if p.get(k) == "Own" { p.set(k, if own.is_empty() { crate::sound::NONE } else { &own }); } }
        if !own.is_empty() { p.keep_sound(&own); }
        let (f, part) = (p.get("own picture").to_string(), p.get("own part").to_string());
        if !f.is_empty() && !p.pictures().iter().any(|a| a.1 == f) { p.keep_picture(&f, &part, None); }
        // the first look used to be the glass: who had no other look keeps it
        if !t.lines().any(|l| l.trim_start_matches('\u{feff}').starts_with("look=")) && t.contains('=') { p.set("look", "Glass"); }
        // three pictures are gone
        if ["Night", "Dusk", "Violet"].contains(&p.get("picture")) { p.set("picture", "None"); }
        // names used to be shown in both languages at once
        if p.get("names") == "Both" { p.set("names", "Arabic"); }
        // the black glass was no glass: now glass can be turned off, and black is a background
        if p.get("glass") == "Black" { p.set("glass", "Medium"); p.set("clear", "48"); p.set("glass on", "no"); p.set("back", "Black"); }
        // two styles are gone; who had one gets the glass again
        for k in ["look", "look own"] { if ["Peach", "Sky"].contains(&p.get(k).split(';').next().unwrap_or("")) { p.set(k, if k == "look" { "Glass" } else { "" }); if k == "look" { p.set("look colour", "Style"); } } }
        p.set("version", "2");
        p
    }

    pub fn text(&self) -> String {
        let mut s: String = self.map.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        for t in &self.todos { s += &format!("{}={}\n", if t.done { "done" } else { "todo" }, t.text.replace(['\r', '\n'], " ")); s += &t.plan(); }
        for (d, t) in &self.events { s += &format!("event={d} {}\n", t.replace(['\r', '\n'], " ")); }
        for t in &self.notes { s += &if t.contains('\n') { format!("lines={}\n", fold(t)) } else { format!("note={}\n", t.replace('\r', " ")) }; }
        s
    }

    pub fn load() -> Prefs { Prefs::load_from(&dir(), 12) }
    /// Another program can hold the file for a moment, so it is tried again for about a second.
    fn load_from(d: &Path, tries: u32) -> Prefs {
        for i in 0..tries { if i > 0 { std::thread::sleep(Duration::from_millis(100)); } if let Ok(p) = Prefs::saved(d) { return p; } }
        Prefs { unread: true, ..Prefs::default() }
    }
    /// What is in the file. Only when there is no file at all, everything is new.
    fn saved(d: &Path) -> io::Result<Prefs> {
        match fs::read(d.join("settings.txt")) { Ok(b) => Ok(Prefs::parse(&String::from_utf8_lossy(&b))), Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Prefs::default()), Err(e) => Err(e) }
    }
    /// Tries once more to read the file, and adds to it what was changed in the meantime. New lines stay at the top.
    pub fn recover(&mut self) -> bool { self.recover_from(&dir()) }
    fn recover_from(&mut self, d: &Path) -> bool {
        let Ok(mut old) = Prefs::saved(d) else { return false };
        let first = Prefs::default();
        for (k, v) in &self.map { if first.get(k) != v { old.set(k, v); } }
        old.todos.splice(0..0, std::mem::take(&mut self.todos));
        old.notes.splice(0..0, std::mem::take(&mut self.notes));
        old.events.append(&mut self.events);
        *self = old;
        true
    }

    /// Written to a second file first, so a power cut never leaves half a file.
    pub fn save(&mut self) -> bool { self.save_to(&dir()) }
    fn save_to(&mut self, d: &Path) -> bool {
        if self.unread && !self.recover_from(d) { return false; }
        let tmp = d.join("settings.tmp");
        fs::create_dir_all(d).and_then(|_| fs::write(&tmp, self.text())).and_then(|_| fs::rename(&tmp, d.join("settings.txt"))).is_ok()
    }
}

/// A note with several lines is kept on one line of the file.
fn fold(s: &str) -> String { s.replace('\r', "").replace('\\', "\\\\").replace('\n', "\\n") }
fn unfold(s: &str) -> String {
    let (mut o, mut c) = (String::new(), s.chars());
    while let Some(a) = c.next() { if a != '\\' { o.push(a); continue; } match c.next() { Some('n') => o.push('\n'), Some(b) => o.push(b), None => o.push(a) } }
    o
}

pub fn dir() -> PathBuf {
    #[cfg(not(test))]
    if let Some(d) = crate::home::data() { return d; }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("data"))).unwrap_or_else(|| "data".into())
}

/// What kind of day it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Official, Religious }
/// `moves`: the date follows the moon and is not certain yet.
#[derive(Clone, PartialEq, Debug)]
pub struct Holiday { pub name: String, pub kind: Kind, pub moves: bool }
pub type Holidays = BTreeMap<i64, Vec<Holiday>>;

impl Holiday {
    /// The calendar does not say which days are religious, so the name decides. The dates always come from the calendar.
    fn new(name: &str) -> Holiday {
        const FAITH: [&str; 10] = ["Eid ", "Ramadan", "Prophet", "Hijra", "Ashura", "Laylat", "Mawlid", "Lailat", "Muharram", "Isra and"];
        let kind = if FAITH.iter().any(|w| name.contains(w)) { Kind::Religious } else { Kind::Official };
        Holiday { name: name.replace("(tentative)", "").trim().into(), kind, moves: name.contains("(tentative)") }
    }
}

/// Every country has its own file, so a journey does not mix them.
fn holiday_file(land: &str) -> PathBuf { dir().join(if land == "MA" { "holidays.ics".into() } else { format!("holidays-{}.ics", land.to_ascii_lowercase()) }) }
pub fn saved_holidays(land: &str) -> Holidays { fs::read_to_string(holiday_file(land)).map(|t| parse_ics(&t)).unwrap_or_default() }

/// Whether the saved holidays are missing or older than a day.
pub fn holidays_due(land: &str) -> bool {
    let age = fs::metadata(holiday_file(land)).and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok());
    age.is_none_or(|a| a >= Duration::from_secs(86400))
}

/// Google's public calendar of the holidays of a country, asked for once a day at most.
/// Where the feasts of Islam are no holidays, they come from the calendar of those.
pub fn fresh_holidays(land: &str) -> Option<Holidays> {
    let ask = |name: &str| net::get("calendar.google.com", &format!("/calendar/ical/en.{name}%23holiday%40group.v.calendar.google.com/public/basic.ics"));
    let own = ask(&places::calendar(land));
    let t = if land == "MA" { own? } else {
        let own = own.map(|t| only_holidays(&t));
        // a country without a calendar still has the feasts; without internet there is nothing new
        let feasts = if own.as_ref().is_some_and(|t| t.contains("SUMMARY:Eid al-Adha")) { String::new() } else { ask("islamic")? };
        // its calendar did not answer this time: what is saved has more than the feasts, so it stays
        if own.is_none() && fs::metadata(holiday_file(land)).is_ok_and(|m| m.len() as usize > feasts.len() + 1000) { return None; }
        own.unwrap_or_default() + &feasts
    };
    let h = parse_ics(&t);
    if h.is_empty() { return None; }
    let _ = fs::create_dir_all(dir()).and_then(|_| fs::write(holiday_file(land), t));
    Some(h)
}
/// Without days like Valentine's Day, which are in some of the calendars; what belongs to the faith stays.
fn only_holidays(t: &str) -> String {
    t.replace("\r\n", "\n").split("BEGIN:VEVENT").skip(1).filter(|e| !e.contains("DESCRIPTION:Observance") || e.lines().any(|l| l.strip_prefix("SUMMARY:").is_some_and(|n| Holiday::new(n).kind == Kind::Religious)))
        .map(|e| format!("BEGIN:VEVENT{}\n", e.trim_end())).collect()
}

pub fn parse_ics(t: &str) -> Holidays {
    let t = t.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    let day = |v: &str| -> Option<i64> { Some(dates::to_days(v.get(0..4)?.parse().ok()?, v.get(4..6)?.parse().ok()?, v.get(6..8)?.parse().ok()?)) };
    let (mut all, mut from, mut to, mut name) = (Holidays::new(), None, None, String::new());
    for line in t.lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        match (k.split(';').next().unwrap_or(""), v) {
            ("BEGIN", "VEVENT") => { from = None; to = None; name.clear(); }
            ("DTSTART", v) => from = day(v),
            ("DTEND", v) => to = day(v),
            ("SUMMARY", v) => name = v.replace("\\,", ",").replace("\\;", ";").replace("\\n", " "),
            // a change of the clock is no holiday
            ("END", "VEVENT") if !name.is_empty() && !name.starts_with("Daylight Saving") => if let Some(a) = from {
                let h = Holiday::new(&name);
                let end = to.filter(|b| *b > a && b - a < 32).unwrap_or(a + 1);
                for d in a..end { let l: &mut Vec<Holiday> = all.entry(d).or_default(); if !l.contains(&h) { l.push(h.clone()); } }
            },
            _ => {}
        }
    }
    all
}

/// `at`: when it was asked for, in seconds since 1970.
#[derive(Clone)]
pub struct Weather { pub now: f64, pub min: f64, pub max: f64, pub code: u32, pub day: bool, pub city: &'static str, pub at: u64, pub more: Option<Details> }
/// An hour or a day that comes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ahead { pub min: f64, pub max: f64, pub code: u32, pub rain: u32, pub light: bool }
/// What the page of the weather shows. The hours begin with "hour" of "today", the days with "today", both in the time of the city.
#[derive(Clone, PartialEq, Debug)]
pub struct Details { pub feels: f64, pub humid: u32, pub wind: f64, pub up: i64, pub down: i64, pub today: i64, pub hour: i64, pub hours: Vec<Ahead>, pub days: Vec<Ahead> }
impl Details {
    fn text(&self) -> String {
        let list = |l: &[Ahead]| l.iter().map(|a| format!("{},{},{},{},{}", a.min, a.max, a.code, a.rain, a.light as u8)).collect::<Vec<_>>().join(";");
        format!("{} {} {} {} {} {} {} {} {}", self.feels, self.humid, self.wind, self.up, self.down, self.today, self.hour, list(&self.hours), list(&self.days))
    }
    fn parse(t: &str) -> Option<Details> {
        let v: Vec<&str> = t.split_whitespace().collect();
        let [feels, humid, wind, up, down, today, hour, hours, days] = v[..] else { return None };
        let list = |s: &str| s.split(';').map(|a| { let w: Vec<&str> = a.split(',').collect(); let [min, max, code, rain, light] = w[..] else { return None };
            Some(Ahead { min: min.parse().ok()?, max: max.parse().ok()?, code: code.parse().ok()?, rain: rain.parse().ok()?, light: light == "1" }) }).collect::<Option<Vec<_>>>();
        Some(Details { feels: feels.parse().ok()?, humid: humid.parse().ok()?, wind: wind.parse().ok()?, up: up.parse().ok()?, down: down.parse().ok()?, today: today.parse().ok()?, hour: hour.parse().ok()?, hours: list(hours)?, days: list(days)? })
    }
}

pub fn clock() -> u64 { SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
impl Weather {
    /// Seconds since it was asked for. A clock that was set back counts as very old.
    pub fn age(&self) -> u64 { clock().checked_sub(self.at).unwrap_or(u64::MAX) }
    fn text(&self) -> String { format!("{} {} {} {} {} {} {}", self.at, self.now, self.min, self.max, self.code, self.day as u8, self.city) }
    fn parse(t: &str) -> Option<Weather> {
        let (t, more) = t.trim().split_once('\n').unwrap_or((t.trim(), ""));
        let v: Vec<&str> = t.trim().splitn(7, ' ').collect();
        let [at, now, min, max, code, day, city] = v[..] else { return None };
        Some(Weather { at: at.parse().ok()?, now: now.parse().ok()?, min: min.parse().ok()?, max: max.parse().ok()?, code: code.parse().ok()?, day: day == "1", city: places::known(city)?.key, more: Details::parse(more) })
    }
    /// The last weather is kept, so starting again needs no new request and there is something to show without internet.
    pub fn keep(&self) { let _ = fs::create_dir_all(dir()).and_then(|_| fs::write(dir().join("weather.txt"), format!("{}\n{}", self.text(), self.more.as_ref().map_or(String::new(), |m| m.text())))); }
    pub fn saved() -> Option<Weather> { fs::read_to_string(dir().join("weather.txt")).ok().and_then(|t| Weather::parse(&t)) }
}

pub fn weather(c: &'static City) -> Option<Weather> {
    let t = net::get("api.open-meteo.com", &format!("/v1/forecast?latitude={:.2}&longitude={:.2}&current=temperature_2m,weather_code,is_day,apparent_temperature,relative_humidity_2m,wind_speed_10m&hourly=temperature_2m,weather_code,precipitation_probability,is_day&daily=temperature_2m_max,temperature_2m_min,weather_code,precipitation_probability_max,sunrise,sunset&timezone=auto&forecast_days=6", c.lat, c.lng))?;
    parse_weather(&t, c.key)
}

fn parse_weather(t: &str, city: &'static str) -> Option<Weather> {
    let num = |part: &str, key: &str| -> Option<f64> {
        let body = &t[t.find(&format!("\"{part}\":"))?..];
        let v = &body[body.find(&format!("\"{key}\":"))? + key.len() + 3..];
        let v = v.trim_start_matches([' ', '[']);
        v[..v.find([',', '}', ']'])?].trim().parse().ok()
    };
    Some(Weather { now: num("current", "temperature_2m")?, code: num("current", "weather_code")? as u32, day: num("current", "is_day")? > 0.5,
        max: num("daily", "temperature_2m_max")?, min: num("daily", "temperature_2m_min")?, city, at: clock(), more: details(t) })
}
/// The rest of the answer. When something in it is missing the page has nothing to show, and the panel works as always.
fn details(t: &str) -> Option<Details> {
    let raw = |part: &str, key: &str| -> Option<&str> {
        let body = &t[t.find(&format!("\"{part}\":"))?..];
        let body = &body[..body.find('}')?];
        let v = &body[body.find(&format!("\"{key}\":"))? + key.len() + 3..];
        Some(match v.strip_prefix('[') { Some(v) => &v[..v.find(']')?], None => &v[..v.find([',', '}']).unwrap_or(v.len())] })
    };
    let one = |key: &str| raw("current", key)?.trim().parse::<f64>().ok();
    // the last hours of a list may be unknown
    let list = |part: &str, key: &str| -> Option<Vec<f64>> { Some(raw(part, key)?.split(',').map(|v| v.trim().parse().unwrap_or(0.0)).collect()) };
    // "2026-12-29T13:15"
    let when = |s: &str| -> Option<(i64, i64)> {
        let (d, h) = s.trim().trim_matches('"').split_once('T')?;
        let mut d = d.splitn(3, '-').map(|v| v.parse::<i64>().ok());
        let (y, m, d) = (d.next()??, d.next()??, d.next()??);
        let (h, min) = h.split_once(':')?;
        Some((crate::dates::to_days(y as i32, m as u32, d as u32), h.parse::<i64>().ok()? * 60 + min.get(..2)?.parse::<i64>().ok()?))
    };
    let (today, min) = when(raw("current", "time")?)?;
    let ahead = |a: Vec<f64>, b: Vec<f64>, code: Vec<f64>, rain: Vec<f64>, light: Vec<f64>| -> Vec<Ahead> { (0..a.len().min(b.len()).min(code.len()).min(rain.len()).min(light.len())).map(|i| Ahead { min: a[i], max: b[i], code: code[i] as u32, rain: rain[i] as u32, light: light[i] > 0.5 }).collect() };
    let temp = list("hourly", "temperature_2m")?;
    let hours: Vec<Ahead> = ahead(temp.clone(), temp, list("hourly", "weather_code")?, list("hourly", "precipitation_probability")?, list("hourly", "is_day")?).into_iter().skip((min / 60) as usize).take(36).collect();
    let max = list("daily", "temperature_2m_max")?;
    let days = ahead(list("daily", "temperature_2m_min")?, max.clone(), list("daily", "weather_code")?, list("daily", "precipitation_probability_max")?, vec![1.0; max.len()]);
    let sun = |key: &str| when(raw("daily", key)?.split(',').next()?).map(|w| w.1);
    if hours.is_empty() || days.is_empty() { return None; }
    Some(Details { feels: one("apparent_temperature")?, humid: one("relative_humidity_2m")? as u32, wind: one("wind_speed_10m")?, up: sun("sunrise")?, down: sun("sunset")?, today, hour: min / 60, hours, days })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Settings of an older version, with a style and choices that are gone.
    #[test]
    fn older_looks() {
        let p = Prefs::parse("look=Peach\nlook colour=Green\nlook own=Sky;Blue\nmouse light=yes\nremind look=Minimal\nkey=Ctrl+Alt+Space\n");
        assert_eq!((p.get("look"), p.get("look colour"), p.get("look own"), p.get("mouse light"), p.get("key"), p.get("key on")), ("Glass", "Style", "", "", "Ctrl+Alt+Space", "yes"));
        let p = Prefs::parse("look=Night mosque\nlook colour=Blue\n"); assert_eq!((p.get("look"), p.get("look colour")), ("Night mosque", "Blue"));
    }
    #[test]
    fn settings_round_trip() {
        let mut p = Prefs::default();
        p.set("colour", "Green"); p.set("nonsense", "x");
        p.todos = vec![Todo::new("شراء الخبز = 2".into(), false), Todo::new("a".into(), true)];
        p.notes = vec!["رقم = 5".into(), "b".into()];
        assert_eq!(Prefs::parse(&p.text()), p);
        assert_eq!(p.get("nonsense"), "");
    }
    /// Tasks that come again, days and events: written, read, and open again at the right time.
    #[test]
    fn plans() {
        let mut p = Prefs::default();
        let monday = 20818 - (dates::weekday(20818) as i64);
        p.todos = vec![Todo { repeat: 1, last: 20810, ..Todo::new("Quran = 1".into(), true) }, Todo::new("plain".into(), false), Todo { repeat: 2, day: Some(monday), last: monday + 1, ..Todo::new("Gym".into(), true) }, Todo { day: Some(20820), ..Todo::new("Dentist".into(), false) }];
        p.events = vec![(20900, "Trip to Fes = fun".into())];
        assert_eq!(Prefs::parse(&p.text()), p);
        assert_eq!(p.text().lines().filter(|l| l.starts_with("plan=")).count(), 3);
        let mut n = p.clone(); n.todos.push(Todo { repeat: 5, day: Some(20820), days: 9, time: Some(1080), early: Some(15), paused: true, told: 77, sound: "Deep drop".into(), note: "a = b".into(), ..Todo::new("New".into(), false) }); assert_eq!(Prefs::parse(&n.text()), n);
        // broken lines do no harm
        let q = Prefs::parse("plan=1 2 3\ntodo=a\nplan=9 x y\nevent=abc\nevent=x y\ntodo=b\nplan=2 - 5\n"); assert!(q.events.is_empty() && q.todos.len() == 2 && q.todos[0].repeat == 0 && q.todos[1].repeat == 0, "{q:?}");
        let mut t = p.todos[0].clone(); t.renew(20810); assert!(t.done); t.renew(20811); assert!(!t.done);
        let mut t = p.todos[2].clone(); t.renew(monday + 6); assert!(t.done); t.renew(monday + 7); assert!(!t.done);
        // away for some weeks
        let mut t = p.todos[2].clone(); t.renew(monday + 30); assert!(!t.done);
        let mut one = Todo { day: Some(5), last: 5, ..Todo::new("x".into(), true) }; one.renew(99); assert!(one.done);
    }
    #[test]
    fn several_of_ones_own() {
        let mut p = Prefs::parse("own sound=C:\\a b\\x.mp3\nsound=Own\nstart sound=Own\nown picture=C:\\my pics\\sea 1.png\nown part=0.4000 0.5000 1.20\npicture=Own\nquiet=yes\n");
        assert_eq!((p.get("sound"), p.get("start sound"), p.sounds().len(), p.get("quiet")), ("C:\\a b\\x.mp3", "C:\\a b\\x.mp3", 1, ""));
        assert_eq!(p.pictures(), [("0.4000 0.5000 1.20".to_string(), "C:\\my pics\\sea 1.png".to_string())]);
        p.keep_sound("D:\\y.wav"); p.keep_sound("D:\\y.wav"); p.set("task sound", "D:\\y.wav"); p.keep_picture("D:\\b.jpg", "0.5 0.5 1", None); p.keep_picture("D:\\b.jpg", "0.1 0.5 1", None);
        assert_eq!(Prefs::parse(&p.text()), p); assert_eq!((p.sounds().len(), p.pictures().len(), p.get("own picture"), p.pictures()[1].0.as_str()), (2, 2, "D:\\b.jpg", "0.1 0.5 1"));
        p.keep_picture("D:\\c.jpg", "0.5 0.5 1", Some("D:\\b.jpg")); assert_eq!(p.pictures()[1].1, "D:\\c.jpg"); p.drop_picture("D:\\c.jpg"); assert_eq!(p.pictures().len(), 1);
        p.drop_sound("D:\\y.wav"); assert_eq!((p.get("task sound"), p.sounds().len()), ("No sound", 1));
    }
    #[test]
    fn old_files_and_long_notes() {
        let p = Prefs::parse("glass=Black\nremind sound=yes\ncolour=Yellow\nnote=a\\nb C:\\new\n");
        assert_eq!((p.get("glass on"), p.get("back"), p.get("sound"), p.get("colour")), ("no", "Black", "Glass tap", "Yellow"));
        assert_eq!(p.notes, ["a\\nb C:\\new"]); // a note of one line stays letter by letter
        let p = Prefs::parse("sound=Water drop\n"); assert_eq!((p.get("sound"), p.get("start sound")), ("Glass tap", "Glass tap"));
        let p = Prefs::parse("start sound=Glow\nsound=Glass tap\n"); assert_eq!((p.get("sound"), p.get("start sound")), ("Glass tap", "Glow"));
        let mut p = Prefs::parse("glass=Dark\nremind sound=no\n"); assert_eq!((p.get("glass on"), p.get("glass"), p.get("sound"), p.get("back")), ("yes", "Dark", "No sound", "Midnight"));
        p.notes = vec!["one\ntwo \\n C:\\new\\".into(), "x\\ny".into(), "\n".into()];
        assert_eq!(Prefs::parse(&p.text()), p);
        assert_eq!(p.text().lines().count(), DEFAULTS.len() + 3);
    }
    /// A file that cannot be read is not the same as no file: nothing in it may ever be lost.
    #[test]
    fn never_writes_over_what_it_could_not_read() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = std::env::temp_dir().join(format!("sidenly-test-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        assert!(!Prefs::load_from(&d, 1).unread); // no file: everything is new
        let f = d.join("settings.txt");
        fs::write(&f, "colour=Green\nsize=Small\ntodo=Old task\nnote=Old note\n").unwrap();
        let hold = fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
        let mut p = Prefs::load_from(&d, 2);
        assert!(p.unread && p.todos.is_empty());
        p.todos.push(Todo::new("New task".into(), false)); p.set("size", "Large");
        assert!(!p.save_to(&d));
        drop(hold);
        assert_eq!(Prefs::load_from(&d, 1).todos[0].text, "Old task");
        assert!(p.save_to(&d) && !p.unread);
        for p in [&p, &Prefs::load_from(&d, 1)] {
            assert_eq!(p.todos.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["New task", "Old task"]);
            assert_eq!((p.get("colour"), p.get("size"), p.notes.len()), ("Green", "Large", 1));
        }
        fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn puts_back() {
        let mut p = Prefs::default();
        for (k, _) in DEFAULTS { p.set(k, "other"); }
        p.todos = vec![Todo::new("a".into(), true)]; p.notes = vec!["b".into()];
        let mut q = p.clone(); q.reset(2);
        assert_eq!((q.get("side"), q.get("focus"), q.get("colour"), q.get("city")), ("Right", "no", "other", "other"));
        p.reset(0);
        assert_eq!((p.todos.len(), p.notes.len()), (1, 1)); p.todos.clear(); p.notes.clear();
        for (k, v) in [("own sounds", ""), ("own pictures", ""), ("city", "Casablanca")] { assert_eq!(p.get(k), "other"); p.set(k, v); }
        p.set("version", "2"); assert_eq!(p.get("told version"), "other"); p.set("told version", ""); assert_eq!(p, Prefs::default()); // every setting is on one of the pages
        p.set_five("adjust", 2, "-3"); assert_eq!(p.five("adjust"), ["0", "0", "-3", "0", "0"]); assert_eq!(p.get("adjust"), "0 0 -3 0 0");
    }
    #[test]
    fn reads_calendars() {
        let h = parse_ics("BEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20270310\r\nDTEND;VALUE=DATE:20270312\r\nSUMMARY:Eid\\, first\r\n  days\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20270517\r\nSUMMARY:Eid al-Adha (tentative)\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20270328\r\nSUMMARY:Daylight Saving Time ends\r\nEND:VEVENT\r\n");
        assert_eq!(h.len(), 3);
        assert_eq!(h[&dates::to_days(2027, 3, 11)][0].name, "Eid, first days");
        assert_eq!(h[&dates::to_days(2027, 5, 17)], [Holiday { name: "Eid al-Adha".into(), kind: Kind::Religious, moves: true }]);
        assert_eq!(Holiday::new("Feast of the Throne").kind, Kind::Official);
        let mixed = "BEGIN:VEVENT\r\nDTSTART:20270214\r\nSUMMARY:Valentine\r\nDESCRIPTION:Observance\\nTo hide\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20270714\r\nSUMMARY:Bastille Day\r\nDESCRIPTION:Public holiday\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20270310\r\nSUMMARY:Eid al-Fitr\r\nDESCRIPTION:Observance\r\nEND:VEVENT\r\nEND:VCALENDAR";
        assert_eq!(parse_ics(&only_holidays(mixed)).values().map(|h| h[0].name.as_str()).collect::<Vec<_>>(), ["Eid al-Fitr", "Bastille Day"]);
        assert!(parse_ics("SUMMARY:x\nDTSTART:bad\nEND:VEVENT").is_empty());
    }
    #[test]
    fn reads_weather() {
        let t = r#"{"current_units":{"temperature_2m":"°C"},"current":{"time":"x","temperature_2m":15.7,"weather_code":3,"is_day":1},"daily_units":{"temperature_2m_max":"°C"},"daily":{"time":["d"],"temperature_2m_max":[18.8],"temperature_2m_min":[-1.4]}}"#;
        let w = parse_weather(t, "x").unwrap();
        assert_eq!((w.now, w.min, w.max, w.code, w.day), (15.7, -1.4, 18.8, 3, true));
        assert!(parse_weather("{}", "x").is_none());
        let k = Weather { city: "Casablanca", ..w };
        let b = Weather::parse(&k.text()).unwrap();
        assert_eq!((b.now, b.code, b.day, b.city, b.at), (k.now, 3, true, "Casablanca", k.at));
        assert!(k.more.is_none());
        // the whole answer, as the service gives it today
        let row = |v: &str, n: usize| vec![v; n].join(",");
        let t = format!(r#"{{"current_units":{{"time":"iso8601"}},"current":{{"time":"2026-12-29T13:15","interval":900,"temperature_2m":15.7,"weather_code":3,"is_day":1,"apparent_temperature":14.2,"relative_humidity_2m":71,"wind_speed_10m":12.4}},"hourly_units":{{"time":"x"}},"hourly":{{"time":["x"],"temperature_2m":[{}],"weather_code":[{}],"precipitation_probability":[{},null],"is_day":[{}]}},"daily_units":{{"time":"x"}},"daily":{{"time":["x"],"temperature_2m_max":[18.8,19,20],"temperature_2m_min":[-1.4,2,3],"weather_code":[61,0,3],"precipitation_probability_max":[40,null,5],"sunrise":["2026-12-29T08:31","a","b"],"sunset":["2026-12-29T18:33","a","b"]}}}}"#, row("9.5", 72), row("61", 72), row("20", 71), row("0", 72));
        let w = parse_weather(&t, "Casablanca").unwrap();
        let m = w.more.clone().unwrap();
        assert_eq!((m.feels, m.humid, m.wind, m.up, m.down, m.hour, m.today), (14.2, 71, 12.4, 511, 1113, 13, crate::dates::to_days(2026, 12, 29)));
        assert_eq!((m.hours.len(), m.hours[0], m.days.len(), m.days[1].rain, m.days[0].code), (36, Ahead { min: 9.5, max: 9.5, code: 61, rain: 20, light: false }, 3, 0, 61));
        assert_eq!(Weather::parse(&format!("{}\n{}", w.text(), m.text())).unwrap().more, Some(m));
        assert!(Weather::parse("1 2 x").is_none() && Weather::parse("").is_none());
    }
}
