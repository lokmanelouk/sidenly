//! New versions of the app: looks at its page on GitHub, and puts a new program in the place of this one.
use std::path::Path;
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const HOST: &str = "github.com";
const FILES: &str = "/lokmanelouk/sidenly/releases/download/";
const NAME: &str = "Sidenly.exe";
/// The program is about 5 MB. Anything far larger is not ours.
const MOST: usize = 64 << 20;

/// A version that is newer than this one: where its file is, and its fingerprint.
#[derive(Clone, PartialEq, Debug)]
pub struct New { pub version: String, path: String, sum: String }

pub fn number(s: &str) -> Option<[u32; 3]> {
    let all: Vec<u32> = s.trim_start_matches('v').split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    all.try_into().ok()
}
/// The text after a mark, up to the next quote.
fn after<'a>(t: &'a str, mark: &str) -> Option<&'a str> { t.split_once(mark)?.1.split('"').next() }

/// Reads what GitHub tells about the last version. Nothing when it is not newer, or when the file is not exactly where ours are.
fn read(t: &str, mine: &str) -> Option<New> {
    let t = t.replace("\": ", "\":");
    let version = after(&t, "\"tag_name\":\"")?;
    if number(version)? <= number(mine)? { return None; }
    let file = t.split_once(&format!("\"name\":\"{NAME}\""))?.1;
    let sum = after(file, "\"digest\":\"sha256:")?;
    let path = after(file, "\"browser_download_url\":\"")?.strip_prefix("https://")?.strip_prefix(HOST)?;
    let version = version.trim_start_matches('v');
    let right = [format!("{FILES}v{version}/{NAME}"), format!("{FILES}{version}/{NAME}")].iter().any(|p| p == path);
    (right && sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit())).then(|| New { version: version.into(), path: path.into(), sum: sum.to_lowercase() })
}

/// Nothing when GitHub did not answer; otherwise the newer version, if there is one.
pub fn check() -> Option<Option<New>> {
    #[cfg(feature = "testing")]
    if let Ok(t) = std::fs::read_to_string(crate::data::dir().join("release.json")) { return Some(read(&t, VERSION)); }
    let t = crate::net::get("api.github.com", "/repos/lokmanelouk/sidenly/releases/latest")?;
    Some(read(&t, VERSION))
}

fn sum_of(file: &[u8]) -> Option<String> {
    let mut o = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, file, &mut o) }.is_ok().then(|| o.iter().map(|b| format!("{b:02x}")).collect())
}

fn load(new: &New) -> Option<Vec<u8>> {
    #[cfg(feature = "testing")]
    if let Ok(f) = std::fs::read(crate::data::dir().join("release.exe")) { return Some(f); }
    crate::net::bytes(HOST, &new.path, MOST)
}

/// Loads the new program and puts it in the place of this one. When anything is wrong, this one stays.
pub fn install(new: &New) -> bool {
    let Ok(me) = std::env::current_exe() else { return false };
    load(new).is_some_and(|f| swap(&me, &f, &new.sum))
}

fn beside(me: &Path, s: &str) -> std::path::PathBuf { me.with_file_name(format!("{}.{s}.exe", me.file_stem().map_or("Sidenly".into(), |n| n.to_string_lossy()))) }

/// A program that runs cannot be written over, but it can be given another name.
fn swap(me: &Path, file: &[u8], sum: &str) -> bool {
    if !file.starts_with(b"MZ") || sum_of(file).as_deref() != Some(sum) { return false; }
    let (new, old) = (beside(me, "new"), beside(me, "previous"));
    let _ = std::fs::remove_file(&old);
    if std::fs::write(&new, file).is_err() || std::fs::rename(me, &old).is_err() { let _ = std::fs::remove_file(&new); return false; }
    if std::fs::rename(&new, me).is_err() { let _ = std::fs::rename(&old, me); let _ = std::fs::remove_file(&new); return false; }
    true
}

/// Takes the program of the last version away. It may still be closing, so it is tried for a few seconds.
pub fn tidy() {
    let Some(old) = std::env::current_exe().ok().map(|m| beside(&m, "previous")).filter(|f| f.exists()) else { return };
    std::thread::spawn(move || for _ in 0..20 { if std::fs::remove_file(&old).is_ok() { return; } std::thread::sleep(std::time::Duration::from_millis(500)); });
}

