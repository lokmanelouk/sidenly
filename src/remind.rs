//! The prayer reminder: when it must come, and the small glass message with the sky of that prayer.
//! The sky is painted here, once for each message, or taken from one of the five pictures in the program. Nothing runs while no message is shown.
use crate::{gfx::{self, *}, icons, lang::{self, ar, t, t as t_}, ui::{PRAYER, SKY}};
use std::time::Instant;
use windows::{core::PCWSTR, Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*}};

pub const W: f32 = 384.0;
pub const H: f32 = 146.0;
/// The height of a small message.
const LOW: f32 = 52.0;
/// The room for the shadow around the message.
const ROOM: f32 = 84.0;
/// How far it slides, and how long it takes to come and to go, in milliseconds.
const FAR: f32 = 30.0;
const COME: f32 = 460.0;
const GO: f32 = 200.0;

/// One prayer: its time in seconds, counted like `dates::now`, and which of the five it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Call { pub at: i64, pub k: usize }

/// What the settings ask for: minutes before (0 for none), a message when it starts, and for which prayers.
#[derive(Clone, Copy)]
pub struct Wish { pub early: i64, pub start: bool, pub who: [bool; 5], /// Minutes for one more message before the Friday prayer, 0 for none.
    pub friday: i64 }

/// Which of the messages of a prayer it is at this moment: the extra one of Friday (0), the one before (1) or the one at the start (2).
pub fn phase(c: &Call, now: i64, wish: &Wish) -> u8 { if now >= c.at { 2 } else if c.at - now > wish.early * 60 { 0 } else { 1 } }

/// What has to be shown now, and when to look again. `last` is the moment of the last look, so nothing comes twice.
/// After sleep only what still matters is shown: a prayer that has not begun yet, or that began a few minutes ago.
pub fn due(last: i64, now: i64, wish: Wish, again: Option<(i64, Call)>, times: impl Fn(i64) -> [i64; 5]) -> (Option<Call>, i64) {
    let day = now.div_euclid(86400);
    let mut all: Vec<(i64, i64, Call)> = vec![];
    for d in day - 1..=day + 1 {
        for (k, t) in times(d).into_iter().enumerate() {
            let c = Call { at: d * 86400 + t * 60, k };
            // the extra one of Friday was asked for by itself; it ends where the usual one begins
            if k == 1 && wish.friday > wish.early && crate::dates::weekday(d) == 4 { all.push((c.at - wish.friday * 60, c.at - wish.early * 60 - 1, c)); }
            if !wish.who[k] { continue; }
            if wish.early > 0 { all.push((c.at - wish.early * 60, c.at - 1, c)); }
            if wish.start { all.push((c.at, c.at + 300, c)); }
        }
    }
    if let Some((at, c)) = again { all.push((at, at + 600, c)); }
    let show = all.iter().filter(|e| e.0 > last && e.0 <= now && now <= e.1).max_by_key(|e| e.0).map(|e| e.2);
    let next = all.iter().map(|e| e.0).filter(|t| *t > now).min().unwrap_or(now + 3600);
    (show, next)
}

/// The words under the name.
pub fn words(at: i64, now: i64) -> String {
    let left = (at - now + 59).div_euclid(60);
    if at > now { return if ar() { format!("بعد {}", lang::minutes(left)) } else { lang::say("In {}", &[&lang::minutes(left)]) }; }
    let ago = (now - at) / 60;
    if ar() { return if ago < 5 { "حان وقت الصلاة".into() } else { format!("بدأت قبل {}", lang::minutes(ago)) }; }
    if ago < 5 { t("It is time").into() } else { lang::say("Started {} min ago", &[&ago.to_string()]) }
}

/// The same for a small message: it stands after the name.
fn brief(at: i64, now: i64) -> String {
    if at > now { return if ar() { words(at, now) } else { words(at, now).to_lowercase() }; }
    let ago = (now - at) / 60;
    if ago < 1 { return if ar() { "الآن" } else { t("now") }.into(); }
    if ar() { format!("قبل {}", lang::minutes(ago)) } else { lang::say("{} ago", &[&lang::minutes(ago)]) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press { Again, Times, Close }
const BUTTONS: [Press; 3] = [Press::Again, Press::Times, Press::Close];

type Rgb = [f32; 3];
const fn rgb(c: u32) -> Rgb { [(c & 255) as f32, ((c >> 8) & 255) as f32, ((c >> 16) & 255) as f32] }
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }

/// The sky of a prayer: three shades from top to bottom, and the light of the sun. The light stands where the sun stands at that hour.
/// All places and sizes are parts of the message's width and height.
struct Sky { from: [u32; 3], half: f32, size: (f32, f32), at: (f32, f32), near: (u32, f32), far: (u32, f32, f32), end: f32, edge: (f32, f32), stars: bool }
const SKIES: [Sky; 5] = [
    Sky { from: [0x0C1130, 0x1D2558, 0x3A3A78], half: 0.58, size: (0.70, 0.95), at: (0.84, 1.22), near: (0xFFB09E, 0.62), far: (0xC482BE, 0.30, 0.42), end: 0.74, edge: (0.84, 1.28), stars: true },
    Sky { from: [0x2F6296, 0x234C78, 0x1B3A5E], half: 0.55, size: (0.62, 1.20), at: (0.72, -0.28), near: (0xFFE8AA, 0.70), far: (0xA0C4EC, 0.30, 0.46), end: 0.78, edge: (0.70, -0.30), stars: false },
    Sky { from: [0x2A3E5E, 0x3A3E58, 0x4A3A44], half: 0.55, size: (0.52, 1.10), at: (0.94, 0.42), near: (0xFFBA68, 0.72), far: (0xE28A54, 0.32, 0.46), end: 0.80, edge: (0.92, 0.40), stars: false },
    Sky { from: [0x1A1C44, 0x43295E, 0x7A3558], half: 0.52, size: (0.60, 1.00), at: (0.82, 1.12), near: (0xFF9668, 0.85), far: (0xE85C78, 0.42, 0.44), end: 0.78, edge: (0.82, 1.12), stars: false },
    Sky { from: [0x0B0E26, 0x14163A, 0x1C1B46], half: 0.60, size: (0.56, 1.10), at: (0.82, -0.24), near: (0xB2A0FF, 0.42), far: (0x6E60BE, 0.18, 0.48), end: 0.80, edge: (0.80, -0.20), stars: true },
];
const STARS: [(f32, f32, f32, f32); 9] = [(196.0, 22.0, 0.5, 1.0), (228.0, 58.0, 0.35, 1.0), (262.0, 18.0, 0.75, 1.3), (290.0, 70.0, 0.3, 1.0), (318.0, 40.0, 0.55, 1.0), (352.0, 24.0, 0.4, 1.0), (340.0, 84.0, 0.35, 1.0), (176.0, 74.0, 0.25, 1.0), (244.0, 92.0, 0.25, 1.0)];

/// How far along a slanted line a point lies, like a CSS gradient of that angle.
fn along(x: f32, y: f32, angle: f32) -> f32 {
    let (s, c) = angle.to_radians().sin_cos();
    ((x - W / 2.0) * s - (y - H / 2.0) * c) / ((W * s).abs() + (H * c).abs()) + 0.5
}
/// A value that goes straight from stop to stop.
fn stops(t: f32, all: &[(f32, f32)]) -> f32 {
    let Some(i) = all.iter().position(|s| t < s.0) else { return all[all.len() - 1].1 };
    if i == 0 { return all[0].1; }
    let (a, b) = (all[i - 1], all[i]);
    a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0)
}
fn from_middle(x: f32, y: f32, at: (f32, f32), size: (f32, f32)) -> f32 { ((x - at.0 * W) / (size.0 * W)).hypot((y - at.1 * H) / (size.1 * H)) }

