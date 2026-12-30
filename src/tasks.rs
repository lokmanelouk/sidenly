//! A task: the days it comes back, the one it stands for now, and when its message is due. Nothing here knows about the screen.
use crate::dates::{add_months, from_days, to_days, weekday};

/// How a task can come back, in the order of the list. The number is what stands in the file.
pub const REPEATS: [&str; 7] = ["Never", "Every day", "Every week", "Every 2 weeks", "Every month", "Every 2 months", "Every year"];
/// The minutes before a task its message can come.
pub const EARLY: [i64; 5] = [0, 5, 10, 15, 30];

/// `day`: the day of a single task, or the first one of a task that comes back. `days`: the days of the week, Monday is the lowest bit; none means the one of `day`.
/// `last`: the latest of its days that is done. `time`: minutes since midnight. `early`: minutes before that for the message, or no message.
/// `told`: the last moment there was a message for, in minutes since 1970; nothing up to then is told again.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Todo { pub text: String, pub done: bool, pub repeat: u8, pub day: Option<i64>, pub last: i64, pub days: u8, pub time: Option<i64>, pub early: Option<i64>, pub paused: bool, pub told: i64,
    /// The sound of its message; empty for the one in the settings.
    pub sound: String,
    /// More words about it, on one line.
    pub note: String }

fn long(y: i32, m: u32) -> u32 { let (a, b) = add_months(y, m, 1); (to_days(a, b, 1) - to_days(y, m, 1)) as u32 }
fn monday(d: i64) -> i64 { d - weekday(d) as i64 }

impl Todo {
    pub fn new(text: String, done: bool) -> Todo { Todo { text, done, ..Default::default() } }
    /// By days of the week.
    pub fn weekly(&self) -> bool { matches!(self.repeat, 2 | 3) }
    pub fn week(&self) -> u8 { if self.days > 0 { self.days } else { 1 << weekday(self.day.unwrap_or(0)) } }

    /// Whether it falls on a day. A month that is too short has it on its last day.
    pub fn on(&self, d: i64) -> bool {
        let first = self.day.unwrap_or(d);
        if self.repeat == 0 { return self.day == Some(d); }
        if d < first { return false; }
        let hit = |d: i64| self.week() >> weekday(d) & 1 == 1;
        let every = |n: i32| { let ((y, m, a), (fy, fm, fa)) = (from_days(d), from_days(first)); ((y - fy) * 12 + m as i32 - fm as i32) % n == 0 && a == fa.min(long(y, m)) };
        match self.repeat {
            1 => true,
            2 => hit(d),
            // the weeks are counted from the first day it really comes
            3 => hit(d) && (first..first + 7).find(|a| hit(*a)).is_some_and(|a| (monday(d) - monday(a)) / 7 % 2 == 0),
            4 => every(1), 5 => every(2), _ => every(12),
        }
    }
    /// The first of its days from one on, and the last of them up to one.
    pub fn next(&self, from: i64) -> Option<i64> { if self.repeat == 0 { return self.day.filter(|d| *d >= from); } let a = from.max(self.day.unwrap_or(from)); (a..a + 400).find(|d| self.on(*d)) }
    fn before(&self, to: i64) -> Option<i64> { (self.day.unwrap_or(to).max(to - 400)..=to).rev().find(|d| self.on(*d)) }

    /// The day it stands for now. Of days that were missed only the latest counts, so they never pile up.
    pub fn due(&self, today: i64) -> Option<i64> {
        if self.repeat == 0 { return self.day; }
        self.before(today).filter(|d| !self.done && *d > self.last).or_else(|| self.next(today.max(self.last) + 1))
    }
    /// A finished task is open again when its next day has come.
    pub fn renew(&mut self, today: i64) { if self.done && self.repeat > 0 && !self.paused && self.before(today).is_some_and(|d| d > self.last) { self.done = false; } }
    /// Done for one of its days only.
    pub fn finish(&mut self, day: i64) { self.done = true; self.last = self.last.max(day); }
    pub fn tick(&mut self, today: i64) {
        if !self.done { return self.finish(if self.repeat == 0 { today } else { self.due(today).unwrap_or(today) }); }
        self.done = false;
        if self.repeat > 0 { self.last = self.before(self.last).unwrap_or(self.last) - 1; }
    }
    /// Stops it for a while, or lets it go on. What fell into the pause is not made up for. `now` in minutes.
    pub fn pause(&mut self, now: i64) { if self.paused { self.last = self.last.max(now.div_euclid(1440) - 1); self.told = self.told.max(now); } self.paused = !self.paused; }

