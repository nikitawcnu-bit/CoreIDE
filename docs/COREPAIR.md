# CorePair

CorePair — серверный компонент и протокол связки устройств/агентов для экосистемы CoreIDE.

Документ описывает целевую архитектуру, идею моста MCP/agents, меры безопасности и сценарии использования на Windows, Linux и Android. Текущая реализация в `corepair-server/` — минимальный скелет (in-memory, без реальной БД).

## 1. Цель

CorePair решает задачу безопасного "спаривания" (pair/connect) между:

- пользовательским аккаунтом;
- клиентом CoreIDE (desktop/mobile);
- агентом выполнения задач (локальный или удалённый);
- внешними инструментами (в будущем через MCP-мост).

Результат связки — доверенный канал, по которому можно:

- видеть список доступных агентов/устройств;
- отправлять команды и получать статусы;
- маршрутизировать запросы к инструментам (LSP, shell tasks, MCP tools и т.д.) с учётом прав доступа.

## 2. Роль в архитектуре CoreIDE

CoreIDE остаётся local-first приложением. CorePair не заменяет локальные подсистемы IDE, а дополняет их:

- **CoreIDE (клиент)**: UI, редактор, проектные функции.
- **Локальный агент CoreIDE** (план): выполняет действия на устройстве пользователя (файлы, процессы, локальные инструменты).
- **CorePair Server**: координация аккаунтов, связки устройств, presence, маршрутизация сообщений.
- **MCP/Tool bridge** (план): унификация доступа к инструментам и агентам через согласованный протокол.

Такое разделение позволяет использовать один и тот же UX связки для Windows/Linux/Android.

## 3. Компоненты (целевой вид)

```text
+--------------------+        HTTPS / WSS         +----------------------+
| CoreIDE Client     | <------------------------> | CorePair Server      |
| (Windows/Linux/    |                            | - Auth/API           |
|  Android)          |                            | - Pairing            |
+---------+----------+                            | - Agent Registry     |
          |                                       | - Message Router     |
          | local IPC / localhost                 | - Audit/Policy       |
          v                                       +----------+-----------+
+--------------------+                                       |
| Local Agent        |<---------------- WSS -----------------+
| (device-side)      |          (agent channel)
| - capabilities     |
| - command executor  |
| - MCP bridge (opt.) |
+---------+----------+
          |
          v
+--------------------+
| Local tools / MCP  |
| servers / services |
+--------------------+
```

## 4. Протокол (эволюция от скелета)

### 4.1 Базовые HTTP endpoint'ы

- `GET /health` — состояние сервиса.
- `GET /version` — версия сервера.

### 4.2 Аккаунты (MVP-заглушка)

- `POST /api/v1/auth/register` — регистрация.
- `POST /api/v1/auth/login` — вход.
- `GET /api/v1/auth/me` — профиль по токену.

В текущем скелете это in-memory заглушки для проверки контракта API.

### 4.3 Связка устройства (device-code flow)

Целевой поток:

1. Устройство/агент запрашивает `POST /api/v1/pair/device-code`.
2. Сервер возвращает `device_code`, `user_code`, `verification_uri`, TTL.
3. Пользователь подтверждает код в авторизованном клиенте (или веб-странице).
4. Устройство обменивает/получает агентный токен и открывает WSS-канал.
5. Сервер регистрирует агента в списке устройств (`GET /api/v1/agents`).

В скелете шаги упрощены: подтверждение моделируется `POST /api/v1/pair/confirm`.

### 4.4 Канал агента (WebSocket)

WebSocket (`/ws`) — базовый транспорт для двусторонней связи.

Текущая заглушка:
- отправляет `hello`;
- принимает текстовые сообщения и отвечает `ack`.

Целевой формат сообщений (пример):

```json
{
  "type": "command.request",
  "id": "msg_123",
  "agent_id": "agent_123",
  "payload": {
    "action": "mcp.tool.call",
    "tool": "workspace.search",
    "args": { "query": "CorePair" }
  }
}
```

```json
{
  "type": "command.result",
  "id": "msg_123",
  "status": "ok",
  "payload": { "items": [] }
}
```

## 5. Идея MCP / Agents Bridge

CorePair должен стать "диспетчером доверия и маршрутизации", а не монолитным исполнителем всего.

### Принцип

- **MCP** используется как стандартный слой описания инструментов (tools/resources/prompts).
- **Agent** — исполнитель с набором возможностей (capabilities), работающий на конкретном устройстве.
- **CorePair** связывает клиента с нужным агентом и проксирует запросы/ответы.

### Пример цепочки

1. CoreIDE на Android запрашивает действие "найти файл в проекте на домашнем ПК".
2. CorePair находит paired-агент на Windows/Linux машине пользователя.
3. Агент вызывает локальный MCP tool (например, поиск по workspace).
4. Результат возвращается через CorePair в мобильный клиент.

### Преимущества

- единый протокол связки для разных платформ;
- изоляция прав на уровне агента/устройства;
- возможность подключать несколько агентов с разными ролями (desktop, build, mobile companion).

## 6. Безопасность (базовые требования)

Текущий скелет не реализует безопасность полностью, но архитектура должна закладывать следующие меры.

### 6.1 Идентификация и аутентификация

