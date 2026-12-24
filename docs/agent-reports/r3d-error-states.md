# R3D — Каталог состояний ошибок / пустых экранов (CoreIDE + CorePair)

Дата: 2026-12-24  
Статус: отчёт (без изменений кода)  
Цель: единый каталог состояний `empty / loading / success / error / offline / disabled / edge` для всех UI-компонентов продукта, с текущим поведением (как в коде) и рекомендуемым целевым поведением.

Источники (фактическое состояние): `src/main.rs`, `src/theme.rs`, `corepair-server/src/error.rs`, `corepair-server/src/routes/*`, `corepair-server/static/mobile.html`, `android/app/src/main/java/com/coreide/corepair/ui/*`, `docs/UI_LAYOUT.md`, `docs/TEAM_NOTES.md`.

## 1. Принципы (для всех компонентов)

- **Состояние видно сразу**: у каждого экрана есть явный `loading/empty/error/success`, а не только текст в логе.
- **Ошибка объясняет действие**: что случилось + что сделать сейчас (повторить / проверить URL / войти / открыть файл).
- **Пустое состояние обучает**: 1–2 действия (CTA) и короткий контекст, без маркетинга.
- **Offline ≠ ошибка данных**: отдельно показывать «нет сети/сервер недоступен» и «сервер ответил ошибкой».
- **Не терять пользовательский ввод**: при ошибке сохранения/логина/подтверждения поля и введённые данные остаются.
- **Тон спокойный, технически точный**: без паники и без обвинения пользователя.

## 2. Desktop IDE (`src/main.rs`, egui)

### 2.1 Оболочка приложения / запуск

| Компонент | Состояние | Текущее поведение (код) | Рекомендуемое UX-состояние |
|---|---|---|---|
| Запуск приложения (`eframe::run_native`) | Success | Окно создаётся, тема/шрифт применяются при старте (`setup_fonts`, `refresh_theme`). | Оставить; показывать splash не нужно. |
| Загрузка настроек (`load_settings`) | Error/файл повреждён | Ошибка чтения/парсинга молча приводит к `Settings::default()` (`unwrap_or_default`). | Мягкий статус: «Настройки сброшены до значений по умолчанию (файл повреждён)» + действие «Открыть файл настроек». |
| Сохранение настроек (`persist_settings`) | Error | В статус-бар пишется `Settings save error: {e}`; autosave дебаунсится. | Добавить иконку/цвет ошибки в статус-баре + toast/строка в Output с путём файла. |
| Первый запуск / нет открытой папки | Empty | По UI есть Explorer/редактор; явного welcome-экрана в коде нет, открывается untitled tab по умолчанию. | Явный empty/welcome в editor area: «Открыть папку», «Открыть файл», «Новый файл», горячие клавиши. |

### 2.2 Верхняя панель (команды/навигация)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Command input (строка команд) | Empty | Placeholder: `help / open / theme dark / font +`. | Ок: подсказка формата команд. |
| Command input | Unknown command | `execute_command` пишет `Unknown command: ...` в лог/статус. | Inline-ошибка под полем + предложение ближайшей команды/`help`. |
| Command input | Success | Выполняет действие, очищает поле, пишет в лог. | Оставить; опционально краткий toast «Готово». |
| Кнопка Palette | Empty query | Открывает палитру, выбор на первом элементе. | Показывать подсказку «Введите действие» + список популярных команд. |
| Кнопки Open/Save/New | Disabled/недоступно | Кнопки всегда активны. | Для `Save` в unchanged-состоянии можно показывать secondary/disabled (не критично). |

### 2.3 Command Palette (overlay)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Список действий | Normal | Фильтрация по `label/detail/id` (case-insensitive). | Подсветка совпадений (опционально). |
| Список действий | Empty (нет совпадений) | При Enter выполняется raw query как команда; визуально пустой список не отрисовывается специально. | Явный empty state: «Ничего не найдено. Enter — выполнить как команду: …» |
| Выбор | Edge | `command_palette_selected` clamp-ится по размеру списка. | Ок. |
| Закрытие | Empty/reset | `Esc` закрывает и сбрасывает query/selection. | Ок. |

