# Kubiko

Маленькая, быстрая и добрая блок-головоломка с открытым кодом, написанная на Rust.
*A small, fast and forgiving open-source block puzzle written in Rust.*

[![Ролик Kubiko](promo/preview.webp)](https://github.com/PrlChupa/Kubiko/releases/download/v0.9.0/Kubiko-promo.mp4)

[Смотреть ролик со звуком](https://github.com/PrlChupa/Kubiko/releases/download/v0.9.0/Kubiko-promo.mp4) (20 секунд). Снят на движке игры, исходники в [promo/source](promo/source).

## Скачать

**Играть сразу, без установки** (iPhone, Android, компьютер): в Telegram — [@PlayKubiko_bot](https://t.me/PlayKubiko_bot),
в браузере — [prlchupa.github.io/Kubiko](https://prlchupa.github.io/Kubiko/).

Готовые файлы — на странице [релизов](https://github.com/PrlChupa/Kubiko/releases/latest):

- **Windows:** `Kubiko.exe`
- **Android 8+:** `Kubiko.apk` (подписан отладочным ключом)

## Как играть

Перетаскивайте фигуры на поле 8×8. Заполненный ряд или столбец исчезает.
Несколько очисток подряд дают комбо.

**Проиграть нельзя — и всё по-честному.** Фигуры никогда не меняются и не подсовываются:

- каждая тройка заранее проверяется: в каком бы порядке и куда бы вы ни ставили
  фигуры, остальные всё равно поместятся;
- тройки планируются целиком: крупные фигуры, которые вместе сжигают по 2–4 линии сразу;
- в тройке фигуры разные (повторы возможны только на очень тесном поле);
- партия начинается с пустого поля.

## Возможности

- 14 языков (по умолчанию язык системы, меняется в настройках): English, Русский, Українська, Қазақша, O‘zbekcha, Español, Português,
  Français, Deutsch, Italiano, Polski, Türkçe, Nederlands, Indonesia
- анимации, частицы, комбо
- 6 цветовых тем, включая светлую; иконка и заставка меняются вместе с темой
- обновляется сама: при запуске спрашивает у GitHub номер последней версии (о вас ничего не отправляется) и предлагает поставить её; проверку можно выключить в «Что нового»
- 5 спокойных мелодий: новая при каждом запуске, смена каждые 3 минуты или по кнопке
- короткая анимированная заставка
- громкость музыки и звуков, вибрация (вкл/выкл)
- партия и рекорд сохраняются
- все звуки и графика создаются кодом; без рекламы, покупок и доступа в интернет

## Запуск на компьютере

```
cargo run --release
```

## Версия для браузера

Вся игра в одном файле `dist/Kubiko.html`: открывается двойным щелчком, работает без интернета,
правила и раздача фигур те же, это тот же код на Rust, собранный в WebAssembly.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
python tools/make_web.py   # нужен Pillow
```

## Telegram

Та же страница умеет работать мини-приложением Telegram: сохраняет игру в хранилище Telegram
(она продолжается на другом устройстве), вибрирует и на iPhone, берёт язык из Telegram.
Страницу нужно выложить по адресу с https, а потом подключить к боту:

```
KUBIKO_BOT_TOKEN=... python tools/telegram.py https://адрес/страницы/
```

Токен бота в репозиторий не попадает.
Выложенная страница — ветка `gh-pages`: это `dist/Kubiko.html` под именем `index.html`.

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

## Иконка

Перед релизом: описать версию в `CHANGELOG.md`, собрать обе версии, запустить `python tools/release.py`
и приложить к релизу `update.txt` — по нему игра узнаёт об обновлении.

Все иконки создаются скриптом `python tools/make_icon.py` (нужен Pillow).
