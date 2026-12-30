//! The small card to write a note from anywhere, and the page of a task: its words, its day and time, when it comes back, its message and its sound.
//! Every part is one line with what is chosen; a click on it shows the choices.
use super::*;
use crate::{remind::{self, Look, Paper}, sound, tasks::REPEATS};

/// What can be done on the page of a task: going to the title or the notes, unfolding a part, a day, another month, the time on or off, a later or an earlier one, how it comes back, a day of the week, how early the message comes, its sound, deleting, and closing without keeping anything.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Put { Field(bool), Fold(u8), Day(Option<i64>), Leaf(i32), Timed, Move(i64), Kind(u8), On(u8), Early(Option<i64>), Tune(usize), Remove, Cancel }

/// The height of a part with one line, of a line with a choice, and of what can be unfolded: the days of a month, the time, the days of the week.
const LINE: f32 = 42.0;
const PICK: f32 = 33.0;
const DATE: f32 = 238.0;
const TIME: f32 = 48.0;
const WEEK: f32 = 42.0;
/// The parts above the first one that unfolds: the name of the page, the title and the notes. And the buttons at the end.
const HEAD: f32 = EDGE + 48.0 + 44.0 + 8.0 + 58.0 + 8.0;
const FOOT: f32 = 68.0;
/// The ways to come back and the messages in their lists; what older tasks have besides is shown and kept.
const KINDS: [u8; 5] = [0, 1, 2, 4, 6];
const TELL: [Option<i64>; 5] = [None, Some(0), Some(5), Some(10), Some(30)];
/// Where the words of a line begin.
const NEXT: f32 = PAD + 28.0;
const NOTE_HIGH: f32 = 156.0;

/// A day in a few words.
pub(super) fn day_word(d: i64, today: i64, long: bool) -> String {
    match d - today { 0 => return tr("Today").into(), 1 => return tr("Tomorrow").into(), -1 => return tr("Yesterday").into(), _ => {} }
    let ((y, m, n), name) = (from_days(d), day_name(d));
    let name = if long { name } else { day_short(d) };
    if (2..7).contains(&(d - today)) { return name.into(); }
    let date = with_month(n, month_short(m));
    let date = if y == from_days(today).0 { date } else { with_year(&date, y) };
    if lang::now() == 0 { format!("{name}, {date}") } else { with_day(name, &date) }
}
fn early_word(n: Option<i64>) -> String {
    match n { None => tr("Off").into(), Some(0) => tr("At task time").into(), Some(n) => if ar() { format!("قبل {}", lang::minutes(n)) } else { lang::say("{} minutes before", &[&n.to_string()]) } }
}

impl Ui {
    pub fn open_quick(&mut self, notes: bool) {
        self.search(false);
        self.plan = Todo::default(); self.plan_of = None; self.plan_row = 0; self.plan_was = 0; self.plan_sure = false; self.spare.clear(); self.on_note = false;
        self.quick = Some(notes); self.find.clear();
        self.anims.retain(|a| a.key != Key::Fold);
        self.from(Key::Quick, 0.0, 120.0);
    }
    pub fn open_task(&mut self, i: usize) {
        let Some(t) = self.p.todos.get(i).cloned() else { return };
        self.open_quick(false);
        self.field = t.text.chars().collect(); self.caret = self.field.len(); self.laid.take();
        self.spare = t.note.chars().collect();
        self.plan = t; self.plan_of = Some(i);
    }
    /// Closes it without adding anything.
    pub fn close_quick(&mut self) { self.quick = None; self.plan_of = None; self.spare.clear(); self.on_note = false; self.smiling = false; self.field.clear(); self.caret = 0; self.laid.take(); }
    /// From a task to a note and back.
    pub fn quick_to(&mut self, notes: bool) { self.field_to(false); self.quick = Some(notes); }
    /// Gives the keyboard to the title or to the notes of a task.
    pub fn field_to(&mut self, note: bool) {
        self.smiling = false;
        if self.on_note == note { return; }
        std::mem::swap(&mut self.field, &mut self.spare); self.on_note = note; self.caret = self.field.len(); self.laid.take();
    }