#[cfg(test)]
pub fn sample() -> Option<New> { Some(New { version: "1.1.0".into(), path: String::new(), sum: String::new() }) }

#[cfg(test)]
mod tests {
    use super::*;
    fn reply(tag: &str, url: &str, sum: &str) -> String {
        format!(r#"{{"url":"x","tag_name":"{tag}","name":"Sidenly","assets":[{{"name":"notes.txt","digest":"sha256:00","browser_download_url":"https://github.com/a"}},{{"name":"Sidenly.exe","label":null,"size":5,"digest":"sha256:{sum}","download_count":3,"browser_download_url":"{url}"}}],"body":"\"tag_name\":\"v9.9.9\""}}"#)
    }
    #[test]
    fn newer() {
        let (sum, url) = ("ab".repeat(32), "https://github.com/lokmanelouk/sidenly/releases/download/v1.10.0/Sidenly.exe");
        let good = reply("v1.10.0", url, &sum);
        assert_eq!(read(&good, "1.9.3").unwrap(), New { version: "1.10.0".into(), path: format!("{FILES}v1.10.0/{NAME}"), sum: sum.clone() });
        assert_eq!(read(&good.replace("\":", "\": "), "1.9.3"), read(&good, "1.9.3"));
        // the same, an older one, or a strange answer
        for mine in ["1.10.0", "1.10.1", "2.0.0"] { assert_eq!(read(&good, mine), None); }
        for bad in ["", "{}", "{\"message\":\"Not Found\"}", &reply("nightly", url, &sum), &reply("v1.10.0", url, "abc"), &reply("v1.11.0", url, &sum)] { assert_eq!(read(bad, "1.0.0"), None, "{bad}"); }
        // a file that lies anywhere else is never taken
        for far in ["https://github.com.evil.com/lokmanelouk/sidenly/releases/download/v1.10.0/Sidenly.exe", "http://github.com/lokmanelouk/sidenly/releases/download/v1.10.0/Sidenly.exe", "https://github.com/other/sidenly/releases/download/v1.10.0/Sidenly.exe", "https://github.com/lokmanelouk/sidenly/releases/download/v1.10.0/../../Sidenly.exe"] {
            assert_eq!(read(&reply("v1.10.0", far, &sum), "1.0.0"), None, "{far}");
        }
        assert!(number(VERSION).is_some());
    }
    #[test]
    fn swaps() {
        assert_eq!(sum_of(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let d = std::env::temp_dir().join(format!("sidenly-swap-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (me, new) = (d.join("Sidenly.exe"), b"MZ the new one".to_vec());
        std::fs::write(&me, b"MZ this one").unwrap();
        // a broken or a wrong file changes nothing
        assert!(!swap(&me, &new[..9], &sum_of(&new).unwrap()) && !swap(&me, b"<html>", &sum_of(b"<html>").unwrap()));
        assert_eq!((std::fs::read(&me).unwrap(), std::fs::read_dir(&d).unwrap().count()), (b"MZ this one".to_vec(), 1));
        for _ in 0..2 { assert!(swap(&me, &new, &sum_of(&new).unwrap())); }
        assert_eq!((std::fs::read(&me).unwrap(), std::fs::read_dir(&d).unwrap().count()), (new, 2));
        std::fs::remove_dir_all(&d).unwrap();
    }
    /// The real GitHub: a file that is sent on to another address arrives whole.
    #[test]
    #[ignore]
    fn online() {
        let t = crate::net::get("api.github.com", "/repos/BurntSushi/ripgrep/releases/latest").unwrap();
        let file = t.split_once(".sha256\"").unwrap().1;
        let path = after(file, "\"browser_download_url\":\"").unwrap().strip_prefix("https://github.com").unwrap();
        let f = crate::net::bytes(HOST, path, 1 << 20).unwrap();
        assert_eq!(sum_of(&f).as_deref(), after(file, "\"digest\":\"sha256:"));
        assert!(crate::net::bytes(HOST, path, 10).is_none());
    }
}
