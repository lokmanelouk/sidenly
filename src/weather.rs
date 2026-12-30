//! The weather icons. Their shapes come from Meteocons (meteocons.com, MIT licence); the light, depth and movement are our own.
//! Everything is drawn on a square of 128 with shapes and colour runs, so it is sharp at every size.
use crate::{gfx::{Art, Paint::{self, Lin, Rad}, Pen}, icons::{BOLT, CLOUD, FLAKE, CRESCENT, STAR}};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sky { ClearDay, ClearNight, PartlyDay, PartlyNight, Overcast, Fog, Drizzle, Rain, ShowersDay, ShowersNight, Snow, Storm }
#[cfg(test)]
pub const ALL: [Sky; 12] = [Sky::ClearDay, Sky::ClearNight, Sky::PartlyDay, Sky::PartlyNight, Sky::Overcast, Sky::Fog, Sky::Drizzle, Sky::Rain, Sky::ShowersDay, Sky::ShowersNight, Sky::Snow, Sky::Storm];

/// What the number of the weather service means.
pub fn sky(code: u32, day: bool) -> (&'static str, Sky) {
    match code {
        0 | 1 => if day { ("Sunny", Sky::ClearDay) } else { ("Clear", Sky::ClearNight) },
        2 => ("Partly cloudy", if day { Sky::PartlyDay } else { Sky::PartlyNight }),
        3 => ("Cloudy", Sky::Overcast),
        45 | 48 => ("Fog", Sky::Fog),
        51..=57 => ("Drizzle", Sky::Drizzle),
        71..=77 | 85 | 86 => ("Snow", Sky::Snow),
        80..=82 => ("Showers", if day { Sky::ShowersDay } else { Sky::ShowersNight }),
        95.. => ("Storm", Sky::Storm),
        _ => ("Rain", Sky::Rain),
    }
}

/// How long an icon moves, in milliseconds. It ends exactly where it began.
pub const PLAY: f32 = 6000.0;

/// A moment of that movement, from 0 to 1; both ends are the icon at rest.
struct Now { x: f32, sway: f32 }
impl Now {
    fn new(x: f32) -> Now { let x = if x >= 1.0 { 0.0 } else { x.max(0.0) }; Now { x, sway: (x * TAU).sin() * (x * PI).sin() } }
    fn turn(&self) -> f32 { 45.0 * self.x * self.x * (3.0 - 2.0 * self.x) }
    /// How far something has fallen and how well it is seen: it fades, and comes back from above.
    fn fall(&self, i: u32, times: f32, far: f32) -> (f32, f32, f32) {
        let q = (((self.x * times).fract() - i as f32 * 0.12) / 0.76).clamp(0.0, 1.0);
        (q, if q < 0.5 { q * 2.0 * far } else { (q - 1.0) * 1.2 * far }, (1.0 - 2.0 * q).abs().powf(0.7))
    }
    fn flash(&self) -> f32 { 1.0 - 0.45 * ((self.x * 2.0).fract() * TAU).sin().max(0.0).powi(6) }
}

