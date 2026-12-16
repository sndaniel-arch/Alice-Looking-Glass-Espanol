//! Launcher translations (English is the source text; Russian or Spanish is used
//! when the launcher language is Russian or Spanish) and the system font for the
//! launcher (needed for non-ASCII glyphs in both languages).
//!
//! The launcher language comes from `LOOKING_GLASS_ANDROID_LANG`, which the Java
//! side sets to `ru`, `es` or `en` (see `MainActivity.launcherLang`).
//!
//! The built-in macroquad font only has ASCII glyphs, so Russian and Spanish text
//! need a system font. Android ships `Roboto-Regular.ttf` (Cyrillic and Latin
//! accented glyphs included) on every release. If none of the candidates can be
//! read, non-ASCII text falls back to the built-in font and may show boxes.

use macroquad::text::{load_ttf_font_from_bytes, Font};
use std::cell::{Cell, RefCell};

/// Launcher language selected on the Java side (`ru`, `es` or anything else = English).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
    Es,
}

pub fn lang() -> Lang {
    match std::env::var("LOOKING_GLASS_ANDROID_LANG").as_deref() {
        Ok("ru") => Lang::Ru,
        Ok("es") => Lang::Es,
        _ => Lang::En,
    }
}

/// True when the launcher should show Russian text.
pub fn is_ru() -> bool {
    lang() == Lang::Ru
}

/// True when the launcher should show Spanish text.
pub fn is_es() -> bool {
    lang() == Lang::Es
}

/// Saved language setting as chosen by the user, published by Java
/// (`LOOKING_GLASS_ANDROID_LANG_SETTING`, set next to
/// `LOOKING_GLASS_ANDROID_LANG` in `MainActivity`).
/// `None` = unknown (variable missing, e.g. on desktop: fall back to the
/// effective language), `Some(None)` = Auto, `Some(Some(lang))` = the
/// language the user picked explicitly. Needed to highlight the language
/// button the user actually chose: the effective language alone cannot tell
/// Auto apart from an explicit choice.
pub fn lang_setting() -> Option<Option<Lang>> {
    match std::env::var("LOOKING_GLASS_ANDROID_LANG_SETTING").as_deref() {
        Ok("en") => Some(Some(Lang::En)),
        Ok("ru") => Some(Some(Lang::Ru)),
        Ok("es") => Some(Some(Lang::Es)),
        Ok("auto") => Some(None),
        _ => None,
    }
}

/// Whole-label translations, matched exactly.
const EXACT: &[(&str, &str)] = &[
    ("Looking Glass - Android Launcher", "Looking Glass — лаунчер для Android"),
    // E14 (v0.32.0.24): el subtitulo del launcher tambien se localiza;
    // antes se media con el texto en ingles y el localizado se encogia.
    ("Looking Glass - Android Port", "Looking Glass — порт для Android"),
    ("Check Updates", "Обновления"),
    ("Credits", "Авторы"),
    ("Controller Setup", "Настройка геймпада"),
    (
        "Tap 'Choose Game Folder' or 'Select PK3 / ZIP' to import your game, then 'START GAME'.",
        "Нажмите «Выбрать папку игры» или «Выбрать PK3 / ZIP», чтобы импортировать игру, затем «ЗАПУСТИТЬ ИГРУ».",
    ),
    ("FPS Limit:", "Лимит FPS:"),
    ("Graphics:", "Графика:"),
    ("Controls:", "Управление:"),
    ("Unlimited", "Без лимита"),
    ("Auto", "Авто"),
    ("Quality", "Качество"),
    ("Balanced", "Баланс"),
    ("Performance", "Производительность"),
    ("Always On", "Всегда вкл."),
    ("Off", "Выкл."),
    ("Touch: Auto", "Касания: авто"),
    ("Touch: ON", "Касания: вкл."),
    ("Touch: OFF (Pad)", "Касания: выкл. (геймпад)"),
    ("Edit Touch HUD", "Кнопки на экране"),
    ("Choose Game Folder", "Выбрать папку игры"),
    ("Select PK3 / ZIP", "Выбрать PK3 / ZIP"),
    ("START GAME", "ЗАПУСТИТЬ ИГРУ"),
    (".. Parent", ".. Наверх"),
    ("< Up", "< Наверх"),
    ("Down >", "Вниз >"),
    ("Copy From This Folder", "Копировать из этой папки"),
    ("Back", "Назад"),
    ("Opening https://t.me/player1444ports ...", "Открываю https://t.me/player1444ports ..."),
    ("Checking for new updates...", "Проверяю новые обновления..."),
    (
        "Opening Android system folder chooser...",
        "Открываю системный выбор папки...",
    ),
    (
        "Opening Android system file chooser (.pk3 / .zip)...",
        "Открываю системный выбор файлов (.pk3 / .zip)...",
    ),
    (
        "Touch controls DISABLED (Gamepad mode active).",
        "Сенсорное управление ОТКЛЮЧЕНО (активен режим геймпада).",
    ),
];

