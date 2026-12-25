<div align="center">

<img src="assets/icon.svg" width="120" alt="CoreIDE logo" />

# CoreIDE

**Лёгкая desktop IDE на Rust + egui, с отдельным слоем CorePair для pairing, агентов и mobile-компаньона**

[![Build / Release](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/release.yml/badge.svg)](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/release.yml)
[![Android](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/android.yml/badge.svg)](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/android.yml)
[![Pages](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/pages.yml/badge.svg)](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/nikitawcnu-bit/CoreIDE?display_name=tag&label=release)](https://github.com/nikitawcnu-bit/CoreIDE/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Changelog](https://img.shields.io/badge/changelog-docs%2FCHANGELOG.md-informational)](docs/CHANGELOG.md)

[Превью](docs/index.html#preview) • [Mockup](docs/mockup.html) • [Спецификация](docs/PRODUCT_SPEC.md) • [Архитектура](docs/ARCHITECTURE.md) • [CorePair](docs/COREPAIR.md) • [Changelog](docs/CHANGELOG.md) • [Contributing](CONTRIBUTING.md) • [Security](SECURITY.md) • [License](LICENSE)

</div>

---

## Что это

**CoreIDE** — local-first desktop-среда для работы с кодом и проектами на Rust. Основная идея: быстрый нативный desktop на `eframe/egui` и отдельный backend-слой **CorePair** для pairing, агентов и мобильного companion-приложения.

Это не «ещё одна тяжёлая IDE» и не обёртка поверх чужого движка. Desktop-приложение работает локально; сеть подключается только там, где она действительно нужна (auth, pairing, heartbeat агентов, MCP).

## Спецификация и архитектура

- [docs/PRODUCT_SPEC.md](docs/PRODUCT_SPEC.md) — продуктовая спецификация (цели, MVP, статус, roadmap)
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — архитектура компонентов и технические границы

## Скриншоты

![Превью интерфейса CoreIDE — редактор кода, дерево проекта и встроенный терминал](docs/screenshots/coreide-preview.svg)

- **Живой preview (лендинг, GitHub Pages):** [docs/index.html#preview](docs/index.html#preview)
- **UI-мокап (статичный HTML):** [docs/mockup.html](docs/mockup.html)
- **Реальные скриншоты:** будут добавляться в [`docs/screenshots/`](docs/screenshots/) (см. [`docs/screenshots/README.md`](docs/screenshots/README.md)).

<!-- Пример: положить PNG в docs/screenshots/ и вставить сюда markdown-изображения (alt + относительный путь). -->

> Пока реальных скриншотов в репозитории нет — используйте preview/mockup выше как актуальную визуальную референцию.

## Сборка и запуск

### Требования

- Rust toolchain (stable)
- Для Android companion: Android Studio / Android SDK + JDK 17

### Desktop (из исходников)

```bash
git clone https://github.com/nikitawcnu-bit/CoreIDE.git
cd CoreIDE
cargo run
```

Сборка release-версии:

```bash
cargo build --release
```

Готовый бинарник будет в `target/release/` (`coreide` / `coreide.exe`).

### В самом IDE

- **Поиск по проекту:** `Ctrl+Shift+F` (команда `Поиск по проекту` / project search).
- **Сборка и запуск проекта:** команды `Сборка проекта` (`cargo build`) и `Запуск проекта` (`cargo run`) доступны из интерфейса (command palette / панель запуска). Выполнение идёт в контексте открытой папки проекта.

## Структура репозитория

```text
CoreIDE/
├── src/                 # Desktop-приложение CoreIDE (Rust, eframe/egui)
│   ├── main.rs          # Точка входа и основная логика UI/редактора
│   └── theme.rs         # Тема и визуальные константы
├── assets/              # Иконки и графические ресурсы
├── corepair-server/     # CorePair backend (Rust, axum): auth, pairing, MCP, /mobile
├── android/             # Android companion-приложение (Kotlin + Jetpack Compose)
├── docs/                # Документация, архитектура, брендинг, preview/mockup сайта
├── .github/workflows/   # CI: release, Android debug APK, GitHub Pages
├── Cargo.toml           # Манифест desktop-приложения
└── LICENSE              # Apache-2.0
```

## CorePair (server + mobile + Android)

**CorePair** — отдельный backend-слой CoreIDE. Он отвечает за подключение устройств и агентов, а не за сам desktop-редактор.

### Что есть в MVP

- **Auth** (`/api/v1/auth/*`): режим `supabase` (через GoTrue) или локальный in-memory fallback для разработки.
- **Pairing flow**: создание device-code, подтверждение user-code, polling статуса.
- **Агенты**: список, получение, heartbeat, revoke/delete.
- **MCP JSON-RPC** (`/mcp`): набор tools (`ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`).
- **Mobile web UI** (`/mobile`): лёгкая страница для ручной проверки подключений и pairing.
- **WebSocket** (`/ws`): базовый hello/ack/ping (stub).

### Запуск CorePair server

```bash
cd corepair-server
cargo run
```

По умолчанию сервер слушает `0.0.0.0:8787`.

Проверка:

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

Полезные адреса:

- Health: `http://127.0.0.1:8787/health`
- Info: `http://127.0.0.1:8787/info`
- Mobile web: `http://127.0.0.1:8787/mobile`
- MCP: `http://127.0.0.1:8787/mcp`
- WebSocket: `ws://127.0.0.1:8787/ws`

### Android companion

Android-приложение в `android/` — лёгкий companion для CorePair (это не полная мобильная версия IDE).

Сейчас умеет:
- подключаться к CorePair server и проверять `/health` + auth config;
- регистрировать/авторизовать пользователя (через API CorePair);
- создавать pairing code и проверять статус привязки;
- показывать список агентов и обновлять статистику.

Запуск: открыть `android/` в Android Studio, выполнить Gradle Sync и запустить конфигурацию `app`.

Подробно: [android/README.md](android/README.md) и [corepair-server/README.md](corepair-server/README.md)

## Безопасность и приватность

- **Local-first по умолчанию:** CoreIDE работает локально; сетевые вызовы используются только для функций, которым они нужны (например, auth/pairing/heartbeat/MCP в связке с CorePair).
- **Телеметрии нет:** в репозитории нет встроенной аналитики/телеметрии «по умолчанию».
- **Честный статус:** CorePair сейчас находится в MVP-стадии (часть хранения in-memory, ограничения безопасности описаны в документации CorePair).
- **Политики и детали:**
  - [SECURITY.md](SECURITY.md) — как сообщать об уязвимостях
  - [docs/PRIVACY.md](docs/PRIVACY.md) — заметки о приватности
  - [CONTRIBUTING.md](CONTRIBUTING.md) — как вносить изменения
  - [corepair-server/README.md](corepair-server/README.md#ограничения-текущие) — текущие ограничения CorePair

## Документация

- [docs/PRODUCT_SPEC.md](docs/PRODUCT_SPEC.md) — продуктовая спецификация и roadmap
- [docs/CHANGELOG.md](docs/CHANGELOG.md) — журнал изменений
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — архитектура
- [docs/COREPAIR.md](docs/COREPAIR.md) — CorePair API/протоколы
- [docs/PRIVACY.md](docs/PRIVACY.md) — приватность
- [docs/BRAND.md](docs/BRAND.md) — бренд
- [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) — дизайн-система
- [docs/UI_LAYOUT.md](docs/UI_LAYOUT.md) — layout/UI заметки
- [docs/EDITOR_UX.md](docs/EDITOR_UX.md) — UX редактора
- [docs/TEAM_NOTES.md](docs/TEAM_NOTES.md) — заметки команды
- [docs/index.html](docs/index.html) — лендинг/превью (GitHub Pages)
- [docs/mockup.html](docs/mockup.html) — UI mockup
- [CONTRIBUTING.md](CONTRIBUTING.md) — как контрибьютить
- [SECURITY.md](SECURITY.md) — политика безопасности
- [LICENSE](LICENSE) — лицензия (Apache-2.0)

## CI / Релизы

В репозитории настроены GitHub Actions workflows:

- **Release** (`.github/workflows/release.yml`) — сборка desktop-бинарников для Windows и Linux по тегу `v*` или вручную (`workflow_dispatch`), также сборка Android debug APK (best-effort) и публикация GitHub Release по тегу.
- **Android Debug APK** (`.github/workflows/android.yml`) — отдельная сборка debug APK по изменениям в `android/` или по ручному запуску.
- **Deploy Pages** (`.github/workflows/pages.yml`) — публикация содержимого `docs/` в GitHub Pages по пушу в `main`.

Артефакты и релизы: [GitHub Actions](https://github.com/nikitawcnu-bit/CoreIDE/actions) • [Releases](https://github.com/nikitawcnu-bit/CoreIDE/releases).

## Статус проекта (честно)

Проект в активной ранней разработке. Базовый каркас уже полезен для ручной работы, но это ещё не «готовая IDE».

**Что уже есть:**
- Desktop CoreIDE на Rust (`eframe/egui`): редактор с вкладками, открытие/сохранение файлов, подсветка синтаксиса (`syntect`), поиск по текущему файлу, command palette, базовые настройки и локальное сохранение состояний.
- CorePair server (MVP): auth, pairing, список агентов, MCP endpoint, mobile web-страница `/mobile`.
- Android companion (MVP): подключение к CorePair, auth, pairing, просмотр агентов.
- Документация и CI workflows для release/pages/android.

**Чего ещё нет / не готово:**
- Полноценная LSP-интеграция, отладчик, встроенный терминал и Git UI в одном цельном рабочем потоке.
- Надёжная персистентность CorePair (сейчас in-memory), production-hardening (RBAC/policy/rate limits/audit/TLS-профиль).
- Реальный realtime-поток поверх WebSocket (сейчас stub).
- Глубокая интеграция Desktop ↔ CorePair в основной пользовательский сценарий.
- Автоматические тесты и проверенный UX на уровне стабильного продукта.

## Лицензия

Проект распространяется по лицензии Apache-2.0. См. [LICENSE](LICENSE).
