# R3B — Accessibility (a11y): практичный приоритетный список фиксов

Дата: 2026-04-04  
Область: `src/main.rs` (desktop IDE, egui/eframe), `docs/index.html` (лендинг), `corepair-server/static/mobile.html` (mobile web panel), `android/` (Compose companion).  
Ограничение: отчёт без изменений кода; рекомендации привязаны к текущим файлам.

## Как читать приоритеты

- **P0 (сделать первым)** — блокирует клавиатурных/AT-пользователей или ломает базовую навигацию.
- **P1 (следующий спринт)** — заметно улучшает screen reader/клавиатуру/формы, низкий риск регрессий.
- **P2 (после стабилизации UX)** — контраст, polish, автоматизация, регресс-тесты.

Критерии приёмки для каждого фикса: проверка клавиатурой (Tab/Shift+Tab/Enter/Space/Esc/стрелки), проверка screen reader (NVDA или Narrator для desktop/web, TalkBack для Android), проверка при 200% масштабе/узком экране, отсутствие мыши.

---

## P0 — Блокеры

### 1) Desktop: клавиатурная ловушка в редакторе (Tab)
**Где:** `src/main.rs` — редактор кода: `TextEdit::multiline(...).lock_focus(true)` (~993) и ручная обработка Tab для вставки пробелов при `output.response.has_focus()` (~998-1022).
**Проблема:** Tab — стандартная клавиша перехода фокуса. Текущая логика перехватывает Tab внутри редактора и вставляет пробелы, а `lock_focus(true)` удерживает фокус. Пользователь клавиатуры не может выйти из редактора в боковую панель/кнопки/статусбар без мыши.
**Фикс (практичный):**
- Оставить Tab-вставку как опцию (`settings.tab_inserts_spaces` / режим "Editor tab key"), по умолчанию безопаснее для навигации или с явным переключателем.
- Добавить гарантированный выход: `Esc` снимает фокус с редактора (если не открыт palette/find), `Ctrl+Tab`/`Ctrl+Shift+Tab` уже переключают вкладки — задокументировать в UI.
- Не использовать `lock_focus(true)` без escape-hatch; рассмотреть `lock_focus(false)` или условный lock только во время спец-режимов.
- Проверка: с чистой клавиатуры открыть файл, попасть в редактор, нажать Esc/Shift+Tab — фокус должен уйти на следующий/предыдущий контрол.

### 2) Desktop: доступность для screen reader (egui/AccessKit) не подтверждена
**Где:** `src/main.rs`, `Cargo.toml`/зависимости eframe (проверить при реализации).
**Проблема:** UI построен на immediate-mode egui. Без включённого AccessKit дерево доступности для Narrator/NVDA/VoiceOver может отсутствовать или быть неполным. В коде нет явной настройки accessibility/accesskit.
**Фикс:**
- Проверить, включена ли фича `accesskit` у `eframe/egui` в сборке Windows; включить по умолчанию для desktop.
- Провести smoke-test Narrator (Win): имя окна, кнопки (`New/Open/Save/...`), текстовые поля (`Command`, `Find`, editor), список вкладок/файлов.
- Для кастомных кнопок/иконок давать явные текстовые labels (сейчас в основном текст есть — хорошо); избегать "кнопка без имени".
- Для статусов (`self.status`, счётчик совпадений поиска) обеспечить читаемое текстовое обновление (в egui это обычно через label text; проверить, озвучивается ли).

### 3) Mobile web: отсутствует видимый keyboard focus
**Где:** `corepair-server/static/mobile.html`, CSS.
**Проблема:** Для `input/select/textarea` задан `outline: none` на focus (видимость опирается на border/box-shadow; нужно проверить контраст), а для `.btn`/`.nav-btn` нет `:focus-visible` стиля. При навигации Tab фокус может быть практически невидим.
**Фикс:**
- Добавить единый стиль:
  - `.btn:focus-visible, .nav-btn:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible, a:focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }`
- Не убирать `outline` без замены; если используется box-shadow, обеспечить контраст >= 3:1 к фону.
- Проверка: Tab по всей странице, фокус всегда виден на тёмном glass-фоне.

