# R4-09 — Server Core Hardening (CorePair)

## Область
- `corepair-server/src/routes/mcp.rs`
- `corepair-server/src/routes/pairing.rs`
- `corepair-server/src/routes/ws.rs`

Другие файлы не менялись. Секреты/ключи/токены в код и логи не добавлялись.

## Что сделано

### 1) Pairing (`pairing.rs`)
- Добавлена проверка владельца (owner token) для защищённых операций:
  - `POST /api/v1/pair/confirm` — требует валидный user Bearer token.
  - `GET /api/v1/agents` — требует валидный user Bearer token.
  - `GET /api/v1/agents/:id` — требует валидный user Bearer token.
  - `DELETE /api/v1/agents/:id` — требует валидный user Bearer token.
- Проверка работает в обоих режимах auth:
  - local: проверка через `state.user_by_token(...)`;
  - supabase: проверка через `SupabaseClient::get_user(...)` (без логирования токена).
- Device-flow endpoints оставлены совместимыми по смыслу:
  - `POST /api/v1/pair/device-code` (создание кода устройством) — публичный;
  - `POST /api/v1/pair/poll` (poll по device_code) — публичный;
  - `POST /api/v1/agents/heartbeat` — как и раньше, требует Bearer agent token.
- Усилена валидация входных данных:
  - `device_name` / `platform` — trim, длина, допустимые символы для platform;
  - `user_code` — trim/upper, непустой, лимит длины, формат `[A-Z0-9_-]`;
  - `device_code` — trim, непустой, лимит длины, формат `[A-Za-z0-9_-]`.
- Ошибки возвращаются через существующий `ApiError` (единый JSON-стиль `{error, message}`).
- Логи очищены от чувствительных данных: не логируются user_code/device_code/access_token/Authorization; подтверждение pairing логируется только по `agent_id`.

### 2) MCP (`mcp.rs`)
- Добавлена обработка `Authorization` (optional bearer) на `/mcp`:
  - если Bearer передан, но токен невалиден (ни user session, ни agent token) — запрос отклоняется JSON-RPC ошибкой (`-32001`, `invalid_token`);
  - если Bearer не передан — базовые методы остаются доступными для совместимости.
- Добавлена проверка прав для чувствительных MCP tools:
  - `list_agents`, `get_agent`, `revoke_agent` требуют owner user token (иначе tool error `unauthorized`).
  - `create_pair_code` / `get_pair_status` остаются доступными (с валидацией аргументов), чтобы не ломать device-flow использование.
- Усилена валидация JSON-RPC входа:
  - проверка `method` (непустой, длина <= 64, допустимые символы);
  - нормализация `id` (string/number/null, безопасный fallback; строка обрезается);
  - `params` должны быть объектом (или null);
  - `params.arguments` должны быть объектом (или null);
  - валидация tool name (длина/пустота).
- Усилена валидация аргументов tools:
  - длины строковых аргументов ограничены;
  - формат `platform` и `device_code` проверяется;
  - `agent_id` проверяется как UUID;
  - capabilities ограничиваются по количеству и длине элементов.
- Публичный формат MCP-ответов/методов сохранён (JSON-RPC + существующая структура tool result/error).

### 3) WebSocket (`ws.rs`)
- Добавлены лимиты/таймауты:
  - `max_message_size` / `max_frame_size` = 16 KiB;
  - idle timeout = 120s (закрытие с причиной `idle timeout`);
  - лимит сообщений на соединение = 256 (защита от спама).
- Улучшена обработка входящих сообщений:
  - поддерживаются текстовые JSON-сообщения (`ping`, `hello`, `close`);
  - неизвестные типы возвращают явную ошибку `unknown_message_type` (без падения соединения);
  - не-JSON текст обрабатывается как безопасный ack с ограниченным preview (256 символов);
  - пустые/необъектные JSON-сообщения отклоняются понятной ошибкой.
- Бинарные фреймы отклоняются явной ошибкой (`unsupported_binary`).
- Закрытие/очистка: при таймауте и лимите отправляется ошибка и CloseFrame; при ошибках чтения/записи цикл корректно завершается.
- Логи без секретов (только служебные события connect/disconnect/errors).

## Совместимость / риски
- Публичный формат API сохранён (пути и JSON-структуры не менялись).
- Поведенческое изменение (ожидаемое по задаче безопасности): owner-эндпоинты pairing и owner-only MCP tools теперь требуют валидный owner Bearer token.
- MCP базовые методы (`initialize`, `ping`, `tools/list`, `notifications/initialized`) и безопасные tools (`ping`, `get_server_info`, `server_status`) остаются доступными без токена.

## Проверка
Выполнено в `corepair-server/`:

```powershell
cmd /c "cargo check 2>&1 && echo CARGO_OK"
```

Результат:
- `Finished dev` profile [unoptimized + debuginfo] target(s)
- `CARGO_OK`
- ошибок компиляции нет (предупреждений нет)

## Примечания
- В рамках задания менялись только 3 разрешённых файла routes.
- Состояние pairing/agents уже очищается в `state.rs` (expired codes cleanup); со стороны WS добавлена корректная очистка соединения по таймауту/лимитам.
