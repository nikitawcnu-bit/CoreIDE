# R3E — Матрица установки и запуска по платформам

Дата: 2026-12-24  
Статус: report-only (код не менялся, git-команды не запускались)  
Основание: `README.md`, `docs/ARCHITECTURE.md`, `docs/PRODUCT_SPEC.md`, `corepair-server/README.md`, `android/README.md`, `.github/workflows/release.yml`, `Cargo.toml`, `corepair-server/Cargo.toml`.

## 1. Область и честные оговорки

Матрица покрывает **текущий** способ запуска из исходников и артефакты CI. В репозитории **нет** installer/DMG/AppImage/Store-пакетов, Dockerfile и скриптов one-click setup.

| Компонент | Что это | Статус запуска |
|---|---|---|
| CoreIDE Desktop | Нативное desktop-приложение (Rust, `eframe/egui`) | Основной рабочий MVP; запуск из исходников / релизный бинарник |
| CorePair Server | Backend для auth/pairing/agents/MCP/mobile web (Rust, `axum`) | MVP/skeleton; запуск из исходников |
| Mobile Web | Статическая веб-страница `/mobile`, отдаётся CorePair server | MVP для ручной проверки; нужен запущенный CorePair |
| Android Companion | Отдельное Android-приложение (Kotlin, Jetpack Compose) | MVP/skeleton; сборка через Gradle/Android Studio |

**Ограничения, влияющие на запуск:**
- CorePair хранит состояние **в памяти** (перезапуск очищает пользователей/сессии/агентов/pair-коды).
- Local auth — dev-fallback (без полноценной password policy/recovery); Supabase опционален.
- Android по умолчанию использует `http://` (cleartext) для локальной разработки; для реального устройства нужен доступ по LAN.
- В `android/` в репозитории нет `gradlew`/`gradle-wrapper.jar` (есть только `gradle/wrapper/gradle-wrapper.properties`), поэтому нужен системный Gradle или генерация wrapper локально.

## 2. Матрица поддержки платформ

| Платформа | CoreIDE Desktop | CorePair Server | Mobile Web (клиент) | Android Companion | Уровень поддержки (по репо/CI) |
|---|---:|---:|---:|---:|---|
| Windows 10/11 x64 | ✅ | ✅ | ✅ (браузер) | ⚠️ сборка APK возможна, запуск на Android | Desktop: официальный (CI release `x86_64-pc-windows-msvc`) |
| Linux x64 (Ubuntu/Debian-подобный) | ✅ | ✅ | ✅ (браузер) | ⚠️ сборка APK возможна | Desktop: официальный (CI release `x86_64-unknown-linux-gnu`) |
| macOS (Intel/Apple Silicon) | ⚠️ | ✅ | ✅ (браузер) | ⚠️ сборка APK возможна | Не в CI/README release-матрице; Rust-сборка вероятна, но **не верифицировано** |
| Android 8+ устройство/эмулятор | ❌ | ❌ (не целевая платформа) | ✅ (браузер, как клиент к CorePair) | ✅ | Companion: MVP/skeleton (CI собирает debug APK best-effort) |
| iOS / iPadOS | ❌ | ❌ | ⚠️ (браузер, не проверялось) | ❌ | Не заявлено |

Легенда: ✅ поддерживается/ожидается по текущим docs/CI; ⚠️ возможно, но не подтверждено CI/доками; ❌ не целевой сценарий.

## 3. Предпосылки (по компонентам)

| Компонент | Windows | Linux | macOS | Android |
|---|---|---|---|---|
| CoreIDE Desktop | Rust stable (`rustup`), MSVC Build Tools (обычно требуется для toolchain MSVC), GPU/драйвер с поддержкой окна (eframe/winit) | Rust stable + системные пакеты: `pkg-config libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev` | Rust stable; Xcode Command Line Tools (ожидаемо для компиляции), GUI-среда | Н/Д |
| CorePair Server | Rust stable; свободный порт `8787` (или `COREPAIR_PORT`) | То же | То же | Н/Д |
| Mobile Web | Запущенный CorePair + современный браузер | То же | То же | Тот же браузер на телефоне; сеть до ПК |
| Android Companion | Для сборки: Android Studio / Android SDK Platform 34 + Build-Tools 34.0.0 + JDK 17 + Gradle 8.7 (или совместимый) | То же | То же | Для запуска: Android-устройство/эмулятор; URL CorePair |

