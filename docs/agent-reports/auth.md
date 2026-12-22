# План внедрения Supabase-аккаунтов (CoreIDE / CorePair)

> Статус: план (документ для реализации). Код не менялся в рамках этого отчёта.  
> Дата: 2026-12-22  
> Область: `corepair-server/` (Rust/axum), desktop (`src/main.rs`, `crates/coreide-gui/`), mobile web (`corepair-server/static/mobile.html`), Android (`android/`).

## 1. Цель и границы

### Цель
Ввести реальные пользовательские аккаунты на базе Supabase, чтобы:
- пользователь мог зарегистрироваться/войти один раз и использовать аккаунт на desktop, mobile web и Android;
- устройства (desktop agent, phone companion) были привязаны к пользователю;
- pairing, список агентов и будущие синхронизируемые настройки работали в контексте аккаунта;
- доступ к данным ограничивался RLS (Row Level Security) на стороне Postgres.

### Non-goals (в этом этапе)
- не делать cloud-first IDE и не переносить рабочие файлы/проекты в облако;
- не хранить в Supabase содержимое исходников пользователя;
- не использовать `service_role` ключ в desktop/mobile/android;
- не включать realtime-синхронизацию редактора (это отдельный этап после аккаунтов/устройств).

## 2. Текущее состояние (по коду)

### Server (`corepair-server/`)
- Есть auth-роуты: `POST /api/v1/auth/register|login|logout|refresh`, `GET /api/v1/auth/me`, `GET /api/v1/auth/config` (`src/routes/auth.rs`).
- Два режима:
  - `local`: in-memory пользователи/сессии/пароли (`src/state.rs`), токен формата `cp_sess_*`.
  - `supabase`: прокси в GoTrue через `SUPABASE_URL` + `SUPABASE_ANON_KEY` (`src/supabase.rs`), проверка токена через `GET /auth/v1/user`.
- Pairing/agents уже есть (`/api/v1/pair/*`, `/api/v1/agents*`), но состояние in-memory (`InnerState`), без привязки к `user_id` и без персистентности.
- Agent token (`cp_agent_*`) выдаётся при подтверждении pairing; используется для heartbeat.
- CORS настраиваемый (`COREPAIR_CORS_ORIGINS`), есть `/health`, `/info`, `/mcp`, `/ws`.

### Desktop (`src/main.rs`)
- Экран Account — локальный placeholder: "Signed in (local placeholder)", без HTTP, без Supabase, без токенов.

### Mobile web (`corepair-server/static/mobile.html`)
- Реальный UI для auth/config/pairing/agents/MCP.
- Использует существующие `/api/v1/auth/*`; токен хранится в JS-состоянии страницы (не персистентно, теряется при перезагрузке).

### Android (`android/`)
- Есть `CorePairApi` (register/login/me/logout/config/agents/createPairCode), `SessionStore` (DataStore) сохраняет `token/refresh_token/email/display_name/user_id/mode`.
- Нет refresh-flow, нет обработки истечения access token, нет защищённого хранения (обычный DataStore Preferences), нет привязки pairing к авторизованному пользователю на сервере.

## 3. Целевая архитектура

### Принцип
**Supabase Auth (GoTrue) — источник истины для идентичности. CorePair server — шлюз/доверенная граница** для pairing, устройств, agent-токенов, MCP-политик и аудита.

### Режимы
- `local` (dev/offline): оставить для локальной разработки; без RLS/БД.
- `supabase` (основной): вход через GoTrue; данные аккаунта/устройств/агентов в Postgres Supabase; RLS включён.

### Доверенные зоны
- Desktop/mobile/android: только `SUPABASE_ANON_KEY` (если клиент когда-либо обращается к Supabase напрямую) и/или только CorePair API. **Никогда** `service_role`.
- CorePair server: `SUPABASE_URL`, `SUPABASE_ANON_KEY` (для прокси auth) и опционально `SUPABASE_SERVICE_ROLE_KEY` (только для серверных фоновых задач/миграционных админ-операций; не для обычных пользовательских запросов). Предпочтительно обходиться anon + JWT пользователя + RLS.

## 4. Модель данных (Supabase Postgres)

Схема: `public`. Идентификатор пользователя — `auth.users.id` (uuid).

### 4.1 Таблицы

