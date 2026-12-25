# CorePair Android (Companion)

Android-companion для CorePair (Kotlin + Jetpack Compose, Material 3).

Приложение — лёгкая панель управления для подключения к серверу CorePair: проверка health/auth-конфига, регистрация/логин, создание/polling pairing code и просмотр списка агентов.

## Что нужно для сборки

- **JDK 17** (обязательно: проект компилируется с `sourceCompatibility/targetCompatibility = 17`).
- **Android SDK** с установленным **Android Platform 34** (см. `compileSdk = 34`, `targetSdk = 34`).
  - Убедитесь, что SDK доступен через переменную окружения `ANDROID_HOME`/`ANDROID_SDK_ROOT` или файл `android/local.properties` со строкой `sdk.dir=...` (этот файл локальный и в git не коммитится).
- **Gradle 8.7+** (рекомендуется 8.7, как указано в `gradle/wrapper/gradle-wrapper.properties`) **или** рабочий Gradle Wrapper.

### Про Gradle Wrapper в этом репозитории

В репозитории есть `gradle/wrapper/gradle-wrapper.properties` (Gradle 8.7), но **`gradle-wrapper.jar`, `gradlew` и `gradlew.bat` намеренно не закоммичены**. Поэтому запуск через wrapper «из коробки» невозможен.

Варианты:
- использовать системно установленный Gradle (см. команды ниже) — самый простой путь;
- либо сгенерировать wrapper локально (если у вас уже есть Gradle): `gradle wrapper --gradle-version 8.7`, после чего можно использовать `./gradlew` / `gradlew.bat`. Сгенерированные wrapper-файлы не коммитьте без отдельного решения.

## Сборка debug APK (через системный Gradle)

Из папки `android/`:

```bash
cd android
gradle assembleDebug
```

Можно также собрать конкретный модуль:

```bash
gradle :app:assembleDebug
```

### Где лежит APK

После успешной сборки debug APK находится здесь:

- `android/app/build/outputs/apk/debug/app-debug.apk`

(В Android Studio тот же артефакт доступен через *Build > Build Bundle(s) / APK(s) > Build APK(s)*.)

## Запуск в Android Studio

1. Откройте папку `android/` в Android Studio (не корень репозитория).
2. Дождитесь Gradle Sync.
3. Выберите конфигурацию `app` и запустите на эмуляторе/устройстве.

## Как указать сервер CorePair

URL сервера задаётся **в самом приложении** на экране **Connect** (поле Server URL) и сохраняется локально на устройстве.

Значения по умолчанию / примеры:
- **Android Emulator (хост-машина):** `http://10.0.2.2:8787` — именно это значение подставлено по умолчанию (это адрес хост-машины из эмулятора).
- **Физическое устройство:** `http://<LAN_IP_ПК>:8787` (телефон и ПК должны быть в одной сети; порт 8787 должен быть открыт в firewall).

Примечания:
- В debug-сборке разрешён cleartext HTTP (`usesCleartextTraffic="true"`) для удобства локальной разработки. Для production используйте HTTPS и настройте network security config.
- Приложение проверяет сервер через `GET /health` и `GET /api/v1/auth/config`, затем показывает режим auth (Supabase/local).

## Режим auth (Supabase / local)

Приложение работает через API сервера CorePair (а не напрямую с Supabase).

Режим auth определяется конфигурацией сервера:
- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`

Если Supabase не настроен, сервер использует local in-memory auth (dev fallback). Фактический режим отображается на экране Connect.

## API CorePair, которые использует приложение

См. `app/src/main/java/com/coreide/corepair/data/CorePairApi.kt`:
- `GET /health`
- `GET /api/v1/auth/config`
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`
- `GET /api/v1/auth/me`
- `POST /api/v1/auth/logout`
- `GET /api/v1/agents`
- `POST /api/v1/pair/device-code`
- `POST /api/v1/pair/poll`

Примечание по совместимости: некоторые серверные ручки требуют owner Bearer token для `GET /api/v1/agents`; текущий Android-клиент запрашивает список агентов без `Authorization` header, поэтому на таком сервере загрузка агентов может вернуть `401`. Это ограничение текущего MVP-клиента.

## Структура проекта

- `app/src/main/java/com/coreide/corepair/MainActivity.kt` — точка входа Activity.
- `app/src/main/java/com/coreide/corepair/ui/` — Compose UI (тема, компоненты, экраны, ViewModel).
- `app/src/main/java/com/coreide/corepair/data/` — API-клиент, модели, DataStore (`SessionStore`).
- `app/src/main/res/` — Android ресурсы.

## Статус / следующие шаги

- Это MVP companion-приложение, не production-hardened.
- Следующие шаги: согласовать owner-auth для списка агентов (и других защищённых ручек), refresh-token flow, безопасное хранение токенов, deep links, улучшение обработки ошибок, push/status updates, UI-тесты.
- В репозитории также есть workflow `.github/workflows/android.yml` для best-effort debug APK сборки в CI.
