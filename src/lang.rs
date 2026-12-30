//! The languages of the panel. Everything in the program is written in English; the Arabic words for it are here, those of the others in `assets/words`.
//! In Arabic and Urdu the whole panel is mirrored: `gfx::Pen` turns every place around, so the pages themselves are written only once.
use std::{cell::{Cell, OnceCell}, collections::HashMap};

/// The name in the settings, its own name, its letters, its number in Windows, and its words: "English=other" on each line.
pub struct Lang { pub key: &'static str, pub own: &'static str, pub code: &'static str, id: u16, words: &'static str }
macro_rules! words { ($n:literal) => { include_str!(concat!("../assets/words/", $n, ".txt")) } }
const fn l(key: &'static str, own: &'static str, code: &'static str, id: u16, words: &'static str) -> Lang { Lang { key, own, code, id, words } }
pub const LANGS: [Lang; 10] = [l("English", "English", "en", 0x09, ""), l("Arabic", "العربية", "ar", 0x01, ""), l("French", "Français", "fr", 0x0C, words!("fr")), l("Spanish", "Español", "es", 0x0A, words!("es")), l("Turkish", "Türkçe", "tr", 0x1F, words!("tr")),
    l("Indonesian", "Bahasa Indonesia", "id", 0x21, words!("id")), l("Urdu", "اردو", "ur", 0x20, words!("ur")), l("Hindi", "हिन्दी", "hi", 0x39, words!("hi")), l("Russian", "Русский", "ru", 0x19, words!("ru")), l("Chinese", "中文", "zh", 0x04, words!("zh"))];

type Words = OnceCell<HashMap<&'static str, &'static str>>;
thread_local!(static NOW: Cell<usize> = const { Cell::new(0) });
thread_local!(static ALL: [Words; 10] = Default::default());
#[cfg(test)]
thread_local!(pub static MISSING: std::cell::RefCell<std::collections::BTreeSet<String>> = Default::default());

/// Sets the language by its name in the settings.
pub fn set(key: &str) { NOW.set(LANGS.iter().position(|l| l.key == key).unwrap_or(0)); }
/// Which one it is, for telling whether it has changed.
pub fn now() -> usize { NOW.get() }
pub fn own() -> &'static str { LANGS[now()].own }
pub fn code() -> &'static str { LANGS[now()].code }
pub fn ar() -> bool { now() == 1 }
pub fn zh() -> bool { code() == "zh" }
/// Whether the panel goes from right to left.
pub fn rtl() -> bool { matches!(code(), "ar" | "ur") }
/// Whether the words come from a file, so neither English nor Arabic.
pub fn local() -> bool { now() > 1 }
/// The language Windows speaks, when the panel speaks it too.
pub fn of_windows() -> Option<&'static str> {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetUserDefaultUILanguage() -> u16; }
    let id = unsafe { GetUserDefaultUILanguage() } & 0x3FF;
    LANGS.iter().find(|l| l.id == id).map(|l| l.key)
}

fn word(n: usize, s: &str) -> Option<&'static str> {
    ALL.with(|a| a[n].get_or_init(|| if n == 1 { WORDS.iter().copied().collect() } else { LANGS[n].words.lines().filter_map(|l| l.split_once('=')).collect() }).get(s).copied())
}
/// The word in the language of the panel, if there is one.
pub fn find(s: &str) -> Option<&'static str> { word(now(), s) }
pub fn arabic(s: &str) -> Option<&'static str> { word(1, s) }
/// One of several words on a line, such as the months.
pub fn part(s: &str, i: usize) -> Option<&'static str> { find(s)?.split('|').nth(i) }

