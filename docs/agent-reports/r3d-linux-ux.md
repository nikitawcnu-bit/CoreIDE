# R3D — Linux: ожидания пользователей и пакетирование

Дата: 2026-04-06  
Статус: отчёт (код не менялся)  
Область: `CoreIDE` desktop (Rust/eframe/egui), релизный контур, сопутствующий `corepair-server`.

## 1) Контекст (факты из репозитория)

- Desktop-приложение: один бинарник `coreide` (`Cargo.toml`: name=`coreide`, version=`0.1.0`, edition 2021). UI-стек: `eframe/egui 0.31`, диалоги файлов: `rfd 0.15`, подсветка: `syntect 5`.
- Точка входа: `src/main.rs` (`NativeOptions`, заголовок окна `CoreIDE`, размер 1400x900, min 980x640).
- Текущие таргеты в документации: Windows / Linux / Android companion (`README.md`, `docs/PRODUCT_SPEC.md`).
- Linux-релиз в CI: `.github/workflows/release.yml` собирает `x86_64-unknown-linux-gnu` на `ubuntu-latest`, кладёт сырой бинарник `CoreIDE-linux-x64` и `*.sha256` в release.
- Linux build deps в CI: `pkg-config`, `libgtk-3-dev`, `libxcb-render0-dev`, `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libxkbcommon-dev`, `libssl-dev`.
- Packaging-артефактов в репозитории нет: нет `.desktop`, AppStream/metainfo, иконок PNG/ICO/ICNS для установки, `debian/`, rpm spec, Flatpak manifest, AppImage scripts, Nix, snapcraft, man page, install-скрипта.
- Ассеты: только `assets/icon.svg` (и web-иконки в `docs/`).
- Лицензия в метаданных расходится: `README.md`/docs указывают Apache-2.0, `Cargo.toml` указывает `license = "MIT"`, `LICENSE` в корне — Apache-2.0. Для дистрибутивных пакетов это блокер метаданных.

## 2) Что ожидает Linux-пользователь (базовые ожидания)

### Установка и обновление
- Понятный способ установки под свой дистрибутив: хотя бы tarball + checksums (уже есть), желательно нативный пакет (`.deb`/`.rpm`) и/или универсальный формат (AppImage/Flatpak).
- Предсказуемое имя команды (`coreide`) и стабильное расположение бинарника (`/usr/bin/coreide` или внутри контейнера пакета).
- Обновления без ручной «распаковки поверх»: через пакетный менеджер/центр приложений или замену AppImage с сохранением настроек.
- Проверяемая целостность (SHA256 уже публикуется — это плюс).

### Интеграция с рабочим столом
- Пункт в меню приложений (категория Development/IDE/TextEditor), корректное имя/иконка.
- Запуск из терминала по имени `coreide` и из лаунчера.
- Корректный `StartupWMClass`/WMClass (чтобы иконка не «отлипала» в доке).
- Ассоциации с текстовыми файлами/проектами — опционально, но без агрессивного перехвата.
- Иконки нескольких размеров (SVG + PNG 16/32/48/128/256/512) или корректная установка SVG по теме.

### Поведение приложения
- Нативные диалоги открытия/сохранения; работа с порталами в sandboxed-средах.
- Уважение к системной теме/шрифтам/масштабированию (HiDPI), корректный ввод (IME) — важно для интернациональных пользователей.
- Отсутствие лишних телеметрий/сетевых запросов по умолчанию (local-first позиционирование).
- Читаемые логи и предсказуемый путь конфигурации.

### Файловая система и права
- Настройки/кэш/данные по XDG Base Directory:
  - config: `$XDG_CONFIG_HOME/coreide/` (обычно `~/.config/coreide/`)
  - data/state: `$XDG_DATA_HOME/coreide/`
  - cache: `$XDG_CACHE_HOME/coreide/`
- Не писать в текущую рабочую директорию и не требовать root.
- Корректная работа с пробелами/Unicode в путях, скрытыми файлами (`.`), symlink, правами только для чтения, сетевыми/монтированными ФС.

