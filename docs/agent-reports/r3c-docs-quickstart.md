# CoreIDE / CorePair / Android — Quickstart

**Дата:** 2026-12-24  
**Статус:** практический quickstart по текущему состоянию репозитория (без догадок о ещё не реализованных production-функциях)  
**Цель:** за 10–15 минут локально поднять CorePair, открыть Mobile Web, запустить CoreIDE desktop и подключить Android companion.

---

## 1. Что вы запускаете

| Компонент | Что делает | Где в репозитории | Статус |
|---|---|---|---|
| **CoreIDE (desktop)** | Локальная IDE на Rust (`eframe/egui`): редактор, файлы, базовый IDE-UX | корень репозитория (`src/`, `Cargo.toml`) | Активный прототип |
| **CorePair Server** | HTTP API для auth/pairing/agents/MCP + WebSocket + Mobile Web | `corepair-server/` | Рабочий MVP (in-memory) |
| **Mobile Web** | Лёгкая веб-панель для проверки сервера, входа, pairing, агентов, MCP | отдаётся CorePair по `/mobile` | Работает в составе сервера |
| **Android Companion** | Нативное приложение (Kotlin + Jetpack Compose) для тех же базовых сценариев | `android/` | MVP/skeleton |

**Важно о текущих ограничениях (чтобы не ждать «магии»):**
- CorePair хранит состояние **в памяти**: пользователи/сессии/агенты/pairing-коды пропадают после перезапуска сервера.
- Режим auth `local` — **dev-заглушка** (для локальной проверки), не production.
- Режим auth `supabase` включается только если заданы `SUPABASE_URL` и `SUPABASE_ANON_KEY`.
- Android companion — companion-панель, а не полноценный удалённый рабочий стол IDE.

---

## 2. Предварительные требования

### Для Desktop + CorePair (минимум)
- Windows / Linux
- Rust toolchain (stable), `cargo` в `PATH`
- Свободный порт `8787` (или другой через `COREPAIR_PORT`)

Проверка:

```powershell
rustc --version
cargo --version
```

### Для Android companion (дополнительно)
- Android Studio (рекомендуется) + Android SDK Platform 34
- JDK 17
- Эмулятор Android или физическое устройство в одной сети с ПК

### Для Supabase-режима (опционально)
- Проект Supabase
- `Project URL` и `anon public key` (только `anon`, **не** `service_role`)

---

## 3. Быстрый старт (локально, без Supabase) — рекомендуемый первый запуск

Этот сценарий поднимает сервер в режиме `local` и проверяет связку end-to-end.

### Шаг 1. Запустите CorePair Server

В терминале №1:

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\corepair-server
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```

Ожидаемо: сервер слушает `0.0.0.0:8787`.

> Linux/macOS (bash): `export COREPAIR_PORT=8787 RUST_LOG=info && cargo run`

### Шаг 2. Проверьте, что сервер жив

В терминале №2:

```powershell
curl http://127.0.0.1:8787/health
curl http://127.0.0.1:8787/info
```

Что должно быть:
- `/health` возвращает JSON со статусом/uptime/auth mode.
- `/info` показывает endpoints, режим auth и runtime-статистику.

Быстрые ссылки:
- Health: `http://127.0.0.1:8787/health`
- Version: `http://127.0.0.1:8787/version`
- Info: `http://127.0.0.1:8787/info`
- Mobile Web: `http://127.0.0.1:8787/mobile`
- MCP: `POST http://127.0.0.1:8787/mcp`
- WS: `ws://127.0.0.1:8787/ws`

### Шаг 3. Откройте Mobile Web

Откройте в браузере на ПК:

```text
http://127.0.0.1:8787/mobile
```

С телефона в той же Wi‑Fi/LAN сети (если CorePair запущен на ПК):

```text
http://<IP_ВАШЕГО_ПК>:8787/mobile
```

Что проверить в `/mobile`:
1. Нажмите проверку соединения (health/version).
2. Посмотрите auth-конфигурацию (должен быть `local`, если Supabase не задан).
3. Зарегистрируйте тестового пользователя или войдите.
4. Создайте pairing code.
5. Подтвердите pairing (в текущем MVP-потоке подтверждение доступно через API/UI-поток сервера).
6. Откройте список агентов.
7. Выполните MCP `tools/list` / `tools/call`.

