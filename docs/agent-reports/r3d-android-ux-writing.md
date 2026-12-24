# Android companion — тексты интерфейса (RU)

**Дата:** 2026-12-24  
**Агент:** R3D (UX writing)  
**Область:** `android/` (Jetpack Compose, экраны Connect / Account / Pairing / Agents / Status)  
**Ограничения:** только тексты/документация, без правок кода.

## Цель

Дать короткие и понятные русские тексты для Android-компаньона CorePair: заголовки, подписи, кнопки, подсказки, пустые состояния, ошибки и статусы.

## Принципы

- **Коротко.** Одна мысль в одной строке.
- **Понятно.** Сначала действие, потом детали.
- **Честно.** Не обещать того, чего нет (MVP, локальная сеть, ручная проверка).
- **Последовательно.** Одни и те же термины: «сервер», «агент», «код подключения», «сессия».

## Термины (единые)

| Термин | Как использовать | Не использовать |
|---|---|---|
| CorePair server | сервер CorePair | бэкенд, хост (в UI) |
| Agent | агент (на ПК) | девайс-агент, клиент |
| Pairing code | код подключения | пин, пароль pairing |
| Device code | код устройства | внутренний код |
| Session | сессия | токен-сессия (в UI) |
| Sign in / Sign out | Войти / Выйти | Логин / Логаут (в кнопках) |

## Навигация и шапка

| Место | Сейчас (EN) | Рекомендуемый текст (RU) | Комментарий |
|---|---|---|---|
| App title | CorePair | CorePair | Бренд не переводим. |
| Subtitle | Android companion | Компаньон для Android | Коротко и по-русски. |
| Tab: Connect | Connect | Подключение | |
| Tab: Account | Account | Аккаунт | |
| Tab: Pairing | Pairing | Подключить ПК | Понятнее, чем «Пейринг». |
| Tab: Agents | Agents | Агенты | |
| Tab: Status | Status | Статус | |

### Плашка состояния (Status pill)

| Состояние | Сейчас (EN) | RU |
|---|---|---|
| busy | Busy | Выполняется |
| error | Error | Ошибка |
| pairing pending | Pairing | Ожидает подтверждения |
| signed in | Signed in | Вход выполнен |
| connected | Connected | Сервер доступен |
| idle | Idle | Не подключено |

## Экран «Подключение» (Connect)

| Элемент | Сейчас (EN) | Рекомендуемый текст (RU) |
|---|---|---|
| Card title | Server connection | Подключение к серверу |
| Hint | Set the CorePair server address. For Android Emulator use http://10.0.2.2:8787. | Укажите адрес сервера CorePair. Для эмулятора Android: `http://10.0.2.2:8787`. |
| Field label | CorePair server URL | Адрес сервера |
| Button | Save / Check | Сохранить и проверить |
| Button | Refresh agents | Обновить агентов |
| Card title | Server status | Состояние сервера |
| Row: Config | Not loaded yet | Ещё не проверяли |
| Row: Hint | Tap Save / Check to detect auth mode | Нажмите «Сохранить и проверить» |
| Row: Auth mode | Auth mode | Режим входа |
| Row: Supabase configured | Supabase configured | Supabase настроен |
| Value yes/no | yes / no | да / нет |
| Row: Supabase URL | Supabase URL | URL Supabase |
| Row: Health | Health | Состояние |
| Row: Service | Service | Сервис |
| Row: Uptime | Uptime | Время работы |
| Inline status (busy) | Working... | Проверяем... |

## Экран «Аккаунт» (Account)

| Элемент | Сейчас (EN) | Рекомендуемый текст (RU) |
|---|---|---|
| Card title | Sign in / Register | Вход и регистрация |
| Hint | Use the same account as the desktop CorePair agent. If Supabase is configured on the server, auth goes through Supabase. | Используйте тот же аккаунт, что и на ПК. Если на сервере включён Supabase, вход идёт через него. |
| Field | Email | Email |
| Field | Password | Пароль |
| Field | Display name (for register) | Имя (для регистрации) |
| Button | Register | Создать аккаунт |
| Button | Login | Войти |
| Card title | Session | Сессия |
| Row: Local session | Local session | Локальная сессия |
| Value active/none | active / none | активна / нет |
| Row: Email | Email | Email |
| Row: Display name | Display name | Имя |
| Row: Auth mode | Auth mode | Режим входа |
| Button | Load profile | Обновить профиль |
| Button | Logout | Выйти |

## Экран «Подключить ПК» (Pairing)

