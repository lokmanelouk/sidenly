//! Springs: what slides from one place to another, and how one page turns into the next.
use crate::anim::ease;
use crate::gfx::{r, R};
use crate::ui::{Ui, BAR, WIDTH};

/// Something that slides to its new place when that changes. All places are in units of length.
#[derive(Clone, PartialEq, Debug)]
pub enum Move { Prayer, Day, Pick(&'static str), Knob(&'static str) }

/// One value on a spring. It can get a new goal at any time and goes on from where it is.
#[derive(Clone, Copy, Debug)]
pub struct Spring { pub at: f32, pub to: f32, v: f32, zeta: f32, w: f32 }
impl Spring {
    /// `zeta` 1 never swings over; `ms` is about how long it takes.
    pub fn new(at: f32, to: f32, zeta: f32, ms: f32) -> Spring { Spring { at, to, v: 0.0, zeta, w: 3478.0 / zeta / ms } }
    /// `near` is the distance nobody sees any more.
    pub fn step(&mut self, ms: f32, near: f32) {
        let n = (ms / 4.0).ceil().max(1.0);
        let dt = ms / n / 1000.0;
        for _ in 0..n as usize {
            self.v += (self.w * self.w * (self.to - self.at) - 2.0 * self.zeta * self.w * self.v) * dt;
            self.at += self.v * dt;
        }
        if (self.to - self.at).abs() < near && self.v.abs() < near * 40.0 { self.at = self.to; self.v = 0.0; }
    }
    pub fn still(&self) -> bool { self.at == self.to && self.v == 0.0 }
}

pub struct Glide { key: Move, tag: i64, x: Spring, y: Spring, seen: u32 }

/// How a page comes: it grows out of its card, goes back into it, comes from the side, or only fades.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way { Grow, Shrink, Side(f32), Fade }
pub struct Turn { way: Way, age: f32, from: R, x: Spring, y: Spring, pub fresh: bool }

/// What the pictures of the old and the new page need to be put together, in units of length.
pub struct Mix { pub old: f32, pub shift: f32, pub new: f32, pub inside: Option<(R, f32)>, pub rim: f32 }

/// How far pages of the settings move to the side.
const SIDE: f32 = 48.0;

impl Ui {
    /// Where something stands now that belongs at `to`. It slides there, unless it was not on the picture before or `tag` says that everything is new.
    pub fn slide_to(&mut self, key: Move, tag: i64, to: [f32; 2]) -> [f32; 2] {
        let (seen, still) = (self.seen, !self.motion || self.calm());
        if let Some(g) = self.glides.iter_mut().find(|g| g.key == key) {
            let new = g.seen + 1 < seen || g.tag != tag || still;
            (g.seen, g.tag) = (seen, tag);
            for (s, to) in [(&mut g.x, to[0]), (&mut g.y, to[1])] { s.to = to; if new { s.at = to; s.v = 0.0; } }
            return [g.x.at, g.y.at];
        }
        let s = |v: f32| Spring::new(v, v, 0.72, 300.0);
        self.glides.push(Glide { key, tag, x: s(to[0]), y: s(to[1]), seen });
        to
    }
    pub fn sliding(&self) -> bool { self.turn.is_some() || self.glides.iter().any(|g| !g.x.still() || !g.y.still()) }

    /// Starts to change the page. The picture that is on the screen now is the old page, whatever it shows.
    pub fn turn_page(&mut self, way: Way) {
        if !self.motion { self.turn = None; return; }
        let way = if self.calm() { Way::Fade } else { way };
        let (at, to) = match way { Way::Shrink => (1.0, 0.0), _ => (0.0, 1.0) };
        // turned back in the middle: the frame goes on from where it is
        let on = self.turn.take().filter(|t| t.from == self.grown && matches!((t.way, way), (Way::Grow, Way::Shrink) | (Way::Shrink, Way::Grow)));
        let mut x = Spring::new(at, to, 1.0, if matches!(way, Way::Side(_)) { 260.0 } else { 190.0 });
        let mut y = Spring::new(at, to, 0.88, 330.0);
        if let Some(t) = on { (x.at, x.v, y.at, y.v) = (t.x.at, t.x.v, t.y.at, t.y.v); }
        self.turn = Some(Turn { way, age: 0.0, from: self.grown, x, y, fresh: true });
    }
    /// How much of the new page is there.
    pub fn page(&self) -> f32 {
        let Some(t) = &self.turn else { return 1.0 };
        ease(match t.way { Way::Grow => (t.age - 90.0) / 240.0, Way::Shrink => (t.age - 60.0) / 220.0, Way::Side(_) => t.age / 230.0, Way::Fade => t.age / 200.0 })
    }
    /// How the new page is drawn while it comes: its size, the point it grows around, and how far it stands to the side.
    pub fn stance(&self) -> (f32, f32, f32, f32) {
        match &self.turn {
            Some(t) if t.way == Way::Grow => (0.94 + 0.06 * self.page(), t.from.x + t.from.w / 2.0, t.from.y + t.from.h / 2.0, 0.0),
            Some(Turn { way: Way::Side(d), x, .. }) => (1.0, 0.0, 0.0, SIDE * d * (1.0 - x.at)),
            _ => (1.0, 0.0, 0.0, 0.0),
        }
    }
    pub fn mix(&self) -> Option<Mix> {
        let t = self.turn.as_ref()?;
        let new = self.page();
        let old = match t.way { Way::Grow | Way::Shrink => 1.0 - t.age / 130.0, Way::Side(_) => 1.0 - t.age / 150.0, Way::Fade => 1.0 - new }.clamp(0.0, 1.0);
        let shift = if let Way::Side(d) = t.way { -SIDE * d * t.x.at } else { 0.0 };
        let framed = matches!(t.way, Way::Grow | Way::Shrink);
        let (kx, ky, mut a) = (t.x.at, t.y.at, t.from);
        a.y = a.y.min((self.height - 40.0).max(0.0));
        let to = r(0.0, 0.0, WIDTH, self.foot());
        let mid = |a: f32, b: f32, k: f32| a + (b - a) * k;
        let frame = r(mid(a.x, to.x, kx), mid(a.y, to.y, ky), mid(a.w, to.w, kx).max(8.0), mid(a.h, to.h, ky).max(8.0));
        let radius = self.round(12.0 * (1.0 - kx.min(ky)).clamp(0.0, 1.0));
        // the frame is light on the glass and never covers anything; it is gone before it arrives
        let rim = if !framed { 0.0 } else if t.way == Way::Grow { (1.7 * (1.0 - ky)).clamp(0.0, 1.0) } else { (3.0 * ky * (1.0 - ky)).clamp(0.0, 0.7) };
        Some(Mix { old, shift, new, inside: framed.then_some((frame, radius)), rim })
    }
    /// Whether the new page shows only inside the frame.
    pub fn grows(&self) -> bool { self.turn.as_ref().is_some_and(|t| t.way == Way::Grow) }
    /// The buttons at the bottom stay as they are while a page changes. They begin here.
    pub fn foot(&self) -> f32 { if self.hello.is_some() { self.height } else { self.height - BAR + 2.0 } }

