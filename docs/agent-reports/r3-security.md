# R3 Security Checklist — CoreIDE / CorePair (MVP)

**Дата:** 2026-12-24  
**Статус:** практический чеклист перед demo/LAN/MVP  
**Основано на:** `corepair-server/src/*`, `corepair-server/.env.example`, `corepair-server/static/mobile.html`, `android/*`, `docs/COREPAIR.md`, `docs/agent-reports/security.md`  
**Ограничение:** только анализ/документация, код не менялся.

## Как пользоваться

- `[ ]` — не сделано / не проверено
- `[x]` — сделано
- `[N/A]` — не применимо для текущего режима
- **P0** — блокер перед любым запуском вне localhost / перед demo в общей сети
- **P1** — обязательно до MVP для внешних тестеров
- **P2** — hardening после MVP

---

## 0. Контекст (текущее состояние, важно для MVP)

- Auth режим выбирается автоматически: `supabase`, если заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`, иначе `local` (`corepair-server/src/state.rs`).
- `local` режим хранит пользователей/пароли/сессии/агентов **в памяти**; пароли в local stub сейчас в plaintext (`InnerState.passwords`). Это только для локальной разработки.
- `GET /api/v1/auth/config` отдаёт только `mode`, `supabase_configured`, `supabase_url` (anon key не отдаётся) — это ок.
- В сервере уже есть защита от частого footgun: `.env.example` и docs используют только anon/publishable key; `service_role` нельзя использовать в клиентах.
- CORS по умолчанию permissive (`*`), если не задан `COREPAIR_CORS_ORIGINS` (`corepair-server/src/main.rs`).
- Pairing/agents endpoints сейчас фактически без user-auth binding (MVP-заглушка): любой клиент, который может достучаться до API, может создать/подтвердить pairing и смотреть/отзывать агентов. Это главный продуктовый риск для shared-сети.
- `/ws` — stub без auth/origin/rate-limit.
- Android хранит сессию в обычном `DataStore Preferences` (`android/.../SessionStore.kt`), `usesCleartextTraffic="true"`, `allowBackup="true"` в манифесте.

---

## 1. Supabase keys (P0)

### 1.1 Какие ключи допустимы

- [ ] **P0** В `.env`/секретах используется только `SUPABASE_ANON_KEY` (anon/publishable). `service_role` отсутствует в коде, env, mobile/web/android, логах, скриншотах.
- [ ] **P0** `SUPABASE_URL` указывает на свой проект (`https://<project>.supabase.co`), значение проверено перед запуском.
- [ ] **P0** `.env` не коммитится; `.env.example` содержит только плейсхолдеры (уже так — не ломать).
- [ ] **P0** Перед публикацией/демо выполнен secret-scan по репо и артефактам (`service_role`, `sb_secret`, JWT-подобные строки, реальные URL/keys).

### 1.2 Разделение env по контурам

- [ ] **P0** Отдельные Supabase-проекты/ключи для `dev` и `demo/prod` (минимум — отдельные ключи и отдельный `.env`).
- [ ] **P1** В CI/хостинге секреты хранятся в secret store, а не в plaintext файлах на шаре.
- [ ] **P1** Есть процедура ротации anon key (понимаем, что anon public by design, но ротация нужна при инциденте/утечке конфигурации проекта).

### 1.3 Настройки Supabase Auth (MVP)

- [ ] **P0** В Supabase включён только нужный провайдер (обычно Email). Лишние провайдеры выключены.
- [ ] **P0** Для MVP выбрана политика email confirmation осознанно:
  - либо подтверждение email включено (безопаснее),
  - либо выключено только для локального демо; тогда это явно отмечено в release notes.
- [ ] **P1** Настроены redirect URLs / site URL только на доверенные домены (не `*`).
- [ ] **P1** Включены базовые лимиты Supabase Auth (rate limits / bot protection), проверен порог на brute-force.
- [ ] **P1** Password policy в Supabase не слабее серверной локальной валидации (минимум 6, лучше 8+ для MVP).

