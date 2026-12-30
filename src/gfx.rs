//! Drawing: Direct2D into a picture that Windows shows as a see-through window.
use crate::{icons, lang};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use windows::{core::{w, Result}, Win32::{Foundation::*, Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, Gdi::*}}};
use windows_numerics::{Matrix3x2, Vector2};

/// Colours that run along a line or out from a point; each stop is its place, colour and strength.
pub enum Paint<'a> { Lin(f32, f32, f32, f32, &'a [(f32, u32, f32)]), Rad(f32, f32, f32, &'a [(f32, u32, f32)]) }
/// First `a`, then `b`.
fn join(a: &Matrix3x2, b: &Matrix3x2) -> Matrix3x2 {
    Matrix3x2 { M11: a.M11 * b.M11 + a.M12 * b.M21, M12: a.M11 * b.M12 + a.M12 * b.M22, M21: a.M21 * b.M11 + a.M22 * b.M21, M22: a.M21 * b.M12 + a.M22 * b.M22,
        M31: a.M31 * b.M11 + a.M32 * b.M21 + b.M31, M32: a.M31 * b.M12 + a.M32 * b.M22 + b.M32 }
}
/// Draws in its own small world, which can be moved, turned, made smaller and faded.
pub struct Art<'a> { pen: &'a Pen, base: Matrix3x2, m: Matrix3x2, seen: f32 }
impl Art<'_> {
    pub fn moved(&self, x: f32, y: f32, k: f32) -> Self { Art { m: join(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: x, M32: y }, &self.m), ..*self } }
    pub fn turned(&self, angle: f32, x: f32, y: f32) -> Self {
        let (s, c) = angle.to_radians().sin_cos();
        Art { m: join(&Matrix3x2 { M11: c, M12: s, M21: -s, M22: c, M31: x - x * c + y * s, M32: y - x * s - y * c }, &self.m), ..*self }
    }
    pub fn seen(&self, k: f32) -> Self { Art { seen: self.seen * k, ..*self } }

    fn with(&self, p: &Paint, f: impl FnOnce(&ID2D1DCRenderTarget, &ID2D1Brush)) {
        let rt = &self.pen.rt;
        let (at, stops) = match *p { Paint::Lin(x, y, x2, y2, s) => ([x, y, x2, y2], s), Paint::Rad(x, y, q, s) => ([x, y, q, f32::NAN], s) };
        let key: Vec<u32> = at.iter().map(|v| v.to_bits()).chain(stops.iter().flat_map(|s| [s.0.to_bits(), s.1, s.2.to_bits()])).collect();
        let old = self.pen.runs.borrow().get(&key).cloned();
        let made = || unsafe {
            let s: Vec<_> = stops.iter().map(|(at, c, k)| D2D1_GRADIENT_STOP { position: *at, color: C(0xFF000000 | c).alpha(*k).d2d() }).collect();
            let all = rt.CreateGradientStopCollection(&s, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok()?;
            let b: ID2D1Brush = match *p {
                Paint::Lin(x, y, x2, y2, _) => rt.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: x, Y: y }, endPoint: Vector2 { X: x2, Y: y2 } }, None, &all).ok()?.into(),
                Paint::Rad(x, y, q, _) => rt.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { X: x, Y: y }, gradientOriginOffset: Vector2::default(), radiusX: q, radiusY: q }, None, &all).ok()?.into(),
            };
            self.pen.runs.borrow_mut().insert(key, b.clone());
            Some(b)
        };
        let Some(b) = old.or_else(made) else { return };
        unsafe { b.SetOpacity(self.seen); rt.SetTransform(&self.m); f(rt, &b); rt.SetTransform(&self.base); }
    }
    /// A shape, or with a circle only what lies in both.
    fn shape(&self, path: &'static str, circle: Option<(f32, f32, f32)>) -> Option<ID2D1PathGeometry> {
        let key = (path, circle.map_or([0; 3], |c| [c.0 as i32, c.1 as i32, c.2 as i32]));
        if let Some(g) = self.pen.shapes.borrow().get(&key) { return Some(g.clone()); }
        let g = match circle {
            None => self.pen.shape(path, 0.0, 0.0, 1.0, false)?,
            Some((x, y, q)) => unsafe {
                let (whole, g) = (self.shape(path, None)?, self.pen.d2d.CreatePathGeometry().ok()?);
                let round = self.pen.d2d.CreateEllipseGeometry(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: q, radiusY: q }).ok()?;
                let s = g.Open().ok()?;
                whole.CombineWithGeometry(&round, D2D1_COMBINE_MODE_INTERSECT, None, 0.02, &s).ok()?;
                s.Close().ok()?;
                g
            },
        };
        self.pen.shapes.borrow_mut().insert(key, g.clone());
        Some(g)
    }
    pub fn fill(&self, path: &'static str, p: &Paint) { if let Some(g) = self.shape(path, None) { self.with(p, |rt, b| unsafe { rt.FillGeometry(&g, b, None) }); } }
    pub fn within(&self, path: &'static str, x: f32, y: f32, q: f32, p: &Paint) { if let Some(g) = self.shape(path, Some((x, y, q))) { self.with(p, |rt, b| unsafe { rt.FillGeometry(&g, b, None) }); } }
    pub fn edge(&self, path: &'static str, width: f32, p: &Paint) { if let Some(g) = self.shape(path, None) { self.with(p, |rt, b| unsafe { rt.DrawGeometry(&g, b, width, &self.pen.round) }); } }
    pub fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, p: &Paint) { self.with(p, |rt, c| unsafe { rt.DrawLine(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 }, c, width, &self.pen.round) }); }
    pub fn disc(&self, x: f32, y: f32, q: f32, p: &Paint) { self.with(p, |rt, b| unsafe { rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: q, radiusY: q }, b) }); }
    pub fn ring(&self, x: f32, y: f32, q: f32, width: f32, p: &Paint) { self.with(p, |rt, b| unsafe { rt.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: q, radiusY: q }, b, width, None) }); }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
