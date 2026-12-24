# R3F — Бэклог скриншотов и демо-материалов CoreIDE

**Дата:** 2026-12-24  
**Статус:** рабочий бэклог (без выполнения съёмки в этом проходе)  
**Основание:** `docs/agent-reports/r3c-screenshots-plan.md`, `docs/agent-reports/r3d-screenshot-checklist.md`, `docs/PRODUCT_SPEC.md`, текущее состояние репозитория.

Цель: собрать честный набор скриншотов/демо для README, лендинга, релизных заметок и внутренних QA-отчётов. Материалы должны показывать **реальное состояние** (Prototype/MVP/Concept), без подмены mockup-изображениями и без выдуманных функций.

## 1. Правила (обязательные)

- **Тип материала указывать явно:**
  - `Real` — реальный скриншот/запись работающего UI.
  - `Concept` — мокап/композиция (только если отдельный кадр невозможен или вреден для честности).
  - `Composite` — коллаж из реальных скриншотов без дорисовки UI.
- **Не выдавать mockup за продукт.** `docs/mockup.html` и статичные концепты — только с подписью `Concept / not implemented`.
- **Не светить секреты:** Supabase URL/anon key в подозрительном контексте, токены, refresh token, реальные email/пути с именем пользователя, локальные IP/порты вне demo-контекста.
- **Только фактические сценарии:** открыть проект → правка → поиск → сохранение; pairing/auth/MCP — только если реально работает в выбранном режиме.
- **Подпись статуса в карточке/описании:** `CoreIDE Desktop: Prototype`, `CorePair: MVP (in-memory/local mode)`, `Mobile web: MVP`, `Android: Companion skeleton/MVP flow`.
- **Единый demo-workspace:** 5–10 нейтральных файлов (`README.md`, `src/main.rs`, `notes.md` и т.п.), без личных данных.

## 2. Конвенции хранения и имён

- Реальные скриншоты: `docs/assets/screenshots/real/`
- Мокапы/концепты: `docs/assets/screenshots/mockups/`
- Черновики (не для публикации): `docs/assets/screenshots/drafts/` (локально, по договорённости; не коммитить мусор)
- Формат: PNG (UI), JPG (только фото), WebP (веб-оптимизация по необходимости), MP4 (короткое демо).
- Имя: `coreide-<surface>-<screen>-<state>-<yyyymmdd>-v<nn>.<ext>`
  - `surface`: `desktop` | `corepair-mobile` | `android` | `web` | `composite`
  - `state`: `main` | `empty` | `error` | `demo` | `concept`

## 3. Бэклог (приоритет P0/P1/P2)

| ID | Приоритет | Поверхность | Сценарий / кадр | Тип | Статус | Артефакт (целевой) | Владелец | Зависимости / заметки |
|---|---:|---|---|---|---|---|---|---|
| SHOT-001 | P0 | Desktop | Главное окно: explorer + редактор с 1-2 вкладками + статусбар | Real | TODO | `real/coreide-desktop-editor-main-YYYYMMDD-v01.png` | unassigned | Чистый demo-workspace; шрифт/масштаб 100-125%; без личных путей |
| SHOT-002 | P0 | Desktop | Поиск/command palette в действии (Ctrl+P/Ctrl+F) | Real | TODO | `real/coreide-desktop-search-command-YYYYMMDD-v01.png` | unassigned | Показать реальный UX-поток; не имитировать несуществующие команды |
| SHOT-003 | P0 | CorePair mobile web | `/mobile`: подключение к серверу + статус `/health` (auth config видно) | Real | TODO | `real/corepair-mobile-connect-health-YYYYMMDD-v01.png` | unassigned | Запущен `corepair-server`; demo URL; без токенов в кадре |
| SHOT-004 | P0 | CorePair mobile web | Pairing/agents: созданный pair code или список агентов (реальный ответ API) | Real | TODO | `real/corepair-mobile-pairing-agents-YYYYMMDD-v01.png` | unassigned | Данные тестовые; если пусто — снять честный empty state (см. SHOT-011) |
| SHOT-005 | P0 | Web/Landing | Hero-блок лендинга с реальным product visual (не mockup-only) | Real/Composite | TODO | `real/coreide-web-hero-YYYYMMDD-v01.png` | unassigned | Использовать реальные кадры SHOT-001/003; подписи статусов обязательны |
| SHOT-006 | P1 | Desktop | Настройки/тема/шрифт (видно, что меняется локальная настройка) | Real | TODO | `real/coreide-desktop-settings-YYYYMMDD-v01.png` | unassigned | Только реально работающие настройки; без "AI/Cloud" обещаний |
| SHOT-007 | P1 | Desktop | Empty state / ошибка открытия файла (понятное сообщение) | Real | TODO | `real/coreide-desktop-empty-error-YYYYMMDD-v01.png` | unassigned | Полезно для QA/доков; не ломать данные проекта |
| SHOT-008 | P1 | Mobile web | Режим телефона (responsive/реальное устройство): тот же сценарий connect/auth | Real | TODO | `real/corepair-mobile-phone-connect-YYYYMMDD-v01.png` | unassigned | Указать в заметке: emulator/real device/responsive mode |
| SHOT-009 | P1 | Android | Экран Connect + состояние сервера/ошибки (если нет сервера) | Real | TODO | `real/coreide-android-connect-YYYYMMDD-v01.png` | unassigned | Emulator или устройство; без ложного "production ready" |
| SHOT-010 | P1 | Android | Экраны Pairing/Agents (успешный или честный empty/error) | Real | TODO | `real/coreide-android-pairing-agents-YYYYMMDD-v01.png` | unassigned | Зависит от доступности CorePair API; зафиксировать режим |
| SHOT-011 | P1 | CorePair mobile web | Empty state агентов / ошибка сети (честное состояние) | Real | TODO | `real/corepair-mobile-empty-error-YYYYMMDD-v01.png` | unassigned | Нужен для docs/support; не скрывать ошибку |
| SHOT-012 | P2 | Composite | Архитектурная схема-кoмпозиция: Desktop + CorePair + Mobile/Android | Composite | TODO | `composite/coreide-ecosystem-overview-YYYYMMDD-v01.png` | unassigned | Только реальные подписи компонентов и статусов; без фантазийных стрелок "sync magic" |
| SHOT-013 | P2 | Desktop + Mobile | Короткое демо (10-20с): edit/save + pairing code | Real (video/gif) | TODO | `real/coreide-demo-flow-YYYYMMDD-v01.mp4` | unassigned | Без звука/с чувствительными данными; предпочтительно MP4 + короткий GIF превью |
| SHOT-014 | P2 | Desktop | Dark/Light вариант главного экрана (если обе темы стабильны) | Real | TODO | `real/coreide-desktop-editor-light-YYYYMMDD-v01.png` | unassigned | Делать только если light-тема выглядит готовой; иначе не снимать |
| SHOT-015 | P2 | Web | Concept-мокап будущего состояния (отдельно от реальных) | Concept | TODO | `mockups/coreide-concept-future-YYYYMMDD-v01.png` | unassigned | Крупный ярлык `CONCEPT`; не использовать в README как текущее состояние |

