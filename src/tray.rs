//! The menu of the tray icon: a small window of our own, in the style of the panel.
use crate::{dates, gfx::{Gfx, Sheet}, lang, ui::{tray::{ROOM, W}, Ui}};
use std::time::Instant;
use windows::{core::PCWSTR, Win32::{Foundation::*, Graphics::Gdi::*, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};

/// What was chosen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick { Show, Settings, Quit }
const PICKS: [Pick; 3] = [Pick::Show, Pick::Settings, Pick::Quit];
/// How long it takes to come, to leave, and to light a line, in milliseconds.
const COME: f32 = 130.0;
const LEAVE: f32 = 90.0;
const LIGHT: f32 = 90.0;

pub struct Menu {
    pub hwnd: HWND, gfx: Gfx, sheet: Sheet, z: f32, pos: POINT, motion: bool,
    over: Option<usize>, down: Option<usize>, warm: [f32; 3], way: f32, leaving: bool, tick: Option<Instant>,
}

/// The corner of the menu, without its shadow: over the mouse, or under it at the top, and always inside `area`.
fn place(mouse: POINT, w: i32, h: i32, gap: i32, area: &RECT) -> POINT {
    let y = if mouse.y - gap - h >= area.top { mouse.y - gap - h } else { mouse.y + gap };
    let inside = |v: i32, from: i32, to: i32| v.min(to - gap).max(from + gap);
    POINT { x: inside(mouse.x - w / 2, area.left, area.right - w), y: inside(y, area.top, area.bottom - h) }
}

impl Menu {
    pub fn new(ui: &Ui, z: f32, motion: bool) -> windows::core::Result<Menu> {
        let wide = W + 2.0 * ROOM;
        let (w, h) = ((wide * z).round() as i32, ((ui.tray_high() + 2.0 * ROOM) * z).round() as i32);
        let mut m = Menu { hwnd: HWND::default(), gfx: Gfx::sized(wide)?, sheet: Sheet::new(w, h)?, z, pos: POINT::default(), motion, over: None, down: None, warm: [0.0; 3], way: if motion { 0.0 } else { 1.0 }, leaving: false, tick: None };
        m.draw(ui);
        Ok(m)
    }
    /// Makes its window and puts it next to the mouse.
    pub fn open(&mut self, class: PCWSTR, mouse: POINT) -> windows::core::Result<()> {
        unsafe {
            self.hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, class, None, WS_POPUP, 0, 0, 10, 10, None, None, None, None)?;
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromPoint(mouse, MONITOR_DEFAULTTONEAREST), &mut i);
            let room = (ROOM * self.z).round() as i32;
            let p = place(mouse, self.sheet.w - 2 * room, self.sheet.h - 2 * room, (8.0 * self.z).round() as i32, &i.rcWork);
            self.pos = POINT { x: p.x - room, y: p.y - room };
            self.present();
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
            // looks now and then whether a click went somewhere else
            SetTimer(Some(self.hwnd), 1, 60, None);
        }
        self.run();
        Ok(())
    }
    pub fn draw(&mut self, ui: &Ui) {
        if let Ok(pen) = self.gfx.start(&self.sheet, self.z, true) { ui.draw_tray(&pen, &self.warm, dates::now()); if pen.finish().is_err() { self.gfx.forget(); } }
    }
    fn present(&self) {
        if self.hwnd.is_invalid() { return; }
        let k = 1.0 - (1.0 - self.way).powi(3);
        let off = if self.motion && !self.leaving { (6.0 * self.z * (1.0 - k)).round() as i32 } else { 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: (255.0 * k) as u8, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        unsafe { let _ = UpdateLayeredWindow(self.hwnd, None, Some(&POINT { x: self.pos.x, y: self.pos.y + off }), Some(&SIZE { cx: self.sheet.w, cy: self.sheet.h }), Some(self.sheet.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA); }
    }
    fn want(&self, i: usize) -> f32 { (self.over == Some(i)) as u8 as f32 }
    fn busy(&self) -> bool { self.leaving || self.way < 1.0 || (0..3).any(|i| self.warm[i] != self.want(i)) }
    fn run(&mut self) { if self.tick.is_none() && self.busy() { self.tick = Some(Instant::now()); if !self.hwnd.is_invalid() { unsafe { SetTimer(Some(self.hwnd), 2, 10, None); } } } }
    /// One step of what moves. True when the menu is gone.
    pub fn frame(&mut self, ui: &Ui) -> bool {
        let Some(t) = self.tick else { return false };
        self.tick = Some(Instant::now());
        self.step(ui, t.elapsed().as_secs_f32() * 1000.0)
    }
    fn step(&mut self, ui: &Ui, ms: f32) -> bool {
        self.way = (if self.leaving { self.way - ms / LEAVE } else { self.way + ms / COME }).clamp(0.0, 1.0);
        if self.leaving && (self.way == 0.0 || !self.motion) { return true; }
        let was = self.warm;
        for i in 0..3 { let to = self.want(i); let d = if self.motion { ms / LIGHT } else { 1.0 }; self.warm[i] = if self.warm[i] < to { (self.warm[i] + d).min(to) } else { (self.warm[i] - d).max(to) }; }
        if was != self.warm { self.draw(ui); }
        self.present();
        if !self.busy() { self.tick = None; if !self.hwnd.is_invalid() { unsafe { let _ = KillTimer(Some(self.hwnd), 2); } } }
        false
    }
    pub fn leave(&mut self) { if !self.leaving { self.leaving = true; self.over = None; self.run(); } }
    /// The line at a place of the window, in pixels.
    fn at(&self, ui: &Ui, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x as f32 / self.z, y as f32 / self.z);
        let x = if lang::rtl() { W + 2.0 * ROOM - x } else { x };
        ui.tray_rows().iter().position(|a| a.has(x, y))
    }
    pub fn point(&mut self, ui: &Ui, x: i32, y: i32) { if !self.leaving { self.over = self.at(ui, x, y); self.run(); } }
    pub fn away(&mut self) { self.over = None; self.down = None; self.run(); }
    pub fn press(&mut self) { self.down = self.over; }
    /// The choice that was clicked: pressed and let go on the same line.
    pub fn release(&mut self) -> Option<Pick> { let was = self.down.take()?; (!self.leaving && self.over == Some(was)).then(|| PICKS[was]) }
    /// The arrows, Enter and Esc, as in every menu of Windows.
    pub fn key(&mut self, k: VIRTUAL_KEY) -> Option<Pick> {
        if self.leaving { return None; }
        match k {
            VK_ESCAPE => self.leave(),
            VK_DOWN => { self.over = Some(self.over.map_or(0, |i| (i + 1) % 3)); self.run(); }
            VK_UP => { self.over = Some(self.over.map_or(2, |i| (i + 2) % 3)); self.run(); }
            VK_RETURN => return self.over.map(|i| PICKS[i]),
            _ => {}
        }
        None
    }
    /// Closes the menu when a button of the mouse goes down outside of it.
    pub fn watch(&mut self) {
        let mut p = POINT::default();
        unsafe {
            if GetCursorPos(&mut p).is_err() || !(GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 || GetAsyncKeyState(VK_RBUTTON.0 as i32) < 0) { return; }
        }
        let (x, y) = (p.x - self.pos.x, p.y - self.pos.y);
        if x < 0 || y < 0 || x >= self.sheet.w || y >= self.sheet.h { self.leave(); }
    }
}
impl Drop for Menu { fn drop(&mut self) { if !self.hwnd.is_invalid() { unsafe { let _ = DestroyWindow(self.hwnd); } } } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Prefs;
    #[test]
    fn places() {
        let a = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        // over the taskbar, never on it, and never past an edge
        let p = place(POINT { x: 1500, y: 1060 }, 300, 230, 10, &a); assert_eq!((p.x, p.y), (1350, 800));
        let p = place(POINT { x: 1915, y: 1060 }, 300, 230, 10, &a); assert_eq!(p.x, 1610);
        let p = place(POINT { x: 2, y: 5 }, 300, 230, 10, &a); assert_eq!((p.x, p.y), (10, 15));
    }
    #[test]
    fn choices() {
        for ar in [false, true] {
            lang::set(if ar { "Arabic" } else { "English" });
            let ui = Ui::new(Prefs::default());
            let mut m = Menu::new(&ui, 1.25, true).unwrap();
            for (i, a) in ui.tray_rows().into_iter().enumerate() {
                let (x, y) = (((a.x + 5.0) * 1.25) as i32, ((a.y + 18.0) * 1.25) as i32);
                m.point(&ui, if ar { m.sheet.w - x } else { x }, y); m.press(); assert_eq!(m.release(), Some(PICKS[i]));
            }
            // pressed on one line and let go on another, or beside all of them
            m.press(); m.away(); assert_eq!(m.release(), None);
            assert_eq!(m.at(&ui, 3, 3), None);
            assert_eq!((m.key(VK_DOWN), m.key(VK_DOWN), m.key(VK_RETURN)), (None, None, Some(Pick::Settings)));
            assert_eq!((m.key(VK_UP), m.key(VK_UP), m.key(VK_RETURN)), (None, None, Some(Pick::Quit)));
            assert!(!m.step(&ui, 1000.0) && m.way == 1.0 && m.warm == [0.0, 0.0, 1.0] && !m.busy());
            m.key(VK_ESCAPE); assert!(!m.step(&ui, 20.0) && m.step(&ui, 200.0));
        }
        lang::set("English");
    }
    /// Pictures of the menu, for looking at: SHOTS=folder.
    #[test]
    #[ignore]
    fn tray_pictures() {
        let Ok(dir) = std::env::var("SHOTS") else { return };
        for (n, style) in ["Glass", "Night mosque", "Forest", "Emerald"].into_iter().enumerate() { for ar in [false, true] {
            let mut p = Prefs::default(); p.set("look", style); p.set("language", if ar { "Arabic" } else { "English" }); lang::set(if ar { "Arabic" } else { "English" });
            let ui = Ui::new(p);
            let mut m = Menu::new(&ui, 2.0, false).unwrap(); m.warm = [1.0, 0.0, 0.0]; m.draw(&ui);
            let (w, h) = (m.sheet.w, m.sheet.h);
            let mut b = vec![0x42, 0x4D]; for v in [54 + w * h * 4, 0, 54, 40, w, -h, 0x0020_0001, 0, w * h * 4, 0, 0, 0, 0] { b.extend(v.to_le_bytes()); }
            // on a grey ground, as over a taskbar
            for p in m.sheet.pixels().chunks_exact(4) { for c in 0..3 { b.push((p[c] as u32 + 120 * (255 - p[3] as u32) / 255) as u8); } b.push(255); }
            std::fs::write(format!("{dir}/tray{n}{}.bmp", if ar { "-ar" } else { "" }), b).unwrap();
        } }
        lang::set("English");
    }
}