/// Fragments inside longer messages (applied in order, so longer phrases come first).
const PARTS: &[(&str, &str)] = &[
    (
        "Use Choose Game Folder or Select PK3 / ZIP.",
        "Используйте «Выбрать папку игры» или «Выбрать PK3 / ZIP».",
    ),
    (
        "Select your game folder or PK3 archive to copy into ",
        "Выберите папку игры или PK3-архив для копирования в ",
    ),
    (
        "Game data ready in ",
        "Данные игры готовы: ",
    ),
    (
        ". Select FPS / Preset and tap START GAME.",
        ". Выберите FPS / графику и нажмите «ЗАПУСТИТЬ ИГРУ».",
    ),
    ("Import finished. ", "Импорт завершён. "),
    ("Missing game files: ", "Не найдены файлы игры: "),
    ("Cannot open game files in ", "Не удалось открыть файлы игры в "),
    ("Current Folder: ", "Текущая папка: "),
    ("Game files folder: ", "Папка файлов игры: "),
    ("[PK3 FOUND]", "[НАЙДЕНЫ PK3]"),
    ("[DIR] ", "[ПАПКА] "),
    ("Copied ", "Скопировано "),
    (" archive(s). ", " архив(ов). "),
    ("Unsupported file: ", "Неподдерживаемый файл: "),
    ("Invalid PK3 file name", "Недопустимое имя PK3-файла"),
    // E9 (v0.32.0.24): el prefijo "Archive " quedaba sin traducir en
    // "Archive … does not contain any .pk3 files" porque PARTS solo
    // cubria el resto de la frase.
    ("Archive ", "Архив "),
    ("does not contain any .pk3 files", "не содержит PK3-файлов"),
    (
        "Expected a folder, .pk3 file, or .zip archive",
        "Ожидалась папка, файл .pk3 или архив .zip",
    ),
    ("Folder does not exist: ", "Папка не найдена: "),
    ("No .pk3 archives found in Download / Documents / LookingGlass folders", "PK3-архивы не найдены в папках Download / Documents / LookingGlass"),
    ("No .pk3 archives found in ", "В папке нет PK3-архивов: "),
];

const EXACT_ES: &[(&str, &str)] = &[
    ("Looking Glass - Android Launcher", "Looking Glass — Port para Android"),
    // E14 (v0.32.0.24): ver EXACT (RU).
    ("Looking Glass - Android Port", "Looking Glass — Port para Android"),
    ("Check Updates", "Actualizaciones"),
    ("Credits", "Créditos"),
    ("Controller Setup", "Configuración del mando"),
    ("Tap 'Choose Game Folder' or 'Select PK3 / ZIP' to import your game, then 'START GAME'.", "Toca «Elegir carpeta del juego» o «Seleccionar PK3 / ZIP» para importar tu juego y luego «INICIAR JUEGO»."),
    ("FPS Limit:", "Límite de FPS:"),
    ("Graphics:", "Gráficos:"),
    ("Controls:", "Controles:"),
    ("Unlimited", "Sin límite"),
    ("Auto", "Auto"),
    ("Quality", "Calidad"),
    ("Balanced", "Equilibrado"),
    ("Performance", "Rendimiento"),
    ("Always On", "Siempre activado"),
    ("Off", "Apagado"),
    ("Touch: Auto", "Táctil: auto"),
    ("Touch: ON", "Táctil: activado"),
    ("Touch: OFF (Pad)", "Táctil: OFF (mando)"),
    ("Edit Touch HUD", "Editar HUD táctil"),
    ("Choose Game Folder", "Elegir carpeta del juego"),
    ("Select PK3 / ZIP", "Seleccionar PK3 / ZIP"),
    ("START GAME", "INICIAR JUEGO"),
    (".. Parent", ".. Atrás"),
    ("< Up", "< Arriba"),
    ("Down >", "Abajo >"),
    ("Copy From This Folder", "Copiar desde esta carpeta"),
    ("Back", "Atrás"),
    ("Opening https://t.me/player1444ports ...", "Abriendo https://t.me/player1444ports ..."),
    ("Checking for new updates...", "Buscando nuevas actualizaciones..."),
    ("Opening Android system folder chooser...", "Abriendo el selector de carpetas de Android..."),
    ("Opening Android system file chooser (.pk3 / .zip)...", "Abriendo el selector de archivos de Android (.pk3 / .zip)..."),
    ("Touch controls DISABLED (Gamepad mode active).", "Controles táctiles DESACTIVADOS (modo mando activo)."),
];

