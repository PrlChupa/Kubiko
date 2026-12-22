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
    pub combo: &'static str,
    pub perfect: &'static str,
    pub done: &'static str,
    pub hint: &'static str,
    pub theme: &'static str,
    pub version: &'static str,
    pub whats_new: &'static str,
    pub update_out: &'static str,
    pub update: &'static str,
    pub later: &'static str,
    pub loading: &'static str,
    pub update_failed: &'static str,
    pub look_for_updates: &'static str,
}

macro_rules! lang {
    ($($v:expr),+ $(,)?) => {{
        let [code, name, tagline, play, resume, new_game, settings, language, music, sounds,
             vibration, on, off, score, best, combo, perfect,
             done, hint, theme, version, whats_new, update_out, update,
             later, loading, update_failed, look_for_updates] = [$($v),+];
        Text { code, name, tagline, play, resume, new_game, settings, language, music, sounds,
               vibration, on, off, score, best, combo, perfect,
               done, hint, theme, version, whats_new, update_out, update,
               later, loading, update_failed, look_for_updates }
    }};
}

pub static LANGS: [Text; 14] = [
    lang!("en", "English", "Calm block puzzle", "Play", "Continue", "New game", "Settings", "Language", "Music", "Sounds", "Vibration",
        "On", "Off", "Score", "Best", "Combo", "Perfect!", "Done", "Drag a block onto the board", "Theme",
        "Version", "What’s new", "Update available", "Update", "Later", "Downloading…", "Update failed", "Check for updates"),
    lang!("ru", "Русский", "Спокойная головоломка", "Играть", "Продолжить", "Новая игра", "Настройки", "Язык", "Музыка", "Звуки", "Вибрация",
        "Вкл", "Выкл", "Счёт", "Рекорд", "Комбо", "Идеально!", "Готово", "Перетащите блок на поле", "Тема",
        "Версия", "Что нового", "Вышло обновление", "Обновить", "Позже", "Скачиваю…", "Не удалось обновить", "Искать обновления"),
    lang!("uk", "Українська", "Спокійна головоломка", "Грати", "Продовжити", "Нова гра", "Налаштування", "Мова", "Музика", "Звуки", "Вібрація",
        "Увімк", "Вимк", "Рахунок", "Рекорд", "Комбо", "Ідеально!", "Готово", "Перетягніть блок на поле", "Тема",
        "Версія", "Що нового", "Вийшло оновлення", "Оновити", "Пізніше", "Завантажую…", "Не вдалося оновити", "Шукати оновлення"),
    lang!("kk", "Қазақша", "Тыныш басқатырғыш", "Ойнау", "Жалғастыру", "Жаңа ойын", "Баптаулар", "Тіл", "Музыка", "Дыбыстар", "Діріл",
        "Қосулы", "Өшік", "Ұпай", "Рекорд", "Комбо", "Тамаша!", "Дайын", "Блокты алаңға сүйреңіз", "Тақырып",
        "Нұсқа", "Не жаңалық", "Жаңарту шықты", "Жаңарту", "Кейін", "Жүктелуде…", "Жаңарту сәтсіз", "Жаңартуды іздеу"),
    lang!("uz", "O‘zbekcha", "Sokin boshqotirma", "O‘ynash", "Davom etish", "Yangi o‘yin", "Sozlamalar", "Til", "Musiqa", "Tovushlar", "Tebranish",
        "Yoniq", "O‘chiq", "Hisob", "Rekord", "Kombo", "A’lo!", "Tayyor", "Blokni maydonga torting", "Mavzu",
        "Versiya", "Nima yangi", "Yangilanish chiqdi", "Yangilash", "Keyinroq", "Yuklanmoqda…", "Yangilab bo‘lmadi", "Yangilanishni izlash"),
    lang!("es", "Español", "Puzle de bloques relajante", "Jugar", "Continuar", "Nueva partida", "Ajustes", "Idioma", "Música", "Sonidos", "Vibración",
        "Sí", "No", "Puntos", "Récord", "Combo", "¡Perfecto!", "Listo", "Arrastra un bloque al tablero", "Tema",
        "Versión", "Novedades", "Nueva versión", "Actualizar", "Más tarde", "Descargando…", "No se pudo actualizar", "Buscar novedades"),
    lang!("pt", "Português", "Quebra-cabeça tranquilo", "Jogar", "Continuar", "Novo jogo", "Ajustes", "Idioma", "Música", "Sons", "Vibração",
        "Sim", "Não", "Pontos", "Recorde", "Combo", "Perfeito!", "Pronto", "Arraste um bloco ao tabuleiro", "Tema",
        "Versão", "Novidades", "Nova versão", "Atualizar", "Mais tarde", "Baixando…", "Falha ao atualizar", "Buscar atualizações"),
    lang!("fr", "Français", "Puzzle de blocs paisible", "Jouer", "Continuer", "Nouvelle partie", "Réglages", "Langue", "Musique", "Sons", "Vibration",
        "Oui", "Non", "Score", "Record", "Combo", "Parfait !", "OK", "Glissez un bloc sur la grille", "Thème",
        "Version", "Nouveautés", "Mise à jour disponible", "Installer", "Plus tard", "Téléchargement…", "Échec de la mise à jour", "Chercher les mises à jour"),
    lang!("de", "Deutsch", "Entspanntes Blockpuzzle", "Spielen", "Weiter", "Neues Spiel", "Einstellungen", "Sprache", "Musik", "Töne", "Vibration",
        "An", "Aus", "Punkte", "Rekord", "Kombo", "Perfekt!", "Fertig", "Ziehe einen Block aufs Feld", "Design",
        "Version", "Neuigkeiten", "Update verfügbar", "Aktualisieren", "Später", "Wird geladen…", "Update fehlgeschlagen", "Nach Updates suchen"),
    lang!("it", "Italiano", "Rompicapo rilassante", "Gioca", "Continua", "Nuova partita", "Impostazioni", "Lingua", "Musica", "Suoni", "Vibrazione",
        "Sì", "No", "Punti", "Record", "Combo", "Perfetto!", "Fatto", "Trascina un blocco sulla griglia", "Tema",
        "Versione", "Novità", "Aggiornamento disponibile", "Aggiorna", "Più tardi", "Scaricamento…", "Aggiornamento non riuscito", "Cerca aggiornamenti"),
    lang!("pl", "Polski", "Spokojna układanka", "Graj", "Kontynuuj", "Nowa gra", "Ustawienia", "Język", "Muzyka", "Dźwięki", "Wibracje",
        "Wł.", "Wył.", "Wynik", "Rekord", "Kombo", "Idealnie!", "Gotowe", "Przeciągnij klocek na planszę", "Motyw",
        "Wersja", "Co nowego", "Dostępna aktualizacja", "Aktualizuj", "Później", "Pobieranie…", "Nie udało się zaktualizować", "Szukaj aktualizacji"),
    lang!("tr", "Türkçe", "Sakin blok bulmacası", "Oyna", "Devam et", "Yeni oyun", "Ayarlar", "Dil", "Müzik", "Sesler", "Titreşim",
        "Açık", "Kapalı", "Skor", "Rekor", "Kombo", "Mükemmel!", "Tamam", "Bir bloğu tahtaya sürükle", "Tema",
        "Sürüm", "Yenilikler", "Güncelleme var", "Güncelle", "Sonra", "İndiriliyor…", "Güncellenemedi", "Güncellemeleri ara"),
    lang!("nl", "Nederlands", "Rustige blokpuzzel", "Spelen", "Doorgaan", "Nieuw spel", "Instellingen", "Taal", "Muziek", "Geluiden", "Trillen",
        "Aan", "Uit", "Score", "Record", "Combo", "Perfect!", "Klaar", "Sleep een blok naar het bord", "Thema",
        "Versie", "Wat is er nieuw", "Update beschikbaar", "Bijwerken", "Later", "Downloaden…", "Bijwerken mislukt", "Zoek naar updates"),
    lang!("id", "Indonesia", "Teka-teki balok santai", "Main", "Lanjutkan", "Game baru", "Pengaturan", "Bahasa", "Musik", "Suara", "Getar",
        "Aktif", "Mati", "Skor", "Terbaik", "Kombo", "Sempurna!", "Selesai", "Seret balok ke papan", "Tema",
        "Versi", "Yang baru", "Pembaruan tersedia", "Perbarui", "Nanti", "Mengunduh…", "Gagal memperbarui", "Cari pembaruan"),
];

/// Index of the language matching a locale such as `ru_RU` or `pt-BR`.
pub fn from_locale(locale: &str) -> usize {
    let prefix = locale.get(..2).unwrap_or("en").to_ascii_lowercase();
    let prefix = if prefix == "in" { "id" } else { &prefix };
    LANGS.iter().position(|l| l.code == prefix)
        .unwrap_or(1) // Russian
}
