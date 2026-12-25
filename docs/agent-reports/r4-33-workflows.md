# R4-33 — Android / Release workflows hardening

## Scope (owned files only)
- `.github/workflows/android.yml`
- `.github/workflows/release.yml`

No other files were modified. No git commits were made.

## What was inspected
- Existing workflows: `.github/workflows/android.yml`, `.github/workflows/release.yml` (also reviewed `ci.yml` for conventions).
- Android Gradle config: `android/build.gradle.kts`, `android/settings.gradle.kts`, `android/app/build.gradle.kts`, `android/gradle.properties`, `android/gradle/wrapper/gradle-wrapper.properties`.
- Android wrapper presence: `android/gradlew`, `android/gradlew.bat`, and `android/gradle/wrapper/gradle-wrapper.jar` are **absent** (only `gradle-wrapper.properties` exists).
- Rust desktop crate: `Cargo.toml` (`coreide` 0.1.0, GUI app via `eframe/egui`, release profile configured).

## Findings

### Android config (repo)
- Gradle config is consistent and buildable with a matching Gradle toolchain:
  - AGP `com.android.application` `8.5.2` + Kotlin Android `1.9.24` (`android/build.gradle.kts`).
  - `:app` uses `compileSdk=34`, `minSdk=26`, `targetSdk=34`, Java/Kotlin target 17, Compose enabled with compiler extension `1.5.14` (compatible with Kotlin 1.9.24).
  - Repositories are configured in `settings.gradle.kts` (`google()`, `mavenCentral()`, `FAIL_ON_PROJECT_REPOS`).
  - Wrapper properties pin Gradle `8.7` distribution.
- Because wrapper scripts/jar are not committed, workflows must use **system Gradle** (already the case). This was preserved.

### android.yml (before)
- Had real `gradle assembleDebug` build + APK verification + artifact upload.
- Used system Gradle via `gradle/actions/setup-gradle@v4` (`gradle-version: 8.7`) and JDK 17 cache — OK.
- Missing explicit project-layout validation and tool-version diagnostics; Kotlin validation was only implicit.

### release.yml (before)
- Desktop release built only Windows + Linux; macOS was missing.
- Linux GUI build deps were present (GTK/XCB/xkbcommon/ssl) — appropriate for `eframe/rfd` build; no xvfb/display steps present (not needed for `cargo build`).
- Android release build existed as `continue-on-error: true` and release job used `if: always() && needs.build-desktop.result == 'success' && startsWith(github.ref, 'refs/tags/v')` — Android was already best-effort/non-blocking for release publication.
- Unix artifact prep assumed `sha256sum` (Linux-only); would fail on macOS runners.
- Release bundle/artifact list was hardcoded for Windows/Linux/Android only.

## Changes made

### `.github/workflows/android.yml`
- Preserved triggers (`workflow_dispatch`, `push` to `main` with path filters, `pull_request` with path filters), permissions, concurrency, env, secrets usage (none).
- Added **"Validate Android project layout"** step: fails fast with a clear error if required Gradle files are missing; logs whether wrapper script is present and explicitly notes system-Gradle mode when absent.
- Added **"Show tool versions"** step (`java -version`, `gradle --version`) for diagnostics.
- Made the build step explicit and self-documenting:
  - `gradle :app:assembleDebug --no-daemon --stacktrace --console=plain`
  - Step name now states it includes Kotlin compilation (real build validates Kotlin/AGP wiring).
- Kept JDK 17 + Gradle cache (`setup-java` cache + `setup-gradle@v4`) and Android SDK setup.
- Kept APK existence/hash verification and artifact upload (`if-no-files-found: error`).

### `.github/workflows/release.yml`
- Preserved triggers (`push` tags `v*`, `workflow_dispatch`), permissions, concurrency, env, and `GITHUB_TOKEN` usage for release publish only.
- Desktop matrix expanded to include **macOS** (in addition to existing Windows/Linux):
  - `windows` / `windows-latest` / `x86_64-pc-windows-msvc` / `CoreIDE-windows-x64.exe`
  - `linux` / `ubuntu-latest` / `x86_64-unknown-linux-gnu` / `CoreIDE-linux-x64`
  - `macos` / `macos-latest` / `aarch64-apple-darwin` / `CoreIDE-macos-arm64`
- Linux system deps step remains Linux-only (no xvfb/display added; not required for build). macOS uses Rust toolchain only.
- Made Unix artifact preparation portable for Linux/macOS:
  - `sha256sum` when available, fallback to `shasum -a 256` on macOS.
  - chmod +x, explicit binary existence check, checksum output.
- Android build in release marked/named as best-effort and hardened to match `android.yml`:
  - project-layout validation, JDK 17 + Gradle cache, SDK setup, setup-gradle 8.7, tool versions, real `:app:assembleDebug` build, APK verification/hash.
  - `continue-on-error: true` kept (best-effort; does not block release).
- Release job remains gated on desktop success only (`always() && needs.build-desktop.result == 'success' && startsWith(github.ref, 'refs/tags/v')`) while still waiting for Android job; Android artifacts are optional.
- Release bundle/asset list updated to include macOS artifact and checksums; missing optional artifacts are logged (not fatal). `fail_on_unmatched_files: false` preserved.

## Validation performed (local)
- YAML parse check (PyYAML): `android.yml` and `release.yml` both **OK**.
- Android config sanity check (Python): required Gradle files present; no wrapper scripts/jar present; key config markers verified (`jvmTarget=17`, Compose compiler `1.5.14`, AGP/Kotlin plugins, wrapper distribution `gradle-8.7`). **OK**.
- Environment note: `cargo 1.98.1` and `python 3.12.2` available locally; `gradle` not installed locally (workflow installs/configures system Gradle via `gradle/actions/setup-gradle`). No full local Gradle/GUI release build executed (heavy/toolchain/network dependent); workflow-level build commands and config were validated statically.

## Non-changes / constraints respected
- No secrets added (only existing `GITHUB_TOKEN` in release publish).
- No triggers/secrets/events removed or broken.
- No YAML validation step added to these workflows (CI already covers YAML/UTF-8 checks).
- Android remains best-effort in release; desktop success controls release publication.
- Path filters kept tight for Android workflow (`android/**` and the workflow file itself) to avoid unnecessary heavy runs.

## Risks / notes
- macOS release target added as `aarch64-apple-darwin` on `macos-latest` (safe default for modern macOS runners). If an Intel macOS artifact is also required, add an `x86_64-apple-darwin` matrix entry on an Intel macOS runner.
- Local Windows/CI Linux GUI build dependencies are declared for Linux; macOS has no extra apt deps (expected for eframe). Actual compilation is verified by GitHub Actions runners.
- Gradle wrapper jar/scripts are intentionally not required; workflow uses system Gradle 8.7. If the repo later adds a wrapper, the layout check will detect it (informational) without breaking system-Gradle execution.