#### `profiles` (профиль пользователя)
- `user_id uuid primary key references auth.users(id) on delete cascade`
- `display_name text not null default ''`
- `avatar_url text`
- `created_at timestamptz not null default now()`
- `updated_at timestamptz not null default now()`

Назначение: отображаемое имя/настройки профиля, не зависящие от payload JWT.

#### `user_devices` (устройства пользователя: desktop/mobile/android)
- `id uuid primary key default gen_random_uuid()`
- `user_id uuid not null references auth.users(id) on delete cascade`
- `kind text not null check (kind in ('desktop','android','mobile_web','agent'))`
- `platform text not null default ''` (windows/linux/android/web)
- `name text not null`
- `client_version text`
- `capabilities jsonb not null default '[]'::jsonb`
- `push_token text` (для Android, nullable; будущее)
- `last_seen_at timestamptz not null default now()`
- `revoked_at timestamptz`
- `created_at timestamptz not null default now()`
- unique/index: `(user_id, id)`, index по `(user_id, last_seen_at desc)`

Назначение: реестр устройств аккаунта (то, что пользователь видит в "моих устройствах").

#### `pairing_codes` (одноразовые коды связывания)
- `id uuid primary key default gen_random_uuid()`
- `owner_user_id uuid references auth.users(id) on delete cascade` (кто инициировал/подтвердил; nullable на этапе создания, если код создаёт агент)
- `device_code_hash text not null unique` (хранить только hash, не raw)
- `user_code_hash text not null unique`
- `device_name text not null`
- `platform text not null`
- `client_version text`
- `capabilities jsonb not null default '[]'::jsonb`
- `status text not null check (status in ('pending','confirmed','expired','cancelled')) default 'pending'`
- `expires_at timestamptz not null`
- `confirmed_at timestamptz`
- `confirmed_by_user_id uuid references auth.users(id)`
- `created_at timestamptz not null default now()`

Назначение: персистентный pairing (вместо in-memory map), устойчивый к рестарту сервера.

#### `agent_sessions` (сессии/токены агентов, привязанные к устройству)
- `id uuid primary key default gen_random_uuid()`
- `user_id uuid not null references auth.users(id) on delete cascade`
- `device_id uuid not null references public.user_devices(id) on delete cascade`
- `agent_token_hash text not null unique` (хранить только hash)
- `token_prefix text not null` (для отображения/отладки, напр. первые 8 символов)
- `scopes text[] not null default array['agent:heartbeat','agent:mcp']`
- `expires_at timestamptz` (nullable для MVP, но лучше задать TTL)
- `revoked_at timestamptz`
- `last_used_at timestamptz`
- `created_at timestamptz not null default now()`

Назначение: серверные токены агента (не Supabase JWT) с ограниченными scope.

#### `user_settings` (опционально, этап 2)
- `user_id uuid primary key references auth.users(id) on delete cascade`
- `settings jsonb not null default '{}'::jsonb`
- `updated_at timestamptz not null default now()`

Назначение: синхронизация нехитрых настроек (тема/акцент/последние предпочтения UI), без секретов.

#### `audit_events` (опционально, но рекомендуется)
- `id bigint generated always as identity primary key`
- `user_id uuid references auth.users(id) on delete set null`
- `device_id uuid references public.user_devices(id) on delete set null`
- `event_type text not null` (`auth.login`, `pair.confirmed`, `agent.revoked`, ...)
- `payload jsonb not null default '{}'::jsonb`
- `ip inet`
- `created_at timestamptz not null default now()`

### 4.2 SQL (скелет миграции)