### Совместимость графического стека
- Работа под X11 и Wayland (включая GNOME Wayland, KDE Wayland, sway/hyprland-окружения).
- Понятное поведение при отсутствии GPU-ускорения/нестандартном GL (сообщение об ошибке, а не молчаливый краш).
- Корректный clipboard/drag&drop (когда появится) под Wayland.

## 3) Текущее состояние vs ожидания (разрывы)

### Критичные для Linux UX
1. **Путь настроек не XDG-совместимый (факт).** `src/main.rs` (`settings_path()`): берёт `%APPDATA%/CoreIDE/settings.json` (Windows), иначе `%USERPROFILE%/.coreide/settings.json`, иначе `coreide_settings.json` в текущей директории. Переменная `HOME` и XDG не используются. На Linux при обычном окружении (есть `HOME`, нет `USERPROFILE`) настройки попадут в `./coreide_settings.json` (текущая папка) — неожиданный «мусор» в проектных каталогах и потеря настроек при запуске из другого места.
2. **Нет desktop-интеграции.** Нет `.desktop` файла, нет установки иконки, нет AppStream metainfo. После ручной установки бинарника приложение не появляется в меню/поиске.
3. **Только сырой бинарник в релизе.** `CoreIDE-linux-x64` без установщика/пакета/инструкции по зависимостям runtime. Пользователь не знает, какие shared libs нужны.
4. **Нет документации по Linux runtime-зависимостям.** В CI ставятся dev-пакеты для сборки, но пользователю релизного бинарника это не помогает. Для eframe/winit/rfd/glow на Linux обычно нужны runtime-библиотеки GTK3, GL/EGL, xkbcommon, fontconfig/dbus (в зависимости от фич/окружения).
5. **Непрозрачный графический backend.** Не зафиксировано/не задокументировано, как запускать под Wayland/X11, есть ли fallback. Для egui/winit это частый источник «не стартует / чёрное окно / нет ввода».

### Важные для дистрибуции
6. **Лицензионный дрейф метаданных.** `Cargo.toml` = MIT, `LICENSE`/README = Apache-2.0. Пакетировщики Debian/Fedora/AUR не примут пакет без однозначной лицензии.
7. **Имя/брендинг артефакта не нормализовано для Linux.** Файл релиза `CoreIDE-linux-x64` (с заглавными буквами, без суффикса версии/архитектуры в стандартном формате). Внутри ожидается команда `coreide` (по Cargo package name).
8. **Нет версии в имени tarball/пакета.** Нет `coreide-v0.1.0-linux-x86_64.tar.gz` (или аналог), нет changelog/release notes шаблона для Linux.
9. **Нет AppArmor/SELinux/portal notes.** Для sandboxed форматов (Flatpak) и корпоративных Linux-сред нужны явные ожидания по доступу к домашним каталогам/файловой системе.

### Для corepair-server (сопутствующе)
10. **Нет systemd unit/пример службы.** Сервер слушает `0.0.0.0:8787` (`corepair-server`), но нет unit-файла, пользователя службы, инструкций по firewall (`ufw`/`firewalld`), реверс-прокси/TLS.
11. **Нет Docker/контейнерного рецепта.** Для self-host на Linux это типичный путь установки.

## 4) Рекомендации по пакетированию (приоритет)

### P0 — минимум для «настоящего» Linux-релиза
- Публиковать **tarball** вместо/вместе с голым бинарником: `coreide-<version>-linux-x86_64.tar.gz` со структурой:
  - `coreide` (bin)
  - `LICENSE`
  - `README.md` (или короткий `README-linux.txt`)
  - `assets/icon.svg` (или `icons/hicolor/...`)
  - `packaging/linux/coreide.desktop` (если есть)
- Добавить `SHA256SUMS` (уже есть) и инструкцию проверки.
- В release notes явно указать: архитектура, требуемые runtime-зависимости, команда запуска, где лежат настройки.

### P1 — нативные пакеты
- **.deb (Debian/Ubuntu)**: через `cargo-deb` или ручной packaging.
  - Depends (примерно, уточнить по фактической линковке): `libgtk-3-0`, `libxcb-render0`, `libxcb-shape0`, `libxcb-xfixes0`, `libxkbcommon0`, `libssl3`/`libssl1.1` (зависит от линковки), `libgl1`.
  - Установить desktop file + icon + doc.
