//! Sidenly: a small glass panel that slides in from the side of the screen.
#![windows_subsystem = "windows"]
mod anim;
mod crop;
mod data;
mod dates;
mod gfx;
mod home;
mod icons;
mod lang;
mod keys;
mod net;
mod pack;
mod picture;
mod locate; mod places; mod prayer;
mod remind;
mod sound;
mod springs;
mod tasks;
mod tray;
mod ui;
mod update;
mod weather;

use anim::Key;
use gfx::{Gfx, Sheet};
use lang::t as tr;
use remind::{Call, Look, Note, Press};
use std::{cell::RefCell, sync::atomic::{AtomicU32, Ordering}, time::{Duration, Instant}};
use ui::{Act, Here, Seeking, Ui, WIDTH};
use windows::{core::{w, Result, BOOL, HSTRING, PCWSTR}, Win32::{Foundation::*, Graphics::{Dwm::DwmFlush, Gdi::*}, System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, Registry::*},
    UI::{Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}}};

#[cfg(not(feature = "testing"))]
const CLASS: PCWSTR = w!("SidenlyWindow");
#[cfg(feature = "testing")]
const CLASS: PCWSTR = w!("SidenlyTest");
#[cfg(not(feature = "testing"))]
const NOTE: PCWSTR = w!("SidenlyReminder");
#[cfg(feature = "testing")]
const NOTE: PCWSTR = w!("SidenlyReminderTest");
#[cfg(not(feature = "testing"))]
const MENU: PCWSTR = w!("SidenlyMenu");
#[cfg(feature = "testing")]
const MENU: PCWSTR = w!("SidenlyMenuTest");
const TOGGLE: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
const WM_MOUSELEAVE: u32 = 0x2A3;
const LEFT: u32 = WM_APP + 3;
const WEATHER: u32 = WM_APP + 4;
const HOLIDAYS: u32 = WM_APP + 5;
/// The cities that were found online.
const PLACES: u32 = WM_APP + 10;
/// The city one is in.
const FOUND: u32 = WM_APP + 11;
/// Counts what was searched for, so only the last answer is shown.
static SEARCH: AtomicU32 = AtomicU32::new(0);
const ONLINE: u32 = WM_APP + 6;
const PICK: u32 = WM_APP + 7;
/// What GitHub said about a new version, and whether the new program is in its place.
const NEWS: u32 = WM_APP + 8;
const UPDATED: u32 = WM_APP + 9;
const GAP: f32 = 12.0;
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
#[cfg(not(feature = "testing"))]
const AUTO: PCWSTR = w!("Sidenly");
#[cfg(feature = "testing")]
const AUTO: PCWSTR = w!("SidenlyTest");

struct App {
    /// When new keys were chosen: they may still be held down.
    taught: Option<Instant>,
    hwnd: HWND, ui: Ui, gfx: Gfx, sheet: Option<Sheet>, scene: Option<Sheet>, glass: Option<Sheet>, base: Option<Sheet>, before: Option<Sheet>, look: Option<(u32, String, bool)>, pos: POINT, scale: f32, room: i32, open: bool,
    shown: Instant, hidden: Option<Instant>, asking: bool, tried: Option<Instant>, fails: u32, stamp: (i64, i64), taskbar_msg: u32, over: HWND, moving: Option<Instant>, owed: bool, painted: Instant, drag: Option<&'static str>,
    /// The reminder on the screen, the one to show again, and the last time it was looked whether one is due.
    note: Option<Note>, again: Option<(i64, Call)>, said: Option<(i64, usize, u8)>, looked: i64,
    player: sound::Player,
    /// The task the message on the screen is about: its words, its time in minutes, and what it had been told before.
    tasked: Option<(String, i64, i64)>,
    /// A task whose message was put off: its words, its time, and when it comes again.
    later: Vec<(String, i64, i64)>,
    /// The message on the screen is about a new version. And when to look for one again.
    telling: bool, look_again: Option<Instant>,
    /// The new program is in its place: it is started when this one has ended.
    renewed: bool,
    /// The menu of the tray icon, while it is open.
    menu: Option<tray::Menu>,
    /// The message on the screen was only asked for in the settings.
    trying: bool,
    /// A window to choose a file is open.
    picking: bool,
    /// The picture behind the panel. And the row where the buttons at the bottom began in the last picture, and in the one of the old page.
    pic: Option<picture::Picture>, foot: usize, before_foot: usize,
    /// When the weather icon was last drawn over the picture.
    iced: Instant,
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
/// Runs with the app, unless it is already in use (a message Windows sends in the middle of our own call).
fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }

impl App {
    fn place(&mut self) {
        let mut a = RECT::default();
        unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut a as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
        let dpi = unsafe { GetDpiForSystem() } as f32 / 96.0;
        let gap = (GAP * dpi) as i32;
        let room = a.bottom - a.top - 2 * gap;
        // as large as chosen, but never so large that a part is cut off
        let most = room as f32 / dpi / self.ui.least();
        self.ui.tight = self.ui.scale() > most;
        self.scale = dpi * self.ui.scale().min(most).max(0.7);
        // the picture is always as high as the screen; a lower panel leaves the rest of it empty, and clicks go through there
        let h = room;
        self.room = room;
        let w = (WIDTH * self.scale).round() as i32;
        self.pos = POINT { x: if self.ui.p.get("side") == "Left" { a.left + gap } else { a.right - gap - w }, y: a.top + gap };
        self.ui.full = h as f32 / self.scale;
        self.ui.height = self.ui.high(self.ui.full, self.scale);
        self.ui.glass_height = self.ui.full;
        if self.sheet.as_ref().is_none_or(|s| (s.w, s.h) != (w, h)) { self.sheet = Sheet::new(w, h).ok(); self.scene = Sheet::new(w, h).ok(); }
    }

    fn take_glass(&mut self) {
        self.glass = None; self.base = None; self.look = None;
        if let (false, Some(s)) = (self.ui.solid(), &self.sheet) { self.glass = gfx::behind(self.pos.x, self.pos.y, s.w, self.room); }
    }
    /// Reads the picture for behind the panel, when there is one and it is not there yet.
    fn load_picture(&mut self) {
        let (name, own) = (self.ui.picture().to_string(), self.ui.p.get("own picture").to_string());
        if !self.ui.takes_picture() { self.pic = None; self.ui.pic_ok = false; return; }
        let w = (WIDTH * self.scale).round() as i32;
        // while its part is chosen the picture is sharp and follows the mouse
        if let Some(c) = &self.ui.crop {
            let key = format!("part {w} {} {:?}", self.room, c.at);
            if self.pic.as_ref().is_none_or(|p| p.key != key) { let mut p = picture::Picture::new(key, w, self.room); p.sheet = c.sheet(w, self.room); self.pic = Some(p); }
            self.ui.pic_ok = self.pic.as_ref().is_some_and(|p| p.sheet.is_some());
            return;
        }
        let part = if name == "Own" { self.ui.p.get("own part") } else { "" };
        let key = format!("{name} {w} {} {} {part}", self.room, if name == "Own" { &own } else { "" });
        if self.pic.as_ref().is_none_or(|p| p.key != key) { let at = crop::part(part); let mut p = picture::Picture::new(key, w, self.room); p.at = at; self.pic = Some(p); }
        let blur = self.ui.softness() * self.scale;
        self.ui.pic_ok = self.pic.as_mut().is_some_and(|p| p.ready(blur, || ui::settings::file_of(&name, &own)));
    }

    fn paint(&mut self) {
        // when the page changes, what is on the screen now becomes the old page
        match &mut self.ui.turn {
            None => self.before = None,
            Some(t) => if std::mem::take(&mut t.fresh) {
                if let Some(s) = &mut self.sheet { if let Ok(mut b) = Sheet::new(s.w, s.h) { b.copy(s); self.before = Some(b); self.before_foot = self.foot; } }
            }
        }
        let Some(s) = &mut self.scene else { return };
        // the glass is kept once it stays the same for two pictures; while the panel grows it is drawn each time
        let look = Some(self.ui.look());
        let same = self.look == look;
        if !same { self.base = None; self.look = look; }
        let mix = self.ui.mix();
        let mut glass = if self.ui.pic() { self.pic.as_mut().and_then(|p| p.sheet.as_mut()) } else { self.glass.as_mut() };
        if (same || mix.is_some()) && self.base.is_none() {
            if let Ok(b) = Sheet::new(s.w, s.h) {
                if let Ok(pen) = self.gfx.start(&b, self.scale, true) { self.ui.backdrop(&pen, glass.as_deref_mut()); if pen.finish().is_ok() { self.base = Some(b); } }
            }
        }
        if let Some(b) = &mut self.base { s.copy(b); }
        let Ok(pen) = self.gfx.start(s, self.scale, self.base.is_none()) else { return };
        if self.base.is_none() { self.ui.backdrop(&pen, glass.as_deref_mut()); }
        self.ui.draw(&pen);
        if pen.finish().is_err() { self.gfx.forget(); }
        // the label and the card of a holiday are glass too: what lies under them is blurred first
        for float in self.ui.floats() {
            let (z, (_, a, radius, k)) = (self.scale, float);
            let a = gfx::flip(&a, WIDTH);
            s.frost(gfx::r(a.x * z, a.y * z, a.w * z, a.h * z), radius * z, k);
            if let Ok(pen) = self.gfx.start(s, z, false) { self.ui.draw_float(&pen, float); if pen.finish().is_err() { self.gfx.forget(); } }
        }
        if let (Some(m), Some(b), Some(old)) = (mix, &mut self.base, &mut self.before) {
            let z = self.scale;
            let px = |(a, q): (gfx::R, f32)| { let a = gfx::flip(&a, WIDTH); (gfx::r(a.x * z, a.y * z, a.w * z, a.h * z), q * z) };
            let inside = m.inside.filter(|_| self.ui.grows()).map(px);
            s.turn(b, old, (m.old, (m.shift * z * if lang::rtl() { -1.0 } else { 1.0 }) as i32, m.new), inside, (self.ui.foot() * z) as usize, self.before_foot);
            if let Some((a, q)) = m.inside.filter(|_| m.rim > 0.0) {
                if let Ok(pen) = self.gfx.start(s, z, false) { pen.clip(gfx::r(0.0, 0.0, WIDTH, self.ui.height)); self.ui.edged(&pen, a, q, 0.12 * m.rim, 0.45 * m.rim); pen.unclip(); if pen.finish().is_err() { self.gfx.forget(); } }
            }
        }
        self.foot = (self.ui.foot() * self.scale) as usize;
        self.put_icon(true);
        self.stamp = self.ui.stamp();
        #[cfg(feature = "testing")]
        {
            let k = self.scale;
            let t: String = self.ui.hits.iter().map(|h| { let a = gfx::flip(&h.at, WIDTH); format!("{:?}|{}|{}\n", h.act, ((a.x + a.w / 2.0) * k) as i32, ((a.y + a.h / 2.0) * k) as i32) }).collect();
            let _ = std::fs::write(data::dir().join("hits.txt"), t);
        }
    }