    /// The sounds one can choose for a task: none, those of the app, and the first of one's own.
    pub fn tunes(&self) -> Vec<String> { [sound::NONE].into_iter().chain(sound::names()).map(String::from).chain(self.p.sounds().into_iter().take(9)).collect() }
    /// The sound of a task.
    pub fn tune_of(&self, t: &Todo) -> String { if t.sound.is_empty() { self.p.get("task sound").into() } else { t.sound.clone() } }
    /// The room one part takes when it is unfolded.
    fn inside(&self, k: u8) -> f32 {
        match k {
            1 => DATE, 2 if self.plan.time.is_some() => TIME,
            3 => PICK * 5.0 + 8.0 + if self.plan.weekly() { WEEK } else { 0.0 },
            4 => PICK * 5.0 + 8.0, 5 => 33.0 * self.tunes().len().div_ceil(3) as f32 + 8.0, _ => 0.0,
        }
    }
    /// How much of it shows now: one opens while the one before closes.
    fn shown(&self, k: u8) -> f32 { let t = self.eased(Key::Fold); self.inside(k) * if k == self.plan_row { t } else if k == self.plan_was { 1.0 - t } else { 0.0 } }
    /// The height the page or the card needs.
    pub(super) fn card_high(&self) -> f32 {
        if self.quick != Some(false) { return NOTE_HIGH; }
        HEAD + 5.0 * LINE + 24.0 + self.inside(self.plan_row) + 24.0 + FOOT
    }
    fn unfold(&mut self, k: u8) { if k != self.plan_row { self.plan_was = self.plan_row; self.plan_row = k; self.from(Key::Fold, 0.0, 180.0); } }

    pub fn put(&mut self, p: Put) {
        let (d, s) = now();
        self.plan_sure = p == Put::Remove;
        let t = &mut self.plan;
        let timed = |t: &mut Todo| if t.time.is_none() {
            // the next full hour; late in the evening tomorrow morning
            t.day.get_or_insert(if s / 3600 < 23 { d } else { d + 1 });
            t.time = Some(if t.day == Some(d) { ((s / 3600 + 1) * 60).min(1435) } else { 540 });
        };
        match p {
            Put::Field(n) => self.field_to(n),
            Put::Fold(k) => {
                if k == 1 { let (y, m, _) = from_days(self.plan.due(d).unwrap_or(d).max(d)); self.plan_month = (y, m); }
                self.unfold(if self.plan_row == k { 0 } else { k });
            }
            Put::Leaf(n) => { let m = dates::add_months(self.plan_month.0, self.plan_month.1, n); let (y, a, _) = from_days(d); if m >= (y, a) { self.plan_month = m; } }
            // without a day it has no time, no message and comes only once
            Put::Day(None) => { *t = Todo { done: t.done, sound: std::mem::take(&mut t.sound), ..Default::default() }; self.unfold(0); }
            Put::Day(v) => { t.day = v; if t.days.count_ones() < 2 { t.days = 0; } self.unfold(0); }
            Put::Timed => if t.time.is_some() { (t.time, t.early) = (None, None); if self.plan_row == 2 { self.unfold(0); } } else { timed(t); self.unfold(2); },
            // the minutes go round without touching the hour, and the hour without touching the day
            Put::Move(n) => if let Some(m) = &mut t.time { *m = if n.abs() < 60 { *m / 60 * 60 + if *m % 5 == 0 { *m % 60 + n } else if n > 0 { *m % 60 / 5 * 5 + 5 } else { *m % 60 / 5 * 5 }.rem_euclid(60) } else { (*m + n).rem_euclid(1440) }; },
            Put::Kind(k) => { t.repeat = k; if k > 0 { t.day.get_or_insert(d); } if !t.weekly() { t.days = 0; self.unfold(0); } }
            // at least one day stays
            Put::On(k) => { let new = t.week() ^ (1 << k); if new > 0 { t.days = new; } }
            Put::Early(n) => { if n.is_some() { timed(t); } t.early = n; self.unfold(0); }
            Put::Tune(i) => { let s = self.tunes().get(i).cloned(); if let Some(s) = s { self.plan.sound = s; } }
            Put::Remove | Put::Cancel => {}
        }
    }
    /// A click on the bell of a task. Without a time it needs its page first.
    pub fn bell(&mut self, i: usize) -> bool {
        let (d, s) = now();
        let Some(t) = self.p.todos.get_mut(i) else { return false };
        if t.early.is_some() { t.early = None; return true; }
        if t.time.is_none() { self.open_task(i); self.unfold(4); return false; }
        (t.early, t.told) = (Some(0), t.told.max(d * 1440 + s / 60));
        true
    }
    /// The task as it was set on the card.
    pub(super) fn planned(&self) -> Todo {
        let ((d, s), mut t) = (now(), self.plan.clone());
        t.note = self.spare.iter().collect::<String>().trim().to_string();
        let was = self.plan_of.and_then(|i| self.p.todos.get(i));
        let same = was.is_some_and(|w| (w.repeat, w.days, w.day) == (t.repeat, t.days, t.day));
        if !same {
            // it begins on a day it really comes
            if t.repeat > 0 { t.day = t.next(t.day.unwrap_or(d).max(d)); }
            t.last = if t.done { d } else { 0 };
        } else if let Some(w) = was { (t.done, t.last, t.told) = (w.done, w.last.max(t.last), w.told.max(t.told)); }
        // what lies behind is not told
        if !same || was.is_some_and(|w| (w.time, w.early) != (t.time, t.early)) { t.told = if t.early.is_some() { d * 1440 + s / 60 } else { 0 }; }
        t.renew(d);
        t
    }

