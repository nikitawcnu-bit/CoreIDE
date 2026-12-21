# CorePair Android (skeleton)

Минимальный Android-проект (Kotlin + Jetpack Compose, Material 3) для companion-клиента CorePair.

## Что есть

- Экран настройки сервера (URL CorePair server)
- Проверка режима авторизации (`/api/v1/auth/config`)
- Вход/регистрация (email + password) через API CorePair server
  - если сервер настроен на Supabase, используется Supabase через сервер
  - если Supabase не настроен, сервер использует локальный in-memory режим
- Просмотр списка агентов (`/api/v1/agents`)
- Создание pair-code (`/api/v1/pair/device-code`)
- Локальное хранение сессии (DataStore)

## Требования

- Android Studio (рекомендуется последняя стабильная)
- Android SDK / Platform 34
- JDK 17

## Запуск в Android Studio

1. Откройте папку `android/` в Android Studio.
2. Дождитесь Gradle Sync.
3. Запустите конфигурацию `app` на эмуляторе или устройстве.

## Сервер

По умолчанию в приложении указан URL:

- `http://10.0.2.2:8787` (для Android Emulator, где CorePair server запущен на хост-машине)

Если запускаете на реальном телефоне:

- укажите `http://<IP_ПК>:8787`
- убедитесь, что телефон и ПК в одной сети
- проверьте firewall

## Supabase

Supabase настраивается на стороне `corepair-server` (не в Android-клиенте):

- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`

Если переменные не заданы, сервер работает в локальном режиме (in-memory), и приложение покажет это в статусе.

## Сборка debug APK (локально)

Если установлен Gradle:

```bash
cd android
gradle assembleDebug
```

Если есть Gradle Wrapper (`gradlew` / `gradlew.bat` + `gradle/wrapper/gradle-wrapper.jar`):

```bash
cd android
./gradlew assembleDebug
```

APK будет в:

- `android/app/build/outputs/apk/debug/`

## Примечания

- Это skeleton: структура и базовые экраны готовы, но production-логика (refresh token flow, безопасное хранение, обработка ошибок, UX) требует доработки.
- Для сборки в CI используется GitHub Actions workflow `.github/workflows/android.yml` (best-effort).
