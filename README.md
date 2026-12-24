<div align="center">

<img src="assets/icon.svg" width="120" alt="CoreIDE logo" />

# CoreIDE

**Лёгкая desktop IDE на Rust с отдельным сервером CorePair для pairing, агентов и mobile-доступа**

[![Rust](https://img.shields.io/badge/Rust-stable-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Desktop](https://img.shields.io/badge/Desktop-eframe%20%2F%20egui-7AA2F7)](docs/DESIGN_SYSTEM.md)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20Android-8BD5A0)](#компоненты)
[![License](https://img.shields.io/badge/License-Apache--2.0-BB9AF7)](LICENSE)

[Превью](docs/index.html) · [Mockup](docs/mockup.html) · [Спецификация](docs/PRODUCT_SPEC.md) · [Архитектура](docs/ARCHITECTURE.md) · [CorePair](docs/COREPAIR.md)

</div>

---

## Что это

**CoreIDE** — local-first desktop-инструмент для работы с кодом и проектами. Основной фокус сейчас: быстрый нативный редактор на Rust, понятный интерфейс и отдельный слой **CorePair** для подключения устройств, агентов и мобильного companion-клиента.

Это не «ещё одна облачная IDE» и не оболочка вокруг чужого редактора. Desktop-часть работает локально; сетевые возможности подключаются только там, где они нужны (аккаунт, pairing, мобильный доступ, MCP).

## Превью / мокап

- Живой HTML-превью: [`docs/index.html`](docs/index.html)
- Статичный мокап интерфейса: [`docs/mockup.html`](docs/mockup.html)

```text
+----------------------------------------------------------------------------------+
| CoreIDE                                                    [theme] [settings]   |
+----------------------+-----------------------------------------------------------+
| EXPLORER             |  main.rs  x   lib.rs  x   Cargo.toml                       |
| > src                |-----------------------------------------------------------|
|   main.rs            |  fn main() -> eframe::Result<()> {                        |
|   theme.rs           |      let options = eframe::NativeOptions::default();      |
| > docs               |      eframe::run_native("CoreIDE", options, ...)         |
|   Cargo.toml         |  }                                                        |
|                      |                                                           |
| SEARCH               |  [Problems] [Output] [Log]                                |
| > query...           |  Ready. Workspace: CoreIDE                                |
+----------------------+-----------------------------------------------------------+
```

> В репозитории пока нет растровых скриншотов приложения. Для быстрого визуального ориентира используйте mockup/preview выше; реальное поведение лучше проверять запуском `cargo run`.

## Честный статус

Проект в активной разработке. Репозиторий уже содержит рабочие части, но это ещё не финальный продукт.

**Уже есть (по коду репозитория):**

- **Desktop CoreIDE** (Rust, `eframe/egui`) — окно приложения, редактор с вкладками, подсветка синтаксиса (`syntect`), проводник проекта, поиск по файлу, command palette, базовые настройки, сохранение/загрузка настроек.
- **CorePair server** (Rust, `axum`) — HTTP API, auth (`local` in-memory или `supabase`), pairing device-code flow, список агентов, MCP JSON-RPC endpoint (`/mcp`), WebSocket stub (`/ws`), встроенная mobile web-страница (`/mobile`).
- **Mobile web** — обслуживается самим CorePair server по `/mobile`; подходит для ручной проверки подключения, auth, pairing и MCP.
- **Android companion** (`android/`, Kotlin + Jetpack Compose) — отдельный MVP-клиент для подключения к CorePair, проверки `/health`, auth, pairing и просмотра агентов.
- **Документация** — спецификация, архитектура, бренд/UI-документы, заметки команды.

**Пока не заявляется как готовое:**

- Полноценная LSP-интеграция, терминал, отладчик, плагины.
- Сквозная интеграция Desktop ↔ CorePair в основном пользовательском сценарии.
- Постоянное хранилище CorePair (сейчас in-memory), production-hardening (rate limits/policy/audit/TLS-профиль).
- Реальный push/реалтайм-канал устройств (WebSocket сейчас stub).
- Магазинные релизы Android и подписанные установщики для всех платформ.

## Компоненты

| Компонент | Роль | Статус |
|---|---|---|
| **CoreIDE Desktop** | Основное рабочее место: редактор, файлы, поиск, команды, настройки | Активная разработка |
| **CorePair Server** | API для auth, pairing, агентов, MCP и mobile web | Рабочий MVP / skeleton |
| **Mobile Web** | Быстрая web-панель `/mobile` для проверки и ручного управления | MVP внутри CorePair |
| **Android Companion** | Нативный companion-клиент к CorePair (не замена desktop IDE) | MVP / skeleton |
| **Supabase Auth** | Опциональная аутентификация через Supabase GoTrue | Поддерживается в режиме `supabase` |

## Быстрый старт

### Требования

- [Rust toolchain](https://rustup.rs/) (stable)
- Для Android: Android Studio / Android SDK + JDK 17
- Для режима Supabase: проект Supabase и `anon` key

### 1) Запуск CoreIDE Desktop

```bash
git clone https://github.com/nikitawcnu-bit/CoreIDE.git
cd CoreIDE
cargo run
```

Release-сборка:

```bash
cargo build --release
```

### 2) Запуск CorePair Server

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

### 3) Android companion (опционально)

Откройте каталог `android/` в Android Studio, выполните Gradle Sync и запустите конфигурацию `app`.

Для эмулятора URL по умолчанию обычно: `http://10.0.2.2:8787`.  
Для реального устройства: `http://<LAN_IP_ПК>:8787` (телефон и ПК в одной сети).

Подробности: [`android/README.md`](android/README.md).

## CorePair

CorePair — отдельный backend-слой CoreIDE. Он отвечает за подключение клиентов и машинные интерфейсы, не подменяя собой desktop-редактор.

**Основные возможности MVP:**

- Auth endpoints (`/api/v1/auth/*`) в режиме `local` или `supabase`.
- Pairing flow: создание device-code, подтверждение user-code, polling статуса.
- Реестр агентов: список, получение, heartbeat, revoke/delete.
- MCP JSON-RPC (`/mcp`) с базовыми tools (`ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`).
- Mobile web UI по `/mobile` для ручного теста.

**Ограничения текущей реализации:** хранение in-memory, без постоянной БД; WebSocket — заготовка; policy/rate-limit/audit для production ещё нужно усиливать.

Подробнее: [`docs/COREPAIR.md`](docs/COREPAIR.md) и [`corepair-server/README.md`](corepair-server/README.md).

## Supabase

Supabase используется опционально для auth (через GoTrue). Это позволяет включить реальную регистрацию/вход без встраивания секретов в desktop/mobile клиент.

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
cd corepair-server
cargo run
```

```bash
export SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
export SUPABASE_ANON_KEY="YOUR_ANON_KEY"
export COREPAIR_PORT="8787"
cd corepair-server
cargo run
```

Если `SUPABASE_URL` и `SUPABASE_ANON_KEY` не заданы, CorePair работает в локальном in-memory auth-режиме (удобно для разработки).

## Android

Android companion — это лёгкая панель управления CorePair, а не мобильная версия всей IDE.

Сейчас приложение умеет:

- подключаться к CorePair server и проверять health/auth config;
- регистрировать/авторизовывать пользователя (через API CorePair);
- создавать pairing code и проверять статус привязки;
- показывать список агентов и базовую диагностику.

Сборка debug APK:

```bash
cd android
gradle assembleDebug
```

## Релизы

В репозитории настроен GitHub Actions workflow для release-сборок (`.github/workflows/release.yml`):

- запуск по тегу `v*` или вручную (`workflow_dispatch`);
- сборка desktop-артефактов для Windows и Linux;
- сборка Android debug APK (best-effort в общем пайплайне).

Фактические артефакты и статус сборок смотрите на вкладках **Releases** и **Actions** в GitHub-репозитории.

## Roadmap (кратко)

**Ближайшие приоритеты:**

- Стабилизировать desktop UX: надёжная работа с файлами/вкладками, понятные ошибки, аккуратные настройки.
- Связать реальный сценарий Desktop ↔ CorePair (подключение, pairing, статус).
- Усилить CorePair: постоянное хранение, понятная модель прав, наблюдаемость, безопасность по умолчанию.
- Довести mobile/Android до полезного companion-сценария (статус, уведомления/обновления, безопасное хранение сессии).

**Дальше:**

- LSP/диагностика, улучшенный поиск по проекту, терминал/задачи.
- Расширение MCP/tools и политика доступа для агентов.
- Подписанные релизы и понятный install/update поток.

Детальный план: [`docs/PRODUCT_SPEC.md`](docs/PRODUCT_SPEC.md).

## Документация

- [`docs/PRODUCT_SPEC.md`](docs/PRODUCT_SPEC.md) — продуктовая спецификация и roadmap
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — архитектура
- [`docs/COREPAIR.md`](docs/COREPAIR.md) — CorePair API/контур
- [`docs/BRAND.md`](docs/BRAND.md) и [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md) — визуальный язык
- [`docs/TEAM_NOTES.md`](docs/TEAM_NOTES.md) — заметки команды

## Лицензия

Проект распространяется по лицензии Apache-2.0. См. [`LICENSE`](LICENSE).