impl R {
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h }
    pub fn grow(&self, d: f32) -> R { r(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d) }
    pub fn both(&self, o: &R) -> R {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        r(x, y, ((self.x + self.w).min(o.x + o.w) - x).max(0.0), ((self.y + self.h).min(o.y + o.h) - y).max(0.0))
    }
    fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h } }
}

/// Turns a place around on a sheet of some width, when the panel is read from right to left.
pub fn flip(a: &R, wide: f32) -> R { if lang::rtl() { r(wide - a.x - a.w, a.y, a.w, a.h) } else { *a } }

/// 0xAARRGGBB
#[derive(Clone, Copy, PartialEq)]
pub struct C(pub u32);
impl C {
    pub fn alpha(self, a: f32) -> C { C((self.0 & 0xFFFFFF) | (((a * 255.0) as u32) << 24)) }
    /// The same colour, seen through: 1 keeps it, 0 hides it.
    pub fn seen(self, k: f32) -> C { self.alpha((self.0 >> 24) as f32 / 255.0 * k) }
    /// Between this colour (0) and another one (1).
    pub fn mix(self, o: C, t: f32) -> C { C([24, 16, 8, 0].into_iter().fold(0, |all, s| { let f = |c: C| ((c.0 >> s) & 255) as f32; all | (((f(self) + (f(o) - f(self)) * t).round() as u32) << s) })) }
    /// A light colour from the rainbow, 0 to 360, bright enough for dark words on it.
    pub fn hue(h: f32) -> C { C::hsl(h, 0.8, 0.74) }
    /// Hue from 0 to 360, saturation and lightness from 0 to 1.
    pub fn hsl(h: f32, s: f32, l: f32) -> C {
        let a = s * l.min(1.0 - l);
        let f = |n: f32| { let k = (n + h / 30.0).rem_euclid(12.0); l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0) };
        C([f(0.0), f(8.0), f(4.0)].into_iter().fold(0xFF, |all, v| (all << 8) | (v * 255.0).round() as u32))
    }
    fn d2d(self) -> D2D1_COLOR_F { let f = |s: u32| ((self.0 >> s) & 255) as f32 / 255.0; D2D1_COLOR_F { r: f(16), g: f(8), b: f(0), a: f(24) } }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Al { Left, Mid, Right }
#[derive(Clone, Copy)]
pub struct Font { pub size: f32, pub weight: i32 }
pub const fn f(size: f32) -> Font { Font { size, weight: 400 } }
pub const fn semi(size: f32) -> Font { Font { size, weight: 600 } }
pub const fn light(size: f32) -> Font { Font { size, weight: 300 } }

