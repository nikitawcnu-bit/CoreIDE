# R4-20 QA Audit (read-only)

**Дата:** 2026-12-25  
**Агент:** r4-20 (subagent, QA-аудитор)  
**Режим:** только чтение/проверки + запись этого отчёта. Код/доки не менялись. Git commit не делался.

## Область проверки

- Mojibake/кракозябры (UTF-8 текст, U+FFFD, типичные последовательности двойной перекодировки).
- Секреты/ключи/токены (Supabase URL/ключи, `sb_*`, JWT, service_role, пароли).
- Битые внутренние ссылки в `docs/*.md` и `README.md`.
- Консистентность названия/репозитория/лицензий.
- Синтаксическая целостность: `cargo check` (root + `corepair-server/`), YAML workflows, баланс тегов `corepair-server/static/mobile.html`.
- Дубли/мусор/временные файлы, TODO/FIXME.
- Доступность/тексты (русский язык, «ИИ-вода» в README/лендинге) — с ограничением из-за mojibake.

---

## P1 (критично)

### P1-1. Широкий mojibake в русскоязычных документах/отчётах/README (user-facing часть затронута)

**Факт:** множество файлов с русским текстом читаются как «кириллическая абракадабра» (признак неверной перекодировки UTF-8/CP1251; символы U+FFFD не обнаружены, но смысл текста потерян). Проверено выборочным чтением первых строк.

**Подтверждённые примеры (чтение файла):**
- `README.md:1-40` — заголовки/описание/ссылки отображаются как `�ॢ��`, `���࠭��...` и т.п., русский текст нечитаем.
- `docs/index.html:6-20` и далее (title/meta/контент) — `CoreIDE - ���⮫쭠� IDE...` (mojibake).
- `docs/mockup.html:1-12` — `<!-- ���㠫�� ����� CoreIDE ... -->` (mojibake).
- `docs/ARCHITECTURE.md:1-3` — `# CoreIDE - ���⥪���`, статусная строка повреждена.
- `docs/PRODUCT_SPEC.md` (в списке сканирования) — русские блоки повреждены (файл в зоне риска; по тому же паттерну).
- `docs/COREPAIR.md:1-3` — описание повреждено.
- `docs/DESIGN_SYSTEM.md:1-3` — описание повреждено.
- `docs/UI_LAYOUT.md`, `docs/EDITOR_UX.md`, `docs/BRAND.md` — попали в скан подозрительных (нужна перекодировка/восстановление).
- `docs/agent-reports/r3-security.md:36-45` — текст требований нечитаем (`� `.env`/ᥪ��� ...`).
- `docs/agent-reports/r4-06-spec-arch.md:1-10` — весь текст отчёта нечитаем.
- `docs/agent-reports/r4-01-liquid-glass-desktop.md:1-3` — заголовок/текст повреждены.
- `docs/agent-reports/r3-qa-smoke.md:1-3` — заголовок повреждён.
- `docs/agent-reports/*` — массово помечены эвристикой подозрительных (большинство r3/r4 отчётов с русским текстом).

**Исключение/контраст:** `docs/TEAM_NOTES.md` (английский) читается нормально.

**Риск:** README и docs/index.html/mockup.html — публичные/пользовательские; смысл продукта и инструкции теряются. Отчёты агентов непригодны как источник контекста.

**Что делать следующей волне:** восстановить исходную кодировку (вероятно UTF-8 текст был сохранён/прочитан как CP1251/ANSI) из git-истории или пересохранить корректно в UTF-8; добавить проверку кодировки в CI/пре-коммит.

### P1-2. `cargo check` не проходит (root и corepair-server)

**Факт (выполнено локально):**

- Root (`D:\Users\wcnu8\Desktop\CoreIDE`, `cargo check`): **FAIL**, exit code 1.
  - `src/main.rs:1646:15` — `error[E0308]: mismatched types` (`blur: spec.blur`, expected `u8`, found `f32`).
  - `src/main.rs:1647:17` — `error[E0308]: mismatched types` (`spread: spec.spread`, expected `u8`, found `f32`).
  - Сообщение компилятора: `could not compile \`coreide\` (bin "coreide") due to 2 previous errors`.

- `corepair-server/` (`D:\Users\wcnu8\Desktop\CoreIDE\corepair-server`, `cargo check`): **FAIL**, exit code 1.
  - `corepair-server/src/routes/mcp.rs:242:14` — `error[E0599]: no method named \`get_agent_by_token\` found for reference \`&AppState\`` (подсказка компилятора: использовать `get_agent`).
  - Сообщение компилятора: `could not compile \`corepair-server\` (bin "corepair-server") due to 1 previous error`.

**Риск:** проект не собирается в текущем состоянии рабочего дерева.

### P1-3. `build_err.txt` — мусорный файл с mojibake в рабочем дереве

**Факт:** `build_err.txt` присутствует в корне (`D:\Users\wcnu8\Desktop\CoreIDE\build_err.txt`, ~20+ строк), содержит вывод сборки с повреждёнными префиксами PowerShell (`��ப�:1 ����:1`) + фрагмент ошибки компиляции. Файл перечислен в `.gitignore` (`.gitignore:10: build_err.txt`), но физически лежит в рабочем каталоге.

**Риск:** шум в рабочем дереве; может случайно попасть в артефакты/обмен. Содержимое — не секрет, но это временный артефакт.

---

## P2 (важно)

### P2-1. Временные `_tmp_*` файлы в корне (неотслеживаемые)

