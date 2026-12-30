//! The keys that show or hide the panel: as they are written in the settings, and as Windows knows them.
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// Keys with a name of their own. Letters, numbers and F1 to F12 are added to these.
const NAMED: [(&str, VIRTUAL_KEY); 10] = [("Space", VK_SPACE), ("Insert", VK_INSERT), ("Home", VK_HOME), ("End", VK_END), ("PageUp", VK_PRIOR), ("PageDown", VK_NEXT), ("Up", VK_UP), ("Down", VK_DOWN), ("Left", VK_LEFT), ("Right", VK_RIGHT)];

fn name(k: VIRTUAL_KEY) -> Option<String> {
    match k.0 {
        0x30..=0x39 | 0x41..=0x5A => Some((k.0 as u8 as char).to_string()),
        0x70..=0x7B => Some(format!("F{}", k.0 - 0x6F)),
        _ => NAMED.iter().find(|n| n.1 == k).map(|n| n.0.into()),
    }
}
/// "Alt+Shift+C" as Windows wants it. None when it makes no sense.
pub fn read(s: &str) -> Option<(HOT_KEY_MODIFIERS, VIRTUAL_KEY)> {
    let mut m = HOT_KEY_MODIFIERS(0);
    let (held, last) = s.rsplit_once('+')?;
    for h in held.split('+') { m |= match h { "Ctrl" => MOD_CONTROL, "Alt" => MOD_ALT, "Shift" => MOD_SHIFT, _ => return None }; }
    (0x20..0x7C).map(VIRTUAL_KEY).find(|k| name(*k).is_some_and(|n| n == last)).map(|k| (m, k))
}
/// Keys that only do something together with another one.
pub fn held(k: VIRTUAL_KEY) -> bool { matches!(k, VK_SHIFT | VK_CONTROL | VK_MENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_NUMLOCK | VK_LSHIFT | VK_RSHIFT | VK_LCONTROL | VK_RCONTROL | VK_LMENU | VK_RMENU) }
/// The keys that were pressed, written down, or why they cannot be used. `writes` tells whether they type something (as AltGr does).
pub fn write(ctrl: bool, alt: bool, shift: bool, k: VIRTUAL_KEY, writes: bool) -> Result<String, &'static str> {
    let many = ctrl as u8 + alt as u8 + shift as u8;
    let f = (VK_F1.0..=VK_F12.0).contains(&k.0);
    // one key held is not enough: Ctrl+C or Alt+F4 would no longer work anywhere
    let (Some(last), true) = (name(k), many > 1 || many == 1 && f && !(alt && k == VK_F4)) else { return Err("Hold two, like Ctrl+Shift+K") };
    if writes && ctrl && alt { return Err("These keys write a letter"); }
    Ok([(ctrl, "Ctrl+"), (alt, "Alt+"), (shift, "Shift+")].iter().filter(|p| p.0).map(|p| p.1).collect::<String>() + &last)
}
/// Whether these keys type a sign on this keyboard. Nothing changes by asking.
pub fn writes(k: VIRTUAL_KEY, shift: bool) -> bool {
    let (mut down, mut out) = ([0u8; 256], [0u16; 8]);
    for v in [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU] { down[v.0 as usize] = 0x80; }
    if shift { down[VK_SHIFT.0 as usize] = 0x80; }
    // 4: the state of the keyboard stays as it is
    unsafe { let l = GetKeyboardLayout(0); let n = ToUnicodeEx(k.0 as u32, MapVirtualKeyExW(k.0 as u32, MAPVK_VK_TO_VSC, Some(l)), &down, &mut out, 4, Some(l)); n < 0 || n > 0 && out[0] >= 0x20 && k != VK_SPACE }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys() {
        assert_eq!(read("Alt+Shift+C"), Some((MOD_ALT | MOD_SHIFT, VK_C)));
        assert_eq!(read("Ctrl+Alt+Space"), Some((MOD_CONTROL | MOD_ALT, VK_SPACE))); assert_eq!(read("Ctrl+Shift+F12"), Some((MOD_CONTROL | MOD_SHIFT, VK_F12)));
        for bad in ["", "C", "+", "Ctrl+", "Win+C", "Ctrl+Shift+Nothing"] { assert_eq!(read(bad), None, "{bad}"); }
        // whatever can be written can be read again
        for k in (0..255).map(VIRTUAL_KEY) { if let Ok(s) = write(true, false, true, k, false) { assert_eq!(read(&s), Some((MOD_CONTROL | MOD_SHIFT, k)), "{s}"); } }
        assert_eq!(write(false, true, true, VK_C, false).unwrap(), "Alt+Shift+C"); assert_eq!(write(true, false, false, VK_F9, false).unwrap(), "Ctrl+F9");
        for (c, a, s, k) in [(true, false, false, VK_C), (false, true, false, VK_F4), (false, false, false, VK_F5), (false, false, true, VK_A), (true, false, true, VK_ESCAPE), (true, true, false, VK_DELETE)] { assert!(write(c, a, s, k, false).is_err(), "{k:?}"); }
        assert!(write(true, true, false, VK_E, true).is_err() && write(true, true, false, VK_K, false).is_ok() && held(VK_SHIFT) && !held(VK_C));
        let _ = writes(VK_E, false);
    }
}