/// The picture itself: a memory bitmap of the panel's size in pixels.
pub struct Sheet { pub dc: HDC, bmp: HBITMAP, old: HGDIOBJ, pub w: i32, pub h: i32, bits: *mut u8 }
impl Sheet {
    pub fn new(w: i32, h: i32) -> Result<Sheet> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bmp = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) { Ok(b) => b, Err(e) => { let _ = DeleteDC(dc); return Err(e); } };
            let old = SelectObject(dc, bmp.into());
            Ok(Sheet { dc, bmp, old, w, h, bits: bits as *mut u8 })
        }
    }
    /// Takes over the picture of another sheet of the same size.
    pub fn copy(&mut self, o: &mut Sheet) { if (self.w, self.h) == (o.w, o.h) { self.pixels().copy_from_slice(o.pixels()); } }
    /// Puts the old and the new page together over the empty panel: this sheet holds the whole new page, `base` the panel alone, `old` what was on the screen.
    /// `shift` moves the old page (in pixels), `inside` is where the new page shows, and from the row `foot` on there is only the new picture.
    /// The old panel can have been higher or lower: from its own foot `old_foot` on nothing of it is used.
    pub fn turn(&mut self, base: &mut Sheet, old: &mut Sheet, (was, shift, new): (f32, i32, f32), inside: Option<(R, f32)>, foot: usize, old_foot: usize) {
        if (self.w, self.h) != (base.w, base.h) || (self.w, self.h) != (old.w, old.h) { return; }
        let (w, h) = (self.w as usize, self.h as usize);
        let was = ((1.0 - new) * was * 256.0) as i32;
        let (px, b, o) = (self.pixels(), base.pixels(), old.pixels());
        // the bytes of the old page that stay in the picture, and where they go
        let (to, from) = (shift.clamp(0, w as i32) as usize * 4, (-shift).clamp(0, w as i32) as usize * 4);
        let long = w * 4 - to.max(from);
        for j in 0..h.min(foot) {
            let row = j * w * 4..(j + 1) * w * 4;
            let (p, b, o) = (&mut px[row.clone()], &b[row.clone()], &o[row]);
            // how much of the new page there is along this row, and from where to where
            let v = j as f32 + 0.5;
            let (left, right, k) = match &inside {
                None => (0.0, w as f32, new),
                Some((a, q)) => {
                    let up = (q - (v - a.y).min(a.y + a.h - v)).clamp(0.0, *q);
                    let d = q - (q * q - up * up).max(0.0).sqrt();
                    (a.x + d, a.x + a.w - d, new * ((v - a.y).min(a.y + a.h - v) + 0.5).clamp(0.0, 1.0))
                }
            };
            let part = |p: &mut [u8], b: &[u8], k: i32| for (p, b) in p.iter_mut().zip(b) { *p = (*b as i32 + (((*p as i32 - *b as i32) * k) >> 8)) as u8; };
            let (x, x2) = (left.ceil().clamp(0.0, w as f32) as usize, right.floor().clamp(0.0, w as f32) as usize);
            if k <= 0.0 || x >= x2 { p.copy_from_slice(b); } else {
                // the two pixels at the sides are covered only in part
                let sides = [(x as i32 - 1, x as f32 - left), (x2 as i32, right - x2 as f32)];
                let edge = sides.map(|(i, part)| (i >= 0 && i < w as i32).then(|| { let i = i as usize * 4; (i, part, [p[i], p[i + 1], p[i + 2], p[i + 3]]) }));
                part(&mut p[x * 4..x2 * 4], &b[x * 4..x2 * 4], (k * 256.0) as i32);
                p[..x * 4].copy_from_slice(&b[..x * 4]); p[x2 * 4..].copy_from_slice(&b[x2 * 4..]);
                for (i, much, mut c) in edge.into_iter().flatten() { part(&mut c, &b[i..i + 4], (k * much * 256.0) as i32); p[i..i + 4].copy_from_slice(&c); }
            }
            if was > 0 && j < old_foot {
                // only what stood on the panel moves, never the panel itself
                for ((p, o), b) in p[to..to + long].iter_mut().zip(&o[from..from + long]).zip(&b[from..from + long]) { *p = (*p as i32 + (((*o as i32 - *b as i32) * was) >> 8)).clamp(0, 255) as u8; }
                for (p, b) in p.chunks_exact_mut(4).zip(b.chunks_exact(4)) { p[3] = b[3]; for c in 0..3 { p[c] = p[c].min(b[3]); } }
            }
        }
    }
    /// Takes over one part of another sheet of the same size.
    pub fn copy_part(&mut self, o: &mut Sheet, a: &R) {
        if (self.w, self.h) != (o.w, o.h) { return; }
        let Some((x, y, x2, y2)) = self.within(a) else { return };
        let row = self.w as usize * 4;
        let (to, from) = (self.pixels(), o.pixels());
        for j in y..y2 { let n = j * row + x * 4..j * row + x2 * 4; to[n.clone()].copy_from_slice(&from[n]); }
    }
    /// The whole pixels a box touches.
    pub fn within(&self, a: &R) -> Option<(usize, usize, usize, usize)> {
        let (x, y) = (a.x.floor().max(0.0) as usize, a.y.floor().max(0.0) as usize);
        let (x2, y2) = ((a.x + a.w).ceil().clamp(0.0, self.w as f32) as usize, (a.y + a.h).ceil().clamp(0.0, self.h as f32) as usize);
        (x < x2 && y < y2).then_some((x, y, x2, y2))
    }
    /// Blurs what is already in the picture, inside a box with round corners (all in pixels). 0 leaves it, 1 blurs it fully.
    pub fn frost(&mut self, a: R, radius: f32, k: f32) {
        let b = a.both(&r(0.0, 0.0, self.w as f32, self.h as f32));
        let (x, y, w, h, row) = (b.x as usize, b.y as usize, b.w as usize, b.h as usize, self.w as usize * 4);
        if w == 0 || h == 0 { return; }
        let px = self.pixels();
        let mut p: Vec<u8> = (y..y + h).flat_map(|j| px[j * row + x * 4..(j * row) + (x + w) * 4].iter().copied()).collect();
        for _ in 0..4 { p = blur(&p, w, h, 4, w * 4, 3); p = blur(&p, h, w, w * 4, 4, 3); }
        let out = |v: usize, len: usize| (radius - (v as f32 + 0.5).min(len as f32 - v as f32 - 0.5)).max(0.0);
        for j in 0..h { for i in 0..w {
            // how much of this pixel lies inside the round corner
            let part = (radius - out(i, w).hypot(out(j, h)) + 0.5).clamp(0.0, 1.0) * k.clamp(0.0, 1.0);
            for c in 0..3 { let v = &mut px[(y + j) * row + (x + i) * 4 + c]; *v = (*v as f32 + (p[(j * w + i) * 4 + c] as f32 - *v as f32) * part).round() as u8; }
        } }
    }
    pub fn pixels(&mut self) -> &mut [u8] { unsafe { let _ = GdiFlush(); std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) } }
}
impl Drop for Sheet { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.bmp.into()); let _ = DeleteDC(self.dc); } } }