    pub(super) fn draw_quick(&mut self, pen: &Pen) {
        match self.quick { Some(true) => self.draw_card(pen), Some(false) => self.draw_task(pen), None => {} }
    }
    fn draw_card(&mut self, pen: &Pen) {
        let k = self.eased(Key::Quick);
        let all = r(0.0, 0.0, WIDTH, self.height);
        let a = r(PAD - 13.0, ((self.height - NOTE_HIGH) / 2.0 - 30.0).max(EDGE), IN + 26.0, NOTE_HIGH);
        self.hits.clear(); self.cards.clear();
        // a click beside it keeps what was written, like everywhere else
        self.hits.push(Hit { at: all, act: Act::Close, tip: "" });
        self.hits.push(Hit { at: a, act: Act::Slip, tip: "" });
        pen.fill(all, self.round(18.0), C(0xFF000000).alpha(if self.pale() { 0.3 } else { 0.55 } * k));
        let v = pen.veil(a.grow(14.0), k);
        for d in 1..=12 { let d = d as f32; let t = 1.0 - d / 13.0; pen.line(a.grow(d), self.round(14.0 + d), C(0xFF000000).alpha(0.2 * t * t), 1.0); }
        pen.fill(a, self.round(14.0), self.over_back());
        self.edged(pen, a, self.round(14.0), 0.03, 0.40);
        self.parted(pen, a.y + 12.0, &all, &["Task", "Note"], |i| i == 1, |i| Act::Quick(i == 1));
        self.typing_box(pen, r(PAD - 1.0, a.y + 56.0, IN + 2.0, 42.0), "New note");
        let low = a.y + a.h - 47.0;
        let w = (pen.width(tr("Add"), f(14.0)) + 40.0).max(78.0);
        self.chip(pen, r(PAD + IN + 1.0 - w, low, w, 34.0), &all, "Add", true, true, Act::QuickAdd);
        pen.text(tr("Enter to add, Esc to close"), r(PAD + 2.0, low, IN, 34.0), f(13.0), self.soft(), Al::Left);
        pen.unveil(v);
    }

