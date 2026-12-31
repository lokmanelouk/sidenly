//! Where Sidenly lives. The file that was downloaded puts the program in the place Windows has for apps, and what one writes has a place of its own.
use crate::{data::Prefs, lang, update::{number, VERSION}, AUTO, CLASS, RUN};
use std::{fs, io, path::{Path, PathBuf}, time::Duration};
use windows::{core::{w, Interface, Result, GUID, HSTRING, PCWSTR, PWSTR}, ApplicationModel::{Activation::ActivationKind, AppInstance, StartupTask, StartupTaskState}, Win32::{Storage::Packaging::Appx::GetCurrentPackageFamilyName, System::{Com::*, Registry::*}, UI::{Shell::*, WindowsAndMessaging::*}}};

#[cfg(not(feature = "testing"))]
const ENTRY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sidenly");
#[cfg(feature = "testing")]
const ENTRY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SidenlyTest");
/// Asks the panel that is open to close.
pub const QUIT: u32 = WM_APP + 12;

#[cfg(not(feature = "testing"))]
fn known(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from).filter(|p| p.is_absolute())
    }
}
/// The automatic tests have a folder of their own.
#[cfg(feature = "testing")]
fn known(id: &GUID) -> Option<PathBuf> { let b = PathBuf::from(std::env::var("SIDENLY_BASE").ok()?); Some(if *id == FOLDERID_Programs { b.join("menu") } else { b }) }

fn base() -> Option<PathBuf> { known(&FOLDERID_LocalAppData) }
/// The folder of the settings, tasks and notes.
#[cfg_attr(test, allow(dead_code))]
pub fn data() -> Option<PathBuf> { base().map(|b| match store() { Some(name) => b.join("Packages").join(name).join("LocalState"), None => b.join("Sidenly") }) }

/// The name Windows gave this app when it came from the Microsoft Store. The Store then installs, updates and removes it.
pub fn store() -> Option<&'static str> {
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    NAME.get_or_init(|| unsafe {
        let (mut name, mut len) = ([0u16; 256], 256u32);
        if GetCurrentPackageFamilyName(&mut len, Some(PWSTR(name.as_mut_ptr()))).0 != 0 { return None; }
        PCWSTR(name.as_ptr()).to_string().ok()
    }).as_deref()
}
/// The switch Windows keeps for apps of the Store that start with it. It is asked away from the window, which must not wait for itself.
fn task<T: Send + 'static>(f: impl FnOnce(StartupTask) -> Result<T> + Send + 'static) -> Option<T> {
    std::thread::spawn(|| StartupTask::GetAsync(&HSTRING::from("Sidenly")).and_then(|t| t.get()).and_then(f).ok()).join().ok()?
}
pub fn starts() -> bool { task(|t| t.State()).is_some_and(|s| s == StartupTaskState::Enabled || s == StartupTaskState::EnabledByPolicy) }
/// Once somebody has turned it off in Windows, only they can turn it on again: that page is opened for them.
pub fn set_starts(on: bool) {
    let _ = task(move |t| if on { t.RequestEnableAsync()?.get().map(|_| ()) } else { t.Disable() });
    if on && !starts() { unsafe { ShellExecuteW(None, w!("open"), w!("ms-settings:startupapps"), None, None, SW_SHOWNORMAL); } }
}
/// Whether Windows opened it by itself, and not somebody.
pub fn by_windows() -> bool { store().is_some() && AppInstance::GetActivatedEventArgs().and_then(|a| a.Kind()).is_ok_and(|k| k == ActivationKind::StartupTask) }
fn program(base: &Path) -> PathBuf { base.join("Programs").join("Sidenly").join("Sidenly.exe") }
fn link() -> Option<PathBuf> { known(&FOLDERID_Programs).map(|p| p.join("Sidenly.lnk")) }
fn same(a: &Path, b: &Path) -> bool { matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b) }

/// Whether this program should take the place of the one that is there: not when that one is newer or the same.
fn better(mine: &[u8], there: Option<&[u8]>, version: Option<&str>) -> bool {
    let Some(there) = there else { return true };
    there != mine && version.and_then(number).is_none_or(|v| number(VERSION).is_some_and(|m| m >= v))
}

/// Whether a folder is one of ours, and not of another program that also has a "data".
fn ours(d: &Path) -> bool { fs::read(d.join("settings.txt")).is_ok_and(|b| { let t = String::from_utf8_lossy(&b).into_owned(); ["city=", "language="].iter().all(|k| t.lines().any(|l| l.starts_with(k))) }) }

/// The first versions kept everything beside the program. It is copied, and the old folder stays as it is.
fn bring(old: &Path, new: &Path) -> io::Result<()> {
    if new.join("settings.txt").exists() || same(old, new) || !ours(old) { return Ok(()); }
    fs::create_dir_all(new)?;
    for f in fs::read_dir(old)?.flatten() {
        let f = f.path();
        let Some(name) = f.file_name().filter(|n| *n != "settings.txt") else { continue };
        // the settings are what matters: the rest can be loaded again
        if f.is_file() && f.extension().is_some_and(|e| e == "txt" || e == "ics") { let _ = fs::copy(&f, new.join(name)); }
    }
    // they come last and in one piece, so half a copy never counts as done
    let part = new.join("settings.part");
    fs::copy(old.join("settings.txt"), &part)?;
    fs::rename(part, new.join("settings.txt"))
}

