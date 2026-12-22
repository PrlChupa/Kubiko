//! All user-visible text. One row per language, fields in the order of `Text`.
//! Only Latin and Cyrillic scripts: the renderer does no complex text shaping.

pub struct Text {
    pub code: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub play: &'static str,
    pub resume: &'static str,
    pub new_game: &'static str,
    pub settings: &'static str,
    pub language: &'static str,
    pub music: &'static str,
    pub sounds: &'static str,
    pub vibration: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub score: &'static str,
    pub best: &'static str,
    pub rescue: &'static str,
    pub game_over: &'static str,
    pub again: &'static str,
    pub home: &'static str,
    pub combo: &'static str,
    pub perfect: &'static str,
    pub done: &'static str,
    pub hint: &'static str,
    pub theme: &'static str,
}

macro_rules! lang {
    ($($v:expr),+ $(,)?) => {{
        let [code, name, tagline, play, resume, new_game, settings, language, music, sounds,
             vibration, on, off, score, best, rescue, game_over, again, home, combo, perfect,
             done, hint, theme] = [$($v),+];
        Text { code, name, tagline, play, resume, new_game, settings, language, music, sounds,
               vibration, on, off, score, best, rescue, game_over, again, home, combo, perfect,
               done, hint, theme }
    }};
}