### 2.4 Вкладки редактора (Tabs)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Список вкладок | Empty | В обычном потоке пустого состояния нет (при старте есть untitled). При закрытии последней вкладки создаётся новая untitled (`new_tab()`). | Ок; если когда-либо будет 0 вкладок — показывать welcome empty state. |
| Вкладка | Dirty | Имя с `*` в табе; статус-бар `Unsaved` (warn). | Ок. |
| Вкладка | Unsaved + Close | Закрытие без подтверждения (`close_tab` просто удаляет). | Диалог `Save / Don't save / Cancel` при dirty. |
| Переключение вкладок | Edge | Индекс активной вкладки корректируется при закрытии/next/prev. | Ок. |
| Новый untitled | Success | Создаётся `Untitled-N` с шаблоном Welcome-кода. | Для реального продукта: пустой буфер + плейсхолдер «Начните печатать…». |

### 2.5 Область редактора (Editor)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Нет активного файла | Empty | Статус-бар показывает `No file`, но редакторская область не имеет отдельного empty state. | Центрированный empty state: иконка/заголовок «Файл не открыт» + CTA `Open file / Open folder`. |
| Открытие большого файла | Degraded/Warning | `> MAX_HIGHLIGHT_BYTES` или `> MAX_HIGHLIGHT_LINES`: подсветка упрощается, в Problems выводится предупреждение. | Явный баннер «Large file mode» с причиной и кнопкой «Открыть всё равно (без подсветки)» (уже по сути так). |
| Поиск совпадений в большом файле | Disabled/Degraded | Поиск по совпадениям в редакторе отключается для `content.len() >= 120_000` (подсветка совпадений не рисуется), find bar всё равно работает. | Показать подсказку «Подсветка совпадений отключена для больших файлов». |
| Ошибка чтения файла (`open_path`) | Error | Лог: `Open error: {e}`; файл не открывается. | Диалог/баннер с причиной (нет доступа/не найден/бинарный) + действие «Повторить». |
| Ошибка сохранения (`write_tab_to_path`) | Error | Лог: `Save error: {e}`; `dirty` не снимается. | Неблокирующий баннер в редакторе + `Retry / Save As...` + сохранить backup. |
| Сохранение без пути | Empty path | Открывается Save As диалог. | Ок. |
| Неизвестный язык подсветки | Fallback | Fallback на `Plain Text` через syntect/plain text. | Ок; показывать «Plain text» в статус-баре (уже есть). |

### 2.6 Find bar (поиск по файлу)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Панель поиска | Closed | Не отображается. | Ок. |
| Пустой запрос | Empty | Метка `Find in file`; совпадения не считаются. | Подсказка «Введите текст для поиска». |
| Есть запрос, совпадений нет | Empty result | Метка `0 matches`, цвет warning (`t.warn`). | Ок + подсказка «Проверьте регистр/раскладку» (опционально). |
| Есть совпадения | Success | Метка `N matches`, переход Next/Prev/Enter/Shift+Enter. | Показать индекс текущего совпадения `k/N`. |
| Нет активной вкладки | Edge | `recompute_find_matches`/`jump_find` безопасно ничего не делают. | Ок. |

### 2.7 Explorer (левая панель)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Корневая папка недоступна / ошибка чтения | Error/Empty | `read_dir` ошибки превращаются в пустой список (`ok().into_iter().flatten()`), UI показывает `No files to show`. | Различать «папка пуста» и «нет доступа/ошибка чтения»: показать ошибку + `Retry / Open folder...`. |
| Папка пуста | Empty | `No files to show`. | Ок, добавить CTA `Open file...` / `New file`. |
| Длинный список | Truncated | Список ограничен `250` элементами без индикации. | Показать «Показаны первые 250 элементов» + фильтр/поиск. |
| Обновление списка | Loading (неявное) | Синхронное чтение при refresh/ленивом обновлении. | Для больших папок: индикатор загрузки/async scan. |
| Открытие файла из проводника | Error | Делегируется `open_path` -> лог ошибки. | См. Editor/Open error. |
| Навигация вверх из корня | Edge | Кнопка `Up` ничего не делает, если parent отсутствует. | Disabled состояние кнопки на корне диска. |