impl Sky {
    fn colour(&self, x: f32, y: f32) -> Rgb {
        let t = along(x, y, 176.0).clamp(0.0, 1.0);
        let [a, b, c] = self.from.map(rgb);
        let base = if t < self.half { mix(a, b, t / self.half) } else { mix(b, c, (t - self.half) / (1.0 - self.half)) };
        let d = from_middle(x, y, self.at, self.size);
        if d >= self.end { return base; }
        // the light: strong near the sun, another colour further out, then nothing
        let (n, f) = (rgb(self.near.0), rgb(self.far.0));
        let k = (d / self.far.2).min(1.0);
        let a = stops(d, &[(0.0, self.near.1), (self.far.2, self.far.1), (self.end, 0.0)]);
        let shine = if k < 1.0 { let (p, q) = (self.near.1 * (1.0 - k), self.far.1 * k); mix(n, f, q / (p + q)) } else { f };
        mix(base, shine, a)
    }
}

/// How deep a point lies inside a box with round corners; below zero it is outside.
fn depth(x: f32, y: f32, a: &R, q: f32) -> f32 {
    let (dx, dy) = ((x - a.x - a.w / 2.0).abs() - a.w / 2.0 + q, (y - a.y - a.h / 2.0).abs() - a.h / 2.0 + q);
    q - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
}

pub struct Look { pub name: String, pub time: String, pub half: &'static str, pub z: f32, pub square: bool, pub motion: bool, pub left: bool,
    /// It slides in, or only fades. How long it stays, in milliseconds.
    pub slide: bool, pub stay: f32,
    /// A picture of its own for the style of the panel, from `SCENES`. Without it every prayer has another one.
    pub scene: Option<usize>,
    /// A message about a task instead of a prayer.
    pub task: Option<Paper> }
/// The line of such a message, and the colours of the style.
#[derive(Clone, Copy, PartialEq)]
pub enum Shape { Full, /// One line with its buttons.
    Small, /// Only a few words, for a moment.
    Toast }
