//! One small HTTPS GET with Windows' own library.
use std::ffi::c_void;
use windows::{core::{w, HSTRING, PCWSTR}, Win32::Networking::WinHttp::*};

struct H(*mut c_void);
impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } } } }
fn ok(p: *mut c_void) -> Option<H> { (!p.is_null()).then_some(H(p)) }

pub fn get(host: &str, path: &str) -> Option<String> { String::from_utf8(bytes(host, path, 4 << 20)?).ok() }
/// A whole file, unless it is larger than `most`.
pub fn bytes(host: &str, path: &str, most: usize) -> Option<Vec<u8>> {
    unsafe {
        let s = ok(WinHttpOpen(w!("Sidenly"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(s.0, 8000, 8000, 8000, 12000).ok()?;
        let c = ok(WinHttpConnect(s.0, &HSTRING::from(host), 443, 0))?;
        let r = ok(WinHttpOpenRequest(c.0, w!("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE | WINHTTP_FLAG_ESCAPE_DISABLE))?;
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut status, mut len) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut _ as *mut c_void), &mut len, std::ptr::null_mut()).ok()?;
        if status != 200 { return None; }
        let (mut all, mut buf) = (Vec::new(), vec![0u8; 16384]);
        loop {
            let mut n = 0u32;
            WinHttpReadData(r.0, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut n).ok()?;
            if n == 0 { break; }
            all.extend_from_slice(&buf[..n as usize]);
            if all.len() > most { return None; }
        }
        Some(all)
    }
}