### Шаг 4. Запустите CoreIDE Desktop

В терминале №3 (из корня репозитория):

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE
cargo run
```

Release-сборка (опционально):

```powershell
cargo build --release
```

Ожидаемо: откроется нативное окно CoreIDE (редактор/файлы/настройки/тема).

> Если после крупных параллельных изменений сборка ведёт себя странно, сначала проверьте `docs/TEAM_NOTES.md` (там фиксируются ручные вмешательства и нестабильные места).

### Шаг 5. Минимальный сквозной сценарий (CorePair + Mobile)

Цель: убедиться, что связка «сервер ↔ клиент ↔ pairing/agents/MCP» реально работает.

1. **Сервер запущен** (`/health` отвечает).
2. **В `/mobile` создан pairing code** (`POST /api/v1/pair/device-code` под капотом).
3. **Код подтверждён** (`POST /api/v1/pair/confirm`).
4. **Статус pairing опрошен** (`POST /api/v1/pair/poll` по `device_code`).
5. **Агент появился в списке** (`GET /api/v1/agents`).
6. **MCP отвечает** (`POST /mcp`, `tools/list`).

Пример MCP-запроса (PowerShell / curl):

```powershell
curl -X POST http://127.0.0.1:8787/mcp `
  -H "Content-Type: application/json" `
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

Пример создания pairing code через MCP:

```powershell
curl -X POST http://127.0.0.1:8787/mcp `
  -H "Content-Type: application/json" `
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"create_pair_code","arguments":{"device_name":"My Phone","platform":"android"}}}'
```

---

## 4. Android Companion — quickstart

### Шаг 1. Поднимите CorePair на ПК

Сначала выполните раздел 3, шаг 1 (сервер должен быть запущен).

### Шаг 2. Откройте проект в Android Studio

1. Откройте папку `android/` (именно её, не корень репозитория) в Android Studio.
2. Дождитесь Gradle Sync.
3. Запустите конфигурацию `app` на эмуляторе или устройстве.

### Шаг 3. Укажите адрес CorePair Server

В приложении на экране подключения укажите URL:

- **Android Emulator (тот же ПК):** `http://10.0.2.2:8787`
- **Физический телефон (тот же LAN):** `http://<IP_ВАШЕГО_ПК>:8787`

Проверьте:
- `/health` (кнопка проверки соединения)
- auth mode (`/api/v1/auth/config`)

### Шаг 4. Пройдите базовый сценарий в приложении

1. Register/Login (local или supabase — зависит от сервера).
2. Откройте профиль (`me`) и убедитесь, что сессия активна.
3. Создайте pairing code.
4. Дождитесь статуса (polling) / обновите список агентов.
5. Проверьте экран статуса/диагностики при необходимости.

### Сборка debug APK (CLI)

В репозитории есть `gradle/wrapper/gradle-wrapper.properties`, но **скрипты Gradle Wrapper (`gradlew`, `gradlew.bat`) могут отсутствовать**. Поэтому используйте один из вариантов:

**Вариант A (если Gradle установлен в системе):**

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\android
gradle assembleDebug
```

**Вариант B (предпочтительно, если wrapper-скрипты добавлены):**

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\android
.\gradlew.bat assembleDebug
```

APK будет в:

```text
android/app/build/outputs/apk/debug/
```

---

## 5. Включить Supabase-режим (опционально)

Используйте этот режим, когда нужен реальный auth вместо локальной заглушки.

### Шаг 1. Подготовьте Supabase

1. Создайте проект в Supabase.
2. Скопируйте **Project URL** и **anon public key** (Project Settings → API).
3. В Authentication → Providers включите Email provider.
4. Для быстрого локального теста можно временно упростить подтверждение email (или настроить почту корректно).

### Шаг 2. Запустите CorePair с env vars

PowerShell:

```powershell
cd D:\Users\wcnu8\Desktop\CoreIDE\corepair-server
$env:SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
$env:SUPABASE_ANON_KEY="YOUR_ANON_KEY"
$env:COREPAIR_PORT="8787"
$env:RUST_LOG="info"
cargo run
```

Bash:

```bash
cd corepair-server
export SUPABASE_URL="https://YOUR_PROJECT.supabase.co"
export SUPABASE_ANON_KEY="YOUR_ANON_KEY"
export COREPAIR_PORT="8787"
export RUST_LOG="info"
cargo run
```