    fn plate(&self) -> C { self.worn().map_or(shade(0x10), |s| C(s.card)) }
    /// The plate of one part.
    fn slab(&self, pen: &Pen, a: R, open: bool) {
        pen.fill(a, self.round(12.0), self.plate());
        if open { let h = r(a.x, a.y, a.w, LINE); pen.clip(h); pen.fill(r(a.x, a.y, a.w, LINE + 14.0), self.round(12.0), self.tone().alpha(0.18)); pen.unclip(); }
        pen.line(a, self.round(12.0), if open { self.tone().alpha(0.6) } else { shade(0x22) }, 1.0);
    }
    /// The line of a part: its sign, its name and what is chosen.
    fn part_line(&mut self, pen: &Pen, y: f32, icon: &str, name: &str, value: &str, k: u8, view: &R) {
        let (b, act, open) = (r(EDGE + 4.0, y + 4.0, CARD - 8.0, LINE - 8.0), Act::Plan(Put::Fold(k)), self.plan_row == k);
        let warm = self.warm(&act).min(1.0);
        pen.fill(b, self.round(8.0), shade(0x17).seen(warm));
        pen.icon(icon, PAD - 1.0, y + 12.0, 18.0, if open { self.tone() } else { self.soft().mix(letter(), 0.4) });
        let n = pen.text(tr(name), r(NEXT, y - 0.5, IN, LINE), if open { semi(14.0) } else { f(14.0) }, letter(), Al::Left);
        pen.short(value, r(NEXT + n + 12.0, y - 0.5, PAD + IN - 24.0 - NEXT - n - 12.0, LINE), f(14.0), self.soft().mix(letter(), if open { 1.0 } else { warm }), Al::Right);
        pen.icon(if open { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT }, PAD + IN - 16.0, y + 13.0, 16.0, self.soft());
        self.hits.push(Hit { at: b.both(view), act, tip: "" });
    }
    /// One choice of a list, with a round mark before it.
    fn choice_line(&mut self, pen: &Pen, y: f32, s: &str, on: bool, act: Act, view: &R) {
        let b = r(EDGE + 8.0, y, CARD - 16.0, PICK - 2.0);
        let warm = self.warm(&act).min(1.0);
        pen.fill(b, self.round(8.0), if on { self.tone().alpha(0.16) } else { shade(0x17).seen(warm) });
        let (x, m) = (PAD + 16.0, b.y + b.h / 2.0);
        if on { pen.fill(r(x - 8.0, m - 8.0, 16.0, 16.0), 8.0, self.accent()); pen.fill(r(x - 3.0, m - 3.0, 6.0, 6.0), 3.0, DARK); }
        else { pen.line(r(x - 8.0, m - 8.0, 16.0, 16.0), 8.0, self.soft().mix(letter(), warm), 1.5); }
        pen.text(s, r(PAD + 36.0, b.y - 0.5, IN, b.h), if on { semi(14.0) } else { f(14.0) }, letter(), Al::Left);
        self.hits.push(Hit { at: b.both(view), act, tip: "" });
    }
    /// The title or the notes.
    fn words_box(&mut self, pen: &Pen, a: R, note: bool, view: &R) {
        let now = self.on_note == note;
        pen.fill(a, self.round(12.0), self.plate());
        pen.line(a, self.round(12.0), if now { self.tone().alpha(0.7) } else { shade(0x22) }, 1.0);
        pen.icon(if note { icons::NOTEBOOK_PEN } else { icons::LIST_TODO }, PAD - 1.0, a.y + 13.0, 18.0, self.soft().mix(letter(), 0.4));
        let (hint, inner) = (if note { "Notes (optional)" } else { "Task title" }, r(NEXT, a.y, PAD + IN - NEXT, 44.0));
        self.hits.push(Hit { at: a.both(view), act: if now { Act::Field } else { Act::Plan(Put::Field(note)) }, tip: "" });
        if now { self.typing_line(pen, r(inner.x - 3.0, inner.y, inner.w - 24.0, inner.h), hint); return self.smile(pen, r(PAD + IN - 22.0, a.y + 7.0, 30.0, 30.0), view); }
        let s: String = self.spare.iter().collect();
        if s.is_empty() { pen.text(tr(hint), inner, f(14.0), self.soft(), Al::Left); }
        else if !note { pen.short(&s, inner, f(14.0), letter(), Al::Left); }
        else if let Some(l) = pen.layout(&s, inner.w, f(14.0), true) { pen.clip(r(inner.x, a.y + 8.0, inner.w, 41.0)); pen.put(&l, inner.x, a.y + 11.0, letter()); pen.unclip(); }
    }

