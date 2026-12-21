<div align="center">

<img src="assets/icon.svg" width="120" alt="CoreIDE logo" />

# CoreIDE

**Быстрая, спокойная и нативная IDE на Rust.**

[![Rust](https://img.shields.io/badge/Rust-1.76%2B-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-Material%20You-7AA2F7)](docs/DESIGN_SYSTEM.md)
[![Targets](https://img.shields.io/badge/Targets-Windows%20%7C%20Linux%20%7C%20Android-8BD5A0)](#?????????)
[![License](https://img.shields.io/badge/License-Apache_2.0-BB9AF7)](#????????)

[Сайт проекта](docs/index.html) · [Мокап интерфейса](docs/mockup.html) · [Архитектура](docs/ARCHITECTURE.md) · [Документы](#????????????)

</div>

---

## О проекте

**CoreIDE** — своя IDE на Rust, которая ставит код на первое место. Минимум визуального шума, быстрый отклик и понятный рабочий процесс.

Сейчас в прототипе есть базовое редактирование файлов, Material You-стиль и подсветка синтаксиса. Дальше CoreIDE развивается в полноценную среду с плагинами, ИИ-агентами и удалённым доступом.

> Статус: **ранний прототип**.

## Что уже есть

- 🎨 **Material You-стиль** — тональная палитра из seed-цвета, тёмная/светлая тема
- ⚙️ **Настройки** — размер шрифта, номера строк, перенос строк, табы, панели
- ✍️ **Редактор** — вкладки, номера строк, подсветка синтаксиса (`syntect`)
- 📂 **Работа с файлами** — создать, открыть, сохранить
- 🧭 **Интерфейс** — проводник, нижняя панель, строка состояния, командное поле
- 🦀 **Нативный Rust** — `eframe/egui`, быстрый запуск

## Планы

- 🔌 **Система плагинов**
- 🤖 **ИИ-агенты и нейросети** — подключение агентов/моделей прямо в IDE
- ▶️ **Запуск кода без полной компиляции** (быстрые сценарии/preview/workflow)
- 🌐 **Доступ откуда угодно** — если компьютер включён и CoreIDE запущена (или лежит в tray)
- 📱 **Мобильное приложение** (Android) — подключение к агентам вроде OpenCode, Codex и Claude Code
- 🔗 **CorePair** — MCP-сервер для связки устройств и агентов (название отражает задачу: pair/connect)

## Платформы

- **Windows** — цель №1
- **Linux** — цель №1
- **Android** — мобильный клиент/компаньон (в планах)

## Быстрый старт

Требуется установленный [Rust toolchain](https://rustup.rs/).

```bash
# Клонировать репозиторий
git clone https://github.com/nikitawcnu-bit/CoreIDE.git
cd CoreIDE

# Запустить
cargo run
```

## Скриншот / мокап

Интерактивный мокап интерфейса: [`docs/mockup.html`](docs/mockup.html)

## Структура проекта

```text
assets/   # Иконка и визуальные ресурсы
docs/     # Документация, мокап и сайт проекта
src/      # Код приложения (Rust)
```

## Документация

- [Бренд и айдентика](docs/BRAND.md)
- [Продуктовая спецификация](docs/PRODUCT_SPEC.md)
- [UI Layout](docs/UI_LAYOUT.md)
- [UX редактора](docs/EDITOR_UX.md)
- [Дизайн-система](docs/DESIGN_SYSTEM.md)
- [Архитектура](docs/ARCHITECTURE.md)

## Технологии

- **Язык:** Rust
- **GUI:** eframe / egui
- **Подсветка синтаксиса:** syntect
- **Диалоги файлов:** rfd

## Лицензия

Apache-2.0
