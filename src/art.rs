//! The small drawings: the skyline at the top, the prayer icons and the weather.
use crate::gfx::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sky { Dawn, Day, Sunset, Night }

/// The sky that fits the time, from today's own prayer times.
pub fn sky(min: i64, fajr: i64, maghrib: i64) -> Sky {
    if min >= fajr && min < fajr + 105 { Sky::Dawn }
    else if min >= maghrib - 60 && min < maghrib + 40 { Sky::Sunset }
    else if min >= fajr && min < maghrib { Sky::Day }
    else { Sky::Night }
}

const LAMP: C = C(0xFFF6C85A);

pub fn skyline(p: &Pen, a: R, radius: f32, sky: Sky) {
    let (top, mid, low, far, near) = match sky {
        Sky::Dawn => (0xFF1B2742, 0xFF5B5878, 0xFFD9A08A, 0xFF4A4760, 0xFF1C2033),
        Sky::Day => (0xFF174059, 0xFF35718A, 0xFF8DB9BF, 0xFF3D6F80, 0xFF143443),
        Sky::Sunset => (0xFF221F38, 0xFF7A4650, 0xFFEDA552, 0xFF5C3A45, 0xFF1D1722),
        Sky::Night => (0xFF070D1A, 0xFF101C31, 0xFF2A3D5C, 0xFF1A2740, 0xFF070C16),
    };
    p.inside(a, radius);
    p.blend(a, 0.0, &[(0.0, C(top)), (0.4, C(mid)), (0.82, C(low))], true);
    let bottom = a.y + a.h;
    if sky == Sky::Night || sky == Sky::Dawn {
        for i in 0..34u32 {
            let (x, y) = ((i * 137 + 23) % 356, (i * 53 + 11) % 62);
            let s = if i % 5 == 0 { 1.8 } else { 1.1 };
            p.fill(r(a.x + x as f32, a.y + y as f32, s, s), s / 2.0, C(0xFFFFFFFF).alpha(if sky == Sky::Night { 0.75 } else { 0.3 }));
        }
    }
    let lit = sky != Sky::Day;
    for (row, colour, base, step) in [(0u32, far, 25.0, 19.0), (1, near, 13.0, 23.0)] {
        let mut x = a.x - 6.0;
        let mut i = 0u32;
        while x < a.x + a.w {
            let n = (i * 7 + row * 5 + i * i * 3) % 11;
            let h = base + n as f32 * 1.1;
            p.fill(r(x, bottom - h, step + 1.0, h), 0.0, C(colour));
            if n % 4 == 1 { p.disc(x + step / 2.0, bottom - h, 5.5, C(colour)); }
            if n % 5 == 2 { p.fill(r(x + 4.0, bottom - h - 10.0, 4.5, 10.0), 0.0, C(colour)); }
            if lit && row == 1 && n % 3 != 0 { p.fill(r(x + 6.0 + n as f32, bottom - h + 5.0, 2.0, 3.0), 0.0, LAMP.alpha(0.8)); }
            x += step; i += 1;
        }
        // the great minaret stands between the two rows of houses
        if row == 0 {
            let (cx, t, c) = (a.x + a.w * 0.6, bottom - 96.0f32.min(a.h - 8.0), C(near));
            p.fill(r(cx - 0.7, t, 1.4, 10.0), 0.0, c);
            for (k, s) in [(3.0, 1.8), (6.5, 1.4)] { p.disc(cx, t + k, s, c); }
            p.poly(&[(cx, t + 7.0), (cx + 5.0, t + 14.0), (cx - 5.0, t + 14.0)], c);
            p.fill(r(cx - 5.0, t + 14.0, 10.0, 15.0), 0.0, c);
            for k in 0..5 { p.fill(r(cx - 10.5 + k as f32 * 4.5, t + 26.5, 3.0, 3.0), 0.0, c); }
            p.fill(r(cx - 10.5, t + 29.0, 21.0, 90.0), 0.0, c);
            let g = if lit { LAMP.alpha(0.9) } else { C(0xFFFFFFFF).alpha(0.28) };
            p.fill(r(cx - 1.5, t + 18.0, 3.0, 7.0), 1.5, g);
            p.fill(r(cx - 8.0, t + 34.0, 16.0, 1.5), 0.0, g);
            for k in 0..3 { p.fill(r(cx - 6.5 + k as f32 * 5.0, t + 39.0, 3.0, 8.0), 1.5, g); }
            p.fill(r(cx - 1.5, t + 54.0, 3.0, 7.0), 1.5, g);
        }
    }
    // a soft shade under the words on both sides
    p.blend(a, 0.0, &[(0.0, C(0xA8000000)), (0.38, C(0x70000000)), (0.52, C(0x10000000)), (0.68, C(0x10000000)), (0.8, C(0x60000000)), (1.0, C(0x90000000))], false);
    p.outside();
}