    fn draw_task(&mut self, pen: &Pen) {
        let ((today, _), k) = (now(), self.eased(Key::Quick));
        let (t, row, changes) = (self.plan.clone(), self.plan_row, self.plan_of.is_some());
        let all = r(0.0, 0.0, WIDTH, self.height);
        self.hits.clear(); self.cards.clear();
        self.hits.push(Hit { at: all, act: Act::Slip, tip: "" });
        let v = pen.veil(all, k);
        pen.fill(all, self.round(18.0), self.worn().map_or(self.over_back(), |s| C(s.back)));
        // a low panel shows the part that is open
        let low = self.height - FOOT;
        let view = r(0.0, 0.0, WIDTH, low);
        let up = (self.card_high() - 24.0 - self.height).max(0.0) * if row == 0 { 0.0 } else { self.eased(Key::Fold) };
        pen.clip(view);
        let mut y = EDGE - up + 14.0 * (1.0 - k);
        let soft = self.soft();
        self.button(pen, r(EDGE + 2.0, y + 4.0, 34.0, 34.0), icons::CHEVRON_LEFT, 19.0, soft, Act::Plan(Put::Cancel), "Back");
        pen.text(tr(if changes { "Edit task" } else { "Add task" }), r(EDGE + 42.0, y + 4.0, IN, 32.0), light(22.0), letter(), Al::Left);
        if changes {
            // the first click only asks
            let (word, act) = (tr(if self.plan_sure { "Delete?" } else { "Delete" }), Act::Plan(Put::Remove));
            let warm = self.warm(&act).min(1.0);
            let w = pen.width(word, f(14.0)) + 44.0;
            let b = r(EDGE + CARD - w, y + 4.0, w, 34.0);
            pen.fill(b, self.round(8.0), if self.plan_sure { RED } else { shade(0x17).seen(warm) });
            let c = if self.plan_sure { DARK } else { soft.mix(tinted(RED), warm) };
            pen.icon(icons::TRASH, b.x + 11.0, b.y + 9.0, 16.0, c);
            pen.text(word, r(b.x + 33.0, b.y - 0.5, b.w, b.h), f(14.0), c, Al::Left);
            self.hits.push(Hit { at: b, act, tip: "" });
        } else { self.parted_in(pen, r(EDGE + CARD - 146.0, y + 4.0, 146.0, 34.0), &view, &["Task", "Note"], |i| i == 0, |i| Act::Quick(i == 1)); }
        y += 48.0;
        self.words_box(pen, r(EDGE, y, CARD, 44.0), false, &view);
        y += 52.0;
        self.words_box(pen, r(EDGE, y, CARD, 58.0), true, &view);
        y += 66.0;

        // the day and the time share one plate
        let (d, h) = (self.shown(1), self.shown(2));
        let due = t.due(today);
        self.slab(pen, r(EDGE, y, CARD, 2.0 * LINE + d + h), false);
        self.part_line(pen, y, icons::CALENDAR_DAYS, "Date", &due.map_or(tr("No date").into(), |d| day_word(d, today, false)), 1, &view);
        y += LINE;
        if d > 0.0 { if row == 1 { let c = r(EDGE, y, CARD, d).both(&view); pen.clip(c); self.card_days(pen, y + 2.0, &c, today, due); pen.unclip(); } y += d; }
        pen.fill(r(PAD, y - 0.5, IN, 1.0), 0.0, shade(0x18));
        let act = Act::Plan(if t.time.is_some() { Put::Fold(2) } else { Put::Timed });
        pen.fill(r(EDGE + 4.0, y + 4.0, CARD - 8.0, LINE - 8.0), self.round(8.0), shade(0x17).seen(self.warm(&act).min(1.0)));
        pen.icon(icons::CLOCK, PAD - 1.0, y + 12.0, 18.0, soft.mix(letter(), 0.4));
        pen.text(tr("Time"), r(NEXT, y - 0.5, IN, LINE), f(14.0), letter(), Al::Left);
        self.hits.push(Hit { at: r(EDGE + 4.0, y + 4.0, CARD - 8.0, LINE - 8.0).both(&view), act, tip: "" });
        if let Some(m) = t.time {
            let (a, b) = self.clock(m);
            let s = format!("{a} {b}").trim_end().to_string();
            let w = pen.width(&s, semi(14.0)) + 24.0;
            let b = r(PAD + IN - 54.0 - w, y + 7.0, w, 28.0);
            pen.fill(b, self.round(8.0), if row == 2 { self.tone().alpha(0.3) } else { shade(0x1C) });
            pen.text(&s, r(b.x, b.y - 0.5, b.w, b.h), semi(14.0), letter(), Al::Mid);
        }
        self.toggle(pen, y + 11.0, "plan time");
        self.hits.push(Hit { at: r(PAD + IN - 50.0, y, 56.0, LINE).both(&view), act: Act::Plan(Put::Timed), tip: "" });
        y += LINE;
        if h > 0.0 {
            if let (2, Some(m)) = (row, t.time) {
                let c = r(EDGE, y, CARD, h).both(&view);
                pen.clip(c);
                // a minus and a plus for the hour and for the minutes
                let (time, _) = self.clock(m);
                let (hour, minute) = time.split_once(':').unwrap_or((&time, ""));
                let w = (IN - 20.0) / 2.0;
                for (i, (s, by)) in [(hour, 60), (minute, 5)].into_iter().enumerate() {
                    let b = r(PAD + (w + 20.0) * if rtl() { 1 - i } else { i } as f32, y + 2.0, w, 38.0);
                    pen.fill(b, self.round(10.0), shade(0x14));
                    pen.text(s, b, semi(18.0), letter(), Al::Mid);
                    for (x, icon, n) in [(b.x + 3.0, icons::MINUS, -by), (b.x + b.w - 35.0, icons::PLUS, by)] { self.button(pen, r(x, b.y + 3.0, 32.0, 32.0), icon, 16.0, letter(), Act::Plan(Put::Move(n)), ""); if let Some(h) = self.hits.last_mut() { h.at = h.at.both(&c); } }
                }
                pen.text(":", r(PAD + w, y + 1.0, 20.0, 36.0), semi(18.0), letter(), Al::Mid);
                pen.unclip();
            }
            y += h;
        }
        y += 8.0;

        let sound = self.tune_of(&t);
        let name = |s: &str| if sound::own(s) { settings::file_name(s) } else { tr(s).to_string() };
        for (n, icon, title, value) in [(3, icons::REPEAT, "Repeat", tr(REPEATS[t.repeat as usize]).to_string()), (4, icons::BELL, "Reminder", early_word(t.early)), (5, icons::VOLUME, "Sound", name(&sound))] {
            let h = self.shown(n);
            self.slab(pen, r(EDGE, y, CARD, LINE + h), row == n);
            self.part_line(pen, y, icon, title, &value, n, &view);
            y += LINE;
            if h > 0.0 && row == n {
                let c = r(EDGE, y, CARD, h).both(&view);
                pen.clip(c);
                let top = y + 5.0;
                match n {
                    3 => {
                        for (i, k) in KINDS.into_iter().enumerate() { self.choice_line(pen, top + PICK * i as f32, tr(REPEATS[k as usize]), t.repeat == k, Act::Plan(Put::Kind(k)), &c); }
                        if t.weekly() {
                            let w = (IN - 5.0 * 6.0) / 7.0;
                            // the first Monday of 1970 was the 5th
                            for k in 0..7 { self.chip(pen, r(PAD + (w + 5.0) * k as f32, top + PICK * 5.0 + 4.0, w, 32.0), &c, day_letters(4 + k), t.week() >> k & 1 == 1, true, Act::Plan(Put::On(k as u8))); }
                        }
                    }
                    4 => for (i, e) in TELL.into_iter().enumerate() { self.choice_line(pen, top + PICK * i as f32, &early_word(e), t.early == e, Act::Plan(Put::Early(e)), &c); },
                    _ => {
                        let w = (IN - 12.0) / 3.0;
                        for (i, s) in self.tunes().iter().enumerate() {
                            let (b, on, act) = (r(PAD + (w + 6.0) * (i % 3) as f32, top + 33.0 * (i / 3) as f32, w, 28.0), *s == sound, Act::Plan(Put::Tune(i)));
                            pen.fill(b, self.round(8.0), if on { self.accent() } else { shade(0x18).mix(shade(0x33), self.warm(&act).min(1.0)) });
                            pen.short(&name(s), r(b.x + 6.0, b.y - 0.5, b.w - 12.0, b.h), f(13.0), if on { DARK } else { letter() }, Al::Mid);
                            self.hits.push(Hit { at: b.both(&c), act, tip: "" });
                        }
                    }
                }
                pen.unclip();
            }
            y += h + 8.0;
        }
        pen.unclip();

        let late = t.repeat == 0 && t.early.is_some() && t.day.zip(t.time).is_some_and(|(d, m)| { let (a, s) = now(); d * 1440 + m <= a * 1440 + s / 60 });
        if late { pen.text(tr("This time has already passed"), r(EDGE, low - 14.0, CARD, 20.0), f(13.0), tinted(RED), Al::Mid); }
        let w = (CARD - 10.0) / 2.0;
        for (i, (s, on, act)) in [("Cancel", false, Act::Plan(Put::Cancel)), (if changes { "Save" } else { "Add task" }, true, Act::QuickAdd)].into_iter().enumerate() {
            let (b, warm) = (r(EDGE + (w + 10.0) * i as f32, low + 12.0, w, 44.0), self.warm(&act).min(1.0));
            pen.fill(b, self.round(12.0), if on { self.accent().mix(letter(), 0.2 * warm) } else { shade(0x1C).mix(shade(0x33), warm) });
            pen.text(tr(s), r(b.x, b.y - 0.5, b.w, b.h), semi(15.0), if on { DARK } else { letter() }, Al::Mid);
            self.hits.push(Hit { at: b, act, tip: "" });
        }
        pen.unveil(v);
    }

