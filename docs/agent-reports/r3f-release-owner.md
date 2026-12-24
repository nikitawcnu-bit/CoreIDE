# Роль и чеклист Release Owner (CoreIDE)

Дата: 2026-12-24  
Статус: рабочий шаблон для релизов CoreIDE (desktop + CorePair + mobile web + Android companion + docs)  
Основание: текущее состояние репозитория (`Cargo.toml`, `corepair-server/`, `android/`, `docs/`, `.github/workflows/release.yml|android.yml|pages.yml`) и отчёты `r3-release.md`, `r3d-release-mini.md`, `release.md`.

## 1. Назначение роли

**Release Owner** — один ответственный человек, который координирует выпуск и принимает финальное решение **Go / No-Go**.  
Release Owner не обязан выполнять всю работу лично, но обязан убедиться, что проверки выполнены, риски зафиксированы, а опубликованные артефакты соответствуют заявленному содержимому.

## 2. Зона ответственности

В релиз CoreIDE обычно входят (если не помечены как N/A заранее):

- **Desktop (Windows/Linux):** бинарники `CoreIDE-windows-x64.exe`, `CoreIDE-linux-x64` (+ SHA256).
- **CorePair server:** работоспособность HTTP/MCP/pairing/auth, корректность документации и ограничений.
- **Mobile web:** страница `/mobile`, обслуживаемая CorePair server.
- **Android companion:** debug APK `CoreIDE-android-debug.apk` (или подписанный release, если релиз production-уровня).
- **Docs/Pages:** `docs/index.html` и ключевая документация соответствуют фактическому состоянию.
- **Релизные коммуникации:** release notes, known limitations, ссылки, checksums.

## 3. Что Release Owner делает (обязанности)

### До релиза (планирование и подготовка)
- Определяет **объём релиза**: что входит (desktop/server/mobile/android/docs), что не входит.
- Фиксирует **целевой тег/версию** (`vX.Y.Z` или pre-release) и критерии готовности.
- Проверяет синхронность версий/ожиданий: `Cargo.toml` (coreide/corepair-server), `android` (`versionName/versionCode` при Android-релизе), release notes.
- Назначает ответственных за smoke-проверки (desktop/server/mobile/android/docs).
- Собирает список известных ограничений, которые должны быть явно указаны в release notes.

### Во время релиза (контроль и решение)
- Подтверждает, что обязательные CI-checks зелёные (или зафиксирован осознанный waiver).
- Проверяет, что нужные артефакты собраны, имеют корректные имена и опубликованы.
- Проверяет SHA256/checksums и базовую установку/запуск на чистом окружении (минимум по целевым платформам).
- Принимает решение **Go/No-Go** и документирует причину.
- Публикует/утверждает release notes (что нового, как запустить, ограничения, безопасность).

### После релиза (закрытие)
- Проверяет ссылки в GitHub Release/Pages/README.
- Фиксирует итог: выпущено/отложено, список проблем, owner и срок для follow-up.
- Если релиз отложен или сломан: инициирует hotfix/pre-release повтор, не скрывает ограничения.

## 4. Чеклист Release Owner

### A. Pre-flight (за 1–2 дня / до тега)

**Объём и риск**
- [ ] Определён тип релиза: `preview/pre-release` или `stable`.
- [ ] Состав релиза зафиксирован (desktop/server/mobile/android/docs) + пометки N/A.
- [ ] Есть список изменений (changelog/release notes draft) без преувеличений.
- [ ] Известные ограничения выписаны явно (см. раздел 6).

**Качество и сборка**
- [ ] Локально/в CI проходят базовые проверки для затронутых компонентов (минимум: `cargo check/build` для desktop и `corepair-server`).
- [ ] Нет блокирующих ошибок компиляции (учтён исторический риск десинхронизации `src/main.rs` / `corepair-server`).
- [ ] Нет незакоммиченных/случайных артефактов в пакете релиза (`target/`, локальные логи, временные файлы).
- [ ] Секреты не попали в репозиторий/артефакты/скриншоты (`.env`, токены, Supabase keys, session tokens).

**Документация**
- [ ] `README.md` и `docs/index.html` не обещают несуществующие функции.
- [ ] `docs/COREPAIR.md` / `corepair-server/README.md` соответствуют фактическим endpoints и режимам auth.
- [ ] Если включён Supabase-mode, задокументированы `SUPABASE_URL` / `SUPABASE_ANON_KEY` и ожидания.
- [ ] Если Android включён, задокументирован URL для эмулятора (`http://10.0.2.2:8787`) и LAN-устройства.

### B. Release candidate (день релиза, до публикации)

