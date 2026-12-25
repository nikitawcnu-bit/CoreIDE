# R4-16 — Android chrome (top/bottom bars) + MainActivity edge-to-edge

**Дата:** 2026-12-25
**Агент:** R4-16 (субагент)
**Зона ответственности (только эти файлы):**
- `android/app/src/main/java/com/coreide/corepair/ui/CorePairApp.kt`
- `android/app/src/main/java/com/coreide/corepair/MainActivity.kt`

**Не трогал:** `Theme.kt`, `Screens.kt`, `AppViewModel.kt`, data-слой, Gradle/манифест, прочие экраны/файлы.

## Контекст

R4-08 (`docs/agent-reports/r4-08-android-ui.md`) перевёл `Theme.kt`/`Screens.kt` на Material You + theme-aware семантические цвета, но зафиксировал ограничение: `CorePairApp.kt` всё ещё использовал жёсткие цвета (`CpText`/`CpTextMuted` константы и фиксированный цвет nav bar), из-за чего top/bottom chrome мог выглядеть неоптимально в светлой теме. Эта задача закрывает этот хвост.

## Что сделано

### 1) `CorePairApp.kt` — theme-aware top/bottom chrome

- **Заголовок/подзаголовок:** `CpText` / `CpTextMuted` (жёсткие константы) заменены на `cpTextPrimary` / `cpTextSecondary` (theme-aware semantic colors из `Theme.kt`, маппятся на `MaterialTheme.colorScheme` и корректны для light/dark + dynamic color).
- **StatusPill:** жёсткие константы статусов заменены на theme-aware: `cpWarnColor` (Busy), `cpDangerColor` (Error), `cpAccentSecondary` (Pairing), `cpSuccessColor` (Signed in), `cpAccent` (Connected), `cpTextSecondary` (Idle). Логика выбора статуса не менялась.
- **NavigationBar (нижний chrome):** убран хардкод `containerColor = Color(0xCC0C1A2C)` и `indicatorColor = Color(0x334CC9FF)`. Теперь:
  - `containerColor = MaterialTheme.colorScheme.surface.copy(alpha = if (CpGlassOnDark.current) 0.82f else 0.92f)` — адаптируется к светлой/тёмной теме (и к dynamic color), слегка прозрачный, чтобы сохранять Liquid Glass атмосферу.
  - `indicatorColor = cpAccent.copy(alpha = 0.18f)` — следует акценту темы.
  - selected/unselected цвета иконок/текста: `cpAccent` / `cpTextSecondary`.
- **Баннер ошибки (top-level):** жёсткие `Color(0x33FCA5A5)` / `Color(0xFFFFD6D6)` заменены на `cpDangerColor` с альфой для фона (`danger.copy(alpha = 0.14f)`), текст/иконки используют `cpDangerColor`. Контраст и семантика сохраняются в обеих темах.
- **Touch target dismiss-кнопки:** `IconButton` закрытия ошибки приведён к `Modifier.cpTouchTarget` (минимум 48dp), чтобы соответствовать остальным экранам/гайду доступности.
- **Edge-to-edge insets (аккуратно):** `Scaffold` получил `contentWindowInsets = WindowInsets(0, 0, 0, 0)` (чтобы не было двойных отступов), верхний блок обёрнут с `windowInsetsPadding(WindowInsets.statusBars)`. `NavigationBar` (M3) сохраняет своё штатное поведение по navigation bar insets. Итог: контент не залезает под статус-бар/навигацию, фон Liquid Glass просвечивает под системными барами.
- **Навигация/вызовы экранов:** не менялись (`NavHost`, маршруты, `viewModel()` по умолчанию, сигнатуры `ConnectScreen/AccountScreen/PairingScreen/AgentsScreen/StatusScreen` и их параметры).

### 2) `MainActivity.kt` — lifecycle / edge-to-edge / системные бары

- `enableEdgeToEdge()` сделан явным и theme-aware через `SystemBarStyle.auto(...)`:
  - `statusBarStyle` — прозрачные scrim'ы (light/dark), чтобы градиентный фон просвечивал под статус-баром; иконки статус-бара автоматически подбираются системой под светлую/тёмную тему.
  - `navigationBarStyle` — scrim'ы, согласованные с тоном фона приложения (светлый `#E6F4F8FF`, тёмный `#CC0C1A2C`), для корректного контраста кнопок/жестовой навигации на старых API и аккуратного вида.
- `enableEdgeToEdge()` вызывается до `super.onCreate(savedInstanceState)` (рекомендуемый порядок), затем `setContent { CorePairApp() }`.
- Жизненный цикл не усложнялся: без лишней логики, без утечек, без изменений в навигации/VM.

## Проверка

- **Gradle/сборка:** не запускались (в окружении нет `gradle`/`gradlew`, wrapper jar/bat в `android/` отсутствует) — по ограничению задачи.
- **Ручная проверка синтаксиса:**
  - Прочитаны оба файла после правок; структура Kotlin/Compose корректна (импорты, аннотации `@Composable`, закрытие скобок/лямбд).
  - Проверено, что в `CorePairApp.kt` не осталось хардкодных цветовых констант старого chrome (`CpText`/`CpTextMuted`/`Color(0x...)`) — совпадений нет.
  - Используемые theme-aware символы (`cpTextPrimary`, `cpTextSecondary`, `cpAccent`, `cpAccentSecondary`, `cpSuccessColor`, `cpWarnColor`, `cpDangerColor`, `CpGlassOnDark`, `cpTouchTarget`, `CorePairTheme`, `LiquidGlassBackground`) существуют в `ui/Theme.kt` (проверено по текущему файлу).
  - Сигнатура `CorePairApp(vm: AppViewModel = viewModel())` и вызовы экранов сохранены — совместимость с текущей навигацией/VM не нарушена.

## Ограничения / риски

- **Runtime-проверка не выполнялась** (нет локального Gradle/эмулятора в этом запуске): возможны только compile-time нюансы окружения (например, версия `androidx.activity` должна поддерживать `SystemBarStyle.auto` — это стандартный API activity-compose 1.8+; проект уже использовал `enableEdgeToEdge()`).
- **Цвета системной navigation bar scrim в `MainActivity`** подобраны под текущую палитру Liquid Glass (а не вычисляются из динамической scheme в runtime), т.к. `enableEdgeToEdge` вызывается до Compose. Это сознательный компромисс: in-app NavigationBar при этом полностью theme-aware/dynamic; системный scrim нужен в основном для старых API/контрастности и визуально согласован с темой.
- `Screens.kt` / `Theme.kt` не менялись (вне scope); их консистентность уже обеспечена R4-08.

## Статус

Задача выполнена в рамках назначенных файлов: top/bottom chrome в `CorePairApp.kt` переведён на theme-aware семантические цвета/акценты, edge-to-edge/insets аккуратно обработаны, `MainActivity.kt` минимально приведена к явному theme-aware edge-to-edge. Навигация и существующие вызовы не ломались.
