//! Focus mode: the calm screen with only the time and the prayers.
use super::*;

/// The tall picture reaches this far down, and fades out before its end.
const TALL: f32 = 660.0;

impl Ui {
    /// Focus mode: only the time and the prayers are left on the panel.
    pub fn bare(&self) -> bool { self.p.on("focus") }
    pub(super) fn calendar_on(&self) -> bool { self.p.on("show calendar") && !self.bare() }
    /// The style of the calm screen that has a tall picture.
    fn scene(&self) -> Option<usize> {
        // the glass has one too, but a picture that was chosen for behind the panel stays, and a panel that fits its content stays small
        if self.p.get("look") == "Glass" { return (!self.pic() && !self.fits()).then_some(STYLES.len()); }
        STYLES.iter().position(|s| s.name == self.p.get("look")).filter(|_| self.p.on("look pic") && !self.pic())
    }
    /// The height the calm screen would like to have.
    pub(super) fn bare_height(&self) -> f32 { if self.tall_picture() { 700.0 } else if self.dial_on() { 350.0 } else { 300.0 } }
    fn tall_picture(&self) -> bool { self.scene().is_some() }

    pub(super) fn bare_home(&mut self, pen: &Pen, day: i64, sec: i64) {
        let on = self.p.on("show prayers");
        let row = self.height - BAR - if on { 94.0 } else { 0.0 };
        let v = pen.veil(r(0.0, 0.0, WIDTH, self.height), self.eased(Key::Switch("focus")));
        // the round clock takes the place of the numbers when it was chosen
        let dial = self.dial_on();
        let low = row - if on { 150.0 } else { 160.0 };
        let y = if let Some(k) = self.scene() {
            let (y, z) = (low, pen.scale());
            if let Some(s) = self.pack.tall(k, (WIDTH * z).round() as usize, (TALL * z).round() as usize) {
                // on a low panel the sky is cut, so the clock never stands on the mosque
                let at = (y - 520.0).min(0.0);
                pen.clip(r(0.0, 0.0, WIDTH, self.height - BAR));
                pen.image_in(r(0.0, 0.0, WIDTH, self.height), self.round(18.0), r(0.0, at, WIDTH, TALL), &s, true);
                pen.unclip();
                self.edged(pen, r(0.0, 0.0, WIDTH, self.height), self.round(18.0), 0.0, 0.42);
            }
            y
        // under every tall picture it stands low, so the picture is seen
        } else if self.pic() && !self.fits() { low.max(EDGE + if dial { 50.0 } else { 0.0 }) }
        else if dial { ((row - 180.0) / 2.0).max(EDGE) + 50.0 }
        else { ((row - 130.0) / 2.0).max(EDGE) };
        if dial { self.dial(pen, (WIDTH - 124.0) / 2.0, y - 50.0, 124.0, sec / 60); }
        else {
            let (t, half) = self.clock(sec / 60);
            let n = pen.text(&t, r(0.0, y, WIDTH, 78.0), light(66.0), letter(), Al::Mid);
            pen.text(half, r((WIDTH + n) / 2.0 + 6.0, y + 41.0, 40.0, 24.0), f(15.0), self.soft(), Al::Left);
        }
        if on {
            let (i, at) = self.told(day, sec);
            // two pieces, so an Arabic name can stand in an English line
            let (name, left) = (self.name_of(i, day + (at >= 1440) as i64), Self::until(at, sec));
            let (a, b) = (pen.width(name, semi(17.0)), pen.width(&left, f(16.0)));
            let x = (WIDTH - a - b - 7.0) / 2.0;
            pen.text(name, r(x, y + 82.0, a + 4.0, 26.0), semi(17.0), letter(), Al::Left);
            pen.text(&left, r(x + a + 7.0, y + 82.0, b + 4.0, 26.0), f(16.0), letter(), Al::Left);
            self.card(pen, r(EDGE, row, CARD, 94.0), 0.0);
            self.five(pen, row + 9.0, day, sec, false);
        }
        pen.unveil(v);
    }
}