    /// Puts the weather icon on the finished picture, on a clean copy of all of it or only of its own place.
    fn put_icon(&mut self, all: bool) -> gfx::R {
        let (Some(s), Some(from)) = (&mut self.sheet, &mut self.scene) else { return gfx::R::default() };
        let part = if all { gfx::r(0.0, 0.0, s.w as f32, s.h as f32) } else { self.ui.icon_part(self.scale) };
        s.copy_part(from, &part);
        // the weather icon that moves lies on top
        if self.ui.apart { if let Ok(pen) = self.gfx.start_in(s, self.scale, &self.ui.icon_part(self.scale)) { self.ui.draw_icon(&pen); if pen.finish().is_err() { self.gfx.forget(); } } }
        self.iced = Instant::now();
        part
    }
    /// Only the icon has moved: the drawing stays, and Windows gets only the part that changed.
    fn again(&mut self) {
        let part = self.put_icon(false);
        let Some(s) = &self.sheet else { return };
        let Some((x, y, x2, y2)) = s.within(&part) else { return };
        let dirty = RECT { left: x as i32, top: y as i32, right: x2 as i32, bottom: y2 as i32 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        let (at, size, zero) = (self.pos, SIZE { cx: s.w, cy: s.h }, POINT::default());
        let info = UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, pptDst: &at, psize: &size, hdcSrc: s.dc, pptSrc: &zero, pblend: &blend, dwFlags: ULW_ALPHA, prcDirty: &dirty, ..Default::default() };
        if unsafe { !UpdateLayeredWindowIndirect(self.hwnd, &info).as_bool() } { self.present(0, 255); }
    }