## 4. Установка и запуск — CoreIDE Desktop

### 4.1 Windows (официальный путь)

**Предпосылки:** установлен Rust stable.

```powershell
git clone https://github.com/Arescoreadmin/CoreIDE.git
cd CoreIDE
cargo run
```

Release-сборка:

```powershell
cargo build --release
# бинарник: target\release\coreide.exe
```

**CI-артефакт (релизный):** `CoreIDE-windows-x64.exe` (+ `.sha256`), target `x86_64-pc-windows-msvc`.

### 4.2 Linux x64 (официальный путь)

**Предпосылки:** Rust stable + системные зависимости (как в CI).

```bash
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  pkg-config libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libssl-dev

git clone https://github.com/Arescoreadmin/CoreIDE.git
cd CoreIDE
cargo run
```

Release-сборка:

```bash
cargo build --release
# бинарник: target/release/coreide
```

**CI-артефакт (релизный):** `CoreIDE-linux-x64` (+ `.sha256`), target `x86_64-unknown-linux-gnu`.

### 4.3 macOS (best-effort, не в CI)

```bash
# требуется Rust stable (rustup) и инструменты компиляции Xcode CLT
git clone https://github.com/Arescoreadmin/CoreIDE.git
cd CoreIDE
cargo run
```

**Риск:** платформа не заявлена в README/CI release matrix; возможны проблемы со сборкой/GUI-зависимостями. Перед обещанием поддержки нужен ручной smoke.

### 4.4 Проверка успешного запуска Desktop

- Окно CoreIDE открывается (eframe/egui).
- Видны редактор/панели (Explorer/Editor/Settings/терминальная панель-заглушка — по текущему MVP).
- Базовые действия: открыть папку/файл, редактировать, сохранить, поиск, command palette (см. README/продуктовые доки).

## 5. Установка и запуск — CorePair Server

Работает одинаково на Windows/Linux/macOS (Rust).

### 5.1 Запуск (локальный dev, без Supabase)

```bash
cd corepair-server
cargo run
```

Windows PowerShell (эквивалент):

```powershell
cd corepair-server
cargo run
```

По умолчанию слушает `0.0.0.0:8787`.

### 5.2 Проверка

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

Ожидаемо: JSON со статусом/uptime/auth mode (`/health`) и метаданными эндпоинтов (`/info`).

### 5.3 Полезные эндпоинты

| Назначение | URL |
|---|---|
| Health | `http://127.0.0.1:8787/health` |
| Info | `http://127.0.0.1:8787/info` |
| Mobile web | `http://127.0.0.1:8787/mobile` |
| MCP (JSON-RPC) | `http://127.0.0.1:8787/mcp` |
| WebSocket (stub) | `ws://127.0.0.1:8787/ws` |

### 5.4 Конфигурация окружения

| Переменная | Назначение | Default / пример |
|---|---|---|
| `COREPAIR_PORT` | HTTP-порт | `8787` |
| `RUST_LOG` | Фильтр логов tracing | `info,tower_http=info,axum::rejection=trace,corepair_server=debug` |
| `COREPAIR_CORS_ORIGINS` | CSV whitelist origins | не задан → permissive `*` |
| `SUPABASE_URL` | URL проекта Supabase (включает Supabase auth mode) | `https://<project>.supabase.co` |
| `SUPABASE_ANON_KEY` | anon/publishable key | `<key>` |

Пример включения Supabase (PowerShell):

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
cd corepair-server
cargo run
```

Пример (bash):

```bash
export SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
export SUPABASE_ANON_KEY="YOUR_ANON_KEY"
export COREPAIR_PORT="8787"
cd corepair-server
cargo run
```

Если `SUPABASE_URL`/`SUPABASE_ANON_KEY` не заданы, сервер работает в local in-memory auth режиме.

## 6. Запуск — Mobile Web (`/mobile`)

Mobile Web — это не отдельный билд, а страница, отдаваемая CorePair.

| Сценарий | Как открыть | Предусловия |
|---|---|---|
| Локально на той же машине | `http://127.0.0.1:8787/mobile` | CorePair запущен |
| Телефон в той же LAN | `http://<LAN_IP_ПК>:8787/mobile` | CorePair запущен на `0.0.0.0:8787`; телефон и ПК в одной сети; firewall пропускает порт |
| Android-эмулятор (к хосту) | `http://10.0.2.2:8787/mobile` | CorePair запущен на хост-машине |

