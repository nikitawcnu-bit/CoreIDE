# R3B — UX/IA настроек CoreIDE

**Дата:** 2026-12-24  
**Автор:** subagent (r3b-settings-ux)  
**Статус:** proposal (без изменений кода)  
**Основано на:** `src/main.rs` (Settings/Account/SidebarTab/command palette), `docs/PRODUCT_SPEC.md`, `docs/UI_LAYOUT.md`, `docs/DESIGN_SYSTEM.md`, `docs/EDITOR_UX.md`, `docs/BRAND.md`, `docs/ARCHITECTURE.md`

## 1. Цель

Спроектировать понятную, быструю и масштабируемую систему настроек CoreIDE, которая:
- соответствует принципам бренда: **скорость, фокус, keyboard-first, минимум шума**;
- не превращает MVP в «комбайн настроек»;
- честно разделяет локальные настройки IDE, настройки аккаунта и (позже) настройки CorePair/устройств;
- позволяет добавлять новые параметры без ломки навигации и без перегруза UI.

## 2. Текущее состояние (по коду)

### 2.1 Что уже есть

- **Модель настроек** (`Settings` в `src/main.rs`): `seed_color`, `dark_mode`, `font_size`, `line_numbers`, `word_wrap`, `tab_size`, `show_sidebar`, `show_bottom_panel`, `auto_detect_language`, `recent_files`, `account`.
- **Аккаунт** (`AccountState`, локальный placeholder): `signed_in`, `email`, `display_name`, `status`, `last_sync`.
- **Хранение:** JSON в `%APPDATA%/CoreIDE/settings.json` (Windows) / `$HOME/.coreide/settings.json`; автосохранение с debounce (`800ms`), ручное сохранение кнопкой.
- **Точки входа:** кнопки `Settings`/`Account` в top bar, вкладки `Settings`/`Account` в sidebar, команды command palette (`Open settings`, `Open account`, `Sync account`), shortcut `Ctrl+,`.
- **UI:** настройки отрисованы как панель внутри sidebar (`Appearance`, `Editor` + блок с путём файла и подсказкой по шорткатам). Аккаунт — отдельная вкладка sidebar.
- **Поведение:** изменение большинства полей помечает настройки грязными (`mark_settings_dirty`), тема пересчитывается из seed; reset сбрасывает настройки, но сохраняет `account` и `recent_files`.

### 2.2 Наблюдаемые UX/IA-ограничения

1. **Смешение уровней навигации.** Settings/Account живут в том же sidebar, что и Explorer. Это конкурирует за пространство с основной задачей (файлы/проект) и плохо масштабируется.
2. **Нет информационной архитектуры.** Сейчас 2 блока (`Appearance`, `Editor`) — для MVP ок, но нет категорий для клавиатуры, поиска, терминала, языка, интеграций, приватности.
3. **Слабая обнаруживаемость и адресуемость.** Нельзя сослаться на конкретный раздел («Keyboard > Search»), нет поиска по настройкам, нет якорей/хлебных крошек.
4. **Смешение «настроек приложения» и «состояния аккаунта».** `AccountState` хранится внутри settings, но по UX это отдельная доменная область (профиль/сессия/синк/устройства).
5. **Опасные/глобальные действия рядом с обычными.** `Reset` находится рядом с `Save settings`; подтверждения/объяснения последствий минимальны.
6. **Нет модели областей действия (scope).** Все настройки фактически глобальные; нет разделения User / Workspace / Project / Session.
7. **Ограниченная доступность.** Sidebar-панель не даёт чёткой структуры для screen reader/keyboard-навигации по разделам; shortcuts перечислены текстом, но не управляются.
8. **Масштабирование под CorePair рискованно.** При добавлении pairing/устройств/агентов/MCP sidebar превратится в длинный список несвязанных форм.

## 3. Принципы UX для настроек CoreIDE