    fn present(&self, dx: i32, alpha: u8) {
        let Some(s) = &self.sheet else { return };
        let at = POINT { x: self.pos.x + dx, y: self.pos.y };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        unsafe { let _ = UpdateLayeredWindow(self.hwnd, None, Some(&at), Some(&SIZE { cx: s.w, cy: s.h }), Some(s.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA); }
    }

    /// Measures the lists first, so the panel always fits them.
    fn compose(&mut self) {
        if let Ok(s) = Sheet::new(1, 1) { if let Ok(pen) = self.gfx.start(&s, self.scale, true) { self.ui.measure(&pen); let _ = pen.finish(); } }
        self.place(); self.load_picture();
        let was = self.ui.scroll;
        self.paint();
        // the page has moved to what must be seen
        if was != self.ui.scroll { self.paint(); }
        self.ui.follow = false;
    }

    fn redraw(&mut self) { if self.open { self.owed = false; self.painted = Instant::now(); self.compose(); self.present(0, 255); self.ui.aim(); self.run(); } }

    /// Keeps time while something moves. When all is still, no timer runs.
    fn run(&mut self) { if self.open && self.moving.is_none() && self.ui.busy() { self.moving = Some(Instant::now()); unsafe { SetTimer(Some(self.hwnd), 2, 10, None); } } }
    fn frame(&mut self) {
        let Some(t) = self.moving else { return };
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        self.moving = Some(Instant::now());
        // after a hiccup things go on from where they were instead of jumping
        let new = self.ui.step(ms.min(40.0));
        // what only lights up under the mouse is drawn every second time
        self.owed |= new;
        let draw = self.owed && (!self.ui.gentle() || self.painted.elapsed() > Duration::from_millis(25));
        if !self.ui.busy() && (draw || !self.owed) { self.moving = None; unsafe { let _ = KillTimer(Some(self.hwnd), 2); } }
        if draw { self.redraw(); } else if self.ui.apart && self.iced.elapsed() > Duration::from_millis(25) { self.again(); }
    }

    fn slide(&self, show: bool) {
        let calm = self.ui.calm();
        let far = if calm { 0.0 } else { (if show { 60.0 } else { 40.0 }) * self.scale } * if self.ui.p.get("side") == "Left" { -1.0 } else { 1.0 };
        let time = if !motion() { 0.0 } else if !show { 0.15 } else if calm { 0.2 } else { 0.32 };
        let start = Instant::now();
        loop {
            let t = if time == 0.0 { 1.0 } else { (start.elapsed().as_secs_f32() / time).min(1.0) };
            // coming in it swings a little over its place and settles
            let s = t * time;
            let k = if t >= 1.0 { !show as u8 as f32 } else if show { (-19.0 * s).exp() * ((14.5 * s).cos() + 1.31 * (14.5 * s).sin()) } else { t * t * t };
            let seen = if show { 1.0 - (1.0 - (t * 2.2).min(1.0)).powi(3) } else { 1.0 - k };
            self.present((far * k).round() as i32, (255.0 * seen) as u8);
            if t >= 1.0 { break; }
            unsafe { if DwmFlush().is_err() { std::thread::sleep(Duration::from_millis(8)); } }
        }
    }

    fn show(&mut self) {
        if self.open { return; }
        // it opens as it was left, but with the next prayer, and on a new day it shows that day
        self.ui.asked = None;
        if self.stamp.0 != self.ui.stamp().0 { self.ui.tomorrow = false; self.ui.today(); }
        self.ui.motion = motion(); self.ui.message.clear(); self.ui.mouse = (-1.0, -1.0); self.ui.over = None; self.ui.over_card = None; self.ui.settle();
        if self.recover() { self.plan(); } else if self.ui.p.unread { self.ui.message = tr("Saved tasks cannot be read yet").into(); }
        // a picture that could not be read is tried again; and the panel opens in its right height
        if !self.ui.pic_ok { self.pic = None; } self.ui.fit_now = true;
        self.step_aside();
        self.place(); self.load_picture(); self.take_glass(); self.compose(); self.present(0, 0);
        self.open = true;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
            if GetForegroundWindow() != self.hwnd {
                // Windows gives the keyboard only to the program that got the last input: an empty mouse move counts as one
                SendInput(&[INPUT { r#type: INPUT_MOUSE, ..Default::default() }], size_of::<INPUT>() as i32);
                let _ = SetForegroundWindow(self.hwnd);
            }
            self.over = GetForegroundWindow();
            SetTimer(Some(self.hwnd), 1, 1000, None);
        }
        self.slide(true);
        self.shown = Instant::now();
        self.seat();
        self.load_online(true);
        self.ui.play_icon();
        self.run();
    }

    fn hide(&mut self) {
        if !self.open { return; }
        self.drop_slider(); self.silence(); self.deaf();
        // a part that was not finished is forgotten
        if self.ui.crop.take().is_some() { self.pic = None; }
        // what is typed is saved first: closing the search empties the field
        self.keep(); self.ui.search(false); self.ui.sure = false; self.ui.dialog = false;
        self.ui.settle(); self.ui.menu = None; self.ui.ask = None; self.ui.chosen = None; self.moving = None;
        self.open = false; self.hidden = Some(Instant::now());
        unsafe { let _ = KillTimer(Some(self.hwnd), 1); let _ = KillTimer(Some(self.hwnd), 2); }
        self.slide(false);
        unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
        self.sheet = None; self.scene = None; self.glass = None; self.base = None; self.before = None; self.look = None; self.gfx.forget(); // while hidden nothing is kept in memory but the picture behind the panel
        if self.pic.as_mut().is_some_and(|p| !p.rest()) { self.pic = None; }
    }

    /// After a change of side, size or glass: step out of the picture, take the glass again, come back.
    fn rebuild(&mut self) {
        if !self.open { return; }
        self.present(0, 0);
        self.step_aside();
        unsafe { let _ = DwmFlush(); let _ = DwmFlush(); }
        self.place(); self.load_picture(); self.take_glass(); self.redraw();
        self.seat();
    }

    /// Shows a reminder when one is due, and sets the timer for the next one. In between nothing runs.
    fn ring(&mut self) {
        let (d, s) = dates::now();
        let now = d * 86400 + s;
        // also when the panel stays open over midnight
        self.ui.renew(d);
        // a clock that was set back starts again from there
        let last = self.looked.min(now);
        let wish = self.ui.wish();
        let (call, next) = remind::due(last, now, wish, self.again, |d| self.ui.times(d));
        // each message comes once, also when the clock is set back; only "later" brings one again
        let later = self.again.is_some_and(|a| a.0 <= now && call == Some(a.1));
        let call = call.filter(|c| later || self.said != Some((c.at, c.k, remind::phase(c, now, &wish))));
        // while the screen is locked it waits; what still matters then is shown
        let wait = call.is_some() && remind::away();
        if !wait { self.looked = now; }
        // at least one look in ten minutes, should Windows not tell about a change of the clock
        if let (Some(c), false) = (call, wait) {
            if self.again.is_some_and(|a| a.0 <= now || a.1 == c && c.at <= now) { self.again = None; }
            self.said = Some((c.at, c.k, remind::phase(&c, now, &wish)));
            // remembered, so starting the app again does not repeat it
            let _ = std::fs::create_dir_all(data::dir()).and_then(|_| std::fs::write(data::dir().join("reminded.txt"), format!("{now} {} {} {}", c.at, c.k, remind::phase(&c, now, &wish))));
            self.remind(c, now);
        }
        // a task waits until the message before it has gone
        self.look_for_news(); self.tell();
        if self.ui.tasks_due(now).0.is_some_and(|_| self.note.is_none() && !remind::away()) { if let (Some((i, at)), _) = self.ui.tasks_due(now) { self.remind_task(i, at, now); } }
        if self.note.is_none() && !remind::away() { if let Some(n) = self.later.iter().position(|l| l.2 <= now) {
            let (s, at, _) = self.later.remove(n);
            if let Some(i) = self.ui.p.todos.iter().position(|t| t.text == s && t.told == at && !t.done) { self.remind_task(i, at, now); }
        } }
        let (more, soon) = self.ui.tasks_due(now);
        let soon = self.later.iter().fold(soon, |soon, l| soon.min(l.2.max(now + 3)));
        let (next, wait) = (next.min(soon), wait || more.is_some());
        let ms = if wait { 3000 } else { ((next - now) * 1000).clamp(500, 600_000) };
        unsafe { SetTimer(Some(self.hwnd), 3, ms as u32, None); }
    }
    /// Plays a sound; a timer tells when it is over.
    fn listen(&mut self, name: &str) -> Duration {
        let long = self.player.play(name, self.ui.volume());
        unsafe { if long.is_zero() { let _ = KillTimer(Some(self.hwnd), 4); } else { let wait = if self.player.fades() { long - sound::FADE } else { long + Duration::from_millis(60) }; SetTimer(Some(self.hwnd), 4, wait.as_millis() as u32, None); } }
        long
    }
    /// The same from the settings, where its button shows that it plays.
    fn try_out(&mut self, name: &str) { self.listen(name); self.ui.playing = self.player.now().into(); }
    /// Stops what was started in the settings.
    fn silence(&mut self) { if !self.ui.playing.is_empty() { self.player.stop(); self.ui.playing.clear(); } }
    /// After a change in the settings: only what comes from now on counts.
    fn plan(&mut self) { let (d, s) = dates::now(); self.looked = d * 86400 + s; self.ring(); }
    fn remind(&mut self, c: Call, now: i64) {
        self.trying = false;
        self.announce(c, now, c.at.div_euclid(86400), c.at.div_euclid(60));
    }
    /// The message of a task. It is remembered with the task, so it comes only once.
    fn remind_task(&mut self, i: usize, at: i64, now: i64) {
        let look = Look { motion: motion(), ..self.ui.task_face(i, at, self.note_scale()) };
        let Some(t) = self.ui.p.todos.get_mut(i) else { return };
        let task = (t.text.clone(), at, t.told);
        t.told = at;
        let t = t.clone();
        let sound = self.ui.tune_of(&t);
        self.save();
        self.trying = false;
        self.put_up(Call { k: 0, at: at * 60 }, now, look, sound);
        self.tasked = Some(task);
    }
    fn note_scale(&self) -> f32 { unsafe { GetDpiForSystem() as f32 / 96.0 * self.ui.scale() } }
    /// The message as it will come, with its sound. A real one that is on the screen stays.
    fn trial(&mut self) {
        if self.note.is_some() && !self.trying { return; }
        let ((d, s), (k, min, early, day)) = (dates::now(), self.ui.sample_of());
        let now = d * 86400 + s;
        self.silence();
        self.trying = true;
        self.announce(Call { k, at: now + early * 60 }, now, day, min);
    }
    /// Puts a message on the screen. `min` is the time that is written on it.
    fn announce(&mut self, c: Call, now: i64, day: i64, min: i64) {
        let look = Look { motion: motion(), ..self.ui.face(c.k, day, min, self.note_scale()) };
        self.put_up(c, now, look, self.ui.p.get(if now >= c.at { "start sound" } else { "sound" }).to_string());
    }
    fn put_up(&mut self, c: Call, now: i64, look: Look, sound: String) {
        self.telling = false;
        // the message of a task that a prayer pushes away comes again afterwards
        if let Some((s, at, before)) = self.tasked.take() { if self.note.as_ref().is_some_and(|n| n.stays()) { if before == at { self.later.push((s, at, now)); } else if let Some(t) = self.ui.p.todos.iter_mut().find(|t| t.text == s && t.told == at) { t.told = before; } } }
        if self.note.take().is_some() { unsafe { let _ = DwmFlush(); let _ = DwmFlush(); } }
        self.note = Note::new(NOTE, c, now, look).ok();
        self.seat();
        if self.note.is_some() {
            self.ui.playing.clear();
            let s = sound::known(&sound).to_string();
            let long = self.listen(&s);
            if let Some(n) = &mut self.note { n.at_least(long.as_secs_f32() * 1000.0); }
            #[cfg(feature = "testing")]
            { let _ = std::fs::write(data::dir().join("sound.txt"), self.player.now()); }
        }
    }
    /// The place of the message: in the corner of the panel, or beside the panel while that is open.
    fn seat(&mut self) {
        let Some(n) = &mut self.note else { return };
        let mut a = RECT::default();
        unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut a as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
        let gap = (GAP * unsafe { GetDpiForSystem() } as f32 / 96.0) as i32;
        let w = n.size().0;
        let panel = self.sheet.as_ref().filter(|_| self.open).map_or(0, |s| s.w + gap);
        let x = if self.ui.p.get("side") == "Left" { a.left + gap + panel } else { a.right - gap - panel - w };
        let y = if self.ui.p.get("remind where") == "Bottom" { a.bottom - gap - n.size().1 } else { a.top + gap };
        n.seat(POINT { x, y }, self.open.then_some(self.hwnd));
        #[cfg(feature = "testing")]
        { let _ = std::fs::write(data::dir().join("note.txt"), n.spots()); }
    }
    fn step_aside(&mut self) { if let Some(n) = &mut self.note { n.aside(); unsafe { let _ = DwmFlush(); let _ = DwmFlush(); } } }
    /// A click on a button of the reminder.
    fn answer(&mut self, p: Press) {
        if self.ui.playing.is_empty() { self.player.stop(); }
        let Some(n) = &mut self.note else { return };
        // a message that was only tried is closed by every button
        if self.trying { return n.leave(); }
        if std::mem::take(&mut self.telling) { n.leave(); if p == Press::Times { self.upgrade(); } return self.ring(); }
        if let Some((s, at, _)) = self.tasked.take() {
            n.leave();
            if p == Press::Times { if let Some(i) = self.ui.p.todos.iter().position(|t| t.text == s && t.told == at) {
                let t = &mut self.ui.p.todos[i];
                if !t.done { t.finish(if t.repeat == 0 { dates::now().0 } else { at.div_euclid(1440) }); }
                self.save();
                if self.open { if self.ui.motion { self.ui.fade = Some((i, 0.0)); } self.redraw(); }
            } }
            if p == Press::Again { let (d, sec) = dates::now(); self.later.push((s, at, d * 86400 + sec - sec % 60 + 600)); }
            return self.ring();
        }
        match p {
            Press::Close => { n.leave(); self.ring(); }
            Press::Again => {
                let (d, s) = dates::now();
                let now = d * 86400 + s;
                // counted from the full minute, like the clock
                self.again = Some((now - now % 60 + if n.started() { 600 } else { 300 }, n.call));
                n.leave();
                self.ring();
            }
            Press::Times => {
                self.note = None;
                if self.ui.setup { self.act(Act::Setup, 0.0); }
                if self.ui.big.is_some() || self.ui.outside { self.act(Act::Small, 0.0); }
                self.ui.tomorrow = false; self.ui.asked = None;
                if self.open { self.redraw(); } else { self.show(); }
                self.ring();
            }
        }
    }

    /// Another kind of glass. The picture behind is only taken when there is none yet.
    fn reglass(&mut self) { self.load_picture(); if !self.ui.solid() && self.glass.is_none() { self.rebuild() } else { self.redraw() } }

    /// Moves a slider to the mouse. It is saved when the button is let go.
    fn drag_to(&mut self, x: f32) {
        let Some(k) = self.drag else { return };
        if k == "order" { self.ui.carry(); return self.redraw(); }
        if k == "part" { self.ui.crop_pull(); return self.redraw(); }
        self.ui.slide(k, x);
        if k == "volume" { self.player.volume(self.ui.volume()); }
        if k == "clear" { self.reglass() } else { self.redraw() }
    }
    fn drop_slider(&mut self) {
        let Some(k) = self.drag.take() else { return };
        if k == "order" { self.ui.drop_carried(); }
        // the part is only saved with Done
        if k == "part" || k == "zoom" { self.ui.crop_drop(); if self.open { self.redraw(); } return; }
        // one hears how loud it is now
        if k == "volume" && !sound::own(&self.ui.playing) { let s = sound::known(self.ui.p.get(self.ui.sound_key())).to_string(); if s != sound::NONE { self.try_out(&s); } }
        self.save();
        if self.open { self.redraw(); }
    }

    /// Makes everything follow the settings again after they were put back.
    fn renew(&mut self, page: usize, city: &str) {
        self.silence();
        self.ui.follow_settings();
        if matches!(page, 0 | 5) { set_autostart(false); self.ui.autostart = autostart(); self.bind_key(); }
        if self.ui.city().key != city { self.ui.weather = None; self.ui.offline = false; self.tried = None; }
        self.save(); self.plan(); self.load_online(true);
        self.rebuild();
    }
    /// A file chosen for the sound of the reminder.
    fn picked(&mut self, file: Option<String>) {
        self.picking = false;
        if let Some(f) = file {
            // a panel that was hidden in the meantime stays silent
            if sound::Player::can(&f) { self.ui.p.keep_sound(&f); let k = self.ui.sound_key(); self.ui.p.set(k, &f); self.save(); if self.open { self.try_out(&f); } }
            else { self.ui.message = tr("This file cannot be played").into(); }
        }
        self.redraw();
    }

    /// A picture chosen for behind the panel: one more, or one that takes the place of the chosen one.
    fn pictured(&mut self, file: Option<String>, change: bool) {
        self.picking = false;
        if let Some(f) = file {
            if std::fs::read(&f).is_ok_and(|b| picture::read(&b, 8, 8).is_ok()) { 
                self.pic = None;
                // one that is there already keeps its part
                let part = self.ui.p.pictures().into_iter().find(|p| p.1 == f).map_or(crop::write(crop::WHOLE), |p| p.0);
                let old = Some(self.ui.p.get("own picture").to_string()).filter(|o| change && !o.is_empty());
                self.ui.p.keep_picture(&f, &part, old.as_deref()); self.ui.set("picture", "Own"); self.save();
            }
            else { self.ui.message = tr("This picture cannot be opened").into(); }
        }
        self.reglass();
    }

    /// Asks only for what is old: the weather after 20 minutes, the holidays after a day. One request at a time.
    fn load_online(&mut self, now: bool) {
        let weather = self.ui.p.on("show weather") && self.ui.weather.as_ref().is_none_or(|w| w.age() > 1200);
        let holidays = data::holidays_due(self.ui.city().land);
        let wait = if now { 15 } else { 60 << self.fails.min(4) };
        self.look_for_news();
        if !(weather || holidays) || self.asking || self.tried.is_some_and(|t| t.elapsed() < Duration::from_secs(wait)) { return; }
        self.asking = true; self.tried = Some(Instant::now());
        let (to, c) = (self.hwnd.0 as isize, self.ui.city());
        std::thread::spawn(move || {
            let mut ok = true;
            if weather { match data::weather(c) { Some(w) => post(to, WEATHER, w), None => ok = false } }
            if holidays { match data::fresh_holidays(c.land) { Some(h) => post(to, HOLIDAYS, (c.land, h)), None => ok = false } }
            unsafe { let _ = PostMessageW(Some(HWND(to as *mut _)), ONLINE, WPARAM(ok as usize), LPARAM(0)); }
        });
    }

    /// Looks for a new version once a day, or after an hour when GitHub did not answer. Also while the panel is hidden.
    fn look_for_news(&mut self) {
        if home::store().is_some() || !self.ui.p.on("updates") || self.ui.update.is_some() || self.look_again.is_some_and(|t| t > Instant::now()) { return; }
        self.look_again = Some(Instant::now() + Duration::from_secs(3600));
        let to = self.hwnd.0 as isize;
        std::thread::spawn(move || if let Some(n) = update::check() { post(to, NEWS, n); });
    }
    /// Tells once about a new version, when nothing else is on the screen.
    fn tell(&mut self) {
        let Some(new) = self.ui.update.as_ref().map(|n| n.version.clone()) else { return };
        if self.ui.p.get("told version") == new || !self.ui.p.on("updates") || self.note.is_some() || remind::away() { return; }
        self.ui.p.set("told version", &new); self.save();
        let look = Look { motion: motion(), ..self.ui.news_face(&new, self.note_scale()) };
        self.trying = false;
        let (d, s) = dates::now();
        self.put_up(Call { k: 0, at: d * 86400 + s }, d * 86400 + s, look, sound::NONE.into());
        self.telling = self.note.is_some();
    }
    /// The first words of a version that was just loaded.
    fn loaded(&mut self) {
        if self.note.is_some() || remind::away() { return; }
        let ((d, s), look) = (dates::now(), Look { motion: motion(), ..self.ui.done_face(self.note_scale()) });
        self.trying = false;
        self.put_up(Call { k: 0, at: d * 86400 + s }, d * 86400 + s, look, sound::NONE.into());
    }
    /// Loads the new version. The panel works on until it is there.
    fn upgrade(&mut self) {
        let Some(new) = self.ui.update.clone().filter(|_| self.ui.updating != 1) else { return };
        self.ui.updating = 1;
        let to = self.hwnd.0 as isize;
        std::thread::spawn(move || { let ok = update::install(&new); unsafe { let _ = PostMessageW(Some(HWND(to as *mut _)), UPDATED, WPARAM(ok as usize), LPARAM(0)); } });
        if self.open { self.redraw(); }
    }

    /// Tries again to read a file that was held by another program. True when everything is there now.
    fn recover(&mut self) -> bool {
        if !self.ui.p.unread || !self.ui.p.recover() { return false; }
        self.ui.follow_settings(); self.bind_key();
        if self.ui.weather.as_ref().is_some_and(|w| w.city != self.ui.city().key) { self.ui.weather = None; }
        true
    }
    fn save(&mut self) { self.recover(); self.ui.message = if self.ui.p.save() { String::new() } else { tr("Could not save. Is the folder read-only?").into() }; }

    /// What is being typed is saved, never lost. Tells which list got a new line at its top.
    fn keep(&mut self) -> Option<bool> {
        let (notes, new) = self.ui.commit()?;
        self.save();
        if !notes { self.ring(); }
        new.then_some(notes)
    }

    fn bind_key(&mut self) {
        unsafe { let _ = UnregisterHotKey(Some(self.hwnd), 1); }
        self.ui.hotkey_ok = true;
        if !self.ui.p.on("key on") { return; }
        // what cannot be read becomes the keys of the first day
        let read = keys::read(self.ui.p.get("key"));
        if read.is_none() { self.ui.p.set("key", "Alt+Shift+C"); }
        let (m, k) = read.unwrap_or((MOD_ALT | MOD_SHIFT, VK_C));
        self.ui.hotkey_ok = unsafe { RegisterHotKey(Some(self.hwnd), 1, m | MOD_NOREPEAT, k.0 as u32) }.is_ok();
    }
    /// No longer waits for new keys: the ones in the settings work again.
    fn deaf(&mut self) { if std::mem::take(&mut self.ui.hearing) { self.bind_key(); } }
    /// A key while new ones are chosen.
    fn hear(&mut self, k: VIRTUAL_KEY) {
        if keys::held(k) { return; }
        let [ctrl, alt, shift] = [VK_CONTROL, VK_MENU, VK_SHIFT].map(|k| unsafe { GetKeyState(k.0 as i32) } < 0);
        if k == VK_ESCAPE { self.ui.message.clear(); self.deaf(); return self.redraw(); }
        match keys::write(ctrl, alt, shift, k, ctrl && alt && keys::writes(k, shift)) {
            Err(why) => self.ui.message = tr(why).into(),
            Ok(v) => {
                let old = self.ui.p.get("key").to_string();
                self.ui.p.set("key", &v); self.taught = Some(Instant::now()); self.deaf();
                // the key has Latin letters, so the direction of the sentence is told
                let own = |s: String| if lang::rtl() { format!("\u{200F}{s}") } else { s };
                // a key that another app holds is not kept: the one before stays in use
                self.ui.message = if self.ui.hotkey_ok { if lang::ar() { format!("\u{200F}{v} جاهز") } else { own(lang::say("{} is ready", &[&v])) } } else { self.ui.p.set("key", &old); self.bind_key(); if lang::ar() { format!("\u{200F}{v} مستعمل في تطبيق آخر") } else { own(lang::say("{} is used by another app", &[&v])) } };
                self.save();
            }
        }
        self.redraw();
    }

    fn act(&mut self, mut a: Act, x: f32) {
        // anything else that is opened ends the choosing
        if !matches!(a, Act::Part(_) | Act::Slide(_) | Act::Slip | Act::Close | Act::Hide) { self.ui.crop = None; }
        if a != Act::Hear { self.deaf(); }
        let was = self.ui.typing;
        // in the small card one can go from a task to a note and keep the words
        let stays = matches!(a, Act::Field | Act::Smile | Act::Emoji(_)) || self.ui.smiling && a == Act::Slip || self.ui.quick.is_some() && matches!(a, Act::Quick(_) | Act::Slip | Act::Plan(_));
        if !stays { if let Some(notes) = self.keep() { a = a.moved(notes); self.ui.over = None; self.ui.fade = None; } }
        self.ui.menu = None; self.ui.ask = None;
        if self.ui.seek && !matches!(a, Act::Field | Act::Seek | Act::Wipe | Act::Slip) { self.ui.search(false); }
        if a != Act::Reset { self.ui.sure = false; }
        self.ui.mark = None;
        // a click anywhere else closes the card of a holiday
        if !matches!(a, Act::Day(_) | Act::Slip) { self.ui.fold(); }
        match a {
            // a new task from the menu of the tray waits until the welcome is over
            Act::Quick(_) | Act::Add(_) if self.ui.greets().is_some() => {}
            Act::Hide => return self.hide(),
            Act::Smile => self.ui.toggle_smiles(),
            Act::Emoji(i) => { self.ui.emote(i); return self.typed(); }
            Act::Pin => { let v = if self.ui.p.on("pinned") { "no" } else { "yes" }; self.ui.p.set("pinned", v); self.save(); }
            Act::Setup => { self.silence(); self.ui.find.clear(); self.ui.flip_setup(); self.ui.sub = 0; self.ui.scroll[1] = 0.0; self.ui.chosen = None; self.ui.message.clear(); }
            Act::Page(n) => { self.silence(); self.ui.find.clear(); self.ui.search(matches!(n, ui::LOCATION | ui::COUNTRY)); self.ui.go_page(n); self.ui.message.clear(); }
            // the mouse moves it, see WM_MOUSEMOVE
            Act::Slide(_) => {}
            Act::Month(n) => self.ui.leaf(n),
            Act::Found(i) => { self.silence(); self.ui.message.clear(); self.ui.open_found(i); }
            Act::Prayer(k) => self.ui.ask_prayer(k),
            Act::Tomorrow => { self.ui.asked = None; self.ui.tomorrow = !self.ui.tomorrow; self.ui.from(Key::Times, 0.0, 200.0); }
            Act::Today => self.ui.today(),
            Act::Day(d) => self.ui.tap(d),
            Act::Pause(i) => { let (d, s) = dates::now(); if let Some(t) = self.ui.p.todos.get_mut(i) { t.pause(d * 1440 + s / 60); t.renew(d); } self.save(); self.ring(); }
            Act::Bell(i) => { if self.ui.bell(i) { self.save(); self.ring(); } }
            Act::Sift(n) => { self.ui.sift = n; self.ui.scroll[3] = 0.0; }
            Act::Plan(ui::Put::Cancel) => self.ui.close_quick(),
            // the first click only asks
            Act::Plan(ui::Put::Remove) if self.ui.plan_sure => { let i = self.ui.plan_of; self.ui.close_quick(); if let Some(i) = i { self.ui.remove(false, i); } self.save(); self.ring(); }
            // one hears what one chooses
            Act::Plan(p @ ui::Put::Tune(_)) => { self.ui.put(p); let s = sound::known(&self.ui.plan.sound).to_string(); self.try_out(&s); }
            Act::Plan(p) => self.ui.put(p),
            Act::Edit(false, i) => { self.ui.message.clear(); self.ui.open_task(i); }
            // a task is always added on its card
            Act::Add(false) => { self.ui.message.clear(); self.ui.open_quick(false); }
            // a second click on the plus only closes the field
            Act::Add(n) => if was != Some((n, None)) || self.ui.big.is_some() { self.ui.find.clear(); self.ui.start(n, None); },
            // the small field has only one line, and room for fewer letters
            Act::Edit(n, i) => { if n && self.ui.big.is_none() && self.ui.p.notes.get(i).is_some_and(|s| s.contains('\n') || s.chars().count() >= ui::SHORT) { self.ui.open_big(true); } self.ui.start(n, Some(i)); }
            Act::Field => { let l = self.laid(); self.ui.click_field(x, self.ui.mouse.1, l); }
            Act::Seek => self.ui.search(true),
            Act::Wipe => { self.ui.find.clear(); self.ui.search(true); self.ui.sought(); }
            Act::Open(n) => self.ui.open_big(n),
            Act::Small => { self.ui.close_outside(); self.ui.close_big(); }
            Act::Outside => self.ui.open_outside(),
            Act::Unfold => self.ui.change(&[Key::Done], 200.0, |u| u.unfolded = !u.unfolded),
            Act::Clear => { self.ui.clear_done(); self.save(); }
            // the mouse carries it, see WM_LBUTTONDOWN
            Act::Grip(_) => {}
            Act::Tab(i) => self.ui.tab = i,
            Act::For(k) => { let v = if self.ui.p.five("remind for")[k] == "yes" { "no" } else { "yes" }; self.ui.p.set_five("remind for", k, v); self.save(); self.plan(); }
            Act::Shift(k, by) => { self.ui.shift(k, by); self.save(); self.plan(); }
            Act::AskReset => { self.ui.sure = true; self.ui.from(Key::Sure, 0.0, 160.0); }
            Act::Never => if self.ui.dialog { self.ui.change(&[Key::Dialog], 140.0, |u| u.dialog = false); },
            Act::AskAll => { self.ui.change(&[Key::Dialog], 200.0, |u| u.dialog = true); }
            Act::Try => return self.trial(),
            Act::Land(l) => { self.ui.land = Some(l); return self.act(Act::Page(ui::LOCATION), 0.0); }
            Act::Hello(n) => { self.ui.hello_to(n); if n == ui::welcome::DONE_HELLO { self.save(); } }
            // only now, and only once
            Act::Locate => if self.ui.here != Here::Busy {
                self.ui.here = Here::Busy; let to = self.hwnd.0 as isize;
                std::thread::spawn({ let code = lang::code(); move || post(to, FOUND, locate::find(code)) });
            },
            Act::Allow => { unsafe { ShellExecuteW(None, w!("open"), w!("ms-settings:privacy-location"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL); } self.ui.here = Here::Idle; }
            Act::Quick(n) => if self.ui.quick.is_some() { if self.ui.plan_of.is_none() { self.ui.quick_to(n); } } else { self.ui.message.clear(); self.ui.open_quick(n); },
            // it was added above, with everything that was being typed
            Act::QuickAdd => {}
            Act::Reset | Act::ResetAll => {
                let (page, city) = (if a == Act::Reset { self.ui.sub } else { 0 }, self.ui.city().key);
                self.ui.sure = false;
                if self.ui.dialog { self.ui.change(&[Key::Dialog], 140.0, |u| u.dialog = false); }
                self.ui.reset(page);
                if matches!(page, 0 | 3 | ui::CALENDAR) { self.ui.settle_in(page != ui::CALENDAR, page != 3); }
                return self.renew(page, city);
            }
            Act::Listen(i) => if let Some(s) = self.ui.p.sounds().get(i) { if self.ui.playing == *s { self.silence() } else if sound::Player::can(s) { self.try_out(s) } else { self.ui.message = tr("This file cannot be played").into(); } },
            Act::Tune(i) => if let Some(s) = self.ui.p.sounds().get(i) { let k = self.ui.sound_key(); self.ui.p.set(k, s); self.save(); self.try_out(s); },
            // only the app forgets it; the file stays where it is
            Act::Untune(i) => if let Some(s) = self.ui.p.sounds().get(i) { if self.ui.playing == *s { self.silence(); } self.ui.p.drop_sound(s); self.save(); },
            Act::Own(i) => { if let Some((part, f)) = self.ui.p.pictures().get(i) { self.ui.p.keep_picture(f, part, None); self.ui.set("picture", "Own"); self.save(); } return self.reglass(); }
            Act::Play(s) => if self.ui.playing == s { self.silence() } else { self.try_out(s) },
            Act::Update => return self.upgrade(),
            Act::File => { self.silence(); self.picking = true; unsafe { let _ = PostMessageW(Some(self.hwnd), PICK, WPARAM(0), LPARAM(0)); } }
            Act::Photo => { self.picking = true; unsafe { let _ = PostMessageW(Some(self.hwnd), PICK, WPARAM(1), LPARAM(0)); } }
            Act::Part("open") => {
                let room = ((WIDTH * self.scale).round() as usize, self.room as usize);
                let (own, at) = (self.ui.p.get("own picture").to_string(), crop::part(self.ui.p.get("own part")));
                self.ui.message.clear();
                match std::fs::read(own).ok().and_then(|f| crop::Crop::new(&f, at, room)) { Some(c) => { self.ui.crop = Some(c); self.ui.turn_page(springs::Way::Fade); } None => self.ui.message = tr("This picture cannot be opened").into() }
            }
            Act::Part("reset") => self.ui.crop_to(|_| crop::WHOLE),
            Act::Part("change") => { self.picking = true; unsafe { let _ = PostMessageW(Some(self.hwnd), PICK, WPARAM(2), LPARAM(0)); } }
            // only the app forgets it; the file stays where it is
            Act::Part("remove") => { let f = self.ui.p.get("own picture").to_string(); self.ui.p.drop_picture(&f); for (k, v) in [("picture", "None"), ("own picture", ""), ("own part", &crop::write(crop::WHOLE))] { self.ui.p.set(k, v); } self.save(); return self.reglass(); }
            Act::Part(k) => if let (Some(c), true) = (&self.ui.crop, k != "drag") {
                if k == "done" { let (s, f) = (crop::write(c.at), self.ui.p.get("own picture").to_string()); self.ui.p.keep_picture(&f, &s, None); self.save(); }
                self.ui.crop = None; self.ui.turn_page(springs::Way::Fade);
            },
            Act::Tick(i) => { if let Some(t) = self.ui.p.todos.get_mut(i) { t.tick(dates::now().0); }
                self.save(); self.ring();
                if self.ui.motion && self.ui.p.todos.len() > i { self.ui.fade = Some((i, 0.0)); }
            }
            Act::Delete(n, i) => { self.ui.remove(n, i); self.save(); }
            Act::Ask(n, i) => { self.ui.ask = Some((n, i)); self.ui.from(Key::Ask, 0.0, 140.0); }
            Act::Close | Act::Slip | Act::Shut => {}
            Act::Flip(k) => { let v = if self.ui.is_on(k) { "no" } else { "yes" }; self.ui.change(&[Key::Switch(k)], 150.0, |u| u.set(k, v)); self.save(); self.load_online(true);
                if k == "focus" && self.ui.bare() && self.ui.big.is_some() { self.ui.close_big(); }
                if k == "glass on" { return self.reglass(); }
                if k == "key on" { self.bind_key(); }
                if k == "remind start" { self.plan(); }
                // with other parts there may be room for another size
                let z = self.scale; self.place(); if self.scale != z { return self.rebuild(); }
            }
            Act::Set(k, v) => {
                self.ui.set(k, v); self.save();
                match k {
                    "side" | "size" => return self.rebuild(),
                    "glass" | "style" | "picture" | "style picture" => return self.reglass(),
                    // the clock takes more room with a picture behind it
                    "look" => { let z = self.scale; self.place(); return if self.scale != z { self.rebuild() } else { self.reglass() }; }
                    "language" => if self.ui.hello.is_some() { self.ui.p.set("names", if lang::local() { "English" } else { "Arabic" }); self.save(); return self.act(Act::Hello(0), 0.0); },
                    "remind" => self.plan(),
                    "sound" | "start sound" | "task sound" => self.try_out(v),
                    "sound for" => self.silence(),
                    "remind where" => if self.note.is_some() { self.step_aside(); self.seat(); },
                    "city" => {
                        self.plan(); self.ui.weather = None; self.ui.offline = false; self.tried = None;
                        self.ui.holidays = data::saved_holidays(self.ui.city().land);
                        self.load_online(true);
                        // at the very first start one goes back to the welcome
                        if self.ui.hello.is_some() { if self.ui.setup { return self.act(Act::Hello(1), 0.0); } return self.redraw(); }
                        return self.act(Act::Page(3), 0.0);
                    }
                    "method" => { self.plan(); return self.act(Act::Page(3), 0.0); }
                    "asr" => self.plan(),
                    _ => {}
                }
            }
            Act::AutoStart => { set_autostart(!self.ui.autostart); let on = autostart(); self.ui.change(&[Key::Switch("auto")], 150.0, |u| u.autostart = on); }
            Act::Hear => if self.ui.hearing { self.deaf(); } else { self.ui.hearing = true; self.ui.message.clear(); unsafe { let _ = UnregisterHotKey(Some(self.hwnd), 1); } },
        }
        self.redraw();
    }

    fn key(&mut self, k: VIRTUAL_KEY) {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        let (typing, big, many) = (self.ui.writing(), self.ui.big, self.ui.many());
        if self.ui.crop.is_some() { if k == VK_ESCAPE && self.drag.is_none() { self.act(Act::Part("cancel"), 0.0); } return; }
        if let Some(n) = self.ui.greets() { match k { VK_ESCAPE => self.hide(), VK_RETURN => self.act(Act::Hello(n + 1), 0.0), _ => {} } return; }
        if self.ui.smiling && k == VK_ESCAPE { self.ui.smiling = false; return self.redraw(); }
        if self.ui.dialog { if k == VK_ESCAPE { self.act(Act::Never, 0.0); } return; }
        if let Some(n) = self.ui.quick {
            match k {
                VK_ESCAPE => { self.ui.close_quick(); return self.redraw(); }
                VK_RETURN => return self.act(Act::QuickAdd, 0.0),
                VK_TAB if !n => { self.ui.field_to(!self.ui.on_note); return self.redraw(); }
                VK_TAB => return self.act(Act::Quick(!n), 0.0),
                VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT => return,
                _ => {}
            }
        } else if ctrl && k == VK_N && big != Some(true) && self.ui.p.on("show notes") { return self.act(Act::Quick(false), 0.0); }
        let line = self.ui.chosen.filter(|_| !typing);
        if self.ui.quick.is_none() && !self.ui.outside && (big.is_some() || !self.ui.setup && self.ui.p.on("show notes") && !self.ui.bare()) {
            match (k, line) {
                (VK_T, _) if ctrl && big != Some(true) && (big.is_some() || !self.ui.bare()) => return self.act(Act::Add(false), 0.0),
                (VK_N, _) if ctrl && big == Some(true) => return self.act(Act::Add(true), 0.0),
                (VK_ESCAPE, _) if self.ui.menu.is_some() || self.ui.ask.is_some() => return self.act(Act::Close, 0.0),
                (VK_RETURN, _) if self.ui.ask.is_some() => { let (n, i) = self.ui.ask.unwrap_or_default(); return self.act(Act::Delete(n, i), 0.0); }
                (VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_TAB, _) if !typing && big.is_none() => {
                    self.ui.menu = None; self.ui.ask = None;
                    self.ui.choose(match k { VK_UP => -1, VK_DOWN => 1, _ => 0 }, matches!(k, VK_LEFT | VK_RIGHT | VK_TAB));
                    return self.redraw();
                }
                (VK_SPACE, Some((false, i))) => return self.act(Act::Tick(i), 0.0),
                (VK_RETURN | VK_F2, Some((n, i))) => return self.act(Act::Edit(n, i), 0.0),
                (VK_DELETE, Some((n, i))) => return self.act(Act::Ask(n, i), 0.0),
                _ => {}
            }
        }
        match k {
            VK_ESCAPE if self.ui.typing.is_some() => self.ui.cancel(),
            VK_ESCAPE if self.ui.seek && !self.ui.find.is_empty() => return self.act(Act::Wipe, 0.0),
            VK_ESCAPE if self.ui.sure => return self.act(Act::Never, 0.0),
            VK_ESCAPE if big.is_some() || self.ui.outside => return self.act(Act::Small, 0.0),
            VK_ESCAPE if self.ui.fold() => {}
            VK_ESCAPE => return if self.ui.setup { self.act(self.ui.way_back(), 0.0) } else if self.ui.p.on("focus") { self.act(Act::Flip("focus"), 0.0) } else { self.hide() },
            VK_PRIOR | VK_NEXT if self.ui.setup || big.is_some() => { let i = if self.ui.setup { 1 } else { 3 }; self.ui.scroll[i] = (self.ui.scroll[i] + if k == VK_NEXT { 300.0 } else { -300.0 }).clamp(0.0, self.ui.limit[i]); return self.redraw(); }
            VK_PRIOR => return self.act(Act::Month(-1), 0.0),
            VK_NEXT => return self.act(Act::Month(1), 0.0),
            _ if !typing => return,
            VK_RETURN if many => self.ui.type_text("\n"),
            // the first city that was found
            VK_RETURN if self.ui.seek => { if self.ui.setup && self.ui.sub == ui::LOCATION && !self.ui.find.trim().is_empty() { if let Some(c) = self.ui.found().first() { return self.act(Act::Set("city", c.key), 0.0); } } if self.ui.setup && self.ui.sub == ui::COUNTRY { if let Some(c) = places::countries(&self.ui.find, "").first() { return self.act(Act::Land(c.land), 0.0); } } }
            // on the big page one can go on with the next task
            VK_RETURN => { let next = big == Some(false) && self.ui.typing == Some((false, None)) && self.ui.field.iter().any(|c| !c.is_whitespace()); self.keep(); if next { self.ui.start(false, None); } }
            VK_UP | VK_DOWN if many => { let l = self.laid(); self.ui.line_up_down(if k == VK_UP { -1.0 } else { 1.0 }, l); }
            VK_BACK => self.ui.back(),
            VK_DELETE => self.ui.delete(),
            // in Arabic words the next letter stands on the left
            VK_LEFT | VK_RIGHT if lang::rtl() && lang::from_right(&self.ui.field.iter().collect::<String>()) => self.ui.walk(k == VK_LEFT),
            VK_LEFT => self.ui.walk(false),
            VK_RIGHT => self.ui.walk(true),
            VK_HOME => while self.ui.caret > 0 && self.ui.field[self.ui.caret - 1] != '\n' { self.ui.caret -= 1; },
            VK_END => while self.ui.caret < self.ui.field.len() && self.ui.field[self.ui.caret] != '\n' { self.ui.caret += 1; },
            VK_V if ctrl => if let Some(s) = clipboard(self.hwnd) { self.ui.type_text(&s) },
            _ => return,
        }
        self.typed();
    }
    /// After a letter: the search follows, and the caret stays in sight.
    fn typed(&mut self) {
        let was = self.ui.find.clone();
        self.ui.smiling = false; self.ui.sought(); self.ui.follow = true;
        if self.ui.find != was && self.ui.setup && self.ui.sub == ui::LOCATION { self.look_for_places(); }
        self.redraw();
    }
    /// Searches the whole world for a city, a moment after the last letter.
    fn look_for_places(&mut self) {
        let n = SEARCH.fetch_add(1, Ordering::Relaxed) + 1;
        let (to, words) = (self.hwnd.0 as isize, self.ui.find.trim().to_string());
        let code = if lang::from_right(&words) && !lang::rtl() { "ar" } else { lang::code() };
        self.ui.places.clear();
        if words.chars().count() < 2 { self.ui.seeking = Seeking::Idle; return; }
        self.ui.seeking = Seeking::Busy;
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(350));
            if SEARCH.load(Ordering::Relaxed) == n { post(to, PLACES, (n, places::find(&words, code))); }
        });
    }
    /// The text of the open field, laid out like on the screen.
    fn laid(&self) -> Option<windows::Win32::Graphics::DirectWrite::IDWriteTextLayout> {
        let pen = self.gfx.start(self.sheet.as_ref()?, self.scale, false).ok()?;
        let l = self.ui.laid(&pen);
        let _ = pen.finish();
        l
    }
}

/// The window of Windows to choose a file: a sound (0), a picture (1) or another picture instead of the chosen one (2).
fn pick(h: HWND, what: usize) -> Option<String> {
    let mut file = [0u16; 1024];
    let (title, filter) = match what {
        1 | 2 => ("Choose a picture", w!("Pictures (jpg, png, webp, bmp)\0*.jpg;*.jpeg;*.png;*.webp;*.bmp\0")),
        _ => ("Choose a sound", w!("Sounds (mp3, wav)\0*.mp3;*.wav\0")),
    };
    let title = HSTRING::from(tr(title));
    let mut o = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: h, lpstrFilter: filter, lpstrFile: windows::core::PWSTR(file.as_mut_ptr()), nMaxFile: file.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()), Flags: OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_EXPLORER, ..Default::default() };
    unsafe { GetOpenFileNameW(&mut o) }.as_bool().then(|| String::from_utf16_lossy(&file[..file.iter().position(|c| *c == 0).unwrap_or(0)]))
}

