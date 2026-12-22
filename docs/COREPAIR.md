# CorePair

CorePair — связующий сервисный слой экосистемы CoreIDE. Он отвечает за аккаунты, связку устройств, маршрутизацию действий и интеграцию с MCP/agents.

Документ описывает текущее состояние `corepair-server/`, целевую роль CorePair и практические сценарии для Windows, Linux, mobile web и Android companion.

---

## 1. Роль CorePair в экосистеме

CoreIDE остаётся **local-first desktop** приложением. CorePair не заменяет редактор и не переносит основную работу в облако. Его задача — безопасно соединять компоненты экосистемы:

- **CoreIDE (desktop)** — основная среда разработки.
- **CorePair server** — API, auth, pairing, реестр агентов, MCP endpoint, web companion.
- **Mobile web** — быстрый доступ из браузера телефона (страница `/mobile`).
- **Android companion** — нативное мобильное приложение для базовых действий.
- **Supabase accounts** — опциональная аутентификация пользователей.
- **MCP/agents** — инструменты и агенты, которые получают доступ только через контролируемый слой.

---

## 2. Текущее состояние реализации (MVP-каркас)

В `corepair-server/` уже реализовано:

- HTTP сервер на `axum` + `tokio`.
- Endpoints здоровья и версии: `GET /health`, `GET /version`.
- Auth API (local stub или Supabase proxy):
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `POST /api/v1/auth/logout`
  - `POST /api/v1/auth/refresh`
  - `GET /api/v1/auth/me`
  - `GET /api/v1/auth/config`
- Pairing API (MVP-заглушка):
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `GET /api/v1/agents`
- MCP JSON-RPC endpoint: `POST /mcp`
  - методы: `initialize`, `ping`, `tools/list`, `tools/call`
  - инструменты: `ping`, `get_server_info`, `list_agents`, `create_pair_code`
- Mobile web UI: `GET /` и `GET /mobile`.
- WebSocket stub: `GET /ws` (hello/ack).

Важно: это рабочий каркас для проверки контуров и UX. Хранилище пока in-memory, а часть сценариев pairing/agents находится в режиме заглушки.

---

## 3. Архитектура (целевое направление)

```text
+----------------------+        HTTPS / WSS        +---------------------------+
| CoreIDE Desktop      | <-----------------------> | CorePair Server           |
| (Windows/Linux)      |                           | - Auth (local/supabase)   |
+----------------------+                           | - Pairing / Devices       |
                                                   | - Agents Registry         |
+----------------------+        HTTPS              | - MCP JSON-RPC (/mcp)     |
| Android Companion    | <-----------------------> | - Mobile Web (/mobile)    |
| (Kotlin/Compose)     |                           | - WS channel              |
+----------------------+                           +-------------+-------------+
                                                                 |
+----------------------+        HTTPS                            | tool routing / policy
| Mobile Web (/mobile) | <---------------------------------------+
+----------------------+                                         |
                                                                 v
                                                    +---------------------------+
                                                    | MCP tools / Agents        |
                                                    | local or remote executors  |
                                                    +---------------------------+
```

### Принцип

- **CorePair** — диспетчер доверия, связки и маршрутизации.
- **Агенты/инструменты** — исполнители конкретных действий.
- **Клиенты (desktop/web/android)** — поверхности управления и наблюдения.

---

## 4. Компоненты

### 4.1 CorePair server
Центральный сервис, который:
- принимает auth-запросы;
- хранит состояние MVP (in-memory);
- выдаёт/проверяет сессии (в local режиме);
- проксирует auth в Supabase (в supabase режиме);
- предоставляет MCP endpoint;
- отдаёт mobile web страницу.

### 4.2 CoreIDE desktop
Локальный клиент разработки. В целевой схеме подключается к CorePair для:
- входа в аккаунт;
- привязки устройства;
- работы с агентами;
- удалённых/мобильных сценариев.

### 4.3 Mobile web
Лёгкий клиент в браузере, доступный прямо с сервера (`/mobile`).
Подходит для:
- быстрой проверки соединения;
- входа/регистрации;
- создания pairing code;
- просмотра агентов;
- теста MCP.

### 4.4 Android companion
Нативный клиент (Jetpack Compose), который использует тот же API CorePair.
Подходит для:
- постоянного мобильного доступа;
- сохранения настроек сервера и сессии;
- дальнейшего развития (уведомления, подтверждения действий, deep links).

---

## 5. Аккаунты и режимы аутентификации

CorePair поддерживает два режима:

### 5.1 `local` (по умолчанию)
- In-memory заглушка.
- Используется для локальной разработки и проверки контракта API.
- Данные не сохраняются между перезапусками.

### 5.2 `supabase` (опционально)
- Включается автоматически, если заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- CorePair проксирует запросы в Supabase GoTrue.
- Единый API для mobile web и Android companion.

### Переменные окружения

- `SUPABASE_URL` — URL проекта Supabase (например, `https://xxxx.supabase.co`)
- `SUPABASE_ANON_KEY` — публичный `anon` ключ
- `COREPAIR_PORT` — порт сервера (по умолчанию `8787`)
- `RUST_LOG` — уровень логов

