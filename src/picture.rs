//! Pictures: the decoder of Windows, and the picture behind the panel, cut to its size and made softer.
use crate::{crop::{Part, WHOLE}, gfx::{blur, Sheet}};
use windows::{core::Result, Win32::{Graphics::Imaging::*, System::Com::*}};

/// The picture behind the panel. The sharp one is only there while the panel is open; it is needed when the blur changes.
pub struct Picture { pub key: String, w: usize, h: usize, sharp: Vec<u8>, blur: f32, pub sheet: Option<Sheet>, failed: bool, pub at: Part }
impl Picture {
    pub fn new(key: String, w: i32, h: i32) -> Picture { Picture { key, w: w.max(1) as usize, h: h.max(1) as usize, sharp: vec![], blur: -1.0, sheet: None, failed: false, at: WHOLE } }
    /// Makes the picture ready with some blur, in pixels. False when it cannot be read; that is tried only once.
    pub fn ready(&mut self, blur: f32, file: impl FnOnce() -> Option<Vec<u8>>) -> bool {
        if self.failed { return false; }
        if self.sheet.is_some() && self.blur == blur { return true; }
        if self.sharp.is_empty() { self.sharp = file().and_then(|f| read_part(&f, self.w, self.h, self.at).ok()).unwrap_or_default(); }
        self.sheet = if self.sharp.is_empty() { None } else { soften(&self.sharp, self.w, self.h, blur) };
        self.failed = self.sheet.is_none(); self.blur = blur;
        !self.failed
    }
    /// While the panel is hidden only what is shown stays in memory. True when there is something to keep.
    pub fn rest(&mut self) -> bool { self.sharp = vec![]; !self.failed }
}

/// A softer copy. A strong blur is made on a smaller picture: nobody sees the difference, and a slider can follow the mouse.
fn soften(px: &[u8], w: usize, h: usize, soft: f32) -> Option<Sheet> {
    let n = if soft >= 6.0 { 4 } else if soft >= 2.5 { 2 } else { 1 };
    let (sw, sh) = (w.div_ceil(n), h.div_ceil(n));
    let mut a = if n == 1 { px.to_vec() } else {
        let mut o = Vec::with_capacity(sw * sh * 4);
        for y in 0..sh { for x in 0..sw {
            let mut sum = [0u32; 4];
            for j in 0..n { for i in 0..n { let k = ((y * n + j).min(h - 1) * w + (x * n + i).min(w - 1)) * 4; for c in 0..4 { sum[c] += px[k + c] as u32; } } }
            o.extend(sum.map(|v| (v / (n * n) as u32) as u8));
        } }
        o
    };
    // three times the mean of the neighbours is close to a real blur
    let s = soft / n as f32;
    let k = (((4.0 * s * s + 1.0).sqrt() - 1.0) / 2.0).round() as isize;
    if k > 0 { for _ in 0..3 { a = blur(&a, sw, sh, 4, sw * 4, k); a = blur(&a, sh, sw, sw * 4, 4, k); } }
    let mut s = Sheet::new(sw as i32, sh as i32).ok()?;
    s.pixels().copy_from_slice(&a);
    Some(s)
}

