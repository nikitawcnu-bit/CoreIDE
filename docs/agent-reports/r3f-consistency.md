# R3F — Проверка консистентности названий / ссылок / версий

Дата: 2026-12-24  
Область: `README.md`, `Cargo.toml`, `corepair-server/*`, `android/*`, `docs/*`, `.github/workflows/*`, фактический git remote (read-only).  
Код не менялся.

## Итог (коротко)

- **Название продукта в целом консистентно:** везде используется `CoreIDE` (desktop) и `CorePair` (server/companion-контур).
- **Есть критичные рассинхроны ссылок:** `README.md` и текущий `docs/index.html` указывают на GitHub `Arescoreadmin/CoreIDE`, а фактический `origin` репозитория — `nikitawcnu-bit/CoreIDE`.
- **Есть критичный рассинхрон лицензии:** файл `LICENSE` и README/бейдж = Apache-2.0, но `Cargo.toml` (root) и `corepair-server/Cargo.toml` = `MIT`.
- **Версии пакетов согласованы (`0.1.0`)**, но есть мелкие несогласованности в метаданных/именовании артефактов и повреждённые (mojibake) строки описаний.

## 1) Названия

| Сущность | Фактическое имя | Источник | Статус |
|---|---|---|---|
| Продукт (desktop) | `CoreIDE` | README, docs, UI-строки, site | OK |
| Rust package (desktop) | `coreide` | `Cargo.toml` (`name = "coreide"`) | OK (норм. lowercase для crate) |
| Binary / release artifacts | `coreide` (bin), `CoreIDE-*` (артефакты) | `Cargo.toml`, `.github/workflows/release.yml` | OK (разный регистр ожидаем) |
| Server package | `corepair-server` | `corepair-server/Cargo.toml` | OK |
| Server runtime name | `corepair-server` | `/version`, `/health`, MCP initialize/info | OK, совпадает с пакетом |
| Android project | `CorePairAndroid` | `android/settings.gradle.kts` (`rootProject.name`) | OK для companion-проекта |
| Android app label | `CorePair` | `android/app/src/main/res/values/strings.xml` | OK (отдельное приложение-компаньон) |
| Android appId/namespace | `com.coreide.corepair` | `android/app/build.gradle.kts` | Смешанный бренд (`coreide` + `corepair`) — допустимо, но стоит зафиксировать как намеренное |

### Наблюдения по naming
- `docs/mockup.html` — визуальный мокап, но содержит вымышленные/несовпадающие с репо имена: `coreide-core`, `coreide-ui`, путь `D:\Users\wcnu8\Desktop\coreide\...` (нижний регистр), тема `"CoreIDE Dark"`. Реальная структура сейчас: корневой crate `coreide` + `src/ui.rs` + `crates/ui`; отдельного crate `coreide-core` нет. Это может путать контрибьюторов.
- `docs/index.html` (текущая версия на диске) использует имя `CoreIDE`/`CorePair` корректно, но часть русского текста в title/description повреждена (см. раздел 4).

## 2) Ссылки

### Фактический remote
- `origin = https://github.com/nikitawcnu-bit/CoreIDE.git` (read-only проверка `git remote -v`).

### Рассинхроны
| Место | Ссылка/значение | Ожидание (по remote) | Статус |
|---|---|---|---|
| `README.md` (Quick start clone) | `https://github.com/Arescoreadmin/CoreIDE.git` | `https://github.com/nikitawcnu-bit/CoreIDE.git` | **MISMATCH** |
| `docs/index.html` (кнопки GitHub/Releases/clone/docs links) | `https://github.com/Arescoreadmin/CoreIDE*` | `https://github.com/nikitawcnu-bit/CoreIDE*` | **MISMATCH** |
| `docs/index.html` локальные ссылки (`#download`, `./icon.svg`, `docs/*` в репо-контексте) | локальные/якоря | — | OK |

### Консистентные/нейтральные
- README ссылки на внутренние docs (`docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/COREPAIR.md` и др.) — относительные, OK.
- `corepair-server/README.md`, `android/README.md` — внешних GitHub-ссылок на конкретный owner/repo не содержат, OK.
- Workflows не хардкодят owner/repo URL (используют GitHub context/actions) — OK.

## 3) Версии

