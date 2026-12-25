<div align="center">

<img src="assets/icon.svg" width="120" alt="CoreIDE logo" />

# CoreIDE

**Лёгкая desktop IDE на Rust + egui, с отдельным слоем CorePair для pairing, агентов и mobile-компаньона**

[![Build / Release](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/release.yml/badge.svg)](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/release.yml)
[![Android](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/android.yml/badge.svg)](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/android.yml)
[![Pages](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/pages.yml/badge.svg)](https://github.com/nikitawcnu-bit/CoreIDE/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/nikitawcnu-bit/CoreIDE?display_name=tag&label=release)](https://github.com/nikitawcnu-bit/CoreIDE/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/LICENSE)

[Превью](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/index.html) · [Mockup](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/mockup.html) · [Спецификация](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/PRODUCT_SPEC.md) · [Архитектура](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/ARCHITECTURE.md) · [CorePair](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/COREPAIR.md)

</div>

---

## Что это

**CoreIDE** — local-first desktop-среда для работы с кодом и проектами на Rust. Основная идея: быстрый нативный desktop на `eframe/egui` и отдельный backend-слой **CorePair** для pairing, агентов и мобильного companion-приложения.

Это не «ещё одна тяжёлая IDE» и не обёртка вокруг чужого движка. Desktop-приложение работает локально; сеть подключается только там, где она действительно нужна (auth, pairing, heartbeat агента, MCP).

## Скриншот

<!-- screenshot: заменить на реальный скриншот главного окна CoreIDE -->
> **Скриншот (placeholder):** здесь будет реальный скриншот главного окна CoreIDE.
>
> Что должно быть на скриншоте: окно приложения с деревом проекта (Explorer) слева, открытыми вкладками редактора (`main.rs` / `lib.rs` / `Cargo.toml`) и нижней панелью (`Terminal` / `Problems` / `Output`).
>
> Временная визуальная референция: [docs/mockup.html](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/mockup.html).

## Быстрый старт

### Требования

- Rust toolchain (stable)
- Для Android companion: Android Studio / Android SDK + JDK 17

### Запуск CoreIDE Desktop

```bash
git clone https://github.com/nikitawcnu-bit/CoreIDE.git
cd CoreIDE
cargo run
```

### Сборка release-версии

```bash
cargo build --release
```

Собранный бинарник будет в `target/release/` (`coreide` / `coreide.exe`).

## Структура репозитория

```text
CoreIDE/
├── src/                 # Desktop-приложение CoreIDE (Rust, eframe/egui)
│   ├── main.rs          # Точка входа и основная логика UI/редактора
│   └── theme.rs         # Тема и визуальные настройки
├── assets/              # Иконки и статические ресурсы
├── corepair-server/     # CorePair backend (Rust, axum): auth, pairing, MCP, /mobile
├── android/             # Android companion-приложение (Kotlin + Jetpack Compose)
├── docs/                # Спецификация, архитектура, дизайн, preview/mockup сайта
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
- **MCP JSON-RPC** (`/mcp`): базовые tools (`ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`).
- **Mobile web UI** (`/mobile`): простая страница для ручной проверки подключения и pairing.
- **WebSocket** (`/ws`): минимальный hello/ack/ping (stub).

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

Android-приложение в `android/` — лёгкий companion для CorePair (не полная мобильная версия IDE).

Сейчас умеет:
- подключаться к CorePair server и проверять `/health` + auth config;
- регистрировать/логинить пользователя (через API CorePair);
- создавать pairing code и проверять статус привязки;
- показывать список агентов и базовую диагностику.

Запуск: открыть `android/` в Android Studio, выполнить Gradle Sync и запустить конфигурацию `app`.

Подробнее: [android/README.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/android/README.md) · [corepair-server/README.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/corepair-server/README.md)

## Документация

- [docs/PRODUCT_SPEC.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/PRODUCT_SPEC.md) — продуктовая спецификация и roadmap
- [docs/CHANGELOG.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/CHANGELOG.md) — журнал изменений
- [docs/ARCHITECTURE.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/ARCHITECTURE.md) — архитектура
- [docs/COREPAIR.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/COREPAIR.md) — CorePair API/протокол
- [docs/BRAND.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/BRAND.md) — бренд
- [docs/DESIGN_SYSTEM.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/DESIGN_SYSTEM.md) — дизайн-система
- [docs/UI_LAYOUT.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/UI_LAYOUT.md) — layout/UI заметки
- [docs/EDITOR_UX.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/EDITOR_UX.md) — UX редактора
- [docs/TEAM_NOTES.md](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/TEAM_NOTES.md) — заметки команды
- [docs/index.html](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/index.html) — лендинг/превью (GitHub Pages)
- [docs/mockup.html](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/docs/mockup.html) — UI mockup

## CI / релизы

В репозитории настроены GitHub Actions workflows:

- **Release** (`.github/workflows/release.yml`) — сборка desktop-бинарников для Windows и Linux по тегу `v*` или вручную (`workflow_dispatch`), плюс сборка Android debug APK (best-effort) и публикация GitHub Release по тегу.
- **Android Debug APK** (`.github/workflows/android.yml`) — отдельная сборка debug APK при изменениях в `android/` или ручном запуске.
- **Deploy Pages** (`.github/workflows/pages.yml`) — публикация содержимого `docs/` в GitHub Pages из ветки `main`.

Артефакты и релизы: [GitHub Actions](https://github.com/nikitawcnu-bit/CoreIDE/actions) · [Releases](https://github.com/nikitawcnu-bit/CoreIDE/releases).

## Статус проекта (честно)

Проект в активной ранней разработке. Репозиторий уже полезен как рабочая база, но это ещё не «готовая IDE».

**Уже есть:**
- Desktop CoreIDE на Rust (`eframe/egui`): редактор с вкладками, открытие/сохранение файлов, подсветка синтаксиса (`syntect`), поиск по текущему файлу, command palette, базовые настройки и локальное сохранение состояния.
- CorePair server (MVP): auth, pairing, список агентов, MCP endpoint, mobile web-страница `/mobile`.
- Android companion (MVP): подключение к CorePair, auth, pairing, просмотр агентов.
- Документация и CI workflows для release/pages/android.

**Пока нет / не готово:**
- Полноценная LSP-интеграция, отладчик, встроенный терминал и задачи как зрелый рабочий поток.
- Постоянное хранилище CorePair (сейчас in-memory), production-hardening (RBAC/policy/rate limits/audit/TLS-профиль).
- Реальный realtime-протокол поверх WebSocket (сейчас stub).
- Глубокая интеграция Desktop ↔ CorePair в основном пользовательском сценарии.
- Автоматические тесты и полировка UX до уровня стабильного продукта.

## Лицензия

Проект распространяется по лицензии Apache-2.0. См. [LICENSE](https://github.com/nikitawcnu-bit/CoreIDE/blob/main/LICENSE).
