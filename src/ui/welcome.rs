//! The very first start: three short pages to choose the language, the city and the style. They are seen only once.
use super::*;

/// The act that ends the welcome, and those that open the list of languages and the search of a city.
pub const DONE_HELLO: usize = 3;
pub const PICK_TONGUE: usize = 4;
pub const PICK_CITY: usize = 5;

impl Ui {
    /// Whether one of the three pages is shown now, and not a list that was opened from it.
    pub fn greets(&self) -> Option<usize> { self.hello.filter(|_| !self.setup) }
    /// Where the arrow and Escape lead to from a page of the settings.
    pub fn way_back(&self) -> Act {
        match self.sub {
            LANGUAGE if self.hello.is_some() => Act::Hello(0),
            LOCATION if self.hello.is_some() => Act::Hello(1),
            0 => Act::Setup,
            _ => Act::Page(self.parent()),
        }
    }
    pub fn hello_to(&mut self, n: usize) {
        let was = self.hello.unwrap_or(0);
        let back = self.setup || n < was;
        self.find.clear(); self.here = Here::Idle; self.search(false);
        match n {
            PICK_TONGUE | PICK_CITY => {
                self.setup = true; self.sub = if n == PICK_CITY { LOCATION } else { LANGUAGE }; self.scroll[1] = 0.0; self.land = None;
                self.search(n == PICK_CITY);
                return self.turn_page(Way::Side(1.0));
            }
            DONE_HELLO => { self.hello = None; self.setup = false; self.sub = 0; }
            n => { self.hello = Some(n); self.setup = false; }
        }
        self.turn_page(Way::Side(if back { -1.0 } else { 1.0 }));
    }

    pub(super) fn welcome(&mut self, pen: &Pen, n: usize) {
        let h = self.height;
        match n { 0 => self.greeting(pen, h), 1 => self.living(pen, h), _ => self.dressing(pen, h) }
        // where one is
        for i in 0..3 {
            let on = i == n;
            pen.fill(r(WIDTH / 2.0 - 28.0 + 24.0 * i as f32, h - 146.0, 8.0, 8.0), 4.0, if on { self.accent() } else { shade(0x3A) });
            if !on { self.hits.push(Hit { at: r(WIDTH / 2.0 - 36.0 + 24.0 * i as f32, h - 154.0, 24.0, 24.0), act: Act::Hello(i), tip: "" }); }
        }
        let go = Act::Hello(n + 1);
        let (a, warm, word) = (r(PAD, h - 122.0, IN, 48.0), self.warm(&go).min(1.0), tr(if n == 2 { "Start" } else { "Continue" }));
        pen.fill(a, self.round(12.0), self.accent().mix(C(0xFFFFFFFF), 0.16 * warm));
        let w = pen.width(word, semi(15.0));
        pen.text(word, r(a.x - 12.0, a.y, a.w, a.h), semi(15.0), DARK, Al::Mid);
        pen.icon(if n == 2 { icons::CHECK } else { icons::CHEVRON_RIGHT }, a.x + (a.w + w) / 2.0 - 5.0, a.y + 15.0, 18.0, DARK);
        self.hits.push(Hit { at: a, act: go, tip: "" });
        let skip = Act::Hello(DONE_HELLO);
        let (c, w) = (self.soft().mix(letter(), self.warm(&skip).min(1.0)), pen.width(tr("Skip"), f(14.0)) + 40.0);
        let b = r((WIDTH - w) / 2.0, h - 62.0, w, 36.0);
        pen.text(tr("Skip"), b, f(14.0), c, Al::Mid);
        self.hits.push(Hit { at: b, act: skip, tip: "" });
    }

    /// A line in the middle that never leaves the panel: long words are written a little smaller.
    fn middle(&self, pen: &Pen, s: &str, y: f32, high: f32, font: Font, c: C) {
        let k = (IN / pen.width(s, font)).min(1.0);
        pen.text(s, r(EDGE, y, CARD, high), Font { size: font.size * k, ..font }, c, Al::Mid);
    }

