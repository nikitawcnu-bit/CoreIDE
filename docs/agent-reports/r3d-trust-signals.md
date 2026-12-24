# R3D — Сигналы доверия для сайта / README

**Дата:** 2026-12-24  
**Область:** доверие пользователя/контрибьютора к CoreIDE на основе публичных артефактов (README, сайт, docs, CI, метаданные пакетов).  
**Ограничение:** только анализ и документирование; код не менялся.

## Что проверено

- `README.md` (главная посадочная страница репозитория)
- `LICENSE`, `Cargo.toml`, `corepair-server/Cargo.toml`
- `docs/index.html`, `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/COREPAIR.md`, `docs/TEAM_NOTES.md`
- `.github/workflows/release.yml`, `android.yml`, `pages.yml`
- `docs/agent-reports/roadmap.md`, `docs/agent-reports/release.md` (существующие планы)

---

## 1. Релизы

### Текущее состояние (как есть)

- В репозитории есть workflow публикации релизов: `.github/workflows/release.yml` (триггеры: тег `v*` и `workflow_dispatch`).
- Workflow собирает desktop-артефакты для Windows (`x86_64-pc-windows-msvc`) и Linux (`x86_64-unknown-linux-gnu`), использует `--locked`, кэш Rust, таймауты, проверку наличия бинарника.
- В README есть кнопка/ссылка на Releases (`https://github.com/nikitawcnu-bit/CoreIDE/releases`).
- В `Cargo.toml` версия проекта: `0.1.0`; в `corepair-server/Cargo.toml`: `0.1.0`.
- Публичных признаков оформленного release-процесса (changelog, release notes шаблон, checksums, подписи) в репозитории не видно.

### Риски для доверия

- Пользователь не понимает, есть ли **стабильная версия для скачивания** или только сборка из исходников.
- Без checksums/подписей нельзя быстро проверить целостность бинарников.
- Без changelog непонятно, что изменилось и безопасно ли обновляться.
- `workflow_dispatch` собирает артефакты, но публикация gated на теги — это нормально, но должно быть явно описано.

### Рекомендации (сигналы доверия)

| Сигнал | Что сделать | Где показать |
|---|---|---|
| Явный статус релизов | Бейдж/текст: «Pre-release / нет стабильных релизов» или актуальная версия | README (верх), сайт hero |
| Семантическое версионирование | Зафиксировать SemVer и правила bump (`0.x` = нестабильно) | README + `CONTRIBUTING.md` |
| GitHub Releases как источник истины | Публиковать каждый релиз через tag `vX.Y.Z`, не вручную | README, сайт Download |
| Release notes | Шаблон: что нового, breaking changes, known issues, миграция | `.github/release.yml` / шаблон |
| Changelog | `CHANGELOG.md` (Keep a Changelog) | корень репо + ссылка в README |
| Checksums | Публиковать `SHA256SUMS` рядом с артефактами | GitHub Release assets |
| Подпись/attestation (по возможности) | Sigstore/cosign или GitHub artifact attestations | Release notes / CI |
| Матрица платформ | Таблица «платформа / артефакт / статус / как запустить» | README + сайт |
| Дата последнего релиза | Автоматический бейдж GitHub release date | README |

**Минимальный MVP для доверия:** первый tagged pre-release (`v0.1.0-alpha`) + короткие release notes + SHA256 + явная пометка «нестабильно».

---

## 2. Лицензия

### Текущее состояние (как есть)

- Файл `LICENSE` в корне содержит текст **Apache License 2.0**.
- README бейдж: `License-Apache--2.0`.
- `docs/index.html` (сайт) в футере указывает: «Лицензия: Apache-2.0».
- **Несоответствие:** `Cargo.toml` (desktop crate) содержит `license = "MIT"`.
- `corepair-server/Cargo.toml` поля `license` не содержит (не критично, но лучше явно указать).
- В README в секции «Лицензия» написано: «Apache-2.0 (если не указано иное в конкретных поддиректориях/файлах)» — это хорошая формулировка.