```sql
create extension if not exists pgcrypto;

create table if not exists public.profiles (
  user_id uuid primary key references auth.users(id) on delete cascade,
  display_name text not null default '',
  avatar_url text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.user_devices (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users(id) on delete cascade,
  kind text not null check (kind in ('desktop','android','mobile_web','agent')),
  platform text not null default '',
  name text not null,
  client_version text,
  capabilities jsonb not null default '[]'::jsonb,
  push_token text,
  last_seen_at timestamptz not null default now(),
  revoked_at timestamptz,
  created_at timestamptz not null default now()
);
create index if not exists user_devices_user_seen_idx on public.user_devices(user_id, last_seen_at desc);

create table if not exists public.pairing_codes (
  id uuid primary key default gen_random_uuid(),
  owner_user_id uuid references auth.users(id) on delete cascade,
  device_code_hash text not null unique,
  user_code_hash text not null unique,
  device_name text not null,
  platform text not null,
  client_version text,
  capabilities jsonb not null default '[]'::jsonb,
  status text not null check (status in ('pending','confirmed','expired','cancelled')) default 'pending',
  expires_at timestamptz not null,
  confirmed_at timestamptz,
  confirmed_by_user_id uuid references auth.users(id),
  created_at timestamptz not null default now()
);
create index if not exists pairing_codes_status_exp_idx on public.pairing_codes(status, expires_at);

create table if not exists public.agent_sessions (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users(id) on delete cascade,
  device_id uuid not null references public.user_devices(id) on delete cascade,
  agent_token_hash text not null unique,
  token_prefix text not null,
  scopes text[] not null default array['agent:heartbeat','agent:mcp'],
  expires_at timestamptz,
  revoked_at timestamptz,
  last_used_at timestamptz,
  created_at timestamptz not null default now()
);
create index if not exists agent_sessions_user_idx on public.agent_sessions(user_id);

-- trigger: автосоздание profile
create or replace function public.handle_new_user()
returns trigger language plpgsql security definer set search_path = public as $$
begin
  insert into public.profiles (user_id, display_name)
  values (new.id, coalesce(new.raw_user_meta_data ->> 'display_name', ''))
  on conflict (user_id) do nothing;
  return new;
end; $$;

drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
after insert on auth.users
for each row execute function public.handle_new_user();
```

### 4.3 Представления / удобные выборки
- `v_my_agents`: join `user_devices` + `agent_sessions` для ответа API `/api/v1/agents` (только активные, не отозванные).

## 5. RLS (Row Level Security)

### Общие правила
- Включить RLS на всех пользовательских таблицах.
- Политики по умолчанию: deny all.
- Клиент (если когда-либо пишет напрямую в Supabase) видит/меняет только свои строки (`auth.uid() = user_id`).
- Серверные операции делать через запросы, выполняемые в контексте JWT пользователя (forward Authorization) + RLS, либо через RPC/SECURITY DEFINER функции для узких операций (confirm pairing, heartbeat) с явной проверкой владельца.

### Политики (рекомендуемый минимум)

```sql
alter table public.profiles enable row level security;
alter table public.user_devices enable row level security;
alter table public.pairing_codes enable row level security;
alter table public.agent_sessions enable row level security;
alter table public.user_settings enable row level security;

-- profiles
create policy "profiles_select_own" on public.profiles
  for select using (auth.uid() = user_id);
create policy "profiles_update_own" on public.profiles
  for update using (auth.uid() = user_id) with check (auth.uid() = user_id);

-- user_devices
create policy "devices_select_own" on public.user_devices
  for select using (auth.uid() = user_id);
create policy "devices_insert_own" on public.user_devices
  for insert with check (auth.uid() = user_id);
create policy "devices_update_own" on public.user_devices
  for update using (auth.uid() = user_id) with check (auth.uid() = user_id);
create policy "devices_delete_own" on public.user_devices
  for delete using (auth.uid() = user_id);

-- pairing_codes (видит владелец/подтвердивший; создание/confirm лучше через RPC)
create policy "pairing_select_own" on public.pairing_codes
  for select using (auth.uid() = owner_user_id or auth.uid() = confirmed_by_user_id);
-- insert/update/delete для обычного клиента не открывать (только RPC/server)

-- agent_sessions (обычно только select для владельца; мутации через RPC/server)
create policy "agent_sessions_select_own" on public.agent_sessions
  for select using (auth.uid() = user_id);

-- user_settings
create policy "settings_select_own" on public.user_settings for select using (auth.uid() = user_id);
create policy "settings_upsert_own" on public.user_settings for insert with check (auth.uid() = user_id);
create policy "settings_update_own" on public.user_settings for update using (auth.uid() = user_id) with check (auth.uid() = user_id);
```

### Важно про pairing/agents
- Подтверждение pairing и выдача agent token — **чувствительная операция**. Не давать прямой `insert/update` на `agent_sessions`/`pairing_codes` анонимному клиенту.
- Реализовать RPC (SECURITY DEFINER) функции:
  - `confirm_pairing_code(p_user_code text, p_device_name text, p_platform text)` — проверяет `auth.uid()`, находит pending код, создаёт `user_devices` + `agent_sessions` (hash токена), помечает код confirmed, возвращает *одноразово* raw agent token.
  - `revoke_agent_session(p_agent_session_id uuid)` — проверяет владельца.
  - `touch_agent_heartbeat(p_agent_token_hash text, ...)` — для серверного вызова (не от пользовательского JWT).