### 4) Mobile web: навигация вкладок несемантична для AT
**Где:** `corepair-server/static/mobile.html` — `<nav class="nav ...">` с кнопками `.nav-btn` (~738-760) и панели `.panel` (~761+). JS переключает `.active`.
**Проблема:** Кнопки визуально работают как вкладки, но нет `role="tablist"`, `role="tab"`, `aria-selected`, `aria-controls`; панели не имеют `role="tabpanel"`, `aria-labelledby`, `hidden`/управления видимостью для AT. Screen reader не понимает текущую вкладку и связь кнопка→панель.
**Фикс (выбрать один паттерн):**
- **Паттерн Tabs (предпочтительно):** контейнеру `role="tablist"`, кнопкам `role="tab"` + `id` + `aria-controls="tab-*"`, `aria-selected="true/false"`, `tabindex="0/-1"`; панелям `role="tabpanel"` + `id` + `aria-labelledby` + `hidden` (или `aria-hidden`) для неактивных.
- **Либо паттерн Nav:** оставить nav/link semantics, но тогда использовать `aria-current="page"`/`aria-pressed` не подходит; лучше tabs.
- Добавить клавиатурную навигацию стрелками (Left/Right/Home/End) по табам — опционально, но желательно.
- Проверка: NVDA объявляет "вкладка, выбрана, 1 из 5"; переключение меняет selected.

---

## P1 — Высокий приоритет

### 5) Mobile web: отсутствует skip-link и `<main>`
**Где:** `corepair-server/static/mobile.html`.
**Проблема:** Длинная шапка/настройки сервера перед контентом; нет skip-link и явной main-области.
**Фикс:** добавить `<a class="skip-link" href="#main">Перейти к содержимому</a>`, обернуть панели в `<main id="main">`, стилизовать skip-link при `:focus-visible`.

### 6) Mobile web: ошибки/статусы форм не связаны с полями
**Где:** auth/pairing/MCP формы (`#authEmail`, `#authPassword`, `#confirmCodeInput`, MCP args textarea и др.).
**Проблема:** Ошибки показываются в toast/status-box (`pairError`, `pairResult`, `authResult` и т.п.), но не привязаны к полям через `aria-describedby`/`aria-errormessage`; поля не получают `aria-invalid="true"`.
**Фикс:**
- Для каждого поля с валидацией добавить элемент подсказки/ошибки с `id` и связать `aria-describedby`.
- При ошибке: `aria-invalid="true"`, текст ошибки в связанном элементе, фокус на первое невалидное поле.
- Для успешных/нейтральных статус-блоков оставить `aria-live="polite"` (уже есть местами).

### 7) Mobile web: MCP JSON textarea без корректной label-связи
**Где:** JS-рендер MCP tools: создаётся `<label>Аргументы (JSON)</label>` без `for`, рядом `<textarea id="args-...">` (около динамического шаблона tool args).
**Проблема:** Label не привязан программно к textarea.
**Фикс:** проставлять `label.htmlFor = textarea.id` (или оборачивать textarea в label).

### 8) Mobile web: переключатель auto-refresh не озвучивает состояние
**Где:** кнопка `#btnAutoRefresh` ("Автообновление: выкл/вкл").
**Проблема:** Состояние передаётся только текстом; для AT лучше явный `aria-pressed` или роль switch.
**Фикс:** `aria-pressed="false|true"` на кнопке, обновлять вместе с текстом; альтернативно `role="switch"` + `aria-checked`.

### 9) Mobile web: нет поддержки `prefers-reduced-motion`
**Где:** CSS (`transition`, `animation: panelIn`, `toastIn/toastOut`, hover transforms).
**Проблема:** Анимации могут быть неприятны пользователям с vestibular/motion sensitivity.
**Фикс:**
```css
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation: none !important; transition: none !important; scroll-behavior: auto !important; }
}
```

### 10) Android: статус/ошибки не объявляются TalkBack
**Где:** `android/app/src/main/java/com/coreide/corepair/ui/CorePairApp.kt` (блок `state.lastError`, `StatusPill`) и экраны с `state.status`/busy.
**Проблема:** Текст ошибки/статуса меняется визуально, но не помечен как live region.
**Фикс:**
- Для блока ошибки: `Modifier.semantics { liveRegion = LiveRegionMode.Assertive }` (или Polite для не-критичных).
- Для "Working..."/статуса: отдельный live region `Polite`.
- Для `CircularProgressIndicator` добавить `semantics { contentDescription = "Загрузка" }` или рядом текстовый статус.

### 11) Android: валидация полей без `isError`/`supportingText`
**Где:** `Screens.kt` — `OutlinedTextField` для server URL, email, password, device name, platform.
**Проблема:** Ошибки показываются общим текстом, поле не помечено как ошибочное.
**Фикс:** при невалидном вводе выставлять `isError = true`, `supportingText = { Text("...") }`; связывать текст с конкретным полем.

### 12) Android: IME actions и порядок фокуса в формах
**Где:** формы Connect/Account/Pairing.
**Проблема:** Нет `keyboardOptions`/`keyboardActions` (Next/Done/Go), Enter на софт-клавиатуре не ведёт к следующему полю/действию.
**Фикс:**
- Email -> `ImeAction.Next`, Password -> `ImeAction.Done` + `onDone = login/register`.
- URL -> `ImeAction.Go`/Done + connect.
- Добавить `singleLine = true` где уже есть (проверено для основных полей) и `KeyboardType` (уже частично есть).

