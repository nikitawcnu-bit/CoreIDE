# CorePair Android (Companion)

Android companion app for CorePair (Kotlin + Jetpack Compose, Material 3).

The app is a lightweight control surface for connecting to a CorePair server, checking auth mode, creating/polling pairing codes, and monitoring paired desktop agents.

## Features

- **Connect**: configure CorePair server URL, check `/health` and `/api/v1/auth/config`, detect auth mode (Supabase or local).
- **Account**: register/login (email + password), load profile, logout, local session persistence (DataStore).
- **Pairing**: create a device pairing code (`/api/v1/pair/device-code`), copy user code, poll pairing status (`/api/v1/pair/poll`) with lightweight auto-check while pending.
- **Agents**: list paired agents (`/api/v1/agents`) with status/platform/version metadata.
- **Status**: runtime diagnostics (current status, last error, server/session summary, health info).

UI style: Material 3 dark theme with a "liquid glass" look (translucent panels, gradient background, accent status pill).

## Project structure

- `app/src/main/java/com/coreide/corepair/MainActivity.kt` - Activity entry point.
- `app/src/main/java/com/coreide/corepair/ui/` - Compose UI (theme, navigation, screens, view model).
- `app/src/main/java/com/coreide/corepair/data/` - API client, models, DataStore session storage.
- `app/src/main/res/` - Android resources (strings/theme).

## Requirements

- Android Studio (latest stable recommended)
- Android SDK Platform 34
- JDK 17

## Run in Android Studio

1. Open the `android/` directory in Android Studio.
2. Run Gradle Sync.
3. Select the `app` configuration and run on an emulator/device.

## Server URL

Default value is convenient for Android Emulator:

- `http://10.0.2.2:8787` (host machine localhost from emulator)

For a physical device:

- use `http://<YOUR_PC_LAN_IP>:8787`
- make sure phone and PC are on the same network
- allow inbound port in firewall if needed

The manifest enables cleartext HTTP (`usesCleartextTraffic="true"`) for local development. For production, use HTTPS and tighten network security config.

## Supabase / Auth modes

The mobile app talks to CorePair server API (not directly to Supabase).

Server auth mode depends on server env:

- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`

If Supabase is not configured, CorePair server can use local in-memory auth (dev fallback). Check the Connect screen to see the active mode and health status.

## CorePair API used by the app

- `GET /health`
- `GET /api/v1/auth/config`
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`
- `GET /api/v1/auth/me`
- `POST /api/v1/auth/logout`
- `GET /api/v1/agents`
- `POST /api/v1/pair/device-code`
- `POST /api/v1/pair/poll`

## Build debug APK

If Gradle is installed system-wide:

```bash
cd android
gradle assembleDebug
```

If you add Gradle Wrapper files (`gradlew`, `gradlew.bat`, `gradle/wrapper/gradle-wrapper.jar`), you can use:

```bash
cd android
./gradlew assembleDebug
```

APK output:

- `android/app/build/outputs/apk/debug/`

## Notes / next steps

- This is a companion app (MVP-level), not production-hardened.
- Recommended next steps: refresh-token flow, secure token storage, deep links, better error mapping, push/status updates, and automated UI tests.
- GitHub Actions workflow `.github/workflows/android.yml` (if present in the repo) can build debug APK as a best-effort CI check.
