//! Days are counted from 1 January 1970.
use crate::lang::{self, ar};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx};

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub fn to_days(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m as i64 + if m > 2 { -3 } else { 9 }) + 2) / 5 + d as i64 - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

pub fn from_days(n: i64) -> (i32, u32, u32) {
    let z = n + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((yoe + era * 400 + (m <= 2) as i64) as i32, m, (doy - (153 * mp + 2) / 5 + 1) as u32)
}

const MONTHS_AR: [&str; 12] = ["يناير", "فبراير", "مارس", "أبريل", "ماي", "يونيو", "يوليوز", "غشت", "شتنبر", "أكتوبر", "نونبر", "دجنبر"];
const WEEKDAYS_AR: [&str; 7] = ["الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت", "الأحد"];
/// The names in the language of the panel. Months are counted from 1.
fn one_of(own: &str, i: usize, arabic: &[&'static str], english: &[&'static str]) -> &'static str { if ar() { arabic[i] } else { lang::part(own, i).unwrap_or(english[i]) } }
pub fn month_name(m: u32) -> &'static str { one_of("@months", m as usize - 1, &MONTHS_AR, &MONTHS) }
/// Standing alone over a calendar; in Russian it is another form of the word.
pub fn month_head(m: u32) -> &'static str { lang::part("@heads", m as usize - 1).unwrap_or_else(|| month_name(m)) }
/// Three letters or so; Arabic has no short names.
pub fn month_short(m: u32) -> &'static str { if ar() { month_name(m) } else { lang::part("@short months", m as usize - 1).unwrap_or(&MONTHS[m as usize - 1][..3]) } }
pub fn hijri_name(m: u32) -> &'static str { one_of("@hijri", m as usize - 1, &HIJRI_AR, &HIJRI_MONTHS) }
pub fn day_name(day: i64) -> &'static str { one_of("@days", weekday(day), &WEEKDAYS_AR, &WEEKDAYS) }
pub fn day_short(day: i64) -> &'static str { if ar() { day_name(day) } else { lang::part("@short days", weekday(day)).unwrap_or(&WEEKDAYS[weekday(day)][..3]) } }
/// Two letters over the calendar; in Arabic one is enough.
pub fn day_letters(day: i64) -> &'static str { if ar() { ["ن", "ث", "ر", "خ", "ج", "س", "ح"][weekday(day)] } else { lang::part("@letters", weekday(day)).unwrap_or(&WEEKDAYS[weekday(day)][..2]) } }
/// A day with its month, a date with its year, and one with the day of the week. Chinese goes from the large to the small.
pub fn with_month(d: u32, month: &str) -> String { if lang::zh() { format!("{month}{d}日") } else { format!("{d} {month}") } }
pub fn with_year(date: &str, y: i32) -> String { if lang::zh() { format!("{y}年{date}") } else { format!("{date} {y}") } }
pub fn with_day(name: &str, date: &str) -> String { if lang::zh() { format!("{date} {name}") } else { format!("{name} {date}") } }

/// 0 is Monday.
pub fn weekday(n: i64) -> usize { (n + 3).rem_euclid(7) as usize }

pub fn add_months(y: i32, m: u32, by: i32) -> (i32, u32) {
    let t = y * 12 + m as i32 - 1 + by;
    (t.div_euclid(12), t.rem_euclid(12) as u32 + 1)
}

/// Today and the seconds since midnight, by the PC's clock.
pub fn now() -> (i64, i64) {
    let t = unsafe { GetLocalTime() };
    let (d, s) = (to_days(t.wYear as i32, t.wMonth as u32, t.wDay as u32), t.wHour as i64 * 3600 + t.wMinute as i64 * 60 + t.wSecond as i64);
    // the automatic tests set the clock of the panel, never the one of the PC
    #[cfg(feature = "testing")]
    let (d, s) = {
        let all = d * 86400 + s + std::fs::read_to_string(crate::data::dir().join("shift.txt")).ok().and_then(|t| t.trim().parse::<i64>().ok()).unwrap_or(0);
        (all.div_euclid(86400), all.rem_euclid(86400))
    };
    // a check can put its own panel on another day
    #[cfg(test)]
    let (d, s) = SHIFT.get().unwrap_or((d, s));
    (d, s)
}
#[cfg(test)]
thread_local! { pub static SHIFT: std::cell::Cell<Option<(i64, i64)>> = const { std::cell::Cell::new(None) }; }

