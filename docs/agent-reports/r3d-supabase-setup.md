# Настройка Supabase для CorePair (CoreIDE)

> Дата: 2026-12-24  
> Статус: инструкция для MVP/локального запуска (без секретов)  
> Область: `corepair-server` (auth), влияние на mobile web `/mobile` и Android companion

Этот документ объясняет, как подключить **Supabase Auth (GoTrue)** к CorePair, чтобы использовать реальные аккаунты (регистрация/вход) вместо локального in-memory режима.

---

## 1. Что именно делает Supabase в CorePair

CorePair поддерживает **два режима аутентификации** (выбирается автоматически при старте сервера):

| Режим | Когда включается | Как работает |
|---|---|---|
| `local` | `SUPABASE_URL` или `SUPABASE_ANON_KEY` не заданы (или пустые) | Локальная in-memory auth-заглушка. Удобно для разработки. Данные теряются при перезапуске. |
| `supabase` | Заданы **оба** значения: `SUPABASE_URL` и `SUPABASE_ANON_KEY` | CorePair проксирует auth-запросы в Supabase GoTrue (`/auth/v1/*`). Токены выдаёт Supabase. |

Что важно:
- Supabase здесь — **только слой аккаунтов (Auth)**. CoreIDE не становится облачной IDE.
- CorePair использует **только публичный `anon` (publishable) key**. `service_role` ключ **не нужен и не должен** использоваться в CorePair/mobile/desktop.
- Хранилище агентов/pairing-кодов в текущем MVP всё равно in-memory (Supabase это не заменяет).

Соответствующий код: `corepair-server/src/supabase.rs`, `corepair-server/src/state.rs`, `corepair-server/src/main.rs`.

---

## 2. Что понадобится

