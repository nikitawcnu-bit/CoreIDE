# R3D — Issue templates для CoreIDE

## Контекст репозитория

Репозиторий мультикомпонентный, поэтому шаблоны issues должны сразу маршрутизировать проблему в нужный контур:

- **CoreIDE Desktop** — Rust, `eframe/egui`, редактор/файлы/настройки (`src/`, `crates/`).
- **CorePair Server** — Rust, `axum`, auth/pairing/agents/MCP/mobile web (`corepair-server/`).
- **Android Companion** — Kotlin, Jetpack Compose (`android/`).
- **Docs / Website** — `docs/`, landing/mockup, продуктовая и техническая документация.
- **CI / Release** — GitHub Actions (`.github/workflows/`), сборка/релизы/Pages.

Сейчас в `.github/` есть только workflows (`android.yml`, `pages.yml`, `release.yml`) — issue templates отсутствуют. Это приводит к неполным баг-репортам, смешению разных компонентов в одном issue и ручной триаж-сортировке.

## Цель шаблонов

1. Собирать воспроизводимую информацию с первого сообщения.
2. Сразу определять компонент, платформу и серьёзность.
3. Отделять баги от фич/UX/доков/вопросов поддержки.
4. Не допускать публикации секретов и уязвимостей в публичных issues.

## Рекомендуемая структура `.github/ISSUE_TEMPLATE/`

```text
.github/
  ISSUE_TEMPLATE/
    01-bug-report.yml
    02-feature-request.yml
    03-ux-ui.yml
    04-performance.yml
    05-docs.yml
    06-build-ci-release.yml
    config.yml
```

Дополнительно (вне templates, но связано):
- `SECURITY.md` — политика приватного репорта уязвимостей.
- `CONTRIBUTING.md` — как подготовить минимальный repro/логи/скриншоты.

## Формат: GitHub Issue Forms (YAML)

Использовать **Issue Forms (`.yml`)**, а не markdown templates:
- обязательные поля (`required: true`) уменьшают пустые репорты;
- dropdowns дают единые значения для triage/labels;
- проще автоматически навешивать labels и заголовок.

`config.yml` должен:
- отключать blank issues (`blank_issues_enabled: false`) после стабилизации процесса;
- давать contact links: "Вопрос по использованию / идея на обсуждение" (Discussions, когда появятся), "Security vulnerability" (private advisory / SECURITY.md), "Документация проекта" (`docs/`).

## 1) Bug report (`01-bug-report.yml`)

**Назначение:** дефект в существующем поведении.

**Title prefix:** `[Bug]: `
**Labels:** `type:bug`, `status:needs-triage` (+ компонентный label по выбору)

**Поля:**
- **Компонент** (dropdown, required): `Desktop IDE`, `CorePair Server`, `Mobile Web (/mobile)`, `Android Companion`, `Docs/Website`, `CI/Release`, `Other`.
- **Платформа / окружение** (dropdown, required): `Windows`, `Linux`, `Android`, `Browser (mobile web)`, `GitHub Actions`, `Other`.
- **Версия / коммит** (input, required): тег релиза (`vX.Y.Z`) или SHA; для локальной сборки — ветка/commit.
- **Что произошло** (textarea, required): фактическое поведение.
- **Что ожидалось** (textarea, required): ожидаемое поведение.
- **Шаги воспроизведения** (textarea, required): нумерованный список, минимальный repro.
- **Логи / вывод** (textarea, optional): фрагменты `RUST_LOG`, вывод `cargo run/check`, stack trace, HTTP ответ (без токенов).
- **Скриншот / запись** (textarea, optional).
- **Конфигурация** (textarea, optional): для CorePair — `local` или `supabase` режим, порт, CORS (без секретов); для Android — эмулятор/устройство, URL сервера.
- **Чеклист** (checkboxes, required):
  - проверил(а) на последнем `main` / свежем релизе;
  - убрал(а) секреты/токены/ключи из логов;
  - issue не дублирует существующий (поиск по issues).

**Почему важно для CoreIDE:** баги часто зависят от связки (desktop ↔ CorePair ↔ mobile/Android) и режима auth; без этих полей repro занимает лишние итерации.

## 2) Feature request (`02-feature-request.yml`)

**Назначение:** новая возможность или расширение поведения.

**Title prefix:** `[Feature]: `
**Labels:** `type:feature`, `status:needs-triage`

**Поля:**
- **Компонент** (dropdown, required).
- **Проблема / сценарий пользователя** (textarea, required): какую задачу сейчас неудобно/нельзя решить.
- **Предлагаемое решение** (textarea, required).
- **Альтернативы** (textarea, optional): что уже пробовали/рассматривали.
- **Область влияния** (dropdown multi/select или checkboxes): `UX`, `API`, `Performance`, `Security`, `Compatibility`, `Docs`.
- **Критерии готовности** (textarea, optional): как понять, что фича сделана (acceptance criteria).
- **Готовность помочь** (checkboxes): могу протестировать / могу подготовить PR / могу описать дизайн.

**Примечание:** для крупных фич (LSP, persistence, production auth) шаблон должен ссылать на `docs/PRODUCT_SPEC.md` / `docs/ROADMAP` (когда появится) и просить указать этап MVP/P1/P2.

## 3) UX / UI polish (`03-ux-ui.yml`)

**Назначение:** шероховатости интерфейса, понятность, доступность, визуальная консистентность (не "сломано", а "мешает/неясно").

**Title prefix:** `[UX]: `
**Labels:** `type:ux`, `status:needs-triage`