/// The emoji among the older signs of Unicode: these always come in colour.
const PLAIN: [u16; 53] = [0x231A, 0x231B, 0x23E9, 0x23EA, 0x23EB, 0x23EC, 0x23F0, 0x23F3, 0x25FD, 0x25FE, 0x2614, 0x2615, 0x267F, 0x2693, 0x26A1, 0x26AA, 0x26AB, 0x26BD, 0x26BE, 0x26C4, 0x26C5, 0x26CE, 0x26D4, 0x26EA, 0x26F2, 0x26F3,
    0x26F5, 0x26FA, 0x26FD, 0x2705, 0x270A, 0x270B, 0x2728, 0x274C, 0x274E, 0x2753, 0x2754, 0x2755, 0x2757, 0x2795, 0x2796, 0x2797, 0x27B0, 0x27BF, 0x2B1B, 0x2B1C, 0x2B50, 0x2B55, 0x2648, 0x264C, 0x264F, 0x2652, 0x2653];
/// The glass: a small, blurred picture of what is behind the panel, taken once as it opens.
pub fn behind(x: i32, y: i32, w: i32, h: i32) -> Option<Sheet> {
    const SHRINK: i32 = 4;
    let mut s = Sheet::new((w / SHRINK).max(1), (h / SHRINK).max(1)).ok()?;
    unsafe {
        let screen = GetDC(None);
        SetStretchBltMode(s.dc, HALFTONE);
        let ok = StretchBlt(s.dc, 0, 0, s.w, s.h, Some(screen), x, y, w, h, SRCCOPY).as_bool();
        ReleaseDC(None, screen);
        if !ok { return None; }
    }
    let (w, h) = (s.w as usize, s.h as usize);
    let px = s.pixels();
    let mut a = px.to_vec();
    for _ in 0..3 { a = blur(&a, w, h, 4, w * 4, 3); a = blur(&a, h, w, w * 4, 4, 3); }
    // stronger colours, and bright places held back so that white text can always be read
    for p in a.chunks_exact_mut(4) {
        let grey = (p[0] as f32 * 0.11 + p[1] as f32 * 0.59 + p[2] as f32 * 0.30).min(255.0);
        for v in &mut p[..3] { let c = (grey + (*v as f32 - grey) * 1.4).max(0.0); *v = (8.0 + c * 1.3 / (1.0 + c / 105.0)).min(255.0) as u8; }
        p[3] = 255;
    }
    px.copy_from_slice(&a);
    Some(s)
}

/// Every point becomes the mean of itself and `k` neighbours on both sides.
pub fn blur(a: &[u8], len: usize, lines: usize, step: usize, line: usize, k: isize) -> Vec<u8> {
    let mut o = a.to_vec();
    let last = len as isize - 1;
    for y in 0..lines {
        for c in 0..3 {
            let at = |i: isize| a[y * line + c + i.clamp(0, last) as usize * step] as i32;
            let mut sum: i32 = (-k..=k).map(at).sum();
            for x in 0..len as isize {
                o[y * line + c + x as usize * step] = (sum / (2 * k as i32 + 1)) as u8;
                sum += at(x + k + 1) - at(x - k);
            }
        }
    }
    o
}