pub struct Paper { pub shape: Shape, pub say: String, pub ground: C, pub ink: C, pub soft: C, pub accent: C, pub pale: bool,
    /// Its title, the sign on the plate, and its button.
    pub title: &'static str, pub sign: &'static str, pub button: &'static str }
impl Look {
    fn round(&self, k: f32) -> f32 { if self.square { 0.0 } else { k } }
    fn shape(&self) -> Shape { self.task.as_ref().map_or(Shape::Full, |t| t.shape) }
    /// The whole message, and how round it is.
    fn area(&self) -> R { match self.shape() { Shape::Full => r(0.0, 0.0, W, H), Shape::Small => r(0.0, 0.0, W, LOW), Shape::Toast => r(0.0, 0.0, 264.0, LOW) } }
    fn edge(&self) -> f32 { self.round(if self.shape() == Shape::Full { 18.0 } else { 14.0 }) }
    fn pixels(&self) -> (i32, i32) { let a = self.area(); ((a.w * self.z).round() as i32, (a.h * self.z).round() as i32) }
}

/// The plate of a message about a task: the glass in the colour of the style, with a soft light in one corner.
fn paint_task(plate: &mut Sheet, look: &Look, t: &Paper) {
    let full = look.shape() == Shape::Full;
    let (z, all, tile, w) = (look.z, look.area(), if full { r(16.0, 16.0, 52.0, 52.0) } else { r(10.0, 10.0, 32.0, 32.0) }, plate.w as usize);
    let (ground, ink, tint) = (rgb(t.ground.0), rgb(t.ink.0), rgb(t.accent.0));
    let (q, tq) = (look.edge(), look.round(if full { 14.0 } else { 9.0 }));
    for (i, p) in plate.pixels().chunks_exact_mut(4).enumerate() {
        if p[3] == 0 { continue; }
        let col = if lang::rtl() { w - 1 - i % w } else { i % w };
        let (x, y) = ((col as f32 + 0.5) / z, ((i / w) as f32 + 0.5) / z);
        let full = p[3] as f32 / 255.0;
        let mut c = mix([p[0] as f32 / full, p[1] as f32 / full, p[2] as f32 / full], ground, if t.pale { 0.95 } else { 0.86 });
        // a round light rises in the corner, brightest at its edge
        let d = from_middle(x * W / all.w, y * H / all.h, (1.02, 1.75), (0.52, 1.25));
        let edge = ((1.0 - d) * 60.0 * z).clamp(0.0, 1.0);
        c = mix(c, tint, if d < 1.0 { edge * (0.10 + 0.34 * d.powi(8)) } else { 0.0 } + 0.16 * (1.0 - edge) * (1.0 - (d - 1.0) / 0.5).clamp(0.0, 1.0).powi(2));
        let d = depth(x, y, &tile, tq);
        if d > -1.0 {
            let k = (d * z + 0.5).clamp(0.0, 1.0);
            c = mix(c, tint, 0.17 * k);
            c = mix(c, tint, 0.28 * k * (1.0 - (d - 1.0) * z).clamp(0.0, 1.0));
        }
        let ring = (1.0 - (depth(x, y, &all, q) - 1.0) * z).clamp(0.0, 1.0);
        c = mix(c, ink, ring * if t.pale { 0.16 } else { 0.24 });
        for n in 0..3 { p[n] = ((c[n] + 0.5) * full).clamp(0.0, p[3] as f32) as u8; }
    }
}
/// The line of a small message.
fn small_letters(pen: &Pen, look: &Look, t: &Paper, say: &str, warm: &[f32; 3], down: Option<Press>) -> [R; 3] {
    pen.icon_wide(t.sign, 17.0, 17.0, 18.0, t.accent, 2.4);
    let toast = t.shape == Shape::Toast;
    let (all, mut places) = (look.area(), [R::default(); 3]);
    // the last one stands on the right
    let buttons: &[(usize, &str)] = if toast { &[(2, icons::X)] } else { &[(2, icons::X), (0, icons::SNOOZE), (1, icons::CHECK)] };
    for (n, (i, icon)) in buttons.iter().enumerate() {
        let a = r(all.w - 9.0 - 34.0 - 36.0 * n as f32, 9.0, 34.0, 34.0);
        places[*i] = a;
        pen.fill(a.grow(if down == Some(BUTTONS[*i]) { -1.0 } else { 0.0 }), look.round(10.0), t.ink.alpha(0.14 * warm[*i]));
        pen.icon(icon, a.x + 8.5, a.y + 8.5, 17.0, t.soft.mix(t.ink, warm[*i]));
    }
    let room = all.w - 9.0 - 36.0 * buttons.len() as f32 - 6.0 - 54.0;
    let say = if say.is_empty() { String::new() } else { format!("· {say}") };
    let after = if say.is_empty() { 0.0 } else { pen.width(&say, f(14.0)) + 5.0 };
    let n = pen.width(&look.name, semi(14.5)).min(room - after);
    pen.short(&look.name, r(54.0, 0.0, n + 0.5, all.h - 1.0), semi(14.5), t.ink, Al::Left);
    pen.text(&say, r(54.0 + n + 5.0, 0.0, after, all.h - 1.0), f(14.0), t.soft, Al::Left);
    places
}
fn task_letters(pen: &Pen, look: &Look, t: &Paper, warm: &[f32; 3], down: Option<Press>) -> [R; 3] {
    pen.icon_wide(t.sign, 29.0, 29.0, 26.0, t.accent, 2.4);
    pen.text(t_(t.title), r(82.0, 12.0, 240.0, 24.0), semi(16.0), t.ink, Al::Left);
    pen.short(&look.name, r(82.0, 36.0, 284.0, 21.0), f(14.5), t.ink, Al::Left);
    pen.short(&t.say, r(82.0, 58.0, 284.0, 20.0), f(13.5), t.soft, Al::Left);
    let s = t_(t.button);
    let done = r(16.0, 100.0, 48.0 + pen.width(s, f(14.0)), 34.0);
    let a = done.grow(if down == Some(Press::Times) { -1.0 } else { 0.0 });
    pen.fill(a, look.round(10.0), t.ink.alpha(0.085 + 0.085 * warm[1]));
    pen.icon(t.sign, a.x + 11.0, a.y + 9.0, 16.0, t.ink);
    pen.text(s, r(a.x + 35.0, a.y - 0.5, a.w, a.h), f(14.0), t.ink, Al::Left);
    let close = r(340.0, 10.0, 34.0, 34.0);
    pen.fill(close.grow(if down == Some(Press::Close) { -1.0 } else { 0.0 }), look.round(10.0), t.ink.alpha(0.14 * warm[2]));
    pen.icon(icons::X, close.x + 8.5, close.y + 8.5, 17.0, t.soft.mix(t.ink, warm[2]));
    [R::default(), done, close]
}

/// Everything on a message that stays the same: the sky or the picture, the plate of the icon and the border.
fn paint(plate: &mut Sheet, look: &Look, k: usize, now: bool) {
    if let Some(t) = &look.task { return paint_task(plate, look, t); }
    let (z, q, all) = (look.z, look.round(18.0), r(0.0, 0.0, W, H));
    let (sky, tint, white) = (&SKIES[k], rgb(SKY[k].0), [255.0; 3]);
    let pic = scene(look.scene.unwrap_or(k), plate.w as usize, plate.h as usize, z);
    let tile = r(16.0, 16.0, 52.0, 52.0);
    let tq = look.round(14.0);
    let w = plate.w as usize;
    let mut seed = 7u32;
    for (i, p) in plate.pixels().chunks_exact_mut(4).enumerate() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if p[3] == 0 { continue; }
        // in Arabic the whole message is turned around, with its sky and its picture
        let (col, i) = if lang::rtl() { (w - 1 - i % w, i / w * w + w - 1 - i % w) } else { (i % w, i) };
        let (x, y) = ((col as f32 + 0.5) / z, ((i / w) as f32 + 0.5) / z);
        let full = p[3] as f32 / 255.0;
        let mut c = [p[0] as f32 / full, p[1] as f32 / full, p[2] as f32 / full];
        c = mix(c, rgb(0x111216), 0.50);
        if let Some(pic) = &pic {
            // the picture lies behind glass: softer and darker on the side of the words, clearer on the right
            let across = along(x, y, 100.0);
            let (clear, blurred) = pic[i];
            let time = (-((x - 316.0) / 66.0).powi(2) - ((y - 43.0) / 37.0).powi(2)).exp();
            // free of words: here the mosque stands, and it is seen best
            let open = (-((x - 229.0) / if x < 229.0 { 40.0 } else { 38.0 }).powi(2) - ((y - 60.0) / 46.0).powi(2)).exp();
            let shown = mix(blurred, clear, stops(across, &[(0.25, 0.10), (0.75, 0.85)]) * stops(y / H, &[(0.60, 1.0), (0.80, 0.45)]) * (1.0 - 0.6 * time));
            let shown = mix(shown, clear, 0.90 * open);
            c = mix(c, shown, if now { 0.94 } else { 0.86 });
            c = mix(c, rgb(0x080A10), stops(across, &[(0.0, 0.70), (0.45, 0.57), (1.0, 0.34)]) * (1.0 - 0.62 * open));
            c = mix(c, rgb(0x080A10), 0.30 * stops(y / H, &[(0.55, 0.0), (1.0, 1.0)]));
            c = mix(c, rgb(0x080A10), 0.60 * time);
            c = mix(c, rgb(0x080A10), 0.34 * (-((x - 158.0) / 34.0).powi(2) - ((y - 57.0) / 20.0).powi(2)).exp());
            // the light on the glass
            c = mix(c, white, 0.05 * (1.0 - y / 46.0).max(0.0));
            c = mix(c, tint, 0.10 * (1.0 - from_middle(x, y, sky.edge, (0.75, 1.30)) / 0.9).max(0.0));
        } else {
            c = mix(c, sky.colour(x, y), stops(along(x, y, 100.0), &[(0.0, 0.18), (0.45, 0.55), (1.0, 1.0)]) * if now { 1.0 } else { 0.84 });
            if sky.stars { for s in &STARS { let d = (x - s.0).hypot(y - s.1); if d < s.3 * 1.2 { c = mix(c, white, 0.9 * s.2 * (2.0 - d / (s.3 * 0.6)).min(1.0)); } } }
            c = mix(c, rgb(0x0C0D11), 0.02 + 0.28 * y / H);
            // a little darker behind the time, so it can be read on every sky
            c = mix(c, [0.0; 3], 0.13 * (-((x - 312.0) / 52.0).powi(2) - ((y - 43.0) / 22.0).powi(2)).exp());
        }
        // the plate of the icon
        let d = depth(x, y, &tile, tq);
        if d > -1.0 {
            let k = (d * z + 0.5).clamp(0.0, 1.0);
            c = mix(c, white, 0.05 * k);
            let far = ((x - tile.x - 0.78 * 52.0) / (0.9 * 52.0)).hypot((y - tile.y - 0.12 * 52.0) / (0.9 * 52.0));
            c = mix(c, tint, stops(far, &[(0.0, 0.26), (0.7, 0.07)]) * k);
            let ring = k * (1.0 - (d - 1.0) * z).clamp(0.0, 1.0);
            c = mix(c, tint, 0.22 * ring);
            if y < tile.y + 14.0 { c = mix(c, white, 0.20 * ring * (1.0 - (y - tile.y) / 14.0)); }
        }
        // the border, lit from the side of the sun
        let ring = (1.0 - (depth(x, y, &all, q) - 1.0) * z).clamp(0.0, 1.0);
        if ring > 0.0 {
            c = mix(c, white, ring * stops(along(x, y, 168.0), &[(0.0, 0.44), (0.34, 0.15), (0.70, 0.09), (1.0, 0.20)]));
            c = mix(c, tint, ring * if now { 0.95 } else { 0.62 } * (1.0 - from_middle(x, y, sky.edge, (0.75, 1.30)) / 0.72).max(0.0));
        }
        // a fine grain, which also hides the steps between the shades
        let grain = (seed >> 24) as f32 / 255.0;
        for n in 0..3 { p[n] = ((c[n] + (255.0 - c[n]) * 0.022 * grain + 0.5) * full).clamp(0.0, p[3] as f32) as u8; }
    }
}