| Элемент | Сейчас (EN) | Рекомендуемый текст (RU) |
|---|---|---|
| Card title | Pair this phone with a desktop agent | Подключить телефон к агенту на ПК |
| Hint | Create a short-lived pairing code, then enter it in the CorePair agent running on your PC. | Создайте код подключения и введите его в агенте CorePair на компьютере. Код действует недолго. |
| Button | Create pair code | Создать код |
| Button | Check status | Проверить статус |
| Button | Refresh agents | Обновить агентов |
| Button | Clear | Сбросить |
| Card title | Pair code | Код подключения |
| Empty | No code yet. | Код ещё не создан. |
| Label | User code | Код для ввода |
| A11y copy | Copy code | Скопировать код |
| Expires | Expires in ~{n} seconds | Истекает примерно через {n} с |
| Row: Pair status | Pair status | Статус подключения |
| Row: Device code | Device code | Код устройства |
| Help text | Open CorePair agent on desktop and submit this code in the pairing flow. This screen auto-checks status every few seconds while pending. | Откройте агент CorePair на ПК и введите этот код. Пока идёт ожидание, экран проверяет статус автоматически. |

### Статусы подключения (значения)

| Значение | RU | Пояснение для пользователя |
|---|---|---|
| pending | Ожидает подтверждения | Код создан, ждём ввод на ПК. |
| confirmed / approved | Подтверждено | Можно обновить список агентов. |
| expired | Срок истёк | Создайте новый код. |
| consumed / used | Уже использован | Создайте новый код. |
| not_found | Не найдено | Проверьте сервер или создайте код заново. |

## Экран «Агенты» (Agents)

| Элемент | Сейчас (EN) | Рекомендуемый текст (RU) |
|---|---|---|
| Card title | Paired agents | Подключённые агенты |
| Hint | Agents registered on the selected CorePair server. Refresh after pairing from desktop. | Агенты, зарегистрированные на выбранном сервере. После подключения на ПК нажмите «Обновить». |
| Button | Refresh | Обновить |
| Counter | Total: {n} | Всего: {n} |
| Empty title | No agents found. | Агентов пока нет. |
| Empty hint | If you just paired, tap Refresh. If the list stays empty, verify server URL and pairing flow. | Если вы только что подключили ПК, нажмите «Обновить». Если список пустой, проверьте адрес сервера и код подключения. |
| Fallback title | Agent | Агент |
| Row: Platform | Platform | Платформа |
| Row: Status | Status | Статус |
| Row: Agent ID | Agent ID | ID агента |
| Row: Client version | Client version | Версия клиента |
| Row: Capabilities | Capabilities | Возможности |
| Row: Paired at | Paired at | Подключён |
| Row: Last seen | Last seen | Был в сети |

### Статусы агента (значения)

| Значение | RU |
|---|---|
| online | В сети |
| offline | Не в сети |
| unknown | Неизвестно |

## Экран «Статус» (Status)

| Элемент | Сейчас (EN) | Рекомендуемый текст (RU) |
|---|---|---|
| Card title | Runtime status | Состояние приложения |
| Row: Current status | Current status | Текущий статус |
| Row: Busy | Busy | Выполняется |
| Row: Last error | Last error | Последняя ошибка |
| Value none | none | нет |
| Button | Clear error | Скрыть ошибку |
| Card title | Connection | Подключение |
| Row: Server URL | Server URL | Адрес сервера |
| Row: Server mode | Server mode | Режим сервера |
| Row: Supabase configured | Supabase configured | Supabase настроен |
| Row: Supabase URL | Supabase URL | URL Supabase |
| Row: Health | Health | Состояние |
| Row: Version | Version | Версия |
| Row: Uptime (s) | Uptime (s) | Время работы (с) |
| Card title | Session | Сессия |
| Row: Signed in | Signed in | Вход выполнен |
| Row: Session mode | Session mode | Режим сессии |
| Row: Agents cached | Agents cached | Агентов в списке |
| Row: Last pair code | Last pair code | Последний код |
| Row: Pair status | Pair status | Статус подключения |
| Card title | Notes | Примечание |
| Notes text | This companion app uses CorePair REST endpoints... | Приложение работает через API CorePair. Вход через Supabase настраивается на сервере. |

## Сообщения о действиях (status / toast)