/// Reads a picture with the decoder of Windows, in the size that is needed. It fills that size without being stretched.
pub fn read(file: &[u8], w: usize, h: usize) -> Result<Vec<u8>> { read_part(file, w, h, WHOLE) }
/// Only a part of it.
pub fn read_part(file: &[u8], w: usize, h: usize, at: Part) -> Result<Vec<u8>> { let mut px = cut(file, w, h, at)?; for p in px.chunks_exact_mut(4) { p[3] = 255; } Ok(px) }
/// The same, and what one can see through stays that way.
pub fn read_clear(file: &[u8], w: usize, h: usize) -> Result<Vec<u8>> { cut(file, w, h, WHOLE) }
/// All of it, standing upright: twice as large as is needed to fill a room, so one can come nearer. A very large one is made smaller.
pub fn whole(file: &[u8], w: usize, h: usize) -> Result<(Vec<u8>, usize, usize)> {
    let (fw, fh) = size(file)?;
    let big = ((w as f32 / fw).max(h as f32 / fh) * 2.0).min((8e6 / (fw * fh)).sqrt()).min(1.0);
    let (w, h) = (((fw * big).round() as usize).max(1), ((fh * big).round() as usize).max(1));
    Ok((read(file, w, h)?, w, h))
}
/// How wide and high a picture is when it stands upright.
fn size(file: &[u8]) -> Result<(f32, f32)> {
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let read = || {
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let stream = wic.CreateStream()?;
            stream.InitializeFromMemory(file)?;
            let (mut w, mut h) = (0, 0);
            wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?.GetSize(&mut w, &mut h)?;
            let (w, h) = (w.max(1) as f32, h.max(1) as f32);
            Ok(if turned(file) > 4 { (h, w) } else { (w, h) })
        };
        let all = read();
        if com.is_ok() { CoUninitialize(); }
        all
    }
}
fn cut(file: &[u8], w: usize, h: usize, (x, y, near): Part) -> Result<Vec<u8>> {
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let read = || {
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let stream = wic.CreateStream()?;
            stream.InitializeFromMemory(file)?;
            let frame = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
            let (mut fw, mut fh) = (0, 0);
            frame.GetSize(&mut fw, &mut fh)?;
            // a phone writes its photos lying down and notes how they must be turned
            let way = turned(file);
            let (nw, nh) = if way > 4 { (h, w) } else { (w, h) };
            let big = (nw as f32 / fw as f32).max(nh as f32 / fh as f32) * near;
            let (x, y) = match way { 2 => (1.0 - x, y), 3 => (1.0 - x, 1.0 - y), 4 => (x, 1.0 - y), 5 => (y, x), 6 => (y, 1.0 - x), 7 => (1.0 - y, 1.0 - x), 8 => (1.0 - y, x), _ => (x, y) };
            let (sw, sh) = (((fw as f32 * big).round() as usize).max(nw), ((fh as f32 * big).round() as usize).max(nh));
            let scaler = wic.CreateBitmapScaler()?;
            scaler.Initialize(&WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &frame)?, sw as u32, sh as u32, WICBitmapInterpolationModeFant)?;
            let mut px = vec![0u8; nw * nh * 4];
            let part = WICRect { X: ((x * sw as f32 - nw as f32 / 2.0) as i32).clamp(0, (sw - nw) as i32), Y: ((y * sh as f32 - nh as f32 / 2.0) as i32).clamp(0, (sh - nh) as i32), Width: nw as i32, Height: nh as i32 };
            scaler.CopyPixels(&part, nw as u32 * 4, &mut px)?;
            Ok(if way == 1 { px } else { turn(&px, nw, nh, way, w, h) })
        };
        let all = read();
        if com.is_ok() { CoUninitialize(); }
        all
    }
}
fn turn(px: &[u8], nw: usize, nh: usize, way: u16, w: usize, h: usize) -> Vec<u8> {
    let mut o = Vec::with_capacity(w * h * 4);
    for y in 0..h { for x in 0..w {
        let (i, j) = match way { 2 => (nw - 1 - x, y), 3 => (nw - 1 - x, nh - 1 - y), 4 => (x, nh - 1 - y), 5 => (y, x), 6 => (y, nh - 1 - x), 7 => (nw - 1 - y, nh - 1 - x), 8 => (nw - 1 - y, x), _ => (x, y) };
        let k = (j * nw + i) * 4;
        o.extend_from_slice(&px[k..k + 4]);
    } }
    o
}
/// How a photo must be turned, 1 to 8, from the notes in a jpg file.
fn turned(f: &[u8]) -> u16 {
    if !f.starts_with(&[0xFF, 0xD8]) { return 1; }
    let mut i = 2;
    while let Some(&[0xFF, mark, a, b]) = f.get(i..i + 4) {
        let n = u16::from_be_bytes([a, b]) as usize;
        if mark == 0xE1 && f.get(i + 4..i + 10) == Some(b"Exif\0\0") { return f.get(i + 10..i + 2 + n).and_then(orientation).unwrap_or(1); }
        if mark == 0xDA || n < 2 { break; }
        i += 2 + n;
    }
    1
}
fn orientation(t: &[u8]) -> Option<u16> {
    let small = t.starts_with(b"II");
    let two = |i: usize| t.get(i..i + 2).map(|b| if small { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) });
    let at = t.get(4..8).map(|b| { let b = [b[0], b[1], b[2], b[3]]; if small { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) } })? as usize;
    (0..two(at)? as usize).map(|k| at + 2 + 12 * k).find(|e| two(*e) == Some(0x112)).and_then(|e| two(e + 8)).filter(|v| (1..=8).contains(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    const JPG: &[u8] = include_bytes!("../assets/01-fajr.jpg");

    /// The same picture with a note that it must be turned.
    fn noted(way: u8) -> Vec<u8> {
        let mut f = vec![0xFF, 0xD8, 0xFF, 0xE1, 0, 34];
        f.extend(b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0"); f.extend([way, 0, 0, 0, 0, 0, 0]);
        f.extend(&JPG[2..]);
        f
    }
    #[test]
    fn photos_stand_upright() {
        assert_eq!([turned(JPG), turned(&noted(6)), turned(&noted(3)), turned(b"no"), turned(&[0xFF, 0xD8, 0xFF, 0xE1, 0, 9])], [1, 6, 3, 1, 1]);
        let (w, h) = (40, 30);
        let flat = read(JPG, w, h).unwrap();
        let at = |p: &[u8], w: usize, x: usize, y: usize| p[(y * w + x) * 4..][..3].to_vec();
        // turned to the right: what was at the bottom left is now at the top left
        let right = read(&noted(6), h, w).unwrap();
        assert_eq!((at(&right, h, 0, 0), at(&right, h, h - 1, 0)), (at(&flat, w, 0, h - 1), at(&flat, w, 0, 0)));
        let over = read(&noted(3), w, h).unwrap(); assert_eq!(at(&over, w, 0, 0), at(&flat, w, w - 1, h - 1));
        let left = read(&noted(8), h, w).unwrap(); assert_eq!(at(&left, h, 0, 0), at(&flat, w, w - 1, 0));
        assert!(read(b"not a picture", 10, 10).is_err());
        // a part of a photo that lies down is the same part once it stands
        let (w, h) = (320, 240); // large enough that a shift of one point does not matter
        let part = read_part(&noted(3), w, h, (0.3, 0.6, 2.0)).unwrap(); let same = read_part(JPG, w, h, (0.7, 0.4, 2.0)).unwrap();
        assert!(part.chunks_exact(4).rev().flatten().zip(&same).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() / (same.len() as u32) < 8);
        assert_eq!((whole(JPG, 48, 100).unwrap().2, size(&noted(6)).unwrap()), (200, (438.0, 1152.0)));
    }
    #[test]
    fn softer_and_only_once() {
        let mut p = Picture::new("a".into(), 96, 203);
        assert!(p.ready(0.0, || Some(JPG.to_vec())));
        // how much neighbours differ, compared in the size of the panel
        let rough = |p: &mut Picture| { let s = p.sheet.as_mut().unwrap(); let (w, n) = (s.w as usize, 96 / s.w as u64); let px = s.pixels(); px.chunks_exact(w * 4).map(|l| l.chunks_exact(4).zip(l.chunks_exact(4).skip(1)).map(|(a, b)| a[1].abs_diff(b[1]) as u64).sum::<u64>()).sum::<u64>() * n };
        let mut last = rough(&mut p);
        for k in [2.0, 5.0, 12.0, 25.0] { assert!(p.ready(k, || panic!("read again"))); let now = rough(&mut p); assert!(now < last, "{k}: {now} {last}"); last = now; }
        assert!(p.rest() && p.ready(25.0, || panic!("still there")) && p.ready(2.0, || Some(JPG.to_vec())));
        let mut bad = Picture::new("b".into(), 10, 10);
        assert!(!bad.ready(2.0, || None) && !bad.ready(2.0, || panic!("tried again")) && !bad.rest());
    }
}