### 1.4 Минимальная проверка

- [ ] **P0** `GET /api/v1/auth/config` возвращает ожидаемый `mode` и `supabase_configured`.
- [ ] **P0** Регистрация/логин проходят через CorePair (`/api/v1/auth/*`), клиент не ходит в Supabase с `service_role`.
- [ ] **P0** В репозитории нет совпадений по `service_role`/`SUPABASE_SERVICE_ROLE_KEY`.

---

## 2. Токены и сессии (P0)

### 2.1 Пользовательские токены (Supabase/local)

- [ ] **P0** Access/refresh токены никогда не пишутся в логи, crash reports, toast/ошибки UI, query string.
- [ ] **P0** `/api/v1/auth/me`, `/api/v1/auth/logout`, `/api/v1/auth/refresh` принимают токен только через `Authorization: Bearer ...` (не через URL).
- [ ] **P0** Ошибки auth не раскрывают лишнее (не возвращать upstream body/token детали клиенту без фильтрации).
- [ ] **P1** На клиенте access token хранится только в памяти/защищённом хранилище; refresh token — только в защищённом хранилище.
- [ ] **P1** Logout на клиенте очищает локальную сессию даже при сетевой ошибке (best-effort server logout уже есть в API-контракте).
- [ ] **P1** Для Supabase режима определён срок жизни access token и сценарий refresh (авто-refresh или повторный login) — без «вечных» токенов в UI.

### 2.2 Local mode (только dev)

- [ ] **P0** Local mode не включается на публичном/общем стенде. Если `SUPABASE_*` не заданы — сервер считается dev-only.
- [ ] **P0** Сервер в local mode слушает только `127.0.0.1` (или недоступен извне через firewall). Не публиковать `0.0.0.0` без внешнего auth.
- [ ] **P1** До выхода MVP: заменить plaintext-пароли на `argon2id/bcrypt` + соль; добавить TTL/ротацию local sessions.
- [ ] **P1** Ограничить попытки login/register (rate limit по IP + email).

### 2.3 Agent tokens

- [ ] **P0** Agent token (`cp_agent_...`) трактовать как секрет устройства: не логировать, не показывать в UI после первого получения (кроме явного one-time экрана).
- [ ] **P0** Перед релизом MVP: сделать выдачу agent token one-time (только при подтверждённом pairing) и не возвращать его повторно из обычных list/get endpoints.
- [ ] **P1** Добавить срок действия/ротацию agent token и отзыв при unpair/revoke.
- [ ] **P1** Heartbeat принимает только валидный Bearer agent token; payload ограничен по размеру (статус/версия/capabilities).
- [ ] **P2** Привязать agent token к `owner_user_id` и device fingerprint.

### 2.4 Проверка токенов

- [ ] **P0** Ручной smoke: login -> `/me` с токеном -> logout -> повторный `/me` даёт 401.
- [ ] **P0** Ручной smoke: запросы с мусорным/пустым Bearer токеном возвращают корректную 401/400, без stack trace.

---

## 3. Pairing (P0)

### 3.1 Базовый поток (как должно работать в MVP)

- [ ] **P0** Подтверждён фактический поток: устройство запрашивает code (`POST /api/v1/pair/device-code`) -> пользователь подтверждает (`POST /api/v1/pair/confirm`) -> устройство poll'ит (`POST /api/v1/pair/poll`) -> агент появляется в `/api/v1/agents`.
- [ ] **P0** UI показывает код, срок действия и понятный статус: pending / confirmed / expired / invalid.
- [ ] **P0** Код одноразовый: после успешного confirm повторный confirm не создаёт второй активный агент без явного намерения.

### 3.2 Защита pairing flow