/// Writes the program in its place. One that runs cannot be written over, but it can be given another name.
fn place(file: &[u8], to: &Path) -> io::Result<()> {
    if let Some(d) = to.parent() { fs::create_dir_all(d)?; }
    let (new, old) = (to.with_file_name("Sidenly.new.exe"), to.with_file_name("Sidenly.previous.exe"));
    fs::write(&new, file)?;
    let _ = fs::remove_file(&old);
    let was = to.exists();
    if was { if let Err(e) = fs::rename(to, &old) { let _ = fs::remove_file(&new); return Err(e); } }
    if let Err(e) = fs::rename(&new, to) { if was { let _ = fs::rename(&old, to); } let _ = fs::remove_file(&new); return Err(e); }
    let _ = fs::remove_file(&old);
    Ok(())
}

fn text(name: PCWSTR) -> Option<String> {
    let mut b = [0u16; 260];
    let mut n = size_of_val(&b) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, ENTRY, name, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) }.is_ok().then(|| String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}
/// The line in the list of apps in the settings of Windows.
fn enlist(exe: &Path) {
    let put = |k: PCWSTR, v: String| unsafe { let v: Vec<u16> = v.encode_utf16().chain([0]).collect(); let _ = RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, k, REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32); };
    let num = |k: PCWSTR, v: u32| unsafe { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, k, REG_DWORD.0, Some(&v as *const u32 as *const _), 4); };
    let path = exe.display();
    put(w!("DisplayName"), "Sidenly".into());
    put(w!("DisplayIcon"), format!("{path}"));
    put(w!("Publisher"), "lokmanelouk".into());
    put(w!("URLInfoAbout"), "https://github.com/lokmanelouk/sidenly".into());
    put(w!("InstallLocation"), exe.parent().unwrap_or(exe).display().to_string());
    put(w!("UninstallString"), format!("\"{path}\" --uninstall"));
    put(w!("QuietUninstallString"), format!("\"{path}\" --uninstall --quiet"));
    num(w!("NoModify"), 1); num(w!("NoRepair"), 1);
    num(w!("EstimatedSize"), fs::metadata(exe).map_or(0, |m| (m.len() / 1024) as u32));
    put(w!("DisplayVersion"), VERSION.into());
}
fn shortcut(at: &Path, exe: &Path) -> Result<()> {
    if let Some(d) = at.parent() { let _ = fs::create_dir_all(d); }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe)))?;
        l.SetDescription(w!("Sidenly"))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
    }
}

fn open() -> bool { unsafe { FindWindowW(CLASS, None).is_ok() } }
/// Asks the panel that is open to close, and waits until it has saved everything.
fn close() -> bool {
    if let Ok(h) = unsafe { FindWindowW(CLASS, None) } { let _ = unsafe { PostMessageW(Some(h), QUIT, Default::default(), Default::default()) }; }
    for _ in 0..50 { if !open() { return true; } std::thread::sleep(Duration::from_millis(100)); }
    false
}
fn ask(s: &str, kind: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let turned = if lang::rtl() { MB_RTLREADING | MB_RIGHT } else { Default::default() };
    unsafe { MessageBoxW(None, &HSTRING::from(s), w!("Sidenly"), kind | turned | MB_SETFOREGROUND) }
}
fn speak(d: Option<PathBuf>) { if let Some(b) = d.and_then(|d| fs::read(d.join("settings.txt")).ok()) { lang::set(Prefs::parse(&String::from_utf8_lossy(&b)).get("language")); } else if let Some(l) = lang::of_windows() { lang::set(l); } }