1. **Settings are secondary, editing is primary.** Настройки открываются поверх контекста, но не ломают рабочий поток.
2. **Fast path first.** Частые действия доступны через `Ctrl+,`, command palette и поиск по настройкам.
3. **Plain language.** Названия параметров — по задаче пользователя («Размер шрифта», «Перенос строк»), без внутренних терминов.
4. **Safe by default.** Деструктивные действия (reset, sign out, revoke device) — с подтверждением и понятным эффектом.
5. **Local-first transparency.** Всегда видно, где хранится настройка (локально/в аккаунте/на сервере) и синхронизируется ли она.
6. **Progressive disclosure.** MVP показывает базовые параметры; продвинутые скрыты под «Advanced».
7. **No dead controls.** Если бэкенда нет (аккаунт/sync), UI помечает это как `Local only`/`Coming soon` и не имитирует реальную облачную функцию.

## 4. Предлагаемая информационная архитектура

### 4.1 Верхний уровень (IA)

**A. Настройки приложения (Settings)** — локальные предпочтения IDE.  
**B. Аккаунт и синхронизация (Account)** — профиль, вход, синхронизация, устройства (CorePair).  
**C. Управление командой/шорткатами (Keyboard Shortcuts)** — отдельная поверхность, но связанная с Settings.

Это три связанные поверхности, а не три случайные вкладки sidebar.

### 4.2 Навигационная модель

**MVP (desktop):** отдельная страница настроек (Settings Page) в editor area / overlay route, открываемая поверх текущего workspace.
- `Ctrl+,` → открывает Settings Page (последний раздел).
- `Ctrl+Shift+P` → `Open Settings`, `Open Keyboard Shortcuts`, `Open Account`.
- `Esc` → закрыть Settings Page и вернуть фокус в редактор.
- Sidebar **не** используется как основной контейнер настроек (Explorer остаётся навигацией по проекту).

**Почему не sidebar:** sidebar слишком узкий для форм/описаний/поиска и конфликтует с файловым деревом.  
**Почему не modal-only:** настроек со временем будет больше, чем помещается в модалку без прокрутки-хаоса.

**Альтернатива (позже):** modal quick-settings для 5–7 частых toggles, но с ссылкой «Открыть все настройки».

### 4.3 Структура страницы настроек

Макет (desktop):

```
┌ Settings ──────────────────────────────────────────────── [×] ┐
│ [Search settings…                          ]  User  Workspace │
│ ──────────────────────────────────────────────────────────── │
│  Appearance        │  Appearance                              │
│  Editor            │  Theme mode: [Dark ▼]                    │
│  Files & Workspace │  Accent/seed color: [●]                  │
│  Terminal & Run    │  UI density: [Compact ▼] (Later)         │
│  Keyboard          │                                           │
│  Search            │  Editor                                   │
│  Account & Sync    │  Font size: [14]                          │
│  CorePair Devices  │  Tab size:  [4]                           │
│  Privacy & Data    │  [x] Line numbers                         │
│  Advanced          │  [ ] Word wrap                            │
│  About             │  [x] Auto-detect language                 │
│                    │                                           │
│                    │  Reset section / Reset all (safe)         │
└──────────────────────────────────────────────────────────────┘
```

- Левая колонка: категории (фиксированная, 200–240px).
- Верх: поиск + scope switch (`User` / `Workspace`, когда появится).
- Правая колонка: сгруппированные секции с короткими описаниями.
- Внизу/вверху справа: контекстные действия (`Reset section`, `Open settings.json`, `Copy diagnostics` — по ситуации).

## 5. Категории и содержимое (предложение)

### 5.1 MVP (сейчас/ближайший шаг)

#### Appearance
- Theme mode: Dark / Light / System (System — позже).
- Accent seed color (существующее).
- Show sidebar (перенести из настроек в View, но оставить дубль в Settings как discoverability).
- Show bottom panel (аналогично).