### Риски для доверия

- Противоречие `Apache-2.0` (LICENSE/README/сайт) vs `MIT` (`Cargo.toml`) — **красный флаг** для пользователей и компаний: непонятно, на каких условиях можно использовать код.
- Автоматические сканеры лицензий (crates.io metadata, SBOM, compliance tools) увидят MIT из Cargo metadata.
- Отсутствие явной лицензии у `corepair-server` создаёт двусмысленность для серверного компонента.

### Рекомендации

1. **Срочно устранить расхождение** (решение принимает владелец проекта): выбрать одну лицензию и синхронизировать `LICENSE`, `Cargo.toml`, `corepair-server/Cargo.toml`, README badge/текст, сайт.
2. Добавить `license = "Apache-2.0"` (или выбранное значение SPDX) в `corepair-server/Cargo.toml`.
3. Если есть сторонние ассеты/шрифты/иконки — добавить `NOTICE` или раздел «Third-party notices».
4. Для сайта/доков (если нужно отдельно) явно указать лицензию контента (обычно достаточно общей).
5. Добавить badge с лицензией, ведущий на файл `LICENSE` (в README уже есть, но лучше чтобы вёл на `./LICENSE`).

**Сигнал доверия:** единая, машинно-читаемая лицензия во всех метаданных.

---

## 3. Roadmap

### Текущее состояние (как есть)

- В README есть секция «Roadmap» с 4 фазами (Фундамент / CorePair / Android / Полировка) — кратко и понятно.
- В `docs/PRODUCT_SPEC.md` есть фазы MVP/Beta/1.0.
- В `docs/agent-reports/roadmap.md` есть детальный план P0–P3 с критериями готовности.
- На сайте (`docs/index.html`) есть блок roadmap (судя по структуре landing).

### Риски для доверия

- Несколько roadmap в разных местах могут расходиться по приоритетам/терминам.
- Нет дат/горизонтов (даже примерных) и нет статусов «сделано / в работе / дальше».
- Не видно, что уже реализовано vs обещано (кроме текстового статуса в README).

### Рекомендации

| Сигнал | Что сделать | Где показать |
|---|---|---|
| Один канонический roadmap | Выбрать источник истины (например `docs/ROADMAP.md` или GitHub Projects) | Ссылка из README и сайта |
| Статусы пунктов | Маркировка: ✅ done / 🚧 in progress / 📌 planned / 🧪 experiment | README/roadmap |
| Привязка к релизам | Группировать по milestone (`v0.1`, `v0.2`, ...) | GitHub Milestones |
| «Сейчас фокус» | 3–5 пунктов текущего фокуса + дата обновления | верх README / сайт |
| Что НЕ входит в MVP | Явный non-goals список (снижает ложные ожидания) | README / PRODUCT_SPEC |
| История изменений roadmap | Дата последнего обновления roadmap | в документе |

**Практический шаг:** вынести краткий публичный roadmap в `docs/ROADMAP.md` (или в README), а детальный `agent-reports/roadmap.md` оставить как внутренний план.

---

## 4. Статус проекта

### Текущее состояние (как есть)

- README честно говорит: «Проект в активной разработке» и перечисляет, что уже есть / что не доведено.
- Есть бейджи: Rust version, Desktop stack, Platforms, License.
- Есть ссылки на docs/spec/architecture/COREPAIR/team notes.
- Есть CI workflows: `release.yml`, `android.yml`, `pages.yml`.
- README содержит предупреждение о нестабильности после обновлений зависимостей.

### Риски для доверия

- Нет CI-бейджей (build/release/pages/android) — непонятно, собирается ли проект сейчас.
- Нет явного уровня зрелости (prototype / alpha / beta / stable).
- Нет «Known issues» / «Supported platforms» с реальным статусом (работает/собирается/экспериментально).
- Нет контакта/канала обратной связи (issues/discussions/telegram) кроме неявного GitHub.
- В кодовой базе есть признаки рассинхрона (например, лицензия в Cargo.toml) — без видимого статуса качества это снижает доверие.