/// Words of the program in the language of the panel. What has no translation stays as it is.
pub fn t<'a>(s: &'a str) -> &'a str {
    if now() == 0 || s.is_empty() { return s; }
    if let Some(a) = find(s) { return a; }
    #[cfg(test)]
    if s.bytes().any(|b| b.is_ascii_alphabetic()) && !s.contains('+') && s != "English" && !ALL.with(|a| a[now()].get().is_some_and(|w| w.values().any(|v| v.split('|').any(|p| p == s)))) { MISSING.with_borrow_mut(|m| m.insert(s.into())); }
    s
}
/// A sentence with gaps: each {} takes the next of the values.
pub fn say(s: &str, with: &[&str]) -> String {
    let mut out = String::new();
    for (i, p) in t(s).split("{}").enumerate() { if i > 0 { out += with.get(i - 1).unwrap_or(&""); } out += p; }
    out
}

/// A number with its word, as Arabic counts: one, two, 3 to 10, and all others.
fn count(n: i64, w: [&str; 4]) -> String { match n { 1 => w[0].into(), 2 => w[1].into(), n if (3..=10).contains(&(n % 100)) => format!("{n} {}", w[2]), n => format!("{n} {}", w[3]) } }
/// Days as Arabic counts them.
pub fn days(n: i64) -> String { count(n, ["يوم واحد", "يومين", "أيام", "يوما"]) }
pub fn minutes(n: i64) -> String { if ar() { count(n, ["دقيقة واحدة", "دقيقتين", "دقائق", "دقيقة"]) } else if n == 1 { t("1 minute").into() } else { say("{} minutes", &[&n.to_string()]) } }
pub fn hours_ago(n: u64) -> String { if ar() { format!("قبل {}", count(n as i64, ["ساعة", "ساعتين", "ساعات", "ساعة"])) } else { say("{} hours ago", &[&n.to_string()]) } }
/// The comma between two things.
pub fn comma() -> &'static str { if rtl() { "، " } else if zh() { "，" } else { ", " } }
/// From one temperature to another. Among letters from the right the numbers keep their own direction.
pub fn from_to(a: &str, b: &str) -> String {
    let own = |s: &str| if rtl() { format!("\u{202A}{s}\u{202C}") } else { s.into() };
    if ar() { format!("{} إلى {}", own(a), own(b)) } else { say("{} to {}", &[&own(a), &own(b)]) }
}

/// The name of a holiday. The calendar gives it in English; a name that is not known stays English.
pub fn holiday(s: &str) -> &str {
    if now() == 0 { return s; }
    HOLIDAYS.iter().find(|h| h.0.eq_ignore_ascii_case(s)).map_or(s, |h| if ar() { h.1 } else { part("@holidays", h.2).unwrap_or(s) })
}

/// Letters that point from right to left, and whether a text begins with one. The sign U+200F counts too.
pub fn from_right(s: &str) -> bool { s.chars().find_map(|c| match c { '\u{200F}' | '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}' => Some(true), c if c.is_alphabetic() => Some(false), _ => None }).unwrap_or(false) }

const HOLIDAYS: [(&str, &str, usize); 28] = [
    ("New Year's Day", "رأس السنة الميلادية", 0), ("Anniversary of the Independence Manifesto", "ذكرى تقديم وثيقة الاستقلال", 15), ("Amazigh New Year", "رأس السنة الأمازيغية", 14), ("Labour Day/May Day", "عيد الشغل", 1), ("Labour Day", "عيد الشغل", 1),
    ("Feast of the Throne", "عيد العرش", 16), ("Anniversary of the Recovery Oued Ed-Dahab", "ذكرى استرجاع إقليم وادي الذهب", 17), ("Anniversary of the Revolution of the King and the People", "ذكرى ثورة الملك والشعب", 18), ("Youth Day", "عيد الشباب", 19),
    ("Unity Day", "عيد الوحدة", 20), ("Anniversary of the Green March", "ذكرى المسيرة الخضراء", 21), ("Independence Day", "عيد الاستقلال", 2),
    ("Ramadan Start", "بداية رمضان", 3), ("Ramadan Starts", "بداية رمضان", 3), ("Lailat al-Qadr", "ليلة القدر", 4), ("Muharram", "رأس السنة الهجرية", 5), ("Isra and Mi'raj", "الإسراء والمعراج", 6), ("The Prophet's Birthday", "عيد المولد النبوي", 7), ("Eid al-Fitr", "عيد الفطر", 8), ("Eid al-Fitr Holiday", "عطلة عيد الفطر", 9), ("Eid al-Adha", "عيد الأضحى", 10), ("Eid al-Adha Holiday", "عطلة عيد الأضحى", 11),
    ("Hijra New Year", "رأس السنة الهجرية", 5), ("The Prophet Muhammad's Birthday", "عيد المولد النبوي", 7), ("The Prophet Muhammad's Birthday Holiday", "عطلة عيد المولد النبوي", 12), ("Ashura", "عاشوراء", 13), ("Laylat al-Qadr", "ليلة القدر", 4), ("Eid al-Mawlid", "عيد المولد النبوي", 7),
];