**Smoke-проверка:** страница открывается, видны блоки connect/auth/pairing/agents/MCP (по текущему UI), запрос к `/health` проходит.

## 7. Установка и запуск — Android Companion

### 7.1 Вариант A: Android Studio (рекомендуется)

1. Открыть папку `android/` в Android Studio.
2. Дождаться Gradle Sync.
3. Установить/проверить SDK Platform 34 и Build-Tools 34.0.0, JDK 17.
4. Запустить конфигурацию `app` на эмуляторе или устройстве.

### 7.2 Вариант B: CLI-сборка debug APK

В репозитории нет committed `gradlew`/`gradlew.bat`/wrapper JAR, поэтому базовый путь — системный Gradle (как в CI):

```bash
cd android
gradle assembleDebug
```

Если локально есть wrapper, допустим `./gradlew assembleDebug` (см. `android/README.md`).

**Выходной APK:** `android/app/build/outputs/apk/debug/app-debug.apk` (CI также копирует как `CoreIDE-android-debug.apk`).

### 7.3 Настройка URL сервера на устройстве

| Среда запуска Android | URL CorePair |
|---|---|
| Эмулятор Android Studio | `http://10.0.2.2:8787` (default в приложении) |
| Физическое устройство в LAN | `http://<LAN_IP_ПК>:8787` |
| Локальный сервер на том же хосте (desktop) | `http://127.0.0.1:8787` |

**Сетевые условия для физического устройства:** один Wi-Fi/LAN, открыт входящий порт 8787 на ПК, CorePair слушает `0.0.0.0`.

### 7.4 Smoke-проверка Android

- Экран Connect: health/config читаются, auth mode отображается.
- Register/Login/Me/Logout работают против выбранного CorePair.
- Pairing: создаётся device code, статус поллится; confirm выполняется через `/mobile` или API (отдельный шаг).
- Agents: список агентов загружается после подтверждения pairing.

## 8. Быстрый выбор пути запуска (практика)

| Цель | Минимальный путь |
|---|---|
| Попробовать редактор локально | Windows/Linux: `cargo run` в корне репо |
| Проверить backend/API | `cd corepair-server && cargo run` + `curl /health` |
| Проверить pairing/MCP без Android-сборки | CorePair + открыть `/mobile` в браузере |
| Проверить Android companion | CorePair на ПК + Android Studio запуск `android/` (URL `10.0.2.2:8787` для эмулятора) |
| Получить готовые бинарники | GitHub Actions artifacts / Releases по тегу `v*` (desktop обязателен, Android APK best-effort) |

## 9. Известные платформенные риски / блокеры

- **Linux desktop:** без GTK/XCB/xkbcommon dev-пакетов сборка eframe/winit не пройдёт.
- **Windows desktop:** нужен корректный Rust toolchain (MSVC); при проблемах линковки проверить Visual Studio Build Tools.
- **macOS:** отсутствие CI-подтверждения; считать экспериментальным до smoke-прогона.
- **Android:** нет wrapper-скриптов в репо; manifest разрешает cleartext HTTP (dev-only); для реального девайса типовая ошибка — неверный URL (`127.0.0.1` вместо LAN IP).
- **CorePair:** in-memory storage и local-auth fallback не подходят для production; CORS по умолчанию permissive.
- **Сеть/LAN:** firewall/изоляция Wi-Fi клиентов часто ломает связку телефон ↔ CorePair.

## 10. Источники истины (для обновления матрицы)

- `README.md` — пользовательский quick start и компоненты.
- `.github/workflows/release.yml` — фактическая release-матрица (Windows/Linux desktop, Android debug APK).
- `corepair-server/README.md`, `corepair-server/.env.example` — env/эндпоинты/ограничения.
- `android/README.md` — требования SDK/JDK/Gradle, URL, команды сборки.
- `docs/ARCHITECTURE.md`, `docs/PRODUCT_SPEC.md` — платформенные намерения и границы MVP.
