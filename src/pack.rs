//! The painted pictures for the clock and the weather: twelve icons and four skies.
use crate::{picture, prayer, weather::Sky};
use std::{cell::RefCell, rc::Rc};

macro_rules! file { ($n:literal) => { include_bytes!(concat!("../assets/weather/", $n)) } }
/// In the order of `Sky`.
const ICONS: [&[u8]; 12] = [file!("sun.png"), file!("moon.png"), file!("sun-cloud.png"), file!("moon-cloud.png"), file!("clouds.png"), file!("fog.png"), file!("drizzle.png"), file!("rain.png"), file!("sun-rain.png"), file!("moon-rain.png"), file!("snow.png"), file!("storm.png")];
/// Before sunrise, day, sunset, night. They are already dark enough for white words.
const SKIES: [&[u8]; 4] = [file!("sky-fajr.jpg"), file!("sky-day.jpg"), file!("sky-sunset.jpg"), file!("sky-night.jpg")];
/// The pictures behind the clock that belong to a style. A new one is one more line here and one in `STYLES`.
const HEADS: [&[u8]; 7] = [include_bytes!("../assets/heads/head-night.jpg"), include_bytes!("../assets/heads/head-night-round.jpg"), include_bytes!("../assets/heads/head-forest.jpg"), include_bytes!("../assets/heads/look-forest.jpg"), include_bytes!("../assets/heads/head-emerald.jpg"), include_bytes!("../assets/heads/look-emerald.jpg"), include_bytes!("../assets/heads/head-forest-round.jpg")];

/// The tall pictures of the calm screen, for each style in the order of `STYLES` and then for the glass, and where they are cut: the upper or the lower end stays.
const TALLS: [(&[u8], f32); 4] = [(ISHA, 0.0), (include_bytes!("../assets/tall-forest.jpg"), 0.0), (SUNSET, 0.0), (NIGHT, 0.0)];
pub const ISHA: &[u8] = include_bytes!("../assets/back-isha.jpg");
pub const SUNSET: &[u8] = include_bytes!("../assets/tall-emerald.jpg");
const NIGHT: &[u8] = include_bytes!("../assets/tall-glass.jpg");

/// The picture of the first start, the logo, and the small picture that stands for the glass.
const HELLO: &[u8] = include_bytes!("../assets/welcome.jpg");
const LOGO: &[u8] = include_bytes!("../assets/logo.png");
const GLASS: &[u8] = crate::remind::SCENES[5];

/// Which sky belongs to a minute of the day.
pub fn hour(min: i64, t: [i64; 5]) -> usize {
    // the sun rises as long before noon as it sets after it
    let rise = 2 * (t[1] - 5) - (t[3] - 5);
    if (t[0]..rise + 15).contains(&min) { 0 } else if (rise + 15..t[3] - 40).contains(&min) { 1 } else if (t[3] - 40..t[3] + 30).contains(&min) { 2 } else { 3 }
}
pub fn hour_in(min: i64, day: i64, city: &prayer::City, utc: f64) -> usize { hour(min, prayer::times(day, city, utc)) }

/// A tall picture fades out at its lower end, so the colour of the panel goes on under it.
fn tall((file, end): (&[u8], f32), w: usize, h: usize) -> windows::core::Result<Vec<u8>> {
    let mut px = picture::read_part(file, w, h, (0.5, end, 1.0))?;
    for (y, row) in px.chunks_exact_mut(w * 4).enumerate() {
        let t = ((y as f32 / h as f32 - 0.64) / 0.34).clamp(0.0, 1.0);
        if t > 0.0 { let k = 1.0 - t * t * (3.0 - 2.0 * t); for c in row { *c = (*c as f32 * k) as u8; } }
    }
    Ok(px)
}