- [ ] **P0** **Блокер для shared/demo сети:** `pair/confirm`, `agents list/get/delete`, `pair status` защищены auth (только владелец/авторизованный пользователь). Сейчас в коде это не так — до фикса не выставлять сервер в общую сеть.
- [ ] **P0** Rate limit на `POST /api/v1/pair/device-code`, `POST /api/v1/pair/confirm`, `POST /api/v1/pair/poll` (IP + device/user fingerprint).
- [ ] **P0** Ограничение попыток confirm по `user_code` (например 5 попыток / окно) + блокировка/истечение после лимита.
- [ ] **P0** TTL pairing code короткий (текущие 10 мин приемлемо для MVP), просроченные коды очищаются и не подтверждаются.
- [ ] **P1** `user_code` не логируется полностью; в логах только маска (`ABCD-****`).
- [ ] **P1** `device_name/platform/client_version/capabilities` валидируются по длине/символам (частично уже есть) и обрезаются безопасно.
- [ ] **P1** Poll возвращает минимально нужные данные; не отдавать лишние поля об устройстве/владельце.

### 3.3 Привязка владельца и устройств

- [ ] **P1** Pending code и agent привязаны к `owner_user_id` (сейчас не видно в модели).
- [ ] **P1** Revoke/delete агента разрешён только владельцу.
- [ ] **P1** Отдельный статус агента: `pending`, `online`, `offline`, `revoked`; heartbeat обновляет только свой агент.
- [ ] **P2** Подтверждение pairing требует явного действия авторизованного пользователя в доверенном UI (не «кто угодно по коду»).

### 3.4 Проверка pairing

- [ ] **P0** Smoke: создать code -> confirm -> poll -> агент в списке.
- [ ] **P0** Smoke: просроченный/неверный code даёт ожидаемую ошибку, без утечки деталей.
- [ ] **P0** Smoke: revoke/delete делает агента недоступным для дальнейшего heartbeat/использования.

---

## 4. CORS (P0)

### 4.1 Политика по окружениям

- [ ] **P0** Для production/demo в общем доступе задан `COREPAIR_CORS_ORIGINS` со списком точных origin'ов (без `*`).
- [ ] **P0** Если `COREPAIR_CORS_ORIGINS` пустой/невалидный в production-конфиге — запуск должен считаться небезопасным (предпочтительно fail-fast; как минимум алерт в логах и блок релиза).
- [ ] **P0** В разрешённых origin'ах нет лишних доменов, wildcard-доменов и случайных LAN-IP, которые не используются.
- [ ] **P1** Для local dev допустим permissive CORS только при bind на `127.0.0.1`.

### 4.2 Заголовки и методы

- [ ] **P0** `allow_methods`/`allow_headers` ограничены фактически нужными (`GET, POST, DELETE, OPTIONS`, `Authorization, Content-Type, Accept`) — уже близко к нужному, не расширять без причины.
- [ ] **P0** `allow_credentials` не включать без явной необходимости (сейчас не включён — ок).
- [ ] **P1** Проверить preflight (`OPTIONS`) для web/mobile origin'ов из whitelist.
- [ ] **P1** Для private-network/LAN сценария отдельно проверить браузерные ограничения (CORS != защита сети).

### 4.3 Проверка CORS

- [ ] **P0** `curl`/браузер: разрешённый origin получает CORS-заголовки.
- [ ] **P0** Не разрешённый origin не получает allow-origin на свой домен.
- [ ] **P0** Конфиг demo: `COREPAIR_CORS_ORIGINS=https://<your-docs-or-ui-domain>` (или конкретный localhost origin для dev).

---

## 5. Транспорт, WS и поверхность API (P0/P1)

Эти пункты напрямую влияют на безопасность токенов/pairing.

