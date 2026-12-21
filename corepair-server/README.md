# CorePair Server

`corepair-server` — отдельный серверный скелет для **CorePair**: связки устройств и агентов экосистемы CoreIDE.

## Назначение

CorePair нужен как серверная точка координации между:

- клиентами CoreIDE (desktop/mobile),
- пользовательскими аккаунтами,
- агентами и устройствами, которые нужно безопасно связать,
- будущим мостом для MCP/agent-коммуникации.

Текущая версия — минимальный скелет (MVP-заготовка) без реальной базы данных. Данные хранятся в памяти процесса и сбрасываются при перезапуске.

## Что уже есть

- HTTP API на `axum` + `tokio`.
- `GET /health` — проверка состояния сервиса.
- `GET /version` — версия сервиса.
- Заглушки аккаунтов:
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `GET /api/v1/auth/me`
- Заглушки связки устройств:
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `GET /api/v1/agents`
- WebSocket-заглушка: `GET /ws`.

## Структура проекта

```text
corepair-server/
  Cargo.toml
  README.md
  src/
    main.rs        # запуск сервера, tracing, graceful shutdown
    error.rs       # единый формат ошибок API
    models.rs      # DTO/модели запросов и ответов
    state.rs       # in-memory состояние (заглушка хранилища)
    routes/
      mod.rs       # сборка роутера
      health.rs    # health/version
      auth.rs      # register/login/me
      pairing.rs   # device code/pair/agents
      ws.rs        # WebSocket-заглушка
```

## Быстрый запуск

Требования: установленный Rust toolchain (stable).

```bash
cd corepair-server
cargo run
```

По умолчанию сервер слушает `0.0.0.0:8787`.

Проверка:

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/version
```

## Переменные окружения

- `COREPAIR_PORT` — порт HTTP-сервера (по умолчанию `8787`).
- `RUST_LOG` — уровень логов (`info`, `debug`, `corepair_server=debug` и т.д.).

Пример (PowerShell):

```powershell
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```

## Протокол (заглушка)

### 1) Проверка сервиса

- `GET /health` -> статус сервиса и текущее время.
- `GET /version` -> имя и версия.

### 2) Аккаунты (in-memory stub)

- `POST /api/v1/auth/register`
  - тело: `{ "email": "...", "password": "...", "display_name": "..." }`
  - результат: токен сессии и публичный профиль.
- `POST /api/v1/auth/login`
  - тело: `{ "email": "...", "password": "..." }`
  - результат: токен сессии и профиль.
- `GET /api/v1/auth/me`
  - заголовок: `Authorization: Bearer <token>`
  - результат: профиль текущего пользователя.

> Важно: это заглушка. Пароли и сессии хранятся в памяти процесса, без хэширования и без постоянного хранилища.

### 3) Связка устройства (device code flow, stub)

- `POST /api/v1/pair/device-code`
  - тело: `{ "device_name": "My PC", "platform": "windows" }`
  - результат: `device_code`, `user_code`, `verification_uri`, сроки действия.
- `POST /api/v1/pair/confirm`
  - тело: `{ "user_code": "XXXX-XXXX" }`
  - результат: связанный агент + `access_token` (заглушка).
- `GET /api/v1/agents`
  - результат: список связанных агентов/устройств в памяти.

### 4) WebSocket (stub)

- `GET /ws` — устанавливает WebSocket-соединение.
- При подключении сервер отправляет приветственное JSON-сообщение `type=hello`.
- На текстовые сообщения отвечает `type=ack` с эхом.
- Бинарные сообщения в заглушке не поддерживаются.

Пример приветствия:

```json
{"type":"hello","service":"corepair-server","message":"CorePair WebSocket stub connected"}
```

## Ограничения текущего скелета

- Нет реальной БД (только in-memory).
- Нет настоящей аутентификации/безопасного хранения паролей.
- Нет реального протокола подтверждения владения устройством.
- Нет персистентных агентов, очередей сообщений и маршрутизации команд.
- WebSocket пока служит только как транспортная заглушка.

## Следующие шаги (рекомендуемые)

1. Подключить постоянное хранилище (SQLite/PostgreSQL).
2. Ввести нормальную модель идентификации (хэш паролей, refresh/session tokens).
3. Реализовать полноценный device-code flow с подтверждением от авторизованного пользователя.
4. Добавить протокол сообщений для агентов (heartbeat, capabilities, command routing).
5. Встроить наблюдаемость и политики безопасности (rate limit, audit log, mTLS/подписи).