/// Called first of all. True when this program has done its part: it was opened from another folder and the one in its place runs now, or it was taken away.
pub fn settle() -> bool {
    let (Some(base), Ok(me)) = (base(), std::env::current_exe()) else { return false };
    if store().is_some() {
        // what was written in the version from GitHub comes along; that one is closed first, so nothing is missed
        let (old, new) = (base.join("Sidenly"), data().unwrap_or_default());
        if !new.join("settings.txt").exists() && ours(&old) {
            let _ = close();
            if !(0..10).any(|i| { if i > 0 { std::thread::sleep(Duration::from_millis(100)); } bring(&old, &new).is_ok() }) { speak(Some(old)); ask(lang::t("Your tasks and notes could not be copied. Please open Sidenly again."), MB_ICONWARNING); return true; }
        }
        return false;
    }
    let exe = program(&base);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let here = same(&me, &exe);
    if args.iter().any(|a| a == "--uninstall") { if here { leave(&base, &exe, args.iter().any(|a| a == "--quiet")); } return true; }
    if here { if text(w!("DisplayVersion")).as_deref() != Some(VERSION) { enlist(&exe); } return false; }
    let Ok(mine) = fs::read(&me) else { return false };
    if better(&mine, fs::read(&exe).ok().as_deref(), text(w!("DisplayVersion")).as_deref()) {
        // one that cannot be closed from here is only shown
        if !close() { return false; }
        if place(&mine, &exe).is_err() { return false; }
        if let Some(l) = link() { let _ = shortcut(&l, &exe); }
        enlist(&exe);
        // Windows may still start the one in the old folder
        if crate::autostart() { crate::start_with_windows(&exe); }
    } else if open() { return false; }
    if let Some(old) = me.parent().map(|d| d.join("data")) {
        let new = base.join("Sidenly");
        if !(0..10).any(|i| { if i > 0 { std::thread::sleep(Duration::from_millis(100)); } bring(&old, &new).is_ok() }) { speak(Some(old)); ask(lang::t("Your tasks and notes could not be copied. Please open Sidenly again."), MB_ICONWARNING); return true; }
    }
    std::process::Command::new(&exe).args(&args).current_dir(exe.parent().unwrap_or(&base)).spawn().is_ok()
}

/// Takes the program away. What one wrote only goes when one says so.
fn leave(base: &Path, exe: &Path, quiet: bool) {
    let data = base.join("Sidenly");
    speak(Some(data.clone()));
    let keep = if quiet { IDYES } else { ask(&format!("{}\n\n{}", lang::t("Sidenly will be removed."), lang::t("Do you want to keep your tasks, notes and settings on this PC?")), MB_YESNOCANCEL | MB_ICONQUESTION) };
    if keep != IDYES && keep != IDNO || !close() { return; }
    unsafe { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, AUTO); }
    if let Some(l) = link() { let _ = fs::remove_file(l); }
    if keep == IDNO { let _ = fs::remove_dir_all(&data); }
    // a folder in which a program works cannot be taken away
    let _ = std::env::set_current_dir(base);
    clear(base, exe);
    unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, ENTRY); }
}
/// A program that runs cannot delete itself: it moves among the temporary files, which Windows clears.
fn clear(base: &Path, exe: &Path) {
    let away = base.join("Temp");
    let _ = fs::create_dir_all(&away);
    for n in ["Sidenly.previous.exe", "Sidenly.new.exe"] { let _ = fs::remove_file(exe.with_file_name(n)); }
    let _ = fs::rename(exe, away.join(format!("Sidenly-removed-{}.exe", std::process::id())));
    // only when nothing else is in it
    if let Some(d) = exe.parent() { let _ = fs::remove_dir(d); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn folder(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("sidenly-home-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    #[test]
    fn keeps_the_newer() {
        assert!(better(b"a", None, None) && better(b"a", Some(b"b"), None) && better(b"a", Some(b"b"), Some(VERSION)) && better(b"a", Some(b"b"), Some("0.9.0")));
        assert!(!better(b"a", Some(b"a"), Some("0.9.0")) && !better(b"a", Some(b"b"), Some("99.0.0")));
    }
    #[test]
    fn brings_the_old_data() {
        let d = folder("bring"); let (old, new) = (d.join("data"), d.join("Sidenly"));
        fs::create_dir_all(&old).unwrap();
        // another program's folder is left alone
        fs::write(old.join("settings.txt"), "volume=3\n").unwrap(); bring(&old, &new).unwrap(); assert!(!new.exists());
        fs::write(old.join("settings.txt"), "city=Rabat\nlanguage=French\ntodo=Bread\n").unwrap(); fs::write(old.join("holidays.ics"), "x").unwrap(); fs::write(old.join("big.bin"), "x").unwrap();
        bring(&old, &new).unwrap();
        assert_eq!(fs::read(old.join("settings.txt")).unwrap(), fs::read(new.join("settings.txt")).unwrap());
        assert!(new.join("holidays.ics").exists() && !new.join("big.bin").exists() && !new.join("settings.part").exists() && old.join("big.bin").exists());
        // what is there already is never written over
        fs::write(new.join("settings.txt"), "city=Paris\n").unwrap(); bring(&old, &new).unwrap(); assert_eq!(fs::read(new.join("settings.txt")).unwrap(), b"city=Paris\n");
        let _ = fs::remove_dir_all(&d);
    }
    #[test]
    fn places_and_clears() {
        let d = folder("place"); let exe = program(&d);
        place(b"one", &exe).unwrap(); place(b"two", &exe).unwrap(); assert_eq!(fs::read(&exe).unwrap(), b"two");
        assert_eq!(fs::read_dir(exe.parent().unwrap()).unwrap().count(), 1);
        fs::create_dir_all(d.join("Sidenly")).unwrap();
        clear(&d, &exe);
        assert!(!exe.parent().unwrap().exists() && d.join("Sidenly").exists());
        let _ = fs::remove_dir_all(&d);
    }
}