- Хэширование паролей (Argon2/bcrypt/scrypt), никогда не plaintext.
- Короткоживущие access-токены + refresh-токены.
- Отдельные токены для пользователя и для агента/устройства.
- Отзыв токенов (revoke) и ротация.

### 6.2 Связка устройств

- Device code с коротким TTL и ограничением попыток.
- Подтверждение только авторизованным пользователем.
- Явное отображение имени устройства, платформы и fingerprint.
- Возможность "разорвать пару" (unpair) из UI.

### 6.3 Канал связи

- Только TLS (HTTPS/WSS) вне локальной разработки.
- Подпись/идентификация агента (ключ устройства, mTLS или аналог).
- Heartbeat/presence и защита от replay (nonce/sequence/timestamp).
- Ограничение размера сообщений и rate limiting.

### 6.4 Авторизация и аудит

- Модель прав по принципу least privilege (capabilities).
- Политики доступа на уровне действий (например, чтение файлов отдельно от shell-команд).
- Audit log для событий связки, входа, выполнения чувствительных команд.

### 6.5 Локальные данные

- На клиенте секреты хранить в системном хранилище (Windows Credential Manager / Linux Secret Service / Android Keystore).
- Логи не должны содержать токены и секреты.

## 7. Сценарии использования

### 7.1 Windows

**Сценарий:** CoreIDE на Windows работает как основной рабочий клиент и локальный агент.

- Пользователь входит в аккаунт.
- Локальный агент регистрируется в CorePair и получает статус "paired".
- С мобильного устройства можно запросить статус сборки или выполнить разрешённую MCP-команду на этом ПК.

### 7.2 Linux

**Сценарий:** Linux-машина как удалённая dev-машина/агент сборки.

- На Linux запущен headless-агент CorePair.
- Пользователь связывает его с аккаунтом через device-code flow.
- CoreIDE на Windows/Android отправляет команды сборки/поиска/анализа на Linux-агент.
- CorePair маршрутизирует запросы и статусы, не раскрывая прямой сетевой доступ без политики.

### 7.3 Android

**Сценарий:** Android-клиент как companion для просмотра и управления.

- Пользователь входит в тот же аккаунт.
- Видит список связанных агентов (Windows/Linux).
- Подтверждает pairing новых устройств.
- Отправляет лёгкие команды (статус, запуск задачи, запрос контекста) и получает результаты.

Для Android особенно важно:
- устойчивость к нестабильной сети;
- фоновые ограничения ОС;
- безопасное хранение токенов в Keystore.

## 8. План развития после скелета

1. Перейти с in-memory на постоянное хранилище.
2. Реализовать настоящий device-code flow и lifecycle токенов.
3. Ввести модель `Device/Agent/Session` с presence и heartbeat.
4. Определить версионированный протокол сообщений WS (envelope + типы событий).
5. Добавить MCP bridge слой (реестр инструментов, маршрутизация, policy enforcement).
6. Добавить тесты API/протокола и интеграционные сценарии Windows/Linux/Android.

## 9. Текущее состояние MVP (corepair-server)

В corepair-server/ реализован минимальный рабочий каркас:

- HTTP API (здоровье, auth stub, pairing stub, список агентов).
- MCP-style JSON-RPC endpoint POST /mcp с методами initialize, ping, 	ools/list, 	ools/call.
- Базовые MCP-инструменты: ping, get_server_info, list_agents, create_pair_code (поверх in-memory state).
- Мобильная web-страница GET /mobile (также /) на русском языке в стиле Liquid Glass:
  - проверка /health;
  - создание кода сопряжения;
  - просмотр списка агентов;
  - быстрая проверка MCP.
- CORS включён (для локального MVP), WebSocket stub сохранён.

Это основа для следующего шага: реальная авторизация, подтверждение pairing от авторизованного пользователя, персистентность и расширение MCP-инструментов.


## 10. Supabase integration (MVP, configurable)

The server supports two auth modes:

- `local` (default): in-memory stub (no persistence)
- `supabase`: proxies auth requests to Supabase GoTrue HTTP API

### Environment variables

- `SUPABASE_URL` (required for supabase mode), e.g. `https://xxxx.supabase.co`
- `SUPABASE_ANON_KEY` (required for supabase mode)
- `COREPAIR_PORT` (optional, default `8787`)

If both Supabase vars are set, server starts in `supabase` mode. Otherwise it falls back to `local`.

### API endpoints (auth)

- `POST /api/v1/auth/register` - register (email/password)
- `POST /api/v1/auth/login` - login (email/password)
- `POST /api/v1/auth/logout` - logout (Bearer token)
- `POST /api/v1/auth/refresh` - refresh session (refresh_token)
- `GET /api/v1/auth/me` - current user (Bearer token)
- `GET /api/v1/auth/config` - auth mode/config (no secrets)

### What to configure in Supabase

1. Create project.
2. Copy Project URL and anon key from Project Settings -> API.
3. Enable Email auth provider (Authentication -> Providers -> Email).
4. For quick testing, disable email confirmation (or confirm emails manually).
5. Run server with `SUPABASE_URL` and `SUPABASE_ANON_KEY`.
6. Use `/mobile` to register/login; session is stored in localStorage.

### Notes

- Use only the `anon` key in this project. Do not use `service_role`.
- Mobile/web client stores session tokens in localStorage (MVP only).
- Next step: tie Supabase user identity to device pairing/agent ownership and add RLS-backed persistence.