    fn greeting(&mut self, pen: &Pen, h: f32) {
        let z = pen.scale();
        // on a low screen the picture is cut a little
        let p = (h - 352.0).clamp(180.0, WIDTH);
        let a = r(0.0, p - WIDTH, WIDTH, WIDTH);
        pen.clip(r(0.0, 0.0, WIDTH, WIDTH));
        if let Some(s) = self.pack.hello((WIDTH * z).round() as usize) { pen.image_in(r(0.0, 0.0, WIDTH, p + 20.0), self.round(18.0), a, &s, true); }
        pen.unclip();
        self.edged(pen, r(0.0, 0.0, WIDTH, h), self.round(18.0), 0.0, 0.42);
        let b = r((WIDTH - 80.0) / 2.0, p - 78.0, 80.0, 80.0);
        pen.fill(b, self.round(20.0), self.ground().mix(C(0xFF22365E), 0.6).alpha(0.92));
        pen.shine(b, self.round(20.0), 0.05, 0.4);
        if let Some(s) = self.pack.logo((46.0 * z).round() as usize) { pen.image(r(b.x + 17.0, b.y + 17.0, 46.0, 46.0), 0.0, &s, false); }
        self.middle(pen, tr("Welcome to Sidenly"), p + 14.0, 38.0, semi(27.0), letter());
        self.middle(pen, tr("Your day and your prayers, one key away"), p + 54.0, 24.0, f(15.0), self.soft());
        let act = Act::Hello(PICK_TONGUE);
        let (c, warm) = (r((WIDTH - 236.0) / 2.0, p + 104.0, 236.0, 48.0), self.warm(&act).min(1.0));
        self.card(pen, c, warm);
        pen.icon(icons::GLOBE, c.x + 16.0, c.y + 14.5, 19.0, self.tone());
        pen.text(lang::own(), r(c.x + 48.0, c.y, 150.0, c.h), f(15.0), letter(), Al::Left);
        pen.icon(icons::CHEVRON_DOWN, c.x + c.w - 32.0, c.y + 16.0, 17.0, self.soft());
        self.hits.push(Hit { at: c, act, tip: "" });
    }

    /// The sign, the question and the line under it; gives back where the page goes on.
    fn heading(&mut self, pen: &Pen, h: f32, icon: &str, title: &str, more: &str) -> f32 {
        let y = ((h - 640.0) * 0.34).clamp(20.0, 64.0);
        let b = r((WIDTH - 64.0) / 2.0, y, 64.0, 64.0);
        self.card(pen, b, 0.0);
        pen.icon(icon, b.x + 18.0, b.y + 18.0, 28.0, self.tone());
        self.middle(pen, tr(title), y + 78.0, 36.0, semi(24.0), letter());
        self.middle(pen, tr(more), y + 116.0, 22.0, f(14.5), self.soft());
        y + 160.0
    }