fn sun(p: &Pen, x: f32, y: f32, s: f32, c: C, half: bool) {
    p.disc(x, y, s, c);
    for k in 0..8 {
        let t = k as f32 * std::f32::consts::FRAC_PI_4;
        if half && t.sin() > -0.1 && k != 0 && k != 4 { continue; }
        let (dx, dy) = (t.cos(), t.sin());
        p.stroke(x + dx * s * 1.5, y + dy * s * 1.5, x + dx * s * 2.05, y + dy * s * 2.05, c, 1.6);
    }
}

/// Icons that follow the sun: moon over the horizon, high sun, low sun, setting sun, moon with stars.
pub fn prayer(p: &Pen, i: usize, x: f32, y: f32, c: C) {
    let ground = |w: f32| p.fill(r(x - w, y + 7.5, 2.0 * w, 1.6), 0.8, c);
    match i {
        0 => { p.moon(x, y - 1.5, 6.5, c); ground(9.0); }
        1 => sun(p, x, y, 4.6, c, false),
        2 => { sun(p, x, y - 2.0, 3.6, c, false); ground(9.0); }
        3 => { p.clip(r(x - 14.0, y - 14.0, 28.0, 19.0)); sun(p, x, y + 5.0, 5.2, c, true); p.unclip(); ground(11.0); }
        _ => { p.moon(x - 1.5, y, 7.5, c); p.disc(x + 6.0, y - 5.0, 1.3, c); p.disc(x + 8.5, y + 0.5, 1.0, c); }
    }
}

pub fn mosque(p: &Pen, x: f32, y: f32, c: C) {
    p.fill(r(x, y + 9.0, 14.0, 8.0), 1.0, c);
    p.clip(r(x, y, 14.0, 8.0)); p.disc(x + 7.0, y + 8.5, 5.2, c); p.unclip();
    p.fill(r(x + 6.3, y, 1.4, 4.0), 0.0, c);
    p.fill(r(x + 15.5, y + 3.0, 3.0, 14.0), 0.5, c);
    p.poly(&[(x + 17.0, y - 0.5), (x + 18.9, y + 3.2), (x + 15.1, y + 3.2)], c);
}

pub fn weather(p: &Pen, x: f32, y: f32, code: u32, day: bool) {
    let (cloud, wet) = (C(0xFFE9EEF3), C(0xFF8CC8F2));
    let puff = |x: f32, y: f32| { p.disc(x - 6.0, y + 2.0, 5.0, cloud); p.disc(x + 0.5, y - 1.5, 6.8, cloud); p.disc(x + 7.0, y + 2.2, 4.8, cloud); p.fill(r(x - 6.0, y + 1.0, 13.0, 6.0), 3.0, cloud); };
    let light = |x: f32, y: f32, s: f32| if day { sun(p, x, y, s, LAMP, false) } else { p.moon(x, y, s * 1.5, C(0xFFF3E3B0)) };
    match code {
        0 | 1 => light(x, y, 6.2),
        2 => { light(x + 5.0, y - 5.0, 5.0); puff(x - 2.0, y + 3.0); }
        3 => puff(x, y),
        45 | 48 => { puff(x, y - 4.0); for k in 0..2 { p.fill(r(x - 9.0, y + 6.0 + 4.0 * k as f32, 18.0, 1.8), 0.9, cloud.alpha(0.7)); } }
        _ => {
            puff(x, y - 4.0);
            match code {
                71..=77 | 85 | 86 => for k in 0..3 { p.disc(x - 6.0 + 6.0 * k as f32, y + 8.0 + (k % 2) as f32 * 3.0, 1.6, C(0xFFFFFFFF)); },
                95.. => p.poly(&[(x + 2.0, y + 2.0), (x - 4.0, y + 9.0), (x - 0.5, y + 9.0), (x - 2.0, y + 15.0), (x + 5.0, y + 7.0), (x + 1.0, y + 7.0)], LAMP),
                _ => for k in 0..3 { let d = x - 5.0 + 5.5 * k as f32; p.stroke(d, y + 6.0, d - 2.0, y + 11.0, wet, 1.8); },
            }
        }
    }
}