| Контекст | Сейчас (EN) | Рекомендуемый текст (RU) |
|---|---|---|
| App start | Ready. Start by checking your server connection. | Готово. Сначала проверьте подключение к серверу. |
| Check start | Checking server connection... | Проверяем подключение... |
| Check URL error | Check server URL | Проверьте адрес сервера |
| Connected (full) | Connected to {mode} server (v{version}, uptime {uptime}s). | Сервер подключён: {mode}, v{version}, работает {uptime} с. |
| Config only | Config loaded (mode: {mode}). Health endpoint unavailable. | Настройки получены (режим: {mode}). Проверка состояния недоступна. |
| Health only | Health OK (v{version}), but auth config could not be loaded. | Сервер отвечает (v{version}), но настройки входа не получены. |
| Connect failed | Could not connect to server. | Не удалось подключиться к серверу. |
| Fix credentials | Fix account details | Проверьте данные аккаунта |
| Register start | Creating account... | Создаём аккаунт... |
| Register confirm email | Account created. Confirm your email (if required), then sign in. | Аккаунт создан. Подтвердите email (если нужно) и войдите. |
| Register + signed in | Account created. Signed in ({mode}). | Аккаунт создан. Вход выполнен ({mode}). |
| Register failed | Registration failed | Не удалось создать аккаунт |
| Login start | Signing in... | Выполняем вход... |
| Login success | Signed in ({mode}). You can pair this device now. | Вход выполнен ({mode}). Теперь можно подключить устройство. |
| Login failed | Sign-in failed | Не удалось войти |
| No session | No active session. | Нет активной сессии. |
| Need login | Sign in first to load your profile. | Сначала войдите в аккаунт. |
| Profile start | Loading profile... | Загружаем профиль... |
| Profile ok | Profile loaded: {email}. | Профиль обновлён: {email}. |
| Profile failed | Could not load profile | Не удалось загрузить профиль |
| Logout start | Signing out... | Выходим из аккаунта... |
| Logout done | Signed out. Local session cleared. | Вы вышли из аккаунта. Сессия очищена. |
| Agents start | Loading agents... | Загружаем агентов... |
| Agents empty | No agents found on this server yet. | На этом сервере пока нет агентов. |
| Agents ok | Loaded {n} agent(s). | Загружено агентов: {n}. |
| Agents failed | Could not load agents | Не удалось загрузить агентов |
| Pair start | Creating pairing code... | Создаём код подключения... |
| Pair waiting | Waiting for desktop confirmation. Auto-check runs every 5 seconds. | Ждём подтверждения на ПК. Проверка каждые 5 секунд. |
| Pair created | Pairing code created. Enter it in the desktop CorePair agent. | Код создан. Введите его в агенте CorePair на ПК. |
| Pair create failed | Could not create pairing code | Не удалось создать код подключения |
| Pair no session | No active pairing session. Create a pairing code first. | Нет активного кода. Сначала создайте код подключения. |
| Pair success | Paired successfully. Loaded {n} agent(s). | Устройство подключено. Загружено агентов: {n}. |
| Pair cleared | Pairing session cleared. | Код подключения сброшен. |

## Ошибки (понятные формулировки)

| Ситуация | Текст (RU) | Что делать |
|---|---|---|
| Пустой URL | Укажите адрес сервера. | Введите URL, например `http://10.0.2.2:8787`. |
| Некорректный URL | Неверный адрес сервера. | Проверьте формат `http://...` или `https://...`. |
| Сервер недоступен | Сервер не отвечает. | Проверьте, запущен ли CorePair и верный ли адрес. |
| Нет сети / таймаут | Не удалось подключиться. | Проверьте интернет или локальную сеть. |
| Неверный email | Введите корректный email. | Проверьте адрес почты. |
| Короткий пароль | Пароль слишком короткий. | Используйте минимум 6 символов. |
| Неверные данные входа | Неверный email или пароль. | Проверьте данные и попробуйте снова. |
| Сессия истекла | Сессия истекла. Войдите снова. | Нажмите «Войти». |
| Код истёк | Срок действия кода истёк. | Создайте новый код. |
| Неизвестная ошибка | Что-то пошло не так. | Попробуйте ещё раз. Если ошибка повторится, откройте «Статус». |

## Текст для пустых/пограничных состояний

- **Нет интернета/сервера:** «Сервер недоступен. Проверьте адрес и подключение к сети.»
- **Нет агентов:** «Агентов пока нет. Подключите ПК с помощью кода.»
- **Не вошли в аккаунт:** «Вход не выполнен. Некоторые действия могут быть недоступны.»
- **Код создан:** «Покажите этот код на ПК. Никому его не отправляйте.»

## Примечания по внедрению (для владельца Android-экрана)

- Вынести строки в `strings.xml` (сейчас часть текстов захардкожена в Compose).
- Для статусов использовать маппинг `enum/sealed -> строка`, чтобы не показывать сырой API-статус.
- Ошибки API показывать человекочитаемо, технические детали оставить в «Статус».
- Не показывать `Device code` обычному пользователю по умолчанию; оставить в диагностике/по длинному нажатию (опционально).

## Команда (для TEAM_NOTES)

- R3D: подготовлен RU-каталог UX-текстов для Android companion (`docs/agent-reports/r3d-android-ux-writing.md`), код не менялся.
