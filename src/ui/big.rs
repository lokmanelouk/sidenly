//! The tasks or the notes on a page of their own.
use super::*;

/// The width of the words while a note is written.
pub(super) const WRITE: f32 = IN - 24.0;
const ROW: f32 = 42.0;
/// Where the list of a page begins: below the search, and for the tasks below the choice of what to show.
pub(super) fn list_top(notes: bool) -> f32 { HEAD + if notes { 48.0 } else { 94.0 } }
/// Where the text of a task begins, and its width.
const FROM: f32 = 49.0;
const WORDS: f32 = CARD - FROM - 46.0;
/// The room between two tasks.
const AIR: f32 = 8.0;
/// The room between the two lists: a gap, and the line with the word "Completed", which opens the second one.
const TITLE: f32 = GAP + 42.0;
/// What the open list needs when it is empty.
const NOTHING: f32 = 62.0;

/// Where everything stands on the page of the tasks: each line, the height of the open list, and the place and height of the one with the completed tasks.
struct Plan { rows: Vec<f32>, open: f32, done: f32, high: f32 }
fn plan(rows: &[(f32, bool)]) -> Plan {
    let sum = |d: bool| rows.iter().filter(|r| r.1 == d).map(|r| r.0).sum::<f32>();
    let (open, high) = (sum(false), sum(true));
    let open = if open < NOTHING - 12.0 { NOTHING } else { open + 12.0 };
    let done = open + TITLE;
    let (mut a, mut b) = (6.0, done + 6.0);
    Plan { rows: rows.iter().map(|(h, d)| { let y = if *d { &mut b } else { &mut a }; *y += h; *y - h }).collect(), open, done, high: if high > 0.0 { high + 12.0 } else { 0.0 } }
}

impl Ui {
    /// Opens the big page. It grows out of its card.
    pub fn open_big(&mut self, notes: bool) {
        let from = self.hits.iter().find(|h| h.act == Act::Open(notes)).map(|h| h.at);
        if let Some(a) = from { self.grown = self.cards.iter().find(|c| c.has(a.x + a.w / 2.0, a.y + a.h / 2.0)).copied().unwrap_or(a); }
        self.scroll[3] = 0.0; self.find.clear(); self.chosen = None; self.menu = None; self.ask = None; self.gone = None; self.fade = None;
        self.big = Some(notes); self.unfolded = true; self.sift = 0; self.anims.retain(|a| a.key != Key::Done);
        self.turn_page(Way::Grow);
        self.anims.retain(|a| !matches!(a.key, Key::Field(_) | Key::New(_)));
    }
    pub fn close_big(&mut self) {
        self.search(false); self.find.clear();
        if self.big.take().is_some() { self.turn_page(Way::Shrink); }
    }

