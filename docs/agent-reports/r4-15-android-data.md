# R4-15 — Android data-слой (CorePair)

## Зона
- `android/app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`
- `android/app/src/main/java/com/coreide/corepair/data/Models.kt`
- `android/app/src/main/java/com/coreide/corepair/data/SessionStore.kt`

UI-файлы (`ui/AppViewModel.kt`, `ui/Screens.kt`) не менялись.

## Что сделано

### 1) Типизированные ошибки + понятные русские сообщения (без Exception-спагетти)
- В `Models.kt` добавлены:
  - `enum class ApiErrorKind` (`NETWORK`, `TIMEOUT`, `UNAUTHORIZED`, `FORBIDDEN`, `NOT_FOUND`, `VALIDATION`, `CONFLICT`, `RATE_LIMIT`, `SERVER`, `PROTOCOL`, `UNKNOWN`);
  - `class CorePairApiException(kind, userMessage, httpCode?, cause)` — типизированная ошибка, безопасная для показа в UI.
- `CorePairApi` теперь маппит ошибки в одном месте:
  - сетевые/DNS/соединение/таймаут → `CorePairApiException` с русским сообщением;
  - HTTP 4xx/5xx → `CorePairApiException` с русским префиксом + безопасным коротким detail от сервера (если есть);
  - ошибки парсинга/пустого ответа → `PROTOCOL` с понятным русским сообщением.
- `CorePairApi.friendlyMessage(Throwable)` сохранён (публичная сигнатура) и возвращает русские сообщения; для `CorePairApiException` отдаёт `userMessage`.
- Для совместимости с текущей логикой `AppViewModel` (проверка `message.contains("expired")` при poll) при ответах, содержащих `expired`, маркер `expired` сохраняется в тексте.

### 2) Retry где уместно (одна повторная попытка)
- В `CorePairApi` добавлен единый `executeWithRetry(..., allowRetry)`.
- Одна повторная попытка (с короткой паузой ~350ms) только для временных сетевых ошибок (`timeout/connect/IO`) и только для безопасных/идемпотентных операций:
  - retry: `getHealth`, `getConfig`, `me`, `listAgents`, `pollPairStatus`, `logout`;
  - без retry (чтобы не дублировать действие): `register`, `login`, `createPairCode`.
- HTTP/протокольные ошибки не ретраятся.

### 3) Безопасное хранение сессии (SessionStore)
- DataStore остаётся app-private (`preferencesDataStore` в приватном хранилище приложения).
- Токены/коды не логируются (в коде нет Log.* и нет вывода секретов).
- `saveSession`:
  - сохраняет `token`/`refresh_token` после `trim()`;
  - пустой `refresh_token` удаляется из хранилища (не хранится пустой секрет).
- `clearSession()` очищает auth-данные (token/refresh/email/name/user_id/mode), но не трогает коды pairing (они не являются auth-сессией; поведение не ломает текущий UX).
- Чтение DataStore обёрнуто в безопасный fallback (`IOException -> emptyPreferences()`), чтобы повреждённое/недоступное хранилище не приводило к падению.

### 4) Serde-модели без падений на неожиданных полях
- Все поля моделей имеют значения по умолчанию (включая вложенный `user` и списки), что безопасно для отсутствующих полей при использовании Moshi Kotlin reflection adapter.
- Парсинг JSON в API выполняется через `adapter.lenient().fromJson(...)`.
- При пустом/неразбираемом ответе возвращается контролируемая `CorePairApiException(PROTOCOL, ...)` вместо крэша; для `listAgents` есть безопасный fallback `AgentsResponse()`.

### 5) Таймауты OkHttp
- Явно настроены:
  - `connectTimeout = 10s`
  - `readTimeout = 15s`
  - `writeTimeout = 15s`
  - `callTimeout = 20s`
- Включён `retryOnConnectionFailure(true)` (на уровне OkHttp) + контролируемый 1 retry в API-слое для безопасных операций.

## Совместимость публичных сигнатур (проверено по grep)
Сохранены сигнатуры, используемые `AppViewModel.kt` / `Screens.kt`:
- `CorePairApi()` и все методы: `getHealth/getConfig/register/login/me/logout/listAgents/createPairCode/pollPairStatus` с теми же параметрами и типами `Result<...>`.
- `CorePairApi.Companion.friendlyMessage(t: Throwable): String`.
- `SessionStore(context)` и свойства/методы: `serverUrl/token/email/displayName/mode/lastDeviceCode/lastUserCode`, `saveServerUrl/saveSession/savePairCode/clearPairCode/clearSession`.

## Проверка
- Автоматическая сборка Gradle в этом окружении не запускалась (не входило в задачу / не подтверждено наличие окружения для сборки).
- Ручная проверка выполнена:
  - синтаксический sanity-check скобок/скобочных пар по всем 3 файлам (баланс совпадает);
  - проверка использования публичных API через `Select-String` по Android-коду (AppViewModel/Screens опираются на те же сигнатуры);
  - проверка отсутствия логирования секретов (в data-слое нет `Log.*`/print секретов).

## Ограничения / примечания
- Токены по-прежнему хранятся в app-private DataStore Preferences (без шифрования на уровне поля), так как проект не подключает Encrypted storage-зависимости; при этом убраны риски утечки через логи и усилена безопасная обработка.
- Retry намеренно ограничен одной попыткой и только безопасными запросами, чтобы не создавать дубликаты (например, повторная регистрация/создание кода пары).
