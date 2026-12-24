# R3D — Локальное хранение настроек, сессий и кэшей

Дата: 2026-12-24  
Статус: report-only (код не менялся)  
Контекст: CoreIDE desktop (`src/main.rs`), CorePair server (`corepair-server/`), mobile web (`corepair-server/static/mobile.html`), Android companion (`android/`).

## 1. Цель

Определить единые правила, **где** и **как** CoreIDE и связанные компоненты хранят локальные данные, чтобы:
- не терять настройки между запусками;
- безопасно восстанавливать сессию после падения;
- не раздувать диск кэшами;
- не хранить секреты в небезопасных местах;
- оставить понятный путь к миграциям и очистке.

## 2. Текущее состояние (по коду/докам)

- Desktop уже сохраняет настройки в JSON:
  - Windows: `%APPDATA%\CoreIDE\settings.json` (через `APPDATA`)
  - Linux/Unix: `~/.coreide/settings.json` (через `HOME`)
  - fallback: `coreide_settings.json` в текущей директории
  - источник: `settings_path()` / `load_settings()` / `save_settings()` в `src/main.rs`.
- CorePair server хранит пользователей/устройства/pairing/agents **in-memory** (перезапуск = потеря состояния) — это MVP-ограничение, а не целевое хранилище.
- Android companion использует `SessionStore` (DataStore) для локального хранения сессии (по `docs/ARCHITECTURE.md`).
- Git в рабочем каталоге отсутствует; отчёт не меняет код.

## 3. Принципы (обязательные)

1. **Разделять по назначению**: config ≠ state/session ≠ cache ≠ logs ≠ secrets.
2. **Local-first, но предсказуемо**: пользователь должен понимать, где лежат данные и как их удалить.
3. **Атомарная запись**: никаких «полузаписанных» JSON после крэша.
4. **Версионирование схемы**: у каждого персистентного файла есть `schema_version`.
5. **Без секретов в обычных настройках**: токены/пароли не класть в `settings.json`.
6. **Ограничение размера**: кэши и логи имеют лимит и понятную политику очистки.
7. **Приватность по умолчанию**: не сохранять содержимое файлов пользователя в телеметрию/кэши без необходимости.

## 4. Рекомендуемые пути по платформам

Использовать системные директории (через `directories`/`dirs`-семейство crate в Rust; эквиваленты в Kotlin/Android). Не хардкодить вручную больше, чем нужно.

### 4.1 Desktop (CoreIDE)