### 2.8 Recent files (в Explorer)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Список пуст | Empty | Текст `No recent files`. | Ок + подсказка «Откройте файл, и он появится здесь». |
| Файл отсутствует | Error/stale | При клике: удаляется из recent, лог `File not found (removed from recent): ...`. | Ок; можно показать toast вместо только лога. |
| Список переполнен | Trimmed | Хранится/показывается ограниченно (`take(10)` в UI, push с dedupe/trim). | Ок. |

### 2.9 Bottom Panel

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Панель скрыта | Hidden | Не рендерится; кнопки/команды переключают видимость. | Ок. |
| Terminal tab | Placeholder/Empty | Статический текст-заглушка и подсказка использовать системный терминал. | Явный empty state: «Встроенный терминал в разработке» + команда «Открыть внешний терминал» (позже). |
| Problems tab | Empty | `No issues detected.` (зелёный). | Ок. |
| Problems tab | Warning | Показывает `Unsaved files: N` и/или предупреждение о large-file mode. | Добавить severity-иконки и действие «Сохранить все». |
| Output tab | Empty | Может быть пустым по смыслу, но UI всегда показывает заголовок/метаданные; лог может быть пустым. | Показать `No activity yet` когда лог пуст. |
| Output tab | Overflow | Лог ограничен `MAX_LOG_LINES` (200), рендерятся последние 60. | Ок; добавить кнопку `Copy/Clear`. |

### 2.10 Settings

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Редактирование настроек | Dirty (unsaved to disk) | `settings_dirty` + debounced autosave. | Индикатор «Сохранение…/Сохранено/Ошибка сохранения». |
| Save settings (кнопка) | Success/Error | Форсирует persist; логирует успех; при ошибке пишет в статус. | Показать явный success/error feedback рядом с кнопкой. |
| Reset | Success | Сбрасывает настройки, но сохраняет account/recent. | Подтверждение + toast «Сброшено (аккаунт и recent сохранены)». |
| Settings file path | Info | Путь отображается как текст. | Добавить действие `Copy path / Open folder`. |

### 2.11 Account (локальный placeholder)

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Не вошёл | Empty/Guest | `Guest (not signed in)` (warn цвет), поля email/display name доступны. | Ок. |
| Валидация email | Error | При sign-in: `Enter a valid email to sign in.` + лог `Account: invalid email`. | Inline-ошибка у поля email, disabled кнопка `Sign in` до валидного ввода. |
| Sign in (local stub) | Success | Ставит `signed_in=true`, генерирует display name из email при пустом имени, пишет статус. | Явно маркировать «Локальный режим (без сервера)». |
| Sign out | Success | Сбрасывает signed_in и статус. | Ок. |
| Sync | Placeholder/Info | Обновляет `last_sync`, пишет статус `Sync is not configured yet (local mode)`. | Показать как disabled/coming soon с объяснением, а не как действие «успеха». |
| Пустой статус/история | Empty | `No activity yet` / `Never`. | Ок. |

### 2.12 Status bar / глобальные индикаторы

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX-состояние |
|---|---|---|---|
| Статус сообщения | Info/Warning/Error | Один текст `self.status`; цвет зависит от dirty, не от типа ошибки. | Разделить типы: info/warn/error цвет + иконка. |
| Unsaved indicator | Warning | `Unsaved` / `Saved` с цветом. | Ок. |
| Нет файла | Empty | Имя файла = `No file`, строки/курсор = 0/1/1. | Ок, но лучше `—` и CTA открыть файл. |

## 3. CorePair Server API / MCP (`corepair-server`)

### 3.1 Формат ошибок (HTTP)

| Компонент | Состояние | Текущее поведение (код) | Рекомендуемое UX/контракт |
|---|---|---|---|
| `ApiError` -> JSON | Error | Единый формат `{ "error": "<code>", "message": "<text>" }` (`ErrorResponse`), статус HTTP маппится в `ApiError`. | Ок; добавить стабильный `request_id`/`details` (опционально). |
| Неизвестный код ошибки | Fallback | `from_code` -> `500 internal_error` + `Unhandled error code: ...`. | Не отдавать внутренний текст наружу; логировать внутри, клиенту generic message. |
| 404 fallback | Not found | Роут fallback есть (`router.fallback(...)`), поведение — JSON/статус по реализации fallback. | Единый JSON error envelope для всех 404. |

### 3.2 Каталог HTTP error codes (наблюдаемые)