/// The words and buttons. Returns the places of the buttons.
fn letters(pen: &Pen, look: &Look, k: usize, started: bool, say: &str, warm: &[f32; 3], down: Option<Press>) -> [R; 3] {
    if let Some(t) = &look.task { return if t.shape == Shape::Full { task_letters(pen, look, t, warm, down) } else { small_letters(pen, look, t, say, warm, down) }; }
    let (text, soft) = (C(0xFFF3F5F8), C(0xFFD3D7DE));
    let mut places = [R::default(); 3];
    pen.icon(PRAYER[k], 28.5, 28.5, 27.0, SKY[k]);
    pen.text(&look.name, r(82.0, 15.0, 150.0, 32.0), semi(24.0), text, Al::Left);
    pen.text(say, r(82.0, 48.0, 150.0, 20.0), f(14.0), soft, Al::Left);
    let half = if look.half.is_empty() { 0.0 } else { pen.text(look.half, r(200.0, 32.0, 166.0, 30.0), f(16.0), soft, Al::Right) + 5.0 };
    pen.text(&look.time, r(200.0, 16.0, 166.0 - half, 50.0), light(42.0), text, Al::Right);
    let mut x = 16.0;
    for (i, (b, icon, s)) in [(Press::Again, icons::SNOOZE, if started { "Again in 10 min" } else { "Again in 5 min" }), (Press::Times, icons::CLOCK, "Prayer times")].into_iter().enumerate() {
        let s = t(s);
        let w = 48.0 + pen.width(s, f(14.0));
        let a = r(x, 100.0, w, 34.0);
        places[i] = a;
        let a = a.grow(if down == Some(b) { -1.0 } else { 0.0 });
        pen.fill(a, look.round(10.0), C(0xFFFFFFFF).alpha(0.085 + 0.085 * warm[i]));
        pen.shine(a, look.round(10.0), 0.0, 0.16);
        pen.icon(icon, a.x + 11.0, 109.0, 16.0, text);
        pen.text(s, r(a.x + 35.0, a.y - 0.5, w, a.h), f(14.0), text, Al::Left);
        x += w + 8.0;
    }
    let a = r(336.0, 100.0, 34.0, 34.0);
    places[2] = a;
    pen.fill(a.grow(if down == Some(Press::Close) { -1.0 } else { 0.0 }), look.round(10.0), C(0xFFFFFFFF).alpha(0.14 * warm[2]));
    pen.icon(icons::X, a.x + 8.5, a.y + 8.5, 17.0, C(0xFFC6CBD4).mix(text, warm[2]));
    places
}

