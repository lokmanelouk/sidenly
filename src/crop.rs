//! The part of one's own picture that is behind the panel: where its middle is, and how near one stands.
use crate::{gfx::Sheet, picture};

/// The middle of the part, from 0 to 1 across and down the picture, and the zoom, from 1 to 3.
pub type Part = (f32, f32, f32);
pub const WHOLE: Part = (0.5, 0.5, 1.0);
pub const NEAREST: f32 = 3.0;

/// The part as it is written in the settings, and read from there. What makes no sense is the middle.
pub fn write(p: Part) -> String { format!("{:.4} {:.4} {:.2}", p.0, p.1, p.2) }
pub fn part(s: &str) -> Part {
    let n: Vec<f32> = s.split(' ').filter_map(|w| w.parse().ok()).filter(|n: &f32| n.is_finite()).collect();
    if let [x, y, z] = n[..] { (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0), z.clamp(1.0, NEAREST)) } else { WHOLE }
}
/// How much of the picture is seen across and down, from 0 to 1, in a window of `to`.
pub fn seen(z: f32, from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
    let big = (to.0 / from.0).max(to.1 / from.1) * z;
    ((to.0 / big / from.0).min(1.0), (to.1 / big / from.1).min(1.0))
}
/// The nearest part that has no empty side.
pub fn inside(p: Part, from: (f32, f32), to: (f32, f32)) -> Part {
    let z = p.2.clamp(1.0, NEAREST);
    let (w, h) = seen(z, from, to);
    (p.0.clamp(w / 2.0, 1.0 - w / 2.0), p.1.clamp(h / 2.0, 1.0 - h / 2.0), z)
}

/// The picture while its part is chosen, large enough to come near, and where the mouse took it.
pub struct Crop { px: Vec<u8>, pub w: usize, pub h: usize, pub at: Part, pub grab: Option<((f32, f32), Part)> }
impl Crop {
    pub fn new(file: &[u8], at: Part, room: (usize, usize)) -> Option<Crop> {
        let (px, w, h) = picture::whole(file, room.0, room.1).ok()?;
        let mut c = Crop { px, w, h, at, grab: None };
        c.go(at, (room.0 as f32, room.1 as f32));
        Some(c)
    }
    pub fn go(&mut self, at: Part, to: (f32, f32)) { self.at = inside(at, (self.w as f32, self.h as f32), to); }
    /// Follows the mouse, which moved by so much since it took the picture.
    pub fn pull(&mut self, by: (f32, f32), to: (f32, f32)) {
        let Some((_, from)) = self.grab else { return };
        let (w, h) = seen(from.2, (self.w as f32, self.h as f32), to);
        self.go((from.0 - by.0 / to.0 * w, from.1 - by.1 / to.1 * h, from.2), to);
    }
    /// The chosen part in the size of the panel.
    pub fn sheet(&self, w: i32, h: i32) -> Option<Sheet> {
        let mut s = Sheet::new(w, h).ok()?;
        let (from, to) = ((self.w as f32, self.h as f32), (w as f32, h as f32));
        let at = inside(self.at, from, to);
        let (sw, sh) = seen(at.2, from, to);
        // for each point of the panel: the two points of the picture around it, and how near the second one is
        let line = |n: i32, mid: f32, part: f32, all: usize| -> Vec<(usize, usize, u32)> { (0..n).map(|i| {
            let p = ((mid - part / 2.0 + part * (i as f32 + 0.5) / n as f32) * all as f32 - 0.5).clamp(0.0, all as f32 - 1.0);
            (p as usize, (p as usize + 1).min(all - 1), (p.fract() * 256.0) as u32)
        }).collect() };
        let (xs, ys) = (line(w, at.0, sw, self.w), line(h, at.1, sh, self.h));
        for (row, (y, y2, ky)) in s.pixels().chunks_exact_mut(w as usize * 4).zip(ys) {
            let (a, b) = (&self.px[y * self.w * 4..][..self.w * 4], &self.px[y2 * self.w * 4..][..self.w * 4]);
            for (o, &(x, x2, kx)) in row.chunks_exact_mut(4).zip(&xs) {
                for c in 0..3 {
                    let mix = |l: &[u8]| l[x * 4 + c] as u32 * (256 - kx) + l[x2 * 4 + c] as u32 * kx;
                    o[c] = ((mix(a) * (256 - ky) + mix(b) * ky) >> 16) as u8;
                }
                o[3] = 255;
            }
        }
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const JPG: &[u8] = include_bytes!("../assets/03-asr.jpg");
    #[test]
    fn stays_inside_and_is_written() {
        for (s, p) in [("", WHOLE), ("other", WHOLE), ("0.2 0.3", WHOLE), ("NaN 0 1", WHOLE), ("0.25 0.75 1.50", (0.25, 0.75, 1.5)), ("-4 9 80", (0.0, 1.0, 3.0))] { assert_eq!(part(s), p, "{s}"); }
        assert_eq!(part(&write((0.25, 0.75, 1.5))), (0.25, 0.75, 1.5));
        // a wide picture in a tall window can only go sideways, until one comes nearer
        let (from, to) = ((1000.0, 500.0), (100.0, 200.0));
        assert_eq!(seen(1.0, from, to), (0.25, 1.0));
        assert_eq!(inside((0.0, 0.0, 1.0), from, to), (0.125, 0.5, 1.0));
        assert_eq!(inside((1.0, 1.0, 2.0), from, to), (0.9375, 0.75, 2.0));
    }
    #[test]
    fn follows_the_mouse() {
        let room = (480, 1030); let to = (480.0, 1030.0);
        let mut c = Crop::new(JPG, WHOLE, room).unwrap();
        assert!(Crop::new(b"no", WHOLE, room).is_none());
        c.grab = Some(((0.0, 0.0), c.at));
        // to the right: more of the left side is seen, by just as much as the mouse went
        c.pull((100.0, 0.0), to);
        let across = c.w as f32 * (1030.0 / c.h as f32);
        assert!(((0.5 - c.at.0) * across - 100.0).abs() < 1.0 && c.at.1 == 0.5);
        c.pull((9000.0, 0.0), to); let (w, _) = seen(1.0, (c.w as f32, c.h as f32), to); assert!((c.at.0 - w / 2.0).abs() < 1e-5);
    }
    /// What one sees while choosing is what stands behind the panel afterwards.
    #[test]
    fn the_same_part_at_the_end() {
        let (w, h) = (96usize, 206usize);
        for at in [WHOLE, (0.2, 0.5, 1.0), (0.62, 0.4, 2.0), (1.0, 1.0, 3.0)] {
            let a = Crop::new(JPG, at, (w, h)).unwrap().sheet(w as i32, h as i32).unwrap().pixels().to_vec();
            let b = picture::read_part(JPG, w, h, at).unwrap();
            let off = a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b) as u64).sum::<u64>() / a.len() as u64;
            assert!(off < 6, "{at:?}: {off}");
        }
    }
}