## 6. Токены и сессии

### 6.1 Типы токенов

| Токен | Кто выдаёт | Где хранится | TTL | Назначение |
|---|---|---|---|---|
| Supabase `access_token` (JWT) | Supabase GoTrue | Desktop: OS secure storage; Android: EncryptedSharedPreferences/Keystore-backed; Web: memory (по умолч.) | короткий (настройка Supabase, обычно 1h) | Авторизация пользовательских API-вызовов |
| Supabase `refresh_token` | Supabase GoTrue | Desktop: OS secure storage; Android: Encrypted storage; Web: только при явном выборе (иначе memory) | длинный/rotating | Обновление access token |
| `cp_agent_*` (agent session token) | CorePair server | Только на устройстве-агенте (desktop agent local secure store) | длинный (MVP) / TTL+rotation (этап 2) | Heartbeat/agent channel/MCP от имени устройства |
| Pairing `device_code` / `user_code` | CorePair server | device_code — у агента; user_code — показывает пользователь | 10 мин | Одноразовое связывание |

### 6.2 Правила
- Access token никогда не логировать; в логах только prefix.
- Refresh token rotation включить в Supabase (настройка Auth). Клиент обязан заменять refresh token при каждом refresh.
- `agent_sessions`: хранить только `agent_token_hash` (SHA-256/Argon2id не нужен, достаточно SHA-256 от случайного high-entropy токена) + prefix; raw токен показывать только один раз в ответе confirm/poll.
- CorePair server при `supabase` режиме:
  - принимает `Authorization: Bearer <supabase_access_token>` для user endpoints (`/me`, confirm pairing, list/revoke my agents, settings);
  - принимает `Authorization: Bearer <cp_agent_*>` только для agent endpoints (`/api/v1/agents/heartbeat`, будущий agent WS/MCP channel);
  - не смешивать эти пространства.

### 6.3 Валидация JWT на сервере
Этап 1 (быстро, совместимо с текущим кодом): оставить проверку через GoTrue `/auth/v1/user` (как сейчас) + кэш результата на короткое время (например 30-60с) в памяти.
Этап 2 (лучше): локальная проверка JWT по JWKS (`/auth/v1/.well-known/jwks.json`) с проверкой `iss/aud/exp/sub`; сетевой вызов к GoTrue только для logout/revocation-sensitive кейсов.

### 6.4 Потоки

**Регистрация/логин (desktop/mobile/android/web):**
1. Клиент вызывает CorePair `/api/v1/auth/register|login` (существующий контракт) или напрямую Supabase Auth (вариант B, позже).
2. Получает `access_token`, `refresh_token`, `expires_in`, `user`.
3. Сохраняет сессию в безопасном хранилище.
4. Для запросов к CorePair передаёт `Authorization: Bearer access_token`.

**Refresh:**
1. При 401 или за N минут до exp клиент вызывает `/api/v1/auth/refresh` с `refresh_token`.
2. Сервер проксирует в Supabase `grant_type=refresh_token`.
3. Клиент атомарно заменяет пару token/refresh_token.

**Logout:**
1. Клиент вызывает `/api/v1/auth/logout` (server best-effort прокси в Supabase).
2. Клиент локально стирает сессию независимо от ответа сети.

**Pairing (привязка агента к аккаунту):**
1. Агент (desktop) вызывает `POST /api/v1/pair/device-code` (без user JWT) → получает `device_code`, `user_code`.
2. Пользователь входит в аккаунт на mobile/web/android/desktop и вводит `user_code` в `POST /api/v1/pair/confirm` с user JWT.
3. Сервер проверяет JWT, создаёт `user_devices` + `agent_session`, возвращает agent access token (один раз).
4. Агент получает токен через `POST /api/v1/pair/poll` (device_code) и сохраняет локально.
5. Агент использует agent token для heartbeat/канала.

## 7. Изменения по компонентам

### 7.1 Server (`corepair-server/`)
1. **Auth context**
   - Добавить extractor/middleware: `AuthenticatedUser { user_id, email, access_token }`.
   - Для supabase-режима извлекать пользователя из JWT (через существующий `get_user`/кэш/JWKS).
