# r4-18 — CorePair docs sync

## Что сделано

Синхронизировал документацию CorePair с фактическим кодом `corepair-server` (включая изменения r4 по валидации и owner-проверкам) и обновил README сервера/Android companion.

Проверка фактов выполнялась по коду (routes/models/state/main/mobile static/android API client), без догадок.

## Файлы в зоне ответственности

- `docs/COREPAIR.md`
- `corepair-server/README.md`
- `android/README.md`

## Что проверено (источники фактов)

- Маршруты и поведение: `corepair-server/src/routes/*.rs`, `corepair-server/src/main.rs`
- Модели/валидация/ошибки/state: `corepair-server/src/models.rs`, `corepair-server/src/error.rs`, `corepair-server/src/state.rs`, `corepair-server/src/routes/util.rs`, `corepair-server/src/supabase.rs`
- Конфиг/env: `corepair-server/.env.example`
- Mobile web: `corepair-server/static/mobile.html` (поиск по fetch/эндпоинтам/использованию auth headers)
- Android фактические вызовы API: `android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`
- Арх. ограничения/контекст: `docs/ARCHITECTURE.md`

## Ключевые расхождения, которые исправлены в документации

- Убраны устаревшие утверждения, что pairing/MCP endpoints «без auth» в целом.
  - В коде `POST /api/v1/pair/confirm`, `GET/DELETE /api/v1/agents*` и MCP tools `list_agents/get_agent/revoke_agent` требуют owner Bearer token пользователя.
  - `POST /api/v1/agents/heartbeat` требует agent Bearer token.
  - Для MCP: если Bearer передан, он должен быть валидным (user или agent).
- Уточнены валидации/лимиты (email/password/display_name, device_name/platform/user_code/device_code/client_version/capabilities, JSON parsing errors).
- Уточнены auth-режимы и поведение (`local` vs `supabase`), только имена env: `COREPAIR_PORT`, `RUST_LOG`, `COREPAIR_CORS_ORIGINS`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`.
- Уточнён фактический WS stub (`/ws`): hello/ping/hello/close/ack/error, лимиты (idle timeout 120s, 256 msg/conn, 16KB text).
- Обновлено описание mobile web и Android companion под фактические возможности/вызовы.

## Важные фактические замечания (для следующих агентов)

- Mobile web (`corepair-server/static/mobile.html`) отправляет Bearer token для `/api/v1/auth/me` и `/api/v1/auth/logout`, но не прикладывает owner token к confirm/list/revoke agents. На текущем сервере это может давать `401`.
- Android `CorePairApi.listAgents()` вызывает `GET /api/v1/agents` без `Authorization` header, тогда как сервер требует owner Bearer token. Это рассинхрон клиента и server-side проверки (документация теперь это отражает).

## Ограничения / что не делал

- Не менял код сервера/Android, только документацию в своей зоне.
- Не запускал сборку/тесты (задача документационная; факты сверены по исходникам).
- Не делал git commit.

## Статус

Готово. Документы в зоне `r4-18` приведены к текущему поведению кода.
