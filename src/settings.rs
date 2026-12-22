//! Player preferences and record, stored as `key=value` lines.

use crate::audio::TRACKS;
use crate::draw::THEMES;
use crate::game::Game;
use crate::i18n::{self, LANGS};

pub struct Settings {
    pub lang: usize,
    pub theme: usize,
    /// The tune heard last; the next start moves on from it.
    pub track: usize,
    pub music: f32,
    pub sounds: f32,
    pub vibration: bool,
    /// Look for a new version at start.
    pub updates: bool,
}

pub struct Save {
    pub settings: Settings,
    pub best: u32,
    /// The version that wrote the save; empty before 0.9.0.
    pub seen: String,
    pub game: Option<Game>,
}

/// Anything missing or broken falls back to its default.
/// The language follows the system until the player changes it.
pub fn parse(text: &str, locale: &str) -> Save {
    let mut save = Save {
        settings: Settings {
            lang: i18n::from_locale(locale),
            theme: 0,
            track: TRACKS - 1,
            music: 0.4,
            sounds: 0.6,
            vibration: true,
            updates: true,
        },
        best: 0,
        seen: String::new(),
        game: None,
    };
    let s = &mut save.settings;
    let volume = |v: &str, old: f32| v.parse::<f32>().map_or(old, |v| v.clamp(0.0, 1.0));
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "lang" => s.lang = LANGS.iter().position(|l| l.code == v).unwrap_or(s.lang),
            "theme" => s.theme = v.parse().ok().filter(|&i| i < THEMES.len()).unwrap_or(0),
            "track" => s.track = v.parse().ok().filter(|&i| i < TRACKS).unwrap_or(s.track),
            "music" => s.music = volume(v, s.music),
            "sounds" => s.sounds = volume(v, s.sounds),
            "vibration" => s.vibration = v != "0",
            "updates" => s.updates = v != "0",
            "seen" => save.seen = v.into(),
            "best" => save.best = v.parse().unwrap_or(0),
            "game" => save.game = Game::deserialize(v),
            _ => {}
        }
    }
    save
}

pub fn serialize(s: &Settings, best: u32, game: Option<&Game>) -> String {
    let mut out = format!(
        "lang={}\ntheme={}\ntrack={}\nmusic={}\nsounds={}\nvibration={}\nupdates={}\nseen={}\nbest={best}\n",
        LANGS[s.lang].code, s.theme, s.track, s.music, s.sounds, s.vibration as u8,
        s.updates as u8, crate::update::VERSION,
    );
    if let Some(game) = game {
        out += &format!("game={}\n", game.serialize());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_survives_a_restart() {
        let s = Settings { lang: 4, theme: 3, track: 2, music: 0.0, sounds: 0.25, vibration: false, updates: false };
        let back = parse(&serialize(&s, 77, None), "ru-RU");
        assert_eq!(back.settings.lang, 4);
        assert_eq!(back.settings.theme, 3);
        assert_eq!(back.settings.track, 2);
        assert_eq!(back.settings.music, 0.0);
        assert_eq!(back.settings.sounds, 0.25);
        assert!(!back.settings.vibration);
        assert!(!back.settings.updates);
        assert_eq!(back.seen, crate::update::VERSION);
        assert_eq!(back.best, 77);
    }

    #[test]
    fn first_start_follows_the_system_language() {
        assert_eq!(LANGS[parse("", "ru_RU").settings.lang].code, "ru");
        assert_eq!(LANGS[parse("", "de-DE").settings.lang].code, "de");
        assert_eq!(LANGS[parse("", "ja-JP").settings.lang].code, "ru");
    }
}
