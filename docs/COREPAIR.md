# CorePair

CorePair — связующий сервисный слой экосистемы CoreIDE. Он отвечает за аккаунты, связку устройств, реестр агентов, маршрутизацию действий и интеграцию с MCP/agents.

> **Статус:** рабочий MVP-каркас (API и контуры доступны, часть сценариев упрощена)  
> **Последнее обновление:** 2026-12-22  
> **Владелец документа:** OWNER (этот документ)  
> **Связанные документы:** `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `corepair-server/README.md`

Документ описывает фактическое состояние `corepair-server/`, целевую роль CorePair и практические сценарии для Windows, Linux, mobile web и Android companion.

---

## 1. Роль CorePair в экосистеме

CoreIDE остаётся **local-first desktop** приложением. CorePair не заменяет редактор и не переносит основную работу в облако. Его задача — безопасно соединять компоненты экосистемы:

- **CoreIDE (desktop)** — основная среда разработки.
- **CorePair server** — API, auth, pairing, реестр агентов, MCP endpoint, web companion.
- **Mobile web** — быстрый доступ из браузера телефона (страница `/mobile`).
- **Android companion** — нативное мобильное приложение для базовых действий.
- **Supabase accounts** — опциональная аутентификация пользователей.
- **MCP/agents** — инструменты и агенты, которые получают доступ только через контролируемый слой.

### Принцип границы ответственности

- **CorePair** — диспетчер доверия, связки и маршрутизации.
- **Агенты/инструменты** — исполнители конкретных действий.
- **Клиенты (desktop/web/android)** — поверхности управления и наблюдения.

CorePair не должен становиться «скрытым монолитом», который выполняет всю бизнес-логику IDE. Его ценность — прозрачный контракт и контроль доступа.

---

## 2. Фактическое состояние реализации (на 2026-12-22)

В `corepair-server/` реализовано:

- HTTP сервер на `axum` + `tokio`.
- Graceful shutdown по сигналу завершения.
- CORS-слой (по умолчанию permissive; можно ограничить через `COREPAIR_CORS_ORIGINS`).
- Системные endpoints: `GET /health`, `GET /version`, `GET /info`.
- Auth API (local stub или Supabase proxy):
  - `GET /api/v1/auth/config`
  - `POST /api/v1/auth/register`
  - `POST /api/v1/auth/login`
  - `GET /api/v1/auth/me`
  - `POST /api/v1/auth/logout`
  - `POST /api/v1/auth/refresh`
- Pairing / agents API (MVP):
  - `POST /api/v1/pair/device-code`
  - `POST /api/v1/pair/confirm`
  - `POST /api/v1/pair/poll`
  - `GET /api/v1/agents`
  - `GET /api/v1/agents/:id`
  - `DELETE /api/v1/agents/:id`
  - `POST /api/v1/agents/heartbeat`
- MCP JSON-RPC endpoint: `POST /mcp`
  - методы: `initialize`, `ping`, `tools/list`, `tools/call`, `notifications/initialized` (допускается)
  - инструменты: `ping`, `get_server_info`, `server_status`, `list_agents`, `get_agent`, `create_pair_code`, `get_pair_status`, `revoke_agent`
- Mobile web UI: `GET /` и `GET /mobile`.
- WebSocket stub: `GET /ws` (hello/ack/ping-сообщения).
- Fallback `404` JSON для неизвестных маршрутов.

### Что важно понимать

- **Хранилище in-memory:** пользователи/сессии/агенты/pairing codes теряются при перезапуске.
- **Local auth — заглушка:** подходит для локальной разработки и проверки контракта, но не для production.
- **Pairing/agents — MVP-контур:** базовые операции есть, но полного device trust lifecycle, ownership и аудита ещё нет.
- **WebSocket — не полнофункциональный протокол агентов:** сейчас это минимальный транспорт для экспериментов.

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
                                                    | local or remote executors |
                                                    +---------------------------+
```

### Целевые свойства

- **Единый контракт:** одинаковые API для web, Android и desktop-клиентов.
- **Явное доверие:** устройство/агент не считается доверенным без подтверждённого pairing.
- **Минимальные привилегии:** инструмент получает только доступ, необходимый для задачи.
- **Наблюдаемость:** каждое важное действие можно объяснить по статусу/логу/аудиту.

---

## 4. Компоненты

### 4.1 CorePair server
Центральный сервис, который:
- принимает auth-запросы;
- хранит состояние MVP (in-memory);
- выдаёт/проверяет сессии (в local режиме);
- проксирует auth в Supabase (в supabase режиме);
- предоставляет MCP endpoint;
- отдаёт mobile web страницу;
- обслуживает pairing/agents API.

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