const PARTS_ES: &[(&str, &str)] = &[
    ("Use Choose Game Folder or Select PK3 / ZIP.", "Usa «Elegir carpeta del juego» o «Seleccionar PK3 / ZIP»."),
    ("Select your game folder or PK3 archive to copy into ", "Selecciona tu carpeta del juego o el archivo PK3 para copiarlo en "),
    ("Game data ready in ", "Datos del juego listos en "),
    (". Select FPS / Preset and tap START GAME.", ". Elige FPS / gráficos y toca INICIAR JUEGO."),
    ("Import finished. ", "Importación terminada. "),
    ("Missing game files: ", "Faltan archivos del juego: "),
    ("Cannot open game files in ", "No se pueden abrir los archivos del juego en "),
    ("Current Folder: ", "Carpeta actual: "),
    ("Game files folder: ", "Carpeta de archivos del juego: "),
    ("[PK3 FOUND]", "[PK3 ENCONTRADOS]"),
    ("[DIR] ", "[CARPETA] "),
    ("Copied ", "Copiado(s) "),
    (" archive(s). ", " archivo(s). "),
    ("Unsupported file: ", "Archivo no compatible: "),
    ("Invalid PK3 file name", "Nombre de archivo PK3 no válido"),
    // E9 (v0.32.0.24): ver PARTS (RU): el prefijo "Archive " quedaba
    // sin traducir en "Archive … does not contain any .pk3 files".
    ("Archive ", "Archivo "),
    ("does not contain any .pk3 files", "no contiene archivos .pk3"),
    ("Expected a folder, .pk3 file, or .zip archive", "Se esperaba una carpeta, un archivo .pk3 o un archivo .zip"),
    ("Folder does not exist: ", "La carpeta no existe: "),
    ("No .pk3 archives found in Download / Documents / LookingGlass folders", "No se encontraron archivos .pk3 en las carpetas Download / Documents / LookingGlass"),
    ("No .pk3 archives found in ", "No se encontraron archivos .pk3 en "),
];

/// Translate a launcher label. Returns the English text unchanged when the
/// launcher language is English or when no translation is known.
pub fn localize(en: &str) -> String {
    let table = match lang() {
        Lang::Ru => return localize_ru(en),
        Lang::Es => (EXACT_ES, PARTS_ES),
        Lang::En => return en.to_owned(),
    };
    let (exact, parts) = table;
    if let Some((_, es)) = exact.iter().find(|(source, _)| *source == en) {
        return (*es).to_owned();
    }
    let mut out = en.to_owned();
    for (source, es) in parts {
        if out.contains(*source) {
            out = out.replace(*source, *es);
        }
    }
    out
}

fn localize_ru(en: &str) -> String {
    if let Some((_, ru)) = EXACT.iter().find(|(source, _)| *source == en) {
        return (*ru).to_owned();
    }
    let mut out = en.to_owned();
    for (source, ru) in PARTS {
        if out.contains(*source) {
            out = out.replace(*source, *ru);
        }
    }
    out
}

/// Pick the English, Russian or Spanish version of a formatted message.
pub fn pick3(en: String, ru: String, es: String) -> String {
    match lang() {
        Lang::Ru => ru,
        Lang::Es => es,
        Lang::En => en,
    }
}

/// System font paths with Cyrillic and accented-Latin glyphs, most preferred first.
const FONT_CANDIDATES: &[&str] = &[
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/NotoSans-Regular.ttf",
    "/system/fonts/DroidSans.ttf",
];