Пример запуска (PowerShell):

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```

### Настройка Supabase (минимум)

1. Создать проект в Supabase.
2. В Project Settings -> API взять Project URL и `anon` key.
3. В Authentication -> Providers включить Email provider.
4. Для быстрого локального теста отключить подтверждение email (или подтверждать вручную).
5. Запустить `corepair-server` с env vars.
6. Открыть `/mobile` и выполнить регистрацию/вход.

**Важно:** не использовать `service_role` ключ в CorePair server/mobile клиенте.

---

## 6. Pairing (связка устройств)

### Текущий MVP-поток

1. Клиент вызывает `POST /api/v1/pair/device-code` (имя устройства, платформа).
2. Сервер возвращает `device_code`, `user_code`, `verification_uri`, срок действия.
3. Подтверждение моделируется через `POST /api/v1/pair/confirm` (заглушка).
4. Агент/устройство отображается в `GET /api/v1/agents`.

### Целевой поток

1. Устройство запрашивает код сопряжения.
2. Пользователь подтверждает код в авторизованном клиенте (desktop/mobile web/android).
3. Сервер выдаёт доверенную сессию/токен устройству.
4. Устройство открывает защищённый канал (WSS) и публикует presence/capabilities.
5. Пользователь может отзывать доступ (unpair/revoke).

---

## 7. MCP и агенты

### 7.1 Зачем нужен MCP

MCP даёт единый способ описывать и вызывать инструменты. Для CorePair это означает:
- единый контракт для агентов и клиентов;
- проще добавлять новые инструменты;
- легче контролировать разрешения и аудит.

### 7.2 Что работает сейчас

`POST /mcp` поддерживает JSON-RPC методы:
- `initialize`
- `ping`
- `tools/list`
- `tools/call`

Доступные инструменты (MVP):
- `ping` — проверка канала;
- `get_server_info` — информация о сервере;
- `list_agents` — список агентов;
- `create_pair_code` — создание кода сопряжения.

### 7.3 Пример запроса

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

### 7.4 Целевое развитие MCP/agents

- Реестр инструментов и capabilities агентов.
- Привязка агента к аккаунту и доверенному устройству.
- Маршрутизация команд на конкретный агент/устройство.
- Политики разрешений (read/write/run/terminal/network).
- Аудит вызовов инструментов и результатов.

---

## 8. Mobile web и Android companion

### 8.1 Mobile web (`/mobile`)

Mobile web — встроенная страница CorePair server для быстрого доступа с телефона.

Текущие возможности:
- проверка состояния сервера;
- отображение auth-конфигурации;
- регистрация/вход/выход/обновление сессии (в рамках поддерживаемого API);
- создание pairing code;
- просмотр агентов;
- проверка MCP (`tools/list`).

Плюс: работает сразу, без установки.  
Ограничение: зависит от сетевой доступности сервера и браузера.

### 8.2 Android companion

Android companion (`android/`) — нативное приложение (Kotlin, Jetpack Compose, Material 3).

Текущие возможности:
- настройка URL сервера;
- регистрация/вход;
- получение текущего пользователя (`me`);
- выход;
- просмотр списка агентов;
- создание pairing code.

Плюс: нативный UX и локальное хранение сессии.  
Ограничение: текущая версия — MVP-каркас, без полного device lifecycle и push-уведомлений.

---

## 9. Сценарии использования

### 9.1 Windows (desktop + local server)
- Запустить `corepair-server` на ПК.
- Открыть `/mobile` с телефона для проверки связки.
- Использовать CoreIDE desktop как основную рабочую среду.

### 9.2 Linux (рабочая машина/агент)
- Запустить CorePair server/agent host на Linux-машине.
- Подключить устройство через pairing flow.
- Управлять статусом и базовыми действиями через web или Android companion.

### 9.3 Android (companion)
- Указать адрес сервера.
- Войти в аккаунт.
- Создать pairing code и посмотреть агентов.
- В дальнейшем получать уведомления и подтверждать опасные действия.

---

## 10. Безопасность (базовые требования и план)

### Уже учтено в текущем контуре
- Разделение режимов `local` / `supabase`.
- Использование `anon` ключа (без `service_role`).
- Bearer token для auth-операций.
- CORS включён для локального MVP (нужно ужесточать для production).

### Обязательно дальше
- Персистентное хранение пользователей/устройств/сессий.
- Реальный device trust lifecycle (подтверждение, отзыв, истечение срока).
- Rate limiting для auth и pairing.
- Аудит действий (вход, pairing, MCP tool calls).
- Ограничение прав инструментов (least privilege).
- TLS/WSS вне локальной сети.
- Защита от утечки секретов (без токенов в логах).

---

## 11. Ограничения текущего MVP

- Нет постоянной БД (in-memory state).
- Pairing и агенты частично заглушены.
- WebSocket только демонстрационный (hello/ack).
- Нет полноценной policy-модели и audit log.
- Нет production-настроек безопасности (rate limits, строгий CORS, TLS-терминация).
- Mobile web и Android companion покрывают базовые сценарии, но не полный жизненный цикл устройств.

---

## 12. Следующие шаги

1. Ввести персистентное хранилище (устройства, агенты, сессии, audit).
2. Реализовать настоящий device-code flow с подтверждением авторизованным пользователем.
3. Связать Supabase user identity с владением устройствами/агентами.
4. Расширить MCP инструменты и добавить policy enforcement.
5. Сделать WebSocket канал событийным (presence, статус задач, уведомления).
6. Довести mobile web и Android companion до единого стабильного UX связки.
7. Подготовить интеграцию CoreIDE desktop с CorePair (аккаунт, устройства, агенты).