### Шаг 3. Проверьте режим

- Откройте `http://127.0.0.1:8787/api/v1/auth/config` — режим должен быть `supabase`.
- Откройте `/mobile` и выполните register/login.

**Правила безопасности:**
- Используйте только `anon` key в клиентах/сервере.
- Никогда не вставляйте `service_role` key в Android/Mobile/Desktop/CorePair.
- Не логируйте пароли и токены.

---

## 6. Чеклист «всё работает»

### CorePair
- [ ] `cargo run` в `corepair-server/` стартует без ошибок.
- [ ] `GET /health` отвечает.
- [ ] `GET /info` показывает ожидаемый auth mode.
- [ ] `GET /mobile` открывается в браузере.

### Mobile Web
- [ ] Видна конфигурация сервера и auth.
- [ ] Работает register/login (в выбранном режиме).
- [ ] Создаётся pairing code.
- [ ] Список агентов загружается.
- [ ] MCP `tools/list` возвращает инструменты.

### CoreIDE Desktop
- [ ] `cargo run` в корне репозитория запускает окно приложения.
- [ ] Открывается файл/папка, работает базовое редактирование и сохранение.

### Android
- [ ] Приложение подключается к серверу по правильному URL (`10.0.2.2` для эмулятора).
- [ ] Экран Connect показывает health/auth config.
- [ ] Login/Register/Profile/Logout работают.
- [ ] Pairing code создаётся, агенты отображаются.

---

## 7. Частые проблемы и быстрые решения

| Симптом | Вероятная причина | Что сделать |
|---|---|---|
| `cargo`/`rustc` не найден | Rust toolchain не установлен или не в `PATH` | Установить Rust через rustup, перезапустить терминал |
| `/mobile` не открывается | Сервер не запущен / неверный порт | Проверить, что `corepair-server` запущен и порт совпадает с `COREPAIR_PORT` |
| Телефон не видит сервер по LAN IP | Разные сети / firewall / неверный IP | Проверить, что ПК и телефон в одной сети; открыть порт 8787 в firewall; использовать IP ПК, не `127.0.0.1` |
| Android emulator не подключается к `127.0.0.1` | В эмуляторе `127.0.0.1` указывает на сам эмулятор | Использовать `http://10.0.2.2:8787` |
| Auth режим не переключился на Supabase | Не заданы обе env vars | Задать и `SUPABASE_URL`, и `SUPABASE_ANON_KEY` до запуска сервера |
| Пользователи/агенты «пропали» после перезапуска | In-memory storage (MVP) | Это ожидаемо сейчас; для persistence нужен следующий этап развития CorePair |
| Android сборка через wrapper не запускается | В репо нет `gradlew(.bat)`, только wrapper properties | Использовать системный `gradle assembleDebug` или добавить wrapper scripts |
| Странное поведение после параллельных правок | Активная разработка в одной рабочей копии | Свериться с `docs/TEAM_NOTES.md`, пересобрать, проверить последние изменения |

---

## 8. Что читать дальше (точечные ссылки)

- `README.md` — обзор продукта и быстрые команды
- `docs/COREPAIR.md` — фактический статус CorePair API/архитектуры/безопасности
- `corepair-server/README.md` — запуск и API сервера (короткая версия)
- `android/README.md` — детали Android companion
- `docs/ARCHITECTURE.md` — техническая архитектура
- `docs/PRODUCT_SPEC.md` — продуктовые границы и MVP
- `docs/TEAM_NOTES.md` — оперативные заметки о текущем состоянии репозитория

---

## TEAM_NOTES (локальная заметка к этому отчёту)

- Этот quickstart составлен по фактическим файлам репозитория (`README.md`, `docs/COREPAIR.md`, `corepair-server/README.md`, `android/README.md`, манифесты Cargo/Gradle) на 2026-12-24.
- Подтверждено по структуре `android/`: есть `gradle/wrapper/gradle-wrapper.properties`, но отсутствуют `gradlew`/`gradlew.bat`; в quickstart добавлен обходной путь через системный `gradle`.
- В среде есть `.git/`, но задача была выполнена в режиме документации (без изменений кода, без git-команд).
- Отдельная запись также добавлена в `docs/TEAM_NOTES.md` для видимости другим агентам.