**CI / артефакты**
- [ ] Тег/коммит релиза определён однозначно.
- [ ] Workflow `release.yml` завершился успешно для обязательных desktop job'ов.
- [ ] Android debug APK собран (или помечен как unavailable/optional — осознанно).
- [ ] Артефакты скачаны из CI (не «у меня локально собрались»).
- [ ] Имена файлов корректны: `CoreIDE-windows-x64.exe`, `CoreIDE-linux-x64`, `CoreIDE-android-debug.apk` (если есть).
- [ ] SHA256 совпадают с опубликованными/приложенными checksum-файлами.

**Smoke (минимум)**
- [ ] Windows: exe запускается на чистой машине, открытие/редактирование/сохранение файла работает, нет критического crash.
- [ ] Linux: бинарник запускается на заявленном окружении (напр. Ubuntu runner-база), базовый сценарий open/edit/save работает.
- [ ] CorePair: `/health` и `/info` отвечают; `/mobile` открывается.
- [ ] MCP: `initialize`, `tools/list`, `tools/call ping` проходят (минимум локально).
- [ ] Pairing/auth базовый сценарий проходит (local mode минимум; supabase — если заявлен в релиз).
- [ ] Android (если входит): APK устанавливается, подключается к CorePair, login/pairing/agents работают.

**Release notes**
- [ ] Есть раздел «Что нового».
- [ ] Есть раздел «Как запустить / установить».
- [ ] Есть раздел «Известные ограничения» (честно).
- [ ] Есть раздел «Артефакты и checksums».
- [ ] Указаны платформы/окружение, на чём проверено.

### C. Публикация (Go/No-Go)

**Go только если:**
- [ ] Обязательные артефакты присутствуют и проверены.
- [ ] Критические сценарии (запуск + open/edit/save для desktop; /health+/mobile для CorePair) проходят.
- [ ] Нет утечки секретов и нет критического data-loss/crash в основном сценарии.
- [ ] Ограничения безопасности/хранения явно указаны в notes.

**No-Go если:**
- Не собирается/не запускается desktop на целевой ОС.
- Артефакт повреждён, hash не совпадает, или опубликован не тот файл.
- Основной сценарий падает (crash/data loss).
- Релиз скрывает критические ограничения (in-memory, auth stub, CORS/cleartext и т.п.).

### D. Post-release (в течение 24 часов)

- [ ] Ссылки на релиз/артефакты/Pages проверены вручную.
- [ ] Скачивание и hash ещё раз подтверждены (хотя бы одна платформа).
- [ ] Зафиксирован итог в `docs/TEAM_NOTES.md` (что выпущено, что не вошло, known issues).
- [ ] Созданы follow-up задачи на найденные дефекты (owner + приоритет).
- [ ] Если найден критический дефект — принято решение: hotfix / yanked notes / pre-release warning.

## 5. Матрица ответственности (быстрая RACI)

| Область | Release Owner | Технический владелец области | QA/Smoke |
|---|---:|---:|---:|
| Решение Go/No-Go | A/R | C | C |
| Desktop build/smoke | A | R | R |
| CorePair API/MCP smoke | A | R | R |
| Mobile web `/mobile` | A | R | R |
| Android APK/install smoke | A | R | R |
| Docs/Pages/Release notes | A/R | C | C |
| Публикация артефактов/тега | A/R | C | I |

`A` — accountable, `R` — responsible, `C` — consulted, `I` — informed.

## 6. Обязательные оговорки для release notes (актуально для текущего MVP)

Включать в notes, если это всё ещё правда на момент релиза:

- CorePair хранит данные **in-memory** (рестарт очищает состояние).
- Local auth — режим разработки/заглушка, не production security-модель.
- CORS по умолчанию может быть permissive (dev-friendly) — не для публичного production без настройки.
- `/ws` — stub/ограниченная realtime-готовность (если не реализовано иначе).
- Android сборка в CI может быть debug/unsigned; cleartext допустим для локальной разработки.
- Desktop бинарники могут быть неподписаны (Windows SmartScreen warning возможен).

## 7. Мини-шаблон записи решения Release Owner

```md
### Release decision
- Version/Tag:
- Date:
- Owner:
- Scope: desktop [ ] corepair [ ] mobile-web [ ] android [ ] docs [ ]
- CI: green / green-with-waiver / red
- Smoke: pass / pass-with-issues / fail
- Decision: GO / NO-GO
- Known limitations:
- Follow-ups:
```

## 8. Практические заметки для этого репозитория

- `release.yml` триггерится по тегу `v*` и вручную (`workflow_dispatch`), но публикация GitHub Release привязана к tag-ref (manual run может дать артефакты без release) — это нужно учитывать в плане релиза.
- Android в release pipeline помечен как optional (`continue-on-error`) — это ускоряет desktop preview, но требует явного решения: включать APK в релиз или нет.
- Для Linux/Windows smoke использовать артефакты из CI на чистом окружении; не считать локальную сборку достаточным доказательством.
- При любом расхождении документации и фактического поведения приоритет у честного release notes + фиксации в TEAM_NOTES.