2. **Привязать pairing к пользователю**
   - `POST /api/v1/pair/confirm` — требовать user auth (Bearer Supabase JWT).
   - В ответе/записи сохранять `owner/confirmed_by_user_id`.
   - `GET /api/v1/agents` — возвращать только агенты текущего пользователя (при наличии auth) или 401; для локального MVP можно оставить совместимость под флагом.
3. **Персистентность (этап supabase)**
   - Добавить слой репозитория (trait) с impl: `InMemoryStore` (текущий) и `SupabaseStore` (PostgREST/RPC или прямой Postgres клиент через `sqlx`/`postgrest`).
   - Для MVP проще: PostgREST через HTTP с user JWT (RLS) + RPC для sensitive операций.
4. **Agent tokens**
   - Хранить hash, prefix, expiry, revoked_at, last_used_at.
   - `DELETE /api/v1/agents/:id` — только владелец.
   - `POST /api/v1/agents/heartbeat` — только валидный неотозванный agent token.
5. **Новые endpoints (минимум)**
   - `GET /api/v1/me/profile` / `PATCH /api/v1/me/profile`
   - `GET /api/v1/me/devices` (опционально)
   - `POST /api/v1/auth/refresh` уже есть — доработать ошибки/rotation.
6. **Конфиг/секреты**
   - env: `SUPABASE_URL`, `SUPABASE_ANON_KEY`, (опц.) `SUPABASE_SERVICE_ROLE_KEY`, `COREPAIR_AUTH_MODE` (явный override), `COREPAIR_CORS_ORIGINS`.
   - В `/api/v1/auth/config` не возвращать секреты; `supabase_url` и `anon_key` публиковать можно только если выбран explicit публичный режим (лучше отдельный `/api/v1/public-config`).
7. **Наблюдаемость**
   - audit events для login/pair/confirm/revoke.

### 7.2 Desktop (`src/main.rs` / `crates/`)
1. Заменить локальный placeholder аккаунта на реальный auth state:
   - поля: server_url, email, display_name, user_id, access_token, refresh_token, expires_at, mode.
2. HTTP-клиент к CorePair (`/api/v1/auth/*`, `/api/v1/pair/*`).
3. Хранение токенов:
   - Windows: Credential Manager / DPAPI; Linux: libsecret/keyring. Не класть refresh token в обычный settings JSON.
   - В `settings.json` хранить только нефинансовые/несекретные поля (server_url, email, display_name).
4. UX:
   - состояния: signed out / loading / signed in / needs refresh / error.
   - кнопки: Sign in, Register, Refresh profile, Sign out, Copy device/pair code.
   - обработка "email confirmation required" (пустой access_token при register).
5. Pairing:
   - desktop как агент показывает user_code/device_code flow и poll-статус;
   - после подтверждения сохраняет agent token в secure storage.
6. Фон:
   - авто-refresh access token по таймеру/перед запросом;
   - silent sign-out только при невалидном refresh token.

### 7.3 Mobile web (`corepair-server/static/mobile.html`)
1. Персистентность сессии (минимум): `localStorage` для `token/refresh_token/expires_at/user/mode` с явной кнопкой "Запомнить сессию" (по умолчанию off) либо только memory.
2. Добавить refresh-flow:
   - при 401 вызывать `/api/v1/auth/refresh`, повторить запрос 1 раз.
3. Отображать профиль из `/me` после refresh/reload.
4. Pairing confirm отправлять с user JWT; показывать понятные ошибки (expired/invalid/already confirmed).
5. Не хранить refresh token в URL/query/localStorage без opt-in; предупредить о shared-device риске.

### 7.4 Android (`android/`)
1. Сеть:
   - добавить `refresh(serverUrl, refreshToken)` и interceptor/ретрай на 401 с одним refresh.
   - добавить модели/методы для `me/profile`, `revoke agent` при появлении на сервере.
2. Хранилище:
   - мигрировать с plain DataStore Preferences на `EncryptedSharedPreferences` (или DataStore + Tink) для token/refresh_token.
3. ViewModel/UI:
   - состояние `sessionExpired`, авто-restore сессии при старте (`me()` + refresh при необходимости).
   - кнопка "Обновить токен" (debug) и нормальный silent refresh.
   - обработка регистрации без access_token (email confirmation).
4. Pairing:
   - подтверждение кода от имени авторизованного пользователя (когда сервер потребует auth).
   - экран устройств/агентов: revoke/unpair.