**Поля:**
- **Поверхность** (dropdown, required): `Desktop editor`, `Desktop settings`, `Desktop explorer/panels`, `Mobile Web`, `Android`, `Website/Landing`, `Docs`.
- **Текущее поведение / фрикция** (textarea, required).
- **Ожидаемое поведение** (textarea, required).
- **Скриншот / видео** (textarea, optional, но рекомендовать).
- **Доступность** (checkboxes): keyboard navigation, contrast/readability, screen reader semantics, touch target size, reduced motion.
- **Влияние** (dropdown): `blocks task`, `annoying`, `minor polish`.

**Почему отдельно от bug:** для CoreIDE много UX-долга (desktop + mobile web + Android), и такие задачи полезно сортировать по поверхности/impact, а не как "сломалось".

## 4) Performance issue (`04-performance.yml`)

**Назначение:** лаги, высокий CPU/RAM, медленный старт/сборка/ответ API.

**Title prefix:** `[Perf]: `
**Labels:** `type:performance`, `status:needs-triage`

**Поля:**
- **Компонент** (dropdown, required).
- **Сценарий** (textarea, required): что делали перед проблемой (открытие большого файла, список агентов, refresh mobile web и т.д.).
- **Симптом** (dropdown): `UI freeze`, `Slow response`, `High CPU`, `High memory`, `Slow build/CI`, `Network latency`.
- **Метрика / наблюдение** (textarea, required): секунды, %, размер файла, число агентов/запросов.
- **Окружение** (textarea, required): ОС/устройство, CPU/RAM, версия приложения/коммит.
- **Профиль/логи** (textarea, optional): `cargo build --release` timing, `RUST_LOG`, browser perf snapshot, Android profiler.

## 5) Docs / content issue (`05-docs.yml`)

**Назначение:** ошибка/пробел в README, docs, landing, примерах API.

**Title prefix:** `[Docs]: `
**Labels:** `type:docs`, `status:needs-triage`

**Поля:**
- **Страница / файл** (input, required): например `README.md`, `docs/COREPAIR.md`, `docs/index.html`.
- **Проблема** (textarea, required): что неточно/устарело/непонятно.
- **Предлагаемая правка** (textarea, optional).
- **Источник истины** (textarea, optional): ссылка на код/endpoint/workflow, подтверждающий корректное поведение.

**Почему важно:** в проекте уже есть расхождения между документами и фактическим поведением; шаблон должен требовать ссылку на источник истины.

## 6) Build / CI / Release (`06-build-ci-release.yml`)

**Назначение:** падения `cargo check/build`, GitHub Actions, упаковка релиза, Pages, Android Gradle.

**Title prefix:** `[CI]: `
**Labels:** `type:ci`, `status:needs-triage`

**Поля:**
- **Workflow / область** (dropdown, required): `release.yml`, `android.yml`, `pages.yml`, `local cargo build/check`, `gradle assembleDebug`, `other`.
- **Где воспроизводится** (dropdown, required): `local`, `GitHub Actions`, `both`.
- **Ссылка на run / лог** (input/textarea, required for CI).
- **Коммит / тег** (input, required).
- **Ошибка** (textarea, required): ключевой фрагмент лога.
- **Ожидаемый результат** (textarea, required).
- **Артефакты** (checkboxes): release binary, Android APK, Pages deploy, checksums.

## Что НЕ делать issue template'ом

- **Security vulnerability** — не публичный шаблон с деталями эксплойта. В `config.yml` дать ссылку на GitHub Private Vulnerability Reporting / `SECURITY.md` (контакт мейнтейнера). Публичный issue — только для низкорисковых hardening-задач без деталей эксплуатации.
- **Вопросы "как запустить"** — направлять в Discussions/README/docs; issue только если это подтверждённый баг/пробел документации.
- **"Support"/account issues с персональными данными** — шаблон должен явно предупреждать не прикладывать email/токены/ключи.

## Рекомендуемые labels (минимальная таксономия)

**Type:** `type:bug`, `type:feature`, `type:ux`, `type:performance`, `type:docs`, `type:ci`, `type:security`.
**Component:** `component:desktop`, `component:corepair`, `component:mobile-web`, `component:android`, `component:docs-site`, `component:ci-release`.
**Status:** `status:needs-triage`, `status:confirmed`, `status:blocked`, `status:needs-info`.
**Priority (опционально):** `prio:p0`, `prio:p1`, `prio:p2`.

Правило: один type + один component + один status. Это позволит фильтровать backlog по реальным контурам репозитория.

## Триаж-поток (рекомендуемый)

1. Авто-лейблы из Issue Form ставят `type:*` + `status:needs-triage`.
2. Мейнтейнер подтверждает компонент/платформу и воспроизводимость.
3. Для бага: `needs-info` (если не хватает repro) или `confirmed`.
4. Для security: перевод в приватный канал, публичный issue очищается/заменяется на task без деталей.
5. Дубли закрывать с ссылкой на канонический issue.

## Минимальный MVP для внедрения (порядок)

1. `config.yml` (выключить blank issues, добавить security/docs links).
2. `01-bug-report.yml` (максимальный эффект).
3. `02-feature-request.yml`.
4. `06-build-ci-release.yml` (часто болит из-за CI/релизов).
5. Остальные шаблоны (`03-05`) после обкатки полей.

## Критерии качества внедрения

- Новый bug issue содержит компонент, платформу, версию, шаги repro и логи/скрин.
- Security/секреты не попадают в публичные issues (есть явная инструкция).
- Триаж занимает меньше времени: по labels видно, что относится к desktop/corepair/android/docs/CI.
- Дубли и "пустые" issues сокращаются.
