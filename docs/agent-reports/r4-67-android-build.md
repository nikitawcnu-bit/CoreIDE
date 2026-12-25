# r4-67 — Android build clarity (android/)

## Scope (only these files touched)
- `android/README.md`
- `android/gradle.properties`
- `android/.gitignore`

No other files modified. No git commit made.

## What was found
- `android/README.md` existed but was not fully explicit for a clean checkout build: it mentioned wrapper files "if present" but did not clearly state that wrapper scripts/JAR are missing from the repo, and build steps were mixed with general app description.
- `android/.gitignore` was effectively empty (no standard Android/Gradle ignores).
- `android/gradle.properties` already contained reasonable defaults (`org.gradle.jvmargs`, `android.useAndroidX`, `kotlin.code.style=official`, `android.nonTransitiveRClass`) and no secrets.
- Wrapper state verified:
  - present: `android/gradle/wrapper/gradle-wrapper.properties` (Gradle `8.7`, `gradle-8.7-bin.zip`)
  - missing: `android/gradlew`, `android/gradlew.bat`, `android/gradle/wrapper/gradle-wrapper.jar`
- Build config verified for accuracy: `compileSdk = 34`, `targetSdk = 34`, `minSdk = 26`, JDK 17 (`sourceCompatibility/targetCompatibility` / `jvmTarget = 17`), AGP `8.5.2`, Kotlin `1.9.24` (`android/build.gradle.kts`, `android/app/build.gradle.kts`).

## Changes made

### 1) `android/README.md` (rewritten for build clarity)
- Added exact prerequisites: JDK 17, Android SDK Platform 34, `ANDROID_HOME`/`ANDROID_SDK_ROOT` or `local.properties` (`sdk.dir=...`).
- Documented Gradle requirement: Gradle 8.7+ recommended (matches `gradle-wrapper.properties`).
- **Honest wrapper note:** stated clearly that `gradle-wrapper.properties` is present but `gradle-wrapper.jar`, `gradlew`, and `gradlew.bat` are NOT committed, so wrapper cannot be used out of the box; gave safe options (system Gradle or local `gradle wrapper --gradle-version 8.7` without committing generated files unless decided separately).
- Added exact debug build commands via system Gradle from `android/`: `gradle assembleDebug` (and `gradle :app:assembleDebug`).
- Added exact APK output path: `android/app/build/outputs/apk/debug/app-debug.apk`.
- Added clear "How to specify CorePair server" section: set URL in app on **Connect** screen (Server URL), default `http://10.0.2.2:8787` for emulator, physical device uses `http://<LAN_IP_ПК>:8787`; noted cleartext HTTP is allowed for local dev and health/auth-config check.
- Kept MVP/API/status context, including the known limitation that agent list may return `401` on servers requiring owner Bearer token (client currently loads agents without `Authorization`).

### 2) `android/gradle.properties` (tidied, no secrets)
- Kept/confirmed reasonable defaults:
  - `org.gradle.jvmargs=-Xmx2048m -Dfile.encoding=UTF-8`
  - `android.useAndroidX=true`
  - `kotlin.code.style=official`
  - `android.nonTransitiveRClass=true` (kept; harmless/reasonable)
- Added short comments for clarity. No secrets, no credentials, no local machine paths.

### 3) `android/.gitignore` (standard Android/Gradle)
- Added standard ignores: `.gradle/`, `build/`, `**/build/`, `local.properties`, `.idea/`, `*.iml`, `*.ipr`, `*.iws`, `captures/`, `.externalNativeBuild/`, `.cxx/`.
- Also ignored local keystore files (`*.jks`, `*.keystore`) and OS noise (`.DS_Store`, `Thumbs.db`) as safe defaults. No secrets added.

## Result
`android/` now has explicit, honest build instructions (including missing wrapper JAR/scripts), safe Gradle defaults, and a standard Android/Gradle ignore file. A developer with JDK 17 + Android SDK 34 + system Gradle 8.7+ can build debug APK with a documented command and locate the output.