| Code | HTTP | Когда возникает (по коду) | Сообщение (текущее) | Клиентское действие |
|---|---:|---|---|---|
| `invalid_credentials` | 401 | Логин/проверка кредов | Invalid email or password | Проверить email/пароль |
| `invalid_token` | 401 | Невалидный/просроченный токен | Invalid or expired token | Перелогиниться |
| `invalid_agent_token` | 401 | Неверный токен агента | Invalid agent token | Перепривязать агента |
| `invalid_authorization` | 401 | Неверная схема Authorization | Authorization header must use Bearer scheme | Исправить заголовок |
| `missing_authorization` | 401 | Нет Authorization | Missing Authorization header | Войти/передать токен |
| `user_already_exists` | 409 | Регистрация существующего email | User with this email already exists | Войти вместо регистрации |
| `device_code_not_found` | 404 | Poll/confirm неизвестного кода | Device code was not found | Создать новый код |
| `device_code_expired` | 410 | Истёкший код | Device code has expired | Создать новый код |
| `agent_not_found` | 404 | Агент не найден / не принадлежит | Agent was not found | Обновить список / перепривязать |
| `invalid_device_code` | 400 | Пустой/невалидный device_code | device_code is required | Передать корректный код |
| `invalid_user_code` | 400 | Пустой/невалидный user_code | user_code is required | Передать корректный код |
| `invalid_refresh_token` | 400 | Пустой refresh token | refresh_token is required | Перелогиниться |
| `refresh_not_supported` | 400 | Refresh в local auth режиме | Refresh is only available when Supabase auth is configured | Использовать локальный режим/настроить Supabase |
| `internal_error` | 500 | Внутренняя ошибка/необработанный код | Internal / Unhandled... | Повторить, посмотреть логи сервера |

Примечание: в маршрутах также встречаются валидационные ошибки с иными кодами (например `invalid_email`, `invalid_device_name`, `invalid_platform`, `invalid_password`) через `ApiError::bad_request(...)`; клиент должен показывать `message` пользователю и логировать `error/code`.

### 3.3 Эндпоинты и их состояния

| Компонент/endpoint | Success | Empty | Error/Edge | Рекомендация для UI |
|---|---|---|---|---|
| `GET /health` | JSON со статусом/временем | — | Сервер недоступен/таймаут/не 2xx | Показывать Online/Offline/Degraded + latency |
| `GET /version` | Версия | — | Недоступен | Не блокировать основной флоу |
| `GET /api/v1/auth/config` | `supabase_configured=true/false` | — | Недоступен | Явно показывать режим auth |
| `POST /api/v1/auth/register` | Сессия или сообщение о подтверждении email | — | `invalid_email`, `user_already_exists`, weak password, supabase error | Раздельные тексты для «создано» и «подтвердите email» |
| `POST /api/v1/auth/login` | Сессия/токен | — | `invalid_credentials`, сеть | Не очищать email при ошибке |
| `POST /api/v1/auth/logout` | 200/ok | — | токен уже невалиден (best-effort) | Локально считать logout успешным при 401/invalid_token |
| `GET /api/v1/auth/me` | Профиль | — | `missing_authorization`/`invalid_token` | Показать «Сессия истекла» + CTA Login |
| `POST /api/v1/pair/device-code` | Код + интервал/expiry | — | invalid device_name/platform, auth/internal | Показать код и таймер; при ошибке — Retry |
| `GET /api/v1/pair/poll` | `pending/confirmed/expired` | — | `device_code_not_found`, expired | Автопереход по статусу, stop polling на expired/confirmed |
| `POST /api/v1/pair/confirm` | Агент/статус подтверждён | — | `invalid_user_code`, not found/expired | Понятная ошибка «код не найден/истёк» |
| `GET /api/v1/agents` | Список агентов | Пустой массив `[]` | auth/network/server | Empty state «Агентов нет» + инструкция по pairing |
| `GET/DELETE /api/v1/agents/:id` | Агент/удалён | — | `agent_not_found` | Обновить список и показать мягкую ошибку |
| `POST /api/v1/agents/:id/heartbeat` | ok | — | invalid payload/token/not found | Для UI (если появится): индикатор offline/stale |

### 3.4 MCP (JSON-RPC) состояния