    pub(super) fn opened(&mut self, pen: &Pen, notes: bool) {
        let (accent, soft) = (self.accent(), self.soft());
        self.button(pen, r(EDGE + 2.0, EDGE + 4.0, 34.0, 34.0), icons::CHEVRON_LEFT, 19.0, soft, Act::Small, "Back to the panel");
        let n = pen.text(tr(if notes { "Quick Notes" } else { "Tasks" }), r(EDGE + 42.0, EDGE + 4.0, IN, 32.0), light(22.0), letter(), Al::Left);
        self.count(pen, EDGE + 42.0 + n + 8.0, EDGE + 21.5, self.count_of(notes));
        let (all, b) = (r(0.0, 0.0, WIDTH, self.height), r(EDGE, HEAD, CARD, 40.0));
        if notes {
            let w = (pen.width(tr("New note"), f(14.0)) + 24.0).max(85.0);
            self.chip(pen, r(WIDTH - EDGE - w, EDGE + 6.0, w, 30.0), &all, "New note", true, true, Act::Add(true));
            self.seek_box(pen, b, "Search your notes");
        } else {
            let a = r(WIDTH - EDGE - 38.0, EDGE + 2.0, 38.0, 38.0);
            let warm = self.warm(&Act::Add(false)).min(1.0);
            pen.fill(a, self.round(11.0), accent.mix(letter(), 0.2 * warm));
            pen.icon(icons::PLUS, a.x + 10.0, a.y + 10.0, 18.0, DARK);
            self.hits.push(Hit { at: a, act: Act::Add(false), tip: "Add a task" });
            self.seek_box(pen, b, "Search tasks");
            let (mut x, now) = (EDGE, self.sift);
            for (i, s) in ["All", "Today", "Upcoming"].into_iter().enumerate() {
                let (w, act) = (pen.width(tr(s), f(14.0)) + 34.0, Act::Sift(i));
                let (a, q, warm) = (r(x, HEAD + 50.0, w, 34.0), if self.p.get("corners") == "Square" { self.round(12.0) } else { 17.0 }, self.warm(&act).min(1.0));
                pen.fill(a, q, if i == now { accent } else { shade(0x10).mix(shade(0x28), warm) });
                if i != now { pen.line(a, q, shade(0x22), 1.0); }
                pen.text(tr(s), r(a.x, a.y - 0.5, a.w, a.h), f(14.0), if i == now { DARK } else { letter() }, Al::Mid);
                self.hits.push(Hit { at: a, act, tip: "" });
                x += w + 8.0;
            }
        }
        let head = list_top(notes);
        let view = r(0.0, head - 1.0, WIDTH, (self.height - BAR - head + 2.0).max(0.0));
        pen.clip(view);
        let top = head - self.scroll[3];
        let end = if notes { self.big_notes(pen, top, &view) } else { self.big_tasks(pen, top, &view) };
        self.bar_of(pen, 3, end - top + 2.0, view, WIDTH - 7.0);
        pen.unclip();
    }