| Компонент | Версия | Источник | Статус |
|---|---:|---|---|
| Desktop crate | `0.1.0` | `Cargo.toml` | OK |
| CorePair server crate | `0.1.0` | `corepair-server/Cargo.toml` | OK |
| Android app | `versionName 0.1.0` / `versionCode 1` | `android/app/build.gradle.kts` | OK (согласовано с 0.1.0) |
| Server API `/version` + `/health` + MCP | берёт `env!("CARGO_PKG_VERSION")` | `corepair-server/src/routes/*` | OK (источник один — Cargo.toml) |
| MCP protocolVersion | `2024-11-05` | `corepair-server/src/routes/mcp.rs`, `/info` | Отдельная константа протокола; не версия продукта (нормально, но стоит документировать) |

### Замечания
- В CI release артефакты называются `CoreIDE-windows-x64.exe` / `CoreIDE-linux-x64` / `CoreIDE-android-debug.apk` без номера версии в имени файла; версия ожидается из git tag (`v*`). Это приемлемо, но для ручной раздачи вне Releases может теряться контекст версии.
- В `docs/mockup.html` упоминаются `coreide-core v0.1.0`, `coreide-ui v0.1.0` — соответствует номеру 0.1.0, но **не соответствует реальным именам пакетов/структуре** (см. naming).

## 4) Лицензия и метаданные (важно)

| Источник | Значение | Статус |
|---|---|---|
| `LICENSE` | Apache License 2.0 | source of truth (файл присутствует) |
| `README.md` badge | Apache-2.0 | OK к LICENSE |
| `README.md` текст | "Apache-2.0" | OK к LICENSE |
| `Cargo.toml` (root) | `license = "MIT"` | **MISMATCH с LICENSE** |
| `corepair-server/Cargo.toml` | `license = "MIT"` | **MISMATCH с LICENSE** |

Риск: публикация crates/метаданные будут противоречить фактическому LICENSE в репозитории.

## 5) Повреждённые/нечитабельные строки (влияет на консистентность)

- `Cargo.toml` (root) `description = "CoreIDE [повреждено]" ...` — строка повреждена (mojibake), имя/описание продукта в метаданных нечитаемы.
- `README.md` содержит множество повреждённых русских фрагментов (mojibake) рядом с нормальными блоками; местами ломает читаемость названий/разделов.
- `docs/index.html` (текущий файл на диске) имеет повреждённые русские символы в `<title>`/`meta description`/текстах (при проверке через PowerShell видны битые последовательности). При этом ссылки/структура валидны.
- `docs/mockup.html` также содержит повреждённые кириллические строки (комментарии/aria/подписи).

Примечание: часть проблем может быть связана с кодировкой файла/терминала; но `Cargo.toml` description и видимые в README фрагменты выглядят как реальный mojibake в исходнике.

## 6) Рекомендации (без изменений кода)

1. **Привести GitHub-ссылки к одному owner/repo** (по фактическому `origin`): обновить `README.md` clone URL и все ссылки в `docs/index.html` (или наоборот, если канонический репо — Arescoreadmin; но тогда не совпадает текущий origin).
2. **Унифицировать лицензию:** выбрать Apache-2.0 или MIT и синхронизировать `LICENSE`, README badge/текст, оба `Cargo.toml`.
3. **Починить кодировку текстов:** пересохранить README/docs/Cargo description в UTF-8 (без повреждения кириллицы), проверить отображение на GitHub Pages.
4. **Зафиксировать naming-конвенцию в docs:** `CoreIDE` = desktop product/crate, `CorePair` = server/companion ecosystem, `CorePairAndroid`/`com.coreide.corepair` = Android companion (намеренно).
5. **Обновить mockup или пометить как устаревший:** убрать/подписать вымышленные crate names (`coreide-core/ui`) и старые пути, чтобы не расходились с реальной структурой.
6. **(Опционально)** добавить версию в имена release-артефактов или публиковать manifest с версией/sha256 рядом (sha256 уже есть).

## Проверенные команды (read-only)

- `git remote -v`
- чтение: `README.md`, `Cargo.toml`, `corepair-server/Cargo.toml`, `corepair-server/README.md`, `android/README.md`, `android/app/build.gradle.kts`, `android/settings.gradle.kts`, `docs/index.html`, `docs/mockup.html`, `LICENSE`, workflows.
- поиск: `Select-String` по ссылкам/именам/версиям/лицензиям.