    /// The messages around a moment, in minutes since 1970: when each comes, until when it still makes sense, and the time of the task.
    /// One that could not be shown, because the PC was off, still comes later on the same day.
    pub fn calls(&self, now: i64) -> impl Iterator<Item = (i64, i64, i64)> + '_ {
        let today = now.div_euclid(1440);
        let set = self.time.zip(self.early).filter(|_| !self.paused && !(self.done && self.repeat == 0));
        (today - 1..=today + 1).filter_map(move |d| {
            let (time, early) = set?;
            let m = d * 1440 + time;
            if m <= self.told || !self.on(d) || self.repeat > 0 && d <= self.last { return None; }
            // when it was set too late for that, it comes at the time itself
            Some((if m - early > self.told { m - early } else { m }, ((d + 1) * 1440 - 1).max(m + 60), m))
        })
    }

    /// What is more than the words, for the file. Older versions pass over what they do not know.
    pub fn plan(&self) -> String {
        let num = |n: Option<i64>| n.map_or("-".into(), |n| n.to_string());
        let mut s = if self.repeat == 0 && self.day.is_none() { String::new() } else { format!("plan={} {} {}\n", self.repeat, num(self.day), self.last) };
        if self.days > 0 || self.time.is_some() || self.early.is_some() || self.paused || self.told > 0 { s += &format!("when={} {} {} {} {}\n", self.days, num(self.time), num(self.early), self.paused as u8, self.told); }
        if !self.sound.is_empty() { s += &format!("tune={}\n", self.sound); }
        if !self.note.is_empty() { s += &format!("about={}\n", self.note); }
        s
    }
    pub fn read_plan(&mut self, v: &str) {
        let w: Vec<&str> = v.split_whitespace().collect();
        let [repeat, day, last] = w[..] else { return };
        (self.repeat, self.day, self.last) = (repeat.parse().ok().filter(|n| *n < REPEATS.len() as u8).unwrap_or(0), day.parse().ok(), last.parse().unwrap_or(0));
        if self.repeat > 1 && self.day.is_none() { self.repeat = 0; }
    }
    pub fn read_when(&mut self, v: &str) {
        let w: Vec<&str> = v.split_whitespace().collect();
        let [days, time, early, paused, told] = w[..] else { return };
        self.days = days.parse::<u8>().unwrap_or(0) & 127;
        self.time = time.parse().ok().filter(|t| (0..1440).contains(t));
        self.early = early.parse().ok().filter(|e| EARLY.contains(e) && self.time.is_some());
        (self.paused, self.told) = (paused == "1", told.parse().unwrap_or(0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(y: i32, m: u32, d: u32) -> i64 { to_days(y, m, d) }
    fn task(repeat: u8, first: i64) -> Todo { Todo { repeat, day: Some(first), ..Todo::new("x".into(), false) } }
    /// The next few days it comes.
    fn some(t: &Todo, mut from: i64, n: usize) -> Vec<(i32, u32, u32)> { (0..n).map(|_| { let d = t.next(from).unwrap(); from = d + 1; from_days(d) }).collect() }

    #[test]
    fn comes_on_the_right_days() {
        let mon = day(2026, 12, 28); assert_eq!(weekday(mon), 0);
        assert_eq!(some(&task(1, mon), mon, 2), [(2026, 12, 28), (2026, 12, 29)]);
        assert_eq!(some(&task(2, mon), mon + 1, 2), [(2027, 1, 4), (2027, 1, 11)]);
        // Monday, Wednesday and Friday, begun on a Tuesday
        let t = Todo { days: 0b10101, ..task(2, mon + 1) }; assert_eq!(some(&t, mon, 4), [(2026, 12, 30), (2027, 1, 1), (2027, 1, 4), (2027, 1, 6)]);
        assert_eq!(some(&task(3, mon), mon, 3), [(2026, 12, 28), (2027, 1, 11), (2027, 1, 25)]);
        // every two weeks on Mondays, begun on a Tuesday: the first Monday is the next one
        let t = Todo { days: 1, ..task(3, mon + 1) }; assert_eq!(some(&t, mon, 2), [(2027, 1, 4), (2027, 1, 18)]);
        // the last day of a shorter month, and back to the 31st
        assert_eq!(some(&task(4, day(2027, 1, 31)), day(2027, 1, 1), 4), [(2027, 1, 31), (2027, 2, 28), (2027, 3, 31), (2027, 4, 30)]);
        assert_eq!(some(&task(5, day(2026, 12, 31)), mon, 3), [(2026, 12, 31), (2027, 2, 28), (2027, 4, 30)]);
        assert_eq!(some(&task(6, day(2028, 2, 29)), mon, 3), [(2028, 2, 29), (2029, 2, 28), (2030, 2, 28)]);
        assert_eq!((task(0, mon).next(mon), task(0, mon).next(mon + 1)), (Some(mon), None));
    }
    #[test]
    fn done_only_for_one_day() {
        let mon = day(2026, 12, 28);
        let mut t = task(2, mon);
        assert_eq!(t.due(mon - 3), Some(mon)); assert_eq!(t.due(mon + 2), Some(mon)); // still open two days later
        t.tick(mon + 2); assert!(t.done); assert_eq!(t.due(mon + 2), Some(mon + 7));
        t.renew(mon + 6); assert!(t.done); t.renew(mon + 7); assert!(!t.done); assert_eq!(t.due(mon + 7), Some(mon + 7));
        // unticked, it is the same day again
        t.tick(mon + 7); t.tick(mon + 7); assert!(!t.done); assert_eq!(t.due(mon + 7), Some(mon + 7));
        // missed for a month: one open task, for the latest day
        assert_eq!(t.due(mon + 30), Some(mon + 28)); t.tick(mon + 30); assert_eq!(t.due(mon + 30), Some(mon + 35));
        // ticked before its day
        let mut t = task(2, mon); t.tick(mon - 2); t.renew(mon); assert!(t.done); t.renew(mon + 7); assert!(!t.done);
        // away for a while, then going on
        let mut t = task(1, mon); t.tick(mon); t.pause(mon * 1440); t.renew(mon + 5); assert!(t.done && t.calls((mon + 5) * 1440).count() == 0); t.pause((mon + 9) * 1440 + 600); t.renew(mon + 9); assert!(!t.done); assert_eq!(t.due(mon + 9), Some(mon + 9));
    }
    #[test]
    fn tells_once_and_in_time() {
        let mon = day(2026, 12, 28);
        let at = |d: i64, h: i64, m: i64| (mon + d) * 1440 + h * 60 + m;
        let due = |t: &Todo, now: i64| t.calls(now).filter(|c| c.0 <= now && now <= c.1).map(|c| c.2).collect::<Vec<_>>();
        let mut t = Todo { time: Some(1080), early: Some(10), told: at(0, 9, 0), ..task(1, mon) };
        assert!(due(&t, at(0, 17, 49)).is_empty()); assert_eq!(due(&t, at(0, 17, 50)), [at(0, 18, 0)]);
        t.told = at(0, 18, 0); assert!(due(&t, at(0, 17, 51)).is_empty() && due(&t, at(0, 23, 0)).is_empty());
        assert_eq!(due(&t, at(1, 17, 50)), [at(1, 18, 0)]);
        // the PC was off: later on the same day, but not on the next
        assert_eq!(due(&t, at(1, 22, 0)), [at(1, 18, 0)]); assert!(due(&t, at(2, 9, 0)).is_empty());
        // done for that day, also before it
        t.finish(mon + 2); assert!(due(&t, at(2, 18, 0)).is_empty()); assert_eq!(due(&t, at(3, 18, 0)), [at(3, 18, 0)]);
        // set five minutes before: it comes at the time itself
        let t = Todo { time: Some(1080), early: Some(30), told: at(0, 17, 55), ..task(0, mon) }; assert!(due(&t, at(0, 17, 56)).is_empty()); assert_eq!(due(&t, at(0, 18, 0)), [at(0, 18, 0)]);
        // shortly after midnight: the message belongs to the evening before
        let t = Todo { time: Some(5), early: Some(15), done: true, last: mon, told: at(0, 1, 0), ..task(1, mon) }; assert_eq!(due(&t, at(0, 23, 50)), [at(1, 0, 5)]);
        // a single one that is done says nothing
        let t = Todo { time: Some(1080), early: Some(0), done: true, ..task(0, mon) }; assert!(due(&t, at(0, 18, 0)).is_empty());
    }
}
