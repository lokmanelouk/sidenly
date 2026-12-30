//! Finds the city one is in, only when one asks for it: with the location of Windows, or else roughly by the address on the internet.
use crate::{net, places};
use windows::{core::{w, PCWSTR}, Devices::Geolocation::{GeolocationAccessStatus, Geolocator}, Foundation::TimeSpan, Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ}};

/// The country that is set in Windows, in two letters.
pub fn country() -> Option<String> {
    let (mut buf, mut len) = ([0u16; 16], 32u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Control Panel\\International\\Geo"), w!("Name"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut len)).ok().ok()?; }
    let s = unsafe { PCWSTR(buf.as_ptr()).to_string() }.ok()?;
    (s.len() == 2).then_some(s)
}
/// Where this PC is, when Windows may tell it.
fn position() -> Option<(f64, f64)> {
    if Geolocator::RequestAccessAsync().ok()?.get().ok()? != GeolocationAccessStatus::Allowed { return None; }
    let hour = TimeSpan { Duration: 3600 * 10_000_000 };
    let at = Geolocator::new().ok()?.GetGeopositionAsyncWithAgeAndTimeout(hour, TimeSpan { Duration: 12 * 10_000_000 }).ok()?.get().ok()?;
    let p = at.Coordinate().ok()?.Point().ok()?.Position().ok()?;
    Some((p.Latitude, p.Longitude))
}
/// The key of the city, and whether it is only a guess by the address on the internet.
pub fn find(code: &str) -> Option<(String, bool)> {
    let at = position();
    // about a kilometre is near enough, nobody needs to know the house
    let here = at.map_or(String::new(), |(y, x)| format!("latitude={y:.2}&longitude={x:.2}&"));
    let t = net::get("api.bigdatacloud.net", &format!("/data/reverse-geocode-client?{here}localityLanguage={code}"))?;
    Some((read(&t)?, at.is_none()))
}
fn read(t: &str) -> Option<String> {
    let after = |k: &str| { let i = t.find(&format!("\"{k}\""))?; Some(t[i + k.len() + 2..].trim_start().strip_prefix(':')?.trim_start()) };
    let word = |k: &str| after(k).and_then(|s| s.strip_prefix('"')).map(places::text).unwrap_or_default();
    let num = |k: &str| after(k)?.split([',', '}', '\n']).next()?.trim().parse::<f64>().ok();
    let (lat, lng, land) = (num("latitude")?, num("longitude")?, word("countryCode"));
    let name = [word("city"), word("locality")].into_iter().find(|s| !s.is_empty())?;
    places::place(&name, &land, lat, lng, &word("principalSubdivision"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_the_place() {
        let t = |lat: f64, lng: f64, land: &str, city: &str| format!("{{\n  \"latitude\": {lat},\n  \"lookupSource\": \"coordinates\",\n  \"longitude\": {lng},\n  \"countryName\": \"x\",\n  \"countryCode\": \"{land}\",\n  \"principalSubdivision\": \"Part\",\n  \"city\": \"{city}\",\n  \"locality\": \"Quarter\"\n}}");
        // near a city of the list it is that one, with its name in both languages
        assert_eq!(read(&t(48.85, 2.35, "FR", "باريس")).unwrap(), "Paris|FR|France|48.853|2.349|");
        assert_eq!(read(&t(33.59, -7.62, "MA", "Anfa")).unwrap(), "Casablanca");
        assert_eq!(read(&t(47.99, 0.2, "FR", "Le Mans")).unwrap(), "Le Mans|FR|France|47.9900|0.2000|Part");
        assert!(read(&t(27.15, -13.2, "EH", "x")).unwrap().starts_with("La"));
        assert_eq!(read(&t(47.99, 0.2, "FR", "")).unwrap().split('|').next(), Some("Quarter")); assert!(read("{}").is_none() && read("").is_none() && read(&t(0.0, 0.0, "", "Sea")).is_none());
    }
    /// The real service, with a place everybody knows, and without one; what it finds here is not written down.
    #[test]
    #[ignore]
    fn asks_online_where() {
        assert_eq!(read(&net::get("api.bigdatacloud.net", "/data/reverse-geocode-client?latitude=48.85&longitude=2.35&localityLanguage=en").unwrap()).unwrap().split('|').next(), Some("Paris"));
        assert!(find("fr").is_some()); assert!(country().is_some());
    }
}
