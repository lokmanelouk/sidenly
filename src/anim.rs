//! Small movements. Every value rests somewhere; while it is away from there it is on its way back.
use crate::ui::{Act, Ui};

#[derive(Clone, PartialEq, Debug)]
pub enum Key { Hover(Act), Row(bool, usize), Card(usize), Press(Act), Days, Times, Field(bool), New(bool), Edit, Gone, Ask, Menu, Tip, Label, Slip(i64), Height, Tall, Switch(&'static str), Slot(usize), Dialog, Sure, Found, Fit, Boxes, Quick, Done, Fold }

pub struct Anim { pub key: Key, at: f32, to: f32, ms: f32 }

/// A line that was deleted, kept only while it leaves.
pub struct Gone { pub notes: bool, pub line: usize, pub text: String, pub done: bool, pub more: f32 }

/// Milliseconds: a task is crossed out, then glides to its new place.
pub const CROSS: f32 = 200.0;
pub const FADE: f32 = 400.0;
/// How long the mouse rests on a button before its name appears.
const WAIT: f32 = 450.0;
/// The same for a holiday in the calendar.
const WAIT_DAY: f32 = 160.0;

pub fn ease(t: f32) -> f32 { 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3) }

impl Ui {
    /// Where a value stands when nothing moves.
    fn rest(&self, k: &Key) -> f32 {
        let on = match k {
            Key::Hover(a) => self.over.as_ref() == Some(a),
            Key::Row(n, i) => self.over_row() == Some((*n, *i)),
            Key::Card(i) => self.over_card == Some(*i),
            Key::Field(n) => self.typing == Some((*n, None)),
            Key::Tip => self.tipped,
            Key::Label => self.label_on,
            Key::Slip(d) => self.slip_open(*d),
            Key::Press(_) | Key::Gone => false,
            Key::Dialog => self.dialog,
            Key::Quick => self.quick.is_some(),
            Key::Done => self.unfolded,
            Key::Days | Key::Times | Key::New(_) | Key::Edit | Key::Ask | Key::Menu | Key::Height | Key::Tall | Key::Slot(_) | Key::Sure | Key::Found | Key::Fit | Key::Fold => true,
            Key::Boxes => self.crop.as_ref().is_none_or(|c| c.grab.is_none()),
            Key::Switch(k) => self.is_on(k),
        };
        on as u8 as f32
    }
    pub fn val(&self, k: Key) -> f32 { self.anims.iter().find(|a| a.key == k).map_or_else(|| self.rest(&k), |a| a.at) }
    pub fn eased(&self, k: Key) -> f32 { ease(self.val(k)) }

    /// Starts at a value and goes to where it rests.
    pub fn from(&mut self, key: Key, at: f32, ms: f32) {
        self.anims.retain(|a| a.key != key);
        let to = self.rest(&key);
        // with reduced motion things fade, but nothing moves or grows
        let moves = matches!(key, Key::Height | Key::Tall | Key::Edit | Key::Gone | Key::New(_) | Key::Field(_) | Key::Press(_) | Key::Slot(_) | Key::Fit | Key::Done | Key::Fold) || matches!(key, Key::Switch(k) if k != "focus");
        if self.motion && !(moves && self.calm()) && at != to { self.anims.push(Anim { key, at, to, ms }); }
    }
    /// Changes the state; the named values then go smoothly from where they were.
    pub fn change(&mut self, keys: &[Key], ms: f32, f: impl FnOnce(&mut Ui)) {
        let was: Vec<f32> = keys.iter().map(|k| self.val(k.clone())).collect();
        f(self);
        for (k, v) in keys.iter().zip(was) { self.from(k.clone(), v, ms); }
    }

    fn over_row(&self) -> Option<(bool, usize)> { match self.over { Some(Act::Edit(n, i) | Act::Ask(n, i)) if self.menu.is_none() => Some((n, i)), Some(Act::Tick(i)) if self.menu.is_none() => Some((false, i)), _ => None } }