**Факт (`git status --short`):** в корне есть неотслеживаемые временные файлы:
- `?? _tmp_footer.html`
- `?? _tmp_header.html`
- `?? _tmp_mid.txt`
- `?? _tmp_mid2.txt`
- `?? _tmp_mid3.txt`
- `?? _tmp_style.html`
- `?? _tmp_title.txt`

**Риск:** мусор/случайный коммит. Рекомендация: удалить или добавить маску в `.gitignore` (решение — за владельцем, т.к. это изменение вне моего отчёта).

### P2-2. Упоминания секретных имён в документах (не literals, но шум)

**Факт:** поиском по паттернам найдены только имена env/термины, не literal secrets:
- `corepair-server/src/supabase.rs` — использует `SUPABASE_URL`, `SUPABASE_ANON_KEY` / `anon_key` как имена переменных/полей (код конфигурации, без значений).
- `android/.../Models.kt`, `android/.../Screens.kt` — ссылки на `SUPABASE_*` имена полей/конфига.
- `docs/agent-reports/r3-security.md:39,183` и др. отчёты — упоминания `service_role` / `sb_secret` как строк для сканирования (документация). В выводе терминала эти строки отображались повреждённо из-за mojibake файла.
- `android/.../AppViewModel.kt:163,200,260` — `password = ""` / `token = ""` (пустые дефолты, не секреты).

**Проверка literal-секретов:** совпадений по `sb_publishable_`, `sb_secret_`, `eyJhbGci` (JWT literal) в файлах репо (кроме target/.git) не найдено. Реальных значений ключей/токенов не обнаружено.

**Риск:** низкий; но отчёты с mojibake затрудняют security-аудит глазами.

### P2-3. Невозможно полноценно оценить «ИИ-воду»/качество русских текстов из-за mojibake

**Факт:** README/landing содержат русские тексты, но они повреждены кодировкой (P1-1), поэтому содержательная оценка формулировок ограничена.
- Наблюдаемое (англ./структура): в `README.md` есть фраза "This is not an AI concept. It is an early but real implementation..." (это анти-«ИИ-вода», нормально). Остальные русские маркетинговые блоки нечитаемы.
- В `docs/index.html` структура секций присутствует (features/install/docs/cta), но текст mojibake.

**Риск:** нельзя подтвердить отсутствие «воды» в русских формулировках до восстановления кодировки.

---

## P3 (низко / наблюдения)

### P3-1. Внутренние относительные ссылки в `docs/*.md` и `README.md` — явных битых не найдено

**Факт:** автоматическая проверка markdown-ссылок (относительные пути, без http/mailto/#) по `docs/*.md` + `README.md` не выявила отсутствующих файлов-целей.

**Ограничение:** якоря (`#...`) не валидировались; внешние URL не проверялись.

### P3-2. Консистентность имени/репозитория/лицензии — ОК

**Факт:**
- Название продукта используется консистентно: `CoreIDE` (бренд), `coreide` (бинарник/пути) — допустимые формы.
- Варианты `Core IDE` / `core-ide` не найдены (поиск по текстовым файлам).
- Ссылки на репозиторий в README/docs/workflows указывают на `https://github.com/nikitawcnu-bit/CoreIDE` (других slug-ов репозитория не найдено).
- Лицензия: root `Cargo.toml:6` = `license = "Apache-2.0"`; `corepair-server/Cargo.toml:6` = `license = "Apache-2.0"`. Файл `LICENSE` присутствует.

### P3-3. YAML workflows — базовая структура есть; полная YAML-валидация не выполнена

**Факт:** `.github/workflows/` содержит `android.yml` (88 строк), `ci.yml` (80), `pages.yml` (52), `release.yml` (240). Во всех присутствуют корневые ключи `name:`, `on:`, `jobs:`. Полный YAML parse (PyYAML/actionlint) не запускался (инструмент не использовался).

### P3-4. Баланс тегов `corepair-server/static/mobile.html` — ОК (по выборке)

**Факт (подсчёт open/close):** `html 1/1`, `head 1/1`, `body 1/1`, `div 157/157`, `section 5/5`, `style 1/1`, `script 2/2`, `header 1/1`, `nav 1/1`, `button 36/36`. Явного дисбаланса по проверенным тегам нет.

### P3-5. TODO/FIXME в коде не найдены; TODO как статус в отчёте

**Факт:** совпадения `TODO/FIXME` найдены только в `docs/agent-reports/r3f-screenshots-backlog.md` (строки со статусом `TODO` в таблице) и `docs/agent-reports/r3f-website-smoke.md` (чеклист). В исходном коде (`.rs/.kt/.html/.yml/.toml`) TODO/FIXME не обнаружены.

### P3-6. Пустых отчётов/явных пустых temp-файлов не найдено

**Факт:** пустых/почти пустых файлов в `docs/agent-reports/` не обнаружено; типовых `*.tmp/*.bak/*.swp/*~/*.orig` вне target/.git не найдено.

---

## Сводка для следующей волны (приоритет)

1. **P1-1** Восстановить кодировку русских docs/README/landing/reports (UTF-8) — минимум `README.md`, `docs/index.html`, `docs/mockup.html`, ключевые `docs/*.md`.
2. **P1-2** Починить компиляцию: `src/main.rs:1646-1647` (тип `blur/spread`), `corepair-server/src/routes/mcp.rs:242` (`get_agent_by_token` -> существующий метод).
3. **P1-3/P2-1** Убрать из рабочего дерева `_tmp_*` и `build_err.txt` (или подтвердить игнор/удаление).
4. После восстановления кодировки — повторить проверку «ИИ-воды»/якорей/текстов.