| Компонент | Состояние | Текущее поведение | Рекомендуемое UX/обработка |
|---|---|---|---|
| JSON-RPC method | Success | `result` с `content`/structured payload. | Рендерить человекочитаемо + raw JSON. |
| JSON-RPC method not found | Error | `RpcResponse::failure(..., -32601, "Method not found: ...")`. | Показать «Метод не поддерживается сервером» + версия сервера. |
| tools/call invalid args | Tool error | `tool_error` с кодами `invalid_argument` / `invalid_device_code` / etc. | Валидировать форму до отправки; показать message. |
| tools/call business not found | Tool error | `agent_not_found` / `device_code_not_found`. | Предложить обновить список/создать новый код. |
| tools/call success | Success | `ok=true` + данные. | Для `create_pair_code` автоматически подставлять результат в UI pairing. |
| Transport/network | Error | HTTP ошибка/таймаут на клиенте. | Разделять transport error и RPC/tool error. |

## 4. Mobile Web Panel (`corepair-server/static/mobile.html`)

### 4.1 Глобальные индикаторы

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Status badge (header) | Loading/Online/Offline | Обновляется JS (`Проверка.../Онлайн/Офлайн`), есть цветные dot-классы. | Добавить текст причины при offline (timeout/HTTP 5xx/CORS). |
| Toast | Success/Error/Info | Показывает временные уведомления (`toast`). | Ограничить длину, не дублировать с inline-ошибкой. |
| Кнопки при запросе | Loading/Disabled | Есть `btn loading` и disabled-состояния (используются в JS). | Едино для всех async действий (в т.ч. MCP). |

### 4.2 Подключение / Health

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Поле Server URL | Empty | Placeholder `http://127.0.0.1:3000`. | Валидация URL + подсказка про same-origin/CORS. |
| Проверка `/health` | Loading | Кнопка «Проверка...», статус-блок обновляется. | Показывать elapsed/timeout. |
| Проверка `/health` | Success | Показывает результат (и latency в тексте/логике). | Форматировать ключевые поля (status, version, db). |
| Проверка `/health` | Error/Offline | Показывает ошибку в `healthResult`, badge -> offline. | Добавить CTA «Повторить» и «Открыть /health». |
| Quick Summary | Loading | «Собираем данные...». | Skeleton/мигающий muted текст. |
| Quick Summary | Partial error | Должен отражать частичные сбои (health/auth/config). | Явно показывать, какой блок упал. |

### 4.3 Аккаунт (Auth)

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Auth mode (`/api/v1/auth/config`) | Loading/Ready/Error | Загружается при connect/refresh; влияет на подписи/ожидания. | Явный бейдж `Local / Supabase`. |
| Форма входа | Empty | Поля Email/Password/Display name, подсказки. | Inline-валидация email/пароля до запроса. |
| Register/Login | Loading | Кнопки/статус показывают процесс. | Блокировать повторную отправку, оставить ввод. |
| Register/Login | Error | Ошибка отображается в статус-боксе/тосте. | Маппинг кодов (`invalid_credentials`, `user_already_exists`) в понятные RU-сообщения. |
| Register (Supabase) | Success без токена | Текст предусмотрен TEAM_NOTES: «регистрация без токена / confirm email». | Явный success-state с инструкцией проверить почту. |
| Profile | Empty/Unauthorized | `Вы не вошли в аккаунт.` / ошибка 401. | CTA «Войти» и авто-logout при invalid token. |
| Token preview | Empty | `Нет токена`. | Ок; добавить copy с маскированием. |

### 4.4 Pairing

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Код не создан | Empty | `Код ещё не создан.` | CTA «Создать код». |
| Создание кода | Loading | Статус обновляется, кнопки блокируются. | Показать прогресс/спиннер. |
| Код создан | Success | Показывается user_code/device_code, expiry/interval chips, copy. | Таймер обратного отсчёта до expiry. |
| Polling/проверка статуса | Pending | `pending` отображается как состояние ожидания. | Авто-проверка с индикатором следующего poll. |
| Подтверждение | Success | «Подтверждение…»/результат в confirmResult. | Переход к Agents + success toast. |
| Код истёк/не найден | Error/Expired | Ошибка приходит из API/MCP (`device_code_expired/not_found`). | Кнопка «Создать новый код» как primary CTA. |
| MCP create_pair_code | Success/Error | Результат MCP парсится и может подставляться в pairing UI. | Единый обработчик ошибок MCP/HTTP. |