#### Editor
- Font size (существующее).
- Tab size (существующее).
- Line numbers (существующее).
- Word wrap (существующее).
- Auto-detect language (существующее).
- Autosave: Off / After delay (существующий debounce сделать явной настройкой, позже).

#### Files & Workspace
- Recent files: limit / clear recent (без удаления файлов).
- Default open behavior (Later).
- Exclude patterns for search/indexing (Later).

#### Keyboard
- Ссылка на Keyboard Shortcuts editor.
- Базовые привязки (read-only список в MVP) + «Open keybindings.json» (Later).

#### Account & Sync (local-first)
- Статус: `Local only` / `Signed in`.
- Email/display name (только если реально используется).
- Sign in / Sign out.
- Sync now (только когда есть реальный backend; иначе скрыть или disabled с пояснением).
- Data scope: что синхронизируется.

#### Privacy & Data
- Где хранятся settings (`settings.json`) — уже есть, оставить.
- Telemetry: Off by default (если когда-либо появится).
- Clear local cache/recent (безопасные действия).

#### About
- Version, build, OS, links to docs/issues.

### 5.2 Later (после MVP)

- **Terminal & Run:** shell по умолчанию, cwd, env profiles, confirm before run.
- **Search:** case sensitivity defaults, exclude globs, max results.
- **CorePair Devices:** список устройств, pairing, revoke, last seen, trust level.
- **Agents/MCP:** разрешённые tools, audit log, ограничения по каталогам/командам.
- **Language/Formatting:** per-language overrides, format on save (только с реальным formatter pipeline).
- **Advanced:** JSON editor настроек, experimental flags (скрыто по умолчанию).

## 6. Модель данных и поведения (UX-правила)

### 6.1 Scope (область действия)

| Scope | Где хранится | Пример | Приоритет |
|---|---|---|---|
| User (global) | `settings.json` | тема, размер шрифта | базовый |
| Workspace | `.coreide/settings.json` (Later) | tab size, exclude patterns | выше User |
| Session (runtime) | память | временный фильтр поиска | не persist |

**MVP:** только User scope. Но UI-тексты и структура должны быть готовы к появлению Workspace scope (переключатель в header можно скрыть до реализации).

### 6.2 Сохранение

- **Автосохранение** — оставить (соответствует «быстро/без лишних шагов»).
- Показывать ненавязчивый статус: `Saved locally` / `Saving…` / `Save failed`.
- Для полей ввода (email/name) — debounce + blur-save.
- Кнопка `Save settings` в MVP можно оставить как явный fallback, но не делать основным путём.

### 6.3 Reset / destructive actions

- `Reset section` (точечно) предпочтительнее общего reset.
- `Reset all settings` — только через confirm dialog с перечислением последствий.
- `Reset` не должен трогать: аккаунт-сессию (если есть), recent files (опционально отдельно), пользовательские файлы проекта.
- Для аккаунта: `Sign out` и `Revoke device` — отдельные подтверждаемые действия.

### 6.4 Поиск по настройкам

Обязательный элемент для масштабирования (даже простой локальный индекс).
- Поиск по названию, описанию и синонимам (напр. «theme», «тема», «dark», «шрифт»).
- Результат ведёт в категорию и подсвечивает поле.
- Пустой результат: честное сообщение + подсказка («Попробуйте: font, theme, tab»).

### 6.5 Импорт/экспорт

- MVP: показать путь к `settings.json` (уже есть) + команда `Open settings file`.
- Later: `Export settings`, `Import settings`, `Open settings folder`, `Copy settings as JSON`.

## 7. Account: отдельная доменная модель

Сейчас аккаунт — placeholder внутри sidebar, и это нормально для MVP. Но IA должна заранее развести понятия:

- **Account (профиль/сессия):** кто вошёл, токен/сессия, выход.
- **Sync:** что именно синхронизируется и когда.
- **Devices (CorePair):** сопряжённые устройства/агенты, revoke, статус online.
- **Security:** управление доступом, подтверждение pairing, история действий (Later).

