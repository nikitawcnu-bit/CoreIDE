# r4-26 — Android AppViewModel (state machine)

## Файлы
- `android/app/src/main/java/com/coreide/corepair/ui/AppViewModel.kt` (единственный изменённый файл)

## Что сделано

### 1) Явная state-machine
- Добавлен `enum class UiPhase { IDLE, LOADING, DATA, ERROR, NEEDS_SIGN_IN }`.
- В `AppUiState` добавлено поле `phase: UiPhase = UiPhase.IDLE` (аддитивно, без ломки существующих копий/конструкторов).
- Существующие поля `busy`, `status`, `lastError` сохранены для совместимости с `Screens.kt`/`CorePairApp.kt` и синхронизируются с фазой при переходах.
- Переходы централизованы через `setLoading(...)`, `setError(...)`, `setNeedsSignIn(...)` и явные `_ui.update { ... }` с установкой `phase`.

### 2) Обработка ошибок CorePairApi (kind/userMessage) + 401 → «нужен вход»
- Ошибки маппятся через `CorePairApi.friendlyMessage(e)` (сохраняет серверные/протокольные русские сообщения из `CorePairApiException`).
- Добавлена проверка `CorePairApiException.kind == ApiErrorKind.UNAUTHORIZED` (и `httpCode == 401`).
- При 401:
  - локальная auth-сессия очищается через `SessionStore.clearSession()` (только auth-поля; сервер/код сопряжения не трогаются);
  - состояние переводится в `UiPhase.NEEDS_SIGN_IN`;
  - выставляется понятное русское сообщение (`"Нужен вход"`, плюс `userMessage` от API/фоллбек `"Сессия истекла. Войдите снова."`).
- 401 обрабатывается единообразно в `handleFailure(...)` (в т.ч. для `loadProfile()`, и безопасно для остальных вызовов, если сервер начнёт требовать auth).
- `logout()` устойчив к сетевой ошибке серверного logout: локальная сессия всё равно очищается.

### 3) Сохранение/восстановление состояния при повороте (SavedStateHandle)
- Конструктор расширен до `AppViewModel(app: Application, private val savedStateHandle: SavedStateHandle)`; добавлен вторичный `constructor(app: Application)` для совместимости.
- Восстанавливаются лёгкие transient UI-поля: `serverUrl`, `email`, `displayName`, `pairCode/pairDeviceCode/pairExpiresIn/pairStatus/pairPollMessage`, `status`, `lastError`, `phase`, флаг инициализации URL.
- `password` намеренно **не** сохраняется в `SavedStateHandle`.
- `busy/LOADING` не восстанавливается как «висящая» загрузка после process death (сбрасывается в безопасное состояние).
- Токен/сессия/профиль как и раньше восстанавливаются из `SessionStore` (DataStore) — источник истины для auth.

### 4) Коррутины и отсутствие утечек контекста
- Все операции выполняются в `viewModelScope` (авто-отмена при `onCleared()`).
- Коллекторы `SessionStore` запущены в `viewModelScope`.
- `SessionStore` получает `app.applicationContext` (не Activity context).
- Сетевые вызовы остаются в API-слое (OkHttp/Dispatchers.IO внутри `CorePairApi`), ViewModel только оркестрирует.

### 5) Русские сообщения состояния
- Пользовательские статус/ошибки переведены на русский (проверка сервера, вход/регистрация/профиль/выход, загрузка агентов, сопряжение, валидация полей).
- Валидация URL/учётных данных возвращает русские сообщения.

## Совместимость с UI (проверено по grep)
Сохранены сигнатуры, используемые `Screens.kt`/`CorePairApp.kt`:
- методы: `onServerUrlChange`, `onEmailChange`, `onPasswordChange`, `onDisplayNameChange`, `clearError`, `saveServerAndCheck`, `register`, `login`, `loadProfile`, `logout`, `refreshAgents`, `createPairCode`, `pollPairStatus(manual: Boolean = true)`, `clearPairingSession`
- свойства/поля состояния: `ui`, `busy`, `lastError`, `status`, `isSignedIn`, `hasServerInfo`, `pair*`, `config/health/agents/token/saved*` и т.д.

## Ограничения / примечания
- `docs/agent-reports/r4-22-android-auth.md` в репозитории не найден на момент выполнения; контракт 401/owner-token учтён через обработку `UNAUTHORIZED/401` и очистку локальной сессии (без изменений в `data/*`).
- Gradle/сборка не запускалась (в окружении задачи). Проверка выполнена вручную: просмотр сигнатур/использований (`grep`) и синтаксическая самопроверка кода.
- `password` не персистится (осознанно, безопасность/минимизация чувствительных данных).

## Тесты/проверки
- Автотесты/Gradle: не запускались.
- Ручная проверка: `grep` по публичным методам/полям и сверка с использованием в `ui/Screens.kt` и `ui/CorePairApp.kt`.