/// The pictures of the prayers, cut to the shape of the message, and behind them one for the glass and one for the forest.
pub const SCENES: [&[u8]; 7] = [include_bytes!("../assets/01-fajr.jpg"), include_bytes!("../assets/02-dhuhr.jpg"), include_bytes!("../assets/03-asr.jpg"), include_bytes!("../assets/04-maghrib.jpg"), include_bytes!("../assets/05-isha.jpg"), include_bytes!("../assets/note-glass.jpg"), include_bytes!("../assets/note-forest.jpg")];

/// The picture of a prayer, each point sharp and softly blurred. None when it cannot be read; then the sky is painted.
fn scene(k: usize, w: usize, h: usize, z: f32) -> Option<Vec<(Rgb, Rgb)>> {
    let sharp: Vec<Rgb> = crate::picture::read(SCENES[k], w, h).ok()?.chunks_exact(4).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
    let near = (3.0 * z).round().max(1.0) as usize;
    let mut soft = sharp.clone();
    // twice the mean of the neighbours, along the rows and then the columns, is close to a real blur
    for _ in 0..2 {
        for (count, step, lines, next) in [(w, 1, h, w), (h, w, w, 1)] {
            for l in 0..lines {
                let line: Vec<Rgb> = (0..count).map(|i| soft[l * next + i * step]).collect();
                let at = |i: isize| line[i.clamp(0, count as isize - 1) as usize];
                let n = near as isize;
                let mut sum = [0.0f32; 3];
                for i in -n..=n { let p = at(i); for c in 0..3 { sum[c] += p[c]; } }
                for i in 0..count {
                    soft[l * next + i * step] = sum.map(|v| v / (2 * n + 1) as f32);
                    let (a, b) = (at(i as isize - n), at(i as isize + n + 1));
                    for c in 0..3 { sum[c] += b[c] - a[c]; }
                }
            }
        }
    }
    Some(sharp.into_iter().zip(soft).collect())
}

/// A message as a picture, drawn like the real one. `started`: it is time.
pub fn preview(look: &Look, k: usize, started: bool, say: &str) -> Option<Sheet> {
    let gfx = Gfx::sized(look.area().w).ok()?;
    let mut s = Sheet::new(look.pixels().0, look.pixels().1).ok()?;
    let pen = gfx.start(&s, look.z, true).ok()?;
    pen.fill(look.area(), look.edge(), C(0xFF20242C));
    pen.finish().ok()?;
    paint(&mut s, look, k, started);
    let pen = gfx.start(&s, look.z, false).ok()?;
    letters(&pen, look, k, started, say, &[0.0; 3], None);
    pen.finish().ok()?;
    Some(s)
}

/// The message on the screen: its window, and another one under it for the shadow, which lets every click through.
pub struct Note {
    pub hwnd: HWND, shade: HWND, pub call: Call, look: Look, gfx: Gfx, plate: Sheet, sheet: Sheet, glass: Option<Sheet>, dark: Option<Sheet>, laid: f32, pos: POINT,
    started: bool, say: String, mouse: Option<(f32, f32)>, warm: [f32; 3], down: Option<Press>, places: [R; 3],
    way: f32, leaving: bool, stay: f32, seen: Instant, tick: Option<Instant>,
}

impl Note {
    /// `me` is the window class of messages, already known to Windows.
    pub fn new(class: PCWSTR, call: Call, now: i64, look: Look) -> windows::core::Result<Note> {
        let (w, h) = look.pixels();
        let (gfx, plate, sheet) = (Gfx::sized(look.area().w)?, Sheet::new(w, h)?, Sheet::new(w, h)?);
        let mut n = unsafe {
            let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
            let shade = CreateWindowExW(style | WS_EX_TRANSPARENT, class, None, WS_POPUP, 0, 0, 10, 10, None, None, None, None)?;
            // a window always stays above its owner
            let hwnd = match CreateWindowExW(style, class, None, WS_POPUP, 0, 0, 10, 10, Some(shade), None, None, None) { Ok(h) => h, Err(e) => { let _ = DestroyWindow(shade); return Err(e); } };
            Note { hwnd, shade, call, look, gfx, plate, sheet, glass: None, dark: None, laid: -1.0, pos: POINT::default(), started: now >= call.at, say: String::new(), mouse: None,
                warm: [0.0; 3], down: None, places: [R::default(); 3], way: 0.0, leaving: false, stay: 0.0, seen: Instant::now(), tick: None }
        };
        n.stay = n.look.stay;
        n.say = n.words_now(now);
        Ok(n)
    }
    fn words_now(&self, now: i64) -> String { match self.look.shape() { Shape::Full => words(self.call.at, now), Shape::Small => brief(self.call.at, now), Shape::Toast => String::new() } }
    pub fn size(&self) -> (i32, i32) { (self.sheet.w, self.sheet.h) }
    /// On the screen, and not on its way out.
    pub fn stays(&self) -> bool { !self.leaving }
    pub fn started(&self) -> bool { self.started }

