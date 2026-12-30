//! The sounds of the reminder: eleven recorded ones that are part of the app; and sound files of one's own.
use std::time::{Duration, Instant};
use windows::{core::{HSTRING, PCWSTR}, Win32::Media::{Audio::*, Multimedia::mciSendStringW}};

/// The app's own notification sounds: 16 bit, one channel, all made equally loud.
const CLIPS: [(&str, &[u8]); 20] = [
    ("Glass tap", include_bytes!("../assets/sounds/glass.pcm")), ("Deep drop", include_bytes!("../assets/sounds/drop.pcm")), ("Bubble", include_bytes!("../assets/sounds/bubble.pcm")),
    ("Air", include_bytes!("../assets/sounds/air.pcm")), ("Stone", include_bytes!("../assets/sounds/stone.pcm")), ("Glow", include_bytes!("../assets/sounds/glow.pcm")),
    ("Pulse", include_bytes!("../assets/sounds/pulse.pcm")), ("Spark", include_bytes!("../assets/sounds/spark.pcm")), ("Steps", include_bytes!("../assets/sounds/steps.pcm")),
    ("Pop", include_bytes!("../assets/sounds/pop.pcm")), ("Snap", include_bytes!("../assets/sounds/snap.pcm")),
    ("Task tap", include_bytes!("../assets/sounds/tap.pcm")), ("Rise", include_bytes!("../assets/sounds/rise.pcm")), ("Nudge 1", include_bytes!("../assets/sounds/nudge1.pcm")), ("Nudge 2", include_bytes!("../assets/sounds/nudge2.pcm")),
    ("Nudge 3", include_bytes!("../assets/sounds/nudge3.pcm")), ("Nudge 4", include_bytes!("../assets/sounds/nudge4.pcm")), ("Nudge 5", include_bytes!("../assets/sounds/nudge5.pcm")), ("Nudge 6", include_bytes!("../assets/sounds/nudge6.pcm")), ("Nudge 7", include_bytes!("../assets/sounds/nudge7.pcm")),
];
const CLIP_RATE: usize = 32000;
/// All sounds of the app by name, in the order of the list.
pub fn names() -> impl Iterator<Item = &'static str> { CLIPS.iter().map(|c| c.0) }
/// Sounds that were part of the app once. Whoever had chosen one still hears something.
pub fn gone(s: &str) -> bool { matches!(s, "Oud" | "Qanun" | "Ney" | "Soft bells" | "Chime" | "Water drop" | "Wood" | "Harp" | "Singing bowl") }
/// It is played in the place of one that is gone.
pub const FIRST: &str = CLIPS[0].0;
pub const NONE: &str = "No sound";
/// Whether it is a file of one's own: those are named by their path.
pub fn own(s: &str) -> bool { s.contains(['\\', '/']) }
/// The name in the settings, or no sound when it is not known.
pub fn known(s: &str) -> &str { if own(s) || names().any(|a| a == s) { s } else { NONE } }
/// A recorded sound as a WAV file in memory, with a moment of silence behind it so its end is never cut.
fn clip(all: &[u8], volume: f32) -> Vec<u8> {
    let v = all.chunks_exact(2).map(|b| (i16::from_le_bytes([b[0], b[1]]) as f32 * volume) as i16);
    packed(CLIP_RATE, v.chain(std::iter::repeat_n(0, CLIP_RATE / 5)).collect())
}
fn packed(rate: usize, wave: Vec<i16>) -> Vec<u8> {
    let n = wave.len();
    let mut o = Vec::with_capacity(44 + n * 2);
    o.extend(b"RIFF"); o.extend((36 + n as u32 * 2).to_le_bytes()); o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend((rate as u32).to_le_bytes()); o.extend((rate as u32 * 2).to_le_bytes()); o.extend(2u16.to_le_bytes()); o.extend(16u16.to_le_bytes());
    o.extend(b"data"); o.extend((n as u32 * 2).to_le_bytes());
    for v in wave { o.extend(v.to_le_bytes()); }
    o
}

/// A file of one's own plays no longer than this, and is quieter and quieter at its end.
pub const LIMIT: Duration = Duration::from_secs(30);
pub const FADE: Duration = Duration::from_millis(1500);

/// Plays one sound at a time.
#[derive(Default)]
pub struct Player { wav: Vec<u8>, file: bool, until: Option<Instant>, name: String, cut: bool }

/// A command for the player of Windows, which also knows mp3. Gives its answer.
fn mci(s: &str) -> Option<String> {
    let mut o = [0u16; 128];
    let ok = unsafe { mciSendStringW(&HSTRING::from(s), Some(&mut o), None) } == 0;
    ok.then(|| String::from_utf16_lossy(&o[..o.iter().position(|c| *c == 0).unwrap_or(0)]))
}