pub static LANGS: [Text; 14] = [
    lang!("en", "English", "Calm block puzzle", "Play", "Continue", "New game", "Settings",
        "Language", "Music", "Sounds", "Vibration", "On", "Off", "Score", "Best", "Rescue!",
        "Game over", "Play again", "Home", "Combo", "Perfect!", "Done", "Drag a block onto the board", "Theme"),
    lang!("ru", "Русский", "Спокойная головоломка", "Играть", "Продолжить", "Новая игра", "Настройки",
        "Язык", "Музыка", "Звуки", "Вибрация", "Вкл", "Выкл", "Счёт", "Рекорд", "Спасение!",
        "Игра окончена", "Ещё раз", "Домой", "Комбо", "Идеально!", "Готово", "Перетащите блок на поле", "Тема"),
    lang!("uk", "Українська", "Спокійна головоломка", "Грати", "Продовжити", "Нова гра", "Налаштування",
        "Мова", "Музика", "Звуки", "Вібрація", "Увімк", "Вимк", "Рахунок", "Рекорд", "Порятунок!",
        "Гру закінчено", "Ще раз", "Додому", "Комбо", "Ідеально!", "Готово", "Перетягніть блок на поле", "Тема"),
    lang!("kk", "Қазақша", "Тыныш басқатырғыш", "Ойнау", "Жалғастыру", "Жаңа ойын", "Баптаулар",
        "Тіл", "Музыка", "Дыбыстар", "Діріл", "Қосулы", "Өшік", "Ұпай", "Рекорд", "Құтқару!",
        "Ойын бітті", "Тағы ойнау", "Басты бет", "Комбо", "Тамаша!", "Дайын", "Блокты алаңға сүйреңіз", "Тақырып"),
    lang!("uz", "O‘zbekcha", "Sokin boshqotirma", "O‘ynash", "Davom etish", "Yangi o‘yin", "Sozlamalar",
        "Til", "Musiqa", "Tovushlar", "Tebranish", "Yoniq", "O‘chiq", "Hisob", "Rekord", "Qutqaruv!",
        "O‘yin tugadi", "Yana bir bor", "Bosh sahifa", "Kombo", "A’lo!", "Tayyor", "Blokni maydonga torting", "Mavzu"),
    lang!("es", "Español", "Puzle de bloques relajante", "Jugar", "Continuar", "Nueva partida", "Ajustes",
        "Idioma", "Música", "Sonidos", "Vibración", "Sí", "No", "Puntos", "Récord", "¡Rescate!",
        "Fin del juego", "Otra vez", "Inicio", "Combo", "¡Perfecto!", "Listo", "Arrastra un bloque al tablero", "Tema"),
    lang!("pt", "Português", "Quebra-cabeça tranquilo", "Jogar", "Continuar", "Novo jogo", "Ajustes",
        "Idioma", "Música", "Sons", "Vibração", "Sim", "Não", "Pontos", "Recorde", "Resgate!",
        "Fim de jogo", "Jogar de novo", "Início", "Combo", "Perfeito!", "Pronto", "Arraste um bloco ao tabuleiro", "Tema"),
    lang!("fr", "Français", "Puzzle de blocs paisible", "Jouer", "Continuer", "Nouvelle partie", "Réglages",
        "Langue", "Musique", "Sons", "Vibration", "Oui", "Non", "Score", "Record", "Sauvetage !",
        "Partie terminée", "Rejouer", "Accueil", "Combo", "Parfait !", "OK", "Glissez un bloc sur la grille", "Thème"),
    lang!("de", "Deutsch", "Entspanntes Blockpuzzle", "Spielen", "Weiter", "Neues Spiel", "Einstellungen",
        "Sprache", "Musik", "Töne", "Vibration", "An", "Aus", "Punkte", "Rekord", "Rettung!",
        "Spiel vorbei", "Nochmal", "Start", "Kombo", "Perfekt!", "Fertig", "Ziehe einen Block aufs Feld", "Design"),
    lang!("it", "Italiano", "Rompicapo rilassante", "Gioca", "Continua", "Nuova partita", "Impostazioni",
        "Lingua", "Musica", "Suoni", "Vibrazione", "Sì", "No", "Punti", "Record", "Salvataggio!",
        "Partita finita", "Ancora", "Home", "Combo", "Perfetto!", "Fatto", "Trascina un blocco sulla griglia", "Tema"),
    lang!("pl", "Polski", "Spokojna układanka", "Graj", "Kontynuuj", "Nowa gra", "Ustawienia",
        "Język", "Muzyka", "Dźwięki", "Wibracje", "Wł.", "Wył.", "Wynik", "Rekord", "Ratunek!",
        "Koniec gry", "Jeszcze raz", "Menu", "Kombo", "Idealnie!", "Gotowe", "Przeciągnij klocek na planszę", "Motyw"),
    lang!("tr", "Türkçe", "Sakin blok bulmacası", "Oyna", "Devam et", "Yeni oyun", "Ayarlar",
        "Dil", "Müzik", "Sesler", "Titreşim", "Açık", "Kapalı", "Skor", "Rekor", "Kurtarma!",
        "Oyun bitti", "Tekrar oyna", "Ana sayfa", "Kombo", "Mükemmel!", "Tamam", "Bir bloğu tahtaya sürükle", "Tema"),
    lang!("nl", "Nederlands", "Rustige blokpuzzel", "Spelen", "Doorgaan", "Nieuw spel", "Instellingen",
        "Taal", "Muziek", "Geluiden", "Trillen", "Aan", "Uit", "Score", "Record", "Redding!",
        "Spel voorbij", "Opnieuw", "Home", "Combo", "Perfect!", "Klaar", "Sleep een blok naar het bord", "Thema"),
    lang!("id", "Indonesia", "Teka-teki balok santai", "Main", "Lanjutkan", "Game baru", "Pengaturan",
        "Bahasa", "Musik", "Suara", "Getar", "Aktif", "Mati", "Skor", "Terbaik", "Penyelamatan!",
        "Permainan usai", "Main lagi", "Beranda", "Kombo", "Sempurna!", "Selesai", "Seret balok ke papan", "Tema"),
];

/// Index of the language matching a locale such as `ru_RU` or `pt-BR`.
pub fn from_locale(locale: &str) -> usize {
    let prefix = locale.get(..2).unwrap_or("en").to_ascii_lowercase();
    let prefix = if prefix == "in" { "id" } else { &prefix };
    LANGS.iter().position(|l| l.code == prefix)
        .unwrap_or(1) // Russian
}