    /// Three quick answers, and a month to choose any other day from.
    fn card_days(&mut self, pen: &Pen, y: f32, view: &R, today: i64, shown: Option<i64>) {
        let w = (IN - 12.0) / 3.0;
        for (i, (name, d)) in [("Today", Some(today)), ("Tomorrow", Some(today + 1)), ("No date", None)].into_iter().enumerate() { self.chip(pen, r(PAD + (w + 6.0) * i as f32, y, w, 30.0), view, name, shown == d, true, Act::Plan(Put::Day(d))); }
        let (y0, (year, m)) = (y + 38.0, self.plan_month);
        pen.text(&with_year(month_head(m), year), r(PAD, y0, IN, 28.0), semi(14.0), letter(), Al::Mid);
        let soft = self.soft();
        for (x, icon, n) in [(PAD, icons::CHEVRON_LEFT, -1), (PAD + IN - 28.0, icons::CHEVRON_RIGHT, 1)] { self.button(pen, r(x, y0, 28.0, 28.0), icon, 16.0, soft, Act::Plan(Put::Leaf(n)), ""); }
        let start = if self.p.get("week") == "Sunday" { 6 } else { 0 };
        let first = to_days(year, m, 1);
        let from = first - (weekday(first) as i64 + 7 - start) % 7;
        let w = IN / 7.0;
        for k in 0..7 { pen.text(day_letters(from + k), r(PAD + w * k as f32, y0 + 29.0, w, 18.0), f(12.0), soft, Al::Mid); }
        for k in 0..42 {
            let d = from + k;
            let (y, a, n) = from_days(d);
            if (y, a) != (year, m) { continue; }
            let c = r(PAD + w * (k % 7) as f32 + (w - 30.0) / 2.0, y0 + 49.0 + 23.0 * (k / 7) as f32, 30.0, 22.0);
            let act = Act::Plan(Put::Day(Some(d)));
            let on = shown == Some(d);
            if on { pen.fill(c, self.round(7.0), self.accent()); } else if d == today { pen.line(c, self.round(7.0), self.tone().alpha(0.7), 1.0); }
            if d >= today && !on { pen.fill(c, self.round(7.0), shade(0x17).seen(self.warm(&act).min(1.0))); }
            pen.text(&n.to_string(), r(c.x, c.y - 0.5, c.w, c.h), f(13.0), if on { DARK } else if d < today { soft.alpha(0.4) } else { letter() }, Al::Mid);
            if d >= today { self.hits.push(Hit { at: c, act, tip: "" }); }
        }
    }

