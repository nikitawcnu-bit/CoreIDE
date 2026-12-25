# r4-47 — Security / Privacy docs

**Агент:** r4-47 (Round 4)  
**Дата:** 2026-12-25  
**Задача:** подготовить честные trust/security документы без обещаний и без секретов.

## Затронутые файлы (только разрешённые)

- `SECURITY.md` (корень) — создан.
- `docs/PRIVACY.md` — создан.
- `docs/agent-reports/r4-47-security-privacy.md` — этот отчёт.

## Что сделано

### 1) `SECURITY.md`
Добавлен практический процесс сообщения об уязвимости:
- основной путь: GitHub Security Advisories (`Security` → `Advisories` → `Report a vulnerability`);
- запасной путь: публичный Issue только без деталей эксплуатации, с просьбой о приватном канале.
- указано, что вкладывать в отчёт (версия/коммит, шаги воспроизведения, влияние, условия).

Указан scope:
- desktop CoreIDE (`src/`, `Cargo.toml`);
- `corepair-server/`;
- mobile web UI (`/mobile`, обслуживается corepair-server);
- Android companion (`android/`).

Явно указаны ограничения:
- нет bounty;
- нет SLA/гарантированного времени ответа;
- нет обещаний «гарантированной безопасности».

### 2) `docs/PRIVACY.md`
Описано по факту кода:

- **Локально (desktop):** local-first; файлы открываются/сохраняются пользователем; настройки сохраняются в JSON (`%APPDATA%\CoreIDE\settings.json`, fallback `%USERPROFILE%\.coreide\settings.json`, затем `coreide_settings.json`).
- **Сеть (CorePair):** только при явном запуске/подключении пользователем. Перечислены категории данных: auth, pairing, agents/heartbeat, MCP JSON-RPC, WS сообщения.
- **Хранение CorePair:** in-memory (по README/коду состояния), local mode — MVP stub.
- **Mobile web:** страница `/mobile` использует API CorePair server.
- **Android:** подключается к указанному пользователем URL, хранит токен/refresh локально в DataStore; сетевые запросы к CorePair API.
- **Supabase:** опционально, только env `SUPABASE_URL`, `SUPABASE_ANON_KEY` (упомянуты также `COREPAIR_PORT`, `COREPAIR_CORS_ORIGINS`, `RUST_LOG` как env-настройки).
- **Телеметрия:** по умолчанию нет; подтверждено проверкой кода/зависимостей (нет telemetry/analytics SDK).
- **Логи:** перечислены данные, которые не должны попадать в логи (пароли, токены, Authorization, ключи Supabase, секреты, содержимое пользовательских файлов); отмечено, что в текущем коде есть служебные логи auth-событий (email/user_id/agent_id) и что публичные логи нужно маскировать.

## Проверка фактов (по коду/файлам)

Проверено чтением/поиском:
- `README.md`, `corepair-server/README.md` — назначение компонентов, режимы auth, endpoints, in-memory ограничения.
- `src/main.rs` — путь сохранения настроек (`settings_path`) и локальное хранение `settings.json`/recent files; отсутствие сетевых/telemetry зависимостей в `Cargo.toml`.
- `corepair-server/Cargo.toml` — зависимости (tracing/axum/tokio/reqwest и т.д.), нет analytics SDK.
- `corepair-server/src/main.rs`, `corepair-server/src/routes/*`, `corepair-server/src/state.rs`, `corepair-server/src/supabase.rs` — env (`COREPAIR_PORT`, `COREPAIR_CORS_ORIGINS`, `SUPABASE_URL`, `SUPABASE_ANON_KEY`), tracing-логирование, auth/pairing/agents/ws/mcp поведение, in-memory хранение, local plaintext password (MVP stub).
- `android/app/src/main/java/com/coreide/corepair/data/SessionStore.kt`, `CorePairApi.kt` — локальное хранение токена/настроек в DataStore, HTTP-запросы к серверу, комментарий о не-логировании токенов.
- Поиск по репозиторию (`rg`) по `telemetry|analytics|sentry|posthog|mixpanel` — совпадения в документах/политике, не в реализации/зависимостях.

## Ограничения / честные примечания

- Не делал `git commit` (по правилу).
- Не добавлял секреты и не цитировал реальные значения env.
- Документы описывают текущее состояние MVP; security/privacy риски и ограничения CorePair частично уже зафиксированы в `corepair-server/README.md` (in-memory, local auth stub, permissive CORS по умолчанию и т.д.) — в SECURITY/PRIVACY даны ссылки/упоминания без преувеличений.
