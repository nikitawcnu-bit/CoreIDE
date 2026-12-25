# R4-45 — Android ресурсы/конфиг (ресурсы, Manifest, Gradle)

## Scope (только разрешённые файлы)
- `android/app/src/main/res/values/strings.xml`
- `android/app/src/main/res/values/themes.xml`
- `android/app/src/main/AndroidManifest.xml`
- `android/app/build.gradle.kts`
- `android/build.gradle.kts`
- `android/settings.gradle.kts`

Kotlin-код не трогал (`MainActivity.kt`, UI/ViewModel/data) — только чтение для согласования темы/лейблов.

## Что было и что сделано

### 1) `strings.xml` — русские строки, консистентный бренд
**Было:** только `app_name = CorePair`.

**Сделано:**
- Сохранён бренд `CorePair` как `app_name` (консистентно с `applicationId`/`namespace` `com.coreide.corepair`, темой `Theme.CorePair`, `rootProject.name = CorePairAndroid`).
- Добавлены русские ключевые подписи:
  - `app_name_long` = `CorePair — компаньон CoreIDE` (явная связка с экосистемой CoreIDE).
  - `app_description` = русское описание назначения компаньона.
- Секретов/токенов/URL с ключами нет.

### 2) `themes.xml` — согласование с Material 3 / Compose (без конфликтов)
**Было (конфликты):**
- Parent `android:Theme.Material.Light.NoActionBar` форсировал светлую базу окна.
- `android:windowLightStatusBar=false` был захардкожен, хотя `MainActivity` вызывает `enableEdgeToEdge()` с `SystemBarStyle.auto(...)` (управляет светлыми/тёмными иконками бара по теме системы).

**Сделано:**
- Parent заменён на `android:Theme.Material.NoActionBar` (нейтральная NoActionBar-база без форса Light; совместимо с minSdk 26).
- Убраны хардкоды `windowLightStatusBar/windowLightNavigationBar` — управление отдаётся Compose/`enableEdgeToEdge(SystemBarStyle.auto)` в `MainActivity`.
- Сохранены прозрачные `statusBarColor`/`navigationBarColor` для edge-to-edge.
- Добавлены `windowDrawsSystemBarBackgrounds=true` и `enforceStatusBarContrast`/`enforceNavigationBarContrast=false` (API 29+, через `tools:targetApi`) — согласовано с edge-to-edge/M3-подходом.
- Цвета/палитра не дублируются в XML (источник истины — Compose Material 3 тема в коде), поэтому конфликтов палитр нет.

**Ограничение по scope:** файл `values-night/themes.xml` не входит в разрешённый список, поэтому отдельный night-вариант не создавался; конфликт с Compose устранён за счёт нейтральной базы и отказа от хардкодов светлых/тёмных иконок.

### 3) `AndroidManifest.xml` — корректные label/icon/theme, минимальные permissions
**Было:** только `INTERNET`, `label` и `theme` заданы; иконка не указана; `theme` дублировался на activity.

**Сделано:**
- `android:label="@string/app_name"` сохранён (корректная строковая ссылка).
- `android:theme="@style/Theme.CorePair"` сохранён на application (единый источник), дублирующий `theme` с activity убран.
- Добавлены `android:icon` и `android:roundIcon` = `@android:drawable/sym_def_app_icon` (явная системная иконка-заглушка). Отдельные mipmap-ресурсы в проекте отсутствуют (`res` содержит только `drawable/` и `values/`), а создание новых файлов вне scope запрещено; системная иконка — безопасный явный fallback.
- `android:windowSoftInputMode="adjustResize"` на activity (реалистично для экранов с формами ввода; не затрагивает Kotlin).
- Permission только один: `android.permission.INTERNET` (нужен для OkHttp/Retrofit подключения к серверу). Лишних permissions нет.
- `usesCleartextTraffic="true"` оставлен осознанно для dev-сценария из `android/README.md` (HTTP `10.0.2.2:8787` / LAN); это не permission и не секрет.

### 4) Gradle-конфиги — согласованность версий/SDK, без секретов
Проверено (изменений не потребовалось, конфиги уже согласованы):

- `android/build.gradle.kts`: AGP `8.5.2`, Kotlin `1.9.24` (плагины согласованы, `apply false`).
- `android/settings.gradle.kts`: `google()`/`mavenCentral()`/`gradlePluginPortal()`, `FAIL_ON_PROJECT_REPOS`, `rootProject.name = "CorePairAndroid"`, `include(":app")` — консистентно.
- `android/app/build.gradle.kts`:
  - `namespace`/`applicationId` = `com.coreide.corepair` (совпадает с Kotlin package).
  - `compileSdk = 34`, `targetSdk = 34`, `minSdk = 26` — согласовано.
  - Java/Kotlin target `17`.
  - Compose включён; `kotlinCompilerExtensionVersion = 1.5.14` соответствует Kotlin `1.9.24`.
  - Compose BOM `2024.06.00`, зависимости Material 3/Navigation/DataStore/OkHttp/Retrofit/Moshi — без секретов.
  - `debug` build type реалистичный (debuggable по умолчанию, minify off); `release` minify off + proguard files подключены.
- `android/gradle/wrapper/gradle-wrapper.properties` (только проверка): Gradle `8.7` — совместим с AGP `8.5.2`.
- Секретов/ключей/подписей/токенов в gradle-файлах нет.

## Валидация XML (python xml parser)
Команда:
```bash
python -c "import xml.etree.ElementTree as ET, sys
files = [
  'android/app/src/main/res/values/strings.xml',
  'android/app/src/main/res/values/themes.xml',
  'android/app/src/main/AndroidManifest.xml',
]
ok=True
for f in files:
    try:
        ET.parse(f); print('OK ', f)
    except Exception as e:
        print('ERR', f, e); ok=False
sys.exit(0 if ok else 1)"
```

Результат:
- `OK  android/app/src/main/res/values/strings.xml`
- `OK  android/app/src/main/res/values/themes.xml`
- `OK  android/app/src/main/AndroidManifest.xml`

## Ограничения / примечания
- Новые ресурсные файлы (mipmap/icons, values-night, colors.xml, network security config) не создавались из-за ограничения "только перечисленные файлы".
- Иконка задана системным fallback (`@android:drawable/sym_def_app_icon`) до появления собственных mipmap-ассетов.
- `usesCleartextTraffic=true` сохранён для локальной/dev связки; для production рекомендуется HTTPS + network security config (отдельная задача, потребует нового XML-файла).
- Сборка Gradle в этом окружении не запускалась (задача — конфиг/ресурсы; Kotlin не менялся). Валидность XML подтверждена парсером.
- Git commit не выполнялся.