### 4.5 Agents

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Список не загружен | Empty initial | Блок: «Список ещё не загружен» / «Нажмите Обновить…». | Автозагрузка при первом открытии вкладки (если сервер онлайн). |
| Loading | Loading | Текст «Загрузка... Получаем список агентов…». | Skeleton карточки. |
| Empty list | Empty | «Нет подключённых агентов» + инструкция создать код. | Кнопка «Перейти к Pairing». |
| Loaded | Success | Карточки агентов, статус badge (`paired/offline`). | Показывать last_seen/relative time. |
| Error | Error | «Ошибка загрузки» + сообщение. | Различать 401 (нужен login) и network error. |
| Auto-refresh | Background | Есть toggle auto-refresh (5с, по заметке). | Пауза при скрытой вкладке / backoff при ошибках. |

### 4.6 MCP Tools

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Список tools не загружен | Empty | «Инструменты не загружены». | Авто-load по кнопке/при открытии (опционально). |
| Loading tools | Loading | Статус «Загружаем tools/list…» (JS). | Индикатор на кнопке. |
| No tools | Empty | «Инструменты не найдены». | Показать версию/endpoint сервера для диагностики. |
| Tool call args invalid JSON | Error | Локальная ошибка парсинга JSON (`tools/call invalid args`). | Подсветить JSON поле + пример корректного формата. |
| Tool call transport error | Error | `tools/call error` / `ping error` с message. | Retry + показать HTTP status. |
| Tool call RPC error | Error | Обрабатывается `res.error` (toast + output). | Человекочитаемое сообщение + raw error. |
| Tool call success | Success | Рендер JSON результата в output. | Кнопки Copy / Clear (есть clear). |

## 5. Android Companion (`android/app/src/main/java/...`)

### 5.1 Глобальные состояния (AppViewModel / App)

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Инициализация / observe store | Loading | Загружает config/token из DataStore, подмешивает в `AppUiState`. | Splash/скелетон на первый кадр. |
| Любой сетевой запрос | Loading | `busy=true`, статус-текст (`Checking server...`, `Loading agents...` и т.д.). | Единый компонент loading + disable кнопок (частично есть). |
| Ошибка запроса | Error | `lastError` + статус `* error`; UI показывает error цветом. | Классификация ошибок (network/401/validation/server). |
| Ошибка очищена | Empty | `clearError()` обнуляет `lastError`. | Ок. |

### 5.2 Connect screen

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| URL пустой | Validation error | `Server URL is required` + `Config error`. | Inline error у поля URL. |
| Health/config loading | Loading | `Checking server...`, `busy` индикатор. | Skeleton для карточки Server/Health. |
| Health/config success | Success | Показывает mode, server name/version, DB, features, latency. | Явный badge Online/Offline. |
| Health/config partial fail | Degraded | Если есть частичный успех, показывает данные; ошибка может сохраняться в `lastError`. | Раздельно показать «health ок, config не загрузился». |
| Health/config fail | Error | Статус error + lastError; кнопки Refresh agents доступны отдельно. | CTA Retry / открыть настройки сети. |

### 5.3 Account screen

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Поля email/password/name | Empty | Обычные текстовые поля. | Валидация и маска ошибок под полями. |
| Register/Login empty input | Validation error | `Email and password are required`. | Inline + disabled submit. |
| Register/Login loading | Loading | Busy + статус. | Прогресс на кнопке. |
| Register/Login error | Error | `Register error`/`Login error` + message. | Маппинг серверных кодов на RU текст. |
| Session none | Empty | `No local session token.` / Sign in first. | Ок. |
| Profile loaded | Success | Профиль отображается (email/id). | Ок. |
| Logout | Loading/Success | `Signing out...` затем локальный сброс. | Даже при сетевой ошибке завершать локально (best effort). |