    /// Finds out what is under the mouse now. True when that is something else than before.
    pub fn aim(&mut self) -> bool {
        let (x, y) = self.mouse;
        let over = self.hit(x, y).map(|h| h.act.clone());
        let card = self.cards.iter().position(|c| c.has(x, y));
        if over == self.over && card == self.over_card { return false; }
        if over != self.over { self.unlabel(); }
        let mut keys = vec![];
        if card != self.over_card { keys.extend([self.over_card, card].into_iter().flatten().map(Key::Card)); }
        if over != self.over {
            keys.extend([&self.over, &over].into_iter().flatten().cloned().map(Key::Hover));
            let row = self.over_row();
            let old = std::mem::replace(&mut self.over, over.clone());
            let new = self.over_row();
            self.over = old;
            if row != new { keys.extend([row, new].into_iter().flatten().map(|(n, i)| Key::Row(n, i))); }
            self.tipped = false; self.still = 0.0;
            self.anims.retain(|a| a.key != Key::Tip);
        }
        self.change(&keys, 160.0, |u| { u.over = over; u.over_card = card; });
        true
    }

    pub fn press(&mut self, a: &Act) { self.from(Key::Press(a.clone()), 1.0, 180.0); self.tipped = false; self.still = f32::MAX; self.unlabel(); }
    /// The label of a holiday fades out.
    fn unlabel(&mut self) { if self.label_on { self.change(&[Key::Label], 140.0, |u| u.label_on = false); } }
    /// The holiday under the mouse whose label is still to come.
    fn next_label(&self) -> Option<i64> { match self.over { Some(Act::Day(d)) if !self.label_on && self.still < WAIT_DAY && (self.holidays.contains_key(&d) || self.white(d)) && !self.slip_open(d) => Some(d), _ => None } }

    fn waiting(&self) -> bool { !self.tipped && self.still < WAIT && self.over.is_some() && self.tip().is_some() }
    pub fn busy(&self) -> bool { self.sliding() || !self.anims.is_empty() || self.fade.is_some() || self.play.is_some() || self.waiting() || self.next_label().is_some() }

    /// Whether nothing moves but the lights under the mouse.
    pub fn gentle(&self) -> bool { !self.sliding() && self.fade.is_none() && self.anims.iter().all(|a| matches!(a.key, Key::Hover(_) | Key::Row(..) | Key::Card(_))) }

    /// Lets time pass. True when a new picture is needed.
    pub fn step(&mut self, ms: f32) -> bool {
        let mut moved = self.swing(ms) | !self.anims.is_empty() | self.fade.is_some();
        if let Some(t) = self.play {
            self.play = Some(t + ms).filter(|t| *t < crate::weather::PLAY && self.home_now());
            // laid over the picture it needs no new drawing until it rests
            moved |= !self.apart || self.play.is_none();
        }
        for a in &mut self.anims { let d = ms / a.ms; a.at = if a.at < a.to { (a.at + d).min(a.to) } else { (a.at - d).max(a.to) }; }
        self.anims.retain(|a| a.at != a.to);
        if self.gone.is_some() && !self.anims.iter().any(|a| a.key == Key::Gone) { self.gone = None; }
        self.fade = self.fade.map(|(i, t)| (i, t + ms)).filter(|f| f.1 < FADE);
        if self.waiting() {
            self.still += ms;
            if self.still >= WAIT { self.change(&[Key::Tip], 120.0, |u| u.tipped = true); moved = true; }
        }
        if let Some(d) = self.next_label() {
            self.still += ms;
            if self.still >= WAIT_DAY { self.label = d; self.change(&[Key::Label], 140.0, |u| u.label_on = true); moved = true; }
        }
        moved
    }

    /// Everything goes to its place at once.
    pub fn settle(&mut self) { self.anims.clear(); self.glides.clear(); self.turn = None; self.fade = None; self.play = None; self.gone = None; self.goal = None; self.setup_goal = None; self.tipped = false; self.label_on = false; self.slips.clear(); self.still = 0.0; }
}
