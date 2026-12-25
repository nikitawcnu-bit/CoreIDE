# Contributing to CoreIDE

Спасибо за интерес к проекту. Этот документ описывает базовый рабочий процесс для изменений в репозитории.

## Что в репозитории

- `src/` — desktop-приложение CoreIDE (Rust, eframe/egui).
- `corepair-server/` — backend CorePair (Rust, axum).
- `android/` — Android companion (Kotlin/Gradle).
- `docs/` — документация и статические страницы.

## Требования

- Rust toolchain (stable).
- Для Android-части: Android SDK + JDK 17 (Android Studio).

## Сборка и запуск

Desktop (из корня репозитория):

```bash
cargo run
```

Release-сборка desktop:

```bash
cargo build --release
```

CorePair server:

```bash
cd corepair-server
cargo run
```

## Проверки перед PR

CI проверяет и корень репозитория, и `corepair-server/`. Перед отправкой PR прогоните те же проверки локально.

Форматирование:

```bash
cargo fmt --all -- --check
cd corepair-server && cargo fmt --all -- --check
```

Проверка сборки:

```bash
cargo check --locked --all-targets
cd corepair-server && cargo check --locked --all-targets
```

Clippy:

```bash
cargo clippy --locked --all-targets
cd corepair-server && cargo clippy --locked --all-targets
```

Тесты:

```bash
cargo test
cd corepair-server && cargo test
```

Если меняете только одну часть проекта, всё равно убедитесь, что не сломали её сборку и базовые проверки.

## Стиль изменений и PR

- Делайте небольшие, сфокусированные PR с понятным описанием: что изменено и зачем.
- Не смешивайте несвязанные рефакторинги с функциональным изменением.
- Сохраняйте существующий стиль и структуру кода; не переименовывайте/не переносите файлы без необходимости.
- Новые комментарии и сообщения — по делу, без шума.
- Если поведение меняется, обновите соответствующую документацию в `docs/` или README.

## Безопасность и секреты

- Не коммитьте секреты, токены, ключи, `.env` с реальными значениями, приватные URL/учётные данные.
- Не вставляйте секреты в логи, скриншоты, issue и описания PR.
- Перед PR проверьте дифф на случайные утечки (токены, ключи доступа, личные данные).

## Сообщения об ошибках и предложения

- Баг: используйте шаблон "Bug report" и приложите шаги воспроизведения, ожидание/факт, версию и логи.
- Идея/улучшение: используйте шаблон "Feature request" и опишите проблему, которую нужно решить.