5. UX безопасности:
   - маскировать токены, не показывать полный refresh token;
   - cleartext traffic оставить только для debug/local build (build variant).

## 8. Миграция и rollout (фазы)

### Фаза 0 — Подготовка (без breaking changes)
- Зафиксировать контракт auth API (уже близок).
- Добавить документированные env vars и `.env.example`.
- Решение: direct-to-Supabase vs proxy-through-CorePair. Рекомендация: **оставить proxy-through-CorePair** как единый контракт для всех клиентов.

### Фаза 1 — Supabase проект и схема
- Создать проект Supabase.
- Применить SQL миграцию (таблицы + trigger + RLS).
- Настроить Auth: Email provider, email confirmations (решение продукта), redirect URLs, refresh token rotation.

### Фаза 2 — Server: user-bound auth
- Добавить user auth middleware/extractor.
- Привязать `pair/confirm` и `agents` к `user_id`.
- Сохранить local mode без регрессий.

### Фаза 3 — Server: персистентность
- Реализовать SupabaseStore для devices/pairing/agent_sessions.
- Перевести in-memory на интерфейс хранилища.
- Добавить revoke/list-my-devices.

### Фаза 4 — Клиенты
- Desktop: реальный login/register/logout/refresh + secure storage.
- Mobile web: refresh + аккуратное хранение сессии.
- Android: refresh + encrypted storage + auto-restore.

### Фаза 5 — Hardening
- JWT JWKS validation, rate limit на auth/pairing, audit events, device revoke, token TTL/rotation для agent tokens.
- E2E smoke tests.

## 9. Безопасность и риски

- **Секреты:** `service_role` только server-side secret manager/env; никогда в клиенте/репозитории.
- **RLS:** включать сразу с таблицами; тестировать отрицательные кейсы (user B не видит данные user A).
- **Pairing brute force:** rate limit на confirm/poll, короткий TTL (10 мин), лимит попыток, одноразовый code.
- **Token leakage:** не логировать токены; маскировать в UI; HTTPS обязателен вне localhost.
- **CORS:** в проде ограничить `COREPAIR_CORS_ORIGINS` конкретными origin'ами.
- **Local mode:** явно маркировать как dev-only; не включать на публичном сервере.
- **Email confirmation:** учесть текущий кейс Supabase "signup без session" (уже частично обработан в server/mobile/android).
- **In-memory -> DB переход:** обеспечить миграционную совместимость (старые in-memory токены становятся невалидны после рестарта — задокументировать).

## 10. Тест-план (приёмка)

### Server (авто/интеграционные)
- register/login/me/logout/refresh happy path (supabase mode, mock или test project).
- 401 на истёкшем/битом токене.
- confirm pairing без auth -> 401.
- user A не видит agents/devices user B (RLS/фильтр по user_id).
- revoke agent инвалидирует heartbeat.
- pair code expiry/одноразовость.

### Desktop
- sign in/out, restart app, session restore (refresh token работает).
- pairing code flow end-to-end.

### Mobile web
- reload страницы: поведение соответствует выбранному режиму хранения.
- refresh после 401 прозрачен.

### Android
- process death/restart: сессия восстанавливается.
- refresh token rotation не ломает повторный refresh.
- logout очищает secure storage.

## 11. Решения, которые нужно принять до реализации

1. Клиенты идут только через CorePair proxy или часть запросов напрямую в Supabase?
2. Нужна ли обязательная email confirmation на старте?
3. Нужна ли синхронизация настроек (`user_settings`) в MVP аккаунтов или только auth+devices?
4. Где хранить agent token на desktop (Windows Credential Manager / file+DPAPI / keyring crate)?
5. Нужен ли multi-account на одном устройстве (скорее нет для MVP).

## 12. Рекомендуемый MVP-срез (минимум ценности)

Сделать в первую очередь:
- Supabase Auth (proxy уже есть) + стабильный refresh.
- `profiles` + trigger.
- Привязка `pairing_codes`/`user_devices`/`agent_sessions` к `user_id`.
- RLS на этих таблицах.
- Desktop реальный вход/выход + сохранение сессии.
- Android refresh + encrypted storage.
- Mobile web refresh + восстановление сессии.

Это даст "аккаунты Supabase" end-to-end без преждевременного усложнения (без cloud-sync файлов и без realtime).