    /// Puts it at a place. What is behind is taken now, so the message itself must not be on the screen.
    pub fn seat(&mut self, pos: POINT, under: Option<HWND>) {
        self.pos = pos;
        self.glass = gfx::behind(pos.x, pos.y, self.sheet.w, self.sheet.h);
        self.paint_plate();
        self.draw();
        self.present();
        unsafe {
            let _ = ShowWindow(self.shade, SW_SHOWNOACTIVATE);
            // beside an open panel the shadow falls behind it
            if let Some(p) = under { let _ = SetWindowPos(self.shade, Some(p), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            SetTimer(Some(self.hwnd), 1, 250, None);
        }
        self.seen = Instant::now();
        self.run();
    }
    /// Off the screen for a moment, while the panel takes its place.
    pub fn aside(&mut self) { unsafe { let _ = KillTimer(Some(self.hwnd), 1); let _ = KillTimer(Some(self.hwnd), 2); let _ = ShowWindow(self.hwnd, SW_HIDE); let _ = ShowWindow(self.shade, SW_HIDE); } self.tick = None; self.mouse = None; }

    /// The glass, the sky and the border: all that stays the same while the message is there.
    fn paint_plate(&mut self) {
        self.dark = self.shadow(); self.laid = -1.0;
        let (z, q) = (self.look.z, self.look.edge());
        let all = self.look.area();
        if let Ok(pen) = self.gfx.start(&self.plate, z, true) {
            if !self.glass.as_mut().is_some_and(|g| pen.glass(all, all.h, q, g).is_ok()) { pen.fill(all, q, C(0xFF111216)); }
            if pen.finish().is_err() { self.gfx.forget(); }
        }
        paint(&mut self.plate, &self.look, self.call.k, self.started);
    }

    /// The shadow around the message; when it is time, also a glow in the colour of the prayer.
    fn shadow(&self) -> Option<Sheet> {
        let z = self.look.z;
        let (room, q, all) = ((ROOM * z).round(), self.look.edge(), self.look.area());
        let mut s = Sheet::new(self.sheet.w + 2 * room as i32, self.sheet.h + 2 * room as i32).ok()?;
        let (w, tint) = (s.w as usize, rgb(self.look.task.as_ref().map_or(SKY[self.call.k], |t| t.accent).0));
        // like a blurred box: half as strong at the edge, fading out over about two times the blur
        let soft = |x: f32, y: f32, down: f32, blur: f32| { let t = -depth(x, y - down, &all, q + blur * 0.7) / (blur * 1.7); let t = (0.5 - t / 2.0).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        let mut seed = 3u32;
        for (i, p) in s.pixels().chunks_exact_mut(4).enumerate() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let (x, y) = (((i % w) as f32 + 0.5 - room) / z, ((i / w) as f32 + 0.5 - room) / z);
            // nothing under the message itself
            let out = (0.5 - depth(x, y, &all, q) * z).clamp(0.0, 1.0);
            if out == 0.0 { continue; }
            let clear = (1.0 - 0.35 * soft(x, y, 1.0, 1.0)) * (1.0 - 0.28 * soft(x, y, 8.0, 9.0)) * (1.0 - 0.42 * soft(x, y, 26.0, 30.0));
            let glow = if self.started { 0.24 * soft(x, y, 0.0, 22.0) } else { 0.0 };
            let grain = (seed >> 24) as f32 / 255.0;
            let a = ((glow + (1.0 - glow) * (1.0 - clear)) * out * 255.0 + grain) as u8;
            for n in 0..3 { p[n] = ((tint[n] * glow * out + grain) as u8).min(a); }
            p[3] = a;
        }
        Some(s)
    }

    /// The words and buttons on the plate.
    fn draw(&mut self) {
        self.sheet.copy(&mut self.plate);
        if let Ok(pen) = self.gfx.start(&self.sheet, self.look.z, false) {
            self.places = letters(&pen, &self.look, self.call.k, self.started, &self.say, &self.warm, self.down);
            if pen.finish().is_err() { self.gfx.forget(); }
        }
    }

    fn present(&mut self) {
        // it comes fast and slows down; it leaves the same way, only quicker
        let k = 1.0 - (1.0 - self.way).powi(if self.leaving { 2 } else { 4 });
        let seen = if self.leaving { k } else { (self.way * COME / 320.0).min(1.0) };
        let seen = if self.leaving { seen } else { 1.0 - (1.0 - seen).powi(2) };
        let off = if self.look.motion && self.look.slide { (FAR * self.look.z * (1.0 - k) * if self.look.left { -1.0 } else { 1.0 }).round() as i32 } else { 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: (255.0 * seen) as u8, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let put = |h: HWND, s: &Sheet, room: i32| unsafe { let _ = UpdateLayeredWindow(h, None, Some(&POINT { x: self.pos.x + off - room, y: self.pos.y - room }), Some(&SIZE { cx: s.w, cy: s.h }), Some(s.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA); };
        if let Some(d) = &self.dark { if self.laid != self.way { put(self.shade, d, (ROOM * self.look.z).round() as i32); } }
        put(self.hwnd, &self.sheet, 0);
        self.laid = self.way;
    }

    fn over(&self) -> Option<Press> { let (x, y) = self.mouse?; self.places.iter().position(|a| a.has(x, y)).map(|i| BUTTONS[i]) }
    pub fn hand(&self) -> bool { self.over().is_some() }
    fn want(&self, i: usize) -> f32 { (self.over() == Some(BUTTONS[i])) as u8 as f32 }
    /// Whether something still moves.
    fn busy(&self) -> bool {
        self.leaving || self.way < 1.0 || (0..3).any(|i| self.warm[i] != self.want(i))
    }
    fn run(&mut self) { if self.tick.is_none() && self.busy() { self.tick = Some(Instant::now()); unsafe { SetTimer(Some(self.hwnd), 2, 10, None); } } }

    /// One step of all movements. True when the message has gone.
    pub fn frame(&mut self) -> bool {
        let Some(t) = self.tick else { return false };
        let ms = (t.elapsed().as_secs_f32() * 1000.0).min(40.0);
        self.tick = Some(Instant::now());
        if self.leaving { self.way -= if self.look.motion { ms / GO } else { 1.0 }; if self.way <= 0.0 { return true; } }
        else { self.way = (self.way + if self.look.motion { ms / COME } else { 1.0 }).min(1.0); }
        let near = |v: f32, to: f32, slow: f32| { let n = to + (v - to) * (-ms / slow).exp(); if (n - to).abs() < 0.01 { to } else { n } };
        let was = self.warm;
        for i in 0..3 { self.warm[i] = if self.look.motion { near(self.warm[i], self.want(i), 50.0) } else { self.want(i) }; }
        if was != self.warm { self.draw(); }
        self.present();
        if !self.busy() { self.tick = None; unsafe { let _ = KillTimer(Some(self.hwnd), 2); } }
        false
    }

    /// Four times a second: counts the time it stays, but not while the mouse is on it, and keeps the words true.
    pub fn count(&mut self, now: i64) {
        let ms = self.seen.elapsed().as_secs_f32() * 1000.0;
        self.seen = Instant::now();
        if self.leaving { return; }
        if self.mouse.is_none() { self.stay -= ms.min(1000.0); if self.stay <= 0.0 { return self.leave(); } }
        // the line of a task stays as it is
        if self.look.task.as_ref().is_some_and(|t| t.shape != Shape::Small) { return; }
        let say = self.words_now(now);
        if say != self.say {
            self.say = say;
            if self.look.task.is_none() && !self.started && now >= self.call.at { self.started = true; self.stay = self.stay.max(self.look.stay); self.paint_plate(); }
            self.draw(); self.present();
        }
    }
    /// It stays at least as long as its sound.
    pub fn at_least(&mut self, ms: f32) { self.stay = self.stay.max(ms); }
    pub fn leave(&mut self) { if !self.leaving { self.leaving = true; self.mouse = None; self.run(); } }
    pub fn point(&mut self, x: i32, y: i32) {
        if self.leaving { return; }
        let x = x as f32 / self.look.z;
        self.mouse = Some((if lang::rtl() { self.look.area().w - x } else { x }, y as f32 / self.look.z));
        self.run();
    }
    pub fn away(&mut self) { if self.mouse.take().is_some() { self.down = None; self.stay = self.stay.max(3000.0); self.draw(); self.run(); } }
    pub fn press(&mut self) { self.down = self.over(); if self.down.is_some() { self.draw(); self.present(); } }
    /// The button that was clicked: pressed and let go on the same one.
    pub fn release(&mut self) -> Option<Press> {
        let was = self.down.take()?;
        self.draw(); self.present();
        (!self.leaving && self.over() == Some(was)).then_some(was)
    }
    #[cfg(feature = "testing")]
    pub fn spots(&self) -> String { self.places.iter().map(|a| gfx::flip(a, self.look.area().w)).zip(BUTTONS).map(|(a, b)| format!("{b:?}|{}|{}\n", ((a.x + a.w / 2.0) * self.look.z) as i32, ((a.y + a.h / 2.0) * self.look.z) as i32)).collect() }
}
impl Drop for Note { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.hwnd); let _ = DestroyWindow(self.shade); } } }

/// How long a message of Windows stays on the screen, in milliseconds: five seconds, or what was chosen in its settings.
pub fn as_windows() -> f32 {
    let mut s = 5u32;
    unsafe { let _ = SystemParametersInfoW(SPI_GETMESSAGEDURATION, 0, Some(&mut s as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    s.clamp(5, 300) as f32 * 1000.0
}

/// Whether nobody can see the screen now: it is locked, or a screen saver runs.
pub fn away() -> bool {
    // the test build can also be tried while the PC is locked
    #[cfg(feature = "testing")]
    if crate::data::dir().join("here.txt").exists() { return false; }
    unsafe { windows::Win32::UI::Shell::SHQueryUserNotificationState().is_ok_and(|s| s == windows::Win32::UI::Shell::QUNS_NOT_PRESENT) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: [i64; 5] = [359, 756, 911, 1054, 1133];
    const D: i64 = 20813 * 86400;
    fn at(h: i64, m: i64, s: i64) -> i64 { D + h * 3600 + m * 60 + s }
    fn ask(last: i64, now: i64, early: i64, start: bool, again: Option<(i64, Call)>) -> (Option<usize>, i64) { let (c, n) = due(last, now, Wish { early, start, who: [true; 5], friday: 0 }, again, |_| T); (c.map(|c| c.k), n) }

    #[test]
    fn comes_at_the_right_time_and_once() {
        assert_eq!(ask(at(17, 23, 0), at(17, 23, 59), 10, true, None), (None, at(17, 24, 0)));
        assert_eq!(ask(at(17, 23, 59), at(17, 24, 0), 10, true, None), (Some(3), at(17, 34, 0)));
        assert_eq!(ask(at(17, 24, 0), at(17, 24, 1), 10, true, None), (None, at(17, 34, 0)));
        assert_eq!(ask(at(17, 24, 0), at(17, 34, 0), 10, true, None), (Some(3), at(18, 43, 0)));
        // after Isha the next one is Fajr of tomorrow
        assert_eq!(ask(at(18, 53, 0), at(23, 0, 0), 10, true, None), (None, at(29, 49, 0)));
        // a whole day, looked at when it asks for it: ten messages
        let (mut last, mut now, mut n) = (D, D, 0);
        while now < D + 86400 { let (c, next) = ask(last, now, 10, true, None); n += c.is_some() as i32; last = now; assert!(next > now); now = next; }
        assert_eq!(n, 10);
    }
    #[test]
    fn follows_the_settings() {
        assert_eq!(ask(at(17, 0, 0), at(17, 24, 0), 0, true, None), (None, at(17, 34, 0)));
        assert_eq!(ask(at(17, 0, 0), at(17, 19, 0), 15, true, None).0, Some(3));
        assert_eq!(ask(at(17, 30, 0), at(17, 34, 0), 10, false, None), (None, at(18, 43, 0)));
        assert_eq!(ask(at(17, 0, 0), at(17, 34, 0), 0, false, None).0, None);
    }
    #[test]
    fn only_for_the_chosen_prayers() {
        let wish = |who| Wish { early: 10, start: true, who, friday: 0 };
        let (c, n) = due(at(17, 0, 0), at(17, 24, 0), wish([true, true, true, false, true]), None, |_| T);
        assert_eq!((c, n), (None, at(18, 43, 0)));
        assert_eq!(due(at(17, 0, 0), at(17, 24, 0), wish([false; 5]), None, |_| T), (None, at(18, 24, 0)));
    }
    #[test]
    fn one_more_on_friday() {
        // the day of these tests is a Saturday, so Friday is the day before
        let day = (20800..20807).find(|d| crate::dates::weekday(*d) == 4).unwrap() * 86400;
        let at = |h: i64, m: i64| day + h * 3600 + m * 60;
        let wish = |who, friday| Wish { early: 10, start: true, who, friday };
        let jumuah = Call { at: at(12, 36), k: 1 };
        assert_eq!(due(at(9, 0), at(11, 30), wish([true; 5], 60), None, |_| T), (None, at(11, 36)));
        assert_eq!(due(at(11, 30), at(11, 36), wish([true; 5], 60), None, |_| T), (Some(jumuah), at(12, 26)));
        assert_eq!([at(11, 36), at(12, 26), at(12, 36)].map(|t| phase(&jumuah, t, &wish([true; 5], 60))), [0, 1, 2]);
        // on its own, on other days, and when it is off
        assert_eq!(due(at(11, 30), at(11, 36), wish([false; 5], 60), None, |_| T).0, Some(jumuah));
        assert_eq!(due(at(35, 30), at(35, 36), wish([true; 5], 60), None, |_| T).0, None);
        assert_eq!(due(at(11, 30), at(11, 36), wish([true; 5], 0), None, |_| T).0, None);
    }
    #[test]
    fn after_sleep_only_what_matters() {
        assert_eq!(ask(at(9, 0, 0), at(17, 30, 0), 10, true, None).0, Some(3)); // four minutes are left
        assert_eq!(ask(at(9, 0, 0), at(17, 36, 0), 10, true, None).0, Some(3)); // it has just begun
        assert_eq!(ask(at(9, 0, 0), at(17, 50, 0), 10, true, None).0, None);
        assert_eq!(ask(at(9, 0, 0), at(17, 36, 0), 10, false, None).0, None);
    }
    #[test]
    fn again_later() {
        let c = Call { at: at(17, 34, 0), k: 3 };
        assert_eq!(ask(at(17, 24, 0), at(17, 24, 5), 10, true, Some((at(17, 29, 0), c))), (None, at(17, 29, 0)));
        assert_eq!(ask(at(17, 24, 5), at(17, 29, 0), 10, true, Some((at(17, 29, 0), c))).0, Some(3));
        assert_eq!(words(c.at, at(17, 24, 0)), "In 10 minutes"); assert_eq!(words(c.at, at(17, 24, 1)), "In 10 minutes");
        assert_eq!(words(c.at, at(17, 33, 20)), "In 1 minute"); assert_eq!(words(c.at, at(17, 34, 0)), "It is time"); assert_eq!(words(c.at, at(17, 44, 3)), "Started 10 min ago");
    }
    fn a_look(z: f32) -> Look { Look { name: "Maghrib".into(), time: "17:34".into(), half: "", z, square: false, motion: false, left: false, slide: true, stay: 10000.0, scene: None, task: None } }
    /// The words must be easy to read on every picture, at the brightest points behind them.
    #[test]
    fn words_can_be_read_on_every_picture() {
        let lum = |p: &[u8]| { let f = |v: u8| { let v = v as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; 0.0722 * f(p[0]) + 0.7152 * f(p[1]) + 0.2126 * f(p[2]) };
        for k in 0..5 { for now in [false, true] {
            // on a white desktop, the hardest one
            let mut s = Sheet::new(422, 161).unwrap();
            s.pixels().fill(255);
            paint(&mut s, &a_look(1.1), k, now);
            let px = s.pixels();
            for (name, a, words) in [("name", r(82.0, 15.0, 90.0, 32.0), 0.90), ("minutes", r(82.0, 48.0, 100.0, 20.0), 0.67), ("time", r(256.0, 20.0, 110.0, 46.0), 0.90), ("buttons", r(16.0, 100.0, 290.0, 34.0), 0.90)] {
                let mut all: Vec<f32> = vec![];
                for y in (a.y * 1.1) as usize..((a.y + a.h) * 1.1) as usize { for x in (a.x * 1.1) as usize..((a.x + a.w) * 1.1) as usize { let i = (y * 422 + x) * 4; all.push(lum(&px[i..i + 4])); } }
                all.sort_by(f32::total_cmp);
                let back = all[all.len() * 99 / 100];
                let back = if name == "buttons" { back + 0.03 } else { back };
                let c = (words + 0.05) / (back + 0.05);
                println!("{k} {now} {name} {c:.1}");
                assert!(c >= 4.5, "{k} {now} {name} {c}");
            }
        } }
    }
    /// Today's times for the live tests, and how long the small previews take.
    #[test]
    #[ignore]
    fn print_today() {
        let d = crate::dates::now().0;
        let t = crate::prayer::times(d, &crate::prayer::CITIES[0], crate::dates::utc_offset(d));
        println!("TIMES {}", t.map(|t| format!("{:02}:{:02}", t / 60, t % 60)).join(","));
        
        let t = Instant::now(); for _ in 0..10 { let _ = preview(&a_look(1.1), 2, false, "In 10 minutes"); } println!("whole message {:.1} ms", t.elapsed().as_secs_f32() * 100.0);
    }
    /// The cut pictures have the shape of the message, so nothing is stretched, and all of them can be read.
    #[test]
    fn pictures_are_whole() {
        for k in 0..SCENES.len() {
            for (w, h) in [(422, 161), (177, 67), (538, 204)] {
                let p = crate::picture::read(SCENES[k], w, h).unwrap();
                let dark = p.chunks_exact(4).filter(|p| p[0] < 3 && p[1] < 3 && p[2] < 3).count();
                assert!(p.len() == w * h * 4 && dark < w * h / 20, "{k} {dark}");
            }
        }
        assert!(crate::picture::read(b"no picture", 10, 10).is_err());
    }
    #[test]
    #[ignore]
    fn all_five() {
        for k in 0..5 {
            let look = Look { name: ["Fajr", "Dhuhr", "Asr", "Maghrib", "Isha"][k].into(), time: ["06:00", "12:37", "15:13", "17:36", "18:55"][k].into(), ..a_look(1.5) };
            let mut s = preview(&look, k, false, "In 10 minutes").unwrap();
            let (w, h) = (s.w, s.h);
            let mut o = b"BM".to_vec();
            for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
            o.extend_from_slice(s.pixels());
            std::fs::write(format!("{}/style1{k}.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
        }
        let t = Instant::now(); let _ = preview(&a_look(0.46), 2, false, "In 10 minutes"); println!("small preview {:.1} ms", t.elapsed().as_secs_f32() * 1000.0);
    }
}