CorePair поддерживает два режима.

### 5.1 `local` (по умолчанию)

- In-memory заглушка.
- Используется для локальной разработки и проверки контракта API.
- Данные не сохраняются между перезапусками.
- Не использовать как production-auth.

### 5.2 `supabase` (опционально)

- Включается, если заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- CorePair проксирует auth-запросы в Supabase GoTrue.
- Единый API для mobile web и Android companion.
- Клиент/сервер используют только `anon` key (никакого `service_role`).

### Переменные окружения

| Переменная | Назначение | По умолчанию / примечание |
|---|---|---|
| `COREPAIR_PORT` | Порт HTTP-сервера | `8787` |
| `RUST_LOG` | Уровень логов | `info,tower_http=info,axum::rejection=trace,corepair_server=debug` |
| `COREPAIR_CORS_ORIGINS` | Разрешённые origins (CSV) | Пусто = permissive `*` (только для локального MVP) |
| `SUPABASE_URL` | URL проекта Supabase | Включает supabase-режим при совместной настройке с anon key |
| `SUPABASE_ANON_KEY` | Публичный `anon` key | Никогда не заменять на `service_role` |

### Пример запуска (PowerShell)

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```

### Минимальная настройка Supabase

1. Создать проект в Supabase.
2. В Project Settings -> API взять Project URL и `anon` key.
3. В Authentication -> Providers включить Email provider.
4. Для быстрого локального теста отключить подтверждение email (или подтверждать вручную).
5. Запустить `corepair-server` с env vars.
6. Открыть `/mobile` и выполнить регистрацию/вход.

### Правила безопасности для auth

- Не логировать access/refresh токены, пароли, секреты.
- Не передавать `service_role` ключ в mobile/web/desktop клиенты.
- Для production ограничить CORS конкретными origins.
- Считать local-режим небезопасным по умолчанию и не включать его во внешней среде без дополнительных мер.

---

## 6. Pairing и агенты

### 6.1 Текущий MVP-поток (фактический)

1. Клиент вызывает `POST /api/v1/pair/device-code` (имя устройства, платформа, опционально версия/возможности).
2. Сервер возвращает `device_code`, `user_code`, `verification_uri`, интервал опроса и срок действия.
3. Код подтверждается через `POST /api/v1/pair/confirm` (MVP-подтверждение).
4. Клиент опрашивает статус через `POST /api/v1/pair/poll` по `device_code`.
5. После подтверждения агент появляется в `GET /api/v1/agents`.
6. Агент может отправлять heartbeat (`POST /api/v1/agents/heartbeat`) с Bearer agent token.
7. Агент можно получить/отозвать через `GET|DELETE /api/v1/agents/:id`.

### 6.2 Целевой поток (усиленный)

1. Устройство запрашивает код сопряжения.
2. Пользователь подтверждает код в авторизованном клиенте (desktop/mobile web/android).
3. Сервер связывает устройство с конкретным пользователем/аккаунтом.
4. Сервер выдаёт доверенную сессию/токен устройству с ограниченными правами.
5. Устройство открывает защищённый канал (WSS) и публикует presence/capabilities.
6. Пользователь может отзывать доступ (unpair/revoke), а сервер фиксирует аудит.

### 6.3 Контрактные ожидания (для клиентов)

- Клиент должен корректно обрабатывать состояния `pending / confirmed / expired / revoked` (или эквивалентные ответы API).
- Polling не должен быть агрессивным; использовать интервал, выданный сервером.
- `device_code` и токены — чувствительные данные; не показывать их в логах и скриншотах ошибок без необходимости.
- UI должен различать «код создан», «ожидает подтверждения», «подтверждено», «истекло», «отозвано».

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
- `notifications/initialized` (допускается)

Доступные инструменты (MVP):
- `ping` — проверка канала.
- `get_server_info` — информация о сервере.
- `server_status` — здоровье/auth/uptime/статистика.
- `list_agents` — список агентов.
- `get_agent` — получить агента по `agent_id`.
- `create_pair_code` — создать код сопряжения.
- `get_pair_status` — проверить статус pairing по `device_code`.
- `revoke_agent` — отозвать/удалить агента по `agent_id`.

### 7.3 Примеры запросов

Список инструментов:

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

Создание pairing code:

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"My Phone","platform":"android"}}}'
```

Проверка статуса pairing:

