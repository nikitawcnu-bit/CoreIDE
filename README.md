<div align="center">

<img src="assets/icon.svg" width="120" alt="CoreIDE logo" />

# CoreIDE

**Быстрая нативная IDE на Rust с экосистемой CorePair**

[![Rust](https://img.shields.io/badge/Rust-1.76%2B-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-eframe%20%2F%20egui-7AA2F7)](docs/DESIGN_SYSTEM.md)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20Android-8BD5A0)](#платформы)
[![License](https://img.shields.io/badge/License-Apache--2.0-BB9AF7)](LICENSE)

[Мокап интерфейса](docs/mockup.html) · [Спецификация продукта](docs/PRODUCT_SPEC.md) · [Архитектура](docs/ARCHITECTURE.md) · [CorePair](docs/COREPAIR.md)

</div>

---

## Что такое CoreIDE

**CoreIDE** — это локальная (local-first) desktop IDE на Rust, которая делает ставку на скорость, понятный интерфейс и нативную работу без тяжёлого веб-стека. Проект развивается как рабочая среда для повседневной разработки: редактор, файловое дерево, терминал и единая дизайн-система.

Вокруг IDE строится экосистема **CorePair** — слой для связки устройств, удалённого доступа и сценариев «работаю на ПК, управляю с телефона». Это не замена IDE, а отдельный контур для pairing, агентов и мобильного companion-приложения.

## Статус

> **Ранний этап разработки (активный прототип).**  
> Интерфейс и архитектура уже собираются, но часть функций из спецификации находится в процессе реализации. Репозиторий подходит для экспериментов, сборки из исходников и развития MVP.

## Возможности

### Уже в репозитории

- **Нативный desktop-клиент на Rust** — приложение на `eframe/egui`.
- **Редактор кода** — базовая работа с файлами и подсветка синтаксиса через `syntect`.
- **Файловое дерево проекта** — навигация по рабочей папке.
- **Встроенный терминал** — панель для команд внутри рабочего процесса.
- **Тема в стиле Material You** — тёмная/светлая палитра и собственные UI-токены.
- **Скелет CorePair-сервера** — HTTP API, WebSocket stub, MCP-style endpoint, мобильная web-страница.
- **Android skeleton** — companion-приложение на Kotlin + Jetpack Compose.

### Направление продукта

- Быстрый local-first workflow без обязательной облачной зависимости.
- Удобное управление проектом с клавиатуры и через командные сценарии.
- Подключение агентов и инструментов через CorePair/MCP.
- Мобильный доступ к статусу, задачам и быстрым действиям.

## Скриншот / мокап

Интерактивный мокап интерфейса: [`docs/mockup.html`](docs/mockup.html)  
Лендинг проекта: [`docs/index.html`](docs/index.html)

> В репозитории пока нет растровых скриншотов приложения; актуальный визуальный ориентир — мокап и дизайн-документы.

## Быстрый запуск (CoreIDE)

### Требования

- Установленный [Rust toolchain](https://rustup.rs/) (stable).

### Запуск

```bash
# Клонировать репозиторий
git clone https://github.com/Arescoreadmin/CoreIDE.git
cd CoreIDE

# Запустить desktop-приложение
cargo run
```

### Сборка release

```bash
cargo build --release
```

## CorePair

**CorePair** — серверный слой для подключения устройств и агентов. Текущая реализация в `corepair-server/` — минимальный MVP/stub (in-memory, без постоянного хранилища).

### Что уже есть

- `GET /health` и `GET /version` — проверка состояния сервера.
- Auth stub / Supabase proxy:
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `POST /api/v1/auth/logout`
  - `POST /api/v1/auth/refresh`
  - `GET /api/v1/auth/me`
  - `GET /api/v1/auth/config`
- Pairing stub (device-code flow):
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `GET /api/v1/agents`
- MCP-style JSON-RPC: `POST /mcp` (`initialize`, `ping`, `tools/list`, `tools/call`).
- WebSocket stub: `GET /ws`.
- Встроенная мобильная web-страница: `GET /mobile`.

### Запуск CorePair server

```bash
cd corepair-server
cargo run
```

По умолчанию сервер слушает `0.0.0.0:8787`.

Полезные адреса:

- Локально: `http://127.0.0.1:8787/mobile`
- Проверка: `http://127.0.0.1:8787/health`
- MCP: `http://127.0.0.1:8787/mcp`
- С телефона в одной сети: `http://<IP_ПК>:8787/mobile`

## Mobile / Android

### Мобильная web-страница

CorePair отдаёт встроенную mobile-страницу (`/mobile`) с простым Liquid Glass UI. Она позволяет:

- проверить здоровье сервера;
- зарегистрироваться / войти;
- создать pair-code;
- посмотреть список агентов;
- вызвать базовые MCP-инструменты.

### Android companion (skeleton)

В каталоге `android/` лежит отдельный Android-проект (Kotlin + Jetpack Compose, Material 3).

Возможности skeleton:

- настройка URL CorePair server;
- проверка auth-конфига;
- вход / регистрация;
- просмотр агентов;
- создание pair-code;
- локальное сохранение настроек (DataStore).

Запуск в Android Studio:

1. Откройте папку `android/`.
2. Выполните Gradle Sync.
3. Запустите конфигурацию `app` на эмуляторе или устройстве.

Для эмулятора обычно используется адрес `http://10.0.2.2:8787` (если CorePair server запущен на хост-машине).

Сборка debug APK (если установлен Gradle):

```bash
cd android
gradle assembleDebug
```

## Переменные окружения (Supabase / CorePair)

CorePair server поддерживает два режима авторизации:

- `local` (по умолчанию) — in-memory заглушка без постоянного хранилища;
- `supabase` — проксирование auth-запросов в Supabase GoTrue.

| Переменная | Назначение | Обязательно |
|---|---|---|
| `SUPABASE_URL` | URL проекта Supabase, например `https://xxxx.supabase.co` | Для режима `supabase` |
| `SUPABASE_ANON_KEY` | Публичный `anon` key проекта | Для режима `supabase` |
| `COREPAIR_PORT` | Порт HTTP-сервера (по умолчанию `8787`) | Нет |
| `RUST_LOG` | Уровень логов (`info`, `debug`, `corepair_server=debug`) | Нет |

Если заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`, сервер запускается в режиме `supabase`. Иначе используется `local`.

Пример (PowerShell):

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
cd corepair-server
cargo run
```

### Что настроить в Supabase

1. Создайте проект Supabase.
2. Скопируйте Project URL и `anon` key из Project Settings -> API.
3. Включите Email provider (Authentication -> Providers -> Email).
4. Для быстрого локального теста отключите подтверждение email (или подтверждайте вручную).
5. Запустите `corepair-server` с переменными окружения и откройте `/mobile`.

> Используйте только `anon` key. Не используйте `service_role` key в клиенте или в этом сервере.

## Структура репозитория

```text
.
├── assets/              # Иконки и статические ресурсы
├── src/                 # Код desktop-приложения CoreIDE (Rust)
├── corepair-server/     # Сервер CorePair (Rust, axum)
├── android/             # Android companion-приложение (Kotlin, Compose)
├── docs/                # Спецификация, архитектура, дизайн и мокапы
├── crates/              # Дополнительные crate'ы / задел под модули
├── Cargo.toml           # Манифест desktop-приложения
└── LICENSE              # Лицензия Apache-2.0
```

## Roadmap

- [ ] **MVP редактора** — стабильный цикл «открыть проект -> редактировать -> сохранить -> запустить задачу».
- [ ] **Поиск и навигация** — быстрый переход по файлам, поиск по проекту, улучшение командного workflow.
- [ ] **Языковые возможности** — интеграция LSP (диагностика, переходы, rename, completion).
- [ ] **CorePair v1** — реальная аутентификация, постоянное хранилище, политика доступа, аудит.
- [ ] **Надёжный pairing** — подтверждение устройств, управление сессиями, revoke.
- [ ] **Mobile / Android** — полноценный companion-сценарий для статуса, уведомлений и быстрых действий.
- [ ] **Интеграция агентов** — безопасный мост между CoreIDE, MCP и внешними инструментами.

Подробный план: [`docs/PRODUCT_SPEC.md`](docs/PRODUCT_SPEC.md).

## Документация

- [Brand](docs/BRAND.md)
- [Product Spec](docs/PRODUCT_SPEC.md)
- [Architecture](docs/ARCHITECTURE.md)
- [UI Layout](docs/UI_LAYOUT.md)
- [Editor UX](docs/EDITOR_UX.md)
- [Design System](docs/DESIGN_SYSTEM.md)
- [CorePair](docs/COREPAIR.md)

## Платформы

- **Windows** — основной desktop-таргет.
- **Linux** — desktop-таргет.
- **Android** — companion (skeleton) + mobile web.

## Лицензия

Проект распространяется по лицензии [Apache-2.0](LICENSE).