/// Whether Windows is set to show animations.
fn motion() -> bool {
    let mut on = BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    on.as_bool()
}

fn post<T: Send + 'static>(to: isize, msg: u32, v: T) {
    let p = Box::into_raw(Box::new(v));
    unsafe { if PostMessageW(Some(HWND(to as *mut _)), msg, WPARAM(0), LPARAM(p as isize)).is_err() { drop(Box::from_raw(p)); } }
}

fn clipboard(h: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(h)).ok()?;
        let s = GetClipboardData(13).ok().and_then(|d| {
            let g = HGLOBAL(d.0);
            let p = GlobalLock(g) as *const u16;
            if p.is_null() { return None; }
            let max = GlobalSize(g) / 2;
            let s = std::slice::from_raw_parts(p, max);
            let s = String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(max)]);
            let _ = GlobalUnlock(g);
            Some(s)
        });
        let _ = CloseClipboard();
        s
    }
}

fn autostart() -> bool { if home::store().is_some() { return home::starts(); } unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, AUTO, RRF_RT_REG_SZ, None, None, None).is_ok() } }
fn set_autostart(on: bool) {
    if home::store().is_some() { return home::set_starts(on); }
    unsafe {
        if !on { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, AUTO); return; }
        if let Ok(exe) = std::env::current_exe() { start_with_windows(&exe); }
    }
}
fn start_with_windows(exe: &std::path::Path) {
    unsafe {
        let v: Vec<u16> = format!("\"{}\" --hidden\0", exe.display()).encode_utf16().collect();
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, AUTO, REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32);
    }
}