pub fn draw(pen: &Pen, sky: Sky, x: f32, y: f32, size: f32, at: f32) {
    let (a, n) = (pen.art(x, y, size), Now::new(at));
    match sky {
        Sky::ClearDay => sun(&a, &n, 64.0, 64.0, 23.0),
        Sky::ClearNight => { moon(&a, &n, 0.0, 0.0, 1.0); star(&a, 92.0, 38.0, 7.0, 1.0 - 0.6 * n.sway.abs()); star(&a, 78.0, 58.0, 4.0, 1.0 - 0.36 * n.sway.abs()); }
        Sky::PartlyDay => { sun(&a, &n, 45.0, 47.0, 18.5); cloud(&a, &n, 27.0, 29.0, 0.8, true); }
        Sky::PartlyNight => { moon(&a, &n, -13.0, -11.0, 0.86); cloud(&a, &n, 27.0, 29.0, 0.8, false); }
        Sky::Overcast => { fluffy(&a.moved(48.0 - 3.0 * n.sway, 12.0, 0.6), true, false); cloud(&a, &n, -2.0, 8.0, 0.96, false); }
        Sky::Fog => {
            cloud(&a, &n, 0.0, -9.0, 1.0, false);
            for (x, x2, y, way) in [(30.0, 88.0, 101.0, 4.0), (40.0, 100.0, 111.0, -4.0)] {
                a.moved(way * n.sway, 0.0, 1.0).line((x, y), (x2, y), 4.2, &Lin(x - 4.0, 0.0, x2 + 4.0, 0.0, &[(0.0, 0xDCE6F4, 0.25), (0.3, 0xF0F5FC, 0.95), (1.0, 0xA9BAD6, 0.45)]));
            }
        }
        Sky::Drizzle => { rain(&a, &n, 88.0, 6.0, 4.0); cloud(&a, &n, 0.0, -9.0, 1.0, false); }
        Sky::Rain => { rain(&a, &n, 88.0, 19.0, 5.0); cloud(&a, &n, 0.0, -9.0, 1.0, false); }
        Sky::ShowersDay => { sun(&a, &n, 42.0, 40.0, 16.0); rain(&a, &n, 94.0, 14.0, 4.6); cloud(&a, &n, 20.0, 13.0, 0.84, true); }
        Sky::ShowersNight => { moon(&a, &n, -13.0, -15.0, 0.8); rain(&a, &n, 94.0, 14.0, 4.6); cloud(&a, &n, 20.0, 13.0, 0.84, false); }
        Sky::Snow => {
            cloud(&a, &n, 0.0, -9.0, 1.0, false);
            for (i, (x, y, k)) in [(44.0, 102.0, 1.25), (64.0, 110.0, 1.05), (84.0, 101.0, 1.25)].into_iter().enumerate() {
                let (q, down, seen) = n.fall(i as u32, 2.0, 14.0);
                let f = a.moved(x - 45.4 * k + (q * TAU).sin() * 1.5, y - 102.8 * k + down, k).seen(seen);
                f.fill(FLAKE, &Lin(45.0, 96.0, 45.0, 109.0, &[(0.0, 0xFFFFFF, 1.0), (1.0, 0x8ECBE6, 1.0)]));
                f.edge(FLAKE, 0.7, &flat(&[(0.0, 0xCDEBF8, 1.0), (1.0, 0xCDEBF8, 1.0)]));
            }
        }
        Sky::Storm => {
            drop(&a, &n, 0, 42.0, 88.0, 16.0, 4.8); drop(&a, &n, 2, 90.0, 88.0, 16.0, 4.8);
            cloud(&a, &n, 0.0, -9.0, 1.0, false);
            let b = a.seen(n.flash());
            b.disc(63.0, 96.0, 30.0, &Rad(63.0, 96.0, 30.0, &[(0.0, 0xFFC23A, 0.5), (1.0, 0xFFC23A, 0.0)]));
            b.fill(BOLT, &Lin(66.0, 68.0, 58.0, 118.0, &[(0.0, 0xFFF0A8, 1.0), (0.4, 0xFFC93F, 1.0), (1.0, 0xEF8A10, 1.0)]));
            b.edge(BOLT, 1.0, &Lin(60.0, 68.0, 60.0, 105.0, &[(0.0, 0xFFFFFF, 0.8), (1.0, 0xFFFFFF, 0.0)]));
        }
    }
}

fn flat(stops: &[(f32, u32, f32)]) -> Paint<'_> { Lin(0.0, 0.0, 128.0, 0.0, stops) }

fn sun(a: &Art, n: &Now, x: f32, y: f32, q: f32) {
    a.disc(x, y, q * 2.5, &Rad(x, y, q * 2.5, &[(0.0, 0xFFC54A, 0.5), (0.45, 0xFFB52E, 0.2), (1.0, 0xFFB52E, 0.0)]));
    for i in 0..8 {
        let (s, c) = (i as f32 * 45.0 + n.turn()).to_radians().sin_cos();
        let (from, to) = (q * 1.42, q * 2.02);
        a.line((x + c * from, y + s * from), (x + c * to, y + s * to), q * 0.27, &Rad(x, y, to, &[(0.65, 0xFFD978, 1.0), (1.0, 0xF59E14, 1.0)]));
    }
    a.disc(x, y, q, &Rad(x - q * 0.35, y - q * 0.4, q * 1.5, &[(0.0, 0xFFF0B0, 1.0), (0.45, 0xFFC93F, 1.0), (1.0, 0xF0920F, 1.0)]));
    a.ring(x, y, q - 0.4, 0.8, &Lin(x, y - q, x, y + q * 0.4, &[(0.0, 0xFFFFFF, 0.75), (1.0, 0xFFFFFF, 0.0)]));
}

