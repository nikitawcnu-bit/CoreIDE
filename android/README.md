# CorePair Android (Companion)

Android-companion для CorePair (Kotlin + Jetpack Compose, Material 3).

Приложение — лёгкая панель управления для подключения к серверу CorePair: проверка health/auth-конфига, регистрация/логин, создание/polling pairing code и просмотр списка агентов.

## Возможности (по текущему коду)

- **Connect**: ввод URL сервера, проверка `GET /health` и `GET /api/v1/auth/config`, отображение auth mode (Supabase/local).
- **Account**: регистрация/логин (email + password), загрузка профиля (`/api/v1/auth/me`), logout, локальное сохранение сессии (DataStore).
- **Pairing**: создание pairing code (`POST /api/v1/pair/device-code`), копирование user code, polling статуса (`POST /api/v1/pair/poll`) с авто-проверкой пока статус pending.
- **Agents**: загрузка списка агентов (`GET /api/v1/agents`) и отображение статуса/платформы/версии/времени.
- **Status**: диагностический экран (текущий статус, последняя ошибка, сводка по серверу/сессии/health).

UI: Material 3 (тёмная тема) в стиле "liquid glass" (полупрозрачные панели, градиентный фон, акцентные статусные элементы).

## Структура проекта

- `app/src/main/java/com/coreide/corepair/MainActivity.kt` — точка входа Activity.
- `app/src/main/java/com/coreide/corepair/ui/` — Compose UI (тема, навигация, экраны, ViewModel).
- `app/src/main/java/com/coreide/corepair/data/` — API-клиент, модели, DataStore (`SessionStore`).
- `app/src/main/res/` — Android ресурсы.

## Требования

- Android Studio (желательно последняя stable)
- Android SDK Platform 34
- JDK 17

## Запуск в Android Studio

1. Откройте папку `android/` в Android Studio.
2. Выполните Gradle Sync.
3. Выберите конфигурацию `app` и запустите на эмуляторе/устройстве.

## URL сервера

Значение по умолчанию удобно для Android Emulator:
- `http://10.0.2.2:8787` (localhost хост-машины из эмулятора)

Для физического устройства:
- используйте `http://<LAN_IP_ПК>:8787`;
- телефон и ПК должны быть в одной сети;
- при необходимости откройте порт в firewall.

В манифесте включён cleartext HTTP (`usesCleartextTraffic="true"`) для локальной разработки. Для production используйте HTTPS и более строгую network security config.

## Режимы auth (Supabase / local)

Приложение работает через API сервера CorePair (не напрямую с Supabase).

Режим auth определяется конфигурацией сервера:
- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`

Если Supabase не настроен, сервер использует local in-memory auth (dev fallback). Активный режим видно на экране Connect.

## API CorePair, которое использует приложение

Фактически вызываются (см. `data/CorePairApi.kt`):
- `GET /health`
- `GET /api/v1/auth/config`
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`
- `GET /api/v1/auth/me`
- `POST /api/v1/auth/logout`
- `GET /api/v1/agents`
- `POST /api/v1/pair/device-code`
- `POST /api/v1/pair/poll`

Примечания по совместимости с текущим сервером:
- Сервер требует owner Bearer token пользователя для `GET /api/v1/agents` (и для confirm/get/delete агента), но текущий Android-клиент запрашивает список агентов без `Authorization` header. Из-за этого загрузка агентов может возвращать `401` на актуальном сервере.
- Приложение не вызывает `POST /api/v1/pair/confirm`, `DELETE /api/v1/agents/:id`, heartbeat и MCP endpoints.

## Сборка debug APK

Если Gradle установлен в системе:

```bash
cd android
gradle assembleDebug
```

Если в проект добавлены wrapper-файлы (`gradlew`, `gradlew.bat`, `gradle/wrapper/*`):

```bash
cd android
./gradlew assembleDebug
```

Выходной APK:
- `android/app/build/outputs/apk/debug/`

## Ограничения / следующие шаги

- Это MVP companion-приложение, не production-hardened.
- Следующие шаги: поддержка owner-auth для списка агентов (и других защищённых операций), refresh-token flow, безопасное хранение токенов, deep links, улучшенный маппинг ошибок, push/status updates, UI-тесты.
- В репозитории может быть workflow `.github/workflows/android.yml` для best-effort debug APK сборки в CI.