const WORDS: &[(&str, &str)] = &[
    // the welcome of the first start
    ("Your tasks and notes could not be copied. Please open Sidenly again.", "تعذر نسخ مهامك وملاحظاتك. افتح Sidenly مرة أخرى من فضلك."), ("Sidenly will be removed.", "سيتم حذف Sidenly."), ("Do you want to keep your tasks, notes and settings on this PC?", "هل تريد الاحتفاظ بمهامك وملاحظاتك وإعداداتك على هذا الحاسوب؟"),
    ("Welcome to Sidenly", "مرحبا بك في Sidenly"), ("Your day and your prayers, one key away", "يومك وصلاتك بضغطة واحدة"), ("Continue", "متابعة"), ("Skip", "تخطي"), ("Start", "ابدأ"), ("For your prayer times and weather", "لأوقات الصلاة والطقس"), ("Choose your look", "اختر الشكل"), ("You can change it later in the settings", "يمكنك تغييره لاحقا من الإعدادات"), ("Remind me before each prayer", "ذكرني قبل كل صلاة"), ("{} opens Sidenly", "لفتح Sidenly: {}"),
    // the panel
    ("Settings", "الإعدادات"), ("Back", "رجوع"), ("Back to the panel", "الرجوع إلى اللوحة"), ("Keep it open", "إبقاء اللوحة مفتوحة"), ("Stays open. Click to let it hide", "تبقى مفتوحة. انقر لتختفي وحدها"), ("Hide (Esc)", "إخفاء (Esc)"),
    ("End focus mode", "إنهاء وضع التركيز"), ("Hide", "إخفاء"), ("Exit focus", "إنهاء التركيز"), ("Next prayer", "الصلاة القادمة"), ("Today", "اليوم"), ("Tomorrow", "غدا"), ("Everything is hidden. Open Settings to choose.", "كل شيء مخفي. افتح الإعدادات للاختيار."),
    
    ("No internet for the weather", "لا يوجد إنترنت للطقس"), ("Getting the weather", "جارٍ جلب الطقس"),
    ("Sunny", "مشمس"), ("Clear", "صافٍ"), ("Partly cloudy", "غائم جزئيا"), ("Cloudy", "غائم"), ("Fog", "ضباب"), ("Snow", "ثلج"), ("Storm", "عاصفة"), ("Rain", "مطر"), ("Drizzle", "رذاذ"), ("Showers", "زخات مطر"),
    ("Back to today", "الرجوع إلى اليوم"), ("Times for tomorrow", "أوقات الغد"), ("Month before", "الشهر السابق"), ("Month after", "الشهر التالي"),
    ("Official Holiday", "عطلة رسمية"), ("Religious Holiday", "مناسبة دينية"),
    ("AM", "ص"), ("PM", "م"),
    ("Emerald", "زمردي"),
    ("Friday prayer", "صلاة الجمعة"), ("Calendar marks", "علامات التقويم"), ("Holidays and white days stand out", "إبراز العطل والأيام البيض"), ("Islamic holiday", "مناسبة دينية"), ("Public holiday", "عطلة رسمية"), ("White days", "الأيام البيض"), ("13, 14 and 15 of the Hijri month", "13 و14 و15 من الشهر الهجري"), ("Earlier reminder", "تذكير أبكر"), ("60 min", "60 د"), ("90 min", "90 د"), ("Updated", "آخر تحديث"),
    ("Temperature", "درجة الحرارة"), ("°C", "°C"), ("°F", "°F"), ("Weather details", "تفاصيل الطقس"), ("Click the weather to see more", "اضغط على الطقس لرؤية المزيد"), ("More about the weather", "المزيد عن الطقس"), ("No messages at all", "بدون أي رسائل"),
    ("Feels like", "المحسوسة"), ("Humidity", "الرطوبة"), ("Wind", "الرياح"), ("Chance of rain", "احتمال المطر"), ("Sunrise", "الشروق"), ("Sunset", "الغروب"), ("Next hours", "الساعات القادمة"), ("Next days", "الأيام القادمة"), ("Now", "الآن"), ("km/h", "كم/س"), ("mph", "ميل/س"),
    ("Every day", "كل يوم"), ("Every week", "كل أسبوع"), 
    // tasks and notes
    ("Tasks", "المهام"), ("Quick Notes", "ملاحظات"), ("Add a note", "إضافة ملاحظة"), ("Task", "مهمة"), ("Note", "ملاحظة"), ("Enter to add, Esc to close", "للإضافة Enter، وللإغلاق Esc"), ("Add a task (Ctrl+T)", "إضافة مهمة (Ctrl+T)"), ("New note", "ملاحظة جديدة"), ("New task", "مهمة جديدة"),
    ("No notes yet", "لا توجد ملاحظات بعد"), ("No tasks yet", "لا توجد مهام بعد"),
    ("Click to open, right-click for more", "انقر للفتح، والزر الأيمن للمزيد"), ("Not done yet", "لم تنجز بعد"), ("Mark as done", "تم الإنجاز"), ("Delete", "حذف"), ("Delete?", "حذف؟"), ("Yes", "نعم"), ("No", "لا"), ("Edit", "تعديل"),
    ("Enter saves, Esc cancels", "Enter للحفظ، Esc للإلغاء"), ("Search your notes", "ابحث في ملاحظاتك"), ("All done", "اكتمل الكل"), ("Add a task", "أضف مهمة"), ("Enter adds it", "Enter للإضافة"), ("Add", "إضافة"),
    ("Nothing left to do", "لم يبق شيء"), ("Completed", "المنجزة"), ("Clear completed", "مسح المنجزة"), ("Click to change it", "انقر للتعديل"), ("No notes found", "لا توجد نتائج"), ("Done saves, Esc cancels", "زر تم للحفظ، Esc للإلغاء"), ("Write a note", "اكتب ملاحظة"), ("Done", "تم"), ("Empty the search", "إفراغ البحث"),
    // the settings
    ("Search settings", "ابحث في الإعدادات"), ("Nothing found", "لا توجد نتائج"), ("Try another word, like sound or city", "جرّب كلمة أخرى مثل صوت أو مدينة"),
    ("Appearance", "المظهر"), ("Themes, colours, glass, motion", "السمات والألوان والزجاج والحركة"), ("Layout", "التخطيط"), ("Size, side, sections", "الحجم والجهة والأقسام"),
    ("Prayer times", "أوقات الصلاة"), ("Location, names, Friday", "الموقع، الأسماء، الجمعة"), ("Calendar", "التقويم"), ("Gregorian or Hijri, start of the week", "ميلادي أو هجري، بداية الأسبوع"),
    ("Reminders", "التذكيرات"), ("When, style, sound", "الوقت والشكل والصوت والوضع الهادئ"), ("General", "عام"), ("Language, shortcut, clock", "اللغة والاختصار والساعة"),
    ("Location", "الموقع"), ("Sound", "الصوت"), ("Reset", "إعادة"), ("Reset page?", "إعادة ضبط الصفحة؟"), ("Reset this page", "إعادة ضبط هذه الصفحة"), ("Reset all settings", "إعادة ضبط كل الإعدادات"), ("Reset all settings?", "إعادة ضبط كل الإعدادات؟"), ("Cancel", "إلغاء"),
    ("Colours, layout, reminders and everything else go back to how they were at first. Your tasks and notes stay.", "تعود الألوان والتخطيط والتذكيرات وكل شيء آخر كما كانت في البداية. تبقى مهامك وملاحظاتك."),
    ("Search any city in the world", "ابحث عن أي مدينة في العالم"), ("Where do you live?", "أين تعيش؟"), ("Country", "البلد"), ("Search a country", "ابحث عن بلد"), ("No country with this name", "لا يوجد بلد بهذا الاسم"), ("Find my city", "حدد مدينتي"), ("Uses your location, only when you press", "يستعمل موقعك فقط عندما تضغط"), ("Looking for your city", "نبحث عن مدينتك"), ("This takes a few seconds", "يستغرق هذا بضع ثوان"),
    ("Your city was not found", "لم نجد مدينتك"), ("Press to try again, or search for it", "اضغط للمحاولة مجددا أو ابحث عنها"), ("A guess from your internet. Press to use it", "تخمين من الإنترنت، اضغط لاختيارها"), ("You are here. Press to use it", "أنت هنا، اضغط لاختيارها"), ("Turn on location in Windows", "تفعيل الموقع في ويندوز"), ("Searching", "جارٍ البحث"), ("No internet, so only the list was searched", "لا يوجد إنترنت، بحثنا في القائمة فقط"), ("No internet", "لا يوجد إنترنت"),
    ("Prayer method", "طريقة حساب المواقيت"), ("Automatic", "تلقائي"), ("Asr time", "وقت العصر"), ("Standard", "الجمهور"), ("Hanafi", "الحنفي"),
    ("Muslim World League", "رابطة العالم الإسلامي"), ("Morocco", "المغرب"), ("Algeria", "الجزائر"), ("Tunisia", "تونس"), ("Egypt", "مصر"), ("Umm al-Qura, Mecca", "أم القرى، مكة"), ("Dubai", "دبي"), ("Kuwait", "الكويت"), ("Qatar", "قطر"), ("Gulf", "الخليج"), ("Jordan", "الأردن"), ("Turkey", "تركيا"), ("Karachi", "كراتشي"), ("Southeast Asia", "جنوب شرق آسيا"), ("France", "فرنسا"), ("North America", "أمريكا الشمالية"), ("No city with this name", "لا توجد مدينة بهذا الاسم"),
    ("Colours, cards and picture together", "الألوان والبطاقات والصورة معا"), ("Night mosque", "مسجد الليل"), ("Main colour", "اللون الأساسي"), ("Picture behind the clock", "صورة خلف الساعة"), ("A sky that changes with the hour", "سماء تتغير مع الوقت"), ("The picture of this style", "صورة هذا الشكل"), ("A clock with hands", "ساعة بعقارب"), ("Style, colours, pictures, motion", "الشكل والألوان والصور والحركة"),
    ("Theme", "السمة"), ("Colours", "الألوان"), ("Custom", "مخصص"), ("Choose any colour", "اختر أي لون"), ("Accent", "اللون"), ("Background", "الخلفية"), ("Cards", "البطاقات"),
    ("Midnight", "ليلي"), ("Graphite", "غرافيت"), ("Ocean", "محيط"), ("Forest", "غابة"), ("Lake", "بحيرة"), ("Dome", "قبة"), ("Hills", "تلال"), ("Aurora", "شفق"), ("Istanbul", "إسطنبول"), ("Blue town", "البلدة الزرقاء"), ("Kasbah", "قصبة"), ("Moonlight", "ضوء القمر"), ("Sea", "بحر"),
    ("Add an emoji", "أضف رمزًا تعبيريًا"), ("More with Win + .", "المزيد عبر Win + ."), ("Task message", "رسالة المهام"), ("Full", "كاملة"), ("Update downloaded", "تم تنزيل التحديث"), ("Plum", "برقوقي"), ("Rose", "وردي داكن"), ("Black", "أسود"), ("Slate", "أردوازي"),
    ("Blue", "أزرق"), ("Gold", "ذهبي"), ("Orange", "برتقالي"), ("Green", "أخضر"), ("Purple", "بنفسجي"), ("Pink", "وردي"), ("Yellow", "أصفر"), ("Red", "أحمر"), ("White", "أبيض"), ("Bright", "فاتح"), ("Dark", "داكن"),
    ("Corners", "الزوايا"), ("Round", "دائرية"), ("Square", "حادة"), ("Reduced motion", "تقليل الحركة"), ("No sliding or moving, only soft fades", "بدون انزلاق أو حركة، تلاشٍ خفيف فقط"), ("Mouse light", "ضوء الفأرة"), ("A soft glow on the glass follows your mouse", "توهج خفيف على الزجاج يتبع الفأرة"),
    ("Panel style", "شكل اللوحة"), ("Flat", "مسطح"), ("Background picture", "صورة الخلفية"), ("None", "بدون"), ("Your own", "صورتك"), ("Move", "تحريك"), ("Change", "تغيير"), ("Remove", "إزالة"), ("Zoom", "التكبير"), ("Choose the part you want", "اختر الجزء الذي تريده"), ("The dashed lines show where your cards will be", "الخطوط المتقطعة تبين أماكن الأقسام"), ("Drag it, and scroll to zoom", "اسحب الصورة، وحرك العجلة للتكبير"), ("Darkness", "التعتيم"), ("Blur", "التمويه"), ("Choose a picture", "اختر صورة"), ("This picture cannot be opened", "لا يمكن فتح هذه الصورة"),
    ("Panel height", "ارتفاع اللوحة"), ("Full height", "كامل"), ("Fit to content", "حسب المحتوى"), ("Saved tasks cannot be read yet", "لا يمكن قراءة المهام المحفوظة بعد"),
    ("Glass", "الزجاج"), ("Your desktop shows through the panel", "يظهر سطح المكتب من خلال اللوحة"), ("Transparency", "الشفافية"), ("Clear glass", "شفاف"), ("Medium", "متوسط"),
    ("Size", "الحجم"), ("Small", "صغير"), ("Normal", "عادي"), ("Large", "كبير"), ("Side of the screen", "جهة الشاشة"), ("Left", "يسار"), ("Right", "يمين"), ("Sections", "الأقسام"), ("Drag to change the order", "اسحب لتغيير الترتيب"),
    ("Clock style", "شكل الساعة"), ("Digits", "أرقام"), ("Round clock", "ساعة دائرية"),
    ("Sky behind the clock", "السماء خلف الساعة"), ("A picture of the sky that changes with the hour: before sunrise, day, sunset and night.", "صورة للسماء تتغير مع الوقت: قبل الشروق، النهار، الغروب والليل."),
    ("Clock and weather", "الساعة والطقس"), ("Calendar and holidays", "التقويم والعطل"), ("and Quick Notes", "والملاحظات"), ("Volume", "مستوى الصوت"), ("Both", "كلاهما"), ("Clock", "الساعة"), ("Weather", "الطقس"),
    ("Focus mode", "وضع التركيز"),
    ("Prayer names", "أسماء الصلوات"), ("Arabic", "العربية"), ("Adjust the times", "ضبط الأوقات"), ("If your mosque is a little earlier or later", "إذا كان مسجدك يسبق أو يتأخر قليلا"),
    ("Calendar type", "نوع التقويم"), ("Gregorian", "ميلادي"), ("Hijri", "هجري"), ("Show both dates", "إظهار التاريخين"), ("The other date stands below, a little smaller", "يظهر التاريخ الآخر تحته بخط أصغر"),
    ("Hijri date", "التاريخ الهجري"), ("1 day less", "أقل بيوم"), ("1 day more", "أكثر بيوم"), ("Week starts on", "بداية الأسبوع"), ("Monday", "الاثنين"), ("Sunday", "الأحد"),
    ("Remind me before", "ذكّرني قبل"), ("Off", "إيقاف"), ("On", "تشغيل"), ("5 min", "5 د"), ("10 min", "10 د"), ("15 min", "15 د"), ("20 min", "20 د"), ("30 min", "30 د"), ("Tell me when it starts", "أخبرني عند دخول الوقت"), ("For these prayers", "لهذه الصلوات"),
    ("Style", "الشكل"), ("Where it appears", "مكان الظهور"), ("Top", "أعلى"), ("Bottom", "أسفل"),
    ("Every 2 weeks", "كل أسبوعين"), ("Every month", "كل شهر"), ("Every 2 months", "كل شهرين"), ("Every year", "كل سنة"),
    ("Never", "أبدا"), ("Add task", "إضافة المهمة"), ("Task title", "عنوان المهمة"), ("Notes (optional)", "ملاحظات (اختياري)"), ("Date", "التاريخ"), ("Time", "الوقت"), ("Repeat", "التكرار"), ("Reminder", "التذكير"), ("No date", "بدون تاريخ"), ("At task time", "في وقت المهمة"), ("Search tasks", "البحث في المهام"), ("All", "الكل"), ("Upcoming", "القادمة"), ("No tasks here", "لا مهام هنا"), ("Turn the reminder off", "إيقاف التذكير"),
    ("Task tap", "نقرة مهمة"), ("Rise", "صعود"), ("Nudge 1", "تنبيه 1"), ("Nudge 2", "تنبيه 2"), ("Nudge 3", "تنبيه 3"), ("Nudge 4", "تنبيه 4"), ("Nudge 5", "تنبيه 5"), ("Nudge 6", "تنبيه 6"), ("Nudge 7", "تنبيه 7"), ("Remind me", "ذكّرني"), ("This time has already passed", "هذا الوقت قد فات"),
    ("Yesterday", "أمس"), ("Edit task", "تعديل المهمة"), ("Save", "حفظ"), ("Pause", "إيقاف مؤقت"), ("Resume", "استئناف"), ("Paused", "متوقفة"), ("Task reminder", "تذكير بمهمة"),
    ("Add another sound", "إضافة صوت آخر"), ("Before prayer", "قبل الصلاة"), ("Prayer starts", "دخول الوقت"),
    ("Your own sound", "صوتك الخاص"), ("No sound", "بدون صوت"), ("Glass tap", "نقرة زجاج"), ("Deep drop", "قطرة عميقة"), ("Bubble", "فقاعة"), ("Air", "هواء"), ("Stone", "حجر"), ("Glow", "توهج"), ("Pulse", "نبضة"), ("Spark", "شرارة"), ("Steps", "خطوات"), ("Pop", "فرقعة"), ("Snap", "طقة"), ("Before the prayer", "قبل الصلاة"), ("When it starts", "عند دخول وقتها"),
    ("Stop", "إيقاف"), ("Listen", "استماع"), ("Choose another file", "اختر ملفا آخر"), ("Use your own sound", "استعمل صوتك الخاص"), ("An mp3 or wav file, up to 30 seconds", "ملف mp3 أو wav، حتى 30 ثانية"),
    ("Language", "اللغة"), ("Updates", "التحديثات"), ("Tell me when there is a new version", "أخبرني عند توفر نسخة جديدة"), ("Version", "النسخة"), ("New version", "نسخة جديدة"), ("Click to update now", "انقر للتحديث الآن"), ("Updating, please wait", "جار التحديث، انتظر قليلا"), ("It did not work. Click to try again", "لم ينجح التحديث. انقر للمحاولة مرة أخرى"), ("Update now", "تحديث الآن"), ("is ready", "جاهزة"), ("Your settings and notes stay", "تبقى إعداداتك وملاحظاتك"),
    ("Start with Windows", "التشغيل مع ويندوز"), ("The panel is ready when you turn on the PC", "تكون اللوحة جاهزة عند تشغيل الحاسوب"), ("Show it right away", "إظهارها مباشرة"), ("Key to show or hide", "مفتاح الإظهار والإخفاء"),
    ("24 hours", "24 ساعة"), ("12 hours", "12 ساعة"), ("Open or close the panel from the keyboard", "افتح اللوحة أو أغلقها من لوحة المفاتيح"), ("Press your keys", "اضغط المفاتيح"), ("Hold two, like Ctrl+Shift+K", "اضغط مفتاحين مثل Ctrl+Shift+K"), ("These keys write a letter", "هذه المفاتيح تكتب حرفا"),
    ("Your message", "رسالتك"), ("Changes with the choices below", "تتغير حسب الاختيارات في الأسفل"), ("Try it", "جرّبها"),
    // the reminder, the tray and messages
    ("Again in 10 min", "ذكّرني بعد 10 د"), ("Again in 5 min", "ذكّرني بعد 5 د"), ("Show or hide", "إظهار أو إخفاء"), ("Quit", "إغلاق"), ("Choose a sound", "اختر صوتا"), ("This file cannot be played", "لا يمكن تشغيل هذا الملف"), ("Could not save. Is the folder read-only?", "تعذر الحفظ. هل المجلد للقراءة فقط؟"),
    // the cities
    ("Casablanca", "الدار البيضاء"), ("Rabat", "الرباط"), ("Marrakesh", "مراكش"), ("Fes", "فاس"), ("Tangier", "طنجة"), ("Agadir", "أكادير"), ("Meknes", "مكناس"), ("Oujda", "وجدة"), ("Kenitra", "القنيطرة"), ("Tetouan", "تطوان"), ("Safi", "آسفي"), ("El Jadida", "الجديدة"),
    ("Nador", "الناظور"), ("Beni Mellal", "بني ملال"), ("Laayoune", "العيون"), ("Dakhla", "الداخلة"), ("Al Hoceima", "الحسيمة"), ("Azrou", "أزرو"), ("Berkane", "بركان"), ("Chefchaouen", "شفشاون"), ("Errachidia", "الرشيدية"), ("Essaouira", "الصويرة"),
    ("Guelmim", "كلميم"), ("Ifrane", "إفران"), ("Khouribga", "خريبكة"), ("Larache", "العرائش"), ("Mohammedia", "المحمدية"), ("Ouarzazate", "ورزازات"), ("Salé", "سلا"), ("Settat", "سطات"), ("Taroudant", "تارودانت"), ("Taza", "تازة"), ("Tiznit", "تيزنيت"), ("Zagora", "زاكورة"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_like_arabic() {
        set("Arabic");
        assert_eq!([1, 2, 3, 10, 11, 100, 103].map(days), ["يوم واحد", "يومين", "3 أيام", "10 أيام", "11 يوما", "100 يوما", "103 أيام"]);
        assert_eq!(t("Settings"), "الإعدادات"); assert_eq!(holiday("eid al-fitr holiday"), "عطلة عيد الفطر"); assert_eq!(holiday("Pi Day"), "Pi Day");
        set("English"); assert_eq!((t("Settings"), minutes(3).as_str(), holiday("Eid al-Fitr")), ("Settings", "3 minutes", "Eid al-Fitr"));
        set("Turkish"); assert_eq!((t("Settings"), say("In {}", &[&minutes(1)]).as_str(), holiday("Eid al-Fitr"), rtl()), ("Ayarlar", "1 dakika sonra", "Ramazan Bayramı", false));
        set("Urdu"); assert!(rtl() && !ar() && from_to("9°", "19°").contains("19°")); set("nothing"); assert_eq!(now(), 0);
        assert!(of_windows().is_none_or(|k| LANGS.iter().any(|l| l.key == k)));
        assert!(from_right("5 دقائق") && from_right("\u{200F}Alt+C") && !from_right("Alt+C شيء") && !from_right("17:34"));
        for c in &crate::prayer::CITIES { assert!(arabic(c.name).is_some(), "{}", c.name); }
        let mut all: Vec<_> = WORDS.iter().map(|w| w.0).collect(); all.sort(); let n = all.len(); all.dedup(); assert_eq!(n, all.len());
    }
}