### 5.4 Pairing screen

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Нет кода | Empty | `No code yet.` + подсказка подтвердить в desktop/web. | Primary CTA «Create pair code». |
| Create code loading | Loading | Busy + `Creating pair code...`. | Spinner/disabled. |
| Code created | Success | Показ user_code, copy, expires, device_code, статус. | Таймер обратного отсчёта. |
| Pending polling | Loading/background | Периодический poll (LaunchedEffect пока pending). | Визуальный индикатор авто-проверки. |
| Poll error | Error | `Pair status error` + `lastError`, но код может остаться. | Различать временную сеть и expired/not found. |
| Expired/not found | Error/Empty-next | Сообщение из API; пользователю нужен новый код. | Сбросить устаревший код/предложить recreate. |
| Clear pairing session | Success/Reset | Очищает локальные поля pairing. | Подтверждение не нужно, но toast полезен. |

### 5.5 Agents screen

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Initial/empty | Empty | `No agents found.` + подсказка Refresh/проверить pairing. | CTA «Create pair code». |
| Loading | Loading | Busy + `Loading agents...`; индикатор в карточке. | Skeleton list. |
| Loaded | Success | Список карточек: name/id/platform/status/version/capabilities/paired/last_seen. | Пустые поля скрывать (уже частично сделано). |
| Error | Error | `Agents error` + message. | Кнопка Retry в пустом состоянии. |

### 5.6 Status screen

| Компонент | Состояние | Текущее поведение | Рекомендуемое улучшение |
|---|---|---|---|
| Нет ошибок | Empty/OK | `Last error: none`. | Зелёный neutral badge «Система в норме». |
| Есть ошибка | Error | Показывает `Last error` + кнопка `Clear error` активна. | Добавить время/источник ошибки (screen/action). |
| Health отсутствует | Empty | Health-блок не показывается (условный рендер). | Показать placeholder «Health ещё не загружен». |
| Health есть | Success | Показываются status/service/version/db. | Добавить последний check timestamp. |

## 6. Сайт / Docs (минимальный каталог состояний)

| Компонент | Состояние | Текущее/ожидаемое | Рекомендация |
|---|---|---|---|
| Landing (`docs/index.html`) | Success | Статический контент, без внешних зависимостей (по TEAM_NOTES). | Оставить static-first. |
| Навигация по якорям | Broken link (риск регрессии) | Исторически были битые якоря (см. TEAM_NOTES 2026-12-22 copy audit). | Smoke-check якорей в CI/QA checklist. |
| Отсутствие JS | Degraded but acceptable | Сайт должен оставаться читаемым (no scripts). | Не прятать критический контент за JS. |
| Док-страницы (`docs/*.md`) | Missing/Not found (внешняя публикация) | GitHub Pages отдаёт static docs; md может быть не оформлен как HTML. | В landing ссылаться на GitHub-rendered MD/README anchors. |

## 7. P0/P1 пробелы (что важно закрыть в первую очередь)

### P0 (риск потери данных / непонимание ошибки)
- Desktop: нет подтверждения при закрытии dirty вкладки.
- Desktop: ошибка сохранения видна только строкой статуса/логом; нужен явный баннер с Retry/Save As.
- Desktop: ошибка чтения настроек молча сбрасывает конфиг на default.
- Mobile/Android: сетевые ошибки нужно нормализовать (offline/401/validation/server), а не показывать сырой текст везде.

### P1 (качество UX)
- Desktop: различать empty folder vs folder read error в Explorer.
- Desktop: empty state для Output (`No activity yet`) и для editor (`No file open`).
- Mobile: skeleton/loading на Agents/Tools/Health; авто-refresh пауза при hidden tab.
- Server: не возвращать `Unhandled error code: ...` как пользовательское сообщение.

## 8. Чеклист приёмки для будущих правок (DoD по состояниям)

- Для каждого экрана есть: `loading`, `empty`, `error`, `success`.
- Для каждого async действия есть disabled/loading на кнопке и защита от double-submit.
- Ошибки показываются в месте действия и дублируются в общем статусе (если нужно).
- Пустые списки (recent/agents/tools/problems/output) имеют CTA.
- Все тексты ошибок короткие, на русском (или единый выбранный язык), без внутренних стеков.

## TEAM_NOTES (append)

- R3D (2026-12-24): собран каталог состояний ошибок/пустых экранов для desktop IDE, CorePair server API/MCP, mobile web и Android companion.
- Главные P0: подтверждение закрытия dirty-tab, явный UX при ошибке сохранения файла, различение «ошибка чтения папки» vs «папка пуста», нормализация сетевых ошибок в mobile/android.
- Код не менялся; отчёт только в `docs/agent-reports/`.