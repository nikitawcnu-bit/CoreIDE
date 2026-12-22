<div align="center">

<img src="assets/icon.svg" width="120" alt="CoreIDE logo" />

# CoreIDE

**Локальная IDE нового поколения на Rust с экосистемой CorePair**

[![Rust](https://img.shields.io/badge/Rust-1.76%2B-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Desktop](https://img.shields.io/badge/Desktop-eframe%20%2F%20egui-7AA2F7)](docs/DESIGN_SYSTEM.md)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20Android-8BD5A0)](#платформы)
[![License](https://img.shields.io/badge/License-Apache--2.0-BB9AF7)](LICENSE)

[Сайт / Mockup](docs/index.html) · [Спецификация](docs/PRODUCT_SPEC.md) · [Архитектура](docs/ARCHITECTURE.md) · [CorePair](docs/COREPAIR.md) · [Team Notes](docs/TEAM_NOTES.md)

</div>

---

## Продукт

**CoreIDE** — это local-first среда разработки, которая строится вокруг скорости, понятного UX и контроля пользователя. Проект объединяет нативный desktop-клиент на Rust, серверный контур **CorePair** для аккаунтов, pairing и инструментов, а также companion-поверхности для мобильного доступа.

Идея простая: основной кодинг остаётся на мощной машине, а телефоны, веб-панель и агенты подключаются к этому процессу безопасно и по делу — без тяжёлой облачной IDE и без потери локального контроля.

### Что входит в экосистему

| Компонент | Роль | Состояние |
|---|---|---|
| **CoreIDE Desktop** | Основное рабочее место: редактор, файлы, терминальный/рабочий UX | Активный прототип (Rust, `eframe/egui`) |
| **CorePair Server** | API для auth, pairing, агентов, MCP и mobile web | Рабочий MVP/скелет (Rust, `axum`) |
| **Mobile Web** | Лёгкая панель `/mobile` для доступа с телефона/браузера | В составе CorePair server |
| **Android Companion** | Нативное companion-приложение для подключения и управления | Skeleton / активная разработка (Kotlin, Compose) |
| **Supabase Accounts** | Опциональная облачная аутентификация через GoTrue | Поддерживается в режиме `supabase` |

---

## Статус

> **Проект в активной разработке.** Репозиторий уже содержит рабочие основы desktop IDE, CorePair server, mobile web и Android companion, но это ещё не финальный релизный продукт.

**Что уже есть сейчас:**

- Desktop-приложение CoreIDE на Rust с редактором, вкладками, деревом файлов, настройками и темой.
- CorePair server с HTTP API, WebSocket-каналом, MCP JSON-RPC endpoint и встроенной mobile web-страницей.
- Режимы авторизации `local` (in-memory, для разработки) и `supabase` (через Supabase GoTrue).
- Базовый device-pairing flow и реестр агентов.
- Android companion-скелет с экранами подключения, аккаунта, pairing, агентов и статуса.
- Документация по продукту, архитектуре, UI/UX и CorePair.

**Что ещё дозревает:** стабильный LSP-контур, полноценные workspace-сценарии, production-hardening CorePair (персистентность, политика доступа, аудит), глубокая интеграция агентов и release-качество UX.

---

## Ключевые возможности

### Desktop IDE

- **Нативная производительность на Rust** — быстрый запуск и отзывчивый интерфейс на `eframe/egui`.
- **Редактор кода** — вкладки, номера строк, подсветка синтаксиса (`syntect`), базовые editing-сценарии.
- **Работа с файлами** — открытие файлов/папок, дерево проекта, сохранение, недавние файлы.
- **Командный UX** — быстрые действия и клавиатурные сценарии (command palette / поиск / переключение вкладок в текущем проходе разработки).
- **Тема и визуальная система** — Material You-подход, тёмная/светлая база, аккуратные UI-токены.

### CorePair и связка устройств

- **Единая точка подключения** — CorePair связывает desktop, web и mobile-компаньона.
- **Auth-контур** — локальный режим для разработки и Supabase-режим для реальных аккаунтов.
- **Pairing устройств** — выдача pair-code и подтверждение привязки агента/устройства.
- **MCP-интерфейс** — JSON-RPC endpoint для инструментов и интеграций (`/mcp`).
- **Mobile web из коробки** — страница `/mobile` для быстрого доступа без установки приложения.

### Mobile / Android

- **Mobile web panel** — проверка состояния сервера, вход, pairing, список агентов, вызов MCP tools.
- **Android companion** — нативная оболочка для тех же сценариев с сохранением настроек локально на устройстве.
- **LAN-friendly подход** — можно поднять CorePair локально и подключаться из браузера или эмулятора.

---

## Быстрый старт

### Требования

- [Rust toolchain](https://rustup.rs/) (stable)
- Для Android: Android Studio / Android SDK + JDK 17 (или совместимая среда Gradle)
- Для Supabase-режима: проект Supabase и `anon` key

### Запуск CoreIDE (desktop)

```bash
# Клонирование репозитория
git clone https://github.com/nikitawcnu-bit/CoreIDE.git
cd CoreIDE

# Запуск desktop-приложения
cargo run
```

Сборка release-версии:

```bash
cargo build --release
```

> Примечание: проект активно развивается. Если после больших параллельных изменений сборка ведёт себя нестабильно, сначала проверьте последние записи в [`docs/TEAM_NOTES.md`](docs/TEAM_NOTES.md).

---

## CorePair

**CorePair** — серверный компаньон CoreIDE. Он отвечает за подключение клиентов, auth, pairing, список агентов и MCP-интерфейс.

### Запуск сервера

```bash
cd corepair-server
cargo run
```

По умолчанию сервер слушает `0.0.0.0:8787`.

Полезные адреса после запуска:

- Health: `http://127.0.0.1:8787/health`
- Version: `http://127.0.0.1:8787/version`
- Info: `http://127.0.0.1:8787/info`
- Mobile web: `http://127.0.0.1:8787/mobile`
- MCP: `http://127.0.0.1:8787/mcp`
- WebSocket: `ws://127.0.0.1:8787/ws`

### Основные endpoints

**Системные**
- `GET /health` — состояние сервера
- `GET /version` — версия
- `GET /info` — сводная информация о конфигурации/режиме

**Auth** (`/api/v1/auth/*`)
- `POST /register` — регистрация
- `POST /login` — вход
- `POST /logout` — выход
- `POST /refresh` — обновление токена
- `GET /me` — текущий пользователь
- `GET /config` — auth-конфигурация для клиентов

**Pairing / Agents** (`/api/v1/*`)
- `POST /pair/device-code` — создать код привязки
- `POST /pair/confirm` — подтвердить код
- `GET /pair/poll` — проверить статус pairing (где поддерживается текущей сборкой)
- `GET /agents` — список агентов
- `GET /agents/:id` / `DELETE /agents/:id` — получить/отозвать агента (если маршрут подключён в текущей сборке)
- `POST /agents/:id/heartbeat` — heartbeat агента

**MCP / Realtime**
- `POST /mcp` — JSON-RPC (`initialize`, `ping`, `tools/list`, `tools/call`)
- `GET /ws` — WebSocket stub/канал событий

> Точный набор доступных маршрутов и поведение смотрите в исходниках `corepair-server/src/routes/` и в [`docs/COREPAIR.md`](docs/COREPAIR.md).

### Переменные окружения CorePair

| Переменная | Назначение | По умолчанию |
|---|---|---|
| `COREPAIR_PORT` | Порт HTTP-сервера | `8787` |
| `RUST_LOG` | Уровень логов (`info`, `debug`, `corepair_server=debug`) | `info` |
| `SUPABASE_URL` | URL проекта Supabase (`https://xxxx.supabase.co`) | пусто |
| `SUPABASE_ANON_KEY` | Публичный `anon` key проекта | пусто |
| `COREPAIR_CORS_ORIGINS` | Разрешённые CORS origins (через запятую) | зависит от конфигурации сервера |

Если `SUPABASE_URL` и `SUPABASE_ANON_KEY` заданы, CorePair работает в режиме `supabase`. Иначе используется локальный in-memory режим.

---

## Supabase

Supabase используется как опциональный слой аккаунтов для CorePair (через GoTrue). Это позволяет подключать реальную регистрацию/вход без превращения CoreIDE в облачную IDE.

### Быстрая настройка

1. Создайте проект в Supabase.
2. Откройте **Project Settings → API** и скопируйте **Project URL** и **anon public key**.
3. В **Authentication → Providers** включите Email provider.
4. Для быстрого локального теста можно отключить обязательное подтверждение email (или настроить почту корректно).
5. Запустите CorePair с переменными окружения.

PowerShell:

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cd corepair-server
cargo run
```

Bash:

```bash
export SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
export SUPABASE_ANON_KEY="YOUR_ANON_KEY"
export COREPAIR_PORT="8787"
export RUST_LOG="info"
cd corepair-server
cargo run
```

После запуска откройте `http://127.0.0.1:8787/mobile` и проверьте регистрацию/вход.

**Важно по безопасности:**
- в клиентских приложениях и CorePair используется только `anon` key;
- **не** используйте `service_role` key в mobile/web/desktop-клиентах;
- для production-сценариев закладывайте политику доступа, отзыв устройств и аудит.

---

## Android и Mobile Web

### Mobile Web (`/mobile`)

CorePair отдаёт встроенную мобильную панель, которая работает прямо из браузера.

Что умеет текущая панель:
- проверять `/health` и `/version`;
- настраивать URL сервера (для доступных CORS-сценариев);
- выполнять register/login/logout;
- создавать pair-code и подтверждать pairing;
- показывать список агентов;
- вызывать MCP tools (`tools/list`, `tools/call`).

Открыть локально: `http://127.0.0.1:8787/mobile`  
Открыть с телефона в той же сети: `http://<IP_ВАШЕГО_ПК>:8787/mobile`

### Android Companion (`android/`)

В репозитории есть нативный Android-companion (Kotlin + Jetpack Compose, Material 3).

Текущие возможности skeleton/companion:
- сохранение адреса CorePair server;
- проверка конфигурации/auth;
- регистрация и вход;
- просмотр профиля и logout;
- создание pair-code;
- список агентов и базовая диагностика статуса.

Запуск:

1. Откройте папку `android/` в Android Studio.
2. Выполните Gradle Sync.
3. Запустите конфигурацию `app` на эмуляторе или устройстве.

Для эмулятора Android обычно используйте адрес `http://10.0.2.2:8787`, если CorePair запущен на том же ПК.

Сборка debug APK (если Gradle установлен в системе):

```bash
cd android
gradle assembleDebug
```

---

## Релизы

Релизный контур уже настроен в GitHub Actions:

- **`release.yml`** — сборка релизных артефактов (Windows/Linux) и публикация GitHub Release при push тега `v*`.
- **`android.yml`** — сборка Android debug APK (CI артефакт).
- **`pages.yml`** — публикация содержимого `docs/` в GitHub Pages.

### Как собрать релизные бинарники локально

```bash
# Desktop (текущая платформа)
cargo build --release

# CorePair server
cd corepair-server
cargo build --release
```

### Как публиковать релиз через GitHub

1. Обновите версию и изменения.
2. Создайте тег вида `v0.1.0`.
3. Запушьте тег в репозиторий — workflow соберёт артефакты и создаст release.

Готовые сборки (когда опубликованы) смотрите в разделе **Releases** репозитория GitHub.

---

## Roadmap

- [ ] **Desktop MVP до стабильного ежедневного использования** — надёжный цикл «открыть проект → редактировать → сохранить → запустить задачу».
- [ ] **Workspace и навигация** — быстрый поиск по файлам/символам, устойчивое дерево проекта, quality-of-life для больших папок.
- [ ] **Языковой контур (LSP)** — диагностика, hover, completion, rename, go-to-definition.
- [ ] **CorePair v1** — персистентность, реальные сессии/устройства, аудит, политика доступа.
- [ ] **Надёжный pairing** — подтверждение устройств, сроки действия кодов, отзыв доступа, статусы онлайн/офлайн.
- [ ] **Интеграция агентов/MCP** — прозрачный запуск инструментов, логи, ограничения и безопасное исполнение.
- [ ] **Android companion v1** — доведение UX до production-уровня, push/уведомления, глубокие сценарии управления.
- [ ] **Релизная дисциплина** — подписанные сборки, автотесты, стабильные каналы поставки.

Детальный план и продуктовые решения: [`docs/PRODUCT_SPEC.md`](docs/PRODUCT_SPEC.md) и [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

---

## Документация

- [Product Spec](docs/PRODUCT_SPEC.md) — видение, аудитория, MVP и границы продукта
- [Architecture](docs/ARCHITECTURE.md) — техническая архитектура и контуры системы
- [CorePair](docs/COREPAIR.md) — сервер, auth, pairing, MCP, mobile web
- [Brand](docs/BRAND.md) — позиционирование и тон
- [UI Layout](docs/UI_LAYOUT.md) — структура интерфейса
- [Editor UX](docs/EDITOR_UX.md) — поведение редактора
- [Design System](docs/DESIGN_SYSTEM.md) — визуальные токены и принципы
- [Team Notes](docs/TEAM_NOTES.md) — оперативные заметки команды/агентов

---

## Структура репозитория

```text
.
├── assets/              # Иконки и статические ресурсы
├── src/                 # Desktop-приложение CoreIDE (Rust, eframe/egui)
├── crates/              # Дополнительные crate'ы workspace
├── corepair-server/     # Сервер CorePair (Rust, axum) + mobile web
├── android/             # Android companion (Kotlin, Jetpack Compose)
├── docs/                # Документация, сайт/mockup, заметки команды
├── .github/workflows/   # CI: release, Android, GitHub Pages
├── Cargo.toml           # Workspace/desktop manifest
└── LICENSE              # Apache-2.0
```

---

## Платформы

- **Windows** — основной desktop-target
- **Linux** — desktop-target
- **Android** — companion-приложение (skeleton) + доступ через mobile web

---

## Лицензия

Проект распространяется по лицензии [Apache-2.0](LICENSE).
