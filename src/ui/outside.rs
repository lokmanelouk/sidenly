//! More about the weather, on a page of its own.
use super::*;

impl Ui {
    /// A temperature in the unit one has chosen.
    pub(super) fn degrees(&self, c: f64) -> String { let v = (if self.p.get("units") == "Fahrenheit" { c * 1.8 + 32.0 } else { c }).round(); format!("{:.0}°", if v == 0.0 { 0.0 } else { v }) }
    /// Opens the page. It grows out of the weather.
    pub fn open_outside(&mut self) {
        if let Some(a) = self.hits.iter().find(|h| h.act == Act::Outside).map(|h| h.at) { self.grown = a; }
        self.scroll[3] = 0.0; self.outside = true;
        self.turn_page(Way::Grow);
    }
    pub fn close_outside(&mut self) { if std::mem::take(&mut self.outside) { self.turn_page(Way::Shrink); } }

    pub(super) fn weather_page(&mut self, pen: &Pen) {
        let soft = self.soft();
        self.button(pen, r(EDGE + 2.0, EDGE + 4.0, 34.0, 34.0), icons::CHEVRON_LEFT, 19.0, soft, Act::Small, "Back to the panel");
        pen.text(tr("Weather"), r(EDGE + 42.0, EDGE + 4.0, IN, 32.0), light(22.0), letter(), Al::Left);
        let view = r(0.0, HEAD - 1.0, WIDTH, (self.height - BAR - HEAD + 2.0).max(0.0));
        pen.clip(view);
        let top = HEAD - self.scroll[3];
        let end = self.weather_cards(pen, top, &view);
        self.bar_of(pen, 3, end - top - GAP + 2.0, view, WIDTH - 7.0);
        pen.unclip();
    }
    /// All its cards from `y` on; gives back where they end.
    pub(super) fn weather_cards(&mut self, pen: &Pen, mut y: f32, _view: &R) -> f32 {
        let soft = self.soft();
        let Some((k, m)) = self.weather.clone().and_then(|k| k.more.clone().map(|m| (k, m))) else {
            self.card(pen, r(EDGE, y, CARD, 62.0), 0.0);
            pen.text(tr(if self.offline { "No internet for the weather" } else { "Getting the weather" }), r(EDGE, y, CARD, 62.0), f(14.0), soft, Al::Mid);
            return y + 62.0 + GAP;
        };
        // now
        let (words, icon) = sky(k.code, k.day);
        self.card(pen, r(EDGE, y, CARD, 104.0), 0.0);
        self.icon_at(pen, icon, r(PAD - 2.0, y + 21.0, 62.0, 62.0));
        pen.text(&self.degrees(k.now), r(PAD + 74.0, y + 17.0, IN, 66.0), light(48.0), letter(), Al::Left);
        let half = r(PAD, y, IN, 0.0);
        pen.text(self.city().title(), r(half.x, y + 19.0, IN, 21.0), semi(15.0), letter(), Al::Right);
        pen.text(tr(words), r(half.x, y + 41.0, IN, 21.0), f(14.0), letter(), Al::Right);
        // old weather says so
        let line = if k.age() > 7200 { lang::hours_ago((k.age() + 1800) as u64 / 3600) } else { lang::from_to(&self.degrees(k.min), &self.degrees(k.max)) };
        pen.text(&line, r(half.x, y + 62.0, IN, 20.0), f(14.0), soft, Al::Right);
        y += 104.0 + GAP;
        // six facts, three in a row
        let past = (clock().saturating_sub(k.at)) as i64 / 3600;
        let hour = m.hour + past;
        let today = m.today + hour.div_euclid(24);
        let rain = m.days.get((today - m.today) as usize).map_or(0, |d| d.rain);
        let miles = self.p.get("units") == "Fahrenheit";
        let wind = format!("{:.0} {}", if miles { m.wind * 0.621371 } else { m.wind }, tr(if miles { "mph" } else { "km/h" }));
        let time = |min: i64| { let (t, h) = self.clock(min); format!("{t} {h}").trim_end().to_string() };
        let facts = [("Humidity", icons::DROPLETS, format!("{}%", m.humid)), ("Wind", icons::WIND, wind), ("Chance of rain", icons::UMBRELLA, format!("{rain}%")), ("Sunrise", icons::SUNRISE, time(m.up)), ("Sunset", icons::SUNSET, time(m.down)), ("Feels like", icons::THERMOMETER, self.degrees(m.feels))];
        self.card(pen, r(EDGE, y, CARD, 146.0), 0.0);
        let w = IN / 3.0;
        for (i, (name, icon, value)) in facts.iter().enumerate() {
            let (x, y) = (PAD + w * (i % 3) as f32, y + 16.0 + 64.0 * (i / 3) as f32);
            pen.icon(icon, x, y + 1.0, 18.0, self.tone());
            pen.text(value, r(x + 25.0, y - 1.0, w, 21.0), semi(15.0), letter(), Al::Left);
            pen.short(tr(name), r(x, y + 25.0, w - 4.0, 20.0), f(13.0), soft, Al::Left);
        }
        y += 146.0 + GAP;
        // the next hours, every second one
        self.card(pen, r(EDGE, y, CARD, 150.0), 0.0);
        pen.text(tr("Next hours"), r(PAD, y + 11.0, IN, 21.0), semi(14.0), letter(), Al::Left);
        let w = (IN + 12.0) / 6.0;
        for i in 0..6 {
            let n = past as usize + i * 2;
            let Some(h) = m.hours.get(n) else { break };
            let a = r(PAD - 6.0 + w * i as f32, y + 40.0, w, 20.0);
            let (t, half) = self.clock((m.hour + n as i64).rem_euclid(24) * 60);
            let name = if i == 0 { tr("Now").to_string() } else if half.is_empty() { t } else { format!("{} {half}", t.split(':').next().unwrap_or("")) };
            pen.text(&name, a, f(13.0), soft, Al::Mid);
            self.icon_at(pen, sky(h.code, h.light).1, r(a.x + (w - 28.0) / 2.0, a.y + 22.0, 28.0, 28.0));
            pen.text(&self.degrees(h.min), r(a.x, a.y + 53.0, w, 21.0), semi(14.0), letter(), Al::Mid);
            pen.text(&format!("{}%", h.rain), r(a.x, a.y + 74.0, w, 19.0), f(12.0), if h.rain >= 30 { self.tone() } else { soft }, Al::Mid);
        }
        y += 150.0 + GAP;
        // the next days, with a line from the coldest to the warmest
        let days: Vec<(i64, Ahead)> = m.days.iter().enumerate().map(|(i, d)| (m.today + i as i64, *d)).filter(|d| d.0 >= today).take(5).collect();
        let h = 48.0 + 36.0 * days.len() as f32;
        self.card(pen, r(EDGE, y, CARD, h), 0.0);
        pen.text(tr("Next days"), r(PAD, y + 11.0, IN, 21.0), semi(14.0), letter(), Al::Left);
        let (low, high) = days.iter().fold((f64::MAX, f64::MIN), |a, d| (a.0.min(d.1.min), a.1.max(d.1.max)));
        let part = |v: f64| ((v - low) / (high - low).max(1.0)) as f32;
        for (i, (d, a)) in days.iter().enumerate() {
            let at = y + 38.0 + 36.0 * i as f32;
            pen.text(if *d == today { tr("Today") } else { day_name(*d) }, r(PAD, at, IN, 36.0), f(14.0), letter(), Al::Left);
            self.icon_at(pen, sky(a.code, true).1, r(PAD + 92.0, at + 5.0, 26.0, 26.0));
            pen.text(&format!("{}%", a.rain), r(PAD + 124.0, at, 38.0, 36.0), f(13.0), if a.rain >= 30 { self.tone() } else { soft }, Al::Left);
            pen.text(&self.degrees(a.min), r(PAD + 160.0, at, 36.0, 36.0), f(14.0), soft, Al::Right);
            let line = r(PAD + 206.0, at + 16.0, 84.0, 4.0);
            pen.fill(line, 2.0, shade(0x20));
            let (from, to) = (part(a.min), part(a.max));
            pen.fill(r(line.x + line.w * from, line.y, (line.w * (to - from)).max(4.0).min(line.w), 4.0), 2.0, self.tone());
            pen.text(&self.degrees(a.max), r(PAD + IN - 36.0, at, 36.0, 36.0), f(14.0), letter(), Al::Right);
        }
        y += h;
        // where it comes from, and when it was asked last
        let (t, half) = self.clock((now().1 - k.age().min(1 << 40) as i64).rem_euclid(86400) / 60);
        pen.text(&format!("Open-Meteo  ·  {} {}", tr("Updated"), format!("{t} {half}").trim_end()), r(EDGE, y + 7.0, CARD, 20.0), f(12.5), soft, Al::Mid);
        y + 30.0 + GAP
    }
}