- **.rpm (Fedora/RHEL/openSUSE)**: `cargo-generate-rpm` или spec.
- **AUR (Arch)**: `-bin` пакет, подтягивающий tarball/release asset + sha256.

### P1 — универсальные форматы
- **AppImage**: хороший быстрый путь для «скачал и запустил» без root. Нужно проверить bundling GTK/GL зависимостей и работу файловых диалогов.
- **Flatpak** (Flathub-потенциал): сильная изоляция, но потребует:
  - manifest,
  - доступ к домашним файлам (portal/`--filesystem=home` или более узкий),
  - проверку `rfd`/порталов,
  - корректный XDG config/data.

### P2 — экосистемные
- Nix package/flake.
- Snap (опционально; есть ограничения по UX и доступу к ФС).

## 5) Desktop-интеграция (что добавить в репозиторий)

Рекомендуемые файлы (не реализовано сейчас, только план):

- `packaging/linux/coreide.desktop`
  - `Name=CoreIDE`
  - `Comment=Fast local-first IDE`
  - `Exec=coreide %F`
  - `Icon=coreide`
  - `Terminal=false`
  - `Type=Application`
  - `Categories=Development;IDE;TextEditor;`
  - `StartupNotify=true`
  - `MimeType=text/plain;text/x-rust;...` (осторожно, без перехвата всего)
- Иконки: установить SVG в `hicolor/scalable/apps/coreide.svg` + PNG fallback-набор.
- `packaging/linux/io.coreide.CoreIDE.metainfo.xml` (AppStream): id, summary, screenshots, releases, license, content_rating.
- Man page (`coreide.1`) или хотя бы `--help/--version` CLI (сейчас desktop GUI app; CLI flags не видны в `main.rs`).

## 6) Файловые пути и XDG (Linux-специфично)

Текущее:
- Настройки: `settings_path()` в `src/main.rs` фактически Windows-ориентирован (`APPDATA`/`USERPROFILE`) и fallback в текущую директорию.
- Recent files хранятся абсолютными строками путей внутри settings.
- Логов/кэша выделенных путей нет (кэш подсветки in-memory).

Ожидание Linux:
- Config: `$XDG_CONFIG_HOME/coreide/settings.json`.
- Cache (если появится): `$XDG_CACHE_HOME/coreide/` (например, индекс/кэш подсветки на диск — только если нужно).
- Data/State: `$XDG_DATA_HOME/coreide/` (сессии, recent projects, если отделять от config).
- Уважать `XDG_CONFIG_HOME` при пустом/нестандартном значении.
- Миграция со старого пути (если появится фикс) без потери настроек.

Риск текущего поведения:
- запуск из `/tmp` или из чужого репозитория создаёт `coreide_settings.json` в неожиданных местах;
- при запуске через лаунчер рабочая директория может быть `$HOME` или `/` — настройки «теряются/прыгают».

## 7) Wayland/X11, графика, шрифты, ввод

- Стек `eframe 0.31` (winit + glow) обычно работает на X11/Wayland, но фактическое поведение зависит от включённых фич winit и окружения. В репозитории нет явной документации/матрицы проверок.
- Что нужно проверить/задокументировать:
  - X11 (GNOME/KDE/Xfce/i3)
  - Wayland (GNOME, KDE Plasma, wlroots-based)
  - HiDPI (scale factor 1.25/1.5/2.0, дробное масштабирование)
  - IME/раскладки (русская/английская, Ctrl+P/Ctrl+S под разными раскладками)
  - Системные шрифты/моноширинный fallback (кириллица, символы UI)
  - Открытие диалогов `rfd` под Wayland portal (`xdg-desktop-portal-*`)
- Для песоченных пакетов (Flatpak) порталы обязательны; иначе open/save dialogs могут не работать.

## 8) Права, безопасность, sandbox