    // ---- the message of a task    // ---- the message of a task

    /// The first task that has something to say now, with its time, and when to look again. In seconds, like `dates::now`.
    pub fn tasks_due(&self, now: i64) -> (Option<(usize, i64)>, i64) {
        let min = now.div_euclid(60);
        let all: Vec<(i64, i64, i64, usize)> = self.p.todos.iter().enumerate().flat_map(|(i, t)| t.calls(min).map(move |c| (c.0, c.1, c.2, i))).collect();
        (all.iter().filter(|c| c.0 <= min && min <= c.1).min().map(|c| (c.3, c.2)), all.iter().map(|c| c.0).filter(|n| *n > min).min().map_or(i64::MAX, |n| n * 60))
    }
    /// How it looks: in the colours of the style, with its time and how it comes back.
    pub fn task_face(&self, i: usize, at: i64, z: f32) -> Look {
        let t = self.p.todos.get(i).cloned().unwrap_or_default();
        let (time, half) = self.clock(at.rem_euclid(1440));
        let day = day_word(at.div_euclid(1440), now().0, true);
        let time = format!("{time} {half}");
        let mut say = if ar() { format!("{day} على الساعة {}", time.trim_end()) } else { lang::say("{} at {}", &[&day, time.trim_end()]) };
        if t.repeat > 0 { say += &format!(" · {}", tr(["", "Every day", "Every week", "Every 2 weeks", "Every month", "Every 2 months", "Every year"][t.repeat as usize])); }
        let mut look = self.paper(t.text, say, ["Task reminder", icons::CHECK, "Mark as done"], z);
        if let Some(p) = look.task.as_mut().filter(|_| self.p.get("task message") == "Small") { p.shape = remind::Shape::Small; p.sign = icons::LIST_TODO; }
        look
    }
    /// A few words after a new version was loaded. They go by themselves.
    pub fn done_face(&self, z: f32) -> Look {
        let mut look = self.paper(tr("Update downloaded").into(), String::new(), ["", icons::DOWNLOAD, ""], z);
        if let Some(p) = &mut look.task { p.shape = remind::Shape::Toast; }
        Look { stay: 4000.0, ..look }
    }
    /// The message about a new version.
    pub fn news_face(&self, new: &str, z: f32) -> Look {
        self.paper(format!("Sidenly {new} {}", tr("is ready")), tr("Your settings and notes stay").into(), ["New version", icons::DOWNLOAD, "Update now"], z)
    }
    fn paper(&self, name: String, say: String, [title, sign, button]: [&'static str; 3], z: f32) -> Look {
        self.wear();
        let paper = Paper { shape: remind::Shape::Full, say, ground: self.over_back(), ink: letter(), soft: self.soft(), accent: self.tone(), pale: self.pale(), title, sign, button };
        Look { name, time: String::new(), half: "", z, square: self.p.get("corners") == "Square", motion: false, slide: !self.calm(), left: self.p.get("side") == "Left", stay: remind::as_windows(), scene: None, task: Some(paper) }
    }
}