thread_local! {
    static LAUNCHER_FONT: RefCell<Option<Font>> = const { RefCell::new(None) };
    static FONT_TRIED: Cell<bool> = const { Cell::new(false) };
}

/// Load the system font once (Cyrillic for Russian, accented Latin for Spanish).
/// Call from the launcher, after the macroquad context exists.
pub fn ensure_launcher_font() {
    if FONT_TRIED.with(|tried| tried.replace(true)) {
        return;
    }
    for path in FONT_CANDIDATES {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
            LAUNCHER_FONT.with(|slot| *slot.borrow_mut() = Some(font));
            return;
        }
    }
}

/// Font to use for launcher text: the system font in Russian or Spanish mode
/// (both need non-ASCII glyphs), otherwise `None` (the built-in font).
pub fn launcher_font() -> Option<Font> {
    if !is_ru() && !is_es() {
        return None;
    }
    LAUNCHER_FONT.with(|slot| slot.borrow().clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_parts_keys_are_unique_and_non_empty() {
        for (source, ru) in EXACT.iter().chain(PARTS.iter()) {
            assert!(!source.is_empty());
            assert!(!ru.is_empty());
        }
        for (source, es) in EXACT_ES.iter().chain(PARTS_ES.iter()) {
            assert!(!source.is_empty());
            assert!(!es.is_empty());
        }
        // Las claves ES deben cubrir las mismas cadenas que las RU.
        for (source, _) in EXACT.iter() {
            assert!(
                EXACT_ES.iter().any(|(other, _)| other == source),
                "missing ES exact key {source}"
            );
        }
        for (source, _) in PARTS.iter() {
            assert!(
                PARTS_ES.iter().any(|(other, _)| other == source),
                "missing ES part key {source}"
            );
        }
        for (i, (source, _)) in EXACT.iter().enumerate() {
            assert!(
                EXACT.iter().skip(i + 1).all(|(other, _)| other != source),
                "duplicate exact key {source}"
            );
        }
    }

    #[test]
    fn status_localized_before_wrapping_keeps_no_english_tail() {
        // Regression (ronda de caza 2026-12-09): the panel used to wrap the
        // English status first and localize each line afterwards. That split
        // the PARTS key ". Select FPS / Preset and tap START GAME." across
        // two lines, so the second line stayed in English in Spanish (and
        // Russian) mode, and a key ending in a space ("Select your game
        // folder ... into ") never matched at the end of a wrapped line.
        // The panel now localizes once, then wraps (see android.rs).
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG", "es");
        let status = "Game data ready in /storage/emulated/0/Android/data/com.lookingglass.alice/files/base. Select FPS / Preset and tap START GAME.";
        let localized = localize(status);
        assert!(localized.contains("Datos del juego listos en "));
        assert!(localized.contains("Elige FPS / gráficos y toca INICIAR JUEGO."));
        assert!(!localized.contains("Select FPS"));
        let select = localize(
            "Select your game folder or PK3 archive to copy into /storage/emulated/0",
        );
        assert!(select.starts_with("Selecciona tu carpeta del juego"));
        // E9 (v0.32.0.24): el prefijo "Archive " tambien se traduce, en
        // ES y en RU, sin dejar ingles en la frase.
        let no_pk3 = localize("Archive game.zip does not contain any .pk3 files");
        assert_eq!(no_pk3, "Archivo game.zip no contiene archivos .pk3");
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG", "ru");
        let no_pk3_ru = localize("Archive game.zip does not contain any .pk3 files");
        assert_eq!(no_pk3_ru, "Архив game.zip не содержит PK3-файлов");
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG", "es");
        // The saved language setting (O1): Auto is distinguishable from an
        // explicit choice only through LOOKING_GLASS_ANDROID_LANG_SETTING.
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG_SETTING", "auto");
        assert_eq!(lang_setting(), Some(None));
        std::env::set_var("LOOKING_GLASS_ANDROID_LANG_SETTING", "es");
        assert_eq!(lang_setting(), Some(Some(Lang::Es)));
        std::env::remove_var("LOOKING_GLASS_ANDROID_LANG_SETTING");
        std::env::remove_var("LOOKING_GLASS_ANDROID_LANG");
    }
}