- Проект в [Supabase](https://supabase.com/) (бесплатного плана достаточно для dev/MVP).
- Установленный Rust toolchain (для запуска `corepair-server`).
- Доступ к настройкам проекта Supabase (Project URL и API key).

Секреты (пароли пользователей, реальные ключи/URL вашего приватного проекта) **не записывайте** в git, в отчёты и в скриншоты.

---

## 3. Настройка проекта в Supabase Dashboard

### Шаг 3.1. Создать проект
1. Войдите в Supabase Dashboard.
2. Создайте новый проект (Organization -> New project).
3. Дождитесь завершения инициализации проекта.

### Шаг 3.2. Взять Project URL и anon key
1. Откройте проект.
2. Перейдите в **Project Settings -> API**.
3. Скопируйте:
   - **Project URL** (вид: `https://<project-ref>.supabase.co`) — это значение для `SUPABASE_URL`.
   - **anon / publishable key** — это значение для `SUPABASE_ANON_KEY`.

> Используйте именно `anon` (публичный) ключ. **Не используйте `service_role`**.

### Шаг 3.3. Включить Email-провайдер
1. Перейдите в **Authentication -> Providers**.
2. Убедитесь, что провайдер **Email** включён.
3. Сохраните настройки.

### Шаг 3.4. Проверить настройку подтверждения email (важно)
В **Authentication -> Providers -> Email** (или в настройках Auth) есть опция подтверждения email (confirm email).

Как это влияет на CorePair:
- **Если подтверждение email выключено** (удобно для локальной разработки): `register` обычно сразу возвращает сессию (access/refresh token), можно сразу делать login-защищённые действия.
- **Если подтверждение email включено**: Supabase может создать пользователя, но **не вернуть access token** до подтверждения почты. CorePair в этом случае вернёт успешный ответ с пустым `token` (и данными пользователя) — это штатное поведение для MVP. После подтверждения email нужно выполнить `login`.

Рекомендация для первого локального запуска: временно отключить подтверждение email, чтобы быстро проверить связку; для реального окружения — включить.

### Шаг 3.5. (Опционально) URL/Redirect-настройки
Текущий CorePair использует прямой email/password flow через GoTrue (без OAuth redirect в приложении). Для базовой проверки мобильной страницы `/mobile` и API обычно достаточно шагов 3.1–3.4. Если позже будете подключать OAuth/redirect-флоу, настройте Redirect URLs в Supabase Auth отдельно.

---

## 4. Настройка CorePair (переменные окружения)

CorePair читает конфигурацию из **переменных окружения процесса** при старте. Файл `.env` автоматически не подхватывается (в коде нет dotenv-загрузчика), поэтому задайте переменные в shell/среде запуска.

### 4.1. Переменные

| Переменная | Обязательно для Supabase-режима | Назначение | Пример (плейсхолдер) |
|---|---:|---|---|
| `SUPABASE_URL` | Да | URL проекта Supabase | `https://YOUR_PROJECT_REF.supabase.co` |
| `SUPABASE_ANON_KEY` | Да | Публичный anon/publishable key | `YOUR_SUPABASE_ANON_KEY` |
| `COREPAIR_PORT` | Нет | Порт HTTP-сервера (по умолчанию `8787`) | `8787` |
| `RUST_LOG` | Нет | Уровень логов | `info` |
| `COREPAIR_CORS_ORIGINS` | Нет | CSV allowlist origins для CORS; если не задан — permissive `*` (MVP) | `http://localhost:3000,http://127.0.0.1:8787` |

Шаблон: `corepair-server/.env.example` (в репозитории только плейсхолдеры, без секретов).

### 4.2. Запуск (PowerShell, Windows)

```powershell
$env:SUPABASE_URL="https://YOUR_PROJECT_REF.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_SUPABASE_ANON_KEY"
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"

cd corepair-server
cargo run
```

### 4.3. Запуск (bash / Linux / macOS)

```bash
export SUPABASE_URL="https://YOUR_PROJECT_REF.supabase.co"
export SUPABASE_ANON_KEY="YOUR_SUPABASE_ANON_KEY"
export COREPAIR_PORT="8787"
export RUST_LOG="info"

cd corepair-server
cargo run
```

### 4.4. Запуск без Supabase (локальный режим)

Просто не задавайте `SUPABASE_URL`/`SUPABASE_ANON_KEY` (или оставьте пустыми):

```bash
cd corepair-server
cargo run
```

В логах/health будет видно `auth mode: local`.

---

## 5. Проверка, что Supabase реально подключён

После запуска сервера (по умолчанию `http://127.0.0.1:8787`):

### 5.1. Health / Info

```bash
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

Ожидаемо: `auth_mode`/режим показывает `supabase` (а не `local`).

### 5.2. Проверка auth-конфига (без секретов)

```bash
curl http://127.0.0.1:8787/api/v1/auth/config
```

Ожидаемо (пример структуры):
- `mode`: `"supabase"`
- `supabase_configured`: `true`
- `supabase_url`: ваш Project URL

Эндпоинт **не возвращает** anon/service ключи.

### 5.3. Проверка через Mobile Web

1. Откройте `http://127.0.0.1:8787/mobile` (или `http://<LAN_IP>:8787/mobile` с телефона в той же сети).
2. В блоке статуса/конфига убедитесь, что режим auth — `supabase`.
3. Выполните регистрацию/вход тестовым аккаунтом.
4. Нажмите действие «Me/Profile» (или аналог в UI) — должен вернуться текущий пользователь.

### 5.4. Проверка через API (curl)

Регистрация:

```bash
curl -X POST http://127.0.0.1:8787/api/v1/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","password":"STRONG_PASSWORD_HERE","display_name":"Test User"}'
```

Вход:

```bash
curl -X POST http://127.0.0.1:8787/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","password":"STRONG_PASSWORD_HERE"}'
```

Проверка текущего пользователя (подставьте access token из ответа login):

```bash
curl http://127.0.0.1:8787/api/v1/auth/me \
  -H "Authorization: Bearer <ACCESS_TOKEN>"
```

> Не подставляйте реальные токены/пароли в файлы репозитория.

---

## 6. Влияние на Android companion и desktop

- **Android companion** (`android/`) подключается к CorePair server по URL и использует его auth API. Отдельной настройки Supabase в Android нет — достаточно поднять CorePair в режиме `supabase`.
- **Mobile web** (`/mobile`) обслуживается самим CorePair и ходит в тот же API.
- **Desktop (CoreIDE)** сейчас работает локально; сетевой auth/pairing-контур через CorePair — отдельная интеграция. Настройка Supabase на сервере не ломает локальную работу desktop.

---

## 7. Безопасность (обязательно)

- **Никогда не коммитьте** `SUPABASE_ANON_KEY`, токены, пароли, `.env` с реальными значениями.
- Используйте только **`anon`** key. **`service_role`** в клиентские приложения и CorePair не класть.
- Для локальной сети этого достаточно для MVP, но для доступа из интернета нужен продуманный контур: HTTPS/TLS, ограничения CORS (`COREPAIR_CORS_ORIGINS`), rate limiting, аудит, персистентное хранилище.
- Local-режим (`local`) — это dev-заглушка (in-memory, без полноценной парольной безопасности), не production-auth.
- Не логируйте токены и не вставляйте их в issue/чат/TEAM_NOTES.

---

## 8. Troubleshooting

### Сервер запускается, но режим остался `local`
- Проверьте, что заданы **оба** параметра: `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- Убедитесь, что переменные заданы в **том же терминале/сессии**, где запускается `cargo run`.
- Проверьте, что значения не пустые и без лишних кавычек/пробелов (код делает `trim()` и удаляет завершающий `/` у URL).

### `invalid_credentials` / ошибка логина
- Проверьте email/пароль.
- Если включено подтверждение email — подтвердите почту, затем выполните login.
- Проверьте, что Email provider включён в Supabase.

### Регистрация прошла, но токен пустой
- Вероятно включено подтверждение email (Supabase не выдал session access token). Подтвердите email и выполните `POST /api/v1/auth/login`.

### `401` на `/api/v1/auth/me`
- Нет заголовка `Authorization: Bearer <token>` или токен истёк/невалиден.
- Для Supabase-режима можно обновить токен через `POST /api/v1/auth/refresh` (если есть `refresh_token`).

### Ошибки сети/таймаута при auth
- Проверьте доступность `SUPABASE_URL` из окружения, где запущен CorePair.
- Проверьте корректность Project URL.
- Посмотрите логи сервера (`RUST_LOG=debug` для более подробной диагностики; не публикуйте чувствительные данные из логов).

### Mobile web с телефона не может подключиться
- Используйте LAN IP ПК, а не `127.0.0.1`.
- Проверьте, что порт `COREPAIR_PORT` открыт в firewall.
- Если открываете UI с другого origin и упираетесь в CORS, задайте `COREPAIR_CORS_ORIGINS` (CSV) или откройте `/mobile` напрямую с того же CorePair origin.

### Данные пропали после перезапуска
- Это ожидаемо для текущего MVP: пользователи/сессии/агенты/pairing-коды в CorePair хранятся in-memory. Supabase сохраняет аккаунты Supabase Auth, но не состояние CorePair.

---

## 9. Быстрый чеклист

- [ ] Создан проект Supabase.
- [ ] Скопированы `Project URL` и `anon` key (без `service_role`).
- [ ] Включён Email provider.
- [ ] Понятно, включено ли подтверждение email.
- [ ] В окружении запуска CorePair заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- [ ] `GET /api/v1/auth/config` показывает `mode = supabase`.
- [ ] Регистрация/логин проходят через `/mobile` или curl.
- [ ] Секреты не добавлены в git.

---

## Ссылки по репозиторию

- `corepair-server/.env.example` — шаблон env (плейсхолдеры).
- `corepair-server/README.md` — запуск и API.
- `corepair-server/src/supabase.rs` — фактическая интеграция с Supabase GoTrue.
- `corepair-server/src/routes/auth.rs` — auth endpoints и поведение при подтверждении email.
- `docs/COREPAIR.md` — обзор CorePair.
- `README.md` — быстрый старт проекта.
