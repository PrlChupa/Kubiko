# Kubiko

Маленькая, быстрая и добрая блок-головоломка с открытым кодом, написанная на Rust.
*A small, fast and forgiving open-source block puzzle written in Rust.*

## Скачать

Готовые файлы — на странице [релизов](https://github.com/PrlChupa/Kubiko/releases/latest):

- **Windows:** `Kubiko.exe`
- **Android 8+:** `Kubiko.apk` (подписан отладочным ключом)

## Как играть

Перетаскивайте фигуры на поле 8×8. Заполненный ряд или столбец исчезает.
Несколько очисток подряд дают комбо.

Проиграть здесь трудно:

- каждая новая тройка фигур гарантированно помещается на поле, если ставить их в удачном порядке;
- чаще всего в тройке есть фигура, закрывающая линию;
- когда ходов не осталось, срабатывает «Спасение»: расчищается самый занятый квадрат 4×4.
  Спасений вначале 3, новое даётся за каждые 6 очищенных линий (максимум 5).

## Возможности

- 14 языков: English, Русский, Українська, Қазақша, O‘zbekcha, Español, Português,
  Français, Deutsch, Italiano, Polski, Türkçe, Nederlands, Indonesia
- анимации, частицы, комбо
- громкость музыки и звуков, вибрация (вкл/выкл)
- партия и рекорд сохраняются
- все звуки и графика создаются кодом; без рекламы, покупок и доступа в интернет

## Запуск на компьютере

```
cargo run --release
```

## Сборка APK для Android

Нужны JDK, Android SDK и NDK. Команды выполняются в bash (в Windows — Git Bash):

```
rustup target add aarch64-linux-android armv7-linux-androideabi
ANDROID_HOME=/path/to/sdk bash android/build.sh
```

Готовый файл: `dist/kubiko.apk` (подписан отладочным ключом).

## Проверки

```
cargo test --release
```

## Добавить язык

Добавьте строку в `src/i18n.rs` и увеличьте размер массива `LANGS`.
Поддерживаются латиница и кириллица.

## Лицензии

Код — MIT. Шрифт Roboto (`assets/`) — Apache 2.0.
Файлы в `android/java` основаны на [miniquad](https://github.com/not-fl3/miniquad) (MIT / Apache 2.0).