| Тип данных | Windows | Linux | macOS (на будущее) |
|---|---|---|---|
| Настройки (config) | `%APPDATA%\CoreIDE\config\settings.json` | `$XDG_CONFIG_HOME/coreide/settings.json` или `~/.config/coreide/settings.json` | `~/Library/Application Support/CoreIDE/config/settings.json` |
| Состояние/сессия (state) | `%LOCALAPPDATA%\CoreIDE\state\` | `$XDG_STATE_HOME/coreide/` или `~/.local/state/coreide/` | `~/Library/Application Support/CoreIDE/state/` |
| Кэш (cache) | `%LOCALAPPDATA%\CoreIDE\cache\` | `$XDG_CACHE_HOME/coreide/` или `~/.cache/coreide/` | `~/Library/Caches/CoreIDE/` |
| Логи (logs) | `%LOCALAPPDATA%\CoreIDE\logs\` | `$XDG_STATE_HOME/coreide/logs/` или `~/.local/state/coreide/logs/` | `~/Library/Logs/CoreIDE/` |
| Данные/воркспейсы-метаданные (data) | `%LOCALAPPDATA%\CoreIDE\data\` | `$XDG_DATA_HOME/coreide/` или `~/.local/share/coreide/` | `~/Library/Application Support/CoreIDE/data/` |

> Примечание о совместимости: текущий Windows-путь `%APPDATA%\CoreIDE\settings.json` уже используется. Миграция должна **читать старый путь как fallback** и при успешном сохранении писать в новый канонический путь (без ломающего переезда в одном релизе).

### 4.2 CorePair server

| Режим | Где хранить | Что хранить |
|---|---|---|
| Dev/local MVP | `%LOCALAPPDATA%\CorePair\` / `~/.local/share/corepair/` (или явно заданный `COREPAIR_DATA_DIR`) | `auth.json` (local users stub), `agents.json`, `pairing.json` (только если нужно переживать рестарт) |
| Production | Внешняя БД (Postgres/Supabase) + секреты в env/secret manager | users/devices/agents/pairing codes/audit; локально только временные файлы/логи |
| Токены/ключи | Env/secret manager/OS credential store | `SUPABASE_SERVICE_ROLE_KEY` и аналоги **никогда** не в JSON-конфиге в репо |

### 4.3 Android companion

- **Session/auth state**: DataStore (Preferences/Proto) в app-private storage (`SessionStore`) — как сейчас по архитектуре.
- **Кэш API-ответов**: только in-memory или небольшой disk cache в `context.cacheDir` с TTL; не кэшировать секреты.
- **Секреты (токены)**: Android Keystore / EncryptedSharedPreferences / Jetpack Security (по уровню поддержки); не в обычном DataStore в открытом виде для production.
- **Логи**: logcat по умолчанию; файл-логи только debug-сборки с ротацией.

### 4.4 Mobile web (`/mobile`)

- Минимум локального хранения: `localStorage` только для non-secret предпочтений (например, адрес сервера, последний выбранный режим UI).
- **Не хранить долгоживущие токены** без явной угрозомодели; предпочтительно session-only память. Если хранение нужно — короткий TTL, явная кнопка «Выйти/Очистить».
- Кэш — стандартный HTTP/cache браузера; не городить свой сложный кэш.

## 5. Что именно хранить (состав данных)

### 5.1 Настройки (`settings.json`, config)

Только пользовательские предпочтения, безопасные для экспорта:
- `schema_version` (число)
- UI: тема, seed color, размер шрифта, плотность, язык
- editor: табы/пробелы, wrap, autosave (да/нет), форматирование
- поведение: последние флаги панелей (не пути с секретами)
- network (non-secret): `corepair_server_url` (без токенов)

Не хранить: access/refresh tokens, пароли, service_role ключи, содержимое открытых файлов.

### 5.2 Сессия/состояние (`state/session.json`)

Для восстановления UX, отдельно от настроек:
- `schema_version`
- последнее рабочее пространство/папка (путь) — опционально, с уважением к приватности
- открытые вкладки: пути + позиция курсора/скролла
- активная вкладка, layout панелей
- недавние файлы/проекты (ограниченный список, напр. 20)
- последняя успешная версия приложения (для миграций)

Для CorePair (если когда-то появится persistence в dev): состояние pairing/agents с TTL, без секретов в открытом виде.

### 5.3 Кэши (`cache/`)

Кэши должны быть полностью восстанавливаемыми:
- подсветка/индексы/парсинг-артефакты (если появятся)
- thumbnails/preview (если появятся)
- сетевые ответы (только публичные/нечувствительные), с TTL

Правила:
- отдельная подпапка по компоненту: `cache/editor/`, `cache/search/`, `cache/net/`
- лимит размера (мягкий): напр. 200–500 MB для desktop; при превышении — LRU/TTL очистка
- команда/кнопка «Очистить кэш» удаляет только `cache/`, не `config/` и не `state/`

### 5.4 Логи (`logs/`)

- ротация по размеру/дням (напр. 5 файлов по 5 MB)
- без дампа содержимого пользовательских файлов и без токенов
- уровень по умолчанию `info`, подробный `debug` — только по явному включению

### 5.5 Секреты

- Desktop: OS credential store (Windows Credential Manager / libsecret / Keychain) для токенов аккаунта/CorePair; в `settings.json` — только флаг «вошёл/провайдер».
- Server: только env/secret manager; в репозитории — `.env.example`, но не реальный `.env` с секретами.
- Android: Keystore/Encrypted storage.

## 6. Формат и надёжность записи

1. **JSON UTF-8**, pretty-print для человекочитаемых config/state.
2. **Атомарная запись**: писать во временный файл (`settings.json.tmp`) → `fsync` → rename поверх целевого.
3. **Бэкап последнего рабочего файла**: перед replace сохранять `settings.json.bak` (1 штука).
4. **Устойчивое чтение**: при битом JSON — попытаться `.bak`, иначе загрузить дефолты + показать предупреждение, не падать.
5. **Версия схемы**:
   ```json
   { "schema_version": 1, "ui": { "dark_mode": true }, "editor": { "font_size": 14.0 } }
   ```
6. **Миграции**: линейные миграции `vN -> vN+1` при загрузке; неизвестная будущая версия — открыть read-only/дефолты, не затирать файл.

## 7. Политика очистки и жизненный цикл

- **Настройки**: удаляются только вручную пользователем («Сброс настроек») или деинсталлятором (опционально).
- **Сессия**: можно сбросить отдельно («Забыть последнюю сессию»).
- **Кэш**: безопасно удалять целиком в любой момент; авто-очистка по TTL/размеру.
- **Логи**: авто-ротация; кнопка «Открыть папку логов» / «Очистить логи».
- **Crash/recovery**: для несохранённых буферов (если появятся) — отдельный `state/recovery/` с авто-удалением после успешного восстановления/отказа.

## 8. Безопасность и приватность

- Не писать токены в логи и crash-репорты.
- Не хранить содержимое файлов проекта в глобальном кэше вне workspace-контекста без явной цели.
- Для путей в recent/session учитывать, что путь может раскрывать имя пользователя/проекта; дать настройку «Не сохранять историю».
- Права на файлы (Unix): `0700` на директории, `0600` на файлы с чувствительными данными.
- В CorePair не логировать `Authorization`, токены, секреты Supabase.

## 9. Рекомендации по внедрению (без изменения кода сейчас)

### Desktop (P1)
- Ввести единый модуль путей (`config_dir/state_dir/cache_dir/log_dir`) и централизовать `settings_path()`.
- Мигрировать со старого `%APPDATA%\CoreIDE\settings.json` на канонический config path (read-old/write-new).
- Добавить `schema_version`, atomic write + `.bak`.
- Вынести session state в `state/session.json` (отдельно от настроек).

### CorePair (P1/P2)
- Для dev: опциональный file-backed persistence за флагом (`COREPAIR_DATA_DIR`), по умолчанию in-memory.
- Для production: БД как источник истины; локальные файлы — только логи.
- Явно документировать, что in-memory = данные теряются при рестарте.

### Android (P1)
- Оставить session в DataStore; токены — в защищённое хранилище.
- Добавить явный «Logout/Clear local data».

### Mobile web (P1)
- Хранить только URL сервера/UI prefs; токен — по возможности в памяти; кнопка очистки.

## 10. Мини-чеклист для PR, который будет внедрять хранение

- [ ] Пути через системные директории, без хардкода `~/.coreide` как единственного варианта.
- [ ] `schema_version` + миграция.
- [ ] Atomic write + backup + tolerant read.
- [ ] Разделение config/state/cache/logs.
- [ ] Секреты не попадают в JSON/логи.
- [ ] Есть «Clear cache / Reset settings / Forget session».
- [ ] Док обновлён (`PRODUCT_SPEC.md` / `ARCHITECTURE.md` при внедрении). 

## Evidence / источники

- `src/main.rs`: `settings_path()`, `load_settings()`, `save_settings()` — текущее сохранение настроек.
- `docs/PRODUCT_SPEC.md`: упоминание `settings.json` в config dir и MVP-ограничений.
- `docs/ARCHITECTURE.md`: CorePair in-memory, Android `SessionStore` (DataStore).
- `docs/agent-reports/security.md`: рекомендации по секретам/CORS/auth (релевантно для хранения токенов).