/// Text that was measured before, by its words, size, weight, width and wrapping.
type Texts = HashMap<(String, u32, i32, u32, bool, bool), IDWriteTextLayout>;
/// Shapes of the weather icons, whole or only what lies in a circle. They are the same for every size.
type Shapes = HashMap<(&'static str, [i32; 3]), ID2D1PathGeometry>;
/// Their colour runs, by all their numbers. They belong to the target they were made for.
type Runs = HashMap<Vec<u32>, ID2D1Brush>;
/// What is made once and used for every picture.
pub struct Gfx { d2d: ID2D1Factory, dw: IDWriteFactory, round: ID2D1StrokeStyle, rt: RefCell<Option<(f32, ID2D1DCRenderTarget)>>, texts: Rc<RefCell<Texts>>, shapes: Rc<RefCell<Shapes>>, runs: Rc<RefCell<Runs>>, wide: f32 }

impl Gfx {
    pub fn new() -> Result<Gfx> { Gfx::sized(crate::ui::WIDTH) }
    /// For sheets of another width.
    pub fn sized(wide: f32) -> Result<Gfx> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let round = d2d.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, ..Default::default() }, None)?;
            Ok(Gfx { d2d, dw: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?, round, rt: RefCell::new(None), texts: Rc::default(), shapes: Rc::default(), runs: Rc::default(), wide })
        }
    }
    /// Gives the memory back while the panel is hidden, or after drawing failed.
    pub fn forget(&self) { *self.rt.borrow_mut() = None; self.texts.take(); self.shapes.take(); self.runs.take(); }

    /// How many texts are kept.
    #[cfg(test)]
    pub fn kept(&self) -> usize { self.texts.borrow().len() }
    /// Begins a picture: an empty one, or on top of what is there.
    pub fn start(&self, sheet: &Sheet, scale: f32, empty: bool) -> Result<Pen> { self.begin(sheet, scale, empty, RECT { left: 0, top: 0, right: sheet.w, bottom: sheet.h }) }
    /// Draws on top of a small part only, given in pixels: Windows then does not have to take the whole picture in and out again.
    pub fn start_in(&self, sheet: &Sheet, scale: f32, part: &R) -> Result<Pen> {
        let a = RECT { left: (part.x.floor() as i32).clamp(0, sheet.w - 1), top: (part.y.floor() as i32).clamp(0, sheet.h - 1), right: ((part.x + part.w).ceil() as i32).clamp(1, sheet.w), bottom: ((part.y + part.h).ceil() as i32).clamp(1, sheet.h) };
        let pen = self.begin(sheet, scale, false, a)?;
        unsafe { pen.rt.SetTransform(&Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: -a.left as f32 / scale, M32: -a.top as f32 / scale }); }
        Ok(pen)
    }
    fn begin(&self, sheet: &Sheet, scale: f32, empty: bool, part: RECT) -> Result<Pen> {
        unsafe {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, // no graphics-card memory is taken; one picture costs a few milliseconds
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0 * scale, dpiY: 96.0 * scale, ..Default::default()
            };
            let old = self.rt.borrow().as_ref().filter(|r| r.0 == scale).map(|r| r.1.clone());
            let rt = match old { Some(r) => r, None => { self.runs.take(); let r = self.d2d.CreateDCRenderTarget(&props)?; *self.rt.borrow_mut() = Some((scale, r.clone())); r } };
            rt.BindDC(sheet.dc, &part)?;
            rt.SetTransform(&Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 });
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            rt.BeginDraw();
            if empty { rt.Clear(None); }
            if self.texts.borrow().len() > 400 { self.texts.borrow_mut().clear(); }
            Ok(Pen { rt, dw: self.dw.clone(), d2d: self.d2d.clone(), round: self.round.clone(), texts: self.texts.clone(), shapes: self.shapes.clone(), runs: self.runs.clone(), wide: if lang::rtl() { self.wide } else { 0.0 } })
        }
    }
}

/// All places are given from the left. With `wide` above zero (Arabic) they are turned around on a sheet of that width; the light on the glass stays where it is.
pub struct Pen { rt: ID2D1DCRenderTarget, dw: IDWriteFactory, d2d: ID2D1Factory, round: ID2D1StrokeStyle, texts: Rc<RefCell<Texts>>, shapes: Rc<RefCell<Shapes>>, runs: Rc<RefCell<Runs>>, wide: f32 }

impl Pen {
    /// Pixels for one unit of length.
    pub fn scale(&self) -> f32 { let (mut x, mut y) = (96.0, 96.0); unsafe { self.rt.GetDpi(&mut x, &mut y); } x / 96.0 }
    pub fn finish(self) -> Result<()> { unsafe { self.rt.EndDraw(None, None) } }

    fn turned(&self) -> bool { self.wide > 0.0 }
    fn at(&self, a: R) -> R { if self.turned() { r(self.wide - a.x - a.w, a.y, a.w, a.h) } else { a } }
    fn brush(&self, c: C) -> Option<ID2D1SolidColorBrush> { unsafe { self.rt.CreateSolidColorBrush(&c.d2d(), None).ok() } }

