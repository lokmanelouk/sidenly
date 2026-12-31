//! The settings: a page with five groups, a page for each of them, and two that are opened from there: the location and the sound.
use super::*;
use crate::{remind::{self, Look}, sound::{self, NONE}};

const ROW: f32 = 42.0;
/// The sections of the settings stand nearer to each other than those of the panel: they belong together.
pub(super) const GAP: f32 = 5.0;
/// The tabs of the colours: their name, the setting, the slider, and the word when hovering.
const TABS: [(&str, &str, &str); 3] = [("Accent", "colour", "hue"), ("Background", "back", "back hue"), ("Cards", "cards", "card hue")];

/// Where the words begin after the small sign of a setting.
const NEXT: f32 = PAD + 27.0;
/// The pictures for behind the panel.
const PICTURES: [&str; 14] = ["None", "Fajr", "Asr", "Isha", "Aurora", "Istanbul", "Blue town", "Kasbah", "Lake", "Dome", "Moonlight", "Sea", "Sunset", "Hills"];
/// Those with everything to see in their upper half; the small ones show that half.
const TOP: [&str; 6] = ["Aurora", "Istanbul", "Blue town", "Kasbah", "Moonlight", "Sea"];
/// The name of a file, without its folder and its ending.
pub(super) fn file_name(f: &str) -> String { std::path::Path::new(f).file_stem().map_or(tr("Your own").into(), |s| s.to_string_lossy().into_owned()) }
/// The file of one of them: the skies of the reminder, cut tall.
pub fn file_of(name: &str, own: &str) -> Option<Vec<u8>> {
    match name { "Fajr" => Some(include_bytes!("../../assets/back-fajr.jpg").to_vec()), "Asr" => Some(include_bytes!("../../assets/back-asr.jpg").to_vec()), "Isha" => Some(crate::pack::ISHA.to_vec()),
        "Lake" => Some(include_bytes!("../../assets/back-lake.jpg").to_vec()), "Dome" => Some(include_bytes!("../../assets/back-dome.jpg").to_vec()), "Sunset" => Some(crate::pack::SUNSET.to_vec()),
        "Hills" => Some(include_bytes!("../../assets/back-hills.jpg").to_vec()), "Aurora" => Some(include_bytes!("../../assets/back-aurora.jpg").to_vec()),
        "Istanbul" => Some(include_bytes!("../../assets/back-istanbul.jpg").to_vec()),
        "Blue town" => Some(include_bytes!("../../assets/back-town.jpg").to_vec()),
        "Kasbah" => Some(include_bytes!("../../assets/back-kasbah.jpg").to_vec()),
        "Moonlight" => Some(include_bytes!("../../assets/back-moonlight.jpg").to_vec()),
        "Sea" => Some(include_bytes!("../../assets/back-sea.jpg").to_vec()),
        "Own" if !own.is_empty() => std::fs::read(own).ok(), _ => None }
}
/// The sign of each setting, all in the same line style.
const SIGNS: &[(&str, &str)] = &[
    ("Theme", icons::PALETTE), ("Colours", icons::DROPLETS), ("Panel style", icons::LAYERS), ("Background picture", icons::IMAGE), ("Panel height", icons::MOVE_VERTICAL), ("Glass", icons::BLEND), ("Corners", icons::SQUARE_ROUND_CORNER), ("Reduced motion", icons::WIND),
    ("Size", icons::SCALING), ("Side of the screen", icons::PANEL_RIGHT), ("Sections", icons::ROWS_3), ("Clock and weather", icons::CLOUD_SUN), ("Round clock", icons::CLOCK), ("Main colour", icons::DROPLETS), ("Picture behind the clock", icons::IMAGE), ("Tasks", icons::LIST_TODO), ("Quick Notes", icons::NOTEBOOK_PEN), ("Calendar", icons::CALENDAR_DAYS),
    ("Location", icons::MAP_PIN), ("Country", icons::GLOBE), ("Prayer method", icons::SUN), ("Asr time", icons::CLOCK), ("Prayer names", icons::TYPE), ("Adjust the times", icons::SLIDERS_HORIZONTAL), ("Friday prayer", icons::MOSQUE), ("Temperature", icons::THERMOMETER), ("Weather details", icons::CLOUD_SUN),
    ("Calendar type", icons::CALENDAR_DAYS), ("Show both dates", icons::CALENDAR_RANGE), ("Hijri date", icons::MOON), ("Week starts on", icons::CALENDAR_1), ("Calendar marks", KHATIM),
    ("Your message", icons::BELL), ("Remind me before", icons::CLOCK), ("For these prayers", icons::LIST_CHECKS), ("Style", icons::IMAGE), ("Sound", icons::VOLUME), ("Where it appears", icons::PICTURE_IN_PICTURE_2), ("Task message", icons::LIST_TODO),
    ("Language", icons::LANGUAGES), ("Start with Windows", icons::POWER), ("Key to show or hide", icons::KEYBOARD), ("Clock", icons::CLOCK), ("Updates", icons::DOWNLOAD),
];
/// Everything one can search for: its name, its page, the setting it belongs to (that one is shown when it is hidden itself), and other words for it, also in Arabic and French.
pub(super) const INDEX: &[(&str, usize, &str, &str)] = &[
    ("Style", 1, "", "look theme glass night mosque forest light emerald dark green gold زمردي اخضر ذهبي زجاج مسجد ليل غابة فاتح مظهر thème clair"), ("Round clock", 1, "", "analog hands digits style ساعة دائرية عقارب شكل horloge ronde"), ("Picture behind the clock", 1, "", "background sky sunset night سماء خلفية غروب ليل ciel"),
    ("Theme", 1, "", "dark ثيم مظهر سمة شكل thème"), ("Colours", 1, "", "color accent background cards custom لون الوان خلفية couleur"), ("Glass", 1, "", "blur solid زجاج شفاف verre"), ("Transparency", 1, "Glass", "clear blur شفافية زجاج transparence"),
    ("Panel style", 1, "", "glass flat solid plain شكل اللوحة زجاج مسطح style plat"), ("Background picture", 1, "", "image photo wallpaper crop change remove خلفية صورة fond"), ("Darkness", 1, "Background picture", "dark picture تعتيم صورة sombre"), ("Blur", 1, "Background picture", "soft picture ضباب تمويه صورة flou"),
    ("Corners", 1, "", "round square زوايا حواف coins"), ("Reduced motion", 1, "", "animation move حركة تقليل mouvement"),
    ("Size", 2, "", "small large big حجم كبير صغير taille"), ("Side of the screen", 2, "", "left right يمين يسار جهة شاشة côté gauche droite"), ("Panel height", 2, "", "fit full small empty space طول ارتفاع اللوحة hauteur"), ("Sections", 2, "", "order hide show weather calendar tasks notes اقسام ترتيب طقس تقويم مهام ملاحظات ordre"),
    ("Clock and weather", 2, "Sections", "temperature ساعة طقس حرارة météo heure"),
    ("Prayer method", 3, "Location", "calculation angle fajr isha mecca karachi egypt طريقة حساب اوقات méthode calcul"), ("Asr time", 3, "Location", "hanafi shafi عصر حنفي asr"), ("Location", 3, "", "world city country place مدينة موقع مكان ville"), ("Prayer names", 3, "", "arabic english language لغة عربية اسماء صلاة langue prière"), ("Adjust the times", 3, "", "minutes mosque وقت اوقات صلاة دقائق مسجد heure prière"),
    ("Calendar type", CALENDAR, "", "gregorian hijri islamic lunar تقويم هجري ميلادي نوع calendrier"), ("Show both dates", CALENDAR, "", "gregorian hijri islamic تاريخ هجري ميلادي deux"), ("Hijri date", CALENDAR, "", "islamic moon day هجري تاريخ"), ("Week starts on", CALENDAR, "", "monday sunday اسبوع اثنين احد semaine"), ("Calendar marks", CALENDAR, "", "holidays eid star white days ayyam bid legend عطل اعياد نجمة الايام البيض علامات fêtes jours blancs"),
    ("Friday prayer", 3, "", "jumuah jumua dhuhr جمعة ظهر vendredi"), ("Earlier reminder", 3, "Friday prayer", "jumuah notification تذكير جمعة rappel"),
    ("Temperature", 2, "Sections", "celsius fahrenheit units weather حرارة وحدة طقس température unité"), ("Weather details", 2, "Sections", "more forecast wind rain تفاصيل طقس مطر رياح météo détails"),
    ("Your message", 4, "", "preview try test notification معاينة تجربة aperçu essai"), ("Remind me before", 4, "", "minutes notification reminder تذكير قبل تنبيه rappel"), ("Tell me when it starts", 4, "", "notification adhan time وقت دخول تنبيه rappel"), ("For these prayers", 4, "", "fajr dhuhr asr maghrib isha فجر ظهر عصر مغرب عشاء صلاة prière"),
    ("Sound", 4, "", "adhan bells mp3 music notification glass صوت اذان نغمة رنة son"), ("Use your own sound", SOUND, "", "add own mp3 wav file remove اضافة صوت خاص ملف حذف son fichier ajouter"), ("Volume", SOUND, "", "sound loud صوت مستوى son"), ("Task message", 4, "", "small compact full short صغير رسالة مهمة"), ("Where it appears", 4, "", "top bottom مكان اعلى اسفل"),
    ("Language", 5, "", "arabic english لغة عربية انجليزية langue arabe anglais"), ("Start with Windows", 5, "", "startup boot تشغيل بدء démarrage"), ("Show it right away", 5, "Start with Windows", "startup تشغيل اظهار démarrage"), ("Updates", 5, "", "version new update تحديث نسخة جديدة mise à jour"), ("Key to show or hide", 5, "", "shortcut keyboard hotkey اختصار مفتاح لوحة raccourci clavier"), ("Clock", 5, "", "24 12 hours time ساعة وقت heure"),
];
fn page_name(n: usize) -> &'static str { SECTIONS.iter().find(|s| s.3 == n).map_or("", |s| s.0) }
/// "Clear" is glass here; in Arabic a clear sky is another word.
fn clear_word(s: &'static str) -> &'static str { if lang::now() > 0 && s == "Clear" { tr("Clear glass") } else { s } }
/// Words without accents and without the Arabic article, so both ways of writing are found.
fn split(s: &str) -> Vec<String> { prayer::plain(s).split_whitespace().map(|w| if w.chars().count() > 4 { w.strip_prefix("ال").unwrap_or(w) } else { w }.to_string()).collect() }
/// The settings that fit some words: first by their name, then by other words for them, then by their page.
pub(super) fn found(words: &str) -> Vec<usize> {
    let want = split(words);
    if want.is_empty() { return vec![]; }
    let fits = |all: &[String]| want.iter().all(|w| all.iter().any(|a| a.starts_with(w.as_str())));
    let both = |s: &str| { let mut all = split(s); all.extend(split(lang::arabic(s).unwrap_or(""))); if lang::local() { all.extend(split(lang::find(s).unwrap_or(""))); } all };
    let mut all: Vec<(u8, usize)> = INDEX.iter().enumerate().filter_map(|(i, (name, page, near, more))| {
        let (name, more) = (both(name), split(more));
        let mut any = name.clone(); any.extend(more.iter().cloned()); any.extend(both(page_name(parent_of(*page)))); any.extend(both(near));
        Some((if fits(&name) { 1 } else if fits(&more) { 2 } else if fits(&any) { 3 } else { return None }, i))
    }).collect();
    all.sort();
    all.into_iter().map(|a| a.1).collect()
}
/// The page of the overview a page belongs to.
fn parent_of(page: usize) -> usize { match page { LOCATION | METHOD | COUNTRY => 3, SOUND => 4, LANGUAGE => 5, n => n } }

impl Ui {
    /// Opens the page of a setting that was found.
    pub fn open_found(&mut self, i: usize) {
        let Some(&(name, page, near, _)) = INDEX.get(i) else { return };
        self.find.clear(); self.search(false);
        self.go_page(page); self.scroll[1] = 0.0; self.left_at = [0.0; 12];
        self.mark = Some((name, near, false));
        self.from(Key::Found, 0.0, 2200.0);
    }
    fn results(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let all = found(&self.find);
        if all.is_empty() {
            self.card(pen, r(EDGE, *y, CARD, 84.0), 0.0);
            pen.text(tr("Nothing found"), r(PAD, *y + 20.0, IN, 22.0), semi(14.0), letter(), Al::Mid);
            pen.text(tr("Try another word, like sound or city"), r(PAD, *y + 42.0, IN, 20.0), f(13.0), self.soft(), Al::Mid);
            *y += 84.0 + GAP;
            return;
        }
        let h = 12.0 + 52.0 * all.len() as f32;
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        for (k, i) in all.into_iter().enumerate() {
            let (name, page, near, _) = INDEX[i];
            let (a, act) = (r(EDGE + 6.0, *y + 6.0 + 52.0 * k as f32, CARD - 12.0, 52.0), Act::Found(i));
            if view.h > 0.0 && (a.y > view.y + view.h || a.y + a.h < view.y) { continue; }
            let warm = self.warm(&act).min(1.0);
            pen.fill(a, self.round(8.0), shade(0x17).seen(warm));
            let home = parent_of(page);
            pen.icon(SECTIONS.iter().find(|s| s.3 == home).map_or(icons::SETTINGS, |s| s.2), PAD - 1.0, a.y + 17.0, 18.0, self.tone());
            pen.text(tr(name), r(NEXT, a.y + 7.0, IN, 20.0), semi(14.0), letter(), Al::Left);
            let mut place = if ar() { format!("في {}", tr(page_name(home))) } else { lang::say("in {}", &[tr(page_name(home))]) };
            let inner = if page == SOUND { "Sound" } else { near };
            if !inner.is_empty() { place += &format!("{}{}", lang::comma(), tr(inner)); }
            pen.text(&place, r(NEXT, a.y + 26.0, IN, 19.0), f(13.0), self.soft(), Al::Left);
            self.arrow(pen, &a, warm);
            self.hits.push(Hit { at: a.both(view), act, tip: "" });
        }
        *y += h + GAP;
    }
}

impl Ui {
    /// How high the title is, with the search field that stays in its place.
    pub(super) fn head(&self) -> f32 { if matches!(self.sub, 0 | LOCATION | COUNTRY) { HEAD + 40.0 + GAP } else { HEAD } }
    /// The page one comes back to.
    pub fn parent(&self) -> usize { match self.sub { COUNTRY => LOCATION, LOCATION | METHOD => 3, SOUND => 4, LANGUAGE => 5, _ => 0 } }

    pub(super) fn settings(&mut self, pen: &Pen) {
        let soft = self.soft();
        let (act, tip) = (self.way_back(), if self.sub == 0 { "Back to the panel" } else { "Back" });
        self.button(pen, r(EDGE + 2.0, EDGE + 4.0, 34.0, 34.0), icons::CHEVRON_LEFT, 19.0, soft, act, tip);
        let title = match self.sub { 0 => "Settings", LOCATION if self.hello.is_some() => "Where do you live?", LOCATION => "Location", COUNTRY => "Country", METHOD => "Prayer method", LANGUAGE => "Language", SOUND => "Sound", n => page_name(n) };
        pen.text(tr(title), r(EDGE + 42.0, EDGE + 4.0, IN, 32.0), light(22.0), letter(), Al::Left);
        let all = r(0.0, 0.0, WIDTH, self.height);
        if matches!(self.sub, 1..=5 | CALENDAR) {
            if self.sure {
                let v = pen.veil(r(150.0, EDGE, WIDTH, 44.0), self.eased(Key::Sure));
                let (right, y) = (WIDTH - EDGE, EDGE + 6.0);
                self.chip(pen, r(right - 57.0, y, 57.0, 30.0), &all, "Reset", true, true, Act::Reset);
                self.chip(pen, r(right - 104.0, y, 42.0, 30.0), &all, "No", false, true, Act::Never);
                pen.text(tr("Reset page?"), r(0.0, y, right - 112.0, 30.0), f(13.0), soft, Al::Right);
                pen.unveil(v);
            } else { self.button(pen, r(WIDTH - EDGE - 35.0, EDGE + 4.0, 34.0, 34.0), icons::RESET, 17.0, soft, Act::AskReset, "Reset this page"); }
        }
        if matches!(self.sub, 0 | LOCATION | COUNTRY) { self.seek_box(pen, r(EDGE, HEAD, CARD, 40.0), match self.sub { 0 => "Search settings", COUNTRY => "Search a country", _ => "Search any city in the world" }); }
        let head = self.head();
        let view = r(0.0, head - 1.0, WIDTH, (self.height - BAR - head + 2.0).max(0.0));
        pen.clip(view);
        let top = head - self.scroll[1];
        self.mark_at = [None; 2];
        let end = self.section(pen, top, &view);
        // the setting that was found wears a thin line for a moment
        if let (Some(_), Some(a)) = (self.mark, self.mark_at[0].or(self.mark_at[1])) {
            let t = self.val(Key::Found);
            let seen = if self.motion { (t * 9.0).min((1.0 - t) * 3.0).clamp(0.0, 1.0) } else { 1.0 };
            if seen > 0.0 { pen.line(a, self.round(12.0), self.tone().alpha(0.9 * seen), 1.5); }
        }
        self.bar_of(pen, 1, end - GAP - top + 2.0, view, WIDTH - 7.0);
        pen.unclip();
        let more = [(head - 1.0, self.scroll[1] / 12.0), (self.height - BAR, (end - GAP - view.y - view.h) / 12.0)];
        for (y, k) in more { if k > 0.0 { pen.fill(r(EDGE, y, CARD, 1.0), 0.0, shade(0xFF).alpha(0.14 * k.min(1.0))); } }
    }

    /// Draws one page of the settings from a height on, and tells where it ends. Without a view it is only measured.
    pub(super) fn section(&mut self, pen: &Pen, mut y: f32, view: &R) -> f32 {
        let y = &mut y;
        match self.sub {
            1 => {
                self.looks(pen, y, view);
                let (styled, first) = (self.styled(), self.cards.last().copied());
                if !styled { self.themes(pen, y, view); }
                self.colours(pen, y, view);
                let clock = [("Picture behind the clock", if styled { "The picture of this style" } else { "A sky that changes with the hour" }, if styled { "look pic" } else { "sky" }, "top"), ("Round clock", "A clock with hands", "face", "show clock")];
                let n = clock.iter().filter(|c| self.is_on(c.3)).count();
                if n > 0 { self.card(pen, r(EDGE, *y, CARD, 12.0 + 48.0 * n as f32), 0.0); *y += 6.0; }
                for (name, more, key, needs) in clock { if self.is_on(needs) { self.explained(pen, y, view, name, more, key, Act::Flip(key)); } else if let Some(a) = first { self.spot(name, a); } }
                if n > 0 { *y += 6.0 + GAP; }
                // what only the glass has is found at the styles, where one can choose it
                if let (true, Some(a)) = (styled, first) { for s in ["Theme", "Panel style", "Glass", "Transparency"] { self.spot(s, a); } if self.pale() { for s in ["Background picture", "Darkness", "Blur"] { self.spot(s, a); } } }
                if styled && !self.pale() { self.pictures(pen, y, view); }
                if !styled {
                self.row(pen, y, view, "Panel style", "style", &[("Glass", "Glass"), ("Flat", "Flat")]);
                // what only glass has is found here when there is none
                if let Some(a) = self.cards.last().copied() { if self.flat() || self.pic() { for s in ["Glass", "Transparency"] { self.spot(s, a); } } }
                if !self.flat() && !self.pic() { self.glass(pen, y, view); }
                self.pictures(pen, y, view);
                }
                self.row(pen, y, view, "Corners", "corners", &[("Round", "Round"), ("Square", "Square")]);
                self.card(pen, r(EDGE, *y, CARD, 60.0), 0.0);
                *y += 6.0;
                self.explained(pen, y, view, "Reduced motion", "No sliding or moving, only soft fades", "reduced motion", Act::Flip("reduced motion"));
                *y += 6.0 + GAP;
            }
            2 => {
                self.row(pen, y, view, "Size", "size", &[("Small", "Small"), ("Normal", "Normal"), ("Large", "Large")]);
                // left stays on the left, also when the page is turned around
                let mut sides = [("Left", "Left"), ("Right", "Right")];
                if rtl() { sides.reverse(); }
                self.row(pen, y, view, "Side of the screen", "side", &sides);
                self.row(pen, y, view, "Panel height", "height", &[("Full", "Full height"), ("Fit", "Fit to content")]);
                self.sections(pen, y, view);
                if self.is_on("top") { self.row(pen, y, view, "Clock and weather", "top", &[("Both", "Both"), ("Clock", "Clock"), ("Weather", "Weather")]); }
                if self.p.on("show weather") {
                    self.row(pen, y, view, "Temperature", "units", &[("Celsius", "°C"), ("Fahrenheit", "°F")]);
                    self.alone(pen, y, view, "Weather details", "Click the weather to see more", "weather more");
                }
            }
            3 => {
                let city = self.city();
                self.link(pen, y, view, "Location", city.title(), LOCATION);
                // in Morocco there is only one way
                if city.land != "MA" {
                    let how = if self.p.get("method") == "Automatic" { "Automatic" } else { self.method().name };
                    self.link(pen, y, view, "Prayer method", tr(how), METHOD);
                    self.row(pen, y, view, "Asr time", "asr", &[("Standard", "Standard"), ("Hanafi", "Hanafi")]);
                }
                self.row(pen, y, view, "Prayer names", "names", &[("Arabic", "Arabic"), ("English", "English")]);
                self.adjust(pen, y, view);
                self.jumuah(pen, y, view);
            }
            4 => {
                self.message_now(pen, y, view);
                self.reminder(pen, y, view);
                let sound = self.sound_name();
                self.link(pen, y, view, "Sound", &sound, SOUND);
                self.row(pen, y, view, "Where it appears", "remind where", &[("Top", "Top"), ("Bottom", "Bottom")]);
                self.row(pen, y, view, "Task message", "task message", &[("Full", "Full"), ("Small", "Small")]);
            }
            5 => {
                self.link(pen, y, view, "Language", lang::own(), LANGUAGE);
                let h = if self.autostart { 98.0 } else { 60.0 };
                self.card(pen, r(EDGE, *y, CARD, h), 0.0);
                let end = *y + h + GAP;
                *y += 6.0;
                self.explained(pen, y, view, "Start with Windows", "The panel is ready when you turn on the PC", "auto", Act::AutoStart);
                if self.autostart { *y += 1.0; self.switch(pen, y, view, "Show it right away", "start show", Act::Flip("start show")); }
                *y = end;
                self.shortcut(pen, y, view);
                self.row(pen, y, view, "Clock", "clock", &[("24 hours", "24 hours"), ("12 hours", "12 hours")]);
                // the Microsoft Store brings the new versions of its own apps
                let store = crate::home::store().is_some();
                if !store { self.card(pen, r(EDGE, *y, CARD, 60.0), 0.0);
                *y += 6.0;
                self.explained(pen, y, view, "Updates", "Tell me when there is a new version", "updates", Act::Flip("updates")); }
                pen.text(&format!("{} {}", tr("Version"), crate::update::VERSION), r(PAD, *y + 6.0 + GAP, IN, 20.0), f(13.0), self.soft(), Al::Mid);
                *y += 34.0 + GAP;
            }
            CALENDAR => {
                self.row(pen, y, view, "Calendar type", "calendar", &[("Gregorian", "Gregorian"), ("Hijri", "Hijri")]);
                self.card(pen, r(EDGE, *y, CARD, 60.0), 0.0);
                let end = *y + 60.0 + GAP;
                *y += 6.0;
                self.explained(pen, y, view, "Show both dates", "The other date stands below, a little smaller", "both dates", Act::Flip("both dates"));
                *y = end;
                self.row(pen, y, view, "Hijri date", "hijri", &[("One day earlier", "1 day less"), ("Normal", "Normal"), ("One day later", "1 day more")]);
                self.row(pen, y, view, "Week starts on", "week", &[("Monday", "Monday"), ("Sunday", "Sunday")]);
                self.marks_card(pen, y, view);
            }
            LOCATION => self.cities(pen, y, view),
            COUNTRY => self.lands(pen, y, view),
            LANGUAGE => self.languages(pen, y, view),
            METHOD => self.methods(pen, y, view),
            SOUND => self.sounds(pen, y, view),
            _ if !self.find.trim().is_empty() => self.results(pen, y, view),
            _ => {
                self.news(pen, y, view);
                for (name, more, icon, page) in SECTIONS {
                    let (act, a) = (Act::Page(page), r(EDGE, *y, CARD, 60.0));
                    let warm = self.warm(&act);
                    self.card(pen, a, warm * 1.5);
                    let b = r(a.x + 12.0, a.y + 11.0, 38.0, 38.0);
                    pen.fill(b, self.round(10.0), shade(0x12));
                    pen.icon(icon, b.x + 9.0, b.y + 9.0, 20.0, self.tone());
                    pen.text(tr(name), r(b.x + 50.0, a.y + 9.5, IN, 21.0), semi(15.0), letter(), Al::Left);
                    pen.text(tr(more), r(b.x + 50.0, a.y + 30.0, IN, 20.0), f(13.0), self.soft(), Al::Left);
                    self.arrow(pen, &a, warm);
                    self.hits.push(Hit { at: a.both(view), act, tip: "" });
                    *y += 60.0 + GAP;
                }
                let w = pen.width(tr("Reset all settings"), f(14.0)) + 50.0;
                let a = r((WIDTH - w) / 2.0, *y + 5.0, w, 34.0);
                let warm = self.warm(&Act::AskAll).min(1.0);
                let c = self.soft().mix(letter(), warm);
                pen.fill(a, self.round(10.0), shade(0x17).seen(warm));
                pen.icon(icons::RESET, a.x + 13.0, a.y + 9.0, 16.0, c);
                pen.text(tr("Reset all settings"), r(a.x + 37.0, a.y, w, 34.0), f(14.0), c, Al::Left);
                self.hits.push(Hit { at: a.both(view), act: Act::AskAll, tip: "" });
                *y += 44.0 + GAP;
            }
        }
        *y
    }

    /// The new version, above everything else, while there is one.
    fn news(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let Some(new) = self.update.as_ref().map(|n| n.version.clone()) else { return };
        let (a, act) = (r(EDGE, *y, CARD, 60.0), Act::Update);
        let warm = if self.updating == 1 { 0.0 } else { self.warm(&act) };
        self.card(pen, a, warm * 1.5);
        pen.line(a, self.round(14.0), self.accent().alpha(0.7), 1.5);
        let b = r(a.x + 12.0, a.y + 11.0, 38.0, 38.0);
        pen.fill(b, self.round(10.0), shade(0x12));
        pen.icon(icons::DOWNLOAD, b.x + 9.0, b.y + 9.0, 20.0, self.tone());
        pen.text(&format!("{} {new}", tr("New version")), r(b.x + 50.0, a.y + 9.5, IN, 21.0), semi(15.0), letter(), Al::Left);
        pen.text(tr(match self.updating { 1 => "Updating, please wait", 2 => "It did not work. Click to try again", _ => "Click to update now" }), r(b.x + 50.0, a.y + 30.0, IN, 20.0), f(13.0), self.soft(), Al::Left);
        if self.updating != 1 { self.arrow(pen, &a, warm); self.hits.push(Hit { at: a.both(view), act, tip: "" }); }
        *y += 60.0 + GAP;
    }

    fn arrow(&self, pen: &Pen, a: &R, warm: f32) { let warm = warm.min(1.0); pen.icon(icons::CHEVRON_RIGHT, a.x + a.w - 31.0 + if self.calm() { 0.0 } else { 2.0 * warm }, a.y + (a.h - 17.0) / 2.0, 17.0, self.soft().mix(letter(), warm)); }
    /// Remembers where a setting stands, when it is the one that was found.
    fn spot(&mut self, s: &str, a: R) { if let Some((name, near, _)) = self.mark { if s == name { self.mark_at[0] = Some(a); } else if s == near { self.mark_at[1] = Some(a); } } }
    /// The small sign before a setting. The text next to it begins at `NEXT`.
    fn sign_of(&self, pen: &Pen, mid: f32, s: &str) { if let Some(i) = SIGNS.iter().find(|i| i.0 == s) { pen.icon(i.1, PAD - 1.0, mid - 9.0, 18.0, self.soft()); } }
    /// The title of a section, with its sign.
    fn name(&mut self, pen: &Pen, y: f32, s: &str) {
        if let Some(a) = self.cards.last().copied() { self.spot(s, a); }
        self.sign_of(pen, y + 14.5, s);
        pen.text(tr(s), r(NEXT, y, IN, 28.0), semi(14.0), letter(), Al::Left);
    }
    /// A name with a quiet line below it.
    fn name_more(&mut self, pen: &Pen, y: f32, s: &str, more: &str) { self.name(pen, y + 9.0, s); pen.text(tr(more), r(NEXT, y + 32.0, IN, 18.0), f(13.0), self.soft(), Al::Left); }

    /// The question before everything is put back, in the middle of the darkened panel.
    pub(super) fn draw_dialog(&mut self, pen: &Pen) {
        let k = self.eased(Key::Dialog);
        if k <= 0.0 { return; }
        let all = r(0.0, 0.0, WIDTH, self.height);
        let a = r((WIDTH - 300.0) / 2.0, (self.height - 186.0) / 2.0, 300.0, 186.0);
        if self.dialog { self.hits.clear(); self.hits.push(Hit { at: all, act: Act::Never, tip: "" }); self.hits.push(Hit { at: a, act: Act::Slip, tip: "" }); }
        pen.fill(all, self.round(18.0), C(0xFF000000).alpha(if self.pale() { 0.3 } else { 0.55 } * k));
        let v = pen.veil(a.grow(14.0), k);
        for d in 1..=12 { let d = d as f32; let t = 1.0 - d / 13.0; pen.line(a.grow(d), self.round(14.0 + d), C(0xFF000000).alpha(0.2 * t * t), 1.0); }
        pen.fill(a, self.round(14.0), self.over_back());
        self.edged(pen, a, self.round(14.0), 0.03, 0.40);
        let (title, yes) = ("Reset all settings?", ("Reset", Act::ResetAll));
        let body = tr("Colours, layout, reminders and everything else go back to how they were at first. Your tasks and notes stay.").to_string();
        pen.text(tr(title), r(a.x + 20.0, a.y + 20.0, 260.0, 26.0), semi(16.0), letter(), Al::Left);
        if let Some(l) = pen.layout(&body, 262.0, f(13.5), true) { pen.put(&l, a.x + 20.0, a.y + 52.0, self.soft()); }
        for (i, (s, act)) in [("Cancel", Act::Never), yes].into_iter().enumerate() {
            let b = r(a.x + 20.0 + 134.0 * i as f32, a.y + a.h - 56.0, 126.0, 36.0);
            // while it goes away it can not be clicked any more
            if self.dialog { self.chip(pen, b, &all, s, i == 1, true, act); } else { pen.fill(b, self.round(8.0), if i == 1 { self.accent() } else { shade(0x1A) }); pen.text(tr(s), b, f(14.0), if i == 1 { DARK } else { letter() }, Al::Mid); }
        }
        pen.unveil(v);
    }

    /// A small round tick on the corner of the chosen picture.
    pub(super) fn chosen_mark(&self, pen: &Pen, a: &R) {
        let b = r(a.x + a.w - 11.0, a.y + a.h - 11.0, 16.0, 16.0);
        pen.fill(b, 8.0, self.accent());
        pen.icon_wide(icons::CHECK, b.x + 3.0, b.y + 3.0, 10.0, DARK, 3.6);
    }

    // ---- appearance

    /// The styles: each one changes the colours, the sections and the picture behind the clock together.
    fn looks(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        const TALL: f32 = 60.0;
        self.card(pen, r(EDGE, *y, CARD, 256.0), 0.0);
        self.name_more(pen, *y, "Style", "Colours, cards and picture together");
        let (w, z, q) = ((IN - 20.0) / 3.0, pen.scale(), self.round(10.0));
        for (i, name) in ["Glass"].into_iter().chain(STYLES.iter().map(|s| s.name)).chain(["Own"]).enumerate() {
            let act = Act::Set("look", name);
            let (on, warm) = (self.choice("look") == name, self.warm(&act).min(1.0));
            let a = r(PAD + (w + 10.0) * (i % 3) as f32, *y + 62.0 + 97.0 * (i / 3) as f32, w, TALL);
            let style = STYLES.iter().find(|s| s.name == name);
            // the page is measured first; nothing has to be drawn for that
            if view.h > 0.0 {
                if name == "Own" { pen.dashed(a, q, self.soft(), 1.2); pen.icon(icons::PLUS, a.x + (w - 20.0) / 2.0, a.y + (TALL - 20.0) / 2.0, 20.0, self.soft().mix(letter(), warm)); }
                else {
                    match style.and_then(|s| self.pack.head(s.heads[2], (w * z).round() as usize, (TALL * z).round() as usize)) {
                        Some(s) => pen.image(a, q, &s, true),
                        None => { pen.fill(a, q, C(0xFF1C212B)); pen.shine(a, q, 0.22, 0.45); }
                    }
                    let (b, card, accent) = (r(a.x + 7.0, a.y + TALL - 23.0, w - 14.0, 17.0), style.map_or(0xFF343B48, |s| s.over), style.map_or(COLOURS[0].1, |s| s.accent));
                    pen.fill(b, self.round(5.0), C(card));
                    pen.fill(r(b.x + 4.0, b.y + 4.0, 9.0, 9.0), self.round(3.0), C(accent));
                    pen.fill(r(b.x + 18.0, b.y + 6.5, 28.0, 4.0), self.round(2.0), C(style.map_or(0xFFF3F5F8, |s| s.ink)).alpha(0.6));
                }
            }
            if on { pen.line(a.grow(3.5), self.round(13.5), self.accent(), 2.0); self.chosen_mark(pen, &a); } else { pen.line(a.grow(3.5), self.round(13.5), shade(0x40).seen(warm), 2.0); }
            let word = if name != "Own" { tr(name) } else if ar() { "شكلك" } else { tr("Your own") };
            pen.text(word, r(a.x - 5.0, a.y + TALL + 6.0, w + 10.0, 20.0), f(13.0), if on { letter() } else { self.soft().mix(letter(), warm) }, Al::Mid);
            self.hits.push(Hit { at: r(a.x - 4.0, a.y - 4.0, w + 8.0, TALL + 30.0).both(view), act, tip: if name == "Own" { "Choose any colour" } else { "" } });
        }
        *y += 256.0 + GAP;
    }

    /// Six small panels to choose from.
    fn themes(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        self.card(pen, r(EDGE, *y, CARD, 221.0), 0.0);
        self.name(pen, *y + 9.0, "Theme");
        let w = (IN - 20.0) / 3.0;
        for (i, (name, colour, back, cards)) in THEMES.iter().enumerate() {
            let act = Act::Set("theme", name);
            let (on, warm) = (self.choice("theme") == *name, self.warm(&act).min(1.0));
            let a = r(PAD + (w + 10.0) * (i % 3) as f32, *y + 42.0 + 88.0 * (i / 3) as f32, w, 55.0);
            let find = |all: &[(&str, u32)], n: &str| C(all.iter().find(|c| c.0 == n).map_or(0, |c| c.1));
            pen.fill(a, self.round(10.0), find(&BACKS, back));
            self.edged(pen, a, self.round(10.0), 0.0, 0.30);
            for (x, w) in [(8.0, w - 43.0), (w - 30.0, 23.0)] {
                let b = r(a.x + x, a.y + 8.0, w, 39.0);
                pen.fill(b, self.round(6.0), find(&CARDS, cards));
                pen.fill(b, self.round(6.0), shade(0x0D));
            }
            for (y, w, k) in [(15.0, 30.0, 0.80), (25.0, 19.0, 0.42)] { pen.fill(r(a.x + 14.0, a.y + y, w, 5.0), self.round(2.5), letter().alpha(k)); }
            pen.fill(r(a.x + w - 25.0, a.y + 21.0, 13.0, 13.0), self.round(4.0), find(&COLOURS, colour));
            if on { pen.line(a.grow(3.5), self.round(13.5), self.accent(), 2.0); self.chosen_mark(pen, &a); } else { pen.line(a.grow(3.5), self.round(13.5), shade(0x40).seen(warm), 2.0); }
            pen.text(tr(name), r(a.x, a.y + 60.0, w, 20.0), f(13.0), if on { letter() } else { self.soft().mix(letter(), warm) }, Al::Mid);
            self.hits.push(Hit { at: r(a.x - 4.0, a.y - 4.0, w + 8.0, 86.0).both(view), act, tip: "" });
        }
        *y += 221.0 + GAP;
    }

    /// Colours of one's own, for the accent, the background and the sections.
    fn colours(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        // the other styles have only a main colour to choose
        let styled = self.styled();
        let (up, (_, key, hue)) = if styled { (43.0, ("", "look colour", "look hue")) } else { (0.0, TABS[self.tab.min(2)]) };
        let (accent, custom) = (self.accent(), self.p.get(key) == "Custom");
        let h = if custom { 165.0 } else { 137.0 } - up;
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        self.name(pen, *y + 11.0, if styled { "Main colour" } else { "Colours" });
        if let (true, Some(a)) = (styled, self.cards.last().copied()) { self.spot("Colours", a); }
        let act = Act::Set(key, "Custom");
        let b = r(PAD + IN + 1.0 - 92.0, *y + 10.0, 92.0, 30.0);
        pen.fill(b, self.round(8.0), if custom { accent } else { shade(0x1A).mix(shade(0x33), self.warm(&act).min(1.0)) });
        pen.rainbow(r(b.x + 10.0, b.y + 8.0, 14.0, 14.0), 7.0);
        if custom { pen.line(r(b.x + 10.0, b.y + 8.0, 14.0, 14.0), 7.0, DARK, 1.0); }
        pen.text(tr("Custom"), r(b.x + 31.0, b.y, 60.0, 30.0), f(14.0), if custom { DARK } else { letter() }, Al::Left);
        self.hits.push(Hit { at: b.both(view), act, tip: "Choose any colour" });
        let names = TABS.map(|t| t.0);
        let tab = self.tab;
        if !styled { self.parted(pen, *y + 49.0, view, &names, |i| i == tab, |i| Act::Tab(i)); }
        // the colours of the sections are thin; here they are shown stronger, so one can tell them apart
        let shown: Vec<(&'static str, C)> = match self.tab {
            _ if styled => TONES.iter().map(|c| (c.0, C(c.1))).collect(),
            0 => COLOURS[..9].iter().map(|c| (c.0, C(c.1))).collect(),
            1 => BACKS.iter().map(|c| (c.0, C(c.1))).collect(),
            _ => CARDS[..8].iter().map(|c| (c.0, match c.0 { "Clear" => C(0xFF2A2B30), "Bright" => C(0xFF5A5C62), "Dark" => C(0xFF000000), _ => C(c.1).alpha(0.62) })).collect(),
        };
        let step = (IN + 4.0 - 32.0) / (shown.len() - 1) as f32;
        for (i, (name, c)) in shown.into_iter().enumerate() {
            let (a, act) = (r(PAD - 2.0 + step * i as f32, *y + 92.0 - up, 32.0, 32.0), Act::Set(key, name));
            pen.fill(a.grow(-3.5), self.round(8.0), c);
            if self.tab > 0 && !styled { pen.line(a.grow(-3.5), self.round(8.0), shade(0x38), 1.0); }
            pen.line(a, self.round(11.0), if self.p.get(key) == name || !custom && styled && c == accent { letter() } else { shade(0x40).seen(self.warm(&act).min(1.0)) }, 2.0);
            self.hits.push(Hit { at: a.both(view), act, tip: clear_word(name) });
        }
        if custom {
            let a = r(PAD, *y + 138.0 - up, IN, 8.0);
            pen.rainbow(a, 4.0);
            self.knob(pen, a, self.hue_of(hue) / 359.0, hue, view);
        }
        *y += h + GAP;
    }

    fn glass(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let on = self.p.on("glass on");
        let h = if on { 142.0 } else { 60.0 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        let top = *y;
        *y += 6.0;
        self.explained(pen, y, view, "Glass", "Your desktop shows through the panel", "glass on", Act::Flip("glass on"));
        if on {
            let kind = self.p.get("glass").to_string();
            self.parted(pen, top + 63.0, view, &CLEAR.map(|c| clear_word(c.0)), |i| CLEAR[i].0 == kind, |i| Act::Set("glass", CLEAR[i].0));
            let (clear, l) = (self.see(), top + 105.0);
            self.spot("Transparency", r(EDGE, l - 6.0, CARD, h - 103.0));
            let n = pen.text(tr("Transparency"), r(PAD, l, IN, 26.0), f(14.0), letter(), Al::Left);
            self.slider(pen, r(PAD + n + 16.0, l + 11.0, IN - n - 16.0 - 46.0, 4.0), clear / MOST_CLEAR, &format!("{clear:.0}%"), "clear", view);
        }
        *y = top + h + GAP;
    }

    /// The picture behind the panel: none, one of the app, or one's own.
    fn pictures(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let now = self.picture().to_string();
        // a style remembers its own choice, so the glass keeps its picture
        let key = if self.styled() { "style picture" } else { "picture" };
        let on = now != "None";
        let own = self.p.get("own picture").to_string();
        // what one can do with a picture of one's own
        let more = if now == "Own" && !own.is_empty() { 44.0 } else { 0.0 };
        // those of the app, one's own, and the plus for another one
        let mine = self.p.pictures();
        let mut all: Vec<(&'static str, String, String)> = PICTURES.iter().map(|p| (*p, String::new(), String::new())).collect();
        all.extend(mine.iter().map(|(part, f)| ("Own", f.clone(), part.clone())));
        let first = all.len() - mine.len();
        all.push(("Add", String::new(), String::new()));
        let (w, tall) = ((IN - 4.0 * 9.0) / 5.0, 66.0);
        let rows = (tall + 35.0) * (all.len().div_ceil(5) - 1) as f32;
        let more = more + rows;
        let h = 41.0 + tall + 38.0 + more + if on { 72.0 } else { 0.0 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        self.name(pen, *y + 9.0, "Background picture");
        // while the page is only measured nothing has to be drawn
        if view.h > 0.0 {
            let (pw, ph) = ((w * pen.scale()).round() as usize, (tall * pen.scale()).round() as usize);
            let mut old = std::mem::take(&mut self.thumbs);
            // only what is new is read
            self.thumbs = all.iter().map(|(p, own, part)| {
                let key = format!("{pw} {p} {own} {part}");
                if let Some(k) = old.iter().position(|t| t.0 == key) { return old.swap_remove(k); }
                let read = || {
                    let px = crate::picture::read_part(&file_of(p, own)?, pw, ph, if *p == "Own" { crop::part(part) } else if TOP.contains(p) { (0.5, 0.0, 1.0) } else { crop::WHOLE }).ok()?;
                    let mut s = Sheet::new(pw as i32, ph as i32).ok()?;
                    s.pixels().copy_from_slice(&px);
                    Some(s)
                };
                (key, read())
            }).collect();
        }
        for (i, (name, f_own, _)) in all.iter().enumerate() {
            let act = match *name { "Own" => Act::Own(i - first), "Add" => Act::Photo, n => Act::Set(key, n) };
            let (chosen, warm) = (now == *name && (*name != "Own" || *f_own == own), self.warm(&act).min(1.0));
            let (a, q) = (r(PAD + (w + 9.0) * (i % 5) as f32, *y + 41.0 + (tall + 35.0) * (i / 5) as f32, w, tall), self.round(10.0));
            let seen = self.thumbs.get_mut(i).and_then(|t| t.1.as_mut()).is_some_and(|s| pen.glass(a, tall, q, s).is_ok());
            if !seen {
                pen.fill(a, q, shade(0x1A));
                let c = self.soft().mix(letter(), warm);
                pen.icon(match *name { "Add" => icons::PLUS, "Own" => icons::IMAGE, _ => icons::X }, a.x + (w - 20.0) / 2.0, a.y + (tall - 20.0) / 2.0, 20.0, c);
            }
            if chosen { pen.line(a.grow(3.5), self.round(13.5), self.accent(), 2.0); self.chosen_mark(pen, &a); } else { pen.line(a.grow(3.5), self.round(13.5), shade(0x40).seen(warm), 2.0); }
            let word = match *name { "None" => tr("None").to_string(), "Own" => file_name(f_own), "Add" => tr("Add").into(), n => NAMES.iter().find(|p| p.0 == n).map_or_else(|| lang::find(&format!("pic {n}")).unwrap_or_else(|| tr(n)), |p| if ar() { p.1 } else { lang::part("@prayers", NAMES.iter().position(|q| q.0 == p.0).unwrap_or(0)).unwrap_or(p.0) }).into() };
            pen.short(&word, r(a.x - 2.0, a.y + tall + 6.0, w + 4.0, 20.0), f(13.0), if chosen { letter() } else { self.soft().mix(letter(), warm) }, Al::Mid);
            self.hits.push(Hit { at: r(a.x - 4.0, a.y - 4.0, w + 8.0, tall + 30.0).both(view), act, tip: if *name == "Add" { "Choose a picture" } else { "" } });
        }
        if more > rows {
            for (i, (s, icon, act)) in [("Move", icons::MOVE, "open"), ("Change", icons::IMAGE, "change"), ("Remove", icons::TRASH, "remove")].into_iter().enumerate() {
                let (a, act) = (r(PAD + (IN + 8.0) / 3.0 * i as f32, *y + 41.0 + tall + 36.0 + rows, (IN - 16.0) / 3.0, 32.0), Act::Part(act));
                pen.fill(a, self.round(8.0), shade(0x1A).mix(shade(0x33), self.warm(&act).min(1.0)));
                let x = a.x + (a.w - pen.width(tr(s), f(14.0)) - 23.0) / 2.0;
                pen.icon(icon, x, a.y + 8.0, 16.0, letter());
                pen.text(tr(s), r(x + 23.0, a.y, a.w, 32.0), f(14.0), letter(), Al::Left);
                self.hits.push(Hit { at: a.both(view), act, tip: "" });
            }
        }
        if on {
            // both sliders begin at the same place
            let long = pen.width(tr("Darkness"), f(14.0)).max(pen.width(tr("Blur"), f(14.0))) + 16.0;
            let (dim, soft) = (self.dim(), self.softness());
            for (i, (name, k, number, key)) in [("Darkness", (dim - DIM.0) / (DIM.1 - DIM.0), format!("{dim:.0}%"), "dim"), ("Blur", soft / SOFTEST, format!("{soft:.0}"), "soft")].into_iter().enumerate() {
                let l = *y + 41.0 + tall + 38.0 + more + 32.0 * i as f32;
                self.spot(name, r(EDGE, l - 4.0, CARD, 34.0));
                pen.text(tr(name), r(PAD, l, IN, 26.0), f(14.0), letter(), Al::Left);
                self.slider(pen, r(PAD + long, l + 11.0, IN - long - 46.0, 4.0), k, &number, key, view);
            }
        }
        *y += h + GAP;
    }

    /// The whole panel shows one's own picture; dragging it chooses the part. Thin lines show where the sections will stand.
    pub(super) fn cropping(&mut self, pen: &Pen) {
        let Some((near, held)) = self.crop.as_ref().map(|c| (c.at.2, c.grab.is_some())) else { return };
        let all = r(0.0, 0.0, WIDTH, self.height);
        self.hits.push(Hit { at: all, act: Act::Part("drag"), tip: "" });
        // a lower panel shows the middle of the picture
        let high = if self.fits() { self.needs().min(self.height) } else { self.height };
        let (mut y, parts) = ((self.height - high) / 2.0 + EDGE, self.parts());
        for id in self.order() {
            let h = parts[id];
            if h <= 0.0 { continue; }
            let two = id == 3 && !self.bare();
            for i in 0..1 + two as usize {
                let a = r(EDGE + (HALF + GAP) * i as f32, y, if two { HALF } else { CARD }, h);
                // seen on a dark picture and on a bright one
                pen.line(a.grow(1.0), self.round(13.0), C(0x38000000), 1.0);
                pen.dashed(a, self.round(12.0), shade(0xB0), 1.0);
            }
            y += h + GAP;
        }
        // while the picture is held, what lies over it goes away
        let k = self.eased(Key::Boxes);
        let (top, low) = (r(EDGE, EDGE, CARD, 80.0), r(EDGE, self.height - EDGE - 100.0, CARD, 100.0));
        for a in [top, low] {
            let v = pen.veil(a, k);
            pen.fill(a, self.round(12.0), self.over_back().alpha(0.94));
            self.edged(pen, a, self.round(12.0), 0.03, 0.34);
            pen.unveil(v);
            if !held { self.hits.push(Hit { at: a, act: Act::Slip, tip: "" }); }
        }
        let v = pen.veil(all, k);
        pen.text(tr("Choose the part you want"), r(PAD, top.y + 9.0, IN, 22.0), semi(15.0), letter(), Al::Left);
        for (i, s) in ["Drag it, and scroll to zoom", "The dashed lines show where your cards will be"].into_iter().enumerate() { pen.text(tr(s), r(PAD, top.y + 32.0 + 19.0 * i as f32, IN, 19.0), f(13.0), C(0xFFDCE0E6), Al::Left); }
        let long = pen.text(tr("Zoom"), r(PAD, low.y + 13.0, IN, 26.0), f(14.0), letter(), Al::Left) + 16.0;
        self.slider(pen, r(PAD + long, low.y + 24.0, IN - long - 50.0, 4.0), (near - 1.0) / (crop::NEAREST - 1.0), &format!("{:.0}%", near * 100.0), "zoom", &all);
        for (i, (s, act)) in [("Reset", "reset"), ("Cancel", "cancel"), ("Done", "done")].into_iter().enumerate() { self.chip(pen, r(PAD + (IN + 8.0) / 3.0 * i as f32, low.y + 53.0, (IN - 16.0) / 3.0, 34.0), &all, s, i == 2, true, Act::Part(act)); }
        pen.unveil(v);
    }
    /// The room the picture fills.
    fn window(&self) -> (f32, f32) { (WIDTH, self.glass_height) }
    /// Another part, but never one with an empty side.
    pub fn crop_to(&mut self, f: impl FnOnce(crop::Part) -> crop::Part) { let to = self.window(); if let Some(c) = &mut self.crop { c.go(f(c.at), to); } }
    /// The mouse takes the picture, moves it and lets it go.
    pub fn crop_take(&mut self) { let m = self.mouse; self.change(&[Key::Boxes], 120.0, |u| if let Some(c) = &mut u.crop { c.grab = Some((m, c.at)); }); }
    pub fn crop_pull(&mut self) {
        let (to, m) = (self.window(), self.mouse);
        // the picture is not turned around in Arabic, the mouse is
        if let Some(c) = &mut self.crop { if let Some((from, _)) = c.grab { c.pull(((m.0 - from.0) * if rtl() { -1.0 } else { 1.0 }, m.1 - from.1), to); } }
    }
    pub fn crop_drop(&mut self) { self.change(&[Key::Boxes], 160.0, |u| if let Some(c) = &mut u.crop { c.grab = None; }); }

    // ---- layout

    /// The sections of the panel in their order. Each can be taken to another place, or hidden.
    fn sections(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        self.card(pen, r(EDGE, *y, CARD, 206.0), 0.0);
        self.name_more(pen, *y, "Sections", "Drag to change the order");
        let top = *y + 55.0;
        if view.h > 0.0 { self.list_top = top; }
        let order = self.order();
        // the one that is carried is drawn last, above the others
        let mut all: Vec<(usize, usize)> = order.into_iter().enumerate().collect();
        all.sort_by_key(|(_, id)| self.carry.is_some_and(|c| c.0 == *id));
        for (k, id) in all {
            let at = self.place_of(id, k, top);
            let (_, key, name) = PARTS[id];
            let carried = self.carry.is_some_and(|c| c.0 == id);
            let (grip, flip) = (Act::Grip(id), Act::Flip(key));
            let warm = self.warm(&grip).max(self.warm(&flip)).min(1.0);
            let a = r(EDGE + 8.0, at, CARD - 16.0, 36.0);
            if carried { pen.fill(a, self.round(9.0), self.over_back()); self.edged(pen, a, self.round(9.0), 0.12, 0.40); } else { pen.fill(a, self.round(8.0), shade(0x17).seen(warm)); }
            pen.icon_wide(icons::GRIP, PAD - 5.0, at + 10.0, 16.0, self.soft().mix(letter(), warm), 2.6);
            if id == 3 { self.both_counts(pen, PAD + 26.0, at + 18.0, 14.0, letter()); } else { pen.text(tr(name), r(PAD + 26.0, at, IN, 36.0), f(14.0), letter(), Al::Left); }
            self.toggle(pen, at + 8.0, key);
            self.hits.push(Hit { at: r(a.x, at, a.w - 60.0, 36.0).both(view), act: grip, tip: "" });
            self.hits.push(Hit { at: r(a.x + a.w - 60.0, at, 60.0, 36.0).both(view), act: flip, tip: "" });
        }
        *y += 206.0 + GAP;
    }
    /// Where a section stands in the list: under the mouse while it is carried, otherwise in its place or on the way there.
    pub(super) fn place_of(&self, id: usize, k: usize, top: f32) -> f32 {
        if let Some((_, grab)) = self.carry.filter(|c| c.0 == id) { return (self.mouse.1 - grab).clamp(top - 6.0, top + 3.0 * 36.0 + 6.0); }
        top + 36.0 * k as f32 + self.slots[id] * (1.0 - self.eased(Key::Slot(id)))
    }
    pub fn grab(&mut self, id: usize) { if let Some(k) = self.order().iter().position(|i| *i == id) { self.carry = Some((id, self.mouse.1 - self.place_of(id, k, self.list_top))); } }
    /// The carried section follows the mouse, and the others make room.
    pub fn carry(&mut self) {
        let Some((id, grab)) = self.carry else { return };
        let (old, top) = (self.order(), self.list_top);
        let Some(at) = old.iter().position(|i| *i == id) else { return };
        let to = ((self.mouse.1 - grab - top) / 36.0).round().clamp(0.0, 3.0) as usize;
        if to == at { return; }
        let was: Vec<(usize, f32)> = old.iter().enumerate().filter(|(_, i)| **i != id).map(|(k, i)| (*i, self.place_of(*i, k, top))).collect();
        let mut new = old.to_vec();
        new.remove(at); new.insert(to, id);
        self.p.set("order", &new.iter().map(|i| PARTS[*i].0).collect::<Vec<_>>().join(" "));
        for (i, y) in was {
            let k = new.iter().position(|n| *n == i).unwrap_or(0);
            self.slots[i] = y - top - 36.0 * k as f32;
            if self.slots[i].abs() > 0.1 { self.from(Key::Slot(i), 0.0, 180.0); }
        }
    }
    pub fn drop_carried(&mut self) {
        let Some((id, _)) = self.carry else { return };
        let k = self.order().iter().position(|i| *i == id).unwrap_or(0);
        self.slots[id] = self.place_of(id, k, self.list_top) - self.list_top - 36.0 * k as f32;
        self.carry = None;
        self.from(Key::Slot(id), 0.0, 160.0);
    }

    // ---- prayer times

    /// Minutes to add to each prayer.
    fn adjust(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        self.card(pen, r(EDGE, *y, CARD, 233.0), 0.0);
        self.name_more(pen, *y, "Adjust the times", "If your mosque is a little earlier or later");
        let (today, plus) = (self.times(now().0), self.p.five("adjust").map(|v| v.parse::<i64>().unwrap_or(0)));
        for k in 0..5 {
            let at = *y + 55.0 + 34.0 * k as f32;
            pen.icon(PRAYER[k], PAD - 1.0, at + 8.0, 18.0, self.soft());
            pen.text(self.name_of(k, now().0), r(NEXT, at, IN, 34.0), f(14.0), letter(), Al::Left);
            let (t, half) = self.clock(today[k]);
            pen.text(format!("{t} {half}").trim_end(), r(PAD, at, 220.0, 34.0), f(14.0), self.soft(), Al::Right);
            let n = plus[k];
            pen.text(&match n { 0 => "0".into(), n if n > 0 => format!("+{n}"), n => format!("−{}", -n) }, r(PAD + 262.0, at, IN - 288.0, 34.0), f(14.0), if n == 0 { self.soft() } else { self.tone() }, Al::Mid);
            for (x, by, icon, end) in [(236.0, -1, icons::MINUS, n <= -30), (IN - 26.0, 1, icons::PLUS, n >= 30)] {
                let (a, act) = (r(PAD + x, at + 4.0, 26.0, 26.0), Act::Shift(k, by));
                let (warm, down) = (self.warm(&act).min(1.0), self.val(Key::Press(act.clone())));
                pen.fill(a.grow(-1.0 * down), self.round(8.0), shade(0x1A).mix(shade(0x33), warm));
                pen.icon(icon, a.x + 7.0, a.y + 7.0, 12.0, if end { self.soft().alpha(0.35) } else { self.soft().mix(letter(), warm) });
                self.hits.push(Hit { at: a.both(view), act, tip: "" });
            }
        }
        *y += 233.0 + GAP;
    }
    /// One switch on a card of its own.
    fn alone(&mut self, pen: &Pen, y: &mut f32, view: &R, name: &'static str, more: &'static str, key: &'static str) {
        self.card(pen, r(EDGE, *y, CARD, 60.0), 0.0);
        let end = *y + 60.0 + GAP;
        *y += 6.0;
        self.explained(pen, y, view, name, more, key, Act::Flip(key));
        *y = end;
    }
    /// The marks in the calendar, and what each of them means.
    fn marks_card(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let on = self.p.on("marks");
        let h = if on { 220.0 } else { 60.0 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        let top = *y;
        *y += 6.0;
        self.explained(pen, y, view, "Calendar marks", "Holidays and white days stand out", "marks", Act::Flip("marks"));
        if on {
            self.wear();
            let day = from_days(now().0).2.to_string();
            for (i, name) in ["Today", "Islamic holiday", "Public holiday", "White days"].into_iter().enumerate() {
                let at = top + 58.0 + 38.0 * i as f32;
                let mid = r(PAD + 30.0, at + 3.0, 36.0, 32.0);
                match i {
                    0 => { pen.fill(mid, self.round(10.0), self.accent()); pen.text(&day, r(mid.x, mid.y - 1.0, mid.w, mid.h), semi(14.0), DARK, Al::Mid); }
                    1 => { let c = star_mark(pen, mid, 0.0); pen.text("1", r(mid.x, mid.y - 1.0, mid.w, mid.h), semi(14.0), c, Al::Mid); }
                    2 => { self.public_mark(pen, mid); pen.text("18", r(mid.x, mid.y - 1.0, mid.w, mid.h), f(14.0), letter(), Al::Mid); }
                    _ => { let a = r(PAD, at + 4.0, 96.0, 30.0); self.white_mark(pen, a, 1.0); for k in 0..3 { pen.text(["13", "14", "15"][k], r(a.x + 4.0 + 29.3 * k as f32, a.y - 1.0, 29.3, a.h), f(14.0), letter(), Al::Mid); } }
                }
                pen.text(tr(name), r(PAD + 112.0, at, IN, 38.0), f(14.0), letter(), Al::Left);
            }
        }
        *y = top + h + GAP;
    }
    /// The Friday prayer in the place of Dhuhr, and one more reminder.
    fn jumuah(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let on = self.p.on("jumuah");
        let h = if on { 122.0 } else { 46.0 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        let top = *y;
        *y += 5.0;
        self.explained(pen, y, view, "Friday prayer", "", "jumuah", Act::Flip("jumuah"));
        if on {
            let at = top + 42.0;
            self.spot("Earlier reminder", r(EDGE + 6.0, at, CARD - 12.0, 72.0));
            pen.text(tr("Earlier reminder"), r(NEXT, at + 2.0, IN, 24.0), f(14.0), letter(), Al::Left);
            const EARLY: [&str; 4] = ["Off", "30 min", "60 min", "90 min"];
            let now = self.p.get("jumuah early").to_string();
            self.parted(pen, at + 32.0, view, &EARLY, |i| EARLY[i] == now, |i| Act::Set("jumuah early", EARLY[i]));
        }
        *y = top + h + GAP;
    }
    /// One minute earlier or later, up to half an hour.
    pub fn shift(&mut self, k: usize, by: i64) { let n = self.p.five("adjust")[k].parse::<i64>().unwrap_or(0) + by; self.p.set_five("adjust", k, &n.clamp(-30, 30).to_string()); }
    pub(super) fn prayer_name(&self, k: usize) -> &'static str { if self.p.get("names") == "Arabic" { NAMES[k].1 } else { lang::part("@prayers", k).unwrap_or(NAMES[k].0) } }

    fn cities(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let (city, asked) = (self.city(), !self.find.trim().is_empty());
        let all = if asked { self.found() } else {
            self.find_me(pen, y, view);
            let land = self.country();
            let mid = *y + 23.0;
            self.link(pen, y, view, "Country", land.title(), COUNTRY);
            if view.h > 0.0 { let w = pen.width(land.title(), f(14.0)).min(IN - 132.0); self.flag(pen, land.land, PAD + IN - 22.0 - w - 33.0, mid); }
            let mut all = land.cities.clone();
            // in Morocco there are many, so they stand in the order of the alphabet; elsewhere the big ones first
            if land.land == "MA" { all = prayer::search(""); }
            // the one that was found by its name is there too
            if city.land == land.land && !all.iter().any(|c| c.key == city.key) { all.insert(0, city); }
            all
        };
        // what the search is doing
        let more = if !asked { "" } else { match self.seeking { Seeking::Busy => "Searching", Seeking::Failed => "No internet, so only the list was searched", _ if all.is_empty() => "No city with this name", _ => "" } };
        // in a search one sees the country too
        let high = if asked { ROW + 16.0 } else { ROW };
        let h = 12.0 + high * all.len() as f32 + if more.is_empty() { 0.0 } else { 38.0 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        let mut at = *y + 6.0;
        for c in all {
            // most of them are out of sight
            if view.h > 0.0 && (at > view.y + view.h || at + high < view.y) { at += high; continue; }
            let (on, act) = (city.key == c.key, Act::Set("city", c.key));
            if !asked { self.line(pen, at, view, PAD, c.title(), on, act, 0.0); } else {
                let a = r(EDGE + 6.0, at, CARD - 12.0, high);
                pen.fill(a, self.round(8.0), if on { shade(0x18) } else { shade(0x17).seen(self.warm(&act).min(1.0)) });
                self.flag(pen, c.land, PAD, at + high / 2.0);
                pen.short(c.title(), r(PAD + 36.0, at + 5.0, IN - 70.0, 21.0), if on { semi(14.0) } else { f(14.0) }, letter(), Al::Left);
                pen.short(&places::whole(c), r(PAD + 36.0, at + 25.0, IN - 70.0, 19.0), f(12.5), self.soft(), Al::Left);
                if on { pen.icon(icons::CHECK, PAD + IN - 18.0, at + high / 2.0 - 8.0, 16.0, self.tone()); }
                self.hits.push(Hit { at: a.both(view), act, tip: "" });
            }
            at += high;
        }
        if !more.is_empty() { pen.text(tr(more), r(PAD, at, IN, 38.0), f(14.0), self.soft(), Al::Mid); }
        *y += h + GAP;
    }
    /// The flag of a country, 24 wide.
    pub(super) fn flag(&self, pen: &Pen, land: &str, x: f32, mid: f32) {
        let Some(c) = places::country(land) else { return };
        let a = r(x, mid - 9.0, 24.0, 18.0);
        self.pack.flag(c.flag, |s| pen.image(a, self.round(3.0), s, false));
        // a white or black flag needs an edge
        pen.line(a, self.round(3.0), shade(0xFF).alpha(0.18), 1.0);
    }
    /// Finding the city one is in. Nothing is asked before one presses it, and nothing is changed before one says yes.
    pub(super) fn find_me(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let (name, more, act) = match self.here {
            Here::Idle => ("Find my city".to_string(), "Uses your location, only when you press", Some(Act::Locate)),
            Here::Busy => (tr("Looking for your city").into(), "This takes a few seconds", None),
            Here::Failed => (tr("Your city was not found").into(), "Press to try again, or search for it", Some(Act::Locate)),
            Here::Found(k, guess) => { let c = places::known(k).unwrap_or(self.city()); (format!("{}{}{}", c.title(), lang::comma(), places::country(c.land).map_or("", |l| l.title())), if guess { "A guess from your internet. Press to use it" } else { "You are here. Press to use it" }, Some(Act::Set("city", c.key))) }
        };
        let name = if self.here == Here::Idle { tr("Find my city").into() } else { name };
        // the location of Windows is better than a guess
        let off = matches!(self.here, Here::Found(_, true));
        let a = r(EDGE, *y, CARD, if off { 104.0 } else { 60.0 });
        self.card(pen, a, 0.0);
        let row = r(EDGE + 5.0, *y + 5.0, CARD - 10.0, 50.0);
        let warm = act.as_ref().map_or(0.0, |x| self.warm(x).min(1.0));
        pen.fill(row, self.round(8.0), shade(0x17).seen(warm));
        let b = r(a.x + 12.0, a.y + 11.0, 38.0, 38.0);
        pen.fill(b, self.round(10.0), shade(0x12));
        pen.icon(icons::MAP_PIN, b.x + 9.0, b.y + 9.0, 20.0, self.tone());
        pen.short(&name, r(b.x + 50.0, a.y + 9.5, IN - 46.0, 21.0), semi(15.0), letter(), Al::Left);
        pen.short(tr(more), r(b.x + 50.0, a.y + 30.0, IN - 46.0, 20.0), f(13.0), self.soft(), Al::Left);
        if let Some(act) = act { self.hits.push(Hit { at: row.both(view), act, tip: "" }); }
        if off {
            let b = r(EDGE + 5.0, *y + 59.0, CARD - 10.0, 40.0);
            let warm = self.warm(&Act::Allow).min(1.0);
            pen.fill(b, self.round(8.0), shade(0x17).seen(warm));
            pen.text(tr("Turn on location in Windows"), r(a.x + 62.0, b.y, IN, b.h), f(14.0), self.tone(), Al::Left);
            self.arrow(pen, &r(a.x, b.y, a.w, b.h), warm);
            self.hits.push(Hit { at: b.both(view), act: Act::Allow, tip: "" });
        }
        *y += a.h + GAP;
    }
    /// All countries; the one that is shown stands first.
    fn lands(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let now = self.country().land;
        let all = places::countries(&self.find, if self.find.trim().is_empty() { now } else { "" });
        let h = if all.is_empty() { 50.0 } else { 12.0 + ROW * all.len() as f32 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        if all.is_empty() { pen.text(tr("No country with this name"), r(PAD, *y, IN, h), f(14.0), self.soft(), Al::Mid); }
        for (i, c) in all.iter().enumerate() {
            let at = *y + 6.0 + ROW * i as f32;
            if view.h > 0.0 && (at > view.y + view.h || at + ROW < view.y) { continue; }
            self.line(pen, at, view, PAD + 36.0, c.title(), c.land == now, Act::Land(c.land), 0.0);
            self.flag(pen, c.land, PAD, at + ROW / 2.0);
        }
        *y += h + GAP;
    }
    /// Every language, each under its own name.
    fn languages(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let h = 12.0 + ROW * lang::LANGS.len() as f32;
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        for (i, l) in lang::LANGS.iter().enumerate() { self.line(pen, *y + 6.0 + ROW * i as f32, view, PAD, l.own, i == lang::now(), Act::Set("language", l.key), 0.0); }
        *y += h + GAP;
    }
    /// How the prayer times are worked out. What the country does is the first choice.
    fn methods(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let own = format!("{} ({})", tr("Automatic"), tr(places::method_of(self.city().land).name));
        let h = 12.0 + ROW * (places::METHODS.len() + 1) as f32;
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        let now = self.p.get("method").to_string();
        for (i, name) in std::iter::once("Automatic").chain(places::METHODS.iter().map(|m| m.name)).enumerate() {
            self.line(pen, *y + 6.0 + ROW * i as f32, view, PAD, if i == 0 { &own } else { tr(name) }, now == name, Act::Set("method", name), 0.0);
        }
        *y += h + GAP;
    }
    /// One line of a list from which one thing is chosen.
    fn line(&mut self, pen: &Pen, y: f32, view: &R, x: f32, s: &str, on: bool, act: Act, end: f32) {
        let a = r(EDGE + 6.0, y, CARD - 12.0, ROW);
        pen.fill(a, self.round(8.0), if on { shade(0x18) } else { shade(0x17).seen(self.warm(&act).min(1.0)) });
        pen.short(s, r(x, y, a.x + a.w - 40.0 - end - x, ROW), if on { semi(14.0) } else { f(14.0) }, letter(), Al::Left);
        if on { pen.icon(icons::CHECK, a.x + a.w - 32.0 - end, y + 12.0, 18.0, self.tone()); }
        self.hits.push(Hit { at: a.both(view), act, tip: "" });
    }

    // ---- reminders

    /// The message before a prayer: how early it comes, whether another one comes when it starts, and for which prayers.
    fn reminder(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        self.card(pen, r(EDGE, *y, CARD, 126.0), 0.0);
        self.name(pen, *y + 9.0, "Remind me before");
        const WHEN: [&str; 5] = ["Off", "5 min", "10 min", "15 min", "30 min"];
        let now = self.p.get("remind").to_string();
        self.parted(pen, *y + 42.0, view, &WHEN, |i| WHEN[i] == now, |i| Act::Set("remind", WHEN[i]));
        let end = *y + 126.0 + GAP;
        *y += 83.0;
        self.switch(pen, y, view, "Tell me when it starts", "remind start", Act::Flip("remind start"));
        *y = end;
        self.card(pen, r(EDGE, *y, CARD, 107.0), 0.0);
        self.name(pen, *y + 9.0, "For these prayers");
        let (w, on) = ((IN + 2.0 - 24.0) / 5.0, self.p.five("remind for").map(|v| v == "yes"));
        for (k, on) in on.into_iter().enumerate() {
            let (a, act) = (r(PAD - 1.0 + (w + 6.0) * k as f32, *y + 41.0, w, 53.0), Act::For(k));
            let (warm, c) = (self.warm(&act).min(1.0), if on { DARK } else { self.soft() });
            pen.fill(a, self.round(10.0), if on { self.accent().mix(letter(), 0.12 * warm) } else { shade(0x1A).mix(shade(0x33), warm) });
            pen.icon(PRAYER[k], a.x + (w - 18.0) / 2.0, a.y + 8.0, 18.0, c);
            pen.text(self.prayer_name(k), r(a.x, a.y + 28.0, w, 20.0), f(13.0), if on { DARK } else { letter() }, Al::Mid);
            self.hits.push(Hit { at: a.both(view), act, tip: "" });
        }
        *y += 107.0 + GAP;
    }
    /// The prayer the message is shown for: the next one with a reminder, its minute, and how many minutes before it the message comes.
    pub fn sample_of(&self) -> (usize, i64, i64, i64) {
        let ((day, sec), wish) = (now(), self.wish());
        let (today, after) = (self.times(day), self.times(day + 1));
        let (k, min, day) = match (0..5).find(|k| wish.who[*k] && today[*k] * 60 > sec) { Some(k) => (k, today[k], day), None => { let k = (0..5).find(|k| wish.who[*k]).unwrap_or(0); (k, after[k], day + 1) } };
        (k, min, wish.early, day)
    }
    /// The real message, small, as it looks with the choices on this page.
    fn message_now(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let h = (IN * remind::H / remind::W).round();
        self.card(pen, r(EDGE, *y, CARD, 56.0 + h + 14.0), 0.0);
        self.name_more(pen, *y, "Your message", "Changes with the choices below");
        let w = pen.width(tr("Try it"), f(14.0)) + 28.0;
        self.chip(pen, r(PAD + IN - w, *y + 14.0, w, 32.0), view, "Try it", false, true, Act::Try);
        // the page is measured first; nothing has to be drawn for that
        if view.h > 0.0 {
            let ((k, min, early, day), z) = (self.sample_of(), pen.scale() * IN / remind::W);
            let look = self.face(k, day, min, z);
            let say = remind::words(early * 60, 0);
            let key = format!("{} {k} {:?} {} {}{} {} {say} {z}", lang::now(), look.scene, look.name, look.time, look.half, look.square);
            if self.sample.as_ref().is_none_or(|s| s.0 != key) { self.sample = Some((key, remind::preview(&look, k, early == 0, &say))); }
            let (a, q) = (r(PAD, *y + 56.0, IN, h), self.round(18.0 * IN / remind::W));
            if let Some(s) = self.sample.as_mut().and_then(|s| s.1.as_mut()) { let _ = pen.glass(a, h, q, s); }
        }
        *y += 56.0 + h + 14.0 + GAP;
    }
    /// The keys that show or hide the panel: anyone can choose their own, or do without.
    fn shortcut(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let on = self.p.on("key on");
        let h = if on { 108.0 } else { 60.0 };
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        let end = *y + h + GAP;
        *y += 6.0;
        self.explained(pen, y, view, "Key to show or hide", "Open or close the panel from the keyboard", "key on", Act::Flip("key on"));
        if on {
            let s = if self.hearing { "Cancel" } else { "Change" };
            let w = pen.width(tr(s), f(14.0)) + 26.0;
            let a = r(NEXT, *y + 4.0, PAD + IN - NEXT - w - 8.0, 36.0);
            let warm = self.warm(&Act::Hear).min(1.0);
            pen.fill(a, self.round(8.0), shade(0x1A).mix(shade(0x33), warm * 0.5));
            if self.hearing { pen.line(a, self.round(8.0), self.tone(), 1.5); }
            let key = self.p.get("key").to_string();
            let (word, c) = if self.hearing { (tr("Press your keys"), self.soft()) } else { (key.as_str(), letter()) };
            pen.text(word, a, if self.hearing { f(14.0) } else { semi(14.0) }, c, Al::Mid);
            self.hits.push(Hit { at: a.both(view), act: Act::Hear, tip: "" });
            self.chip(pen, r(PAD + IN - w, *y + 4.0, w, 36.0), view, s, false, true, Act::Hear);
        }
        *y = end;
    }
    /// How a message looks with these settings.
    pub fn face(&self, k: usize, day: i64, min: i64, z: f32) -> Look {
        let (time, half) = self.clock(min);
        Look { name: self.name_of(k, day).into(), time, half, z, square: self.p.get("corners") == "Square", motion: false, slide: !self.calm(), left: self.p.get("side") == "Left",
            stay: remind::as_windows(),
            scene: match self.p.get("look") { "Glass" => Some(5), "Forest" | "Emerald" => Some(6), _ => None }, task: None }
    }
    /// What the settings ask of the reminder: minutes before a prayer (0 for none), the start, and which prayers.
    pub fn wish(&self) -> remind::Wish { remind::Wish { early: self.p.get("remind").trim_end_matches(" min").parse().unwrap_or(0), start: self.p.on("remind start"), who: self.p.five("remind for").map(|v| v == "yes"), friday: if self.p.on("jumuah") { self.p.get("jumuah early").trim_end_matches(" min").parse().unwrap_or(0) } else { 0 } } }

    /// The names of the chosen sounds, for a file its name. Each only once.
    fn sound_name(&self) -> String {
        let mut all: Vec<String> = vec![];
        for k in ["sound", "start sound", "task sound"] { let s = self.p.get(k); let s = if sound::own(s) { file_name(s) } else { tr(s).to_string() }; if !all.contains(&s) { all.push(s); } }
        all.join(lang::comma())
    }
    /// The setting that the list of sounds is showing: the sound before a prayer, the one when it starts, or the one of a task.
    pub fn sound_key(&self) -> &'static str { match self.p.get("sound for") { "Start" => "start sound", "Task" => "task sound", _ => "sound" } }
    pub fn volume(&self) -> f32 { self.p.get("volume").parse::<f32>().unwrap_or(70.0).clamp(0.0, 100.0) / 100.0 }

    fn sounds(&mut self, pen: &Pen, y: &mut f32, view: &R) {
        let volume = self.volume();
        self.card(pen, r(EDGE, *y, CARD, 52.0), 0.0);
        self.spot("Volume", r(EDGE, *y, CARD, 52.0));
        pen.icon(icons::VOLUME, PAD - 1.0, *y + 17.0, 18.0, self.soft());
        self.slider(pen, r(NEXT + 6.0, *y + 24.0, IN - 33.0 - 56.0, 4.0), volume, &format!("{:.0}%", volume * 100.0), "volume", view);
        *y += 52.0 + GAP;

        const WHEN: [(&str, &str); 3] = [("Before", "Before prayer"), ("Start", "Prayer starts"), ("Task", "Tasks")];
        self.card(pen, r(EDGE, *y, CARD, 46.0), 0.0);
        let when = self.p.get("sound for").to_string();
        self.parted(pen, *y + 6.0, view, &WHEN.map(|w| w.1), |i| WHEN[i].0 == when, |i| Act::Set("sound for", WHEN[i].0));
        *y += 46.0 + GAP;

        let pick = self.sound_key();
        let own = self.p.sounds();
        let mut all: Vec<(&'static str, String)> = [NONE].into_iter().chain(sound::names()).map(|s| (s, tr(s).to_string())).collect();
        // one's own stand first, right after silence
        all.splice(1..1, own.iter().map(|s| ("", file_name(s))));
        let h = 12.0 + ROW * all.len() as f32;
        self.card(pen, r(EDGE, *y, CARD, h), 0.0);
        for (i, (key, name)) in all.into_iter().enumerate() {
            let at = *y + 6.0 + ROW * i as f32;
            let file = own.get(i.wrapping_sub(1)).cloned();
            let id = file.clone().unwrap_or(key.into());
            let on = self.p.get(pick) == id;
            self.line(pen, at, view, PAD + 43.0, &name, on, if file.is_some() { Act::Tune(i - 1) } else { Act::Set(pick, key) }, if file.is_some() { 38.0 } else { 0.0 });
            if key == NONE { continue; }
            let (act, now) = (if file.is_some() { Act::Listen(i - 1) } else { Act::Play(key) }, self.playing == id);
            let (warm, b) = (self.warm(&act).min(1.0), r(EDGE + 10.0, at + 4.0, 42.0, 34.0));
            pen.fill(b, self.round(8.0), shade(0x17).seen(warm));
            pen.solid(if now { icons::STOP } else { icons::PLAY }, b.x + 13.5, b.y + 9.5, 15.0, self.tone().mix(letter(), 0.3 * warm));
            self.hits.push(Hit { at: b.both(view), act, tip: if now { "Stop" } else { "Listen" } });
            if file.is_some() {
                let (act, b) = (Act::Untune(i - 1), r(EDGE + CARD - 46.0, at + 4.0, 34.0, 34.0));
                let warm = self.warm(&act).min(1.0);
                pen.fill(b, self.round(8.0), shade(0x17).seen(warm));
                pen.icon(icons::TRASH, b.x + 9.0, b.y + 9.0, 16.0, self.soft().mix(tinted(RED), warm));
                self.hits.push(Hit { at: b.both(view), act, tip: "Remove" });
            }
        }
        *y += h + GAP;

        let (a, act) = (r(EDGE, *y, CARD, 60.0), Act::File);
        self.spot("Use your own sound", a);
        let warm = self.warm(&act);
        self.card(pen, a, warm);
        pen.icon(icons::PLUS, PAD - 1.0, a.y + 21.0, 18.0, self.soft());
        pen.text(tr(if own.is_empty() { "Use your own sound" } else { "Add another sound" }), r(NEXT, a.y + 11.0, IN, 20.0), semi(14.0), letter(), Al::Left);
        pen.text(tr("An mp3 or wav file, up to 30 seconds"), r(NEXT, a.y + 30.0, IN, 19.0), f(13.0), self.soft(), Al::Left);
        self.arrow(pen, &a, warm);
        self.hits.push(Hit { at: a.both(view), act, tip: "" });
        *y += 60.0 + GAP;
    }

    // ---- the pieces

    /// A setting on one line: its name on the left, the choices (value and words) on the right.
    fn row(&mut self, pen: &Pen, y: &mut f32, view: &R, title: &str, key: &'static str, all: &[(&'static str, &'static str)]) {
        let w: Vec<f32> = all.iter().map(|c| pen.width(tr(c.1), f(14.0)) + 24.0).collect();
        let room = w.iter().sum::<f32>() + 2.0 * (all.len() + 1) as f32;
        let mut x = PAD + IN + 1.0 - room;
        // choices that are too wide stand below the name
        if NEXT + pen.width(tr(title), semi(14.0)) + 10.0 > x {
            self.card(pen, r(EDGE, *y, CARD, 87.0), 0.0);
            self.name(pen, *y + 9.0, title);
            let now = self.choice(key).to_string();
            self.parted(pen, *y + 42.0, view, &all.iter().map(|c| c.1).collect::<Vec<_>>(), |i| all[i].0 == now, |i| Act::Set(key, all[i].0));
            *y += 87.0 + GAP;
            return;
        }
        self.card(pen, r(EDGE, *y, CARD, 46.0), 0.0);
        self.name(pen, *y + 9.0, title);
        pen.fill(r(x, *y + 6.0, room, 34.0), self.round(10.0), shade(0x0F));
        let parts = all.iter().zip(w).map(|((v, s), w)| { x += w + 2.0; (r(x - w, *y + 8.0, w, 30.0), *s, Act::Set(key, v)) }).collect();
        let now = self.choice(key).to_string();
        self.segment(pen, key, view, parts, all.iter().position(|c| c.0 == now));
        *y += 46.0 + GAP;
    }
    /// Choices of the same width over the whole section.
    pub(super) fn parted(&mut self, pen: &Pen, y: f32, view: &R, all: &[&str], on: impl Fn(usize) -> bool, act: impl Fn(usize) -> Act) {
        self.parted_in(pen, r(PAD - 1.0, y, IN + 2.0, 34.0), view, all, on, act);
    }
    pub(super) fn parted_in(&mut self, pen: &Pen, b: R, view: &R, all: &[&str], on: impl Fn(usize) -> bool, act: impl Fn(usize) -> Act) {
        let y = b.y;
        pen.fill(b, self.round(10.0), shade(0x0F));
        let n = all.len() as f32;
        let w = (b.w - 2.0 * (n + 1.0)) / n;
        let key = match act(0) { Act::Set(k, _) => k, Act::Quick(_) => "quick", Act::Plan(_) => "early", _ => "tab" };
        let parts = all.iter().enumerate().map(|(i, s)| (r(b.x + 2.0 + (w + 2.0) * i as f32, y + 2.0, w, 30.0), *s, act(i))).collect();
        self.segment(pen, key, view, parts, (0..all.len()).find(|i| on(*i)));
    }
    /// Choices side by side, with one highlight that slides to the chosen one. The words change colour where it passes.
    fn segment(&mut self, pen: &Pen, key: &'static str, view: &R, parts: Vec<(R, &str, Act)>, on: Option<usize>) {
        for (a, _, act) in &parts { pen.fill(*a, self.round(8.0), shade(0x17).seen(self.warm(act).min(1.0))); }
        let lit = on.map(|i| { let a = parts[i].0; let at = self.slide_to(Move::Pick(key), rtl() as i64, [a.x, a.w]); r(at[0], a.y, at[1], a.h) });
        if let Some(a) = lit { pen.fill(a, self.round(8.0), self.accent()); }
        for (a, s, act) in parts {
            let under = lit.map_or(0.0, |l| ((l.x + l.w).min(a.x + a.w) - l.x.max(a.x)).max(0.0) / a.w);
            pen.text(tr(s), a, f(14.0), letter().mix(DARK, ((under - 0.25) * 2.0).clamp(0.0, 1.0)), Al::Mid);
            self.hits.push(Hit { at: a.both(view), act, tip: "" });
        }
    }
    /// A line that opens another page, with what is chosen there.
    fn link(&mut self, pen: &Pen, y: &mut f32, view: &R, title: &str, value: &str, page: usize) {
        let (act, a) = (Act::Page(page), r(EDGE, *y, CARD, 46.0));
        let warm = self.warm(&act);
        self.card(pen, a, warm);
        self.name(pen, *y + 9.0, title);
        pen.short(value, r(PAD + 110.0, *y, IN - 110.0 - 22.0, 46.0), f(14.0), self.soft().mix(letter(), warm.min(1.0)), Al::Right);
        self.arrow(pen, &a, warm);
        self.hits.push(Hit { at: a.both(view), act, tip: "" });
        *y += 46.0 + GAP;
    }

    pub(super) fn chip(&mut self, pen: &Pen, a: R, view: &R, s: &str, on: bool, sheet: bool, act: Act) {
        let warm = self.warm(&act).min(1.0);
        pen.fill(a, self.round(8.0), if on { self.accent() } else if sheet { shade(0x1A).mix(shade(0x33), warm) } else { shade(0x17).seen(warm) });
        pen.text(tr(s), a, f(14.0), if on { DARK } else { letter() }, Al::Mid);
        self.hits.push(Hit { at: a.both(view), act, tip: "" });
    }

    /// Something to turn on or off.
    fn switch(&mut self, pen: &Pen, y: &mut f32, view: &R, s: &str, key: &'static str, act: Act) {
        let a = r(EDGE + 8.0, *y, CARD - 16.0, 36.0);
        pen.fill(a, self.round(8.0), shade(0x17).seen(self.warm(&act).min(1.0)));
        self.spot(s, a);
        self.sign_of(pen, *y + 18.0, s);
        pen.text(tr(s), r(NEXT, *y, IN, 36.0), f(14.0), letter(), Al::Left);
        self.toggle(pen, *y + 8.0, key);
        self.hits.push(Hit { at: a.both(view), act, tip: "" });
        *y += 36.0;
    }
    pub(super) fn toggle(&mut self, pen: &Pen, y: f32, key: &'static str) {
        let x = self.slide_to(Move::Knob(key), 0, [16.0 * self.is_on(key) as u8 as f32, 0.0])[0];
        let (b, on) = (r(PAD + IN - 36.0, y, 36.0, 20.0), (x / 16.0).clamp(0.0, 1.0));
        pen.fill(b, 10.0, shade(0x2A).mix(self.accent(), on));
        pen.fill(r(b.x + 3.0 + x, b.y + 3.0, 14.0, 14.0), 7.0, if self.pale() { WHITE } else { letter() }.mix(DARK, on));
    }
    /// The same with a line that tells what it does.
    fn explained(&mut self, pen: &Pen, y: &mut f32, view: &R, s: &str, more: &str, key: &'static str, act: Act) {
        let h = if more.is_empty() { 36.0 } else { 48.0 };
        let a = r(EDGE + 6.0, *y, CARD - 12.0, h);
        pen.fill(a, self.round(8.0), shade(0x17).seen(self.warm(&act).min(1.0)));
        self.spot(s, a);
        self.sign_of(pen, *y + if more.is_empty() { 18.5 } else { 16.5 }, s);
        pen.text(tr(s), r(NEXT, *y + if more.is_empty() { 8.0 } else { 6.0 }, IN, 20.0), semi(14.0), letter(), Al::Left);
        pen.text(tr(more), r(NEXT, *y + 25.0, IN, 19.0), f(13.0), self.soft(), Al::Left);
        self.toggle(pen, *y + (h - 20.0) / 2.0, key);
        self.hits.push(Hit { at: a.both(view), act, tip: "" });
        *y += h;
    }
    /// A slider with its number on the right.
    pub(super) fn slider(&mut self, pen: &Pen, a: R, k: f32, number: &str, key: &'static str, view: &R) {
        pen.text(number, r(PAD, a.y - 11.0, IN, 26.0), f(14.0), self.soft(), Al::Right);
        pen.fill(a, 2.0, shade(0x2A));
        pen.fill(r(a.x, a.y, a.w * k, a.h), 2.0, self.accent());
        self.knob(pen, a, k, key, view);
    }
    /// The knob of a slider, and the place where it can be taken.
    fn knob(&mut self, pen: &Pen, a: R, k: f32, key: &'static str, view: &R) {
        let act = Act::Slide(key);
        let d = 8.0 + self.warm(&act).min(1.0);
        let (x, y) = (a.x + a.w * k.clamp(0.0, 1.0), a.y + a.h / 2.0);
        pen.fill(r(x - d, y - d, 2.0 * d, 2.0 * d), d, letter());
        pen.fill(r(x - 4.5, y - 4.5, 9.0, 9.0), 4.5, self.accent());
        self.hits.push(Hit { at: r(a.x - 10.0, y - 14.0, a.w + 20.0, 28.0).both(view), act, tip: "" });
    }
    /// A slider follows the mouse.
    pub fn slide(&mut self, key: &str, x: f32) {
        let Some(a) = self.hits.iter().find(|h| matches!(h.act, Act::Slide(k) if k == key)).map(|h| h.at) else { return };
        let k = ((x - a.x - 10.0) / (a.w - 20.0)).clamp(0.0, 1.0);
        match key {
            "clear" => {
                let v = (k * MOST_CLEAR).round();
                self.p.set("clear", &format!("{v:.0}"));
                self.p.set("glass", CLEAR.iter().find(|c| c.1 == v).map_or("Own", |c| c.0));
            }
            "dim" => self.p.set("dim", &format!("{:.0}", DIM.0 + k * (DIM.1 - DIM.0))),
            "zoom" => self.crop_to(|p| (p.0, p.1, 1.0 + k * (crop::NEAREST - 1.0))),
            "soft" => self.p.set("soft", &format!("{:.0}", k * SOFTEST)),
            "volume" => self.p.set("volume", &format!("{:.0}", k * 100.0)),
            _ => self.p.set(key, &format!("{:.0}", k * 359.0)),
        }
    }
}