    /// The width of the words of a task: what stands at its right needs its room.
    fn words(&self, pen: &Pen, t: &Todo) -> f32 { let s = self.due_word(t); WORDS - if s.is_empty() { 0.0 } else { pen.width(&s, f(13.0)) + 12.0 } }
    pub fn big_tasks(&mut self, pen: &Pen, top: f32, view: &R) -> f32 {
        let soft = self.soft();
        let lines = self.lines(false);
        let part = |k: usize| if lines[k].0 == GONE { self.eased(Key::Gone) } else if lines[k].0 == 0 { self.eased(Key::New(false)) } else { 1.0 };
        let rows: Vec<(f32, bool)> = lines.iter().enumerate().map(|(k, l)| {
            let (wide, more) = self.p.todos.get(l.0).filter(|_| l.0 != GONE).map_or((WORDS, self.gone.as_ref().map_or(0.0, |g| g.more)), |t| (self.words(pen, t), if self.below(t).is_some() { 18.0 } else { 0.0 }));
            let h = pen.layout(&l.1, wide, semi(14.0), true).map_or(ROW, |t| Pen::size(&t).1 + 25.0) + more + AIR;
            (h * part(k), l.2)
        }).collect();
        // after a tick everything glides from where it stood: first the line through the words, then the way to the other list
        let new = plan(&rows);
        let t = self.fade.map_or(1.0, |f| ease((f.1 - CROSS) / (FADE - CROSS)));
        let old = self.fade.map(|f| {
            let mut order: Vec<usize> = (0..lines.len()).collect();
            let was = |k: usize| lines[k].2 != (lines[k].0 == f.0);
            order.sort_by_key(|k| (was(*k), lines[*k].0));
            let p = plan(&order.iter().map(|k| (rows[*k].0, was(*k))).collect::<Vec<_>>());
            let mut y = vec![0.0; lines.len()];
            for (n, k) in order.into_iter().enumerate() { y[k] = p.rows[n]; }
            Plan { rows: y, ..p }
        });
        let between = |new: f32, old: Option<f32>| old.map_or(new, |o| o + (new - o) * t);
        let (open, done, high) = (between(new.open, old.as_ref().map(|o| o.open)), between(new.done, old.as_ref().map(|o| o.done)), between(new.high, old.as_ref().map(|o| o.high)));
        if !rows.iter().any(|r| !r.1) && t == 1.0 { pen.text(tr(if self.p.todos.is_empty() { "No tasks yet" } else if self.sift > 0 || !self.find.is_empty() { "No tasks here" } else { "Nothing left to do" }), r(EDGE, top, CARD, open), f(14.0), soft, Al::Mid); }
        // the completed ones are folded into one line; a click on it opens them
        let k_open = self.eased(Key::Done);
        let folder = r(EDGE, top + done - TITLE + GAP, CARD, TITLE - GAP + 2.0 * (1.0 - k_open) + high * k_open);
        if high > 0.0 {
            let v = pen.veil(folder.grow(1.0), (high / (ROW + 12.0)).min(1.0));
            let head = r(folder.x + 6.0, folder.y + 6.0, folder.w - 12.0, 32.0);
            pen.fill(head, self.round(8.0), shade(0x17).seen(self.warm(&Act::Unfold).min(1.0)));
            for (sign, k) in [(icons::CHEVRON_RIGHT, 1.0 - k_open), (icons::CHEVRON_DOWN, k_open)] { if k > 0.0 { pen.icon(sign, folder.x + 12.5, head.y + 7.5, 17.0, soft.seen(k)); } }
            let n = pen.text(tr("Completed"), r(EDGE + FROM - 11.0, head.y, IN, head.h), semi(14.0), letter(), Al::Left);
            self.count(pen, EDGE + FROM - 3.0 + n, head.y + 16.5, lines.iter().filter(|l| l.2 && l.0 != GONE).count());
            self.hits.push(Hit { at: head.both(view), act: Act::Unfold, tip: "" });
            let w = pen.width(tr("Clear completed"), f(13.0)) + 20.0;
            let (a, warm) = (r(head.x + head.w - w, head.y + 1.0, w, 30.0), self.warm(&Act::Clear).min(1.0));
            pen.fill(a, self.round(8.0), shade(0x17).seen(warm));
            pen.text(tr("Clear completed"), a, f(13.0), soft.mix(letter(), warm), Al::Mid);
            self.hits.push(Hit { at: a.both(view), act: Act::Clear, tip: "" });
            pen.unveil(v);
        }
        // what is folded away cannot be seen or clicked
        let inside = r(folder.x, folder.y + TITLE - GAP, folder.w, (folder.h - TITLE + GAP).max(0.0)).both(view);
        for (k, (i, text, on)) in lines.iter().enumerate() {
            let (i, on, h) = (*i, *on, rows[k].0);
            let was = old.as_ref().map(|o| o.rows[k]);
            let row = r(EDGE, top + between(new.rows[k], was), CARD, (h - AIR).max(0.0));
            let moving = was.is_some() && self.fade.is_some_and(|f| f.0 == i);
            let hidden = on && !moving;
            let seen = if hidden { row.both(&inside) } else { row.both(view) };
            if seen.h <= 0.0 { continue; }
            // the ticked one fades out and in again on its way
            let clear = if moving { let c = 1.0 - 2.0 * t; if on && c < 0.0 { -c * k_open } else { c.abs() } } else { 1.0 };
            if clear <= 0.0 { continue; }
            if hidden { pen.clip(inside); }
            let v = pen.veil(row, clear * (h / ROW).min(1.0));
            if self.ask == Some((false, i)) { self.question(pen, r(row.x + 4.0, row.y + 5.0, row.w - 8.0, row.h - 10.0), if on { &inside } else { view }, false, i); pen.unveil(v); if hidden { pen.unclip(); } continue; }
            let cross = match self.fade { Some((n, ms)) if n == i => { let t = ease(ms / CROSS); if on { t } else { 1.0 - t } } _ => on as u8 as f32 };
            let small = self.val(Key::Press(Act::Tick(i)));
            let warm = self.val(Key::Row(false, i));
            self.card(pen, row, warm * 0.7);
            self.tick(pen, r(row.x + 16.0, row.y + (row.h - 19.0) / 2.0, 19.0, 19.0).grow(-1.5 * small), cross);
            let t = self.p.todos.get(i).filter(|_| i != GONE).cloned();
            let wide = t.as_ref().map_or(WORDS, |t| self.words(pen, t));
            if let Some(l) = if cross > 0.0 { pen.fresh(text, wide, semi(14.0), true) } else { pen.layout(text, wide, semi(14.0), true) } {
                if cross > 0.0 { Pen::strike(&l, (text.encode_utf16().count() as f32 * cross).round() as u32); }
                pen.put(&l, EDGE + FROM, row.y + 12.0, letter().mix(faded(), cross));
                if let Some((t, (icon, s))) = t.as_ref().and_then(|t| Some((t, self.below(t)?))) {
                    let (y, late) = (row.y + 13.0 + Pen::size(&l).1, !t.done && t.repeat == 0 && t.due(now().0).is_some_and(|d| d < now().0));
                    let c = if late { soft.mix(tinted(RED), 0.75) } else { soft }.alpha(1.0 - 0.4 * cross);
                    pen.icon(icon, EDGE + FROM, y + 2.0, 13.0, c);
                    pen.short(&s, r(EDGE + FROM + 19.0, y - 0.5, wide - 19.0, 18.0), f(13.0), c, Al::Left);
                }
            }
            if i != GONE { self.hits.push(Hit { at: seen, act: Act::Edit(false, i), tip: "Click to change it" }); }
            if i != GONE { self.hits.push(Hit { at: r(row.x, row.y, 44.0, row.h).both(&seen), act: Act::Tick(i), tip: if on { "Not done yet" } else { "Mark as done" } }); }
            if let Some(t) = &t {
                // its day and the bell; the bin takes the place of the day under the mouse
                let (s, belled) = (self.due_word(t), !t.done && t.day.is_some());
                let right = row.x + row.w - if belled { 44.0 } else { 10.0 };
                let late = t.due(now().0).is_some_and(|d| d < now().0);
                if !s.is_empty() { pen.text(&s, r(right - 200.0, row.y, 200.0, row.h), f(13.0), if late { soft.mix(tinted(RED), 0.75) } else { soft.mix(letter(), 0.5) }.alpha(1.0 - warm), Al::Right); }
                if belled {
                    let act = Act::Bell(i);
                    let (b, w) = (r(row.x + row.w - 41.0, row.y + (row.h - 34.0) / 2.0, 34.0, 34.0), self.warm(&act).min(1.0));
                    pen.fill(b, self.round(9.0), shade(0x17).seen(w));
                    pen.icon(if t.early.is_some() { icons::BELL } else { icons::BELL_OFF }, b.x + 8.5, b.y + 8.5, 17.0, if t.early.is_some() { self.tone() } else { soft.mix(letter(), w) });
                    self.hits.push(Hit { at: b.both(&seen), act, tip: if t.early.is_some() { "Turn the reminder off" } else { "Remind me" } });
                }
                self.bin(pen, r(right - 32.0, row.y + (row.h - 30.0) / 2.0, 30.0, 30.0), &row, if hidden { &inside } else { view }, false, i, warm);
            }
            pen.unveil(v);
            if hidden { pen.unclip(); }
        }
        if high > 0.0 { folder.y + folder.h } else { top + open }
    }
    fn bin(&mut self, pen: &Pen, a: R, row: &R, view: &R, notes: bool, i: usize, warm: f32) {
        if warm <= 0.0 { return; }
        let v = pen.veil(*row, warm);
        let c = self.soft().mix(tinted(RED), self.val(Key::Hover(Act::Ask(notes, i))));
        self.button(pen, a, icons::TRASH, 15.0, c, Act::Ask(notes, i), "Delete");
        if let Some(b) = self.hits.last_mut() { b.at = b.at.both(view); }
        pen.unveil(v);
    }