### Рекомендации

| Сигнал | Что сделать | Пример |
|---|---|---|
| Badge зрелости | Явный бейдж `status: prototype/alpha` | README верх |
| CI badges | Бейджи на workflows (build/release/pages/android) | README верх |
| Поддерживаемые платформы | Таблица: Windows/Linux/Android — build/run/status | README |
| Known limitations | 5–7 честных ограничений (LSP нет, CorePair in-memory, и т.д.) | README |
| Security policy | `SECURITY.md` — как сообщить об уязвимости | корень + GitHub Security tab |
| Contributing guide | `CONTRIBUTING.md` — как собрать, стиль PR, что не ломать | корень |
| Code of Conduct | `CODE_OF_CONDUCT.md` для внешних контрибьюторов | корень |
| Issue templates | Bug report / feature request / build problem | `.github/ISSUE_TEMPLATE/` |
| Статус компонентов | Таблица статуса по компонентам (уже частично есть) — добавить колонку «проверено»/дата | README |
| Demo/скриншоты | Актуальные скриншоты desktop/mobile с датой | README + сайт |

---

## 5. Быстрые дополнительные сигналы (низкая стоимость)

- **`SECURITY.md`**: отдельно отметить, что local-режим и pairing без auth — dev-only (сейчас это видно из аудитов, но не из корня репо).
- **`CONTRIBUTING.md`**: команды проверки (`cargo check`, `cargo build --release`, `cd corepair-server && cargo check`, `gradle assembleDebug`).
- **Версия в UI/About**: показывать версию приложения, commit/build date (для репортов багов).
- **Reproducible build notes**: Rust toolchain version, `--locked`, target triple.
- **Единый источник версий**: согласовать версии desktop/server/android перед релизом.
- **Ссылка на лицензию в сайте** должна вести на файл в репозитории/доках, а не только текст.

---

## 6. Приоритетный чек-лист (README / сайт)

### P0 (доверие сразу)

- [ ] Исправить несоответствие лицензии: `Cargo.toml` (MIT) vs `LICENSE` (Apache-2.0).
- [ ] Добавить явный статус зрелости: `Prototype / Alpha`, не production-ready.
- [ ] Добавить таблицу «Что работает сейчас» с честными статусами.
- [ ] Добавить секцию «Known limitations / Security notes» (in-memory, local auth, pairing risks).
- [ ] Добавить CI badges (хотя бы Pages/Release workflow).

### P1 (готовность к первым пользователям)

- [ ] Опубликовать первый pre-release с changelog и SHA256.
- [ ] Добавить `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`.
- [ ] Вынести канонический `ROADMAP.md` и ссылаться на него из README/сайта.
- [ ] Добавить скриншоты/короткий demo GIF с датой.

### P2 (зрелость)

- [ ] Artifact attestations / подписи релизов.
- [ ] Issue templates и triage labels.
- [ ] Публичный backlog/milestones.
- [ ] Политика поддержки версий/платформ.

---

## Итоговая оценка (коротко)

Сильные стороны уже есть: понятный README, честный статус разработки, наличие LICENSE, docs/spec/architecture, CI workflows, разделение компонентов. 

Главные пробелы доверия: **расхождение лицензии в метаданных**, отсутствие оформленных релизов/checksums, нет канонического публичного roadmap со статусами/датами, нет CI badges и security/contributing policy в корне.

## TEAM_NOTES

- Создан отчёт `docs/agent-reports/r3d-trust-signals.md` (RU) по сигналам доверия для README/сайта: релизы, лицензия, roadmap, статус + чек-лист P0/P1/P2.
- Зафиксировано критичное несоответствие лицензии: `LICENSE`/README/сайт = Apache-2.0, но `Cargo.toml` = MIT; `corepair-server/Cargo.toml` без поля license.
- Код не менялся; git-команды не выполнялись.
