# R4-75 — Android final polish (MainActivity / CorePairApp)

## Scope
Только:
- `android/app/src/main/java/com/coreide/corepair/MainActivity.kt`
- `android/app/src/main/java/com/coreide/corepair/ui/CorePairApp.kt`

## Что сделано

### 1) `MainActivity.kt` — проверка `enableEdgeToEdge`
- Проверено: `enableEdgeToEdge(...)` вызывается **до** `super.onCreate(savedInstanceState)`, что соответствует требованию Activity/Edge-to-edge API.
- Конфигурация корректна:
  - `statusBarStyle = SystemBarStyle.auto(lightScrim = TRANSPARENT, darkScrim = TRANSPARENT)` — прозрачные системные бары под edge-to-edge.
  - `navigationBarStyle = SystemBarStyle.auto(...)` с подобранными scrim-цветами для светлой/тёмной темы.
- `setContent { CorePairApp() }` вызывается после `super.onCreate`.
- Изменений кода не потребовалось (состояние уже корректное).

### 2) `CorePairApp.kt` — заголовок/подзаголовок + back-навигация
- Верхняя панель (`GlassTopBar`) теперь показывает понятный заголовок/подзаголовок экрана:
  - Заголовок: `CorePair`
  - Подзаголовок: `Компаньон для CoreIDE` (заменён повреждённый mojibake-текст).
- Добавлена обработка системной back-навигации (`BackHandler`):
  - если текущая вкладка не `connect`, нажатие "Назад" возвращает на корневую вкладку `Подключение` с сохранением/восстановлением состояния (`saveState/restoreState`, `launchSingleTop`, `popUpTo startDestination`);
  - если пользователь уже на `connect`, back не перехватывается — система обрабатывает его штатно (выход/закрытие экрана).
- Исправлены повреждённые (mojibake) строки UI в пределах этого файла:
  - подписи вкладок нижней навигации: `Подключение / Аккаунт / Сопряжение / Агенты / Статус`;
  - contentDescription кнопки закрытия ошибки: `Закрыть ошибку`;
  - статус-пилюля: `Загрузка / Ошибка / Сопряжение / Вход выполнен / Подключено / Не подключено`.
- Сигнатуры не менялись: `CorePairApp(vm: AppViewModel = viewModel())` и сигнатуры приватных composable-функций сохранены.

## Проверка баланса скобок
Автоматическая проверка (PowerShell, подсчёт `{}`, `()`, `[]`):

- `MainActivity.kt`: `{ 3/3 } ( 9/9 ) [ 0/0 ]`
- `CorePairApp.kt`: `{ 51/51 } ( 174/174 ) [ 0/0 ]`

Дисбаланса нет.

## Ограничения / примечания
- Вне указанных двух файлов изменения не вносились.
- Секреты не добавлялись.
- `git commit` не выполнялся.
- Сборка/Gradle в этом окружении не запускалась; изменения локальны и синтаксически проверены на баланс скобок/скобочных пар.
- Примечание: в соседних экранах (`Screens.kt`) также видны mojibake-строки, но они вне scope задачи и не трогались.