    pub fn big_notes(&mut self, pen: &Pen, top: f32, view: &R) -> f32 {
        let mut y = top;
        if self.typing == Some((true, None)) { y = self.writer(pen, y, view); }
        let words = prayer::plain(self.find.trim());
        let mut any = false;
        for (i, text, _) in self.lines(true) {
            if self.typing == Some((true, Some(i))) { any = true; y = self.writer(pen, y, view); continue; }
            if !words.is_empty() && !prayer::plain(&text).contains(&words) { continue; }
            any = true;
            let Some(l) = pen.layout(&text, IN - 26.0, f(14.0), true) else { continue };
            let part = if i == GONE { self.eased(Key::Gone) } else if i == 0 { self.eased(Key::New(true)) } else { 1.0 };
            let full = Pen::size(&l).1 + 37.0;
            let a = r(EDGE, y, CARD, full);
            y += (full + GAP) * part;
            if a.y > view.y + view.h || a.y + a.h < view.y { continue; }
            let v = pen.veil(a.grow(6.0), part);
            let warm = self.val(Key::Row(true, i));
            self.card(pen, a, 0.0);
            pen.put(&l, PAD, a.y + 18.0, letter());
            if i != GONE {
                self.hits.push(Hit { at: a.both(view), act: Act::Edit(true, i), tip: "Click to change it" });
                if self.ask == Some((true, i)) { let b = r(a.x + a.w - 172.0, a.y + 8.0, 164.0, 38.0); pen.fill(b, self.round(8.0), self.over_back()); self.question(pen, b, view, true, i); }
                else { self.bin(pen, r(a.x + a.w - 38.0, a.y + 10.0, 30.0, 30.0), &a, view, true, i, warm); }
            }
            pen.unveil(v);
        }
        if !any && self.typing.is_none() {
            let a = r(EDGE, y, CARD, NOTHING);
            self.card(pen, a, 0.0);
            pen.text(tr(if words.is_empty() { "No notes yet" } else { "No notes found" }), a, f(14.0), self.soft(), Al::Mid);
            y += NOTHING + GAP;
        }
        y - GAP
    }