## 4. Детализация по ключевым материалам (P0)

### SHOT-001 (Desktop main)
- **Цель:** показать, что CoreIDE — реальный локальный редактор, а не лендинг-макет.
- **Состав кадра:** дерево проекта, открытая вкладка кода/markdown, видимый статусбар.
- **Критерий готовности:** читаемый UI, нет личных путей, видно текущее состояние файла.

### SHOT-002 (Desktop search/command)
- **Цель:** подтвердить базовую продуктивность (поиск/команды).
- **Состав кадра:** открытая строка поиска или command palette + подсветка результата.
- **Критерий готовности:** понятно, какое действие выполняется; результат виден.

### SHOT-003 (Mobile web connect/health)
- **Цель:** показать связку CorePair server + mobile web панель.
- **Состав кадра:** URL сервера, статус здоровья, блок auth/config.
- **Критерий готовности:** видно, что это `/mobile` реального сервера, а не статичная картинка.

### SHOT-004 (Mobile web pairing/agents)
- **Цель:** показать основной companion-сценарий (pairing/agents).
- **Состав кадра:** код сопряжения или список агентов.
- **Критерий готовности:** данные тестовые; при отсутствии данных честный empty state.

### SHOT-005 (Landing hero)
- **Цель:** дать один честный визуал для README/лендинга.
- **Состав кадра:** композиция из реальных скриншотов (desktop + mobile web), без "фейковых" окон.
- **Критерий готовности:** в описании рядом есть пометка статусов (Prototype/MVP).

## 5. Процесс производства (рекомендуемый)

1. **Подготовить demo-workspace** (нейтральные файлы, чистая история открытия).
2. **Снять P0 real-кадры** (desktop + mobile web).
3. **Собрать P1 состояния** (empty/error/settings/android), не скрывая ограничения.
4. **Сделать композиции/видео (P2)** только из реальных материалов.
5. **Проверить чеклист** (`r3d-screenshot-checklist.md`) перед публикацией.
6. **Обновить usage** (README/docs/release notes) с явными подписями статуса.

## 6. Definition of Done для элемента бэклога

Элемент можно считать `DONE`, если:
- файл сохранён по соглашению об имени и папке;
- тип (`Real/Concept/Composite`) и статус поверхности указаны в описании/alt-тексте;
- на кадре нет секретов и личных данных;
- UI на кадре соответствует фактическому состоянию продукта;
- есть ссылка/использование в целевом месте (README/docs/release) или отмечено как внутренний QA-артефакт.

## 7. Риски и блокеры

- **Нет стабильного demo-сценария:** сначала зафиксировать набор файлов и шагов (иначе кадры будут несопоставимы).
- **CorePair in-memory / dev-режим:** не подписывать как production; фиксировать режим в подписи.
- **Android может быть не готов для "красивого" happy-path:** допустим честный скрин состояния/ошибки подключения.
- **Смешение RU/EN в UI:** не ретушировать; при необходимости добавить пояснение в подписи, а не в пикселях.
- **Старые мокапы в docs:** не удалять без запроса, но не использовать как актуальные скриншоты продукта.

## 8. Следующий минимальный пакет (для ближайшей публикации)

- SHOT-001, SHOT-003, SHOT-004, SHOT-005.
- После этого: SHOT-002 и SHOT-009 (если Android окружение доступно).
- Все публикации сопровождать пометкой: "Скриншоты отражают текущее состояние Prototype/MVP".