    fn living(&mut self, pen: &Pen, h: f32) {
        let mut y = self.heading(pen, h, icons::MAP_PIN, "Where do you live?", "For your prayer times and weather");
        let view = r(0.0, 0.0, WIDTH, h);
        // a high panel has more air between the lines
        let air = ((h - 640.0) / 168.0).clamp(0.0, 1.0);
        let gap = GAP + 8.0 * air;
        self.find_me(pen, &mut y, &view);
        y = self.cards.last().map_or(y, |a| a.y + a.h) + gap;
        let act = Act::Hello(PICK_CITY);
        let a = r(EDGE, y, CARD, 46.0 + 8.0 * air);
        let warm = self.warm(&act).min(1.0);
        self.card(pen, a, warm);
        pen.icon(icons::SEARCH, a.x + 22.0, a.y + a.h / 2.0 - 8.5, 17.0, self.soft());
        pen.short(tr("Search any city in the world"), r(a.x + 62.0, a.y, a.w - 80.0, a.h), f(14.0), self.soft().mix(letter(), warm), Al::Left);
        self.hits.push(Hit { at: a, act, tip: "" });
        y += a.h + gap;
        // the city that is used now
        let city = self.city();
        let a = r(EDGE, y, CARD, 60.0);
        self.card(pen, a, 0.0);
        self.flag(pen, city.land, a.x + 19.0, a.y + 30.0);
        pen.short(city.title(), r(a.x + 62.0, a.y + 9.5, a.w - 110.0, 21.0), semi(15.0), letter(), Al::Left);
        pen.short(places::country(city.land).map_or("", |l| l.title()), r(a.x + 62.0, a.y + 30.0, a.w - 110.0, 20.0), f(13.0), self.soft(), Al::Left);
        pen.icon(icons::CHECK, a.x + a.w - 36.0, a.y + 20.5, 19.0, self.tone());
        y += a.h + gap;
        let act = Act::Set("remind", if self.is_on("remind me") { "Off" } else { "10 min" });
        let a = r(EDGE, y, CARD, 50.0 + 8.0 * air);
        let warm = self.warm(&act).min(1.0);
        self.card(pen, a, warm);
        pen.icon(icons::BELL, a.x + 21.0, a.y + a.h / 2.0 - 9.5, 19.0, self.tone());
        pen.short(tr("Remind me before each prayer"), r(a.x + 62.0, a.y, a.w - 62.0 - 62.0, a.h), f(14.0), letter(), Al::Left);
        self.toggle(pen, a.y + a.h / 2.0 - 10.0, "remind me");
        self.hits.push(Hit { at: a, act, tip: "" });
    }

    fn dressing(&mut self, pen: &Pen, h: f32) {
        let y = self.heading(pen, h, icons::PALETTE, "Choose your look", "You can change it later in the settings");
        let (z, w) = (pen.scale(), (CARD - 12.0) / 2.0);
        let high = ((h - 162.0 - 60.0 - y - 12.0) / 2.0).clamp(84.0, 150.0);
        for (i, name) in STYLES.iter().take(2).map(|s| s.name).chain(["Glass"]).chain(STYLES.iter().skip(2).map(|s| s.name)).enumerate() {
            let act = Act::Set("look", name);
            let (on, warm) = (self.choice("look") == name, self.warm(&act).min(1.0));
            let a = r(EDGE + (w + 12.0) * (i % 2) as f32, y + (high + 12.0) * (i / 2) as f32, w, high);
            let q = self.round(12.0);
            let style = STYLES.iter().find(|s| s.name == name);
            let (iw, ih) = ((w * z).round() as usize, ((high - 32.0) * z).round() as usize);
            // the colour of the style under its picture, with the name on it
            pen.fill(a, q, C(style.map_or(0xFF272C52, |s| s.card)));
            let p = r(a.x, a.y, w, high - 32.0);
            pen.clip(p);
            if let Some(s) = match style { Some(s) => self.pack.head(s.heads[2], iw, ih), None => self.pack.glass(iw, ih) } { pen.image_in(r(a.x, a.y, w, high), q, p, &s, true); }
            pen.unclip();
            if style.is_none() { pen.shine(a, q, 0.05, 0.4); }
            pen.short(tr(name), r(a.x + 6.0, a.y + high - 32.0, w - 12.0, 32.0), semi(14.0), C(style.map_or(0xFFF4F5FA, |s| s.ink)), Al::Mid);
            if on { pen.line(a, q, self.accent(), 2.5); self.chosen_mark(pen, &a); } else { pen.line(a, q, shade(0x30).mix(shade(0x80), warm), 1.0); }
            self.hits.push(Hit { at: a, act, tip: "" });
        }
        // how it is opened, for the rest of its life
        if !self.p.on("key on") { return; }
        let line = lang::say("{} opens Sidenly", &[&self.p.get("key").replace('+', " + ")]);
        let y = y + 2.0 * high + 12.0 + 18.0;
        let w = (pen.width(&line, f(14.0)) + 58.0).min(CARD);
        let a = r((WIDTH - w) / 2.0, y, w, 36.0);
        self.card(pen, a, 0.0);
        pen.icon(icons::KEYBOARD, a.x + 14.0, a.y + 9.0, 18.0, self.tone());
        pen.short(&line, r(a.x + 42.0, a.y, a.w - 52.0, a.h), f(14.0), letter(), Al::Left);
    }
}