**UX-правило:** не показывать «Sync» как рабочую функцию, пока это placeholder. Вместо этого:
- статус `Local profile (no backend sync)` / `Connected to CorePair` / `Signed in via Supabase` (в зависимости от реального режима);
- явная кнопка действия только при доступной возможности.

## 8. Навигация, клавиатура и доступность

- `Ctrl+,` — открыть Settings.
- `Ctrl+K Ctrl+S` (или эквивалент в будущем) — Keyboard Shortcuts.
- `Tab`/`Shift+Tab` — линейная навигация по полям.
- Стрелки/`Home`/`End` — по списку категорий.
- `Esc` — закрыть settings page / вернуться в редактор.
- Видимый focus ring (уже соответствует дизайн-системе).
- Для переключателей — явные labels + состояние (on/off).
- Для цветов/слайдеров — текстовое значение рядом (напр. `14 px`, `#7AA2F7`).
- Screen reader: категории как navigation/list, контент как sections с headings.

## 9. Влияние на текущий UI (минимальный переход)

Чтобы не ломать MVP, миграция может быть поэтапной:

### Этап S1 (быстро, без большого рефактора)
- Оставить текущие поля, но переименовать разделы на понятные: `Appearance`, `Editor`.
- Добавить команду `Open settings file`.
- Убрать `Account/Sync placeholder` из активных действий, если backend не подключён (оставить статус `Local only`).
- В sidebar оставить только `Explorer` (или Explorer + Search позже), а Settings открыть как отдельную страницу/панель editor area.

### Этап S2
- Полноценная Settings Page с категориями и поиском.
- Workspace scope.
- Keyboard Shortcuts viewer.

### Этап S3
- CorePair devices/agents/security settings.
- Import/export, profiles, per-language settings.

## 10. Метрики успеха (для проверки UX)

- Пользователь находит нужную настройку за < 10 секунд (через поиск или категорию).
- Частые настройки меняются за 1–2 клика / 1 shortcut.
- Нет «ложных» кнопок (каждое действие либо работает, либо честно помечено).
- Reset/sign-out/device revoke не приводят к случайной потере данных.
- Добавление новой категории не требует переделки всей навигации.

## 11. Критерии приёмки (для будущей реализации)

1. `Ctrl+,` открывает единый экран настроек.
2. Есть категории, поиск и понятные названия параметров.
3. Settings и Account разделены по смыслу и навигации.
4. Состояние сохранения видно пользователю.
5. Reset требует подтверждения и описывает последствия.
6. Все controls доступны с клавиатуры и имеют видимый focus.
7. Нет неработающих «sync/cloud» действий без явной пометки.
8. Путь к локальному файлу настроек доступен из UI.

## 12. Риски и как избегать

- **Риск:** «свалка toggles» в sidebar.  
  **Мера:** отдельная Settings Page + категории + поиск.
- **Риск:** скрытые облачные зависимости.  
  **Мера:** явные метки `Local only` / `Synced` / `Requires sign-in`.
- **Риск:** рассинхрон терминов (Settings/Preferences/Options/Account).  
  **Мера:** единый словарь: `Settings` (настройки), `Account` (аккаунт), `Keyboard Shortcuts` (горячие клавиши).
- **Риск:** поломка доверия из-за placeholder-кнопок.  
  **Мера:** disabled + explanation или скрытие до готовности.

## 13. Рекомендация (итог)

Для CoreIDE оптимальна модель **"Editor-first + отдельная Settings Page"**:

- Settings — отдельная поверхность с поиском и категориями;
- Account/CorePair — отдельный раздел/поверхность со статусом подключения;
- Sidebar остаётся для навигации по проекту (Explorer/Search/SCM), а не для настроек;
- текущие MVP-настройки сохраняются, но оборачиваются в масштабируемую IA без усложнения интерфейса. 

Это даёт профессиональный, спокойный UX в духе CoreIDE и закрывает рост продукта до CorePair/agents без переписывания модели настроек. 
