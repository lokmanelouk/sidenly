//! What the panel shows. Every picture is drawn from the state; the places that can be clicked are collected on the way.
use crate::{anim::{ease, Anim, Gone, Key, CROSS, FADE}, data::*, dates::{self, *}, gfx::*, icons, lang::{self, ar, rtl, t as tr}, springs::{Glide, Move, Turn, Way}, places, prayer::{self, CITIES, NAMES}};
use crate::{crop::{self, Crop}, weather::{self, sky, Sky}};
use std::cell::RefCell;
use windows::Win32::Graphics::DirectWrite::IDWriteTextLayout;
mod big;
mod focus;
mod quick;
pub use quick::Put;
mod outside;
pub mod settings;
pub mod welcome;
pub mod tray;

pub const WIDTH: f32 = 384.0;
/// From the panel to its sections, and between the sections.
const EDGE: f32 = 10.0;
const GAP: f32 = 8.0;
const CARD: f32 = WIDTH - 2.0 * EDGE;
/// Where the text in a section begins.
const PAD: f32 = 26.0;
const IN: f32 = WIDTH - 2.0 * PAD;
pub const BAR: f32 = 44.0;
/// Tasks and quick notes stand side by side: the width of one, and its height without the list.
const HALF: f32 = (CARD - GAP) / 2.0;
const NOTES: f32 = 48.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Act { /// The small table of emoji, and one of them.
    Smile, Emoji(usize),
    Hide, Pin, Setup, Month(i32), Tomorrow, /// One of the five prayers.
    Prayer(usize), Today, Day(i64), Add(bool), Edit(bool, usize), Field, Tick(usize), Ask(bool, usize), Delete(bool, usize), Close, Hear, Set(&'static str, &'static str), Page(usize), Slide(&'static str), Slip, Shut, Flip(&'static str), AutoStart,
    /// The big page of the tasks (false) or notes (true), and back; taking away what is done, and showing or hiding it.
    Open(bool), Small, Clear, Unfold,
    /// The search field; a section taken to another place; a tab of the colours; one prayer on or off; a prayer some minutes later.
    Seek, Wipe, Grip(usize), Tab(usize), For(usize), Shift(usize, i64),
    /// Putting back: the question, the answer, and the question for all settings.
    AskReset, Reset, AskAll, ResetAll, Never,
    /// One of the settings that were found.
    Found(usize),
    /// Listening to a sound, and choosing a file.
    Play(&'static str), File,
    /// A picture of one's own behind the panel.
    Photo,
    /// Putting the new version in the place of this one.
    Update,
    /// Its part: open, drag, reset, cancel, done; and taking the picture away or another one.
    Part(&'static str),
    /// The small card to add a task (false) or a note (true), and adding it.
    Quick(bool), QuickAdd,
    /// Showing the reminder once.
    Try,
    /// A task that comes back stops for a while, or goes on. And what is set on the card of a task.
    Pause(usize), Plan(Put),
    /// The bell of a task, and which tasks the page shows.
    Bell(usize), Sift(usize),
    /// Pictures and sounds of one's own: choosing a picture; choosing a sound, listening to it and taking it away.
    Own(usize), Tune(usize), Listen(usize), Untune(usize),
    /// The page with more about the weather.
    Outside,
    /// A country whose cities are shown; finding the city one is in; the page of Windows where that is allowed.
    Land(&'static str), Locate, Allow,
    /// The welcome of the first start: one of its three pages, the end of it, or a list that belongs to it.
    Hello(usize) }

impl Act {
    /// The same click after a new line was put at the top of a list.
    pub fn moved(self, notes: bool) -> Act {
        match self { Act::Tick(i) if !notes => Act::Tick(i + 1), Act::Pause(i) if !notes => Act::Pause(i + 1), Act::Bell(i) if !notes => Act::Bell(i + 1), Act::Edit(n, i) if n == notes => Act::Edit(n, i + 1), Act::Delete(n, i) if n == notes => Act::Delete(n, i + 1), Act::Ask(n, i) if n == notes => Act::Ask(n, i + 1), a => a }
    }
}

/// The small button that closes a card.
fn cross(a: R) -> R { r(a.x + a.w - 31.0, a.y + 7.0, 24.0, 24.0) }
/// The days to a holiday, or since it. Some follow the moon and can still move by a day.
fn countdown(n: i64, moves: bool) -> String {
    if ar() { return match n { 0 => "اليوم".into(), 1 => "غدا".into(), -1 => "أمس".into(), n if n > 1 => format!("بعد {}{}", if moves { "حوالي " } else { "" }, lang::days(n)), n => format!("قبل {}", lang::days(-n)) }; }
    match n { 0 => tr("Today").into(), 1 => tr("Tomorrow").into(), -1 => tr("Yesterday").into(), n if n > 1 => lang::say(if moves { "In about {} days" } else { "In {} days" }, &[&n.to_string()]), n => lang::say("{} days ago", &[&(-n).to_string()]) }
}

pub struct Hit { pub at: R, pub act: Act, pub tip: &'static str }

pub const COLOURS: [(&str, u32); 10] = [("Blue", 0xFF7DB8F2), ("Gold", 0xFFE6BE6A), ("Orange", 0xFFF0A36B), ("Green", 0xFF83D0A4), ("Purple", 0xFFB9A5F5), ("Pink", 0xFFF59BC0), ("Yellow", 0xFFF2CF63), ("Red", 0xFFFF8585), ("White", 0xFFF3F5F8), ("Ocean", 0xFF6CCBE8)];
/// The pages of the settings, then those that are opened from a page.
const SECTIONS: [(&str, &str, &str, usize); 6] = [("Appearance", "Style, colours, pictures, motion", icons::PALETTE, 1), ("Layout", "Size, side, sections", icons::LAYOUT_GRID, 2),
    ("Prayer times", "Location, names, Friday", icons::MAP_PIN, 3), ("Calendar", "Gregorian or Hijri, start of the week", icons::CALENDAR_DAYS, CALENDAR),
    ("Reminders", "When, style, sound", icons::BELL, 4), ("General", "Language, shortcut, clock", icons::SETTINGS, 5)];
/// The most letters in a field of one line.
pub const SHORT: usize = 300;
/// The emoji one can click; Windows has all the others.
const EMOJI: [&str; 32] = ["✅", "⭐", "🔥", "❤️", "📌", "⏰", "📅", "🎯", "🛒", "🏠", "💼", "📚", "✏️", "💡", "💰", "📞",
    "🏋️", "🏃", "⚽", "🍽️", "☕", "💊", "🚗", "✈️", "🕌", "🤲", "🎁", "🎉", "😊", "💪", "🙏", "🌙"];
/// Whether the i-th letter belongs to the emoji before it: a skin colour, a flag, a family.
fn joined(s: &[char], i: usize) -> bool {
    if i == 0 || i >= s.len() { return false; }
    let flag = |c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c);
    matches!(s[i], '\u{FE0F}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0020}'..='\u{E007F}') || s[i] == '\u{200D}' && s[i - 1] > '\u{2000}' || s[i - 1] == '\u{200D}' && s[i] > '\u{2000}'
        || flag(s[i]) && s[..i].iter().rev().take_while(|c| flag(**c)).count() % 2 == 1
}
/// How many letters the emoji at the start takes, with the space after it; 0 when there is none.
fn lead(s: &[char]) -> usize {
    let mut n = 1; while joined(s, n) { n += 1; }
    if !s.first().is_some_and(|c| matches!(c, '\u{1F000}'..='\u{1FAFF}' | '\u{2190}'..='\u{2BFF}') || s[1..n].contains(&'\u{FE0F}')) { return 0; }
    n + (s.get(n) == Some(&' ')) as usize
}
pub const LOCATION: usize = 6;
pub const SOUND: usize = 7;
pub const CALENDAR: usize = 8;
pub const METHOD: usize = 9;
pub const COUNTRY: usize = 10;
pub const LANGUAGE: usize = 11;
/// Where one is, when one asked for it: the key of the city, and whether that is only a guess.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Here { Idle, Busy, Found(&'static str, bool), Failed }
/// How the search for a city goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seeking { Idle, Busy, Done, Failed }
/// Backgrounds: the six of the themes, and two more.
const BACKS: [(&str, u32); 8] = [("Midnight", 0xFF111216), ("Graphite", 0xFF202227), ("Ocean", 0xFF0A1C2C), ("Forest", 0xFF0E1E17), ("Plum", 0xFF1D142A), ("Rose", 0xFF26141F), ("Black", 0xFF000000), ("Slate", 0xFF1E2733)];
/// Colours laid over the sections, which are clear glass themselves. The first eight can be chosen one by one, the others belong to a theme.
const CARDS: [(&str, u32); 13] = [("Clear", 0x00FFFFFF), ("Bright", 0x15FFFFFF), ("Dark", 0x47000000), ("Blue", 0x2178BEF0), ("Green", 0x1F96E6B9), ("Purple", 0x21C3AAFA), ("Pink", 0x1FFAA5C8), ("Gold", 0x1FF5D78C),
    ("Graphite", 0x07FFFFFF), ("Ocean", 0x1A78BEF0), ("Forest", 0x1796E6B9), ("Plum", 0x1AC3AAFA), ("Rose", 0x17FAA5C8)];
/// A theme: its colour, its background and its sections.
const THEMES: [(&str, &str, &str, &str); 6] = [("Midnight", "Blue", "Midnight", "Clear"), ("Graphite", "White", "Graphite", "Graphite"), ("Ocean", "Ocean", "Ocean", "Ocean"),
    ("Forest", "Green", "Forest", "Forest"), ("Plum", "Purple", "Plum", "Plum"), ("Rose", "Pink", "Rose", "Rose")];
/// The sections of the panel, by the names used for their order.
const PARTS: [(&str, &str, &str); 4] = [("clock", "top", "Clock and weather"), ("prayers", "show prayers", "Prayer times"), ("calendar", "show calendar", "Calendar and holidays"), ("notes", "show notes", "Tasks and Quick Notes")];
/// The height of the title in the settings.
const HEAD: f32 = EDGE + 50.0;
/// The kinds of glass, and how much one sees through each, in percent. The slider sets everything between.
const CLEAR: [(&str, f32); 3] = [("Clear", 66.0), ("Medium", 48.0), ("Dark", 28.0)];
const MOST_CLEAR: f32 = 80.0;
/// How dark the picture behind the panel can be made, in percent, and the strongest blur.
const DIM: (f32, f32) = (20.0, 85.0);
const SOFTEST: f32 = 20.0;
/// The colour of the sky at each prayer. Only the next prayer wears it.
pub const SKY: [C; 5] = [C(0xFF8EA6FF), C(0xFFFFCB47), C(0xFFFFA24D), C(0xFFFF7F96), C(0xFFB795FF)];
pub const PRAYER: [&str; 5] = [icons::SUNRISE, icons::SUN, icons::SUN_DIM, icons::SUNSET, icons::MOON_STAR];
const TEXT: C = C(0xFFF3F5F8);
const DARK: C = C(0xFF101215);
const WHITE: C = C(0xFF_FFFFFF);
/// A whole look with its own colours and its own picture behind the clock. "Glass" is not here: it is the panel with everything one can set for it.
/// `over` is the colour of a section that lies on the picture, `heads` the picture with the digits, with the round clock, and small in the list of styles.
struct Style { name: &'static str, pale: bool, back: u32, card: u32, over: u32, line: u32, ink: u32, soft: u32, accent: u32, hue: &'static str, heads: [usize; 3] }
const STYLES: [Style; 3] = [
    Style { name: "Night mosque", pale: false, back: 0xFF0C1430, card: 0xFF182039, over: 0xFF1A2142, line: 0x2BA9B8FF, ink: 0xFFF4F2FB, soft: 0xFFB9BDDB, accent: 0xFF7DB8F2, hue: "210", heads: [0, 1, 0] },
    Style { name: "Forest", pale: true, back: 0xFFD3E5D3, card: 0xFFF3FAF2, over: 0xFFF3FAF2, line: 0x6683AB8A, ink: 0xFF1A3024, soft: 0xFF4B6555, accent: 0xFF5DAB78, hue: "141", heads: [2, 6, 3] },
    Style { name: "Emerald", pale: false, back: 0xFF0A1B15, card: 0xFF12291F, over: 0xFF142E23, line: 0x38D8BC7C, ink: 0xFFF5F3EA, soft: 0xFFB3C6BA, accent: 0xFFE3BD68, hue: "42", heads: [4, 4, 5] },
];
/// The main colours for these styles: a little stronger, so they are seen on light sections.
const TONES: [(&str, u32); 7] = [("Blue", 0xFF7DB8F2), ("Ocean", 0xFF4AA6C9), ("Green", 0xFF5DAB78), ("Gold", 0xFFE9C15C), ("Red", 0xFFF4775C), ("Pink", 0xFFF28AB8), ("Purple", 0xFFB79CF0)];
/// How far the first section reaches over the picture behind the clock.
const LAP: f32 = 16.0;
// The colour of the words in the style that is drawn, and whether that style is a light one.
thread_local! { static WORN: std::cell::Cell<(C, bool)> = const { std::cell::Cell::new((TEXT, false)) }; }
fn letter() -> C { WORN.get().0 }
/// A thin layer that stands out from what lies under it: white on dark, dark on light.
fn shade(a: u32) -> C { let (c, pale) = WORN.get(); C(a << 24 | if pale { c.0 & 0xFFFFFF } else { 0xFFFFFF }) }
/// A bright colour, made darker when it stands on a light section.
fn tinted(c: C) -> C { let (ink, pale) = WORN.get(); if pale { c.mix(ink, 0.5) } else { c } }
/// Official holidays and religious holidays.
const KINDS: [(Kind, C, &str); 2] = [(Kind::Official, C(0xFF7DB8F2), "Official Holiday"), (Kind::Religious, C(0xFFB9A5F5), "Religious Holiday")];
// Whether the calendar wears its marks: a gold star, a soft plate and the pill of the white days. Without them a holiday has a thin line.
thread_local! { static MARKS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
const GOLD: C = C(0xFFF2BE4B);
const SAND: C = C(0xFFE6B23A);
/// Two squares laid over each other: the star with eight points.
const KHATIM: &str = "M 12.00 1.00 L 15.22 4.22 L 19.78 4.22 L 19.78 8.78 L 23.00 12.00 L 19.78 15.22 L 19.78 19.78 L 15.22 19.78 L 12.00 23.00 L 8.78 19.78 L 4.22 19.78 L 4.22 15.22 L 1.00 12.00 L 4.22 8.78 L 4.22 4.22 L 8.78 4.22 Z";
fn kind(k: Kind) -> (C, &'static str) {
    if MARKS.get() { match k { Kind::Religious => return (tinted(GOLD), tr("Islamic holiday")), Kind::Official => return (tinted(SAND), tr("Public holiday")) } }
     KINDS.iter().find(|a| a.0 == k).map_or((letter(), ""), |a| (tinted(a.1), tr(a.2)))
}
/// The star around a day. Returns the colour of its number.
fn star_mark(pen: &Pen, b: R, warm: f32) -> C {
    let (c, size) = (tinted(GOLD), b.h.min(32.0) + 6.0);
    let (x, y) = (b.x + (b.w - size) / 2.0, b.y + (b.h - size) / 2.0);
    pen.solid(KHATIM, x, y, size, c.alpha(0.08 + 0.10 * warm));
    pen.icon_wide(KHATIM, x, y, size, c, 36.0 / size);
    c.mix(letter(), 0.35)
}
/// The flag of Morocco, small.
fn flag(pen: &Pen, a: R) { pen.fill(a, 3.0, C(0xFFC1272D)); let q = a.h * 0.86; pen.icon_wide(STAR, a.x + (a.w - q) / 2.0, a.y + (a.h - q) / 2.0, q, C(0xFF0A5C36), 2.4); }
/// The small sign of a kind.
fn sign(k: Kind) -> &'static str { if k == Kind::Religious { if MARKS.get() { KHATIM } else { icons::MOON } } else { icons::CALENDAR_DAYS } }
/// The star on the flag of Morocco.
const STAR: &str = "M 12 5 L 16.11 17.66 L 5.34 9.84 L 18.66 9.84 L 7.89 17.66 Z";
/// The kind of a holiday on a small, tinted plate. Returns its width.
fn badge(pen: &Pen, x: f32, y: f32, h: f32, q: f32, size: f32, icon: bool, c: C, word: &str) -> f32 {
    let from = if icon { 27.0 } else { 8.0 };
    let w = from + pen.width(word, f(size)) + if icon { 10.0 } else { 8.0 };
    pen.fill(r(x, y, w, h), q, c.alpha(0.17));
    if icon { pen.icon(icons::CALENDAR_DAYS, x + 8.0, y + (h - 14.0) / 2.0, 14.0, c); }
    pen.text(word, r(x + from, y - 0.5, w, h), f(size), c.mix(letter(), 0.5), Al::Left);
    w
}
/// The card of a holiday that was clicked. It stays a moment after it is closed, while it fades.
pub struct Slip { day: i64, on: bool, at: Option<R>, up: bool }
/// The words of a card, and how wide and high it must be.
struct Words { name: IDWriteTextLayout, kinds: Vec<Kind>, when: String, w: f32, h: f32 }
/// The colours of a day, each one once.
fn colours(h: &[Holiday]) -> Vec<C> { KINDS.iter().filter(|k| h.iter().any(|h| h.kind == k.0)).map(|k| kind(k.0).0).collect() }
/// A short, thin line for each colour, side by side around the middle.
fn underline(pen: &Pen, x: f32, y: f32, all: &[C], warm: f32, seen: f32) {
    let w = (16.0 - 2.0 * (all.len().max(1) - 1) as f32) / all.len().max(1) as f32;
    for (i, c) in all.iter().enumerate() {
        let a = r(x - 8.0 + (w + 2.0) * i as f32, y, w, 2.0);
        if warm > 0.0 { for (d, k) in [(3.0, 0.08), (2.0, 0.12), (1.0, 0.18)] { pen.fill(a.grow(d), 1.0 + d, c.alpha(k * warm)); } }
        pen.fill(a, 1.0, c.mix(letter(), 0.35 * warm).alpha(seen + (1.0 - seen) * warm));
    }
}
/// A task that is done: the same text, faded.
fn faded() -> C { letter().alpha(0.6) }
/// The height of the field for a new line, and of the words in an empty list.
const NEW: f32 = 35.0;
const EMPTY: f32 = 44.0;
/// The most a list takes: four lines and a half, so one can see that it goes on. Without the calendar there is room for more.
const MOST: [f32; 2] = [126.0, 238.0];
/// Only for deleting.
const RED: C = C(0xFFFF8585);
/// A deleted line has no number any more.
const GONE: usize = usize::MAX;
type Line = (usize, String, bool);
/// The first line of a note, with a sign when there is more.
fn first(s: &str) -> String { match s.split_once('\n') { Some((a, _)) => format!("{} …", a.trim_end()), None => s.into() } }
struct Place { y: f32, h: f32, full: f32, clear: f32 }


pub struct Ui {
    pub p: Prefs, pub holidays: Holidays, pub weather: Option<Weather>, pub setup: bool, pub tomorrow: bool, /// The prayer that was clicked: the bar tells about it.
    pub asked: Option<usize>, pub autostart: bool, /// A newer version of the app; and whether it is loading now (1) or could not (2).
    /// The table of emoji is open, and the button it belongs to.
    pub smiling: bool, smile_at: R,
    pub update: Option<crate::update::New>, pub updating: u8, /// New keys are being chosen.
    pub hearing: bool, pub hotkey_ok: bool, pub message: String,
    pub month: (i32, u32), pub picked: i64, pub field: Vec<char>, pub caret: usize, pub scroll: [f32; 4], pub limit: [f32; 4],
    /// The open field: in the notes or the tasks, and the line it changes (none for a new one). `typed` is where its text begins.
    pub typing: Option<(bool, Option<usize>)>, typed: (f32, f32),
    /// The search field has the keyboard, and the words that are searched for.
    pub seek: bool, pub find: String,
    /// The big page: of the tasks (false) or the notes (true), and the point it grows from.
    pub big: Option<bool>, pub grown: R,
    /// What slides on springs, the page that is just changing, and how many pictures were drawn.
    pub glides: Vec<Glide>, pub turn: Option<Turn>, pub seen: u32,
    /// The tasks that are left, as the ring shows them, and the number before. And the month before, and the side the new one comes from.
    month_was: (i32, u32), month_from: f32,
    /// Questions that are open: put this page back, put everything back. And the tab of the colours.
    pub sure: bool, pub dialog: bool, pub tab: usize,
    /// The section that is carried to another place and where it was taken, what the others still have to glide, and where their list begins.
    carry: Option<(usize, f32)>, slots: [f32; 4], list_top: f32,
    /// The sound that is playing now.
    pub playing: String,
    /// The task that was just ticked or unticked, and the milliseconds since then.
    pub fade: Option<(usize, f32)>,
    /// Movements, whether Windows wants them, and what is under the mouse.
    pub anims: Vec<Anim>, pub motion: bool, pub over: Option<Act>, pub over_card: Option<usize>, pub cards: Vec<R>, pub tipped: bool, pub still: f32,
    /// How far each page of the settings was moved when a deeper one was opened from it.
    left_at: [f32; 12], pub land: Option<&'static str>, pub here: Here, pub places: Vec<&'static prayer::City>, pub seeking: Seeking, pub hello: Option<usize>,
    /// The open text as it was last laid out, with its width.
    laid: RefCell<Option<(String, bool, usize, IDWriteTextLayout)>>,
    /// The picture behind the panel could be read. And the small ones to choose from, with what they were made for.
    pub pic_ok: bool, thumbs: Vec<(String, Option<Sheet>)>,
    /// The weather icon in the last picture and its place. `play` is how long it has been moving; `apart` when it is laid over the finished picture, so nothing else has to be drawn again.
    pub icon: Option<(Sky, R)>, pub play: Option<f32>, pub apart: bool, near_icon: bool,
    /// The most height there is, and the height the panel wants now. When the page changes, `fit_off` is the way it still has to go.
    pub full: f32, pub fit: f32, pub fit_now: bool, fit_cur: f32, fit_off: f32, fit_kind: String,
    /// The holiday whose label is shown, and the place of that label while it can be seen.
    pub label: i64, pub label_on: bool, label_at: Option<R>, label_up: bool,
    /// The cards of clicked holidays: the open one, and those that are fading.
    pub slips: Vec<Slip>,
    /// The screen is too low for the chosen size: months with six weeks take the room of five.
    pub tight: bool,
    /// A line on its way out, one that waits for "Delete?", the open menu (place and line) and the line chosen with the keys.
    pub gone: Option<Gone>, pub ask: Option<(bool, usize)>, pub menu: Option<(f32, f32, bool, usize)>, pub chosen: Option<(bool, usize)>, pub follow: bool,
    pub offline: bool, weeks_were: f32,
    /// The height the lists go to, and the one they come from.
    pub goal: Option<f32>, list_was: f32,
    /// The open page of the settings (0 shows them all), and its height, like the lists.
    pub sub: usize, pub setup_goal: Option<f32>, setup_was: f32, pub tall: f32,
    /// Room that is given to the gaps when a page of the settings is short.
    pub mouse: (f32, f32), pub hits: Vec<Hit>, pub height: f32, pub glass_height: f32, pub list: f32,
    /// The setting that was found by searching: its name, the one next to it when it is hidden, and whether the page has moved to it. Then the places of both.
    pub mark: Option<(&'static str, &'static str, bool)>, mark_at: [Option<R>; 2],
    /// The painted icons and skies.
    pack: crate::pack::Pack,
    /// One's own picture while its part is chosen.
    pub crop: Option<Crop>,
    /// The small card for something new is open: for a task (false) or a note (true).
    pub quick: Option<bool>,
    /// The task as it is set there, the one it changes, the line that is unfolded with the month it shows, whether deleting was asked for, and the one that closes.
    pub plan: Todo, pub plan_of: Option<usize>, plan_row: u8, plan_month: (i32, u32), pub plan_sure: bool, plan_was: u8,
    /// The words of the title or of the notes while the other one is written, and which one that is.
    spare: Vec<char>, pub on_note: bool,
    /// Which tasks the page shows: all, those of today, or those that come.
    pub sift: usize,
    /// Whether the completed tasks are opened on their page.
    pub unfolded: bool,
    /// The page with more about the weather is open.
    pub outside: bool,
    /// The message in the settings of the reminder, with what it was made for.
    sample: Option<(String, Option<Sheet>)>,
}

impl Ui {
    pub fn new(p: Prefs) -> Ui {
        let mut u = Ui { holidays: saved_holidays(places::known(p.get("city")).map_or("MA", |c| c.land)), p, weather: Weather::saved().filter(|w| w.age() < 43200), setup: false, tomorrow: false, asked: None, autostart: false, smiling: false, smile_at: r(0.0, 0.0, 0.0, 0.0), update: None, updating: 0, hearing: false, hotkey_ok: true, message: String::new(), month: (2026, 1), picked: 0,
            field: vec![], caret: 0, scroll: [0.0; 4], limit: [0.0; 4], typing: None, typed: (0.0, 0.0), unfolded: false, seek: false, find: String::new(), big: None, grown: r(EDGE, 700.0, HALF, 60.0), glides: vec![], turn: None, seen: 0, month_was: (2026, 1), month_from: 1.0, sure: false, dialog: false, tab: 0, carry: None, slots: [0.0; 4], list_top: 0.0, playing: String::new(), fade: None, anims: vec![], motion: true, over: None, over_card: None, cards: vec![], tipped: false, still: 0.0, left_at: [0.0; 12], land: None, here: Here::Idle, places: vec![], seeking: Seeking::Idle, hello: None, laid: RefCell::new(None), pic_ok: false, thumbs: vec![], icon: None, play: None, apart: false, near_icon: false, full: 700.0, fit: 700.0, fit_now: true, fit_cur: 700.0, fit_off: 0.0, fit_kind: String::new(), label: 0, label_on: false, label_at: None, label_up: true, slips: vec![], tight: false, gone: None, ask: None, menu: None, chosen: None, follow: false, offline: false, weeks_were: 5.0, goal: None, list_was: 0.0, sub: 0, setup_goal: None, setup_was: 0.0, tall: 0.0, mouse: (-1.0, -1.0), hits: vec![], height: 700.0, glass_height: 700.0, list: 0.0, mark: None, mark_at: [None; 2], pack: Default::default(), crop: None, quick: None, plan: Todo::default(), plan_of: None, plan_row: 0, plan_month: (2026, 1), plan_sure: false, plan_was: 0, spare: vec![], on_note: false, sift: 0, outside: false, sample: None };
        lang::set(u.p.get("language"));
        if u.weather.as_ref().is_some_and(|w| w.city != u.city().key) { u.weather = None; }
        u.today();
        u.weeks_were = u.weeks().1 as f32;
        u.settle();
        u
    }

    pub fn today(&mut self) { let d = now().0; self.renew(d); self.pick(d); }
    /// Tasks that repeat are open again on their day.
    pub fn renew(&mut self, today: i64) { for t in &mut self.p.todos { t.renew(today); } }
    /// The holidays of a day.
    fn feasts(&self, d: i64) -> Vec<Holiday> { self.holidays.get(&d).cloned().unwrap_or_default() }
    /// The small line below a task that has a day: how it comes back and when, whether that day has passed, and whether there is a message.
    fn tag(&self, i: usize, big: bool) -> Option<(String, bool)> {
        let t = self.p.todos.get(i).filter(|t| t.day.is_some() || t.repeat > 0)?;
        let today = now().0;
        let mut all = vec![];
        if t.repeat > 0 { all.push(tr(crate::tasks::REPEATS[t.repeat as usize]).to_string()); }
        if t.paused { all.push(tr("Paused").into()); return Some((all.join(" · "), false)); }
        let due = t.due(today);
        // every day needs no name
        let day = due.filter(|d| t.repeat != 1 || *d > today + 1).map(|d| quick::day_word(d, today, big));
        let time = t.time.map(|m| { let (a, b) = self.clock(m); format!("{a} {b}").trim_end().to_string() });
        let when: Vec<String> = day.into_iter().chain(time).collect();
        if !when.is_empty() { all.push(when.join(" ")); }
        Some((all.join(" · "), !t.done && due.is_some_and(|d| d < today)))
    }
    /// Whether the page of the tasks shows one. What was finished today still belongs to today.
    fn sifted(&self, t: &Todo) -> bool {
        let today = now().0;
        match self.sift { 1 => if t.done { t.last == today } else { !t.paused && t.due(today).is_some_and(|d| d <= today) }, 2 => !t.done && t.due(today).is_some_and(|d| d > today), _ => true }
    }
    /// The line below a task on its page: how it comes back, or its day, or its notes.
    fn below(&self, t: &Todo) -> Option<(&'static str, String)> {
        let today = now().0;
        if t.repeat > 0 { let s = tr(crate::tasks::REPEATS[t.repeat as usize]); return Some((icons::REPEAT, if t.paused { format!("{s} · {}", tr("Paused")) } else { s.into() })); }
        if let Some(d) = t.day { return Some((icons::CALENDAR_DAYS, self.with_time(quick::day_word(d, today, false), t))); }
        (!t.note.is_empty()).then(|| (icons::NOTEBOOK_PEN, t.note.clone()))
    }
    fn with_time(&self, day: String, t: &Todo) -> String { t.time.map_or(day.clone(), |m| { let (a, b) = self.clock(m); format!("{day} · {a} {b}").trim_end().to_string() }) }
    /// When one that comes back is due, at its right.
    fn due_word(&self, t: &Todo) -> String { let today = now().0; if t.repeat == 0 || t.paused || t.done { return String::new(); } t.due(today).map_or(String::new(), |d| self.with_time(quick::day_word(d, today, false), t)) }
    fn tag_high(&self, notes: bool, i: usize) -> f32 { if !notes && self.p.todos.get(i).is_some_and(|t| t.day.is_some() || t.repeat > 0) { 15.0 } else { 0.0 } }
    fn draw_tag(&self, pen: &Pen, x: f32, y: f32, w: f32, i: usize, done: f32, big: bool) {
        let (Some((s, late)), Some(t)) = (self.tag(i, big), self.p.todos.get(i)) else { return };
        let c = if late { self.soft().mix(tinted(RED), 0.75) } else { self.soft() }.alpha(1.0 - 0.4 * done);
        pen.icon(if t.repeat > 0 { icons::REPEAT } else { icons::CALENDAR_DAYS }, x, y + 2.5, 11.0, c);
        pen.short(&s, r(x + 16.0, y, w - 16.0, 16.0), f(12.0), c, Al::Left);
        let end = x + 16.0 + pen.width(&s, f(12.0)) + 6.0;
        if t.early.is_some() && !t.paused && end + 11.0 <= x + w { pen.icon(icons::BELL, end, y + 2.5, 11.0, c); }
    }
    pub fn pick(&mut self, d: i64) { self.picked = d; let m = self.month_of(d); self.turn_to(m); }
    /// The days the Hijri date is moved by, to agree with the moon seen in Morocco.
    fn moon_off(&self) -> i64 { match self.p.get("hijri") { "One day earlier" => -1, "One day later" => 1, _ => 0 } }
    /// Whether the calendar follows the moon.
    pub fn moon(&self) -> bool { self.p.get("calendar") == "Hijri" && hijri(now().0).is_some() }
    fn month_of(&self, d: i64) -> (i32, u32) {
        if self.moon() { return hijri(d + self.moon_off()).map_or(self.month, |(_, m, y)| (y, m)); }
        let (y, m, _) = from_days(d); (y, m)
    }
    /// The first day of the shown month and how many it has.
    fn span(&self) -> (i64, i64) {
        let (y, m) = self.month;
        if let Some((a, n)) = hijri_month(y, m).filter(|_| self.moon()) { return (a - self.moon_off(), n); }
        let (ny, nm) = dates::add_months(y, m, 1);
        let a = to_days(y, m, 1); (a, to_days(ny, nm, 1) - a)
    }
    /// Turns some months on. The Hijri months end where the table of the moon ends.
    pub fn leaf(&mut self, n: i32) { let m = dates::add_months(self.month.0, self.month.1, n); if !self.moon() || hijri_month(m.0, m.1).is_some() { self.turn_to(m); } }
    /// The day and the month, in the calendar that was chosen.
    fn date(&self, d: i64) -> String {
        if let Some((n, m, _)) = hijri(d + self.moon_off()).filter(|_| self.moon()) { return with_month(n, hijri_name(m)); }
        let (_, m, n) = from_days(d); with_month(n, month_name(m))
    }
    /// What must follow after the language or the calendar was changed.
    pub fn follow_settings(&mut self) {
        let (was, side) = (lang::now(), rtl());
        lang::set(self.p.get("language"));
        if was != lang::now() {
            // everything changes sides under the mouse
            if side != rtl() { self.mouse.0 = WIDTH - self.mouse.0; }
            self.over = None; self.over_card = None; self.message.clear();
            self.turn_page(Way::Fade);
        }
        let m = self.month_of(self.picked); self.turn_to(m);
        self.renew(now().0);
    }
    /// Shows another month: the days fade in while the calendar grows or shrinks.
    pub fn turn_to(&mut self, month: (i32, u32)) {
        if month == self.month { return; }
        self.weeks_were = self.week_room();
        self.month_was = self.month; self.month_from = if month > self.month { 1.0 } else { -1.0 };
        self.month = month;
        // its day has moved away
        self.label_on = false; self.anims.retain(|a| a.key != Key::Label);
        self.from(Key::Days, 0.0, 260.0);
    }
    fn week_room(&self) -> f32 { let n = (self.weeks().1 as f32).min(if self.tight { 5.0 } else { 6.0 }); if self.calm() { n } else { self.weeks_were + (n - self.weeks_were) * self.eased(Key::Days) } }
    pub fn city(&self) -> &'static prayer::City { places::known(self.p.get("city")).unwrap_or(&CITIES[0]) }
    /// Puts a page back, or with 0 all of them. The language stays, or one could not read the way back.
    pub fn reset(&mut self, page: usize) {
        let own = self.p.get("language").to_string();
        self.p.reset(page);
        self.p.set("language", &own);
        if matches!(page, 0 | 3) && lang::local() { self.p.set("names", "English"); }
    }
    /// What a country usually does, after one chose a city in another one or put things back.
    pub fn settle_in(&mut self, times: bool, moon: bool) {
        let land = self.city().land;
        if times { self.p.set("method", "Automatic"); self.p.set("asr", if places::hanafi(land) { "Hanafi" } else { "Standard" }); }
        if moon { self.p.set("hijri", if land == "MA" { "One day earlier" } else { "Normal" }); }
        self.follow_settings();
    }
    pub fn method(&self) -> &'static places::Method { places::METHODS.iter().find(|m| m.name == self.p.get("method")).unwrap_or_else(|| places::method_of(self.city().land)) }
    /// The cities that fit what was typed: those of the list first, then those that were found online.
    pub fn found(&self) -> Vec<&'static prayer::City> { let mut all = places::near(&self.find, self.country().land); let more = places::others(&all, &self.places); all.extend(more); all }
    /// The country whose cities are shown.
    pub fn country(&self) -> &'static places::Country { places::country(self.land.unwrap_or(self.city().land)).unwrap_or(&places::world()[0]) }
    pub fn scale(&self) -> f32 { match self.p.get("size") { "Small" => 0.88, "Large" => 1.12, _ => 1.0 } }
    /// The style that is worn, when it is not the glass.
    fn worn(&self) -> Option<&'static Style> { let k = self.p.get("look"); STYLES.iter().find(|s| s.name == k) }
    pub fn styled(&self) -> bool { self.worn().is_some() }
    /// Dark words on a light panel.
    pub fn pale(&self) -> bool { self.worn().is_some_and(|s| s.pale) }
    /// Everything that is drawn from now on takes the colours of the style.
    fn wear(&self) { MARKS.set(self.p.on("marks")); WORN.set(self.worn().map_or((TEXT, false), |s| (C(s.ink), s.pale))); }
    /// The main colour for words, lines and signs: on a light section it has to be darker.
    pub fn tone(&self) -> C { match self.worn() { Some(s) if s.pale => self.accent().mix(C(s.ink), 0.64), _ => self.accent() } }
    /// Whether the colours were changed by hand.
    fn own_look(&self) -> bool { if self.styled() { self.p.get("look colour") != "Style" } else { self.choice("theme").is_empty() } }
    /// Puts on another style. One's own colours are kept, and "Own" brings them back.
    fn put_on(&mut self, v: &str) {
        const KEPT: [&str; 9] = ["look", "look colour", "look hue", "colour", "back", "cards", "hue", "back hue", "card hue"];
        if self.own_look() {
            if v == "Own" { return; }
            let all = KEPT.map(|k| self.p.get(k)).join(";"); self.p.set("look own", &all);
        }
        self.tab = 0;
        if v != "Own" {
            self.p.set("look", v); self.p.set("look colour", "Style");
            if v == "Glass" && self.own_look() { self.set("theme", "Midnight"); }
            return;
        }
        let kept = self.p.get("look own").to_string();
        let kept: Vec<&str> = kept.split(';').collect();
        if kept.len() == KEPT.len() {
            // the colours of the glass only come back when it was the glass
            let n = if STYLES.iter().any(|s| s.name == kept[0]) { 3 } else { KEPT.len() };
            for (k, v) in KEPT.iter().zip(&kept).take(n) { self.p.set(k, v); }
        } else if let Some(s) = self.worn() { self.p.set("look hue", s.hue); self.p.set("look colour", "Custom"); } else { self.p.set("colour", "Custom"); }
    }
    pub fn accent(&self) -> C {
        if let Some(s) = self.worn() { return match self.p.get("look colour") { "Custom" if s.pale => C::hsl(self.hue_of("look hue"), 0.66, 0.70), "Custom" => C::hue(self.hue_of("look hue")), k => C(TONES.iter().find(|c| c.0 == k).map_or(s.accent, |c| c.1)) }; }
        if self.p.get("colour") == "Custom" { return C::hue(self.hue()); } C(COLOURS.iter().find(|c| c.0 == self.p.get("colour")).unwrap_or(&COLOURS[0]).1) }
    /// Things fade, but nothing moves.
    pub fn calm(&self) -> bool { self.p.on("reduced motion") }
    /// The colour of the panel itself, and of what floats over it.
    fn ground(&self) -> C { if let Some(s) = self.worn() { return C(s.back); } let k = self.p.get("back"); if k == "Custom" { return C::hsl(self.hue_of("back hue"), 0.42, 0.11); } C(match BACKS.iter().find(|c| c.0 == k).unwrap_or(&BACKS[0]).1 { 0xFF111216 if self.flat() => 0xFF121418, c => c }) }
    /// The colour of the panel, a little lighter.
    fn lift(&self, by: [u32; 3]) -> C { let c = self.ground().0; C([16, 8, 0].into_iter().zip(by).fold(0xFF000000, |all, (s, n)| all | ((((c >> s) & 255) + n).min(255) << s))) }
    fn over_back(&self) -> C { if let Some(s) = self.worn() { return C(s.over); } self.lift([14, 15, 16]) }
    /// Without any glass: plain colours, no shine and no light.
    pub fn flat(&self) -> bool { self.p.get("style") == "Flat" && !self.styled() }
    /// A picture is behind the panel.
    pub fn pic(&self) -> bool { self.pic_ok && self.takes_picture() }
    /// The picture that was chosen. One of the app is remembered apart for the glass and for the other styles; one's own is there for all.
    pub fn picture(&self) -> &str { match self.p.get("picture") { "Own" => "Own", _ if self.styled() => self.p.get("style picture"), n => n } }
    /// Whether the style can have it behind it: all but the light one.
    pub fn takes_picture(&self) -> bool { self.picture() != "None" && !self.pale() }
    fn dim(&self) -> f32 { self.p.get("dim").parse::<f32>().unwrap_or(55.0).clamp(DIM.0, DIM.1) }
    /// The blur of that picture, in units of length.
    pub fn softness(&self) -> f32 { self.p.get("soft").parse::<f32>().unwrap_or(2.0).clamp(0.0, SOFTEST) }
    /// The thin line around something in the flat style.
    fn rim(&self) -> C { self.lift([24, 26, 30]) }
    /// Light on a piece of glass; the flat style has none.
    fn sheen(&self, pen: &Pen, a: R, q: f32, sheet: f32, edge: f32) { if !self.flat() && !self.pale() { pen.shine(a, q, sheet, edge); } }
    /// The same for something that needs its edge to be seen: a plain line in the flat style.
    pub fn edged(&self, pen: &Pen, a: R, q: f32, sheet: f32, edge: f32) { if let Some(s) = self.worn() { pen.line(a, q, C(s.line).seen((edge * 4.0).min(1.0)), 1.0); } else if self.flat() { pen.line(a, q, self.rim().alpha((edge * 4.0).min(1.0)), 1.0); } else { pen.shine(a, q, sheet, edge); } }
    /// The colour laid over the sections.
    fn tint(&self) -> C { let k = self.p.get("cards"); if k == "Custom" { return C::hsl(self.hue_of("card hue"), 0.8, 0.75).alpha(0.13); } C(CARDS.iter().find(|c| c.0 == k).unwrap_or(&CARDS[0]).1) }
    fn hue_of(&self, k: &str) -> f32 { self.p.get(k).parse::<f32>().unwrap_or(210.0).clamp(0.0, 359.0) }
    fn hue(&self) -> f32 { self.hue_of("hue") }
    /// How much one sees through the panel, in percent.
    pub fn clear(&self) -> f32 { if self.p.on("glass on") && !self.styled() && !self.flat() && !self.pic() { self.see() } else { 0.0 } }
    /// The same, whether the glass is on or not.
    fn see(&self) -> f32 { let g = self.p.get("glass"); CLEAR.iter().find(|c| c.0 == g).map_or_else(|| self.p.get("clear").parse().unwrap_or(48.0), |c| c.1).clamp(0.0, MOST_CLEAR) }

    /// A setting that stands for several others has its own name here.
    pub fn is_on(&self, k: &str) -> bool { match k { "auto" => self.autostart, "top" => self.p.on("show clock") || self.p.on("show weather"), "face" => self.dial_on(), "plan time" => self.plan.time.is_some(), "remind me" => self.p.get("remind") != "Off", k => self.p.on(k) } }
    fn choice(&self, k: &str) -> &str {
        match k {
            "look" => if self.own_look() { "Own" } else { self.worn().map_or("Glass", |s| s.name) },
            "theme" => THEMES.iter().find(|t| (t.1, t.2, t.3) == (self.p.get("colour"), self.p.get("back"), self.p.get("cards"))).map_or("", |t| t.0),
            "top" => match (self.p.on("show clock"), self.p.on("show weather")) { (true, true) => "Both", (true, false) => "Clock", _ => "Weather" },
            k => self.p.get(k),
        }
    }
    pub fn set(&mut self, k: &str, v: &str) {
        match (k, v) {
            ("theme", v) => if let Some(t) = THEMES.iter().find(|t| t.0 == v) { for (k, v) in [("colour", t.1), ("back", t.2), ("cards", t.3)] { self.p.set(k, v); } },
            ("look", v) => self.put_on(v),
            // one's own is for all styles, so it is there instead of the other choice
            ("picture", "Own") => { self.p.set("style picture", "None"); self.p.set("picture", "Own"); }
            ("style picture", v) => { if self.p.get("picture") == "Own" { self.p.set("picture", "None"); } self.p.set(k, v); }
            ("city", v) => {
                let was = self.city().land; self.p.set(k, v); let land = self.city().land;
                if land != was { self.settle_in(true, true); if (land == "US") != (was == "US") { self.p.set("units", if land == "US" { "Fahrenheit" } else { "Celsius" }); } }
            }
            ("face", v @ ("yes" | "no")) => self.p.set("face", if v == "yes" { "Round" } else { "Digits" }),
            ("top", "no") => { if self.is_on("top") { let was = self.choice("top").to_string(); self.p.set("top was", &was); } for k in ["show clock", "show weather"] { self.p.set(k, "no"); } }
            // it comes back as it was
            ("top", "yes") => { let was = match self.p.get("top was") { "Clock" => "Clock", "Weather" => "Weather", _ => "Both" }; self.set("top", was); }
            ("top", v) => for (k, on) in [("show clock", matches!(v, "Both" | "Clock")), ("show weather", matches!(v, "Both" | "Weather"))] { self.p.set(k, if on { "yes" } else { "no" }); },
            (k, v) => self.p.set(k, v),
        }
        if matches!(k, "language" | "calendar" | "hijri") { self.follow_settings(); }
    }
    /// The times of a day in the chosen city, with the minutes that were added.
    pub fn times(&self, day: i64) -> [i64; 5] {
        let (t, plus) = (prayer::times_by(day, self.city(), utc_offset(day), self.method(), self.p.get("asr") == "Hanafi"), self.p.five("adjust"));
        std::array::from_fn(|k| t[k] + plus[k].parse::<i64>().unwrap_or(0).clamp(-30, 30))
    }
    /// Whether the Friday prayer stands in the place of Dhuhr on a day.
    pub fn friday(&self, day: i64) -> bool { self.p.on("jumuah") && weekday(day) == 4 }
    /// The name and the sign of a prayer on a day.
    pub(crate) fn name_of(&self, k: usize, day: i64) -> &'static str { if k == 1 && self.friday(day) { if self.p.get("names") == "Arabic" { "الجمعة" } else if lang::local() { tr("Jumu'ah") } else { "Jumu'ah" } } else { self.prayer_name(k) } }
    fn sign_on(&self, k: usize, day: i64) -> &'static str { if k == 1 && self.friday(day) { icons::MOSQUE } else { PRAYER[k] } }
    /// The height of the bar with the next prayer, and of the whole section.
    fn bar_high(&self) -> f32 { 86.0 }
    fn prayers_high(&self) -> f32 { self.bar_high() + 94.0 }
    /// The order of the sections. One that is missing in the file comes last.
    pub fn order(&self) -> [usize; 4] {
        let mut all: Vec<usize> = vec![];
        for i in self.p.get("order").split(' ').filter_map(|w| PARTS.iter().position(|p| p.0 == w)).chain(0..4) { if !all.contains(&i) { all.push(i); } }
        [all[0], all[1], all[2], all[3]]
    }

    fn soft(&self) -> C { if let Some(s) = self.worn() { return C(s.soft); } C(if self.clear() > 56.0 || self.pic() && !self.flat() { 0xFFDCE0E6 } else { 0xFFB7BDC8 }) }
    pub fn solid(&self) -> bool { self.clear() == 0.0 }
    /// How strongly something lights up under the mouse, a little more while it is clicked.
    fn warm(&self, a: &Act) -> f32 { self.val(Key::Hover(a.clone())) + self.val(Key::Press(a.clone())) * 0.8 }
    /// The name of the button under the mouse. Tasks and notes have theirs at the bottom of the panel.
    pub fn tip(&self) -> Option<&Hit> { self.hit(self.mouse.0, self.mouse.1).filter(|h| !h.tip.is_empty() && !matches!(h.act, Act::Edit(..) | Act::Tick(_) | Act::Field)) }
    pub fn hit(&self, x: f32, y: f32) -> Option<&Hit> { self.hits.iter().rev().find(|h| h.at.has(x, y)) }
    pub fn round(&self, k: f32) -> f32 { if self.p.get("corners") == "Square" { 0.0 } else { k } }

    pub fn clock(&self, min: i64) -> (String, &'static str) {
        let (h, m) = (min.rem_euclid(1440) / 60, min.rem_euclid(60));
        if self.p.get("clock") == "12 hours" { (format!("{}:{m:02}", (h + 11) % 12 + 1), tr(if h < 12 { "AM" } else { "PM" })) } else { (format!("{h:02}:{m:02}"), "") }
    }

    /// The clock with hands.
    fn dial_on(&self) -> bool { self.p.get("face") == "Round" }
    fn top_height(&self) -> f32 { let h = self.top_words(); if self.banner() { h + 10.0 } else { h } }
    /// The picture of the style fills the top of the panel. When the clock stands elsewhere, the picture stays in its section.
    fn banner(&self) -> bool { !self.bare() && !self.pic() && self.styled() && self.p.on("look pic") && self.is_on("top") && self.order()[0] == 0 }
    fn banner_height(&self) -> f32 { EDGE + self.top_height() + GAP + LAP }
    fn top_words(&self) -> f32 { if self.p.on("show clock") { if self.dial_on() || self.p.on("both dates") || self.p.on("show weather") { 132.0 } else { 112.0 } } else if self.p.on("show weather") { 74.0 } else { 0.0 } }

    /// The first day in the calendar, and how many weeks it needs.
    fn weeks(&self) -> (i64, usize) {
        let start = if self.p.get("week") == "Sunday" { 6 } else { 0 };
        let (first, long) = self.span();
        let lead = (weekday(first) as i64 + 7 - start) % 7;
        (first - lead, ((lead + long + 6) / 7) as usize)
    }

    /// The height of each section, 0 when it is hidden.
    fn parts(&self) -> [f32; 4] {
        let on = |k: &str, h: f32| if self.p.on(k) { h } else { 0.0 };
        if self.bare() { return [0.0, 0.0, 0.0, self.bare_height()]; }
        [self.top_height(), on("show prayers", self.prayers_high()), if self.calendar_on() { self.month_high(self.week_room()) } else { 0.0 }, on("show notes", NOTES + self.list)]
    }

    /// The height that shows every chosen part properly: five weeks, and two lines in the lists.
    /// It counts one line more than the calendar has, so the panel keeps some air on low screens.
    pub fn least(&self) -> f32 {
        let on = |k: &str, h: f32| if self.p.on(k) { h + GAP } else { 0.0 };
        let top = self.top_height();
        EDGE + BAR - GAP + if top > 0.0 { top + GAP } else { 0.0 } + on("show prayers", self.prayers_high()) + on("show calendar", 114.0 + 34.0 * 5.0) + on("show notes", if self.bare() { 54.0 } else { NOTES + 56.0 })
    }

    /// One section: a sheet of glass with a thin border. Under the mouse it stands a little higher, with a soft shadow around it.
    fn card(&mut self, pen: &Pen, a: R, warm: f32) {
        let warm = warm.max(self.eased(Key::Card(self.cards.len())));
        self.cards.push(a);
        if let Some(s) = self.worn() {
            let q = self.round(12.0);
            pen.fill(a, q, C(if self.home_now() && self.banner() && a.y < self.banner_height() { s.over } else { s.card }).alpha(if self.pic() { 0.80 } else { 1.0 }));
            if warm > 0.0 { pen.fill(a, q, shade(0xFF).alpha(0.03 * warm.min(1.0))); }
            pen.line(a, q, C(s.line), 1.0);
            return;
        }
        let tint = self.tint();
        if self.flat() {
            pen.fill(a, self.round(12.0), self.lift([12, 13, 15]));
            if tint.0 >> 24 > 0 { pen.fill(a, self.round(12.0), tint); }
            if warm > 0.0 { pen.fill(a, self.round(12.0), shade(0xFF).alpha(0.03 * warm.min(1.0))); }
            return;
        }
        if self.pic() { pen.fill(a, self.round(12.0), C(0xFF101217).alpha(0.42)); }
        if warm > 0.0 { for d in 1..=5 { let d = d as f32; pen.line(r(a.x, a.y + 1.5, a.w, a.h).grow(d), self.round(12.0 + d), C(0xFF000000).alpha(0.22 * (1.0 - d / 6.0) * warm.min(1.0)), 1.0); } }
        if tint.0 >> 24 > 0 { pen.fill(a, self.round(12.0), tint); }
        let (sheet, edge) = if self.setup { (0.075, 0.17) } else { (0.09, 0.26) };
        pen.shine(a, self.round(12.0), sheet + 0.035 * warm, edge + 0.14 * warm);
    }

    /// The height the chosen parts need.
    pub fn needs(&self) -> f32 {
        let all: f32 = self.parts().iter().filter(|h| **h > 0.0).map(|h| h + GAP).sum();
        EDGE + if all > 0.0 { all - GAP } else { 34.0 } + BAR
    }

    /// Text that changes by itself: when it differs, a new picture is needed.
    pub fn stamp(&self) -> (i64, i64) { let (d, s) = now(); (d, s / 60) }

    /// The glass itself, without anything on it.
    pub fn backdrop(&self, pen: &Pen, glass: Option<&mut Sheet>) {
        self.wear();
        let all = r(0.0, 0.0, WIDTH, self.height);
        let radius = self.round(18.0);
        let pic = self.pic();
        // a picture keeps its middle, whatever the height of the panel
        let off = if pic { (self.height - self.glass_height) / 2.0 } else { 0.0 };
        let has_glass = glass.is_some_and(|g| pen.glass_at(all, self.glass_height, off, radius, g).is_ok());
        if self.crop.is_some() && has_glass {} else if has_glass && pic { pen.fill(all, radius, C(0xFF0B0D12).alpha(self.dim() / 100.0)); }
        else { pen.fill(all, radius, self.ground().alpha(if has_glass { 1.0 - self.clear() / 100.0 } else { 1.0 })); }
        self.edged(pen, all, radius, if self.solid() { 0.0 } else { 0.05 }, 0.42);
    }
    /// What the backdrop looks like: as long as this stays the same, so does the backdrop.
    pub fn look(&self) -> (u32, String, bool) { (self.height.to_bits(), format!("{} {} {} {:X} {} {} {} {} {} {} {} {:?}", self.p.get("look"), self.solid(), self.clear(), self.ground().0, self.flat(), self.pic(), self.dim(), self.softness(), self.picture(), self.p.get("own picture"), self.p.get("own part"), self.crop.as_ref().map(|c| c.at)), self.p.get("corners") == "Square") }

    /// Opens or closes the settings. They grow out of their button.
    pub fn flip_setup(&mut self) {
        self.grown = r(EDGE + 4.0, self.height - 40.0, 34.0, 34.0);
        self.setup = !self.setup; self.big = None; self.outside = false;
        self.turn_page(if self.setup { Way::Grow } else { Way::Shrink });
    }
    /// Goes to another page of the settings: deeper ones come from the right, and going back they leave there.
    pub fn go_page(&mut self, n: usize) {
        // from the countries one comes back with one of them; else the page begins anew
        if n == LOCATION && self.sub != COUNTRY { self.land = None; self.here = Here::Idle; }
        if n == COUNTRY { self.left_at[LOCATION] = 0.0; self.scroll[1] = 0.0; }
        let deep = |n: usize| match n { 0 => 0, LOCATION | SOUND | METHOD | LANGUAGE => 2, COUNTRY => 3, _ => 1 };
        let back = deep(n) < deep(self.sub);
        // going back one finds the page as one left it
        if !back { self.left_at[self.sub] = self.scroll[1]; }
        self.scroll[1] = if back { self.left_at[n] } else { 0.0 };
        self.sub = n;
        self.turn_page(Way::Side(if back { -1.0 } else { 1.0 }));
    }
    pub fn home_now(&self) -> bool { self.hello.is_none() && !self.setup && self.big.is_none() && !self.outside }

    pub fn draw(&mut self, pen: &Pen) {
        self.wear();
        self.hits.clear(); self.cards.clear(); self.icon = None;
        self.apart = self.play.is_some() && self.home_now() && self.gentle() && self.floats().is_empty() && self.quick.is_none();
        self.seen = self.seen.wrapping_add(1);
        pen.stand(self.stance());
        if self.crop.is_some() { self.cropping(pen); pen.stand((1.0, 0.0, 0.0, 0.0)); return }
        if let Some(n) = self.greets() { self.welcome(pen, n); pen.stand((1.0, 0.0, 0.0, 0.0)); return }
        if self.setup { self.settings(pen) } else if self.outside { self.weather_page(pen) } else if let Some(notes) = self.big { self.opened(pen, notes) } else {
            // while the panel grows, what has no room yet is cut off
            let cut = self.fits() && self.needs() > self.height + 0.5;
            if cut { pen.clip(r(0.0, 0.0, WIDTH, (self.height - BAR + 2.0).max(0.0))); }
            self.home(pen);
            if cut { pen.unclip(); }
        }
        pen.stand((1.0, 0.0, 0.0, 0.0));
        if self.hello.is_none() { self.bar(pen); }
        self.draw_menu(pen);
        self.draw_tip(pen);
        self.draw_dialog(pen);
        self.draw_quick(pen);
        self.draw_smiles(pen);
        self.place_slips(pen);
        self.place_label(pen);
       
    }

    fn button(&mut self, pen: &Pen, a: R, icon: &str, size: f32, c: C, act: Act, tip: &'static str) {
        let (warm, down) = (self.warm(&act), self.val(Key::Press(act.clone())));
        if warm > 0.0 { let b = a.grow(-1.5 * down); pen.fill(b, self.round(10.0), shade(0x17).seen(warm)); self.sheen(pen, b, self.round(10.0), 0.05 * warm.min(1.0), 0.26 * warm.min(1.0)); }
        let size = size * (1.0 - 0.14 * down);
        let mid = (a.x + a.w / 2.0, a.y + a.h / 2.0);
        pen.icon(icon, mid.0 - size / 2.0, mid.1 - size / 2.0, size, if c == self.soft() { c.mix(letter(), warm.min(1.0)) } else { c });
        self.hits.push(Hit { at: a, act, tip });
    }

    fn bar(&mut self, pen: &Pen) {
        let (y, soft, pinned) = (self.height - 40.0, self.soft(), self.p.on("pinned"));
        let (left, right) = (EDGE + 4.0, WIDTH - EDGE - 4.0);
        if self.setup { let c = self.tone(); self.button(pen, r(left, y, 34.0, 34.0), icons::SETTINGS, 19.0, c, Act::Setup, "Back to the panel"); }
        else { self.button(pen, r(left, y, 34.0, 34.0), icons::SETTINGS, 19.0, soft, Act::Setup, "Settings"); if self.update.is_some() { pen.fill(r(left + 23.0, y + 4.0, 8.0, 8.0), 4.0, self.accent()); } }
        self.button(pen, r(right - 68.0, y, 34.0, 34.0), icons::PIN, 18.0, if pinned { self.tone() } else { soft }, Act::Pin, if pinned { "Stays open. Click to let it hide" } else { "Keep it open" });
        self.button(pen, r(right - 34.0, y, 34.0, 34.0), icons::X, 17.0, soft, Act::Hide, if self.p.on("focus") && self.home_now() { "Hide" } else { "Hide (Esc)" });
        let focus = self.p.on("focus");
        self.button(pen, r(left + 34.0, y, 34.0, 34.0), icons::TARGET, 19.0, if focus { self.tone() } else { soft }, Act::Flip("focus"), if focus { "End focus mode" } else { "Focus mode" });
        let tip = self.hit(self.mouse.0, self.mouse.1).filter(|h| matches!(h.act, Act::Edit(..) | Act::Tick(_) | Act::Field)).map_or("", |h| tr(h.tip));
        // in the middle: something new, or the way out of focus mode
        if self.home_now() && tip.is_empty() && self.message.is_empty() && !self.hearing && (self.hotkey_ok || !self.p.on("key on")) && (focus || self.p.on("show notes")) {
            let (icon, s, key, act) = if focus { (icons::X, "Exit focus", "Esc", Act::Flip("focus")) } else { (icons::PLUS, "Add", "Ctrl+N", Act::Quick(false)) };
            let (a, b) = (pen.width(tr(s), semi(14.0)), pen.width(key, f(12.5)));
            let w = a + b + 55.0;
            let at = r((WIDTH - w) / 2.0, y + 1.0, w, 32.0);
            let (warm, down) = (self.warm(&act).min(1.0), self.val(Key::Press(act.clone())));
            let q = self.round(10.0);
            pen.fill(at.grow(-1.0 * down), q, self.accent().alpha(if self.pale() { 0.30 } else { 0.16 } + 0.10 * warm));
            pen.icon(icon, at.x + 13.0, at.y + 8.5, 15.0, letter());
            pen.text(tr(s), r(at.x + 34.0, at.y - 0.5, a + 4.0, 32.0), semi(14.0), letter(), Al::Left);
            pen.text(key, r(at.x + 34.0 + a + 9.0, at.y, b + 4.0, 32.0), f(12.5), soft, Al::Left);
            self.hits.push(Hit { at, act, tip: "" });
            return;
        }
        let key = self.p.get("key");
        let s = if self.hearing && self.message.is_empty() { tr("Hold two, like Ctrl+Shift+K").into() } else if !tip.is_empty() { tip.to_string() } else if !self.message.is_empty() { self.message.clone() } else if !self.p.on("key on") { String::new() }
            else if ar() { if self.hotkey_ok { format!("\u{200F}{key} للإظهار أو الإخفاء") } else { format!("\u{200F}{key} مستعمل، انظر الإعدادات") } }
            else { let s = lang::say(if self.hotkey_ok { "{} shows or hides this" } else { "{} is taken, see Settings" }, &[key]); if rtl() { format!("\u{200F}{s}") } else { s } };
        let a = r(left + 74.0, y, right - left - 146.0, 34.0);
        pen.short(&s, a, f(13.0), soft, Al::Left);
    }

    fn home(&mut self, pen: &Pen) {
        let (day, sec) = now();
        let mut y = EDGE;
        let parts = self.parts();
        let others: f32 = parts[..3].iter().filter(|h| **h > 0.0).map(|h| h + GAP).sum();
        for i in self.order() {
            let mut h = parts[i];
            if h == 0.0 { continue; }
            // the lists take the room that is left
            if i == 3 { h = self.height - BAR - EDGE - others; }
            if i == 0 && self.banner() { self.head_picture(pen); } else if i < 3 { let a = r(EDGE, y, CARD, h); self.card(pen, a, 0.0); if i == 0 { self.sky_behind(pen, a, day, sec / 60); } }
            match i { 0 => self.top(pen, if self.banner() { y + 7.0 } else { y + 15.0 }, day, sec / 60), 1 => self.prayers(pen, y, day, sec), 2 => self.calendar(pen, y + 8.0, day), _ if self.bare() => self.bare_home(pen, day, sec), _ => self.lists(pen, y, h) }
            y += h + GAP;
        }
        if y == EDGE { pen.text(tr("Everything is hidden. Open Settings to choose."), r(PAD, EDGE + 5.0, IN, 24.0), f(14.0), letter(), Al::Left); }
    }

    /// How many tasks are open, or how many notes there are.
    fn count_of(&self, notes: bool) -> usize { if notes { self.p.notes.len() } else { self.p.todos.iter().filter(|t| !t.done).count() } }
    /// A small number on a tinted plate, around a middle line. Nothing when there is nothing to count. Returns its width.
    fn count(&self, pen: &Pen, x: f32, mid: f32, n: usize) -> f32 {
        if n == 0 { return 0.0; }
        let s = if n > 99 { "99+".to_string() } else { n.to_string() };
        let w = (pen.width(&s, semi(11.5)) + 10.0).max(18.0);
        let a = r(x, mid - 9.0, w, 18.0);
        pen.fill(a, self.round(9.0), self.accent().alpha(0.18));
        pen.text(&s, r(a.x, a.y - 0.5, a.w, a.h), semi(11.5), self.tone().mix(letter(), 0.25), Al::Mid);
        w
    }
    /// "Tasks" and "Quick Notes" in one line, each with its number. Returns where the line ends.
    fn both_counts(&self, pen: &Pen, mut x: f32, mid: f32, size: f32, c: C) -> f32 {
        for (notes, s) in [(false, "Tasks"), (true, "and Quick Notes")] {
            x += pen.text(tr(s), r(x, mid - 10.0, IN, 20.0), f(size), c, Al::Left) + 5.0;
            let w = self.count(pen, x, mid, self.count_of(notes));
            if w > 0.0 { x += w + 5.0; }
        }
        x
    }

    fn weather_icon(&mut self, pen: &Pen, sky: Sky, x: f32, y: f32) {
        self.icon = Some((sky, r(x, y, 46.0, 46.0)));
        if !self.apart { self.draw_icon(pen); }
    }
    /// The weather icon as it is at this moment.
    pub fn draw_icon(&self, pen: &Pen) { if let Some((sky, a)) = self.icon { self.icon_at(pen, sky, a); } }
    fn icon_at(&self, pen: &Pen, sky: Sky, a: R) {
        let at = self.play.unwrap_or(0.0) / weather::PLAY;
        {
            // a picture cannot move its parts: it floats up and down a little
            let (b, z, pi) = (a.grow(3.0), pen.scale(), std::f32::consts::PI);
            if let Some(s) = self.pack.icon(sky, (b.w * z).round() as usize) { return pen.image(r(b.x, b.y - 2.5 * (at * 6.0 * pi).sin() * (at * pi).sin(), b.w, b.h), 0.0, &s, false); }
        }
        weather::draw(pen, sky, a.x, a.y, a.w, at);
    }
    /// The sky of this hour, over the glass of the clock and under its words.
    fn sky_behind(&self, pen: &Pen, a: R, day: i64, min: i64) {
        let z = pen.scale();
        if self.styled() {
            if !self.p.on("look pic") { return; }
            // the section is lower than the picture: its ground is cut, so the words stand on the sky
            // beside the round clock the tower has to stand between the date and the weather: that of the night does when it is larger
            let round = self.dial_on() && self.p.on("show clock");
            let wide = a.w * if round && self.p.get("look") == "Night mosque" { 1.24 } else { 1.0 };
            let high = (wide * 0.46).max(a.h + 4.0);
            let all = r(a.x, if round { a.y + a.h - high + 12.0 } else { a.y - 4.0 }, wide, high);
            if let Some(s) = self.head_shot((all.w * z).round() as usize, (all.h * z).round() as usize) { pen.image_in(a, self.round(12.0), all, &s, true); pen.clip(a); self.lit_words(pen, a.y + 15.0); pen.unclip(); self.edged(pen, a, self.round(12.0), 0.0, 0.42); }
            return;
        }
        if !self.p.on("sky") { return; }
        let k = crate::pack::hour_in(min, day, self.city(), utc_offset(day));
        let Some(s) = self.pack.sky(k, (a.w * z).round() as usize, (a.h * z).round() as usize) else { return };
        pen.image(a, self.round(12.0), &s, true);
        pen.line(a, self.round(12.0), shade(0xFF).alpha(0.2), 1.0);
    }
    fn head_shot(&self, w: usize, h: usize) -> Option<std::rc::Rc<crate::pack::Shot>> { self.pack.head(self.worn()?.heads[(self.dial_on() && self.p.on("show clock")) as usize], w, h) }
    /// The picture of the style, from edge to edge at the top of the panel. The clock stands on it, and the next section reaches over it.
    fn head_picture(&mut self, pen: &Pen) {
        let (a, z) = (r(0.0, 0.0, WIDTH, self.banner_height()), pen.scale());
        self.cards.push(r(0.0, 0.0, WIDTH, a.h - LAP));
        let Some(s) = self.head_shot((a.w * z).round() as usize, (a.h * z).round() as usize) else { return };
        pen.clip(a);
        // only the upper corners are round: the lower ones are cut off
        pen.image_in(r(0.0, 0.0, WIDTH, a.h + 20.0), self.round(18.0), a, &s, true);
        self.lit_words(pen, EDGE + 7.0);
        self.edged(pen, r(0.0, 0.0, WIDTH, self.height.max(a.h + 20.0)), self.round(18.0), 0.0, 0.42);
        pen.unclip();
    }
    /// Soft round lights behind the clock and the weather, so dark words can be read on a bright picture. They end before the corners of the panel.
    fn lit_words(&self, pen: &Pen, y: f32) {
        if !self.pale() { return; }
        let c = 0xF6FBF4;
        let glow = |x: f32, dy: f32, q: f32, k: f32| { let x = if rtl() { WIDTH - x } else { x }; pen.art(x - q, y + dy - q, 2.0 * q).disc(64.0, 64.0, 64.0, &Paint::Rad(64.0, 64.0, 64.0, &[(0.0, c, k), (0.5, c, k * 0.72), (1.0, c, 0.0)])) };
        // beside the round clock the words stand in the middle
        if self.dial_on() && self.p.on("show clock") { glow(176.0, 88.0, 76.0, 0.50); glow(246.0, 92.0, 72.0, 0.56); } else { glow(76.0, 79.0, 92.0, 0.52); glow(138.0, 75.0, 86.0, 0.40); }
        glow(WIDTH - 66.0, 75.0, 78.0, 0.50);
    }
    /// The round clock, on a square of 106.
    fn dial(&self, pen: &Pen, x: f32, y: f32, size: f32, min: i64) {
        let (a, accent) = (pen.art(x, y, size), self.accent().0 & 0xFFFFFF);
        let one = |c: u32, k: f32| [(0.0, c, k), (1.0, c, k)];
        let disc = |q: f32, c: u32, k: f32| a.disc(64.0, 64.0, q, &Paint::Lin(0.0, 0.0, 128.0, 0.0, &one(c, k)));
        let line = |from: (f32, f32), to: (f32, f32), w: f32, k: f32| a.line(from, to, w, &Paint::Lin(0.0, 0.0, 128.0, 0.0, &one(shade(0).0, k)));
        let (plate, k) = match self.worn() { Some(s) if s.pale => (s.card & 0xFFFFFF, 0.72), _ => (0x0C1220, 0.5) };
        disc(62.0, plate, k);
        a.ring(64.0, 64.0, 62.0, 1.8, &Paint::Lin(0.0, 0.0, 128.0, 0.0, &one(accent, 0.6)));
        let to = |turn: f32, far: f32| { let (s, c) = (turn * std::f32::consts::TAU).sin_cos(); (64.0 + s * far, 64.0 - c * far) };
        for i in 0..12 { let (t, big) = (i as f32 / 12.0, i % 3 == 0); line(to(t, if big { 46.0 } else { 50.5 }), to(t, 55.0), if big { 3.0 } else { 2.0 }, if big { 0.95 } else { 0.5 }); }
        let (h, m) = (min.rem_euclid(720) as f32 / 720.0, min.rem_euclid(60) as f32 / 60.0);
        for (t, far, w) in [(h, 27.0, 5.6), (m, 42.0, 3.8)] { line(to(t, -7.0), to(t, far), w, 1.0); }
        disc(4.6, accent, 1.0);
    }
    /// The part of the picture that the moving icon needs, in pixels.
    pub fn icon_part(&self, z: f32) -> R { match self.icon { Some((_, a)) if self.apart => { let a = flip(&a.grow(6.5), WIDTH); r(a.x * z, a.y * z, a.w * z, a.h * z) } _ => R::default() } }
    /// The icon moves once, when the panel opens or the mouse comes to it.
    pub fn play_icon(&mut self) { if self.motion && !self.calm() && self.play.is_none() && self.p.on("show weather") { self.play = Some(0.0); } }
    pub fn near_icon(&mut self) {
        let near = self.home_now() && self.icon.is_some_and(|i| i.1.has(self.mouse.0, self.mouse.1));
        if near && !self.near_icon && self.icon.is_some() { self.play_icon(); }
        self.near_icon = near;
    }

    fn top(&mut self, pen: &Pen, y: f32, day: i64, min: i64) {
        let soft = if self.styled() { if !self.p.on("look pic") { self.soft() } else if self.pale() { self.soft().mix(letter(), 0.85) } else { C(0xFFE2E6EC) } } else if self.p.on("sky") { C(0xFFE2E6EC) } else { self.soft() };
        let clock = self.p.on("show clock");
        let dial = clock && self.dial_on();
        // the round clock stands first, and the words in lines beside it
        let (left, room, both) = (EDGE + 128.0, CARD - 143.0, self.p.on("both dates"));
        let from = y + if both { 7.0 } else { 17.0 };
        // what is left for the weather beside the two lines
        let mut free = [room; 2];
        if dial {
            self.dial(pen, EDGE + 13.0, y - 2.0, 106.0, min);
            let (t, half) = self.clock(min);
            let n = pen.text(&t, r(left - 2.0, from, IN, 40.0), light(30.0), letter(), Al::Left);
            pen.text(half, r(left + n + 3.0, from + 12.0, 40.0, 22.0), f(13.0), soft, Al::Left);
            let (year, m, d) = from_days(day);
            // short names, so there is air around them
            let (sun, moon) = (with_month(d, month_short(m)), dates::hijri_text(day + self.moon_off()));
            let (first, second) = if self.moon() { (moon, with_year(&sun, year)) } else { (sun, moon) };
            let name = with_day(day_short(day), &first);
            free[0] -= pen.text(&name, r(left, from + 43.0, IN, 21.0), semi(15.0 * (room / pen.width(&name, semi(15.0))).min(1.0)), letter(), Al::Left) + 12.0;
            if both { free[1] -= pen.text(&second, r(left, from + 65.0, IN, 20.0), f(14.0), soft, Al::Left) + 12.0; }
        } else if clock {
            let (t, half) = self.clock(min);
            let n = pen.text(&t, r(PAD - 3.0, y, IN, 56.0), light(54.0), letter(), Al::Left);
            pen.text(half, r(PAD + n + 2.0, y + 26.0, 40.0, 24.0), f(15.0), soft, Al::Left);
            let (year, m, d) = from_days(day);
            let (sun, moon) = (with_month(d, month_name(m)), dates::hijri_text(day + self.moon_off()));
            let (first, second) = if self.moon() { (moon, with_year(&sun, year)) } else { (sun, moon) };
            // a long date would run into the tower of the picture
            let name = if self.styled() && self.p.on("look pic") { day_short(day) } else { day_name(day) };
            pen.text(&with_day(name, &first), r(PAD, y + 62.0, IN, 21.0), semi(15.0), letter(), Al::Left);
            if self.p.on("both dates") { pen.text(&second, r(PAD, y + 83.0, IN, 20.0), f(14.0), soft, Al::Left); }
        }
        if !self.p.on("show weather") { return; }
        let Some(k) = self.weather.as_ref().filter(|w| w.age() < 43200) else {
            // nothing to show yet: one quiet line, the rest of the panel works as always
            let s = if self.offline { if dial { "No internet" } else { "No internet for the weather" } } else { "Getting the weather" };
            pen.text(tr(s), if dial { r(PAD, from + 11.0, IN, 21.0) } else if clock { r(PAD, y + 62.0, IN, 21.0) } else { r(PAD, y, IN, 44.0) }, f(13.0), soft, if clock { Al::Right } else { Al::Left });
            return;
        };
        let (words, icon) = sky(k.code, k.day);
        let (now, range, place) = (self.degrees(k.now), if k.age() > 7200 { lang::hours_ago((k.age() + 1800) as u64 / 3600) } else { lang::from_to(&self.degrees(k.min), &self.degrees(k.max)) }, if self.styled() && self.p.on("look pic") { self.city().title().to_string() } else { format!("{}{}{}", tr(words), lang::comma(), self.city().title()) });
        if k.more.is_some() && self.p.on("weather more") && self.home_now() {
            let at = if dial { r(PAD + IN - 108.0, y, 116.0, 100.0) } else if clock { r(PAD + IN - 150.0, y, 158.0, 104.0) } else { r(EDGE + 4.0, y - 5.0, CARD - 8.0, 54.0) };
            let warm = self.warm(&Act::Outside).min(1.0);
            if warm > 0.0 { pen.fill(at, self.round(10.0), if self.styled() || self.p.on("sky") { C(0xFFFFFFFF).alpha(0.10 * warm) } else { shade(0x17).seen(warm) }); }
            self.hits.push(Hit { at, act: Act::Outside, tip: "More about the weather" });
        }
        let row = if clock {
            let top = if dial { from + 1.0 } else { y + 9.0 };
            let n = pen.text(&now, r(PAD, top, IN, 38.0), light(29.0), letter(), Al::Right);
            self.weather_icon(pen, icon, PAD + IN - n - 50.0, top - 4.0);
            y + 62.0
        } else {
            self.weather_icon(pen, icon, PAD - 4.0, y - 1.0);
            pen.text(&now, r(PAD + 48.0, y, IN, 44.0), light(29.0), letter(), Al::Left);
            y + 2.0
        };
        if dial {
            let end = PAD + IN;
            for (k, (s, c)) in [(self.city().title(), letter()), (range.as_str(), soft)].into_iter().enumerate() { let w = free[k].min(pen.width(s, f(14.0)) + 1.0); pen.short(s, r(end - w, from + 43.0 + 22.0 * k as f32, w, 21.0), f(14.0), c, Al::Right); }
            return;
        }
        pen.text(&place, r(PAD, row, IN, 21.0), f(14.0), letter(), Al::Right);
        pen.text(&range, r(PAD, row + 21.0, IN, 20.0), f(14.0), soft, Al::Right);
    }

    /// The prayer that comes next, and its minute counted from today.
    fn next_prayer(&self, day: i64, sec: i64) -> (usize, i64) {
        // far in the north Isha of the day before can be after midnight
        let late = self.times(day - 1)[4] - 1440;
        if late * 60 > sec { return (4, late); }
        let today = self.times(day);
        today.iter().position(|t| t * 60 > sec).map_or_else(|| (0, self.times(day + 1)[0] + 1440), |i| (i, today[i]))
    }
    /// The prayer the bar tells about: the one that was clicked, otherwise the next one.
    fn told(&self, day: i64, sec: i64) -> (usize, i64) {
        let next = self.next_prayer(day, sec);
        match self.asked { Some(k) if self.tomorrow => (k, self.times(day + 1)[k] + 1440), Some(k) if k != next.0 => (k, self.times(day)[k]), _ => next }
    }
    /// Another click on the same one goes back to the next prayer.
    pub fn ask_prayer(&mut self, k: usize) {
        let (day, sec) = now();
        self.asked = if self.asked == Some(k) || !self.tomorrow && self.next_prayer(day, sec).0 == k { None } else { Some(k) };
    }
    /// The time left until a minute of the day, or since then.
    fn until(at: i64, sec: i64) -> String {
        if at * 60 <= sec {
            let ago = (sec - at * 60) / 60;
            return match (ar(), ago) { (true, 0) => "الآن".into(), (_, 0) => tr("now").into(), (true, n) if n < 60 => format!("قبل {n} د"), (true, n) => format!("قبل {} س {:02} د", n / 60, n % 60), (_, n) if n < 60 => lang::say("{} min ago", &[&n.to_string()]), (_, n) => lang::say("{} h {} min ago", &[&(n / 60).to_string(), &format!("{:02}", n % 60)]) };
        }
        let left = (at * 60 - sec + 59) / 60;
        if ar() { if left < 60 { format!("بعد {left} د") } else { format!("بعد {} س {:02} د", left / 60, left % 60) } } else if left < 60 { lang::say("in {} min", &[&left.to_string()]) } else { lang::say("in {} h {} min", &[&(left / 60).to_string(), &format!("{:02}", left % 60)]) }
    }

    /// The next prayer on a tinted bar, and the five times under it.
    fn prayers(&mut self, pen: &Pen, y: f32, day: i64, sec: i64) {
        let (soft, turn) = (self.soft(), self.tomorrow);
        let ((next, _), (i, at), asked) = (self.next_prayer(day, sec), self.told(day, sec), self.asked.is_some());
        let v = pen.veil(r(EDGE, y, CARD, self.prayers_high()), self.eased(Key::Times));
        let high = self.bar_high();
        let bar = r(EDGE, y, CARD, high);
        // only the upper corners are round: the lower ones are cut off
        let warm = self.warm(&Act::Tomorrow).min(1.0);
        pen.clip(bar);
        pen.fill(r(bar.x, bar.y, bar.w, bar.h + 20.0), self.round(12.0), self.accent().alpha(if self.pale() { 0.24 } else { 0.15 } + 0.06 * warm));
        pen.unclip();
        // the time may be one of tomorrow
        let that = day + (at >= 1440) as i64;
        let (b, size) = (r(EDGE + 14.0, y + 18.0, 50.0, 50.0), 28.0);
        pen.fill(b, self.round(13.0), shade(0x12));
        pen.icon(if turn && !asked { icons::CALENDAR_DAYS } else { self.sign_on(i, that) }, b.x + (b.w - size) / 2.0, b.y + (b.h - size) / 2.0, size, if turn || i != next { soft } else { tinted(SKY[i]) });
        let plain = turn && !asked;
        let arabic = !plain && self.p.get("names") == "Arabic";
        let (small, name, side) = if asked && (turn || i != next) { (if turn { "Tomorrow" } else { "Today" }, self.name_of(i, that).to_string(), Self::until(at, sec)) } else if turn { ("Tomorrow", self.date(day + 1), tr("Back to today").to_string()) } else { ("Next prayer", self.name_of(i, that).to_string(), Self::until(at, sec)) };
        let x = b.x + b.w + 13.0;
        pen.text(tr(small), r(x, y + 15.0, IN, 19.0), f(13.0), soft, Al::Left);
        pen.text(&name, r(x, y + 34.0, IN, 34.0), semi(if plain { 19.0 } else if arabic { 25.0 } else { 23.0 }), letter(), Al::Left);
        if !plain {
            // how long it still takes, and below it the time
            let w = pen.width(&side, semi(16.0)) + 24.0;
            let a = r(PAD + IN + 2.0 - w, y + 14.0, w, 30.0);
            pen.fill(a, self.round(15.0), self.accent().alpha(if self.pale() { 0.42 } else { 0.24 }));
            pen.text(&side, r(a.x, a.y - 0.5, a.w, a.h), semi(16.0), letter(), Al::Mid);
            let (t, half) = self.clock(at);
            pen.text(format!("{t} {half}").trim_end(), r(PAD, y + 48.0, IN - 8.0, 26.0), semi(17.0), letter(), Al::Right);
        } else { pen.text(&side, r(PAD, y, IN, high), semi(14.0), letter(), Al::Right); }
        // the bar also opens the times for tomorrow
        self.hits.push(Hit { at: bar, act: Act::Tomorrow, tip: if turn { "" } else { "Times for tomorrow" } });
        self.five(pen, y + high + 9.0, day, sec, turn);
        pen.unveil(v);
    }
    /// The five prayers side by side, 76 high.
    fn five(&mut self, pen: &Pen, y: f32, day: i64, sec: i64, turn: bool) {
        let (accent, soft) = (self.accent(), self.soft());
        let (today, after) = (self.times(day), self.times(day + 1));
        let next = today.iter().position(|t| t * 60 > sec);
        let (i, at) = self.next_prayer(day, sec);
        let arabic = self.p.get("names") == "Arabic";
        let w = (IN + 14.0 - 8.0) / 5.0;
        // the highlight slides on to the next prayer, or to the one that was clicked
        let lit = self.asked.or((!turn).then_some(i));
        if let Some(lit) = lit { let x = self.slide_to(Move::Prayer, rtl() as i64, [(w + 2.0) * lit as f32, 0.0])[0]; let a = r(PAD - 7.0 + x, y, w, 76.0); if self.styled() { pen.fill(a, self.round(12.0), if self.pale() { accent.mix(WHITE, 0.2) } else { accent.alpha(0.2) }); } else if self.flat() { pen.fill(a, self.round(12.0), if self.tint().0 >> 24 > 0 { shade(0xFF).alpha(0.10) } else { self.lift([26, 29, 34]) }); } else { pen.shine(a, self.round(12.0), 0.17, 0.50); } }
        for k in 0..5 {
            let b = r(PAD - 7.0 + (w + 2.0) * k as f32, y, w, 76.0);
            let (on, lit) = (k == i && !turn, lit == Some(k));
            let act = Act::Prayer(k);
            if !lit { pen.fill(b, self.round(12.0), shade(0x17).seen(self.warm(&act).min(1.0))); }
            self.hits.push(Hit { at: b, act, tip: "" });
            let min = if turn { after[k] } else if on { at } else { today[k] };
            // prayers that have passed today step back a little
            let past = !turn && next.is_some_and(|n| k < n);
            let word = if lit && self.pale() { DARK } else if past && !lit { soft } else { letter() };
            pen.icon(self.sign_on(k, day + turn as i64), b.x + (w - 21.0) / 2.0, b.y + 7.0, 21.0, if lit && self.pale() { DARK } else if on { SKY[k] } else if past && !lit { soft.alpha(0.75) } else { soft });
            pen.text(self.name_of(k, day + turn as i64), r(b.x, b.y + 30.0, w, 21.0), f(if arabic { 16.0 } else { 14.0 }), word, Al::Mid);
            pen.text(&self.clock(min).0, r(b.x, b.y + 50.0, w, 20.0), semi(15.0), word, Al::Mid);
        }
    }

    fn calendar(&mut self, pen: &Pen, y: f32, today: i64) {
        let soft = self.soft();
        let ((yy, mm), (first, long), moon, off) = (self.month, self.span(), self.moon(), self.moon_off());
        let title = with_year(if moon { hijri_name(mm) } else { month_head(mm) }, yy);
        let t = r(PAD - 8.0, y, pen.width(&title, semi(17.0)) + 42.0, 34.0);
        pen.fill(t, self.round(10.0), shade(0x17).seen(self.warm(&Act::Today)));
        pen.icon(icons::CALENDAR_DAYS, PAD, y + 8.0, 18.0, soft);
        pen.text(&title, r(PAD + 26.0, y, IN, 34.0), semi(17.0), letter(), Al::Left);
        // the month of the other calendar, small, as far as there is room
        if self.p.on("both dates") {
            let (mid, top) = (first + long / 2, y);
            let other = if moon { let (y, m, _) = from_days(mid); Some((month_head(m), y)) } else { hijri(mid + off).map(|(_, m, y)| (hijri_name(m), y)) };
            if let Some((m, y)) = other {
                let x = t.x + t.w - 1.0;
                if let Some(s) = [with_year(m, y), m.to_string()].into_iter().find(|s| x + pen.width(s, f(12.5)) <= PAD + IN - 64.0) { pen.text(&s, r(x, top + 1.0, IN, 34.0), f(12.5), soft, Al::Left); }
            }
        }
        self.hits.push(Hit { at: t, act: Act::Today, tip: "Back to today" });
        self.button(pen, r(PAD + IN - 62.0, y, 34.0, 34.0), icons::CHEVRON_LEFT, 18.0, soft, Act::Month(-1), "Month before");
        self.button(pen, r(PAD + IN - 26.0, y, 34.0, 34.0), icons::CHEVRON_RIGHT, 18.0, soft, Act::Month(1), "Month after");
        let (from, w) = (self.weeks().0, IN / 7.0);
        for k in 0..7 { pen.text(day_letters(from + k), r(PAD + w * k as f32, y + 38.0, w, 22.0), f(13.0), soft, Al::Mid); }
        let room = 34.0 * self.week_room();
        let grid = r(EDGE, y + 60.0, CARD, room + 2.0);
        pen.clip(grid);
        // the old month leaves to one side while the new one comes from the other
        let (t, side) = (self.eased(Key::Days), if self.calm() { 0.0 } else { 46.0 * self.month_from });
        if t < 1.0 {
            let v = pen.veil(grid, (1.0 - 2.2 * self.val(Key::Days)).max(0.0));
            pen.stand((1.0, 0.0, 0.0, -side * t));
            let month = std::mem::replace(&mut self.month, self.month_was);
            self.days(pen, y, today, false);
            self.month = month;
            pen.unveil(v);
        }
        let v = pen.veil(grid, t);
        pen.stand((1.0, 0.0, 0.0, side * (1.0 - t)));
        self.days(pen, y, today, true);
        pen.stand(self.stance());
        pen.unveil(v); pen.unclip();
    }
    /// The days of the month that is set. The old month is only a picture, without anything to click.
    fn days(&mut self, pen: &Pen, y: f32, today: i64, live: bool) {
        let (accent, soft) = (self.accent(), self.soft());
        let ((first, long), moon, off, (from, weeks)) = (self.span(), self.moon(), self.moon_off(), self.weeks());
        let w = IN / 7.0;
        let high = if self.tight && weeks > 5 { 34.0 * 5.0 / weeks as f32 } else { 34.0 };
        // the outline of the clicked day slides there, and starts from today
        if let Some(k) = Some(self.picked - from).filter(|k| live && (0..weeks as i64 * 7).contains(k)) {
            let tag = self.month.0 as i64 * 100 + self.month.1 as i64 + ((lang::now() as i64) << 40);
            let to = [PAD + w * (k % 7) as f32 + (w - 36.0) / 2.0, high * (k / 7) as f32];
            let at = self.slide_to(Move::Day, tag, to);
            if self.picked != today || at != to { pen.line(r(at[0], y + 62.0 + at[1], 36.0, high - 2.0), self.round(10.0), self.tone(), 1.5); }
        }
        let marks = self.p.on("marks");
        if marks { self.marks(pen, y, high, today); }
        for k in 0..weeks * 7 {
            let d = from + k as i64;
            let cell = r(PAD + w * (k % 7) as f32, y + 61.0 + high * (k / 7) as f32, w, high);
            let b = r(cell.x + (w - 36.0) / 2.0, cell.y + 1.0, 36.0, high - 2.0);
            let n = if moon { hijri(d + off).map_or(String::new(), |h| h.0.to_string()) } else { from_days(d).2.to_string() };
            let (now, out) = (d == today, d < first || d >= first + long);
            let q = self.round(10.0);
            if now { pen.fill(b, q, accent); } else { pen.fill(b, q, shade(0x17).seen(self.warm(&Act::Day(d)))); }
            // today stays a plain square; its holiday is named by the label and the card
            let feasts = if now { vec![] } else { self.feasts(d) };
            let star = marks && !out && feasts.iter().any(|h| h.kind == Kind::Religious);
            let gold = if star { star_mark(pen, b, self.val(Key::Hover(Act::Day(d)))) } else { letter() };
            let plate = marks && !out && !feasts.is_empty();
            let c = if now { DARK } else if plate { gold } else if out { soft.alpha(0.65) } else if weekday(d) >= 5 { soft } else { letter() };
            pen.text(&n, r(b.x, b.y - 1.0, b.w, b.h), if now || star { semi(14.0) } else { f(14.0) }, c, Al::Mid);
            if !feasts.is_empty() && !plate {
                underline(pen, b.x + b.w / 2.0, b.y + 25.0 - (34.0 - high) * 0.7, &colours(&feasts), self.val(Key::Hover(Act::Day(d))), if out { 0.6 } else { 1.0 });
            }
            if live { self.hits.push(Hit { at: cell, act: Act::Day(d), tip: "" }); }
        }
    }
    /// Whether a day is one of the three white days: the 13th, 14th and 15th of the Hijri month.
    pub fn white(&self, d: i64) -> bool { self.p.on("marks") && hijri(d + self.moon_off()).is_some_and(|h| (13..=15).contains(&h.0)) }
    fn white_mark(&self, pen: &Pen, a: R, seen: f32) { let q = self.round(a.h / 2.0); pen.fill(a, q, self.tone().alpha(0.13 * seen)); pen.line(a, q, self.tone().mix(letter(), 0.4).alpha(0.5 * seen), 1.0); }
    fn public_mark(&self, pen: &Pen, a: R) { pen.fill(a, self.round(10.0), tinted(SAND).alpha(0.25)); }
    /// What lies behind the days: days that belong together share one mark, as far as they stand in one week.
    fn marks(&self, pen: &Pen, y: f32, high: f32, today: i64) {
        let ((first, long), (from, weeks), w) = (self.span(), self.weeks(), IN / 7.0);
        let out = |d: i64| d < first || d >= first + long;
        for public in [false, true] {
            let marked = |d: i64| if public { d != today && !out(d) && { let h = self.feasts(d); !h.is_empty() && h.iter().all(|h| h.kind == Kind::Official) } } else { self.white(d) };
            for row in 0..weeks as i64 {
                let mut k = 0;
                while k < 7 {
                    let d = from + row * 7 + k;
                    let n = (0..7 - k).take_while(|i| marked(d + i)).count() as i64;
                    if n == 0 { k += 1; continue; }
                    let a = r(PAD + w * k as f32 + (w - 36.0) / 2.0, y + 62.0 + high * row as f32, w * (n - 1) as f32 + 36.0, high - 2.0);
                    if public { self.public_mark(pen, a); } else { self.white_mark(pen, a, if out(d) && out(d + n - 1) { 0.45 } else { 1.0 }); }
                    k += n;
                }
            }
        }
    }
    /// The height of the calendar with so many weeks.
    fn month_high(&self, weeks: f32) -> f32 { 80.0 + 34.0 * weeks }

    /// The words of a label: for each holiday its name and its kind, nothing else.
    fn label_words(&self, pen: &Pen) -> Vec<(IDWriteTextLayout, Option<Kind>)> {
        let mut all: Vec<_> = self.holidays.get(&self.label).into_iter().flatten().filter_map(|h| Some((pen.layout(lang::holiday(&h.name), 280.0, semi(13.5), true)?, Some(h.kind)))).collect();
        if self.white(self.label) { all.extend(pen.layout(tr("White days"), 280.0, semi(13.5), true).map(|l| (l, None))); }
        all
    }
    /// The colour and the second line of a label. The white days are no holiday.
    fn label_kind(&self, k: Option<Kind>) -> (C, &'static str) { k.map_or((self.tone(), tr("13, 14 and 15 of the Hijri month")), kind) }
    /// Finds the place of the label: above its day, or below when there is no room, and always inside the panel.
    fn place_label(&mut self, pen: &Pen) {
        self.label_at = None;
        if !self.home_now() || self.menu.is_some() || self.val(Key::Label) <= 0.0 { return; }
        let Some(day) = self.day_at(self.label) else { return };
        let words = self.label_words(pen);
        if words.is_empty() { return; }
        let (mut w, mut h) = (0.0f32, 18.0 + 9.0 * (words.len() - 1) as f32);
        for (name, k) in &words { let a = Pen::size(name); w = w.max(a.0).max(pen.width(self.label_kind(*k).1, f(12.5)) + 16.0); h += a.1 + 22.0; }
        let (a, up) = self.beside(day, w + 54.0, h, if self.p.on("marks") { 7.0 } else { 4.0 }, true);
        self.label_at = Some(a); self.label_up = up;
    }
    fn day_at(&self, d: i64) -> Option<R> { self.hits.iter().find(|h| h.act == Act::Day(d)).map(|h| h.at) }
    /// A place next to a day, on the wished side when there is room for it. True when it is above.
    fn beside(&self, day: R, w: f32, h: f32, gap: f32, up: bool) -> (R, bool) {
        let (over, under) = (day.y - h - gap, day.y + day.h + gap);
        let (fits, below) = (over >= EDGE, under + h <= self.height - EDGE);
        let up = if up { fits || !below } else { fits && !below };
        let y = (if up { over } else { under }).min(self.height - EDGE - h).max(EDGE);
        (r((day.x + (day.w - w) / 2.0).clamp(EDGE + 4.0, (WIDTH - EDGE - 4.0 - w).max(EDGE + 4.0)), y, w, h), up)
    }

    pub fn slip_open(&self, d: i64) -> bool { self.slips.iter().any(|s| s.on && s.day == d) }
    /// A click on a day: it is picked, and when it is a holiday its card opens. A second click closes the card.
    pub fn tap(&mut self, d: i64) {
        let open = self.slip_open(d);
        self.fold();
        self.pick(d);
        if open || !self.holidays.contains_key(&d) { return; }
        self.change(&[Key::Slip(d)], 220.0, |u| { u.slips.retain(|s| s.day != d); u.slips.push(Slip { day: d, on: true, at: None, up: true }); });
    }
    /// Closes the card. True when there was one.
    pub fn fold(&mut self) -> bool {
        let Some(d) = self.slips.iter().find(|s| s.on).map(|s| s.day) else { return false };
        self.change(&[Key::Slip(d)], 160.0, |u| for s in &mut u.slips { s.on = false; });
        true
    }
    fn slip_words(&self, pen: &Pen, d: i64) -> Option<Words> {
        let all = self.feasts(d);
        if all.is_empty() { return None; }
        let name = pen.layout(&all.iter().map(|h| lang::holiday(&h.name)).collect::<Vec<_>>().join("\n"), 220.0, semi(15.0), true)?;
        let kinds: Vec<Kind> = KINDS.iter().map(|k| k.0).filter(|k| all.iter().any(|h| h.kind == *k)).collect();
        let when = countdown(d - now().0, all.iter().any(|h| h.moves));
        let (a, plates) = (Pen::size(&name), kinds.iter().map(|k| pen.width(kind(*k).1, f(12.5)) + 43.0).sum::<f32>() - 6.0);
        // the sign, the name and the cross; the plates; the days left
        let w = (a.0 + 92.0).max(plates + 28.0).max(pen.width(&when, f(13.0)) + 52.0).max(184.0);
        Some(Words { name, w: w.min(CARD - 8.0), h: a.1.max(32.0) + 83.0, kinds, when })
    }
    /// Finds the place of the open card. In the upper weeks it hangs below its day, in the lower ones it stands above, so it stays on the calendar.
    fn place_slips(&mut self, pen: &Pen) {
        if !self.home_now() { self.slips.clear(); return; }
        let mut all = std::mem::take(&mut self.slips);
        let mid = { let mut days = self.hits.iter().filter(|h| matches!(h.act, Act::Day(_))).map(|h| h.at.y); let top = days.next().unwrap_or(0.0); (top + days.next_back().unwrap_or(top)) / 2.0 };
        for s in all.iter_mut().filter(|s| s.on) {
            let found = self.day_at(s.day).and_then(|a| self.slip_words(pen, s.day).map(|w| self.beside(a, w.w, w.h, 6.0, a.y >= mid)));
            // without its day there is nothing to show
            (s.on, s.at, s.up) = match found { Some((a, up)) => (true, Some(a), up), None => (false, None, true) };
            if let Some(a) = s.at {
                self.hits.push(Hit { at: a, act: Act::Slip, tip: "" });
                let x = cross(a);
                self.hits.push(Hit { at: x, act: Act::Shut, tip: "" });
            }
        }
        self.slips = all;
        let seen: Vec<bool> = self.slips.iter().map(|s| s.at.is_some() && (s.on || self.val(Key::Slip(s.day)) > 0.0)).collect();
        let mut k = seen.into_iter(); self.slips.retain(|_| k.next() == Some(true));
    }

    /// The sheets of glass that float over the panel: the cards by their number, then the label. For each its place, how round it is, and how clearly it shows.
    pub fn floats(&self) -> Vec<(Option<usize>, R, f32, f32)> {
        // they glide the last bit to their place, away from the day
        let still = self.calm();
        let glide = |a: R, k: f32, up: bool, far: f32| if still { a } else { r(a.x, a.y + far * (1.0 - k) * if up { 1.0 } else { -1.0 }, a.w, a.h) };
        let mut all: Vec<_> = self.slips.iter().enumerate().filter_map(|(i, s)| { let k = self.eased(Key::Slip(s.day)); s.at.map(|a| (Some(i), glide(a, k, s.up, 7.0), self.round(14.0), k)) }).collect();
        if let Some(a) = self.label_at { let k = self.eased(Key::Label); all.push((None, glide(a, k, self.label_up, 4.0), self.round(11.0), k)); }
        all
    }
    /// Draws one of them, after what lies under it was blurred.
    pub fn draw_float(&self, pen: &Pen, (which, a, q, k): (Option<usize>, R, f32, f32)) {
        self.wear();
        let v = pen.veil(a.grow(12.0), k);
        let slip = which.and_then(|i| self.slips.get(i));
        let day = slip.map_or(self.label, |s| s.day);
        let c = self.holidays.get(&day).and_then(|h| h.first()).map_or(self.tone(), |h| kind(h.kind).0);
        // a soft shadow, and around it a faint glow in the colour of the holiday
        let far = if slip.is_some() { 10 } else { 6 };
        for d in 1..=far { let (d, t) = (d as f32, 1.0 - d as f32 / (far + 1) as f32); pen.line(a.grow(d), q + d, C(0xFF000000).alpha(0.20 * t * t), 1.0); pen.line(a.grow(d), q + d, c.alpha(0.13 * t * t), 1.0); }
        pen.fill(a, q, self.over_back().alpha(if self.flat() { 1.0 } else { 0.746 }));
        pen.fill(a, q, c.alpha(0.045));
        self.edged(pen, a, q, 0.08, 0.46);
        match slip { Some(s) => self.draw_slip(pen, a, s.day), None => self.draw_label(pen, a) }
        pen.unveil(v);
    }
    fn draw_label(&self, pen: &Pen, a: R) {
        let (mut y, marks) = (a.y + 8.0, self.p.on("marks"));
        // a small point shows which day it speaks of
        if let Some(day) = self.day_at(self.label).filter(|_| marks) {
            let x = (day.x + day.w / 2.0).clamp(a.x + 20.0, a.x + a.w - 20.0) - 12.0;
            let (whole, sides, at) = if self.label_up { ("M 5 0 L 19 0 L 12 7 Z", "M 5 0 L 12 7 L 19 0", a.y + a.h - 0.5) } else { ("M 5 24 L 19 24 L 12 17 Z", "M 5 24 L 12 17 L 19 24", a.y - 23.5) };
            pen.solid(whole, x, at, 24.0, self.over_back()); pen.icon_wide(sides, x, at, 24.0, shade(0x48), 1.0);
        }
        for (name, k) in self.label_words(pen) {
            let ((c, word), h) = (self.label_kind(k), Pen::size(&name).1);
            let mid = y + (h + 22.0) / 2.0;
            match k {
                Some(Kind::Official) if marks => flag(pen, r(a.x + 12.0, mid - 7.5, 22.0, 15.0)),
                Some(k) => pen.icon(sign(k), a.x + 13.0, mid - 10.0, 20.0, c),
                None => pen.icon(icons::MOON, a.x + 13.0, mid - 10.0, 20.0, c),
            }
            pen.put(&name, a.x + 42.0, y, letter());
            if marks { pen.text(word, r(a.x + 42.0, y + h + 2.0, a.w, 19.0), f(12.5), self.soft(), Al::Left); } else { badge(pen, a.x + 41.0, y + h + 3.0, 19.0, self.round(6.0), 12.0, false, c, word); }
            y += h + 31.0;
        }
    }
    fn draw_slip(&self, pen: &Pen, a: R, day: i64) {
        let Some(t) = self.slip_words(pen, day) else { return };
        let (x, y, soft) = (a.x + 14.0, a.y + 13.0, self.soft());
        let high = Pen::size(&t.name).1;
        let tile = r(x, y + (high.max(32.0) - 32.0) / 2.0, 32.0, 32.0);
        // official holidays wear the flag, the others the sign of their kind
        match t.kinds.first().copied() {
            Some(Kind::Official) => { pen.fill(tile, self.round(9.0), C(0xFFC1272D)); self.sheen(pen, tile, self.round(9.0), 0.10, 0.34); pen.icon(STAR, tile.x + 4.0, tile.y + 4.0, 24.0, C(0xFF0A5C36)); }
            k => { let (c, icon) = k.map_or((self.tone(), icons::CALENDAR_DAYS), |k| (kind(k).0, sign(k))); pen.fill(tile, self.round(9.0), c.alpha(0.17)); pen.icon(icon, tile.x + 7.0, tile.y + 7.0, 18.0, c); }
        }
        pen.put(&t.name, x + 42.0, y + (high.max(32.0) - high) / 2.0 - 0.5, letter());
        let (b, warm) = (cross(a), self.warm(&Act::Shut).min(1.0));
        pen.fill(b, self.round(8.0), shade(0x17).seen(warm));
        pen.icon(icons::X, b.x + 5.0, b.y + 5.0, 14.0, soft.mix(letter(), warm));
        let (mut at, y) = (x, y + high.max(32.0) + 9.0);
        for k in &t.kinds { let (c, word) = kind(*k); at += badge(pen, at, y, 23.0, self.round(8.0), 12.5, true, c, word) + 6.0; }
        pen.icon(icons::CLOCK, x + 8.0, y + 32.0, 14.0, soft);
        pen.text(&t.when, r(x + 27.0, y + 29.0, a.w, 20.0), f(13.0), letter(), Al::Left);
    }

    /// The lines of a list as they stand: tasks that are done come last.
    fn lines(&self, notes: bool) -> Vec<Line> {
        let mut all: Vec<Line> = if notes { self.p.notes.iter().enumerate().map(|(i, s)| (i, if self.big.is_some() { s.clone() } else { first(s) }, false)).collect() } else { { let find = if self.big == Some(false) { prayer::plain(self.find.trim()) } else { String::new() }; self.p.todos.iter().enumerate().filter(|(_, t)| self.big != Some(false) || self.sifted(t) && (find.is_empty() || prayer::plain(&t.text).contains(&find) || prayer::plain(&t.note).contains(&find))).map(|(i, t)| (i, t.text.clone(), t.done)).collect() } };
        if let Some(g) = self.gone.as_ref().filter(|g| g.notes == notes) { all.insert(g.line.min(all.len()), (GONE, g.text.clone(), g.done)); }
        all.sort_by_key(|l| l.2);
        all
    }

    /// Where each line stands, how high it is now and in full, and how clearly it shows. After a tick they glide to their new places.
    fn places(&self, pen: &Pen, lines: &[Line], notes: bool) -> Vec<Place> {
        let full: Vec<f32> = lines.iter().map(|l| {
            let h = Self::tall(pen, &l.1, notes) + if l.0 == GONE { self.gone.as_ref().map_or(0.0, |g| g.more) } else { self.tag_high(notes, l.0) };
            if self.typing == Some((notes, Some(l.0))) { h + (32.0 - h) * self.eased(Key::Edit) } else { h }
        }).collect();
        let part = |k: usize| if lines[k].0 == GONE { self.eased(Key::Gone) } else if lines[k].0 == 0 { self.eased(Key::New(notes)) } else { 1.0 };
        let stand = |order: &[usize]| { let (mut y, mut all) = (0.0, vec![0.0; order.len()]); for &k in order { all[k] = y; y += full[k] * part(k); } all };
        let mut order: Vec<usize> = (0..lines.len()).collect();
        let new = stand(&order);
        let fade = self.fade.filter(|_| !notes);
        let (old, t) = match fade {
            Some((i, ms)) => { order.sort_by_key(|k| (lines[*k].2 != (lines[*k].0 == i), lines[*k].0)); (stand(&order), ease((ms - CROSS) / (FADE - CROSS))) }
            None => (new.clone(), 1.0),
        };
        // the ticked task fades out and in again on its way, so it never covers the others
        let seen = |k: usize| if fade.is_some_and(|f| f.0 == lines[k].0) && old[k] != new[k] { (1.0 - 2.0 * t).abs() } else { 1.0 };
        (0..lines.len()).map(|k| Place { y: old[k] + (new[k] - old[k]) * t, h: full[k] * part(k), full: full[k], clear: seen(k) * part(k) }).collect()
    }
    /// The height of one line, more when its text is long.
    fn tall(pen: &Pen, text: &str, notes: bool) -> f32 { pen.layout(text, HALF - 40.0 - Self::indent(notes), f(14.0), true).map_or(28.0, |t| (Pen::size(&t).1 + 9.0).max(28.0)) }
    fn indent(notes: bool) -> f32 { if notes { 21.0 } else { 31.0 } }

    /// The words of an empty list need room too; it closes while a line comes in.
    fn empty(&self, notes: bool) -> f32 {
        if notes && !self.p.notes.is_empty() || !notes && !self.p.todos.is_empty() { return 0.0; }
        let gone = if self.gone.as_ref().is_some_and(|g| g.notes == notes) { self.eased(Key::Gone) } else { 0.0 };
        (1.0 - gone) * (1.0 - self.eased(Key::Field(notes)))
    }

    /// The height a list needs once everything stands still.
    fn room(&self, pen: &Pen, notes: bool) -> f32 {
        let all: f32 = self.lines(notes).iter().filter(|l| l.0 != GONE).map(|l| if self.typing == Some((notes, Some(l.0))) { 32.0 } else { Self::tall(pen, &l.1, notes) + self.tag_high(notes, l.0) }).sum();
        if self.typing == Some((notes, None)) { all + NEW } else if all == 0.0 { EMPTY } else { all }
    }

    /// Finds the height of the longer list before anything is drawn. When it changes, both widgets grow or shrink to it together.
    pub fn measure(&mut self, pen: &Pen) { self.wear(); self.measure_lists(pen); self.measure_panel(pen); }
    /// Whether the panel is only as high as what is in it.
    pub fn fits(&self) -> bool { self.p.get("height") == "Fit" }
    /// The height the open page needs.
    fn content(&mut self, pen: &Pen) -> f32 {
        if self.hello.is_some() { return self.full; }
        if let (true, Some(h)) = (self.setup, self.setup_goal) { return h + self.head() - HEAD; }
        if self.outside { let n = self.cards.len(); let end = self.weather_cards(pen, HEAD, &R::default()); self.cards.truncate(n); return (end - GAP + BAR).max(240.0); }
        let Some(notes) = self.big else { return self.needs() };
        let (n, none, top) = (self.cards.len(), R::default(), big::list_top(notes));
        let end = if notes { self.big_notes(pen, top, &none) } else { self.big_tasks(pen, top, &none) };
        self.cards.truncate(n);
        (end + BAR).max(240.0)
    }
    /// Finds the height of the panel. On the panel itself every part already grows smoothly; when something comes or goes at once, the panel glides there.
    fn measure_panel(&mut self, pen: &Pen) {
        let fit = self.fits();
        let mut to = if fit { self.content(pen).min(self.full) } else { self.full };
        let kind = if !fit { String::new() } else if self.home_now() { format!("home {} {}", self.top_height(), ["show prayers", "show calendar", "show notes", "focus"].map(|k| self.p.get(k)).join(" ")) } else { format!("{} {:?} {} {}", self.setup, self.big, self.sub, self.outside) };
        // the card with the plan of a task needs its room, also over a low panel
        let card = self.quick.is_some();
        if fit && card { to = to.max(self.card_high() + if self.quick == Some(true) { 80.0 } else { 0.0 }).min(self.full); }
        let same = kind == self.fit_kind;
        // it does not jump around while one searches
        if fit && same && (self.seek || !self.find.is_empty()) { to = to.max(self.fit_cur.min(self.full)); }
        if std::mem::take(&mut self.fit_now) { self.fit_off = 0.0; }
        else if !same || fit && (card || !self.home_now()) && (to - self.fit_cur).abs() > 12.0 { self.fit_off = self.height - to; self.from(Key::Fit, 0.0, 240.0); }
        (self.fit_cur, self.fit_kind) = (to, kind);
        self.fit = to + self.fit_off * (1.0 - self.eased(Key::Fit));
    }
    /// The height of the panel in a room of `full`, on whole pixels.
    pub fn high(&self, full: f32, z: f32) -> f32 { if self.crop.is_some() { full } else if self.fits() || self.val(Key::Fit) < 1.0 { ((self.fit * z).round() / z).min(full) } else { full } }
    fn measure_lists(&mut self, pen: &Pen) {
        if self.setup {
            self.mark_at = [None; 2];
            let n = self.cards.len();
            let to = self.section(pen, self.head(), &r(0.0, 0.0, 0.0, 0.0)) - settings::GAP + BAR;
            self.cards.truncate(n);
            // a setting that was found is brought into view
            if let (Some((n, near, false)), Some(a)) = (self.mark, self.mark_at[0].or(self.mark_at[1])) {
                self.scroll[1] = if a.y + a.h > self.height - BAR - 20.0 { a.y - HEAD - 70.0 } else { 0.0 };
                self.mark = Some((n, near, true));
            }
            if self.setup_goal != Some(to) {
                let moves = self.setup_goal.is_some();
                self.setup_was = if moves { self.tall } else { to };
                self.setup_goal = Some(to);
                self.from(Key::Tall, if moves { 0.0 } else { 1.0 }, 200.0);
            }
            self.tall = self.setup_was + (to - self.setup_was) * self.eased(Key::Tall);
        } else { self.setup_goal = None; }
        if !self.p.on("show notes") || self.bare() || !self.home_now() { self.goal = None; return; }
        let to = [false, true].into_iter().map(|n| self.room(pen, n)).fold(0.0, f32::max).min(if self.fits() {
            // the lists grow until the panel is as high as the screen
            let others: f32 = [self.top_height(), if self.p.on("show prayers") { self.prayers_high() } else { 0.0 }, if self.calendar_on() { self.month_high(6.0) } else { 0.0 }].into_iter().filter(|h| *h > 0.0).map(|h| h + GAP).sum();
            (self.full - EDGE - BAR - NOTES - others).max(56.0)
        } else { MOST[!self.calendar_on() as usize] });
        if self.goal != Some(to) {
            let moves = self.goal.is_some();
            self.list_was = if moves { self.list } else { to };
            self.goal = Some(to);
            // nothing moves when it is shown for the first time
            self.from(Key::Height, if moves { 0.0 } else { 1.0 }, 220.0);
        }
        self.list = self.list_was + (to - self.list_was) * self.eased(Key::Height);
    }

    /// Tasks and quick notes, side by side. A list that does not fit scrolls.
    fn lists(&mut self, pen: &Pen, y: f32, h: f32) {
        if h < NOTES - 6.0 { return; }
        // after focus mode they fade in again
        let v = pen.veil(r(0.0, y - 6.0, WIDTH, h + 12.0), if self.p.on("focus") { 1.0 } else { 1.0 - self.eased(Key::Switch("focus")) });
        for notes in [false, true] { self.one_list(pen, r(if notes { EDGE + HALF + GAP } else { EDGE }, y, HALF, h), notes); }
        pen.unveil(v);
    }

    fn one_list(&mut self, pen: &Pen, a: R, notes: bool) {
        let (accent, soft) = (self.accent(), self.soft());
        self.card(pen, a, 0.0);
        // a click anywhere on it opens the big page
        self.hits.push(Hit { at: a, act: Act::Open(notes), tip: "" });
        let (x, w) = (a.x + 7.0, a.w - 14.0);
        pen.icon(if notes { icons::NOTEBOOK_PEN } else { icons::LIST_TODO }, x + 7.0, a.y + 14.0, 16.0, soft);
        // both titles have the same size, a little smaller when a number would not fit
        let room = |n: bool, s: f32| 31.0 + pen.width(tr(if n { "Quick Notes" } else { "Tasks" }), semi(s)) + 5.0 + match self.count_of(n) { 0 => 0.0, 1..=9 => 18.0, 10..=99 => 24.0, _ => 32.0 } <= w - 31.0;
        let size = [15.0, 14.0, 13.0].into_iter().find(|s| room(true, *s) && room(false, *s)).unwrap_or(12.5);
        let n = pen.text(tr(if notes { "Quick Notes" } else { "Tasks" }), r(x + 31.0, a.y + 7.0, w, 30.0), semi(size), letter(), Al::Left);
        self.count(pen, x + 31.0 + n + 5.0, a.y + 22.5, self.count_of(notes));
        pen.fill(r(x + w - 28.0, a.y + 9.0, 26.0, 26.0), self.round(8.0), accent.alpha(if self.styled() { 1.0 } else { 0.13 }));
        self.button(pen, r(x + w - 30.0, a.y + 7.0, 30.0, 30.0), icons::PLUS, 17.0, if self.styled() { DARK } else { accent }, if notes { Act::Add(true) } else { Act::Quick(false) }, if notes { "Add a note" } else { "Add a task (Ctrl+T)" });
        let open = self.eased(Key::Field(notes));
        if self.typing == Some((notes, None)) {
            let b = r(x, a.y + 40.0, w, 30.0);
            let v = pen.veil(b.grow(1.0), open);
            self.typing_box(pen, b, if notes { "New note" } else { "New task" });
            pen.unveil(v);
        }
        let top = a.y + 40.0 + NEW * open;
        let view = r(a.x + 1.0, top, a.w - 2.0, (a.y + a.h - 8.0 - top).max(0.0));
        let (lines, s) = (self.lines(notes), if notes { 2 } else { 0 });
        let places = self.places(pen, &lines, notes);
        let total: f32 = places.iter().map(|p| p.h).sum();
        // the line chosen with the keys is brought into view
        if let (true, Some(p)) = (self.follow, lines.iter().zip(&places).find(|l| self.chosen == Some((notes, l.0.0))).map(|l| l.1)) {
            self.scroll[s] = self.scroll[s].min(p.y).max(p.y + p.full - view.h);
        }
        self.bar_of(pen, s, total, view, a.x + a.w - 5.0);
        pen.clip(view);
        let empty = self.empty(notes);
        if empty > 0.0 {
            // in the middle of the widget
            let all = r(x, a.y + 40.0, w, (a.h - 48.0).max(0.0));
            // it is gone before the first line comes in, and comes back after the last one has left
            let v = pen.veil(all, (empty * 2.0 - 1.0).max(0.0));
            let add = if notes { Act::Add(true) } else { Act::Quick(false) };
            let warm = self.warm(&add).min(1.0);
            pen.text(tr(if notes { "No notes yet" } else { "No tasks yet" }), all, f(14.0), soft.mix(letter(), warm), Al::Mid);
            pen.unveil(v);
            if empty == 1.0 { self.hits.push(Hit { at: view, act: add, tip: "" }); }
        }
        let from = x + Self::indent(notes);
        for ((i, text, done), p) in lines.into_iter().zip(places) {
            let at = top - self.scroll[s] + p.y;
            let row = r(x, at, w, p.h);
            let seen = row.both(&view);
            if seen.h <= 0.0 { continue; }
            let v = pen.veil(row, p.clear);
            if self.typing == Some((notes, Some(i))) { self.typing_box(pen, r(x, at + 1.0, w, p.h - 2.0), ""); pen.unveil(v); continue; }
            if self.ask == Some((notes, i)) { self.question(pen, r(x, at, w, p.h), &view, notes, i); pen.unveil(v); continue; }
            // how far the line is crossed out, from 0 to 1
            let part = match self.fade { Some((k, ms)) if k == i && !notes => { let t = ease(ms / CROSS); if done { t } else { 1.0 - t } } _ => done as u8 as f32 };
            let w_text = HALF - 40.0 - Self::indent(notes);
            let Some(l) = (if part > 0.0 { pen.fresh(&text, w_text, f(14.0), true) } else { pen.layout(&text, w_text, f(14.0), true) }) else { pen.unveil(v); continue };
            if part > 0.0 { Pen::strike(&l, (text.encode_utf16().count() as f32 * part).round() as u32); }
            let warm = self.val(Key::Row(notes, i));
            let live = i != GONE;
            if live && warm > 0.0 { pen.fill(row, self.round(8.0), shade(0x17).seen(warm)); }
            if live && self.chosen == Some((notes, i)) { pen.line(row, self.round(8.0), accent.alpha(0.75), 1.5); }
            if notes { pen.fill(r(x + 7.0, at + 11.5, 5.0, 5.0), 2.5, accent); } else {
                let small = self.val(Key::Press(Act::Tick(i)));
                self.tick(pen, r(x + 7.0, at + 6.5, 15.0, 15.0).grow(-1.5 * small), part);
            }
            let tag = if live { self.tag_high(notes, i) } else { self.gone.as_ref().map_or(0.0, |g| g.more) };
            pen.put(&l, from, at + (p.full - tag - Pen::size(&l).1) / 2.0, letter().mix(faded(), part));
            if live && tag > 0.0 { self.draw_tag(pen, from, at + p.full - 19.5, x + w - from - 2.0, i, part, false); }
            if live {
                self.hits.push(Hit { at: seen, act: Act::Edit(notes, i), tip: "Click to open, right-click for more" });
                if !notes { self.hits.push(Hit { at: r(x, at, 28.0, p.h).both(&view), act: Act::Tick(i), tip: if done { "Not done yet" } else { "Mark as done" } }); }
                if warm > 0.0 {
                    let u = pen.veil(row, warm);
                    self.button(pen, r(x + w - 26.0, at + 2.0, 24.0, 24.0), icons::TRASH, 14.0, soft.mix(tinted(RED), self.val(Key::Hover(Act::Ask(notes, i)))), Act::Ask(notes, i), "Delete");
                    if let Some(b) = self.hits.last_mut() { b.at = b.at.both(&view); }
                    pen.unveil(u);
                }
            }
            pen.unveil(v);
        }
        pen.unclip();
    }

    /// The step before a line is deleted for good.
    fn question(&mut self, pen: &Pen, a: R, view: &R, notes: bool, i: usize) {
        let v = pen.veil(a, self.eased(Key::Ask));
        pen.fill(a, self.round(8.0), shade(0x0C));
        pen.line(a, self.round(8.0), shade(0x1E), 1.0);
        pen.text(tr("Delete?"), r(a.x + 9.0, a.y, a.w, a.h), f(14.0), letter(), Al::Left);
        for (k, (s, act)) in [("Yes", Act::Delete(notes, i)), ("No", Act::Close)].into_iter().enumerate() {
            let b = r(a.x + a.w - 83.0 + 41.0 * k as f32, a.y + (a.h - 22.0) / 2.0, 38.0, 22.0);
            let warm = self.warm(&act).min(1.0);
            pen.fill(b, self.round(6.0), if k == 0 { RED.mix(letter(), warm * 0.3) } else { shade(0x1A).mix(shade(0x33), warm) });
            pen.text(tr(s), b, f(13.0), if k == 0 { DARK } else { letter() }, Al::Mid);
            self.hits.push(Hit { at: b.both(view), act, tip: "" });
        }
        pen.unveil(v);
    }

    /// The menu of a line. A click anywhere else only closes it.
    fn draw_menu(&mut self, pen: &Pen) {
        let Some((mx, my, notes, i)) = self.menu else { return };
        self.hits.push(Hit { at: r(0.0, 0.0, WIDTH, self.height), act: Act::Close, tip: "" });
        let task = self.p.todos.get(i).filter(|_| !notes).cloned();
        let mut all: Vec<(&str, &str, Act, bool)> = vec![];
        match &task {
            _ => {
                all.push(("Edit", icons::PENCIL, Act::Edit(notes, i), false));
                if let Some(t) = &task {
                    all.push((if t.done { "Not done yet" } else { "Mark as done" }, icons::CHECK, Act::Tick(i), false));
                    if t.repeat > 0 { all.push((if t.paused { "Resume" } else { "Pause" }, if t.paused { icons::REPEAT } else { icons::PAUSE }, Act::Pause(i), false)); }
                }
                all.push(("Delete", icons::TRASH, Act::Ask(notes, i), false));
            }
        }
        let (w, h) = (if notes { 158.0 } else { 178.0 }, 32.0 * all.len() as f32 + 10.0);
        let a = r(mx.min(WIDTH - EDGE - w), my.min(self.height - EDGE - h).max(EDGE), w, h);
        let v = pen.veil(a.grow(1.0), self.eased(Key::Menu));
        pen.fill(a, self.round(10.0), self.over_back().alpha(0.973));
        pen.line(a, self.round(10.0), shade(0x38), 1.0);
        for (k, (s, icon, act, on)) in all.into_iter().enumerate() {
            let b = r(a.x + 5.0, a.y + 5.0 + 32.0 * k as f32, w - 10.0, 32.0);
            pen.fill(b, self.round(7.0), shade(0x17).seen(self.warm(&act)));
            pen.icon(icon, b.x + 9.0, b.y + 8.0, 16.0, self.soft());
            pen.text(tr(s), r(b.x + 35.0, b.y, w, 32.0), f(14.0), letter(), Al::Left);
            if on { pen.icon_wide(icons::CHECK, b.x + b.w - 24.0, b.y + 9.0, 14.0, self.tone(), 2.4); }
            self.hits.push(Hit { at: b, act, tip: "" });
        }
        pen.unveil(v);
    }

    /// The name of a button, after the mouse has rested on it.
    fn draw_tip(&mut self, pen: &Pen) {
        if !self.tipped || self.menu.is_some() { return; }
        let Some(h) = self.tip() else { return };
        let w = pen.width(tr(h.tip), f(13.0)) + 20.0;
        let y = if h.at.y + h.at.h + 34.0 > self.height { h.at.y - 32.0 } else { h.at.y + h.at.h + 4.0 };
        let a = r((h.at.x + (h.at.w - w) / 2.0).clamp(EDGE, (WIDTH - EDGE - w).max(EDGE)), y, w, 28.0);
        let v = pen.veil(a.grow(1.0), self.eased(Key::Tip));
        pen.fill(a, self.round(8.0), self.over_back().alpha(0.973));
        pen.line(a, self.round(8.0), shade(0x38), 1.0);
        pen.text(tr(h.tip), a, f(13.0), letter(), Al::Mid);
        pen.unveil(v);
    }

    /// Moves the choice up or down, or to the other list.
    pub fn choose(&mut self, down: i32, across: bool) {
        let list = |u: &Ui, n: bool| -> Vec<usize> { if u.bare() { return vec![]; } u.lines(n).into_iter().filter(|l| !l.2 || u.big.is_none() || u.unfolded).map(|l| l.0).filter(|i| *i != GONE).collect() };
        // nothing chosen yet: begin at the first line there is
        let Some((notes, i)) = self.chosen else {
            self.chosen = [false, true].into_iter().find_map(|n| { let l = list(self, n); if down < 0 { l.last() } else { l.first() }.map(|i| (n, *i)) });
            self.follow = true;
            return;
        };
        let all = list(self, notes);
        let k = all.iter().position(|v| *v == i);
        self.chosen = if across || all.is_empty() { let o = list(self, !notes); o.get(k.unwrap_or(0).min(o.len().max(1) - 1)).map(|v| (!notes, *v)).or(self.chosen) }
            else { let n = all.len() as i32; let k = k.map_or(if down > 0 { 0 } else { n - 1 }, |k| (k as i32 + down).clamp(0, n - 1)); Some((notes, all[k as usize])) };
        self.follow = true;
    }

    /// The field that is typed in. Long text moves along so the caret can always be seen.
    fn typing_box(&mut self, pen: &Pen, a: R, hint: &str) {
        pen.fill(a, self.round(8.0), shade(0x0C));
        pen.line(a, self.round(8.0), self.tone().alpha(0.7), 1.0);
        self.hits.push(Hit { at: a, act: Act::Field, tip: "Enter saves, Esc cancels" });
        self.typing_line(pen, r(a.x + 9.0, a.y, a.w - 9.0 - 30.0, a.h), hint);
        self.smile(pen, r(a.x + a.w - 29.0, a.y + (a.h - 28.0) / 2.0, 28.0, 28.0), &a);
    }
    /// The button for an emoji, inside the field that is typed in.
    fn smile(&mut self, pen: &Pen, a: R, view: &R) {
        self.smile_at = a;
        let c = if self.smiling { self.tone() } else { self.soft() };
        self.button(pen, a, icons::SMILE, 16.0, c, Act::Smile, "Add an emoji");
        if let Some(h) = self.hits.last_mut() { h.at = a.both(view); }
    }
    /// Opens or closes the table of emoji.
    pub fn toggle_smiles(&mut self) { self.smiling = !self.smiling; if self.smiling { self.from(Key::Menu, 0.0, 120.0); } }
    /// A note takes them anywhere; a task has one, always at its start.
    fn for_task(&self) -> bool { if let Some(note) = self.quick { !note && !self.on_note } else { matches!(self.typing, Some((false, _))) } }
    /// Which of them the task has now.
    fn worn_emoji(&self) -> Option<usize> {
        if !self.for_task() { return None; }
        let s: String = self.field[..lead(&self.field)].iter().collect();
        EMOJI.iter().position(|e| *e == s.trim_end())
    }
    /// Puts one of them where the caret stands, or at the start of the task in place of the one before; the same one again takes it away.
    pub fn emote(&mut self, i: usize) {
        self.smiling = false;
        let Some(s) = EMOJI.get(i) else { return };
        if !self.for_task() { return self.type_text(s); }
        let (n, same) = (lead(&self.field), self.worn_emoji() == Some(i));
        self.field.drain(..n); self.caret = self.caret.saturating_sub(n);
        let new: Vec<char> = if same { vec![] } else { s.chars().chain([' ']).collect() };
        if self.field.len() + new.len() > SHORT { return; }
        self.caret += new.len(); self.field.splice(..0, new);
    }
    fn draw_smiles(&mut self, pen: &Pen) {
        if !self.smiling { return; }
        if self.typing.is_none() && self.quick.is_none() { self.smiling = false; return; }
        let (cell, at) = (36.0, self.smile_at);
        let (w, h) = (8.0 * cell + 14.0, 4.0 * cell + 14.0 + 25.0);
        let y = if at.y + at.h + 7.0 + h > self.height - EDGE { (at.y - 7.0 - h).max(EDGE) } else { at.y + at.h + 7.0 };
        let a = r((at.x + at.w - w).clamp(EDGE, WIDTH - EDGE - w), y, w, h);
        // a click beside it only closes it
        self.hits.push(Hit { at: r(0.0, 0.0, WIDTH, self.height), act: Act::Smile, tip: "" });
        self.hits.push(Hit { at: a, act: Act::Slip, tip: "" });
        let v = pen.veil(a.grow(1.0), self.eased(Key::Menu));
        pen.fill(a, self.round(12.0), self.over_back().alpha(0.985));
        pen.line(a, self.round(12.0), shade(0x38), 1.0);
        let worn = self.worn_emoji();
        for (i, s) in EMOJI.iter().enumerate() {
            let (b, act) = (r(a.x + 7.0 + cell * (i % 8) as f32, a.y + 7.0 + cell * (i / 8) as f32, cell, cell), Act::Emoji(i));
            pen.fill(b.grow(-1.0), self.round(8.0), shade(0x22).seen(self.warm(&act).min(1.0)));
            if worn == Some(i) { pen.line(b.grow(-1.0), self.round(8.0), self.tone(), 1.5); }
            pen.text(s, b, f(19.0), letter(), Al::Mid);
            self.hits.push(Hit { at: b, act, tip: "" });
        }
        pen.text(tr("More with Win + ."), r(a.x, a.y + h - 28.0, w, 22.0), f(12.5), self.soft(), Al::Mid);
        pen.unveil(v);
    }
    fn typing_line(&mut self, pen: &Pen, inner: R, hint: &str) {
        let s: String = self.field.iter().collect();
        if s.is_empty() { pen.text(tr(hint), r(inner.x + 3.0, inner.y, inner.w, inner.h), f(14.0), self.soft(), Al::Left); }
        let Some(l) = self.laid(pen) else { return };
        let x = Pen::caret(&l, self.units()).0;
        self.typed = (inner.x - (x - inner.w + 2.0).max(0.0), inner.y + (inner.h - Pen::size(&l).1) / 2.0);
        pen.clip(inner.grow(1.0));
        pen.put(&l, self.typed.0, self.typed.1, letter());
        pen.fill(r(self.typed.0 + x, inner.y + (inner.h - 16.0) / 2.0, 1.5, 16.0), 0.0, self.tone());
        pen.unclip();
    }
    /// The caret, counted like Windows counts letters.
    fn units(&self) -> u32 { self.field[..self.caret].iter().map(|c| c.len_utf16() as u32).sum() }
    /// A field in which one searches. Without the keyboard it shows the words that were typed.
    fn seek_box(&mut self, pen: &Pen, a: R, hint: &str) {
        self.card(pen, a, 0.0);
        if self.seek { pen.line(a, self.round(12.0), self.tone().alpha(0.7), 1.0); }
        pen.icon(icons::SEARCH, a.x + 13.0, a.y + 12.0, 16.0, self.soft());
        let inner = r(a.x + 39.0, a.y, a.w - 39.0 - 36.0, a.h);
        self.hits.push(Hit { at: a, act: if self.seek { Act::Field } else { Act::Seek }, tip: "" });
        if self.seek { self.typing_line(pen, r(inner.x - 3.0, inner.y, inner.w, inner.h), hint); }
        else if self.find.is_empty() { pen.text(tr(hint), inner, f(14.0), self.soft(), Al::Left); }
        else { pen.short(&self.find.clone(), inner, f(14.0), letter(), Al::Left); }
        if !self.find.is_empty() { let c = self.soft(); self.button(pen, r(a.x + a.w - 35.0, a.y + 5.0, 30.0, 30.0), icons::X, 14.0, c, Act::Wipe, "Empty the search"); }
    }

    fn bar_of(&mut self, pen: &Pen, i: usize, total: f32, a: R, x: f32) {
        // less than one unit is only rounding
        self.limit[i] = if total - a.h > 1.0 { total - a.h } else { 0.0 };
        self.scroll[i] = self.scroll[i].clamp(0.0, self.limit[i]);
        // while the lists still grow, the bar would only flash
        if self.limit[i] > 0.0 && self.val(Key::Fit) == 1.0 && (i == 3 || self.val(if i == 1 { Key::Tall } else { Key::Height }) == 1.0) {
            let h = (a.h * a.h / total).max(24.0);
            pen.fill(r(x, a.y + (a.h - h) * self.scroll[i] / self.limit[i], 4.0, h), 2.0, shade(0x55));
        }
    }

    /// A box to tick; `on` goes from 0 to 1.
    fn tick(&self, pen: &Pen, a: R, on: f32) {
        if on < 1.0 { pen.line(a, self.round(5.0), self.soft(), 1.5); }
        if on > 0.0 { pen.fill(a, self.round(5.0), self.accent().alpha(on)); pen.icon_wide(icons::CHECK, a.x + (a.w - 11.0) / 2.0, a.y + (a.h - 11.0) / 2.0, 11.0, DARK.alpha(on), 4.0); }
    }

    // ---- typing

    /// Whether a note is written on the big page, where it can have several lines.
    pub fn many(&self) -> bool { self.big == Some(true) && matches!(self.typing, Some((true, _))) }
    /// Whether any field has the keyboard.
    pub fn writing(&self) -> bool { self.typing.is_some() || self.seek || self.quick.is_some() }
    /// What is searched for follows every letter.
    pub fn sought(&mut self) { if !self.seek { return; } let new: String = self.field.iter().collect(); if new != self.find { self.find = new; self.scroll[if self.setup { 1 } else { 3 }] = 0.0; } }
    /// Gives the keyboard to the search field, or takes it away.
    pub fn search(&mut self, on: bool) { self.typing = None; self.seek = on; self.field = if on { self.find.chars().collect() } else { vec![] }; self.caret = self.field.len(); }

    pub fn type_text(&mut self, s: &str) {
        let (many, most) = (self.many(), if self.big == Some(true) && !self.seek && self.quick.is_none() { 6000 } else { SHORT });
        for c in s.chars().filter(|c| *c != '\r').map(|c| if c == '\t' || c == '\n' && !many { ' ' } else { c }).filter(|c| *c == '\n' || !c.is_control()) {
            if self.field.len() >= most { break; }
            self.field.insert(self.caret, c);
            self.caret += 1;
        }
    }
    /// Opens the field for a new line, or to change one.
    pub fn start(&mut self, notes: bool, line: Option<usize>) {
        let text = match line { None => Some(""), Some(i) if notes => self.p.notes.get(i).map(|s| s.as_str()), Some(i) => self.p.todos.get(i).map(|t| t.text.as_str()) };
        let Some(text) = text else { return };
        self.field = text.chars().collect();
        self.caret = self.field.len();
        self.ask = None; self.seek = false; self.follow = true;
        self.change(&[Key::Field(notes)], 160.0, |u| u.typing = Some((notes, line)));
        if line.is_some() { self.from(Key::Edit, 0.0, 140.0); }
    }
    pub fn cancel(&mut self) {
        let Some((notes, _)) = self.typing else { return };
        self.field.clear(); self.caret = 0; self.laid.take(); self.smiling = false;
        self.change(&[Key::Field(notes)], 160.0, |u| u.typing = None);
    }
    /// Closes the field and keeps its text; an empty one changes nothing. Returns the list, and whether the line is new.
    pub fn commit(&mut self) -> Option<(bool, bool)> {
        let (notes, line) = if let Some(n) = self.quick { (n, self.plan_of) } else { self.typing? };
        self.field_to(false);
        // notes without a title are the title
        if self.quick == Some(false) && !self.field.iter().any(|c| !c.is_whitespace()) { self.field = std::mem::take(&mut self.spare); }
        let mut plan = (self.quick == Some(false)).then(|| self.planned());
        let s = self.field.iter().collect::<String>().trim().to_string();
        if self.quick.is_some() { self.close_quick(); } else { self.cancel(); }
        if s.is_empty() { return None; }
        match line {
            None if notes => self.p.notes.insert(0, s),
            None => { let t = Todo { text: s, ..plan.take().unwrap_or_default() }; if !self.sifted(&t) { self.sift = 0; } self.find.clear(); self.p.todos.insert(0, t) }
            Some(i) if notes => *self.p.notes.get_mut(i)? = s,
            Some(i) => { let t = self.p.todos.get_mut(i)?; if let Some(p) = plan { *t = p; } t.text = s; }
        }
        if line.is_none() { self.scroll[if self.big.is_some() { 3 } else if notes { 2 } else { 0 }] = 0.0; self.chosen = None; self.from(Key::New(notes), 0.0, 200.0); }
        Some((notes, line.is_none()))
    }
    pub fn remove(&mut self, notes: bool, i: usize) {
        let more = self.tag_high(notes, i);
        let (text, done) = if notes { if i >= self.p.notes.len() { return; } (self.p.notes.remove(i), false) } else { if i >= self.p.todos.len() { return; } let t = self.p.todos.remove(i); (t.text, t.done) };
        // the numbers after it change, so nothing keeps its light
        self.over = None; self.fade = None; self.ask = None;
        if self.motion && !self.calm() { self.gone = Some(Gone { notes, line: i, text, done, more }); self.from(Key::Gone, 1.0, 200.0); }
        if self.chosen.is_some_and(|c| c.0 == notes) { let n = if notes { self.p.notes.len() } else { self.p.todos.len() }; self.chosen = (n > 0).then(|| (notes, i.min(n - 1))); }
    }
    /// The place of the caret one step on or back; an emoji is one step, however many letters it is made of.
    fn hop(&self, on: bool) -> usize {
        let mut i = self.caret;
        if on { i = (i + 1).min(self.field.len()); while joined(&self.field, i) { i += 1; } } else { i = i.saturating_sub(1); while joined(&self.field, i) { i -= 1; } }
        i
    }
    pub fn walk(&mut self, on: bool) { self.caret = self.hop(on); }
    pub fn back(&mut self) { let i = self.hop(false); self.field.drain(i..self.caret); self.caret = i; }
    pub fn delete(&mut self) { let i = self.hop(true); self.field.drain(self.caret..i); }
    /// The text of the open field, laid out as it is drawn.
    pub fn laid(&self, pen: &Pen) -> Option<IDWriteTextLayout> {
        let (s, many) = (self.field.iter().collect::<String>(), self.many());
        // only the last one is kept: every letter makes another text
        if let Some(l) = self.laid.borrow().as_ref().filter(|l| l.0 == s && l.1 == many && l.2 == lang::now()) { return Some(l.3.clone()); }
        let l = pen.fresh(&s, if many { big::WRITE } else { 4000.0 }, f(14.0), many)?;
        *self.laid.borrow_mut() = Some((s, many, lang::now(), l.clone()));
        Some(l)
    }
    /// Takes away all tasks that are done.
    pub fn clear_done(&mut self) { self.p.todos.retain(|t| !t.done || t.repeat > 0); self.fade = None; self.over = None; }
    fn caret_at(&mut self, units: u32) {
        let mut at = 0;
        self.caret = self.field.iter().position(|c| { at += c.len_utf16() as u32; at > units }).unwrap_or(self.field.len());
        while joined(&self.field, self.caret) { self.caret -= 1; }
    }
    pub fn click_field(&mut self, x: f32, y: f32, l: Option<IDWriteTextLayout>) { if let Some(l) = l { self.caret_at(Pen::nearest(&l, x - self.typed.0, y - self.typed.1)); } }
    /// Moves the caret to the line above (-1) or below (1).
    pub fn line_up_down(&mut self, by: f32, l: Option<IDWriteTextLayout>) {
        let Some(l) = l else { return };
        let (x, y, h) = Pen::caret(&l, self.units());
        self.caret_at(Pen::nearest(&l, x, y + h * (0.5 + by)));
        self.follow = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ui() -> Ui { let mut u = Ui::new(Prefs::default()); u.p.set("look", "Glass"); u.p.todos = ["Buy bread", "Call the bank"].map(|t| Todo::new(t.into(), false)).to_vec(); u.p.notes = vec!["Gym at 18:00".into()]; u }

    /// Another country brings its own ways; another city in the same one changes nothing else.
    #[test]
    fn lives_anywhere() {
        let mut u = ui(); let now = |u: &Ui| ["hijri", "asr", "units", "method"].map(|k| u.p.get(k).to_string());
        assert_eq!(now(&u), ["One day earlier", "Standard", "Celsius", "Automatic"]); let home = u.times(20000);
        // Isha after midnight is still the next prayer then, and Fajr only when it has begun
        { let mut u = ui(); u.set("city", places::known(&format!("Far|US|United States|40.0|{}|", utc_offset(20000) * 15.0 - 90.0)).unwrap().key);
          let isha = u.times(20000)[4] - 1440; assert!(isha > 0); assert_eq!(u.next_prayer(20001, 60), (4, isha)); assert_eq!(u.next_prayer(20001, isha * 60 + 60).0, 0);
          // the language stays when everything is put back
          u.set("language", "French"); u.reset(0); assert_eq!((u.p.get("language"), u.p.get("names")), ("French", "English")); u.set("language", "English"); u.reset(0); assert_eq!(u.p.get("names"), "Arabic"); }
        u.p.set("hijri", "Normal"); u.set("city", "Rabat"); assert_eq!(u.p.get("hijri"), "Normal");
        u.set("city", "Karachi|PK|Pakistan|24.8608|67.0104|Sindh"); assert_eq!(now(&u), ["Normal", "Hanafi", "Celsius", "Automatic"]); assert_eq!((u.city().name, u.method().name), ("Karachi", "Karachi"));
        let late = u.times(20000)[2]; u.set("asr", "Standard"); assert!(late - u.times(20000)[2] > 30);
        u.set("method", "Egypt"); let egypt = u.times(20000)[0]; u.set("method", "Automatic"); assert!(egypt < u.times(20000)[0]);
        u.set("city", "New York|US|United States|40.7143|-74.006|New York"); assert_eq!(now(&u), ["Normal", "Standard", "Fahrenheit", "Automatic"]);
        u.p.reset(3); assert_eq!(u.city().name, "New York"); let p = Prefs::parse(&u.p.text()); assert_eq!(p.get("city"), u.city().key);
        u.set("city", "Casablanca"); assert_eq!(now(&u), ["One day earlier", "Standard", "Celsius", "Automatic"]); assert_eq!(u.times(20000), home);
        // what was found online stands after the list
        u.setup = true; u.go_page(LOCATION); u.search(true); u.type_text("sal"); u.sought(); u.places = vec![places::known("Salzburg|AT|Austria|47.7994|13.044|Salzburg").unwrap()];
        let all = u.found(); assert_eq!(all[0].name, "Salé"); assert_eq!(all.iter().filter(|c| c.name == "Salzburg").count(), 1);
        // a country is only looked at until one of its cities is chosen
        u.go_page(COUNTRY); u.land = Some("FR"); u.go_page(LOCATION); assert_eq!((u.country().land, u.city().land), ("FR", "MA")); u.go_page(3); u.go_page(LOCATION); assert_eq!(u.country().land, "MA");
    }
    #[test]
    fn add_edit_delete() {
        let mut u = ui();
        u.start(false, None); u.type_text("  شراء الحليب "); assert_eq!(u.commit(), Some((false, true)));
        assert_eq!(u.p.todos[0].text, "شراء الحليب");
        assert_eq!(Act::Tick(1).moved(false), Act::Tick(2)); assert_eq!(Act::Tick(1).moved(true), Act::Tick(1));
        u.p.todos[1].done = true;
        u.start(false, Some(1)); u.type_text("!"); assert_eq!(u.commit(), Some((false, false)));
        assert_eq!(u.p.todos[1], Todo::new("Buy bread!".into(), true));
        u.start(true, Some(0)); u.back(); u.cancel(); assert_eq!(u.p.notes, ["Gym at 18:00"]);
        u.start(true, None); assert_eq!(u.commit(), None); // empty: nothing changes
        u.start(true, Some(0)); u.field.clear(); u.caret = 0; assert_eq!(u.commit(), None); assert_eq!(u.p.notes.len(), 1);
        u.remove(true, 0); u.remove(true, 0); assert!(u.p.notes.is_empty());
        u.start(true, Some(5)); assert!(u.typing.is_none());
    }

    /// An emoji is one step and one letter to take away, and it is saved as it is.
    #[test]
    fn emoji() {
        let text = |u: &Ui| u.field.iter().collect::<String>();
        // a task has one at its start: another takes its place, the same one takes it away, and the caret stays at its letter
        let mut u = ui(); u.open_quick(false); u.type_text("Gym"); u.toggle_smiles(); assert!(u.smiling); u.emote(16); assert!(!u.smiling);
        assert!(text(&u) == "🏋️ Gym" && u.caret == u.field.len() && u.worn_emoji() == Some(16));
        u.walk(false); u.emote(3); assert!(text(&u) == "❤️ Gym" && u.caret == u.field.len() - 1);
        u.emote(3); assert!(text(&u) == "Gym" && u.caret == 2 && u.worn_emoji().is_none());
        for (s, n) in [("", 0), ("7 days", 0), ("صلاة", 0), ("⭐", 1), ("🇲🇦 Trip", 3), ("👨‍👩‍👧Us", 5)] { assert_eq!(lead(&s.chars().collect::<Vec<_>>()), n, "{s}"); }
        let mut u = ui(); u.start(false, None); u.type_text("Tea"); u.emote(20); assert_eq!(text(&u), "☕ Tea");
        // a note takes them anywhere
        let mut u = ui(); u.open_quick(true); u.type_text("Tea "); u.emote(20); u.emote(20); assert!(text(&u) == "Tea ☕☕" && u.worn_emoji().is_none());
        let mut u = ui(); u.open_quick(false); u.type_text("Gym 🏋️");
        u.type_text("👨‍👩‍👧🇲🇦👍🏽");
        assert_eq!(u.field.iter().collect::<String>(), "Gym 🏋️👨‍👩‍👧🇲🇦👍🏽");
        for left in ["Gym 🏋️👨‍👩‍👧🇲🇦", "Gym 🏋️👨‍👩‍👧", "Gym 🏋️", "Gym "] { u.back(); assert_eq!(u.field.iter().collect::<String>(), left); }
        u.type_text("🇲🇦🇫🇷"); u.walk(false); u.walk(false); assert_eq!(u.caret, 4); u.walk(true); assert_eq!(u.caret, 6); u.delete(); u.walk(false); u.delete(); assert_eq!(u.field.len(), 4);
        u.type_text("🏋️"); u.commit(); assert_eq!(u.p.todos[0].text, "Gym 🏋️");
        u.p.notes.insert(0, "One 🌙\ntwo ❤️".into()); let t = u.p.text(); assert!(t.contains("Gym 🏋️") && t.contains("🌙"));
        // in every field the table opens inside the panel, and a click beside it only closes it
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap();
        for k in 0..5 {
            let mut u = ui(); match k { 0 => u.open_quick(false), 1 => { u.open_quick(false); u.field_to(true); } 2 => u.open_quick(true), 3 => u.start(true, None), _ => { u.open_big(true); u.start(true, None); } }
            u.anims.clear(); let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); assert!(u.hits.iter().any(|h| h.act == Act::Smile), "{k}");
            u.toggle_smiles(); u.anims.clear(); u.measure(&pen); u.draw(&pen); let _ = pen.finish();
            assert_eq!(u.hits.iter().filter(|h| matches!(h.act, Act::Emoji(_)) && h.at.x >= EDGE && h.at.x + h.at.w <= WIDTH - EDGE && h.at.y >= EDGE && h.at.y + h.at.h <= u.height - EDGE).count(), 32, "{k}");
            assert_eq!(u.hit(3.0, 3.0).unwrap().act, Act::Smile);
        }
    }

    /// The small card: one can change one's mind, and the words stay.
    #[test]
    fn quick_add() {
        let mut u = ui(); u.setup = true; u.search(true); u.type_text("abc"); u.sought();
        u.open_quick(false); assert!(u.writing() && !u.seek && u.field.is_empty() && !u.many());
        u.type_text(" Milk\n"); u.quick = Some(true); assert_eq!(u.commit(), Some((true, true))); assert!(u.quick.is_none() && !u.writing() && u.p.notes[0] == "Milk" && u.p.todos.len() == 2);
        u.open_quick(false); assert!(u.field.is_empty()); u.type_text("Tea"); assert_eq!(u.commit(), Some((false, true))); assert_eq!(u.p.todos[0], Todo::new("Tea".into(), false));
        u.open_quick(false); u.type_text("no"); u.close_quick(); assert!(u.commit().is_none() && u.p.todos.len() == 3 && u.field.is_empty());
        u.open_quick(true); u.type_text("  "); assert!(u.commit().is_none() && u.quick.is_none() && u.p.notes.len() == 2);
        // nothing under it can be clicked
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap(); u.setup = false; u.open_quick(false);
        let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish();
        assert!(u.hits.iter().all(|h| matches!(h.act, Act::Smile | Act::Close | Act::Slip | Act::Field | Act::Quick(_) | Act::QuickAdd | Act::Plan(_)))); assert_eq!(u.hit(5.0, 5.0).unwrap().act, Act::Slip);
        // beside the small card a click closes it
        u.quick_to(true); let pen = gfx.start(&s, 1.0, true).unwrap(); u.draw(&pen); let _ = pen.finish(); assert_eq!(u.hit(5.0, 5.0).unwrap().act, Act::Close);
    }
    /// Every style has its own scene; a picture one chose oneself stays in focus mode.
    #[test]
    fn scenes_of_styles() {
        let mut u = ui(); u.p.set("focus", "yes");
        assert_eq!(u.face(1, 0, 700, 1.0).scene, Some(5)); let glass = u.bare_height();
        u.p.set("picture", "Isha"); u.pic_ok = true; assert!(u.pic() && u.bare_height() < glass);
        for n in ["Fajr", "Asr", "Isha"] { assert!(crate::picture::read(&settings::file_of(n, "").unwrap(), 60, 100).is_ok(), "{n}"); }
        u.p.set("picture", "None"); u.p.set("height", "Fit"); assert!(u.bare_height() < glass); u.p.set("height", "Full");
        u.set("look", "Forest"); assert!(u.face(1, 0, 700, 1.0).scene == Some(6) && u.bare_height() == glass);
        for l in ["Night mosque", "Own"] { u.set("look", l); assert_eq!(u.face(1, 0, 700, 1.0).scene, None); }
    }
    #[test]
    fn the_message_in_the_settings() {
        let mut u = ui(); let (k, min, early, _) = u.sample_of(); assert!(early == 10 && min == u.times(now().0 + (min * 60 <= now().1) as i64)[k]);
        for k in [0, 1, 2, 4] { u.p.set_five("remind for", k, "no"); } u.p.set("remind", "Off"); assert!(u.sample_of().0 == 3 && u.sample_of().2 == 0);
        u.p.set("remind for", "no no no no no"); assert_eq!(u.sample_of().0, 0);
    }

    #[test]
    fn moves_and_keys() {
        let mut u = ui();
        u.p.todos[0].done = true;
        u.choose(1, false); assert_eq!(u.chosen, Some((false, 1))); // the open task stands first
        u.choose(1, false); assert_eq!(u.chosen, Some((false, 0)));
        u.choose(0, true); assert_eq!(u.chosen, Some((true, 0)));
        u.remove(true, 0); assert!(u.gone.is_some() && u.busy() && u.chosen.is_none());
        u.choose(0, true); assert_eq!(u.chosen, Some((false, 1))); u.choose(0, true); assert_eq!(u.chosen, Some((false, 1)));
        while u.busy() { u.step(16.0); }
        assert!(u.gone.is_none());
        u.start(false, None); assert!(u.val(Key::Field(false)) < 0.1); u.step(80.0); u.cancel();
        assert!((u.val(Key::Field(false)) - 0.5).abs() < 0.01); // turns back from where it was
        u.motion = false; u.settle(); u.start(true, None); u.remove(false, 0); assert!(!u.busy() && u.val(Key::Field(true)) == 1.0);
    }

    #[test]
    fn height() {
        let gfx = Gfx::new().unwrap();
        let s = Sheet::new(1, 1).unwrap();
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); let _ = pen.finish(); u.list };
        // every step goes the same way, without a jump
        let glide = |u: &mut Ui, to: f32| {
            let (from, mut at) = (u.list, u.list);
            for _ in 0..60 { let h = look(u); assert!((h - at) * (to - from) >= 0.0 && (h - at).abs() <= (to - from).abs() * 0.15, "{at} {h}"); at = h; u.step(10.0); }
            assert_eq!(at, to);
        };
        let mut u = ui(); u.p.todos.clear(); u.p.notes.clear(); u.settle();
        assert_eq!(look(&mut u), EMPTY); assert!(!u.busy()); // no movement when it opens
        u.start(false, None); glide(&mut u, EMPTY); // the notes are still empty
        u.type_text("One"); u.commit(); glide(&mut u, EMPTY);
        u.start(true, None); u.type_text("Note"); glide(&mut u, NEW); u.commit(); glide(&mut u, 28.0);
        u.remove(true, 0); u.remove(false, 0); glide(&mut u, EMPTY);
        u.p.todos = vec![Todo::new("Many".into(), false); 12]; glide(&mut u, MOST[0]);
        u.motion = false; u.p.todos.truncate(3); assert_eq!(look(&mut u), 84.0);
    }

    #[test]
    fn sliders() {
        let mut u = ui();
        assert_eq!((u.clear(), u.accent() == C(COLOURS[0].1)), (48.0, true));
        for k in ["clear", "hue"] { u.hits.push(Hit { at: r(90.0, 0.0, 120.0, 28.0), act: Act::Slide(k), tip: "" }); }
        u.slide("clear", 150.0); assert_eq!((u.p.get("glass"), u.clear()), ("Own", 40.0));
        u.slide("clear", 0.0); assert!(u.solid() && u.clear() == 0.0);
        u.slide("clear", 900.0); assert_eq!((u.p.get("glass"), u.clear()), ("Own", 80.0));
        u.p.set("glass", "Dark"); assert_eq!(u.clear(), 28.0);
        u.p.set("colour", "Custom"); u.slide("hue", 100.0); assert!(u.accent() == C(0xFFF28888), "{:X}", u.accent().0);
        u.slide("hue", 200.0); assert_eq!(u.p.get("hue"), "359");
    }

    #[test]
    fn labels() {
        let mut u = ui();
        let d = to_days(2027, 1, 11);
        u.holidays = Holidays::from([(d, vec![Holiday { name: "A".into(), kind: Kind::Official, moves: false }])]);
        u.pick(d); u.settle(); assert!(u.floats().is_empty() && !u.busy());
        u.hits = vec![Hit { at: r(0.0, 0.0, 40.0, 30.0), act: Act::Day(d), tip: "" }, Hit { at: r(40.0, 0.0, 40.0, 30.0), act: Act::Day(d + 1), tip: "" }];
        let run = |u: &mut Ui| for _ in 0..60 { u.step(10.0); };
        u.mouse = (5.0, 5.0); u.aim(); u.step(100.0); assert!(!u.label_on); run(&mut u); assert!(u.label_on && u.label == d && !u.busy());
        // it fades when the mouse leaves, and an ordinary day has none
        u.mouse = (45.0, 5.0); u.aim(); assert!(!u.label_on && u.val(Key::Label) > 0.9); run(&mut u); assert!(!u.label_on && u.val(Key::Label) == 0.0 && !u.busy());
        // a click hides it and it stays away until the mouse comes back
        u.mouse = (5.0, 5.0); u.aim(); run(&mut u); u.press(&Act::Day(d)); run(&mut u); assert!(!u.label_on && !u.busy());
        u.mouse = (45.0, 5.0); u.aim(); u.mouse = (5.0, 5.0); u.aim(); run(&mut u); assert!(u.label_on);
        u.turn_to((2027, 2)); assert!(!u.label_on && u.val(Key::Label) == 0.0);
    }

    #[test]
    fn cards_of_holidays() {
        assert_eq!([0, 1, -1, 7, -3].map(|n| countdown(n, false)), ["Today", "Tomorrow", "Yesterday", "In 7 days", "3 days ago"]);
        assert_eq!(countdown(54, true), "In about 54 days");
        let gfx = Gfx::new().unwrap();
        let s = Sheet::new(1, 1).unwrap();
        let mut u = ui();
        u.p.todos.clear();
        let long = "A holiday with a very long name that needs more than one line in its card";
        let day = |name: &str, kind| Holiday { name: name.into(), kind, moves: false };
        let first = to_days(2027, 5, 1);
        u.holidays = (0..31).map(|n| (first + n, if n % 3 == 0 { vec![day(long, Kind::Religious), day("B", Kind::Official), day("C", Kind::Religious)] } else { vec![day("A", Kind::Official)] })).collect();
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.height = u.needs(); u.draw(&pen); let _ = pen.finish(); };
        for hidden in [false, true] {
            if hidden { for k in ["show clock", "show weather", "show prayers", "show notes"] { u.p.set(k, "no"); } }
            u.pick(first); u.settle(); look(&mut u);
            // every day of the month: the card and the label are inside the panel and never cover their day, where there is room
            for d in first..first + 31 {
                u.tap(d); while u.busy() { u.step(16.0); } look(&mut u);
                let a = u.floats()[0].1; let at = u.day_at(d).unwrap();
                assert!(a.x >= EDGE && a.x + a.w <= WIDTH - EDGE && a.y >= EDGE && a.y + a.h <= u.height - EDGE, "{a:?}");
                if !hidden { assert!(a.both(&at).h == 0.0, "{a:?} {at:?}"); }
                assert_eq!(u.hit(a.x + 2.0, a.y + a.h / 2.0).unwrap().act, Act::Slip);
                assert_eq!(u.hit(a.x + a.w - 20.0, a.y + 18.0).unwrap().act, Act::Shut);
            }
        }
        // the open card has no label; a second click closes it, and it fades out
        let d = first + 30;
        assert!(u.slip_open(d)); u.tap(d); assert!(!u.slip_open(d) && u.val(Key::Slip(d)) > 0.9);
        look(&mut u); assert_eq!(u.floats().len(), 1); assert!(!u.hits.iter().any(|h| h.act == Act::Slip));
        while u.busy() { u.step(16.0); } look(&mut u); assert!(u.floats().is_empty() && !u.fold());
        // another day: the old card fades while the new one comes; an ordinary day only closes it
        u.tap(first + 3); while u.busy() { u.step(16.0); } look(&mut u); u.tap(first + 4); look(&mut u); assert_eq!(u.floats().len(), 2);
        u.tap(first - 1); assert!(!u.slip_open(first + 4));
        // it fades where it was, also when the month changes, and without animations it is gone at once
        u.motion = false; u.settle(); u.tap(first); look(&mut u); assert_eq!(u.floats()[0].3, 1.0); u.fold(); look(&mut u); assert!(u.floats().is_empty() && !u.busy());
    }

    /// The calendar with holidays, for looking at: SHOTS=folder, with a holidays.ics in it.
    #[test]
    #[ignore]
    fn holiday_pictures() {
        let gfx = Gfx::new().unwrap();
        let dir = std::env::var("SHOTS").unwrap();
        let all = parse_ics(&std::fs::read_to_string(format!("{dir}/ics/en.ma.ics")).unwrap());
        // (month shown, day picked, day under the mouse)
        for (k, (month, pick, over)) in [((2027, 1), (2027, 1, 11), (2027, 1, 14)), ((2027, 3), (2027, 3, 10), (2027, 3, 11)), ((2027, 8), (2027, 8, 20), (2027, 8, 15)), ((2027, 5), (2027, 5, 5), (2027, 5, 1)), ((2027, 1), (2027, 1, 5), (2027, 1, 1)), ((2027, 3), (2027, 3, 5), (2027, 3, 10)), ((2027, 8), (2027, 8, 5), (2027, 8, 15)), ((2027, 1), (2027, 1, 5), (2027, 1, 11))].into_iter().enumerate() {
            for turned in [false, true] {
            lang::set("English");
            let mut u = ui(); u.holidays = all.clone();
            if turned { u.set("names", "Arabic"); u.set("language", "Arabic"); if k % 2 == 1 { u.set("calendar", "Hijri"); } }
            if k == 2 || k == 6 { u.holidays.entry(to_days(2027, 8, 15)).or_default().push(Holiday { name: "Dentist".into(), kind: Kind::Religious, moves: false }); }
            u.pick(to_days(pick.0, pick.1, pick.2)); if !(turned && k % 2 == 1) { u.turn_to(month); } u.settle();
            u.label = to_days(over.0, over.1, over.2); u.label_on = k < 4; u.over = Some(Act::Day(u.label));
            if k > 3 { u.tap(u.label); u.anims.clear(); }
            { let s = Sheet::new(1, 1).unwrap(); let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); let _ = pen.finish(); }
            u.height = u.needs();
            let mut s = Sheet::new((WIDTH * 1.25) as i32, (u.height * 1.25) as i32).unwrap();
            let pen = gfx.start(&s, 1.25, true).unwrap(); u.backdrop(&pen, None); u.draw(&pen); pen.finish().unwrap();
            let all = u.floats(); assert_eq!(all.len(), 1); let (_, a, q, o) = all[0];
            assert!(a.x >= 0.0 && a.x + a.w <= WIDTH && a.y >= 0.0 && a.y + a.h <= u.height);
            let a = flip(&a, WIDTH);
            s.frost(r(a.x * 1.25, a.y * 1.25, a.w * 1.25, a.h * 1.25), q * 1.25, o);
            let pen = gfx.start(&s, 1.25, false).unwrap(); u.draw_float(&pen, all[0]); pen.finish().unwrap();
            let (w, h) = (s.w, s.h);
            let mut o = b"BM".to_vec();
            for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
            o.extend_from_slice(s.pixels());
            std::fs::write(format!("{dir}/{}{k}.bmp", if turned { "page-dar" } else { "day" }), o).unwrap();
        } }
        lang::set("English");
    }

    /// A page on its way, picture by picture, put together as the app does it: SHOTS=folder
    #[test]
    #[ignore]
    fn turning() {
        let gfx = Gfx::new().unwrap();
        let (w, h) = (WIDTH as i32, 808);
        let new = || Sheet::new(w, h).unwrap();
        for (name, arabic) in [("turn", false), ("turn-ar", true)] {
            lang::set("English");
            let mut u = ui(); u.motion = true; u.height = h as f32;
            if arabic { u.set("names", "Arabic"); u.set("language", "Arabic"); }
            u.p.todos[0].done = true; u.settle();
            let (mut base, mut old, mut shown) = (new(), new(), new());
            let p = gfx.start(&base, 1.0, true).unwrap(); u.backdrop(&p, None); p.finish().unwrap();
            let mut paint = |u: &mut Ui, shown: &mut Sheet| {
                if let Some(t) = &mut u.turn { if std::mem::take(&mut t.fresh) { old.copy(shown); } }
                { let s = Sheet::new(1, 1).unwrap(); let p = gfx.start(&s, 1.0, true).unwrap(); u.measure(&p); let _ = p.finish(); }
                shown.copy(&mut base);
                let p = gfx.start(shown, 1.0, false).unwrap(); u.draw(&p); p.finish().unwrap();
                if let Some(m) = u.mix() {
                    let inside = m.inside.map(|(a, q)| (flip(&a, WIDTH), q));
                    shown.turn(&mut base, &mut old, (m.old, (m.shift * if rtl() { -1.0 } else { 1.0 }) as i32, m.new), inside.filter(|_| u.grows()), u.foot() as usize, u.foot() as usize);
                    if let Some((a, q)) = m.inside { let p = gfx.start(shown, 1.0, false).unwrap(); p.shine(a, q, 0.12 * m.rim, 0.45 * m.rim); p.finish().unwrap(); }
                }
            };
            paint(&mut u, &mut shown);
            let steps: [(&str, fn(&mut Ui)); 7] = [("open", |u| u.open_big(false)), ("back", |u| u.close_big()), ("set", |u| u.flip_setup()), ("deep", |u| u.go_page(1)), ("up", |u| u.go_page(0)), ("home", |u| u.flip_setup()), ("month", |u| u.leaf(1))];
            for (step, go) in steps {
                go(&mut u);
                // six pictures side by side
                let mut all = vec![0u8; (w * 6 * h * 4) as usize];
                for (k, t) in [30, 40, 50, 60, 80, 300].into_iter().enumerate() {
                    for _ in 0..t / 10 { paint(&mut u, &mut shown); u.step(10.0); }
                    paint(&mut u, &mut shown);
                    let px = shown.pixels();
                    for j in 0..h as usize { let (a, n) = (j * w as usize * 4, w as usize * 4); let b = j * 6 * n + k * n; all[b..b + n].copy_from_slice(&px[a..a + n]); }
                }
                while u.busy() { paint(&mut u, &mut shown); u.step(16.0); }
                let mut o = b"BM".to_vec();
                for n in [54 + w * 6 * h * 4, 0, 54, 40, w * 6, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
                o.extend(all);
                std::fs::write(format!("{}/{name}-{step}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
            }
        }
        lang::set("English");
    }

    /// How long one picture takes: cargo test --release -- --ignored --nocapture speed
    #[test]
    #[ignore]
    fn speed() {
        let gfx = Gfx::new().unwrap();
        let mut u = ui();
        let s = Sheet::new(480, 975).unwrap(); let mut back = Sheet::new(120, 240).unwrap();
        u.height = 780.0;
        let mut base = Sheet::new(480, 975).unwrap(); let mut old = Sheet::new(480, 975).unwrap(); let mut s = s;
        let p = gfx.start(&base, 1.25, true).unwrap(); u.backdrop(&p, Some(&mut back)); p.finish().unwrap();
        for (name, setup, page) in [("panel", false, 1.0), ("settings", true, 1.0), ("settings, fading", true, 0.5)] {
            u.setup = setup;
            let t = std::time::Instant::now();
            for _ in 0..200 { u.settle(); if page < 1.0 { u.turn_page(Way::Grow); u.step(200.0); } s.copy(&mut base); let p = gfx.start(&s, 1.25, false).unwrap(); u.draw(&p); p.finish().unwrap(); if page < 1.0 { { let m = u.mix().unwrap(); s.turn(&mut base, &mut old, (0.5, 0, m.new), m.inside, 900, 900); } } }
            println!("{name}: {:.1} ms", t.elapsed().as_secs_f32() * 5.0);
        }
        u.setup = false;
        let t = std::time::Instant::now();
        for _ in 0..100 { let p = gfx.start(&s, 1.25, true).unwrap(); u.backdrop(&p, Some(&mut back)); u.draw(&p); p.finish().unwrap(); }
        println!("panel with new glass: {:.1} ms", t.elapsed().as_secs_f32() * 10.0);
    }

    #[test]
    fn themes_and_order() {
        let mut u = ui();
        assert_eq!((u.choice("theme"), u.choice("top"), u.ground().0, u.tint().0 >> 24, u.over_back().0), ("Midnight", "Both", 0xFF111216, 0, 0xFF1F2126));
        for t in THEMES { u.set("theme", t.0); assert_eq!(u.choice("theme"), t.0); }
        u.set("cards", "Gold"); assert_eq!(u.choice("theme"), "");
        u.set("top", "Weather"); assert!(!u.p.on("show clock") && u.is_on("top")); u.set("top", "no"); assert!(!u.is_on("top")); u.set("top", "no");
        // hidden and shown again, it is what it was
        u.set("top", "yes"); assert_eq!(u.choice("top"), "Weather"); u.set("top", "Clock"); u.set("top", "no"); u.set("top", "yes"); assert_eq!(u.choice("top"), "Clock"); u.set("top", "Both"); u.set("top", "no"); u.set("top", "yes"); assert_eq!(u.choice("top"), "Both");
        u.p.set("glass on", "no"); assert!(u.solid() && u.see() == 48.0);
        // broken lines in the file still give each section once
        for (s, to) in [("notes clock", [3, 0, 1, 2]), ("", [0, 1, 2, 3]), ("calendar calendar x notes prayers clock", [2, 3, 1, 0])] { u.p.set("order", s); assert_eq!(u.order(), to); }
        // the first one is carried to the last place, and the others make room
        u.p.reset(2); u.list_top = 100.0; u.mouse = (50.0, 110.0); u.grab(0);
        for y in [120.0, 150.0, 190.0, 500.0] { u.mouse.1 = y; u.carry(); u.step(10.0); }
        assert_eq!(u.p.get("order"), "prayers calendar notes clock"); u.drop_carried(); assert!(u.busy());
        while u.busy() { u.step(16.0); }
        for (k, id) in u.order().into_iter().enumerate() { assert_eq!(u.place_of(id, k, 100.0), 100.0 + 36.0 * k as f32); }
        // focus mode takes the place of the lists
        let all = u.least(); u.p.set("focus", "yes"); assert!(u.least() < all && u.bare() && !u.calendar_on() && u.parts()[..3] == [0.0; 3]);
        u.p.set("focus", "no"); assert!(!u.bare() && u.calendar_on() && u.parts()[2] > 0.0 && u.parts()[3] >= NOTES);
    }
    fn sample_weather() -> Weather {
        let a = |min: f64, max, code, rain| Ahead { min, max, code, rain, light: true };
        let hours = (0..36).map(|i| Ahead { light: (6..19).contains(&((13 + i) % 24)), ..a(17.0 - (i % 12) as f64 * 0.7, 0.0, [2, 2, 3, 61, 61, 80, 0, 0][i / 2 % 8], [0, 5, 20, 60, 75, 40, 10, 0][i / 2 % 8]) }).collect();
        Weather { now: 17.0, min: 9.0, max: 19.0, code: 2, day: true, city: "Casablanca", at: clock(), more: Some(Details { feels: 15.6, humid: 71, wind: 12.4, up: 511, down: 1113, today: now().0, hour: 13, hours, days: vec![a(9.0, 19.0, 2, 10), a(10.0, 17.0, 61, 75), a(8.0, 16.0, 80, 40), a(7.0, 18.0, 0, 0), a(9.0, 20.0, 3, 5), a(11.0, 21.0, 0, 0)] }) }
    }
    fn plan_some(u: &mut Ui) {
        let d = now().0;
        u.p.todos = vec![Todo { repeat: 1, ..Todo::new("Read Quran".into(), false) }, Todo { repeat: 2, day: Some(d), ..Todo::new("Gym".into(), false) }, Todo { day: Some(d + 1), ..Todo::new("Send the file".into(), false) }, Todo::new("Buy bread".into(), true)];
    }
    /// A month with every mark, and the mouse on one of them: a public holiday, a white day or Eid.
    fn mark_some(u: &mut Ui, which: usize) {
        let t = now().0;
        let (a, m) = u.span();
        let day = |name: &str, kind, moves| vec![Holiday { name: name.into(), kind, moves }];
        let white = (a + 3..a + m).find(|d| u.white(*d) || !u.p.on("marks")).unwrap_or(a + 12);
        let free = |n: i64| (a + n..).find(|d| *d != t && *d != t - 1 && !u.white(*d) && !u.white(*d + 1) && weekday(*d) < 6).unwrap();
        let (p, e) = (free(1), free(9));
        u.holidays = Holidays::from([(p, day("Independence Day", Kind::Official, false)), (p + 1, day("Unity Day", Kind::Official, false)), (e, day("Eid al-Fitr", Kind::Religious, true)), (a + m + 1, day("New Year's Day", Kind::Official, false))]);
        u.pick(e - 1); u.label = [p, white, e][which]; u.label_on = true; u.over = Some(Act::Day(u.label));
    }
    #[test]
    fn white_days() {
        // 16 Rajab 1448 is the 25th of December 2026
        let (mut u, d) = (ui(), to_days(2026, 12, 25));
        u.p.set("hijri", "Normal"); assert_eq!([-4, -3, -2, -1, 0].map(|n| u.white(d + n)), [false, true, true, true, false]);
        u.p.set("hijri", "One day later"); assert_eq!([-4, -3, -2, -1].map(|n| u.white(d + n)), [true, true, true, false]);
        u.p.set("marks", "no"); assert!(!u.white(d - 2));
    }
    /// The Friday that comes, for the checks.
    fn friday_of() -> i64 { let d = dates::to_days(2027, 1, 1); assert_eq!(weekday(d), 4); d }

    #[test]
    fn fridays() {
        lang::set("English");
        let (fri, mut u) = (friday_of(), ui());
        let noon = u.times(fri)[1];
        assert_eq!((u.name_of(1, fri), u.name_of(1, fri + 1), u.name_of(2, fri)), if u.p.get("names") == "Arabic" { ("الجمعة", "الظهر", "العصر") } else { ("Jumu'ah", "Dhuhr", "Asr") });
        u.p.set("jumuah early", "60 min"); assert_eq!(u.wish().friday, 60);
        u.p.set("jumuah", "no"); assert_eq!((u.times(fri)[1], u.wish().friday, u.friday(fri)), (noon, 0, false));
    }
    #[test]
    fn tasks_that_repeat() {
        lang::set("English");
        let mut u = ui(); u.p.todos.clear(); u.p.notes.clear();
        let d = now().0;
        u.p.todos.push(Todo::new("Gym".into(), false));
        let tag = |u: &Ui| u.tag(0, false).map(|t| t.0);
        assert_eq!(tag(&u), None);
        // set on the card: the day, the time, how it comes back and the message
        u.open_task(0); for p in [Put::Day(Some(d)), Put::Kind(2), Put::Early(Some(10))] { u.put(p); } u.plan.time = Some(1080); assert_eq!(u.commit(), Some((false, false)));
        let t = u.p.todos[0].clone(); assert_eq!((t.text.as_str(), t.repeat, t.day, t.time, t.early), ("Gym", 2, Some(d), Some(1080), Some(10))); assert!(t.told > 0 && u.quick.is_none());
        assert_eq!(tag(&u).unwrap(), "Every week · Today 18:00");
        u.open_task(0); u.put(Put::On(weekday(d + 1) as u8)); u.put(Put::On(weekday(d) as u8)); u.commit(); assert_eq!((u.p.todos[0].day, tag(&u).unwrap().as_str()), (Some(d + 1), "Every week · Tomorrow 18:00"));
        // the last day of the week cannot be taken away; without the time there is no message
        u.open_task(0); u.put(Put::On(weekday(d + 1) as u8)); assert_eq!(u.plan.days, 1 << weekday(d + 1)); u.put(Put::Move(5)); assert_eq!(u.plan.time, Some(1085)); u.put(Put::Move(-60)); assert_eq!(u.plan.time, Some(1025)); u.put(Put::Move(60)); for _ in 0..11 { u.put(Put::Move(5)); } assert_eq!(u.plan.time, Some(1080)); u.put(Put::Tune(1)); assert_eq!(u.tune_of(&u.plan), u.tunes()[1]);
        u.put(Put::Timed); assert_eq!((u.plan.time, u.plan.early), (None, None)); u.close_quick(); assert_eq!(u.p.todos[0].time, Some(1080));
        // the notes, the bell and the choice above the list
        u.open_task(0); u.field_to(true); u.type_text("leg day"); u.commit(); assert_eq!((u.p.todos[0].text.as_str(), u.p.todos[0].note.as_str()), ("Gym", "leg day"));
        assert!(u.bell(0) && u.p.todos[0].early.is_none()); assert!(u.bell(0) && u.p.todos[0].early == Some(0)); u.p.todos[0].early = Some(10);
        u.big = Some(false); for (n, many) in [(0, 1), (1, 0), (2, 1)] { u.sift = n; assert_eq!(u.lines(false).len(), many); } u.sift = 0; u.find = "LEG".into(); assert_eq!(u.lines(false).len(), 1); u.find = "x".into(); assert!(u.lines(false).is_empty()); u.find.clear(); u.big = None;
        u.open_task(0); u.put(Put::Day(None)); u.commit(); assert_eq!((u.p.todos[0].repeat, tag(&u)), (0, None));
        // two at once: one after the other, each only once
        u.p.todos = vec![Todo { repeat: 1, day: Some(d), time: Some(600), early: Some(5), ..Todo::new("a".into(), false) }, Todo { day: Some(d), time: Some(600), early: Some(5), ..Todo::new("b".into(), false) }];
        let at = d * 86400 + 595 * 60; assert_eq!(u.tasks_due(at - 60), (None, at)); assert_eq!(u.tasks_due(at).0, Some((0, d * 1440 + 600)));
        u.p.todos[0].told = d * 1440 + 600; assert_eq!(u.tasks_due(at).0, Some((1, d * 1440 + 600))); u.p.todos[1].told = d * 1440 + 600; assert_eq!(u.tasks_due(at), (None, at + 86400));
        assert_eq!(u.task_face(0, d * 1440 + 600, 1.0).task.unwrap().say, "Today at 10:00 · Every day");
        u.p.todos = vec![Todo::new("Gym".into(), false)];
        // a finished one that repeats stays, and is open again on its day
        u.p.todos[0] = Todo { repeat: 1, last: d - 1, ..Todo::new("Gym".into(), true) }; u.p.todos.push(Todo::new("Old".into(), true)); u.clear_done(); assert_eq!(u.p.todos.len(), 1);
        u.today(); assert!(!u.p.todos[0].done);
        // a day given in an older version is the date of the task now
        u.p.todos[0] = Todo { day: Some(d + 1), ..Todo::new("Pack".into(), false) }; u.p.events.push((d + 1, "Trip".into()));
        assert_eq!(u.tag(0, false).unwrap().0, "Tomorrow"); u.holidays.clear(); u.tap(d + 1); assert!(!u.slip_open(d + 1)); assert_eq!(Prefs::parse(&u.p.text()), u.p);
    }
    #[test]
    fn completed_tasks_fold() {
        lang::set("English");
        let mut u = ui(); u.p.todos = vec![Todo::new("Open one".into(), false), Todo::new("Done one".into(), true)];
        let (gfx, s) = (Gfx::new().unwrap(), Sheet::new(WIDTH as i32, 900).unwrap()); u.height = 900.0; u.motion = false;
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish(); };
        let can = |u: &Ui, a: Act| u.hits.iter().any(|h| h.act == a && h.at.h > 1.0);
        let end = |u: &Ui| u.hits.iter().find(|h| h.act == Act::Unfold).map(|h| h.at.y);
        // the page comes with it open; folded, the line is there and its tasks cannot be clicked
        u.open_big(false); look(&mut u); assert!(can(&u, Act::Tick(1))); u.unfolded = false; look(&mut u);
        assert!(can(&u, Act::Unfold) && can(&u, Act::Clear) && can(&u, Act::Tick(0)) && !can(&u, Act::Tick(1)) && !can(&u, Act::Edit(false, 1)));
        // on its way open
        u.motion = true; u.change(&[Key::Done], 200.0, |u| u.unfolded = true); u.step(60.0); look(&mut u); assert!(u.busy());
        for _ in 0..9 { u.step(60.0); } look(&mut u); assert!(can(&u, Act::Tick(1)) && can(&u, Act::Edit(false, 1)) && !u.busy());
        // a tick while it is folded, seen at every moment, with nothing left to do at the end
        u.change(&[Key::Done], 200.0, |u| u.unfolded = false); for _ in 0..9 { u.step(60.0); }
        let was = { look(&mut u); end(&u).unwrap() };
        u.p.todos[0].done = true; u.fade = Some((0, 0.0));
        while u.fade.is_some() { look(&mut u); u.step(40.0); }
        for _ in 0..9 { u.step(60.0); } look(&mut u); assert!(!can(&u, Act::Tick(0)) && !can(&u, Act::Tick(1)) && (end(&u).unwrap() - was).abs() < 30.0);
        // every page begins folded, and without completed tasks there is no line
        u.unfolded = true; u.close_big(); u.open_big(false); assert!(u.unfolded);
        u.clear_done(); for _ in 0..20 { u.step(60.0); } look(&mut u); assert!(!can(&u, Act::Unfold));
    }
    #[test]
    fn weather_page_and_units() {
        lang::set("English");
        let mut u = ui(); u.weather = Some(sample_weather()); u.height = 900.0; u.motion = false;
        assert_eq!([u.degrees(17.4), u.degrees(-0.3)], ["17°", "0°"]); u.set("units", "Fahrenheit"); assert_eq!([u.degrees(20.0), u.degrees(-40.0)], ["68°", "-40°"]); u.set("units", "Celsius");
        let (gfx, s) = (Gfx::new().unwrap(), Sheet::new(WIDTH as i32, 900).unwrap());
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish(); };
        for (k, v) in [("face", "no"), ("face", "yes"), ("top", "Weather"), ("top", "Clock"), ("top", "Both")] { u.set(k, v); look(&mut u); assert_eq!(u.hits.iter().any(|h| h.act == Act::Outside), v != "Clock", "{k} {v}"); }
        u.open_outside(); assert!(!u.home_now()); look(&mut u); assert!(u.hits.iter().any(|h| h.act == Act::Small));
        // days have passed without internet, or it never came
        for at in [clock() - 40_000, clock() - 30 * 3600, 0] { u.weather.as_mut().unwrap().at = at; look(&mut u); }
        u.weather = None; look(&mut u); u.close_outside(); assert!(u.home_now());
        u.weather = Some(sample_weather()); u.set("weather more", "no"); look(&mut u); assert!(!u.hits.iter().any(|h| h.act == Act::Outside));
    }
    #[test]
    fn a_click_on_a_prayer() {
        lang::set("English");
        assert_eq!([Ui::until(600, 39_600), Ui::until(600, 36_000), Ui::until(600, 36_300), Ui::until(600, 35_000)], ["1 h 00 min ago", "now", "5 min ago", "in 17 min"]);
        let mut u = ui(); let (d, s) = now(); let next = u.next_prayer(d, s); let other = (next.0 + 2) % 5;
        u.ask_prayer(next.0); assert_eq!((u.asked, u.told(d, s)), (None, next));
        u.ask_prayer(other); assert_eq!(u.told(d, s), (other, u.times(d)[other])); u.ask_prayer(other); assert_eq!(u.told(d, s), next);
        u.tomorrow = true; u.ask_prayer(next.0); assert_eq!(u.told(d, s), (next.0, u.times(d + 1)[next.0] + 1440));
        let (gfx, s) = (Gfx::new().unwrap(), Sheet::new(WIDTH as i32, 900).unwrap()); u.height = 900.0;
        let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish();
        for k in 0..5 { let at = u.hits.iter().find(|h| h.act == Act::Prayer(k)).unwrap().at; assert_eq!(u.hit(at.x + 9.0, at.y + 9.0).unwrap().act, Act::Prayer(k)); }
        assert_eq!(Prefs::parse("version=2\npicture=Violet").get("picture"), "None");
    }
    #[test]
    fn other_times() {
        let mut u = ui();
        let d = 20814;
        let t = u.times(d);
        for _ in 0..40 { u.shift(1, 1); u.shift(2, -1); }
        assert_eq!(u.p.get("adjust"), "0 30 -30 0 0"); assert_eq!(u.times(d), [t[0], t[1] + 30, t[2] - 30, t[3], t[4]]);
        u.p.reset(3);
        u.p.set_five("remind for", 0, "no"); assert_eq!(u.wish().who, [false, true, true, true, true]);
    }
    #[test]
    fn long_notes_and_search() {
        let gfx = Gfx::new().unwrap();
        let s = Sheet::new(1, 1).unwrap();
        let laid = |u: &Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); let l = u.laid(&pen); let _ = pen.finish(); l };
        let mut u = ui(); u.big = Some(true); u.start(true, None); assert!(u.many());
        u.type_text("one\r\ntwo two\nthree"); assert_eq!(u.field.iter().collect::<String>(), "one\ntwo two\nthree");
        let l = laid(&u); u.line_up_down(-1.0, l); assert!((8..=10).contains(&u.caret), "{}", u.caret);
        let l = laid(&u); u.line_up_down(-1.0, l); assert_eq!(u.caret, 3);
        let l = laid(&u); u.line_up_down(1.0, l); let l = laid(&u); u.line_up_down(1.0, l); assert!(u.caret > 11);
        u.typed = (10.0, 10.0); let l = laid(&u); u.click_field(10.0, 12.0, l); assert_eq!(u.caret, 0);
        u.commit(); assert_eq!(first(&u.p.notes[0]), "one …");
        // a task stays on one line
        u.big = Some(false); u.start(false, None); u.type_text("a\nb"); assert_eq!(u.field.iter().collect::<String>(), "a b"); u.cancel();
        u.search(true); u.type_text("GYM"); u.sought(); assert!(u.find == "GYM" && u.writing() && u.commit().is_none()); u.search(false); assert!(u.find == "GYM" && !u.writing());
    }

    #[test]
    fn pages_are_found_as_they_were_left() {
        let mut u = ui(); u.setup = true;
        u.scroll[1] = 30.0; u.go_page(4); assert_eq!(u.scroll[1], 0.0);
        u.scroll[1] = 220.0; u.go_page(SOUND); assert_eq!(u.scroll[1], 0.0);
        u.scroll[1] = 90.0; u.go_page(4); assert_eq!(u.scroll[1], 220.0);
        u.go_page(0); assert_eq!(u.scroll[1], 30.0);
        // a page that was found by searching was not left anywhere
        let i = settings::INDEX.iter().position(|e| e.0 == "Volume").unwrap();
        u.open_found(i); u.go_page(4); assert_eq!(u.scroll[1], 0.0); u.go_page(0); assert_eq!(u.scroll[1], 0.0);
    }
    #[test]
    fn clearing_ends_the_tick() {
        let mut u = ui(); u.p.todos[0].done = true; u.fade = Some((0, 20.0));
        u.clear_done(); assert!(u.fade.is_none() && u.p.todos.len() == 1 && u.p.todos[0].text == "Call the bank");
    }
    /// Every letter of a long note is a new text; they must not pile up.
    #[test]
    fn long_notes_stay_light() {
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap();
        for notes in [true, false] {
            let mut u = ui(); u.height = 700.0; u.big = Some(notes); u.start(notes, None);
            u.type_text(&"words and more words ".repeat(if notes { 270 } else { 12 }));
            let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish(); };
            look(&mut u); let kept = gfx.kept();
            let t = std::time::Instant::now();
            for _ in 0..30 { u.type_text("a"); look(&mut u); }
            println!("a letter: {:.1} ms", t.elapsed().as_secs_f32() * 1000.0 / 30.0);
            assert_eq!(gfx.kept(), kept);
        }
    }
    /// The panel that is only as high as what is in it.
    #[test]
    fn fits_what_is_inside() {
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap();
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.height = u.high(u.full, 1.0); u.draw(&pen); let _ = pen.finish(); u.height };
        // every step goes the same way, without a jump, and it arrives
        let rest = |u: &mut Ui| { let (from, mut at) = (u.height, u.height); let mut all = vec![]; for _ in 0..300 { let h = look(u); all.push(h - at); at = h; u.step(10.0); if !u.busy() { break; } } let h = look(u); all.push(h - at); at = h; assert!(!u.busy()); let way = at - from; assert!(all.iter().all(|d| d * way >= -1.0 && d.abs() <= way.abs() * 0.25 + 2.0), "{from} {at} {all:?}"); at };
        let mut u = ui(); u.full = 900.0; u.fit_now = true; assert_eq!(look(&mut u), 900.0);
        u.p.set("height", "Fit"); let small = rest(&mut u); assert_eq!(small, u.needs().round()); assert!(small < 800.0);
        // one more task is one more line, and the list ends where its card ends
        for i in 0..4 { u.p.todos.push(Todo::new(format!("Task {i}"), false)); } let more = rest(&mut u); assert_eq!(more, (small + 4.0 * 28.0).min(866.0), "{small} {more}");
        u.p.todos.extend((0..60).map(|i| Todo::new(format!("More {i}"), false))); let most = rest(&mut u); assert!(most <= 900.0 && most > 860.0, "{most}"); assert!(u.limit[0] > 0.0);
        u.p.todos.truncate(1); assert_eq!(rest(&mut u), small - 28.0);
        // parts that go away, and the other pages
        u.set("focus", "yes"); let focus = rest(&mut u); assert!(focus < small); u.set("focus", "no");
        for k in ["show calendar", "show prayers"] { u.set(k, "no"); } let few = rest(&mut u); assert!(few < 300.0);
        u.flip_setup(); let set = rest(&mut u); assert!(set > few && u.limit[1] == 0.0, "{set}");
        u.go_page(2); rest(&mut u); assert!(u.limit[1] == 0.0 || u.height == 900.0);
        u.go_page(LOCATION); u.search(true); assert_eq!(rest(&mut u), 900.0);
        u.type_text("sale"); u.sought(); assert_eq!(rest(&mut u), 900.0); u.search(false); u.find.clear();
        u.flip_setup(); assert_eq!(rest(&mut u), few);
        u.open_big(false); let big = rest(&mut u); assert!(big >= 240.0 && big < 520.0 && u.limit[3] == 0.0, "{big} {}", u.limit[3]); u.close_big(); assert_eq!(rest(&mut u), few);
        u.open_big(true); u.start(true, None); u.type_text(&"line\n".repeat(80)); rest(&mut u); assert_eq!(u.height, 900.0); u.cancel(); u.close_big(); rest(&mut u);
        u.p.set("height", "Full"); assert_eq!(rest(&mut u), 900.0);
        // without movement it is there at once
        u.motion = false; u.settle(); u.p.set("height", "Fit"); assert_eq!(look(&mut u), few); u.flip_setup(); look(&mut u); assert_eq!(look(&mut u), u.fit_cur.round());
    }
    #[test]
    fn pictures_of_the_app() {
        let mut u = ui(); u.set("picture", "Fajr"); assert_eq!(u.picture(), "Fajr");
        // each kind of style remembers its own
        u.set("look", "Night mosque"); assert!(u.picture() == "None" && !u.takes_picture());
        u.set("style picture", "Dome"); assert!(u.takes_picture()); u.set("look", "Emerald"); assert_eq!(u.picture(), "Dome");
        u.set("look", "Forest"); assert!(!u.takes_picture()); u.set("look", "Glass"); assert_eq!(u.picture(), "Fajr");
        // one's own is there for all, until another one is chosen
        u.set("look", "Emerald"); u.set("picture", "Own"); assert_eq!(u.picture(), "Own"); u.set("look", "Glass"); assert_eq!(u.picture(), "Own");
        u.set("look", "Emerald"); u.set("style picture", "Sea"); assert_eq!(u.picture(), "Sea");
        for n in ["Fajr", "Asr", "Isha", "Lake", "Dome", "Sunset", "Hills", "Aurora", "Istanbul", "Blue town", "Kasbah", "Moonlight", "Sea"] { let f = settings::file_of(n, "").unwrap(); assert!(crate::picture::read(&f, 40, 70).is_ok(), "{n}"); }
    }
    #[test]
    fn styles_and_pictures() {
        let mut u = ui(); let was = u.look();
        u.set("style", "Flat"); assert!(u.solid() && u.ground().0 == 0xFF121418 && u.lift([12, 13, 15]).0 == 0xFF1E2127 && u.rim().0 == 0xFF2A2E36 && u.lift([26, 29, 34]).0 == 0xFF2C313A);
        assert!(u.look() != was); u.set("back", "Forest"); assert_eq!(u.ground().0, 0xFF0E1E17); u.p.reset(1); u.p.set("look", "Glass"); assert!(u.look() == was && !u.solid());
        // a picture that cannot be read changes nothing
        u.set("picture", "Own"); assert!(!u.pic() && !u.solid()); u.pic_ok = true; assert!(u.pic() && u.solid() && u.look() != was);
        for k in ["dim", "soft"] { u.hits.push(Hit { at: r(90.0, 0.0, 120.0, 28.0), act: Act::Slide(k), tip: "" }); }
        let mut looks = vec![u.look()];
        for (k, x, v) in [("dim", 0.0, "20"), ("dim", 900.0, "85"), ("soft", 0.0, "0"), ("soft", 900.0, "20")] { u.slide(k, x); assert_eq!(u.p.get(k), v); let l = u.look(); assert!(!looks.contains(&l)); looks.push(l); }
    }

    #[test]
    fn hijri_calendar() {
        let mut u = ui(); u.set("hijri", "Normal"); u.set("calendar", "Hijri");
        let d = to_days(2026, 12, 27);
        u.pick(d); assert_eq!(u.month, (1448, 7)); assert_eq!(u.date(d), "18 Rajab");
        assert_eq!(u.span(), (to_days(2026, 12, 10), hijri_month(1448, 7).unwrap().1));
        let (from, weeks) = u.weeks(); assert!(weekday(from) == 0 && from <= to_days(2026, 12, 10) && from + weeks as i64 * 7 >= u.span().0 + u.span().1);
        // one day earlier: the same day is the 17th, and the month begins a day later
        u.set("hijri", "One day earlier"); assert_eq!(u.date(d), "17 Rajab"); assert_eq!(u.span().0, to_days(2026, 12, 11));
        for _ in 0..13 { u.leaf(-1); } assert_eq!(u.month, (1447, 6));
        for _ in 0..13 { u.leaf(-1); } assert_eq!(u.month, (1447, 1)); // the table begins here
        u.set("calendar", "Gregorian"); assert_eq!((u.month, u.date(d).as_str()), ((2026, 12), "27 December"));
        u.p.reset(CALENDAR); u.follow_settings(); assert_eq!((u.p.get("calendar"), u.p.get("both dates"), u.moon_off()), ("Gregorian", "yes", -1));
    }
    #[test]
    fn finds_settings() {
        let names = |s: &str| settings::found(s).into_iter().map(|i| settings::INDEX[i].0).collect::<Vec<_>>();
        assert_eq!(names("sound")[..1], ["Sound"]); assert!(names("sound").contains(&"Volume"));
        assert_eq!(names("الصوت")[0], "Sound"); assert_eq!(names("LANGUE")[0], "Prayer names"); assert!(names("langue").contains(&"Language"));
        assert_eq!(names("hijri date")[0], "Hijri date"); assert!(names("هجري").contains(&"Calendar type")); assert_eq!(names("week")[0], "Week starts on");
        assert!(names("météo").contains(&"Clock and weather")); assert_eq!(names("meteo"), names("météo")); assert!(names("qqq").is_empty() && names("  ").is_empty());
        // each one is really drawn on its page, and is brought into view with its line
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap();
        for (i, (name, page, near, _)) in settings::INDEX.iter().enumerate() {
            for whole in [true, false] {
                let mut u = ui(); u.setup = true; u.height = 500.0; u.autostart = whole; if i % 5 == 4 && !whole { u.set("look", "Forest"); } if whole { u.p.set("picture", "Fajr"); u.p.set("city", "Paris|FR|France|48.8534|2.3488|"); } else { u.p.set("style", if i % 2 == 0 { "Flat" } else { "Glass" }); u.p.set("glass on", "no"); u.set("top", "no"); }
                u.find = "x".into(); u.open_found(i); assert!(u.sub == *page && u.find.is_empty());
                for _ in 0..2 { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish(); }
                let a = u.mark_at[0].or(u.mark_at[1]).unwrap_or_else(|| panic!("{name}"));
                assert!(a.y >= HEAD && a.y < u.height - BAR - 20.0, "{name} {a:?}");
                assert!(!whole || u.mark_at[0].is_some(), "{name}"); assert!(near.is_empty() || settings::INDEX.iter().any(|e| e.0 == *near));
            }
        }
    }
    /// The first start: three pages, two lists that lead back to them, and then the panel.
    #[test]
    fn says_hello() {
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap();
        let mut u = ui(); u.hello = Some(0);
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); let _ = pen.finish(); u.hits.iter().map(|h| (h.act.clone(), h.at)).collect::<Vec<_>>() };
        for h in [600.0, 640.0, 808.0, 1100.0] { u.height = h; for n in 0..3 {
            u.hello = Some(n); let hits = look(&mut u);
            assert!(hits.iter().any(|h| h.0 == Act::Hello(n + 1)) && hits.iter().any(|h| h.0 == Act::Hello(3)) && !hits.iter().any(|h| matches!(h.0, Act::Setup | Act::Hide)));
            // nothing lies over something else, and nothing is outside
            for (i, a) in hits.iter().enumerate() { assert!(a.1.y >= 0.0 && a.1.y + a.1.h <= h, "{h} {n} {:?}", a.0); for b in &hits[i + 1..] { let o = a.1.both(&b.1); assert!(o.w <= 0.0 || o.h <= 0.0, "{h} {n} {:?} {:?}", a.0, b.0); } }
        } }
        u.hello_to(0); u.hello_to(welcome::PICK_TONGUE); assert!(u.setup && u.sub == LANGUAGE && u.greets().is_none() && u.way_back() == Act::Hello(0));
        assert!(!look(&mut u).iter().any(|h| matches!(h.0, Act::Pin | Act::Hide)));
        u.hello_to(0); assert!(u.greets() == Some(0) && !u.home_now()); u.hello_to(1); u.hello_to(welcome::PICK_CITY); assert!(u.sub == LOCATION && u.seek && u.way_back() == Act::Hello(1));
        u.go_page(COUNTRY); assert!(u.way_back() == Act::Page(LOCATION)); u.go_page(LOCATION); u.hello_to(1); assert!(!u.seek && u.greets() == Some(1));
        u.hello_to(2); u.hello_to(3); assert!(u.home_now() && u.hello.is_none() && u.sub == 0); u.setup = true; assert!(u.way_back() == Act::Setup);
    }
    /// Everything the program says has words in every language, and nothing leaves the panel.
    #[test]
    fn arabic() { speaks("Arabic") }
    #[test]
    fn all_other_languages() { std::thread::scope(|s| for l in &lang::LANGS[2..] { s.spawn(|| speaks(l.key)); }) }
    fn speaks(key: &'static str) {
        let gfx = Gfx::new().unwrap(); let s = Sheet::new(1, 1).unwrap();
        let mut u = ui(); u.set("names", if key == "Arabic" { "Arabic" } else { "English" }); u.set("language", key); assert!(lang::LANGS[lang::now()].key == key);
        u.p.todos.clear(); u.p.notes.clear(); u.autostart = true; u.height = 900.0;
        u.weather = Some(sample_weather());
        for h in [900.0, 600.0] { u.height = h; for n in 0..3 { u.hello = Some(n); for on in ["yes", "no"] { u.p.set("key on", on); let pen = gfx.start(&s, 1.0, true).unwrap(); u.draw(&pen); let _ = pen.finish(); for h in &u.hits { assert!(h.at.x >= 0.0 && h.at.x + h.at.w <= WIDTH, "{:?}", h.act); } } } } u.hello = None; u.height = 900.0; u.p.set("key on", "yes");
        let look = |u: &mut Ui| { let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); u.draw(&pen); for h in &u.hits { tr(h.tip); assert!(h.at.w <= 0.0 || h.at.x >= 0.0 && h.at.x + h.at.w <= WIDTH, "{h:?}", h = h.act); } let _ = pen.finish(); };
        look(&mut u); for b in [false, true] { u.big = Some(b); look(&mut u); } u.big = None;
        u.outside = true; look(&mut u); u.set("units", "Fahrenheit"); look(&mut u); u.set("units", "Celsius"); u.outside = false;
        u.p.set("marks", "no"); look(&mut u); u.p.set("marks", "yes");
        some_plans(&mut u); look(&mut u); u.big = Some(false); look(&mut u); u.big = None;
        for i in 0..7 { u.p.todos[0].repeat = i; u.p.todos[0].day = Some(now().0); u.p.todos[0].paused = i == 3; u.open_task(0); for k in 1..6 { u.plan_row = k; look(&mut u); } u.put(Put::Day(None)); look(&mut u); for e in [None, Some(0), Some(15)] { u.put(Put::Early(e)); look(&mut u); } u.plan.day = Some(now().0 - 1); look(&mut u); u.put(Put::Remove); look(&mut u); u.close_quick(); u.task_face(0, now().0 * 1440, 1.0); }
        for i in 0..7 { u.menu = Some((60.0, 640.0, false, i)); look(&mut u); } u.menu = None; u.p.todos.clear(); tr("Task reminder");
        u.p.keep_sound("C:\\صوت.mp3"); u.p.keep_picture("C:\\صورة.jpg", "0.5 0.5 1", None);
        u.p.todos.push(Todo { repeat: 1, ..Todo::new("رياضة".into(), false) }); let d = now().0; u.p.todos.push(Todo::new("طبيب".into(), true));
        for i in 0..2 { u.menu = Some((60.0, 640.0, false, i)); look(&mut u); } u.menu = None;
        u.big = Some(false); u.unfolded = true; look(&mut u); u.big = None; u.unfolded = false;
        u.tap(d); look(&mut u); look(&mut u); u.fold(); u.p.todos.clear();
        u.p.set("focus", "yes"); look(&mut u); u.quick = Some(true); look(&mut u); u.quick = None; u.p.set("backup at", "20000 60"); u.setup = true;
        for i in 0..=LANGUAGE { u.sub = i; for tab in 0..3 { u.tab = tab; look(&mut u); } }
        u.set("look", "Forest"); u.sub = 1; look(&mut u); u.p.reset(1);
        u.sub = 0; u.find = "a".into(); look(&mut u); u.find = "qqq".into(); look(&mut u); u.dialog = true; look(&mut u);
        for w in 0..100 { tr(sky(w, true).0); tr(sky(w, false).0); }
        for i in settings::INDEX { tr(i.0); }
        u.p.set("key on", "yes"); u.setup = true; u.dialog = false; u.find.clear(); u.sub = 5; u.hearing = true; look(&mut u); for s in ["Hold two, like Ctrl+Shift+K", "These keys write a letter"] { tr(s); }
        let missing = lang::MISSING.with_borrow(|m| m.clone()); assert!(missing.is_empty(), "{key} {missing:?}");
        // back to English everything is as before
        u.p.reset(5); u.follow_settings(); assert!(lang::now() == 0); assert_eq!(tr("Settings"), "Settings");
    }

    /// Draws the panel into picture files, to look at without opening it: SHOTS=folder cargo test -- --ignored
    #[test]
    #[ignore]
    fn pictures() {
        let gfx = Gfx::new().unwrap();
        for (k, code) in [0, 2, 3, 45, 61, 71, 95, 1, 2, 0, 0, 0, 0, 0].into_iter().enumerate() {
            let mut u = ui();
            u.weather = Some(Weather { now: 17.0, min: 9.0, max: 19.0, code, day: k < 7, city: "Casablanca", at: clock() - if k == 6 { 11000 } else { 0 }, more: None });
            if k == 3 { u.weather = None; u.offline = true; }
            u.p.todos.push(Todo::new("Send the file".into(), true));
            u.p.notes.push("Idea: a small app for sounds".into());
            match k {
                1 => { u.start(false, None); u.type_text("Pay the water bill"); }
                2 => { u.p.notes.clear(); for i in 0..7 { u.p.todos.push(Todo::new(format!("Task {i}"), false)); } }
                3 => { u.p.todos.clear(); u.p.notes.clear(); }
                4 => { u.p.todos.clear(); u.p.notes.clear(); u.start(false, None); u.step(30.0); }
                9 => { u.p.todos.clear(); u.p.notes.clear(); }
                5 => u.setup = true,
                10..=13 => { u.setup = true; u.sub = k - 9; if k == 10 { u.p.set("colour", "Custom"); u.p.set("hue", "265"); u.p.set("glass", "Own"); u.p.set("clear", "40"); } }
                6 => u.start(true, None),
                7 => { u.menu = Some((60.0, 640.0, false, 1)); u.chosen = Some((true, 0)); }
                8 => { u.ask = Some((false, 1)); u.remove(true, 0); u.step(60.0); u.ask = Some((false, 1)); u.over = Some(Act::Pin); u.tipped = true; u.mouse = (320.0, 0.0); }
                _ => {}
            }
            if matches!(k, 1 | 6) { u.settle(); }
            for _ in 0..3 {
                { let s = Sheet::new(1, 1).unwrap(); let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); let _ = pen.finish(); }
                u.height = if u.setup { u.tall } else { u.needs() }.min(790.0) - if k == 9 { 26.0 } else { 0.0 };
                if k == 8 { u.mouse.1 = u.height - 20.0; }
                let mut s = Sheet::new((WIDTH * 1.25) as i32, (u.height * 1.25) as i32).unwrap();
                let pen = gfx.start(&s, 1.25, true).unwrap();
                if k == 0 { u.mouse = (100.0, u.height - BAR - 60.0); u.aim(); u.step(500.0); }
                u.backdrop(&pen, None); u.draw(&pen);
                pen.finish().unwrap();
                let (w, h) = (s.w, s.h);
                let mut o = b"BM".to_vec();
                for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
                o.extend_from_slice(s.pixels());
                std::fs::write(format!("{}/shot{k}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
            }
        }
    }
    /// The panel on pictures, and as high as what is in it: SHOTS=folder
    #[test]
    #[ignore]
    fn pages_on_pictures() {
        let gfx = Gfx::new().unwrap();
        let z = 1.25;
        for (name, pic, style, set, fit) in [("top1", "Kasbah", "=Night mosque", false, false), ("top2-ar", "Sea", "=Night mosque", false, false), ("top3-round", "Istanbul", "=Night mosque", false, false), ("top4", "Blue town", "=Forest", false, false), ("top5-round", "Dome", "=Emerald", false, false), ("top6", "Sea", "=Emerald", false, false), ("top7", "Dome", "=Night mosque", false, true), ("night", "None", "Night", false, false), ("night-round", "None", "Night", false, false), ("night-set", "None", "Night", true, false), ("night-calm", "None", "Night", false, false), ("calm1", "Blue town", "Glass", false, false), ("calm2", "Kasbah", "Glass", false, false), ("calm3", "Sea", "Glass", false, false), ("calm-round1", "Blue town", "Glass", false, false), ("calm-round2", "None", "Flat", false, false), ("calm-round3", "Isha", "Glass", false, true), ("n1", "Aurora", "Glass", false, false), ("n2", "Istanbul", "Glass", false, false), ("n3", "Blue town", "Glass", false, false), ("n4", "Kasbah", "Glass", false, false), ("n5", "Moonlight", "Glass", false, false), ("n6", "Sea", "Glass", false, false), ("fajr", "Fajr", "Glass", false, false), ("asr", "Asr", "Glass", false, true), ("isha", "Isha", "Glass", true, false), ("isha-flat", "Isha", "Flat", false, false), ("fit", "None", "Glass", false, true), ("fit-ar", "Asr", "Glass", true, true)] {
            lang::set("English");
            let mut u = ui(); u.p.set("height", if fit { "Fit" } else { "Full" }); u.p.set("picture", pic); u.p.set("style", style); u.full = 808.0; u.glass_height = 808.0;
            u.weather = Some(sample_weather());
            if name.ends_with("ar") { u.set("language", "Arabic"); }
            if style == "Night" { u.p.set("style", "Glass"); u.set("look", "Night mosque"); }
            if let Some(k) = style.strip_prefix('=') { u.p.set("style", "Glass"); u.set("look", k); u.set("style picture", pic); }
            if name.contains("calm") { u.p.set("focus", "yes"); }
            if name.contains("round") { u.p.set("face", "Round"); }
            if set { u.setup = true; if style != "Night" { u.sub = 1; u.scroll[1] = 400.0; } }
            u.settle();
            let mut p = crate::picture::Picture::new(String::new(), (WIDTH * z) as i32, (808.0 * z) as i32);
            u.pic_ok = pic != "None" && p.ready(u.softness() * z, || settings::file_of(pic, ""));
            { let s = Sheet::new(1, 1).unwrap(); for _ in 0..2 { let pen = gfx.start(&s, z, true).unwrap(); u.measure(&pen); u.fit_off = 0.0; u.height = u.high(808.0, z); u.draw(&pen); let _ = pen.finish(); } }
            let mut s = Sheet::new((WIDTH * z) as i32, (808.0 * z) as i32).unwrap();
            let pen = gfx.start(&s, z, true).unwrap(); u.backdrop(&pen, p.sheet.as_mut()); u.draw(&pen); pen.finish().unwrap();
            let (w, h) = (s.w, s.h);
            let mut o = b"BM".to_vec();
            for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
            o.extend_from_slice(s.pixels());
            std::fs::write(format!("{}/page-pic-{name}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
        }
        lang::set("English");
    }
    /// One's own picture: the buttons, and choosing its part. SHOTS=folder
    #[test]
    #[ignore]
    fn pages_of_ones_own() {
        let (gfx, z) = (Gfx::new().unwrap(), 1.25);
        let own = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/03-asr.jpg");
        for (name, arabic, fit, crop, held, part) in [("set", false, false, false, false, "0.62 0.5 1"), ("set-ar", true, false, false, false, "0.62 0.5 1"), ("part", false, false, true, false, "0.62 0.5 1.4"), ("part-ar", true, false, true, false, "0.62 0.5 1.4"), ("held", false, false, true, true, "0.62 0.5 1"), ("part-fit", false, true, true, false, "0.62 0.5 1")] {
            let mut u = ui(); u.p.set("height", if fit { "Fit" } else { "Full" }); u.p.set("picture", "Own"); u.p.keep_picture(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/01-fajr.jpg"), "0.5 0.5 1", None); u.p.keep_picture(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/05-isha.jpg"), "0.5 0.5 1", None); u.p.keep_picture(own, part, None); if fit { u.p.set("show calendar", "no"); }
            u.set("language", if arabic { "Arabic" } else { "English" });
            u.full = 808.0; u.glass_height = 808.0; u.setup = true; u.sub = 1; u.scroll[1] = 520.0; u.motion = false; u.settle();
            let (w, h) = ((WIDTH * z) as i32, (808.0 * z) as i32);
            // the lists are measured on the panel first
            { let s = Sheet::new(1, 1).unwrap(); for set in [false, true, true] { u.setup = set; let pen = gfx.start(&s, z, true).unwrap(); u.measure(&pen); u.fit_off = 0.0; u.height = u.high(808.0, z); u.draw(&pen); let _ = pen.finish(); } }
            let mut p = crate::picture::Picture::new(String::new(), w, h); p.at = crop::part(part);
            if crop { let mut c = Crop::new(&std::fs::read(own).unwrap(), p.at, (w as usize, h as usize)).unwrap(); if held { c.grab = Some(((0.0, 0.0), c.at)); } p.sheet = c.sheet(w, h); u.crop = Some(c); u.settle(); u.height = u.high(808.0, z); u.pic_ok = true; }
            else { u.pic_ok = p.ready(u.softness() * z, || settings::file_of("Own", own)); }
            let mut s = Sheet::new(w, h).unwrap();
            let pen = gfx.start(&s, z, true).unwrap(); u.backdrop(&pen, p.sheet.as_mut()); u.draw(&pen); pen.finish().unwrap();
            if crop && !held {
                assert!(["reset", "cancel", "done", "drag"].iter().all(|k| u.hits.iter().any(|h| h.act == Act::Part(k))));
                // the mouse takes the picture, and it follows to the same side in both languages
                let was = u.crop.as_ref().unwrap().at; u.mouse = (100.0, 400.0); assert_eq!(u.hit(100.0, 400.0).unwrap().act, Act::Part("drag"));
                u.crop_take(); u.mouse.0 += if arabic { -40.0 } else { 40.0 }; u.crop_pull(); u.crop_drop();
                let now = u.crop.as_ref().unwrap().at; assert!(now.0 < was.0 && now.2 == was.2, "{was:?} {now:?}");
                u.slide("zoom", 900.0); assert_eq!(u.crop.as_ref().unwrap().at.2, crop::NEAREST); u.crop_to(|_| crop::WHOLE); assert_eq!(u.crop.as_ref().unwrap().at.2, 1.0);
            } else if !crop { assert!(["open", "change", "remove"].iter().all(|k| u.hits.iter().any(|h| h.act == Act::Part(k)))); }
            let mut o = b"BM".to_vec();
            for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
            o.extend_from_slice(s.pixels());
            std::fs::write(format!("{}/page-own-{name}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
        }
        lang::set("English");
    }
    /// A new user begins with Night mosque, and so does who puts everything back; older settings keep their look.
    #[test]
    fn begins_with_night_mosque() {
        let mut u = Ui::new(Prefs::default());
        assert!(u.choice("look") == "Night mosque" && u.styled() && u.banner() && !u.own_look());
        u.set("look", "Forest"); u.p.reset(0); assert_eq!(u.choice("look"), "Night mosque");
        for (t, look) in [("", "Night mosque"), ("colour=Green\nversion=2\n", "Glass"), ("look=Glass\n", "Glass"), ("look=Emerald\n", "Emerald"), ("\u{feff}look=Forest\n", "Forest")] { assert_eq!(Prefs::parse(t).get("look"), look, "{t:?}"); }
        let mut p = Prefs::default(); p.set("look", "Glass"); assert_eq!(Prefs::parse(&p.text()).get("look"), "Glass");
    }
    /// Putting on a style and taking it off again.
    #[test]
    fn looks() {
        let mut u = ui(); let was = u.look(); assert!(u.choice("look") == "Glass" && !u.styled());
        u.set("theme", "Ocean"); assert_eq!(u.choice("look"), "Glass");
        for s in STYLES { u.set("look", s.name); assert!(u.choice("look") == s.name && u.styled() && u.solid() && u.accent().0 == s.accent && u.look() != was && u.top_height() == 142.0); }
        // the glass is as it was before
        u.set("look", "Glass"); assert!(u.choice("theme") == "Ocean" && u.top_height() == 132.0);
        // one's own colours come back after another style was tried, and never touch the glass
        u.set("look", "Forest"); u.set("look colour", "Green"); assert_eq!(u.choice("look"), "Own");
        u.set("look", "Night mosque"); assert_eq!(u.choice("look"), "Night mosque"); u.set("look", "Glass"); assert_eq!(u.choice("theme"), "Ocean");
        u.set("look", "Own"); assert!(u.p.get("look") == "Forest" && u.p.get("look colour") == "Green" && u.p.get("back") == "Ocean"); u.set("look", "Own"); assert_eq!(u.p.get("look"), "Forest");
        u.set("look", "Glass"); u.set("cards", "Gold"); assert_eq!(u.choice("look"), "Own"); u.set("look", "Glass"); assert!(u.choice("look") == "Glass" && u.choice("theme") == "Midnight");
        u.set("look", "Own"); assert!(u.p.get("cards") == "Gold" && u.p.get("back") == "Ocean" && !u.styled());
        // the first time there is nothing to bring back: it begins with the colour of the style
        u.p.reset(1); u.set("look", "Forest"); u.set("look", "Own"); assert!(u.p.get("look colour") == "Custom" && u.p.get("look hue") == "141" && u.choice("look") == "Own");
        u.p.reset(1); u.set("look", "Own"); assert!(u.p.get("look") == "Night mosque" && u.p.get("look colour") == "Custom" && u.p.get("look hue") == "210");
        u.p.reset(1); u.p.set("look", "Glass"); u.set("look", "Own"); assert_eq!(u.p.get("colour"), "Custom");
        // broken lines do no harm
        u.p.reset(1); u.p.set("look own", "a;b"); u.set("look", "Own"); u.p.set("look", "xyz"); assert!(!u.styled());
        // the clock at another place keeps its picture in its section; both clocks
        u.p.reset(1); u.set("look", "Forest"); u.set("face", "yes"); assert!(u.is_on("face") && u.p.get("face") == "Round"); u.set("face", "no"); assert!(!u.dial_on());
        assert!(u.banner()); u.p.set("order", "prayers clock calendar notes"); assert!(!u.banner() && u.top_height() == 132.0); u.p.reset(2); u.set("look pic", "no"); assert!(!u.banner());
    }
    /// The words can be read in every style, with every main colour.
    #[test]
    fn words_stand_out() {
        let bright = |c: u32| [(16, 0.2126), (8, 0.7152), (0, 0.0722)].into_iter().map(|(s, k)| { let v = ((c >> s) & 255) as f32 / 255.0; k * if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }).sum::<f32>();
        let far = |a: C, b: C| { let (a, b) = (bright(a.0) + 0.05, bright(b.0) + 0.05); if a > b { a / b } else { b / a } };
        let mut u = ui();
        for s in STYLES {
            u.set("look", s.name); u.wear();
            for ground in [s.back, s.card, s.over] { let g = C(ground); assert!(far(letter(), g) > 7.0 && far(u.soft(), g) > 4.5, "{} {:.1}", s.name, far(u.soft(), g)); }
            let tries = ["Style"].into_iter().chain(TONES.iter().map(|t| t.0)).map(|t| ("look colour", t.to_string())).chain((0..12).map(|h| ("look hue", (h * 30).to_string())));
            for (k, v) in tries {
                if k == "look hue" { u.p.set("look colour", "Custom"); } u.p.set(k, &v);
                assert!(far(DARK, u.accent()) > 4.5, "{} {v} button {:.1}", s.name, far(DARK, u.accent()));
                assert!(far(u.tone(), C(s.card)) > 4.4, "{} {v} word {:.1}", s.name, far(u.tone(), C(s.card)));
            }
            for k in KINDS { assert!(far(tinted(k.1), C(s.over)) > 4.0, "{} {:.1}", s.name, far(tinted(k.1), C(s.over))); }
        }
    }
    /// Tasks of every kind.
    fn some_plans(u: &mut Ui) {
        let d = now().0;
        let task = |s: &str, repeat, day, time, early| Todo { repeat, day, time, early, ..Todo::new(s.into(), false) };
        u.p.todos = vec![task("Gym", 1, Some(d), Some(1080), Some(10)), Todo { days: 1, ..task("Weekly review", 2, Some(d), None, None) }, task("Call mom", 0, Some(d), Some(1170), Some(0)), task("Pay the internet", 4, Some(d - 2), None, None), task("Buy groceries", 0, None, None, None), Todo { paused: true, ..task("Swim", 3, Some(d), None, None) }, Todo { done: true, last: d, ..task("Read Quran", 1, Some(d), Some(1260), None) }];
    }
    /// The message of a task in every style: SHOTS=folder
    #[test]
    #[ignore]
    fn task_messages() {
        for (n, s) in ["Glass"].into_iter().chain(STYLES.iter().map(|s| s.name)).enumerate() { for arabic in [false, true] {
            let mut u = ui(); u.set("look", s); if arabic { u.set("language", "Arabic"); } some_plans(&mut u);
            for (new, look) in [("task", u.task_face(0, now().0 * 1440 + 1080, 1.5)), ("newmsg", u.news_face("1.1.0", 1.5)), ("small", { u.p.set("task message", "Small"); u.task_face(0, now().0 * 1440 + 1080, 1.5) }), ("toast", u.done_face(1.5))] {
            let mut s = crate::remind::preview(&look, 0, true, if new != "small" { "" } else if arabic { "بعد 10 د" } else { "in 10 min" }).unwrap();
            let (w, h) = (s.w, s.h);
            let mut o = b"BM".to_vec();
            for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
            o.extend_from_slice(s.pixels());
            std::fs::write(format!("{}/{}{n}{}.bmp", std::env::var("SHOTS").unwrap(), new, arabic as u8), o).unwrap();
            }
        } }
        lang::set("English");
    }
    /// Every style on every kind of page: SHOTS=folder
    #[test]
    #[ignore]
    fn pages_of_styles() {
        let (gfx, z) = (Gfx::new().unwrap(), 1.25);
        let day = now().0 + 4;
        for (n, s) in ["Glass"].into_iter().chain(STYLES.iter().map(|s| s.name)).enumerate() {
            for (name, f) in [("home", (|_| {}) as fn(&mut Ui)), ("round", |u| { u.set("face", "yes"); }), ("ar", |u| { u.set("language", "Arabic"); u.set("names", "Arabic"); }), ("ar-round", |u| { u.set("language", "Arabic"); u.set("names", "Arabic"); u.set("face", "yes"); }), ("set", |u| { u.setup = true; u.sub = 1; }), ("ar-set", |u| { u.set("language", "Arabic"); u.setup = true; u.sub = 1; u.set("look", "Own"); }), ("menu", |u| u.setup = true), ("alerts", |u| { u.setup = true; u.sub = 4; }), ("keys", |u| { u.setup = true; u.sub = 5; }), ("hear", |u| { u.setup = true; u.sub = 5; u.hearing = true; }), ("nokey", |u| { u.set("language", "Arabic"); u.setup = true; u.sub = 5; u.set("key on", "no"); }), ("empty", |u| { u.p.todos.clear(); u.p.notes.clear(); }),
                ("calm", |u| { u.p.set("focus", "yes"); }), ("ar-calm", |u| { u.set("language", "Arabic"); u.set("names", "Arabic"); u.p.set("focus", "yes"); }),
                ("looks", |u| { u.setup = true; u.sub = 1; }), ("quick", |u| { u.open_quick(false); u.type_text("Buy bread"); }), ("ar-quick", |u| { u.set("language", "Arabic"); u.open_quick(true); }),
                ("plan", |u| { u.open_quick(false); u.type_text("Gym"); for p in [Put::Day(Some(now().0 + 1)), Put::Kind(2), Put::On(4), Put::Early(Some(10)), Put::Fold(3)] { u.put(p); } }), ("plan-day", |u| { some_plans(u); u.open_task(0); u.put(Put::Fold(1)); }), ("plan-time", |u| { some_plans(u); u.open_task(0); u.put(Put::Fold(4)); }), ("plan-clock", |u| { some_plans(u); u.open_task(0); u.put(Put::Fold(2)); }), ("plan-sound", |u| { some_plans(u); u.p.keep_sound("C:\\a\\My adhan.mp3"); u.open_task(0); u.put(Put::Fold(5)); }), ("plan-new", |u| { u.open_quick(false); u.type_text("Buy bread"); }),
                ("ar-plan", |u| { u.set("language", "Arabic"); some_plans(u); u.open_task(1); u.put(Put::Fold(3)); }), ("ar-plan-day", |u| { u.set("language", "Arabic"); some_plans(u); u.open_task(1); u.put(Put::Fold(1)); }),
                ("plans", some_plans), ("plans-big", |u| { some_plans(u); u.big = Some(false); u.unfolded = true; }), ("ar-plans-big", |u| { u.set("language", "Arabic"); some_plans(u); u.big = Some(false); u.unfolded = true; }), ("layout", |u| { u.setup = true; u.sub = 2; }), ("next", |u| u.tomorrow = true), ("asked", |u| u.asked = Some((u.next_prayer(now().0, now().1).0 + 4) % 5)), ("ar-asked", |u| { u.set("language", "Arabic"); u.set("names", "Arabic"); u.asked = Some((u.next_prayer(now().0, now().1).0 + 4) % 5); }),
                ("ar-keys", |u| { u.set("language", "Arabic"); u.setup = true; u.sub = 5; }), ("ar-alerts", |u| { u.set("language", "Arabic"); u.set("names", "Arabic"); u.setup = true; u.sub = 4; }),
                ("tasks", |u| { u.big = Some(false); u.start(false, None); u.type_text("Buy"); }), ("write", |u| { u.big = Some(true); u.start(true, None); u.type_text("A new idea"); }), ("dialog", |u| { u.setup = true; u.dialog = true; }), ("slip", |u| { let d = now().0 + 4; u.holidays.insert(d, vec![Holiday { name: "Independence Manifesto Day".into(), kind: Kind::Official, moves: false }, Holiday { name: "Eid".into(), kind: Kind::Religious, moves: true }]); u.pick(d); u.tap(d); }),
                ("plain", |u| { u.set("look pic", "no"); u.set("corners", "Square"); u.p.todos.clear(); u.p.notes.clear(); }), ("order", |u| { u.p.set("order", "prayers clock calendar notes"); u.menu = Some((60.0, 640.0, false, 1)); }),
                ("friday", |u| { dates::SHIFT.set(Some((friday_of(), 35_700))); u.today(); }),
                ("outside", |u| u.outside = true), ("ar-outside", |u| { u.set("language", "Arabic"); u.outside = true; }), ("times", |u| { u.setup = true; u.sub = 3; }), ("marks", |u| mark_some(u, 0)), ("marks-old", |u| { u.p.set("marks", "no"); mark_some(u, 0); }), ("marks-white", |u| mark_some(u, 1)), ("marks-eid", |u| mark_some(u, 2)), ("ar-marks", |u| { u.set("language", "Arabic"); mark_some(u, 1); }), ("marks-page", |u| { u.setup = true; u.sub = CALENDAR; }), ("ar-marks-page", |u| { u.set("language", "Arabic"); u.setup = true; u.sub = CALENDAR; }), ("alerts", |u| { u.setup = true; u.sub = 4; }), ("own", |u| { u.p.set("picture", "Own"); u.pic_ok = true; }), ("big-tasks", |u| { plan_some(u); u.big = Some(false); }), ("big-done", |u| { plan_some(u); u.big = Some(false); u.unfolded = true; }), ("ar-big-done", |u| { u.set("language", "Arabic"); plan_some(u); u.big = Some(false); u.unfolded = true; }), ("big-notes", |u| u.big = Some(true)), ("round-green", |u| u.p.set("face", "Round")), ("ar-round-green", |u| { u.set("language", "Arabic"); u.p.set("face", "Round"); })] {
                lang::set("English"); dates::SHIFT.set(None);
                let mut u = ui(); u.motion = false; u.p.set("names", "English"); u.set("look", s);
                u.weather = Some(sample_weather());
                u.p.todos.push(Todo::new("Send the file".into(), true));
                f(&mut u); u.settle(); let _ = day; if name.contains("marks") && !u.setup { u.label_on = true; } if name == "slip" { let d = u.picked; u.tap(d); } if name.ends_with("day") && name != "friday" { let d = now().0; u.tap(d); }
                let whole = u.setup && u.sub > 0;
                for _ in 0..2 { let s = Sheet::new(1, 1).unwrap(); let pen = gfx.start(&s, z, true).unwrap(); u.measure(&pen); u.height = if whole { u.tall } else { 808.0 }; u.draw(&pen); let _ = pen.finish(); }
                let mut s = Sheet::new((WIDTH * z) as i32, (u.height * z) as i32).unwrap();
                let pen = gfx.start(&s, z, true).unwrap(); u.backdrop(&pen, None); u.draw(&pen); pen.finish().unwrap();
                for float in u.floats() { let a = flip(&float.1, WIDTH); s.frost(r(a.x * z, a.y * z, a.w * z, a.h * z), float.2 * z, float.3); let pen = gfx.start(&s, z, false).unwrap(); u.draw_float(&pen, float); pen.finish().unwrap(); }
                let (w, h) = (s.w, s.h);
                let mut o = b"BM".to_vec();
                for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
                o.extend_from_slice(s.pixels());
                std::fs::write(format!("{}/look{n}-{name}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
            }
        }
        lang::set("English");
    }
    /// Every new page, whole: SHOTS=folder
    #[test]
    #[ignore]
    fn pages() {
        let gfx = Gfx::new().unwrap();
        let shot = |name: &str, whole: bool, f: &dyn Fn(&mut Ui)| {
            let mut u = ui();
            u.weather = Some(sample_weather());
            u.p.set("names", "English"); u.p.set("sound", "Glow");
            u.p.todos.extend(["Send the file", "Pay the water bill"].map(|t| Todo::new(t.into(), true)));
            u.p.todos.insert(1, Todo::new("Call the school about the papers and ask when the office is open next week".into(), false));
            u.p.notes.push("Shopping\nmilk, bread, eggs\nand coffee for the office".into());
            f(&mut u); u.settle();
            for _ in 0..3 {
                { let s = Sheet::new(1, 1).unwrap(); let pen = gfx.start(&s, 1.0, true).unwrap(); u.measure(&pen); let _ = pen.finish(); }
                u.height = if whole { u.tall } else { 808.0 - name.strip_prefix("tight").map_or(0.0, |n| n.parse::<f32>().unwrap()) };
                let mut s = Sheet::new(WIDTH as i32, u.height as i32).unwrap();
                let pen = gfx.start(&s, 1.0, true).unwrap();
                u.backdrop(&pen, None); u.draw(&pen); pen.finish().unwrap();
                let (w, h) = (s.w, s.h);
                let mut o = b"BM".to_vec();
                for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
                o.extend_from_slice(s.pixels());
                std::fs::write(format!("{}/page-{name}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
            }
        };
        // the first start: HELLO=1
        if std::env::var("HELLO").is_ok() {
            for (l, k) in [("en", "English"), ("ar", "Arabic"), ("fr", "French"), ("es", "Spanish"), ("tr", "Turkish"), ("ur", "Urdu"), ("ru", "Russian"), ("hi", "Hindi")] { for n in 0..3 { shot(&format!("w-{l}-{n}"), false, &|u| { u.p.set("height", "Full"); u.set("look", "Night mosque"); u.set("language", k); u.hello = Some(n); }); } }
            for n in 0..3 { shot(&format!("tight{}", 180 + n), false, &|u| { u.set("look", "Night mosque"); u.hello = Some(n); }); }
            for (l, s) in [("fo", "Forest"), ("gl", "Glass"), ("em", "Emerald")] { for n in 0..3 { shot(&format!("w-{l}-{n}"), false, &|u| { u.set("look", s); u.hello = Some(n); }); } }
            return;
        }
        // every language by itself: LANGS=1
        if std::env::var("LANGS").is_ok() {
            for l in &lang::LANGS[2..] {
                let own = |u: &mut Ui| { u.set("language", l.key); u.set("look", "Night mosque"); };
                let n = |s: &str| format!("l-{}-{s}", l.code);
                shot(&n("home"), false, &|u| own(u)); shot(&n("round"), false, &|u| { own(u); u.set("face", "yes"); });
                for i in [0, 1, 2, 3, 4, 5, CALENDAR, SOUND] { shot(&n(&format!("set{i}")), true, &|u| { own(u); u.setup = true; u.autostart = true; u.sub = i; }); }
                shot(&n("first"), false, &|u| { own(u); u.hello = Some(1); u.setup = true; u.sub = LOCATION; u.land = Some(["FR", "ES", "TR", "ID", "PK", "IN", "RU", "CN"][lang::LANGS.iter().position(|x| x.code == l.code).unwrap() - 2]); });
                shot(&n("task"), false, &|u| { own(u); some_plans(u); u.open_task(1); }); shot(&n("big"), false, &|u| { own(u); some_plans(u); u.big = Some(false); u.unfolded = true; });
                shot(&n("sky"), false, &|u| { own(u); u.outside = true; }); shot(&n("none"), false, &|u| { own(u); u.p.todos.clear(); u.p.notes.clear(); });
            }
            shot("l-list", true, &|u| { u.setup = true; u.sub = LANGUAGE; });
            lang::set("English"); return;
        }
        let new = |u: &mut Ui| { u.setup = true; u.autostart = true; u.update = crate::update::sample(); };
        shot("news", true, &|u| new(u)); shot("news-gear", false, &|u| { new(u); u.setup = false; }); shot("ar-news", true, &|u| { u.set("language", "Arabic"); new(u); u.updating = 1; });
        let emo = |u: &mut Ui| { u.setup = false; u.p.todos[0].text = "🛒 Buy bread".into(); u.p.todos[1].text = "Call the bank 📞".into(); u.p.notes = vec!["💪 Gym at 18:00".into(), "Ideas 💡🌙".into()]; };
        shot("emo-home", false, &|u| emo(u));
        shot("emo-task", false, &|u| { emo(u); u.open_quick(false); u.type_text("🏋️ Gym"); u.toggle_smiles(); });
        shot("emo-note", false, &|u| { emo(u); u.start(true, None); u.type_text("🌙 "); u.toggle_smiles(); });
        shot("emo-big", false, &|u| { emo(u); u.open_big(true); u.start(true, None); u.type_text("🌙 One\nTwo ❤️"); u.toggle_smiles(); });
        shot("ar-emo", false, &|u| { emo(u); u.set("language", "Arabic"); u.open_quick(false); u.type_text("🛒 شراء الخبز"); u.toggle_smiles(); });
        shot("emo-remind", true, &|u| { u.setup = true; u.sub = 4; u.scroll[1] = 9999.0; });
        for (n, l, p) in [("pics-night", "Night mosque", "Dome"), ("pics-emerald", "Emerald", "Istanbul"), ("pics-glass", "Glass", "Blue town"), ("pics-kasbah", "Night mosque", "Kasbah")] { shot(n, true, &|u| { u.set("look", l); u.set("style picture", p); u.setup = true; u.sub = 1; }); }
        for i in 0..=8 { shot(&format!("set{i}"), i != LOCATION, &|u| { u.setup = true; u.sub = i; u.autostart = true; if i == LOCATION { u.search(true); } if i == SOUND { u.playing = "Glow".into(); u.p.keep_sound("C:\\a\\My adhan.mp3"); u.p.keep_sound("C:\\a\\Birds in the morning with a long name.wav"); u.p.set("sound", "C:\\a\\My adhan.mp3"); } if i == 3 { u.p.set("adjust", "2 0 -5 0 0"); } }); }
        const PARIS: &str = "Paris|FR|France|48.8534|2.3488|Île-de-France";
        let paris = |u: &mut Ui| { u.setup = true; u.sub = LOCATION; u.search(true); u.type_text("pari"); u.sought(); u.seeking = Seeking::Done; u.places = [PARIS, "Paris|US|United States|33.6609|-95.5555|Texas", "Parika|GY|Guyana|6.8333|-58.4167|Essequibo Islands-West Demerara Region"].iter().map(|k| places::known(k).unwrap()).collect(); };
        shot("place-find", false, &|u| paris(u));
        shot("place-first", false, &|u| { u.setup = true; u.sub = LOCATION; u.hello = Some(1); u.land = Some("FR"); u.search(true); });
        shot("place-guess", false, &|u| { u.setup = true; u.sub = LOCATION; u.here = Here::Found(places::country("GB").unwrap().cities[0].key, true); });
        shot("place-lands", false, &|u| { u.setup = true; u.sub = COUNTRY; u.search(true); });
        shot("place-ps", false, &|u| { u.setup = true; u.sub = LOCATION; u.land = Some("PS"); });
        shot("place-pal", false, &|u| { u.setup = true; u.sub = COUNTRY; u.search(true); u.type_text("pa"); u.sought(); });
        shot("place-ma", false, &|u| { u.setup = true; u.sub = LOCATION; u.here = Here::Busy; });
        shot("place-3", true, &|u| { u.set("city", PARIS); u.setup = true; u.sub = 3; });
        shot("place-how", true, &|u| { u.set("city", PARIS); u.setup = true; u.sub = METHOD; });
        shot("place-long", false, &|u| { u.set("face", "Round"); u.set("look", "Night mosque"); u.set("city", "Sidi Mohamed Ben Ahmed El Kebir|DZ|Algeria|36.5|3.1|"); });
        shot("place-none", false, &|u| { u.set("face", "Round"); u.weather = None; u.offline = true; });
        shot("find", false, &|u| { u.setup = true; u.sub = LOCATION; u.search(true); u.type_text("ta"); u.sought(); });
        shot("custom", true, &|u| { u.setup = true; u.sub = 1; u.tab = 2; u.p.set("cards", "Custom"); u.p.set("back", "Plum"); u.sure = true; });
        shot("all", true, &|u| { u.setup = true; u.dialog = true; });
        shot("tasks", false, &|u| { u.big = Some(false); });
        shot("task-new", false, &|u| { u.big = Some(false); u.start(false, None); u.type_text("Buy"); });
        shot("notes", false, &|u| { u.big = Some(true); });
        shot("write", false, &|u| { u.big = Some(true); u.start(true, None); u.type_text("A new idea\nwith a second line"); });
        shot("none", false, &|u| { u.big = Some(true); u.find = "xyz".into(); });
        shot("home", false, &|_| {});
        shot("new", false, &|u| { u.set("sky", "yes"); });
        shot("new-round", false, &|u| { u.set("sky", "yes"); u.set("face", "Round"); });
        shot("round", false, &|u| { u.set("face", "Round"); u.set("clock", "12 hours"); });
        shot("round-only", false, &|u| { u.set("face", "Round"); u.set("top", "Clock"); u.set("both dates", "no"); });
        shot("round-moon", false, &|u| { u.set("face", "Round"); u.set("calendar", "Hijri"); u.weather = None; });
        shot("sky-weather", false, &|u| { u.set("sky", "yes"); u.set("top", "Weather"); });
        // empty lists on lower screens
        for n in [0, 34, 38, 42, 46, 50] { shot(&format!("tight{n}"), false, &|u| { u.p.todos.clear(); u.p.notes.clear(); }); }
        for t in THEMES { shot(&format!("theme-{}", t.0), false, &|u| u.set("theme", t.0)); }
        shot("focus", false, &|u| { u.p.set("focus", "yes"); });
        shot("focus-round", false, &|u| { u.set("look", "Night mosque"); u.set("face", "Round"); u.p.set("focus", "yes"); });
        shot("search", false, &|u| { u.setup = true; u.search(true); u.type_text("son"); u.sought(); });
        shot("nothing", false, &|u| { u.setup = true; u.search(true); u.type_text("qqq"); u.sought(); });
        shot("hijri", false, &|u| { u.set("calendar", "Hijri"); });
        shot("one-date", false, &|u| { u.set("both dates", "no"); });
        let rtl = |u: &mut Ui| { u.set("names", "Arabic"); u.set("language", "Arabic"); };
        for i in 0..=8 { shot(&format!("ar{i}"), i != LOCATION, &|u| { rtl(u); u.setup = true; u.sub = i; u.autostart = true; if i == LOCATION { u.search(true); u.type_text("ال"); u.sought(); } }); }
        shot("ar-home", false, &rtl);
        shot("ar-new", false, &|u| { rtl(u); u.set("sky", "yes"); u.set("face", "Round"); });
        shot("ar-hijri", false, &|u| { rtl(u); u.set("calendar", "Hijri"); });
        shot("ar-search", false, &|u| { rtl(u); u.setup = true; u.search(true); u.type_text("صوت"); u.sought(); });
        shot("ar-tasks", false, &|u| { rtl(u); u.p.todos.insert(0, Todo::new("شراء الحليب والخبز".into(), false)); u.big = Some(false); u.start(false, None); u.type_text("مهمة"); });
        shot("ar-notes", false, &|u| { rtl(u); u.p.notes.push("فكرة: تطبيق صغير".into()); u.big = Some(true); u.start(true, None); u.type_text("سطر أول\nand English words\nسطر ثالث"); });
        shot("ar-first", false, &|u| { rtl(u); u.setup = true; u.sub = LOCATION; u.hello = Some(1); u.land = Some("SA"); });
        shot("ar-lands", false, &|u| { rtl(u); u.setup = true; u.sub = COUNTRY; });
        shot("ar-place", false, &|u| { rtl(u); paris(u); });
        shot("ar-how", true, &|u| { rtl(u); u.set("city", PARIS); u.setup = true; u.sub = METHOD; });
        shot("ar-focus", false, &|u| { rtl(u); u.p.set("focus", "yes"); });
        shot("ar-dialog", true, &|u| { rtl(u); u.setup = true; u.dialog = true; });
        lang::set("English");
        for (name, f) in [("flat", (|u| u.set("style", "Flat")) as fn(&mut Ui)), ("flat-plum", |u| { u.set("style", "Flat"); u.set("theme", "Plum"); }), ("flat-set", |u| { u.set("style", "Flat"); u.setup = true; u.sub = 1; }), ("flat-slip", |u| { u.set("style", "Flat"); u.setup = true; u.dialog = true; }), ("flat-write", |u| { u.set("style", "Flat"); u.big = Some(true); u.start(true, None); u.type_text("An idea"); })] { shot(name, false, &f); }
        shot("order", false, &|u| { u.p.set("order", "notes calendar prayers clock"); });
    }
}