- [ ] **P0** Внешний доступ только по HTTPS (reverse proxy/TLS). HTTP допустим только на localhost.
- [ ] **P0** `/mcp` не публиковать наружу без auth/policy (сейчас endpoint без auth). Для MVP: только localhost или за reverse proxy auth.
- [ ] **P0** `/ws` не публиковать наружу: сейчас это stub без auth/origin check/rate limit. Если не используется — выключить в публичном окружении.
- [ ] **P1** Для WS добавить auth handshake, проверку Origin, лимиты размера сообщений, idle timeout, max connections/IP.
- [ ] **P1** Rate limit на `/api/v1/auth/*`, `/api/v1/pair/*`, `/mcp`, `/ws`.
- [ ] **P1** Структурированные security-события в логах: login fail/success, pairing confirm fail/success, agent revoke, invalid token, rate-limit hit (без секретов).

---

## 6. Android / mobile companion (P1 для MVP)

- [ ] **P0** Для любого не-localhost сервера Android использует только HTTPS URL.
- [ ] **P1** Перед release: выключить cleartext traffic (`android:usesCleartextTraffic="false"`), разрешить HTTP только для debug/local через network security config.
- [ ] **P1** Токены/сессию хранить в encrypted storage (Keystore-backed), не в обычном DataStore Preferences.
- [ ] **P1** `android:allowBackup` для release выключен или ограничен backup rules (чтобы не утекали токены/сессия).
- [ ] **P1** Добавить OkHttp timeouts, обработку 401/refresh, аккуратные ошибки без утечки токенов.
- [ ] **P2** Certificate pinning / trust hardening для production-домена.

---

## 7. Быстрые команды проверки (перед demo)

```powershell
# 1) Секреты в репо (грубая проверка)
rg -n "service_role|SUPABASE_SERVICE_ROLE_KEY|sb_secret|BEGIN PRIVATE KEY" .

# 2) Проверка конфигурации
curl http://127.0.0.1:8787/api/v1/auth/config
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info

# 3) CORS preflight (подставить свой origin)
curl -i -X OPTIONS http://127.0.0.1:8787/api/v1/auth/config ^
  -H "Origin: https://example.com" ^
  -H "Access-Control-Request-Method: GET"

# 4) Auth smoke
curl -X POST http://127.0.0.1:8787/api/v1/auth/login ^
  -H "Content-Type: application/json" ^
  -d "{\"email\":\"user@example.com\",\"password\":\"password123\"}"
```

Ожидаемо перед demo:
- в п.1 нет реальных секретов;
- в п.2 `mode` соответствует окружению (`local` только для dev);
- в п.3 CORS разрешён только для whitelist origin;
- в п.4 токен не светится в логах.

---

## 8. MVP Go/No-Go (минимум)

**Go только если одновременно:**
- [ ] Секреты: только anon key, `service_role` нигде не найден.
- [ ] Режим понятен: `local` = только localhost/dev; `supabase` = demo/test.
- [ ] CORS whitelist задан для demo/prod.
- [ ] Токены не логируются и не отдаются в URL.
- [ ] Pairing не открыт в общую сеть без auth + rate limit (или сервер доступен только локально).
- [ ] `/mcp` и `/ws` не торчат наружу без защиты.
- [ ] Android не использует HTTP вне localhost.

**No-Go:**
- [ ] найден `service_role` в клиенте/репо/конфиге;
- [ ] сервер в `local` режиме доступен из LAN/интернета;
- [ ] CORS = `*` на публичном/demo стенде;
- [ ] pairing endpoints доступны без auth в общей сети;
- [ ] токены сохраняются в plaintext/логи/бэкапы без защиты.

---

## 9. Следующие действия (после чеклиста)

1. **P0 кодовый фикс:** auth/ownership для pairing и agents endpoints + rate limits.
2. **P0 конфиг:** CORS whitelist по env, безопасный дефолт для non-local.
3. **P0 секреты:** secret-scan в CI (gitleaks/trufflehog) и pre-commit.
4. **P1 токены:** one-time agent token, TTL/rotation, убрать plaintext local passwords.
5. **P1 Android:** encrypted storage + network security config + backup rules.
6. **P1 наблюдаемость:** audit/security logs без чувствительных данных.