    pub fn fill(&self, a: R, radius: f32, c: C) {
        let a = self.at(a);
        if let Some(b) = self.brush(c) { unsafe { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: a.d2d(), radiusX: radius, radiusY: radius }, &b); } }
    }

    /// A line icon from `icons.rs`, drawn on a 24 x 24 square.
    pub fn icon(&self, path: &str, x: f32, y: f32, size: f32, c: C) { self.icon_wide(path, x, y, size, c, 1.75) }
    pub fn icon_wide(&self, path: &str, x: f32, y: f32, size: f32, c: C, width: f32) {
        let k = size / 24.0;
        let x = self.at(r(x, y, size, size)).x;
        if let (Some(b), Some(g)) = (self.brush(c), self.shape(path, x, y, k, false)) { self.stroke(&g, &b, width * k); }
    }

    /// The same, filled.
    pub fn solid(&self, path: &str, x: f32, y: f32, size: f32, c: C) { let x = self.at(r(x, y, size, size)).x; if let (Some(b), Some(g)) = (self.brush(c), self.shape(path, x, y, size / 24.0, false)) { unsafe { self.rt.FillGeometry(&g, &b, None); } } }

    /// A place to draw a weather icon, on a square of 128.
    pub fn art(&self, x: f32, y: f32, size: f32) -> Art<'_> {
        let mut base = Matrix3x2::default();
        unsafe { self.rt.GetTransform(&mut base); }
        let k = size / 128.0;
        let x = self.at(r(x, y, size, size)).x;
        Art { pen: self, base, m: join(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: x, M32: y }, &base), seen: 1.0 }
    }

    fn stroke(&self, g: &ID2D1PathGeometry, b: &ID2D1SolidColorBrush, width: f32) {
        unsafe { self.rt.DrawGeometry(g, b, width, &self.round); }
    }

    fn shape(&self, path: &str, x: f32, y: f32, k: f32, holes: bool) -> Option<ID2D1PathGeometry> {
        unsafe {
            let g = self.d2d.CreatePathGeometry().ok()?;
            let s = g.Open().ok()?;
            s.SetFillMode(if holes { D2D1_FILL_MODE_ALTERNATE } else { D2D1_FILL_MODE_WINDING });
            // turned around on its own square of 24
            let turn = self.turned() && icons::turns(path);
            let mut t = path.split(' ');
            let mut open = false;
            while let Some(cmd) = t.next() {
                let mut n = || t.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
                let p = |n: &mut dyn FnMut() -> f32| { let a = n(); Vector2 { X: x + (if turn { 24.0 - a } else { a }) * k, Y: y + n() * k } };
                match cmd {
                    "M" => { if open { s.EndFigure(D2D1_FIGURE_END_OPEN); } s.BeginFigure(p(&mut n), D2D1_FIGURE_BEGIN_FILLED); open = true; }
                    "L" => s.AddLine(p(&mut n)),
                    "C" => { let (a, b, c) = (p(&mut n), p(&mut n), p(&mut n)); s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: c }); }
                    "A" => {
                        let (w, h, lean, large, sweep) = (n(), n(), n(), n(), n());
                        s.AddArc(&D2D1_ARC_SEGMENT { point: p(&mut n), size: D2D_SIZE_F { width: w * k, height: h * k }, rotationAngle: if turn { -lean } else { lean },
                            sweepDirection: if (sweep > 0.0) != turn { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE }, arcSize: if large > 0.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
                    }
                    _ => if open { s.EndFigure(D2D1_FIGURE_END_CLOSED); open = false; }
                }
            }
            if open { s.EndFigure(D2D1_FIGURE_END_OPEN); }
            s.Close().ok()?;
            Some(g)
        }
    }

    /// Light falling on glass from the top left: a faint shine on the sheet and a brighter edge.
    pub fn shine(&self, a: R, radius: f32, sheet: f32, edge: f32) {
        let a = self.at(a);
        let brush = |stops: [(f32, f32); 3]| unsafe {
            let s = stops.map(|(p, c)| D2D1_GRADIENT_STOP { position: p, color: C(0xFFFFFFFF).alpha(c).d2d() });
            let ends = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: a.x, Y: a.y }, endPoint: Vector2 { X: a.x + a.w, Y: a.y + a.h } };
            self.rt.CreateGradientStopCollection(&s, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).and_then(|all| self.rt.CreateLinearGradientBrush(&ends, None, &all)).ok()
        };
        let shape = |a: R| D2D1_ROUNDED_RECT { rect: a.d2d(), radiusX: radius, radiusY: radius };
        unsafe {
            if let Some(b) = brush([(0.0, sheet), (0.45, sheet * 0.35), (1.0, sheet * 0.6)]) { self.rt.FillRoundedRectangle(&shape(a), &b); }
            if let Some(b) = brush([(0.0, edge), (0.5, edge * 0.35), (1.0, edge * 0.7)]) { self.rt.DrawRoundedRectangle(&shape(a.grow(-0.5)), &b, 1.0, None); }
        }
    }


    /// All the colours of `C::hue`, along the line.
    pub fn rainbow(&self, a: R, radius: f32) {
        let a = self.at(a);
        let (from, to) = if self.turned() { (a.x + a.w, a.x) } else { (a.x, a.x + a.w) };
        let s: [D2D1_GRADIENT_STOP; 13] = std::array::from_fn(|i| D2D1_GRADIENT_STOP { position: i as f32 / 12.0, color: C::hue(i as f32 * 30.0).d2d() });
        let ends = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: from, Y: a.y }, endPoint: Vector2 { X: to, Y: a.y } };
        unsafe {
            let b = self.rt.CreateGradientStopCollection(&s, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).and_then(|all| self.rt.CreateLinearGradientBrush(&ends, None, &all));
            if let Ok(b) = b { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: a.d2d(), radiusX: radius, radiusY: radius }, &b); }
        }
    }

    /// Draws everything next smaller or larger around a point, and further to the side; (1, 0, 0, 0) puts it back.
    pub fn stand(&self, (k, x, y, side): (f32, f32, f32, f32)) { let (x, side) = (self.at(r(x, y, 0.0, 0.0)).x, if self.turned() { -side } else { side }); unsafe { self.rt.SetTransform(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: x * (1.0 - k) + side, M32: y * (1.0 - k) }); } }

    pub fn line(&self, a: R, radius: f32, c: C, width: f32) {
        let a = self.at(a.grow(-width / 2.0));
        if let Some(b) = self.brush(c) { unsafe { self.rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: a.d2d(), radiusX: radius, radiusY: radius }, &b, width, None); } }
    }

    /// The same line, broken into short pieces.
    pub fn dashed(&self, a: R, radius: f32, c: C, width: f32) {
        let a = self.at(a.grow(-width / 2.0));
        let Some(b) = self.brush(c) else { return };
        unsafe { if let Ok(s) = self.d2d.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { miterLimit: 10.0, dashStyle: D2D1_DASH_STYLE_CUSTOM, ..Default::default() }, Some(&[4.0, 3.0])) { self.rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: a.d2d(), radiusX: radius, radiusY: radius }, &b, width, &s); } }
    }

    /// A picture inside a box with round corners. With `turns` it is mirrored in Arabic, like the words over it.
    pub fn image(&self, a: R, radius: f32, s: &crate::pack::Shot, turns: bool) { self.image_in(a, radius, a, s, turns) }
    /// The same, with the picture at a place of its own inside or around that box.
    pub fn image_in(&self, shape: R, radius: f32, a: R, s: &crate::pack::Shot, turns: bool) {
        let (shape, a) = (self.at(shape), self.at(a));
        let (w, h) = (s.w as f32, s.h as f32);
        let draw = || -> Result<()> { unsafe {
            let bp = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
            let bmp = self.rt.CreateBitmap(D2D_SIZE_U { width: s.w as u32, height: s.h as u32 }, Some(s.px.as_ptr() as *const _), s.w as u32 * 4, &bp)?;
            let brush = self.rt.CreateBitmapBrush(&bmp, Some(&D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR }), None)?;
            let back = turns && self.turned();
            brush.SetTransform(&Matrix3x2 { M11: a.w / w * if back { -1.0 } else { 1.0 }, M12: 0.0, M21: 0.0, M22: a.h / h, M31: if back { a.x + a.w } else { a.x }, M32: a.y });
            self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: shape.d2d(), radiusX: radius, radiusY: radius }, &brush);
            Ok(())
        } };
        let _ = draw();
    }

    pub fn glass(&self, a: R, full: f32, radius: f32, g: &mut Sheet) -> Result<()> { self.glass_at(a, full, 0.0, radius, g) }
    /// The same with the picture moved down by `off`.
    pub fn glass_at(&self, a: R, full: f32, off: f32, radius: f32, g: &mut Sheet) -> Result<()> {
        let a = self.at(a);
        let (w, h) = (g.w as u32, g.h as u32);
        let px = g.pixels();
        unsafe {
            let bp = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE }, dpiX: 96.0, dpiY: 96.0 };
            let bmp = self.rt.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(px.as_ptr() as *const _), w * 4, &bp)?;
            let brush = self.rt.CreateBitmapBrush(&bmp, Some(&D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR }), None)?;
            brush.SetTransform(&Matrix3x2 { M11: a.w / w as f32, M12: 0.0, M21: 0.0, M22: full / h as f32, M31: a.x, M32: a.y + off });
            self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: a.d2d(), radiusX: radius, radiusY: radius }, &brush);
        }
        Ok(())
    }

    pub fn layout(&self, s: &str, w: f32, font: Font, wrap: bool) -> Option<IDWriteTextLayout> {
        let key = (s.to_string(), font.size.to_bits(), font.weight, w.to_bits(), wrap, self.turned());
        if let Some(l) = self.texts.borrow().get(&key) { return Some(l.clone()); }
        let l = self.fresh(s, w, font, wrap)?;
        self.texts.borrow_mut().insert(key, l.clone());
        Some(l)
    }

    /// Text of its own, that may be changed.
    pub fn fresh(&self, s: &str, w: f32, font: Font, wrap: bool) -> Option<IDWriteTextLayout> {
        unsafe {
            let fmt = self.dw.CreateTextFormat(w!("Segoe UI"), None, DWRITE_FONT_WEIGHT(font.weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, font.size, if lang::zh() { w!("zh-CN") } else { w!("en-GB") }).ok()?;
            let t: Vec<u16> = s.encode_utf16().collect();
            let l = self.dw.CreateTextLayout(&t, &fmt, w.max(0.0), 1000.0).ok()?;
            // signs like the star are also in fonts without colour
            for (i, _) in t.iter().enumerate().filter(|(_, c)| PLAIN.contains(c)) { let _ = l.SetFontFamilyName(w!("Segoe UI Emoji"), DWRITE_TEXT_RANGE { startPosition: i as u32, length: 1 + t.get(i + 1).is_some_and(|c| *c == 0xFE0F) as u32 }); }
            if !wrap { let _ = l.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP); }
            // everything stands on the right; the words themselves run the way of their first letter
            if self.turned() { let _ = if lang::from_right(s) { l.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT) } else { l.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_TRAILING) }; }
            Some(l)
        }
    }

    pub fn size(l: &IDWriteTextLayout) -> (f32, f32) {
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe { let _ = l.GetMetrics(&mut m); }
        (m.widthIncludingTrailingWhitespace, m.height)
    }

    /// Whether a text stands on the right of its room.
    fn on_right(l: &IDWriteTextLayout) -> bool { unsafe { l.GetReadingDirection() == DWRITE_READING_DIRECTION_RIGHT_TO_LEFT || l.GetTextAlignment() == DWRITE_TEXT_ALIGNMENT_TRAILING } }
    pub fn put(&self, l: &IDWriteTextLayout, x: f32, y: f32, c: C) {
        let x = if self.turned() { self.wide - x - unsafe { l.GetMaxWidth() } } else { x };
        if let Some(b) = self.brush(c) { unsafe { self.rt.DrawTextLayout(Vector2 { X: x, Y: y }, l, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); } }
    }

    /// One line in a box, in the middle of its height. Returns the width of the text.
    pub fn text(&self, s: &str, a: R, font: Font, c: C, al: Al) -> f32 {
        let Some(l) = self.layout(s, 4000.0, font, false) else { return 0.0 };
        let (w, h) = Self::size(&l);
        let x = match al { Al::Left => a.x, Al::Mid => a.x + (a.w - w) / 2.0, Al::Right => a.x + a.w - w };
        self.put(&l, x, a.y + (a.h - h) / 2.0, c);
        w
    }

    pub fn width(&self, s: &str, font: Font) -> f32 { self.layout(s, 4000.0, font, false).map_or(0.0, |l| Self::size(&l).0) }

    /// One line that ends with three dots when it is too long.
    pub fn short(&self, s: &str, a: R, font: Font, c: C, al: Al) -> f32 {
        if self.width(s, font) <= a.w { return self.text(s, a, font, c, al); }
        let all: Vec<char> = s.chars().collect();
        let cut = |n: usize| all[..n].iter().collect::<String>().trim_end().to_string() + "…";
        let (mut fits, mut not) = (0, all.len());
        while fits + 1 < not { let n = (fits + not) / 2; if self.fresh(&cut(n), 4000.0, font, false).is_some_and(|l| Self::size(&l).0 <= a.w) { fits = n } else { not = n } }
        self.text(&cut(fits), a, font, c, al)
    }

    /// Where the caret stands before the n-th UTF-16 unit: its place, and the height of its line.
    pub fn caret(l: &IDWriteTextLayout, n: u32) -> (f32, f32, f32) {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        unsafe { let _ = l.HitTestTextPosition(n, false, &mut x, &mut y, &mut m); }
        (if Self::on_right(l) { unsafe { l.GetMaxWidth() - x } } else { x }, y, m.height)
    }
    /// The UTF-16 unit before which the caret comes to stand after a click.
    pub fn nearest(l: &IDWriteTextLayout, x: f32, y: f32) -> u32 {
        let (mut after, mut inside, mut m) = (Default::default(), Default::default(), DWRITE_HIT_TEST_METRICS::default());
        let x = if Self::on_right(l) { unsafe { l.GetMaxWidth() - x } } else { x };
        unsafe { let _ = l.HitTestPoint(x, y, &mut after, &mut inside, &mut m); }
        m.textPosition + if after.as_bool() { m.length } else { 0 }
    }

    /// Crosses out the first letters of a text.
    pub fn strike(l: &IDWriteTextLayout, letters: u32) { unsafe { let _ = l.SetStrikethrough(true, DWRITE_TEXT_RANGE { startPosition: 0, length: letters }); } }
    /// Everything until `unveil` is drawn as one see-through sheet.
    pub fn veil(&self, a: R, k: f32) -> bool {
        let a = self.at(a);
        if k >= 1.0 { return false; }
        unsafe {
            let Ok(layer) = self.rt.CreateLayer(None) else { return false };
            self.rt.PushLayer(&D2D1_LAYER_PARAMETERS { contentBounds: a.d2d(), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: k.max(0.0), layerOptions: D2D1_LAYER_OPTIONS_NONE, ..Default::default() }, &layer);
        }
        true
    }
    pub fn unveil(&self, on: bool) { if on { unsafe { self.rt.PopLayer(); } } }
    pub fn clip(&self, a: R) { let a = self.at(a); unsafe { self.rt.PushAxisAlignedClip(&a.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); } }
    pub fn unclip(&self) { unsafe { self.rt.PopAxisAlignedClip(); } }
}