impl Player {
    /// Plays a sound by its name, or a file by its path. A file that is gone or cannot be read is replaced by the first sound. Returns how long it lasts.
    pub fn play(&mut self, name: &str, volume: f32) -> Duration {
        self.stop();
        if name == NONE || volume <= 0.0 { return Duration::ZERO; }
        self.name = name.into();
        let long = if own(name) { self.open(name, volume) } else { None }.unwrap_or_else(|| {
            self.wav = clip(CLIPS.iter().find(|c| c.0 == name).unwrap_or(&CLIPS[0]).1, volume);
            let long = (self.wav.len() - 44) as f32 / 2.0 / CLIP_RATE as f32;
            // Windows reads it while it plays, so it stays here until `stop`
            unsafe { let _ = PlaySoundW(PCWSTR(self.wav.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }
            Duration::from_secs_f32(long)
        });
        self.until = Some(Instant::now() + long);
        long
    }
    fn open(&mut self, file: &str, volume: f32) -> Option<Duration> {
        if !std::path::Path::new(file).is_file() { return None; }
        mci(&format!("open \"{file}\" type mpegvideo alias sidenly"))?;
        self.file = true;
        mci("set sidenly time format milliseconds");
        self.volume(volume);
        let ms: u64 = mci("status sidenly length").and_then(|s| s.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(0);
        if ms == 0 || mci("play sidenly").is_none() { mci("close sidenly"); self.file = false; return None; }
        let long = Duration::from_millis(ms);
        self.cut = long > LIMIT;
        Some(long.min(LIMIT))
    }
    /// When its end begins, for a file that is cut.
    pub fn fades(&self) -> bool { self.cut }
    /// Near the end of a file that is cut: a little quieter each time.
    pub fn fade(&self, volume: f32) { self.volume(volume * (self.left().as_secs_f32() / FADE.as_secs_f32()).min(1.0)); }
    /// Whether a file can be played.
    pub fn can(file: &str) -> bool {
        let ok = mci(&format!("open \"{file}\" type mpegvideo alias sidenlytry")).is_some();
        let long = ok && mci("status sidenlytry length").and_then(|s| s.trim().parse::<u64>().ok()).is_some_and(|n| n > 0);
        if ok { mci("close sidenlytry"); }
        long
    }
    /// Also while it plays, for a file.
    pub fn volume(&self, volume: f32) { if self.file { mci(&format!("setaudio sidenly volume to {:.0}", volume.clamp(0.0, 1.0) * 1000.0)); } }
    pub fn stop(&mut self) {
        if self.until.take().is_none() { return; }
        if self.file { mci("close sidenly"); self.file = false; } else { unsafe { let _ = PlaySoundW(None, None, SND_FLAGS(0)); } }
        self.wav = vec![]; self.name.clear(); self.cut = false;
    }
    /// What is playing now, or nothing.
    pub fn now(&self) -> &str { &self.name }
    pub fn left(&self) -> Duration { self.until.map_or(Duration::ZERO, |t| t.saturating_duration_since(Instant::now())) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips() {
        // the recorded ones are whole, end in silence, are never distorted and follow the slider
        for (name, all) in CLIPS {
            let top = |volume: f32| clip(all, volume)[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs()).max().unwrap();
            assert!(all.len() % 2 == 0 && (0.2..2.0).contains(&(all.len() as f32 / 2.0 / CLIP_RATE as f32)), "{name}");
            assert!((6000..30000).contains(&top(1.0)) && top(0.5).abs_diff(top(1.0) / 2) < 3 && top(0.0) == 0, "{name}");
            assert!(clip(all, 1.0).ends_with(&[0; 12800]) && known(name) == name, "{name}");
        }
        let all: std::collections::HashSet<_> = names().collect(); assert_eq!(all.len(), 20); assert!(all.iter().all(|n| !gone(n)) && gone("Oud") && known(FIRST) == "Glass tap"); assert_eq!((known("Glow"), known("gone")), ("Glow", NONE));
    }
    /// The player knows a file by one name in the whole program, so only one test may use it at a time.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    /// Opens a real file with the player of Windows, silently: SHOTS=folder
    #[test]
    #[ignore]
    fn own_file() {
        let _one = ONE.lock();
        let d = std::env::var("SHOTS").unwrap();
        let f = format!("{d}/a sound é.wav");
        std::fs::write(&f, packed(CLIP_RATE, vec![0; CLIP_RATE * 3])).unwrap();
        assert!(Player::can(&f) && !Player::can(&format!("{d}/none.mp3")));
        std::fs::write(format!("{d}/broken.mp3"), "no music").unwrap(); assert!(!Player::can(&format!("{d}/broken.mp3")));
        let mut p = Player::default();
        let long = p.play(&f, 0.01).as_millis(); assert!((2900..3100).contains(&long), "{long}");
        assert_eq!(p.now(), f); assert!(p.left().as_millis() > 2500); p.stop(); assert!(p.now().is_empty() && p.left().is_zero());
        assert_eq!(p.play(NONE, 0.7), Duration::ZERO);
        // a long one is cut, and ends softly
        assert!(!p.fades()); let f = format!("{d}/long.wav"); std::fs::write(&f, packed(8000, vec![0; 8000 * 95])).unwrap();
        assert!(p.play(&f, 0.01) == LIMIT && p.fades() && p.left() <= LIMIT); p.fade(0.01); p.stop(); assert!(!p.fades());
    }
    /// A file in a deep folder, or with a long name: SHOTS=folder
    #[test]
    #[ignore]
    fn long_path() {
        let _one = ONE.lock();
        let d = format!("{}/{}", std::env::var("SHOTS").unwrap(), "a folder with a long name ".repeat(4).trim());
        std::fs::create_dir_all(&d).unwrap();
        let f = format!("{d}/{}.wav", "a long name é ".repeat(5).trim());
        std::fs::write(&f, packed(CLIP_RATE, vec![0; CLIP_RATE * 3])).unwrap();
        assert!(Player::can(&f), "{} letters", f.len());
        let mut p = Player::default(); assert!(p.play(&f, 0.01).as_millis() > 2900); p.stop();
    }
}