### 13) Web (лендинг): проверить/зафиксировать кодировку и mojibake
**Где:** `docs/index.html` (footer/текстовые строки), CI/docs pipeline.
**Проблема:** В team notes ранее фиксировался mojibake в footer; для публичной страницы это ломает читаемость и озвучивание.
**Фикс:**
- Прогнать проверку UTF-8 (`file`, поиск битых последовательностей `U+FFFD`, `Рџ`, `вЂ`).
- Добавить простой CI check: HTML валидный UTF-8, нет типичных mojibake-маркеров.
- Не допускать смешения кодировок при авто-генерации.

---

## P2 — Улучшения и контроль качества

### 14) Контраст и цветовая зависимость (все web-поверхности)
**Где:** `docs/index.html` (muted/подписи на glass), `corepair-server/static/mobile.html` (muted, badges, status dots).
**Фикс:**
- Проверить WCAG 2.2 AA: текст 4.5:1, крупный текст/UI-границы 3:1.
- Особенно проверить: `--muted`/`--muted2` на glass-фоне, мелкие подписи 11-13px, badge "warn/bad/ok".
- Не кодировать статус только цветом: текст уже есть (хорошо) — сохранить.

### 15) Desktop: явные имена/подсказки для иконко-подобных контролов
**Где:** `src/main.rs` — кнопки закрытия вкладки `"x"`, `+`, `Up`, `R` и т.п.
**Проблема:** Визуально понятно, но для AT/новых пользователей лучше явная метка.
**Фикс:** оставить текущий текст/tooltip, но унифицировать (`Close tab`, `New tab`, `Refresh explorer`) и убедиться, что tooltip/label доступны для AccessKit. Для чисто декоративных символов — не дублировать шум.

### 16) Desktop: поиск и результаты для AT
**Где:** find bar (`Find`, query field, match count label).
**Проблема:** Счётчик совпадений визуальный; при смене запроса/переходе по совпадениям AT может не объявлять изменение.
**Фикс:** держать match count в отдельном читаемом label рядом с полем (уже есть); при включённом AccessKit проверить live-обновление. При "No matches" не использовать только цвет предупреждения.

### 17) Mobile web: состояние кнопок/процессов
**Где:** кнопки с busy-text (`Проверка...`, `Загрузка...`).
**Фикс:** добавить `aria-busy="true"` на контейнер/кнопку во время операции, `disabled` уже используется (хорошо); для длительных операций обновлять status-box.

### 18) Android: touch target и семантика списков
**Где:** `IconButton` копирования кода, мелкие элементы.
**Фикс:** убедиться, что touch target >= 48dp (IconButton обычно ок). Для карточек агентов сохранить читаемый порядок: имя, статус, метаданные (сейчас `StatusLine` — нормально).

### 19) Лэндинг: внешние ссылки и контекст
**Где:** `docs/index.html`, ссылки GitHub/Releases (`target="_blank"`).
**Фикс:** добавить визуально скрытый текст "(откроется в новой вкладке)" или общий hint в секции; убедиться, что focus ring виден на всех ссылках (в коде `:focus-visible` уже есть — сохранить).

### 20) Процесс/регрессия (минимальный набор)
**Фикс:**
- Web: `axe`/Playwright smoke + ручной Tab-pass по `docs/index.html` и `/mobile`.
- Android: Compose accessibility scanner / TalkBack smoke (Connect, Login, Pairing, Agents).
- Desktop: Windows Narrator smoke + клавиатурный сценарий без мыши (открыть файл, найти, сохранить, переключить вкладку, выйти из редактора).
- Добавить чеклист в release QA: "клавиатура", "screen reader", "масштаб 200%", "контраст", "reduced motion".

---

## Быстрые победы (можно сделать за 1 короткий PR по каждому файлу-владельцу)

1. Mobile web: `:focus-visible` + `prefers-reduced-motion` + skip-link/main.
2. Mobile web: `aria-pressed` для auto-refresh, `for/id` для MCP args textarea.
3. Android: `liveRegion` для ошибки/статуса + `isError/supportingText` для auth/connect.
4. Desktop: документированный/реальный Esc-выход из editor focus + опция Tab-поведения.
5. Docs: UTF-8/mojibake CI check.

## Примечания по рискам

- Не ломать привычку "Tab вставляет отступ" в редакторе: сделать поведение настраиваемым, а не silently удалить.
- Для egui a11y реальность зависит от версии/фич AccessKit; перед обещаниями проверить фактическое дерево доступности.
- Для mobile web не менять визуальный glass-стиль радикально: достаточно фокус-ринга, семантики и контрастных токенов.