- Приложение local-first: по умолчанию не должно требовать сеть.
- CorePair-связь — отдельный опциональный контур; в desktop сейчас сетевого клиента нет (по архитектурным заметкам), это снижает поверхность.
- Для Flatpak: минимальные permissions, предпочтительно portals + ограниченный доступ к файлам.
- Не запускать от root; не устанавливать setuid.
- Для `corepair-server`: отдельный system user, `ProtectSystem`, `ProtectHome`, явный bind address/порт, firewall.

## 9) Ожидаемая структура Linux-поставки (рекомендация)

```text
coreide-0.1.0-linux-x86_64/
├── bin/coreide                     # или coreide в корне + инструкция
├── LICENSE
├── README-linux.txt
└── share/
    ├── applications/coreide.desktop
    ├── icons/hicolor/scalable/apps/coreide.svg
    └── metainfo/io.coreide.CoreIDE.metainfo.xml
```

Минимальная команда установки пользователем (для tarball):
```bash
tar -xzf coreide-0.1.0-linux-x86_64.tar.gz
install -Dm755 coreide ~/.local/bin/coreide
install -Dm644 packaging/linux/coreide.desktop ~/.local/share/applications/coreide.desktop
install -Dm644 assets/icon.svg ~/.local/share/icons/hicolor/scalable/apps/coreide.svg
```

(Точный путь внутри tarball — после реализации packaging.)

## 10) Чеклист приёмки Linux-релиза (QA/packaging)

- [ ] Бинарник запускается на чистой Ubuntu LTS / Fedora / Arch (указаны версии).
- [ ] `--version`/`--help` или хотя бы понятная ошибка при неверных аргументах (по продукт-решению).
- [ ] Настройки сохраняются в XDG config и переживают запуск из другой директории.
- [ ] Открытие/сохранение файла работает (X11 и Wayland; Flatpak — через portal).
- [ ] Иконка и пункт меню корректны после установки пакета.
- [ ] HiDPI: UI не размыт/не микроскопический.
- [ ] Русский/Unicode путь и содержимое файла открываются и сохраняются.
- [ ] Нет записи в CWD.
- [ ] SHA256 совпадает.
- [ ] Лицензия в пакете совпадает с `LICENSE`.

## 11) Риски

- **Высокий:** потеря/«пропажа» настроек на Linux из-за не-XDG пути (реальный текущий дефект поведения).
- **Высокий:** низкая доверяемость установки из-за расхождения лицензии в метаданных.
- **Средний:** «не запускается» на части дистрибутивов из-за отсутствия runtime deps / GL/Wayland нюансов.
- **Средний:** отказ порталов в Flatpak/sandbox => не работают open/save.
- **Низкий/средний:** конфликт имени бинарника/desktop id при будущих пакетах.

## 12) Рекомендуемый порядок работ (без кода в этом отчёте)

1. Зафиксировать каноническую лицензию (Apache-2.0 или MIT) во всех метаданных.
2. Исправить путь настроек на XDG (с fallback/migration) — критично для Linux UX.
3. Добавить `packaging/linux/` (desktop file, metainfo, иконки, install layout).
4. Перевести release workflow на tarball + нормальные имена артефактов.
5. Добавить `.deb`/AppImage как первый внешний канал.
6. Задокументировать runtime deps и матрицу Wayland/X11.
7. Для corepair-server: systemd unit + пример reverse-proxy/TLS.

## TEAM_NOTES

- Linux-релиз сейчас = сырой `CoreIDE-linux-x64` без desktop-интеграции и без runtime-инструкций.
- Главный Linux UX-баг по факту кода: `settings_path()` не использует `HOME/XDG`, на Linux настройки могут уходить в `coreide_settings.json` в текущей директории.
- Перед пакетированием нужно выровнять лицензию (`Cargo.toml` MIT vs `LICENSE` Apache-2.0).
- Для «ожидаемого» Linux-опыта минимально нужны: tarball с правильной структурой, `.desktop` + иконки, XDG-пути, проверка Wayland/X11/HiDPI.
- CorePair server для Linux-установок потребует systemd unit и firewall/TLS-гайд (отдельно от desktop packaging).