fn tray_icon(h: HWND, add: bool) {
    unsafe {
        let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: TRAY, ..Default::default() };
        n.hIcon = app_icon();
        for (a, b) in n.szTip.iter_mut().zip("Sidenly".encode_utf16()) { *a = b; }
        let _ = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &n);
    }
}

fn app_icon() -> HICON {
    unsafe {
        let me: Option<HINSTANCE> = GetModuleHandleW(None).ok().map(Into::into);
        LoadIconW(me, PCWSTR(1 as *const u16)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default()
    }
}

/// Opens the menu of the tray icon next to the mouse.
fn tray_menu() {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    with(|a| {
        a.menu = None;
        let z = unsafe { GetDpiForSystem() } as f32 / 96.0 * a.ui.scale();
        a.menu = tray::Menu::new(&a.ui, z, motion() && !a.ui.calm()).and_then(|mut m| m.open(MENU, p).map(|_| m)).ok();
    });
}
fn picked_in_menu(c: tray::Pick) {
    // off the screen first: the panel takes a picture of what is behind it
    with(|a| a.menu = None);
    unsafe { let _ = DwmFlush(); let _ = DwmFlush(); }
    match c {
        tray::Pick::Show => { with(|a| if a.open { a.hide() } else { a.show() }); }
        tray::Pick::Settings => { with(|a| { a.show(); if !a.ui.setup { a.act(Act::Setup, 0.0) } }); }
        tray::Pick::Quit => unsafe { PostQuitMessage(0) },
    }
}
/// The window of that menu.
extern "system" fn menuproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let menu = |f: &mut dyn FnMut(&mut tray::Menu, &Ui) -> Option<tray::Pick>| {
        let c = with(|a| a.menu.as_mut().filter(|m| m.hwnd == h).and_then(|m| f(m, &a.ui))).flatten();
        if let Some(c) = c { picked_in_menu(c); }
    };
    let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        WM_TIMER if wp.0 == 2 => { with(|a| if a.menu.as_mut().is_some_and(|m| m.hwnd == h && m.frame(&a.ui)) { a.menu = None; }); }
        WM_TIMER => menu(&mut |m, _| { m.watch(); None }),
        WM_MOUSEMOVE => {
            menu(&mut |m, ui| { m.point(ui, x, y); None });
            unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }); }
        }
        WM_MOUSELEAVE => menu(&mut |m, _| { m.away(); None }),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN => menu(&mut |m, ui| { m.point(ui, x, y); m.press(); None }),
        WM_LBUTTONUP | WM_RBUTTONUP => menu(&mut |m, _| m.release()),
        WM_KEYDOWN => menu(&mut |m, _| m.key(VIRTUAL_KEY(wp.0 as u16))),
        // something else was chosen: the menu goes
        WM_ACTIVATE if wp.0 & 0xFFFF == 0 => menu(&mut |m, _| { m.leave(); None }),
        WM_CLOSE => menu(&mut |m, _| { m.leave(); None }),
        WM_SETCURSOR => { unsafe { SetCursor(LoadCursorW(None, IDC_ARROW).ok()); } return LRESULT(1); }
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // in Arabic the panel is turned around: places are counted from the right
    let xy = |a: &App| (if lang::rtl() { WIDTH - (lp.0 & 0xFFFF) as i16 as f32 / a.scale } else { (lp.0 & 0xFFFF) as i16 as f32 / a.scale }, ((lp.0 >> 16) & 0xFFFF) as i16 as f32 / a.scale);
    match msg {
        WM_HOTKEY => { with(|a| if a.taught.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {} else if a.open { a.hide() } else { a.show() }); }
        // From the Dock or the tray: that click already took the focus and hid an open panel, so it meant "hide".
        home::QUIT => unsafe { PostQuitMessage(0) },
        TOGGLE => { with(|a| if a.open { a.hide() } else if a.hidden.is_none_or(|t| t.elapsed() > Duration::from_millis(700)) { a.show() }); }
        TRAY => match lp.0 as u32 & 0xFFFF {
            WM_LBUTTONUP => return wndproc(h, TOGGLE, wp, lp),
            WM_RBUTTONUP => tray_menu(),
            _ => {}
        },
        WM_ACTIVATE if wp.0 & 0xFFFF == 0 => unsafe { let _ = PostMessageW(Some(h), LEFT, WPARAM(0), LPARAM(0)); },
        LEFT => { with(|a| { if a.ui.hearing && unsafe { GetForegroundWindow() } != h { a.deaf(); a.redraw(); } if a.open && !a.picking && !a.ui.p.on("pinned") && unsafe { GetForegroundWindow() } != h && a.shown.elapsed() > Duration::from_millis(50) { a.hide() } }); }
        WEATHER => { let w = *unsafe { Box::from_raw(lp.0 as *mut data::Weather) }; with(|a| if w.city == a.ui.city().key { w.keep(); a.ui.weather = Some(w); a.redraw(); }); }
        // the request is over. Without internet the panel stays as it is and asks again later, less and less often
        ONLINE => { with(|a| {
            a.asking = false; a.fails = if wp.0 == 1 { 0 } else { a.fails + 1 }; a.ui.offline = a.fails > 0;
            // the city was changed while the last request was on its way
            if a.fails == 0 && a.tried.is_none() { a.load_online(true); }
            a.redraw();
            if a.open && a.tried.is_none() { a.load_online(true); }
        }); }
        NEWS => { let n = *unsafe { Box::from_raw(lp.0 as *mut Option<update::New>) }; with(|a| {
            a.look_again = Some(Instant::now() + Duration::from_secs(86400));
            if n.is_some() { a.ui.update = n; a.tell(); if a.open { a.redraw(); } }
            #[cfg(feature = "testing")]
            if data::dir().join("upgrade").exists() { a.upgrade(); }
        }); }
        UPDATED => { with(|a| {
            if wp.0 == 1 { a.renewed = true; a.keep(); unsafe { PostQuitMessage(0); } } else { a.ui.updating = 2; if a.open { a.redraw(); } }
        }); }
        HOLIDAYS => { let (land, d) = *unsafe { Box::from_raw(lp.0 as *mut (&'static str, data::Holidays)) }; with(|a| if land == a.ui.city().land { a.ui.holidays = d; a.redraw(); }); }
        FOUND => { let v = *unsafe { Box::from_raw(lp.0 as *mut Option<(String, bool)>) }; with(|a| if a.ui.here == Here::Busy {
            a.ui.here = v.and_then(|(k, guess)| Some(Here::Found(places::known(&k)?.key, guess))).unwrap_or(Here::Failed);
            // at the first start it is taken at once: one sees it there, and can still change it
            if let (Some(_), Here::Found(k, _)) = (a.ui.greets(), a.ui.here) { a.ui.here = Here::Idle; a.act(Act::Set("city", k), 0.0); }
            a.redraw();
        }); }
        PLACES => { let (n, found) = *unsafe { Box::from_raw(lp.0 as *mut (u32, Option<Vec<String>>)) }; with(|a| if n == SEARCH.load(Ordering::Relaxed) {
            a.ui.seeking = if found.is_some() { Seeking::Done } else { Seeking::Failed };
            a.ui.places = found.unwrap_or_default().iter().filter_map(|k| places::known(k)).collect(); a.redraw();
        }); }
        WM_TIMER if wp.0 == 2 => { with(|a| a.frame()); }
        PICK => { let f = pick(h, wp.0); with(|a| match wp.0 { n @ (1 | 2) => a.pictured(f, n == 2), _ => a.picked(f) }); }
        WM_TIMER if wp.0 == 4 => { with(|a| if a.player.left().is_zero() { unsafe { let _ = KillTimer(Some(h), 4); } a.player.stop(); if !a.ui.playing.is_empty() { a.ui.playing.clear(); a.redraw(); } } else if a.player.fades() { a.player.fade(a.ui.volume()); unsafe { SetTimer(Some(h), 4, 50, None); } }); }
        WM_ENDSESSION if wp.0 != 0 => { with(|a| a.keep()); }
        WM_TIMER if wp.0 == 3 => { with(|a| a.ring()); }
        WM_TIMECHANGE => { with(|a| a.ring()); }
        WM_POWERBROADCAST => { with(|a| a.ring()); return LRESULT(1); }
        WM_TIMER => { with(|a| {
            // if the panel never got the keyboard, a change of window still hides it
            let front = unsafe { GetForegroundWindow() };
            if front == h { a.over = h; } else if front != a.over && !front.is_invalid() && !a.picking && !a.ui.p.on("pinned") { return a.hide(); } let s = a.ui.stamp(); if s != a.stamp { if s.0 != a.stamp.0 { a.ui.today(); } a.redraw(); a.load_online(false); } }); }
        // the automatic tests mark their own moves, so the real mouse cannot disturb them
        #[cfg(feature = "testing")]
        WM_MOUSEMOVE if wp.0 & 0x1000 == 0 => {}
        WM_MOUSEMOVE => { with(|a| {
            a.ui.mouse = xy(a);
            if a.drag.is_some() { return a.drag_to(a.ui.mouse.0); }
            // what is under the mouse changes little by little, or at once when Windows shows no animations
            a.ui.near_icon();
            if a.ui.aim() { if !a.ui.motion { a.redraw(); } }
            a.run();
            #[cfg(not(feature = "testing"))]
            unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }); }
        }); }
        WM_MOUSELEAVE => { with(|a| { a.ui.mouse = (-1.0, -1.0); if a.ui.aim() { a.redraw(); } a.run(); }); }
        WM_RBUTTONUP => { with(|a| {
            if a.ui.quick.is_some() { return; }
            let (x, y) = xy(a);
            let line = match a.ui.hit(x, y).map(|h| h.act.clone()) { Some(Act::Edit(n, i) | Act::Ask(n, i)) => Some(Act::Edit(n, i)), Some(Act::Tick(i)) => Some(Act::Edit(false, i)), _ => None };
            // what was being typed is kept first; that can move the line one place down
            let line = match (a.keep(), line) { (Some(n), Some(l)) => Some(l.moved(n)), (_, l) => l };
            a.ui.ask = None; a.ui.fold();
            a.ui.menu = match line { Some(Act::Edit(n, i)) => { a.ui.from(Key::Menu, 0.0, 120.0); Some((x, y, n, i)) } _ => None };
            a.redraw();
        }); }
        WM_LBUTTONDOWN => { with(|a| { let (x, y) = xy(a);
            a.ui.chosen = None; a.ui.mouse = (x, y);
            let Some(mut c) = a.ui.hit(x, y).map(|h| h.act.clone()) else { return a.act(Act::Close, x) };
            // on the panel a click on a card or a line opens the big page, but first it ends what is open there
            if a.ui.big.is_none() && a.ui.menu.is_none() { if let Act::Open(n) | Act::Edit(n, _) = c { c = if a.ui.typing.is_some() || a.ui.ask.is_some() { Act::Close } else { Act::Open(n) }; } }
            a.ui.press(&c);
            match c { Act::Part("drag") => { a.ui.crop_take(); a.drag = Some("part"); a.redraw(); } Act::Slide(k) => { a.drag = Some(k); a.drag_to(x); } Act::Grip(i) => { a.ui.grab(i); a.drag = Some("order"); a.redraw(); } c => a.act(c, x) }
        });
            // while a slider is held, the mouse may leave the panel
            if with(|a| a.drag.is_some()) == Some(true) { unsafe { SetCapture(h); } }
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => { with(|a| a.drop_slider()); if msg == WM_LBUTTONUP { unsafe { let _ = ReleaseCapture(); } } }
        WM_MOUSEWHEEL => { with(|a| {
            let up = ((wp.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            if a.ui.dialog || a.ui.quick.is_some() || a.drag.is_some() { return; }
            if a.ui.crop.is_some() { a.ui.crop_to(|p| (p.0, p.1, p.2 * 1.1f32.powf(up))); return a.redraw(); }
            let over_days = a.ui.home_now() && matches!(a.ui.hit(a.ui.mouse.0, a.ui.mouse.1).map(|h| &h.act), Some(Act::Day(_) | Act::Slip));
            if over_days { return a.act(Act::Month(if up > 0.0 { -1 } else { 1 }), 0.0); }
            // the list under the mouse: tasks on the left, notes on the right
            let i = if a.ui.setup { 1 } else if a.ui.big.is_some() || a.ui.outside { 3 } else if a.ui.mouse.0 > WIDTH / 2.0 { 2 } else { 0 };
            a.ui.scroll[i] = (a.ui.scroll[i] - up * 60.0).clamp(0.0, a.ui.limit[i]);
            a.redraw();
        }); }
        WM_SETCURSOR => {
            if with(|a| matches!(a.ui.hit(a.ui.mouse.0, a.ui.mouse.1), Some(ui::Hit { act: Act::Part("drag"), .. }))) == Some(true) { unsafe { SetCursor(LoadCursorW(None, IDC_SIZEALL).ok()); } return LRESULT(1); }
            let hand = with(|a| a.ui.hit(a.ui.mouse.0, a.ui.mouse.1).filter(|h| h.act != Act::Slip && h.act != Act::Close || a.ui.ask.is_some()).map(|h| a.ui.menu.is_some() || !(matches!(h.act, Act::Field | Act::Seek) || a.ui.big.is_some() && matches!(h.act, Act::Edit(true, _))))).flatten();
            unsafe { SetCursor(LoadCursorW(None, match hand { Some(true) => IDC_HAND, Some(false) => IDC_IBEAM, None => IDC_ARROW }).ok()); }
            return LRESULT(1);
        }
        // with Alt held the keys come another way; Windows must not open a menu for them
        WM_KEYDOWN | WM_SYSKEYDOWN if with(|a| a.ui.hearing) == Some(true) => { with(|a| a.hear(VIRTUAL_KEY(wp.0 as u16))); }
        WM_SYSKEYUP if with(|a| a.ui.hearing) == Some(true) => {}
        WM_SYSCHAR => {}
        WM_KEYDOWN => { with(|a| a.key(VIRTUAL_KEY(wp.0 as u16))); }
        WM_CHAR => { with(|a| if a.ui.writing() {
            thread_local!(static HALF: std::cell::Cell<u16> = const { std::cell::Cell::new(0) });
            let c = wp.0 as u16;
            if (0xD800..0xDC00).contains(&c) { return HALF.set(c); }
            let s = String::from_utf16_lossy(&if (0xDC00..0xE000).contains(&c) { vec![HALF.take(), c] } else { vec![c] });
            if !s.contains(char::is_control) { a.ui.type_text(&s); a.typed(); }
        }); }
        WM_CLOSE => { with(|a| a.hide()); }
        WM_DISPLAYCHANGE => { with(|a| if a.open { a.rebuild() } else { a.step_aside(); a.seat() }); }
        _ => {
            if msg != 0 && with(|a| a.taskbar_msg == msg) == Some(true) { tray_icon(h, true); }
            return unsafe { DefWindowProcW(h, msg, wp, lp) };
        }
    }
    LRESULT(0)
}

/// The window of the reminder. It never takes the keyboard from what one is doing.
extern "system" fn noteproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let note = |f: &mut dyn FnMut(&mut Note)| { with(|a| if let Some(n) = a.note.as_mut().filter(|n| n.hwnd == h) { f(n) }); };
    let (x, y) = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER if wp.0 == 2 => { with(|a| if a.note.as_mut().is_some_and(|n| n.hwnd == h && n.frame()) { a.note = None; a.tasked = None; a.telling = false; }); }
        WM_TIMER => { let (d, s) = dates::now(); note(&mut |n| n.count(d * 86400 + s)); }
        #[cfg(feature = "testing")]
        WM_MOUSEMOVE if wp.0 & 0x1000 == 0 => {}
        WM_MOUSEMOVE => {
            note(&mut |n| n.point(x, y));
            #[cfg(not(feature = "testing"))]
            unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }); }
        }
        WM_MOUSELEAVE => note(&mut |n| n.away()),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => note(&mut |n| { n.point(x, y); n.press() }),
        WM_LBUTTONUP => { with(|a| if let Some(p) = a.note.as_mut().filter(|n| n.hwnd == h).and_then(|n| n.release()) { a.answer(p) }); }
        WM_SETCURSOR => {
            let hand = with(|a| a.note.as_ref().is_some_and(|n| n.hand())) == Some(true);
            unsafe { SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok()); }
            return LRESULT(1);
        }
        WM_CLOSE => note(&mut |n| n.leave()),
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

