//! What the menu of the tray icon shows: the next prayer, and three choices.
use super::*;

/// The size of the menu, and the room around it for its shadow.
pub const W: f32 = 246.0;
pub const ROOM: f32 = 16.0;
const HEAD: f32 = 49.0;
const ROW: f32 = 36.0;
const LINE: f32 = 11.0;
const IN: f32 = 7.0;
const ALL: [(&str, &str); 3] = [("Show or hide", icons::PANEL_RIGHT), ("Settings", icons::SETTINGS), ("Quit", icons::POWER)];

impl Ui {
    fn tray_head(&self) -> f32 { if self.p.on("show prayers") { HEAD } else { 0.0 } }
    pub fn tray_high(&self) -> f32 { self.tray_head() + 3.0 * ROW + LINE + 2.0 * IN }
    /// The three choices, counted from the corner of the window.
    pub fn tray_rows(&self) -> [R; 3] {
        let y = ROOM + IN + self.tray_head();
        [0.0, ROW, 2.0 * ROW + LINE].map(|d| r(ROOM + IN, y + d, W - 2.0 * IN, ROW))
    }
    /// `warm` says how much each choice is lit.
    pub fn draw_tray(&self, pen: &Pen, warm: &[f32; 3], (day, sec): (i64, i64)) {
        self.wear();
        let (a, q, soft) = (r(ROOM, ROOM, W, self.tray_high()), self.round(14.0), self.soft());
        for d in 1..=14 { let d = d as f32; let t = 1.0 - d / 15.0; pen.line(r(a.x, a.y + 2.0, a.w, a.h).grow(d - 0.5), if q > 0.0 { q + d } else { 0.0 }, C(0xFF000000).alpha(if self.pale() { 0.09 } else { 0.17 } * t * t), 1.0); }
        pen.fill(a, q, self.over_back());
        pen.line(a.grow(-0.5), (q - 0.5).max(0.0), shade(0x38), 1.0);
        let gap = |y: f32| pen.fill(r(a.x + IN + 8.0, y, a.w - 2.0 * IN - 16.0, 1.0), 0.0, shade(0x24));
        if self.tray_head() > 0.0 {
            let (k, at) = self.next_prayer(day, sec);
            let that = day + (at >= 1440) as i64;
            let b = r(a.x + IN + 10.0, a.y + IN, a.w - 2.0 * IN - 20.0, HEAD - LINE);
            pen.icon(self.sign_on(k, that), b.x, b.y + (b.h - 18.0) / 2.0, 18.0, tinted(SKY[k]));
            pen.text(self.name_of(k, that), r(b.x + 29.0, b.y, b.w, b.h), semi(14.0), letter(), Al::Left);
            pen.text(&Self::until(at, sec), b, f(13.0), soft, Al::Right);
            gap(a.y + IN + HEAD - LINE / 2.0 - 0.5);
        }
        let rows = self.tray_rows();
        gap(rows[2].y - LINE / 2.0 - 0.5);
        for (i, ((s, icon), b)) in ALL.iter().zip(rows).enumerate() {
            pen.fill(b, self.round(9.0), shade(0x1C).seen(warm[i]));
            pen.icon(icon, b.x + 10.0, b.y + 9.0, 18.0, soft.mix(letter(), warm[i]));
            pen.text(tr(s), r(b.x + 39.0, b.y, b.w, b.h), f(14.0), letter(), Al::Left);
            // the key, when it works and there is room for it
            let key = self.p.get("key");
            if i == 0 && self.p.on("key on") && self.hotkey_ok && pen.width(tr(s), f(14.0)) + pen.width(key, f(12.5)) + 62.0 <= b.w { pen.text(key, r(b.x, b.y, b.w - 10.0, b.h), f(12.5), soft, Al::Right); }
        }
    }
}