fn moon(a: &Art, n: &Now, x: f32, y: f32, k: f32) {
    let a = a.moved(x, y, k);
    a.disc(64.0, 64.0, 58.0, &Rad(66.0, 66.0, 58.0, &[(0.2, 0x72B9D5, 0.32), (1.0, 0x72B9D5, 0.0)]));
    let a = a.turned(5.0 * n.sway, 64.0, 64.0);
    a.fill(CRESCENT, &Lin(38.0, 30.0, 86.0, 102.0, &[(0.0, 0xE4F6FD, 1.0), (0.45, 0x8ACAE2, 1.0), (1.0, 0x4387B4, 1.0)]));
    for (x, y, q) in [(44.0, 60.0, 5.5), (58.0, 83.0, 4.0), (41.0, 76.0, 2.6)] { a.disc(x, y, q, &Rad(x - q * 0.2, y - q * 0.3, q * 1.1, &[(0.0, 0x3E7FA8, 0.42), (1.0, 0x3E7FA8, 0.12)])); }
    a.edge(CRESCENT, 1.0, &Lin(30.0, 30.0, 60.0, 90.0, &[(0.0, 0xFFFFFF, 0.8), (1.0, 0xFFFFFF, 0.0)]));
}
fn star(a: &Art, x: f32, y: f32, size: f32, seen: f32) { a.moved(x, y, size).seen(seen).fill(STAR, &flat(&[(0.0, 0xD9F1FB, 1.0), (1.0, 0xD9F1FB, 1.0)])); }

fn drop(a: &Art, n: &Now, i: u32, x: f32, y: f32, long: f32, wide: f32) {
    let (_, down, seen) = n.fall(i, 4.0, 12.0);
    let x2 = x - long * 0.22;
    a.moved(0.0, down, 1.0).seen(seen).line((x, y), (x2, y + long), wide, &Lin(x, y - 2.0, x2, y + long + 2.0, &[(0.0, 0xB9DEFF, 1.0), (0.5, 0x62B0FF, 1.0), (1.0, 0x2F80E8, 1.0)]));
}
fn rain(a: &Art, n: &Now, y: f32, long: f32, wide: f32) { for (i, x, d) in [(0, 48.0, 0.0), (1, 66.0, 5.0), (2, 84.0, 0.0)] { drop(a, n, i, x, y + d, long, wide); } }