pub struct Shot { pub w: usize, pub h: usize, pub px: Vec<u8> }
/// The last pictures, ready in the size in which they are shown.
#[derive(Default)]
pub struct Pack(RefCell<Vec<((usize, usize, usize), Rc<Shot>)>>, RefCell<Vec<Shot>>);
/// All flags on one picture, in the order of the list of countries.
const FLAGS: &[u8] = include_bytes!("../assets/flags.png");
/// How large one is there, how many stand in a row, and how many rows there are.
const FLAG: (usize, usize, usize, usize) = (48, 36, 16, 13);
impl Pack {
    fn get(&self, n: usize, w: usize, h: usize) -> Option<Rc<Shot>> {
        let key = (n, w.max(1), h.max(1));
        let mut all = self.0.borrow_mut();
        if let Some(s) = all.iter().find(|s| s.0 == key) { return Some(s.1.clone()); }
        let px = if n < 12 { picture::read_clear(ICONS[n], key.1, key.2) } else if n < 16 { picture::read(SKIES[n - 12], key.1, key.2) }
            // the ground of these always stays in the picture, and the sky is cut
            else if n == 40 { tall((HELLO, 0.0), key.1, key.2) } else if n == 41 { picture::read_clear(LOGO, key.1, key.2) } else if n == 42 { picture::read_part(GLASS, key.1, key.2, (0.62, 1.0, 1.0)) }
            else if n >= 32 { tall(TALLS[n - 32], key.1, key.2) } else { picture::read_part(HEADS[n - 16], key.1, key.2, (0.5, 1.0, 1.0)) }.ok()?;
        let s = Rc::new(Shot { w: key.1, h: key.2, px });
        if all.len() > 15 { all.remove(0); }
        all.push((key, s.clone()));
        Some(s)
    }
    /// Shows the flag of a country to somebody who draws it.
    pub fn flag(&self, k: usize, draw: impl FnOnce(&Shot)) {
        let (w, h, row, rows) = FLAG;
        let mut all = self.1.borrow_mut();
        if all.is_empty() {
            let Ok(px) = picture::read(FLAGS, w * row, h * rows) else { return };
            *all = (0..row * rows).map(|i| Shot { w, h, px: (0..h).flat_map(|y| { let at = ((i / row * h + y) * w * row + i % row * w) * 4; px[at..at + w * 4].iter().copied() }).collect() }).collect();
        }
        if let Some(s) = all.get(k) { draw(s); }
    }
    pub fn icon(&self, sky: Sky, size: usize) -> Option<Rc<Shot>> { self.get(sky as usize, size, size) }
    pub fn sky(&self, k: usize, w: usize, h: usize) -> Option<Rc<Shot>> { self.get(12 + k, w, h) }
    pub fn tall(&self, k: usize, w: usize, h: usize) -> Option<Rc<Shot>> { self.get(32 + k, w, h) }
    pub fn hello(&self, size: usize) -> Option<Rc<Shot>> { self.get(40, size, size) }
    pub fn logo(&self, size: usize) -> Option<Rc<Shot>> { self.get(41, size, size) }
    pub fn glass(&self, w: usize, h: usize) -> Option<Rc<Shot>> { self.get(42, w, h) }
    pub fn head(&self, k: usize, w: usize, h: usize) -> Option<Rc<Shot>> { self.get(16 + k, w, h) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_hour_has_its_sky() {
        // Casablanca on 25 December: the sun rises at about 7:32
        let t = [358, 755, 910, 1053, 1132];
        assert_eq!([0, 357, 358, 466, 467, 780, 1012, 1013, 1082, 1083, 1439].map(|m| hour(m, t)), [3, 3, 0, 0, 1, 1, 1, 2, 2, 3, 3]);
    }
    #[test]
    fn all_pictures_open() {
        let p = Pack::default();
        for sky in crate::weather::ALL {
            let s = p.icon(sky, 62).unwrap();
            assert!(s.px[3] == 0 && s.px.chunks_exact(4).any(|p| p[3] == 255) && s.px.chunks_exact(4).all(|p| p[..3].iter().all(|c| *c <= p[3])), "{sky:?}");
        }
        for k in 0..4 { let s = p.sky(k, 455, 165).unwrap(); assert!(s.px.len() == 455 * 165 * 4 && s.px.chunks_exact(4).all(|p| p[3] == 255)); }
        for k in 0..HEADS.len() { assert!(p.head(k, 480, 220).unwrap().px.len() == 480 * 220 * 4); }
        assert_eq!(p.0.borrow().len(), 16);
        // each country has its own flag: green, white and red for Italy, white and red for Japan
        let at = |land: &str, x: usize, y: usize| { let mut c = [0; 3]; p.flag(crate::places::country(land).unwrap().flag, |s| c.copy_from_slice(&s.px[(y * s.w + x) * 4..][..3])); [c[2], c[1], c[0]] };
        assert!(at("IT", 5, 18)[1] > 120 && at("IT", 5, 18)[0] < 60 && at("IT", 42, 18)[0] > 180 && at("JP", 24, 18)[0] > 170 && at("JP", 24, 18)[1] < 60 && at("JP", 3, 3) == [255; 3] && at("MA", 3, 3)[0] > 170);
        assert!(at("GL", 24, 4) == [255; 3] && crate::places::world().iter().map(|c| c.flag).max() == Some(crate::places::world().len() - 1));
        assert!(Rc::ptr_eq(&p.head(2, 480, 220).unwrap(), &p.head(2, 480, 220).unwrap()));
    }
}