```bash
curl -X POST http://127.0.0.1:8787/mcp \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_pair_status","arguments":{"device_code":"dc_xxx"}}}'
```

### 7.4 Целевое развитие MCP/agents

- Реестр инструментов и capabilities агентов.
- Привязка агента к аккаунту и доверенному устройству.
- Маршрутизация команд на конкретный агент/устройство.
- Политики разрешений (read/write/run/terminal/network).
- Аудит вызовов инструментов и результатов.
- Явные уровни риска инструментов (safe / confirm-required / privileged).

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
- проверка MCP.

**Плюс:** работает сразу, без установки.  
**Ограничение:** зависит от сетевой доступности сервера и браузера; при кастомном origin нужны корректные CORS-настройки.

### 8.2 Android companion

Android companion (`android/`) — нативное приложение (Kotlin, Jetpack Compose, Material 3).

Текущие возможности:
- настройка URL сервера;
- регистрация/вход;
- получение текущего пользователя (`me`);
- выход;
- просмотр списка агентов;
- создание pairing code.

**Плюс:** нативный UX и локальное хранение сессии.  
**Ограничение:** текущая версия — MVP-каркас, без полного device lifecycle и push-уведомлений.

### 8.3 Правило разделения ответственности

- **Mobile web** — быстрый диагностический и onboarding-контур.
- **Android companion** — нативный companion для повторяющихся действий и будущих уведомлений.
- **Desktop** — место для рискованных подтверждений и полной настройки политик.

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

### 9.4 Диагностика (операционный сценарий)

1. Проверить `GET /health`.
2. Проверить `GET /info` (режим auth, endpoints, статистика).
3. Проверить `GET /api/v1/auth/config`.
4. Выполнить `tools/list` через `/mcp`.
5. Только после этого проверять pairing/agents.

---

## 10. Безопасность (текущее состояние и обязательный план)

### Уже учтено в текущем контуре

- Разделение режимов `local` / `supabase`.
- Использование `anon` ключа (без `service_role`).
- Bearer token для auth-операций.
- CORS настраивается через env (можно ограничить origins).
- Базовый JSON 404/fallback и graceful shutdown.

### Обязательно до production-использования

- Персистентное хранилище (пользователи/устройства/сессии/агенты/audit).
- Реальный device trust lifecycle (подтверждение, отзыв, истечение срока, привязка к владельцу).
- Rate limiting для auth и pairing.
- Аудит действий (вход, pairing, MCP tool calls).
- Ограничение прав инструментов (least privilege, policy enforcement).
- TLS/WSS вне локальной сети.
- Защита от утечки секретов (без токенов в логах, маскирование чувствительных полей).
- Явная модель владения агентами (кто может видеть/отзывать/вызывать).

### Угрозы, которые нужно держать под контролем

- Перехват или утечка токена/`device_code`.
- Подбор pairing code или brute-force auth.
- Чрезмерно широкие CORS-настройки в не-локальной среде.
- Агент с избыточными правами (особенно terminal/network/write).
- Ложное ощущение безопасности из-за local stub режима.

---

## 11. Ограничения текущего MVP

- Нет постоянной БД (in-memory state).
- Local auth — упрощённая заглушка.
- Нет полноценной multi-user авторизации владения агентами.
- WebSocket только демонстрационный (hello/ack/ping).
- Нет полноценной policy-модели и audit log.
- Нет production-настроек безопасности по умолчанию (строгий CORS, TLS-терминация, rate limits).
- Mobile web и Android companion покрывают базовые сценарии, но не полный жизненный цикл устройств.

---

## 12. Критерии готовности CorePair MVP

CorePair MVP считается усиленным и пригодным для ограниченного preview, когда:

- контракты API стабилизированы и задокументированы;
- pairing имеет явные состояния и корректную обработку истечения/отзыва;
- данные переживают перезапуск (персистентность);
- есть минимальный аудит безопасности;
- MCP-инструменты ограничены policy и понятными уровнями риска;
- mobile/web/desktop используют одинаковую модель ошибок и статусов.

---

## 13. Следующие шаги

1. Ввести персистентное хранилище (устройства, агенты, сессии, audit).
2. Реализовать настоящий device-code flow с подтверждением авторизованным пользователем.
3. Связать Supabase user identity с владением устройствами/агентами.
4. Расширить MCP инструменты и добавить policy enforcement.
5. Сделать WebSocket канал событийным (presence, статус задач, уведомления).
6. Довести mobile web и Android companion до единого стабильного UX связки.
7. Подготовить интеграцию CoreIDE desktop с CorePair (аккаунт, устройства, агенты).
