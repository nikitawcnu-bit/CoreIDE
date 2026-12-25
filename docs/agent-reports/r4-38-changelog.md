# R4-38 — Changelog (v0.1.0, черновик)

## Задача
Создать честный `docs/CHANGELOG.md` в стиле Keep a Changelog (русский язык) и добавить точечную ссылку на него в `README.md`.

## Что сделано
- Создан `docs/CHANGELOG.md` (Keep a Changelog, SemVer, русский).
- В `README.md` добавлена одна ссылка на `docs/CHANGELOG.md` в секции «Документация» (точечная правка, остальной README не переписывался).

## Затронутые файлы
- `docs/CHANGELOG.md` — **новый файл**.
- `README.md` — добавлена 1 строка (ссылка на changelog).
- `docs/agent-reports/r4-38-changelog.md` — этот отчёт.

## Источники фактов (только подтверждённое)
- `docs/PRODUCT_SPEC.md` (статус/состав продукта, ограничения, критерии MVP).
- `README.md` (текущее описание репозитория/CI/статуса).
- `docs/agent-reports/r4-*.md` (выборочно по областям): `r4-01-liquid-glass-desktop.md`, `r4-07-ci.md`, `r4-20-qa-audit.md`, `r4-23-server-tests.md` + обзор наличия отчётов r4-01..r4-30.
- `git log --oneline -20` (подтверждение раундов/волн и состава последних коммитов).

## Что отражено в CHANGELOG
- Секция `[Unreleased]` / «Запланировано»: только пункты, уже обозначенные как не готовые/план в PRODUCT_SPEC/README (LSP/отладчик/встроенный терминал, персистентность CorePair, production-hardening, реальный realtime WS, глубокая интеграция Desktop↔CorePair, тесты/полировка, поиск по проекту, сетевой auth в desktop).
- Секция `[0.1.0] - Незарелизовано (черновик)`: подтверждённое состояние на 2026-12-25.
  - Desktop CoreIDE (eframe/egui): редактор/вкладки/проводник/открытие-сохранение/dirty/поиск по файлу/палитра/настройки/темы/syntect/word wrap/recent files/нижняя панель (Terminal как подсказка)/локальный account stub; визуальное направление Liquid Glass (по r4-01/r4-02/r4-11/r4-12 и коммитам).
  - CorePair server (axum/tokio): health/info/version/ws stub/mcp JSON-RPC + auth/pairing/agents REST, режимы local/supabase, in-memory состояние; интеграционные тесты API (r4-23).
  - Mobile web: статическая `/mobile` страница, работающая с реальным API.
  - Android companion: Gradle/Kotlin+Compose MVP (подключение, auth, pairing, агенты, DataStore, Retrofit/OkHttp).
  - Сайт/документация: `docs/index.html`, `docs/mockup.html`, спецификация/архитектура/COREPAIR/brand/design system и др.
  - CI: release (Win/Linux + Android debug APK best-effort по tag/manual), Android Debug APK workflow, GitHub Pages deploy, PR/CI workflow (r4-07).

## Ограничения / честные примечания
- В источниках есть противоречие по снимкам состояния: `docs/PRODUCT_SPEC.md` фиксирует, что `cargo check` проходит (root и corepair-server), а QA-аудит `r4-20` (2026-12-25) зафиксировал P1 с ошибками `cargo check` в обоих местах. В changelog это отражено как известная проблема по отчёту r4-20 с оговоркой, что часть пунктов могла быть затронута волной 3 (коммит `395daf9`), но требуется актуальная перепроверка сборкой. Новых проверок сборки в рамках этого задания не выполнялось.
- r4-20 также сообщает о mojibake в user-facing docs/landing/части отчётов и о временных `_tmp_*`/`build_err.txt`; это отмечено в changelog как известная проблема по отчёту (без попытки переписывать чужие файлы).
- Часть r4-отчётов сама содержит повреждённую кодировку (видно по содержимому r4-07/r4-01/r4-20); факты брались осторожно, только где смысл подтверждаем.
- Никакие секреты не добавлялись. Git commit не выполнялся. Код/другие файлы не менялись.