fn cloud(a: &Art, n: &Now, x: f32, y: f32, k: f32, warm: bool) { fluffy(&a.moved(x + 2.2 * n.sway, y, k), false, warm); }
/// Light comes from the top left, and each round part of the cloud catches it. With a sun behind it, that side is warm.
fn fluffy(a: &Art, dark: bool, warm: bool) {
    let ([c1, c2, c3], light, low) = if dark { ([0xC3CDDD, 0x94A2B9, 0x66758F], 0xDCE4F0, 0x4A5872) } else { ([0xFFFFFF, 0xDFE8F6, 0x9FB3D3], 0xFFFFFF, 0x7E97C2) };
    a.fill(CLOUD, &Lin(56.0, 33.0, 70.0, 95.0, &[(0.0, c1, 1.0), (0.5, c2, 1.0), (1.0, c3, 1.0)]));
    a.within(CLOUD, 60.0, 97.0, 46.0, &Rad(60.0, 97.0, 46.0, &[(0.0, low, 0.55), (1.0, 0x7E97C2, 0.0)]));
    for (x, y, q, s) in [(43.0, 58.0, 20.0, 0.8), (71.0, 57.0, 26.0, 1.0), (33.0, 78.0, 17.0, 0.62), (96.0, 78.0, 17.0, 0.8)] {
        a.within(CLOUD, x, y, q, &Rad(x - q * 0.3, y - q * 0.42, q * 1.12, &[(0.0, light, s), (0.55, light, s * 0.42), (1.0, light, 0.0)]));
    }
    if warm { a.within(CLOUD, 32.0, 38.0, 46.0, &Rad(32.0, 38.0, 46.0, &[(0.0, 0xFFC04A, 0.75), (0.5, 0xFFC04A, 0.3), (1.0, 0xFFC04A, 0.0)])); }
    a.edge(CLOUD, 1.1, &Lin(60.0, 34.0, 66.0, 80.0, &[(0.0, 0xFFFFFF, 0.95), (1.0, 0xFFFFFF, 0.0)]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Gfx, Sheet};

    fn shot(gfx: &Gfx, sky: Sky, z: f32, at: f32) -> Vec<u8> {
        let n = (64.0 * z) as i32;
        let mut s = Sheet::new(n, n).unwrap();
        let pen = gfx.start(&s, z, true).unwrap();
        draw(&pen, sky, 9.0, 9.0, 46.0, at); pen.finish().unwrap();
        s.pixels().to_vec()
    }
    #[test]
    fn the_right_icon() {
        assert_eq!([0, 2, 3, 45, 53, 63, 81, 73, 86, 96].map(|c| sky(c, true).1), [Sky::ClearDay, Sky::PartlyDay, Sky::Overcast, Sky::Fog, Sky::Drizzle, Sky::Rain, Sky::ShowersDay, Sky::Snow, Sky::Snow, Sky::Storm]);
        assert_eq!([1, 2, 80].map(|c| sky(c, false).1), [Sky::ClearNight, Sky::PartlyNight, Sky::ShowersNight]);
    }
    /// Every icon moves, never by a jump, and rests exactly where it began.
    #[test]
    fn moves_and_comes_back() {
        crate::lang::set("English");
        let gfx = Gfx::new().unwrap();
        for sky in ALL {
            let still = shot(&gfx, sky, 1.25, 0.0);
            assert!(still.iter().any(|v| *v > 0) && still == shot(&gfx, sky, 1.25, 1.0), "{sky:?}");
            assert!((1..8).any(|i| shot(&gfx, sky, 1.25, i as f32 / 8.0) != still), "{sky:?} stands still");
            // nothing reaches the border of its place, also while it moves
            for at in [0.0, 0.25, 0.4, 0.7] { let (px, n) = (shot(&gfx, sky, 1.25, at), 80); for i in 0..n { for k in [i, (n - 1) * n + i, i * n, i * n + n - 1] { assert!(px[k * 4 + 3] < 6, "{sky:?} {at}"); } } }
        }
        for i in 0..3 { for times in [2.0, 4.0] {
            let mut last = Now::new(0.0).fall(i, times, 12.0);
            for k in 1..=2000 { let now = Now::new(k as f32 / 2000.0).fall(i, times, 12.0); let jump = (now.1 - last.1).abs(); assert!(jump < 0.4 || now.2.min(last.2) < 0.2, "{i} {k} {jump}"); last = now; }
        } }
    }
    /// Drawn on its own part, the icon is the same as on the whole sheet, in both directions.
    #[test]
    fn the_same_on_its_part() {
        for arabic in [false, true] {
            crate::lang::set(if arabic { "Arabic" } else { "English" });
            let gfx = Gfx::new().unwrap();
            let z = 1.25;
            let w = (crate::ui::WIDTH * z) as i32;
            let (mut a, mut b) = (Sheet::new(w, 200).unwrap(), Sheet::new(w, 200).unwrap());
            let place = crate::gfx::r(260.0, 20.0, 46.0, 46.0);
            let p = { let p = place.grow(4.0); if arabic { crate::gfx::r(crate::ui::WIDTH - p.x - p.w, p.y, p.w, p.h) } else { p } };
            for (s, part) in [(&a, false), (&b, true)] {
                let pen = if part { gfx.start_in(s, z, &crate::gfx::r(p.x * z, p.y * z, p.w * z, p.h * z)) } else { gfx.start(s, z, true) }.unwrap();
                draw(&pen, Sky::ShowersDay, place.x, place.y, 46.0, 0.3); pen.finish().unwrap();
            }
            let seen = a.pixels().iter().any(|v| *v > 0);
            let far = a.pixels().iter().zip(b.pixels()).map(|(x, y)| x.abs_diff(*y)).max().unwrap();
            assert!(seen && far <= 2, "{arabic} {far}");
        }
        crate::lang::set("English");
    }
    #[test]
    #[ignore]
    fn weather_pictures() {
        crate::lang::set("English");
        let gfx = Gfx::new().unwrap();
        let (z, w, h) = (1.0, 12 * 140, 3 * 150);
        let mut s = Sheet::new(w, h).unwrap();
        let pen = gfx.start(&s, z, true).unwrap();
        pen.fill(crate::gfx::r(0.0, 0.0, w as f32, h as f32), 0.0, crate::gfx::C(0xFF1D2026));
        for (i, sky) in ALL.into_iter().enumerate() { let x = i as f32 * 140.0; draw(&pen, sky, x + 6.0, 10.0, 128.0, 0.0); draw(&pen, sky, x + 6.0, 160.0, 128.0, 0.36); draw(&pen, sky, x + 46.0, 330.0, 46.0, 0.0); }
        pen.finish().unwrap();
        let mut o = b"BM".to_vec();
        for n in [54 + w * h * 4, 0, 54, 40, w, -h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(n.to_le_bytes()); }
        o.extend_from_slice(s.pixels());
        std::fs::write(format!("{}/page-weather.bmp", std::env::var("SHOTS").unwrap()), o).unwrap();
        // on a sheet as large as the panel: the whole of it, or only the part of the icon
        let big = Sheet::new(480, 1290).unwrap();
        for part in [false, true] {
            let t = std::time::Instant::now();
            for i in 0..100 { let pen = if part { gfx.start_in(&big, 1.25, &crate::gfx::r(330.0, 25.0, 68.0, 68.0)) } else { gfx.start(&big, 1.25, false) }.unwrap(); draw(&pen, Sky::ShowersDay, 267.0, 23.0, 46.0, i as f32 / 100.0); pen.finish().unwrap(); }
            println!("one icon, only its part {part}: {:.2} ms", t.elapsed().as_secs_f32() * 10.0);
        }
    }
}