    /// Lets time pass for everything on springs. True when something moved.
    pub fn swing(&mut self, ms: f32) -> bool {
        let moved = self.sliding();
        for g in &mut self.glides { g.x.step(ms, 0.12); g.y.step(ms, 0.12); }
        if let Some(t) = &mut self.turn {
            t.age += ms;
            t.x.step(ms, 0.002); t.y.step(ms, 0.002);
            if t.age > 340.0 && t.x.still() && t.y.still() { self.turn = None; }
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Prefs;
    fn ui() -> Ui { let mut u = Ui::new(Prefs::default()); u.motion = true; u }

    #[test]
    fn springs_arrive() {
        for (zeta, ms) in [(0.72, 300.0), (1.0, 190.0), (0.88, 330.0)] {
            // the same whether the pictures come fast or slowly
            for frame in [4.0, 10.0, 16.0, 40.0] {
                let (mut s, mut t, mut most) = (Spring::new(0.0, 100.0, zeta, ms), 0.0, 0.0f32);
                while !s.still() { s.step(frame, 0.12); t += frame; most = most.max(s.at); assert!(t < 1000.0, "{zeta} {frame}"); }
                assert!(most < 107.0 && s.at == 100.0, "{most}");
                if zeta == 1.0 { assert!(most < 100.5, "{most}"); }
            }
        }
    }
    #[test]
    fn slides_and_jumps() {
        let mut u = ui();
        u.seen = 5;
        assert_eq!(u.slide_to(Move::Day, 1, [10.0, 0.0]), [10.0, 0.0]);
        u.seen = 6; assert_eq!(u.slide_to(Move::Day, 1, [50.0, 0.0]), [10.0, 0.0]); assert!(u.busy() && !u.gentle());
        u.step(60.0); u.seen = 7; let a = u.slide_to(Move::Day, 1, [50.0, 0.0])[0]; assert!(a > 10.0 && a < 50.0);
        // clicked again on the way: it goes back from there
        assert_eq!(u.slide_to(Move::Day, 1, [10.0, 0.0])[0], a);
        // another month, or away for a while: it is there at once
        assert_eq!(u.slide_to(Move::Day, 2, [80.0, 0.0])[0], 80.0); u.seen = 12; assert_eq!(u.slide_to(Move::Day, 2, [20.0, 0.0])[0], 20.0);
        assert!(!u.busy());
        u.p.set("reduced motion", "yes"); u.seen = 13; assert_eq!(u.slide_to(Move::Day, 2, [90.0, 0.0])[0], 90.0); assert!(!u.busy());
    }
    #[test]
    fn pages_turn() {
        let mut u = ui();
        u.height = 800.0; u.grown = r(10.0, 600.0, 170.0, 150.0);
        u.turn_page(Way::Grow);
        assert_eq!(u.page(), 0.0); assert_eq!(u.mix().unwrap().old, 1.0); assert_eq!(u.mix().unwrap().inside.unwrap().0, u.grown);
        for _ in 0..8 { u.step(16.0); }
        let a = u.mix().unwrap().inside.unwrap().0; assert!(a.h > 160.0 && a.y < 600.0);
        // back in the middle: the frame does not jump
        u.turn_page(Way::Shrink); assert_eq!(u.mix().unwrap().inside.unwrap().0, a);
        while u.busy() { u.step(16.0); } assert!(u.turn.is_none() && u.page() == 1.0);
        u.p.set("reduced motion", "yes"); u.turn_page(Way::Grow); assert!(u.mix().unwrap().inside.is_none() && u.stance() == (1.0, 0.0, 0.0, 0.0));
        u.motion = false; u.turn_page(Way::Grow); assert!(u.turn.is_none());
    }
}