    /// The card in which a note is written. It grows with the words.
    fn writer(&mut self, pen: &Pen, y: f32, view: &R) -> f32 {
        let Some(l) = self.laid(pen) else { return y };
        let box_h = (Pen::size(&l).1 + 24.0).max(100.0);
        let a = r(EDGE, y, CARD, box_h + 61.0);
        self.card(pen, a, 0.0);
        let b = r(PAD - 1.0, y + 12.0, IN + 2.0, box_h);
        pen.fill(b, self.round(8.0), shade(0x1A));
        pen.line(b, self.round(8.0), self.tone().alpha(0.7), 1.0);
        self.hits.push(Hit { at: b.both(view), act: Act::Field, tip: "Done saves, Esc cancels" });
        let (x, line, high) = Pen::caret(&l, self.units());
        self.typed = (b.x + 12.0, b.y + 11.0);
        if self.field.is_empty() { pen.text(tr("Write a note"), r(self.typed.0 + 3.0, self.typed.1, IN, high), f(14.0), self.soft(), Al::Left); }
        pen.put(&l, self.typed.0, self.typed.1, letter());
        let at = self.typed.1 + line;
        pen.fill(r(self.typed.0 + x, at + 1.0, 1.5, high - 2.0), 0.0, self.tone());
        self.chip(pen, r(a.x + a.w - 74.0, b.y + b.h + 9.0, 58.0, 30.0), view, "Done", true, true, Act::Close);
        self.smile(pen, r(b.x + 1.0, b.y + b.h + 9.0, 30.0, 30.0), view);
        // the caret is kept in sight
        if self.follow && view.h > 0.0 {
            let (up, down) = (at - 20.0 - view.y, at + high + 60.0 - view.y - view.h);
            if up < 0.0 { self.scroll[3] += up; } else if down > 0.0 { self.scroll[3] += down; }
        }
        y + a.h + GAP
    }
}