fn main() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if home::settle() { return Ok(()); }
        // started by the last version, which is still closing
        let fresh = std::env::args().any(|a| a == "--updated");
        if fresh { for _ in 0..100 { if FindWindowW(CLASS, None).is_err() { break; } std::thread::sleep(Duration::from_millis(100)); } }
        if home::store().is_none() { update::tidy(); }
        // already running: starting it again (a click on its Dock icon) shows or hides the panel
        if let Ok(h) = FindWindowW(CLASS, None) {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            return PostMessageW(Some(h), TOGGLE, WPARAM(0), LPARAM(0));
        }
        let me: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: me, lpszClassName: CLASS, hIcon: app_icon(), ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(noteproc), hInstance: me, lpszClassName: NOTE, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(menuproc), hInstance: me, lpszClassName: MENU, ..Default::default() });
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, CLASS, w!("Sidenly"), WS_POPUP, 0, 0, 10, 10, None, None, Some(me), None)?;
        // the very first start begins with a welcome
        let first = !data::dir().join("settings.txt").exists();
        let mut ui = Ui::new(data::Prefs::load());
        if first && !ui.p.unread { ui.hello = Some(0);
            // the first city of the country Windows is set to, until one chooses
            if let Some(c) = locate::country().and_then(|l| places::country(&l)).filter(|c| c.land != ui.city().land).and_then(|c| c.cities.first()) { ui.set("city", c.key); }
            // it speaks the language of Windows from the first moment, also in the names of the prayers
            if let Some(l) = lang::of_windows() { ui.p.set("language", l); ui.follow_settings(); if lang::local() { ui.p.set("names", "English"); } } }
        let mut app = App { taught: None, hwnd, ui, gfx: Gfx::new()?, sheet: None, scene: None, glass: None, base: None, before: None, look: None, pos: POINT::default(), scale: 1.0, room: 0, open: false, shown: Instant::now(), hidden: None,
            asking: false, tried: None, fails: 0, stamp: (0, 0), taskbar_msg: RegisterWindowMessageW(&HSTRING::from("TaskbarCreated")), over: HWND::default(), moving: None, owed: false, painted: Instant::now(), drag: None, note: None, menu: None, again: None, said: None, looked: 0, player: sound::Player::default(), tasked: None, later: vec![], telling: false, look_again: None, renewed: false, picking: false, trying: false, pic: None, foot: 0, before_foot: 0, iced: Instant::now() };
        app.ui.autostart = autostart();
        if let Some([now, at, k, phase]) = std::fs::read_to_string(data::dir().join("reminded.txt")).ok().and_then(|t| <[i64; 4]>::try_from(t.split_whitespace().filter_map(|w| w.parse().ok()).collect::<Vec<i64>>()).ok()) { app.looked = now; app.said = Some((at, k as usize, phase as u8)); }
        app.bind_key();
        APP.with(|a| *a.borrow_mut() = Some(app));
        tray_icon(hwnd, true);
        if !std::env::args().any(|a| a == "--hidden") && !home::by_windows() || with(|a| a.ui.p.on("start show")) == Some(true) { with(|a| a.show()); }
        with(|a| a.ring());
        if fresh { with(|a| a.loaded()); }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        with(|a| { a.keep(); a.player.stop(); });
        tray_icon(hwnd, false);
        // let go of the drawing parts now: left to the end of the thread, Direct2D is gone before them and Windows calls it a crash
        let app = APP.with(|a| a.borrow_mut().take());
        let renewed = app.as_ref().is_some_and(|a| a.renewed);
        drop(app);
        if renewed { if let Ok(me) = std::env::current_exe() { let _ = std::process::Command::new(me).arg("--updated").spawn(); } }
        Ok(())
    }
}
