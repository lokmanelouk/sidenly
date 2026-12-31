# Sidenly

Sidenly is a free prayer times and daily planner panel for Windows 10 and 11. It slides in from the side of the screen and shows the clock, the weather, prayer times, a Hijri calendar, your tasks and quick notes. Press **Alt + Shift + C** to show or hide it.

It is for Muslims who work at a PC and want prayer reminders, tasks and a calendar in one place, without an account and without ads.

![Sidenly in its four styles](docs/hero.jpg)

## Install

1. Download `Sidenly.exe` from [Releases](../../releases/latest). It is one file of about 6 MB.
2. Open it. Windows may say that it does not know the app, because it is new and not signed: choose **More info**, then **Run anyway**.
3. Choose your city and your style. Sidenly puts itself in the usual place for apps and in the Start menu, so you can delete the downloaded file.

To remove it, open Windows **Settings**, **Apps**, choose **Sidenly** and **Uninstall**. It asks whether you want to keep your tasks and notes.

## What it does

- **Prayer times** for any city in the world, worked out the way each country does it, with a small message before each prayer
- **Weather** for your city
- **Calendar** with Hijri dates and the holidays of your country
- **Tasks** that can repeat and remind you, each with its own sound
- **Quick notes**
- **Focus mode**, which leaves only the clock and the prayer times
- **10 languages**: English, Arabic, French, Spanish, Turkish, Indonesian, Urdu, Hindi, Russian and Chinese. In Arabic and Urdu the whole panel is turned from right to left

![Adding a task, the task list, and the panel in Arabic](docs/tasks.jpg)

## Styles

Night mosque, Forest, Glass and Emerald. There are thirteen background pictures to choose from, and you can also use your own picture and your own sound (up to 30 seconds).

![Night mosque, Forest, Glass and Emerald](docs/styles.jpg)

## Your data

Your settings, tasks and notes stay on your PC, in `%LOCALAPPDATA%\Sidenly`. Updates do not touch them. There is no account. The panel goes online only for the weather, the holidays, the search for your city, and once a day to see on GitHub whether there is a new version. You can turn that last one off in Settings, General. **Find my city** works only when you press it: it sends your place, rounded to about a kilometre, or only your internet address when location is off in Windows, to [BigDataCloud](https://www.bigdatacloud.com/) to get the name of the city. See [Privacy](PRIVACY.md).

## Questions

**Is it free?** Yes. There is no paid version, no account and no ads.

**Does it show prayer times without internet?** Yes. They are worked out on your PC. The weather and new holidays need internet.

**Which calculation methods does it have?** 16, among them Muslim World League, Umm al-Qura (Mecca), Egypt, Karachi, Morocco, Turkey, France and North America. It chooses the one of your country, and you can change it. Asr can be Standard or Hanafi, and you can move each prayer by some minutes to match your mosque.

**Does it remind me before the prayer?** Yes, some minutes before and again when the time begins.

**Can it play the adhan?** You can add your own mp3 or wav file, up to 30 seconds. No adhan comes with it.

**Can I use it without the prayer times?** Yes. You can hide any section and keep only the clock, the weather, the calendar or the tasks.

**Does it work on Mac, Linux or a phone?** No, only on Windows 10 and 11.

## Support

Sidenly is free. If you like it, you can [buy me a coffee on Ko-fi](https://ko-fi.com/lbostani).

## Build it yourself

You need Windows 10 or 11 and [Rust](https://rustup.rs/).

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File build.ps1
```

The finished program is `dist\Sidenly.exe`.

## Credits

Weather data and city search by [Open-Meteo](https://open-meteo.com/). Find my city by [BigDataCloud](https://www.bigdatacloud.com/). Icons by [Lucide](https://lucide.dev/) and [Meteocons](https://meteocons.com/). See [THIRD-PARTY.md](THIRD-PARTY.md).

## Licence

Copyright (C) 2026 lokmanelouk

Sidenly is free software under the [GNU General Public License v3.0](LICENSE). You can use it, change it and share it. If you share a changed version, share its code under the same licence. It comes with no warranty.

The icons, flags, weather data and libraries keep their own licences, listed in [THIRD-PARTY.md](THIRD-PARTY.md).