/// Hours between the PC's time zone and UTC at noon of a day.
pub fn utc_offset(day: i64) -> f64 {
    let (y, m, d) = from_days(day);
    let utc = SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, wHour: 12, ..Default::default() };
    let ticks = |t: &SYSTEMTIME| { let mut f = FILETIME::default(); unsafe { let _ = SystemTimeToFileTime(t, &mut f); } ((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64 };
    let mut local = SYSTEMTIME::default();
    unsafe { if SystemTimeToTzSpecificLocalTimeEx(None, &utc, &mut local).is_err() { return 0.0; } }
    (ticks(&local) - ticks(&utc)) as f64 / 36e9
}

const HIJRI_MONTHS: [&str; 12] = ["Muharram", "Safar", "Rabi I", "Rabi II", "Jumada I", "Jumada II", "Rajab", "Shaaban", "Ramadan", "Shawwal", "Dhu al-Qidah", "Dhu al-Hijjah"];
const HIJRI_AR: [&str; 12] = ["محرم", "صفر", "ربيع الأول", "ربيع الآخر", "جمادى الأولى", "جمادى الآخرة", "رجب", "شعبان", "رمضان", "شوال", "ذو القعدة", "ذو الحجة"];
/// Umm al-Qura months from 1 Muharram 1447 (26 June 2025) to the end of 1500: a set bit is a month of 30 days.
const HIJRI: [u16; 54] = [
    1373, 2778, 1748, 1701, 1355, 2711, 1358, 2734, 1452, 2985, 3474, 2853, 1611, 3243, 1370, 2901, 1746, 3749, 3658, 2709, 1325, 2733, 876, 1881, 1746, 1685, 1325,
    2651, 1210, 2490, 948, 2921, 2898, 2726, 1206, 2413, 748, 1753, 3762, 3412, 3370, 2646, 1198, 2413, 3434, 2900, 2857, 2707, 1323, 2647, 1334, 2741, 1706, 3731,
];

pub fn hijri(day: i64) -> Option<(u32, u32, i32)> {
    let mut left = day - to_days(2025, 6, 26);
    if left < 0 { return None; }
    for (i, bits) in HIJRI.iter().enumerate() {
        for m in 0..12 {
            let len = 29 + ((bits >> m) & 1) as i64;
            if left < len { return Some((left as u32 + 1, m + 1, 1447 + i as i32)); }
            left -= len;
        }
    }
    None
}

pub fn hijri_text(day: i64) -> String { hijri(day).map(|(d, m, y)| with_year(&with_month(d, hijri_name(m)), y)).unwrap_or_default() }
/// The first day of a Hijri month and how many it has, for the years that are known.
pub fn hijri_month(y: i32, m: u32) -> Option<(i64, i64)> {
    let (i, m) = (usize::try_from(y - 1447).ok()?, m.checked_sub(1).filter(|m| *m < 12)?);
    let len = |bits: u16, m: u32| 29 + ((bits >> m) & 1) as i64;
    let bits = *HIJRI.get(i)?;
    let years: i64 = HIJRI[..i].iter().map(|b| (0..12).map(|m| len(*b, m)).sum::<i64>()).sum();
    Some((to_days(2025, 6, 26) + years + (0..m).map(|m| len(bits, m)).sum::<i64>(), len(bits, m)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn civil_round_trip() {
        for n in -30000..60000 { let (y, m, d) = from_days(n); assert_eq!(to_days(y, m, d), n); }
        assert_eq!(WEEKDAYS[weekday(to_days(2026, 12, 25))], "Friday");
        assert_eq!(add_months(2026, 12, 1), (2027, 1));
        assert_eq!(add_months(2026, 1, -1), (2025, 12));
    }
    #[test]
    fn hijri_like_windows() {
        // values from .NET's UmAlQuraCalendar
        for ((y, m, d), want) in [((2026, 12, 25), (16, 7, 1448)), ((2027, 2, 8), (1, 9, 1448)), ((2030, 6, 15), (14, 2, 1452)), ((2050, 1, 1), (7, 4, 1472))] {
            assert_eq!(hijri(to_days(y, m, d)), Some(want));
        }
        assert_eq!(hijri(to_days(2025, 6, 25)), None);
        // every month begins where the one before ends, and agrees with the days
        let mut at = to_days(2025, 6, 26);
        for y in 1447..1501 { for m in 1..=12 { let (a, n) = hijri_month(y, m).unwrap(); assert_eq!(a, at); assert_eq!((hijri(a), hijri(a + n - 1)), (Some((1, m, y)), Some((n as u32, m, y)))); at += n; } }
        assert!(hijri_month(1446, 12).is_none() && hijri_month(1501, 1).is_none() && hijri_month(1450, 13).is_none());
    }
}
